//! `axross-files-matrix --vr [FOLDER... | --synthetic N | --demo]`: the
//! program in a headset, on the desktop's OpenXR runtime (SteamVR, Monado,
//! WiVRn; a Quest through Steam Link, WiVRn or Meta's link).
//!
//! The headset drives the window's own core (src/app/headset.rs): every
//! island the window shows - the mountpoints, the folders added in
//! Sources, the system's own trees, the machine - walked on this machine,
//! cached as the window caches them, with the search, the inspector and
//! the viewer. Nothing on a network in this mode: no axross server, no
//! update check. The files never leave the machine: the runtime gets the
//! eyes' pictures and nothing else.
//!
//! This file: the options, OpenXR's frame loop, the eyes' uniforms; each
//! frame itself is [`super::world::Headset::frame`].

use super::angular::HeadGrid;
use super::input::{Input, from_xr, to_xr};
use super::pose::{Fov, Pose, invert};
use super::session::{Flow, VIEW, Xr};
use super::world::{Act, Eyes, Headset, TrackingHold};
use crate::app::StartOptions;
use crate::city::{self, IslandCity, Ring};
use crate::layout::{Params, layout, snapshot};
use crate::math::Vec3;
use crate::pick::Bvh;
use crate::render::Globals;
use crate::theme::Theme;
use crate::tree::{Kind, NodeId, Tree};
use crate::walk::{Limits, Source, walk_blocking};
use eframe::wgpu;
use openxr as xr;
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub const USAGE: &str = "axross-files-matrix --vr [FOLDER... | --synthetic N | --demo] [--seated]
    [--full-detail] [--no-msaa] [--axross] [--frames N] [--script]

