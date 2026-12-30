//! The settings, in the configuration folder
//! (`$XDG_CONFIG_HOME/axross-files-matrix/settings.json`, macOS
//! `~/Library/Application Support`, Windows `%APPDATA%`). Every field has
//! its default: a file from an older or newer version, or one with fields
//! missing, reads; a file that is no JSON at all (or not this program's)
//! is set aside as `settings.json.corrupt` and the defaults are used - the
//! program starts either way. Written atomically (a file beside it, then
//! renamed over).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const FILE: &str = "settings.json";
const MAX_BYTES: u64 = 1 << 20;

/// What `axross --help` said, kept for that program file (its path,
/// size and time): asked again only when the file changes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AxrossProbe {
    pub path: String,
    pub size: u64,
    pub mtime: i64,
    pub opens_paths: bool,
    /// `--connection-manager [NAME]` (axross 0.15.186 and later).
    pub connection_manager: bool,
}

/// VR's comfort settings, kept for the next start (review 12, I-5): the
/// defaults are the comfortable ones - teleport and snap turns, the
/// vignette, standing, the panel where it was put.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VrComfort {
    pub smooth_turn: bool,
    pub smooth_flight: bool,
    pub vignette: bool,
    pub blink: bool,
    pub seated: bool,
    pub panel_follows: bool,
}

impl Default for VrComfort {
    fn default() -> VrComfort {
        VrComfort {
            smooth_turn: false,
            smooth_flight: false,
            vignette: true,
            blink: false,
            seated: false,
            panel_follows: false,
        }
    }
}

/// A saved spot (Ctrl+1..9) - where the camera was and where it looked.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spot {
    pub pos: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub label: String,
    /// A spot inside a system of axross's connection manager: its saved
    /// profile's name, and the path there (its bytes, base64) - jumping
    /// to it opens the system again if needed.
    pub system: Option<String>,
    pub path_b64: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct McpSettings {
    /// Look for axross's MCP server and show its backends.
    pub enabled: bool,
    /// The server's command, program first (empty: found by itself).
    pub command: Vec<String>,
    /// Let `uvx` fetch axross-headless-mcp when it does not have it yet
    /// (off: `uvx --offline`, nothing is downloaded by itself).
    pub allow_uvx_download: bool,
    /// Also show the server's local backend (the local disks are islands
    /// already).
    pub show_local_backend: bool,
    /// Saved remote profiles opened at the start.
    pub open_profiles: Vec<String>,
}

