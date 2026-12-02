//! `axross-files-matrix --vr [FOLDER | --synthetic N | --demo]`: the city
//! in a headset, on the desktop's OpenXR runtime (SteamVR, Monado, WiVRn;
//! a Quest through Steam Link, WiVRn or Meta's link).
//!
//! The folder is walked on this machine first (local disks and mounts
//! only: no axross MCP server, no update check, nothing on a network in
//! this mode), laid out as in the window, then the headset shows it. The
//! files never leave the machine: the runtime gets the eyes' pictures and
//! nothing else.

use super::angular::{EyeView, HeadGrid};
use super::guard::{EyeCells, StereoGuard, Veil, VeilRaster};
use super::input::{Hands, Input, from_xr};
use super::locomotion::{Comfort, Locomotion, Moved, Wishes};
use super::measure::{GpuMeasure, Meta};
use super::panel::{Item, Painter, PanelUi, Quad};
use super::pose::{Fov, Pose, Quat, invert};
use super::session::{Flow, VIEW, Xr};
use crate::camera::{Camera, look_angles};
use crate::city::{self, FrameSet, Hit, IslandCity, Lod, Ring};
use crate::layout::{Params, layout, snapshot};
use crate::math::{Frustum, Ray, Vec3, vec3};
use crate::pick::Bvh;
use crate::render::{FrameData, Globals, Raise, Renderer};
use crate::tree::{Kind, NodeId, Tree};
use crate::walk::{Limits, Source, walk_blocking};
use eframe::wgpu;
use openxr as xr;
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

pub const USAGE: &str =
    "axross-files-matrix --vr [FOLDER | --synthetic N | --demo] [--no-msaa] [--frames N]

The city in a VR headset, through the desktop's OpenXR runtime (SteamVR,
Monado, WiVRn; a Quest through Steam Link, WiVRn or Meta's link). FOLDER is
walked on this machine (default: the home folder); --demo or --synthetic N
show a made-up city (nothing of this machine's is read). Local files only:
no MCP server, no update check, nothing on a network in this mode.

Controllers: the trigger points and chooses (on the panel: clicks; the
stick scrolls it), the right stick pushed ahead aims a teleport (let go:
there), left or right a snap turn of 45 degrees, the left menu button shows
or hides the panel. Smooth turning and flight are in the panel's Comfort
tab (with a vignette). --frames N leaves after N frames drawn (tests: a
session on Monado's simulated headset) and says what was drawn.";

/// Where the city comes from.
#[derive(Clone, Debug, PartialEq)]
pub enum CitySource {
    Folder(PathBuf),
    Synthetic(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub source: CitySource,
    pub msaa: bool,
    /// Leave after this many frames drawn (None: when asked).
    pub frames: Option<u64>,
}

/// The options after `--vr`.
pub fn parse(args: &[OsString]) -> Result<Options, String> {
    let mut source = None;
    let mut msaa = true;
    let mut frames = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.to_str() {
            Some("--demo") => source = Some(CitySource::Synthetic(20_000)),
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
            _ => {
                if source.is_some() {
                    return Err("--vr shows one folder".into());
                }
                source = Some(CitySource::Folder(PathBuf::from(a)));
            }
        }
    }
    let source = match source {
        Some(s) => s,
        None => CitySource::Folder(dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))),
    };
    Ok(Options {
        source,
        msaa,
        frames,
    })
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

/// The city: its tree, its island, where it came from.
pub struct City {
    pub tree: Tree,
    pub island: IslandCity,
    /// The folder walked (None: made up).
    pub root: Option<PathBuf>,
}

impl City {
    pub fn build(src: &CitySource) -> Result<City, String> {
        let (source, name, root) = match src {
            CitySource::Folder(p) => {
                let p = std::fs::canonicalize(p).map_err(|e| format!("{}: {e}", p.display()))?;
                if !p.is_dir() {
                    return Err(format!("{}: not a folder", p.display()));
                }
                let name = p
                    .file_name()
                    .map(|n| n.to_os_string())
                    .unwrap_or_else(|| OsString::from("/"));
                (
                    Source::Local {
                        root: p.clone(),
                        skip: Vec::new(),
                        auto_depth: None,
                    },
                    name,
                    Some(p),
                )
            }
            CitySource::Synthetic(n) => (
                Source::Synthetic { files: *n, seed: 7 },
                OsString::from("synthetic"),
                None,
            ),
        };
        let (tree, _) = walk_blocking(source, Limits::default(), &name);
        let l = layout(&snapshot(&tree), &Params::default());
        let boxes = city::boxes_of(&l);
        let bvh = Bvh::build(&boxes);
        let mut island = IslandCity::new(Ring::Local, Arc::new(l), Arc::new(bvh), Arc::new(boxes));
        island.rebuild(&crate::theme::MATRIX);
        Ok(City { tree, island, root })
    }

    /// The node's path on the disk (None: a made-up city).
    pub fn path_of(&self, id: NodeId) -> Option<PathBuf> {
        let root = self.root.as_ref()?;
        let mut parts = Vec::new();
        let mut at = id;
        while at != 0 {
            let n = self.tree.get(at)?;
            parts.push(n.name.clone());
            at = n.parent;
            if parts.len() > 4096 {
                return None;
            }
        }
        let mut p = root.clone();
        for part in parts.iter().rev() {
            p.push(&**part);
        }
        Some(p)
    }

    /// The name as shown (anonymous mode respected).
    pub fn name_of(&self, id: NodeId) -> String {
        self.tree.get(id).map_or_else(String::new, |n| {
            crate::anon::name(&n.name, Some(n.kind == Kind::Dir))
        })
    }

    fn top(&self) -> f32 {
        self.island.aabb().max.y.max(10.0)
    }
}

/// The panel's tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Inspector,
    Search,
    Viewer,
    Comfort,
}