The program in a VR headset, through the desktop's OpenXR runtime
(SteamVR, Monado, WiVRn; a Quest through Steam Link, WiVRn or Meta's link):
the islands the window shows - this machine's mountpoints, the folders
added in Sources, the system's own trees, the machine itself - or only the
FOLDERs named; --demo or --synthetic N show a made-up city (nothing of this
machine's is read). Nothing on a network in this mode unless --axross is
asked for (below): no axross server (its remote systems stay in the
window), no update check - with --demo or --synthetic never.

Controllers: the trigger points and chooses (on the panel: clicks; the
stick scrolls it), the right stick pushed ahead aims a teleport (let go:
there), left or right a snap turn of 45 degrees, the left menu button shows
or hides the panel (the Index: the left B). The panel has the islands,
the Teleport menu, the Sources, the inspector, the search, the viewer, the
map, the legend, the Settings and comfort (smooth turning and flight with
a vignette, seated or standing, the panel following you, the design, the
low detail). Not yet run on a real headset: a preview.

The low detail is the default in a headset (one sample a pixel, a picture
a fifth smaller each way): --full-detail draws the runtime's whole size
with four samples a pixel. --seated sets your head a standing player's
height in the city. --frames N leaves after N frames drawn and says what
was drawn; --script does what a player would (the biggest island,
a teleport, the inspector, a search and its next hit, the heights, the
colours, the legend, a spot saved and gone to, Home, the map, the world
from above, an island framed, the Teleport menu, the Settings) - tests on
Monado's simulated headset. --axross: axross's remote systems too (VR then
talks to axross's local server; off by default, kept once asked).";

/// What the headset shows.
#[derive(Clone, Debug, PartialEq)]
pub enum CitySource {
    /// What the window shows: the mountpoints, the folders added in
    /// Sources, the system's trees, the machine.
    Everything,
    /// These folders alone.
    Folders(Vec<PathBuf>),
    Synthetic(usize),
    Demo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub source: CitySource,
    pub msaa: bool,
    /// The low detail (a headset's default).
    pub low_detail: bool,
    pub seated: bool,
    /// Leave after this many frames drawn (None: when asked).
    pub frames: Option<u64>,
    /// A player's steps scripted ([`SCRIPT`]).
    pub script: bool,
    /// axross's local server asked for (its remote systems).
    pub axross: bool,
}

/// The scripted session (`--script`): at which frame (counted from the
/// first island standing) each step is taken - 50 frames apart, past the
/// cuts' clock even at 90 Hz - a player's use of the
/// program in a headset, every move a cut on the cuts' clock, every change
/// of the look on the window's.
pub const SCRIPT: [(u64, Act); 17] = [
    (5, Act::OpenIsland),
    (55, Act::TeleportAhead),
    (105, Act::Inspect),
    (155, Act::Search),
    (205, Act::NextHit),
    (255, Act::Heights),
    (305, Act::Colours),
    (355, Act::Legend),
    (405, Act::SaveSpot),
    (455, Act::Home),
    (505, Act::JumpSpot),
    (555, Act::MapGo),
    (605, Act::Overview),
    (655, Act::FrameIsland),
    (705, Act::Teleport),
    (755, Act::Settings),
    (805, Act::Settings),
];

/// Vivid motion in VR: not offered - measured in a headset's view it
/// flashes past the rule (tests/vr_gpu.rs `vivid_motion_in_vr`,
/// docs/FLASH_SAFETY.md "In VR"); the window's setting stays the window's.
pub const VIVID_IN_VR: bool = false;

/// The picture's size each way in the low detail (of the runtime's
/// recommended size).
pub const LOW_DETAIL_SCALE: f32 = 0.8;

/// The options after `--vr`.
pub fn parse(args: &[OsString]) -> Result<Options, String> {
    let mut source = None;
    let mut folders = Vec::new();
    let mut msaa = true;
    let mut low_detail = true;
    let mut seated = false;
    let mut frames = None;
    let mut script = false;
    let mut axross = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.to_str() {
            Some("--demo") => source = Some(CitySource::Demo),
            Some("--synthetic") => {
                let n = it
                    .next()
                    .and_then(|v| v.to_str())
                    .and_then(|v| v.parse::<usize>().ok())
                    .filter(|n| (1..=5_000_000).contains(n))
                    .ok_or("--synthetic takes a number of files (1 to 5000000)")?;
                source = Some(CitySource::Synthetic(n));
            }
            Some("--no-msaa") => msaa = false,
            Some("--full-detail") => low_detail = false,
            Some("--seated") => seated = true,
            Some("--script") => script = true,
            Some("--axross") => axross = true,
            Some("--frames") => {
                frames = Some(
                    it.next()
                        .and_then(|v| v.to_str())
                        .and_then(|v| v.parse::<u64>().ok())
                        .filter(|n| *n > 0)
                        .ok_or("--frames takes a number of frames")?,
                );
            }
            Some(o) if o.starts_with('-') => return Err(format!("unknown option in --vr: {o}")),
            _ => folders.push(PathBuf::from(a)),
        }
    }
    let source = match (source, folders.is_empty()) {
        (Some(_), false) => return Err("--vr shows folders or a made-up city, not both".into()),
        (Some(s), true) => s,
        (None, false) => CitySource::Folders(folders),
        (None, true) => CitySource::Everything,
    };
    Ok(Options {
        source,
        msaa,
        low_detail,
        seated,
        frames,
        script,
        axross,
    })
}

/// The App's options for a headset's source.
pub fn start_options(src: &CitySource) -> StartOptions {
    let mut o = StartOptions::default();
    match src {
        CitySource::Everything => {}
        CitySource::Folders(f) => o.paths = f.clone(),
        CitySource::Synthetic(n) => {
            o.synthetic = Some(*n);
            o.mounts = false;
            o.hardware = false;
        }
        CitySource::Demo => o.demo = true,
    }
    o
}

/// `--vr ...`: the exit code.
pub fn main(args: &[OsString]) -> i32 {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return 0;
    }
    let opts = match parse(args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("axross-files-matrix: {e}");
            return 2;
        }
    };
    match run(&opts) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("axross-files-matrix --vr: {e}");
            1
        }
    }
}

