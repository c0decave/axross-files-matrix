//! The system's own trees as islands of their own kind: `/dev` (the
//! devices), `/proc` (the processes, by memory) and a shallow `/sys`
//! (the kernel's objects) - beside the machine's island, in a ring of
//! their own.
//!
//! Safety is the main work here. What is done, and what never is:
//!
//! - Nothing in them is opened to be read but directories (listed) and,
//!   in `/proc`, a process's `comm` and `statm` (a few bytes each, regular
//!   files the kernel writes on demand). Device nodes, pipes and sockets
//!   are `lstat`ed, never opened: opening `/dev/watchdog` arms the
//!   watchdog, opening a tape rewinds it.
//! - Links are listed, never followed: `/proc/self`, a process's `root`,
//!   `cwd`, `exe` and `fd/`, `/sys`'s web of links - no loops, no escape
//!   into the rest of the disk.
//! - A process is one building (its memory, RSS, is its size); its
//!   `task/`, `fd/`, `map_files/`, `ns/` are not walked. `/sys` is read
//!   three levels deep and no further; no file of it is ever read (some
//!   trigger on read).
//! - The preview ([`preview_rule`]) is off for `/dev` and `/sys`; in
//!   `/proc` a deny list ([`PROC_DENY`]) and, for the rest, at most
//!   [`PROC_PREVIEW_BYTES`] read with a deadline - most of its files say
//!   their size is 0 and some would block or be huge.
//! - Open is refused for all three ([`open_refused`]); no write ever
//!   reaches them ([`write_refused`]: a hard guard for the write mode to
//!   come, whatever its settings say).
//! - macOS has `/dev` and no `/proc` or `/sys`; Windows none of them:
//!   only what exists is shown, nothing made up.

use crate::tree::{Kind, Listing, Me, Perm};
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};

/// Which of the system's trees.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SysKind {
    Dev,
    Proc,
    Sys,
}

impl SysKind {
    pub const ALL: [SysKind; 3] = [SysKind::Dev, SysKind::Proc, SysKind::Sys];

    /// Its folder below the file system's root.
    pub fn dir(self) -> &'static str {
        match self {
            SysKind::Dev => "dev",
            SysKind::Proc => "proc",
            SysKind::Sys => "sys",
        }
    }

    pub fn title(self) -> String {
        crate::ensure_catalogs();
        match self {
            SysKind::Dev => format!("/dev  ({})", t!("systree.title.dev")),
            SysKind::Proc => format!("/proc  ({})", t!("systree.title.proc")),
            SysKind::Sys => format!("/sys  ({})", t!("systree.title.sys")),
        }
    }

    /// How often it is read again (None: once).
    pub fn refresh(self) -> Option<Duration> {
        match self {
            SysKind::Proc => Some(Duration::from_secs(10)),
            SysKind::Dev => Some(Duration::from_secs(60)),
            SysKind::Sys => None,
        }
    }

    /// The ones this system has below `root` (`/`, or a test's fixture):
    /// `/dev` where it is a folder; `/proc` and `/sys` where they hold
    /// what Linux puts in them (no empty folder of another system shown
    /// as if it were one).
    pub fn present(root: &Path) -> Vec<SysKind> {
        let mut out = Vec::new();
        if root.join("dev").is_dir() {
            out.push(SysKind::Dev);
        }
        if root.join("proc/self").symlink_metadata().is_ok() || root.join("proc/1").is_dir() {
            out.push(SysKind::Proc);
        }
        if root.join("sys/class").is_dir() || root.join("sys/devices").is_dir() {
            out.push(SysKind::Sys);
        }
        out
    }
}

/// The most entries one of them holds (the rest: said, not shown).
pub const MAX_ENTRIES: usize = 30_000;
/// How long one reading may take.
pub const MAX_TIME: Duration = Duration::from_secs(4);
/// How deep `/dev` and `/sys` are read.
pub const DEV_DEPTH: usize = 4;
pub const SYS_DEPTH: usize = 3;
/// The size a character device stands for (they have none): a small,
/// even building.
pub const CHAR_SIZE: u64 = 4096;
/// The most read of a `/proc` file for its preview, and how long it may
/// take.
pub const PROC_PREVIEW_BYTES: u64 = 16 * 1024;
pub const PROC_PREVIEW_TIME: Duration = Duration::from_millis(400);