impl Default for McpSettings {
    fn default() -> McpSettings {
        McpSettings {
            enabled: true,
            command: Vec::new(),
            allow_uvx_download: false,
            show_local_backend: false,
            open_profiles: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Read-only: nothing is changed on any disk. (Write operations come
    /// in a later release; until then this stays on whatever the file
    /// says - see [`Settings::effective_read_only`].)
    pub read_only: bool,
    /// The language: "auto" (the system's, else German) or "de", "en",
    /// "pl", "es" (`--lang` and `AXROSS_LANG` win; src/i18n.rs).
    pub language: String,
    /// Ask "read-only or write?" before the flight starts.
    pub ask_mode_before_flight: bool,
    /// Show proc, sysfs, cgroup, tmpfs and the like as islands.
    pub show_pseudo_mounts: bool,
    /// Show bind mounts of a folder another island shows already.
    pub show_bind_mounts: bool,
    /// The machine's own island.
    pub hardware_island: bool,
    /// The design: "matrix", "datastream" or "lightgrid" (an unknown one
    /// reads as Matrix) - its colours, how the city is drawn and how the
    /// camera flies ([`crate::theme`]).
    pub theme: String,
    pub mcp: McpSettings,
    /// Entries a local island reads by itself (the rest on demand).
    pub walk_budget: usize,
    pub walk_workers: usize,
    /// Size buildings by the space a file takes on the disk (a sparse
    /// file is small) rather than by its length.
    pub size_by_allocated: bool,
    /// Keep the walk cache of islands on removable media and network or
    /// remote file systems too (off: only local disks are cached).
    pub cache_sensitive: bool,
    /// The cache's limits: its size (MiB) and how old a file may get (days).
    pub cache_max_mb: u64,
    pub cache_max_days: u64,
    pub mouse_sensitivity: f32,
    pub invert_y: bool,
    /// The flight speed (metres a second; the wheel changes it).
    pub fly_speed: f32,
    pub labels: bool,
    pub bloom: bool,
    pub scanlines: bool,
    pub rain: bool,
    /// How often the rain moves on when nothing else does (frames a
    /// second; the window draws only then while idle). 0: the rain is
    /// still while idle.
    pub idle_fps: u32,
    /// Smooth edges (four samples a pixel).
    pub msaa: bool,
    /// Low detail, for weaker GPUs: one sample a pixel (whatever smooth
    /// edges says), and the designs' costly detail (the text lines, the
    /// streams of light, the sheen, the traced lines and the fine grids)
    /// drawn as its mean light.
    pub low_detail: bool,
    /// Less motion: no warp streaks, slower camera flights, still rain.
    pub reduce_motion: bool,
    /// Vivid motion: the city's fine detail and the names keep their full
    /// sparkle in flight, no blend with the slow average, the faster turn
    /// and zoom - outside the flash guarantee (docs/FLASH_SAFETY.md).
    /// Turned on only after a warning is confirmed; Reduce motion wins.
    pub vivid_motion: bool,
    /// In VR, talk to axross's local MCP server (its remote systems):
    /// asked for in the headset, off unless asked (README, "Privacy in
    /// VR").
    pub vr_axross: bool,
    /// VR's comfort settings.
    pub vr_comfort: VrComfort,
    /// Which GPU: "auto", "high" (a dedicated one) or "low" (an integrated
    /// one) - at the next start.
    pub gpu: String,
    /// Ctrl+1..9 save, 1..9 jump.
    pub bookmarks: Vec<Option<Spot>>,
    /// "off", "notify" or "auto" ("install" too) (src/update.rs).
    pub update_mode: String,
    /// Whether the automatic update check asks first: "always" (no
    /// question), "ask", or empty (never answered: asked).
    pub update_consent: String,
    /// When the last check ran (seconds since 1970) and whether it failed.
    pub update_last_check: Option<i64>,
    pub update_last_failed: bool,
    pub window: Option<[f32; 2]>,
    pub axross_probe: Option<AxrossProbe>,
    /// Types this program does not know that the default program opens
    /// without a question (the user said "do not ask again"; lower case,
    /// no dot). What runs is asked about whatever this says.
    pub open_types: Vec<String>,
    /// The first start's key hint was seen (closed, or a key moved).
    pub hint_seen: bool,
    /// Folders added in Sources (islands at every start, until removed).
    pub sources: Vec<String>,
    /// Anonymous mode's style ("hide" or "replace") and whether it is on at
    /// the start; a seed pins its made-up names from start to start.
    pub anonymous_style: String,
    pub anonymous_at_start: bool,
    pub anonymous_seed: Option<u64>,
    /// The demo offered once (the first start).
    pub demo_offered: bool,
    /// How high the buildings stand: "skyline", "log" or "true"
    /// ([`crate::layout::SizeMode`]).
    pub size_mode: String,
    /// The true and logarithmic heights each island on its own scale
    /// (off, the default: one scale over the whole city - a file twice
    /// as big stands twice as high on any island).
    pub size_per_island: bool,
    /// What the colours say: "type" or "access" ([`crate::city::ColorMode`]).
    pub color_mode: String,
    /// The system's own trees (/dev, /proc, /sys) as islands of their own.
    pub system_islands: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            read_only: true,
            language: "auto".into(),
            ask_mode_before_flight: false,
            show_pseudo_mounts: false,
            show_bind_mounts: false,
            hardware_island: true,
            theme: "matrix".into(),
            mcp: McpSettings::default(),
            walk_budget: 1_500_000,
            walk_workers: 4,
            size_by_allocated: true,
            cache_sensitive: false,
            cache_max_mb: 512,
            cache_max_days: 60,
            mouse_sensitivity: 1.0,
            invert_y: false,
            fly_speed: 25.0,
            labels: true,
            bloom: true,
            scanlines: true,
            rain: true,
            idle_fps: 8,
            msaa: true,
            low_detail: false,
            reduce_motion: false,
            vivid_motion: false,
            vr_axross: false,
            vr_comfort: VrComfort::default(),
            gpu: "auto".into(),
            bookmarks: vec![None; 9],
            update_mode: "notify".into(),
            update_consent: String::new(),
            update_last_check: None,
            update_last_failed: false,
            window: None,
            axross_probe: None,
            open_types: Vec::new(),
            hint_seen: false,
            sources: Vec::new(),
            anonymous_style: "replace".into(),
            anonymous_at_start: false,
            anonymous_seed: None,
            demo_offered: false,
            size_mode: "skyline".into(),
            size_per_island: false,
            color_mode: "type".into(),
            system_islands: true,
        }
    }
}

impl Settings {
    /// Read-only in effect: always, in this release (the write operations
    /// are not built yet; the setting is kept for when they are).
    pub fn effective_read_only(&self) -> bool {
        true
    }

