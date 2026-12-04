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
}

/// The guard: on a thread of its own in a headset (its fields' counting is
/// a few milliseconds a frame), in line in the tests (every frame's
/// measure taken exactly a frame later).
enum Guard {
    Thread(GuardThread),
    Inline(Box<StereoGuard>),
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
}

/// The eyes' guard on a thread of its own: the frames hand it each
/// measure; it hands back its veil.
struct GuardThread {
    head: HeadGrid,
    tx: Option<std::sync::mpsc::Sender<(Meta, [EyeCells; 2])>>,
    veil: Arc<std::sync::Mutex<Veil>>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl GuardThread {
    fn new(head: HeadGrid) -> GuardThread {
        let (tx, rx) = std::sync::mpsc::channel::<(Meta, [EyeCells; 2])>();
        let guard = StereoGuard::new(head);
        let veil = Arc::new(std::sync::Mutex::new(guard.snapshot()));
        let out = veil.clone();
        let handle = std::thread::Builder::new()
            .name("afm vr guard".into())
            .spawn(move || {
                let mut guard = guard;
                while let Ok((meta, cells)) = rx.recv() {
                    guard.update([&cells[0], &cells[1]], meta.head, meta.moving, meta.dt);
                    if let Ok(mut v) = out.lock() {
                        *v = guard.snapshot();
                    }
                }
            })
            .ok();
        GuardThread {
            head,
            tx: Some(tx),
            veil,
            handle,
        }
    }

    fn send(&self, m: (Meta, [EyeCells; 2])) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(m);
        }
    }

    fn veil(&self) -> Option<Veil> {
        self.veil.lock().ok().map(|v| v.clone())
    }
}

impl Drop for GuardThread {
    fn drop(&mut self) {
        // (the channel closed: the thread ends)
        self.tx = None;
        if let Some(h) = self.handle.take() {
            let _ = h.join();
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
    /// The head in the stage, last frame (the diagnosis of a veil).
    last_head: Pose,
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
        Headset {
            app,
            loco: Locomotion::new(rig, Comfort::default()),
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
            measured: 0,
            veiled_frames: 0,
            written: None,
            followed_at: -10.0,
            moves_seen: 0,
            script_teleport: false,
            map_go: None,
            script_folder: None,
            panel_goal: None,
            last_head: Pose {
                orientation: Quat::IDENTITY,
                position: Vec3::ZERO,
            },
            diag: None,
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
                let pressed = hands.hand[k].select > 0.6 && self.prev.hand[k].select <= 0.6;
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
        self.panel.point(on_panel);
        if on_panel.is_some() {
            for k in 0..2 {
                let (now, before) = (hands.hand[k].select > 0.6, self.prev.hand[k].select > 0.6);
                if now != before && Some(k) == pointer {
                    self.panel.button(now);
                }
            }
            // (the stick scrolls the panel, capped: no faster than eight
            // lines a second)
            if let Some(k) = pointer {
                self.panel.scroll(hands.hand[k].stick[1] * 140.0 * dt);
            }
        } else {
            let stick = hands.hand[1].stick;
            if self.aiming && stick[1] < 0.35 {
                self.aiming = false;
                wishes.teleport = self.aim_at;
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
        let veiled = veil.as_ref().is_some_and(|v| v.active());
        if veiled {
            self.veiled_frames += 1;
        }
        // the city chosen once for both eyes (their joined view)
        let head_grid = g.head();
        let near = (world_head.position.y * 0.02).clamp(0.1, 40.0);
        let joined = Fov {
            left: (head_grid.ax0 - 0.08).max(-1.4),
            right: (head_grid.ax0 + head_grid.w as f32 * head_grid.cell + 0.08).min(1.4),
            up: (head_grid.ay0 + 0.08).min(1.4),
            down: (head_grid.ay0 - head_grid.h as f32 * head_grid.cell - 0.08).max(-1.4),
        };
        let vp_joined = joined.projection(near).mul(&world_head.view_matrix());
        let moving = moved.travel || moved.cut;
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
            if let Some(v) = veil.as_ref().filter(|_| !self.test_unveiled) {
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
                cut: moved.cut,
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
        self.pending_moving |= moving;
        let meta = Meta {
            head: world_head.orientation,
            dt: self.pending_dt,
            moving: self.pending_moving,
        };
        if m.finish(enc, meta) {
            self.pending_dt = 0.0;
            self.pending_moving = false;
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