/// `/proc` files never read, even for a preview: the kernel's log (a read
/// takes its lines from others, and waits), the memory images (huge, or
/// a process's memory), the page tables, a process's environment (its
/// secrets), what changes the system when written and blocks when read.
pub const PROC_DENY: &[&str] = &[
    "kmsg",
    "kcore",
    "kallsyms",
    "mem",
    "pagemap",
    "kpagecount",
    "kpageflags",
    "kpagecgroup",
    "kpageidle",
    "environ",
    "sysrq-trigger",
    "syscall",
    "stack",
    "clear_refs",
    "timer_list",
    "sched_debug",
    "auxv",
    "map_files",
    "coredump_filter",
    "oom_adj",
    "oom_score_adj",
    "attr",
    "fd",
    "fdinfo",
    "task",
    "ns",
    "root",
    "cwd",
    "exe",
];

/// One entry of a system tree, in tree order (a parent before its
/// children; `parent` the index of its folder in the list + 1, 0 the
/// root).
#[derive(Clone, Debug)]
pub struct Found {
    pub parent: usize,
    pub name: OsString,
    pub kind: Kind,
    pub size: u64,
    pub mtime: i64,
    pub perm: Perm,
    /// A folder's listing (None: not a folder).
    pub listing: Option<Listing>,
}

/// What a reading found.
#[derive(Clone, Debug, Default)]
pub struct Reading {
    pub found: Vec<Found>,
    /// The root's own listing.
    pub root_listing: Option<Listing>,
    /// Why it stopped short (the limit of entries, the time).
    pub note: Option<String>,
}

fn mtime_of(m: &std::fs::Metadata) -> i64 {
    m.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs() as i64)
}

/// The kind of an entry as `lstat` sees it.
fn kind_of(ft: &std::fs::FileType) -> Kind {
    if ft.is_symlink() {
        Kind::Link
    } else if ft.is_dir() {
        Kind::Dir
    } else if ft.is_file() {
        Kind::File
    } else {
        Kind::Other
    }
}

#[cfg(unix)]
fn is_block(ft: &std::fs::FileType) -> bool {
    use std::os::unix::fs::FileTypeExt;
    ft.is_block_device()
}
#[cfg(not(unix))]
fn is_block(_: &std::fs::FileType) -> bool {
    false
}

/// Reads one of the system's trees below `root` (`/` for this system).
pub fn read(kind: SysKind, root: &Path) -> Reading {
    let started = Instant::now();
    match kind {
        SysKind::Dev => read_tree(
            root,
            &root.join("dev"),
            DEV_DEPTH,
            started,
            |name, ft, m| {
                // (a block device: its size as /sys says it - nothing opened;
                // a character device: a small even building)
                if is_block(ft) {
                    block_size(root, name).unwrap_or(CHAR_SIZE)
                } else if kind_of(ft) == Kind::Other {
                    CHAR_SIZE
                } else if ft.is_file() {
                    m.len()
                } else {
                    0
                }
            },
        ),
        SysKind::Sys => read_tree(root, &root.join("sys"), SYS_DEPTH, started, |_, _, _| 0),
        SysKind::Proc => read_proc(root, started),
    }
}

/// A block device's bytes, from `/sys/class/block/NAME/size` (sectors of
/// 512 bytes).
pub fn block_size(root: &Path, name: &std::ffi::OsStr) -> Option<u64> {
    let p = root.join("sys/class/block").join(name).join("size");
    let text = read_small(&p, 64)?;
    text.trim()
        .parse::<u64>()
        .ok()
        .map(|s| s.saturating_mul(512))
}

