//! One frame of the headset on the App's core (src/app/headset.rs): the
//! controllers' wishes, the player's motion, the panel, the city chosen
//! for both eyes, each eye drawn by the city's renderer with the panel,
//! the pointer and the comfort layer in its picture, every picture
//! measured by the eyes' guard and veiled by it.
//!
//! Apart from OpenXR (src/vr/run.rs hands it the eyes' poses, fields of
//! view and swapchain images): the tests draw the same frames headless
//! into pictures of their own (tests/vr_gpu.rs) - the whole program in a
//! headset, its islands, panel and guard, without a runtime.

use super::angular::{EyeView, HeadGrid};
use super::desk::{APP_BUDGET, Desk, Tab};
use super::guard::{EyeCells, StereoGuard, Veil, VeilRaster};
use super::input::Hands;
use super::locomotion::{Comfort, Locomotion, Moved, Wishes};
use super::measure::{GpuMeasure, Meta};
use super::panel::{FADE, Item, Painter, PanelUi, Quad};
use super::pose::{Fov, Pose, Quat};
use super::run::{Design, EyeLook, ease_turn, eye_globals};
use crate::app::{App, HeadsetGo, StartOptions, ViewOf};
use crate::camera::{Camera, look_angles};
use crate::city::Hit;
use crate::math::{Aabb, Frustum, Ray, Vec3, vec3};
use crate::render::{FrameData, Raise, Renderer};
use crate::tree::NodeId;
use eframe::wgpu;
use std::sync::Arc;
use std::time::Duration;

/// A trigger held, from its value and whether it was held: pressed above
/// 0.7, let go below 0.4 - one resting near a threshold sends no press and
/// release pairs (review 12, M-2).
pub fn trigger_held(was: bool, v: f32) -> bool {
    if was { v > 0.4 } else { v > 0.7 }
}

/// The comfort settings as kept, and back.
fn comfort_of(k: crate::settings::VrComfort) -> Comfort {
    Comfort {
        smooth_turn: k.smooth_turn,
        smooth_flight: k.smooth_flight,
        vignette: k.vignette,
        blink: k.blink,
        seated: k.seated,
        panel_follows: k.panel_follows,
    }
}

fn kept_of(c: Comfort) -> crate::settings::VrComfort {
    crate::settings::VrComfort {
        smooth_turn: c.smooth_turn,
        smooth_flight: c.smooth_flight,
        vignette: c.vignette,
        blink: c.blink,
        seated: c.seated,
        panel_follows: c.panel_follows,
    }
}

/// The veil whole, at its strongest (as the guard's 0.95, a byte a cell).
const VEIL_WHOLE: u8 = 242;

/// The sea's level (city.wgsl's SEA).
pub const SEA: f32 = -1.0;

/// The eyes this frame: the head and each eye in the stage (its floor
/// lifted as the runtime says), each eye's field of view.
#[derive(Clone, Copy, Debug)]
pub struct Eyes {
    pub head: Pose,
    pub stage: [Pose; 2],
    pub fov: [Fov; 2],
}

impl Eyes {
    /// Each eye's turn in the head and its field: the guard's grid.
    pub fn views(&self) -> [EyeView; 2] {
        [0, 1].map(|k| EyeView {
            fov: self.fov[k],
            in_head: self
                .head
                .orientation
                .conj()
                .mul(self.stage[k].orientation)
                .normalized(),
        })
    }
}

/// Tracking that comes and goes (review 12, H-3): no frame is ever left
/// blank. A frame whose head position is not valid keeps the last valid
/// position and takes the orientation alone (a 3-DoF frame); one whose
/// orientation is not valid either holds the last pose whole. Either way
/// the frame is drawn - and measured by the guard - as every frame is;
/// only before the first valid pose is nothing drawn (the runtime's own
/// start).
#[derive(Clone, Debug, Default)]
pub struct TrackingHold {
    last: Option<Eyes>,
    /// Frames drawn with a pose held (whole or in part), so far.
    pub held: u64,
}

impl TrackingHold {
    /// The eyes to draw from the eyes as located (`now`) and what of them
    /// is valid.
    pub fn take(&mut self, now: Eyes, orientation_ok: bool, position_ok: bool) -> Option<Eyes> {
        let ok = |e: &Eyes| {
            e.head.orientation.is_finite()
                && e.head.position.is_finite()
                && e.stage
                    .iter()
                    .all(|p| p.orientation.is_finite() && p.position.is_finite())
        };
        if orientation_ok && position_ok && ok(&now) {
            self.last = Some(now);
            return Some(now);
        }
        let last = self.last?;
        self.held += 1;
        if orientation_ok
            && now.head.orientation.is_finite()
            && now.stage.iter().all(|p| p.orientation.is_finite())
        {
            // (3-DoF: the head turned as it is, where it last was; each eye
            // beside it as it was, turned with it)
            let turn = now.head.orientation.mul(last.head.orientation.conj());
            let stage = [0, 1].map(|k| Pose {
                orientation: now.stage[k].orientation,
                position: last.head.position
                    + turn.rotate(last.stage[k].position - last.head.position),
            });
            let held = Eyes {
                head: Pose {
                    orientation: now.head.orientation,
                    position: last.head.position,
                },
                stage,
                fov: now.fov,
            };
            self.last = Some(held);
            return Some(held);
        }
        Some(last)
    }

    /// No pose at all this frame (the runtime's locate failed): the last
    /// one held whole - None only before any was valid (then nothing of
    /// the program's has been shown yet).
    pub fn hold(&mut self) -> Option<Eyes> {
        let last = self.last?;
        self.held += 1;
        Some(last)
    }
}

#[cfg(test)]
mod tracking_tests {
    use super::*;

    fn eyes(yaw: f32, x: f32) -> Eyes {
        let o = Quat::yaw(yaw);
        let head = Pose {
            orientation: o,
            position: vec3(x, 1.6, 0.0),
        };
        Eyes {
            head,
            stage: [-0.032f32, 0.032].map(|dx| Pose {
                orientation: o,
                position: head.point(vec3(dx, 0.0, 0.0)),
            }),
            fov: [Fov {
                left: -0.8,
                right: 0.8,
                up: 0.8,
                down: -0.8,
            }; 2],
        }
    }

    /// A trigger resting near a threshold, trembling, is one press and one
    /// release (review 12, M-2).
    #[test]
    fn a_trembling_trigger_is_one_press() {
        let mut held = false;
        let mut presses = 0;
        let mut releases = 0;
        for k in 0..400 {
            // (a pull to 0.75, then resting about 0.6 - 0.75, then let go)
            let v = match k {
                0..=9 => k as f32 * 0.075,
                10..=299 => 0.675 + 0.075 * ((k as f32) * 1.7).sin(),
                _ => 0.3,
            };
            let now = trigger_held(held, v);
            presses += (now && !held) as u32;
            releases += (!now && held) as u32;
            held = now;
        }
        assert_eq!((presses, releases), (1, 1));
        // resting at 0.6 never presses
        let mut held = false;
        for k in 0..100 {
            held = trigger_held(held, 0.6 + 0.08 * (k as f32).sin());
            assert!(!held);
        }
    }