/// One island alone, walked and laid out at once (tests: the renderer's VR
/// mode without the App).
pub struct City {
    pub tree: Tree,
    pub island: IslandCity,
}

impl City {
    /// A made-up city of `files` files.
    pub fn synthetic(files: usize) -> City {
        let (tree, _) = walk_blocking(
            Source::Synthetic { files, seed: 7 },
            Limits::default(),
            &OsString::from("synthetic"),
        );
        let l = layout(&snapshot(&tree), &Params::default());
        let boxes = city::boxes_of(&l);
        let bvh = Bvh::build(&boxes);
        let mut island = IslandCity::new(Ring::Local, Arc::new(l), Arc::new(bvh), Arc::new(boxes));
        island.rebuild(&crate::theme::MATRIX);
        City { tree, island }
    }

    /// The city made again in another design's colours.
    pub fn recolor(&mut self, theme: &'static Theme) {
        self.island.rebuild(theme);
    }

    /// The name as shown (anonymous mode respected).
    pub fn name_of(&self, id: NodeId) -> String {
        self.tree.get(id).map_or_else(String::new, |n| {
            crate::anon::name(&n.name, Some(n.kind == Kind::Dir))
        })
    }
}

/// What one eye's picture of the city is drawn with.
#[derive(Clone, Copy, Debug)]
pub struct EyeLook {
    /// The eye in the world, its field of view, the near plane (m).
    pub eye: Pose,
    pub fov: Fov,
    pub near: f32,
    /// The clock (s), how fast the view moves (0..1) and its flow (the
    /// eye's velocity, m/s, and its turn, rad/s: the shader's calming).
    pub clock: f32,
    pub motion: f32,
    pub flow: [f32; 4],
    /// The far view ([`crate::render::far_look`]) and the fog's density.
    pub look: [f32; 4],
    pub fog: f32,
    /// What is pointed at and what is chosen (the highlight).
    pub hover: Option<crate::math::Aabb>,
    pub selected: Option<crate::math::Aabb>,
    /// The design it is drawn in.
    pub design: Design,
}

/// The design an eye is drawn in: the one shown, the one a change comes
/// from and how far it has come (1: none under way - the window's change,
/// mixed over 1.2 s), the low detail, the settings' rain and bloom.
#[derive(Clone, Copy, Debug)]
pub struct Design {
    pub from: &'static Theme,
    pub to: &'static Theme,
    pub k: f32,
    pub low_detail: bool,
    pub rain: bool,
    pub bloom: bool,
    /// Vivid motion: the shader's calming of fine detail in motion off
    /// (only where VR offers it: [`VIVID_IN_VR`]).
    pub vivid: bool,
}

impl Design {
    /// A design alone (no change under way), in full detail.
    pub fn alone(t: &'static Theme) -> Design {
        Design {
            from: t,
            to: t,
            k: 1.0,
            low_detail: false,
            rain: true,
            bloom: true,
            vivid: false,
        }
    }
}