/// At most `cap` bytes of a small regular file as text - nothing else is
/// opened (lstat first; opened without following a link, without
/// waiting).
pub fn read_small(path: &Path, cap: u64) -> Option<String> {
    let m = std::fs::symlink_metadata(path).ok()?;
    if !m.file_type().is_file() {
        return None;
    }
    let bytes = crate::preview::read_regular(path, cap).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// Breadth first below `top`, `depth` levels, links listed and never
/// followed, nothing but folders opened.
fn read_tree(
    _root: &Path,
    top: &Path,
    depth: usize,
    started: Instant,
    size: impl Fn(&std::ffi::OsStr, &std::fs::FileType, &std::fs::Metadata) -> u64,
) -> Reading {
    let mut r = Reading::default();
    // (folder path, its index + 1 in found (0: the root), its depth)
    let mut queue: std::collections::VecDeque<(PathBuf, usize, usize)> =
        std::collections::VecDeque::new();
    queue.push_back((top.to_path_buf(), 0, 0));
    let me = Me::current();
    while let Some((dir, id, level)) = queue.pop_front() {
        if r.found.len() >= MAX_ENTRIES || started.elapsed() >= MAX_TIME {
            r.note = Some(if r.found.len() >= MAX_ENTRIES {
                t!("walk.first_entries", count = MAX_ENTRIES as u64)
            } else {
                t!("walk.too_long")
            });
            set_listing(&mut r, id, Listing::Partial);
            break;
        }
        let list = match std::fs::read_dir(&dir) {
            Ok(l) => l,
            Err(e) => {
                let l = if e.kind() == std::io::ErrorKind::PermissionDenied {
                    Listing::Denied
                } else {
                    Listing::Failed
                };
                set_listing(&mut r, id, l);
                continue;
            }
        };
        let mut names: Vec<(OsString, std::fs::FileType, std::fs::Metadata)> = Vec::new();
        for e in list.flatten() {
            // (lstat: DirEntry::metadata never follows a link)
            if let Ok(m) = e.metadata() {
                names.push((e.file_name(), m.file_type(), m));
            }
            if names.len() + r.found.len() >= MAX_ENTRIES {
                break;
            }
        }
        names.sort_by(|a, b| a.0.cmp(&b.0));
        set_listing(&mut r, id, Listing::Listed);
        for (name, ft, m) in names {
            let k = kind_of(&ft);
            let perm = perm_of(&m, k, me);
            let listing = (k == Kind::Dir).then_some(if level + 1 >= depth {
                Listing::NotEntered
            } else {
                Listing::Unlisted
            });
            r.found.push(Found {
                parent: id,
                size: size(&name, &ft, &m),
                name: name.clone(),
                kind: k,
                mtime: mtime_of(&m),
                perm,
                listing,
            });
            if k == Kind::Dir && level + 1 < depth {
                queue.push_back((dir.join(&name), r.found.len(), level + 1));
            }
        }
    }
    // (folders left when the limit came: not entered - never "not read
    // yet", which would wait for a walk that has ended)
    for (_, id, _) in queue {
        if r.found
            .get(id.wrapping_sub(1))
            .is_some_and(|f| f.listing == Some(Listing::Unlisted))
        {
            set_listing(&mut r, id, Listing::NotEntered);
        }
    }
    r
}

fn set_listing(r: &mut Reading, id: usize, l: Listing) {
    if id == 0 {
        r.root_listing = Some(l);
    } else if let Some(f) = r.found.get_mut(id - 1) {
        f.listing = Some(l);
    }
}

#[cfg(unix)]
fn perm_of(m: &std::fs::Metadata, kind: Kind, me: &Me) -> Perm {
    use std::os::unix::fs::MetadataExt;
    Perm::unix(m.mode(), m.uid(), m.gid(), kind, me)
}
#[cfg(not(unix))]
fn perm_of(m: &std::fs::Metadata, _kind: Kind, _me: &Me) -> Perm {
    Perm::plain(true, m.permissions().readonly())
}

/// The bytes of a memory page (statm counts pages).
fn page_size() -> u64 {
    #[cfg(unix)]
    {
        // SAFETY: a plain query
        let p = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
        if p > 0 {
            return p as u64;
        }
    }
    4096
}

/// A process's name (`comm`) and resident memory (`statm`'s second field
/// in pages) - each at most a few hundred bytes read.
pub fn process(dir: &Path, page: u64) -> (Option<String>, Option<u64>) {
    let comm = read_small(&dir.join("comm"), 64).map(|s| s.trim_end().to_string());
    let rss = read_small(&dir.join("statm"), 256).and_then(|s| {
        s.split_whitespace()
            .nth(1)
            .and_then(|v| v.parse::<u64>().ok())
            .map(|p| p.saturating_mul(page))
    });
    (comm, rss)
}

/// The name a process's building gets: `name (pid)`.
pub fn process_name(comm: &str, pid: &str) -> String {
    let comm: String = comm
        .chars()
        .map(|c| if c.is_control() { '?' } else { c })
        .take(64)
        .collect();
    format!("{comm} ({pid})")
}

/// The pid of a process building's name (`name (pid)`).
pub fn pid_of(name: &str) -> Option<u32> {
    let inner = name.strip_suffix(')')?;
    let open = inner.rfind('(')?;
    inner[open + 1..].parse().ok()
}

/// `/proc`: its processes as buildings (`name (pid)`, as high as their
/// memory), its own files and the links in it (`self`, `thread-self`:
/// listed, not followed), its folders (`sys`, `net`, ...) not entered.
fn read_proc(root: &Path, started: Instant) -> Reading {
    let mut r = Reading::default();
    let top = root.join("proc");
    let list = match std::fs::read_dir(&top) {
        Ok(l) => l,
        Err(_) => {
            r.root_listing = Some(Listing::Failed);
            return r;
        }
    };
    let me = Me::current();
    let page = if root == Path::new("/") {
        page_size()
    } else {
        4096
    };
    let mut items: Vec<(OsString, std::fs::Metadata)> = list
        .flatten()
        .filter_map(|e| e.metadata().ok().map(|m| (e.file_name(), m)))
        .collect();
    items.sort_by(|a, b| a.0.cmp(&b.0));
    for (name, m) in items {
        if r.found.len() >= MAX_ENTRIES || started.elapsed() >= MAX_TIME {
            r.note = Some(t!("walk.partial"));
            r.root_listing = Some(Listing::Partial);
            return r;
        }
        let ft = m.file_type();
        let k = kind_of(&ft);
        let text = name.to_string_lossy();
        let is_pid = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
        if is_pid && k == Kind::Dir {
            let (comm, rss) = process(&top.join(&name), page);
            r.found.push(Found {
                parent: 0,
                name: process_name(comm.as_deref().unwrap_or("?"), &text).into(),
                // (a process is one building - its own folder is not walked)
                kind: Kind::File,
                size: rss.unwrap_or(0),
                mtime: mtime_of(&m),
                perm: perm_of(&m, Kind::Dir, me),
                listing: None,
            });
            continue;
        }
        r.found.push(Found {
            parent: 0,
            name,
            kind: k,
            // (what /proc says of a size means nothing: kcore says
            // terabytes, the rest 0)
            size: 0,
            mtime: mtime_of(&m),
            perm: perm_of(&m, k, me),
            listing: (k == Kind::Dir).then_some(Listing::NotEntered),
        });
    }
    r.root_listing = Some(Listing::Listed);
    r
}

/// Which of the system's trees `path` lies in (by its components: `/dev`,
/// `/proc`, `/sys` at the root), if any.
pub fn tree_of(path: &Path) -> Option<SysKind> {
    let mut c = path.components();
    if c.next() != Some(Component::RootDir) {
        return None;
    }
    match c.next() {
        Some(Component::Normal(n)) if n == "dev" => Some(SysKind::Dev),
        Some(Component::Normal(n)) if n == "proc" => Some(SysKind::Proc),
        Some(Component::Normal(n)) if n == "sys" => Some(SysKind::Sys),
        _ => None,
    }
}

/// How a file may be previewed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PreviewRule {
    /// As any file.
    Normal,
    /// Not at all (why).
    Off(String),
    /// At most `cap` bytes, given up after `time`.
    Bounded { cap: u64, time: Duration },
}