    /// Validity flickering frame by frame (review 12, H-3): every frame
    /// after the first valid one has eyes to draw - the position held
    /// where it is not valid, the whole pose where the orientation is not
    /// - and never a value that is not finite.
    #[test]
    fn a_flickering_pose_is_held_never_dropped() {
        let mut t = TrackingHold::default();
        assert!(
            t.take(eyes(0.0, 0.0), false, false).is_none(),
            "nothing yet"
        );
        assert!(t.hold().is_none(), "nothing yet");
        let first = t.take(eyes(0.1, 0.5), true, true).unwrap();
        assert_eq!(first.head.position.x, 0.5);
        // the position not valid: held, the head turned as it is now
        let mut bad = eyes(0.3, 0.0);
        bad.head.position = vec3(f32::NAN, f32::NAN, f32::NAN);
        let h = t.take(bad, true, false).unwrap();
        assert_eq!(h.head.position.x, 0.5);
        assert!((h.head.orientation.angle_to(Quat::yaw(0.3))).abs() < 1e-4);
        let span = h.stage[1].position - h.stage[0].position;
        assert!((span.length() - 0.064).abs() < 1e-3, "the eyes beside it");
        // the orientation not valid either: all of the last held
        let h2 = t.take(eyes(2.0, 9.0), false, false).unwrap();
        assert_eq!(h2.head.position.x, 0.5);
        assert!((h2.head.orientation.angle_to(Quat::yaw(0.3))).abs() < 1e-4);
        // valid flags with values not finite: held too
        let mut nan = eyes(0.4, 0.0);
        nan.stage[0].orientation = Quat {
            x: f32::NAN,
            ..Quat::IDENTITY
        };
        let h3 = t.take(nan, true, true).unwrap();
        assert!(h3.head.position.is_finite() && h3.stage[0].orientation.is_finite());
        // locate failed: the last held
        assert!(t.hold().is_some());
        // valid again: as it is
        let back = t.take(eyes(0.5, 0.7), true, true).unwrap();
        assert_eq!(back.head.position.x, 0.7);
        assert_eq!(t.held, 4);
        // flickering on and off every frame: always eyes, always finite
        for k in 0..60 {
            let (o, p) = [
                (true, true),
                (true, false),
                (false, false),
                (true, true),
                (false, true),
            ][k % 5];
            let mut e = eyes(k as f32 * 0.01, k as f32 * 0.01);
            if !p {
                e.head.position.x = f32::INFINITY;
            }
            let h = t.take(e, o, p).unwrap();
            assert!(h.head.position.is_finite() && h.head.orientation.is_finite());
        }
    }
}

/// A scripted step (`--vr --script`, the tests): what a player would do
/// with the controllers and the panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// The biggest island seen whole (its Go in the islands' list).
    OpenIsland,
    /// A teleport to where the head looks, down ahead.
    TeleportAhead,
    /// The biggest folder of the island stood at chosen, the inspector
    /// shown.
    Inspect,
    /// The search tab, a word searched for.
    Search,
    /// The panel hidden or shown (the menu button).
    TogglePanel,
    /// The next way of the buildings' heights (skyline, logarithmic, true
    /// size; the window's B).
    Heights,
    /// The colours by type or by access (P).
    Colours,
    /// Each island at its own scale or one for all (Shift+B).
    OwnScales,
    /// The colour legend's tab.
    Legend,
    /// Spot 1 saved where the player stands (the Teleport menu's save).
    SaveSpot,
    /// Spot 1 gone to.
    JumpSpot,
    /// Home: the first view.
    Home,
    /// The world from above.
    Overview,
    /// The biggest island framed (Z).
    FrameIsland,
    /// The search's next hit (N).
    NextHit,
    /// The map's middle pointed at: a teleport there.
    MapGo,
    /// The Teleport menu's tab, its filter typed.
    Teleport,
    /// The Sources' tab, a folder added ([`Headset::script_folder`]).
    AddSource,
    /// The Settings' tab, bloom turned off and on again.
    Settings,
    /// Vivid motion asked for and confirmed (VR: [`super::run::VIVID_IN_VR`]).
    Vivid,
    /// The chosen thing shown in the PC's file manager (the desktop's).
    OpenOnPc,
    /// The Settings tab's Heights radio: the next way of the heights, the
    /// Settings window's own path ([`App::settings_changed`]).
    HeightsViaSettings,
    /// The Settings tab's "each island its own scale" checkbox.
    OwnScalesViaSettings,
    /// The Settings tab's "sizes by the space on the disk" checkbox.
    AllocatedViaSettings,
}

/// The guard: on a thread of its own in a headset (its fields' counting is
/// a few milliseconds a frame), in line in the tests (every frame's
/// measure taken exactly a frame later).
enum Guard {
    Thread(GuardThread),
    Inline(Box<StereoGuard>),
}

/// How the guard is (review 12, H-4: it fails closed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuardHealth {
    /// Keeping up.
    Well,
    /// Falling behind: measures merged or not made, or no veil made for a
    /// while - the picture is veiled whole until it keeps up again.
    Behind,
    /// Its thread gone (ended, panicked, never started): the picture is
    /// veiled whole and VR ends.
    Dead,
}

impl Guard {
    fn head(&self) -> HeadGrid {
        match self {
            Guard::Thread(t) => t.head,
            Guard::Inline(g) => g.head,
        }
    }

    fn take(&mut self, meta: Meta, cells: [EyeCells; 2]) {
        match self {
            Guard::Thread(t) => t.send((meta, cells)),
            Guard::Inline(g) => {
                g.update([&cells[0], &cells[1]], meta.head, meta.moving, meta.dt);
            }
        }
    }

    fn veil(&self) -> Option<Veil> {
        match self {
            Guard::Thread(t) => t.veil(),
            Guard::Inline(g) => Some(g.snapshot()),
        }
    }

    /// Measures merged into the next (the queue full), so far.
    fn merged(&self) -> u64 {
        match self {
            Guard::Thread(t) => t.merged,
            Guard::Inline(_) => 0,
        }
    }

    /// Whether its thread is gone, and how many measures it has not taken
    /// yet.
    fn dead(&self) -> bool {
        match self {
            Guard::Thread(t) => t.dead(),
            Guard::Inline(_) => false,
        }
    }

    fn waiting(&self) -> u64 {
        match self {
            Guard::Thread(t) => t.waiting(),
            Guard::Inline(_) => 0,
        }
    }

    /// Measures the guard has taken, so far (inline: every one handed).
    fn taken(&self) -> Option<u64> {
        match self {
            Guard::Thread(t) => t.veil.lock().ok().map(|v| v.1),
            Guard::Inline(_) => None,
        }
    }
}

/// The most measures waiting for the guard's thread: one more merges the
/// oldest into the next (its time added, its motion kept) - a thread that
/// falls behind never builds up an ever older veil.
pub const GUARD_QUEUE: usize = 2;
/// The head's travel (m/s) from which the view counts as moving for the
/// guard: a step, a lean - not a seated head's sway (Monado's simulated
/// head: 0.08 m/s at most).
pub const WALK_SPEED: f32 = 0.2;
/// How long the program's exit waits for the guard's thread.
const JOIN_WAIT: Duration = Duration::from_secs(1);
/// A guard that has taken no measure for this long while they wait is
/// taken as gone (caught in a loop): as a dead one, the picture veiled
/// and VR ended (review 12 confirmation, L-2).
pub const HUNG_AFTER: f32 = 2.0;

/// What the frames hand the guard's thread.
#[derive(Default)]
struct Inbox {
    queue: std::collections::VecDeque<(Meta, [EyeCells; 2])>,
    closed: bool,
    /// Tests: the thread ends as if it had failed; each measure takes this
    /// much longer (a slow CPU); the thread stops answering (a guard
    /// caught in a loop).
    poison: bool,
    slow: Duration,
    hang: bool,
}

/// The eyes' guard on a thread of its own: the frames hand it each
/// measure (two at most waiting); it hands back its veil and how many it
/// has taken.
struct GuardThread {
    head: HeadGrid,
    inbox: Arc<(std::sync::Mutex<Inbox>, std::sync::Condvar)>,
    veil: Arc<std::sync::Mutex<(Veil, u64)>>,
    handle: Option<std::thread::JoinHandle<()>>,
    sent: u64,
    merged: u64,
}

