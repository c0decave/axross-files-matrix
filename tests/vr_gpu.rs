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
use axross_files_matrix::vr::angular::{EyeView, HeadGrid, typical_eyes};
use axross_files_matrix::vr::guard::{StereoGuard, measure};
use axross_files_matrix::vr::measure::{GpuMeasure, Meta};
use axross_files_matrix::vr::panel::{Item, Painter, PanelUi, Quad};
use axross_files_matrix::vr::pose::{Fov, Pose, Quat};
use axross_files_matrix::vr::run::{City, CitySource, EyeLook, ease_turn, eye_globals, fog_for};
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

/// The city drawn for two eyes at `fps` for `seconds`, the head turned by
/// `head(t)` (about the vertical, with the eyes' own pitch); `strobe`: the
/// renderer's test picture flashing the whole view at 7.5 Hz; `guard`: the
/// veil laid (false: the picture unguarded).
fn run_city(
    fps: f32,
    seconds: f32,
    head: &dyn Fn(f32) -> Quat,
    strobe: bool,
    guard_on: bool,
) -> Option<Run> {
    let (device, queue) = gpu()?;
    let mut city = City::build(&CitySource::Synthetic(3000)).expect("a made-up city");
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
    let rig = Pose {
        orientation: Quat::IDENTITY,
        position: vec3(c.x, top * 0.8 + 20.0, c.z + side * 0.55),
    };
    let mut set = FrameSet::default();
    for n in 0..(seconds * fps) as usize {
        let t = n as f32 * dt;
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
                    0.0,
                    0.0,
                );
            }
            let mut g = eye_globals(&EyeLook {
                eye: eye_world[k],
                fov: eyes[k].fov,
                near,
                clock: t,
                motion: 0.0,
                flow: [0.0, 0.0, 0.0, turn],
                look,
                fog,
                hover: None,
                selected: None,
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
                cut: false,
                moving: false,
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
        m.finish(
            &mut enc,
            Meta {
                head: world_head.orientation,
                dt,
                moving: false,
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
            let Some(r) = run_city(fps, 1.0, head, false, true) else {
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
    let Some(raw) = run_city(90.0, 1.2, &still, true, false) else {
        return;
    };
    eprintln!("strobe unguarded at 90 Hz: C {:?}", raw.c);
    assert!(
        raw.c[0] > 6 && raw.c[1] > 6,
        "the test flashes: {:?}",
        raw.c
    );
    for fps in [72.0f32, 90.0, 120.0] {
        let Some(r) = run_city(fps, 1.2, &still, true, true) else {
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