/// A file's first bytes read off the loop (a slow disk never stalls the
/// headset's frames: the panel says "reading" until they come).
struct Preview {
    node: NodeId,
    rx: Option<std::sync::mpsc::Receiver<String>>,
    text: Option<String>,
}

/// What the panel shows and asks.
struct Desk {
    tab: Tab,
    want_tab: Option<Tab>,
    query: String,
    search: Option<crate::search::Search>,
    selected: Option<NodeId>,
    preview: Option<Preview>,
    /// Asked from the panel this frame.
    teleport_to: Option<NodeId>,
    snap: Option<bool>,
    leave: bool,
    leave_armed: bool,
}

impl Desk {
    fn new() -> Desk {
        Desk {
            tab: Tab::Inspector,
            want_tab: None,
            query: String::new(),
            search: None,
            selected: None,
            preview: None,
            teleport_to: None,
            snap: None,
            leave: false,
            leave_armed: false,
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, city: &City, comfort: &mut Comfort) {
        let green = egui::Color32::from_rgb(90, 230, 120);
        egui::Frame::new()
            .fill(egui::Color32::from_rgba_premultiplied(4, 12, 6, 235))
            .stroke(egui::Stroke::new(1.5, egui::Color32::from_rgb(30, 110, 50)))
            .inner_margin(12.0)
            .show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("files-matrix VR").color(green).strong());
                    ui.separator();
                    for (t, label) in [
                        (Tab::Inspector, "Inspector"),
                        (Tab::Search, "Search"),
                        (Tab::Viewer, "Viewer"),
                        (Tab::Comfort, "Comfort"),
                    ] {
                        let on = self.tab == t || self.want_tab == Some(t);
                        if ui.selectable_label(on, label).clicked() && self.tab != t {
                            self.want_tab = Some(t);
                        }
                    }
                });
                ui.separator();
                match self.tab {
                    Tab::Inspector => self.inspector(ui, city),
                    Tab::Search => self.search_ui(ui, city),
                    Tab::Viewer => self.viewer(ui, city),
                    Tab::Comfort => self.comfort(ui, comfort),
                }
            });
    }

    fn inspector(&mut self, ui: &mut egui::Ui, city: &City) {
        let Some(id) = self.selected else {
            ui.label("Point at a building and pull the trigger.");
            return;
        };
        let Some(n) = city.tree.get(id) else {
            return;
        };
        egui::Grid::new("afm vr inspector")
            .num_columns(2)
            .show(ui, |ui| {
                ui.label("Name");
                ui.label(egui::RichText::new(city.name_of(id)).strong());
                ui.end_row();
                ui.label("Kind");
                ui.label(n.ftype.label());
                ui.end_row();
                ui.label("Size");
                ui.label(human_bytes(n.total));
                ui.end_row();
                if n.kind == Kind::Dir {
                    ui.label("Files");
                    ui.label(n.count.to_string());
                    ui.end_row();
                }
                ui.label("Changed");
                ui.label(if n.mtime > 0 {
                    crate::preview::time_string(n.mtime)
                } else {
                    "-".into()
                });
                ui.end_row();
                if let Some(p) = city.path_of(id) {
                    ui.label("Path");
                    ui.label(crate::anon::path(p.as_os_str()));
                    ui.end_row();
                }
            });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("Teleport there").clicked() {
                self.teleport_to = Some(id);
            }
            if n.kind != Kind::Dir && ui.button("View").clicked() {
                self.want_tab = Some(Tab::Viewer);
            }
        });
    }

    fn search_ui(&mut self, ui: &mut egui::Ui, city: &City) {
        ui.horizontal(|ui| {
            ui.label("Find:");
            ui.label(
                egui::RichText::new(format!("{}_", self.query))
                    .monospace()
                    .strong(),
            );
        });
        // our own keyboard on the panel (no system keyboard: nothing typed
        // leaves the program)
        let mut changed = false;
        for row in ["1234567890", "qwertyuiop", "asdfghjkl.", "zxcvbnm-_ "] {
            ui.horizontal(|ui| {
                for c in row.chars() {
                    let label = if c == ' ' {
                        "space".to_string()
                    } else {
                        c.to_string()
                    };
                    if ui
                        .add(egui::Button::new(label).min_size(egui::vec2(34.0, 28.0)))
                        .clicked()
                        && self.query.len() < 64
                    {
                        self.query.push(c);
                        changed = true;
                    }
                }
            });
        }
        ui.horizontal(|ui| {
            if ui.button("Delete").clicked() {
                self.query.pop();
                changed = true;
            }
            if ui.button("Clear").clicked() {
                self.query.clear();
                changed = true;
            }
        });
        if changed {
            self.search =
                (!self.query.trim().is_empty()).then(|| crate::search::Search::new(&self.query));
        }
        if let Some(s) = self.search.as_mut()
            && !s.done
        {
            s.step(&[Some(&city.tree)], Duration::from_millis(2));
        }
        ui.separator();
        let Some(s) = self.search.as_ref() else {
            return;
        };
        ui.label(format!(
            "{} found{}",
            s.hits.len(),
            if s.done { "" } else { " (still looking)" }
        ));
        egui::ScrollArea::vertical()
            .max_height(ui.available_height())
            .show(ui, |ui| {
                for &(_, id) in s.hits.iter().take(40) {
                    if ui.button(city.name_of(id)).clicked() {
                        self.selected = Some(id);
                        self.teleport_to = Some(id);
                    }
                }
            });
    }

    fn viewer(&mut self, ui: &mut egui::Ui, city: &City) {
        let Some(id) = self.selected else {
            ui.label("Choose a file first.");
            return;
        };
        if crate::anon::on() {
            ui.label("Anonymous names are on: the file's content is not shown.");
            return;
        }
        let Some(path) = city.path_of(id) else {
            ui.label("A made-up city: no file to show.");
            return;
        };
        if city.tree.get(id).is_none_or(|n| n.kind == Kind::Dir) {
            ui.label("A folder.");
            return;
        }
        if self.preview.as_ref().is_none_or(|p| p.node != id) {
            let (tx, rx) = std::sync::mpsc::channel();
            // (read off the loop: a slow or hung disk never stalls the
            // headset's frames)
            let _ = std::thread::Builder::new()
                .name("afm vr preview".into())
                .spawn(move || {
                    let _ = tx.send(read_preview(&path));
                });
            self.preview = Some(Preview {
                node: id,
                rx: Some(rx),
                text: None,
            });
        }
        let Some(p) = self.preview.as_mut() else {
            return;
        };
        if let Some(rx) = &p.rx
            && let Ok(t) = rx.try_recv()
        {
            p.text = Some(t);
            p.rx = None;
        }
        match &p.text {
            None => {
                ui.label("Reading...");
            }
            Some(t) => {
                egui::ScrollArea::vertical()
                    .max_height(ui.available_height())
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(t).monospace().size(13.0));
                    });
            }
        }
    }

    fn comfort(&mut self, ui: &mut egui::Ui, c: &mut Comfort) {
        ui.label("Teleport and snap turns are the default; smooth motion is asked for here.");
        ui.checkbox(&mut c.smooth_turn, "Smooth turning (instead of snap turns)");
        ui.checkbox(&mut c.smooth_flight, "Smooth flight with the left stick");
        ui.checkbox(&mut c.vignette, "Vignette in smooth motion");
        ui.checkbox(&mut c.blink, "A short dim at teleports and snap turns");
        let mut anon = crate::anon::on();
        if ui
            .checkbox(&mut anon, "Anonymous names (for casting and recording)")
            .changed()
        {
            crate::anon::set(
                if anon {
                    crate::anon::Style::Replace
                } else {
                    crate::anon::Style::Off
                },
                None,
            );
        }
        ui.horizontal(|ui| {
            if ui.button("Snap left").clicked() {
                self.snap = Some(false);
            }
            if ui.button("Snap right").clicked() {
                self.snap = Some(true);
            }
        });
        ui.label("Vivid motion is not offered in VR.");
        ui.add_space(12.0);
        if self.leave_armed {
            ui.horizontal(|ui| {
                if ui.button("Yes, leave VR").clicked() {
                    self.leave = true;
                }
                if ui.button("Stay").clicked() {
                    self.leave_armed = false;
                }
            });
        } else if ui.button("Leave VR").clicked() {
            self.leave_armed = true;
        }
    }
}