/// The city's uniforms for one eye - as the window's (src/app.rs), but for
/// a headset: the eye's own asymmetric field of view, no scanlines (fixed
/// rows of a display, seen through a lens), no warp, no motion blend, no
/// vivid motion.
pub fn eye_globals(l: &EyeLook) -> Globals {
    let d = &l.design;
    let (was, t, k) = (d.from, d.to, d.k.clamp(0.0, 1.0));
    let mix3 = |a: [f32; 3], b: [f32; 3]| {
        if k >= 1.0 {
            b
        } else {
            [
                a[0] + (b[0] - a[0]) * k,
                a[1] + (b[1] - a[1]) * k,
                a[2] + (b[2] - a[2]) * k,
            ]
        }
    };
    let mix1 = |a: f32, b: f32| if k >= 1.0 { b } else { a + (b - a) * k };
    let v4 = |c: [f32; 3], w: f32| [c[0], c[1], c[2], w];
    let vp = l.fov.projection(l.near).mul(&l.eye.view_matrix());
    let bx = |b: Option<crate::math::Aabb>| match b {
        Some(b) => (
            [b.min.x, b.min.y, b.min.z, 1.0],
            [b.max.x, b.max.y, b.max.z, 1.0],
        ),
        None => ([0.0; 4], [0.0; 4]),
    };
    let (hover_min, hover_max) = bx(l.hover);
    let (sel_min, sel_max) = bx(l.selected);
    let p = l.eye.position;
    Globals {
        view_proj: vp.to_cols(),
        inv_view_proj: invert(&vp).to_cols(),
        eye: [p.x, p.y, p.z, l.clock % 3600.0],
        fog: v4(mix3(was.fog, t.fog), l.fog),
        sky_top: v4(
            mix3(was.sky_top, t.sky_top),
            if d.rain {
                mix1(was.rain_amount, t.rain_amount)
            } else {
                0.0
            },
        ),
        sky_horizon: v4(mix3(was.sky_horizon, t.sky_horizon), 0.0),
        rain: v4(
            mix3(was.rain, t.rain),
            if d.bloom {
                mix1(was.bloom, t.bloom)
            } else {
                0.0
            },
        ),
        edge: v4(mix3(was.edge, t.edge), 1.0),
        grid: v4(mix3(was.grid, t.grid), 1.0),
        highlight: v4(mix3(was.highlight, t.highlight), 0.0),
        hover_min,
        hover_max,
        sel_min,
        sel_max,
        params: [0.0, 1.35, 0.0, 0.0],
        look: l.look,
        lens: [l.fov.lens(), l.motion, 0.0, if d.vivid { 1.0 } else { 0.0 }],
        flow: l.flow,
        // (the designs as in the window - measured in VR too:
        // docs/FLASH_SAFETY.md, "In VR")
        design: [
            was.style as u32 as f32,
            t.style as u32 as f32,
            k,
            if d.low_detail { 1.0 } else { 0.0 },
        ],
        ..Default::default()
    }
}

/// How fast the view turns, for the city's shader (`Globals::flow` w: it
/// calms what streams past - the rain, fine detail - by it): `now` the
/// turn this frame (rad/s), followed at once as it grows and let go over a
/// second. In the window a turn is a key held: steady. A head looking
/// about speeds up and slows three times a second, and the calming,
/// followed as the window follows it, rose and fell with it - the rain
/// dimming and coming back in place, a flicker the guard veiled
/// (tests/vr_gpu.rs); held this way it stays calmed while the head moves
/// about and comes back once it rests.
pub fn ease_turn(before: f32, now: f32, dt: f32) -> f32 {
    let now = now.max(0.0);
    if !now.is_finite() {
        return before;
    }
    let tau = if now >= before { 0.04 } else { 1.0 };
    before + (now - before) * (1.0 - (-dt.max(0.0) / tau).exp())
}

/// The fog's density for a city `side` metres wide (as the window's).
pub fn fog_for(side: f32) -> f32 {
    (1.4 / (side * 1.6).max(2500.0)).min(0.00056)
}

static QUIT: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
extern "C" fn on_signal(_: libc::c_int) {
    // (asked a second time - VR not ending: ended at once, as the
    // window's; review 12, L-8)
    if QUIT.swap(true, Ordering::SeqCst) {
        // SAFETY: _exit is async-signal-safe
        unsafe { libc::_exit(130) };
    }
}

fn catch_ctrl_c() {
    #[cfg(unix)]
    // SAFETY: the handler only stores to an atomic (or _exits).
    unsafe {
        libc::signal(libc::SIGINT, on_signal as *const () as libc::sighandler_t);
        libc::signal(libc::SIGTERM, on_signal as *const () as libc::sighandler_t);
    }
}

