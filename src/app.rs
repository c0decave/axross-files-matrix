//! The window: the city in the middle (the 3D view, its labels), the bar
//! above (search, the camera's mode, teleport, sources, settings, the
//! read-only badge), the inspect panel (details and preview of what is
//! chosen), the status line; and everything that streams in - walks,
//! layouts, cache files, axross's server, previews - taken a few
//! milliseconds a frame, so the window never waits.

use crate::cache;
use crate::camera::{Camera, Input, Mode, look_angles};
use crate::city::{self, FrameSet, Hit, Instance, IslandCity, LabelKind, Lod, Ring};
use crate::hw::{self, Machine, Part};
use crate::layout::Placed;
use crate::math::{Aabb, Frustum, Vec3, vec3};
use crate::mcp::{self, Backend, Client};
use crate::mounts::{self, MountKind};
use crate::open::{self, Axross, Launch};
use crate::preview::{self, Content, Preview, Where};
use crate::render::{self, FrameData, Globals, Stats};
use crate::search::Search;
use crate::settings::{self, Settings, Spot};
use crate::systems::SysState;
use crate::theme::{self, Theme};
use crate::tree::{Kind, NodeId};
use crate::update::{Install, UpdateMode};
use crate::update_ui::Answer;
use crate::update_ui::Updater;
use crate::walk::{self, Event, Msg, Walker};
use crate::world::{self, Island, IslandSource, Job, LayoutWorker};
use egui::{Color32, Key, Pos2, Rect, RichText, Sense, Ui, vec2};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

mod device_lost;
mod headset;
mod overlay;
mod viewer_ui;
mod window;
pub use headset::{HeadsetGo, HeadsetWindow, IslandRow};
pub use viewer_ui::ViewerUi;
#[cfg(unix)]
pub use window::close_on_signals;

/// How the program was started.
#[derive(Clone, Debug)]
pub struct StartOptions {
    /// Folders given on the command line: islands of these alone.
    pub paths: Vec<PathBuf>,
    /// Anonymous mode from the start (`--anonymous[=hide|replace]`).
    pub anonymous: Option<crate::anon::Style>,
    /// The demo: its town and computer, nothing of this machine's
    /// (`--demo`), and its size (1: a few hundred thousand entries).
    pub demo: bool,
    pub demo_scale: f32,
    /// A made-up island of this many files.
    pub synthetic: Option<usize>,
    /// The system's mountpoints as islands.
    pub mounts: bool,
    /// Look for axross's MCP server.
    pub mcp: bool,
    /// The machine's island.
    pub hardware: bool,
    /// Frame times to stderr once a second.
    pub frame_stats: bool,
    /// No adaptive level of detail (measurements).
    pub fixed_lod: bool,
    /// The adaptive level of detail follows this frame time (ms) instead
    /// of the wall clock's (tests: the same reading on a busy machine as
    /// on an idle one).
    pub lod_frame_ms: Option<f32>,
    /// A district between block and buildings grows or sinks over a few
    /// frames (off: at once; measurements).
    pub lod_morph: bool,
    /// The level of detail's state shown and logged (`--debug-lod`).
    pub debug_lod: bool,
    /// The system's own trees (/dev, /proc, /sys) read below this root
    /// (tests: a fixture); None: `/` when the mounts are shown.
    pub system_root: Option<PathBuf>,
    /// Where the settings and the cache are (tests: their own).
    pub config_dir: Option<PathBuf>,
    pub cache_dir: Option<PathBuf>,
    pub use_cache: bool,
    /// The machine as tests make it up (None: this one).
    pub machine: Option<Machine>,
    /// Check for updates as the settings say.
    pub updates: bool,
    /// The shaders' clock starts at this time (pictures that can be
    /// compared: the tests).
    pub clock: Option<f32>,
    /// Each frame is this long (seconds), whatever the wall clock says:
    /// a timeline the tests can measure frame by frame.
    pub step: Option<f32>,
    /// The flash guard (off only for the tests that show what it does).
    pub flash_guard: bool,
    /// What the start asks of the system (tests: one that hangs).
    pub probe: Option<Arc<dyn world::Probe>>,
    /// Launches are written here instead of started (tests).
    pub launch_log: Option<Arc<Mutex<Vec<Launch>>>>,
    /// The program started again (after the GPU was lost) is counted here
    /// instead (tests).
    pub restart_log: Option<Arc<Mutex<u32>>>,
    /// What egui drew last frame - handed to the city's renderer, so no
    /// longer in egui's output - kept to be read (tests: every text the
    /// window shows).
    pub keep_drawn: bool,
    /// Each frame waits (two seconds at most) for a preview or a view
    /// being read to come, and the flash guard's measure of a frame is
    /// read back exactly a frame later (tests: what a frame shows does not
    /// follow the machine's load - review 10).
    pub settle_reads: bool,
    /// An Open's check takes this long (tests: a disk that does not answer).
    pub open_check_delay: Option<Duration>,
    /// This axross program instead of the one on the PATH (tests).
    pub axross: Option<PathBuf>,
    /// This program opens files and folders instead of the system's
    /// (tests).
    pub opener: Option<PathBuf>,
    /// A connected MCP client instead of looking for a server (tests).
    pub mcp_client: Option<Arc<Client>>,
    /// How long a system's connect may take (tests: short).
    pub connect_timeout: Option<Duration>,
    /// A headset drives the App (`--vr`, src/vr/; [`App::for_headset`]):
    /// nothing on a network - no axross server, no update check - nothing
    /// opened in a desktop program, and the panel's moves are the
    /// headset's to make ([`App::take_headset_go`]).
    pub headset: bool,
    /// In a headset, axross's local server too (`--vr --axross`, or the
    /// setting asked for in VR): off by default.
    pub headset_axross: bool,
}

impl std::fmt::Debug for dyn world::Probe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Probe")
    }
}

impl Default for StartOptions {
    fn default() -> StartOptions {
        StartOptions {
            paths: Vec::new(),
            anonymous: None,
            demo: false,
            demo_scale: 1.0,
            synthetic: None,
            mounts: true,
            mcp: true,
            hardware: true,
            frame_stats: false,
            fixed_lod: false,
            lod_frame_ms: None,
            lod_morph: true,
            debug_lod: false,
            system_root: None,
            config_dir: None,
            cache_dir: None,
            use_cache: true,
            machine: None,
            updates: true,
            clock: None,
            step: None,
            flash_guard: true,
            probe: None,
            launch_log: None,
            restart_log: None,
            keep_drawn: false,
            settle_reads: false,
            open_check_delay: None,
            axross: None,
            opener: None,
            mcp_client: None,
            connect_timeout: None,
            headset: false,
            headset_axross: false,
        }
    }
}

/// axross's MCP server, as far as it is known.
#[derive(Clone, Debug)]
pub enum McpState {
    Off,
    Looking,
    NotFound,
    Failed(String),
    Connected {
        label: String,
        /// The command line it was started with (said in Sources).
        command: String,
        client: Arc<Client>,
        /// The saved connections and protocols, or why the server cannot
        /// list them.
        systems: Result<mcp::Systems, String>,
    },
}

/// Why axross's server is not there, when this program says so itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ServerEnd {
    Ended,
    GaveUp(u32),
}

impl ServerEnd {
    fn words(self) -> String {
        let said = match self {
            ServerEnd::Ended => t!("error.server.ended"),
            ServerEnd::GaveUp(n) => gave_up_server(n),
        };
        shown_reason(&said)
    }
}

/// The setting's word for the answer "may it check without asking".
fn consent_key(always: bool) -> &'static str {
    if always { "always" } else { "ask" }
}

/// What the search for axross's server found: the client, how it was
/// started, its backends and saved profiles.
type McpFound = (
    Arc<Client>,
    String,
    String,
    Vec<Backend>,
    Result<mcp::Systems, String>,
);

enum Bg {
    /// A server connect's result (its number: one from a connect given
    /// up - the demo came, the server was shut down - is dropped).
    Mcp(u64, Result<McpFound, Option<String>>),
    Preview(u64, NodeId, Box<Preview>),
    Opened(Result<String, String>),
    /// What a start's thread found (its number: one before the demo
    /// came is dropped).
    Startup(u64, Box<world::Startup>),
    Axross(Axross, Option<settings::AxrossProbe>),
    /// The default program's check (the Open's number: one from before
    /// anonymous mode changed is dropped).
    OpenChecked(u64, Box<OpenCheck>),
    /// A folder to add, made whole and looked at (or why not).
    /// A folder for Sources looked at (the start's number it was asked
    /// in: one asked before the demo came is dropped).
    SourceChecked(u64, Result<CheckedSource, String>),
    /// The walk cache's size, measured again (Settings shows it).
    CacheUsage((u64, usize)),
    /// The file looked at again right before it is opened: still the one
    /// that was checked (or asked about)?
    OpenRechecked(u64, PathBuf, bool),
    CachePruned(cache::Pruned, (u64, usize)),
    /// A system's connect came back (its attempt: a cancelled one's late
    /// answer is dropped).
    SystemOpened {
        name: String,
        attempt: u64,
        result: Result<mcp::Opened, String>,
    },
    /// The systems listed again.
    Systems(Result<mcp::Systems, String>),
    /// Fonts for the scripts egui's own do not draw (found on a thread).
    Fonts(Vec<(String, Vec<u8>)>),
    /// The viewer's file, read (its opening's number).
    Viewer(u64, Box<Result<crate::viewer::View, String>>),
    /// A text's next window for the viewer.
    ViewerMore(u64, Result<(Vec<String>, Option<u64>), String>),
}

/// A row of the Teleport menu's systems.
#[derive(Clone, Debug)]
pub struct SysRow {
    pub name: String,
    /// The name as shown (anonymous mode: made up or hidden).
    pub shown: String,
    sign: &'static str,
    family: String,
    color: Color32,
    where_: String,
    pub state: SysState,
    label: String,
    has_island: bool,
}

/// The Teleport menu's cached rows.
#[derive(Default)]
struct TeleportCache {
    key: (u64, String),
    stamp: Option<Instant>,
    rows: std::rc::Rc<Vec<SysRow>>,
    hits: HitFilter,
}

/// The search hits the menu's filter takes, found a little each frame.
#[derive(Default)]
struct HitFilter {
    query: String,
    search: String,
    scanned: usize,
    matched: Vec<u32>,
}

/// An island's districts for the Teleport menu, largest first (at most
/// 108), made again when its tree changed - at most once a second while it
/// grows.
fn island_districts<'a>(
    isl: &Island,
    cache: &'a mut std::collections::HashMap<u64, (usize, Instant, Vec<NodeId>)>,
) -> &'a [NodeId] {
    let len = isl.tree.len();
    let stale = cache
        .get(&isl.id)
        .is_none_or(|(l, at, _)| *l != len && at.elapsed() > Duration::from_secs(1));
    if stale {
        let root = isl.tree.root();
        let mut kids: Vec<NodeId> = root
            .children
            .iter()
            .copied()
            .filter(|c| isl.tree.nodes[*c as usize].kind == Kind::Dir)
            .collect();
        kids.sort_by_key(|c| std::cmp::Reverse(isl.tree.nodes[*c as usize].total));
        kids.truncate(108);
        cache.insert(isl.id, (len, Instant::now(), kids));
    }
    &cache[&isl.id].2
}

/// A view the city's boxes are chosen for ([`App::choose_instances`]): the
/// eye, what it sees, what identifies the view (the same key, the same
/// world: nothing chosen again), how far things are raised, whether it
/// moves.
#[derive(Clone, Copy, Debug)]
pub struct ViewOf {
    pub eye: Vec3,
    pub frustum: Frustum,
    pub key: [f32; 6],
    pub raise: render::Raise,
    pub moving: bool,
}

/// A flight waiting for its target: an island to stand, a district of it
/// to be read (a spot inside a remote system).
#[derive(Clone, Debug)]
pub struct PendingFly {
    pub island: u64,
    /// The path from the island's root (raw names).
    pub path: Vec<Vec<u8>>,
    pub deadline: Instant,
    pub what: String,
}

/// Where the hover's tip (`size`) stands by the pointer `p`: below right,
/// else another corner - never over an island's title (its state and
/// reason stay readable), always inside the view.
pub fn hover_tip_at(p: Pos2, size: egui::Vec2, view: Rect, titles: &[Rect]) -> Pos2 {
    let tries = [
        vec2(14.0, 10.0),
        vec2(14.0, -10.0 - size.y),
        vec2(-14.0 - size.x, 10.0),
        vec2(-14.0 - size.x, -10.0 - size.y),
        vec2(14.0, 28.0),
        vec2(14.0, -28.0 - size.y),
    ];
    let inside = |at: Pos2| {
        let r = Rect::from_min_size(at - vec2(4.0, 2.0), size);
        let dx = (view.left() - r.left()).max(0.0) + (view.right() - r.right()).min(0.0);
        let dy = (view.top() - r.top()).max(0.0) + (view.bottom() - r.bottom()).min(0.0);
        at + vec2(dx, dy)
    };
    for d in tries {
        let at = inside(p + d);
        let r = Rect::from_min_size(at - vec2(4.0, 2.0), size);
        if !titles.iter().any(|t| t.intersects(r)) {
            return at;
        }
    }
    inside(p + tries[0])
}

/// An island's title as drawn: its state's reason on a line of its own
/// (wrapped inside the window, never cut off at its edge).
pub fn title_text(caption: &str) -> String {
    caption
        .replacen("  · failed: ", "\nfailed: ", 1)
        .replacen("  · cached (", "\ncached (", 1)
}

/// How fast the view moves, eased (0 still .. 1 fast): its turn (radians
/// a second) and its travel against how near things are (`clearance`:
/// the height over the roofs and the ground, or a few metres among walls -
/// what sweeps across the picture), from 0.25 to 1.5 a second; eased (a
/// quarter of a second up, half a second down); a cut is no motion.
pub fn view_motion(
    before: f32,
    last: Option<(Vec3, f32, f32)>,
    cam: &crate::camera::Camera,
    clearance: f32,
    dt: f32,
    cut: bool,
) -> f32 {
    view_motion_rising(before, last, cam, clearance, dt, cut, 0.25)
}

/// [`view_motion`], rising over `up` seconds (the motion's blend follows a
/// turn or a flight within a few frames as it starts - lagging, the first
/// frames of a turn swept the picture unblended).
pub fn view_motion_rising(
    before: f32,
    last: Option<(Vec3, f32, f32)>,
    cam: &crate::camera::Camera,
    clearance: f32,
    dt: f32,
    cut: bool,
    up: f32,
) -> f32 {
    let Some((pos, yaw, pitch)) = last else {
        return 0.0;
    };
    if cut || dt <= 0.0 {
        return before;
    }
    // (and the bank's change: a curved flight's roll turns the picture too)
    let turn =
        crate::camera::wrap_angle(cam.yaw - yaw).abs() + (cam.pitch - pitch).abs() + cam.roll_turn;
    let travel = (cam.pos - pos).length() / clearance.min(cam.pos.y).max(3.0);
    if travel > 2.0 {
        // (a jump - a teleport - is no motion either)
        return before;
    }
    let rate = (turn + travel) / dt;
    let now = crate::math::smoothstep((rate - 0.25) / 1.25);
    // (eased both ways - over a quarter of a second up, half a second
    // down: what the motion tones down changes slowly itself, never a
    // flicker of its own when a flight starts, stops or stutters)
    let tau = if now >= before { up } else { 0.5 };
    before + (now - before) * (1.0 - (-dt / tau).exp())
}

/// How far the picture as shown is blended with its own slow average for
/// a view moving `motion` fast (0..1, [`view_motion`]): from none below
/// 0.12 (a slow drift, a flight at an ordinary pace near the ground) to
/// 0.55 from 0.42 (a turn with Q or E, a fast flight).
pub fn motion_blend(motion: f32) -> f32 {
    0.55 * crate::math::smoothstep((motion - 0.12) / 0.3)
}

/// How the view moves (for the city's shader to calm what streams past):
/// the eye's velocity (m/s) and how fast the view turns (radians a
/// second), from the camera `last` frame and now, `dt` seconds apart;
/// eased like [`view_motion`] (a quarter of a second up, half a second
/// down), and a jump - a teleport, a cut - is no motion.
pub fn view_flow(
    before: [f32; 4],
    last: Option<(Vec3, f32, f32)>,
    cam: &crate::camera::Camera,
    dt: f32,
    cut: bool,
) -> [f32; 4] {
    let Some((pos, yaw, pitch)) = last else {
        return [0.0; 4];
    };
    if cut || dt <= 0.0 {
        return before;
    }
    // (and the bank's change: a curved flight's roll turns the picture too)
    let turn =
        crate::camera::wrap_angle(cam.yaw - yaw).abs() + (cam.pitch - pitch).abs() + cam.roll_turn;
    let moved = cam.pos - pos;
    // (faster than 2 km/s, or a turn of more than a radian in a frame: a
    // jump, not a flight)
    if moved.length() / dt > 2000.0 || turn > 1.0 {
        return before;
    }
    let now = [moved.x / dt, moved.y / dt, moved.z / dt, turn / dt];
    let speed = |f: &[f32; 4]| vec3(f[0], f[1], f[2]).length() * 0.01 + f[3];
    // (it follows a motion that starts at once - the calming is there in
    // the first frames of a turn or a dive - and lets go slowly)
    let tau = if speed(&now) >= speed(&before) {
        0.04
    } else {
        0.5
    };
    let k = 1.0 - (-dt / tau).exp();
    let mut out = before;
    for (o, n) in out.iter_mut().zip(now) {
        *o += (n - *o) * k;
    }
    out
}

/// A folder for Sources, looked at: made whole (links and `..` resolved),
/// and the local islands' folders made whole too (`islands`: as given,
/// as they are).
#[derive(Debug)]
pub struct CheckedSource {
    root: PathBuf,
    islands: Vec<(PathBuf, PathBuf)>,
}

/// Looks at a folder for Sources (on a thread: a dead mount holds only
/// it): a folder that is there - no file, nothing missing - made whole;
/// the islands' `roots` made whole each within a second (one that does
/// not answer is taken as given).
pub fn check_source(path: &std::path::Path, roots: Vec<PathBuf>) -> Result<CheckedSource, String> {
    let root = match std::fs::canonicalize(path) {
        Ok(p) if p.is_dir() => p,
        Ok(p) => {
            return Err(t!("source.no_folder", path = shown_path(p.as_os_str())));
        }
        Err(e) => return Err(format!("{}: {e}", shown_path(path.as_os_str()))),
    };
    let (tx, rx) = std::sync::mpsc::channel();
    let n = roots.len();
    for r in roots {
        let tx = tx.clone();
        let _ = std::thread::Builder::new()
            .name("afm-source-check".into())
            .spawn(move || {
                let real = std::fs::canonicalize(&r).unwrap_or_else(|_| r.clone());
                let _ = tx.send((r, real));
            });
    }
    let until = Instant::now() + Duration::from_secs(1);
    let mut islands = Vec::new();
    while islands.len() < n {
        match rx.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(pair) => islands.push(pair),
            Err(_) => break,
        }
    }
    Ok(CheckedSource { root, islands })
}

/// The demo town's seed (the same town every time).
pub const DEMO_SEED: u64 = 2026;

/// The start's options for the demo: nothing of this machine's - no
/// mounts, no folders, its own computer, its own server, no cache.
fn demo_options(opts: &mut StartOptions) {
    opts.paths.clear();
    opts.mounts = false;
    opts.synthetic = None;
    opts.hardware = true;
    opts.use_cache = false;
    opts.machine = Some(crate::hw::demo_machine());
    opts.mcp = true;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    opts.mcp_client = crate::demo_mcp::start(DEMO_SEED, opts.demo_scale, now).ok();
}

/// The demo's settings: the defaults, never written - nothing of the
/// user's (folders added, spots, the server's command, axross, the types
/// opened without asking); of theirs only what the eye needs: less motion.
/// (Vivid motion never: the demo is shown to others.)
pub fn demo_settings(user: &Settings) -> Settings {
    Settings {
        reduce_motion: user.reduce_motion,
        // (the language chosen: a menu in another is no way to show it)
        language: user.language.clone(),
        // (the design and the low detail too: how it looks, nothing of
        // the machine's)
        theme: user.theme.clone(),
        low_detail: user.low_detail,
        hint_seen: user.hint_seen,
        demo_offered: true,
        update_mode: "off".into(),
        ..Settings::default()
    }
}

/// The demo's tour: a camera that shows the program by itself, step by
/// step with a caption each, round and round - any key, click or drag
/// takes the camera back.
#[derive(Clone, Debug, Default)]
pub struct Tour {
    pub step: usize,
    /// When the step began (the window's clock).
    pub since: Option<f32>,
}

/// The tour's steps: what the camera does, and what is said.
pub fn tour_steps() -> [(&'static str, String); 6] {
    [
        ("overview", t!("tour.overview")),
        ("home", t!("tour.home")),
        ("search", t!("tour.search")),
        ("system", t!("tour.system")),
        ("machine", t!("tour.machine")),
        ("free", t!("tour.free")),
    ]
}

/// A row of the Teleport menu the keyboard can take.
#[derive(Clone, Debug)]
enum TpGo {
    System(String),
    Place(usize, NodeId),
    Spot(usize),
    /// (the search's hit at this index)
    Hit(usize),
}

/// How often an ended server is started again by itself.
pub const SERVER_RESTARTS: u32 = 5;

/// How long a server must have run for its ending to start the count of
/// restarts afresh.
pub const SERVER_STEADY: Duration = Duration::from_secs(60);

/// After axross's server ended, having run for `lived` (if it came up):
/// the count of starts again in a row, and how long before the next (none:
/// given up). A server that ran a minute starts the count afresh.
pub fn next_restart(count: u32, lived: Option<Duration>) -> (u32, Option<Duration>) {
    let count = if lived.is_some_and(|l| l >= SERVER_STEADY) {
        1
    } else {
        count + 1
    };
    (
        count,
        (count <= SERVER_RESTARTS).then(|| server_backoff(count)),
    )
}

/// What is said of a server that ended again after `n` starts again.
pub fn gave_up_server(n: u32) -> String {
    t!("error.server.gave_up", count = n as u64)
}

/// How long before the `n`th start again (1 first): 2, 4, 8 ... 60 s.
pub fn server_backoff(n: u32) -> Duration {
    Duration::from_secs((1u64 << n.clamp(1, 6)).min(60))
}

/// The first `n` of a list, and how many more ("a, b, c and 7 more").
pub fn shortlist(items: &[String], n: usize) -> String {
    let mut s = items.iter().take(n).cloned().collect::<Vec<_>>().join(", ");
    if items.len() > n {
        s.push_str(&format!(
            " {}",
            t!("list.and_more", count = (items.len() - n) as u64)
        ));
    }
    s
}

/// `~` and `~/x` as the home folder and below it (else as given).
pub fn expand_home(text: &str, home: Option<&std::path::Path>) -> PathBuf {
    match (text, home) {
        ("~", Some(h)) => h.to_path_buf(),
        (t, Some(h)) if t.starts_with("~/") => h.join(&t[2..]),
        (t, _) => PathBuf::from(t),
    }
}

/// The axross this program works with best: it opens paths and saved
/// connections from the command line, and its MCP server lists every
/// protocol and frees a given-up connect's slot at once.
pub const AXROSS_VERSION: &str = "0.15.186";

/// A node's name as shown, at most `max` characters - through anonymous
/// mode (see [`crate::anon`]): every file and folder name the window shows
/// goes through here (a folder's said to be one when hidden).
fn node_name(n: &crate::tree::Node, max: usize) -> String {
    if crate::anon::on() {
        cut(crate::anon::name(&n.name, Some(n.kind == Kind::Dir)), max)
    } else {
        crate::tree::display_name(&n.name, max)
    }
}

/// A path (or any text of the machine's: a command line) as shown.
fn shown_path(p: &std::ffi::OsStr) -> String {
    if crate::anon::on() {
        crate::anon::path(p)
    } else {
        crate::tree::display_text(p)
    }
}

/// Text that names a person's things (a saved connection, a host, a user,
/// a machine's part) as shown: `what` it is.
fn shown_text(text: &str, what: &str, max: usize) -> String {
    if crate::anon::on() {
        crate::anon::text(text, what)
    } else {
        crate::wire::shown(text, max)
    }
}

/// A server's or a system's words (an error, why a connection cannot be
/// opened) as shown: in anonymous mode only what kind of trouble it is -
/// the words may name a profile, a host, a user, a path.
pub fn shown_reason(text: &str) -> String {
    if !crate::anon::on() {
        return text.to_string();
    }
    let l = text.to_lowercase();
    let kind = if l.contains("resolv") || l.contains("name or service") || l.contains("gaierror") {
        t!("reason.resolve")
    } else if l.contains("refused") {
        t!("reason.refused")
    } else if l.contains("time") && l.contains("out") || l.contains("in time") {
        t!("reason.timeout")
    } else if l.contains("secret")
        || l.contains("password")
        || l.contains("unlock")
        || l.contains("key")
    {
        t!("reason.secret")
    } else if l.contains("denied") || l.contains("permission") {
        t!("reason.denied")
    } else if l.contains("ended") || l.contains("server") {
        t!("reason.server")
    } else {
        t!("reason.failed")
    };
    t!("reason.hidden", kind = kind)
}

/// The GPU's name as shown: in anonymous mode only its API (the model
/// is a part's model, as the machine's are).
pub fn shown_adapter(text: &str) -> String {
    shown_adapter_hiding(text, false)
}

/// The adapter as shown, its name kept back in anonymous mode or when
/// `hide` (the demo: shown to others).
pub fn shown_adapter_hiding(text: &str, hide: bool) -> String {
    if !crate::anon::on() && !hide {
        return text.to_string();
    }
    let api = text.split(" · ").next().unwrap_or("");
    if api.is_empty() || api == text {
        t!("shown.gpu")
    } else {
        format!("{api} · {}", t!("shown.gpu"))
    }
}

/// An island's title as shown: in anonymous mode its kind and number.
fn shown_title(isl: &Island) -> String {
    if !crate::anon::on() {
        return isl.title.clone();
    }
    let kind = match (&isl.source, isl.hw.is_some()) {
        (_, true) => "this computer",
        (IslandSource::Mcp { backend, .. }, _) if backend.profile.is_some() => "system",
        (IslandSource::Mcp { .. }, _) => "backend",
        (IslandSource::Local { .. }, _) => "disk",
        _ => "island",
    };
    match crate::anon::style() {
        crate::anon::Style::Replace if isl.hw.is_none() => crate::anon::text(&isl.title, kind),
        _ => format!("{} {}", anon_kind_words(kind), isl.id),
    }
}

/// An island's kind in the language (the made-up names keep the English
/// word: they are the same in every language).
fn anon_kind_words(kind: &str) -> String {
    match kind {
        "this computer" => t!("island.kind.computer"),
        "system" => t!("island.kind.system"),
        "backend" => t!("island.kind.backend"),
        "disk" => t!("island.kind.disk"),
        _ => t!("island.kind.island"),
    }
}

/// Whether a value says only an amount ("16 GiB", "3.2 GHz", "4 cores"):
/// nothing of a person's in it.
fn numbers_only(v: &str) -> bool {
    const UNITS: [&str; 14] = [
        "b", "kib", "mib", "gib", "tib", "kb", "mb", "gb", "tb", "mhz", "ghz", "%", "cores",
        "threads",
    ];
    v.split_whitespace().all(|w| {
        let w = w
            .trim_matches(|c: char| c == ',' || c == '(' || c == ')')
            .to_ascii_lowercase();
        w.chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == '-' || c == '/')
            || UNITS.contains(&w.as_str())
    })
}

/// `s` cut to `max` characters (an ellipsis when cut).
fn cut(s: String, max: usize) -> String {
    if s.chars().count() <= max {
        s
    } else {
        let mut t: String = s.chars().take(max.saturating_sub(1)).collect();
        t.push('…');
        t
    }
}

/// "1 island", "2 islands", "0 islands".
pub fn islands_n(n: u64) -> String {
    t!("count.islands", count = n)
}
/// "1 entry", "2 entries".
pub fn entries_n(n: u64) -> String {
    t!("count.entries", count = n)
}
/// "1 file", "2 files".
pub fn files_n(n: u64) -> String {
    t!("count.files", count = n)
}
/// "1 hit", "2 hits".
pub fn hits_n(n: u64) -> String {
    t!("count.hits", count = n)
}

/// How long an Open's check may take before the window says the disk
/// does not answer.
pub const OPEN_PATIENCE: Duration = Duration::from_millis(1500);

/// How the chosen thing is to be opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenHow {
    Axross,
    DefaultProgram,
    FileManager,
}

/// A path to open with the default program, and why it needs a question
/// first (None: it does not).
#[derive(Clone, Debug)]
pub struct OpenCheck {
    pub path: PathBuf,
    pub risk: Option<open::Risk>,
    /// What it was when checked.
    pub id: Option<open::Identity>,
}

/// The question before opening (shown as a dialog).
#[derive(Clone, Debug, PartialEq)]
pub enum OpenAsk {
    /// The default program would run or trust something.
    Risky {
        path: PathBuf,
        why: String,
        /// A type this program does not know: "do not ask again" may be
        /// ticked for it.
        unknown: Option<String>,
        /// What it was when asked about (opened only if it still is).
        id: Option<open::Identity>,
    },
    /// axross cannot open it: why, and the local path the default
    /// program could open instead (if there is one).
    NoAxross { why: String, path: Option<PathBuf> },
    /// A system needs a password or key passphrase axross has not stored
    /// (the matrix never asks for one).
    Unlock { name: String },
    /// axross's server holds as many systems open as it may: `name` could
    /// not be opened; `open` are the open ones, least recently visited
    /// first.
    TooMany { name: String, open: Vec<String> },
}

struct PreviewJob {
    island: u64,
    node: NodeId,
    at: Where,
    name: String,
    size: u64,
    is_dir: bool,
}

/// The preview worker: one preview at a time, and of the requests waiting
/// only the newest (choosing ten files fast reads one, not ten).
/// Previews read at once (each on a thread of its own); one that has not
/// answered for [`PREVIEW_ABANDON`] counts no more - a file on a dead mount
/// holds its thread, never the others' - up to [`PREVIEW_ALIVE`] threads
/// in all.
const PREVIEW_THREADS: usize = 3;
const PREVIEW_ABANDON: Duration = Duration::from_secs(5);
const PREVIEW_ALIVE: usize = 24;
/// A request that waited this long for a free thread gets a fresh one
/// (three previews stuck on a dead mount never hold up a healthy one for
/// [`PREVIEW_ABANDON`]).
const PREVIEW_PATIENCE: Duration = Duration::from_millis(300);

/// Whether the dispatcher may start a preview now: threads under way
/// `ages` ago, the request waiting `waited`.
pub fn preview_may_start(ages: &[Duration], waited: Duration) -> bool {
    if ages.len() >= PREVIEW_ALIVE {
        return false;
    }
    let busy = ages.iter().filter(|a| **a < PREVIEW_ABANDON).count();
    busy < PREVIEW_THREADS || waited >= PREVIEW_PATIENCE
}

/// The preview dispatcher: of the requests waiting only the newest is
/// read, on a thread of its own.
fn preview_worker(rx: Receiver<PreviewJob>, tx: Sender<Bg>, wake: walk::Wake) {
    // (the threads under way: when each started)
    let running: Arc<Mutex<Vec<(u64, Instant)>>> = Arc::new(Mutex::new(Vec::new()));
    let mut waiting: Option<PreviewJob> = None;
    let mut since = Instant::now();
    let mut next_id = 0u64;
    loop {
        let next = if waiting.is_some() {
            rx.recv_timeout(Duration::from_millis(50)).ok()
        } else {
            match rx.recv() {
                Ok(j) => Some(j),
                Err(_) => return,
            }
        };
        if waiting.is_none() {
            since = Instant::now();
        }
        if let Some(j) = next {
            waiting = Some(j);
        }
        while let Ok(newer) = rx.try_recv() {
            waiting = Some(newer);
        }
        if waiting.is_none() {
            continue;
        }
        {
            let r = running.lock().unwrap_or_else(|p| p.into_inner());
            let ages: Vec<Duration> = r.iter().map(|(_, at)| at.elapsed()).collect();
            if !preview_may_start(&ages, since.elapsed()) {
                continue;
            }
        }
        let Some(job) = waiting.take() else { continue };
        next_id += 1;
        let id = next_id;
        running
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push((id, Instant::now()));
        let (tx, wake, running) = (tx.clone(), wake.clone(), running.clone());
        let started = std::thread::Builder::new()
            .name("afm-preview".into())
            .spawn(move || {
                crate::diag::register_thread();
                let _phase = crate::diag::phase("preview a file");

                let p = preview::load(&job.at, &job.name, job.size, job.is_dir);
                running
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .retain(|(k, _)| *k != id);
                let _ = tx.send(Bg::Preview(job.island, job.node, Box::new(p)));
                wake();
            });
        if started.is_err() {
            return;
        }
    }
}

struct PreviewView {
    island: u64,
    node: NodeId,
    /// The chosen file's preview is still coming (what is shown is the
    /// one before, if any).
    loading: bool,
    preview: Option<Preview>,
    /// Which file `preview` is of (island, node): the one before while
    /// the chosen file's is read - its details are not the chosen one's.
    of: Option<(u64, NodeId)>,
    texture: Option<egui::TextureHandle>,
}

/// What a pick under the pointer was made for: the pointer, the camera,
/// the view's shape, and the world's version.
type PickKey = ([f32; 8], u64);

/// Where a frame's own work went (milliseconds; the last frame).
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameParts {
    pub pick_ms: f32,
    pub lod_ms: f32,
    pub labels_ms: f32,
}

/// How long what was said stays said (seconds of the window's clock).
pub(crate) const TOAST_SECONDS: f32 = 6.0;

/// Frame times (seconds), the last two hundred.
#[derive(Default)]
pub struct FrameTimes {
    pub frames: std::collections::VecDeque<f32>,
    pub work: std::collections::VecDeque<f32>,
    last: Option<Instant>,
    reported: Option<Instant>,
}

impl FrameTimes {
    fn push(&mut self, work: f32) {
        let now = Instant::now();
        if let Some(l) = self.last {
            self.frames.push_back((now - l).as_secs_f32());
            self.work.push_back(work);
            while self.frames.len() > 200 {
                self.frames.pop_front();
                self.work.pop_front();
            }
        }
        self.last = Some(now);
    }
    pub fn mean_ms(v: &std::collections::VecDeque<f32>) -> f32 {
        if v.is_empty() {
            0.0
        } else {
            v.iter().sum::<f32>() / v.len() as f32 * 1000.0
        }
    }
    pub fn p95_ms(v: &std::collections::VecDeque<f32>) -> f32 {
        if v.is_empty() {
            return 0.0;
        }
        let mut s: Vec<f32> = v.iter().copied().collect();
        s.sort_by(f32::total_cmp);
        s[(s.len() * 95 / 100).min(s.len() - 1)] * 1000.0
    }
}

pub struct App {
    pub settings: Settings,
    settings_path: PathBuf,
    pub opts: StartOptions,
    theme: &'static Theme,
    /// A change of design under way: the design it changes from, how far
    /// it is (0..1; 1: none) and when it was last moved on (the window's
    /// clock) - both drawn and mixed over [`DESIGN_SECONDS`], moved on by
    /// a thirtieth of a second a frame at most: a frame that took long (a
    /// design's pipelines made for the first time) holds the mix where it
    /// was, never jumps it.
    design_from: &'static Theme,
    design_k: f32,
    design_clock: f32,
    /// The design egui's look was last set for.
    visuals_key: &'static str,
    pub islands: Vec<Island>,
    next_id: u64,
    walk_tx: Sender<Msg>,
    walk_rx: Receiver<Msg>,
    cache_tx: Sender<(u64, Option<(i64, crate::tree::Tree)>)>,
    cache_rx: Receiver<(u64, Option<(i64, crate::tree::Tree)>)>,
    bg_tx: Sender<Bg>,
    bg_rx: Receiver<Bg>,
    preview_jobs: Sender<PreviewJob>,
    layout: LayoutWorker,
    wake: walk::Wake,
    pub camera: Camera,
    frame_set: FrameSet,
    instances: Arc<Vec<Instance>>,
    opaque: u32,
    version: u64,
    world_version: u64,
    seen: (u64, [f32; 6]),
    pub lod: Lod,
    beams: Vec<Instance>,
    pub hover: Option<Hit>,
    pub selected: Option<(usize, NodeId)>,
    sel_box: Option<Aabb>,
    pub search: Option<Search>,
    pub search_text: String,
    search_index: usize,
    focus_search: bool,
    /// The Teleport menu's filter takes the keyboard next frame (T).
    focus_filter: bool,
    preview: Option<PreviewView>,
    /// A preview that came before its turn (the window's one clock:
    /// [`overlay::UI_GAP`]).
    preview_waiting: Option<(u64, NodeId, Box<Preview>)>,
    pub mcp: McpState,
    machine: Option<Machine>,
    sampler: Option<hw::Sampler>,
    pub teleport_open: bool,
    pub settings_open: bool,
    pub sources_open: bool,
    pub help_open: bool,
    pub ask_mode_open: bool,
    /// Vivid motion's warning, waiting for its answer.
    pub vivid_ask: bool,
    /// Quit asked while an update is written or its start watched: the
    /// question shown; and the answer "quit" given (the next close goes).
    pub quit_ask: bool,
    allow_quit: bool,
    /// What was said last, and when (the window's clock, [`App::time`]).
    toast: Option<(String, f32)>,
    pub times: FrameTimes,
    /// The last frame's parts (milliseconds): picking under the pointer,
    /// the level of detail and the instances, the labels.
    pub parts: FrameParts,
    /// The last pick under the pointer and what it was made for.
    last_pick: Option<(PickKey, Option<Hit>)>,
    render_stats: Option<Arc<Mutex<Stats>>>,
    has_gpu: bool,
    /// egui's wgpu renderer (the textures it lends the city's overlay).
    render_state: Option<eframe::egui_wgpu::RenderState>,
    /// This frame's city callback, for everything egui draws after it
    /// ([`overlay`]).
    overlay_frame: Option<overlay::OverlayFrame>,
    /// What egui drew last frame ([`StartOptions::keep_drawn`]).
    drawn: Vec<egui::epaint::ClippedShape>,
    /// When the viewer's content last jumped (a page, a scroll by the
    /// keys).
    /// What egui draws cross-fades ([`App::cross_fade`]): since when,
    /// and how many have begun.
    ui_fade_at: f32,
    ui_fade_id: u64,
    /// The file chosen last frame: another one cross-fades.
    faded_selected: Option<(usize, NodeId)>,
    /// The tests': the viewer's jumps shown at once, not half a second
    /// apart (the flash guard alone between them and the eye).
    pub viewer_jumps_free: bool,
    /// Window keys pressed before their turn (see [`App::keys`]).
    windows_waiting: Vec<(overlay::Win, bool)>,
    /// Why the settings could not be saved last (said once:
    /// [`App::say_unsaved`]).
    unsaved: std::cell::RefCell<Option<String>>,
    unsaved_said: bool,
    /// What windows and views were open last frame: a change cross-fades
    /// ([`App::cross_fade`]).
    ui_state: u64,
    /// Frames running the last overlay was kept (a texture not ready).
    overlay_kept: u32,
    /// Set by wgpu when the GPU's device is lost (a driver reset, the GPU
    /// taken away): the window is started again ([`device_lost`]).
    pub device_lost: Arc<std::sync::atomic::AtomicBool>,
    device_lost_handled: bool,
    /// Why the server is gone (with [`McpState::Failed`]).
    server_end: Option<ServerEnd>,
    updater: Updater,
    captured: bool,
    started: Instant,
    last_frame: Instant,
    last_teleport: f32,
    frames: u64,
    queued_teleport: Option<(Vec3, f32, f32)>,
    /// A teleport to an island's node waiting its turn.
    queued_target: Option<(usize, NodeId)>,
    placed_sides: Vec<f32>,
    view_rect: Rect,
    pub last_frame_instances: usize,
    /// The tests' flashing signal (0..1 over the picture; 0 in use).
    pub test_signal: f32,
    /// Which of the tests' pictures flashes, and its two sizes (0: the
    /// whole picture; see post.wgsl's test_picture).
    pub test_pattern: [f32; 3],
    /// The tests' "the same view standing still": the view's motion taken
    /// as none (false in use).
    pub test_still: bool,
    /// The window's size (kept for the next start).
    window_size: Option<[f32; 2]>,
    /// The start's thread has not answered yet.
    pub starting: bool,
    /// The start's number (the demo starts anew).
    startup_gen: u64,
    /// What is known of axross (the program).
    pub axross: Axross,
    /// The beams need placing again (an island moved).
    beams_dirty: bool,
    /// The camera jumped this frame (the veil's ground is cleared), and
    /// how often it has ([`render::FrameData::cut`]).
    cut: bool,
    cuts: u64,
    /// Until the camera is moved by hand, it frames the biggest city (the
    /// first view): which island and at which size it framed.
    pub auto_frame: bool,
    framed: Option<(u64, f32, [f32; 2])>,
    /// The island kept framed (None: the biggest city).
    frame_on: Option<u64>,
    /// The 3D view's width / height (last frame).
    view_aspect: f32,
    /// How fast the view moves (0 still .. 1 fast; eased), and where the
    /// camera was the frame before.
    pub motion: f32,
    /// How the view moves: the eye's velocity and its turn ([`view_flow`]).
    pub flow: [f32; 4],
    /// The level of detail's knob the budget of boxes ended with last.
    budget_collapse: f32,
    /// A change of look under way (draw on).
    morphing: bool,
    /// Districts between block and buildings (chosen again, drawn on).
    forming: bool,
    /// How fast the view moves, as the motion's blend follows it (a turn
    /// at once, travel eased in; held half a second).
    blend_motion: f32,
    /// Until when the blend holds (the window's clock).
    blend_held: f32,
    /// `--debug-lod`'s counts.
    lod_debug: LodDebug,
    /// When the look last changed, and a change waiting for its turn.
    look_last: f32,
    /// A headset's search pillars as shown, and when they last changed
    /// (review 12 confirmation, L-4: [`App::step_pillars`]).
    pillar_hits: Vec<(usize, NodeId)>,
    pillar_last: f32,
    look_pending: Option<LookChange>,
    /// The viewer (a file opened in the city), its openings counted, when
    /// the last one was, one waiting for its turn (SWAP_GAP).
    pub viewer: Option<ViewerUi>,
    viewer_seq: u64,
    viewer_last: f32,
    viewer_pending: Option<(usize, NodeId)>,
    /// Ctrl held alone since (the window's clock), and whether another key
    /// went with it while held.
    ctrl_since: Option<f32>,
    ctrl_used: bool,
    /// The demo's tour while it runs, and when its town last "changed".
    pub tour: Option<Tour>,
    demo_touched: f32,
    /// Pixels a point.
    ppp: f32,
    last_cam: Option<(Vec3, f32, f32)>,
    /// How long the movement keys have moved nothing, and whether that
    /// was said.
    stuck_for: f32,
    stuck_said: bool,
    /// When the wheel last changed the flight's speed (said for a moment).
    /// (the window's clock, [`App::time`])
    pub speed_said: Option<f32>,
    /// Where the islands' titles stand on the screen (the hover's tip
    /// keeps off them).
    title_rects: Vec<Rect>,
    /// The last frame's view and projection and its time: how fast each
    /// label moves on the screen.
    labels_before: Option<(crate::math::Mat4, f32)>,
    /// The flight's speed as said (the bar, the wheel's note): new digits
    /// four times a second at most - changing every frame they flicker.
    speed_shown: std::cell::Cell<(f32, f32)>,
    /// The open question, if one is shown.
    pub open_ask: Option<OpenAsk>,
    /// An Open's check under way: since when, and whether its slowness was
    /// said (a disk that does not answer).
    open_waiting: Option<(Instant, bool)>,
    /// The server connects' number (see [`Bg::Mcp`]).
    mcp_gen: u64,
    /// The Opens' number: anonymous mode turned on or off makes every Open
    /// still under way (its checks on their threads) one of the past.
    open_gen: u64,
    /// Its "do not ask again for this type" box.
    pub trust_type: bool,
    /// The Sources window's "add a folder" field.
    pub add_source_text: String,
    /// The window has the keyboard (None: not known).
    focused: bool,
    /// Minimised or hidden.
    hidden: bool,
    /// The colour legend is shown.
    pub legend_open: bool,
    /// How much bigger the machine's island is drawn.
    pub machine_scale: f32,
    /// The Teleport menu's cached rows, and districts per island.
    tp_cache: TeleportCache,
    tp_districts: std::collections::HashMap<u64, (usize, Instant, Vec<NodeId>)>,
    /// Counts up whenever the systems are listed anew.
    systems_version: u64,
    /// The Teleport menu's filter (across systems, islands, spots, hits).
    pub teleport_filter: String,
    /// The Teleport menu by keyboard: the row the arrows are on (None: the
    /// filter; Enter takes the first row), the rows of the last frame,
    /// Enter pressed, the cursor moved this frame, the filter's id.
    pub tp_cursor: Option<usize>,
    tp_rows: usize,
    tp_enter: bool,
    tp_moved: bool,
    tp_filter_id: Option<egui::Id>,
    tp_go: Vec<TpGo>,
    tp_taken: Option<TpGo>,
    /// The systems being opened or opened, by profile name.
    pub live: std::collections::HashMap<String, crate::systems::Live>,
    /// The systems' list as last known from a server that ended (shown,
    /// marked as old, until it is back), how often it was started again,
    /// and when it is next.
    stale_systems: Option<mcp::Systems>,
    server_restarts: u32,
    server_restart_at: Option<Instant>,
    /// When the server last came up (its restarts are counted afresh
    /// once it has run a minute).
    server_up_at: Option<Instant>,
    /// The systems that were open when the server ended: opened again
    /// when it is back.
    reopen: Vec<String>,
    attempts: u64,
    /// A flight waiting for its target.
    pub pending_fly: Option<PendingFly>,
    /// The axross on the PATH opens its connection manager from the
    /// command line.
    axross_manager: bool,
    /// A system to open again once the systems are listed again.
    retry_after_refresh: Option<String>,
    egui_ctx: egui::Context,
    /// The fallback fonts are in (tests wait for them).
    pub fonts_ready: bool,
    /// The fonts found were given up after a frame failed with them.
    pub fonts_dropped: bool,
    /// The next frame fails as a damaged font would (tests).
    pub test_font_failure: bool,
    /// The cache folder's size and files (once pruned).
    cache_usage: Option<(u64, usize)>,
    /// Settings was open last frame (its opening measures the cache).
    settings_shown: bool,
    cache_clearing: bool,
    /// A move the headset's panel asked for ([`App::take_headset_go`]).
    headset_go: Option<HeadsetGo>,
    /// Moves asked for (Home, Frame, the overview, a spot, a teleport, a
    /// flight, a system): a headset follows them at once, the first
    /// view's own framing of a growing world less often.
    pub moves_asked: u64,
    /// Everything this App asked of the outside - axross's server looked
    /// for, the axross program asked, a program started, an update
    /// checked: the one way to each (review 12, M-3: a headset without
    /// axross's opt-in asks nothing - its tests read this, not names).
    pub asked: Arc<Mutex<Vec<Asked>>>,
    asked_updates: bool,
    /// When the open question on screen came (a headset's settling time).
    open_ask_since: Option<f32>,
}

/// What an App asked of the outside ([`App::asked`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    /// axross's MCP server looked for (and started: a program, which may
    /// reach the network).
    Server,
    /// The axross program run to ask what it opens.
    AxrossProbe,
    /// A program started on the desktop (its path).
    Launch(PathBuf),
    /// The updater let loose (it reaches the network).
    Updates,
}

fn now_secs() -> i64 {
    crate::layout::now_secs()
}

impl App {
    pub fn with_context(
        ctx: &egui::Context,
        mut opts: StartOptions,
        render_stats: Option<Arc<Mutex<Stats>>>,
    ) -> App {
        crate::ensure_catalogs();
        // (egui's own Quit keys off: Ctrl+Q - with Shift or Alt as well -
        // closed the window there, past the question and the exact keys;
        // Quit's keys are the window's: `keys::take_quit`)
        ctx.options_mut(|o| o.quit_shortcuts.clear());
        if opts.demo {
            demo_options(&mut opts);
        }
        let config = opts.config_dir.clone().unwrap_or_else(settings::config_dir);
        let settings_path = config.join(settings::FILE);
        // (the demo: settings of its own - nothing of the user's folders,
        // spots, server or axross; the user's file only looked at, never
        // set aside or copied)
        let (settings, loaded) = if opts.demo {
            (
                demo_settings(&settings::peek(&settings_path)),
                settings::Loaded::Read,
            )
        } else {
            settings::load(&settings_path)
        };
        // anonymous mode first of all: nothing is shown before it holds
        let style = opts.anonymous.unwrap_or(if settings.anonymous_at_start {
            crate::anon::Style::parse(&settings.anonymous_style)
                .unwrap_or(crate::anon::Style::Replace)
        } else {
            crate::anon::Style::Off
        });
        crate::anon::set(style, settings.anonymous_seed);
        let theme = theme::find(&settings.theme);
        ctx.set_visuals(theme::visuals(theme));
        // (a character no font has is drawn as a box - in a test harness
        // too, which would stop at it)
        ctx.set_missing_glyph_policy(egui::MissingGlyphPolicy::Tofu);
        ctx.global_style_mut(|s| {
            s.spacing.item_spacing = vec2(8.0, 6.0);
            s.spacing.button_padding = vec2(8.0, 4.0);
        });
        let wake_ctx = ctx.clone();
        let wake: walk::Wake = Arc::new(move || wake_ctx.request_repaint());
        let (walk_tx, walk_rx) = channel();
        let (cache_tx, cache_rx) = channel();
        let (bg_tx, bg_rx) = channel();
        let layout = LayoutWorker::start(wake.clone());
        let (preview_jobs, preview_rx) = channel();
        {
            let (tx, wake) = (bg_tx.clone(), wake.clone());
            let _ = std::thread::Builder::new()
                .name("afm-preview".into())
                .spawn(move || preview_worker(preview_rx, tx, wake));
        }
        let mut camera = Camera {
            speed: settings.fly_speed,
            sensitivity: settings.mouse_sensitivity,
            invert_y: settings.invert_y,
            ..Camera::default()
        };
        camera.set_mode(Mode::Orbit);
        let has_gpu = render_stats.is_some();
        let mut updater = Updater::new(Install::current());
        if !opts.updates {
            // (tests and measurements: nothing goes to the network)
            updater.open = false;
        }
        let mut app = App {
            settings,
            settings_path,
            theme,
            design_from: theme,
            design_k: 1.0,
            design_clock: 0.0,
            visuals_key: theme.key,
            islands: Vec::new(),
            next_id: 1,
            walk_tx,
            walk_rx,
            cache_tx,
            cache_rx,
            bg_tx,
            bg_rx,
            preview_jobs,
            layout,
            wake,
            camera,
            frame_set: FrameSet::default(),
            instances: Arc::new(Vec::new()),
            opaque: 0,
            version: 0,
            world_version: 1,
            seen: (0, [0.0; 6]),
            lod: Lod::default(),
            beams: Vec::new(),
            hover: None,
            selected: None,
            sel_box: None,
            search: None,
            search_text: String::new(),
            search_index: 0,
            focus_search: false,
            focus_filter: false,
            preview: None,
            preview_waiting: None,
            mcp: McpState::Off,
            machine: None,
            sampler: None,
            teleport_open: false,
            settings_open: false,
            sources_open: false,
            help_open: false,
            ask_mode_open: false,
            vivid_ask: false,
            quit_ask: false,
            allow_quit: false,
            toast: None,
            times: FrameTimes::default(),
            parts: FrameParts::default(),
            last_pick: None,
            render_stats,
            has_gpu,
            render_state: None,
            overlay_frame: None,
            drawn: Vec::new(),
            ui_fade_at: f32::MIN,
            ui_fade_id: 0,
            faded_selected: None,
            viewer_jumps_free: false,
            ui_state: 0,
            overlay_kept: 0,
            windows_waiting: Vec::new(),
            unsaved: Default::default(),
            unsaved_said: false,
            device_lost: Default::default(),
            device_lost_handled: false,
            server_end: None,
            updater,
            captured: false,
            started: Instant::now(),
            last_frame: Instant::now(),
            last_teleport: -10.0,
            frames: 0,
            queued_teleport: None,
            queued_target: None,
            placed_sides: Vec::new(),
            view_rect: Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0)),
            last_frame_instances: 0,
            test_signal: 0.0,
            test_pattern: [0.0; 3],
            test_still: false,
            window_size: None,
            starting: false,
            startup_gen: 0,
            axross: Axross::Looking,
            beams_dirty: false,
            cut: false,
            cuts: 0,
            auto_frame: true,
            framed: None,
            frame_on: None,
            view_aspect: 1.6,
            motion: 0.0,
            flow: [0.0; 4],
            budget_collapse: 0.0,
            morphing: false,
            forming: false,
            blend_motion: 0.0,
            blend_held: 0.0,
            lod_debug: LodDebug::default(),
            look_last: -10.0,
            pillar_hits: Vec::new(),
            pillar_last: -10.0,
            look_pending: None,
            viewer: None,
            viewer_seq: 0,
            viewer_last: -10.0,
            viewer_pending: None,
            ctrl_since: None,
            ctrl_used: false,
            tour: None,
            demo_touched: 0.0,
            ppp: 1.0,
            last_cam: None,
            stuck_for: 0.0,
            stuck_said: false,
            speed_said: None,
            title_rects: Vec::new(),
            labels_before: None,
            speed_shown: std::cell::Cell::new((0.0, -10.0)),
            open_ask: None,
            open_waiting: None,
            open_gen: 0,
            mcp_gen: 0,
            trust_type: false,
            add_source_text: String::new(),
            focused: true,
            hidden: false,
            legend_open: true,
            machine_scale: 1.0,
            tp_cache: TeleportCache::default(),
            tp_districts: std::collections::HashMap::new(),
            systems_version: 0,
            teleport_filter: String::new(),
            tp_cursor: None,
            tp_rows: 0,
            tp_enter: false,
            tp_moved: false,
            tp_filter_id: None,
            tp_go: Vec::new(),
            tp_taken: None,
            live: std::collections::HashMap::new(),
            stale_systems: None,
            server_restarts: 0,
            server_restart_at: None,
            server_up_at: None,
            reopen: Vec::new(),
            attempts: 0,
            pending_fly: None,
            axross_manager: false,
            retry_after_refresh: None,
            egui_ctx: ctx.clone(),
            fonts_ready: false,
            fonts_dropped: false,
            test_font_failure: false,
            cache_usage: None,
            settings_shown: false,
            cache_clearing: false,
            headset_go: None,
            moves_asked: 0,
            asked: Default::default(),
            asked_updates: false,
            open_ask_since: None,
            opts,
        };
        if let settings::Loaded::Salvaged { keys, backup } = &loaded {
            let kept = backup.as_ref().map_or(String::new(), |b| {
                t!("settings_file.kept_as", path = shown_path(b.as_os_str()))
            });
            app.toast(t!(
                "settings_file.salvaged",
                keys = shortlist(keys, 6),
                kept = kept
            ));
        }
        if let settings::Loaded::NotOurs(p) = &loaded {
            app.toast(t!(
                "settings_file.not_ours",
                path = shown_path(p.as_os_str())
            ));
        }
        if let settings::Loaded::SetAside(p) = loaded {
            app.toast(t!(
                "settings_file.set_aside",
                path = shown_path(p.as_os_str())
            ));
        }
        app.ask_mode_open = app.settings.ask_mode_before_flight;
        {
            // (scanned on a thread: the window never waits for it)
            let (tx, wake) = (app.bg_tx.clone(), app.wake.clone());
            crate::fonts::find_in_background(move |f| {
                let _ = tx.send(Bg::Fonts(f));
                wake();
            });
        }
        app.tour = app.opts.demo.then(Tour::default);
        app.populate();
        app
    }

    /// Notes what was asked of the outside ([`App::asked`]).
    fn note_asked(&self, a: Asked) {
        if let Ok(mut v) = self.asked.lock()
            && v.len() < 256
        {
            v.push(a);
        }
    }

    /// Seconds since the start (the simulated timeline when the options
    /// give a step).
    pub fn time(&self) -> f32 {
        match self.opts.step {
            Some(step) => self.frames as f32 * step,
            None => self.started.elapsed().as_secs_f32(),
        }
    }

    /// The flight's speed to say: the last said, for a quarter of a second.
    fn speed_said_now(&self) -> f32 {
        let (v, at) = self.speed_shown.get();
        let now = self.time();
        if now - at >= 0.25 || now < at {
            let v = self.camera.flight_speed();
            self.speed_shown.set((v, now));
            return v;
        }
        v
    }

    fn toast(&mut self, text: String) {
        self.toast = Some((text, self.time()));
    }

    fn cache_dir(&self) -> Option<PathBuf> {
        if !self.opts.use_cache {
            return None;
        }
        self.opts.cache_dir.clone().or_else(cache::dir)
    }

    /// Where the system's own trees are read (None: they are not islands
    /// this start - folders were given, the demo, a made-up city, the
    /// setting off).
    fn system_root(&self) -> Option<PathBuf> {
        if let Some(r) = &self.opts.system_root {
            return Some(r.clone());
        }
        (self.settings.system_islands
            && self.opts.mounts
            && self.opts.paths.is_empty()
            && self.opts.synthetic.is_none()
            && !self.opts.demo)
            .then(|| PathBuf::from("/"))
    }

    /// The islands of this start.
    fn populate(&mut self) {
        // the mounts, the machine, the paths: on a thread of their own - a
        // hung mount never keeps the window from coming
        let wants = world::StartupWants {
            paths: self.opts.paths.clone(),
            mounts: self.opts.paths.is_empty() && self.opts.mounts && self.opts.synthetic.is_none(),
            show_pseudo: self.settings.show_pseudo_mounts,
            show_binds: self.settings.show_bind_mounts,
            hardware: self.opts.hardware && self.settings.hardware_island,
            machine: self.opts.machine.clone(),
            system_root: self.system_root(),
        };
        let probe: Arc<dyn world::Probe> = self
            .opts
            .probe
            .clone()
            .unwrap_or_else(|| Arc::new(world::RealProbe));
        let tx = self.bg_tx.clone();
        let wake = self.wake.clone();
        self.starting = true;
        self.startup_gen += 1;
        let gen_ = self.startup_gen;
        let _ = std::thread::Builder::new()
            .name("afm-startup".into())
            .spawn(move || {
                crate::diag::register_thread();
                let _phase = crate::diag::phase("start up");

                let found = world::startup(&*probe, &wants);
                let _ = tx.send(Bg::Startup(gen_, Box::new(found)));
                wake();
            });
        if self.opts.demo {
            self.populate_demo();
        }
        if let Some(files) = self.opts.synthetic {
            let i = self.add_island(
                IslandSource::Synthetic { files, seed: 7 },
                format!("synthetic city ({files} files)"),
                Ring::Local,
            );
            self.islands[i].expected = files + files / 6;
            self.start_walk(i, &[]);
        }
        if self.opts.headset && !self.opts.headset_axross {
            // (a headset: no server unless asked for in VR - the demo's
            // never)
            self.mcp = McpState::Off;
        } else if self.opts.demo && self.opts.mcp_client.is_none() {
            // (the demo's own server did not start: no other is looked
            // for - the demo shows nothing of this machine's)
            self.mcp = McpState::Off;
            self.toast(t!("toast.demo_systems_failed"));
        } else if self.opts.mcp
            && (self.settings.mcp.enabled || self.opts.demo || self.opts.headset_axross)
        {
            // (asked for in VR: axross's server even where the window does
            // not look for it)
            self.connect_mcp();
        }
        if self.opts.demo || (self.opts.headset && !self.opts.headset_axross) {
            // (axross of this machine is neither asked nor run: the demo
            // shows nothing of this machine's; a headset without axross's
            // opt-in starts nothing of axross's - review 12, L-1)
            self.axross = Axross::Missing;
        } else {
            self.probe_axross();
        }
        self.prune_cache(false);
    }

    /// The demo's own islands: the laptop's home folder and the NAS, each
    /// on a disk of the demo's computer (the beams); the phone, the bucket
    /// and the web server come as systems through the demo's server.
    fn populate_demo(&mut self) {
        let seed = DEMO_SEED;
        let scale = self.opts.demo_scale;
        for (place, title, disk) in [
            (
                crate::demo::Place::Home,
                "/home/alex  (ext4, nvme0n1p1)",
                0usize,
            ),
            (crate::demo::Place::Nas, "/mnt/nas  (nfs, nas.local)", 1),
        ] {
            let i = self.add_island(
                IslandSource::Demo { place, seed, scale },
                title.into(),
                Ring::Local,
            );
            self.islands[i].disks = vec![disk];
            self.islands[i].expected = (crate::demo::ENTRIES as f32 * scale * 0.5) as usize;
            self.start_walk(i, &[]);
        }
    }

    /// The tour's next move, when its step's time has come.
    fn tour_step(&mut self) {
        const STEP: f32 = 9.0;
        let now = self.time();
        let Some(tour) = self.tour.as_mut() else {
            return;
        };
        // (it waits for the town: the first islands stood)
        if self.islands.iter().filter(|i| i.city.is_some()).count() < 2 {
            return;
        }
        let begin = match tour.since {
            None => true,
            Some(at) if now - at >= STEP => {
                tour.step = (tour.step + 1) % tour_steps().len();
                true
            }
            Some(_) => false,
        };
        let step = tour.step;
        tour.since.get_or_insert(now);
        if begin {
            tour.since = Some(now);
            match tour_steps()[step].0 {
                "overview" => self.overview(true),
                "home" => self.home(),
                "search" if !crate::anon::on() => {
                    self.run_search("*.mkv");
                    self.next_hit(false);
                }
                "system" => self.teleport_system("web-01", Vec::new()),
                "machine" => {
                    if let Some(i) = self.islands.iter().position(|i| i.hw.is_some()) {
                        self.frame_island(i);
                    }
                }
                _ => {}
            }
            if let Some(t) = self.tour.as_mut() {
                t.since = Some(now);
            }
            // (the tour's flights slower still than reduced motion's: a
            // dive between the towers to a search hit streams their lit
            // windows past - at 60 frames a second and more, too fast)
            self.camera.slow_down(2.0);
        }
    }

    /// The demo's town lives: every twelve seconds a few files of the home
    /// folder "change" (their glow moves on) - gently: one building lights
    /// up at a time, never a field.
    fn demo_life(&mut self) {
        if !self.opts.demo {
            return;
        }
        let now = self.time();
        if now - self.demo_touched < 12.0 {
            return;
        }
        self.demo_touched = now;
        let Some(i) = self.islands.iter().position(|i| {
            matches!(
                i.source,
                IslandSource::Demo {
                    place: crate::demo::Place::Home,
                    ..
                }
            )
        }) else {
            return;
        };
        let isl = &mut self.islands[i];
        if !isl.status.done || isl.tree.len() < 100 {
            return;
        }
        let mut tree = (*isl.tree).clone();
        let wall = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        let n = tree.nodes.len() as u64;
        let mut r = (now * 1000.0) as u64 ^ 0x9e37_79b9;
        for _ in 0..3 {
            r = r.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            let k = (r >> 33) % n;
            let mut at = k as usize;
            if tree.nodes[at].kind == Kind::Dir {
                continue;
            }
            tree.nodes[at].mtime = wall;
            tree.nodes[at].newest = wall;
            while at != 0 {
                at = tree.nodes[at].parent as usize;
                tree.nodes[at].newest = tree.nodes[at].newest.max(wall);
            }
        }
        isl.replace_tree(tree);
    }

    /// The tour's caption, low in the view.
    fn tour_caption(&self, ui: &Ui, rect: Rect) {
        let Some(tour) = &self.tour else { return };
        let t = self.theme;
        egui::Area::new(egui::Id::unique("afm-tour"))
            .order(egui::Order::Foreground)
            .pivot(egui::Align2::CENTER_BOTTOM)
            .fixed_pos(Pos2::new(rect.center().x, rect.bottom() - 16.0))
            .show(ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(t.surface.gamma_multiply(0.9))
                    .stroke((1.0, t.accent))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        ui.label(RichText::new(tour_steps()[tour.step].1.clone()).color(t.strong));
                        ui.label(RichText::new(t!("tour.caption")).size(11.0).color(t.muted));
                    });
            });
    }

    /// The demo, now: what stands goes (its walks end, its server too), the
    /// demo's town and computer come (`--demo` from the start).
    pub fn start_demo(&mut self) {
        // (the user's settings stay as they are, on the disk and in
        // memory until the program ends: the demo has its own, never
        // written)
        while let Some(i) = (0..self.islands.len()).next_back() {
            self.take_island(i, false);
        }
        self.settings = demo_settings(&self.settings);
        self.shutdown_mcp();
        self.mcp = McpState::Off;
        self.live.clear();
        self.machine = None;
        self.sampler = None;
        self.opts.demo = true;
        demo_options(&mut self.opts);
        self.auto_frame = true;
        self.framed = None;
        self.frame_on = None;
        self.populate();
        self.tour = Some(Tour::default());
        self.toast(t!("toast.demo"));
    }

    /// What the start's thread found: the machine's island, the local ones.
    fn started(&mut self, found: world::Startup) {
        self.starting = false;
        if let (Some(m), Some(hwi)) = (found.machine, found.hw) {
            let id = self.next_id;
            self.next_id += 1;
            let mut isl = Island::new(id, IslandSource::Hardware, t!("hw.title"), Ring::Hardware);
            isl.tree = Arc::new(hwi.tree.clone());
            let l = Arc::new(hwi.layout.clone());
            let boxes = Arc::new(city::boxes_of(&l));
            let bvh = Arc::new(crate::pick::Bvh::build(&boxes));
            let mut c = IslandCity::new(Ring::Hardware, l, bvh, boxes);
            c.rebuild(self.theme);
            isl.city = Some(c);
            isl.hw = Some(hwi);
            isl.dirty = false;
            isl.status.done = true;
            // (first: the machine stands in the middle)
            self.islands.insert(0, isl);
            // the synthetic city lives on the first disk (for the beam)
            if !m.disks.is_empty() {
                for i in &mut self.islands {
                    if matches!(i.source, IslandSource::Synthetic { .. }) {
                        i.disks = vec![0];
                    }
                }
            }
            if self.opts.machine.is_none() {
                self.sampler = Some(hw::Sampler::start(self.wake.clone()));
            } else if self.opts.demo {
                // (the demo's computer at work)
                self.sampler = Some(hw::Sampler::demo(m.cpu.cores.len(), self.wake.clone()));
            }
            self.machine = Some(m);
            self.placed_sides.clear();
            self.search_reset_all();
        }
        for local in found.locals {
            let title = match &local.mount {
                Some(m) => m.label(),
                // (a folder named on the command line: escaped as names)
                None => crate::tree::display_text(local.root.as_os_str()),
            };
            let sensitive = local
                .mount
                .as_ref()
                .is_some_and(|m| matches!(m.kind, MountKind::Network | MountKind::Removable));
            let i = self.add_island(
                IslandSource::Local {
                    root: local.root,
                    mount: local.mount,
                },
                title,
                Ring::Local,
            );
            self.islands[i].disks = local.disks;
            // (room for what its file system holds, up to the walk's budget)
            self.islands[i].expected = local.expected.map_or(0, |n| {
                (n as usize).min(self.settings.walk_budget.max(1) * 11 / 10)
            });
            self.islands[i].sensitive = sensitive;
            self.start_walk(i, &local.skip);
        }
        // the system's own trees: islands of their own kind beside the
        // machine
        if let Some(root) = self.system_root() {
            for kind in found.systems {
                let i = self.add_island(
                    IslandSource::System {
                        kind,
                        root: root.clone(),
                    },
                    kind.title(),
                    Ring::System,
                );
                // (never cached: they change, and say who runs what)
                self.islands[i].sensitive = true;
                self.start_walk(i, &[]);
            }
        }
        // the folders added in Sources before (not with folders given on
        // the command line: those alone, then; never in the demo)
        if self.opts.paths.is_empty() && !self.opts.demo {
            for p in self.settings.sources.clone() {
                self.request_source(&p);
            }
        }
    }

    /// Islands were put before others: every search hit's island index
    /// moved - the search starts over.
    fn search_reset_all(&mut self) {
        if let Some(s) = &self.search {
            let q = s.query.clone();
            self.search = Some(Search::new(&q));
        }
        self.selected = None;
        self.sel_box = None;
        self.preview = None;
        self.hover = None;
    }

    fn add_island(&mut self, source: IslandSource, title: String, ring: Ring) -> usize {
        let id = self.next_id;
        self.next_id += 1;
        let remote = source.is_remote();
        let mut isl = Island::new(id, source, title, ring);
        // (a remote backend's walk is cached only when the settings say so)
        isl.sensitive = remote;
        self.islands.push(isl);
        self.islands.len() - 1
    }

    fn start_walk(&mut self, i: usize, skip: &[PathBuf]) {
        let cache_dir = self.cache_dir();
        let limits = world::limits(self.settings.walk_budget, self.settings.walk_workers);
        let isl = &mut self.islands[i];
        let Some(source) = isl.walk_source(skip) else {
            return;
        };
        isl.generation += 1;
        isl.walk_started = Instant::now();
        isl.saved = false;
        isl.requested.clear();
        isl.status = walk::Status::default();
        let cache_dir = cache_dir.filter(|_| !isl.sensitive || self.settings.cache_sensitive);
        let root_name = isl.tree.root().name.clone();
        // (a city that is only a placeholder - a system being opened, a
        // walk that failed - is replaced as the walk streams in)
        if (isl.city.is_some() && isl.tree.len() > 1) || isl.from_cache.is_some() {
            // a city stands: the new walk goes beside it
            isl.fresh = Some(crate::tree::Tree::with_room(
                &root_name,
                isl.expected.min(4_000_000),
            ));
        } else {
            let mut t = crate::tree::Tree::new(&root_name, 0);
            // (untouched room: memory is only used as entries come)
            t.nodes.reserve(isl.expected.min(4_000_000));
            isl.replace_tree(t);
            isl.fresh = None;
            if let Some(dir) = cache_dir.filter(|_| isl.generation == 1) {
                // the cached city first, the walk beside it
                isl.fresh = Some(crate::tree::Tree::with_room(
                    &root_name,
                    isl.expected.min(4_000_000),
                ));
                world::load_cache(
                    dir,
                    isl.source.key(),
                    isl.id,
                    self.cache_tx.clone(),
                    self.wake.clone(),
                );
            }
        }
        isl.walker = Some(Walker::start(
            isl.id,
            isl.generation,
            source,
            limits,
            self.walk_tx.clone(),
            self.wake.clone(),
        ));
    }

    /// axross's server, watched: one that ended (its process gone, its
    /// pipe closed) is said, its systems marked, its last list kept marked
    /// as old - and it is started again by itself, after 2, 4, 8 ... up to
    /// 60 seconds (five times; Sources' "try again" any time).
    fn watch_server(&mut self) {
        if let McpState::Connected {
            client, systems, ..
        } = &self.mcp
            && !client.is_alive()
        {
            self.stale_systems = systems.as_ref().ok().cloned();
            self.systems_version += 1;
            for (name, l) in self.live.iter_mut() {
                if matches!(
                    l.state,
                    SysState::Connecting | SysState::Open | SysState::Walking
                ) {
                    l.state = SysState::Failed(t!("error.server.ended"));
                    l.since = None;
                    // (opened again with the server)
                    if !self.reopen.contains(name) {
                        self.reopen.push(name.clone());
                    }
                }
            }
            // (a server that ran a while before it ended starts the count
            // afresh; one that keeps ending soon after its start is
            // started a few times, ever later, and then left)
            let lived = self.server_up_at.take().map(|at| at.elapsed());
            let (count, wait) = next_restart(self.server_restarts, lived);
            self.server_restarts = count;
            if let Some(wait) = wait {
                self.mcp = McpState::Failed(t!("error.server.ended"));
                self.server_end = Some(ServerEnd::Ended);
                self.server_restart_at = Some(Instant::now() + wait);
                self.toast(t!("toast.server_ended"));
            } else {
                self.mcp = McpState::Failed(gave_up_server(self.server_restarts - 1));
                self.server_end = Some(ServerEnd::GaveUp(self.server_restarts - 1));
                self.server_restart_at = None;
                self.toast(t!("toast.server_keeps_ending"));
            }
        }
        if let Some(at) = self.server_restart_at
            && Instant::now() >= at
            && matches!(self.mcp, McpState::Failed(_))
        {
            self.server_restart_at = None;
            if self.server_restarts <= SERVER_RESTARTS {
                self.connect_mcp();
            }
        }
    }

    /// Sources' "try again": axross's server started now, its count of
    /// restarts afresh.
    pub fn try_again_mcp(&mut self) {
        self.server_restarts = 0;
        self.server_restart_at = None;
        self.connect_mcp();
    }

    fn connect_mcp(&mut self) {
        self.note_asked(Asked::Server);
        self.mcp = McpState::Looking;
        self.mcp_gen += 1;
        let gen_ = self.mcp_gen;
        let tx = self.bg_tx.clone();
        let wake = self.wake.clone();
        let configured = self.settings.mcp.command.clone();
        // (never a download from VR: an axross installed already - review
        // 12, I-6)
        let allow = self.settings.mcp.allow_uvx_download && !self.opts.headset;
        if allow && !self.opts.demo {
            log::info!(
                "network: uvx may download axross's server (allowed in the settings), host pypi.org"
            );
        }
        let given = self.opts.mcp_client.clone();
        let _ = std::thread::Builder::new()
            .name("afm-mcp".into())
            .spawn(move || {
                crate::diag::register_thread();
                let _phase = crate::diag::phase("talk to axross's MCP server");

                if let Some(c) = given {
                    // (the tests' server, connected already)
                    let result = c.backends(Duration::from_secs(30)).map(|b| {
                        let systems = c.systems(Duration::from_secs(30));
                        (
                            c.clone(),
                            "given".to_string(),
                            "(given)".to_string(),
                            b,
                            systems,
                        )
                    });
                    let _ = tx.send(Bg::Mcp(gen_, result.map_err(Some)));
                    wake();
                    return;
                }
                let found = mcp::find_server(Some(&configured), allow);
                let Some((cmd, label)) = found else {
                    let _ = tx.send(Bg::Mcp(gen_, Err(None)));
                    wake();
                    return;
                };
                let timeout = if label.starts_with("uvx") {
                    Duration::from_secs(90)
                } else {
                    Duration::from_secs(30)
                };
                // (read-only: never --mcp-write; the remote group for the
                // saved connections - a server that does not know it is
                // started without it, and then says it cannot list them)
                let (client, used) = match Client::spawn(&cmd, timeout) {
                    Ok(c) => (Ok(c), cmd.clone()),
                    Err(_) if cmd.iter().any(|a| a == "--mcp-tools") => {
                        let plain = mcp::without_groups(&cmd);
                        (Client::spawn(&plain, timeout), plain)
                    }
                    Err(e) => (Err(e), cmd.clone()),
                };
                let line = used
                    .iter()
                    .map(|a| shown_path(a))
                    .collect::<Vec<_>>()
                    .join(" ");
                let result = client.and_then(|c| {
                    let c = Arc::new(c);
                    let backends = c.backends(Duration::from_secs(30))?;
                    let systems = c.systems(Duration::from_secs(30));
                    Ok((c, label, line, backends, systems))
                });
                let _ = tx.send(Bg::Mcp(gen_, result.map_err(Some)));
                wake();
            });
    }

    // ------------------------------------------------------------------
    // the systems of axross's connection manager
    // ------------------------------------------------------------------

    /// The saved connections axross's server listed (empty when it cannot).
    pub fn system_profiles(&self) -> Vec<mcp::Profile> {
        match &self.mcp {
            McpState::Connected { systems: Ok(s), .. } => s.profiles.clone(),
            _ => Vec::new(),
        }
    }

    fn profile(&self, name: &str) -> Option<mcp::Profile> {
        match &self.mcp {
            McpState::Connected { systems: Ok(s), .. } => {
                s.profiles.iter().find(|p| p.name == name).cloned()
            }
            _ => None,
        }
    }

    /// The protocol's name in axross's registry.
    fn protocol_name(&self, id: &str) -> Option<String> {
        match &self.mcp {
            McpState::Connected { systems: Ok(s), .. } => s
                .protocols
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.name.clone()),
            _ => None,
        }
    }

    /// The island of a system (by its profile's name).
    pub fn system_island(&self, name: &str) -> Option<usize> {
        if let Some(id) = self.live.get(name).and_then(|l| l.island)
            && let Some(i) = self.islands.iter().position(|x| x.id == id)
        {
            return Some(i);
        }
        self.islands.iter().position(|x| {
            matches!(&x.source, IslandSource::Mcp { backend, .. } if backend.profile.as_deref() == Some(name))
        })
    }

    /// Where a system stands, its island and profile known already (the
    /// menu's rows: no search per row).
    fn system_state_with(&self, name: &str, island: Option<usize>, p: &mcp::Profile) -> SysState {
        if let Some(l) = self.live.get(name)
            && matches!(
                l.state,
                SysState::Connecting
                    | SysState::Failed(_)
                    | SysState::NeedsSecret
                    | SysState::Unavailable(_)
            )
        {
            return l.state.clone();
        }
        let island = self
            .live
            .get(name)
            .and_then(|l| l.island)
            .and_then(|id| self.islands.iter().position(|x| x.id == id))
            .or(island);
        if let Some(i) = island {
            let isl = &self.islands[i];
            return match &isl.status.error {
                Some(e) => SysState::Failed(e.clone()),
                None if isl.walker.is_none() && !isl.status.done => SysState::NotOpen,
                None if !isl.status.done => SysState::Walking,
                None => SysState::Open,
            };
        }
        if p.needs_secret {
            SysState::NeedsSecret
        } else if !p.openable {
            SysState::Unavailable(p.reason.clone())
        } else {
            SysState::NotOpen
        }
    }

    /// Where a system stands.
    pub fn system_state(&self, name: &str) -> SysState {
        if let Some(l) = self.live.get(name)
            && matches!(
                l.state,
                SysState::Connecting
                    | SysState::Failed(_)
                    | SysState::NeedsSecret
                    | SysState::Unavailable(_)
            )
        {
            return l.state.clone();
        }
        if let Some(i) = self.system_island(name) {
            let isl = &self.islands[i];
            return match &isl.status.error {
                Some(e) => SysState::Failed(e.clone()),
                None if isl.walker.is_none() && !isl.status.done => SysState::NotOpen,
                None if !isl.status.done => SysState::Walking,
                None => SysState::Open,
            };
        }
        match self.profile(name) {
            Some(p) if p.needs_secret => SysState::NeedsSecret,
            Some(p) if !p.openable => SysState::Unavailable(p.reason),
            _ => SysState::NotOpen,
        }
    }

    /// Teleports to a system: there at once when its island stands;
    /// otherwise it is opened through axross's server - its island raised
    /// at once, "connecting…" - and the camera flies there. `path`: a
    /// district inside it to fly to once it has been read (a saved spot).
    pub fn teleport_system(&mut self, name: &str, path: Vec<Vec<u8>>) {
        self.moves_asked += 1;
        if let Some(l) = self.live.get_mut(name) {
            l.visited = Instant::now();
        }
        let Some(profile) = self.profile(name) else {
            // (no longer in axross's list: an island that still stands is
            // still flown to)
            if let Some(i) = self.system_island(name) {
                self.fly_when_ready(i, path, name);
            } else {
                self.toast(t!("system.gone", name = shown_text(name, "system", 80)));
            }
            return;
        };
        let state = self.system_state(name);
        if state == SysState::NeedsSecret {
            self.open_ask = Some(OpenAsk::Unlock {
                name: profile.name.clone(),
            });
            return;
        }
        if let Some(i) = self.system_island(name) {
            if matches!(state, SysState::Failed(_) | SysState::NotOpen) {
                self.open_system(name, Some(i));
            }
            self.fly_when_ready(i, path, &profile.name);
            return;
        }
        match state {
            SysState::NeedsSecret => {
                self.open_ask = Some(OpenAsk::Unlock {
                    name: profile.name.clone(),
                });
                return;
            }
            SysState::Unavailable(why) => {
                self.toast(t!(
                    "system.unavailable",
                    name = shown_text(&profile.name, "system", 80),
                    reason = shown_reason(&why)
                ));
                return;
            }
            _ => {}
        }
        if let Some(i) = self.open_system(name, None) {
            self.fly_when_ready(i, path, &profile.name);
        }
    }

    /// Flies to island `i` (and the district at `path` in it) as soon as
    /// it stands (and that district has been read).
    fn fly_when_ready(&mut self, i: usize, path: Vec<Vec<u8>>, what: &str) {
        self.pending_fly = Some(PendingFly {
            island: self.islands[i].id,
            path,
            deadline: Instant::now() + crate::systems::SPOT_TIMEOUT,
            what: what.to_string(),
        });
    }

    /// Raises the island of a system (unless it stands: `at`) and opens it
    /// through axross's server on a thread of its own. The island's index.
    fn open_system(&mut self, name: &str, at: Option<usize>) -> Option<usize> {
        let profile = self.profile(name)?;
        let McpState::Connected { client, .. } = &self.mcp else {
            return None;
        };
        let client = client.clone();
        if profile.needs_secret {
            self.live.entry(name.to_string()).or_default().state = SysState::NeedsSecret;
            return at;
        }
        let i = match at.or_else(|| self.system_island(name)) {
            Some(i) => i,
            None => {
                let family = crate::systems::Family::of(&profile.protocol);
                let proto = profile
                    .protocol_name
                    .clone()
                    .or_else(|| self.protocol_name(&profile.protocol))
                    .unwrap_or_else(|| profile.protocol.clone());
                let title = format!("{} {}  ({proto}, axross)", family.sign(), profile.name);
                let backend = Backend {
                    id: profile
                        .open_as
                        .clone()
                        .unwrap_or_else(|| format!("profile:{}", profile.name)),
                    class: String::new(),
                    name: profile.name.clone(),
                    remote: true,
                    is_default: false,
                    profile: Some(profile.name.clone()),
                    protocol: Some(profile.protocol.clone()),
                    production: profile.production,
                };
                self.add_island(
                    IslandSource::Mcp {
                        client: client.clone(),
                        backend,
                        root: "/".into(),
                    },
                    title,
                    Ring::Remote,
                )
            }
        };
        self.attempts += 1;
        let attempt = self.attempts;
        {
            let isl = &mut self.islands[i];
            // (the server's connection now: one that ended and was started
            // again since the island stood is not the island's any more)
            if let IslandSource::Mcp { client: c, .. } = &mut isl.source {
                *c = client.clone();
            }
            // (a walk that runs is ended: the new connect starts it again)
            isl.walker = None;
            isl.status = walk::Status::default();
            isl.generation += 1;
        }
        let live = self.live.entry(name.to_string()).or_default();
        live.state = SysState::Connecting;
        live.island = Some(self.islands[i].id);
        live.since = Some(Instant::now());
        live.attempt = attempt;
        let tx = self.bg_tx.clone();
        let wake = self.wake.clone();
        let n = name.to_string();
        // (the window gives up at the connect's time limit - see
        // `connect_deadlines`; the call itself waits much longer, so that a
        // late success is heard and closed on the server)
        let _ = std::thread::Builder::new()
            .name("afm-system-open".into())
            .spawn(move || {
                let result = client.open_profile(&n, crate::systems::LATE_ANSWER);
                let _ = tx.send(Bg::SystemOpened {
                    name: n,
                    attempt,
                    result,
                });
                wake();
            });
        Some(i)
    }

    /// A system's connect came back: its walk starts, or it failed (said
    /// on its island and in the menu).
    fn system_opened(&mut self, name: &str, attempt: u64, result: Result<mcp::Opened, String>) {
        let Some(live) = self.live.get_mut(name) else {
            return;
        };
        if live.attempt != attempt || live.state != SysState::Connecting {
            // (cancelled, timed out or tried again since: this answer is
            // old - a connection it opened is closed on the server unless a
            // newer try uses it)
            if let (Ok(opened), false) = (&result, live.state == SysState::Connecting) {
                let b = opened.backend.clone();
                self.close_on_server(&b);
            }
            return;
        }
        live.since = None;
        let Some(i) = live
            .island
            .and_then(|id| self.islands.iter().position(|x| x.id == id))
        else {
            return;
        };
        match result {
            Ok(opened) => {
                live.state = SysState::Walking;
                if let IslandSource::Mcp { backend, .. } = &mut self.islands[i].source {
                    backend.id = opened.backend;
                    if let Some(p) = opened.protocol {
                        backend.protocol = Some(p);
                    }
                }
                self.start_walk(i, &[]);
            }
            Err(e) => {
                // (whatever the server may hold of it: closed, best effort)
                self.close_on_server(&format!("profile:{name}"));
                let Some(live) = self.live.get_mut(name) else {
                    return;
                };
                let lower = e.to_ascii_lowercase();
                let secret = (lower.contains("password") || lower.contains("passphrase"))
                    && (lower.contains("not stored") || lower.contains("keyring"));
                let too_many = lower.contains("at most") && lower.contains("open at once");
                live.state = if secret {
                    SysState::NeedsSecret
                } else {
                    SysState::Failed(e.clone())
                };
                let isl = &mut self.islands[i];
                isl.status.error = Some(e);
                isl.status.done = true;
                if self
                    .pending_fly
                    .as_ref()
                    .is_some_and(|f| f.island == isl.id && !f.path.is_empty())
                {
                    self.pending_fly = None;
                }
                if too_many {
                    // (the server's limit of open systems: say which are
                    // open, offer to close the one least recently visited)
                    let mut open: Vec<(String, Instant)> = self
                        .live
                        .iter()
                        .filter(|(n, l)| {
                            n.as_str() != name
                                && matches!(l.state, SysState::Walking | SysState::Open)
                                && l.island.is_some()
                        })
                        .map(|(n, l)| (n.clone(), l.visited))
                        .collect();
                    open.sort_by_key(|(_, at)| *at);
                    self.open_ask = Some(OpenAsk::TooMany {
                        name: name.to_string(),
                        open: open.into_iter().map(|(n, _)| n).collect(),
                    });
                }
            }
        }
    }

    /// Closes a backend on axross's server (a thread; best effort).
    fn close_on_server(&self, backend: &str) {
        if let McpState::Connected { client, .. } = &self.mcp {
            let (client, backend) = (client.clone(), backend.to_string());
            let _ = std::thread::Builder::new()
                .name("afm-system-close".into())
                .spawn(move || {
                    let _ = client.close_profile(&backend, Duration::from_secs(30));
                });
        }
    }

    /// Closes a system: on the server (it frees one of its open slots) and
    /// here - its walk ends, its island goes.
    pub fn close_system(&mut self, name: &str) {
        let Some(i) = self.system_island(name) else {
            self.live.remove(name);
            return;
        };
        let backend = match &self.islands[i].source {
            IslandSource::Mcp { backend, .. } => backend.id.clone(),
            _ => return,
        };
        self.close_on_server(&backend);
        self.live.remove(name);
        self.remove_island(i);
        self.toast(t!("system.closed", name = shown_text(name, "system", 80)));
    }

    /// Stops island `i`'s walk: what it found stays, said to be all there
    /// is for now ("walk again" reads it whole).
    pub fn stop_walk(&mut self, i: usize) {
        let Some(isl) = self.islands.get_mut(i) else {
            return;
        };
        if isl.walker.take().is_none() {
            return;
        }
        // (its last messages are let go; the city stands as it is)
        isl.generation += 1;
        if let Some(fresh) = isl.fresh.take()
            && fresh.len() > isl.tree.len()
        {
            isl.replace_tree(fresh);
        }
        isl.status.done = true;
        isl.status.note = Some(t!("walk.stopped_by_hand"));
        isl.dirty = true;
        isl.epoch += 1;
        let title = shown_title(isl);
        self.world_version += 1;
        self.toast(t!("toast.walk_stopped", title = title));
    }

    /// Adds a folder as an island and walks it (Sources) - looked at
    /// first (a second at most: a dead mount is said, not waited for).
    /// Err: why not.
    pub fn add_source(&mut self, root: PathBuf) -> Result<usize, String> {
        if !root.is_absolute() {
            return Err(t!(
                "source.give_whole_path",
                path = shown_path(root.as_os_str())
            ));
        }
        let roots = self.local_roots();
        let (tx, rx) = std::sync::mpsc::channel();
        let _ = std::thread::Builder::new()
            .name("afm-source-check".into())
            .spawn(move || {
                let _ = tx.send(check_source(&root, roots));
            });
        let checked = rx
            .recv_timeout(Duration::from_secs(1))
            .unwrap_or_else(|_| Err(t!("source.no_answer")))?;
        self.add_checked_source(checked)
    }

    /// The local islands' folders (to be made whole off the window's
    /// thread: see [`check_source`]).
    fn local_roots(&self) -> Vec<PathBuf> {
        self.islands
            .iter()
            .filter_map(|isl| match &isl.source {
                IslandSource::Local { root, .. } => Some(root.clone()),
                _ => None,
            })
            .collect()
    }

    /// Adds a folder [`check_source`] looked at.
    fn add_checked_source(&mut self, checked: CheckedSource) -> Result<usize, String> {
        let CheckedSource { root, islands } = checked;
        // one island per folder: not the same again, not one inside
        // another (its files counted twice), nor one holding another - by
        // the folders made whole (a link to an island's folder is that
        // island)
        for isl in &self.islands {
            let IslandSource::Local { root: given, .. } = &isl.source else {
                continue;
            };
            let r = islands
                .iter()
                .find(|(g, _)| g == given)
                .map_or(given, |(_, real)| real);
            if *r == root {
                return Err(t!(
                    "source.island_already",
                    path = shown_path(root.as_os_str())
                ));
            }
            if root.starts_with(r) {
                return Err(t!(
                    "source.inside",
                    path = shown_path(root.as_os_str()),
                    island = shown_title(isl)
                ));
            }
            if r.starts_with(&root) {
                return Err(t!(
                    "source.contains",
                    island = shown_title(isl),
                    path = shown_path(root.as_os_str())
                ));
            }
        }
        // (whether it can be read is the walk's to find out - off the
        // window's thread: a dead mount never holds the window)
        let title = root.to_string_lossy().into_owned();
        let key = title.clone();
        let i = self.add_island(
            IslandSource::Local { root, mount: None },
            title,
            Ring::Local,
        );
        self.start_walk(i, &[]);
        self.placed_sides.clear();
        self.beams_dirty = true;
        self.world_version += 1;
        // (kept: it is an island at the next start too)
        if !self.settings.sources.contains(&key) {
            self.settings.sources.push(key);
            let _ = self.save_settings();
        }
        Ok(i)
    }

    /// Adds a folder as Sources' field names it: `~` is the home folder;
    /// the path is made whole (links and `..` resolved) and looked at on a
    /// thread - a dead mount never holds the window; then
    /// [`App::add_source`].
    pub fn request_source(&mut self, text: &str) {
        let text = text.trim().to_string();
        let path = expand_home(&text, dirs::home_dir().as_deref());
        if !path.is_absolute() {
            self.toast(t!(
                "toast.whole_path",
                path = shown_path(std::ffi::OsStr::new(&text))
            ));
            return;
        }
        let roots = self.local_roots();
        let tx = self.bg_tx.clone();
        let wake = self.wake.clone();
        let gen_ = self.startup_gen;
        let _ = std::thread::Builder::new()
            .name("afm-source-check".into())
            .spawn(move || {
                let _ = tx.send(Bg::SourceChecked(gen_, check_source(&path, roots)));
                wake();
            });
    }

    /// The settings written (never in the demo: its settings are its own,
    /// in memory - the user's file is left as it was).
    pub fn save_settings(&self) -> std::io::Result<()> {
        if self.opts.demo {
            return Ok(());
        }
        // (a failure is said once, never lost in silence: see
        // say_unsaved)
        settings::save(&self.settings_path, &self.settings).inspect_err(|e| {
            if let Ok(mut u) = self.unsaved.try_borrow_mut() {
                u.get_or_insert_with(|| e.to_string());
            }
        })
    }

    /// Says once that the settings cannot be saved (review 10: a linked
    /// settings file was read and never written, without a word).
    fn say_unsaved(&mut self) {
        let Some(e) = self.unsaved.get_mut().take() else {
            return;
        };
        if !self.unsaved_said {
            self.unsaved_said = true;
            self.toast(t!("toast.settings_unsaved", reason = e.to_string()));
        }
    }

    /// Takes island `i` out of the world (what pointed into it is let go;
    /// a folder added in Sources is not shown again at the next start).
    pub fn remove_island(&mut self, i: usize) {
        self.take_island(i, true);
    }

    /// Takes island `i` out of the world; `forget`: a folder added in
    /// Sources out of the settings too (not when the demo replaces what
    /// stands).
    fn take_island(&mut self, i: usize, forget: bool) {
        let isl = self.islands.remove(i);
        // (a folder added in Sources: not again at the next start)
        if forget && let IslandSource::Local { root, .. } = &isl.source {
            let key = root.to_string_lossy().into_owned();
            if let Some(k) = self.settings.sources.iter().position(|s| *s == key) {
                self.settings.sources.remove(k);
                let _ = self.save_settings();
            }
        }
        if self
            .pending_fly
            .as_ref()
            .is_some_and(|f| f.island == isl.id)
        {
            self.pending_fly = None;
        }
        world::drop_later(isl);
        // (indices moved: the search starts over; a choice on another
        // island stays, its index moved with it)
        let keep = self
            .selected
            .filter(|(k, _)| *k != i)
            .map(|(k, n)| (if k > i { k - 1 } else { k }, n));
        let preview = if keep.is_some() {
            self.preview.take()
        } else {
            None
        };
        self.search_reset_all();
        if let Some((k, n)) = keep {
            self.selected = Some((k, n));
            self.sel_box = self.node_box(k, n);
            self.preview = preview;
        }
        self.placed_sides.clear();
        self.beams_dirty = true;
        self.world_version += 1;
    }

    /// Connects that ran past their time limit: given up here, said so
    /// (their late answer is closed on the server when it comes).
    fn connect_deadlines(&mut self) {
        let limit = self
            .opts
            .connect_timeout
            .unwrap_or(crate::systems::CONNECT_TIMEOUT);
        let late: Vec<String> = self
            .live
            .iter()
            .filter(|(_, l)| {
                l.state == SysState::Connecting && l.since.is_some_and(|t| t.elapsed() > limit)
            })
            .map(|(n, _)| n.clone())
            .collect();
        for n in late {
            let why = t!("system.no_answer", seconds = limit.as_secs());
            self.give_up_system(&n, &why);
        }
    }

    /// Gives up a connect under way (its late answer is closed on the
    /// server); the island stays, "cancelled", with a retry.
    pub fn cancel_system(&mut self, name: &str) {
        self.give_up_system(name, &t!("system.cancelled"));
    }

    fn give_up_system(&mut self, name: &str, why: &str) {
        let Some(live) = self.live.get_mut(name) else {
            return;
        };
        if live.state != SysState::Connecting {
            return;
        }
        live.state = SysState::Failed(why.into());
        live.since = None;
        let island = live.island;
        // given up on the server at once too (its slot freed now - a retry
        // is never told "being connected already"); a late answer is
        // closed again when it comes
        self.close_on_server(&format!("profile:{name}"));
        if let Some(i) = island.and_then(|id| self.islands.iter().position(|x| x.id == id)) {
            let isl = &mut self.islands[i];
            isl.status.error = Some(why.into());
            isl.status.done = true;
            if self
                .pending_fly
                .as_ref()
                .is_some_and(|f| f.island == isl.id)
            {
                self.pending_fly = None;
            }
        }
    }

    /// Lists the systems again (after unlocking one in axross).
    pub fn refresh_systems(&mut self) {
        let McpState::Connected { client, .. } = &self.mcp else {
            return;
        };
        let client = client.clone();
        let tx = self.bg_tx.clone();
        let wake = self.wake.clone();
        let _ = std::thread::Builder::new()
            .name("afm-systems".into())
            .spawn(move || {
                crate::diag::register_thread();
                let _phase = crate::diag::phase("look for systems");

                let _ = tx.send(Bg::Systems(client.systems(Duration::from_secs(30))));
                wake();
            });
    }

    /// The flight that waits for its target: there when the island stands
    /// (and the district at its path has been read - folders on the way
    /// asked for); given up at its deadline or when the island failed.
    fn pending_flight(&mut self) {
        let Some(f) = self.pending_fly.clone() else {
            return;
        };
        let Some(i) = self.islands.iter().position(|x| x.id == f.island) else {
            self.pending_fly = None;
            return;
        };
        if let Some(e) = self.islands[i].status.error.clone() {
            self.pending_fly = None;
            self.toast(t!(
                "system.fly_failed",
                name = shown_text(&f.what, "place", 80),
                reason = shown_reason(&e)
            ));
            return;
        }
        if Instant::now() > f.deadline {
            self.pending_fly = None;
            self.toast(t!(
                "system.fly_late",
                name = shown_text(&f.what, "place", 80)
            ));
            return;
        }
        let shown = self.islands[i]
            .city
            .as_ref()
            .is_some_and(|c| c.shown && c.target.is_none_or(|t| t == c.offset));
        if !shown {
            return;
        }
        let (node, rest) = find_path(&self.islands[i].tree, &f.path);
        if rest == 0 {
            // (its district stands in the layout: there)
            if self.node_box(i, node).is_some() {
                self.pending_fly = None;
                self.teleport_to(i, node);
            }
            return;
        }
        // the folder on the way, read when it is not yet
        let isl = &mut self.islands[i];
        if let Some(n) = isl.tree.get(node)
            && n.kind == Kind::Dir
            && matches!(n.listing, crate::tree::Listing::Unlisted)
            && isl.can_ask()
            && isl.requested.insert(node)
            && let Some(w) = isl.walker.as_ref()
        {
            w.list(node);
        }
    }

    /// Ends axross's server: killed and reaped, a call still waiting
    /// included (the walks holding the client hear "ended").
    pub fn shutdown_mcp(&mut self) {
        // (a connect under way: given up - its result is not taken)
        self.mcp_gen += 1;
        if let McpState::Connected { client, .. } = &self.mcp {
            client.shutdown();
        }
        for isl in &self.islands {
            if let IslandSource::Mcp { client, .. } = &isl.source {
                client.shutdown();
            }
        }
    }

    /// Gives every island of axross's server `client` (a server started
    /// again); the islands of its backends (not of a system's connect)
    /// are read again through it.
    fn give_islands(&mut self, client: &Arc<Client>) {
        let mut walk_again = Vec::new();
        for (i, isl) in self.islands.iter_mut().enumerate() {
            if let IslandSource::Mcp {
                client: c, backend, ..
            } = &mut isl.source
                && !Arc::ptr_eq(c, client)
            {
                *c = client.clone();
                if backend.profile.is_none() {
                    walk_again.push(i);
                }
            }
        }
        for i in walk_again {
            self.start_walk(i, &[]);
        }
    }

    fn add_backends(&mut self, client: &Arc<Client>, backends: Vec<Backend>) {
        for b in backends {
            if b.class == "LocalFS" && !b.remote && !self.settings.mcp.show_local_backend {
                continue;
            }
            let exists = self.islands.iter().any(|isl| matches!(&isl.source, IslandSource::Mcp { backend, .. } if backend.id == b.id));
            if exists {
                continue;
            }
            let title = match (&b.profile, &b.protocol) {
                (Some(p), Some(proto)) => format!("{p}  ({proto}, axross)"),
                _ => format!(
                    "{}  ({}, axross)",
                    if b.name.is_empty() { &b.id } else { &b.name },
                    b.class
                ),
            };
            let i = self.add_island(
                IslandSource::Mcp {
                    client: client.clone(),
                    backend: b,
                    root: "/".into(),
                },
                title,
                Ring::Remote,
            );
            self.start_walk(i, &[]);
        }
    }

    // ------------------------------------------------------------------
    // what streams in
    // ------------------------------------------------------------------

    /// Takes what the threads sent, at most `budget` of time.
    pub fn pump(&mut self, budget: Duration) {
        let start = Instant::now();
        let mut lap: Vec<(&str, Duration)> = Vec::new();
        // cached cities
        while let Ok((id, got)) = self.cache_rx.try_recv() {
            let Some(isl) = self.islands.iter_mut().find(|i| i.id == id) else {
                continue;
            };
            match got {
                // (the walk still under way and the cache holds more: the
                // cached city stands until the walk is done)
                Some((saved, tree))
                    if isl.fresh.is_some()
                        && !isl.status.done
                        && isl.fresh.as_ref().map_or(0, |f| f.len()) < tree.len() =>
                {
                    isl.replace_tree(tree);
                    isl.from_cache = Some(saved);
                }
                _ => {
                    // no cache (or the walk was quicker): the walk's tree
                    // is shown as it grows
                    if isl.from_cache.is_none()
                        && let Some(f) = isl.fresh.take()
                    {
                        isl.replace_tree(f);
                    }
                }
            }
        }
        lap.push(("walks", start.elapsed()));
        // walks
        let mut changed = Vec::new();
        let mut swapped: Vec<usize> = Vec::new();
        while start.elapsed() < budget {
            let Ok(msg) = self.walk_rx.try_recv() else {
                break;
            };
            let Some(i) = self.islands.iter().position(|isl| isl.id == msg.island) else {
                continue;
            };
            let isl = &mut self.islands[i];
            if msg.generation != isl.generation {
                continue;
            }
            match msg.event {
                Event::Batch(b) => match isl.apply_batch(b) {
                    Ok(true) => changed.push(i),
                    Ok(false) => {}
                    Err(world::OutOfStep) => {
                        // out of step (never expected): the walk ends here
                        isl.walker = None;
                    }
                },
                Event::Status(s) => {
                    let done = s.done;
                    isl.status = s;
                    if done && isl.fresh.is_some() {
                        if isl.status.error.is_some() && isl.from_cache.is_some() {
                            // (the folder cannot be read now - unmounted,
                            // say: the cached city stays, marked so)
                            isl.fresh = None;
                            isl.saved = true;
                        } else {
                            // the new walk is complete: it replaces the
                            // cached city (a cache still on its way is
                            // dropped when it comes)
                            if let Some(f) = isl.fresh.take() {
                                isl.replace_tree(f);
                            }
                            isl.from_cache = None;
                            swapped.push(i);
                        }
                    }
                }
            }
        }
        lap.push(("deferred", start.elapsed()));
        // batches that waited for a tree lent out (the layout, the cache)
        for (i, isl) in self.islands.iter_mut().enumerate() {
            if !isl.deferred.is_empty() {
                match isl.drain_deferred(Duration::from_millis(4)) {
                    Ok(true) => changed.push(i),
                    Ok(false) => {}
                    Err(world::OutOfStep) => isl.walker = None,
                }
            }
        }
        // a walk done and every batch of it in the tree: cached
        for i in 0..self.islands.len() {
            let isl = &self.islands[i];
            if isl.status.done && isl.fresh.is_none() && !isl.saved && isl.deferred.is_empty() {
                self.islands[i].saved = true;
                self.save_cache(i);
            }
        }
        for &i in &swapped {
            // what pointed into the old tree points nowhere now
            if self.selected.is_some_and(|(s, _)| s == i) {
                self.selected = None;
                self.sel_box = None;
                self.preview = None;
            }
            if let Some(s) = self.search.as_mut() {
                s.reset_island(i);
            }
            self.hover = None;
        }
        if !changed.is_empty()
            && let Some(s) = self.search.as_mut()
        {
            s.resume();
        }
        lap.push(("layouts", start.elapsed()));
        // layouts, and instances for islands that moved
        let now_clock = self.time();
        let calm = self.may_morph();
        while let Ok(made) = self.layout.rx.try_recv() {
            match made {
                world::Made::Layout(done) => {
                    let Some(isl) = self.islands.iter_mut().find(|i| i.id == done.id) else {
                        continue;
                    };
                    isl.layout_pending = false;
                    if done.generation != isl.epoch || done.layout.nodes > isl.tree.len() {
                        isl.dirty = true;
                        continue;
                    }
                    isl.stale = false;
                    let mut c = IslandCity::new(isl.ring, done.layout, done.bvh, done.boxes);
                    // (a new island is drawn once it stands where it belongs;
                    // one that stood keeps standing where it was meanwhile)
                    // (placed again by place_islands: a placing asked for
                    // the old layout is dropped when it comes)
                    c.shown = isl.city.as_ref().is_some_and(|o| o.shown);
                    let mut inst = done.inst;
                    if let Some(tint) = family_tint(&isl.source) {
                        Arc::make_mut(&mut inst).ground.color = tint;
                    }
                    let morph = std::mem::take(&mut isl.morph_next);
                    match isl.city.as_ref().filter(|_| morph) {
                        // (the look changed: from what is shown, over a
                        // second)
                        Some(old) => {
                            c.inst = old.inst.clone();
                            c.offset = old.offset;
                            c.morph_to(inst, now_clock);
                        }
                        None => c.set_instances(inst),
                    }
                    // (the old city's memory: given back elsewhere)
                    if let Some(old) = isl.city.take() {
                        world::drop_later(old);
                    }
                    isl.city = Some(c);
                    self.world_version += 1;
                    self.placed_sides.clear();
                }
                world::Made::Placed { id, layout, inst } => {
                    let tint = self
                        .islands
                        .iter()
                        .find(|i| i.id == id)
                        .and_then(|i| family_tint(&i.source));
                    if let Some(isl) = self.islands.iter_mut().find(|i| i.id == id).filter(|i| {
                        i.city
                            .as_ref()
                            .is_some_and(|c| Arc::ptr_eq(&c.layout, &layout))
                    }) && let Some(c) = isl.city.as_mut()
                    {
                        let mut inst = inst;
                        if let Some(tint) = tint {
                            Arc::make_mut(&mut inst).ground.color = tint;
                        }
                        if std::mem::take(&mut isl.morph_next) {
                            c.morph_to(inst, now_clock);
                        } else {
                            let old = std::mem::take(&mut c.inst);
                            c.morph = None;
                            c.set_instances(inst);
                            world::drop_later(old);
                        }
                        self.world_version += 1;
                        self.beams_dirty = true;
                    }
                }
            }
        }
        // the system's trees read again now and then (/proc: its
        // processes come and go) - off the window's thread, not while
        // something of it is chosen or pointed at (a new tree would take
        // it away)
        for i in 0..self.islands.len() {
            let isl = &self.islands[i];
            let IslandSource::System { kind, .. } = &isl.source else {
                continue;
            };
            let Some(every) = kind.refresh() else {
                continue;
            };
            let busy = self.selected.is_some_and(|(s, _)| s == i)
                || self.hover.is_some_and(|h| h.island == i);
            if isl.status.done
                && isl.fresh.is_none()
                && isl.deferred.is_empty()
                && !busy
                && isl.walk_started.elapsed() >= every
            {
                self.start_walk(i, &[]);
            }
        }
        // a change of look that waited for its turn
        if let Some(c) = self.look_pending
            && self.time() - self.look_last >= LOOK_GAP
        {
            self.look_pending = None;
            match c {
                LookChange::Size(m) => self.set_size_mode(m),
                LookChange::OwnScale(on) => self.set_size_per_island(on),
                LookChange::Allocated(on) => self.set_size_by_allocated(on),
                LookChange::Color(m) => self.set_color_mode(m),
                LookChange::Design(k) => self.set_design(k),
            }
        }
        // a view that waited for its turn (one every half second)
        if let Some((i, n)) = self.viewer_pending
            && self.time() - self.viewer_last >= viewer_ui::SWAP_GAP
            && self.ui_change_due()
        {
            self.viewer_pending = None;
            if self.selected == Some((i, n)) {
                self.open_viewer();
            }
        }
        // a change of look under way: a step further - or, one that moves
        // boxes while the view moves, finished at once ([`App::may_morph`])
        let mut morphing = false;
        for isl in &mut self.islands {
            if let Some(c) = isl.city.as_mut()
                && c.step_morph(if calm || !c.morph.as_ref().is_some_and(|m| m.moves()) {
                    now_clock
                } else {
                    f32::MAX
                })
            {
                morphing = true;
            }
        }
        if morphing {
            self.world_version += 1;
        }
        self.morphing = morphing;
        if !self.settings.size_per_island && self.size_mode() != crate::layout::SizeMode::Skyline {
            self.keep_city_scale();
        }
        lap.push(("ask", start.elapsed()));
        // ask for layouts (the tree lent, not copied)
        let theme = self.theme;
        let by_alloc = self.settings.size_by_allocated;
        let look = self.look();
        for isl in &mut self.islands {
            if isl.dirty
                && !isl.layout_pending
                && isl.hw.is_none()
                && isl.last_layout.elapsed() >= world::layout_interval(isl.tree.len())
            {
                isl.dirty = false;
                isl.layout_pending = true;
                isl.last_layout = Instant::now();
                self.layout.ask(Job {
                    id: isl.id,
                    generation: isl.epoch,
                    tree: isl.tree.clone(),
                    ring: isl.ring,
                    offset: isl.city.as_ref().map_or([0.0, 0.0], |c| c.offset),
                    theme,
                    by_alloc,
                    // (the system's own trees: a scale of their own)
                    look: if matches!(isl.source, IslandSource::System { .. }) {
                        world::Look {
                            scale: None,
                            ..look
                        }
                    } else {
                        look
                    },
                });
            }
        }
        lap.push(("bg", start.elapsed()));
        // the rest
        while let Ok(bg) = self.bg_rx.try_recv() {
            match bg {
                // (a server of this machine's, looked for before the demo
                // came: let go, never shown in it)
                // (a connect given up since - the demo came, the server was
                // shut down: what it found, or why it failed, is not shown)
                Bg::Mcp(g, Ok((client, ..))) if g != self.mcp_gen => {
                    client.shutdown();
                }
                Bg::Mcp(g, Err(_)) if g != self.mcp_gen => {}
                Bg::Mcp(_, Ok((client, label, ..))) if self.opts.demo && label != "given" => {
                    client.shutdown();
                }
                Bg::Mcp(_, Err(_)) if self.opts.demo && self.opts.mcp_client.is_none() => {}
                Bg::Mcp(_, Ok((client, label, command, backends, systems))) => {
                    self.systems_version += 1;
                    let again = self.stale_systems.take().is_some();
                    self.server_restart_at = None;
                    self.server_up_at = Some(Instant::now());
                    self.mcp = McpState::Connected {
                        label,
                        command,
                        client: client.clone(),
                        systems,
                    };
                    // (a server started again: every island of the old one
                    // takes the new connection - the backends' islands
                    // are read again, the systems that were open are
                    // opened again)
                    self.give_islands(&client);
                    self.add_backends(&client, backends);
                    let reopen = std::mem::take(&mut self.reopen);
                    if again {
                        for name in &reopen {
                            if let Some(i) = self.system_island(name) {
                                self.open_system(name, Some(i));
                            }
                        }
                    }
                    // the systems opened at the start (on their own: a hung
                    // host holds nothing else) - the demo's own in the demo
                    let at_start: Vec<String> = if self.opts.demo {
                        crate::demo_mcp::OPEN_AT_START
                            .iter()
                            .map(|s| s.to_string())
                            .collect()
                    } else {
                        self.settings.mcp.open_profiles.clone()
                    };
                    if !self.opts.demo && !at_start.is_empty() {
                        // (the user's own servers: no names, no hosts)
                        log::info!(
                            "network: opening {} saved connection(s) by itself (auto-open)",
                            at_start.len()
                        );
                    }
                    for name in at_start {
                        if !(again && reopen.contains(&name)) && self.system_island(&name).is_none()
                        {
                            self.open_system(&name, None);
                        }
                    }
                }
                Bg::SystemOpened {
                    name,
                    attempt,
                    result,
                } => self.system_opened(&name, attempt, result),
                Bg::Fonts(fonts) => {
                    // (once given up after a failure, not again this run)
                    if !self.fonts_dropped {
                        self.egui_ctx.set_fonts(crate::fonts::definitions(fonts));
                        self.fonts_ready = true;
                    }
                }
                Bg::Systems(systems) => {
                    self.systems_version += 1;
                    if let McpState::Connected { systems: s, .. } = &mut self.mcp {
                        *s = systems;
                    }
                    if let Some(name) = self.retry_after_refresh.take() {
                        if let Some(l) = self.live.get_mut(&name) {
                            l.state = SysState::NotOpen;
                        }
                        self.teleport_system(&name, Vec::new());
                    }
                }
                Bg::Mcp(_, Err(None)) => self.mcp = McpState::NotFound,
                Bg::Mcp(_, Err(Some(e))) => {
                    self.mcp = McpState::Failed(e);
                    self.server_end = None;
                    if self.stale_systems.is_some() {
                        // (a start again after the server ended: once more,
                        // later - a few times)
                        self.server_restarts += 1;
                        if self.server_restarts <= SERVER_RESTARTS {
                            self.server_restart_at =
                                Some(Instant::now() + server_backoff(self.server_restarts));
                        } else {
                            self.mcp = McpState::Failed(gave_up_server(self.server_restarts - 1));
                            self.server_end = Some(ServerEnd::GaveUp(self.server_restarts - 1));
                        }
                    }
                }
                Bg::Preview(island, node, p) => {
                    if self
                        .preview
                        .as_ref()
                        .is_some_and(|v| v.island == island && v.node == node)
                    {
                        // (shown in its turn: see show_waiting_preview)
                        self.preview_waiting = Some((island, node, p));
                        self.show_waiting_preview();
                    }
                }
                Bg::Opened(Ok(how)) => self.toast(t!("toast.opened_with", how = how)),
                Bg::Opened(Err(e)) => self.toast(e),
                // (a start before the demo came: what it found is this
                // machine's - not shown)
                Bg::Startup(g, found) if g == self.startup_gen => self.started(*found),
                Bg::Startup(..) => {}
                // (asked before the demo came: this machine's axross is
                // not the demo's)
                Bg::Axross(..) if self.opts.demo => {}
                Bg::Axross(state, probe) => {
                    self.axross = state;
                    self.axross_manager = probe.as_ref().is_some_and(|p| p.connection_manager);
                    if probe.is_some() && probe != self.settings.axross_probe {
                        self.settings.axross_probe = probe;
                        let _ = self.save_settings();
                    }
                }
                Bg::CacheUsage(usage) => self.cache_usage = Some(usage),
                Bg::SourceChecked(g, _) if g != self.startup_gen => {}
                Bg::SourceChecked(_, r) => match r.and_then(|c| self.add_checked_source(c)) {
                    Ok(_) => self.add_source_text.clear(),
                    Err(e) => self.toast(shown_reason(&e)),
                },
                Bg::CachePruned(pruned, usage) => {
                    self.cache_usage = Some(usage);
                    if pruned.files > 0 && self.cache_clearing {
                        self.toast(t!(
                            "toast.cache_cleared",
                            files = files_n(pruned.files as u64),
                            size = hw::human_bytes(pruned.bytes)
                        ));
                    }
                    self.cache_clearing = false;
                }
                // (an Open from before anonymous mode changed, or while it
                // is on: nothing opened)
                Bg::OpenChecked(g, _) | Bg::OpenRechecked(g, ..)
                    if g != self.open_gen || crate::anon::on() =>
                {
                    self.open_waiting = None;
                }
                Bg::OpenChecked(_, check) => self.open_checked(*check),
                Bg::OpenRechecked(_, path, same) => self.open_rechecked(path, same),
                Bg::Viewer(seq, r) => self.viewer_got(seq, *r),
                Bg::ViewerMore(seq, r) => self.viewer_more(seq, r),
            }
        }
        lap.push(("sampler", start.elapsed()));
        // the machine's live light
        if let Some(sampler) = self.sampler.as_mut()
            && let Some((loads, mem)) = sampler.poll().cloned()
        {
            self.apply_load(&loads, mem);
        }
        lap.push(("place", start.elapsed()));
        self.place_islands();
        if let Some(b) = self.world_box() {
            self.camera.world = (b.max.x - b.min.x).max(b.max.z - b.min.z);
        }
        self.mark_island_states();
        self.frame_first_view();
        self.connect_deadlines();
        self.watch_server();
        if let Some((since, said)) = self.open_waiting
            && !said
            && since.elapsed() > OPEN_PATIENCE
        {
            // (a check that hangs - a dead mount - is said, never waited for)
            self.open_waiting = Some((since, true));
            self.toast(t!("toast.disk_no_answer"));
        }
        self.pending_flight();
        if self.opts.frame_stats && start.elapsed() > Duration::from_millis(20) {
            lap.push(("end", start.elapsed()));
            let mut prev = Duration::ZERO;
            let parts: Vec<String> = lap
                .iter()
                .map(|(n, t)| {
                    let d = *t - prev;
                    prev = *t;
                    format!("{n} {:.1}", d.as_secs_f32() * 1000.0)
                })
                .collect();
            eprintln!("slow pump: before {}", parts.join(", "));
        }
    }

    /// The processor's load as its towers' light, the memory's in use.
    pub fn apply_load(&mut self, loads: &[f32], mem: f32) {
        let Some(isl) = self.islands.iter_mut().find(|i| i.hw.is_some()) else {
            return;
        };
        let (Some(hwi), Some(c)) = (isl.hw.as_ref(), isl.city.as_mut()) else {
            return;
        };
        let mut changed = false;
        for (node, part) in &hwi.parts {
            let Some(Placed::Building(b)) = c.layout.placed.get(*node as usize).copied() else {
                continue;
            };
            let target = match part {
                Part::Core(id) => loads.get(*id as usize).copied().unwrap_or(0.0),
                Part::Module | Part::MemoryInUse => mem,
                _ => continue,
            };
            // eased: the light follows the load slowly (never a flash); a
            // change too small to see changes nothing (no new frame set)
            let Some(inst) = c.inst.buildings.get(b as usize) else {
                continue;
            };
            let old = ((inst.info >> 8) & 0xff) as f32 / 255.0;
            let new = old + (target - old) * 0.5;
            if (new - old).abs() < 0.03 {
                continue;
            }
            Arc::make_mut(&mut c.inst).buildings[b as usize].set_glow(new);
            changed = true;
        }
        if changed {
            self.world_version += 1;
        }
    }

    /// Whether island `i`'s walk is kept in the cache: not the machine's,
    /// not a tiny one, and one on a removable medium, a network file
    /// system or a remote backend only when the settings say so.
    fn cacheable(&self, i: usize) -> bool {
        let isl = &self.islands[i];
        !matches!(
            isl.source,
            IslandSource::Hardware | IslandSource::System { .. }
        ) && isl.tree.len() >= 2
            && (!isl.sensitive || self.settings.cache_sensitive)
    }

    /// Saves island `i`'s walk: the tree lent to a thread, encoded there.
    fn save_cache(&self, i: usize) {
        let Some(dir) = self.cache_dir() else { return };
        if !self.cacheable(i) {
            return;
        }
        let isl = &self.islands[i];
        let tree = isl.tree.clone();
        let key = isl.source.key();
        let _ = std::thread::Builder::new()
            .name("afm-cache-save".into())
            .spawn(move || {
                let bytes = cache::encode(&tree, &key, now_secs());
                drop(tree);
                let _ = cache::save(&dir, &key, &bytes);
            });
    }

    /// Prunes the cache folder (at the start, and "clear" in the
    /// settings: everything) - on a thread.
    /// The walk cache's size and files, as last measured.
    pub fn cache_usage(&self) -> Option<(u64, usize)> {
        self.cache_usage
    }

    /// Measures the walk cache again (on a thread): Settings shows it as it
    /// is, not as it was at the start.
    fn measure_cache(&mut self) {
        let Some(dir) = self.cache_dir() else { return };
        let tx = self.bg_tx.clone();
        let wake = self.wake.clone();
        let _ = std::thread::Builder::new()
            .name("afm-cache-usage".into())
            .spawn(move || {
                let _ = tx.send(Bg::CacheUsage(cache::usage(&dir)));
                wake();
            });
    }

    fn prune_cache(&mut self, everything: bool) {
        let Some(dir) = self.cache_dir() else { return };
        let (max_bytes, max_age) = if everything {
            (0, Duration::ZERO)
        } else {
            (
                self.settings.cache_max_mb << 20,
                Duration::from_secs(self.settings.cache_max_days * 86_400),
            )
        };
        self.cache_clearing = everything;
        let tx = self.bg_tx.clone();
        let wake = self.wake.clone();
        let _ = std::thread::Builder::new()
            .name("afm-cache-prune".into())
            .spawn(move || {
                let pruned = cache::prune(&dir, max_bytes, max_age);
                let usage = cache::usage(&dir);
                let _ = tx.send(Bg::CachePruned(pruned, usage));
                wake();
            });
    }

    /// Saves every island's cache and the settings, and ends axross's
    /// server (at the end).
    pub fn save_all(&mut self) {
        if let Some(dir) = self.cache_dir() {
            let jobs: Vec<(Arc<crate::tree::Tree>, String)> = (0..self.islands.len())
                .filter(|&i| self.cacheable(i) && self.islands[i].fresh.is_none())
                .map(|i| (self.islands[i].tree.clone(), self.islands[i].source.key()))
                .collect();
            // (in parallel: the window is closing)
            std::thread::scope(|sc| {
                for (tree, key) in &jobs {
                    let dir = &dir;
                    sc.spawn(move || {
                        let bytes = cache::encode(tree, key, now_secs());
                        let _ = cache::save(dir, key, &bytes);
                    });
                }
            });
        }
        self.shutdown_mcp();
        self.settings.fly_speed = self.camera.speed;
        if let Some(size) = self.window_size {
            self.settings.window = Some(size);
        }
        let _ = self.save_settings();
    }

    /// Places the islands when a side changed: the layout thread makes the
    /// instances of each island that moves (no island is rebuilt here, and
    /// one that stays is not rebuilt at all).
    fn place_islands(&mut self) {
        self.scale_machine();
        let sides: Vec<f32> = self
            .islands
            .iter()
            .map(|i| i.city.as_ref().map_or(0.0, |c| c.side()))
            .collect();
        if sides != self.placed_sides {
            self.placed_sides = sides;
            let with_city: Vec<usize> = (0..self.islands.len())
                .filter(|&i| self.islands[i].city.is_some())
                .collect();
            let input: Vec<(Ring, f32)> = with_city
                .iter()
                .map(|&i| (self.islands[i].ring, self.placed_sides[i]))
                .collect();
            let offsets = city::place(&input);
            let theme = self.theme;
            let color = self.color_mode();
            for (k, &i) in with_city.iter().enumerate() {
                let id = self.islands[i].id;
                let hw = self.islands[i].hw.is_some();
                let Some(c) = self.islands[i].city.as_mut() else {
                    continue;
                };
                let want = offsets[k];
                if c.offset == want {
                    c.target = Some(want);
                    c.shown = true;
                    continue;
                }
                if c.target == Some(want) {
                    continue; // (asked already)
                }
                c.target = Some(want);
                if hw {
                    // (the machine's island is small: placed here)
                    c.offset = want;
                    c.rebuild(theme);
                    c.shown = true;
                } else {
                    self.layout.place(world::PlaceJob {
                        id,
                        layout: c.layout.clone(),
                        ring: c.ring,
                        offset: want,
                        theme,
                        color,
                    });
                }
            }
            self.beams_dirty = true;
        }
        if !std::mem::take(&mut self.beams_dirty) {
            return;
        }
        // the beams from the disks to their islands
        self.beams.clear();
        let hw_index = self.islands.iter().position(|i| i.hw.is_some());
        if let Some(h) = hw_index {
            let mut disk_at: Vec<(usize, Vec3)> = Vec::new();
            if let (Some(hwi), Some(hc)) =
                (self.islands[h].hw.as_ref(), self.islands[h].city.as_ref())
            {
                for (node, part) in &hwi.parts {
                    if let (Part::Disk(d), Some(Placed::Building(b))) =
                        (part, hc.layout.placed.get(*node as usize))
                    {
                        let c = hc.boxes[*b as usize].center();
                        disk_at.push((*d, vec3(c.x + hc.offset[0], 0.0, c.z + hc.offset[1])));
                    }
                }
            }
            for isl in &self.islands {
                let Some(c) = isl.city.as_ref().filter(|c| c.shown) else {
                    continue;
                };
                // (one beam from each disk it lives on: RAID members, a pool)
                for d in &isl.disks {
                    let Some((_, from)) = disk_at.iter().find(|(k, _)| k == d) else {
                        continue;
                    };
                    let to = c.center();
                    // (to the island's edge facing the machine)
                    let dir = (to - *from).normalized();
                    let end = to - dir * (c.side() * 0.5);
                    self.beams
                        .push(city::beam(*from, end, city::pack_color(self.theme.accent)));
                }
            }
            // /dev's disks tied to the machine's: /dev/nvme0n1 to its disk
            if let Some(m) = &self.machine {
                for isl in &self.islands {
                    let (
                        IslandSource::System {
                            kind: crate::systree::SysKind::Dev,
                            ..
                        },
                        Some(c),
                    ) = (
                        &isl.source,
                        isl.city.as_ref().filter(|c| c.shown && !isl.stale),
                    )
                    else {
                        continue;
                    };
                    for (d, from) in &disk_at {
                        let Some(disk) = m.disks.get(*d) else {
                            continue;
                        };
                        let node = isl.tree.root().children.iter().copied().find(|&k| {
                            isl.tree
                                .get(k)
                                .is_some_and(|n| n.name.as_encoded_bytes() == disk.name.as_bytes())
                        });
                        if let Some(Placed::Building(b)) =
                            node.and_then(|n| c.layout.placed.get(n as usize))
                            && let Some(bx) = c.boxes.get(*b as usize)
                        {
                            let bc = bx.center();
                            let to = vec3(bc.x + c.offset[0], 0.0, bc.z + c.offset[1]);
                            self.beams.push(city::beam(
                                *from,
                                to,
                                city::pack_color(Color32::from_rgb(0x45, 0xc0, 0xe8)),
                            ));
                        }
                    }
                }
            }
        }
        self.world_version += 1;
    }

    /// The machine's island grows with the biggest city (about a quarter of
    /// its side, in steps of half again): never a speck beside it.
    fn scale_machine(&mut self) {
        let biggest = self
            .islands
            .iter()
            .filter(|i| i.hw.is_none())
            .filter_map(|i| i.city.as_ref().map(|c| c.side()))
            .fold(0.0f32, f32::max);
        let k = machine_scale(biggest, hw::SIDE);
        if k == self.machine_scale {
            return;
        }
        let theme = self.theme;
        let Some(isl) = self.islands.iter_mut().find(|i| i.hw.is_some()) else {
            return;
        };
        let (Some(hwi), Some(old)) = (isl.hw.as_ref(), isl.city.as_ref()) else {
            return;
        };
        self.machine_scale = k;
        let l = Arc::new(hwi.layout.scaled(k));
        let boxes = Arc::new(city::boxes_of(&l));
        let bvh = Arc::new(crate::pick::Bvh::build(&boxes));
        let mut c = IslandCity::new(Ring::Hardware, l, bvh, boxes);
        c.offset = old.offset;
        c.rebuild(theme);
        isl.city = Some(c);
        // (the light it had comes back with the next sample)
        self.world_version += 1;
    }

    // ------------------------------------------------------------------
    // the view
    // ------------------------------------------------------------------

    fn cities(&self) -> Vec<&IslandCity> {
        self.islands
            .iter()
            .filter_map(|i| i.city.as_ref())
            .collect()
    }

    /// Index of island k-th with a city (as `cities()` orders them) in
    /// `self.islands`.
    fn island_of_city(&self, k: usize) -> Option<usize> {
        (0..self.islands.len())
            .filter(|&i| self.islands[i].city.is_some())
            .nth(k)
    }

    fn world_box(&self) -> Option<Aabb> {
        self.cities()
            .iter()
            .map(|c| c.aabb())
            .reduce(|a, b| a.union(b))
    }

    /// The first view: until the camera is moved by hand, the biggest city
    /// is framed (again when it has grown or shrunk by a sixth) - or the
    /// island a teleport or Z framed, while it grows (a system's island
    /// filling in after its connect).
    fn frame_first_view(&mut self) {
        if !self.auto_frame {
            return;
        }
        let shown = |i: &crate::world::Island| {
            i.city
                .as_ref()
                .filter(|c| c.shown && c.target.is_none_or(|t| t == c.offset))
                .map(|c| (c.side(), c.offset))
        };
        let best = match self.frame_on {
            Some(id) => self
                .islands
                .iter()
                .enumerate()
                .find(|(_, i)| i.id == id)
                .and_then(|(k, i)| shown(i).map(|s| (k, i.id, s))),
            None => self
                .islands
                .iter()
                .enumerate()
                .filter(|(_, i)| i.hw.is_none())
                .filter_map(|(k, i)| shown(i).map(|s| (k, i.id, s)))
                .max_by(|a, b| a.2.0.total_cmp(&b.2.0)),
        };
        let Some((k, id, (mut side, at))) = best else {
            return;
        };
        // (several local folders - given together, or kept in Sources -
        // are framed together in the first view: none of them cut off at
        // the window's edge)
        let locals: Option<Aabb> = if self.frame_on.is_none() {
            let boxes: Vec<Aabb> = self
                .islands
                .iter()
                .filter(|i| matches!(i.source, IslandSource::Local { .. }) && i.hw.is_none())
                .filter(|i| shown(i).is_some())
                .filter_map(|i| i.city.as_ref().map(|c| c.aabb()))
                .collect();
            (boxes.len() > 1).then(|| boxes.into_iter().reduce(|a, b| a.union(b)).expect("two"))
        } else {
            None
        };
        if let Some(b) = locals {
            side = (b.max.x - b.min.x).max(b.max.z - b.min.z);
        }
        // (again when it grew or shrank by a sixth, or moved - a growing
        // system's island makes room in its ring)
        let again = match self.framed {
            Some((fid, fside, fat)) => {
                let moved = (at[0] - fat[0]).abs().max((at[1] - fat[1]).abs());
                fid != id
                    || side > fside * 1.17
                    || side < fside * 0.83
                    || moved > side.max(160.0) * 0.1
            }
            None => true,
        };
        if !again {
            return;
        }
        let first = self.framed.is_none() || self.frame_on.is_none();
        self.framed = Some((id, side, at));
        // (only small cities - empty or missing folders - beside the
        // machine's island: the world whole, never half the machine)
        let machine = self
            .islands
            .iter()
            .filter(|i| i.hw.is_some())
            .filter_map(|i| i.city.as_ref().map(|c| c.side()))
            .fold(0.0f32, f32::max);
        let (pos, target) = if self.frame_on.is_none() && side < machine {
            self.box_view(self.world_box().expect("a city"))
        } else if let Some(b) = locals {
            self.box_view(b)
        } else {
            self.island_view(k)
        };
        let (yaw, pitch) = look_angles(pos, target);
        if first {
            self.camera.flight = None;
            self.camera.pos = pos;
            self.camera.yaw = yaw;
            self.camera.pitch = pitch;
            self.camera.target = target;
            self.camera.distance = (pos - target).length();
        } else {
            // (an island that grew: the camera glides back to see it whole)
            let cities = self.cities();
            let ceiling = |a: Vec3, b: Vec3| city::ceiling(&cities, a, b);
            let mut cam = self.camera.clone();
            cam.fly_path(pos, (yaw, pitch), &ceiling, true, Some(target));
            self.camera = cam;
        }
        self.world_version += 1;
    }

    /// The low view of island `i`: 15 degrees down, the island whole in
    /// the window, the horizon and the sky's rain in its upper third (an
    /// empty or failed island seen from far enough to read its state).
    /// The eye and the point it looks at.
    fn island_view(&self, i: usize) -> (Vec3, Vec3) {
        let Some(c) = self.islands.get(i).and_then(|x| x.city.as_ref()) else {
            return (self.camera.pos, self.camera.target);
        };
        self.box_view(c.aabb())
    }

    /// The low view of a box (an island's, the world's).
    fn box_view(&self, b: Aabb) -> (Vec3, Vec3) {
        let side = (b.max.x - b.min.x).max(b.max.z - b.min.z);
        let grow = ((160.0 - side) * 0.5).max(0.0);
        let min = vec3(b.min.x - grow, 0.0, b.min.z - grow);
        let max = vec3(b.max.x + grow, b.max.y.max(1.0), b.max.z + grow);
        let eye = crate::camera::frame_box(
            min,
            max,
            crate::camera::LOW_PITCH,
            self.camera.fov_y,
            self.view_aspect,
        );
        // (looked at: the island's middle - orbit turns round it)
        let target = vec3((min.x + max.x) * 0.5, 0.0, (min.z + max.z) * 0.5);
        (eye, target)
    }

    /// Frames an island whole (Z, the inspect panel's button): the low
    /// view, kept while the island grows until the camera is moved.
    pub fn frame_island(&mut self, island: usize) {
        self.moves_asked += 1;
        let Some(id) = self
            .islands
            .get(island)
            .filter(|i| i.city.is_some())
            .map(|i| i.id)
        else {
            return;
        };
        let (pos, target) = self.island_view(island);
        let (yaw, pitch) = look_angles(pos, target);
        let cities = self.cities();
        let ceiling = |a: Vec3, b: Vec3| city::ceiling(&cities, a, b);
        let mut cam = self.camera.clone();
        cam.fly_path(
            pos,
            (yaw, pitch),
            &ceiling,
            self.slow_flights(),
            Some(target),
        );
        self.camera = cam;
        self.keep_framed(island, id);
    }

    /// Keeps island `island` framed while it grows (until moved by hand).
    fn keep_framed(&mut self, island: usize, id: u64) {
        self.auto_frame = true;
        self.frame_on = Some(id);
        self.framed = self
            .islands
            .get(island)
            .and_then(|i| i.city.as_ref())
            .map(|c| (id, c.side(), c.offset));
    }

    /// Home: back to the low view of the biggest city (the first view).
    pub fn home(&mut self) {
        self.moves_asked += 1;
        let best = self
            .islands
            .iter()
            .enumerate()
            .filter(|(_, i)| i.hw.is_none())
            .filter_map(|(k, i)| i.city.as_ref().map(|c| (k, c.side())))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, _)| k);
        match best {
            Some(k) => {
                self.frame_island(k);
                // (the biggest, whichever that is: not this island for good)
                self.frame_on = None;
            }
            None => self.overview(true),
        }
    }

    /// The islands' grounds show their state: connecting (a breathing
    /// outline), failed (amber hatching).
    fn mark_island_states(&mut self) {
        for isl in &mut self.islands {
            let system = match &isl.source {
                IslandSource::Mcp { backend, .. } => backend.profile.clone(),
                _ => None,
            };
            let connecting = system
                .as_ref()
                .and_then(|n| self.live.get(n))
                .is_some_and(|l| l.state == SysState::Connecting);
            let failed = isl.status.error.is_some() && isl.from_cache.is_none();
            let state = if connecting {
                city::flags::UNREAD
            } else if failed {
                city::flags::DENIED
            } else {
                0
            };
            if let Some(c) = isl.city.as_mut()
                && c.state != state
            {
                c.state = state;
                self.world_version += 1;
            }
        }
    }

    /// The fog's density for the world as it is: about 0.00055 for a city
    /// of a kilometre, thinner for bigger ones.
    fn fog_density(&self) -> f32 {
        let extent = self
            .world_box()
            .map_or(1000.0, |b| (b.max.x - b.min.x).max(b.max.z - b.min.z));
        (1.4 / (extent * 1.6).max(2500.0)).min(0.00056)
    }

    /// How the shader draws far buildings this frame (picking, labels and
    /// the level of detail follow it).
    pub fn raise(&self) -> render::Raise {
        render::Raise {
            look: self.far_look(),
            lens: 2.0 * (self.camera.fov_y * 0.5).tan(),
            // (in pixels, as the shader has it)
            height: (self.view_rect.height() * self.ppp).max(1.0),
            eye: self.camera.pos,
        }
    }

    /// The far view's knobs for the world as it is ([`render::far_look`]).
    /// At the true and logarithmic scales no far roof is raised: the
    /// heights are what they say.
    fn far_look(&self) -> [f32; 4] {
        let (width, top) = self.world_box().map_or((1000.0, 30.0), |b| {
            ((b.max.x - b.min.x).max(b.max.z - b.min.z), b.max.y)
        });
        let mut look = render::far_look(width, top);
        if self.size_mode() != crate::layout::SizeMode::Skyline {
            look[0] = 0.0;
        }
        look
    }

    /// How high the buildings stand now.
    pub fn size_mode(&self) -> crate::layout::SizeMode {
        crate::layout::SizeMode::from_key(&self.settings.size_mode).unwrap_or_default()
    }

    /// What the colours say now.
    pub fn color_mode(&self) -> city::ColorMode {
        city::ColorMode::from_key(&self.settings.color_mode).unwrap_or_default()
    }

    /// The scale over the whole city (the default - unless each island
    /// has its own): the biggest file of all islands
    /// [`crate::layout::TALLEST`] of the biggest island's side high. The
    /// system's own trees are left out (a disk's /dev entry would make
    /// every file a sliver): they have their own.
    pub fn city_scale(&self) -> Option<crate::layout::Scale> {
        if self.settings.size_per_island || self.size_mode() == crate::layout::SizeMode::Skyline {
            return None;
        }
        let (mut max, mut side) = (0f64, 0f32);
        for isl in &self.islands {
            if matches!(isl.source, IslandSource::System { .. }) {
                continue;
            }
            if let (None, Some(c)) = (&isl.hw, &isl.city) {
                max = max.max(c.layout.max_bytes);
                side = side.max(c.layout.side);
            }
        }
        (max > 0.0 && side > 0.0).then_some(crate::layout::Scale {
            max_bytes: max,
            height: side * crate::layout::TALLEST,
        })
    }

    fn look(&self) -> world::Look {
        world::Look {
            size: self.size_mode(),
            scale: self.city_scale(),
            color: self.color_mode(),
        }
    }

    /// Whether the buildings may grow or shrink into a new look over a
    /// second (colours alone blend always): only on the map and standing still. Flying - or in a
    /// headset - the buildings beside the eye would sweep their lit edges
    /// across the view many times a second (C 17 by the flash meter, the
    /// guard not seeing lines so fine): the new look is there at once
    /// then, one change of the picture, on the look's clock.
    fn may_morph(&self) -> bool {
        !self.opts.headset
            && self.camera.mode == Mode::Orbit
            && !self.camera.flying()
            && !self.view_moving()
    }

    /// Every city laid out again (the size mode, its scale), morphing
    /// from what is shown.
    fn relayout_all(&mut self, morph: bool) {
        // (never grown in a headset, whoever asks: the buildings beside
        // the player's eye would sweep their lit edges across the view -
        // review 12, H-2)
        let morph = morph && !self.opts.headset;
        let long_ago = Instant::now()
            .checked_sub(Duration::from_secs(60))
            .unwrap_or_else(Instant::now);
        for isl in &mut self.islands {
            if isl.hw.is_none() && isl.city.is_some() {
                isl.dirty = true;
                isl.morph_next = morph;
                isl.last_layout = long_ago;
            }
        }
    }

    /// Whether a change of look may begin now - at most two a second (a
    /// held key repeats: each change is a blend of the whole picture);
    /// else it waits for its turn (`look_pending`).
    fn look_turn(&mut self, change: LookChange) -> bool {
        let now = self.time();
        if now - self.look_last < LOOK_GAP {
            self.look_pending = Some(change);
            return false;
        }
        self.look_last = now;
        self.look_pending = None;
        true
    }

    /// Another size mode: the heights grow or shrink into it.
    pub fn set_size_mode(&mut self, m: crate::layout::SizeMode) {
        if m == self.size_mode() || !self.look_turn(LookChange::Size(m)) {
            return;
        }
        self.settings.size_mode = m.key().into();
        let _ = self.save_settings();
        // (a headset: at once - the buildings growing beside the player's
        // eye over the morph's second sweep their lit edges across the
        // view past the flash rule (tests/vr_gpu.rs); at once it is one
        // change of the picture, on the look's clock)
        self.relayout_all(!self.opts.headset);
        self.toast(t!("toast.heights", mode = size_mode_words(m)));
    }

    /// The true and logarithmic scales per island (or one over the city).
    pub fn set_size_per_island(&mut self, on: bool) {
        if on == self.settings.size_per_island || !self.look_turn(LookChange::OwnScale(on)) {
            return;
        }
        self.settings.size_per_island = on;
        let _ = self.save_settings();
        if self.size_mode() != crate::layout::SizeMode::Skyline {
            self.relayout_all(!self.opts.headset);
        }
    }

    /// Sizes by the space taken on the disk, or by length: every city laid
    /// out again by the other size - on the look's clock, as the heights.
    pub fn set_size_by_allocated(&mut self, on: bool) {
        if on == self.settings.size_by_allocated || !self.look_turn(LookChange::Allocated(on)) {
            return;
        }
        self.settings.size_by_allocated = on;
        let _ = self.save_settings();
        for isl in &mut self.islands {
            if isl.hw.is_none() {
                isl.dirty = true;
                isl.epoch += 1;
            }
        }
    }

    /// Another colour mode: the colours fade into it.
    pub fn set_color_mode(&mut self, m: city::ColorMode) {
        if m == self.color_mode() || !self.look_turn(LookChange::Color(m)) {
            return;
        }
        self.settings.color_mode = m.key().into();
        let _ = self.save_settings();
        let theme = self.theme;
        for isl in &mut self.islands {
            let id = isl.id;
            let Some(c) = isl.city.as_mut() else { continue };
            if isl.hw.is_some() {
                continue;
            }
            isl.morph_next = true;
            self.layout.place(world::PlaceJob {
                id,
                layout: c.layout.clone(),
                ring: c.ring,
                offset: c.offset,
                theme,
                color: m,
            });
        }
        self.toast(match m {
            city::ColorMode::Type => t!("toast.colours_type"),
            city::ColorMode::Access => t!("toast.colours_access"),
        });
    }

    /// How far a change of design is (1: done, or none under way).
    pub fn design_blend(&self) -> f32 {
        crate::math::smoothstep(self.design_k.clamp(0.0, 1.0))
    }

    /// The change of design moved on to now (once a frame).
    fn step_design(&mut self) {
        if self.design_k >= 1.0 {
            return;
        }
        let now = self.time();
        let dt = (now - self.design_clock).clamp(0.0, 1.0 / 30.0);
        self.design_clock = now;
        self.design_k = (self.design_k + dt / DESIGN_SECONDS).min(1.0);
    }

    /// The design shown (its key).
    pub fn design(&self) -> &'static str {
        self.theme.key
    }

    /// The camera's flights as the design has them (the classic flight,
    /// without its curve and bank, with reduced motion).
    pub fn flight_style(&self) -> crate::theme::FlightStyle {
        if self.settings.reduce_motion {
            crate::theme::FlightStyle::CLASSIC
        } else {
            self.theme.flight
        }
    }

    /// Another design (Settings): the old and the new drawn and mixed over
    /// [`DESIGN_SECONDS`] - the sky, the floors, the buildings' faces and
    /// their colours, egui's colours cross-faded - never a cut of the
    /// whole picture. One at a time, and on the looks' clock (at most two
    /// changes of look a second): one asked for while another runs waits
    /// for its end.
    pub fn set_design(&mut self, key: &str) {
        let to = theme::find(key);
        if to.key == self.theme.key {
            if self.look_pending == Some(LookChange::Design(to.key)) {
                self.look_pending = None;
            }
            return;
        }
        if self.design_blend() < 1.0 {
            self.look_pending = Some(LookChange::Design(to.key));
            return;
        }
        if !self.look_turn(LookChange::Design(to.key)) {
            return;
        }
        let now = self.time();
        self.design_from = self.theme;
        self.design_k = 0.0;
        self.design_clock = now;
        self.theme = to;
        self.settings.theme = to.key.into();
        let _ = self.save_settings();
        // (egui's colours: the window's drawing cross-faded into them)
        self.cross_fade();
        let color = self.color_mode();
        for isl in &mut self.islands {
            let id = isl.id;
            let Some(c) = isl.city.as_mut() else { continue };
            if isl.hw.is_some() {
                c.rebuild_morphing(to, now);
            } else {
                // (the instances carry the design's colours: made again
                // where they stand, morphing into them)
                isl.morph_next = true;
                self.layout.place(world::PlaceJob {
                    id,
                    layout: c.layout.clone(),
                    ring: c.ring,
                    offset: c.offset,
                    theme: to,
                    color,
                });
            }
        }
        self.beams_dirty = true;
        self.world_version += 1;
        self.toast(t!("toast.design", name = to.name, words = to.words()));
    }

    /// The city laid out at the city scale it was asked with (a bigger
    /// file or island came: the scale moved - laid out again).
    fn keep_city_scale(&mut self) {
        let scale = self.city_scale();
        let off = self.islands.iter().any(|isl| {
            isl.hw.is_none()
                && !matches!(isl.source, IslandSource::System { .. })
                && isl.city.as_ref().is_some_and(|c| {
                    c.layout.size_mode == self.size_mode()
                        && scale.is_some_and(|s| {
                            c.layout.scale.is_none_or(|l| {
                                (l.max_bytes - s.max_bytes).abs() > s.max_bytes * 0.01
                                    || (l.height - s.height).abs() > s.height * 0.01
                            })
                        })
                })
        });
        if off && self.opts.headset {
            // (a headset: the whole city's heights change at once - on the
            // look's clock, as every other change of the heights; review 12
            // confirmation, I-3)
            let now = self.time();
            if now - self.look_last < LOOK_GAP {
                return;
            }
            self.look_last = now;
        }
        if off {
            for isl in &mut self.islands {
                if isl.hw.is_none() && isl.city.is_some() && !isl.layout_pending {
                    isl.dirty = true;
                }
            }
        }
    }

    /// Looks at the whole world from above and aside.
    pub fn overview(&mut self, fly: bool) {
        self.moves_asked += 1;
        self.auto_frame = false;
        let Some(b) = self.world_box() else { return };
        let c = b.center();
        let size = (b.max.x - b.min.x).max(b.max.z - b.min.z).max(100.0);
        // (over the tallest tower too: a true-size one may stand km high)
        let pos = vec3(c.x, (size * 0.55).max(b.max.y * 1.25), c.z + size * 0.75);
        let target = vec3(c.x, 0.0, c.z);
        let (yaw, pitch) = look_angles(pos, target);
        if fly {
            let cities = self.cities();
            let ceiling = |a: Vec3, b: Vec3| city::ceiling(&cities, a, b);
            let mut cam = self.camera.clone();
            cam.fly_path(
                pos,
                (yaw, pitch),
                &ceiling,
                self.slow_flights(),
                Some(target),
            );
            self.camera = cam;
        } else {
            self.camera.pos = pos;
            self.camera.yaw = yaw;
            self.camera.pitch = pitch;
            self.camera.target = target;
            self.camera.distance = (pos - target).length();
        }
    }

    /// What the pointer would pick at a point of the view (-1..1 each way,
    /// y up): as drawn, raised far roofs and widened far towers included.
    pub fn pick_ndc(&self, ndc: [f32; 2]) -> Option<(usize, NodeId)> {
        let r = self.view_rect;
        let px = [2.0 / r.width().max(1.0), 2.0 / r.height().max(1.0)];
        self.pick_near(ndc, px, self.view_aspect)
            .map(|h| (self.island_of_city(h.island).unwrap_or(0), h.node))
    }

    /// Anonymous mode on or off (the style from the settings), at once:
    /// every name shown is made up or hidden from this frame on (the
    /// machine's island and the Teleport menu included); the search, the
    /// preview and Open are off while it is on.
    pub fn set_anonymous(&mut self, on: bool) {
        let style = if on {
            crate::anon::Style::parse(&self.settings.anonymous_style)
                .unwrap_or(crate::anon::Style::Replace)
        } else {
            crate::anon::Style::Off
        };
        crate::anon::set(style, self.settings.anonymous_seed);
        // (an Open asked for before: never goes on - its check comes back
        // to nothing)
        self.open_gen += 1;
        self.open_waiting = None;
        if on {
            self.search = None;
            self.preview = None;
            // (an open viewer shows a real name and content: closed; what
            // was typed into the fields is cleared - it may hold a name)
            self.close_viewer();
            // (the Open dialog names the file: closed, nothing opened)
            self.open_ask = None;
            self.search_text.clear();
            self.teleport_filter.clear();
            self.add_source_text.clear();
            // (and their undo: Ctrl+Z in a cleared field brings back
            // nothing typed before)
            self.egui_ctx
                .data_mut(|d| d.remove_by_type::<egui::text_edit::TextEditState>());
        }
        // (every cache of what is shown made again)
        self.systems_version += 1;
        self.tp_cache.stamp = None;
        self.world_version += 1;
        self.toast(if on {
            t!("toast.anonymous_on")
        } else {
            t!("toast.anonymous_off")
        });
    }

    /// The chosen thing's preview as text, when it has come and is text
    /// (the tests).
    pub fn preview_text(&self) -> Option<String> {
        match &self.preview.as_ref()?.preview.as_ref()?.content {
            preview::Content::Text(text) => Some(text.clone()),
            _ => None,
        }
    }

    /// The 3D view's place in the window (points).
    pub fn view_rect(&self) -> Rect {
        self.view_rect
    }

    /// What is drawn at a point of the view (`px`: a point's size there):
    /// what the ray meets - or, when it meets nothing, what lies within
    /// two points of it (a far tower two pixels wide, its lit edge or its
    /// glow a pixel beside it: the pointer on its light names it).
    fn pick_near(&self, ndc: [f32; 2], px: [f32; 2], aspect: f32) -> Option<city::Hit> {
        let cities = self.cities();
        let raise = self.raise();
        let at = |dx: f32, dy: f32| {
            let ray = self
                .camera
                .ray([ndc[0] + dx * px[0], ndc[1] + dy * px[1]], aspect);
            city::pick(&cities, &ray, &raise)
        };
        if let Some(h) = at(0.0, 0.0) {
            return Some(h);
        }
        // (nearest first: below - a tower's top is above its body - then
        // aside, then above)
        const AROUND: [(f32, f32); 8] = [
            (0.0, -1.0),
            (-1.0, 0.0),
            (1.0, 0.0),
            (0.0, -2.0),
            (-2.0, -1.0),
            (2.0, -1.0),
            (0.0, 1.0),
            (-2.0, 0.0),
        ];
        // (a thing standing up - a tower, a block - not the floor beyond)
        AROUND
            .iter()
            .find_map(|&(dx, dy)| at(dx, dy).filter(|h| h.aabb.max.y - h.aabb.min.y > 2.0))
    }

    /// Where a world point is in the view (-1..1 each way, y up), if in
    /// front of the camera.
    pub fn to_ndc(&self, p: Vec3) -> Option<[f32; 2]> {
        let vp = self.camera.proj(self.view_aspect).mul(&self.camera.view());
        let c = vp.transform([p.x, p.y, p.z, 1.0]);
        (c[3] > 0.0).then(|| [c[0] / c[3], c[1] / c[3]])
    }

    /// Whether a world point is inside the 3D view as the camera stands
    /// (tests: the first view frames the whole city).
    pub fn in_view(&self, p: Vec3) -> bool {
        let vp = self.camera.proj(self.view_aspect).mul(&self.camera.view());
        let c = vp.transform([p.x, p.y, p.z, 1.0]);
        c[3] > 0.0 && (c[0] / c[3]).abs() <= 1.0 && (c[1] / c[3]).abs() <= 1.0
    }

    /// Whether the flash guard veils any part of the picture now, and how
    /// many times it began to (tests, the status line).
    pub fn guard_veiling(&self) -> bool {
        self.render_stats
            .as_ref()
            .and_then(|s| s.lock().ok().map(|s| s.veil))
            .unwrap_or(false)
    }

    pub fn guard_engaged(&self) -> u64 {
        self.render_stats
            .as_ref()
            .and_then(|s| s.lock().ok().map(|s| s.engaged))
            .unwrap_or(0)
    }

    /// Places the camera (tests, screenshots).
    pub fn look_from(&mut self, pos: Vec3, target: Vec3) {
        self.auto_frame = false;
        let (yaw, pitch) = look_angles(pos, target);
        self.camera.flight = None;
        self.camera.pos = pos;
        self.camera.yaw = yaw;
        self.camera.pitch = pitch;
        self.camera.roll = 0.0;
        self.camera.target = target;
        self.camera.distance = (pos - target).length();
        // (the view set at once, as a teleport sets it: a cut - no motion,
        // no blend with the place left)
        self.cut = true;
        self.blend_motion = 0.0;
        self.blend_held = 0.0;
    }

    /// The world box of an island's node.
    pub fn node_box(&self, island: usize, node: NodeId) -> Option<Aabb> {
        let isl = self.islands.get(island)?;
        let c = isl.city.as_ref()?;
        let placed = city::placed_ancestor(c, &isl.tree, node)?;
        city::node_box(c, placed)
    }

    /// Flies to an island's node and chooses it.
    pub fn fly_to(&mut self, island: usize, node: NodeId) {
        self.moves_asked += 1;
        self.auto_frame = false;
        let Some(b) = self.node_box(island, node) else {
            return;
        };
        self.select(island, node);
        let size = (b.max - b.min).length();
        let cities = self.cities();
        let ceiling = |a: Vec3, b: Vec3| city::ceiling(&cities, a, b);
        let mut cam = self.camera.clone();
        cam.fly_to(b.center(), size, &ceiling, self.slow_flights());
        self.camera = cam;
    }

    /// Jumps to an island's node at once (with the warp).
    pub fn teleport_to(&mut self, island: usize, node: NodeId) {
        self.moves_asked += 1;
        self.auto_frame = false;
        if self.time() - self.last_teleport < TELEPORT_GAP {
            // (its turn comes: nothing changes before - not even the
            // choice, whose light would flicker with every request)
            self.queued_target = Some((island, node));
            return;
        }
        self.queued_target = None;
        if node == 0 && self.islands.get(island).is_some_and(|i| i.city.is_some()) {
            // (an island: seen whole - an empty or failed one from far
            // enough to read its state)
            self.select(island, 0);
            let (pos, target) = self.island_view(island);
            let (yaw, pitch) = look_angles(pos, target);
            self.teleport(pos, yaw, pitch);
            if self.camera.mode == Mode::Orbit {
                self.camera.target = target;
                self.camera.distance = (pos - target).length();
            }
            // (kept whole while it grows: a system filling in)
            if let Some(id) = self.islands.get(island).map(|i| i.id) {
                self.keep_framed(island, id);
            }
            return;
        }
        let Some(b) = self.node_box(island, node) else {
            return;
        };
        self.select(island, node);
        let c = b.center();
        let size = (b.max - b.min).length().max(12.0);
        let mut pos = c + vec3(size * 0.35, size * 0.55, size * 0.7);
        let cities = self.cities();
        pos.y = pos.y.max(city::ceiling(&cities, pos, pos) + 3.0);
        let (yaw, pitch) = look_angles(pos, c);
        self.teleport(pos, yaw, pitch);
        if self.camera.mode == Mode::Orbit {
            self.camera.target = c;
            self.camera.distance = (pos - c).length();
        }
    }

    /// A teleport, at most one every [`TELEPORT_GAP`] (more wait their
    /// turn: the warp never strobes).
    pub fn teleport(&mut self, pos: Vec3, yaw: f32, pitch: f32) {
        self.moves_asked += 1;
        if self.time() - self.last_teleport < TELEPORT_GAP {
            self.queued_teleport = Some((pos, yaw, pitch));
            return;
        }
        // (teleports in quick succession - a storm of them - jump without
        // the warp: its streaks would add to the cuts' changes of light)
        let alone = self.time() - self.last_teleport > 2.0;
        self.last_teleport = self.time();
        self.cut = true;
        let warp = !self.slow_flights() && alone;
        self.camera.teleport(pos, yaw, pitch, warp);
    }

    pub fn select(&mut self, island: usize, node: NodeId) {
        self.selected = Some((island, node));
        self.sel_box = self.node_box(island, node);
        self.start_preview(island, node);
    }

    fn start_preview(&mut self, island: usize, node: NodeId) {
        // (anonymous: no preview - a file's content and pictures would show
        // what the names hide)
        if crate::anon::on() {
            self.preview = None;
            return;
        }
        let Some(isl) = self.islands.get(island) else {
            return;
        };
        let Some(n) = isl.tree.get(node) else { return };
        let id = isl.id;
        // (what was shown stays until the new one is ready - never a blank
        // "reading" between two pictures: stepping through white pages is
        // no strobe)
        let (shown, of, texture) = match self.preview.take() {
            Some(v) => (v.preview, v.of, v.texture),
            None => (None, None, None),
        };
        self.preview_waiting = None;
        self.preview = Some(PreviewView {
            island: id,
            node,
            loading: true,
            preview: shown,
            of,
            texture,
        });
        let not_open = matches!(isl.source, IslandSource::Mcp { .. }) && isl.walker.is_none();
        let at = match &isl.source {
            IslandSource::Local { root, .. } => Some(Where::Local(isl.tree.local_path(root, node))),
            // (the system's trees: by the rules of crate::systree)
            IslandSource::System { .. } => system_path(isl, node).map(Where::Local),
            // (a system not open yet: nothing to ask its server)
            IslandSource::Mcp { .. } if not_open => None,
            IslandSource::Mcp {
                client,
                backend,
                root,
            } => Some(Where::Remote {
                client: client.clone(),
                backend: backend.id.clone(),
                path: isl.tree.remote_path_bytes(root, node),
            }),
            // (a made-up file the access view says you may not read: no
            // content either)
            IslandSource::Demo { .. } if n.perm.known() && !n.perm.can(crate::tree::Perm::READ) => {
                None
            }
            // (the demo's home and NAS: their sample content from the
            // demo's server)
            IslandSource::Demo { .. } => self.opts.mcp_client.clone().map(|client| Where::Remote {
                client,
                backend: "demo".into(),
                path: isl.tree.remote_path_bytes("/", node),
            }),
            _ => None,
        };
        let Some(at) = at else {
            // (nothing to read: no preview - in its turn, as any other, and
            // never the one before shown as this file's)
            self.preview_waiting = Some((
                id,
                node,
                Box::new(Preview {
                    content: Content::Empty,
                    truncated: false,
                    details: Default::default(),
                }),
            ));
            self.show_waiting_preview();
            return;
        };
        let name = n.name.to_string_lossy().into_owned();
        let (size, is_dir) = (n.size, n.kind == Kind::Dir);
        // (one preview at a time: the worker takes only the newest request)
        let _ = self.preview_jobs.send(PreviewJob {
            island: id,
            node,
            at,
            name,
            size,
            is_dir,
        });
    }

    /// Runs a search (from the field, or tests).
    pub fn run_search(&mut self, query: &str) {
        // (anonymous: off - it would find the real names the window hides)
        if crate::anon::on() && !query.trim().is_empty() {
            self.search = None;
            self.toast(t!("toast.search_anonymous"));
            return;
        }
        self.search_text = query.to_string();
        self.search = if query.trim().is_empty() {
            None
        } else {
            Some(Search::new(query))
        };
        self.search_index = 0;
        self.world_version += 1;
    }

    fn step_search(&mut self, budget: Duration) {
        let Some(s) = self.search.as_mut() else {
            return;
        };
        if s.done {
            return;
        }
        let trees: Vec<Option<&crate::tree::Tree>> =
            self.islands.iter().map(|i| Some(&*i.tree)).collect();
        let before = s.hits.len();
        s.step(&trees, budget);
        if s.hits.len() != before {
            self.world_version += 1;
        }
    }

    /// Goes to the next search hit.
    pub fn next_hit(&mut self, teleport: bool) {
        let Some(s) = self.search.as_ref() else {
            return;
        };
        if s.hits.is_empty() {
            return;
        }
        let (i, n) = s.hits[self.search_index % s.hits.len()];
        self.search_index = (self.search_index + 1) % s.hits.len();
        if teleport {
            self.teleport_to(i, n);
        } else {
            self.fly_to(i, n);
        }
    }

    /// A headset's pillars follow the search calmly (review 12
    /// confirmation, L-4: each key typed replaced the search, every pillar
    /// went out at once and came back as hits were found - a change of the
    /// picture with every key): they change at most twice a second (the
    /// look's gap), and a new search's take the old ones' place only once
    /// it has found something or is done - never all gone between two
    /// keys.
    pub(crate) fn step_pillars(&mut self) {
        let now = self.time();
        if now - self.pillar_last < LOOK_GAP {
            return;
        }
        let want: Vec<(usize, NodeId)> = match self.search.as_ref() {
            None => Vec::new(),
            Some(s) if s.hits.is_empty() && !s.done => return,
            Some(s) => s.hits.iter().take(PILLARS).copied().collect(),
        };
        if want != self.pillar_hits {
            self.pillar_hits = want;
            self.pillar_last = now;
            self.world_version += 1;
        }
    }

    /// The pillars of light over the search hits (the first 400 drawn; a
    /// headset's as [`App::step_pillars`] keeps them).
    fn pillars(&self) -> Vec<Instance> {
        let hits: &[(usize, NodeId)] = if self.opts.headset {
            &self.pillar_hits
        } else {
            match self.search.as_ref() {
                Some(s) => &s.hits,
                None => return Vec::new(),
            }
        };
        let mut out = Vec::new();
        for &(i, n) in hits.iter().take(PILLARS) {
            let Some(b) = self.node_box(i, n) else {
                continue;
            };
            let c = b.center();
            // tinted by the type of what was found
            let color = self
                .islands
                .get(i)
                .and_then(|isl| isl.city.as_ref())
                .and_then(|c| match c.layout.placed.get(n as usize)? {
                    crate::layout::Placed::Building(k) => {
                        c.layout.buildings.get(*k as usize).map(|b| b.ftype)
                    }
                    crate::layout::Placed::District(k) => {
                        c.layout.districts.get(*k as usize).map(|d| d.ftype)
                    }
                    crate::layout::Placed::Nowhere => None,
                })
                .map_or(0, |t| city::pack_color(self.theme.type_color(t)));
            // (a beam: wider than the thing, never thinner than a few
            // pixels - the shader widens it from afar)
            let w = ((b.max.x - b.min.x).min(b.max.z - b.min.z) * 0.6).clamp(1.5, 14.0);
            out.push(Instance::new(
                city::Shape::Pillar,
                vec3(c.x - w * 0.5, b.max.y, c.z - w * 0.5),
                vec3(w, 160.0 + (b.max.y - b.min.y) * 2.0, w),
                color,
                1.0,
                0,
            ));
            // and a ring on the ground round it
            let r = ((b.max.x - b.min.x).max(b.max.z - b.min.z) * 1.6).clamp(6.0, 60.0);
            out.push(Instance::new(
                city::Shape::Ring,
                vec3(c.x - r * 0.5, b.min.y + 0.03, c.z - r * 0.5),
                vec3(r, 0.02, r),
                color,
                1.0,
                0,
            ));
        }
        out
    }

    /// Flights at the slower pace: reduced motion, and the demo's tour
    /// (the town shown to someone watching, not hurried: fine detail
    /// streams past at less than half the rate).
    fn slow_flights(&self) -> bool {
        self.settings.reduce_motion || self.tour.is_some()
    }

    /// The level of detail for this frame, when the camera or the world
    /// changed.
    fn update_frame_set(&mut self, aspect: f32) -> (Frustum, Globals) {
        let view = self.camera.view();
        let proj = self.camera.proj(aspect);
        let vp = proj.mul(&view);
        let frustum = Frustum::from_view_proj(&vp);
        let key = [
            self.camera.pos.x,
            self.camera.pos.y,
            self.camera.pos.z,
            self.camera.yaw,
            self.camera.pitch,
            aspect + self.camera.fov_y,
        ];
        self.choose_instances(&ViewOf {
            eye: self.camera.pos,
            frustum,
            key,
            raise: self.raise(),
            moving: self.view_moving(),
        });
        (frustum, self.scene_globals(&vp))
    }

    /// The city's boxes for a view (the window's camera, a headset's two
    /// eyes joined), chosen again when the view or the world changed: the
    /// level of detail within the frame's budget, unread folders near
    /// asked for, the beams and the search's pillars added.
    pub(crate) fn choose_instances(&mut self, v: &ViewOf) {
        let (eye, frustum, key, moving) = (v.eye, &v.frustum, v.key, v.moving);
        if self.seen != (self.world_version, key) || self.forming {
            if self.seen.0 != self.world_version {
                self.sel_box = self.selected.and_then(|(i, n)| self.node_box(i, n));
            }
            self.seen = (self.world_version, key);
            let lod = city::Lod {
                raise: v.raise,
                now: self.time(),
                morph: self.opts.lod_morph,
                ..self.lod
            };
            // (last frame's buffer, once the renderer let go of it: no new
            // allocation of megabytes each frame)
            if let Ok(v) = Arc::try_unwrap(std::mem::take(&mut self.instances)) {
                self.frame_set.opaque = v;
            }
            {
                let mut cities: Vec<&mut IslandCity> = self
                    .islands
                    .iter_mut()
                    .filter_map(|i| i.city.as_mut())
                    .collect();
                let budget = if self.opts.fixed_lod {
                    usize::MAX
                } else {
                    city::FRAME_BUDGET
                };
                // (within the budget: from the knob the last frame ended
                // with - eased back only while the view moves - so a view
                // near the budget is not chosen two ways in turn)
                let mut lod = lod;
                lod.collapse = lod.collapse.max(self.budget_collapse);
                let ended = city::select_within(
                    &mut cities,
                    eye,
                    frustum,
                    &lod,
                    budget,
                    &mut self.frame_set,
                );
                self.forming = self.frame_set.morphing;
                if let Some(screen) = self.viewer_screen() {
                    self.frame_set.opaque.push(screen);
                }
                if self.opts.debug_lod {
                    self.lod_debug.changes += self.frame_set.form_changes;
                    self.lod_debug.selects += 1;
                    self.lod_debug.knob = ended.collapse;
                }
                self.budget_collapse = if ended.collapse.is_finite() {
                    ended.collapse * if moving { 0.97 } else { 1.0 }
                } else {
                    self.budget_collapse
                };
            }
            // unread folders near: asked for
            let want = std::mem::take(&mut self.frame_set.want);
            for (k, node) in &want {
                if let Some(i) = self.island_of_city(*k) {
                    let isl = &mut self.islands[i];
                    if isl.can_ask()
                        && isl.requested.insert(*node)
                        && let Some(w) = isl.walker.as_ref()
                    {
                        w.list(*node);
                    }
                }
            }
            self.frame_set.want = want;
            let mut all = std::mem::take(&mut self.frame_set.opaque);
            let opaque = all.len() as u32;
            all.extend_from_slice(&self.beams);
            all.extend(self.pillars());
            self.opaque = opaque;
            self.last_frame_instances = all.len();
            self.instances = Arc::new(all);
            self.version += 1;
        }
    }

    /// The city's uniforms for the view `vp` from the window's camera: the
    /// design (mixed while it changes), the settings' rain, scanlines and
    /// bloom, the hover and the choice, the view's motion and flow.
    pub(crate) fn scene_globals(&self, vp: &crate::math::Mat4) -> Globals {
        let inv = invert(vp);
        let t = self.theme;
        // (a change of design under way: its colours mixed from the old)
        let (was, k) = (self.design_from, self.design_blend());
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
        let warp = self.camera.warp_amount();
        let bx = |b: Option<Aabb>| match b {
            Some(b) => (
                [b.min.x, b.min.y, b.min.z, 1.0],
                [b.max.x, b.max.y, b.max.z, 1.0],
            ),
            None => ([0.0; 4], [0.0; 4]),
        };
        let (hmin, hmax) = bx(self.hover.map(|h| h.aabb));
        let (smin, smax) = bx(self.sel_box);
        let s = &self.settings;
        let motion = if s.reduce_motion { 0.0 } else { 1.0 };
        Globals {
            view_proj: vp.to_cols(),
            inv_view_proj: inv,
            eye: [
                self.camera.pos.x,
                self.camera.pos.y,
                self.camera.pos.z,
                (self.opts.clock.unwrap_or(0.0) + self.time()) % 3600.0,
            ],
            // (the fog thins with the world's size: a city of millions is
            // seen whole from afar, never lost in it)
            fog: v4(mix3(was.fog, t.fog), self.fog_density()),
            sky_top: v4(
                mix3(was.sky_top, t.sky_top),
                if s.rain {
                    mix1(was.rain_amount, t.rain_amount)
                } else {
                    0.0
                },
            ),
            sky_horizon: v4(
                mix3(was.sky_horizon, t.sky_horizon),
                if s.scanlines {
                    mix1(was.scanlines, t.scanlines)
                } else {
                    0.0
                },
            ),
            rain: v4(
                mix3(was.rain, t.rain),
                if s.bloom {
                    mix1(was.bloom, t.bloom)
                } else {
                    0.0
                },
            ),
            edge: v4(mix3(was.edge, t.edge), 1.0),
            grid: v4(mix3(was.grid, t.grid), motion),
            highlight: v4(mix3(was.highlight, t.highlight), warp),
            hover_min: hmin,
            hover_max: hmax,
            sel_min: smin,
            sel_max: smax,
            viewport: [0.0; 4],
            params: [0.0, 1.35, 0.0, 0.0],
            debug: [
                self.test_signal,
                self.test_pattern[0],
                self.test_pattern[1],
                self.test_pattern[2],
            ],
            look: self.far_look(),
            // (z: how far the picture as shown is blended with its slow
            // average while the view moves fast - the large shapes of a
            // fast turn or flight sweep the picture less sharply; none at
            // rest or in a flight at the ordinary speed)
            lens: [
                2.0 * (self.camera.fov_y * 0.5).tan(),
                self.motion,
                if self.vivid() {
                    0.0
                } else {
                    motion_blend(self.blend_motion)
                },
                // (w: vivid motion - the shader's calming of fine detail off)
                if self.vivid() { 1.0 } else { 0.0 },
            ],
            flow: self.flow,
            overlay: [0.0; 4],
            frame: [0.0; 4],
            fade: [0.0; 4],
            design: [
                was.style as u32 as f32,
                t.style as u32 as f32,
                k,
                if s.low_detail { 1.0 } else { 0.0 },
            ],
        }
    }

    /// Whether the view moves now: a flight, a turn, a zoom - anything
    /// faster than a metre a second or a degree a second (as eased in
    /// [`view_flow`], so a stop counts as moving until it has settled).
    pub fn view_moving(&self) -> bool {
        let f = self.flow;
        self.camera.flying() || vec3(f[0], f[1], f[2]).length() > 1.0 || f[3] > 1f32.to_radians()
    }

    /// The camera's input from egui this frame.
    fn camera_input(&mut self, ui: &Ui, response: &egui::Response) -> Input {
        let mut input = Input::default();
        // (typing in a field: no flight; a button with the keyboard's
        // focus - Tab - takes nothing from it)
        // (the viewer open: the keys are its own - the mouse still flies)
        let typing = ui.ctx().text_edit_focused() || self.modal_open() || self.viewer.is_some();
        // (the arrow keys are the Teleport menu's while it is open)
        let arrows = !self.teleport_open;
        // (Ctrl held alone moves down - from a sixth of a second on, and
        // not once another key went with it while it was held: Ctrl+F,
        // Ctrl+1 are shortcuts and move nothing)
        let now = self.time();
        let (ctrl, others) = ui.input(|i| {
            (
                i.modifiers.ctrl && !i.modifiers.alt,
                !i.keys_down.is_empty(),
            )
        });
        if !ctrl {
            self.ctrl_since = None;
            self.ctrl_used = false;
        } else if others {
            self.ctrl_used = true;
        }
        let ctrl_alone = ctrl && !others && !self.ctrl_used && {
            let since = *self.ctrl_since.get_or_insert(now);
            now - since >= 1.0 / 6.0
        };
        let (held, mods, scroll, delta, motion) = ui.input(|i| {
            let shortcut = (i.modifiers.ctrl || i.modifiers.command) && !i.keys_down.is_empty();
            (
                (!shortcut).then(|| crate::keys::held(|k| i.key_down(k), ctrl_alone, arrows)),
                i.modifiers,
                i.smooth_scroll_delta.y,
                i.pointer.delta(),
                i.pointer.motion(),
            )
        });
        if !typing && let Some(held) = held {
            (input.move_dir, input.turn) = crate::keys::axes(held);
            input.boost = mods.shift;
        }
        if response.hovered() || self.captured {
            input.scroll = scroll / 50.0;
        }
        let look = motion.unwrap_or(delta);
        match self.camera.mode {
            Mode::Fly => {
                if self.captured || response.dragged_by(egui::PointerButton::Secondary) {
                    input.look = [look.x, look.y];
                }
            }
            Mode::Orbit => {
                let turn = (response.dragged_by(egui::PointerButton::Primary) && !mods.shift)
                    || response.dragged_by(egui::PointerButton::Secondary);
                if turn {
                    input.orbit = [delta.x, delta.y];
                }
                if response.dragged_by(egui::PointerButton::Middle)
                    || (response.dragged_by(egui::PointerButton::Primary) && mods.shift)
                {
                    input.pan = [delta.x, delta.y];
                }
            }
        }
        input
    }

    /// A dialog that takes the keys is open.
    fn modal_open(&self) -> bool {
        self.open_ask.is_some() || self.ask_mode_open || self.vivid_ask || self.quit_ask
    }

    /// Quit (the bar's button, the narrow window's Menu, Ctrl+Q / ⌘Q):
    /// the window closes as by its close button - the walk caches and the
    /// settings written in `on_exit`. While an update is written or its
    /// start watched, the question comes first.
    pub fn request_quit(&mut self, ctx: &egui::Context) {
        if self.updater.quit_cuts_off().is_some() && !self.allow_quit {
            self.ask_quit(ctx);
        } else {
            ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Close);
        }
    }

    /// The question before quitting (the window brought up: it may be
    /// minimised).
    fn ask_quit(&mut self, ctx: &egui::Context) {
        self.quit_ask = true;
        ctx.send_viewport_cmd_to(
            egui::ViewportId::ROOT,
            egui::ViewportCommand::Minimized(false),
        );
        ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Focus);
        ctx.request_repaint();
    }

    /// The window's close (its button, the desktop) while an update is
    /// written or its start watched: asked first - a SIGTERM's never (a
    /// logout is not held up by a question).
    pub(crate) fn hold_close(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested())
            && self.updater.quit_cuts_off().is_some()
            && !self.allow_quit
            && !window::ended_by_signal()
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.ask_quit(ctx);
        }
    }

    /// A download asked for in the Updates window under way (tests).
    #[doc(hidden)]
    pub fn pretend_update_download(&mut self) {
        self.updater.pretend_downloading();
    }

    /// The new version's start watched after *Restart now* (tests).
    #[doc(hidden)]
    pub fn pretend_restart_watch(&mut self) {
        self.updater.pretend_restarting();
    }

    /// The update's work over (done, failed): nothing left to cut off
    /// (tests).
    #[doc(hidden)]
    pub fn pretend_update_over(&mut self) {
        self.updater.pretend_idle();
    }

    /// Whether the question before quitting is shown (tests).
    #[doc(hidden)]
    pub fn quit_asked(&self) -> bool {
        self.quit_ask
    }

    /// "Quit now?" while an update is written: Keep waiting (the focus on
    /// it: Enter or Escape keep the window), or Quit now.
    fn quit_dialog(&mut self, ctx: &egui::Context) {
        if !self.quit_ask {
            return;
        }
        // (the update over meanwhile - done or failed - while the question
        // stood: nothing is cut off any more, and the quit asked for goes
        // on - never dropped: review of quit-menu, L2)
        let Some(what) = self.updater.quit_cuts_off() else {
            self.quit_ask = false;
            ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Close);
            return;
        };
        let t = self.theme;
        let mut answer = None;
        egui::Modal::new(egui::Id::unique("afm-quit-ask")).show(ctx, |ui| {
            ui.set_max_width(420.0);
            ui.label(RichText::new(t!("quit.title")).strong().color(t.warn));
            ui.add_space(6.0);
            ui.label(what);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let keep = ui.button(t!("quit.keep"));
                if ui.memory(|m| m.focused().is_none()) {
                    keep.request_focus();
                }
                if keep.clicked() {
                    answer = Some(false);
                }
                if ui.button(t!("quit.now")).clicked() {
                    answer = Some(true);
                }
            });
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                answer = Some(false);
            }
        });
        match answer {
            Some(true) => {
                self.quit_ask = false;
                self.allow_quit = true;
                ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Close);
            }
            Some(false) => self.quit_ask = false,
            None => {}
        }
    }

    /// May it ask GitHub? "Immer" (saved), "Ja" (this time), "Nein".
    fn update_question(&mut self, ui: &mut Ui) {
        let mut answer = None;
        ui.horizontal_wrapped(|ui| {
            ui.label(t!("update.question"));
            for (a, words) in [
                (Answer::Always, t!("update.question.always")),
                (Answer::Once, t!("update.question.once")),
                (Answer::No, t!("update.question.no")),
            ] {
                if ui.button(words).clicked() {
                    answer = Some(a);
                }
            }
        });
        if let Some(a) = answer {
            if a == Answer::Always {
                self.settings.update_consent = consent_key(true).into();
                let _ = self.save_settings();
            }
            self.updater.answer(ui.ctx(), a);
        }
    }

    /// Vivid motion in effect: the setting on, and Reduce motion off (it
    /// wins).
    pub fn vivid(&self) -> bool {
        self.settings.vivid_motion && !self.settings.reduce_motion
    }

    /// Vivid motion asked for: on only after its warning is confirmed
    /// ([`App::answer_vivid`]); off at once.
    pub fn ask_vivid(&mut self, on: bool) {
        if on {
            if !self.settings.vivid_motion {
                self.vivid_ask = true;
            }
        } else {
            self.vivid_ask = false;
            self.settings.vivid_motion = false;
            let _ = self.save_settings();
        }
    }

    /// The warning's answer: yes turns Vivid motion on (and keeps it).
    pub fn answer_vivid(&mut self, yes: bool) {
        if !self.vivid_ask {
            return;
        }
        self.vivid_ask = false;
        if yes {
            self.settings.vivid_motion = true;
            let _ = self.save_settings();
            self.toast(t!("toast.vivid_on"));
        }
    }

    /// Vivid motion's warning, while it waits for an answer.
    fn vivid_dialog(&mut self, ctx: &egui::Context) {
        if !self.vivid_ask {
            return;
        }
        let t = self.theme;
        let mut answer = None;
        egui::Modal::new(egui::Id::unique("afm-vivid")).show(ctx, |ui| {
            ui.set_max_width(460.0);
            ui.label(RichText::new(t!("vivid.title")).strong().color(t.warn));
            ui.add_space(6.0);
            ui.label(t!("vivid.body"));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(t!("vivid.calm")).clicked() {
                    answer = Some(false);
                }
                if ui.button(t!("vivid.understand")).clicked() {
                    answer = Some(true);
                }
            });
        });
        if let Some(a) = answer {
            self.answer_vivid(a);
        }
    }

    fn keys(&mut self, ctx: &egui::Context) {
        // Ctrl+Q (⌘Q on macOS): Quit, also from the search box or a dialog
        // (no field takes Ctrl+Q; Q alone is typed there, and turns the
        // camera everywhere else - with Ctrl held it turns nothing: see
        // camera_input)
        if ctx.input_mut(crate::keys::take_quit) {
            self.request_quit(ctx);
            return;
        }
        // F9 (anonymous mode) works wherever the keyboard is - in a dialog,
        // typing in the search box: a screen about to be shared is hidden
        // at once
        let f9 = ctx.input(|i| i.key_pressed(Key::F9));
        if f9 && (self.modal_open() || ctx.text_edit_focused()) {
            let on = !crate::anon::on();
            self.set_anonymous(on);
            return;
        }
        if self.modal_open() {
            return;
        }
        if ctx.text_edit_focused() {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                ctx.memory_mut(|m| m.surrender_focus(m.focused().unwrap_or(egui::Id::NULL)));
            }
            return;
        }
        // Space moves the camera up: it never also presses a button that
        // has the keyboard's focus (taken from the frame's events before
        // any button sees them; held, it still moves - see camera_input)
        ctx.input_mut(|i| {
            i.events.retain(|e| {
                !matches!(
                    e,
                    egui::Event::Key {
                        key: Key::Space,
                        ..
                    }
                )
            })
        });
        // a button or another widget with the keyboard's focus (Tab): the
        // shortcuts still work; Enter is its own, Esc lets go
        let widget_focus = ctx.memory(|m| m.focused());
        if let Some(id) = widget_focus
            && ctx.input(|i| i.key_pressed(Key::Escape))
        {
            ctx.memory_mut(|m| m.surrender_focus(id));
            return;
        }
        self.viewer_keys(ctx);
        let (pressed, mods) = ctx.input(|i| {
            let keys = [
                Key::F,
                Key::T,
                Key::Home,
                Key::Z,
                Key::H,
                Key::F1,
                Key::F9,
                Key::Slash,
                Key::N,
                Key::O,
                Key::Escape,
                Key::M,
                Key::L,
                Key::B,
                Key::P,
                Key::V,
                Key::Enter,
                Key::Num1,
                Key::Num2,
                Key::Num3,
                Key::Num4,
                Key::Num5,
                Key::Num6,
                Key::Num7,
                Key::Num8,
                Key::Num9,
            ];
            // (a key held repeats: only N and Enter - the next search hit
            // - go on with it; every other key is one press, whatever its
            // repeat - a held H is no window opened and closed twenty
            // times a second)
            let p: Vec<Key> = keys
                .into_iter()
                .filter(|k| {
                    if matches!(k, Key::N | Key::Enter) {
                        i.key_pressed(*k)
                    } else {
                        i.events.iter().any(|e| {
                            matches!(e, egui::Event::Key { key, pressed: true, repeat: false, .. } if key == k)
                        })
                    }
                })
                .collect();
            (p, i.modifiers)
        });
        // (a window opened or closed by a key: on the window's one clock -
        // half a second after the last change of the window as a whole,
        // keys pressed as fast as fingers go included; see ask_window)
        for k in pressed {
            match k {
                Key::F if mods.command => self.focus_search = true,
                Key::F => {
                    let m = if self.camera.mode == Mode::Fly {
                        Mode::Orbit
                    } else {
                        Mode::Fly
                    };
                    self.camera.set_mode(m);
                }
                Key::Slash => self.focus_search = true,
                Key::T => self.toggle_window(overlay::Win::Teleport),
                Key::Home => self.home(),
                Key::Z => {
                    // the chosen thing's island (or the one under the pointer)
                    if let Some(i) = self.selected.map(|s| s.0).or(self.hover.map(|h| h.island)) {
                        self.frame_island(i);
                    } else {
                        self.home();
                    }
                }
                Key::H | Key::F1 => self.toggle_window(overlay::Win::Help),
                Key::F9 => {
                    let on = !crate::anon::on();
                    self.set_anonymous(on);
                }
                Key::Enter if widget_focus.is_some() => {}
                Key::N | Key::Enter => self.next_hit(mods.shift),
                Key::L => self.toggle_window(overlay::Win::Legend),
                Key::V => self.toggle_window(overlay::Win::Viewer),
                Key::B if mods.shift => {
                    let on = !self.settings.size_per_island;
                    self.set_size_per_island(on);
                }
                Key::B => {
                    let m = self.size_mode().next();
                    self.set_size_mode(m);
                }
                Key::P => {
                    let m = match self.color_mode() {
                        city::ColorMode::Type => city::ColorMode::Access,
                        city::ColorMode::Access => city::ColorMode::Type,
                    };
                    self.set_color_mode(m);
                }
                Key::O => self.open_selected(if mods.shift {
                    OpenHow::DefaultProgram
                } else {
                    OpenHow::Axross
                }),
                Key::M => self.set_capture(ctx, !self.captured),
                Key::Escape => {
                    use overlay::Win;
                    // (a window asked open but not open yet: Esc takes it
                    // back first - it never opens after Esc)
                    let opening = self.windows_waiting.iter().any(|(_, open)| *open);
                    // (the windows as they are to be: one asked closed is
                    // closed for Esc - the next Esc closes the next)
                    let open = |w| self.win_wanted(w);
                    if self.captured {
                        self.set_capture(ctx, false);
                    } else if opening {
                        self.windows_waiting.retain(|(_, open)| !*open);
                    } else if open(Win::Viewer) {
                        // (the viewer closes first)
                        self.ask_window(Win::Viewer, false);
                    } else if open(Win::Teleport) {
                        // (the menu closes first)
                        self.ask_window(Win::Teleport, false);
                    } else if let Some(w) = [Win::Help, Win::Settings, Win::Sources]
                        .into_iter()
                        .find(|w| open(*w))
                    {
                        // (then the other windows, one each time)
                        self.ask_window(w, false);
                    } else if let Some(f) = self.pending_fly.take() {
                        // (the flight that waits - and only the connect it
                        // waits for - given up)
                        let name = self.live.iter().find_map(|(n, l)| {
                            (l.island == Some(f.island) && l.state == SysState::Connecting)
                                .then(|| n.clone())
                        });
                        if let Some(n) = name {
                            self.cancel_system(&n);
                        }
                        self.toast(t!(
                            "toast.cancelled",
                            what = shown_text(&f.what, "place", 80)
                        ));
                    } else {
                        self.selected = None;
                        self.sel_box = None;
                        self.preview = None;
                    }
                }
                k => {
                    let n = match k {
                        Key::Num1 => 1,
                        Key::Num2 => 2,
                        Key::Num3 => 3,
                        Key::Num4 => 4,
                        Key::Num5 => 5,
                        Key::Num6 => 6,
                        Key::Num7 => 7,
                        Key::Num8 => 8,
                        Key::Num9 => 9,
                        _ => continue,
                    };
                    if mods.command || mods.ctrl {
                        self.save_spot(n);
                    } else {
                        self.jump_spot(n);
                    }
                }
            }
        }
    }

    /// The mouse is captured (looking around).
    pub fn captured(&self) -> bool {
        self.captured
    }

    fn set_capture(&mut self, ctx: &egui::Context, on: bool) {
        self.captured = on;
        if on {
            self.camera.set_mode(Mode::Fly);
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::CursorGrab(if on {
            egui::CursorGrab::Locked
        } else {
            egui::CursorGrab::None
        }));
        ctx.send_viewport_cmd(egui::ViewportCommand::CursorVisible(!on));
    }

    pub fn save_spot(&mut self, n: usize) {
        let label = match self.selected {
            Some((i, node)) => self
                .islands
                .get(i)
                .and_then(|isl| isl.tree.get(node))
                .map(|x| node_name(x, 60))
                .unwrap_or_default(),
            None => format!("spot {n}"),
        };
        // (chosen inside a system of axross's: the spot is that system and
        // the path there - jumping to it opens the system again if needed)
        let (system, path_b64, label) = match self.selected.and_then(|(i, node)| {
            let isl = self.islands.get(i)?;
            match &isl.source {
                IslandSource::Mcp { backend, root, .. } => {
                    let name = backend.profile.clone()?;
                    let rel = isl
                        .tree
                        .chain(node)
                        .iter()
                        .skip(1)
                        .map(|c| crate::tree::os_to_bytes(c))
                        .collect::<Vec<_>>()
                        .join(&b'/');
                    let _ = root;
                    Some((name, rel))
                }
                _ => None,
            }
        }) {
            Some((name, rel)) => {
                let shown = format!("{name}: /{}", shown_path(&crate::tree::os_from_bytes(&rel)));
                (Some(name), Some(mcp::b64_encode(&rel)), shown)
            }
            None => (None, None, label),
        };
        if let Some(slot) = self.settings.bookmarks.get_mut(n - 1) {
            *slot = Some(Spot {
                pos: self.camera.pos.to_array(),
                yaw: self.camera.yaw,
                pitch: self.camera.pitch,
                label: label.clone(),
                system,
                path_b64,
            });
        }
        let _ = self.save_settings();
        self.toast(t!(
            "toast.spot_saved",
            n = n,
            label = shown_text(&label, "spot", 80)
        ));
    }

    pub fn jump_spot(&mut self, n: usize) {
        self.moves_asked += 1;
        let Some(Some(s)) = self.settings.bookmarks.get(n - 1).cloned() else {
            self.toast(t!("toast.no_spot", n = n));
            return;
        };
        if let Some(system) = &s.system {
            // inside a system: opened again if needed, then there once its
            // district has been read
            let rel = s
                .path_b64
                .as_deref()
                .and_then(mcp::b64_decode)
                .unwrap_or_default();
            let path: Vec<Vec<u8>> = rel
                .split(|&b| b == b'/')
                .filter(|c| !c.is_empty())
                .map(|c| c.to_vec())
                .collect();
            self.teleport_system(system, path);
            return;
        }
        self.teleport(vec3(s.pos[0], s.pos[1], s.pos[2]), s.yaw, s.pitch);
    }

    /// Looks for axross and asks it (once per program file, remembered in
    /// the settings) whether it opens paths - on a thread of its own.
    fn probe_axross(&mut self) {
        self.note_asked(Asked::AxrossProbe);
        self.axross = Axross::Looking;
        let given = self.opts.axross.clone();
        let known = self.settings.axross_probe.clone();
        let tx = self.bg_tx.clone();
        let wake = self.wake.clone();
        let _ = std::thread::Builder::new()
            .name("afm-axross-probe".into())
            .spawn(move || {
                let (state, probe) = probe_axross(given, known);
                let _ = tx.send(Bg::Axross(state, probe));
                wake();
            });
    }

    /// Whether the chosen thing can be opened at all (and how): None for
    /// the machine's and the made-up islands.
    pub fn can_open(&self, how: OpenHow) -> bool {
        // (anonymous: off - a program opened shows the real name and path)
        if crate::anon::on() {
            return false;
        }
        let Some((i, _)) = self.selected else {
            return false;
        };
        match self.islands.get(i).map(|isl| &isl.source) {
            Some(IslandSource::Local { .. }) => true,
            Some(IslandSource::Mcp { .. }) => how == OpenHow::Axross,
            _ => false,
        }
    }

    /// What may happen when the default program opens a file on this
    /// island's medium (None: a local disk).
    fn untrusted_medium(&self, i: usize) -> Option<String> {
        match &self.islands.get(i)?.source {
            IslandSource::Local { mount: Some(m), .. } => match m.kind {
                MountKind::Network => Some(t!("open.place.network")),
                MountKind::Removable => Some(t!("open.place.removable")),
                _ => None,
            },
            _ => None,
        }
    }

    /// Opens the chosen thing: in axross (when it can open paths - said
    /// plainly when it cannot), with the default program (a question
    /// first for anything that may run), or in the file manager.
    pub fn open_selected(&mut self, how: OpenHow) {
        if self
            .selected
            .and_then(|(i, _)| self.islands.get(i))
            .is_some_and(|isl| matches!(isl.source, IslandSource::Demo { .. }) || self.opts.demo)
        {
            self.toast(t!("toast.demo_file"));
            return;
        }
        if crate::anon::on() {
            self.toast(t!("toast.open_anonymous"));
            return;
        }
        let Some((i, node)) = self.selected else {
            return;
        };
        let Some(isl) = self.islands.get(i) else {
            return;
        };
        let local = match &isl.source {
            IslandSource::Local { root, .. } => Some(isl.tree.local_path(root, node)),
            _ => None,
        };
        // (the system's trees - and /dev, /proc, /sys given as folders -
        // are never opened: a device opened can act)
        if let Some(why) = system_path(isl, node)
            .or_else(|| local.clone())
            .as_deref()
            .and_then(crate::systree::open_refused)
        {
            self.toast(t!("toast.not_opened", why = why));
            return;
        }
        if !self.can_open(how) {
            self.toast(t!("toast.not_a_file"));
            return;
        }
        match how {
            OpenHow::Axross => {
                let ax = match &self.axross {
                    Axross::Ready(p) => p.clone(),
                    other => {
                        let why = match other {
                            Axross::Looking => t!("open.axross_looking"),
                            Axross::Missing => t!("open.axross_missing"),
                            Axross::TooOld(p) => {
                                t!("open.axross_old", path = shown_path(p.as_os_str()))
                            }
                            Axross::Ready(_) => unreachable!(),
                        };
                        self.open_ask = Some(OpenAsk::NoAxross { why, path: local });
                        return;
                    }
                };
                let launch = match &isl.source {
                    IslandSource::Local { .. } => match &local {
                        Some(p) => Ok(open::axross_local(&ax, p)),
                        None => return,
                    },
                    IslandSource::Mcp { backend, root, .. } => match &backend.profile {
                        Some(profile) => open::axross_remote(
                            &ax,
                            profile,
                            &isl.tree.remote_path_bytes(root, node),
                        ),
                        None => Err(t!("open.no_profile", title = shown_title(isl))),
                    },
                    _ => return,
                };
                match launch {
                    Ok(l) => self.launch(l),
                    Err(e) => self.toast(e),
                }
            }
            OpenHow::FileManager => match local
                .as_deref()
                .and_then(|p| open::file_manager_via(self.opts.opener.as_deref(), p))
            {
                Some(l) => self.launch(l),
                None => self.toast(t!("toast.no_manager")),
            },
            OpenHow::DefaultProgram => {
                let Some(path) = local else { return };
                // (the file's mode is read on a thread: never on the window's)
                let untrusted = self.untrusted_medium(i);
                let trusted = self.settings.open_types.clone();
                let tx = self.bg_tx.clone();
                let wake = self.wake.clone();
                let delay = self.opts.open_check_delay;
                let gen_ = self.open_gen;
                let _ = std::thread::Builder::new()
                    .name("afm-open-check".into())
                    .spawn(move || {
                        if let Some(d) = delay {
                            // (the tests' stand-in for a disk that does not answer)
                            std::thread::sleep(d);
                        }
                        let id = open::identity(&path);
                        let risk = open::risk_of(&path, untrusted.as_deref(), &trusted);
                        let _ = tx.send(Bg::OpenChecked(
                            gen_,
                            Box::new(OpenCheck { path, risk, id }),
                        ));
                        wake();
                    });
                self.open_waiting = Some((Instant::now(), false));
            }
        }
    }

    /// The default program's check came back: opened, or asked first.
    fn open_checked(&mut self, check: OpenCheck) {
        self.open_waiting = None;
        match check.risk {
            None => self.open_default(&check.path, check.id),
            Some(risk) => {
                self.open_ask = Some(OpenAsk::Risky {
                    path: check.path,
                    why: risk.why,
                    unknown: risk.unknown,
                    id: check.id,
                })
            }
        }
    }

    /// Opens with the default program - once the file is looked at again
    /// (on a thread) and is still what was checked: the same file, not a
    /// link put in its place since.
    fn open_default(&mut self, path: &std::path::Path, id: Option<open::Identity>) {
        // (the hard guard, whatever asked)
        if let Some(why) = crate::systree::open_refused(path) {
            self.toast(t!("toast.not_opened", why = why));
            return;
        }
        let path = path.to_path_buf();
        let tx = self.bg_tx.clone();
        let wake = self.wake.clone();
        let gen_ = self.open_gen;
        let _ = std::thread::Builder::new()
            .name("afm-open-recheck".into())
            .spawn(move || {
                let same = id.is_some() && open::identity(&path) == id;
                let _ = tx.send(Bg::OpenRechecked(gen_, path, same));
                wake();
            });
    }

    fn open_rechecked(&mut self, path: PathBuf, same: bool) {
        if !same {
            self.toast(t!("open.changed", path = shown_path(path.as_os_str())));
            return;
        }
        match open::system_via(self.opts.opener.as_deref(), &path) {
            Some(l) => self.launch(l),
            None => self.toast(t!("toast.no_program")),
        }
    }

    /// Starts a program (the tests: writes it down instead) - never while
    /// anonymous (a program opened shows the real name and path).
    fn launch(&mut self, l: Launch) {
        if crate::anon::on() {
            self.toast(t!("toast.not_opened_anonymous"));
            return;
        }
        self.note_asked(Asked::Launch(l.program.clone()));
        if let Some(log) = &self.opts.launch_log {
            if let Ok(mut v) = log.lock() {
                v.push(l.clone());
            }
            self.toast(t!("toast.opened_with", how = l.label.clone()));
            return;
        }
        let tx = self.bg_tx.clone();
        let wake = self.wake.clone();
        let how = l.label.clone();
        open::spawn(&l, move |r| {
            let _ = tx.send(Bg::Opened(r.map(|()| how)));
            wake();
        });
    }

    /// The question before opening, as a dialog.
    fn open_ask_window(&mut self, ctx: &egui::Context) {
        let Some(ask) = self.open_ask.clone() else {
            self.open_ask_since = None;
            return;
        };
        // (a headset: no press counts for half a second after the question
        // came - a trigger pulled again, or one that jitters, never lands on
        // an answer it did not see; review 12, M-2)
        let now = self.time();
        let since = *self.open_ask_since.get_or_insert(now);
        let settling = self.opts.headset && now - since < 0.5;
        let t = self.theme;
        let mut answer: Option<Option<OpenHow>> = None;
        let mut risky_path: Option<(PathBuf, Option<open::Identity>)> = None;
        let mut trust: Option<String> = None;
        let mut unlock: Option<(String, bool)> = None;
        let mut swap: Option<(String, String)> = None;
        let manager = match &self.axross {
            Axross::Ready(p) if self.axross_manager => Some(p.clone()),
            _ => None,
        };
        let modal = egui::Modal::new(egui::Id::unique("afm-open-ask")).show(ctx, |ui| {
            ui.set_max_width(460.0);
            match &ask {
                OpenAsk::Risky {
                    path,
                    why,
                    unknown,
                    id,
                } => {
                    ui.label(RichText::new(t!("ask.risky.title")).strong().size(16.0));
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(shown_path(path.as_os_str()))
                            .monospace()
                            .color(t.strong),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(t!("ask.risky.careful", why = why.clone())).color(t.warn),
                    );
                    ui.label(RichText::new(t!("ask.risky.manager_safe")).color(t.muted));
                    if let Some(ext) = unknown {
                        // (only for a type nobody listed - never for one that runs;
                        // in a headset's settling time it takes no press either -
                        // review 12 confirmation, I-6)
                        let mut ticked = self.trust_type;
                        if ui
                            .checkbox(&mut ticked, t!("ask.risky.trust", ext = ext.clone()))
                            .changed()
                            && !settling
                        {
                            self.trust_type = ticked;
                        }
                    }
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        let safe = ui.button(RichText::new(t!("ask.show_manager")).strong());
                        if ui.memory(|m| m.focused().is_none()) {
                            safe.request_focus();
                        }
                        if safe.clicked() {
                            answer = Some(Some(OpenHow::FileManager));
                        }
                        if self.opts.headset {
                            // (set apart from the safe button in a headset)
                            ui.add_space(48.0);
                        }
                        if ui.button(t!("ask.risky.anyway")).clicked() {
                            answer = Some(Some(OpenHow::DefaultProgram));
                            risky_path = Some((path.clone(), *id));
                            if self.trust_type
                                && let Some(ext) = unknown
                            {
                                trust = Some(ext.clone());
                            }
                        }
                        if ui.button(t!("ask.cancel")).clicked() {
                            answer = Some(None);
                        }
                    });
                    // (what the keys do, said: Enter is the safe button's)
                    ui.label(
                        RichText::new(t!("ask.risky.keys"))
                            .size(12.0)
                            .color(t.muted),
                    );
                }
                OpenAsk::Unlock { name } => {
                    ui.label(
                        RichText::new(t!(
                            "ask.unlock.title",
                            name = shown_text(name, "system", 80)
                        ))
                        .strong()
                        .size(16.0),
                    );
                    ui.add_space(4.0);
                    ui.label(t!("ask.unlock.body"));
                    if manager.is_none() {
                        ui.label(RichText::new(t!("ask.unlock.no_manager")).color(t.muted));
                    }
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .add_enabled(
                                manager.is_some(),
                                egui::Button::new(t!("ask.unlock.manager")),
                            )
                            .clicked()
                        {
                            unlock = Some((name.clone(), true));
                        }
                        if ui.button(t!("ask.try_again")).clicked() {
                            unlock = Some((name.clone(), false));
                        }
                        if ui.button(t!("ask.cancel")).clicked() {
                            answer = Some(None);
                        }
                    });
                }
                OpenAsk::TooMany { name, open } => {
                    let shown = shown_text(name, "system", 80);
                    let shown_open: Vec<String> =
                        open.iter().map(|n| shown_text(n, "system", 80)).collect();
                    ui.label(
                        RichText::new(t!("ask.many.title", name = shown.clone()))
                            .strong()
                            .size(16.0),
                    );
                    ui.add_space(4.0);
                    ui.label(t!(
                        "ask.many.body",
                        max = open.len().max(1) as u64,
                        open = if open.is_empty() {
                            "-".to_string()
                        } else {
                            shown_open.join(", ")
                        }
                    ));
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if let Some(oldest) = open.first()
                            && ui
                                .button(t!(
                                    "ask.many.swap",
                                    oldest = shown_text(oldest, "system", 80),
                                    name = shown.clone()
                                ))
                                .clicked()
                        {
                            swap = Some((oldest.clone(), name.clone()));
                        }
                        if ui.button(t!("ask.cancel")).clicked() {
                            answer = Some(None);
                        }
                    });
                }
                OpenAsk::NoAxross { why, path } => {
                    ui.label(RichText::new(t!("ask.noaxross.title")).strong().size(16.0));
                    ui.add_space(4.0);
                    ui.label(RichText::new(format!("{why}.")).color(t.warn));
                    if path.is_some() {
                        ui.label(RichText::new(t!("ask.noaxross.instead")).color(t.muted));
                    }
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if path.is_some() {
                            if ui.button(t!("ask.show_manager")).clicked() {
                                answer = Some(Some(OpenHow::FileManager));
                            }
                            if ui.button(t!("ask.open_default")).clicked() {
                                answer = Some(Some(OpenHow::DefaultProgram));
                            }
                        }
                        if ui.button(t!("ask.cancel")).clicked() {
                            answer = Some(None);
                        }
                    });
                }
            }
        });
        if settling {
            // (presses in the settling time: none taken)
            answer = None;
            risky_path = None;
            trust = None;
            unlock = None;
            swap = None;
        }
        if let Some((old, new)) = swap {
            self.open_ask = None;
            self.close_system(&old);
            if let Some(l) = self.live.get_mut(&new) {
                l.state = SysState::NotOpen;
            }
            self.teleport_system(&new, Vec::new());
            return;
        }
        if let Some((name, manager_wanted)) = unlock {
            self.open_ask = None;
            if manager_wanted {
                if let Some(ax) = manager.filter(|_| open::valid_profile(&name)) {
                    let mut arg = std::ffi::OsString::from("--connection-manager=");
                    arg.push(&name);
                    self.launch(Launch {
                        program: ax,
                        args: vec![arg],
                        label: t!("open.connection_manager"),
                    });
                }
            } else {
                // (listed again: a secret stored meanwhile counts)
                self.retry_after_refresh = Some(name);
                self.refresh_systems();
            }
            return;
        }
        // (Esc closes it; a click beside it does not - the click that
        // opened it must not close it again)
        let _ = modal;
        if answer.is_none() && ctx.input(|i| i.key_pressed(Key::Escape)) {
            answer = Some(None);
        }
        let Some(answer) = answer else { return };
        self.open_ask = None;
        self.trust_type = false;
        if let Some(ext) = trust
            && !self.settings.open_types.contains(&ext)
        {
            self.settings.open_types.push(ext);
            self.settings = std::mem::take(&mut self.settings).sanitized();
            let _ = self.save_settings();
        }
        match (answer, risky_path) {
            // (asked and answered: no second question)
            (Some(OpenHow::DefaultProgram), Some((p, id))) => self.open_default(&p, id),
            (Some(how), _) => self.open_selected(how),
            (None, _) => {}
        }
    }

    // ------------------------------------------------------------------
    // drawing
    // ------------------------------------------------------------------

    fn view(&mut self, ui: &mut Ui) {
        let rect = ui.available_rect_before_wrap();
        self.view_rect = rect;
        let response = ui.allocate_rect(rect, Sense::click_and_drag());
        let dt = self
            .opts
            .step
            .unwrap_or_else(|| self.last_frame.elapsed().as_secs_f32());
        self.last_frame = Instant::now();
        self.ppp = ui.ctx().pixels_per_point();
        self.frames += 1;
        let input = self.camera_input(ui, &response);
        if input.move_dir != [0.0; 3]
            || input.turn != 0.0
            || input.look != [0.0; 2]
            || input.orbit != [0.0; 2]
            || input.pan != [0.0; 2]
            || input.scroll != 0.0
        {
            // (moved by hand: the first view is left alone from now on)
            self.auto_frame = false;
        }
        // (the demo's tour: any key, click or drag takes the camera back)
        let touched = input.move_dir != [0.0; 3]
            || input.turn != 0.0
            || input.look != [0.0; 2]
            || input.orbit != [0.0; 2]
            || input.pan != [0.0; 2]
            || input.scroll != 0.0
            || response.clicked()
            || ui.input(|i| {
                i.events
                    .iter()
                    .any(|e| matches!(e, egui::Event::Key { pressed: true, .. }))
            });
        if touched && self.tour.is_some() {
            self.tour = None;
        }
        self.tour_step();
        self.demo_life();
        {
            let cities = self.cities();
            let solid = |p: Vec3| city::solid(&cities, p);
            let mut cam = self.camera.clone();
            cam.vivid = self.vivid();
            cam.style = self.flight_style();
            let before = cam.pos;
            cam.update(dt, &input, &solid);
            // (the keys always do something - or say why not)
            let pressed = input.move_dir != [0.0; 3] && cam.mode == Mode::Fly && !cam.flying();
            if pressed && (cam.pos - before).length() < 1e-4 {
                self.stuck_for += dt;
                if self.stuck_for > 0.4 && !self.stuck_said {
                    self.stuck_said = true;
                    self.toast(t!("toast.stuck"));
                }
            } else {
                self.stuck_for = 0.0;
                if !pressed {
                    self.stuck_said = false;
                }
            }
            self.camera = cam;
        }
        let clearance = {
            // (how near the nearest roofs and walls are: a flight along a
            // wall sweeps the picture as fast as one low over the ground)
            // (a wall beside the eye: how far it is, 5, 10 or 15 m; else
            // the height over the roofs around)
            let cities = self.cities();
            let p = self.camera.pos;
            let mut roof = 0f32;
            let mut wall = f32::INFINITY;
            for d in [
                vec3(1.0, 0.0, 0.0),
                vec3(-1.0, 0.0, 0.0),
                vec3(0.0, 0.0, 1.0),
                vec3(0.0, 0.0, -1.0),
            ] {
                let top = city::ceiling(&cities, p, p + d * 15.0);
                roof = roof.max(top);
                if top >= p.y {
                    let near = [5.0, 10.0]
                        .into_iter()
                        .find(|&r| city::ceiling(&cities, p, p + d * r) >= p.y)
                        .unwrap_or(15.0);
                    wall = wall.min(near);
                }
            }
            if wall.is_finite() {
                wall
            } else {
                (p.y - roof).max(3.0)
            }
        };
        self.motion = view_motion(
            self.motion,
            self.last_cam,
            &self.camera,
            clearance,
            dt,
            self.cut,
        );
        // (the blend: a turn followed within a few frames as it starts - its
        // first frames swept the picture unblended - travel as the view's
        // motion eases in (a zoom or a flight that sets off quickly would
        // pump the picture between sharp and blended); held half a second
        // before it lets go, so a pause or a turn back does not pump it)
        let turning = self.last_cam.map_or(0.0, |(_, yaw, pitch)| {
            if dt > 0.0 && !self.cut {
                let turn = crate::camera::wrap_angle(self.camera.yaw - yaw).abs()
                    + (self.camera.pitch - pitch).abs()
                    + self.camera.roll_turn;
                // (more than a third of a radian in a frame - ten a second
                // at 30 frames: a jump - a teleport, the view set - not a
                // turn)
                if turn > 0.35 {
                    0.0
                } else {
                    crate::math::smoothstep((turn / dt - 0.25) / 1.25)
                }
            } else {
                0.0
            }
        });
        let blend = self.motion.max(turning);
        let now = self.time();
        if blend >= self.blend_motion {
            self.blend_motion = blend;
            self.blend_held = now + 0.5;
        } else if now > self.blend_held {
            self.blend_motion += (blend - self.blend_motion) * (1.0 - (-dt / 0.5).exp());
        }
        self.flow = view_flow(self.flow, self.last_cam, &self.camera, dt, self.cut);
        if self.test_still {
            self.flow = [0.0; 4];
            self.motion = 0.0;
            self.blend_motion = 0.0;
        }
        self.last_cam = Some((self.camera.pos, self.camera.yaw, self.camera.pitch));
        if let Some((p, y, pi)) = self.queued_teleport
            && self.time() - self.last_teleport >= TELEPORT_GAP
        {
            self.queued_teleport = None;
            self.teleport(p, y, pi);
        }
        if let Some((i, n)) = self.queued_target
            && self.time() - self.last_teleport >= TELEPORT_GAP
        {
            self.teleport_to(i, n);
        }
        {
            // (whatever moved the eye this frame - a teleport after the
            // camera's own step included: it is never drawn inside a
            // building)
            let cities = self.cities();
            let solid = |p: Vec3| city::solid(&cities, p);
            let mut cam = self.camera.clone();
            if cam.lift_out(&solid) {
                self.camera = cam;
            }
        }
        let aspect = rect.width() / rect.height().max(1.0);
        if (aspect - self.view_aspect).abs() > 0.02 && self.auto_frame {
            // (a window of another shape: framed again for it)
            self.framed = None;
        }
        self.view_aspect = aspect;
        // hover and click
        let pointer = response.hover_pos().filter(|_| !self.captured);
        let t_pick = Instant::now();
        // (the same pointer, view and world as the frame before: the same
        // answer - no ray cast while nothing moves)
        let pick_key = pointer.map(|p| {
            (
                [
                    p.x,
                    p.y,
                    self.camera.pos.x,
                    self.camera.pos.y,
                    self.camera.pos.z,
                    self.camera.yaw,
                    self.camera.pitch,
                    aspect,
                ],
                self.world_version,
            )
        });
        let cached = match (&self.last_pick, pick_key) {
            (Some((k, h)), Some(now)) if *k == now => Some(*h),
            _ => None,
        };
        self.hover = match cached {
            Some(h) => h,
            None => pointer.and_then(|p| {
                let ndc = [
                    (p.x - rect.left()) / rect.width() * 2.0 - 1.0,
                    1.0 - (p.y - rect.top()) / rect.height() * 2.0,
                ];
                let px = [2.0 / rect.width().max(1.0), 2.0 / rect.height().max(1.0)];
                self.pick_near(ndc, px, aspect).map(|h| Hit {
                    island: self.island_of_city(h.island).unwrap_or(0),
                    ..h
                })
            }),
        };
        self.last_pick = pick_key.map(|k| (k, self.hover));
        if self
            .hover
            .is_some_and(|h| self.islands.get(h.island).is_none_or(|i| i.stale))
        {
            self.hover = None;
        }
        if response.clicked_by(egui::PointerButton::Primary)
            && let Some(h) = self.hover
        {
            if self.camera.mode == Mode::Orbit {
                self.fly_to(h.island, h.node);
            } else {
                self.select(h.island, h.node);
            }
        }
        if response.double_clicked()
            && let Some(h) = self.hover
        {
            self.fly_to(h.island, h.node);
        }
        self.parts.pick_ms = t_pick.elapsed().as_secs_f32() * 1000.0;
        let t_lod = Instant::now();
        let (_, globals) = self.update_frame_set(aspect);
        self.parts.lod_ms = t_lod.elapsed().as_secs_f32() * 1000.0;
        let overlay = render::OverlaySlot::default();
        // (the wheel or a drag over the window's own drawing, not the city)
        let scrolling = !response.hovered()
            && !response.dragged()
            && ui.input(|i| {
                i.smooth_scroll_delta != egui::Vec2::ZERO || i.pointer.is_decidedly_dragging()
            });
        let frame = Arc::new(FrameData {
            globals,
            instances: self.instances.clone(),
            opaque: self.opaque,
            version: self.version,
            guard: self.opts.flash_guard,
            dt,
            // (the low detail draws one sample a pixel: on a weaker GPU,
            // and a software renderer, the most of a frame's cost)
            msaa: self.settings.msaa && !self.settings.low_detail,
            cut: {
                self.cuts += u64::from(std::mem::take(&mut self.cut));
                self.cuts
            },
            moving: self.view_moving(),
            scrolling,
            bloom: true,
            sky: true,
            overlay: overlay.clone(),
            city: Some(rect),
            guard_sync: self.opts.settle_reads,
        });
        if self.has_gpu {
            // (the callback covers the whole window: the city in its place,
            // everything egui draws over and beside it - the guard sees and
            // veils the whole frame; see overlay.rs)
            let whole = ui.ctx().content_rect();
            ui.painter().add(render::callback(whole, frame));
            self.overlay_frame = Some(overlay::OverlayFrame {
                rect: whole,
                slot: overlay,
            });
        } else {
            ui.painter().rect_filled(rect, 0.0, Color32::BLACK);
        }
        let t_labels = Instant::now();
        self.labels(ui, rect, aspect);
        self.parts.labels_ms = t_labels.elapsed().as_secs_f32() * 1000.0;
        if self.opts.debug_lod {
            self.lod_overlay(ui, rect);
        }
        self.viewer_panel(ui, rect, aspect);
        if self.legend_open
            && let Some(act) = self.legend(ui, rect)
        {
            match act {
                LegendAct::NextSize => {
                    let m = self.size_mode().next();
                    self.set_size_mode(m);
                }
                LegendAct::NextColor => {
                    let m = match self.color_mode() {
                        city::ColorMode::Type => city::ColorMode::Access,
                        city::ColorMode::Access => city::ColorMode::Type,
                    };
                    self.set_color_mode(m);
                }
                LegendAct::Find(q) => self.run_search(q),
            }
        }
        if self.camera.mode == Mode::Fly {
            // a small crosshair
            let c = rect.center();
            let col = self.theme.muted.gamma_multiply(0.7);
            ui.painter()
                .line_segment([c - vec2(6.0, 0.0), c + vec2(6.0, 0.0)], (1.0, col));
            ui.painter()
                .line_segment([c - vec2(0.0, 6.0), c + vec2(0.0, 6.0)], (1.0, col));
        }
        self.key_hint(ui, rect, &input);
        self.tour_caption(ui, rect);
        if input.scroll != 0.0 && self.camera.mode == Mode::Fly {
            self.speed_said = Some(self.time());
        }
        if let Some(at) = self.speed_said {
            if self.time() - at < 1.5 {
                // (the wheel's speed, said where it is looked at - not only
                // in the status line)
                let text = t!(
                    "toast.speed",
                    factor = format!("{:.1}", self.camera.speed / 25.0),
                    speed = format!("{:.0}", self.speed_said_now())
                );
                let painter = ui.painter_at(rect);
                let galley = painter.layout_no_wrap(
                    text,
                    egui::FontId::proportional(15.0),
                    self.theme.strong,
                );
                let r = Rect::from_center_size(
                    Pos2::new(rect.center().x, rect.top() + 40.0),
                    galley.size() + vec2(16.0, 8.0),
                );
                painter.rect_filled(r, 4.0, self.theme.surface.gamma_multiply(0.9));
                painter.galley(r.min + vec2(8.0, 4.0), galley, self.theme.strong);
                ui.ctx().request_repaint_after(Duration::from_millis(100));
            } else {
                self.speed_said = None;
            }
        }
        self.empty_state(ui, rect);
        if let Some(h) = self.hover
            && !response.dragged()
            && let Some(p) = pointer
        {
            let text = self.node_title(h.island, h.node);
            let font = egui::FontId::monospace(12.0);
            let galley = ui.painter().layout_no_wrap(text, font, self.theme.strong);
            let size = galley.size() + vec2(8.0, 4.0);
            let at = hover_tip_at(p, size, rect, &self.title_rects);
            let bg = Rect::from_min_size(at - vec2(4.0, 2.0), size);
            ui.painter()
                .rect_filled(bg, 3.0, self.theme.surface.gamma_multiply(0.92));
            ui.painter().galley(at, galley, self.theme.strong);
        }
        let veiling = self
            .render_stats
            .as_ref()
            .and_then(|s| s.lock().ok().map(|s| s.veil))
            .unwrap_or(false);
        let animating = self.camera.flying()
            || self.camera.warp > 0.0
            || input.move_dir != [0.0; 3]
            || input.scroll != 0.0
            || response.dragged()
            || self.queued_teleport.is_some()
            || self.queued_target.is_some()
            || veiling
            || self.morphing
            || self.forming
            || self.viewer.as_ref().is_some_and(|v| v.view.is_none())
            || self.viewer_pending.is_some()
            || self.look_pending.is_some()
            || self.search.as_ref().is_some_and(|s| !s.done);
        let s = &self.settings;
        match repaint_policy(
            animating,
            self.hidden,
            self.focused,
            s.rain && !s.reduce_motion,
            s.idle_fps,
        ) {
            Repaint::Now => ui.ctx().request_repaint(),
            Repaint::After(d) => ui.ctx().request_repaint_after(d),
            // (nothing moves: the next input, walk or answer draws)
            Repaint::Idle => {}
        }
        if let Some((_, at)) = &self.toast {
            let left = Duration::from_secs_f32((TOAST_SECONDS - (self.time() - at)).max(0.0));
            if !left.is_zero() {
                ui.ctx().request_repaint_after(left);
            }
        }
    }

    /// The colour legend, in the view's lower left corner (L hides it).
    fn legend(&self, ui: &Ui, rect: Rect) -> Option<LegendAct> {
        let t = self.theme;
        let painter = ui.painter_at(rect);
        let font = egui::FontId::proportional(11.5);
        // (the machine's island close by: its own legend - the file types'
        // colours mean nothing there)
        let hardware = self.hardware_in_view();
        let size = self.size_mode();
        let access = self.color_mode() == city::ColorMode::Access;
        let rows: Vec<(Color32, String)> = if hardware {
            hardware_legend()
                .into_iter()
                .map(|(f, name)| (t.type_color(f), name))
                .collect()
        } else if access {
            let mut r: Vec<(Color32, String)> = crate::theme::ACCESS_OWNERS
                .iter()
                .map(|(o, c)| {
                    (
                        *c,
                        match o {
                            crate::tree::Owner::Me => t!("legend.owner.me"),
                            crate::tree::Owner::Root => t!("legend.owner.root"),
                            crate::tree::Owner::System => t!("legend.owner.system"),
                            crate::tree::Owner::Other => t!("legend.owner.another"),
                            crate::tree::Owner::Unknown => t!("legend.owner.unknown"),
                        },
                    )
                })
                .collect();
            let half = crate::theme::access_class_color(crate::tree::Owner::Me as usize * 4 + 2);
            let dim = crate::theme::access_class_color(crate::tree::Owner::Me as usize * 4 + 3);
            r.push((half, t!("legend.half_bright")));
            r.push((dim, t!("legend.dim_unreadable")));
            r.push((crate::theme::ACCESS_SETID, t!("legend.setid")));
            r.push((crate::theme::ACCESS_WORLD, t!("legend.world")));
            r
        } else {
            crate::tree::FILE_TYPES
                .iter()
                .skip(1)
                .map(|f| (t.type_color(*f), f.label()))
                .collect()
        };
        let scale_text;
        let mut extra: Vec<(Color32, String, Option<LegendAct>)> = if hardware {
            vec![
                (t.accent, t!("legend.hw.busy"), None),
                (t.muted, t!("legend.hw.idle"), None),
                (t.strong, t!("legend.hw.beam"), None),
            ]
        } else if access {
            vec![
                (
                    t.accent,
                    t!("legend.find.unreadable"),
                    Some(LegendAct::Find("is:unreadable")),
                ),
                (
                    crate::theme::ACCESS_WORLD,
                    t!("legend.find.world"),
                    Some(LegendAct::Find("is:world-writable")),
                ),
                (
                    crate::theme::ACCESS_SETID,
                    t!("legend.find.setid"),
                    Some(LegendAct::Find("is:setid")),
                ),
            ]
        } else {
            vec![
                (t.accent, t!("legend.changed"), None),
                (t.muted, t!("legend.not_read"), None),
                (
                    Color32::from_rgb(230, 153, 31),
                    t!("legend.no_access"),
                    None,
                ),
            ]
        };
        if !hardware && size != crate::layout::SizeMode::Skyline {
            scale_text = self.scale_words();
            extra.push((t.strong, scale_text.clone(), None));
        }
        let Some((bg, cols)) = legend_geometry(rect) else {
            return None; // (no room)
        };
        let per_col = rows.len().div_ceil(cols);
        let (line, col_w) = (LEGEND_LINE, LEGEND_COL);
        let at = bg.min;
        painter.rect_filled(bg, 3.0, t.ground.gamma_multiply(0.85));
        painter.rect_stroke(bg, 3.0, (1.0, t.border), egui::StrokeKind::Inside);
        let mut act = None;
        if hardware {
            painter.text(
                at + vec2(8.0, 5.0),
                egui::Align2::LEFT_TOP,
                t!("legend.this_machine"),
                font.clone(),
                t.muted,
            );
        } else {
            // the two switches: click (or B, P)
            let heights = t!(
                "legend.height",
                mode = match size {
                    crate::layout::SizeMode::Skyline => t!("legend.size.skyline"),
                    crate::layout::SizeMode::Log => t!("legend.size.log"),
                    crate::layout::SizeMode::True => t!("legend.size.true"),
                }
            );
            let colours = t!(
                "legend.colour",
                mode = if access {
                    t!("legend.color.access")
                } else {
                    t!("legend.color.type")
                }
            );
            for (k, (text, a)) in [
                (heights, LegendAct::NextSize),
                (colours, LegendAct::NextColor),
            ]
            .into_iter()
            .enumerate()
            {
                let r = painter.text(
                    at + vec2(8.0, 5.0 + k as f32 * line),
                    egui::Align2::LEFT_TOP,
                    text,
                    font.clone(),
                    t.muted,
                );
                let resp = ui.interact(
                    r.expand(2.0),
                    ui.scope_id().with(("legend-switch", k)),
                    egui::Sense::click(),
                );
                if resp.hovered() {
                    painter.rect_stroke(
                        r.expand(1.0),
                        2.0,
                        (1.0, t.accent),
                        egui::StrokeKind::Outside,
                    );
                }
                if resp.clicked() {
                    act = Some(a);
                }
            }
        }
        let top = if hardware { 22.0 } else { 22.0 + line };
        for (k, (c, name)) in rows.iter().enumerate() {
            let (col, row) = (k / per_col, k % per_col);
            let p = at + vec2(8.0 + col as f32 * col_w, top + row as f32 * line);
            painter.rect_filled(
                Rect::from_min_size(p + vec2(0.0, 2.0), vec2(10.0, 10.0)),
                1.0,
                *c,
            );
            painter.text(
                p + vec2(15.0, 0.0),
                egui::Align2::LEFT_TOP,
                name.as_str(),
                font.clone(),
                t.text,
            );
        }
        for (k, (c, name, a)) in extra.iter().enumerate() {
            let p = at + vec2(8.0, top + (per_col + k) as f32 * line);
            painter.rect_stroke(
                Rect::from_min_size(p + vec2(0.0, 2.0), vec2(10.0, 10.0)),
                1.0,
                (1.5, *c),
                egui::StrokeKind::Inside,
            );
            let r = painter.text(
                p + vec2(15.0, 0.0),
                egui::Align2::LEFT_TOP,
                name.as_str(),
                font.clone(),
                if a.is_some() { t.accent } else { t.text },
            );
            if let Some(a) = a {
                let resp = ui.interact(
                    r.expand(2.0),
                    ui.scope_id().with(("legend-find", k)),
                    egui::Sense::click(),
                );
                if resp.hovered() {
                    painter.rect_stroke(
                        r.expand(1.0),
                        2.0,
                        (1.0, t.accent),
                        egui::StrokeKind::Outside,
                    );
                }
                if resp.clicked() {
                    act = Some(*a);
                }
            }
        }
        act
    }

    /// `--debug-lod`: what the level of detail does, over the view (top
    /// right) and once a second on stderr - the numbers a flicker on
    /// another GPU is made of.
    fn lod_overlay(&mut self, ui: &Ui, rect: Rect) {
        let now = Instant::now();
        let spread = self
            .world_box()
            .map_or(0.0, |b| (b.max - b.min).length() + self.camera.pos.y);
        let moving = self.view_moving();
        let size_key = self.size_mode().key();
        let d = &mut self.lod_debug;
        let since = *d.since.get_or_insert(now);
        let secs = now.duration_since(since).as_secs_f32();
        let stats = self
            .render_stats
            .as_ref()
            .and_then(|s| s.lock().ok().map(|s| s.clone()));
        let adapter = stats.as_ref().map_or_else(
            || "no GPU".to_string(),
            |s| shown_adapter_hiding(&s.adapter, self.opts.demo),
        );
        if secs >= 1.0 {
            d.per_sec = d.changes as f32 / secs;
            d.selects_per_sec = d.selects as f32 / secs;
            d.changes = 0;
            d.selects = 0;
            d.since = Some(now);
            let ms = FrameTimes::mean_ms(&self.times.frames);
            let near = self.camera.near();
            let line = format!(
                "lod: changes/s {:.1} selections/s {:.1} boxes {} districts {} blocks {} knob {:.4} eye_y {:.1} near {:.3} far inf (reversed-z, f32) depth_far_ratio {:.0} msaa {} frame_ms {:.2} moving {} size {} adapter {}",
                d.per_sec,
                d.selects_per_sec,
                self.last_frame_instances,
                self.frame_set.districts_drawn,
                self.frame_set.collapsed,
                d.knob,
                self.camera.pos.y,
                near,
                // (how far the farthest island is, in near planes: the depth's
                // spread)
                spread / near.max(1e-3),
                if self.settings.msaa { "4x" } else { "off" },
                ms,
                moving,
                size_key,
                adapter
            );
            eprintln!("{line}");
            d.last = line;
        }
        let d = &self.lod_debug;
        let lines = [
            "level of detail (--debug-lod)".to_string(),
            format!(
                "forms changing: {:.1}/s over {:.1} selections/s",
                d.per_sec, d.selects_per_sec
            ),
            format!(
                "boxes {} · districts {} · blocks {} · knob {:.4}",
                self.last_frame_instances,
                self.frame_set.districts_drawn,
                self.frame_set.collapsed,
                d.knob
            ),
            format!(
                "eye {:.1} m up · near {:.3} m · far: none (reversed depth)",
                self.camera.pos.y,
                self.camera.near()
            ),
            format!(
                "MSAA {} · moving {} · heights {}",
                if self.settings.msaa { "4x" } else { "off" },
                if self.view_moving() { "yes" } else { "no" },
                self.size_mode().key()
            ),
            adapter,
        ];
        let t = self.theme;
        let painter = ui.painter_at(rect);
        let font = egui::FontId::monospace(11.0);
        let galleys: Vec<_> = lines
            .iter()
            .map(|l| painter.layout_no_wrap(l.clone(), font.clone(), t.text))
            .collect();
        let w = galleys.iter().map(|g| g.size().x).fold(0.0, f32::max) + 12.0;
        let h = galleys.iter().map(|g| g.size().y).sum::<f32>() + 10.0;
        let bg = Rect::from_min_size(
            Pos2::new(rect.right() - w - 10.0, rect.top() + 44.0),
            vec2(w, h),
        );
        painter.rect_filled(bg, 3.0, t.ground.gamma_multiply(0.88));
        painter.rect_stroke(bg, 3.0, (1.0, t.border), egui::StrokeKind::Inside);
        let mut y = bg.top() + 5.0;
        for g in galleys {
            let gh = g.size().y;
            painter.galley(Pos2::new(bg.left() + 6.0, y), g, t.text);
            y += gh;
        }
        ui.ctx().request_repaint_after(Duration::from_millis(250));
    }

    /// `--debug-lod`'s last line (as written to stderr).
    pub fn lod_debug_line(&self) -> &str {
        &self.lod_debug.last
    }

    /// The updater, in place of the program's own (tests: a fake GitHub).
    #[doc(hidden)]
    pub fn set_updater(&mut self, updater: Updater) {
        self.updater = updater;
    }

    /// Names the GPU as the renderer would (the anonymous test's canary
    /// model; nothing without a renderer).
    #[doc(hidden)]
    pub fn name_gpu(&mut self, name: &str) {
        if let Some(s) = &self.render_stats
            && let Ok(mut s) = s.lock()
        {
            s.adapter = name.to_string();
        }
    }

    /// Whether districts are between block and buildings (growing or
    /// sinking) in the last frame.
    pub fn lod_forming(&self) -> bool {
        self.forming
    }

    /// How many districts and tiles changed form in the last choice.
    pub fn frame_form_changes(&self) -> usize {
        self.frame_set.form_changes
    }

    /// Whether a change of look is still under way.
    pub fn morphing(&self) -> bool {
        self.morphing
    }

    /// The true or logarithmic scale in words: how many bytes a height is,
    /// the tallest file's size.
    pub fn scale_words(&self) -> String {
        let mode = self.size_mode();
        // (the scale of the island looked at - or the city's)
        let scale = self.city_scale().or_else(|| {
            // (the nearest of the files' islands: /dev, /proc and /sys say
            // their own scale at their tallest)
            self.islands
                .iter()
                .filter(|i| i.hw.is_none() && !matches!(i.source, IslandSource::System { .. }))
                .filter_map(|i| i.city.as_ref())
                .filter_map(|c| c.layout.scale.map(|s| (c, s)))
                .min_by(|a, b| {
                    let d = |c: &IslandCity| (c.center() - self.camera.pos).length();
                    d(a.0).total_cmp(&d(b.0))
                })
                .map(|(_, s)| s)
        });
        let Some(s) = scale else {
            return t!("legend.scale.pending");
        };
        // (which scale it is: the city's, or the nearest island's own)
        let which = if self.settings.size_per_island {
            t!("legend.scale.island")
        } else {
            t!("legend.scale.city")
        };
        t!(
            "legend.scale.line",
            which = which,
            scale = scale_text(mode, s)
        )
    }

    /// Whether the machine's island is what the camera looks at: near
    /// (within two and a half of its widths) and in the view's middle.
    pub fn hardware_in_view(&self) -> bool {
        let Some(c) = self
            .islands
            .iter()
            .find(|i| i.hw.is_some())
            .and_then(|i| i.city.as_ref())
        else {
            return false;
        };
        let centre = c.center();
        let to = centre - self.camera.pos;
        let near = to.length() < c.side() * 2.5 + 40.0;
        let ahead = to.normalized().dot(self.camera.forward()) > 0.8;
        near && ahead
    }

    fn legend_rect(&self, rect: Rect) -> Option<Rect> {
        self.legend_open
            .then(|| legend_geometry(rect).map(|g| g.0))
            .flatten()
    }

    /// An island's title with what it is doing: connecting, walking,
    /// failed and why, sizes the backend does not tell, read as approached.
    pub fn island_caption(&self, i: usize) -> String {
        let Some(isl) = self.islands.get(i) else {
            return String::new();
        };
        let mut s = shown_title(isl);
        let system = match &isl.source {
            IslandSource::Mcp { backend, .. } => backend.profile.clone(),
            _ => None,
        };
        if let Some(name) = &system
            && self
                .live
                .get(name)
                .is_some_and(|l| l.state == SysState::Connecting)
        {
            s.push_str(&format!("  · {}", t!("system.state.connecting")));
            return s;
        }
        if isl.from_cache.is_some() && isl.status.error.is_some() {
            s.push_str(&format!("  · {}", t!("island.cached_unreadable")));
        } else if let Some(e) = &isl.status.error {
            // (an error may name the path: anonymous, only that it failed)
            let short: String = if crate::anon::on() {
                t!("dump.unreadable")
            } else {
                e.chars().take(70).collect()
            };
            s.push_str(&format!(
                "  · {}",
                t!("system.state.failed", reason = short)
            ));
        } else if isl.status.done && isl.tree.len() <= 1 && isl.hw.is_none() {
            s.push_str(&format!("  · {}", t!("island.empty")));
        } else if isl.from_cache.is_some() {
            s.push_str(&format!("  · {}", t!("island.cached_walking")));
        } else if !isl.status.done && isl.hw.is_none() && (system.is_none() || isl.walker.is_some())
        {
            s.push_str(&format!("  · {} …", isl.status.entries));
        }
        let files = isl.tree.root().count;
        if isl.status.unknown_sizes > 0 && isl.status.unknown_sizes * 2 >= u64::from(files.max(1)) {
            s.push_str(&format!("  · {}", t!("island.sizes_unknown")));
        }
        if isl.status.lazy {
            s.push_str(&format!("  · {}", t!("island.read_near")));
        }
        s
    }

    /// "name  (size)" for the hover tip.
    fn node_title(&self, island: usize, node: NodeId) -> String {
        let Some(isl) = self.islands.get(island) else {
            return String::new();
        };
        let Some(n) = isl.tree.get(node) else {
            return String::new();
        };
        let name = if node == 0 {
            shown_title(isl)
        } else {
            node_name(n, 60)
        };
        if isl.hw.is_some() {
            return name;
        }
        match n.kind {
            Kind::Dir => format!(
                "{name}/  {}",
                t!(
                    "island.size_in",
                    size = hw::human_bytes(n.total),
                    files = files_n(u64::from(n.count))
                )
            ),
            _ => format!("{name}  {}", hw::human_bytes(n.size)),
        }
    }

    fn labels(&mut self, ui: &Ui, rect: Rect, aspect: f32) {
        self.title_rects.clear();
        if !self.settings.labels {
            return;
        }
        let vp = self.camera.proj(aspect).mul(&self.camera.view());
        let now = self.time();
        let before = self.labels_before.replace((vp, now));
        // (a label's speed on the screen, pixels a second, from where the
        // last frame's view put the same point)
        let speed = |at: Vec3, here: Pos2| -> f32 {
            let Some((prev, then)) = before else {
                return 0.0;
            };
            let dt = now - then;
            if dt <= 0.0 || dt > 0.25 || self.cut {
                return 0.0;
            }
            let q = prev.transform([at.x, at.y, at.z, 1.0]);
            if q[3] <= 0.1 {
                return 0.0;
            }
            let there = Pos2::new(
                rect.left() + (q[0] / q[3] * 0.5 + 0.5) * rect.width(),
                rect.top() + (0.5 - q[1] / q[3] * 0.5) * rect.height(),
            );
            (here - there).length() / dt
        };
        let mut cands = self.frame_set.labels.clone();
        cands.sort_by(|a, b| {
            let ka = (a.kind == LabelKind::Island) as u8;
            let kb = (b.kind == LabelKind::Island) as u8;
            kb.cmp(&ka).then(b.weight.total_cmp(&a.weight))
        });
        let mut taken: Vec<Rect> = Vec::new();
        let mut titles: Vec<Rect> = Vec::new();
        // (one label per text and island: a name the layout offers twice -
        // a district and its title - is drawn once)
        let mut drawn: std::collections::HashSet<(usize, String)> =
            std::collections::HashSet::new();
        if let Some(l) = self.legend_rect(rect) {
            taken.push(l);
        }
        let painter = ui.painter_at(rect);
        let t = self.theme;
        let cities = self.cities();
        let eye = self.camera.pos;
        // the chosen one first, whatever is in front of it
        if let (Some((i, n)), Some(b)) = (self.selected, self.sel_box)
            && let Some(isl) = self.islands.get(i)
            && let Some(node) = isl.tree.get(n)
            // (an island chosen: its title is its label, drawn once)
            && n != 0
        {
            let top = vec3(
                (b.min.x + b.max.x) * 0.5,
                b.max.y + 0.5,
                (b.min.z + b.max.z) * 0.5,
            );
            let p = vp.transform([top.x, top.y, top.z, 1.0]);
            if p[3] > 0.1 {
                let (x, y) = (p[0] / p[3], p[1] / p[3]);
                let at = Pos2::new(
                    rect.left() + (x * 0.5 + 0.5) * rect.width(),
                    rect.top() + (0.5 - y * 0.5) * rect.height(),
                );
                let name = if n == 0 {
                    shown_title(isl)
                } else {
                    node_name(node, 48)
                };
                let galley = painter.layout_no_wrap(name, egui::FontId::monospace(13.0), t.strong);
                let r = Rect::from_center_size(
                    at - vec2(0.0, galley.size().y * 0.5 + 4.0),
                    galley.size() + vec2(8.0, 4.0),
                );
                painter.rect_filled(
                    r,
                    2.0,
                    Color32::from_rgba_unmultiplied(t.plate[0], t.plate[1], t.plate[2], 210),
                );
                painter.rect_stroke(r, 2.0, (1.0, t.accent), egui::StrokeKind::Outside);
                painter.galley(r.min + vec2(4.0, 2.0), galley, t.strong);
                taken.push(r);
            }
        }
        // at the true and logarithmic scales: each island's tallest file,
        // with its size (what the scale is measured by)
        if self.size_mode() != crate::layout::SizeMode::Skyline {
            for isl in &self.islands {
                let (None, Some(c), false) = (&isl.hw, &isl.city, isl.stale) else {
                    continue;
                };
                let Some(b) = c
                    .layout
                    .tallest
                    .and_then(|k| c.layout.buildings.get(k as usize))
                else {
                    continue;
                };
                let Some(node) = isl.tree.get(b.node) else {
                    continue;
                };
                let (cx, cz) = b.rect.center();
                let top = vec3(c.offset[0] + cx, b.base + b.height + 1.0, c.offset[1] + cz);
                let p = vp.transform([top.x, top.y, top.z, 1.0]);
                if p[3] <= 0.1 {
                    continue;
                }
                let (x, y) = (p[0] / p[3], p[1] / p[3]);
                if !(-1.0..=1.0).contains(&x) || !(-1.0..=1.0).contains(&y) {
                    continue;
                }
                let at = Pos2::new(
                    rect.left() + (x * 0.5 + 0.5) * rect.width(),
                    rect.top() + (0.5 - y * 0.5) * rect.height(),
                );
                // (each island on its own scale - or a system tree, which
                // always is: said at its tallest)
                let own = (self.settings.size_per_island
                    || matches!(isl.source, IslandSource::System { .. }))
                .then(|| {
                    c.layout.scale.map(|s| {
                        // (its tallest is said already: the scale's step only)
                        let words = scale_text(self.size_mode(), s);
                        let step = words.split(" · ").next().unwrap_or(&words).to_string();
                        format!(" · {}", t!("label.own_scale", step = step))
                    })
                })
                .flatten()
                .unwrap_or_default();
                let text = format!(
                    "{} {} · {}{own}",
                    t!("label.tallest"),
                    node_name(node, 40),
                    hw::human_bytes(if self.settings.size_by_allocated {
                        node.alloc
                    } else {
                        node.total
                    })
                );
                let galley = painter.layout_no_wrap(text, egui::FontId::monospace(12.0), t.strong);
                let r = Rect::from_center_size(
                    at - vec2(0.0, galley.size().y * 0.5 + 4.0),
                    galley.size() + vec2(8.0, 4.0),
                );
                // (never one right on another: islands side by side far off
                // would stack their tallest labels into a column)
                if taken.iter().any(|o| o.expand(10.0).intersects(r)) {
                    continue;
                }
                painter.rect_filled(
                    r,
                    2.0,
                    Color32::from_rgba_unmultiplied(t.plate[0], t.plate[1], t.plate[2], 200),
                );
                painter.rect_stroke(r, 2.0, (1.0, t.border), egui::StrokeKind::Outside);
                painter.galley(r.min + vec2(4.0, 2.0), galley, t.strong);
                taken.push(r);
            }
        }
        let mut buildings = 0;
        for c in cands.iter().take(300) {
            if taken.len() >= 90 {
                break;
            }
            if c.kind == LabelKind::Building {
                if buildings >= 30 {
                    continue;
                }
                buildings += 1;
            }
            let p = vp.transform([c.at.x, c.at.y, c.at.z, 1.0]);
            if p[3] <= 0.1 {
                continue;
            }
            let (x, y) = (p[0] / p[3], p[1] / p[3]);
            if !(-1.1..=1.1).contains(&x) || !(-1.1..=1.1).contains(&y) {
                continue;
            }
            // (behind a building: not shown - the islands' titles always
            // are; a ray only for a candidate in the view)
            if c.kind != LabelKind::Island && city::occluded(&cities, eye, c.at) {
                continue;
            }
            let at = Pos2::new(
                rect.left() + (x * 0.5 + 0.5) * rect.width(),
                rect.top() + (0.5 - y * 0.5) * rect.height(),
            );
            let Some(island) = self.island_of_city(c.island) else {
                continue;
            };
            let isl = &self.islands[island];
            if isl.stale && c.kind != LabelKind::Island {
                continue;
            }
            // (over an island, its title would float in the sky: left out)
            if c.kind == LabelKind::Island
                && isl.city.as_ref().is_some_and(|ci| {
                    let b = ci.aabb();
                    eye.x > b.min.x
                        && eye.x < b.max.x
                        && eye.z > b.min.z
                        && eye.z < b.max.z
                        && eye.y < b.max.y * 3.0 + 200.0
                })
            {
                continue;
            }
            let (text, size, color) = match c.kind {
                LabelKind::Island => {
                    // (its state on a second line: a long failure's reason
                    // wraps inside the window, never off its edge)
                    let s = title_text(&self.island_caption(island));
                    let color = match &isl.source {
                        IslandSource::Mcp { backend, .. } => backend
                            .protocol
                            .as_deref()
                            .map(|p| {
                                let [r, g, b] = crate::systems::Family::of(p).color();
                                Color32::from_rgb(r, g, b)
                            })
                            .unwrap_or(t.strong),
                        _ => t.strong,
                    };
                    // (an empty or failed island: its state written large)
                    let big = isl.tree.len() <= 1 || isl.status.error.is_some();
                    (s, if big { 21.0 } else { 15.0 }, color)
                }
                LabelKind::District => {
                    let Some(n) = isl.tree.get(c.node) else {
                        continue;
                    };
                    let slash = if isl.hw.is_some() { "" } else { "/" };
                    (
                        format!("{}{slash}", node_name(n, 32)),
                        12.5,
                        if isl.hw.is_some() { t.strong } else { t.label },
                    )
                }
                LabelKind::Building => {
                    let Some(n) = isl.tree.get(c.node) else {
                        continue;
                    };
                    // (the machine's parts: brighter, they are few)
                    if isl.hw.is_some() {
                        (node_name(n, 28), 12.0, t.label)
                    } else {
                        (node_name(n, 28), 11.0, t.label_dim)
                    }
                }
            };
            let font = if c.kind == LabelKind::Island {
                egui::FontId::proportional(size)
            } else {
                egui::FontId::monospace(size)
            };
            // (one label per text and island; the machine's and the
            // islands' titles once in the world - an island laid out again
            // stands twice for a moment while it settles)
            let scope = if c.kind == LabelKind::Island || isl.hw.is_some() {
                usize::MAX
            } else {
                island
            };
            let key = (scope, text.clone());
            if drawn.contains(&key) {
                continue;
            }
            let galley = if c.kind == LabelKind::Island {
                painter.layout(text, font, color, (rect.width() - 40.0).clamp(120.0, 620.0))
            } else {
                painter.layout_no_wrap(text, font, color)
            };
            let mut r = Rect::from_center_size(
                at - vec2(0.0, galley.size().y * 0.5 + 2.0),
                galley.size() + vec2(6.0, 2.0),
            );
            if c.kind == LabelKind::Island {
                // (a title near the window's edge is moved in, not cut off)
                let inner = rect.shrink(10.0);
                let dx = (inner.left() - r.left()).max(0.0) + (inner.right() - r.right()).min(0.0);
                let dy = (inner.top() - r.top()).max(0.0) + (inner.bottom() - r.bottom()).min(0.0);
                r = r.translate(vec2(dx, dy));
            }
            // (what a label covers: an island title's box, a little air
            // round every label; none over the legend)
            let cover = if c.kind == LabelKind::Island {
                r.expand(5.0)
            } else {
                r.expand(2.0)
            };
            if taken.iter().any(|o| o.intersects(cover)) || !rect.contains_rect(cover) {
                continue;
            }

            // (the names of districts and buildings streaming past: their
            // letters are fine detail - faded by how often a letter's
            // width passes a point a second, as the city's shader fades
            // lit windows; at rest, whole)
            let fade = if c.kind == LabelKind::Island || self.vivid() {
                1.0
            } else {
                1.0 - flips(speed(c.at, at), size * 0.6)
            };
            if fade < 0.04 {
                continue;
            }
            let color = color.gamma_multiply(fade);
            taken.push(cover);
            drawn.insert(key);
            if c.kind == LabelKind::Island {
                titles.push(cover);
                let chosen = self.selected == Some((island, 0));
                painter.rect_filled(
                    r.expand(3.0),
                    2.0,
                    Color32::from_rgba_unmultiplied(
                        self.theme.title_plate[0],
                        self.theme.title_plate[1],
                        self.theme.title_plate[2],
                        190,
                    ),
                );
                painter.rect_stroke(
                    r.expand(3.0),
                    2.0,
                    if chosen {
                        (1.5, t.accent)
                    } else {
                        (1.0, t.border)
                    },
                    egui::StrokeKind::Outside,
                );
            } else {
                // (a dark shadow: readable over lit towers)
                painter.galley_with_override_text_color(
                    r.min + vec2(4.0, 2.0),
                    galley.clone(),
                    Color32::BLACK.gamma_multiply(fade),
                );
            }
            painter.galley_with_override_text_color(r.min + vec2(3.0, 1.0), galley, color);
        }
        drop(cities);
        // (the plots' protocol signs after the titles: kept clear of them)
        self.plot_tags(&painter, rect, &vp, &titles);
        self.title_rects = titles;
    }

    /// No folder at all (no mounts found, none given, all removed): what to
    /// do, in the middle of the view - never an empty grid alone.
    fn empty_state(&mut self, ui: &Ui, rect: Rect) {
        let sources = self.islands.iter().filter(|i| i.hw.is_none()).count();
        let connecting = matches!(self.mcp, McpState::Looking);
        if sources > 0 || self.starting || connecting {
            return;
        }
        let t = self.theme;
        let mut open_sources = false;
        let mut demo = false;
        egui::Area::new(egui::Id::unique("afm-empty"))
            .order(egui::Order::Middle)
            .pivot(egui::Align2::CENTER_CENTER)
            .fixed_pos(rect.center() - vec2(0.0, rect.height() * 0.12))
            .show(ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(t.surface.gamma_multiply(0.94))
                    .stroke((1.0, t.border))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        ui.set_max_width(420.0);
                        ui.label(
                            RichText::new(t!("empty.title"))
                                .strong()
                                .size(17.0)
                                .color(t.strong),
                        );
                        ui.add_space(4.0);
                        ui.label(t!("empty.body"));
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if ui.button(t!("empty.sources")).clicked() {
                                open_sources = true;
                            }
                            if ui
                                .button(t!("sources.demo"))
                                .on_hover_text(t!("empty.demo.tip"))
                                .clicked()
                            {
                                demo = true;
                            }
                        });
                    });
            });
        if open_sources {
            self.ask_window(overlay::Win::Sources, true);
        }
        if demo {
            self.start_demo();
        }
    }

    /// The first start's key hint, low in the view, until the first key
    /// that moves the camera or its close button (the Help window - H or
    /// "?" - keeps it).
    fn key_hint(&mut self, ui: &Ui, rect: Rect, input: &Input) {
        if self.settings.hint_seen {
            return;
        }
        // (gone with the first key that moves, and for a mouse user with the
        // first drag or wheel turn; T, / and Home too)
        let used = input.move_dir != [0.0; 3]
            || input.turn != 0.0
            || input.look != [0.0; 2]
            || input.orbit != [0.0; 2]
            || input.pan != [0.0; 2]
            || input.scroll != 0.0
            || self.help_open
            || self.teleport_open
            || self.camera.flying()
            || ui.ctx().text_edit_focused();
        if used {
            self.settings.hint_seen = true;
            let _ = self.save_settings();
            return;
        }
        let t = self.theme;
        let at = Pos2::new(rect.center().x, rect.bottom() - 44.0);
        // (the smallest window: the words go onto a second line, never past
        // the view's edges; the frame's own margins taken off)
        let room = (rect.width() - 40.0).max(120.0);
        let offer = !self.settings.demo_offered && !self.opts.demo;
        let mut demo = false;
        let mut close = false;
        egui::Area::new(egui::Id::unique("afm-key-hint"))
            .order(egui::Order::Foreground)
            .pivot(egui::Align2::CENTER_BOTTOM)
            .fixed_pos(at)
            .show(ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(t.surface.gamma_multiply(0.92))
                    .stroke((1.0, t.accent))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.set_max_width(room);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(key_hint()).color(t.strong));
                            // (the first start offers the demo, once)
                            if offer
                                && ui
                                    .small_button(t!("hint.try_demo"))
                                    .on_hover_text(t!("empty.demo.tip"))
                                    .clicked()
                            {
                                demo = true;
                            }
                            if ui
                                .small_button("×")
                                .on_hover_text(t!("hint.hide"))
                                .clicked()
                            {
                                close = true;
                            }
                        });
                    });
            });
        if close || demo {
            self.settings.hint_seen = true;
            self.settings.demo_offered = true;
            let _ = self.save_settings();
        }
        if demo {
            self.start_demo();
        }
    }

    /// A system's island with nothing on it yet (connecting, failed,
    /// empty): its protocol written large on its plot, in its family's
    /// colour.
    fn plot_tags(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        vp: &crate::math::Mat4,
        titles: &[Rect],
    ) {
        for isl in &self.islands {
            let (IslandSource::Mcp { backend, .. }, Some(c)) = (&isl.source, isl.city.as_ref())
            else {
                continue;
            };
            if isl.tree.len() > 1 || !c.shown {
                continue;
            }
            let proto = backend.protocol.as_deref().unwrap_or("?");
            let fam = crate::systems::Family::of(proto);
            let [r, g, b] = fam.color();
            let at = c.center();
            let p = vp.transform([at.x, 0.5, at.z, 1.0]);
            if p[3] <= 0.1 {
                continue;
            }
            let (x, y) = (p[0] / p[3], p[1] / p[3]);
            if !(-0.9..=0.9).contains(&x) || !(-0.9..=0.9).contains(&y) {
                continue;
            }
            let pos = Pos2::new(
                rect.left() + (x * 0.5 + 0.5) * rect.width(),
                rect.top() + (0.5 - y * 0.5) * rect.height(),
            );
            // (as large as the plot looks, within reason)
            let size = (c.side() / p[3] * rect.height() * 0.25).clamp(18.0, 64.0);
            let text: String = proto.to_uppercase().chars().take(10).collect();
            let galley = painter.layout(
                format!("{text}\n{}", fam.label()),
                egui::FontId::monospace(size * 0.55),
                Color32::from_rgba_unmultiplied(r, g, b, 150),
                rect.width() * 0.5,
            );
            let mut at = Rect::from_center_size(pos, galley.size());
            // (a title over it: the sign moves above the title)
            for t in titles {
                if t.intersects(at) {
                    at = at.translate(vec2(0.0, t.top() - at.bottom() - 6.0));
                }
            }
            painter.galley(at.min, galley, Color32::WHITE);
        }
    }

    /// The bar's parts as drawn, by their words: the right group's width
    /// (the badges and, `wide`, the buttons), the left group's before its
    /// search field (the title) and after it (a search's hits, Fly / Orbit
    /// and, `wide`, Overview and Teleport) - each with its gaps. DEMO, VIVID, a
    /// search's hits or a design's wider font widen them (review of
    /// quit-menu, fm M1: at a fixed 1000 points Quit and Teleport, Sources
    /// and Overview lay over each other).
    fn bar_parts(&self, ui: &Ui, tiny: bool, wide: bool) -> (f32, f32, f32) {
        let s = ui.spacing();
        let gap = s.item_spacing.x;
        let pad = 2.0 * s.button_padding.x;
        let width = |text: &str, style: egui::TextStyle| {
            ui.painter()
                .layout_no_wrap(text.to_owned(), style.resolve(ui.style()), Color32::WHITE)
                .size()
                .x
        };
        let mono = |text: &str| width(text, egui::TextStyle::Monospace);
        let body = |text: &str| width(text, egui::TextStyle::Body);
        let button = |text: &str| width(text, egui::TextStyle::Button) + pad;
        // (a separator's room: egui's 6 points)
        let separator = 6.0;
        let mut right = vec![mono(&format!(" {} ", t!("bar.read_only")))];
        right.push(
            if crate::anon::on() {
                mono(&format!(" {} ", t!("bar.anonymous_on")))
            } else {
                body(&t!("bar.anonymous"))
            } + pad,
        );
        if self.opts.demo {
            right.push(mono(&format!(" {} ", t!("bar.demo"))));
        }
        if self.vivid() {
            right.push(mono(&format!(" {} ", t!("bar.vivid"))) + pad);
        }
        if wide {
            right.push(
                s.icon_width
                    + s.icon_spacing
                    + width(&t!("bar.write_mode"), egui::TextStyle::Button),
            );
            right.push(separator);
            right.push(button(&t!("bar.quit")));
            right.push(separator);
            for b in ["?".to_string(), t!("bar.settings"), t!("bar.sources")] {
                right.push(button(&b));
            }
        } else {
            right.push(button(&t!("bar.menu")));
        }
        let mut before = Vec::new();
        if !tiny {
            before.push(mono("axross files matrix"));
            before.push(separator);
        }
        let mut left = Vec::new();
        if let Some(found) = &self.search {
            let state = if found.done { "" } else { " …" };
            left.push(body(&format!("{}{state}", hits_n(found.hits.len() as u64))));
            left.push(button(&t!("bar.next")));
        }
        left.push(separator);
        left.push(button(&t!("bar.fly")));
        left.push(button(&t!("bar.orbit")));
        if wide {
            left.push(button(&t!("bar.overview")));
            left.push(button(&t!("bar.teleport")));
        }
        let sum = |v: &[f32]| v.iter().sum::<f32>() + gap * v.len() as f32;
        // (the field's own gap counted with what follows it)
        (sum(&right), sum(&before), sum(&left) + gap)
    }

    /// The width the bar needs with every button in it (not in Menu): both
    /// groups, the search field at its least (110 points), a few points to
    /// spare (the words' widths as counted here come out a little wider
    /// than as laid out: tests/bar.rs holds the bar free of overlaps).
    fn bar_wide_width(&self, ui: &Ui, tiny: bool) -> f32 {
        let (right, before, after) = self.bar_parts(ui, tiny, true);
        right + before + after + 110.0 + 4.0
    }

    /// The bar above: where it is narrower than every button needs
    /// ([`App::bar_wide_width`], at least 1000 points) the buttons go into
    /// a menu, below 720 the title goes too; the READ-ONLY badge always
    /// stays.
    fn top_bar(&mut self, ui: &mut Ui) {
        let t = self.theme;
        let width = ui.available_width();
        let tiny = width < 720.0;
        let narrow = width < 1000.0 || width < self.bar_wide_width(ui, tiny);
        let mut toggle_teleport = false;
        let mut toggle_sources = false;
        let mut toggle_settings = false;
        let mut toggle_help = false;
        let mut toggle_anonymous = false;
        let mut overview = false;
        let mut quit = false;
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // the write mode: visibly off (file operations come later)
                let badge = RichText::new(format!(" {} ", t!("bar.read_only")))
                    .monospace()
                    .strong()
                    .color(t.ground)
                    .background_color(t.accent);
                ui.label(badge).on_hover_text(t!("bar.read_only.tip"));
                // anonymous mode: a badge as plain as the read-only one -
                // a click (or F9) switches it
                let anon_on = crate::anon::on();
                let label = if anon_on {
                    format!(" {} ", t!("bar.anonymous_on"))
                } else {
                    t!("bar.anonymous")
                };
                let badge = if anon_on {
                    RichText::new(label)
                        .monospace()
                        .strong()
                        .color(t.ground)
                        .background_color(t.warn)
                } else {
                    RichText::new(label).color(t.muted)
                };
                if ui
                    .add(egui::Button::new(badge).frame(!anon_on))
                    .on_hover_text(t!("bar.anonymous.tip"))
                    .clicked()
                {
                    toggle_anonymous = true;
                }
                if self.opts.demo {
                    let demo = RichText::new(format!(" {} ", t!("bar.demo")))
                        .monospace()
                        .strong()
                        .color(t.ground)
                        .background_color(t.strong);
                    ui.label(demo).on_hover_text(t!("bar.demo.tip"));
                }
                // vivid motion: always in sight while it is on (it outlasts
                // a restart - the next one at the machine sees it); a click
                // turns it off, no question
                if self.vivid() {
                    let vivid = RichText::new(format!(" {} ", t!("bar.vivid")))
                        .monospace()
                        .strong()
                        .color(t.ground)
                        .background_color(t.warn);
                    if ui
                        .add(egui::Button::new(vivid).frame(false))
                        .on_hover_text(t!("bar.vivid.tip"))
                        .clicked()
                    {
                        self.ask_vivid(false);
                    }
                }
                if !narrow {
                    let mut write = false;
                    ui.add_enabled(false, egui::Checkbox::new(&mut write, t!("bar.write_mode")))
                        .on_disabled_hover_text(t!("bar.write_mode.tip"));
                    ui.separator();
                    // (its keys in its tooltip: beside it they made the bar
                    // wider than its default window - Menu → Quit shows them)
                    let keys = ui.ctx().format_shortcut(&crate::keys::QUIT);
                    if ui
                        .button(t!("bar.quit"))
                        .on_hover_text(t!("bar.quit.tip_keys", keys = keys))
                        .clicked()
                    {
                        quit = true;
                    }
                    ui.separator();
                    if ui.button("?").on_hover_text(t!("bar.help.tip")).clicked() {
                        toggle_help = true;
                    }
                    if ui.button(t!("bar.settings")).clicked() {
                        toggle_settings = true;
                    }
                    if ui.button(t!("bar.sources")).clicked() {
                        toggle_sources = true;
                    }
                } else {
                    ui.menu_button(t!("bar.menu"), |ui| {
                        if ui.button(t!("bar.menu.overview")).clicked() {
                            overview = true;
                            ui.close();
                        }
                        if ui.button(t!("bar.menu.teleport")).clicked() {
                            toggle_teleport = true;
                            ui.close();
                        }
                        if ui.button(t!("bar.sources")).clicked() {
                            toggle_sources = true;
                            ui.close();
                        }
                        if ui.button(t!("bar.settings")).clicked() {
                            toggle_settings = true;
                            ui.close();
                        }
                        if ui.button(t!("bar.menu.legend")).clicked() {
                            self.toggle_window(overlay::Win::Legend);
                            ui.close();
                        }
                        if ui.button(t!("bar.menu.help")).clicked() {
                            toggle_help = true;
                            ui.close();
                        }
                        ui.separator();
                        let keys = ui.ctx().format_shortcut(&crate::keys::QUIT);
                        if ui
                            .add(egui::Button::new(t!("bar.quit")).shortcut_text(keys))
                            .on_hover_text(t!("bar.quit.tip"))
                            .clicked()
                        {
                            quit = true;
                            ui.close();
                        }
                    });
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    if !tiny {
                        ui.label(
                            RichText::new("axross files matrix")
                                .monospace()
                                .strong()
                                .color(t.accent),
                        );
                        ui.separator();
                    }
                    // (0.4 of what is left, 110 - 240 points - never more
                    // than what the rest of the row leaves it: a wider
                    // field pushed Fly, Orbit, Overview and Teleport under
                    // the buttons at the right)
                    let rest = self.bar_parts(ui, tiny, !narrow).2;
                    let room = ui.available_width();
                    let field = (room * 0.4).min(room - rest).clamp(110.0, 240.0);
                    let search = ui.add(
                        // (an id of its own: the bar's buttons going into
                        // Menu as a search's hits widen it must not take
                        // the keyboard from the field being typed in)
                        egui::TextEdit::singleline(&mut self.search_text)
                            .id(egui::Id::unique("afm-bar-search"))
                            .hint_text(if tiny {
                                t!("bar.search.tiny")
                            } else {
                                t!("bar.search")
                            })
                            .desired_width(field),
                    );
                    if std::mem::take(&mut self.focus_search) {
                        search.request_focus();
                    }
                    if search.changed() {
                        let q = self.search_text.clone();
                        self.run_search(&q);
                    }
                    if search.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        self.next_hit(false);
                    }
                    if let Some(s) = &self.search {
                        let state = if s.done { "" } else { " …" };
                        let n = s.hits.len();
                        let tip = if n > PILLARS {
                            t!("bar.hits.pillars", shown = PILLARS as u64, count = n as u64)
                        } else {
                            t!("bar.hits.next")
                        };
                        ui.label(
                            RichText::new(format!("{}{state}", hits_n(n as u64))).color(t.muted),
                        )
                        .on_hover_text(tip);
                        if ui
                            .button(t!("bar.next"))
                            .on_hover_text(t!("bar.next.tip"))
                            .clicked()
                        {
                            self.next_hit(false);
                        }
                    }
                    ui.separator();
                    let fly = self.camera.mode == Mode::Fly;
                    if ui
                        .selectable_label(fly, t!("bar.fly"))
                        .on_hover_text(t!("bar.fly.tip"))
                        .clicked()
                    {
                        self.camera.set_mode(Mode::Fly);
                    }
                    if ui
                        .selectable_label(!fly, t!("bar.orbit"))
                        .on_hover_text(t!("bar.orbit.tip"))
                        .clicked()
                    {
                        self.camera.set_mode(Mode::Orbit);
                    }
                    if !narrow {
                        if ui
                            .button(t!("bar.overview"))
                            .on_hover_text(t!("bar.overview.tip"))
                            .clicked()
                        {
                            overview = true;
                        }
                        if ui
                            .button(t!("bar.teleport"))
                            .on_hover_text(t!("bar.teleport.tip"))
                            .clicked()
                        {
                            toggle_teleport = true;
                        }
                    }
                });
            });
        });
        if overview {
            self.overview(true);
        }
        // (on the window's one clock, as the keys: see ask_window)
        for (toggle, w) in [
            (toggle_teleport, overlay::Win::Teleport),
            (toggle_sources, overlay::Win::Sources),
            (toggle_settings, overlay::Win::Settings),
            (toggle_help, overlay::Win::Help),
        ] {
            if toggle {
                self.toggle_window(w);
            }
        }
        if toggle_anonymous {
            let on = !crate::anon::on();
            self.set_anonymous(on);
        }
        if quit {
            self.request_quit(&ui.ctx().clone());
        }
    }

    /// The status line: the frame rate and the warnings on the right, the
    /// rest on the left, cut short (all of it in the tooltip) when narrow.
    fn status_bar(&mut self, ui: &mut Ui) {
        let t = self.theme;
        let wide = ui.available_width() >= 1000.0;
        let walking: Vec<&Island> = self
            .islands
            .iter()
            .filter(|i| !i.status.done && i.hw.is_none())
            .collect();
        let nodes: usize = self.islands.iter().map(|i| i.tree.len()).sum();
        let mut left = format!(
            "{} · {}",
            islands_n(self.islands.len() as u64),
            entries_n(nodes as u64)
        );
        if self.starting {
            left.push_str(&format!(" · {}", t!("status.mounts")));
        }
        if !walking.is_empty() {
            let entries: u64 = walking.iter().map(|i| i.status.entries).sum();
            left.push_str(&format!(
                " · {}",
                t!(
                    "status.walking",
                    count = walking.len() as u64,
                    found = entries
                )
            ));
        }
        // what a walk could not show (said, never silent)
        let notes: Vec<String> = self
            .islands
            .iter()
            .filter_map(|i| {
                i.status
                    .note
                    .as_ref()
                    .map(|n| format!("{}: {n}", shown_title(i)))
            })
            .collect();
        let skipped: u64 = self.islands.iter().map(|i| i.status.skipped_names).sum();
        match &self.mcp {
            // (the server's label may be its command - a path of the
            // machine's: anonymous, not shown)
            McpState::Connected { label, .. } => left.push_str(&if crate::anon::on() {
                format!(" · {}", t!("status.axross.connected"))
            } else {
                format!(" · {}", t!("status.axross.label", label = label.clone()))
            }),
            McpState::Looking => left.push_str(&format!(" · {}", t!("status.axross.looking"))),
            _ => {}
        }
        let toast = self
            .toast
            .as_ref()
            .filter(|(_, at)| self.time() - at < TOAST_SECONDS)
            .map(|(text, _)| text.clone());
        let stats = self
            .render_stats
            .as_ref()
            .and_then(|s| s.lock().ok().map(|s| s.clone()));
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // (on a simulated timeline, the step's rate: what the
                // machine manages would change the picture with its load)
                let ms = self
                    .opts
                    .step
                    .map_or_else(|| FrameTimes::mean_ms(&self.times.frames), |s| s * 1000.0);
                let fps = if ms > 0.0 { 1000.0 / ms } else { 0.0 };
                let adapter = stats
                    .as_ref()
                    .map(|s| shown_adapter_hiding(&s.adapter, self.opts.demo))
                    .unwrap_or_default();
                ui.label(
                    RichText::new(t!(
                        "status.fps",
                        fps = format!("{fps:.0}"),
                        boxes = self.last_frame_instances as u64
                    ))
                    .monospace()
                    .color(t.muted),
                )
                .on_hover_text(t!("status.drawn_by", adapter = adapter));
                if let Some(s) = &stats {
                    if wide {
                        ui.add(
                            egui::Label::new(
                                RichText::new(shown_adapter_hiding(&s.adapter, self.opts.demo))
                                    .color(t.muted),
                            )
                            .truncate(),
                        );
                    }
                    if s.software {
                        ui.label(
                            RichText::new(if wide {
                                t!("status.software.wide")
                            } else {
                                t!("status.software")
                            })
                            .color(t.warn),
                        )
                        .on_hover_text(t!("status.software.tip"));
                    }
                    if s.veil {
                        ui.label(
                            RichText::new(if wide {
                                t!("status.guard.wide")
                            } else {
                                t!("status.guard")
                            })
                            .color(t.warn),
                        )
                        .on_hover_text(t!("status.guard.tip"));
                    }
                }
                if !notes.is_empty() || skipped > 0 {
                    let mut tip = notes.join("\n");
                    if skipped > 0 {
                        if !tip.is_empty() {
                            tip.push('\n');
                        }
                        tip.push_str(&t!("status.refused", count = skipped));
                    }
                    ui.label(
                        RichText::new(if wide {
                            t!("status.partial.wide")
                        } else {
                            t!("status.partial")
                        })
                        .color(t.warn),
                    )
                    .on_hover_text(tip);
                }
                if wide {
                    ui.label(
                        RichText::new(match self.camera.mode {
                            Mode::Fly => t!(
                                "status.fly",
                                speed = format!("{:.0}", self.speed_said_now())
                            ),
                            Mode::Orbit => t!("status.orbit"),
                        })
                        .color(t.muted),
                    );
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let (text, color) = match &toast {
                        Some(x) => (x.clone(), t.strong),
                        None => (left.clone(), t.muted),
                    };
                    ui.add(egui::Label::new(RichText::new(&text).color(color)).truncate())
                        .on_hover_text(if toast.is_some() {
                            format!("{text}\n{left}")
                        } else {
                            text.clone()
                        });
                });
            });
        });
    }

    fn inspect_panel(&mut self, ui: &mut Ui) {
        let Some((i, node)) = self.selected else {
            return;
        };
        let t = self.theme;
        let Some(isl) = self.islands.get(i) else {
            return;
        };
        let Some(n) = isl.tree.get(node) else { return };
        let title = if node == 0 {
            shown_title(isl)
        } else {
            node_name(n, 200)
        };
        ui.label(
            RichText::new(title)
                .monospace()
                .strong()
                .color(t.strong)
                .size(14.0),
        );
        ui.add_space(4.0);
        let mut rows: Vec<(String, String)> = Vec::new();
        if let Some(hwi) = &isl.hw {
            if let Some(info) = hwi.info.get(&node) {
                // (anonymous: a part's words - its model, serial, maker, the
                // machine's name - made up or hidden; numbers stay)
                rows.extend(info.iter().map(|(k, v)| {
                    if crate::anon::on() && v.chars().any(|c| c.is_alphabetic()) && !numbers_only(v)
                    {
                        (k.clone(), shown_text(v, k, 200))
                    } else {
                        (k.clone(), v.clone())
                    }
                }));
            }
        } else {
            rows.push((t!("inspect.island"), shown_title(isl)));
            match n.kind {
                Kind::Dir => {
                    rows.push((t!("inspect.kind"), t!("tree.type.folder")));
                    rows.push((
                        t!("inspect.holds"),
                        t!(
                            "inspect.holds_value",
                            size = hw::human_bytes(n.total),
                            files = files_n(u64::from(n.count))
                        ),
                    ));
                    rows.push((t!("inspect.entries"), n.children.len().to_string()));
                    rows.push((t!("inspect.read"), n.listing.label()));
                    rows.push((t!("inspect.newest"), preview::time_local(n.newest)));
                }
                k => {
                    rows.push((t!("inspect.type"), n.ftype.label()));
                    if k == Kind::Link {
                        rows.push((t!("inspect.kind"), t!("inspect.symlink")));
                    }
                    rows.push((
                        t!("inspect.size"),
                        t!(
                            "inspect.size_value",
                            size = hw::human_bytes(n.size),
                            bytes = n.size
                        ),
                    ));
                }
            }
            // whose it is and what you may (as the walk saw it)
            let p = n.perm;
            if p.has_mode() || p.known() {
                rows.push((t!("inspect.whose"), p.owner().label()));
                rows.push((t!("inspect.you_can"), p.may_words(n.kind)));
                for w in preview::special_words(p, n.kind) {
                    rows.push((t!("inspect.note"), w));
                }
            } else if isl.source.is_remote() {
                rows.push((t!("inspect.access"), t!("inspect.access_unknown")));
            }
        }
        // (the shown preview's details: the chosen file's own - or, while
        // its preview is read, the one before's rows with no values, so
        // nothing below them moves until the new one comes, cross-faded)
        let details = self
            .preview
            .as_ref()
            .and_then(|p| {
                let own = p.of == Some((isl.id, node));
                p.preview.as_ref().map(|pr| {
                    pr.details
                        .rows
                        .iter()
                        .map(|(k, v)| (k.clone(), if own { v.clone() } else { "…".into() }))
                        .collect::<Vec<_>>()
                })
            })
            .unwrap_or_default();
        for (k, v) in details {
            if !rows.iter().any(|(a, _)| *a == k) {
                rows.push((k, v));
            }
        }
        egui::Grid::new("details")
            .num_columns(2)
            .spacing(vec2(10.0, 3.0))
            .show(ui, |ui| {
                for (k, v) in &rows {
                    ui.label(RichText::new(k).color(t.muted));
                    ui.add(egui::Label::new(RichText::new(v).monospace().color(t.text)).wrap());
                    ui.end_row();
                }
            });
        ui.add_space(6.0);
        let path_text = match &isl.source {
            IslandSource::Local { root, .. } => {
                shown_path(isl.tree.local_path(root, node).as_os_str())
            }
            IslandSource::System { .. } => system_path(isl, node)
                .map(|p| shown_path(p.as_os_str()))
                .unwrap_or_default(),
            IslandSource::Mcp { root, .. } => shown_path(&crate::tree::os_from_bytes(
                &isl.tree.remote_path_bytes(root, node),
            )),
            _ => String::new(),
        };
        let raw_path = match &isl.source {
            IslandSource::Local { root, .. } => Some(isl.tree.local_path(root, node)),
            IslandSource::System { .. } => system_path(isl, node),
            _ => None,
        };
        let can_ax = self.can_open(OpenHow::Axross);
        let can_local = self.can_open(OpenHow::DefaultProgram);
        let ax_hint = match &self.axross {
            Axross::Ready(_) => "O".to_string(),
            Axross::Looking => t!("inspect.axross.looking"),
            Axross::Missing => t!("inspect.axross.missing"),
            Axross::TooOld(_) => t!("inspect.axross.too_old", version = AXROSS_VERSION),
        };
        let ax_ready = matches!(self.axross, Axross::Ready(_));
        let mut fly = false;
        let mut frame = false;
        let mut open_how: Option<OpenHow> = None;
        let mut view = false;
        let can_view = n.kind != Kind::Dir
            && !crate::anon::on()
            && matches!(
                isl.source,
                IslandSource::Local { .. } | IslandSource::Mcp { .. } | IslandSource::Demo { .. }
            );
        ui.horizontal_wrapped(|ui| {
            if can_view
                && ui
                    .button(t!("inspect.view"))
                    .on_hover_text(t!("inspect.view.tip"))
                    .clicked()
            {
                view = true;
            }
            if self.opts.headset {
                fly = ui.button(t!("inspect.teleport_here")).clicked();
                frame = ui.button(t!("inspect.see_island")).clicked();
            } else {
                fly = ui.button(t!("inspect.fly_here")).clicked();
                frame = ui
                    .button(t!("inspect.frame"))
                    .on_hover_text(t!("inspect.frame.tip"))
                    .clicked();
            }
            if self.opts.headset && (can_ax || can_local) {
                // (a headset: these open on the PC's desktop - take the
                // headset off to see them)
                ui.label(RichText::new(t!("inspect.on_desktop")).color(t.warn));
            }
            if can_ax {
                let label = if ax_ready {
                    t!("inspect.open_axross")
                } else {
                    t!("inspect.open_axross_not_ready")
                };
                if ui.button(label).on_hover_text(ax_hint).clicked() {
                    open_how = Some(OpenHow::Axross);
                }
            }
            if can_local {
                if ui
                    .button(t!("inspect.show_manager"))
                    .on_hover_text(t!("inspect.show_manager.tip"))
                    .clicked()
                {
                    open_how = Some(OpenHow::FileManager);
                }
                if ui
                    .button(t!("inspect.open"))
                    .on_hover_text(t!("inspect.open.tip"))
                    .clicked()
                {
                    open_how = Some(OpenHow::DefaultProgram);
                }
            }
            if !path_text.is_empty()
                && !self.opts.headset
                && ui.button(t!("inspect.copy_path")).clicked()
            {
                // (the path as it is where it can be: escaped only when it is no text)
                // (anonymous: the path as shown, never the real one)
                let text = raw_path
                    .as_ref()
                    .filter(|_| !crate::anon::on())
                    .and_then(|p| p.to_str().map(String::from))
                    .unwrap_or_else(|| path_text.clone());
                ui.ctx().copy_text(text);
            }
        });
        if view {
            self.open_viewer();
        }
        if self.opts.headset {
            // (the headset moves the player: asked, not flown)
            if fly {
                self.headset_go = Some(HeadsetGo::Node(i, node));
            }
            if frame {
                self.headset_go = Some(HeadsetGo::Island(i));
            }
        } else {
            if fly {
                self.fly_to(i, node);
            }
            if frame {
                self.frame_island(i);
            }
        }
        if let Some(how) = open_how {
            self.open_selected(how);
        }
        ui.separator();
        // the preview (not while the viewer shows the same file)
        if self.viewer.as_ref().is_some_and(|v| {
            v.node == node && self.islands.get(i).is_some_and(|x| x.id == v.island)
        }) {
            ui.label(RichText::new(t!("inspect.in_viewer")).color(t.muted));
            return;
        }
        let Some(pv) = self.preview.as_mut() else {
            return;
        };
        let Some(p) = pv.preview.as_ref() else {
            if pv.loading {
                ui.label(RichText::new(t!("inspect.reading")).color(t.muted));
            }
            return;
        };
        // (the one before stays while this one is read; the line is always
        // there, one line high - the preview never moves when a reading
        // begins or ends, which no cross-fade covers)
        let note = if pv.loading {
            t!("inspect.reading_note")
        } else {
            " ".to_string()
        };
        ui.add(egui::Label::new(RichText::new(note).color(t.muted)).truncate());
        match &p.content {
            Content::Text(text) => {
                if p.truncated {
                    ui.label(
                        RichText::new(t!("inspect.beginning", lines = preview::TEXT_LINES as u64))
                            .color(t.muted),
                    );
                }
                egui::ScrollArea::both()
                    .id_salt("preview")
                    .max_height(480.0)
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(text).monospace().size(11.5).color(t.text),
                            )
                            .extend(),
                        );
                    });
            }
            Content::Hex(text) => {
                ui.label(RichText::new(t!("inspect.binary")).color(t.muted));
                // (the dump's lines whole in the panel: the letters as
                // small as needed - a monospace glyph is about 0.6 of its
                // size wide)
                let widest = text.lines().map(|l| l.chars().count()).max().unwrap_or(1);
                let size = (ui.available_width() / (widest as f32 * 0.62)).clamp(7.5, 11.0);
                egui::ScrollArea::both()
                    .id_salt("preview")
                    .max_height(480.0)
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(text).monospace().size(size).color(t.text),
                            )
                            .extend(),
                        );
                    });
            }
            Content::Image(img, size) => {
                let tex = pv.texture.get_or_insert_with(|| {
                    ui.ctx().load_texture(
                        "afm-preview",
                        (**img).clone(),
                        egui::TextureOptions::LINEAR,
                    )
                });
                ui.label(
                    RichText::new(t!(
                        "inspect.pixels",
                        width = size[0] as u64,
                        height = size[1] as u64
                    ))
                    .color(t.muted),
                );
                let avail = ui.available_width();
                let s = tex.size_vec2();
                let k = (avail / s.x).min(1.0);
                ui.image((tex.id(), s * k));
            }
            Content::Empty => {}
            Content::Error(e) => {
                ui.label(
                    RichText::new(t!("inspect.unreadable", reason = e.to_string())).color(t.bad),
                );
            }
        }
    }

    /// A place for a window: below the bar, `dx` from the view's left.
    /// A window `width` wide at the right, below the bar (Sources,
    /// Settings: the Teleport menu has the left - they never cover it).
    fn right_of_bar(&self, width: f32, dy: f32) -> Pos2 {
        Pos2::new(
            (self.view_rect.right() - width - 24.0).max(self.view_rect.left() + 8.0),
            self.view_rect.top() + 8.0 + dy,
        )
    }

    /// A tall window's default height: most of the view (Help, Settings
    /// open at a usable size, not 420 points with a scroll bar).
    fn tall(&self, ctx: &egui::Context) -> f32 {
        (ctx.content_rect().bottom() - self.view_rect.top() - 60.0).clamp(240.0, 820.0)
    }

    /// Where windows may stand: the screen below the bar.
    fn below_bar_rect(&self, ctx: &egui::Context) -> Rect {
        let screen = ctx.content_rect();
        Rect::from_min_max(Pos2::new(screen.left(), self.view_rect.top()), screen.max)
    }

    /// Where Settings and Sources may stand: the 3D view's area - never
    /// over the inspect panel at the right, the bar or the status line.
    fn view_area(&self) -> Rect {
        self.view_rect
    }

    /// The Teleport menu's systems rows as they stand: name and state
    /// (tests).
    pub fn teleport_rows(&mut self) -> Vec<(String, SysState)> {
        self.system_rows()
            .map(|r| {
                r.iter()
                    .map(|r| (r.name.clone(), r.state.clone()))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The Teleport menu's systems rows, made again only when the list,
    /// the filter or (four times a second at most) a state changed; sorted
    /// by name - a row never moves under the mouse.
    fn system_rows(&mut self) -> Result<std::rc::Rc<Vec<SysRow>>, String> {
        // (the server ended: its last list, marked, while it starts again)
        let stale = matches!(self.mcp, McpState::Looking | McpState::Failed(_))
            && self.stale_systems.is_some();
        let profiles = match &self.mcp {
            McpState::Connected { systems: Ok(s), .. } => &s.profiles,
            _ if stale => &self.stale_systems.as_ref().expect("stale").profiles,
            McpState::Connected {
                systems: Err(e), ..
            } => return Err(e.clone()),
            McpState::Looking => return Err(t!("teleport.mcp_looking")),
            McpState::Off => return Err(t!("teleport.mcp_off")),
            McpState::NotFound => {
                return Err(t!("teleport.mcp_not_found"));
            }
            McpState::Failed(e) => {
                return Err(t!("sources.mcp.not_started", reason = shown_reason(e)));
            }
        };
        let fresh = self.tp_cache.key == (self.systems_version, self.teleport_filter.clone())
            && self
                .tp_cache
                .stamp
                .is_some_and(|t| t.elapsed() < Duration::from_millis(250));
        if fresh {
            return Ok(self.tp_cache.rows.clone());
        }
        // which island each system has (once, not per row)
        let mut island_of: std::collections::HashMap<&str, usize> =
            std::collections::HashMap::new();
        for (i, isl) in self.islands.iter().enumerate() {
            if let IslandSource::Mcp { backend, .. } = &isl.source
                && let Some(p) = backend.profile.as_deref()
            {
                island_of.insert(p, i);
            }
        }
        let q = self.teleport_filter.clone();
        let mut rows = Vec::new();
        for p in profiles {
            let fam = crate::systems::Family::of(&p.protocol);
            let proto = p
                .protocol_name
                .clone()
                .unwrap_or_else(|| p.protocol.clone());
            let host = shown_text(&p.host.clone().unwrap_or_default(), "host", 200);
            let shown = shown_text(&p.name, "system", 200);
            let state = if stale {
                SysState::Unavailable(t!("teleport.server_ended"))
            } else {
                self.system_state_with(&p.name, island_of.get(p.name.as_str()).copied(), p)
            };
            // (anonymous: a failure's words may name the host - said plainly)
            let label = match &state {
                SysState::Failed(e) if crate::anon::on() => {
                    t!("system.state.failed", reason = shown_reason(e))
                }
                SysState::Unavailable(e) if crate::anon::on() => {
                    t!("system.state.unavailable", reason = shown_reason(e))
                }
                s => s.label(),
            };
            // (the filter finds the names shown, never the real ones)
            if !crate::systems::matches(
                &q,
                &[&shown, &p.protocol, &proto, &host, &fam.label(), &label],
            ) {
                continue;
            }
            let mut where_ = proto;
            if !host.is_empty() {
                where_.push_str(" · ");
                where_.push_str(&host);
            }
            let [r, g, b] = fam.color();
            rows.push(SysRow {
                name: p.name.clone(),
                shown,
                sign: fam.sign(),
                family: fam.label(),
                color: Color32::from_rgb(r, g, b),
                where_,
                state,
                label,
                has_island: island_of.contains_key(p.name.as_str()),
            });
        }
        // (anonymous: in the order of the names shown - the real names'
        // order would say something of them)
        if crate::anon::on() {
            rows.sort_by(|a, b| a.shown.cmp(&b.shown));
        }
        let rows = std::rc::Rc::new(rows);
        self.tp_cache.key = (self.systems_version, q);
        self.tp_cache.stamp = Some(Instant::now());
        self.tp_cache.rows = rows.clone();
        Ok(rows)
    }

    /// The hits the filter takes, found a little each frame (at most 1.5
    /// ms): (indices into the hits, all looked at).
    fn filtered_hits(&mut self) -> (usize, bool) {
        let Some(s) = &self.search else {
            return (0, true);
        };
        let q = self.teleport_filter.trim().to_lowercase();
        if q.is_empty() {
            return (s.hits.len(), true);
        }
        let f = &mut self.tp_cache.hits;
        if f.query != q || f.search != s.query || f.scanned > s.hits.len() {
            *f = HitFilter {
                query: q.clone(),
                search: s.query.clone(),
                ..Default::default()
            };
        }
        let start = Instant::now();
        while f.scanned < s.hits.len() {
            let (i, node) = s.hits[f.scanned];
            if let Some(n) = self.islands.get(i).and_then(|isl| isl.tree.get(node))
                && crate::systems::matches(&q, &[&node_name(n, 80)])
            {
                f.matched.push(f.scanned as u32);
            }
            f.scanned += 1;
            if f.scanned.is_multiple_of(256) && start.elapsed() > Duration::from_micros(1500) {
                break;
            }
        }
        (f.matched.len(), f.scanned >= s.hits.len())
    }

    /// The Teleport menu's rows the keyboard goes through, as shown last
    /// (the tests).
    pub fn teleport_rows_go(&self) -> Vec<String> {
        self.tp_go.iter().map(|r| format!("{r:?}")).collect()
    }

    /// The row Enter took last (the tests).
    pub fn last_teleport_target(&self) -> Option<String> {
        self.tp_taken.as_ref().map(|r| format!("{r:?}"))
    }

    /// The Teleport menu's keys (before the shortcuts): Down and Up move
    /// through its rows, Tab from the filter to them (Shift+Tab back),
    /// Enter takes the row - or the first one, from the filter.
    fn teleport_keys(&mut self, ctx: &egui::Context) {
        self.tp_moved = false;
        if !self.teleport_open || self.modal_open() {
            return;
        }
        let focused = ctx.memory(|m| m.focused());
        let in_filter = focused.is_some() && focused == self.tp_filter_id;
        // (a button of the menu's - or of another window - with the focus:
        // its keys are its own)
        if focused.is_some() && !in_filter {
            return;
        }
        let rows = self.tp_rows;
        let (down, up, tab, back, enter) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, Key::ArrowDown),
                i.consume_key(egui::Modifiers::NONE, Key::ArrowUp),
                i.consume_key(egui::Modifiers::NONE, Key::Tab),
                i.consume_key(egui::Modifiers::SHIFT, Key::Tab),
                i.consume_key(egui::Modifiers::NONE, Key::Enter),
            )
        });
        if down || up || tab || back {
            // (the keys are the menu's: egui moves no focus with them -
            // Tab would go to the bar above, an arrow to a button)
            ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
        }
        let leave_filter = |ctx: &egui::Context| {
            if let Some(id) = focused {
                ctx.memory_mut(|m| m.surrender_focus(id));
            }
        };
        if (down || tab) && rows > 0 {
            self.tp_cursor = Some(match self.tp_cursor {
                None => 0,
                Some(k) => (k + 1).min(rows - 1),
            });
            self.tp_moved = true;
            leave_filter(ctx);
        }
        if up || back {
            match self.tp_cursor {
                Some(0) | None => {
                    // (back to the filter)
                    self.tp_cursor = None;
                    self.focus_filter = true;
                }
                Some(k) => self.tp_cursor = Some(k - 1),
            }
            self.tp_moved = true;
        }
        if enter && rows > 0 {
            self.tp_enter = true;
        }
    }

    fn teleport_window(&mut self, ctx: &egui::Context) {
        if !self.teleport_open {
            return;
        }
        let mut open = true;
        let mut go: Option<(usize, NodeId)> = None;
        let mut spot: Option<usize> = None;
        let mut save: Option<usize> = None;
        let mut sys_go: Option<String> = None;
        let mut sys_cancel: Option<String> = None;
        let mut sys_close: Option<String> = None;
        let mut filter = self.teleport_filter.clone();
        let focus_filter = std::mem::take(&mut self.focus_filter);
        // (the rows Down, Up and Enter go through, in the order shown)
        let mut rows_go: Vec<TpGo> = Vec::new();
        let cursor = self.tp_cursor;
        let moved = self.tp_moved;
        let accent = self.theme.accent;
        let mark = |ui: &Ui, rect: Rect, here: bool| {
            if here {
                ui.painter().rect_stroke(
                    rect.expand(2.0),
                    3.0,
                    egui::Stroke::new(1.5, accent),
                    egui::StrokeKind::Outside,
                );
                if moved {
                    ui.scroll_to_rect(rect, None);
                }
            }
        };
        let total_systems = self.system_profiles().len();
        let t = self.theme;
        let screen = ctx.content_rect();
        let systems = self.system_rows();
        let (hit_count, hits_done) = self.filtered_hits();
        let q = self.teleport_filter.clone();
        let m = |fields: &[&str]| crate::systems::matches(&q, fields);
        let width = 560.0_f32.min(screen.width() - 24.0);
        let wide = width >= 520.0;
        let below_bar = self.view_rect.top() + 8.0;
        // (above the legend when there is room: it stays readable)
        let room = self
            .legend_rect(self.view_rect)
            .map(|l| l.top() - below_bar - 50.0)
            .filter(|h| *h >= 260.0)
            .unwrap_or(f32::MAX);
        egui::Window::new(t!("teleport.title"))
            .id(egui::Id::unique("afm-win-teleport"))
            .open(&mut open)
            .default_width(width)
            .max_width(screen.width() - 16.0)
            .default_height((screen.height() - 120.0).clamp(200.0, 640.0).min(room))
            .max_height(screen.height() - below_bar - 40.0)
            .default_pos(egui::pos2(self.view_rect.left() + 8.0, below_bar))
            .constrain_to(egui::Rect::from_min_max(
                egui::pos2(0.0, below_bar),
                screen.max,
            ))
            .vscroll(true)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t!("teleport.filter")).color(t.muted));
                    let field = ui.add(
                        egui::TextEdit::singleline(&mut filter)
                            .hint_text(t!("teleport.filter.hint"))
                            .desired_width(ui.available_width() - 8.0),
                    );
                    self.tp_filter_id = Some(field.id);
                    if focus_filter {
                        // (T: typing goes into the filter at once - over
                        // what it held, selected)
                        field.request_focus();
                        if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), field.id) {
                            let all = egui::text::CCursorRange::two(
                                egui::text::CCursor::new(0),
                                egui::text::CCursor::new(filter.chars().count()),
                            );
                            state.cursor.set_char_range(Some(all));
                            state.store(ui.ctx(), field.id);
                        }
                    }
                });
                if let Ok(rows) = &systems {
                    ui.label(
                        RichText::new(if q.trim().is_empty() {
                            t!("teleport.saved", count = total_systems as u64)
                        } else {
                            t!(
                                "teleport.saved_match",
                                shown = rows.len() as u64,
                                count = total_systems as u64
                            )
                        })
                        .color(t.muted)
                        .size(12.0),
                    );
                }
                egui::CollapsingHeader::new(RichText::new(t!("teleport.systems")).strong())
                    .id_salt("tp-systems")
                    .default_open(true)
                    .show(ui, |ui| match &systems {
                        Err(e) => {
                            ui.label(RichText::new(e).color(t.muted));
                        }
                        Ok(rows) if rows.is_empty() => {
                            ui.label(
                                RichText::new(if q.trim().is_empty() {
                                    t!("teleport.none")
                                } else {
                                    t!("teleport.none_match")
                                })
                                .color(t.muted),
                            );
                        }
                        Ok(rows) => {
                            let row_h = 24.0;
                            let base = rows_go.len();
                            rows_go.extend(rows.iter().map(|r| TpGo::System(r.name.clone())));
                            // (only the rows in sight are laid out; the
                            // keyboard's row scrolled to)
                            let mut area = egui::ScrollArea::vertical()
                                .id_salt("tp-system-rows")
                                .max_height((ui.available_height() * 0.6).max(row_h * 10.0))
                                .auto_shrink([false, true]);
                            if moved
                                && let Some(k) = cursor
                                    .and_then(|c| c.checked_sub(base))
                                    .filter(|k| *k < rows.len())
                            {
                                area =
                                    area.vertical_scroll_offset((k as f32 - 3.0).max(0.0) * row_h);
                            }
                            area.show_rows(ui, row_h, rows.len(), |ui, range| {
                                let first = range.start;
                                for (n, r) in rows[range].iter().enumerate() {
                                    let here = cursor == Some(base + first + n);
                                    let row = ui.horizontal(|ui| {
                                        ui.set_height(row_h - 4.0);
                                        match &r.state {
                                            SysState::Connecting => {
                                                if ui.small_button(t!("teleport.cancel")).clicked()
                                                {
                                                    sys_cancel = Some(r.name.clone());
                                                }
                                            }
                                            SysState::Failed(_) => {
                                                if ui.small_button(t!("teleport.retry")).clicked() {
                                                    sys_go = Some(r.name.clone());
                                                }
                                            }
                                            SysState::NeedsSecret => {
                                                if ui.small_button(t!("teleport.unlock")).clicked()
                                                {
                                                    sys_go = Some(r.name.clone());
                                                }
                                            }
                                            SysState::Unavailable(_) => {
                                                ui.add_enabled(
                                                    false,
                                                    egui::Button::new(t!("teleport.go")).small(),
                                                );
                                            }
                                            _ => {
                                                if ui.small_button(t!("teleport.go")).clicked() {
                                                    sys_go = Some(r.name.clone());
                                                }
                                            }
                                        }
                                        if r.has_island
                                            && !matches!(r.state, SysState::Connecting)
                                            && ui
                                                .small_button(t!("teleport.close"))
                                                .on_hover_text(t!("teleport.close.tip"))
                                                .clicked()
                                        {
                                            sys_close = Some(r.name.clone());
                                        }
                                        ui.label(RichText::new(r.sign).monospace().color(r.color))
                                            .on_hover_text(&r.family);
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&r.shown).monospace().strong(),
                                            )
                                            .truncate(),
                                        );
                                        if wide {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(&r.where_)
                                                        .color(t.muted)
                                                        .size(12.0),
                                                )
                                                .truncate(),
                                            )
                                            .on_hover_text(&r.where_);
                                        }
                                        let color = match r.state {
                                            SysState::Failed(_)
                                            | SysState::Unavailable(_)
                                            | SysState::NeedsSecret => t.warn,
                                            SysState::Open
                                            | SysState::Walking
                                            | SysState::Connecting => t.accent,
                                            SysState::NotOpen => t.muted,
                                        };
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(&r.label).color(color),
                                                    )
                                                    .truncate(),
                                                )
                                                .on_hover_text(format!(
                                                    "{}\n{}",
                                                    r.where_, r.label
                                                ));
                                            },
                                        );
                                    });
                                    if here {
                                        ui.painter().rect_stroke(
                                            row.response.rect.expand(2.0),
                                            3.0,
                                            egui::Stroke::new(1.5, accent),
                                            egui::StrokeKind::Outside,
                                        );
                                    }
                                }
                            });
                        }
                    });
                egui::CollapsingHeader::new(RichText::new(t!("teleport.islands")).strong())
                    .id_salt("tp-islands")
                    .default_open(true)
                    .show(ui, |ui| {
                        for (i, isl) in self.islands.iter().enumerate() {
                            if isl.city.is_none() {
                                continue;
                            }
                            let kids = island_districts(isl, &mut self.tp_districts);
                            let island_hit = m(&[&shown_title(isl)]);
                            let kids: Vec<NodeId> = if island_hit {
                                kids.to_vec()
                            } else {
                                kids.iter()
                                    .copied()
                                    .filter(|c| m(&[&node_name(&isl.tree.nodes[*c as usize], 200)]))
                                    .collect()
                            };
                            if !island_hit && kids.is_empty() {
                                continue;
                            }
                            let here = cursor == Some(rows_go.len());
                            rows_go.push(TpGo::Place(i, 0));
                            let row = ui.horizontal(|ui| {
                                if ui.button(t!("teleport.go")).clicked() {
                                    go = Some((i, 0));
                                }
                                ui.add(
                                    egui::Label::new(RichText::new(shown_title(isl)).strong())
                                        .truncate(),
                                );
                            });
                            mark(ui, row.response.rect, here);
                            let show =
                                |ui: &mut Ui,
                                 list: &[NodeId],
                                 go: &mut Option<(usize, NodeId)>,
                                 rows_go: &mut Vec<TpGo>| {
                                    for &c in list {
                                        let here = cursor == Some(rows_go.len());
                                        rows_go.push(TpGo::Place(i, c));
                                        let row = ui.horizontal(|ui| {
                                            ui.add_space(18.0);
                                            if ui.small_button(t!("teleport.go")).clicked() {
                                                *go = Some((i, c));
                                            }
                                            let n = &isl.tree.nodes[c as usize];
                                            let text = if isl.hw.is_some() {
                                                node_name(n, 40)
                                            } else {
                                                format!(
                                                    "{}/  {}",
                                                    node_name(n, 40),
                                                    hw::human_bytes(n.total)
                                                )
                                            };
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(text).color(t.muted),
                                                )
                                                .truncate(),
                                            );
                                        });
                                        mark(ui, row.response.rect, here);
                                    }
                                };
                            show(ui, &kids[..kids.len().min(8)], &mut go, &mut rows_go);
                            if kids.len() > 8 {
                                egui::CollapsingHeader::new(t!(
                                    "teleport.more",
                                    count = (kids.len() - 8) as u64
                                ))
                                .id_salt(("tp-more", isl.id))
                                .show(ui, |ui| show(ui, &kids[8..], &mut go, &mut rows_go));
                            }
                        }
                    });
                egui::CollapsingHeader::new(RichText::new(t!("teleport.spots")).strong())
                    .id_salt("tp-spots")
                    .default_open(true)
                    .show(ui, |ui| {
                        for k in 0..9 {
                            let s = self.settings.bookmarks.get(k).cloned().flatten();
                            let label = s
                                .as_ref()
                                .map_or("-".to_string(), |s| shown_text(&s.label, "spot", 200));
                            if !q.trim().is_empty() && !m(&[&label]) {
                                continue;
                            }
                            let here = s.is_some() && cursor == Some(rows_go.len());
                            if s.is_some() {
                                rows_go.push(TpGo::Spot(k + 1));
                            }
                            let row = ui.horizontal(|ui| {
                                if ui
                                    .add_enabled(
                                        s.is_some(),
                                        egui::Button::new(format!("{}", k + 1)).small(),
                                    )
                                    .clicked()
                                {
                                    spot = Some(k + 1);
                                }
                                if ui.small_button(t!("teleport.save_here")).clicked() {
                                    save = Some(k + 1);
                                }
                                ui.add(
                                    egui::Label::new(RichText::new(label).color(t.muted))
                                        .truncate(),
                                );
                            });
                            mark(ui, row.response.rect, here);
                        }
                    });
                // the search hits: every one, only those in sight laid out
                if let Some(s) = &self.search
                    && !s.hits.is_empty()
                {
                    let filtered = !q.trim().is_empty();
                    let looking = !s.done || !hits_done;
                    let title = t!(
                        match (filtered, looking) {
                            (false, false) => "teleport.hits",
                            (true, false) => "teleport.hits_filtered",
                            (false, true) => "teleport.hits_looking",
                            (true, true) => "teleport.hits_filtered_looking",
                        },
                        count = hit_count as u64
                    );
                    egui::CollapsingHeader::new(RichText::new(title).strong())
                        .id_salt("tp-hits")
                        .default_open(true)
                        .show(ui, |ui| {
                            let row_h = 22.0;
                            let base = rows_go.len();
                            rows_go.extend((0..hit_count).map(|k| {
                                TpGo::Hit(if filtered {
                                    self.tp_cache.hits.matched[k] as usize
                                } else {
                                    k
                                })
                            }));
                            let mut area = egui::ScrollArea::vertical()
                                .id_salt("tp-hit-list")
                                .max_height(row_h * 12.0)
                                .auto_shrink([false, true]);
                            if moved
                                && let Some(k) = cursor
                                    .and_then(|c| c.checked_sub(base))
                                    .filter(|k| *k < hit_count)
                            {
                                area =
                                    area.vertical_scroll_offset((k as f32 - 3.0).max(0.0) * row_h);
                            }
                            area.show_rows(ui, row_h, hit_count, |ui, range| {
                                for k in range {
                                    let here = cursor == Some(base + k);
                                    let at = if filtered {
                                        self.tp_cache.hits.matched[k] as usize
                                    } else {
                                        k
                                    };
                                    let Some(&(i, node)) = s.hits.get(at) else {
                                        continue;
                                    };
                                    let name = self
                                        .islands
                                        .get(i)
                                        .and_then(|isl| isl.tree.get(node))
                                        .map(|x| node_name(x, 60))
                                        .unwrap_or_default();
                                    let row = ui.horizontal(|ui| {
                                        ui.set_height(row_h - 4.0);
                                        if ui.small_button(t!("teleport.go")).clicked() {
                                            go = Some((i, node));
                                        }
                                        ui.add(
                                            egui::Label::new(RichText::new(name).monospace())
                                                .truncate(),
                                        );
                                    });
                                    if here {
                                        ui.painter().rect_stroke(
                                            row.response.rect.expand(2.0),
                                            3.0,
                                            egui::Stroke::new(1.5, accent),
                                            egui::StrokeKind::Outside,
                                        );
                                    }
                                }
                            });
                        });
                }
            });
        if filter != self.teleport_filter {
            // (another filter, other rows: Enter takes the first again)
            self.tp_cursor = None;
        }
        self.teleport_filter = filter;
        // (its close button: on the window's one clock)
        if !open {
            self.ask_window(overlay::Win::Teleport, false);
        }
        self.tp_rows = rows_go.len();
        if let Some(c) = self.tp_cursor
            && c >= rows_go.len()
        {
            self.tp_cursor = rows_go.len().checked_sub(1);
        }
        if std::mem::take(&mut self.tp_enter)
            && let Some(row) = rows_go.get(self.tp_cursor.unwrap_or(0))
        {
            self.tp_taken = Some(row.clone());
            match row {
                TpGo::System(name) => sys_go = Some(name.clone()),
                TpGo::Place(i, n) => go = Some((*i, *n)),
                TpGo::Spot(k) => spot = Some(*k),
                TpGo::Hit(at) => {
                    go = self.search.as_ref().and_then(|s| s.hits.get(*at).copied());
                }
            }
        }
        self.tp_go = rows_go;
        if let Some((i, n)) = go {
            self.teleport_to(i, n);
        }
        if let Some(k) = spot {
            self.jump_spot(k);
        }
        if let Some(k) = save {
            self.save_spot(k);
        }
        if let Some(name) = sys_cancel {
            self.cancel_system(&name);
            self.tp_cache.stamp = None;
        }
        if let Some(name) = sys_close {
            self.close_system(&name);
            self.tp_cache.stamp = None;
        }
        if let Some(name) = sys_go {
            if let Some(l) = self.live.get_mut(&name)
                && matches!(l.state, SysState::Failed(_))
            {
                l.state = SysState::NotOpen;
            }
            self.teleport_system(&name, Vec::new());
            self.tp_cache.stamp = None;
        }
    }

    fn sources_window(&mut self, ctx: &egui::Context) {
        if !self.sources_open {
            return;
        }
        let mut open = true;
        let t = self.theme;
        let mut open_profile: Option<(Arc<Client>, String)> = None;
        let mut rescan: Option<usize> = None;
        let mut stop: Option<usize> = None;
        let mut remove: Option<usize> = None;
        let mut add: Option<String> = None;
        let mut reconnect = false;
        let mut start_demo = false;
        let width = 420.0_f32.min(ctx.content_rect().width() - 24.0);
        egui::Window::new(t!("sources.title"))
            .id(egui::Id::unique("afm-win-sources"))
            .open(&mut open)
            .default_pos(self.right_of_bar(width, 0.0))
            .constrain_to(self.view_area())
            .default_width(width)
            .max_height(ctx.content_rect().height() - 80.0)
            .vscroll(true)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .button(if self.opts.demo {
                            t!("sources.demo_again")
                        } else {
                            t!("sources.demo")
                        })
                        .on_hover_text(t!("sources.demo.tip"))
                        .clicked()
                    {
                        start_demo = true;
                    }
                    if self.opts.demo
                        && ui
                            .button(t!("sources.tour"))
                            .on_hover_text(t!("sources.tour.tip"))
                            .clicked()
                    {
                        self.tour = Some(Tour::default());
                    }
                });
                ui.separator();
                for (i, isl) in self.islands.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let state = if isl.hw.is_some() {
                            t!("sources.machine")
                        } else if let Some(e) = &isl.status.error {
                            match isl.from_cache {
                                Some(t) => t!(
                                    "sources.unreadable_cached",
                                    reason = shown_reason(e),
                                    time = preview::time_local(t)
                                ),
                                None => t!("sources.unreadable", reason = shown_reason(e)),
                            }
                        } else if isl.from_cache.is_some() {
                            t!("sources.cached", found = isl.status.entries)
                        } else if isl.status.done {
                            let mut s = t!(
                                "sources.done",
                                entries = entries_n(isl.tree.len() as u64),
                                seconds = format!("{:.1}", isl.status.seconds)
                            );
                            if let Some(n) = &isl.status.note {
                                s.push_str(&format!(" ({n})"));
                            }
                            s
                        } else {
                            t!("sources.walking", found = isl.status.entries)
                        };
                        ui.label(RichText::new(shown_title(isl)).monospace());
                        ui.label(RichText::new(state).color(t.muted));
                        let local = matches!(
                            isl.source,
                            IslandSource::Local { .. } | IslandSource::Synthetic { .. }
                        );
                        if isl.hw.is_none() {
                            if isl.walker.is_some() && !isl.status.done {
                                if ui
                                    .small_button(t!("sources.stop"))
                                    .on_hover_text(t!("sources.stop.tip"))
                                    .clicked()
                                {
                                    stop = Some(i);
                                }
                            } else if ui.small_button(t!("sources.walk_again")).clicked() {
                                rescan = Some(i);
                            }
                        }
                        if local
                            && ui
                                .small_button(t!("sources.remove"))
                                .on_hover_text(t!("sources.remove.tip"))
                                .clicked()
                        {
                            remove = Some(i);
                        }
                    });
                }
                ui.horizontal(|ui| {
                    ui.label(t!("sources.add"));
                    let field = ui.add(
                        egui::TextEdit::singleline(&mut self.add_source_text)
                            .hint_text(t!("sources.add.hint"))
                            .desired_width(220.0),
                    );
                    let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                    if (ui.button(t!("sources.add.button")).clicked() || enter)
                        && !self.add_source_text.trim().is_empty()
                    {
                        add = Some(self.add_source_text.trim().to_string());
                    }
                });
                ui.separator();
                ui.label(RichText::new("axross").strong());
                // the program (Open in axross, its connection manager)
                ui.label(match &self.axross {
                    Axross::Ready(p) => t!(
                        "sources.axross.ready",
                        path = shown_path(p.as_os_str()),
                        version = AXROSS_VERSION
                    ),
                    Axross::TooOld(p) => t!(
                        "sources.axross.too_old",
                        path = shown_path(p.as_os_str()),
                        version = AXROSS_VERSION
                    ),
                    Axross::Missing => t!("sources.axross.missing", version = AXROSS_VERSION),
                    Axross::Looking => t!("sources.axross.looking"),
                });
                match &self.mcp {
                    McpState::Off => {
                        ui.label(t!("sources.mcp.off"));
                    }
                    McpState::Looking => {
                        ui.label(t!("sources.mcp.looking"));
                    }
                    McpState::NotFound => {
                        ui.label(t!("sources.mcp.not_found"));
                        ui.label(
                            RichText::new(t!("sources.mcp.install", version = AXROSS_VERSION))
                                .color(t.muted),
                        );
                        ui.hyperlink_to(
                            "github.com/c0decave/axross",
                            "https://github.com/c0decave/axross",
                        );
                    }
                    McpState::Failed(e) => {
                        // (our own words are made now: the language may have
                        // changed since the server ended)
                        let said = match self.server_end {
                            Some(end) => end.words(),
                            None => t!("sources.mcp.not_started", reason = shown_reason(e)),
                        };
                        ui.label(RichText::new(said).color(t.warn));
                        if ui.button(t!("sources.try_again")).clicked() {
                            reconnect = true;
                        }
                    }
                    McpState::Connected {
                        label,
                        command,
                        client,
                        systems,
                    } => {
                        let label = if crate::anon::on() {
                            t!("settings.mcp.hidden_anonymous")
                        } else {
                            label.clone()
                        };
                        ui.label(t!(
                            "sources.mcp.server",
                            label = label,
                            name = client.server.clone(),
                            version = client.version.clone(),
                            tools = client.tools.len() as u64
                        ));
                        // (the command names the machine's folders: anonymous, not shown)
                        let command = if crate::anon::on() {
                            t!("settings.mcp.hidden_anonymous")
                        } else {
                            command.clone()
                        };
                        ui.label(
                            RichText::new(t!("sources.mcp.started_as", command = command))
                                .monospace()
                                .size(11.0)
                                .color(t.muted),
                        );
                        match systems {
                            Err(e) => {
                                ui.label(
                                    RichText::new(t!(
                                        "sources.mcp.no_connections",
                                        reason = shown_reason(e)
                                    ))
                                    .color(t.warn),
                                );
                            }
                            Ok(sys) => {
                                ui.label(
                                    RichText::new(t!(
                                        "sources.mcp.connections",
                                        profiles = sys.profiles.len() as u64,
                                        protocols = sys.protocols.len() as u64
                                    ))
                                    .color(t.muted),
                                );
                                // (only the rows in sight are laid out: thousands
                                // of systems cost no more than a few)
                                let row_h = 22.0;
                                egui::ScrollArea::vertical()
                                    .id_salt("src-system-rows")
                                    .max_height(row_h * 12.0)
                                    .auto_shrink([false, true])
                                    .show_rows(ui, row_h, sys.profiles.len(), |ui, range| {
                                        for p in &sys.profiles[range] {
                                            ui.horizontal(|ui| {
                                                ui.set_height(row_h - 4.0);
                                                let fam = crate::systems::Family::of(&p.protocol);
                                                let [r, g, b] = fam.color();
                                                ui.label(
                                                    RichText::new(fam.sign())
                                                        .monospace()
                                                        .color(Color32::from_rgb(r, g, b)),
                                                );
                                                ui.label(
                                                    RichText::new(shown_text(
                                                        &p.name, "system", 120,
                                                    ))
                                                    .monospace(),
                                                );
                                                if ui.small_button(t!("sources.teleport")).clicked()
                                                {
                                                    open_profile =
                                                        Some((client.clone(), p.name.clone()));
                                                }
                                            });
                                        }
                                    });
                            }
                        }
                    }
                }
            });
        // (its close button: on the window's one clock)
        if !open {
            self.ask_window(overlay::Win::Sources, false);
        }
        if reconnect {
            self.try_again_mcp();
        }
        if start_demo {
            self.start_demo();
        }
        if let Some(i) = stop {
            self.stop_walk(i);
        }
        if let Some(i) = remove {
            let title = shown_title(&self.islands[i]);
            self.remove_island(i);
            self.toast(t!("toast.island_removed", title = title));
        }
        if let Some(text) = add {
            self.request_source(&text);
        }
        if let Some(i) = rescan {
            let all = mounts::system_mounts();
            let skip = match &self.islands[i].source {
                IslandSource::Local { root, .. } if self.opts.paths.is_empty() => {
                    mounts::nested_below(&all, root)
                }
                _ => Vec::new(),
            };
            self.start_walk(i, &skip);
        }
        if let Some((_, name)) = open_profile {
            self.teleport_system(&name, Vec::new());
        }
    }

    fn settings_window(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            self.settings_shown = false;
            return;
        }
        if !self.settings_shown {
            self.settings_shown = true;
            self.measure_cache();
        }
        let mut open = true;
        let t = self.theme;
        let before = self.settings.clone();
        let mut mode =
            UpdateMode::from_key(&self.settings.update_mode).unwrap_or(UpdateMode::Notify);
        let mut clear_cache = false;
        let mut ask_vivid = None;
        let mut language = self.settings.language.clone();
        let width = 400.0_f32.min(ctx.content_rect().width() - 24.0);
        egui::Window::new(t!("settings.title"))
            .id(egui::Id::unique("afm-win-settings"))
            .open(&mut open)
            .default_pos(self.right_of_bar(width, 24.0))
            .constrain_to(self.view_area())
            .default_width(width)
            .default_height(self.tall(ctx))
            .max_height(ctx.content_rect().height() - 80.0)
            .vscroll(true)
            .show(ctx, |ui| {
                let s = &mut self.settings;
                ui.label(RichText::new(t!("settings.access")).strong());
                ui.add_enabled(
                    false,
                    egui::Checkbox::new(&mut true.clone(), t!("settings.read_only")),
                );
                ui.label(RichText::new(t!("settings.read_only.later")).color(t.muted));
                ui.checkbox(&mut s.ask_mode_before_flight, t!("settings.ask_mode"));
                ui.separator();
                ui.label(RichText::new(t!("settings.opening")).strong());
                if s.open_types.is_empty() {
                    ui.label(RichText::new(t!("settings.opening.ask_unknown")).color(t.muted));
                } else {
                    let list: Vec<String> = s.open_types.iter().map(|e| format!(".{e}")).collect();
                    ui.label(t!("settings.opening.without_asking", list = list.join(" ")));
                    if ui.button(t!("settings.opening.ask_again")).clicked() {
                        s.open_types.clear();
                    }
                }
                ui.label(RichText::new(t!("settings.opening.always_asked")).color(t.muted));
                ui.separator();
                ui.label(RichText::new(t!("settings.islands")).strong());
                ui.checkbox(&mut s.show_pseudo_mounts, t!("settings.islands.pseudo"));
                ui.checkbox(&mut s.show_bind_mounts, t!("settings.islands.bind"));
                ui.checkbox(&mut s.hardware_island, t!("settings.islands.hardware"));
                ui.checkbox(&mut s.system_islands, t!("settings.islands.system_trees"));
                ui.checkbox(
                    &mut s.size_by_allocated,
                    t!("settings.islands.by_allocated"),
                );
                ui.horizontal_wrapped(|ui| {
                    ui.label(t!("settings.heights"));
                    for m in crate::layout::SizeMode::ALL {
                        ui.radio_value(&mut s.size_mode, m.key().to_string(), m.label())
                            .on_hover_text(size_mode_words(m));
                    }
                });
                ui.checkbox(&mut s.size_per_island, t!("settings.per_island"));
                ui.horizontal_wrapped(|ui| {
                    ui.label(t!("settings.colours"));
                    for m in [city::ColorMode::Type, city::ColorMode::Access] {
                        ui.radio_value(&mut s.color_mode, m.key().to_string(), m.label());
                    }
                });
                ui.checkbox(&mut s.mcp.enabled, t!("settings.mcp.look"));
                ui.checkbox(&mut s.mcp.allow_uvx_download, t!("settings.mcp.uvx"));
                ui.horizontal(|ui| {
                    ui.label(t!("settings.mcp.command"));
                    // (it names the machine's folders: anonymous, not
                    // shown nor edited)
                    if crate::anon::on() {
                        ui.label(
                            RichText::new(if s.mcp.command.is_empty() {
                                t!("settings.mcp.found_by_itself")
                            } else {
                                t!("settings.mcp.hidden_anonymous")
                            })
                            .color(t.muted),
                        );
                        return;
                    }
                    let mut cmd = s.mcp.command.join(" ");
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut cmd)
                                .hint_text(t!("settings.mcp.found_by_itself"))
                                .desired_width(200.0),
                        )
                        .changed()
                    {
                        // (split on spaces: each part one argument, no shell)
                        s.mcp.command = cmd.split_whitespace().map(String::from).collect();
                    }
                });
                ui.separator();
                ui.label(RichText::new(t!("settings.cache")).strong());
                ui.label(RichText::new(t!("settings.cache.what")).color(t.muted));
                ui.checkbox(&mut s.cache_sensitive, t!("settings.cache.sensitive"));
                ui.add(
                    egui::Slider::new(&mut s.cache_max_mb, 16..=8192)
                        .logarithmic(true)
                        .text(t!("settings.cache.mib")),
                );
                ui.add(
                    egui::Slider::new(&mut s.cache_max_days, 1..=365)
                        .text(t!("settings.cache.days")),
                );
                ui.horizontal_wrapped(|ui| {
                    if let Some((bytes, files)) = self.cache_usage {
                        ui.label(
                            RichText::new(t!(
                                "settings.cache.now",
                                size = hw::human_bytes(bytes),
                                files = files_n(files as u64)
                            ))
                            .color(t.muted),
                        );
                    }
                    if ui.button(t!("settings.cache.clear")).clicked() {
                        clear_cache = true;
                    }
                });
                ui.separator();
                ui.label(RichText::new(t!("settings.look")).strong());
                ui.horizontal(|ui| {
                    ui.label(t!("settings.design"));
                    egui::ComboBox::from_id_salt("theme")
                        .selected_text(theme::find(&s.theme).name)
                        .show_ui(ui, |ui| {
                            for th in &theme::THEMES {
                                ui.selectable_value(&mut s.theme, th.key.to_string(), th.name)
                                    .on_hover_text(th.words());
                            }
                        });
                });
                ui.label(RichText::new(theme::find(&s.theme).words()).color(t.muted));
                ui.checkbox(&mut s.labels, t!("settings.labels"));
                ui.checkbox(&mut s.rain, t!("settings.rain"));
                ui.checkbox(&mut s.bloom, t!("settings.bloom"));
                ui.checkbox(&mut s.scanlines, t!("settings.scanlines"));
                ui.checkbox(&mut s.msaa, t!("settings.msaa"));
                ui.checkbox(&mut s.low_detail, t!("settings.low_detail"));
                ui.add(egui::Slider::new(&mut s.idle_fps, 0..=30).text(t!("settings.idle_fps")));
                ui.checkbox(&mut s.reduce_motion, t!("settings.reduce_motion"));
                // (on only through its warning; Reduce motion wins)
                let mut vivid = s.vivid_motion;
                if ui
                    .add_enabled(
                        !s.reduce_motion,
                        egui::Checkbox::new(&mut vivid, t!("settings.vivid")),
                    )
                    .changed()
                {
                    ask_vivid = Some(vivid);
                }
                ui.horizontal(|ui| {
                    ui.label(t!("settings.gpu"));
                    let current = crate::gpu::Preference::from_key(&s.gpu);
                    egui::ComboBox::from_id_salt("gpu")
                        .selected_text(current.label())
                        .show_ui(ui, |ui| {
                            for p in [
                                crate::gpu::Preference::Auto,
                                crate::gpu::Preference::HighPerformance,
                                crate::gpu::Preference::LowPower,
                            ] {
                                ui.selectable_value(&mut s.gpu, p.key().to_string(), p.label());
                            }
                        });
                });
                ui.label(RichText::new(t!("settings.gpu.at_start")).color(t.muted));
                ui.separator();
                ui.label(RichText::new(t!("settings.anonymous")).strong());
                ui.horizontal(|ui| {
                    ui.radio_value(
                        &mut s.anonymous_style,
                        "replace".to_string(),
                        t!("settings.anonymous.replace"),
                    );
                    ui.radio_value(
                        &mut s.anonymous_style,
                        "hide".to_string(),
                        t!("settings.anonymous.hide"),
                    );
                });
                ui.checkbox(&mut s.anonymous_at_start, t!("settings.anonymous.at_start"));
                let mut pinned = s.anonymous_seed.is_some();
                if ui
                    .checkbox(&mut pinned, t!("settings.anonymous.pinned"))
                    .on_hover_text(t!("settings.anonymous.pinned.tip"))
                    .changed()
                {
                    // (64 random bits, never the clock: a guessable seed
                    // would let one known name give the key away - none
                    // drawn, none pinned)
                    s.anonymous_seed = if pinned {
                        crate::anon::random_seed()
                    } else {
                        None
                    };
                }
                ui.label(RichText::new(t!("settings.anonymous.note")).color(t.muted));
                ui.separator();
                ui.label(RichText::new(t!("settings.flight")).strong());
                ui.add(
                    egui::Slider::new(&mut s.mouse_sensitivity, 0.1..=5.0)
                        .text(t!("settings.mouse")),
                );
                ui.checkbox(&mut s.invert_y, t!("settings.invert_y"));
                ui.separator();
                ui.label(RichText::new(t!("settings.language")).strong());
                ui.horizontal_wrapped(|ui| {
                    ui.radio_value(
                        &mut language,
                        "auto".to_string(),
                        t!("settings.language.system"),
                    );
                    for l in crate::i18n::Lang::ALL {
                        ui.radio_value(&mut language, l.code().to_string(), l.native_name());
                    }
                });
                // (the update check stays the window's: not in a headset)
                if !self.opts.headset {
                    ui.separator();
                    ui.label(RichText::new(t!("settings.updates")).strong());
                    let mut always = s.update_consent == "always";
                    if crate::update_ui::mode_choice(ui, &mut mode, &mut always) {
                        s.update_consent = consent_key(always).into();
                    }
                    if ui.button(t!("settings.updates.check")).clicked() {
                        self.updater.open = true;
                    }
                }
            });
        self.settings.update_mode = mode.key().to_string();
        if language != self.settings.language {
            // (every text is looked up as it is drawn: the window is in the
            // new language at the next frame)
            self.settings.language = language;
            // (`--lang` and `AXROSS_LANG` still decide this run)
            crate::i18n::choose(Some(&self.settings.language));
            ctx.request_repaint();
        }
        // (its close button: on the window's one clock)
        if !open {
            self.ask_window(overlay::Win::Settings, false);
        }
        if clear_cache {
            self.prune_cache(true);
        }
        self.settings_changed(before);
        if let Some(on) = ask_vivid {
            self.ask_vivid(on);
        }
    }

    /// What the Settings window changed (the settings `before` it): the
    /// heights, the scales, the sizes, the design and the colours through
    /// the ways the legend and the keys take - on the look's clock, at once
    /// in a headset (review 12, H-2) - the rest taken and saved.
    pub fn settings_changed(&mut self, before: Settings) {
        // (the heights, the scales and the sizes as the legend and the keys
        // change them: on the look's clock, at once in a headset - from the
        // old values; review 12, H-2)
        if self.settings.size_mode != before.size_mode {
            let m = self.size_mode();
            self.settings.size_mode = before.size_mode.clone();
            self.set_size_mode(m);
        }
        if self.settings.size_per_island != before.size_per_island {
            let on = self.settings.size_per_island;
            self.settings.size_per_island = before.size_per_island;
            self.set_size_per_island(on);
        }
        if self.settings.size_by_allocated != before.size_by_allocated {
            let on = self.settings.size_by_allocated;
            self.settings.size_by_allocated = before.size_by_allocated;
            self.set_size_by_allocated(on);
        }
        if self.settings.theme != before.theme {
            // (set_design changes it in its turn: from the old one)
            let key = theme::find(&self.settings.theme).key;
            self.settings.theme = before.theme.clone();
            self.set_design(key);
        }
        if self.settings.color_mode != before.color_mode {
            // (set_color_mode asks for the new colours: from the old mode)
            let m = self.color_mode();
            self.settings.color_mode = before.color_mode.clone();
            self.set_color_mode(m);
        }
        if self.settings != before {
            if crate::anon::on()
                && (self.settings.anonymous_style != before.anonymous_style
                    || self.settings.anonymous_seed != before.anonymous_seed)
            {
                // (another style or key: the names shown made again)
                let style = crate::anon::Style::parse(&self.settings.anonymous_style)
                    .unwrap_or(crate::anon::Style::Replace);
                crate::anon::set(style, self.settings.anonymous_seed);
                self.systems_version += 1;
                self.tp_cache.stamp = None;
            }
            self.camera.sensitivity = self.settings.mouse_sensitivity;
            self.camera.invert_y = self.settings.invert_y;
            self.world_version += 1;
            let _ = self.save_settings();
        }
    }

    fn help_window(&mut self, ctx: &egui::Context) {
        if !self.help_open {
            return;
        }
        let mut open = true;
        let adapter = self.render_stats.as_ref().and_then(|s| {
            s.lock()
                .ok()
                .map(|s| (shown_adapter_hiding(&s.adapter, self.opts.demo), s.software))
        });
        let width = 440.0_f32.min(ctx.content_rect().width() - 24.0);
        egui::Window::new(t!("help.title"))
            .id(egui::Id::unique("afm-win-help"))
            .open(&mut open)
            .default_pos(Pos2::new(
                (self.view_rect.center().x - width * 0.5).max(self.view_rect.left() + 8.0),
                self.view_rect.top() + 8.0,
            ))
            .constrain_to(self.below_bar_rect(ctx))
            .default_width(width)
            .default_height(self.tall(ctx))
            .max_height(ctx.content_rect().height() - 80.0)
            .vscroll(true)
            .show(ctx, |ui| {
                ui.label(RichText::new(key_hint()).color(self.theme.strong));
                ui.separator();
                egui::Grid::new("help").num_columns(2).show(ui, |ui| {
                    if let Some((a, soft)) = &adapter {
                        ui.label(RichText::new(t!("help.drawn_by")).color(self.theme.muted));
                        ui.label(if *soft {
                            t!("help.software", adapter = a.clone())
                        } else {
                            a.clone()
                        });
                        ui.end_row();
                        // (this machine's GPUs: not in the demo, shown to
                        // others)
                        let demo = self.opts.demo;
                        if let Some(note) = crate::offload::shown_note().filter(|_| !demo) {
                            ui.label("");
                            ui.label(RichText::new(note).color(self.theme.muted));
                            ui.end_row();
                        }
                        if let Some(hint) = crate::gpu::backend_hint().filter(|_| !demo) {
                            ui.label("");
                            ui.label(RichText::new(hint).color(self.theme.warn));
                            ui.end_row();
                        }
                    }
                    for (k, v) in key_help() {
                        ui.label(RichText::new(k).monospace().color(self.theme.accent));
                        ui.label(v);
                        ui.end_row();
                    }
                });
            });
        // (its close button: on the window's one clock)
        if !open {
            self.ask_window(overlay::Win::Help, false);
        }
    }

    fn ask_mode_window(&mut self, ctx: &egui::Context) {
        if !self.ask_mode_open {
            return;
        }
        egui::Modal::new(egui::Id::unique("afm-ask-mode")).show(ctx, |ui| {
            ui.label(RichText::new(t!("askmode.title")).strong().size(16.0));
            ui.add_space(6.0);
            if ui.button(t!("askmode.read_only")).clicked() {
                self.ask_mode_open = false;
            }
            ui.add_enabled(false, egui::Button::new(t!("askmode.read_write")))
                .on_disabled_hover_text(t!("askmode.read_write.tip"));
            ui.label(RichText::new(t!("askmode.note")).color(self.theme.muted));
        });
    }

    /// Everything a frame does but the drawing of the panels (tests call
    /// it to let the walks and layouts come in).
    pub fn settle(&mut self, timeout: Duration) -> bool {
        let start = Instant::now();
        while start.elapsed() < timeout {
            self.pump(Duration::from_millis(50));
            let walking = self
                .islands
                .iter()
                .any(|i| !i.status.done && i.hw.is_none());
            let laying = self.islands.iter().any(|i| i.dirty || i.layout_pending);
            let cached = self
                .islands
                .iter()
                .any(|i| i.fresh.is_some() || !i.deferred.is_empty());
            // (islands still being placed: their instances on the way)
            let placing = self.islands.iter().any(|i| {
                i.city
                    .as_ref()
                    .is_some_and(|c| !c.shown || c.target.is_some_and(|t| t != c.offset))
            });
            if !self.starting
                && !walking
                && !laying
                && !cached
                && !placing
                && self.islands.iter().all(|i| i.city.is_some())
            {
                return true;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        false
    }

    /// The search runs to its end (tests).
    pub fn finish_search(&mut self) {
        while self.search.as_ref().is_some_and(|s| !s.done) {
            self.step_search(Duration::from_millis(50));
        }
    }

    /// Shows the preview that came, in its turn: on the window's one clock
    /// ([`overlay::UI_GAP`]), cross-faded (once a frame, and when one
    /// comes) - stepping through search hits or clicking from file to file
    /// as fast as one can is no flashing picture.
    pub(super) fn show_waiting_preview(&mut self) {
        let Some((island, node, _)) = &self.preview_waiting else {
            return;
        };
        if !self.ui_change_due() {
            self.egui_ctx
                .request_repaint_after(Duration::from_millis(30));
            return;
        }
        let (island, node) = (*island, *node);
        let Some((_, _, p)) = self.preview_waiting.take() else {
            return;
        };
        if let Some(v) = self.preview.as_mut()
            && v.island == island
            && v.node == node
        {
            v.loading = false;
            v.preview = Some(*p);
            v.of = Some((island, node));
            v.texture = None;
            self.cross_fade();
        }
    }

    /// Waits until no preview or view is being read (`timeout` at most) -
    /// [`StartOptions::settle_reads`].
    fn settle_reads(&mut self, timeout: Duration) {
        let start = Instant::now();
        let reading = |a: &App| {
            a.preview
                .as_ref()
                .is_some_and(|p| p.loading && a.preview_waiting.is_none())
                || a.viewer.as_ref().is_some_and(|v| v.view.is_none())
        };
        while reading(self) && start.elapsed() < timeout {
            self.pump(Duration::from_millis(2));
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Waits for the chosen file's preview (tests).
    pub fn wait_preview(&mut self, timeout: Duration) -> bool {
        let start = Instant::now();
        while start.elapsed() < timeout {
            self.pump(Duration::from_millis(5));
            // (no frames drawn here: its turn now)
            if self.preview_waiting.is_some() {
                self.ui_fade_at = f32::MIN;
                self.show_waiting_preview();
            }
            if self.preview.as_ref().is_some_and(|p| !p.loading) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        false
    }
}

/// The least time between two teleports (seconds): fewer than one and a
/// half a second, well inside the three flashes a second the rule allows.
const TELEPORT_GAP: f32 = 0.7;

/// Search hits with a pillar of light over them (the rest: N, teleport).
const PILLARS: usize = 400;

/// `--debug-lod`'s counts over the last second.
#[derive(Clone, Debug, Default)]
struct LodDebug {
    since: Option<Instant>,
    changes: usize,
    selects: usize,
    per_sec: f32,
    selects_per_sec: f32,
    knob: f32,
    last: String,
}

fn v4(c: [f32; 3], w: f32) -> [f32; 4] {
    [c[0], c[1], c[2], w]
}

/// A change of look (the B and P keys, the legend, Settings).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LookChange {
    Size(crate::layout::SizeMode),
    /// Each island its own scale (true), or one for all.
    OwnScale(bool),
    /// Sizes by the space taken on the disk (true), or by length.
    Allocated(bool),
    Color(city::ColorMode),
    /// Another design (its key).
    Design(&'static str),
}

/// How long a change of design takes: the old and the new drawn and
/// mixed, the buildings' colours morphing as a change of colours does.
pub const DESIGN_SECONDS: f32 = city::MORPH_SECONDS;

/// The least time between two changes of look (seconds).
pub const LOOK_GAP: f32 = 0.5;

/// What a click on the legend asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LegendAct {
    NextSize,
    NextColor,
    Find(&'static str),
}

/// A scale in words: "10 m = 1.2 GB · tallest 12 GB".
pub fn scale_text(mode: crate::layout::SizeMode, s: crate::layout::Scale) -> String {
    match mode {
        crate::layout::SizeMode::True => {
            // (a round height near a tenth of the tallest)
            let m = nice_metres(s.height * 0.1);
            t!(
                "legend.scale.true",
                metres = fmt_metres(m),
                bytes = hw::human_bytes(s.bytes_at(m) as u64),
                tallest = hw::human_bytes(s.max_bytes as u64)
            )
        }
        _ => t!(
            "legend.scale.tenfold",
            tallest = hw::human_bytes(s.max_bytes as u64)
        ),
    }
}

/// How much a detail repeating every `feature` pixels, moving `ps`
/// pixels a second, gives way (as the city's shader's `flips`): from one
/// and a half of them passing a point a second to all from three and a
/// half (seven transitions: past the flash rule's six).
pub fn flips(ps: f32, feature: f32) -> f32 {
    let t = ((ps / feature.max(0.5) - 1.5) / 2.0).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A round height (1, 2 or 5 times a power of ten) near `m` metres.
pub fn nice_metres(m: f32) -> f32 {
    if m.is_nan() || m <= 0.0 || !m.is_finite() {
        return 1.0;
    }
    let p = 10f32.powf(m.log10().floor());
    let f = m / p;
    let k = if f < 1.5 {
        1.0
    } else if f < 3.5 {
        2.0
    } else if f < 7.5 {
        5.0
    } else {
        10.0
    };
    k * p
}

fn fmt_metres(m: f32) -> String {
    if m >= 1000.0 {
        format!("{:.0} km", m / 1000.0)
    } else if m >= 1.0 {
        format!("{m:.0} m")
    } else {
        format!("{m:.2} m")
    }
}

const LEGEND_LINE: f32 = 15.0;
const LEGEND_COL: f32 = 92.0;

/// Where the legend goes in the view `rect` and in how many columns (two
/// where the view is low); None where there is no room for it.
/// The machine's legend: what its parts' colours are.
fn hardware_legend() -> [(crate::tree::FileType, String); 8] {
    [
        (crate::tree::FileType::Code, t!("legend.hw.cores")),
        (crate::tree::FileType::Data, t!("legend.hw.modules")),
        (crate::tree::FileType::Document, t!("legend.hw.memory")),
        (crate::tree::FileType::Archive, t!("legend.hw.disks")),
        (crate::tree::FileType::Video, t!("legend.hw.gpu")),
        (crate::tree::FileType::Config, t!("legend.hw.network")),
        (crate::tree::FileType::Audio, t!("legend.hw.usb")),
        (crate::tree::FileType::Binary, t!("legend.hw.board")),
    ]
}

fn legend_geometry(rect: Rect) -> Option<(Rect, usize)> {
    let types = crate::tree::FILE_TYPES.len() - 1;
    let cols = if rect.height() < 520.0 { 2 } else { 1 };
    let per_col = types.div_ceil(cols);
    // (two switch lines on top, up to four lines below the colours)
    let h = LEGEND_LINE * (per_col + 5) as f32 + 26.0;
    let w = (LEGEND_COL * cols as f32).max(176.0) + 16.0;
    let at = Pos2::new(rect.left() + 10.0, rect.bottom() - h - 10.0);
    if at.y < rect.top() + 40.0 || w > rect.width() * 0.5 {
        return None;
    }
    Some((Rect::from_min_size(at, vec2(w, h)), cols))
}

/// How much bigger the machine's island (of side `base`) is drawn beside
/// a city of side `biggest`: a quarter of it, in steps of half again, 1 to 40.
pub fn machine_scale(biggest: f32, base: f32) -> f32 {
    let want = (biggest / 4.0 / base.max(1.0)).clamp(1.0, 40.0);
    if want <= 1.0 {
        return 1.0;
    }
    let steps = (want.ln() / 1.5f32.ln()).round();
    1.5f32.powf(steps).clamp(1.0, 40.0)
}

/// The real path of a node of one of the system's trees (a process's
/// building is `/proc/PID`); None on other islands.
pub fn system_path(isl: &Island, node: NodeId) -> Option<PathBuf> {
    let IslandSource::System { kind, root } = &isl.source else {
        return None;
    };
    let base = root.join(kind.dir());
    if *kind == crate::systree::SysKind::Proc
        && node != 0
        && let Some(n) = isl.tree.get(node)
        && n.parent == 0
        && n.kind == Kind::File
        && let Some(pid) = crate::systree::pid_of(&n.name.to_string_lossy())
    {
        return Some(base.join(pid.to_string()));
    }
    Some(isl.tree.local_path(&base, node))
}

/// The ground colour of a system's island: its family's (the system's
/// own trees: the kernel's indigo).
fn family_tint(source: &IslandSource) -> Option<u32> {
    match source {
        IslandSource::System { .. } => Some(city::pack_color(Color32::from_rgb(0x3a, 0x3a, 0x9a))),
        IslandSource::Mcp { backend, .. } => backend.protocol.as_deref().map(|p| {
            let [r, g, b] = crate::systems::Family::of(p).color();
            city::pack_color(Color32::from_rgb(r, g, b))
        }),
        _ => None,
    }
}

/// The node at `path` below the root (raw names), as far as the tree has
/// it: the deepest node found and how many names are left.
pub fn find_path(tree: &crate::tree::Tree, path: &[Vec<u8>]) -> (NodeId, usize) {
    let mut at: NodeId = 0;
    for (k, name) in path.iter().enumerate() {
        let next = tree.get(at).and_then(|n| {
            n.children
                .iter()
                .copied()
                .find(|&c| crate::tree::os_to_bytes(&tree.nodes[c as usize].name) == *name)
        });
        match next {
            Some(c) => at = c,
            None => return (at, path.len() - k),
        }
    }
    (at, 0)
}

/// A size mode in words (the toast, the legend).
pub fn size_mode_words(m: crate::layout::SizeMode) -> String {
    match m {
        crate::layout::SizeMode::Skyline => t!("settings.size_words.skyline"),
        crate::layout::SizeMode::Log => t!("settings.size_words.log"),
        crate::layout::SizeMode::True => t!("settings.size_words.true"),
    }
}

/// When the next frame is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Repaint {
    /// At once (something moves).
    Now,
    /// After a while (the rain, slowly).
    After(Duration),
    /// Only when something happens (an input, a walk, an answer).
    Idle,
}

/// The idle policy: nothing is drawn while the window is hidden or
/// minimised; when nothing moves only the rain asks for frames (`idle_fps`
/// a second focused, one a second unfocused) - without it, none.
pub fn repaint_policy(
    animating: bool,
    hidden: bool,
    focused: bool,
    rain: bool,
    idle_fps: u32,
) -> Repaint {
    if hidden {
        return Repaint::Idle;
    }
    if animating {
        return if focused {
            Repaint::Now
        } else {
            Repaint::After(Duration::from_millis(100))
        };
    }
    if !rain || idle_fps == 0 {
        return Repaint::Idle;
    }
    let every = Duration::from_secs_f32(1.0 / idle_fps as f32);
    Repaint::After(if focused {
        every
    } else {
        every.max(Duration::from_secs(1))
    })
}

/// axross's state: the program (given or on the PATH), asked whether it
/// opens paths unless the remembered answer is for this very file.
pub fn probe_axross(
    given: Option<PathBuf>,
    known: Option<settings::AxrossProbe>,
) -> (Axross, Option<settings::AxrossProbe>) {
    let Some(path) = given.or_else(open::axross_on_path) else {
        return (Axross::Missing, None);
    };
    let Some((size, mtime)) = open::file_stamp(&path) else {
        return (Axross::Missing, None);
    };
    let key = path.to_string_lossy().into_owned();
    let (opens, manager) = match known {
        Some(k) if k.path == key && k.size == size && k.mtime == mtime => {
            (k.opens_paths, k.connection_manager)
        }
        _ => {
            let help = open::axross_help(&path);
            (
                help.contains("--profile") && help.contains("PATH"),
                help.contains("--connection-manager"),
            )
        }
    };
    let probe = settings::AxrossProbe {
        path: key,
        size,
        mtime,
        opens_paths: opens,
        connection_manager: manager,
    };
    let state = if opens {
        Axross::Ready(path)
    } else {
        Axross::TooOld(path)
    };
    (state, Some(probe))
}

/// The first start's hint, and the Help window's rows (the keys' one
/// table: [`crate::keys`]).
pub use crate::keys::{help as key_help, hint as key_hint};

fn invert(m: &crate::math::Mat4) -> [[f32; 4]; 4] {
    // Gauss-Jordan on the 4 x 4 (column-major in, column-major out)
    let mut a = [[0f64; 8]; 4];
    for (r, row) in a.iter_mut().enumerate() {
        for c in 0..4 {
            row[c] = m.0[c][r] as f64;
        }
        row[4 + r] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4)
            .max_by(|&x, &y| a[x][col].abs().total_cmp(&a[y][col].abs()))
            .unwrap_or(col);
        a.swap(col, pivot);
        let p = a[col][col];
        if p.abs() < 1e-30 {
            return crate::math::Mat4::IDENTITY.0;
        }
        for v in a[col].iter_mut() {
            *v /= p;
        }
        for r in 0..4 {
            if r != col {
                let f = a[r][col];
                for c in 0..8 {
                    a[r][c] -= f * a[col][c];
                }
            }
        }
    }
    let mut out = [[0f32; 4]; 4];
    for (r, row) in a.iter().enumerate() {
        for c in 0..4 {
            out[c][r] = row[4 + c] as f32;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Mat4;

    #[test]
    fn inverts_a_view_projection() {
        let v = Mat4::look_to(
            vec3(1.0, 2.0, 3.0),
            vec3(0.3, -0.5, -1.0).normalized(),
            Vec3::Y,
        );
        let p = Mat4::perspective_reversed_infinite(1.0, 1.5, 0.1);
        let vp = p.mul(&v);
        let inv = Mat4(invert(&vp));
        let id = inv.mul(&vp);
        for (c, col) in id.0.iter().enumerate() {
            for (r, v) in col.iter().enumerate() {
                let want = if c == r { 1.0 } else { 0.0 };
                assert!((v - want).abs() < 1e-3, "{c} {r}: {v}");
            }
        }
    }

    #[test]
    fn an_idle_window_draws_little_or_nothing() {
        let ms = Duration::from_millis;
        // hidden or minimised: nothing, whatever moves
        assert_eq!(repaint_policy(true, true, true, true, 8), Repaint::Idle);
        // moving: every frame (focused), ten a second (not)
        assert_eq!(repaint_policy(true, false, true, true, 8), Repaint::Now);
        assert_eq!(
            repaint_policy(true, false, false, true, 8),
            Repaint::After(ms(100))
        );
        // still: the rain's slow tick, one a second unfocused, none without rain
        assert_eq!(
            repaint_policy(false, false, true, true, 8),
            Repaint::After(ms(125))
        );
        assert_eq!(
            repaint_policy(false, false, false, true, 8),
            Repaint::After(ms(1000))
        );
        assert_eq!(repaint_policy(false, false, true, false, 8), Repaint::Idle);
        assert_eq!(repaint_policy(false, false, true, true, 0), Repaint::Idle);
    }

    #[test]
    fn previews_get_a_fresh_thread_when_the_three_hang() {
        let ms = Duration::from_millis;
        // three under way, fresh: the request waits a moment...
        let three = [ms(100), ms(200), ms(250)];
        assert!(!preview_may_start(&three, ms(0)));
        assert!(!preview_may_start(&three, ms(299)));
        // ...then gets a fourth thread, not five seconds later
        assert!(preview_may_start(&three, PREVIEW_PATIENCE));
        // two under way: at once
        assert!(preview_may_start(&three[..2], ms(0)));
        // hung past the limit: they count no more
        assert!(preview_may_start(&[ms(6000); 3], ms(0)));
        // never more than PREVIEW_ALIVE threads in all
        assert!(!preview_may_start(
            &vec![ms(9000); PREVIEW_ALIVE],
            Duration::from_secs(60)
        ));
    }

    #[test]
    fn the_hover_tip_keeps_off_the_islands_titles() {
        let view = Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0));
        let size = vec2(160.0, 18.0);
        let p = Pos2::new(400.0, 300.0);
        // nothing in the way: below right of the pointer
        assert_eq!(hover_tip_at(p, size, view, &[]), p + vec2(14.0, 10.0));
        // a title (with its failure's reason) below right: elsewhere
        let title = Rect::from_min_size(Pos2::new(395.0, 305.0), vec2(300.0, 40.0));
        let at = hover_tip_at(p, size, view, &[title]);
        let tip = Rect::from_min_size(at - vec2(4.0, 2.0), size);
        assert!(!tip.intersects(title), "{tip:?}");
        // at the window's edge: inside
        let at = hover_tip_at(Pos2::new(790.0, 590.0), size, view, &[]);
        assert!(view.contains_rect(Rect::from_min_size(at - vec2(4.0, 2.0), size)));
    }

    #[test]
    fn a_failed_island_says_why_on_its_own_line() {
        assert_eq!(
            title_text("sftp-box  · failed: no route to host"),
            "sftp-box\nfailed: no route to host"
        );
        assert_eq!(title_text("home  · 1200 …"), "home  · 1200 …");
    }

    #[test]
    fn a_server_that_keeps_ending_is_left_after_a_few_starts() {
        crate::i18n::load(crate::CATALOGS, crate::i18n::Lang::En);
        // (one that lives 1.5 s each time: started five times, ever later,
        // then left - its count is not reset by a start that soon ends)
        let mut count = 0;
        let mut waits = Vec::new();
        loop {
            let (c, wait) = next_restart(count, Some(Duration::from_millis(1500)));
            count = c;
            match wait {
                Some(w) => waits.push(w.as_secs()),
                None => break,
            }
            assert!(waits.len() <= 10, "never given up");
        }
        assert_eq!(waits, [2, 4, 8, 16, 32]);
        assert_eq!(count, SERVER_RESTARTS + 1);
        // one that dies at its start (never came up) is counted the same
        assert_eq!(next_restart(2, None), (3, Some(Duration::from_secs(8))));
        // one that ran a minute and more: the count starts afresh
        assert_eq!(
            next_restart(SERVER_RESTARTS, Some(Duration::from_secs(61))),
            (1, Some(Duration::from_secs(2)))
        );
        assert!(gave_up_server(5).contains("5 times"));
    }

    #[test]
    fn the_view_s_flow_is_eased_and_ignores_jumps() {
        let cam = crate::camera::Camera {
            pos: vec3(0.0, 100.0, 0.0),
            ..Default::default()
        };
        let still = (cam.pos, cam.yaw, cam.pitch);
        assert_eq!(view_flow([0.0; 4], None, &cam, 1.0 / 30.0, false), [0.0; 4]);
        let mut moved = cam.clone();
        moved.pos.z -= 1.0;
        let mut f = [0.0; 4];
        for _ in 0..30 {
            f = view_flow(f, Some(still), &moved, 1.0 / 30.0, false);
        }
        // 30 m/s along -z, eased in
        assert!((f[2] + 30.0).abs() < 1.0 && f[0].abs() < 1e-3, "{f:?}");
        // (a motion is followed within a few frames - the calming of fine
        // detail is there as a dive or a turn starts - and let go slowly)
        let first = view_flow([0.0; 4], Some(still), &moved, 1.0 / 30.0, false);
        assert!(first[2] < -30.0 * 0.4 && first[2] > -30.0, "{first:?}");
        let after = view_flow(f, Some(still), &cam, 1.0 / 30.0, false);
        assert!(after[2] < -30.0 * 0.8, "a stop eased: {after:?}");
        let mut turned = cam.clone();
        turned.yaw += 0.05;
        let t = view_flow([0.0; 4], Some(still), &turned, 1.0 / 30.0, false);
        assert!(t[3] > 0.0);
        // a teleport's jump and a cut are no motion
        let mut jumped = cam.clone();
        jumped.pos.x += 5000.0;
        assert_eq!(view_flow(f, Some(still), &jumped, 1.0 / 30.0, false), f);
        assert_eq!(view_flow(f, Some(still), &moved, 1.0 / 30.0, true), f);
    }

    #[test]
    fn a_fast_view_is_blended_with_its_slow_average_a_slow_one_not() {
        assert_eq!(motion_blend(0.0), 0.0);
        assert_eq!(motion_blend(0.1), 0.0);
        // (Q held: 45 degrees a second, a motion of about 0.37)
        assert!(motion_blend(0.37) > 0.45);
        assert!((motion_blend(1.0) - 0.55).abs() < 1e-6);
        let mut last = 0.0;
        for k in 0..=100 {
            let b = motion_blend(k as f32 / 100.0);
            assert!(b >= last);
            last = b;
        }
    }

    #[test]
    fn the_view_s_motion_rises_at_once_and_settles() {
        let cam = crate::camera::Camera {
            pos: vec3(0.0, 100.0, 0.0),
            ..Default::default()
        };
        let still = (cam.pos, cam.yaw, cam.pitch);
        assert_eq!(
            view_motion(0.0, Some(still), &cam, 100.0, 1.0 / 30.0, false),
            0.0
        );
        // 120 m/s at 100 m: fast
        let mut moved = cam.clone();
        moved.pos.z -= 6.0;
        // (eased: a quarter of a second to come)
        let mut m = 0.0;
        for _ in 0..15 {
            m = view_motion(m, Some(still), &moved, 100.0, 1.0 / 30.0, false);
        }
        assert!(m > 0.8, "{m}");
        let first = view_motion(0.0, Some(still), &moved, 100.0, 1.0 / 30.0, false);
        assert!(first < 0.2, "never at once: {first}");
        // along a wall (19 m/s, things 3 m away): fast too
        let mut along = cam.clone();
        along.pos.z -= 19.0 / 30.0;
        let mut m = 0.0;
        for _ in 0..15 {
            m = view_motion(m, Some(still), &along, 3.0, 1.0 / 30.0, false);
        }
        assert!(m > 0.8, "{m}");
        // a slow turn (10 degrees a second): barely
        let mut turned = cam.clone();
        turned.yaw += 10f32.to_radians() / 30.0;
        assert!(view_motion(0.0, Some(still), &turned, 100.0, 1.0 / 30.0, false) < 0.05);
        // it settles over half a second, not at once
        let after = view_motion(1.0, Some(still), &cam, 100.0, 1.0 / 30.0, false);
        assert!(after > 0.9 && after < 1.0, "{after}");
        // a teleport's jump is no motion
        let mut jumped = cam.clone();
        jumped.pos.x += 5000.0;
        assert_eq!(
            view_motion(0.2, Some(still), &jumped, 100.0, 1.0 / 30.0, false),
            0.2
        );
        assert_eq!(
            view_motion(0.2, Some(still), &moved, 100.0, 1.0 / 30.0, true),
            0.2
        );
    }

    #[test]
    fn a_tilde_is_the_home_folder() {
        let home = std::path::Path::new("/u/me");
        assert_eq!(expand_home("~", Some(home)), PathBuf::from("/u/me"));
        assert_eq!(expand_home("~/x/y", Some(home)), PathBuf::from("/u/me/x/y"));
        assert_eq!(expand_home("/abs", Some(home)), PathBuf::from("/abs"));
        assert_eq!(expand_home("~other", Some(home)), PathBuf::from("~other"));
        assert_eq!(expand_home("~", None), PathBuf::from("~"));
    }

    #[test]
    fn counts_say_one_and_many() {
        crate::i18n::load(crate::CATALOGS, crate::i18n::Lang::En);
        assert_eq!(islands_n(1), "1 island");
        assert_eq!(islands_n(0), "0 islands");
        assert_eq!(entries_n(2), "2 entries");
    }

    #[test]
    fn the_machine_grows_with_the_biggest_city() {
        assert_eq!(machine_scale(0.0, 220.0), 1.0);
        assert_eq!(machine_scale(1000.0, 220.0), 1.0);
        let k = machine_scale(9000.0, 220.0);
        assert!(k > 4.0 && k < 15.0, "{k}");
        // in steps: a little growth changes nothing
        assert_eq!(machine_scale(9000.0, 220.0), machine_scale(9300.0, 220.0));
        assert!(machine_scale(1e9, 220.0) <= 40.0);
    }

    #[test]
    fn the_legend_fits_or_stays_away() {
        let big = Rect::from_min_size(Pos2::ZERO, vec2(1200.0, 800.0));
        let (r, cols) = legend_geometry(big).unwrap();
        assert!(big.contains_rect(r));
        assert_eq!(cols, 1);
        let low = Rect::from_min_size(Pos2::ZERO, vec2(640.0, 380.0));
        if let Some((r, cols)) = legend_geometry(low) {
            assert!(low.contains_rect(r));
            assert_eq!(cols, 2);
        }
        assert!(legend_geometry(Rect::from_min_size(Pos2::ZERO, vec2(200.0, 150.0))).is_none());
    }
}
