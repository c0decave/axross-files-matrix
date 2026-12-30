//! VR's eyes on the GPU, without a headset or an OpenXR runtime (Mesa's
//! lavapipe on CI): the guard's measure (src/vr/measure.wgsl) against its
//! reference, and the city drawn for two eyes by the window's renderer in
//! its VR mode (src/render/xr.rs) - the panel and the comfort layer in the
//! overlay, every frame measured on the GPU, the guard's veil laid on both
//! eyes - read back and held to the independent meter at 72, 90 and 120
//! frames a second.
#![cfg(feature = "vr")]

#[path = "support/m11.rs"]
mod m11;

use axross_files_matrix::city::{self, FrameSet, Lod};
use axross_files_matrix::math::{Frustum, vec3};
use axross_files_matrix::render::{FrameData, Raise, Renderer};
use axross_files_matrix::theme::{self, Theme};
use axross_files_matrix::vr::angular::{EyeView, HeadGrid, typical_eyes};
use axross_files_matrix::vr::guard::{StereoGuard, measure};
use axross_files_matrix::vr::measure::{GpuMeasure, Meta};
use axross_files_matrix::vr::panel::{Item, Painter, PanelUi, Quad};
use axross_files_matrix::vr::pose::{Fov, Pose, Quat};
use axross_files_matrix::vr::run::{City, Design, EyeLook, ease_turn, eye_globals, fog_for};
use eframe::wgpu;
use std::sync::Arc;

fn gpu() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()));
    let Ok(adapter) = adapter else {
        let msg = "SKIPPED: no GPU adapter - VR's eyes were not drawn";
        assert!(std::env::var_os("AFM_REQUIRE_GPU").is_none(), "{msg}");
        eprintln!("{msg}");
        return None;
    };
    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()
}

fn texture(
    device: &wgpu::Device,
    size: (u32, u32),
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("afm vr test"),
        size: wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

fn srgb_dec(e: f32) -> f32 {
    if e <= 0.04045 {
        e / 12.92
    } else {
        ((e + 0.055) / 1.055).powf(2.4)
    }
}

/// The GPU's measure of both eyes is its CPU reference's (the guard's tests
/// and tests/vr_flash.rs run on the reference): each cell's mean, red,
/// halves and how much of it the eye sees.
#[test]
fn the_gpu_measure_is_its_reference() {
    let Some((device, queue)) = gpu() else { return };
    let eyes = typical_eyes(8f32.to_radians());
    let hg = HeadGrid::for_eyes(&eyes);
    let mut m = GpuMeasure::new(&device, hg);
    let size = (200u32, 220u32);
    // a picture: a gradient, checks of 9 pixels, a saturated red patch
    // (sRGB-encoded, as the picture as shown is)
    let pic = |k: usize, x: u32, y: u32| -> [f32; 4] {
        let g = x as f32 / size.0 as f32;
        let c = if ((x / 9) + (y / 9) + k as u32).is_multiple_of(2) {
            0.8
        } else {
            0.1
        };
        if (60..90).contains(&x) && (100..130).contains(&y) {
            [0.95, 0.02, 0.01, 1.0]
        } else {
            let v = 0.5 * g + 0.5 * c;
            [v, v * 0.9, v * 0.7, 1.0]
        }
    };
    let mut views = Vec::new();
    for k in 0..2 {
        let t = texture(
            &device,
            size,
            wgpu::TextureFormat::Rgba32Float,
            wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        );
        let data: Vec<f32> = (0..size.1)
            .flat_map(|y| (0..size.0).flat_map(move |x| pic(k, x, y)))
            .collect();
        queue.write_texture(
            t.as_image_copy(),
            bytemuck::cast_slice(&data),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size.0 * 16),
                rows_per_image: Some(size.1),
            },
            t.size(),
        );
        views.push(t.create_view(&wgpu::TextureViewDescriptor::default()));
    }
    let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    for k in 0..2 {
        m.encode(&device, &queue, &mut enc, k, &eyes[k], &views[k]);
    }
    assert!(m.finish(
        &mut enc,
        Meta {
            head: Quat::IDENTITY,
            dt: 1.0 / 90.0,
            moving: false
        }
    ));
    queue.submit([enc.finish()]);
    let (_, cells) = m.read(&device, true).pop().expect("the measure read back");
    for k in 0..2 {
        let reference = measure(&hg, &eyes[k], &|uv| {
            let x = ((uv[0] * size.0 as f32) as u32).min(size.0 - 1);
            let y = ((uv[1] * size.1 as f32) as u32).min(size.1 - 1);
            let c = pic(k, x, y);
            [srgb_dec(c[0]), srgb_dec(c[1]), srgb_dec(c[2])]
        });
        let worst = |a: &[f32], b: &[f32]| {
            a.iter()
                .zip(b)
                .map(|(x, y)| (x - y).abs())
                .fold(0.0f32, f32::max)
        };
        let g = &cells[k];
        assert!(
            worst(&g.lum, &reference.lum) < 0.01,
            "lum {}",
            worst(&g.lum, &reference.lum)
        );
        assert!(worst(&g.top, &reference.top) < 0.01);
        assert!(worst(&g.bottom, &reference.bottom) < 0.01);
        assert!(worst(&g.seen, &reference.seen) < 0.01);
        assert!(
            worst(&g.red, &reference.red) < 2.0,
            "red {}",
            worst(&g.red, &reference.red)
        );
        assert!(g.seen.iter().any(|s| *s > 0.99) && g.seen.contains(&0.0));
        assert!(
            g.red.iter().any(|r| *r > 100.0),
            "the red patch is measured"
        );
    }
}

/// The eyes' pictures as shown by a run of the city in VR mode.
struct Run {
    /// The meter's C (luminance) in each eye - on the display, and in the
    /// world (a 24-degree window of fixed directions: what an eye held on
    /// the world sees as the head turns, tests/vr_flash.rs) - and how often
    /// the guard reached the veil.
    c: [usize; 2],
    world: [usize; 2],
    engaged: u64,
}

/// The world's window (degrees each way).
const WORLD: f32 = 24.0;

const SIZE: (u32, u32) = (176, 176);

/// A scene drawn in VR.
#[derive(Clone, Copy)]
struct Scene<'a> {
    fps: f32,
    seconds: f32,
    /// The head's turn at a time (about the vertical, with the eyes' own
    /// pitch).
    head: &'a dyn Fn(f32) -> Quat,
    /// The renderer's test picture flashing the whole view at 7.5 Hz.
    strobe: bool,
    /// The veil laid (false: the picture unguarded).
    guard: bool,
    /// The design, and its low detail.
    design: &'static Theme,
    low_detail: bool,
    /// A flight through the city (m/s: the rig flown ahead and down into
    /// it - the comfort tab's smooth flight).
    fly: f32,
    /// The comfort vignette (0: none; the comfort tab's follows the speed).
    vignette: f32,
    /// Vivid motion (the shader's calming of fine detail in motion off).
    vivid: bool,
}

impl Scene<'_> {
    fn matrix(fps: f32, seconds: f32, head: &dyn Fn(f32) -> Quat) -> Scene<'_> {
        Scene {
            fps,
            seconds,
            head,
            strobe: false,
            guard: true,
            design: &theme::MATRIX,
            low_detail: false,
            fly: 0.0,
            vignette: 0.0,
            vivid: false,
        }
    }
}