/// The eyes this frame as OpenXR has them: the stage's (the floor lifted)
/// and the views to hand back with the pictures.
/// The eyes as located now, whether their orientation and their position
/// are valid (review 12, H-3: an invalid frame is held, never dropped -
/// [`TrackingHold`]).
fn locate(xr: &Xr, time: xr::Time) -> Option<(Eyes, bool, bool)> {
    let (flags, views) = xr.session.locate_views(VIEW, time, &xr.stage).ok()?;
    if views.len() != 2 {
        return None;
    }
    let mut orientation_ok = flags.contains(xr::ViewStateFlags::ORIENTATION_VALID);
    let mut position_ok = flags.contains(xr::ViewStateFlags::POSITION_VALID);
    let lift = |mut p: Pose| {
        p.position.y += xr.floor_offset;
        p
    };
    let stage = [lift(from_xr(views[0].pose)), lift(from_xr(views[1].pose))];
    let fov = [0, 1].map(|k| Fov {
        left: views[k].fov.angle_left,
        right: views[k].fov.angle_right,
        up: views[k].fov.angle_up,
        down: views[k].fov.angle_down,
    });
    if !fov.iter().all(Fov::is_valid) {
        // (no field of view to draw with: the last pose held whole)
        orientation_ok = false;
        position_ok = false;
    }
    let head = match xr.view_space.locate(&xr.stage, time) {
        Ok(l)
            if l.location_flags.contains(
                xr::SpaceLocationFlags::ORIENTATION_VALID | xr::SpaceLocationFlags::POSITION_VALID,
            ) =>
        {
            lift(from_xr(l.pose))
        }
        _ => Pose {
            orientation: stage[0].orientation,
            position: (stage[0].position + stage[1].position) * 0.5,
        },
    };
    Some((Eyes { head, stage, fov }, orientation_ok, position_ok))
}