impl GuardThread {
    fn new(head: HeadGrid) -> GuardThread {
        let inbox: Arc<(std::sync::Mutex<Inbox>, std::sync::Condvar)> = Arc::default();
        let guard = StereoGuard::new(head);
        let veil = Arc::new(std::sync::Mutex::new((guard.snapshot(), 0u64)));
        let (inbox2, out) = (inbox.clone(), veil.clone());
        let handle = std::thread::Builder::new()
            .name("afm vr guard".into())
            .spawn(move || {
                let mut guard = guard;
                let mut done = 0u64;
                loop {
                    let next = {
                        let (lock, cv) = &*inbox2;
                        let Ok(mut b) = lock.lock() else { return };
                        loop {
                            if b.poison {
                                panic!("the guard's thread failed (test)");
                            }
                            if let Some(m) = b.queue.pop_front() {
                                break Some(m);
                            }
                            if b.closed {
                                break None;
                            }
                            b = match cv.wait(b) {
                                Ok(b) => b,
                                Err(_) => return,
                            };
                        }
                    };
                    let Some((meta, cells)) = next else { return };
                    // (tests: slow, or caught for good - closing the inbox
                    // does not end it)
                    let (slow, hang) = inbox2
                        .0
                        .lock()
                        .map_or((Duration::ZERO, false), |b| (b.slow, b.hang));
                    if hang {
                        loop {
                            std::thread::sleep(Duration::from_secs(1));
                        }
                    }
                    if !slow.is_zero() {
                        std::thread::sleep(slow);
                    }
                    guard.update([&cells[0], &cells[1]], meta.head, meta.moving, meta.dt);
                    done += 1;
                    if let Ok(mut v) = out.lock() {
                        *v = (guard.snapshot(), done);
                    }
                }
            })
            .ok();
        GuardThread {
            head,
            inbox,
            veil,
            handle,
            sent: 0,
            merged: 0,
        }
    }

    fn send(&mut self, m: (Meta, [EyeCells; 2])) {
        let (lock, cv) = &*self.inbox;
        if let Ok(mut b) = lock.lock() {
            if b.queue.len() >= GUARD_QUEUE
                && let Some(old) = b.queue.pop_front()
            {
                // (its cells dropped, its time and motion kept: the guard's
                // clock goes on as the frames' did)
                if let Some(next) = b.queue.front_mut() {
                    next.0.dt += old.0.dt;
                    next.0.moving |= old.0.moving;
                } else {
                    b.queue.push_back(old);
                }
                self.merged += 1;
            }
            b.queue.push_back(m);
            self.sent += 1;
            cv.notify_one();
        }
    }

    fn veil(&self) -> Option<Veil> {
        self.veil.lock().ok().map(|v| v.0.clone())
    }

    /// Its thread gone: never started, ended, or failed (its veil poisoned).
    fn dead(&self) -> bool {
        self.handle.as_ref().is_none_or(|h| h.is_finished()) || self.veil.is_poisoned()
    }

    /// Measures handed over and not yet taken (merged ones counted taken).
    fn waiting(&self) -> u64 {
        let done = self.veil.lock().map_or(self.sent, |v| v.1);
        self.sent.saturating_sub(done + self.merged)
    }

    /// Tests: the thread fails as a panic would end it.
    fn poison(&self) {
        let (lock, cv) = &*self.inbox;
        if let Ok(mut b) = lock.lock() {
            b.poison = true;
            cv.notify_one();
        }
    }

    /// Tests: the thread slowed by `slow` a measure, or caught for good.
    fn test_set(&self, slow: Duration, hang: bool) {
        if let Ok(mut b) = self.inbox.0.lock() {
            b.slow = slow;
            b.hang = hang;
        }
    }
}

impl Drop for GuardThread {
    fn drop(&mut self) {
        // (the inbox closed: the thread ends)
        {
            let (lock, cv) = &*self.inbox;
            if let Ok(mut b) = lock.lock() {
                b.closed = true;
            }
            cv.notify_one();
        }
        // (waited for a second at most, then left: a guard caught in a
        // loop never hangs the program's exit - review 12 confirmation,
        // L-2)
        if let Some(h) = self.handle.take() {
            let until = std::time::Instant::now() + JOIN_WAIT;
            while !h.is_finished() && std::time::Instant::now() < until {
                std::thread::sleep(Duration::from_millis(5));
            }
            if h.is_finished() {
                let _ = h.join();
            } else {
                eprintln!(
                    "axross-files-matrix --vr: the flash guard's thread did not end; left behind"
                );
            }
        }
    }
}

/// Where a frame's time went on the frames' thread (ms): the App's work,
/// the city's choice for the eyes, the panel, the eyes' encoding.
#[derive(Clone, Copy, Debug, Default)]
pub struct Parts {
    pub app: f32,
    pub choose: f32,
    pub panel: f32,
    pub eyes: f32,
}

/// A measure kept for the diagnosis of a veil: what it was, its time, each
/// cell's light in both eyes.
type Kept = (Meta, [f32; 2], Vec<[f32; 2]>);

/// What a frame did.
#[derive(Clone, Copy, Debug, Default)]
pub struct Drawn {
    pub moved: Moved,
    /// The guard's veil was on anywhere.
    pub veiled: bool,
}

/// The headset's world: the App, the player, the panel, the eyes'
/// renderers and guard.
pub struct Headset {
    pub app: App,
    pub loco: Locomotion,
    pub desk: Desk,
    pub panel: PanelUi,
    painter: Painter,
    eyes_r: [Renderer; 2],
    guard: Option<(Guard, GpuMeasure)>,
    raster: VeilRaster,
    /// The low detail: one sample a pixel, the designs' cheaper shading (a
    /// headset's default: src/vr/run.rs).
    pub low_detail: bool,
    msaa_ok: bool,
    /// Tests: each frame's measure read back exactly a frame later and
    /// the guard run in line (a headset: on its thread, as it comes).
    sync: bool,
    clock: f32,
    flow: [f32; 4],
    motion: f32,
    /// The rig's jumps, counted ([`FrameData::cut`]).
    cuts: u64,
    last_cam: Option<(Vec3, f32, f32)>,
    last_world_turn: Option<Quat>,
    pub panel_quad: Option<Quad>,
    panel_alpha: f32,
    pub panel_wanted: bool,
    prev: Hands,
    aiming: bool,
    aim_at: Option<Vec3>,
    pending_dt: f32,
    pending_moving: bool,
    /// The eye's place in the world at the last frame, and how long the
    /// head's travel still counts as the view moving.
    last_eye: Option<Vec3>,
    walk_hold: f32,
    /// Frames measured, and the guard's veil reached (frames).
    pub measured: u64,
    pub veiled_frames: u64,
    /// The player's eye as last written to the App's camera, and when the
    /// App's own framing was last followed (as islands grow: at most
    /// every three seconds).
    written: Option<(Vec3, f32)>,
    followed_at: f32,
    /// The App's moves asked for, as last seen.
    moves_seen: u64,
    script_teleport: bool,
    /// A place on the map pointed at (x, z): teleported to next frame.
    map_go: Option<(f32, f32)>,
    /// The folder a scripted [`Act::AddSource`] adds (tests, `--script`).
    pub script_folder: Option<std::path::PathBuf>,
    /// The panel's place eased towards (it follows the head).
    panel_goal: Option<Quad>,
    /// Each trigger as pressed (with its hysteresis), and a panel button
    /// held down.
    trig: [bool; 2],
    panel_down: bool,
    /// The head in the stage, last frame (the diagnosis of a veil).
    last_head: Pose,
    /// The guard's health and its watch: frames not measured (the ring
    /// full), measures merged (its queue full), both lately; when it was
    /// last seen behind, and the measures it had taken then.
    pub unmeasured: u64,
    unmeasured_recent: u64,
    merged_seen: u64,
    behind_for: f32,
    well_for: f32,
    stale_for: f32,
    taken_seen: u64,
    pub health: GuardHealth,
    /// Frames veiled whole because the guard could not vouch for them.
    pub veiled_whole: u64,
    /// The last measures kept (`--vr --frames`: the diagnosis of a veil).
    diag: Option<std::collections::VecDeque<Kept>>,
    /// The last frame's parts.
    pub parts: Parts,
    /// Tests only (as the window's `StartOptions::flash_guard`): the guard
    /// measures and counts as ever, but its veil is not laid - to read
    /// what it would have veiled. Never set by `--vr`.
    #[doc(hidden)]
    pub test_unveiled: bool,
}