/// The city drawn for two eyes as the scene says.
fn run_city(sc: Scene<'_>) -> Option<Run> {
    let Scene {
        fps,
        seconds,
        head,
        strobe,
        guard: guard_on,
        design,
        low_detail,
        fly,
        vignette,
        vivid,
    } = sc;
    let (device, queue) = gpu()?;
    let mut city = City::synthetic(3000);
    city.recolor(design);
    let eyes: [EyeView; 2] = typical_eyes(0.0);
    let hg = HeadGrid::for_eyes(&eyes);
    let mut guard = StereoGuard::new(hg);
    let mut m = GpuMeasure::new(&device, hg);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut r = [
        Renderer::for_eye(&device, format, false),
        Renderer::for_eye(&device, format, false),
    ];
    let painter = Painter::new(&device, &queue);
    let mut panel = PanelUi::new(&device, &painter);
    let targets: Vec<wgpu::Texture> = (0..2)
        .map(|_| {
            texture(
                &device,
                SIZE,
                format,
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            )
        })
        .collect();
    let row = (SIZE.0 * 4).div_ceil(256) * 256;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("afm vr test read"),
        size: (row * SIZE.1 * 2) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let [l, rr, _, _] = eyes[0].fov.tangents();
    let px_per_deg = SIZE.0 as f32 / (rr - l) * std::f32::consts::PI / 180.0;
    let field = (10.0 * px_per_deg).round() as usize;
    let mut meters = [0, 1].map(|_| {
        m11::M11::with_field_stride(
            SIZE.0 as usize,
            SIZE.1 as usize,
            fps,
            false,
            field,
            field,
            (field / 4).max(1),
            (field / 4).max(1),
        )
    });
    let (ww, wh) = (SIZE.0 as usize, SIZE.1 as usize);
    let wf = (10.0 / WORLD * ww as f32).round() as usize;
    let mut meters_world =
        [0, 1].map(|_| m11::M11::with_field_stride(ww, wh, fps, false, wf, wf, wf / 4, wf / 4));
    let mut last_turn = head(0.0);
    let mut turn = 0.0f32;
    let side = city.island.side();
    let c = city.island.center();
    let top = city.island.aabb().max.y.max(10.0);
    let look = axross_files_matrix::render::far_look(side, top);
    let fog = fog_for(side);
    let dt = 1.0 / fps;
    let rig0 = Pose {
        orientation: Quat::IDENTITY,
        position: vec3(c.x, top * 0.8 + 20.0, c.z + side * 0.55),
    };
    let mut set = FrameSet::default();
    let mut last_eye: Option<axross_files_matrix::math::Vec3> = None;
    for n in 0..(seconds * fps) as usize {
        let t = n as f32 * dt;
        // (the flight: ahead and down into the city, eased in over a
        // quarter of a second - the comfort tab's flight eases in over
        // 0.3 s)
        let flown = fly * (t - 0.25 * (1.0 - (-t / 0.25).exp()));
        let rig = Pose {
            orientation: Quat::IDENTITY,
            position: rig0.position + vec3(0.0, -0.25, -1.0).normalized() * flown,
        };
        let turned = head(t);
        turn = ease_turn(turn, turned.angle_to(last_turn) / dt, dt);
        last_turn = turned;
        let pitch = Quat::from_axis_angle(vec3(1.0, 0.0, 0.0), -0.25);
        let head = Pose {
            orientation: turned.mul(pitch),
            position: vec3(0.0, 1.6, 0.0),
        };
        let world_head = rig.mul(head);
        let eye_world = [-0.032f32, 0.032].map(|x| {
            world_head.mul(Pose {
                orientation: Quat::IDENTITY,
                position: vec3(x, 0.0, 0.0),
            })
        });
        // the guard: the last frame's measure (waited for: a frame late)
        for (meta, cells) in m.read(&device, true) {
            guard.update([&cells[0], &cells[1]], meta.head, meta.moving, meta.dt);
        }
        // the city for both eyes
        let near = (world_head.position.y * 0.02).clamp(0.1, 40.0);
        let joined = Fov::symmetric(2.2, 2.1);
        let vp = joined.projection(near).mul(&world_head.view_matrix());
        let raise = Raise {
            look,
            lens: eyes[0].fov.lens(),
            height: SIZE.1 as f32,
            eye: world_head.position,
        };
        let lod = Lod {
            raise,
            now: t,
            morph: true,
            ..Lod::default()
        };
        city::select_within(
            &mut [&mut city.island],
            world_head.position,
            &Frustum::from_view_proj(&vp),
            &lod,
            city::FRAME_BUDGET,
            &mut set,
        );
        let mut all = std::mem::take(&mut set.opaque);
        let opaque = all.len() as u32;
        all.append(&mut set.glow);
        let instances = Arc::new(all);
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        panel.frame(&device, &queue, &mut enc, dt, false, |ui| {
            ui.label("files-matrix VR - a test panel");
            ui.label("Size 1.2 GB");
        });
        let quad = Quad::before(head);
        let items = [Item::Panel {
            quad: quad.corners().map(|p| rig.point(p)),
            fade: 1.0,
            alpha: 1.0,
        }];
        let signal = if strobe && ((t * 15.0) as u32) % 2 == 1 {
            1.0
        } else {
            0.0
        };
        for k in 0..2 {
            r[k].xr_targets(&device, SIZE, false);
            let veil = if guard_on {
                guard.veil_for_eye(&eyes[k], world_head.orientation, r[k].xr_veil_grid())
            } else {
                vec![0; r[k].xr_veil_grid().n()]
            };
            r[k].xr_set_veil(&queue, &veil);
            let view = eye_world[k].view_matrix();
            if let Some(o) = r[k].xr_overlay() {
                painter.paint(
                    &queue,
                    &mut enc,
                    o,
                    k,
                    &eyes[k].fov.projection(0.03).mul(&view),
                    eye_world[k].position,
                    &eyes[k].fov,
                    eyes[k].in_head,
                    &items,
                    Some(&panel.bind),
                    vignette,
                    0.0,
                );
            }
            let vel = last_eye.map_or(axross_files_matrix::math::Vec3::ZERO, |p| {
                (world_head.position - p) * (1.0 / dt)
            });
            let mut g = eye_globals(&EyeLook {
                eye: eye_world[k],
                fov: eyes[k].fov,
                near,
                clock: t,
                motion: (vel.length() / 40.0).min(1.0),
                flow: [vel.x, vel.y, vel.z, turn],
                look,
                fog,
                hover: None,
                selected: None,
                design: Design {
                    low_detail,
                    vivid,
                    ..Design::alone(design)
                },
            });
            // (the renderer's test picture: the whole view towards light
            // grey at 90 %)
            g.debug = [signal, 6.0, 0.9, 0.0];
            let f = FrameData {
                globals: g,
                instances: instances.clone(),
                opaque,
                version: n as u64,
                guard: true,
                dt,
                msaa: false,
                cut: 0,
                scrolling: false,
                moving: fly > 0.0,
                bloom: true,
                sky: true,
                overlay: Default::default(),
                city: None,
                guard_sync: false,
            };
            let tv = targets[k].create_view(&wgpu::TextureViewDescriptor::default());
            r[k].xr_eye(&device, &queue, &mut enc, &f, SIZE, &tv);
            if let Some(shown) = r[k].xr_shown() {
                m.encode(&device, &queue, &mut enc, k, &eyes[k], shown);
            }
            enc.copy_texture_to_buffer(
                targets[k].as_image_copy(),
                wgpu::TexelCopyBufferInfo {
                    buffer: &readback,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: (k as u32 * row * SIZE.1) as u64,
                        bytes_per_row: Some(row),
                        rows_per_image: Some(SIZE.1),
                    },
                },
                targets[k].size(),
            );
        }
        last_eye = Some(world_head.position);
        m.finish(
            &mut enc,
            Meta {
                head: world_head.orientation,
                dt,
                moving: fly > 0.0,
            },
        );
        queue.submit([enc.finish()]);
        readback.map_async(wgpu::MapMode::Read, .., |_| {});
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        {
            let data = readback.get_mapped_range(..).expect("mapped");
            for k in 0..2 {
                let px: Vec<[u8; 3]> = (0..SIZE.1)
                    .flat_map(|y| {
                        let data = &data;
                        (0..SIZE.0).map(move |x| {
                            let o = (k as u32 * row * SIZE.1 + y * row + x * 4) as usize;
                            [data[o], data[o + 1], data[o + 2]]
                        })
                    })
                    .collect();
                // (in the world: fixed directions about the eyes' pitched
                // middle, read where the eye shows them now)
                let mut wpx = Vec::with_capacity(ww * wh);
                for i in 0..ww * wh {
                    let ax = (-0.5 + ((i % ww) as f32 + 0.5) / ww as f32) * WORLD;
                    let ay = (0.5 - ((i / ww) as f32 + 0.5) / wh as f32) * WORLD;
                    let d = pitch.rotate(axross_files_matrix::vr::angular::dir_of(
                        ax.to_radians(),
                        ay.to_radians(),
                    ));
                    let uv = eyes[k]
                        .uv_of_head_dir(head.orientation.conj().rotate(d))
                        .filter(|uv| (0.0..1.0).contains(&uv[0]) && (0.0..1.0).contains(&uv[1]));
                    wpx.push(match uv {
                        Some(uv) => {
                            let x = ((uv[0] * SIZE.0 as f32) as usize).min(SIZE.0 as usize - 1);
                            let y = ((uv[1] * SIZE.1 as f32) as usize).min(SIZE.1 as usize - 1);
                            px[y * SIZE.0 as usize + x]
                        }
                        None => [0; 3],
                    });
                }
                meters[k].push(&px);
                meters_world[k].push(&wpx);
            }
        }
        readback.unmap();
    }
    let c = [meters[0].reading().c[0], meters[1].reading().c[0]];
    let world = [
        meters_world[0].reading().c[0],
        meters_world[1].reading().c[0],
    ];
    Some(Run {
        c,
        world,
        engaged: guard.engaged,
    })
}