fn run(opts: &Options) -> Result<(), String> {
    catch_ctrl_c();
    let scale = if opts.low_detail {
        LOW_DETAIL_SCALE
    } else {
        1.0
    };
    let mut xr = Xr::start("axross-files-matrix", scale).map_err(|e| e.to_string())?;
    eprintln!(
        "axross-files-matrix --vr: {} on {} ({}, {:?}, {} x {} an eye)",
        xr.system_name,
        xr.runtime,
        xr.adapter_info.name,
        xr.format,
        xr.chains[0].size.0,
        xr.chains[0].size.1
    );
    let input = Input::new(&xr.instance, &xr.session, &xr.enabled).map_err(|e| e.to_string())?;
    // (the GPU lost - a driver reset: VR ends the ordinary way, the caches
    // and settings saved - not by a panic; review 12, L-8)
    xr.device.set_device_lost_callback(|reason, message| {
        eprintln!("axross-files-matrix --vr: the GPU was lost ({reason:?}: {message}); VR ends");
        QUIT.store(true, Ordering::SeqCst);
    });
    eprintln!(
        "axross-files-matrix --vr: controllers: {}",
        input.profiles.join(", ")
    );
    let msaa = opts.msaa && crate::render::msaa_supported(&xr.adapter);
    let mut world = Headset::new(
        &xr.device,
        &xr.queue,
        xr.format,
        msaa,
        StartOptions {
            headset_axross: opts.axross,
            ..start_options(&opts.source)
        },
        false,
    );
    world.low_detail = opts.low_detail;
    // (no floor from the runtime - the LOCAL fallback, the head's height
    // assumed: seated lifts nothing more; review 12, L-9)
    world.loco.floor_known = xr.floor_offset == 0.0;
    if opts.frames.is_some() {
        world.enable_diagnosis();
    }
    if opts.seated {
        world.loco.set_seated(true);
    }
    let mut last_time: Option<i64> = None;
    let mut drawn = 0u64;
    // (the script counts from the first island standing)
    let mut script_from: Option<u64> = None;
    let mut script_done = 0usize;
    let mut cuts = 0u64;
    let mut tracking = TrackingHold::default();
    let mut last_cut: Option<u64> = None;
    let mut dt_sum = 0.0f64;
    let mut engaged_said = 0u64;
    loop {
        let enough = opts.frames.is_some_and(|n| drawn >= n);
        match xr.poll(QUIT.load(Ordering::SeqCst) || world.desk.leave || enough) {
            Flow::Exit => break,
            Flow::Idle => {
                std::thread::sleep(Duration::from_millis(30));
                continue;
            }
            Flow::Run => {}
        }
        let Ok(fs) = xr.frame_waiter.wait() else {
            break;
        };
        if xr.frame_stream.begin().is_err() {
            break;
        }
        let time = fs.predicted_display_time;
        let dt = last_time
            .map(|t| (time.as_nanos() - t) as f32 * 1e-9)
            .unwrap_or(1.0 / 90.0)
            .clamp(1e-3, 0.1);
        last_time = Some(time.as_nanos());
        // (the runtime not showing frames - should_render false - is the
        // one time no layer goes; a pose not valid is held, never a blank
        // frame: review 12, H-3)
        let located = if fs.should_render {
            locate(&xr, time)
        } else {
            None
        };
        // (no pose located at all while the runtime wants a frame: the
        // last held whole - never a frame of no layers once something was
        // shown, H-3)
        let held = match located {
            Some((now, o, p)) => tracking.take(now, o, p),
            None if fs.should_render => tracking.hold(),
            None => None,
        };
        let Some(eyes) = held else {
            let _ = xr.frame_stream.end(time, xr.blend, &[]);
            continue;
        };
        if opts.script {
            if script_from.is_none() && world.standing() > 0 {
                script_from = Some(drawn);
            }
            if let Some(from) = script_from {
                while let Some(&(at, act)) = SCRIPT.get(script_done)
                    && drawn - from >= at
                {
                    eprintln!("axross-files-matrix --vr: script: {act:?}");
                    world.act(act);
                    script_done += 1;
                }
            }
        }
        let hands = input.read(&xr.session, &xr.stage, time, xr.floor_offset, xr.focused());
        // each eye's swapchain image
        let mut images = [0u32; 2];
        let mut ok = true;
        for k in 0..2 {
            let chain = &mut xr.chains[k];
            let Ok(i) = chain.handle.acquire_image() else {
                ok = false;
                break;
            };
            if chain.handle.wait_image(xr::Duration::INFINITE).is_err() {
                ok = false;
                break;
            }
            images[k] = i;
        }
        if !ok {
            // (the frame begun is ended before leaving: L-8)
            let _ = xr.frame_stream.end(time, xr.blend, &[]);
            break;
        }
        let mut enc = xr
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("afm vr frame"),
            });
        let targets = [
            &xr.chains[0].views[images[0] as usize],
            &xr.chains[1].views[images[1] as usize],
        ];
        let sizes = [xr.chains[0].size, xr.chains[1].size];
        dt_sum += dt as f64;
        let d = world.frame(
            &xr.device, &xr.queue, &mut enc, dt, &eyes, &hands, targets, sizes,
        );
        if d.moved.cut {
            cuts += 1;
            last_cut = Some(drawn);
        }
        if opts.frames.is_some() {
            // (the tests' and CI's: when the guard veils, what was going on)
            let e = world.engaged();
            if e > engaged_said {
                if engaged_said < 3
                    && let Some(((ax, ay), _)) = world.veil_where()
                {
                    // (the veil's cell over the last measures: its light in
                    // each eye, the head's yaw and pitch, m: moving)
                    eprintln!(
                        "axross-files-matrix --vr: guard engaged (its cell over the last measures, light left/right @ yaw,pitch): {}",
                        world.diagnosis_at(ax, ay).join(" ")
                    );
                }
                engaged_said = e;
                eprintln!(
                    "axross-files-matrix --vr: guard engaged ({e}) at frame {drawn}: dt {dt:.3}, last cut {}, script step {script_done}, tab {:?}, veil at / panel at (deg right, up) {:?}, {} x {} an eye",
                    last_cut.map_or("none".into(), |c| format!("{} frames before", drawn - c)),
                    world.desk.tab,
                    world.veil_where(),
                    sizes[0].0,
                    sizes[0].1
                );
            }
        }
        xr.queue.submit([enc.finish()]);
        for c in &mut xr.chains {
            let _ = c.handle.release_image();
        }
        let rect = |k: usize| xr::Rect2Di {
            offset: xr::Offset2Di { x: 0, y: 0 },
            extent: xr::Extent2Di {
                width: xr.chains[k].size.0 as i32,
                height: xr.chains[k].size.1 as i32,
            },
        };
        let views = [0, 1].map(|k| {
            // (the pose the eye was drawn with - held, if the tracking was
            // not valid - back in the reference space)
            let mut drawn_at = eyes.stage[k];
            drawn_at.position.y -= xr.floor_offset;
            xr::CompositionLayerProjectionView::new()
                .pose(to_xr(drawn_at))
                .fov(xr::Fovf {
                    angle_left: eyes.fov[k].left,
                    angle_right: eyes.fov[k].right,
                    angle_up: eyes.fov[k].up,
                    angle_down: eyes.fov[k].down,
                })
                .sub_image(
                    xr::SwapchainSubImage::new()
                        .swapchain(&xr.chains[k].handle)
                        .image_array_index(0)
                        .image_rect(rect(k)),
                )
        });
        let layer = xr::CompositionLayerProjection::new()
            .space(&xr.stage)
            .views(&views);
        if xr.frame_stream.end(time, xr.blend, &[&layer]).is_err() {
            break;
        }
        drawn += 1;
    }
    let engaged = world.engaged();
    let measured = world.measured;
    let veiled = world.veiled_frames;
    let islands = world.standing();
    let inspected = world.app.selected.is_some();
    let (unmeasured, merged, health, whole) = (
        world.unmeasured,
        world.merged(),
        world.health,
        world.veiled_whole,
    );
    world.app.save_all();
    drop(world);
    // (the controllers' spaces hold the session: dropped before the Vulkan
    // device and instance it uses go with `xr` - XR_KHR_vulkan_enable2's
    // order, the session first; review 12, M-1)
    drop(input);
    drop(xr);
    eprintln!("axross-files-matrix --vr: left VR");
    if drawn > 0 {
        // (the frames as the runtime timed them: a machine too slow for
        // the runtime's rate draws fewer - the guard counts at the rate
        // drawn)
        eprintln!(
            "axross-files-matrix --vr: {drawn} frames at {:.1} a second",
            drawn as f64 / dt_sum.max(1e-6)
        );
    }
    if let Some(want) = opts.frames {
        // (the tests' line)
        println!(
            "vr frames drawn {drawn} of {want}, measured {measured}, guard engaged {engaged}, veiled frames {veiled}, islands {islands}, cuts {cuts}, script steps {script_done} of {}, inspected {inspected}, unmeasured {unmeasured}, merged {merged}, guard {health:?}, veiled whole {whole}",
            if opts.script { SCRIPT.len() } else { 0 }
        );
        if drawn < want {
            return Err(format!("the session ended after {drawn} of {want} frames"));
        }
    }
    if health == super::world::GuardHealth::Dead {
        return Err("the flash guard stopped; VR was ended with the picture veiled".into());
    }
    Ok(())
}

/// The head's grid for a pair of eyes (the guard's): re-exported for the
/// tests' eyes.
pub fn head_grid(e: &Eyes) -> HeadGrid {
    HeadGrid::for_eyes(&e.views())
}

/// The point straight ahead of a pose, `d` metres on.
pub fn ahead(p: Pose, d: f32) -> Vec3 {
    p.position + p.dir(crate::math::vec3(0.0, 0.0, -1.0)) * d
}