impl Headset {
    /// The App for a headset (`opts`: what the window would show; nothing
    /// on a network whatever they ask), the panel, the eyes' renderers for
    /// pictures of `format`.
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        msaa_ok: bool,
        opts: StartOptions,
        sync: bool,
    ) -> Headset {
        let painter = Painter::new(device, queue);
        let panel = PanelUi::new(device, &painter);
        let app = App::for_headset(&panel.ctx, opts);
        let rig = Pose {
            orientation: Quat::IDENTITY,
            position: vec3(0.0, 40.0, 0.0),
        };
        // (the comfort kept from the last start - review 12, I-5)
        let comfort = comfort_of(app.settings.vr_comfort);
        Headset {
            app,
            loco: Locomotion::new(rig, comfort),
            desk: Desk::new(),
            panel,
            painter,
            eyes_r: [
                Renderer::for_eye(device, format, msaa_ok),
                Renderer::for_eye(device, format, msaa_ok),
            ],
            guard: None,
            raster: VeilRaster::default(),
            low_detail: true,
            msaa_ok,
            sync,
            clock: 0.0,
            flow: [0.0; 4],
            motion: 0.0,
            cuts: 0,
            last_cam: None,
            last_world_turn: None,
            panel_quad: None,
            panel_alpha: 0.0,
            panel_wanted: true,
            prev: Hands::default(),
            aiming: false,
            aim_at: None,
            pending_dt: 0.0,
            pending_moving: false,
            last_eye: None,
            walk_hold: 0.0,
            measured: 0,
            veiled_frames: 0,
            written: None,
            followed_at: -10.0,
            moves_seen: 0,
            script_teleport: false,
            map_go: None,
            script_folder: None,
            panel_goal: None,
            trig: [false; 2],
            panel_down: false,
            last_head: Pose {
                orientation: Quat::IDENTITY,
                position: Vec3::ZERO,
            },
            diag: None,
            unmeasured: 0,
            unmeasured_recent: 0,
            merged_seen: 0,
            behind_for: 0.0,
            well_for: 0.0,
            stale_for: 0.0,
            taken_seen: 0,
            health: GuardHealth::Well,
            veiled_whole: 0,
            parts: Parts::default(),
            test_unveiled: false,
        }
    }

    /// Where the guard's veil is now (its weighted middle in the head's
    /// angles, degrees: right and up) and where the panel is - tests' and
    /// CI's diagnosis of a veil.
    pub fn veil_where(&self) -> Option<((f32, f32), (f32, f32))> {
        let v = self.guard.as_ref()?.0.veil()?;
        let h = v.head;
        let (mut sx, mut sy, mut sw) = (0.0f32, 0.0f32, 0.0f32);
        for (i, w) in v.veil.iter().enumerate() {
            if *w > 0.01 {
                let (ax, ay) = h.angles_at([(i % h.w) as f32 + 0.5, (i / h.w) as f32 + 0.5]);
                sx += ax * w;
                sy += ay * w;
                sw += w;
            }
        }
        if sw <= 0.0 {
            return None;
        }
        let panel = self.panel_quad.map_or((f32::NAN, f32::NAN), |q| {
            let d = q.center - self.last_head.position;
            let d = self.last_head.orientation.conj().rotate(d);
            let (ax, ay) = super::angular::angles_of(d.normalized());
            (ax.to_degrees(), ay.to_degrees())
        });
        Some((((sx / sw).to_degrees(), (sy / sw).to_degrees()), panel))
    }

    /// The last measures kept from now on (`--vr --frames`).
    pub fn enable_diagnosis(&mut self) {
        self.diag = Some(std::collections::VecDeque::new());
    }

    /// The light (both eyes) of the head's cell at angles (deg right, up)
    /// over the last measures, with the head's yaw and pitch then (deg).
    pub fn diagnosis_at(&self, ax: f32, ay: f32) -> Vec<String> {
        let (Some(d), Some((g, _))) = (self.diag.as_ref(), self.guard.as_ref()) else {
            return Vec::new();
        };
        let h = g.head();
        let cx = ((ax.to_radians() - h.ax0) / h.cell) as isize;
        let cy = ((h.ay0 - ay.to_radians()) / h.cell) as isize;
        if cx < 0 || cy < 0 || cx as usize >= h.w || cy as usize >= h.h {
            return Vec::new();
        }
        let i = cy as usize * h.w + cx as usize;
        d.iter()
            .map(|(meta, _, lum)| {
                let f = meta.head.rotate(vec3(0.0, 0.0, -1.0));
                let (yaw, pitch) = look_angles(Vec3::ZERO, f);
                let l = lum.get(i).copied().unwrap_or([f32::NAN; 2]);
                format!(
                    "{:.3}/{:.3}@{:.1},{:.1}{}",
                    l[0],
                    l[1],
                    yaw.to_degrees(),
                    pitch.to_degrees(),
                    if meta.moving { "m" } else { "" }
                )
            })
            .collect()
    }

    /// The guard's health this frame (review 12, H-4): dead when its thread
    /// is gone - the picture veiled whole, said, and VR asked to end;
    /// behind when it merged measures or the ring had no room this frame,
    /// or it has taken none for a tenth of a second while they were handed
    /// over - veiled whole until it has kept up for a second.
    fn watch_guard(&mut self, dt: f32) -> GuardHealth {
        let Some((g, _)) = self.guard.as_ref() else {
            return GuardHealth::Well;
        };
        if g.dead() || self.stale_for > HUNG_AFTER {
            if self.health != GuardHealth::Dead {
                eprintln!(
                    "axross-files-matrix --vr: the flash guard stopped: the picture is veiled and VR ends"
                );
                self.app
                    .toast_say("The flash guard stopped: the picture is veiled and VR ends".into());
                self.desk.leave = true;
            }
            self.health = GuardHealth::Dead;
            self.veiled_whole += 1;
            return self.health;
        }
        let merged = g.merged();
        let fell = merged > self.merged_seen || std::mem::take(&mut self.unmeasured_recent) > 0;
        self.merged_seen = merged;
        // (no measure taken for a while though they were handed over: the
        // veil grows old)
        // (what the guard itself says it has taken - a hung one takes
        // nothing however many are merged meanwhile)
        let taken = g
            .taken()
            .unwrap_or_else(|| self.measured.saturating_sub(g.waiting()));
        if g.waiting() > 0 && taken == self.taken_seen {
            self.stale_for += dt;
        } else {
            self.stale_for = 0.0;
        }
        self.taken_seen = taken;
        let behind = fell || self.stale_for > 0.1;
        if behind {
            self.behind_for += dt;
            self.well_for = 0.0;
        } else {
            self.well_for += dt;
        }
        let was = self.health;
        self.health = match was {
            GuardHealth::Well if behind => GuardHealth::Behind,
            GuardHealth::Behind if self.well_for >= 1.0 => GuardHealth::Well,
            h => h,
        };
        if self.health == GuardHealth::Behind {
            self.veiled_whole += 1;
            if was == GuardHealth::Well {
                self.app.toast_say(
                    "The flash guard fell behind: the picture is calmed until it keeps up".into(),
                );
            }
        }
        self.health
    }

    /// Whether the panel's button is held down (by a trigger on it).
    pub fn panel_button_down(&self) -> bool {
        self.panel_down
    }

    /// Tests: the guard's thread fails as a panic would end it.
    #[doc(hidden)]
    pub fn test_fail_guard(&self) {
        if let Some((Guard::Thread(t), _)) = self.guard.as_ref() {
            t.poison();
        }
    }

    /// Tests: the guard's thread slowed by `slow` a measure (zero: as it
    /// is), or caught in a loop for good (`hang`).
    #[doc(hidden)]
    pub fn test_slow_guard(&self, slow: Duration, hang: bool) {
        if let Some((Guard::Thread(t), _)) = self.guard.as_ref() {
            t.test_set(slow, hang);
        }
    }

    /// Measures the guard's thread merged (its queue full), so far.
    pub fn merged(&self) -> u64 {
        self.guard.as_ref().map_or(0, |(g, _)| g.merged())
    }

    /// The guard's veil reached so far (fields).
    pub fn engaged(&self) -> u64 {
        self.guard
            .as_ref()
            .and_then(|(g, _)| g.veil())
            .map_or(0, |v| v.engaged)
    }

    /// The islands standing (with a city).
    pub fn standing(&self) -> usize {
        self.app.islands.iter().filter(|i| i.city.is_some()).count()
    }

    /// A scripted step.
    pub fn act(&mut self, a: Act) {
        match a {
            Act::OpenIsland => {
                self.desk.want_tab = Some(Tab::Islands);
                let biggest = (0..self.app.islands.len())
                    .filter(|&i| self.app.islands[i].city.is_some())
                    .max_by_key(|&i| self.app.islands[i].tree.len());
                if let Some(i) = biggest {
                    self.app.ask_headset_go(HeadsetGo::Island(i));
                }
            }
            Act::TeleportAhead => self.script_teleport = true,
            Act::Inspect => {
                let stood = (0..self.app.islands.len())
                    .filter(|&i| self.app.islands[i].city.is_some())
                    .max_by_key(|&i| self.app.islands[i].tree.len());
                if let Some(i) = stood {
                    let t = &self.app.islands[i].tree;
                    let node = t
                        .root()
                        .children
                        .iter()
                        .copied()
                        .max_by_key(|&c| t.get(c).map_or(0, |n| n.total))
                        .unwrap_or(0);
                    self.app.select(i, node);
                }
                self.desk.want_tab = Some(Tab::Inspector);
            }
            Act::Search => {
                self.desk.want_tab = Some(Tab::Search);
                self.desk.query = "a".into();
                self.app.run_search("a");
            }
            Act::TogglePanel => {
                // (as the menu button: on the panel's clock)
                if self.panel.may_change() {
                    self.panel_wanted = !self.panel_wanted;
                }
            }
            Act::Heights => {
                let m = self.app.size_mode().next();
                self.app.set_size_mode(m);
            }
            Act::Colours => {
                let m = match self.app.color_mode() {
                    crate::city::ColorMode::Type => crate::city::ColorMode::Access,
                    crate::city::ColorMode::Access => crate::city::ColorMode::Type,
                };
                self.app.set_color_mode(m);
            }
            Act::OwnScales => {
                let on = !self.app.settings.size_per_island;
                self.app.set_size_per_island(on);
            }
            Act::Legend => self.desk.want_tab = Some(Tab::Legend),
            Act::SaveSpot => self.app.save_spot(1),
            Act::JumpSpot => self.app.jump_spot(1),
            Act::Home => self.app.home(),
            Act::Overview => self.app.overview(false),
            Act::FrameIsland => {
                if let Some(i) = self.biggest() {
                    self.app.frame_island(i);
                }
            }
            Act::NextHit => self.app.next_hit(true),
            Act::MapGo => {
                if let Some(b) = self.app.world_bounds() {
                    let c = b.center();
                    self.map_go = Some((c.x, c.z));
                }
            }
            Act::Teleport => {
                self.desk.want_tab = Some(Tab::Teleport);
                self.app.teleport_filter = "a".into();
            }
            Act::AddSource => {
                self.desk.want_tab = Some(Tab::Sources);
                if let Some(p) = self.script_folder.clone() {
                    let text = p.to_string_lossy().into_owned();
                    self.app.add_source_text = text.clone();
                    self.app.request_source(&text);
                }
            }
            Act::Settings => {
                self.desk.want_tab = Some(Tab::Settings);
                self.app.settings.bloom = !self.app.settings.bloom;
            }
            Act::Vivid => {
                self.app.ask_vivid(true);
                self.app.answer_vivid(true);
            }
            Act::HeightsViaSettings | Act::OwnScalesViaSettings | Act::AllocatedViaSettings => {
                self.desk.want_tab = Some(Tab::Settings);
                let before = self.app.settings.clone();
                let s = &mut self.app.settings;
                match a {
                    Act::HeightsViaSettings => {
                        let m = crate::layout::SizeMode::from_key(&s.size_mode)
                            .unwrap_or_default()
                            .next();
                        s.size_mode = m.key().into();
                    }
                    Act::OwnScalesViaSettings => s.size_per_island = !s.size_per_island,
                    _ => s.size_by_allocated = !s.size_by_allocated,
                }
                self.app.settings_changed(before);
            }
            Act::OpenOnPc => {
                if self.app.selected.is_some() {
                    self.app.open_selected(crate::app::OpenHow::FileManager);
                }
            }
        }
    }

    /// Whether the eyes are drawn in vivid motion (VR offers it only where
    /// [`super::run::VIVID_IN_VR`]; never now).
    pub fn vivid_drawn(&self) -> bool {
        super::run::VIVID_IN_VR && self.app.vivid()
    }

    /// The island with the most entries (with a city).
    fn biggest(&self) -> Option<usize> {
        (0..self.app.islands.len())
            .filter(|&i| self.app.islands[i].city.is_some())
            .max_by_key(|&i| self.app.islands[i].tree.len())
    }

    /// One frame: `dt` seconds, the eyes, the controllers; each eye drawn
    /// into `targets[k]` (`sizes[k]`) with `enc` (the caller submits it).
    #[allow(clippy::too_many_arguments)]
    pub fn frame(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        enc: &mut wgpu::CommandEncoder,
        dt: f32,
        e: &Eyes,
        hands: &Hands,
        targets: [&wgpu::TextureView; 2],
        sizes: [(u32, u32); 2],
    ) -> Drawn {
        self.clock += dt;
        self.last_head = e.head;
        let t0 = std::time::Instant::now();
        let ms = |t: std::time::Instant| t.elapsed().as_secs_f32() * 1000.0;
        // the App's work of a frame, bounded (a slow disk never holds it)
        self.app.headset_step(APP_BUDGET);
        self.parts.app = ms(t0);
        let view = e.views();
        // (the guard's grid follows the eyes' angles: made anew only when
        // they change - another headset's view, a runtime's setting)
        let hg = HeadGrid::for_eyes(&view);
        if self.guard.as_ref().is_none_or(|(g, _)| {
            let h = g.head();
            h.w != hg.w || h.h != hg.h
        }) {
            let g = if self.sync {
                Guard::Inline(Box::new(StereoGuard::new(hg)))
            } else {
                Guard::Thread(GuardThread::new(hg))
            };
            self.guard = Some((g, GpuMeasure::new(device, hg)));
        }
        let (look, fog) = self.app.far_view();
        let raise = Raise {
            look,
            lens: e.fov[0].lens(),
            height: sizes[0].1 as f32,
            eye: self.loco.rig.point(e.head.position),
        };
        // the App's moves (the first view as islands grow, Home, a spot, a
        // system's district, the Teleport menu, the next hit): one cut there
        self.follow_app(e.head);
        // the menu button: the panel shown or hidden (spaced and faded)
        let menu = hands.hand.iter().any(|h| h.menu);
        if menu && !self.prev.hand.iter().any(|h| h.menu) && self.panel.may_change() {
            self.panel_wanted = !self.panel_wanted;
            if self.panel_wanted {
                self.panel_quad = Some(Quad::before(e.head));
            }
        }
        if self.panel_wanted && self.panel_quad.is_none() {
            self.panel_quad = Some(Quad::before(e.head));
        }
        if std::mem::take(&mut self.desk.bring_panel) {
            self.panel_goal = Some(Quad::before(e.head));
        }
        self.follow_panel(e.head, dt);
        self.panel_alpha = if self.panel_wanted {
            (self.panel_alpha + dt / FADE as f32).min(1.0)
        } else {
            (self.panel_alpha - dt / FADE as f32).max(0.0)
        };
        // the pointing hand: the right where it is tracked
        let mut wishes = Wishes::default();
        // (the trigger with a hysteresis: pressed above 0.7, let go below 0.4
        // - one resting near a threshold sends no press and release pairs;
        // review 12, M-2)
        let trig = [0, 1].map(|k| trigger_held(self.trig[k], hands.hand[k].select));
        let pointer = [1usize, 0]
            .into_iter()
            .find(|&k| hands.hand[k].aim.is_some());
        let mut on_panel = None;
        let mut items: Vec<Item> = Vec::new();
        let mut hover: Option<Hit> = None;
        let rig = self.loco.rig;
        if let Some(k) = pointer
            && let Some(aim) = hands.hand[k].aim
        {
            let o = aim.position;
            let d = aim.dir(vec3(0.0, 0.0, -1.0));
            if self.panel_alpha > 0.5
                && let Some(q) = self.panel_quad
                && let Some((t, uv)) = q.hit(o, d)
            {
                on_panel = Some(uv);
                items.push(Item::Ray {
                    a: rig.point(o),
                    b: rig.point(o + d * t),
                    width: 0.004,
                    color: [0.4, 1.0, 0.5, 0.7],
                });
            } else {
                let ray = Ray {
                    origin: rig.point(o),
                    dir: rig.dir(d),
                };
                hover = self.app.pick_ray(&ray, &raise);
                let end = hover.map_or(8.0, |h| h.t.min(2000.0));
                items.push(Item::Ray {
                    a: ray.origin,
                    b: ray.at(end),
                    width: 0.004 + end * 0.0015,
                    color: [0.3, 0.9, 0.4, 0.45],
                });
                let pressed = trig[k] && !self.trig[k];
                if pressed && let Some(h) = hover {
                    self.app.select(h.island, h.node);
                    if self.desk.tab != Tab::Inspector {
                        self.desk.want_tab = Some(Tab::Inspector);
                    }
                }
                // the teleport's aim: the right stick pushed ahead; let go:
                // there. Its button: there at once.
                let stick = hands.hand[1].stick;
                if k == 1 && stick[1] > 0.7 {
                    self.aiming = true;
                }
                if self.aiming || hands.hand[k].teleport {
                    self.aim_at = landing(&self.app, &ray, &raise);
                }
                if hands.hand[k].teleport && !self.prev.hand[k].teleport {
                    wishes.teleport = self.aim_at;
                }
            }
        }
        // (a button held as the ray leaves the panel is let go there, not
        // left down - review 12, L-7)
        if on_panel.is_none() && self.panel_down {
            self.panel.button(false);
            self.panel_down = false;
        }
        self.panel.point(on_panel);
        if on_panel.is_some() {
            // (on the panel no teleport is aimed or let go: M-4)
            self.aiming = false;
            self.aim_at = None;
            for k in 0..2 {
                if trig[k] != self.trig[k] && Some(k) == pointer {
                    self.panel.button(trig[k]);
                    self.panel_down = trig[k];
                }
            }
            // (the stick scrolls the panel, capped: no faster than eight
            // lines a second)
            if let Some(k) = pointer {
                self.panel.scroll(hands.hand[k].stick[1] * 140.0 * dt);
            }
        } else if pointer.is_none() {
            // (no hand tracked - focus lost to the system's menu, the
            // controllers asleep: what was aimed is dropped, never taken
            // - review 12, M-4)
            self.aiming = false;
            self.aim_at = None;
        } else {
            let stick = hands.hand[1].stick;
            // (a teleport on a release actually seen: the stick was pushed
            // last frame, with the hand tracked)
            let released = self.prev.hand[1].stick[1] >= 0.35 && stick[1] < 0.35;
            if self.aiming && released {
                self.aiming = false;
                wishes.teleport = self.aim_at;
            } else if self.aiming && stick[1] < 0.35 {
                self.aiming = false;
                self.aim_at = None;
            }
            if !self.aiming {
                wishes.turn = stick[0];
            }
            wishes.fly = hands.hand[0].stick;
            wishes.boost = hands.hand.iter().any(|h| h.boost > 0.5);
        }
        if !self.aiming && !hands.hand.iter().any(|h| h.teleport) {
            self.aim_at = None;
        }
        if std::mem::take(&mut self.script_teleport) {
            // (where the head looks, 30 degrees down)
            let w = rig.mul(e.head);
            let f = w.dir(vec3(0.0, 0.0, -1.0));
            let flat = vec3(f.x, 0.0, f.z).normalized();
            let d = (flat * 0.866 - Vec3::Y * 0.5).normalized();
            let ray = Ray {
                origin: w.position,
                dir: d,
            };
            wishes.teleport = landing(&self.app, &ray, &raise);
        }
        // asked from the panel
        if let Some(go) = self.app.take_headset_go() {
            self.go(go, e.head);
        }
        if let Some(right) = self.desk.snap.take() {
            self.loco.request_snap(right);
        }
        if let Some(seated) = self.desk.seated.take() {
            self.loco.set_seated(seated);
        }
        if let Some((x, z)) = self.map_go.take() {
            // (the map: the roof or floor there, else the sea)
            let ray = Ray {
                origin: vec3(x, 20_000.0, z),
                dir: vec3(0.0, -1.0, 0.0),
            };
            wishes.teleport = landing(&self.app, &ray, &raise);
        }
        if wishes.teleport.is_some() || wishes.turn.abs() > 0.7 || wishes.fly != [0.0; 2] {
            // (moved by the player: the App's first view is left alone)
            self.app.auto_frame = false;
        }
        if self.app.settings.reduce_motion {
            // (Reduce motion, the window's setting: no smooth motion in VR)
            self.loco.comfort.smooth_flight = false;
            self.loco.comfort.smooth_turn = false;
        }
        let app = &self.app;
        let solid = |p: Vec3| app.solid_at(p);
        let moved: Moved = self.loco.step(dt, e.head, &wishes, &solid);
        self.prev = *hands;
        self.trig = trig;
        // the head in the world: its turn there (the guard's exact
        // compensation), the shader's calming by how the view moves
        let world_head = self.loco.rig.mul(e.head);
        let fwd = world_head.dir(vec3(0.0, 0.0, -1.0));
        let (yaw, pitch) = look_angles(world_head.position, world_head.position + fwd);
        let cam = Camera {
            pos: world_head.position,
            yaw,
            pitch,
            ..Default::default()
        };
        self.cuts += u64::from(moved.cut);
        let turn_before = self.flow[3];
        self.flow = crate::app::view_flow(self.flow, self.last_cam, &cam, dt, moved.cut);
        // (the turn: the head's - from its pose, roll and all - and the
        // rig's, eased for a head: see ease_turn)
        let turn_now = self
            .last_world_turn
            .map_or(0.0, |q: Quat| q.angle_to(world_head.orientation) / dt);
        self.last_world_turn = Some(world_head.orientation);
        self.flow[3] = if moved.cut {
            turn_before
        } else {
            ease_turn(turn_before, turn_now, dt)
        };
        self.motion = crate::app::view_motion(
            self.motion,
            self.last_cam,
            &cam,
            (world_head.position.y - SEA).max(3.0),
            dt,
            moved.cut,
        );
        self.last_cam = Some((cam.pos, cam.yaw, cam.pitch));
        // the guard: the last measure read, the veil for each eye
        let sync = self.sync;
        let (g, m) = self.guard.as_mut().expect("made above");
        for (meta, cells) in m.read(device, sync) {
            if let Some(d) = self.diag.as_mut() {
                // (each cell's light in both eyes, kept for eight measures)
                let lum: Vec<[f32; 2]> = cells[0]
                    .lum
                    .iter()
                    .zip(&cells[1].lum)
                    .map(|(a, b)| [*a, *b])
                    .collect();
                d.push_back((meta, [self.clock, 0.0], lum));
                if d.len() > 8 {
                    d.pop_front();
                }
            }
            g.take(meta, cells);
            self.measured += 1;
        }
        let veil = g.veil();
        let head_grid = g.head();
        // (the guard's health: a dead thread, or one falling behind - its
        // queue merging measures, the ring not free, no veil made for a
        // tenth of a second - veils the whole picture; dead, VR ends:
        // review 12, H-4, it fails closed)
        let health = self.watch_guard(dt);
        let whole = health != GuardHealth::Well;
        let veiled = whole || veil.as_ref().is_some_and(|v| v.active());
        if veiled {
            self.veiled_frames += 1;
        }
        // the city chosen once for both eyes (their joined view)
        let near = (world_head.position.y * 0.02).clamp(0.1, 40.0);
        let joined = Fov {
            left: (head_grid.ax0 - 0.08).max(-1.4),
            right: (head_grid.ax0 + head_grid.w as f32 * head_grid.cell + 0.08).min(1.4),
            up: (head_grid.ay0 + 0.08).min(1.4),
            down: (head_grid.ay0 - head_grid.h as f32 * head_grid.cell - 0.08).max(-1.4),
        };
        let vp_joined = joined.projection(near).mul(&world_head.view_matrix());
        let moving = moved.travel || moved.cut;
        // (the head travelling - a player stepping about, leaning: what the
        // head's turn does not tell, as a flight - counts as the view
        // moving for the guard, held a quarter of a second: only what
        // changes in place at the same moment counts then, as in flight.
        // Review 12 confirmation, L-1: walking about, near buildings' lit
        // edges shifting by parallax were taken for changes in place and
        // veiled. Flashes in flight are held as before: tests/vr_flash.rs)
        let walked = self
            .last_eye
            .map_or(0.0, |p| (world_head.position - p).length());
        self.last_eye = Some(world_head.position);
        let walking = !moved.cut && dt > 0.0 && walked / dt > WALK_SPEED;
        self.walk_hold = if walking {
            super::guard::MOVING_HOLD
        } else {
            (self.walk_hold - dt.max(0.0)).max(0.0)
        };
        let q = world_head.orientation;
        let raise = Raise {
            eye: world_head.position,
            ..raise
        };
        let t1 = std::time::Instant::now();
        let (instances, opaque, version) = self.app.instances_for(&ViewOf {
            eye: world_head.position,
            frustum: Frustum::from_view_proj(&vp_joined),
            key: [
                world_head.position.x,
                world_head.position.y,
                world_head.position.z,
                q.x + 2.0 * q.w,
                q.y + 2.0 * q.z,
                near,
            ],
            raise,
            moving: moving || self.flow[3] > 1f32.to_radians(),
        });
        self.parts.choose = ms(t1);
        // the panel's picture
        let t2 = std::time::Instant::now();
        let change = match self.desk.want_tab.take() {
            Some(t) if self.panel.may_change() => {
                self.desk.tab = t;
                true
            }
            other => {
                self.desk.want_tab = other;
                false
            }
        };
        self.desk.hover = hover.map(|h| self.app.hit_name(h.island, h.node));
        self.desk.player = (world_head.position, yaw);
        let mut comfort = self.loco.comfort;
        let mut low = self.low_detail;
        {
            let (desk, app) = (&mut self.desk, &mut self.app);
            self.panel.frame(device, queue, enc, dt, change, |ui| {
                desk.ui(ui, app, &mut comfort, &mut low);
            });
        }
        // (seated is the locomotion's to change: a cut on its clock)
        comfort.seated = self.loco.comfort.seated;
        if let Some(p) = self.desk.map_go.take() {
            self.map_go = Some(p);
        }
        self.loco.comfort = comfort;
        self.low_detail = low;
        // (changed: kept for the next start - Reduce motion's taking smooth
        // motion away is not the player's choice and not kept)
        let mut keep = kept_of(self.loco.comfort);
        if self.app.settings.reduce_motion {
            keep.smooth_flight = self.app.settings.vr_comfort.smooth_flight;
            keep.smooth_turn = self.app.settings.vr_comfort.smooth_turn;
        }
        if keep != self.app.settings.vr_comfort {
            self.app.settings.vr_comfort = keep;
            let _ = self.app.save_settings();
        }
        if self.panel_alpha > 0.0
            && let Some(q) = self.panel_quad
        {
            items.insert(
                0,
                Item::Panel {
                    quad: q.corners().map(|c| self.loco.rig.point(c)),
                    fade: self.panel.fade(),
                    alpha: self.panel_alpha,
                },
            );
        }
        if let Some(p) = self.aim_at {
            items.push(Item::Ring {
                p: p + vec3(0.0, 0.05, 0.0),
                radius: 0.6 + (p - world_head.position).length() * 0.01,
                color: if self.loco.cut_ready() {
                    [0.4, 1.0, 0.5, 0.8]
                } else {
                    [0.3, 0.6, 0.35, 0.5]
                },
            });
        }
        self.parts.panel = ms(t2);
        let t3 = std::time::Instant::now();
        let msaa = self.msaa_ok && !self.low_detail;
        let (from, to, k) = self.app.design_now();
        let s = &self.app.settings;
        let design = Design {
            from,
            to,
            k,
            low_detail: self.low_detail,
            rain: s.rain,
            bloom: s.bloom,
            vivid: self.vivid_drawn(),
        };
        let selected = self.app.chosen_box();
        let m = &mut self.guard.as_mut().expect("made above").1;
        for k in 0..2 {
            let eye_world = self.loco.rig.mul(e.stage[k]);
            let view_m = eye_world.view_matrix();
            let size = sizes[k];
            let r = &mut self.eyes_r[k];
            r.xr_targets(device, size, msaa);
            // the veil, the same at the same angles in both eyes
            if whole {
                // (the veil whole, at its strongest: the picture held to
                // its slow average while the guard cannot vouch for it)
                let n = r.xr_veil_grid().n();
                r.xr_set_veil(queue, &vec![VEIL_WHOLE; n]);
            } else if let Some(v) = veil.as_ref().filter(|_| !self.test_unveiled) {
                let bytes =
                    self.raster
                        .for_eye(v, &view[k], world_head.orientation, r.xr_veil_grid());
                r.xr_set_veil(queue, &bytes);
            }
            if let Some(target) = r.xr_overlay() {
                let vp_near = e.fov[k].projection(0.03).mul(&view_m);
                self.painter.paint(
                    queue,
                    enc,
                    target,
                    k,
                    &vp_near,
                    eye_world.position,
                    &e.fov[k],
                    view[k].in_head,
                    &items,
                    Some(&self.panel.bind),
                    self.loco.vignette(),
                    self.loco.blink(),
                );
            }
            let globals = eye_globals(&EyeLook {
                eye: eye_world,
                fov: e.fov[k],
                near,
                clock: self.clock,
                motion: self.motion,
                flow: self.flow,
                look,
                fog,
                hover: hover.map(|h| h.aabb),
                selected,
                design,
            });
            let f = FrameData {
                globals,
                instances: instances.clone(),
                opaque,
                version,
                guard: true,
                dt,
                msaa,
                cut: self.cuts,
                scrolling: false,
                moving,
                bloom: true,
                sky: true,
                overlay: Default::default(),
                city: None,
                guard_sync: false,
            };
            if k == 1 {
                // (the second eye draws the first's instances: uploaded
                // once a frame, not once an eye)
                let (a, b) = self.eyes_r.split_at_mut(1);
                b[0].xr_share_instances(&a[0]);
            }
            let r = &mut self.eyes_r[k];
            r.xr_eye(device, queue, enc, &f, size, targets[k]);
            if let Some(shown) = r.xr_shown() {
                m.encode(device, queue, enc, k, &view[k], shown);
            }
        }
        // the measure, with the frame it measured
        self.pending_dt += dt;
        self.pending_moving |= moving || self.walk_hold > 0.0;
        let meta = Meta {
            head: world_head.orientation,
            dt: self.pending_dt,
            moving: self.pending_moving,
        };
        if m.finish(enc, meta) {
            self.pending_dt = 0.0;
            self.pending_moving = false;
        } else {
            // (no ring slot free: this frame not measured - counted; its
            // time goes on to the next measure)
            self.unmeasured += 1;
            self.unmeasured_recent += 1;
        }
        self.parts.eyes = ms(t3);
        Drawn { moved, veiled }
    }

    /// A move asked from the panel: before a node facing it, or an island
    /// seen whole - one cut, on the cuts' clock.
    fn go(&mut self, go: HeadsetGo, head: Pose) {
        self.app.auto_frame = false;
        let from = self.loco.rig.point(head.position);
        match go {
            HeadsetGo::Node(i, n) => {
                if let Some((feet, face)) = before_node(&self.app, i, n, from) {
                    self.loco.request_place(feet, face);
                }
            }
            HeadsetGo::Island(i) => {
                if let Some(b) = self.app.island_bounds(i) {
                    let (feet, face) = overlook(b);
                    self.loco.request_place(feet, face);
                }
            }
        }
    }

    /// The App's camera moved since the player's eye was written to it (a
    /// move of the App's: the first view, Home, a spot, a system's
    /// district, the Teleport menu, the next hit): the player placed where
    /// it went, facing its way - one cut on the cuts' clock; the App's own
    /// framing of a growing world at most every three seconds, and none
    /// once the player has moved. Then the player's eye written again.
    fn follow_app(&mut self, head: Pose) {
        if let Some((w, wyaw)) = self.written {
            let (p, yaw, _) = self.app.camera.destination();
            let turned = crate::camera::wrap_angle(yaw - wyaw).abs() > 0.02;
            if (p - w).length() > 0.5 || turned {
                let asked = self.app.moves_asked != self.moves_seen;
                self.moves_seen = self.app.moves_asked;
                if !asked && self.app.auto_frame && self.clock - self.followed_at < 3.0 {
                    // (its turn not come: the App's move kept for it)
                    return;
                }
                self.followed_at = self.clock;
                let feet = p - Vec3::Y * head.position.y;
                let face = p + crate::camera::forward_of(yaw, 0.0) * 50.0;
                self.loco.request_place(feet, face);
            }
        }
        let eye = self.loco.rig.mul(head);
        let fwd = eye.dir(vec3(0.0, 0.0, -1.0));
        let (yaw, pitch) = look_angles(eye.position, eye.position + fwd);
        self.app.headset_view(eye.position, yaw, pitch);
        self.written = Some((eye.position, yaw));
    }

    /// The panel eased towards its goal (asked for, or - when it follows -
    /// a place before the head once it is left out of sight): no cut, a
    /// glide over about a second.
    fn follow_panel(&mut self, head: Pose, dt: f32) {
        let Some(q) = self.panel_quad else {
            return;
        };
        if self.loco.comfort.panel_follows && self.panel_goal.is_none() {
            let f = head.dir(vec3(0.0, 0.0, -1.0));
            let to = (q.center - head.position).normalized();
            let flat = |v: Vec3| {
                let v = vec3(v.x, 0.0, v.z);
                if v.length() > 1e-3 { v.normalized() } else { v }
            };
            // (out of the middle of the view: more than 35 degrees aside,
            // or far from where it was put)
            let aside = flat(f).dot(flat(to)) < 35f32.to_radians().cos();
            let far = (q.center - head.position).length() > 3.0;
            if aside || far {
                self.panel_goal = Some(Quad::before(head));
            }
        }
        if let Some(goal) = self.panel_goal {
            let k = (dt / 0.35).min(1.0);
            let mix = |a: Vec3, b: Vec3| a + (b - a) * k;
            let mut n = Quad {
                center: mix(q.center, goal.center),
                right: mix(q.right, goal.right).normalized(),
                up: mix(q.up, goal.up).normalized(),
                size: goal.size,
            };
            if (n.center - goal.center).length() < 0.01 && n.right.dot(goal.right) > 0.9999 {
                n = goal;
                self.panel_goal = None;
            }
            self.panel_quad = Some(n);
        }
    }

    /// Whether the panel is out of the middle of the view (tests).
    pub fn panel_goal(&self) -> Option<Quad> {
        self.panel_goal
    }
}