/// The preview's rule for a local path (by where it lies: any island, a
/// folder given on the command line too).
pub fn preview_rule(path: &Path) -> PreviewRule {
    crate::ensure_catalogs();
    match tree_of(path) {
        None => PreviewRule::Normal,
        Some(SysKind::Dev) => PreviewRule::Off(t!("systree.preview.dev")),
        Some(SysKind::Sys) => PreviewRule::Off(t!("systree.preview.sys")),
        Some(SysKind::Proc) => {
            let denied = path.components().any(|c| match c {
                Component::Normal(n) => PROC_DENY.iter().any(|d| n == *d),
                _ => false,
            });
            if denied {
                PreviewRule::Off(t!("systree.preview.proc"))
            } else {
                PreviewRule::Bounded {
                    cap: PROC_PREVIEW_BYTES,
                    time: PROC_PREVIEW_TIME,
                }
            }
        }
    }
}

/// Why `path` is not opened in a program, if it is not: nothing of the
/// system's trees is (a device opened can act; /proc and /sys are no
/// documents).
pub fn open_refused(path: &Path) -> Option<String> {
    crate::ensure_catalogs();
    tree_of(path).map(|k| match k {
        SysKind::Dev => t!("systree.open.dev"),
        SysKind::Proc => t!("systree.open.proc"),
        SysKind::Sys => t!("systree.open.sys"),
    })
}

/// Why nothing may be written at `path`, if not: /dev, /proc and /sys
/// never are, whatever the write mode to come allows - a hard guard every
/// write must pass.
pub fn write_refused(path: &Path) -> Option<String> {
    crate::ensure_catalogs();
    // (a path with .. in it is refused outright: no way round the guard)
    if path.components().any(|c| c == Component::ParentDir) {
        return Some(t!("systree.write.dotdot"));
    }
    tree_of(path).map(|_| t!("systree.write.tree"))
}