fn still(_: f32) -> Quat {
    Quat::IDENTITY
}

/// Looking about: 8 degrees each way 1.5 times a second (up to 75 degrees
/// a second).
fn looking(t: f32) -> Quat {
    Quat::yaw((t * 1.5 * std::f32::consts::TAU).sin() * 8f32.to_radians())
}

/// A steady turn, 45 degrees a second.
fn turning(t: f32) -> Quat {
    Quat::yaw((45.0 * t).to_radians())
}

/// The city in VR (with the panel before it) at each rate: never veiled -
/// the head still, looking about, turning steadily - and within the rule:
/// on the display with the head still, in the world with it looking about.
/// (The display's reading with the head moving is said, not held: the
/// head's own turn sweeps the city across the display, tests/vr_flash.rs.)
#[test]
fn the_city_in_vr_is_calm_and_unveiled_at_72_90_and_120_hz() {
    for fps in [72.0f32, 90.0, 120.0] {
        for (how, head) in [
            ("still", &still as &dyn Fn(f32) -> Quat),
            ("looking about", &looking),
            ("turning 45 deg/s", &turning),
        ] {
            let Some(r) = run_city(Scene::matrix(fps, 1.0, head)) else {
                return;
            };
            eprintln!(
                "city, {how}, at {fps} Hz: display C {:?}, world C {:?}, engaged {}",
                r.c, r.world, r.engaged
            );
            assert_eq!(r.engaged, 0, "{fps} {how}");
            match how {
                "still" => assert!(r.c[0] <= 6 && r.c[1] <= 6, "{fps} {how}: {:?}", r.c),
                "looking about" => assert!(
                    r.world[0] <= 6 && r.world[1] <= 6,
                    "{fps} {how}: {:?}",
                    r.world
                ),
                _ => {}
            }
        }
    }
}

/// The renderer's test picture flashing the whole view at 7.5 Hz in both
/// eyes, the head still: past the rule unguarded, caught by the guard on
/// the GPU's measure and held within it in both eyes as shown - at each
/// rate.
#[test]
fn a_strobe_in_vr_is_caught_on_the_gpu_at_72_90_and_120_hz() {
    let Some(raw) = run_city(Scene {
        strobe: true,
        guard: false,
        ..Scene::matrix(90.0, 1.2, &still)
    }) else {
        return;
    };
    eprintln!("strobe unguarded at 90 Hz: C {:?}", raw.c);
    assert!(
        raw.c[0] > 6 && raw.c[1] > 6,
        "the test flashes: {:?}",
        raw.c
    );
    for fps in [72.0f32, 90.0, 120.0] {
        let Some(r) = run_city(Scene {
            strobe: true,
            ..Scene::matrix(fps, 1.2, &still)
        }) else {
            return;
        };
        eprintln!(
            "strobe guarded at {fps} Hz: C {:?}, engaged {}",
            r.c, r.engaged
        );
        assert!(r.engaged > 0, "{fps}");
        assert!(r.c[0] <= 6 && r.c[1] <= 6, "{fps}: {:?}", r.c);
    }
}

/// Flights through the city ahead and down, the head still: at the
/// stick's speed with no vignette (the most a flight is without it), and
/// boosted - the most there is - with the vignette at its full (as the
/// comfort tab's is at that speed).
const FLY: f32 = 12.0;
const FLY_FAST: f32 = 48.0;