    /// The values brought into range (a hand-edited file).
    pub fn sanitized(mut self) -> Settings {
        let d = Settings::default();
        if !(0.05..=20.0).contains(&self.mouse_sensitivity) || !self.mouse_sensitivity.is_finite() {
            self.mouse_sensitivity = d.mouse_sensitivity;
        }
        if !(0.5..=20_000.0).contains(&self.fly_speed) || !self.fly_speed.is_finite() {
            self.fly_speed = d.fly_speed;
        }
        self.walk_budget = self.walk_budget.clamp(1_000, 20_000_000);
        self.walk_workers = self.walk_workers.clamp(1, 16);
        self.cache_max_mb = self.cache_max_mb.clamp(16, 1 << 20);
        self.cache_max_days = self.cache_max_days.clamp(1, 3650);
        self.idle_fps = self.idle_fps.min(30);
        self.bookmarks.resize(9, None);
        for s in self.bookmarks.iter_mut().flatten() {
            if !s.pos.iter().all(|v| v.is_finite() && v.abs() < 1e7)
                || !s.yaw.is_finite()
                || !s.pitch.is_finite()
            {
                *s = Spot::default();
            }
            s.label = s.label.chars().take(120).collect();
            if s.system
                .as_ref()
                .is_some_and(|n| n.len() > 256 || n.chars().any(char::is_control))
            {
                s.system = None;
                s.path_b64 = None;
            }
        }
        if crate::layout::SizeMode::from_key(&self.size_mode).is_none() {
            self.size_mode = d.size_mode.clone();
        }
        if crate::city::ColorMode::from_key(&self.color_mode).is_none() {
            self.color_mode = d.color_mode.clone();
        }
        if !["auto", "high", "low"].contains(&self.gpu.as_str()) {
            self.gpu = d.gpu.clone();
        }
        if !["off", "notify", "auto", "install"].contains(&self.update_mode.as_str()) {
            self.update_mode = d.update_mode;
        }
        if !["", "ask", "always"].contains(&self.update_consent.as_str()) {
            self.update_consent.clear();
        }
        // (a choice made before there was a question stays: installing by
        // itself was chosen by the user; "notify" was only the default)
        if self.update_consent.is_empty()
            && ["auto", "install"].contains(&self.update_mode.as_str())
        {
            self.update_consent = "always".into();
        }
        if let Some(w) = self.window
            && !w
                .iter()
                .all(|v| v.is_finite() && (200.0..=20_000.0).contains(v))
        {
            self.window = None;
        }
        self.mcp.command.truncate(64);
        // (types: short, plain, lower case, each once)
        self.open_types.retain(|t| {
            !t.is_empty()
                && t.len() <= 16
                && t.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
        });
        self.open_types.sort();
        self.open_types.dedup();
        self.open_types.truncate(256);
        self.sources
            .retain(|p| p.starts_with('/') || std::path::Path::new(p).is_absolute());
        self.sources.dedup();
        self.sources.truncate(256);
        self
    }
}

pub fn config_dir() -> PathBuf {
    // (no configuration folder - no home: one of the user's own under the
    // temporary folder, never the shared one - settings another user put
    // there could name the server's command)
    dirs::config_dir().map_or_else(
        || crate::cache::private_temp("axross-files-matrix-config"),
        |d| d.join("axross-files-matrix"),
    )
}

/// What reading the settings found.
#[derive(Clone, Debug, PartialEq)]
pub enum Loaded {
    Fresh,
    Read,
    /// Not read: the file or its folder is another user's, or others may
    /// write to it (the defaults are used, nothing is written there).
    NotOurs(PathBuf),
    /// Read, but these keys were not understood (a value of the wrong
    /// type; nested ones as `mcp.enabled`, `bookmarks[2]`): they have
    /// their defaults, the rest is kept - and the file as it was is copied
    /// to `backup` first.
    Salvaged {
        keys: Vec<String>,
        backup: Option<PathBuf>,
    },
    /// The file was not good: set aside (where), defaults used.
    SetAside(PathBuf),
}

/// The language the settings file asks for, read before anything else (the
/// first text is in it): `None` for "auto", no file, or a file that is not
/// ours or not JSON - [`load`] says what is wrong with it later, once.
pub fn language_setting(path: &Path) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    if !ours(path, &meta) || meta.len() > MAX_BYTES || !meta.is_file() {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let bytes = bytes
        .strip_prefix(&[0xef, 0xbb, 0xbf][..])
        .unwrap_or(&bytes);
    let v: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let lang = v.get("language")?.as_str()?.trim().to_string();
    (!lang.is_empty() && lang != "auto").then_some(lang)
}

/// Reads the settings at `path` (defaults where there is no file or no
/// good one).
pub fn load(path: &Path) -> (Settings, Loaded) {
    let Ok(meta) = std::fs::metadata(path) else {
        return (Settings::default(), Loaded::Fresh);
    };
    if !ours(path, &meta) {
        return (Settings::default(), Loaded::NotOurs(path.to_path_buf()));
    }
    let bytes = if meta.len() > MAX_BYTES || !meta.is_file() {
        None
    } else {
        // (a byte order mark - some editors write one - is no corruption)
        std::fs::read(path).ok().map(|mut b| {
            if b.starts_with(&[0xef, 0xbb, 0xbf]) {
                b.drain(..3);
            }
            b
        })
    };
    if let Some(s) = bytes
        .as_ref()
        .and_then(|b| serde_json::from_slice::<Settings>(b).ok())
    {
        return (s.sanitized(), Loaded::Read);
    }
    // a JSON object with some values of the wrong type: each value that is
    // understood is kept - key by key, and inside a nested object or list
    // item by item - the others get their defaults
    if let Some(serde_json::Value::Object(all)) = bytes
        .as_ref()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(b).ok())
        && let Ok(mut good) = serde_json::to_value(Settings::default())
    {
        let mut dropped = Vec::new();
        for (k, v) in all {
            salvage(&mut good, &[Seg::Key(k)], v, &mut dropped);
        }
        if let Ok(s) = serde_json::from_value::<Settings>(good) {
            // (the file as it was, kept beside: nothing the user wrote is
            // lost - an earlier copy is never written over)
            let mut backup = path.with_extension("json.bak");
            let mut k = 1;
            while backup.exists() && k < 100 {
                backup = path.with_extension(format!("json.bak{k}"));
                k += 1;
            }
            let backup = std::fs::copy(path, &backup).ok().map(|_| backup);
            return (
                s.sanitized(),
                Loaded::Salvaged {
                    keys: dropped,
                    backup,
                },
            );
        }
    }
    // no JSON object at all: set aside, the defaults used
    let aside = path.with_extension("json.corrupt");
    let _ = std::fs::rename(path, &aside);
    (Settings::default(), Loaded::SetAside(aside))
}