/// Reads `path` for a preview within `rule` (the bounded rule on a thread
/// of its own: a read that blocks is given up, never waited for).
pub fn read_bounded(path: &Path, cap: u64, time: Duration) -> std::io::Result<Vec<u8>> {
    let (tx, rx) = std::sync::mpsc::channel();
    let p = path.to_path_buf();
    std::thread::Builder::new()
        .name("afm-proc-read".into())
        .spawn(move || {
            let _ = tx.send(crate::preview::read_regular(&p, cap));
        })?;
    match rx.recv_timeout(time) {
        Ok(r) => r,
        Err(_) => {
            crate::ensure_catalogs();
            Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                t!("systree.timeout"),
            ))
        }
    }
}

/// A process's summary for the inspect panel (its status's main lines,
/// its command line), read within the bounded rule.
pub fn process_summary(proc_dir: &Path) -> String {
    let mut out = String::new();
    let status = read_bounded(
        &proc_dir.join("status"),
        PROC_PREVIEW_BYTES,
        PROC_PREVIEW_TIME,
    )
    .map(|b| String::from_utf8_lossy(&b).into_owned())
    .unwrap_or_default();
    for l in status.lines() {
        let key = l.split(':').next().unwrap_or("");
        if [
            "Name", "State", "Pid", "PPid", "Uid", "Gid", "Threads", "VmRSS", "VmSize", "VmSwap",
        ]
        .contains(&key)
        {
            out.push_str(l);
            out.push('\n');
        }
    }
    if let Ok(b) = read_bounded(&proc_dir.join("cmdline"), 4096, PROC_PREVIEW_TIME) {
        let cmd: String = b
            .split(|&c| c == 0)
            .filter(|a| !a.is_empty())
            .map(|a| String::from_utf8_lossy(a).into_owned())
            .collect::<Vec<_>>()
            .join(" ");
        if !cmd.is_empty() {
            crate::ensure_catalogs();
            out.push('\n');
            out.push_str(&t!("systree.command_line"));
            out.push(' ');
            out.push_str(&crate::tree::display_text(std::ffi::OsStr::new(&cmd)));
            out.push('\n');
        }
    }
    if out.is_empty() {
        crate::ensure_catalogs();
        t!("systree.gone")
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_placed_in_their_tree() {
        assert_eq!(tree_of(Path::new("/dev/sda")), Some(SysKind::Dev));
        assert_eq!(tree_of(Path::new("/proc/1/status")), Some(SysKind::Proc));
        assert_eq!(tree_of(Path::new("/sys")), Some(SysKind::Sys));
        assert_eq!(tree_of(Path::new("/home/dev/x")), None);
        assert_eq!(tree_of(Path::new("dev/sda")), None);
        assert_eq!(tree_of(Path::new("/devices")), None);
    }

    #[test]
    fn the_preview_s_rules() {
        assert!(matches!(
            preview_rule(Path::new("/dev/watchdog")),
            PreviewRule::Off(_)
        ));
        assert!(matches!(
            preview_rule(Path::new("/sys/power/state")),
            PreviewRule::Off(_)
        ));
        for p in [
            "/proc/kmsg",
            "/proc/kcore",
            "/proc/1/environ",
            "/proc/1/mem",
            "/proc/self/pagemap",
            "/proc/1/task/1/stat",
            "/proc/1/fd/0",
            "/proc/sysrq-trigger",
        ] {
            assert!(
                matches!(preview_rule(Path::new(p)), PreviewRule::Off(_)),
                "{p}"
            );
        }
        assert!(matches!(
            preview_rule(Path::new("/proc/cpuinfo")),
            PreviewRule::Bounded { .. }
        ));
        assert_eq!(preview_rule(Path::new("/home/a.txt")), PreviewRule::Normal);
    }

    #[test]
    fn open_and_write_are_refused_there() {
        for p in ["/dev/sda", "/proc/1/status", "/sys/power/state"] {
            assert!(open_refused(Path::new(p)).is_some(), "{p}");
            assert!(write_refused(Path::new(p)).is_some(), "{p}");
        }
        assert!(open_refused(Path::new("/home/a.txt")).is_none());
        assert!(write_refused(Path::new("/home/a.txt")).is_none());
        // (no way round it with ..)
        assert!(write_refused(Path::new("/home/../proc/sysrq-trigger")).is_some());
    }

    #[test]
    fn process_names_carry_their_pid() {
        assert_eq!(process_name("bash", "42"), "bash (42)");
        assert_eq!(pid_of("bash (42)"), Some(42));
        assert_eq!(pid_of("Web Content (1234)"), Some(1234));
        assert_eq!(pid_of("odd (name) (7)"), Some(7));
        assert_eq!(pid_of("bash"), None);
        assert_eq!(process_name("a\nb", "1"), "a?b (1)");
    }
}