/// Where a teleport aimed along a world ray lands: a roof or a floor it
/// hits, else the sea.
pub fn landing(app: &App, ray: &Ray, raise: &Raise) -> Option<Vec3> {
    if let Some(h) = app.pick_ray(ray, raise) {
        let p = ray.at(h.t);
        // (on top of what it hit: a roof, a district's floor)
        return Some(vec3(p.x, h.aabb.max.y.max(SEA), p.z));
    }
    if ray.dir.y < -1e-3 {
        let t = (SEA - ray.origin.y) / ray.dir.y;
        if t > 0.0 && t < 20_000.0 {
            return Some(ray.at(t));
        }
    }
    None
}

/// The place before a node to teleport to (at its foot, back from it
/// towards where the player is) and its middle, to face.
pub fn before_node(app: &App, i: usize, id: NodeId, from: Vec3) -> Option<(Vec3, Vec3)> {
    let b = app.node_box(i, id)?;
    let c = b.center();
    let size = (b.max.x - b.min.x).max(b.max.z - b.min.z);
    let mut away = vec3(from.x - c.x, 0.0, from.z - c.z);
    if away.length() < 1e-3 {
        away = vec3(0.0, 0.0, 1.0);
    }
    let p = c + away.normalized() * (size * 0.5 + 6.0 + size * 0.6);
    Some((vec3(p.x, b.min.y.max(SEA), p.z), c))
}

/// Where to stand to see a box whole: at its south edge, high enough,
/// facing its middle.
pub fn overlook(b: Aabb) -> (Vec3, Vec3) {
    let c = b.center();
    let side = (b.max.x - b.min.x).max(b.max.z - b.min.z).max(10.0);
    let h = (b.max.y.max(10.0) * 1.2).clamp(30.0, 600.0) + side * 0.15;
    (vec3(c.x, h, b.max.z + side * 0.25), c)
}