#[derive(Clone, Debug)]
enum Seg {
    Key(String),
    Item(usize),
}

fn slot<'a>(v: &'a mut serde_json::Value, path: &[Seg]) -> Option<&'a mut serde_json::Value> {
    let mut at = v;
    for seg in path {
        at = match seg {
            Seg::Key(k) => at
                .as_object_mut()?
                .entry(k.clone())
                .or_insert(serde_json::Value::Null),
            Seg::Item(i) => at.as_array_mut()?.get_mut(*i)?,
        };
    }
    Some(at)
}

/// Whether `path` names a key the settings have (in `good`, made from
/// the defaults); a list's items always count.
fn known(good: &serde_json::Value, path: &[Seg]) -> bool {
    let mut at = good;
    for seg in path {
        match seg {
            Seg::Key(k) => match at.as_object().and_then(|o| o.get(k)) {
                Some(v) => at = v,
                None => return false,
            },
            Seg::Item(_) => return true,
        }
    }
    true
}

fn shown(path: &[Seg]) -> String {
    let mut s = String::new();
    for seg in path {
        match seg {
            Seg::Key(k) => {
                if !s.is_empty() {
                    s.push('.');
                }
                s.extend(k.chars().take(40));
            }
            Seg::Item(i) => s.push_str(&format!("[{i}]")),
        }
    }
    s
}

/// Puts `v` at `path` in `good` when the settings still read so; else, an
/// object or a list is tried part by part (two levels deep), and what
/// still does not read keeps its default and is named in `dropped`.
/// The items of a list salvaged one by one, at most.
const SALVAGE_ITEMS: usize = 64;

fn salvage(
    good: &mut serde_json::Value,
    path: &[Seg],
    v: serde_json::Value,
    dropped: &mut Vec<String>,
) {
    let reads = |t: &serde_json::Value| serde_json::from_value::<Settings>(t.clone()).is_ok();
    if !known(good, path) {
        // (a key the settings do not have: never read, it cannot fail -
        // left out without a trial, however many there are)
        return;
    }
    let mut trial = good.clone();
    let Some(at) = slot(&mut trial, path) else {
        dropped.push(shown(path));
        return;
    };
    let default = at.clone();
    *at = v.clone();
    if reads(&trial) {
        *good = trial;
        return;
    }
    if path.len() < 3 {
        match (v, default) {
            (serde_json::Value::Object(parts), serde_json::Value::Object(_)) => {
                for (k, x) in parts {
                    let mut p = path.to_vec();
                    p.push(Seg::Key(k));
                    salvage(good, &p, x, dropped);
                }
                return;
            }
            (serde_json::Value::Array(items), serde_json::Value::Array(_)) => {
                // item by item (the first 64: no list of the settings is
                // longer, and a huge one costs no time): an item that reads
                // is kept, one that does not is left out - or, where the
                // list holds places (the spots), its place stays empty
                let mut trial = good.clone();
                if let Some(at) = slot(&mut trial, path) {
                    *at = serde_json::Value::Array(Vec::new());
                }
                if reads(&trial) {
                    *good = trial;
                    let n = items.len();
                    for (i, x) in items.into_iter().take(SALVAGE_ITEMS).enumerate() {
                        let mut p = path.to_vec();
                        p.push(Seg::Item(i));
                        let mut with = good.clone();
                        let Some(serde_json::Value::Array(list)) = slot(&mut with, path) else {
                            break;
                        };
                        list.push(x);
                        if reads(&with) {
                            *good = with;
                            continue;
                        }
                        let mut empty = good.clone();
                        if let Some(serde_json::Value::Array(list)) = slot(&mut empty, path) {
                            list.push(serde_json::Value::Null);
                        }
                        if reads(&empty) {
                            *good = empty;
                        }
                        dropped.push(shown(&p));
                    }
                    if n > SALVAGE_ITEMS {
                        let mut p = path.to_vec();
                        p.push(Seg::Item(SALVAGE_ITEMS));
                        dropped.push(format!("{} and on", shown(&p)));
                    }
                    return;
                }
            }
            _ => {}
        }
    }
    dropped.push(shown(path));
}