/// The designs (Datastream, Lightgrid; Matrix beside them) in VR, before
/// they are offered there: each at 72, 90 and 120 Hz, with the guard off and on, the head
/// still, looking about and turning, and flights through the city (the
/// stick's 12 m/s bare, the boosted 48 m/s with the vignette: the boost
/// needs it) - in full detail and in the low detail (a headset's
/// default). Held as the
/// city in Matrix is: within the rule on the display with the head still
/// and in the flight, in the world with the head looking about; never
/// veiled with the guard on. `AFM_VR_DESIGNS` narrows the run to one
/// design (CI: a step each).
#[test]
fn the_designs_in_vr_keep_the_rule_at_72_90_and_120_hz() {
    let only = std::env::var("AFM_VR_DESIGNS").ok();
    for design in [&theme::MATRIX, &theme::DATASTREAM, &theme::LIGHTGRID] {
        if only.as_deref().is_some_and(|o| o != design.key) {
            continue;
        }
        for low_detail in [false, true] {
            for fps in [72.0f32, 90.0, 120.0] {
                for (how, head, fly, vignette) in [
                    ("still", &still as &dyn Fn(f32) -> Quat, 0.0, 0.0),
                    ("looking about", &looking, 0.0, 0.0),
                    ("turning 45 deg/s", &turning, 0.0, 0.0),
                    ("flying through", &still, FLY, 0.0),
                    ("flying fast, vignette", &still, FLY_FAST, 1.0),
                ] {
                    // (the guard on: when it never engaged its veil was
                    // nought everywhere and the picture is the unguarded
                    // one - read once for both; else the unguarded is
                    // read too)
                    let on = run_city(Scene {
                        design,
                        low_detail,
                        fly,
                        vignette,
                        ..Scene::matrix(fps, 1.0, head)
                    });
                    let Some(on) = on else { return };
                    let off = if on.engaged == 0 {
                        None
                    } else {
                        run_city(Scene {
                            guard: false,
                            design,
                            low_detail,
                            fly,
                            vignette,
                            ..Scene::matrix(fps, 1.0, head)
                        })
                    };
                    for (guard, r) in [(true, Some(on)), (false, off)] {
                        let Some(r) = r else { continue };
                        eprintln!(
                            "{} {}at {fps} Hz, {how}, guard {}: display C {:?}, world C {:?}, engaged {}",
                            design.key,
                            if low_detail { "low detail " } else { "" },
                            if guard {
                                if r.engaged == 0 {
                                    "on (never engaged: as off)"
                                } else {
                                    "on"
                                }
                            } else {
                                "off"
                            },
                            r.c,
                            r.world,
                            r.engaged
                        );
                        let what = format!("{} {low_detail} {fps} {how} {guard}", design.key);
                        if guard {
                            assert_eq!(r.engaged, 0, "{what}");
                        }
                        match how {
                            "still" | "flying through" | "flying fast, vignette" => {
                                assert!(r.c[0] <= 6 && r.c[1] <= 6, "{what}: {:?}", r.c)
                            }
                            "looking about" => {
                                assert!(r.world[0] <= 6 && r.world[1] <= 6, "{what}: {:?}", r.world)
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }
}

/// The whole program in VR without a runtime: the window's core (its
/// islands walked and laid out on their threads, the search, the
/// inspector), the panel, the controllers' cuts, both eyes drawn and
/// guarded - the frames `--vr` draws, here into pictures of the test's
/// own, read back and held to the meter. A player's script: the biggest
/// island seen whole, a teleport, the inspector, a search, another
/// teleport - the head held still, so the display's reading is the
/// world's (the head's own sweep: the tests above). Nothing panics, every
/// frame is drawn and measured, the guard never veils, the display stays
/// within the rule.
#[test]
fn the_whole_program_in_vr_scripted_is_calm() {
    whole_program(90.0, &still, true);
}

/// The same at Monado's simulated headset's pace in CI (20 frames a
/// second), the head wobbling (its default movement) - said, the display's
/// reading not held (the head's own motion).
#[test]
#[ignore]
fn the_whole_program_in_vr_as_on_monado() {
    // (Monado 21's simulated headset: 102 x 102 an eye in the low detail,
    // an sRGB swapchain, 20 frames a second, its slow wobble - a few
    // degrees of yaw over half a minute, less of pitch; the guard on its
    // thread as in a headset. AFM_VR_SIZE: another size each way.)
    let side: u32 = std::env::var("AFM_VR_SIZE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(102);
    let wobble = |t: f32| {
        let pi = std::f32::consts::PI;
        Quat {
            x: (t / 8.0 * pi).sin() / 64.0,
            y: (t / 16.0 * pi).sin() / 16.0,
            z: 0.0,
            w: 1.0,
        }
        .normalized()
    };
    let fps: f32 = std::env::var("AFM_VR_FPS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20.0);
    // (AFM_VR_ROTATE=1: Monado's other simulated movement - a steady turn
    // about the vertical, a quarter radian a second)
    let rotate = |t: f32| Quat::yaw(t / 4.0);
    let head: &dyn Fn(f32) -> Quat = if std::env::var_os("AFM_VR_ROTATE").is_some() {
        &rotate
    } else {
        &wobble
    };
    whole_program_at(
        fps,
        head,
        false,
        (side, side),
        wgpu::TextureFormat::Rgba8UnormSrgb,
        Variant::threaded(),
        &axross_files_matrix::vr::run::SCRIPT,
    );
}

fn whole_program(fps: f32, head_turn: &dyn Fn(f32) -> Quat, hold_display: bool) {
    whole_program_at(
        fps,
        head_turn,
        hold_display,
        SIZE,
        wgpu::TextureFormat::Rgba8Unorm,
        Variant::default(),
        &axross_files_matrix::vr::run::SCRIPT,
    );
}

/// The script with the heights changed in the Settings tab - the window's
/// own Settings window's path, not the legend's or the keys' - and its
/// "each island its own scale" and "sizes by the space on the disk" boxes
/// ticked there (review 12, H-2: the Settings tab grew the buildings past
/// the eye, C 12 - 14 with the guard on). Held as the script is: the
/// guard never veils, the display within the rule.
#[test]
fn the_whole_program_in_vr_with_the_settings_tab_is_calm() {
    use axross_files_matrix::vr::run::SCRIPT;
    use axross_files_matrix::vr::world::Act;
    let mut script: Vec<(u64, Act)> = SCRIPT
        .iter()
        .map(|&(at, a)| {
            (
                at,
                if a == Act::Heights {
                    Act::HeightsViaSettings
                } else {
                    a
                },
            )
        })
        .collect();
    let end = script.last().unwrap().0;
    script.push((end + 50, Act::HeightsViaSettings));
    script.push((end + 100, Act::OwnScalesViaSettings));
    script.push((end + 150, Act::AllocatedViaSettings));
    whole_program_at(
        90.0,
        &still,
        true,
        SIZE,
        wgpu::TextureFormat::Rgba8Unorm,
        Variant::default(),
        &script,
    );
}

/// The script on the guard's production path (review 12, H-4): the guard
/// on its own thread behind its bounded queue, the measures read as they
/// come (a ring that may drop one), as in a headset - held as the script
/// is: never veiled, the display within the rule, the guard alive.
#[test]
fn the_whole_program_in_vr_on_the_guard_s_thread_is_calm() {
    whole_program_at(
        90.0,
        &still,
        true,
        SIZE,
        wgpu::TextureFormat::Rgba8Unorm,
        Variant::threaded(),
        &axross_files_matrix::vr::run::SCRIPT,
    );
}

/// The guard's thread gone mid-script, as a panic would end it (review
/// 12, H-4: it failed open - the picture unveiled for the rest of the
/// session, silently): the whole picture veiled from that frame, said, VR
/// asked to end - and the display within the rule throughout.
#[test]
fn a_guard_gone_veils_the_whole_picture_and_ends_vr() {
    whole_program_at(
        90.0,
        &still,
        true,
        SIZE,
        wgpu::TextureFormat::Rgba8Unorm,
        Variant {
            fail_guard_at: Some(300),
            ..Variant::threaded()
        },
        &axross_files_matrix::vr::run::SCRIPT,
    );
}

/// Tracking flickering in and out (review 12, H-3: a frame without a valid
/// pose was ended with no layers - the whole view blank, unspaced and
/// unmeasured): the last pose held - the position alone, or all of it -
/// every frame drawn and measured, the display within the rule.
#[test]
fn tracking_gaps_hold_the_last_pose_and_stay_calm() {
    whole_program_at(
        90.0,
        &still,
        true,
        SIZE,
        wgpu::TextureFormat::Rgba8Unorm,
        Variant {
            gaps: true,
            ..Variant::default()
        },
        &axross_files_matrix::vr::run::SCRIPT,
    );
}

/// The controllers do only what is asked (review 12, M-4 and L-7): a
/// teleport aimed and then the hands lost (focus taken by the system's
/// menu) is dropped, not taken; one aimed and let go over the panel is
/// dropped; the panel's button held as the ray leaves the panel is let go
/// there - and a teleport aimed and let go over the sea is one cut.
#[test]
fn the_controllers_do_only_what_is_asked() {
    use axross_files_matrix::math::Vec3;
    use axross_files_matrix::vr::input::{Hand, Hands};
    use axross_files_matrix::vr::run::{CitySource, start_options};
    use axross_files_matrix::vr::world::{Eyes, Headset};
    let Some((device, queue)) = gpu() else { return };
    let scratch = axross_files_matrix::testdir::Scratch::new("vr-controllers");
    let dt = 1.0 / 90.0;
    let mut opts = start_options(&CitySource::Synthetic(200));
    opts.config_dir = Some(scratch.path().join("config"));
    opts.cache_dir = Some(scratch.path().join("cache"));
    opts.use_cache = false;
    opts.step = Some(dt);
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut w = Headset::new(&device, &queue, format, false, opts, true);
    let size = (64u32, 64u32);
    let targets: Vec<wgpu::Texture> = (0..2)
        .map(|_| {
            texture(
                &device,
                size,
                format,
                wgpu::TextureUsages::RENDER_ATTACHMENT,
            )
        })
        .collect();
    let views: Vec<wgpu::TextureView> = targets
        .iter()
        .map(|t| t.create_view(&wgpu::TextureViewDescriptor::default()))
        .collect();
    let eyes_v = typical_eyes(0.0);
    let head = Pose {
        orientation: Quat::IDENTITY,
        position: vec3(0.0, 1.6, 0.0),
    };
    let eyes = Eyes {
        head,
        stage: [-0.032f32, 0.032].map(|dx| Pose {
            orientation: Quat::IDENTITY,
            position: head.point(vec3(dx, 0.0, 0.0)),
        }),
        fov: [eyes_v[0].fov, eyes_v[1].fov],
    };
    // (the right hand pointing from beside the head towards `to`)
    let hand_at = |to: Vec3, stick: f32, select: f32| {
        let from = vec3(0.2, 1.3, -0.2);
        let d = (to - from).normalized();
        let o = Quat::yaw((-d.x).atan2(-d.z)).mul(Quat::from_axis_angle(
            vec3(1.0, 0.0, 0.0),
            d.y.clamp(-1.0, 1.0).asin(),
        ));
        let mut h = Hands::default();
        h.hand[1] = Hand {
            aim: Some(Pose {
                orientation: o,
                position: from,
            }),
            select,
            stick: [0.0, stick],
            ..Hand::default()
        };
        h
    };
    let sea = vec3(0.0, -10.0, -8.0);
    let frame = |w: &mut Headset, hands: &Hands| -> bool {
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let d = w.frame(
            &device,
            &queue,
            &mut enc,
            dt,
            &eyes,
            hands,
            [&views[0], &views[1]],
            [size, size],
        );
        queue.submit([enc.finish()]);
        d.moved.cut
    };
    // (settled: the island standing, the first view's cut taken, the
    // panel hidden)
    w.panel_wanted = false;
    let t0 = std::time::Instant::now();
    while w.standing() == 0 {
        assert!(t0.elapsed().as_secs() < 120, "no island stood");
        frame(&mut w, &Hands::default());
    }
    for _ in 0..120 {
        frame(&mut w, &Hands::default());
    }
    let cuts = |w: &mut Headset, hands: &Hands, n: usize| -> usize {
        (0..n).filter(|_| frame(w, hands)).count()
    };
    // aimed, then the hands lost (focus gone): no teleport
    assert_eq!(cuts(&mut w, &hand_at(sea, 1.0, 0.0), 20), 0);
    assert_eq!(
        cuts(&mut w, &Hands::default(), 120),
        0,
        "focus lost: dropped"
    );
    // aimed and let go over the sea: one cut
    cuts(&mut w, &hand_at(sea, 1.0, 0.0), 20);
    let let_go = cuts(&mut w, &hand_at(sea, 0.0, 0.0), 120);
    assert_eq!(let_go, 1, "a teleport let go: one cut");
    // the panel shown before the head; aimed at the sea, then let go over
    // the panel: no teleport
    w.panel_wanted = true;
    for _ in 0..90 {
        frame(&mut w, &Hands::default());
    }
    let q = w.panel_quad.expect("the panel placed");
    assert_eq!(cuts(&mut w, &hand_at(sea, 1.0, 0.0), 20), 0);
    assert_eq!(cuts(&mut w, &hand_at(q.center, 1.0, 0.0), 10), 0);
    assert_eq!(
        cuts(&mut w, &hand_at(q.center, 0.0, 0.0), 120),
        0,
        "let go over the panel"
    );
    // the trigger held on the panel, the ray leaving it: the button let go
    cuts(&mut w, &hand_at(q.center, 0.0, 1.0), 5);
    assert!(w.panel_button_down());
    cuts(&mut w, &hand_at(sea, 0.0, 1.0), 2);
    assert!(!w.panel_button_down(), "let go as the ray left");
}

/// The player walking about (review 12 confirmation, L-1): the head
/// swaying 0.3 m each way twice in four seconds (up to 0.94 m/s) through
/// the script - near buildings' lit edges shifting by parallax, which the
/// head's turn does not tell. Within the rule; the guard's engagements
/// said (were 35, 284 frames veiled).
#[test]
fn walking_about_is_calm() {
    whole_program_at(
        90.0,
        &still,
        true,
        SIZE,
        wgpu::TextureFormat::Rgba8Unorm,
        Variant {
            walk: Some((0.3, 0.5)),
            ..Variant::default()
        },
        &axross_files_matrix::vr::run::SCRIPT,
    );
}

/// A search typed key by key, 4.5 keys a second (review 12 confirmation,
/// L-4: each key replaced the search and every pillar of light went out
/// at once, coming back as hits were found - unguarded C 4 / 6, 284
/// engagements): the pillars change at most twice a second, a new
/// search's only once it has found something. Within the rule.
#[test]
fn typing_a_search_is_calm() {
    whole_program_at(
        90.0,
        &still,
        true,
        SIZE,
        wgpu::TextureFormat::Rgba8Unorm,
        Variant {
            typing: true,
            ..Variant::default()
        },
        &axross_files_matrix::vr::run::SCRIPT,
    );
}

/// The guard's thread slow - each measure taking 0.25 s, longer than a
/// frame here - for 120 frames of the script (review 12 confirmation,
/// L-3): behind at once, the whole picture veiled, well again after it
/// has kept up for a second; the display within the rule throughout.
#[test]
fn a_guard_behind_veils_the_whole_picture_until_it_keeps_up() {
    whole_program_at(
        90.0,
        &still,
        true,
        SIZE,
        wgpu::TextureFormat::Rgba8Unorm,
        Variant {
            slow_guard: Some((300, 420, std::time::Duration::from_millis(250))),
            ..Variant::threaded()
        },
        &axross_files_matrix::vr::run::SCRIPT,
    );
}

/// The guard's thread caught in a loop (review 12 confirmation, L-2):
/// behind at once (the whole picture veiled), taken as gone after
/// [`HUNG_AFTER`] - VR asked to end - and the program's exit not held up
/// by it.
#[test]
fn a_hung_guard_ends_vr_and_never_holds_up_the_exit() {
    whole_program_at(
        90.0,
        &still,
        true,
        SIZE,
        wgpu::TextureFormat::Rgba8Unorm,
        Variant {
            hang_guard_at: Some(300),
            ..Variant::threaded()
        },
        &axross_files_matrix::vr::run::SCRIPT,
    );
}

/// How a whole-program run differs from a headset's usual one.
#[derive(Clone, Copy, Debug, Default)]
struct Variant {
    /// The guard on its own thread (behind its bounded queue, the measures
    /// read as they come), as in a headset; else in line, each frame
    /// waited for.
    threaded: bool,
    /// The guard's thread failed at this frame of the script.
    fail_guard_at: Option<usize>,
    /// Tracking flickering: some frames' position, or all of the pose, not
    /// valid ([`TrackingHold`]).
    gaps: bool,
    /// The player walking about: the head swaying sideways this far (m)
    /// this often (Hz).
    walk: Option<(f32, f32)>,
    /// The guard's thread slowed (each measure taking this long) over
    /// these frames of the script.
    slow_guard: Option<(usize, usize, std::time::Duration)>,
    /// The guard's thread caught in a loop from this frame of the script.
    hang_guard_at: Option<usize>,
    /// A search typed key by key: from frame 300 of the script, every 20
    /// frames (4.5 keys a second), 14 keys - each one a new search.
    typing: bool,
}

impl Variant {
    fn threaded() -> Variant {
        Variant {
            threaded: true,
            ..Variant::default()
        }
    }
}

/// The whole program's script at `fps`, each eye `size` in `format`, the
/// guard in line (`sync`) or on its thread as in a headset.
fn whole_program_at(
    fps: f32,
    head_turn: &dyn Fn(f32) -> Quat,
    hold_display: bool,
    size: (u32, u32),
    format: wgpu::TextureFormat,
    variant: Variant,
    script: &[(u64, axross_files_matrix::vr::world::Act)],
) {
    let sync = !variant.threaded;
    let unveiled = std::env::var("AFM_VR_UNVEILED").is_ok_and(|v| v == "1");
    // (bisecting: AFM_VR_PITCH, AFM_VR_STILL=1 the head held, AFM_VR_ACTS=0
    // no script, AFM_VR_NOPANEL=1 the panel hidden)
    let pitch_down: f32 = std::env::var("AFM_VR_PITCH")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.2);
    let still_head = std::env::var("AFM_VR_STILL").is_ok_and(|v| v == "1");
    let acts = std::env::var("AFM_VR_ACTS").map_or(true, |v| v != "0");
    let no_panel = std::env::var("AFM_VR_NOPANEL").is_ok_and(|v| v == "1");
    let skip: Vec<String> = std::env::var("AFM_VR_SKIP")
        .map(|v| v.split(',').map(String::from).collect())
        .unwrap_or_default();
    let head_y: f32 = std::env::var("AFM_VR_HEAD_Y")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.6);
    use axross_files_matrix::vr::input::Hands;
    use axross_files_matrix::vr::run::start_options;
    use axross_files_matrix::vr::world::{Eyes, GuardHealth, Headset, TrackingHold};
    let Some((device, queue)) = gpu() else { return };
    let scratch = axross_files_matrix::testdir::Scratch::new("vr-whole");
    let dt = 1.0 / fps;
    let mut opts = start_options(&axross_files_matrix::vr::run::CitySource::Synthetic(3000));
    opts.config_dir = Some(scratch.path().join("config"));
    opts.cache_dir = Some(scratch.path().join("cache"));
    opts.use_cache = false;
    // (AFM_VR_WALL=1: the App on the wall clock, as in a headset)
    if std::env::var_os("AFM_VR_WALL").is_none() {
        opts.step = Some(dt);
    }
    let mut w = Headset::new(&device, &queue, format, false, opts, sync);
    w.test_unveiled = unveiled;
    // (AFM_VR_FOV=45: Monado's simulated headset - 45 degrees each way)
    let eyes_v: [EyeView; 2] = match std::env::var("AFM_VR_FOV")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
    {
        Some(deg) => {
            let r = deg.to_radians();
            let f = Fov {
                left: -r,
                right: r,
                up: r,
                down: -r,
            };
            [0, 1].map(|_| EyeView {
                fov: f,
                in_head: Quat::IDENTITY,
            })
        }
        None => typical_eyes(0.0),
    };
    let targets: Vec<wgpu::Texture> = (0..2)
        .map(|_| {
            texture(
                &device,
                size,
                format,
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            )
        })
        .collect();
    let views: Vec<wgpu::TextureView> = targets
        .iter()
        .map(|t| t.create_view(&wgpu::TextureViewDescriptor::default()))
        .collect();
    let row = (size.0 * 4).div_ceil(256) * 256;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("afm vr whole read"),
        size: (row * size.1 * 2) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let [l, rr, _, _] = eyes_v[0].fov.tangents();
    let px_per_deg = size.0 as f32 / (rr - l) * std::f32::consts::PI / 180.0;
    let field = (10.0 * px_per_deg).round() as usize;
    let mut meters = [0, 1].map(|_| {
        m11::M11::with_field_stride(
            size.0 as usize,
            size.1 as usize,
            fps,
            false,
            field,
            field,
            (field / 4).max(1),
            (field / 4).max(1),
        )
    });
    let eyes_at = |t: f32| {
        let pitch = Quat::from_axis_angle(vec3(1.0, 0.0, 0.0), -pitch_down);
        let turn = if still_head {
            Quat::IDENTITY
        } else {
            head_turn(t)
        };
        let bob = if still_head { 0.0 } else { 1.0 };
        let walk = variant.walk.map_or(0.0, |(amp, hz)| {
            amp * (t * hz * std::f32::consts::TAU).sin()
        });
        // (the head's height over the floor: 1.6 m; a runtime may put it
        // elsewhere - AFM_VR_HEAD_Y - and Monado's simulated headset bobs
        // it by 5 cm every 4 s and sways it 10 cm every 8 s)
        let pi = std::f32::consts::PI;
        let head = Pose {
            orientation: turn.mul(pitch),
            position: vec3(
                ((t / 4.0 * pi).sin() * 0.1 - 0.05) * bob + walk,
                head_y + (t / 2.0 * pi).sin() * 0.05 * bob,
                0.0,
            ),
        };
        let stage = [0, 1].map(|k| Pose {
            orientation: head.orientation.mul(eyes_v[k].in_head),
            position: head.point(vec3(if k == 0 { -0.032 } else { 0.032 }, 0.0, 0.0)),
        });
        Eyes {
            head,
            stage,
            fov: [eyes_v[0].fov, eyes_v[1].fov],
        }
    };
    let hands = Hands::default();
    let t0 = std::time::Instant::now();
    let mut n = 0usize;
    // (tracking's gaps: of every 11 frames, the position not valid in two,
    // the whole pose in two - one alone, two together - the rest valid)
    let tracking = std::cell::RefCell::new(TrackingHold::default());
    let valid = |n: usize| -> (bool, bool) {
        if !variant.gaps {
            return (true, true);
        }
        match n % 11 {
            2 | 7 => (true, false),
            4 | 8 | 9 => (false, false),
            _ => (true, true),
        }
    };
    let frame = |w: &mut Headset, n: usize, metered: Option<&mut [m11::M11; 2]>| {
        let t = n as f32 * dt;
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let (o, p) = valid(n);
        let mut now = eyes_at(t);
        if !o {
            // (what a runtime hands over with no valid orientation: not to
            // be trusted - here, nonsense)
            now.head.orientation = Quat::from_axis_angle(vec3(0.0, 1.0, 0.0), 2.0);
            now.stage[0].orientation = now.head.orientation;
            now.stage[1].orientation = now.head.orientation;
        }
        if !p {
            now.head.position = vec3(f32::NAN, 0.0, 0.0);
        }
        let eyes = tracking
            .borrow_mut()
            .take(now, o, p)
            .expect("a valid pose was seen first");
        let d = w.frame(
            &device,
            &queue,
            &mut enc,
            dt,
            &eyes,
            &hands,
            [&views[0], &views[1]],
            [size, size],
        );
        if let Some(meters) = metered {
            for (k, target) in targets.iter().enumerate() {
                enc.copy_texture_to_buffer(
                    target.as_image_copy(),
                    wgpu::TexelCopyBufferInfo {
                        buffer: &readback,
                        layout: wgpu::TexelCopyBufferLayout {
                            offset: (k as u32 * row * size.1) as u64,
                            bytes_per_row: Some(row),
                            rows_per_image: Some(size.1),
                        },
                    },
                    target.size(),
                );
            }
            queue.submit([enc.finish()]);
            readback.map_async(wgpu::MapMode::Read, .., |_| {});
            let _ = device.poll(wgpu::PollType::wait_indefinitely());
            {
                let data = readback.get_mapped_range(..).expect("mapped");
                for (k, meter) in meters.iter_mut().enumerate() {
                    let px: Vec<[u8; 3]> = (0..size.1)
                        .flat_map(|y| {
                            let data = &data;
                            (0..size.0).map(move |x| {
                                let o = (k as u32 * row * size.1 + y * row + x * 4) as usize;
                                [data[o], data[o + 1], data[o + 2]]
                            })
                        })
                        .collect();
                    if k == 0
                        && let Ok(dir) = std::env::var("AFM_VR_DUMP")
                        && {
                            let from: usize = std::env::var("AFM_VR_DUMP_FROM")
                                .ok()
                                .and_then(|v| v.parse().ok())
                                .unwrap_or(200);
                            let all = std::env::var_os("AFM_VR_DUMP_ALL").is_some();
                            all || (from..from + 16).contains(&n)
                        }
                    {
                        let mut img = image::RgbImage::new(size.0, size.1);
                        for (j, p) in px.iter().enumerate() {
                            img.put_pixel(j as u32 % size.0, j as u32 / size.0, image::Rgb(*p));
                        }
                        let k = if std::env::var_os("AFM_VR_DUMP_ALL").is_some() {
                            1
                        } else {
                            4
                        };
                        let big = image::imageops::resize(
                            &img,
                            size.0 * k,
                            size.1 * k,
                            image::imageops::FilterType::Nearest,
                        );
                        let _ = big.save(format!("{dir}/f{n:03}.png"));
                    }
                    meter.push(&px);
                }
            }
            readback.unmap();
        } else {
            queue.submit([enc.finish()]);
        }
        d
    };
    // the island walked and laid out on the App's threads
    while w.standing() == 0 {
        assert!(t0.elapsed().as_secs() < 120, "no island stood");
        frame(&mut w, n, None);
        n += 1;
    }
    // the world placed in sight (the first cut), then settled
    for _ in 0..60 {
        frame(&mut w, n, None);
        n += 1;
    }
    let from = n;
    let mut step = 0;
    let mut cuts = 0;
    let mut last_act = None;
    let mut engaged_said = 0;
    let mut healths: Vec<GuardHealth> = Vec::new();
    let tail: u64 = std::env::var("AFM_VR_TAIL")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(90);
    let total = (script.last().unwrap().0 + tail) as usize;
    for i in 0..total {
        while let Some(&(at, act)) = script.get(step)
            && i as u64 >= at
        {
            if acts && !skip.contains(&format!("{act:?}")) {
                w.act(act);
                last_act = Some((i, act));
            }
            step += 1;
        }
        if no_panel {
            w.panel_wanted = false;
        }
        if variant.fail_guard_at == Some(i) {
            w.test_fail_guard();
        }
        if let Some((a, b, slow)) = variant.slow_guard {
            if i == a {
                w.test_slow_guard(slow, false);
            }
            if i == b {
                w.test_slow_guard(std::time::Duration::ZERO, false);
            }
        }
        if variant.typing && i >= 300 && (i - 300) % 20 == 0 && (i - 300) / 20 < 14 {
            let q = if (i - 300) / 20 % 2 == 0 { "a" } else { "b" };
            w.desk.query = q.into();
            w.app.run_search(q);
        }
        if variant.hang_guard_at == Some(i) {
            w.test_slow_guard(std::time::Duration::ZERO, true);
        }
        healths.push(w.health);
        let before = w.engaged();
        let drawn_before = w.panel.drawn;
        let d = frame(&mut w, from + i, Some(&mut meters));
        if std::env::var_os("AFM_VR_STATE").is_some() && (320..372).contains(&i) {
            eprintln!(
                "state {i}: tab {:?} colours {:?} heights {:?} hw {} panel drawn {} legend_open {} scale {:?}",
                w.desk.tab,
                w.app.color_mode(),
                w.app.size_mode(),
                w.app.hardware_in_view(),
                w.panel.drawn - drawn_before,
                w.app.legend_open,
                w.app.scale_words()
            );
        }
        if d.moved.cut {
            eprintln!("cut at frame {i}, last act {last_act:?}");
        }
        if w.engaged() > before && engaged_said < 40 {
            engaged_said += 1;
            eprintln!(
                "engaged at frame {i} (+{}), last act {last_act:?}, cut {}",
                w.engaged() - before,
                d.moved.cut
            );
        }
        if d.moved.cut {
            cuts += 1;
        }
        if std::env::var_os("AFM_VR_WHERE").is_some() && (d.moved.cut || i % 40 == 0) {
            // (where the eye is, and the nearest search hit's pillar)
            let eye = w
                .loco
                .rig
                .point(eyes_at((from + i) as f32 / fps).head.position);
            let near = w.app.search.as_ref().and_then(|s| {
                s.hits
                    .iter()
                    .take(400)
                    .filter_map(|&(k, n)| w.app.node_box(k, n))
                    .map(|b| {
                        let c = b.center();
                        let half = ((b.max.x - b.min.x).min(b.max.z - b.min.z) * 0.6)
                            .clamp(1.5, 14.0)
                            * 0.5;
                        let dx = (eye.x - c.x).abs() - half;
                        let dz = (eye.z - c.z).abs() - half;
                        (dx.max(dz), b.max.y)
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0))
            });
            eprintln!(
                "frame {i}: cut {}, eye {eye:?}, nearest pillar edge {near:?}",
                d.moved.cut
            );
        }
    }
    let c = [meters[0].reading().c[0], meters[1].reading().c[0]];
    eprintln!(
        "readings: left {:?}, right {:?} (frames from {from})",
        meters[0].reading(),
        meters[1].reading()
    );
    eprintln!(
        "whole program at {fps} Hz, {} x {} an eye{}: {} frames, measured {}, cuts {cuts}, veiled frames {}, engaged {}, display C {c:?}, selected {:?}, tab {:?}, search hits {}",
        size.0,
        size.1,
        if unveiled { ", unveiled" } else { "" },
        total,
        w.measured,
        w.veiled_frames,
        w.engaged(),
        w.app.selected,
        w.desk.tab,
        w.app.search.as_ref().map_or(0, |s| s.hits.len())
    );
    assert_eq!(step, script.len());
    eprintln!(
        "guard: {:?}, merged {}, unmeasured {}, veiled whole {}, poses held {}",
        w.health,
        w.merged(),
        w.unmeasured,
        w.veiled_whole,
        tracking.borrow().held
    );
    if sync {
        assert!(w.measured as usize >= n + total - 2);
    }
    if let Some((a, b, _)) = variant.slow_guard {
        // behind soon after it slowed, veiled whole, well again a second or
        // so after it kept up
        let first = healths.iter().position(|h| *h == GuardHealth::Behind);
        eprintln!("guard slowed at {a}, as before at {b}: first behind at {first:?}");
        assert!(first.is_some_and(|f| f >= a && f < a + 30), "{first:?}");
        assert!(w.veiled_whole > 0);
        assert!(healths[a..].iter().all(|h| *h != GuardHealth::Dead));
        assert_eq!(w.health, GuardHealth::Well, "well again");
        let last = healths.iter().rposition(|h| *h == GuardHealth::Behind);
        assert!(last.is_some_and(|l| l >= b && l < b + 200), "{last:?}");
    }
    if let Some(at) = variant.hang_guard_at {
        // behind at once, gone (taken as dead) after HUNG_AFTER, VR asked
        // to end; the program's exit never waits on it
        let behind = healths.iter().position(|h| *h == GuardHealth::Behind);
        let dead = healths.iter().position(|h| *h == GuardHealth::Dead);
        eprintln!("guard hung at {at}: behind at {behind:?}, dead at {dead:?}");
        assert!(behind.is_some_and(|f| f >= at && f < at + 30), "{behind:?}");
        let after = (axross_files_matrix::vr::world::HUNG_AFTER * fps) as usize;
        assert!(
            dead.is_some_and(|d| d > at + after - 30 && d < at + after + 60),
            "{dead:?}"
        );
        assert!(w.desk.leave, "VR asked to end");
        let t = std::time::Instant::now();
        drop(w);
        assert!(
            t.elapsed() < std::time::Duration::from_millis(2500),
            "the exit waited {:?}",
            t.elapsed()
        );
        if hold_display {
            assert!(c[0] <= 6 && c[1] <= 6, "{c:?}");
        }
        return;
    }
    if let Some(at) = variant.fail_guard_at {
        assert_eq!(w.health, GuardHealth::Dead, "the guard's end noticed");
        assert!(w.desk.leave, "VR asked to end");
        assert!(
            w.veiled_whole as usize >= total - at - 1,
            "veiled whole from then on: {}",
            w.veiled_whole
        );
    } else {
        assert_ne!(w.health, GuardHealth::Dead);
    }
    if variant.gaps {
        assert!(tracking.borrow().held > 0, "poses held");
    }
    if acts && skip.is_empty() {
        use axross_files_matrix::city::ColorMode;
        use axross_files_matrix::layout::SizeMode;
        // (each move a cut: the island, two teleports, the next hit, Home,
        // the spot, the map, the world from above, the framing)
        assert!(cuts >= 8, "every move a cut: {cuts}");
        assert!(w.app.selected.is_some(), "the inspector's choice");
        assert!(w.app.search.is_some());
        assert_ne!(w.app.size_mode(), SizeMode::Skyline, "the heights changed");
        assert_eq!(w.app.color_mode(), ColorMode::Access, "the colours changed");
        assert!(w.app.settings.bookmarks[0].is_some(), "spot 1 saved");
        assert_eq!(w.app.teleport_filter, "a", "the Teleport menu's filter");
        assert!(w.app.settings.bloom, "bloom off and on again");
    }
    if variant.walk.is_none() && !variant.typing {
        assert_eq!(w.engaged(), 0, "never veiled");
    }
    if hold_display {
        assert!(c[0] <= 6 && c[1] <= 6, "{c:?}");
    }
}

/// A stereo frame's cost on this machine's GPU (lavapipe in the tests: a
/// proxy, docs/FLASH_SAFETY.md and README "VR"): the whole program's frame
/// at a few sizes an eye, full and low detail, each frame waited for.
/// Said, not held (`cargo test --features vr --test vr_gpu -- --ignored
/// frame_times`).
#[test]
#[ignore]
fn vr_frame_times() {
    use axross_files_matrix::vr::input::Hands;
    use axross_files_matrix::vr::run::{CitySource, start_options};
    use axross_files_matrix::vr::world::{Eyes, Headset};
    let Some((device, queue)) = gpu() else { return };
    let scratch = axross_files_matrix::testdir::Scratch::new("vr-times");
    let files: usize = std::env::var("AFM_VR_FILES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20_000);
    let mut opts = start_options(&CitySource::Synthetic(files));
    opts.config_dir = Some(scratch.path().join("config"));
    opts.cache_dir = Some(scratch.path().join("cache"));
    opts.use_cache = false;
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut w = Headset::new(&device, &queue, format, true, opts, false);
    let eyes_v: [EyeView; 2] = typical_eyes(0.0);
    let eyes = |t: f32| {
        let head = Pose {
            orientation: looking(t).mul(Quat::from_axis_angle(vec3(1.0, 0.0, 0.0), -0.2)),
            position: vec3(0.0, 1.6, 0.0),
        };
        Eyes {
            head,
            stage: [0, 1].map(|k| Pose {
                orientation: head.orientation.mul(eyes_v[k].in_head),
                position: head.point(vec3(if k == 0 { -0.032 } else { 0.032 }, 0.0, 0.0)),
            }),
            fov: [eyes_v[0].fov, eyes_v[1].fov],
        }
    };
    let hands = Hands::default();
    let mut t = 0.0f32;
    let mut run = |w: &mut Headset, size: (u32, u32), frames: usize| -> (f64, f64) {
        let tex: Vec<wgpu::Texture> = (0..2)
            .map(|_| {
                texture(
                    &device,
                    size,
                    format,
                    wgpu::TextureUsages::RENDER_ATTACHMENT,
                )
            })
            .collect();
        let v: Vec<wgpu::TextureView> = tex
            .iter()
            .map(|t| t.create_view(&wgpu::TextureViewDescriptor::default()))
            .collect();
        let mut cpu = Vec::new();
        let mut all = Vec::new();
        let mut parts: Vec<[f32; 4]> = Vec::new();
        for i in 0..frames + 10 {
            t += 1.0 / 90.0;
            let s = std::time::Instant::now();
            let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
            w.frame(
                &device,
                &queue,
                &mut enc,
                1.0 / 90.0,
                &eyes(t),
                &hands,
                [&v[0], &v[1]],
                [size, size],
            );
            let c = s.elapsed().as_secs_f64() * 1000.0;
            queue.submit([enc.finish()]);
            let _ = device.poll(wgpu::PollType::wait_indefinitely());
            if i >= 10 {
                cpu.push(c);
                all.push(s.elapsed().as_secs_f64() * 1000.0);
                let p = w.parts;
                parts.push([p.app, p.choose, p.panel, p.eyes]);
            }
        }
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
        let n = parts.len().max(1) as f32;
        let mut sum = [0.0f32; 4];
        for p in &parts {
            for k in 0..4 {
                sum[k] += p[k] / n;
            }
        }
        if frames > 1 {
            eprintln!(
                "  parts (ms): the App {:.1}, the city chosen {:.1}, the panel {:.1}, the eyes encoded {:.1}",
                sum[0], sum[1], sum[2], sum[3]
            );
        }
        (mean(&cpu), mean(&all))
    };
    let t0 = std::time::Instant::now();
    while w.standing() == 0 && t0.elapsed().as_secs() < 120 {
        run(&mut w, (64, 64), 1);
    }
    for _ in 0..40 {
        run(&mut w, (64, 64), 1);
    }
    for low in [true, false] {
        w.low_detail = low;
        for side in [256u32, 512, 768] {
            let (cpu, all) = run(&mut w, (side, side), 20);
            eprintln!(
                "vr frame, {files} files, {side} x {side} an eye, {}: {cpu:.1} ms on the frames' thread, {all:.1} ms drawn",
                if low {
                    "low detail"
                } else {
                    "full detail (4x MSAA)"
                }
            );
        }
    }
}

/// Smooth flight's speeds (ignored: a measure, `AFM_VR_FLY=m/s`,
/// `AFM_VR_VIGNETTE=0..1`, `AFM_VR_DESIGNS=key`).
#[test]
#[ignore]
fn vr_flight_speeds() {
    let speed: f32 = std::env::var("AFM_VR_FLY")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(25.0);
    let vignette: f32 = std::env::var("AFM_VR_VIGNETTE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0);
    let only = std::env::var("AFM_VR_DESIGNS").ok();
    for design in [&theme::MATRIX, &theme::DATASTREAM, &theme::LIGHTGRID] {
        if only.as_deref().is_some_and(|o| o != design.key) {
            continue;
        }
        for fps in [72.0f32, 90.0, 120.0] {
            let Some(r) = run_city(Scene {
                design,
                fly: speed,
                vignette,
                guard: false,
                ..Scene::matrix(fps, 1.0, &still)
            }) else {
                return;
            };
            eprintln!(
                "flight {} at {speed} m/s, vignette {vignette}, {fps} Hz: display C {:?}, world C {:?}",
                design.key, r.c, r.world
            );
        }
    }
}

/// Vivid motion in VR, measured as the designs are (ignored: a measure;
/// VR does not offer it - docs/FLASH_SAFETY.md, "In VR"): each design at
/// 72, 90 and 120 Hz, the head looking about and turning, the flights.
#[test]
#[ignore]
fn vivid_motion_in_vr() {
    for design in [&theme::MATRIX, &theme::DATASTREAM, &theme::LIGHTGRID] {
        for fps in [72.0f32, 90.0, 120.0] {
            for (how, head, fly, vignette) in [
                ("still", &still as &dyn Fn(f32) -> Quat, 0.0, 0.0),
                ("looking about", &looking, 0.0, 0.0),
                ("turning 45 deg/s", &turning, 0.0, 0.0),
                ("flying through", &still, FLY, 0.0),
                ("flying fast, vignette", &still, FLY_FAST, 1.0),
            ] {
                let Some(r) = run_city(Scene {
                    guard: false,
                    design,
                    fly,
                    vignette,
                    vivid: true,
                    ..Scene::matrix(fps, 1.0, head)
                }) else {
                    return;
                };
                eprintln!(
                    "vivid {} at {fps} Hz, {how}: display C {:?}, world C {:?}",
                    design.key, r.c, r.world
                );
            }
        }
    }
}

/// The window's tools in VR that act beyond the city: a folder added in
/// the Sources, something shown in the PC's file manager (the desktop's,
/// logged here instead of started), vivid motion confirmed - the window's
/// setting kept, VR still drawing the calm look - and the Teleport,
/// Sources and Settings tabs with the window's windows in the panel; the
/// network untouched; held to the meter and the guard.
#[test]
fn the_window_s_tools_in_vr() {
    use axross_files_matrix::vr::input::Hands;
    use axross_files_matrix::vr::run::{CitySource, start_options};
    use axross_files_matrix::vr::world::{Act, Eyes, Headset};
    let Some((device, queue)) = gpu() else { return };
    let scratch = axross_files_matrix::testdir::Scratch::new("vr-tools");
    let a = scratch.path().join("first");
    let b = scratch.path().join("second");
    for (d, n) in [(&a, 40), (&b, 25)] {
        std::fs::create_dir_all(d.join("sub")).unwrap();
        for k in 0..n {
            std::fs::write(
                d.join("sub").join(format!("f{k}.txt")),
                vec![b'x'; 100 * k + 1],
            )
            .unwrap();
        }
    }
    let log = Arc::new(std::sync::Mutex::new(Vec::new()));
    let fps = 90.0f32;
    let dt = 1.0 / fps;
    let mut opts = start_options(&CitySource::Folders(vec![a.clone()]));
    opts.config_dir = Some(scratch.path().join("config"));
    opts.cache_dir = Some(scratch.path().join("cache"));
    opts.use_cache = false;
    opts.step = Some(dt);
    opts.hardware = false;
    opts.launch_log = Some(log.clone());
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut w = Headset::new(&device, &queue, format, false, opts, true);
    w.script_folder = Some(b.clone());
    let eyes_v: [EyeView; 2] = typical_eyes(0.0);
    let head = Pose {
        orientation: Quat::from_axis_angle(vec3(1.0, 0.0, 0.0), -0.2),
        position: vec3(0.0, 1.6, 0.0),
    };
    let eyes = Eyes {
        head,
        stage: [0, 1].map(|k| Pose {
            orientation: head.orientation.mul(eyes_v[k].in_head),
            position: head.point(vec3(if k == 0 { -0.032 } else { 0.032 }, 0.0, 0.0)),
        }),
        fov: [eyes_v[0].fov, eyes_v[1].fov],
    };
    let targets: Vec<wgpu::Texture> = (0..2)
        .map(|_| {
            texture(
                &device,
                SIZE,
                format,
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            )
        })
        .collect();
    let views: Vec<wgpu::TextureView> = targets
        .iter()
        .map(|t| t.create_view(&wgpu::TextureViewDescriptor::default()))
        .collect();
    let row = (SIZE.0 * 4).div_ceil(256) * 256;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("afm vr tools read"),
        size: (row * SIZE.1 * 2) as u64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let [l, rr, _, _] = eyes_v[0].fov.tangents();
    let px_per_deg = SIZE.0 as f32 / (rr - l) * std::f32::consts::PI / 180.0;
    let field = (10.0 * px_per_deg).round() as usize;
    let mut meters = [0, 1].map(|_| {
        m11::M11::with_field_stride(
            SIZE.0 as usize,
            SIZE.1 as usize,
            fps,
            false,
            field,
            field,
            (field / 4).max(1),
            (field / 4).max(1),
        )
    });
    let hands = Hands::default();
    let run = |w: &mut Headset, metered: bool, meters: &mut [m11::M11; 2]| {
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        w.frame(
            &device,
            &queue,
            &mut enc,
            dt,
            &eyes,
            &hands,
            [&views[0], &views[1]],
            [SIZE, SIZE],
        );
        if metered {
            for (k, t) in targets.iter().enumerate() {
                enc.copy_texture_to_buffer(
                    t.as_image_copy(),
                    wgpu::TexelCopyBufferInfo {
                        buffer: &readback,
                        layout: wgpu::TexelCopyBufferLayout {
                            offset: (k as u32 * row * SIZE.1) as u64,
                            bytes_per_row: Some(row),
                            rows_per_image: Some(SIZE.1),
                        },
                    },
                    t.size(),
                );
            }
        }
        queue.submit([enc.finish()]);
        if metered {
            readback.map_async(wgpu::MapMode::Read, .., |_| {});
            let _ = device.poll(wgpu::PollType::wait_indefinitely());
            {
                let data = readback.get_mapped_range(..).expect("mapped");
                for (k, m) in meters.iter_mut().enumerate() {
                    let px: Vec<[u8; 3]> = (0..SIZE.1)
                        .flat_map(|y| {
                            let data = &data;
                            (0..SIZE.0).map(move |x| {
                                let o = (k as u32 * row * SIZE.1 + y * row + x * 4) as usize;
                                [data[o], data[o + 1], data[o + 2]]
                            })
                        })
                        .collect();
                    m.push(&px);
                }
            }
            readback.unmap();
        }
    };
    let t0 = std::time::Instant::now();
    while w.standing() == 0 {
        assert!(t0.elapsed().as_secs() < 120, "no island stood");
        run(&mut w, false, &mut meters);
    }
    for _ in 0..60 {
        run(&mut w, false, &mut meters);
    }
    let islands_before = w.app.islands.len();
    let script = [
        (5u64, Act::OpenIsland),
        (55, Act::Inspect),
        (105, Act::OpenOnPc),
        (155, Act::AddSource),
        (205, Act::Vivid),
        (255, Act::Teleport),
        (305, Act::Settings),
        (355, Act::Settings),
        (405, Act::TogglePanel),
        (455, Act::TogglePanel),
    ];
    let mut step = 0;
    for i in 0..540u64 {
        while let Some(&(at, act)) = script.get(step)
            && i >= at
        {
            w.act(act);
            step += 1;
        }
        run(&mut w, true, &mut meters);
    }
    let c = [meters[0].reading().c[0], meters[1].reading().c[0]];
    eprintln!(
        "the window's tools in VR: launched {}, islands {} -> {}, vivid setting {}, engaged {}, display C {c:?}, readings {:?}",
        log.lock().unwrap().len(),
        islands_before,
        w.app.islands.len(),
        w.app.settings.vivid_motion,
        w.engaged(),
        meters[0].reading()
    );
    assert_eq!(
        log.lock().unwrap().len(),
        1,
        "shown in the PC's file manager"
    );
    assert!(w.app.islands.len() > islands_before, "the folder added");
    assert!(
        w.app.settings.vivid_motion,
        "the window's setting confirmed"
    );
    assert!(!w.vivid_drawn(), "VR draws the calm look");
    assert!(matches!(w.app.mcp, axross_files_matrix::app::McpState::Off));
    assert_eq!(w.engaged(), 0, "never veiled");
    assert!(c[0] <= 6 && c[1] <= 6, "{c:?}");
}