/// A file's first 16 KB as text or a hex dump (read in-process with the
/// window's own careful readers: no parser of a format).
fn read_preview(path: &std::path::Path) -> String {
    use std::io::Read;
    let mut buf = Vec::new();
    match crate::preview::open_regular(path) {
        Ok(f) => {
            if let Err(e) = f.take(16 * 1024).read_to_end(&mut buf) {
                return format!("It could not be read: {e}");
            }
        }
        Err(e) => return format!("It could not be opened: {e}"),
    }
    if crate::preview::looks_like_text(&buf) {
        crate::preview::safe_text_lines(&buf, 400).0
    } else {
        crate::preview::hex_dump(&buf, 4096)
    }
}

fn human_bytes(n: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    let mut v = n as f64;
    let mut u = 0;
    while v >= 1024.0 && u + 1 < UNITS.len() {
        v /= 1024.0;
        u += 1;
    }
    if u == 0 {
        format!("{n} B")
    } else {
        format!("{v:.1} {}", UNITS[u])
    }
}

/// Where the player stands first: at the city's edge, high enough to see
/// it, looking at its middle.
fn first_rig(city: &City) -> Pose {
    let c = city.island.center();
    let side = city.island.side();
    let h = (city.top() * 1.2).clamp(30.0, 400.0);
    Pose {
        orientation: Quat::IDENTITY,
        position: vec3(c.x, h, c.z + side * 0.6),
    }
}