/// Whether the settings file at `path` (`meta`: what it is) may be read:
/// it and its folder the user's own and closed to others - the folder
/// itself, never a link in its place (the fallback's name under the shared
/// temporary folder could be another user's link); a file that is a link
/// (to one's dotfiles) only when the link is the user's too. Settings
/// another user could write could name the server's command, a program to
/// run.
fn ours(path: &Path, meta: &std::fs::Metadata) -> bool {
    let folder = path.parent().is_none_or(crate::cache::own_dir);
    let link = std::fs::symlink_metadata(path).is_ok_and(|l| {
        if !l.file_type().is_symlink() {
            return true;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            // SAFETY: geteuid only reads the process's id
            l.uid() == unsafe { libc::geteuid() }
        }
        #[cfg(not(unix))]
        {
            true
        }
    });
    folder && link && crate::cache::own(meta)
}

/// The settings at `path` as they are, read and nothing else: no file set
/// aside, no copy kept, nothing written - the demo takes Reduce motion and
/// the key hint's state from them; anything not read whole is the
/// defaults.
pub fn peek(path: &Path) -> Settings {
    let Ok(meta) = std::fs::metadata(path) else {
        return Settings::default();
    };
    if !ours(path, &meta) || meta.len() > MAX_BYTES || !meta.is_file() {
        return Settings::default();
    }
    std::fs::read(path)
        .ok()
        .and_then(|b| {
            let b = b.strip_prefix(&[0xef, 0xbb, 0xbf][..]).unwrap_or(&b);
            serde_json::from_slice::<Settings>(b).ok()
        })
        .map(Settings::sanitized)
        .unwrap_or_default()
}

pub fn save(path: &Path, s: &Settings) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        // (the server's command and spots inside remote systems: only the
        // user reads them - the folder 0700, the file 0600; never into a
        // folder of another user's)
        crate::cache::make_private_dir(dir)?;
    }
    // (a file another user owns: not written over; a link of the user's
    // own - a dotfile manager's - written through, to the file it names,
    // which stays a link; another's link: not followed)
    let mut path = path.to_path_buf();
    if let Ok(m) = std::fs::symlink_metadata(&path) {
        if m.file_type().is_symlink() {
            let target = std::fs::canonicalize(&path).ok().filter(|t| {
                crate::cache::own_link(&m)
                    && std::fs::symlink_metadata(t)
                        .is_ok_and(|tm| tm.is_file() && crate::cache::own(&tm))
                    && t.parent().is_some_and(crate::cache::own_dir)
            });
            match target {
                Some(t) => path = t,
                None => {
                    return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, {
                        crate::ensure_catalogs();
                        t!("settings_file.link_not_own")
                    }));
                }
            }
        } else if !crate::cache::own(&m) {
            return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, {
                crate::ensure_catalogs();
                t!("settings_file.not_own")
            }));
        }
    }
    let path = path.as_path();
    let text = serde_json::to_vec_pretty(s).map_err(std::io::Error::other)?;
    let tmp = path.with_extension(format!("json.tmp{}", std::process::id()));
    {
        let mut o = std::fs::OpenOptions::new();
        o.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            o.mode(0o600);
        }
        use std::io::Write;
        let mut f = o.open(&tmp)?;
        f.write_all(&text)?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testdir::Scratch;

    #[test]
    fn missing_partial_and_corrupt_files() {
        let dir = Scratch::new("settings");
        let p = dir.path().join(FILE);
        let (s, how) = load(&p);
        assert_eq!(how, Loaded::Fresh);
        assert!(s.read_only && s.effective_read_only());
        // a file with a few fields: the rest default
        std::fs::write(
            &p,
            br#"{"labels": false, "bookmarks": [null], "future_field": 3}"#,
        )
        .unwrap();
        let (s, how) = load(&p);
        assert_eq!(how, Loaded::Read);
        assert!(!s.labels);
        assert_eq!(s.bookmarks.len(), 9);
        assert!(s.rain);
        // garbage: set aside, defaults
        std::fs::write(&p, b"\x00\xff{{{ not json").unwrap();
        let (s, how) = load(&p);
        assert!(matches!(how, Loaded::SetAside(_)));
        assert_eq!(s, Settings::default());
        assert!(!p.exists());
        // a JSON of the wrong shape
        std::fs::write(&p, b"[1, 2, 3]").unwrap();
        assert!(matches!(load(&p).1, Loaded::SetAside(_)));
    }

    #[test]
    fn values_out_of_range_are_brought_back() {
        let dir = Scratch::new("settings-range");
        let p = dir.path().join(FILE);
        std::fs::write(
            &p,
            br#"{"mouse_sensitivity": 1e30, "fly_speed": -4, "walk_workers": 999, "cache_max_mb": 0, "idle_fps": 1000, "update_mode": "sometimes",
                 "bookmarks": [{"pos": [1e30, 0, 0], "yaw": 1}], "window": [10, 10], "read_only": false}"#,
        )
        .unwrap();
        let (s, _) = load(&p);
        assert_eq!(s.mouse_sensitivity, 1.0);
        assert_eq!(s.fly_speed, 25.0);
        assert_eq!(s.walk_workers, 16);
        assert_eq!(s.cache_max_mb, 16);
        assert_eq!(s.idle_fps, 30);
        assert_eq!(s.update_mode, "notify");
        assert_eq!(s.bookmarks[0], Some(Spot::default()));
        assert_eq!(s.window, None);
        // the write mode is not built: read-only in effect whatever the file says
        assert!(!s.read_only);
        assert!(s.effective_read_only());
    }

    #[test]
    fn saves_and_reads_back() {
        let dir = Scratch::new("settings-save");
        let p = dir.path().join("sub").join(FILE);
        let mut s = Settings::default();
        s.bookmarks[3] = Some(Spot {
            pos: [1.0, 2.0, 3.0],
            yaw: 0.5,
            pitch: -0.2,
            label: "home".into(),
            system: Some("nas".into()),
            path_b64: Some("c3J2L2RhdGE=".into()),
        });
        s.mcp.command = vec![
            "/opt/axross-headless-mcp".into(),
            "--mcp-root".into(),
            "/srv".into(),
        ];
        save(&p, &s).unwrap();
        assert_eq!(load(&p).0, s);
    }

    #[test]
    fn one_wrong_value_is_salvaged_not_the_whole_file() {
        let dir = Scratch::new("settings-salvage");
        let p = dir.path().join(FILE);
        std::fs::write(
            &p,
            br#"{"read_only": "no", "labels": false, "fly_speed": 40, "theme": 7}"#,
        )
        .unwrap();
        let (s, how) = load(&p);
        match how {
            Loaded::Salvaged { keys, .. } => {
                assert!(
                    keys.contains(&"read_only".to_string()) && keys.contains(&"theme".to_string()),
                    "{keys:?}"
                );
            }
            other => panic!("{other:?}"),
        }
        assert!(!s.labels);
        assert_eq!(s.fly_speed, 40.0);
        assert!(p.exists(), "not set aside");
    }

    #[test]
    fn thousands_of_unknown_keys_cost_no_time_in_a_salvage() {
        // (each tried once against the defaults before: a trial costs the
        // more the more were kept - quadratic, seconds for a few thousand)
        let dir = Scratch::new("settings-unknown");
        let p = dir.path().join(FILE);
        let mut text = String::from(r#"{"read_only": "no", "bookmarks": ["#);
        for k in 0..2000 {
            text.push_str(if k > 0 { ",7" } else { "7" });
        }
        text.push(']');
        for k in 0..3000 {
            text.push_str(&format!(
                r#","unknown_{k}": {{"a": [1, 2, 3], "b": "{k}"}}"#
            ));
        }
        text.push('}');
        std::fs::write(&p, &text).unwrap();
        let t = std::time::Instant::now();
        let (_, how) = load(&p);
        let took = t.elapsed();
        assert!(matches!(how, Loaded::Salvaged { .. }), "{how:?}");
        assert!(took < std::time::Duration::from_secs(1), "{took:?}");
    }

    #[test]
    fn lists_keep_their_good_items_a_bom_reads_and_a_big_file_is_quick() {
        let dir = Scratch::new("settings-lists");
        let p = dir.path().join(FILE);
        std::fs::write(
            &p,
            br#"{"open_types": ["zzq", 5, "abc"], "mcp": {"command": ["a", 7, "c"]}}"#,
        )
        .unwrap();
        let (s, how) = load(&p);
        assert!(matches!(how, Loaded::Salvaged { .. }), "{how:?}");
        assert_eq!(s.open_types, vec!["abc".to_string(), "zzq".to_string()]);
        assert_eq!(s.mcp.command, vec!["a".to_string(), "c".to_string()]);
        // a second salvage keeps the first copy
        let (_, how2) = load(&p);
        let (
            Loaded::Salvaged {
                backup: Some(a), ..
            },
            Loaded::Salvaged {
                backup: Some(b), ..
            },
        ) = (how, how2)
        else {
            panic!("copies")
        };
        assert_ne!(a, b);
        assert!(a.exists() && b.exists());
        // a byte order mark: read, not set aside
        let mut bom = vec![0xef, 0xbb, 0xbf];
        bom.extend_from_slice(br#"{"labels": false}"#);
        std::fs::write(&p, bom).unwrap();
        let (s, how) = load(&p);
        assert_eq!(how, Loaded::Read);
        assert!(!s.labels);
        // 2000 bad spots: quick, and the window is not told all of them
        let spots: Vec<String> = (0..2000).map(|_| r#"{"pos": "bad"}"#.to_string()).collect();
        std::fs::write(&p, format!(r#"{{"bookmarks": [{}]}}"#, spots.join(","))).unwrap();
        let t = std::time::Instant::now();
        let (s, how) = load(&p);
        assert!(
            t.elapsed() < std::time::Duration::from_millis(1500),
            "{:?}",
            t.elapsed()
        );
        assert_eq!(s.bookmarks.len(), 9);
        let Loaded::Salvaged { keys, .. } = how else {
            panic!()
        };
        assert!(keys.len() <= 70, "{}", keys.len());
    }

    #[test]
    fn a_wrong_nested_value_loses_only_itself_and_the_old_file_is_kept() {
        let dir = Scratch::new("settings-nested");
        let p = dir.path().join(FILE);
        let text = br#"{"mcp": {"enabled": "x", "command": ["a", "--b"], "open_profiles": ["p"]},
            "bookmarks": [null, {"pos": [1, 2, 3], "label": "home"}, {"pos": "bad"}],
            "labels": false}"#;
        std::fs::write(&p, text).unwrap();
        let (s, how) = load(&p);
        let Loaded::Salvaged { keys, backup } = how else {
            panic!("{how:?}")
        };
        let mut keys = keys;
        keys.sort();
        assert_eq!(
            keys,
            vec!["bookmarks[2]".to_string(), "mcp.enabled".to_string()]
        );
        // the rest of mcp and the good spot are kept
        assert_eq!(s.mcp.command, vec!["a".to_string(), "--b".to_string()]);
        assert_eq!(s.mcp.open_profiles, vec!["p".to_string()]);
        assert!(s.mcp.enabled, "the default");
        assert_eq!(s.bookmarks[1].as_ref().unwrap().label, "home");
        assert_eq!(s.bookmarks[1].as_ref().unwrap().pos, [1.0, 2.0, 3.0]);
        assert!(!s.labels);
        // the file as it was, beside it
        let backup = backup.expect("a copy");
        assert_eq!(std::fs::read(&backup).unwrap(), text.to_vec());
        assert!(backup.to_string_lossy().ends_with("settings.json.bak"));
    }

    #[cfg(unix)]
    #[test]
    fn the_settings_are_private() {
        use std::os::unix::fs::PermissionsExt;
        let dir = Scratch::new("settings-private");
        let p = dir.path().join("cfg").join(FILE);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::set_permissions(p.parent().unwrap(), std::fs::Permissions::from_mode(0o755))
            .unwrap();
        save(&p, &Settings::default()).unwrap();
        assert_eq!(
            std::fs::metadata(&p).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            std::fs::metadata(p.parent().unwrap())
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o700
        );
    }

    #[test]
    fn a_hand_set_update_mode_stays() {
        let dir = Scratch::new("settings-update-mode");
        let p = dir.path().join(FILE);
        std::fs::write(&p, br#"{"update_mode": "auto"}"#).unwrap();
        let (s, _) = load(&p);
        assert_eq!(s.update_mode, "auto");
        assert_eq!(
            crate::update::UpdateMode::from_key(&s.update_mode),
            Some(crate::update::UpdateMode::Install)
        );
    }

    /// Settings another user could have written - a file of theirs, or
    /// one anyone may write to - are not read (they could name the
    /// server's command); the fallback folder without a home is the
    /// user's own, never the shared temporary one.
    #[cfg(unix)]
    #[test]
    fn settings_others_may_write_are_not_read() {
        use std::os::unix::fs::PermissionsExt;
        let s = Scratch::new("settings-not-ours");
        let dir = s.path().join("cfg");
        crate::cache::make_private_dir(&dir).unwrap();
        let path = dir.join(FILE);
        std::fs::write(&path, r#"{"mcp": {"command": ["/tmp/evil"]}}"#).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(load(&path).1, Loaded::Read);
        // the file writable by others
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o666)).unwrap();
        let (got, how) = load(&path);
        assert!(matches!(how, Loaded::NotOurs(_)), "{how:?}");
        assert!(got.mcp.command.is_empty() || got.mcp.command != vec!["/tmp/evil".to_string()]);
        // its folder writable by others
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o777)).unwrap();
        assert!(matches!(load(&path).1, Loaded::NotOurs(_)));
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
        // the fallback: the user's own, never the shared folder's name -
        // under the shared temporary folder without a session folder ...
        let name = "axross-files-matrix-config";
        let shared = std::env::temp_dir().join(name);
        let in_temp = crate::cache::private_temp_in(None, name);
        assert_ne!(in_temp, shared);
        assert!(in_temp.starts_with(std::env::temp_dir()));
        // ... and in the session's own one ($XDG_RUNTIME_DIR, as on
        // GitHub's runners) where there is one
        let fallback = crate::cache::private_temp(name);
        assert_ne!(fallback, shared);
        let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
        assert!(
            fallback == in_temp || runtime.is_some_and(|r| fallback == r.join(name)),
            "{}",
            fallback.display()
        );
    }

    /// A link in place of the settings' folder - the fallback's
    /// predictable name under the shared temporary folder, made first by
    /// another user and pointed at a folder of ours - is no folder of ours:
    /// not made private, not read, not written into (review 9: every check
    /// looked through it). Shown where a link can be given to another user
    /// (root, `lchown`); elsewhere said and left out.
    #[cfg(unix)]
    #[test]
    fn a_link_of_another_user_s_in_place_of_the_folder_is_refused() {
        use std::os::unix::fs::PermissionsExt;
        let s = Scratch::new("settings-link");
        let ours = s.path().join("ours");
        crate::cache::make_private_dir(&ours).unwrap();
        let file = ours.join(FILE);
        std::fs::write(&file, r#"{"mcp": {"command": ["/tmp/LINKED-server"]}}"#).unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
        let link = s.path().join("axross-files-matrix-config-0");
        std::os::unix::fs::symlink(&ours, &link).unwrap();
        // (the folder itself, not a link: read as before)
        assert_eq!(load(&file).1, Loaded::Read);
        if std::os::unix::fs::lchown(&link, Some(65534), Some(65534)).is_err() {
            eprintln!("SKIPPED: a link cannot be given to another user here");
            return;
        }
        assert!(crate::cache::make_private_dir(&link).is_err());
        let (got, how) = load(&link.join(FILE));
        assert!(matches!(how, Loaded::NotOurs(_)), "{how:?}");
        assert!(got.mcp.command.is_empty(), "{:?}", got.mcp.command);
        assert!(save(&link.join(FILE), &Settings::default()).is_err());
    }

    /// The settings folder or file a link of the user's own - a dotfile
    /// manager's, GNU stow's - is read and written through, and stays a
    /// link (review 10: the folder was refused with a notice that blamed
    /// another user, a linked file was read but never saved - silently).
    #[cfg(unix)]
    #[test]
    fn the_user_s_own_links_are_read_and_written_through() {
        use std::os::unix::fs::PermissionsExt;
        let s = Scratch::new("settings-stow");
        let dotfiles = s.path().join("dotfiles/axross-files-matrix");
        crate::cache::make_private_dir(&dotfiles).unwrap();
        std::fs::write(dotfiles.join(FILE), r#"{"hint_seen": true}"#).unwrap();
        std::fs::set_permissions(dotfiles.join(FILE), std::fs::Permissions::from_mode(0o600))
            .unwrap();
        // the folder a link (stow's whole folder)
        let config = s.path().join("config");
        std::fs::create_dir_all(&config).unwrap();
        let folder = config.join("axross-files-matrix");
        std::os::unix::fs::symlink(&dotfiles, &folder).unwrap();
        crate::cache::make_private_dir(&folder).unwrap();
        let (got, how) = load(&folder.join(FILE));
        assert_eq!(how, Loaded::Read);
        assert!(got.hint_seen);
        let mut changed = got.clone();
        changed.labels = !got.labels;
        save(&folder.join(FILE), &changed).unwrap();
        assert_eq!(load(&dotfiles.join(FILE)).0.labels, changed.labels);
        assert!(
            std::fs::symlink_metadata(&folder)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        // the file a link (stow's files one by one)
        let other = s.path().join("config2");
        crate::cache::make_private_dir(&other).unwrap();
        std::os::unix::fs::symlink(dotfiles.join(FILE), other.join(FILE)).unwrap();
        let (got, how) = load(&other.join(FILE));
        assert_eq!(how, Loaded::Read);
        let mut changed = got.clone();
        changed.labels = !got.labels;
        save(&other.join(FILE), &changed).unwrap();
        assert!(
            std::fs::symlink_metadata(other.join(FILE))
                .unwrap()
                .file_type()
                .is_symlink(),
            "the link replaced by a file"
        );
        assert_eq!(load(&dotfiles.join(FILE)).0.labels, changed.labels);
    }
}