/// The sea's level (city.wgsl's SEA).
const SEA: f32 = -1.0;

/// Where a teleport aimed along a world ray lands: a roof or a floor it
/// hits, else the sea.
fn landing(city: &City, ray: &Ray, raise: &Raise) -> Option<Vec3> {
    if let Some(h) = city::pick(&[&city.island], ray, raise) {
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

/// The place in front of a node to teleport to: at its foot, back from it
/// towards where the player is.
fn before_node(city: &City, id: NodeId, from: Vec3) -> Option<Vec3> {
    let b = city::node_box(&city.island, id)?;
    let c = b.center();
    let size = (b.max.x - b.min.x).max(b.max.z - b.min.z);
    let mut away = vec3(from.x - c.x, 0.0, from.z - c.z);
    if away.length() < 1e-3 {
        away = vec3(0.0, 0.0, 1.0);
    }
    let p = c + away.normalized() * (size * 0.5 + 6.0 + size * 0.6);
    Some(vec3(p.x, b.min.y.max(SEA), p.z))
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
}

/// The city's uniforms for one eye, in the Matrix theme - as the window's
/// (src/app.rs), but for a headset: the eye's own asymmetric field of view,
/// no scanlines (fixed rows of a display, seen through a lens), no warp,
/// no motion blend, no vivid motion.
pub fn eye_globals(l: &EyeLook) -> Globals {
    let t = &crate::theme::MATRIX;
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
        fog: v4(t.fog, l.fog),
        sky_top: v4(t.sky_top, t.rain_amount),
        sky_horizon: v4(t.sky_horizon, 0.0),
        rain: v4(t.rain, t.bloom),
        edge: v4(t.edge, 1.0),
        grid: v4(t.grid, 1.0),
        highlight: v4(t.highlight, 0.0),
        hover_min,
        hover_max,
        sel_min,
        sel_max,
        params: [0.0, 1.35, 0.0, 0.0],
        look: l.look,
        lens: [l.fov.lens(), l.motion, 0.0, 0.0],
        flow: l.flow,
        // (Matrix drawn alone, in full detail: the designs - Datastream,
        // Lightgrid - are measured in the window, not yet in VR)
        design: Globals::design_alone(t.style, false),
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

/// The eyes' guard on a thread of its own (its fields' counting is a few
/// milliseconds a frame on the head's grid: not on the frames' thread).
/// The frames hand it each measure; it hands back its veil.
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

static QUIT: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
extern "C" fn on_signal(_: libc::c_int) {
    QUIT.store(true, Ordering::SeqCst);
}

fn catch_ctrl_c() {
    #[cfg(unix)]
    // SAFETY: the handler only stores to an atomic.
    unsafe {
        libc::signal(libc::SIGINT, on_signal as *const () as libc::sighandler_t);
        libc::signal(libc::SIGTERM, on_signal as *const () as libc::sighandler_t);
    }
}

/// The eyes this frame (stage space and the head's).
struct Eyes {
    head: Pose,
    stage: [Pose; 2],
    fov: [Fov; 2],
    view: [EyeView; 2],
    raw: [xr::View; 2],
}

fn locate(xr: &Xr, time: xr::Time) -> Option<Eyes> {
    let (flags, views) = xr.session.locate_views(VIEW, time, &xr.stage).ok()?;
    if views.len() != 2
        || !flags.contains(xr::ViewStateFlags::ORIENTATION_VALID)
        || !flags.contains(xr::ViewStateFlags::POSITION_VALID)
    {
        return None;
    }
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
        return None;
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
    let view = [0, 1].map(|k| EyeView {
        fov: fov[k],
        in_head: head
            .orientation
            .conj()
            .mul(stage[k].orientation)
            .normalized(),
    });
    Some(Eyes {
        head,
        stage,
        fov,
        view,
        raw: [views[0], views[1]],
    })
}

fn run(opts: &Options) -> Result<(), String> {
    catch_ctrl_c();
    eprintln!("axross-files-matrix --vr: building the city...");
    let mut city = City::build(&opts.source)?;
    let mut xr = Xr::start("axross-files-matrix").map_err(|e| e.to_string())?;
    eprintln!(
        "axross-files-matrix --vr: {} on {} ({}, {:?})",
        xr.system_name, xr.runtime, xr.adapter_info.name, xr.format
    );
    let input = Input::new(&xr.instance, &xr.session, &xr.enabled).map_err(|e| e.to_string())?;
    eprintln!(
        "axross-files-matrix --vr: controllers: {}",
        input.profiles.join(", ")
    );
    let msaa = opts.msaa && crate::render::msaa_supported(&xr.adapter);
    let mut eyes_r = [
        Renderer::for_eye(&xr.device, xr.format, msaa),
        Renderer::for_eye(&xr.device, xr.format, msaa),
    ];
    let painter = Painter::new(&xr.device, &xr.queue);
    let mut panel = PanelUi::new(&xr.device, &painter);
    let mut guard: Option<(GuardThread, GpuMeasure)> = None;
    let mut raster = VeilRaster::default();
    let mut loco = Locomotion::new(first_rig(&city), Comfort::default());
    let mut desk = Desk::new();
    let side = city.island.side();
    let look = crate::render::far_look(side, city.top());
    let fog = fog_for(side);
    let mut set = FrameSet::default();
    let mut instances: Arc<Vec<city::Instance>> = Arc::new(Vec::new());
    let mut version = 0u64;
    let mut last_time: Option<i64> = None;
    let mut clock = 0.0f32;
    let mut flow = [0.0f32; 4];
    let mut motion = 0.0f32;
    let mut last_cam: Option<(Vec3, f32, f32)> = None;
    let mut last_world_turn: Option<Quat> = None;
    let mut panel_quad: Option<Quad> = None;
    let mut panel_alpha = 0.0f32;
    let mut panel_wanted = true;
    let mut prev = Hands::default();
    let mut aiming = false;
    let mut aim_at: Option<Vec3> = None;
    let mut pending_dt = 0.0f32;
    let mut pending_moving = false;
    let mut drawn = 0u64;
    let mut measured = 0u64;
    loop {
        let enough = opts.frames.is_some_and(|n| drawn >= n);
        match xr.poll(QUIT.load(Ordering::SeqCst) || desk.leave || enough) {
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
        clock += dt;
        let located = if fs.should_render {
            locate(&xr, time)
        } else {
            None
        };
        let Some(e) = located else {
            let _ = xr.frame_stream.end(time, xr.blend, &[]);
            continue;
        };
        // (the guard's grid follows the eyes' angles: made anew only when
        // they change - another headset's view, a runtime's setting)
        let hg = HeadGrid::for_eyes(&e.view);
        if guard
            .as_ref()
            .is_none_or(|(g, _)| g.head.w != hg.w || g.head.h != hg.h)
        {
            guard = Some((GuardThread::new(hg), GpuMeasure::new(&xr.device, hg)));
        }
        // the controllers
        let hands = input.read(&xr.session, &xr.stage, time, xr.floor_offset, xr.focused());
        let mut wishes = Wishes::default();
        let raise = Raise {
            look,
            lens: e.fov[0].lens(),
            height: xr.chains[0].size.1 as f32,
            eye: loco.rig.point(e.head.position),
        };
        // the menu button: the panel shown or hidden (spaced and faded)
        let menu = hands.hand.iter().any(|h| h.menu);
        if menu && !prev.hand.iter().any(|h| h.menu) && panel.may_change() {
            panel_wanted = !panel_wanted;
            if panel_wanted {
                panel_quad = Some(Quad::before(e.head));
            }
        }
        if panel_wanted && panel_quad.is_none() {
            panel_quad = Some(Quad::before(e.head));
        }
        panel_alpha = if panel_wanted {
            (panel_alpha + dt / super::panel::FADE as f32).min(1.0)
        } else {
            (panel_alpha - dt / super::panel::FADE as f32).max(0.0)
        };
        // the pointing hand: the right where it is tracked
        let pointer = [1usize, 0]
            .into_iter()
            .find(|&k| hands.hand[k].aim.is_some());
        let mut on_panel = None;
        let mut ray_items: Vec<Item> = Vec::new();
        let mut hover: Option<Hit> = None;
        if let Some(k) = pointer
            && let Some(aim) = hands.hand[k].aim
        {
            let o = aim.position;
            let d = aim.dir(vec3(0.0, 0.0, -1.0));
            if panel_alpha > 0.5
                && let Some(q) = panel_quad
                && let Some((t, uv)) = q.hit(o, d)
            {
                on_panel = Some(uv);
                ray_items.push(Item::Ray {
                    a: loco.rig.point(o),
                    b: loco.rig.point(o + d * t),
                    width: 0.004,
                    color: [0.4, 1.0, 0.5, 0.7],
                });
            } else {
                let ray = Ray {
                    origin: loco.rig.point(o),
                    dir: loco.rig.dir(d),
                };
                hover = city::pick(&[&city.island], &ray, &raise);
                let end = hover.map_or(8.0, |h| h.t.min(2000.0));
                ray_items.push(Item::Ray {
                    a: ray.origin,
                    b: ray.at(end),
                    width: 0.004 + end * 0.0015,
                    color: [0.3, 0.9, 0.4, 0.45],
                });
                let pressed = hands.hand[k].select > 0.6 && prev.hand[k].select <= 0.6;
                if pressed && let Some(h) = hover {
                    desk.selected = Some(h.node);
                }
                // the teleport's aim: the right stick pushed ahead; let go:
                // there. Its button: there at once.
                let stick = hands.hand[1].stick;
                if k == 1 && stick[1] > 0.7 {
                    aiming = true;
                }
                if aiming || hands.hand[k].teleport {
                    aim_at = landing(&city, &ray, &raise);
                }
                if hands.hand[k].teleport && !prev.hand[k].teleport {
                    wishes.teleport = aim_at;
                }
            }
        }
        panel.point(on_panel);
        if on_panel.is_some() {
            for k in 0..2 {
                let (now, before) = (hands.hand[k].select > 0.6, prev.hand[k].select > 0.6);
                if now != before && Some(k) == pointer {
                    panel.button(now);
                }
            }
            // (the stick scrolls the panel, capped: no faster than eight
            // lines a second)
            if let Some(k) = pointer {
                panel.scroll(hands.hand[k].stick[1] * 140.0 * dt);
            }
        } else {
            let stick = hands.hand[1].stick;
            if aiming && stick[1] < 0.35 {
                aiming = false;
                wishes.teleport = aim_at;
            }
            if !aiming {
                wishes.turn = stick[0];
            }
            wishes.fly = hands.hand[0].stick;
            wishes.boost = hands.hand.iter().any(|h| h.boost > 0.5);
        }
        if !aiming && !hands.hand.iter().any(|h| h.teleport) {
            aim_at = None;
        }
        // asked from the panel
        if let Some(id) = desk.teleport_to.take() {
            wishes.teleport = before_node(&city, id, loco.rig.point(e.head.position));
        }
        if let Some(right) = desk.snap.take() {
            loco.request_snap(right);
        }
        let solid = |p: Vec3| city::solid(&[&city.island], p);
        let moved: Moved = loco.step(dt, e.head, &wishes, &solid);
        prev = hands;
        // the head in the world: its turn there (the guard's exact
        // compensation), the shader's calming by how the view moves
        let world_head = loco.rig.mul(e.head);
        let fwd = world_head.dir(vec3(0.0, 0.0, -1.0));
        let (yaw, pitch) = look_angles(world_head.position, world_head.position + fwd);
        let cam = Camera {
            pos: world_head.position,
            yaw,
            pitch,
            ..Default::default()
        };
        let turn_before = flow[3];
        flow = crate::app::view_flow(flow, last_cam, &cam, dt, moved.cut);
        // (the turn: the head's - from its pose, roll and all - and the
        // rig's, eased for a head: see ease_turn)
        let turn_now =
            last_world_turn.map_or(0.0, |q: Quat| q.angle_to(world_head.orientation) / dt);
        last_world_turn = Some(world_head.orientation);
        flow[3] = if moved.cut {
            turn_before
        } else {
            ease_turn(turn_before, turn_now, dt)
        };
        motion = crate::app::view_motion(
            motion,
            last_cam,
            &cam,
            (world_head.position.y - SEA).max(3.0),
            dt,
            moved.cut,
        );
        last_cam = Some((cam.pos, cam.yaw, cam.pitch));
        // the guard: the last measure read, the veil for each eye
        let (g, m) = guard.as_mut().expect("made above");
        for got in m.read(&xr.device, false) {
            g.send(got);
            measured += 1;
        }
        let veil = g.veil();
        // the city chosen once for both eyes (their joined view)
        let near = (world_head.position.y * 0.02).clamp(0.1, 40.0);
        let joined = Fov {
            left: (g.head.ax0 - 0.08).max(-1.4),
            right: (g.head.ax0 + g.head.w as f32 * g.head.cell + 0.08).min(1.4),
            up: (g.head.ay0 + 0.08).min(1.4),
            down: (g.head.ay0 - g.head.h as f32 * g.head.cell - 0.08).max(-1.4),
        };
        let vp_joined = joined.projection(near).mul(&world_head.view_matrix());
        if let Ok(v) = Arc::try_unwrap(std::mem::take(&mut instances)) {
            set.opaque = v;
        }
        // (districts open and close over a third of a second, as in the
        // window: nothing pops)
        let lod = Lod {
            raise,
            now: clock,
            morph: true,
            ..Lod::default()
        };
        city::select_within(
            &mut [&mut city.island],
            world_head.position,
            &Frustum::from_view_proj(&vp_joined),
            &lod,
            city::FRAME_BUDGET,
            &mut set,
        );
        let mut all = std::mem::take(&mut set.opaque);
        let opaque = all.len() as u32;
        all.append(&mut set.glow);
        instances = Arc::new(all);
        version += 1;
        // the panel's picture
        let mut enc = xr
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("afm vr frame"),
            });
        let change = match desk.want_tab.take() {
            Some(t) if panel.may_change() => {
                desk.tab = t;
                true
            }
            other => {
                desk.want_tab = other;
                false
            }
        };
        let mut comfort = loco.comfort;
        panel.frame(&xr.device, &xr.queue, &mut enc, dt, change, |ui| {
            desk.ui(ui, &city, &mut comfort);
        });
        loco.comfort = comfort;
        let mut items = ray_items;
        if panel_alpha > 0.0
            && let Some(q) = panel_quad
        {
            items.insert(
                0,
                Item::Panel {
                    quad: q.corners().map(|c| loco.rig.point(c)),
                    fade: panel.fade(),
                    alpha: panel_alpha,
                },
            );
        }
        if let Some(p) = aim_at {
            items.push(Item::Ring {
                p: p + vec3(0.0, 0.05, 0.0),
                radius: 0.6 + (p - world_head.position).length() * 0.01,
                color: if loco.cut_ready() {
                    [0.4, 1.0, 0.5, 0.8]
                } else {
                    [0.3, 0.6, 0.35, 0.5]
                },
            });
        }
        // each eye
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
            break;
        }
        let moving = moved.travel || moved.cut;
        for k in 0..2 {
            let eye_world = loco.rig.mul(e.stage[k]);
            let view = eye_world.view_matrix();
            let size = xr.chains[k].size;
            let r = &mut eyes_r[k];
            r.xr_targets(&xr.device, size, msaa);
            // the veil, the same at the same angles in both eyes
            if let Some(v) = &veil {
                let bytes = raster.for_eye(v, &e.view[k], world_head.orientation, r.xr_veil_grid());
                r.xr_set_veil(&xr.queue, &bytes);
            }
            if let Some(target) = r.xr_overlay() {
                let vp_near = e.fov[k].projection(0.03).mul(&view);
                painter.paint(
                    &xr.queue,
                    &mut enc,
                    target,
                    k,
                    &vp_near,
                    eye_world.position,
                    &e.fov[k],
                    e.view[k].in_head,
                    &items,
                    Some(&panel.bind),
                    loco.vignette(),
                    loco.blink(),
                );
            }
            let globals = eye_globals(&EyeLook {
                eye: eye_world,
                fov: e.fov[k],
                near,
                clock,
                motion,
                flow,
                look,
                fog,
                hover: hover.map(|h| h.aabb),
                selected: desk
                    .selected
                    .and_then(|id| city::node_box(&city.island, id)),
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
            let target = &xr.chains[k].views[images[k] as usize];
            r.xr_eye(&xr.device, &xr.queue, &mut enc, &f, size, target);
            if let Some(shown) = r.xr_shown() {
                m.encode(&xr.device, &xr.queue, &mut enc, k, &e.view[k], shown);
            }
        }
        // the measure, with the frame it measured
        pending_dt += dt;
        pending_moving |= moving;
        let meta = Meta {
            head: world_head.orientation,
            dt: pending_dt,
            moving: pending_moving,
        };
        if m.finish(&mut enc, meta) {
            pending_dt = 0.0;
            pending_moving = false;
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
            xr::CompositionLayerProjectionView::new()
                .pose(e.raw[k].pose)
                .fov(e.raw[k].fov)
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
    let engaged = guard
        .as_ref()
        .and_then(|(g, _)| g.veil())
        .map_or(0, |v| v.engaged);
    drop(eyes_r);
    drop(panel);
    drop(painter);
    drop(guard);
    drop(xr);
    eprintln!("axross-files-matrix --vr: left VR");
    if let Some(want) = opts.frames {
        // (the tests' line)
        println!("vr frames drawn {drawn} of {want}, measured {measured}, guard engaged {engaged}");
        if drawn < want {
            return Err(format!("the session ended after {drawn} of {want} frames"));
        }
    }
    Ok(())
}
