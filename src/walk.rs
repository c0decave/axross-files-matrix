//! The walks: one coordinator thread per island, streaming what it finds to
//! the window in batches (the window applies them in order; the
//! coordinator gives out the node ids). Local disks are read by a few
//! worker threads at once, breadth-first; symbolic links are listed, never
//! followed (no loops); another file system's mountpoint is not entered
//! (its own island); a folder that cannot be read is marked, not an error
//! message; a huge folder is read up to a cap; names are kept as the system
//! gives them. Past the entry budget - and on network file systems and
//! remote backends past the first levels - folders are read when asked
//! ([`Walker::list`]): when the camera comes near.

use crate::mcp::{Client, PathArg, RemoteEntry};
use crate::tree::{Batch, Entry, Kind, Listing, ListingUpdate, Me, NodeId, Perm};
use std::collections::{HashMap, HashSet, VecDeque};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// What a walk reads.
#[derive(Clone, Debug)]
pub enum Source {
    /// A local folder (a mountpoint): `skip` are the mountpoints below it
    /// (islands of their own); `auto_depth` how deep it is read by itself
    /// (None: all of it, within the budget).
    Local {
        root: PathBuf,
        skip: Vec<PathBuf>,
        auto_depth: Option<u32>,
    },
    /// A backend of axross's MCP server.
    Mcp {
        client: Arc<Client>,
        backend: String,
        root: String,
        /// Folder by folder, only as they are approached (a backend that
        /// lists slowly or cannot walk: mail, databases, ...).
        lazy: bool,
    },
    /// A made-up tree of `files` files (the frame-time measurements, the
    /// screenshots, `--synthetic`).
    Synthetic { files: usize, seed: u64 },
    /// A place of the demo town ([`crate::demo`]).
    Demo {
        place: crate::demo::Place,
        seed: u64,
        scale: f32,
    },
    /// One of the system's own trees ([`crate::systree`]) below `root`
    /// (`/`; a test's fixture).
    System {
        kind: crate::systree::SysKind,
        root: PathBuf,
    },
}

/// Folders deeper than this are not entered by default: deeper than any
/// tree people keep (a chain of thousands is made by a loop or a hostile
/// archive, and is not worth a city), and each level costs the layout and
/// the totals above it.
pub const MAX_DEPTH: u32 = 1024;

/// How much a walk reads by itself.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Entries read without being asked (past it: on demand).
    pub budget: usize,
    /// Entries of one folder at most (past it: read in part).
    pub per_dir: usize,
    /// Entries in all, asked for or not.
    pub hard_cap: usize,
    /// Folders deeper than this are not entered (shown as such).
    pub max_depth: u32,
    /// Worker threads reading local folders.
    pub workers: usize,
    /// Local paths at least this long (bytes) are opened folder by folder
    /// from the island's root: the system's PATH_MAX (4096 on Linux, 1024
    /// on macOS and the BSDs). A test plays another system's with it.
    pub path_max: usize,
}

/// The system's PATH_MAX (the longest path it opens whole, its NUL
/// counted).
#[cfg(unix)]
pub const PATH_MAX: usize = libc::PATH_MAX as usize;
/// (Windows: the standard library makes a long path a verbatim one.)
#[cfg(not(unix))]
pub const PATH_MAX: usize = usize::MAX;

impl Default for Limits {
    fn default() -> Limits {
        Limits {
            budget: 1_500_000,
            // (no folder is cut: a huge one is read in pieces)
            per_dir: usize::MAX,
            hard_cap: 8_000_000,
            max_depth: MAX_DEPTH,
            workers: 4,
            path_max: PATH_MAX,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    pub entries: u64,
    pub folders_left: usize,
    pub done: bool,
    /// The walk could not start (the root is gone, the server ended).
    pub error: Option<String>,
    pub seconds: f32,
    /// Entries a server named unsafely (`/`, `..`, control characters):
    /// left out, and said so.
    pub skipped_names: u64,
    /// The walk stopped short of everything (the entry limit): said so.
    pub note: Option<String>,
    /// Files whose size the backend did not tell (they get equal
    /// footprints; said on the island).
    pub unknown_sizes: u64,
    /// Read folder by folder as they are approached (a slow backend).
    pub lazy: bool,
}

#[derive(Debug)]
pub enum Event {
    Batch(Batch),
    Status(Status),
}

#[derive(Debug)]
pub struct Msg {
    pub island: u64,
    pub generation: u32,
    pub event: Event,
}

pub type Wake = Arc<dyn Fn() + Send + Sync>;

/// A running walk; dropped, it stops.
pub struct Walker {
    requests: Sender<NodeId>,
    cancel: Arc<AtomicBool>,
}

impl Walker {
    pub fn start(
        island: u64,
        generation: u32,
        source: Source,
        limits: Limits,
        tx: Sender<Msg>,
        wake: Wake,
    ) -> Walker {
        let (req_tx, req_rx) = channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let out = Out {
            island,
            generation,
            tx,
            wake,
            batch: Batch {
                first_id: 1,
                ..Default::default()
            },
            next_id: 1,
            last_flush: Instant::now(),
            last_status: Instant::now(),
            started: Instant::now(),
            entries: 0,
            cancel: cancel.clone(),
            skipped_names: 0,
            note: None,
            unknown_sizes: 0,
            lazy: false,
        };
        let c = cancel.clone();
        let _ = std::thread::Builder::new()
            .name(format!("afm-walk-{island:x}"))
            .spawn(move || {
                crate::diag::register_thread();
                let _phase = crate::diag::phase("walk a folder tree");
                match source {
                    Source::Local {
                        root,
                        skip,
                        auto_depth,
                    } => walk_local(root, skip, auto_depth, limits, out, req_rx, c),
                    Source::Mcp {
                        client,
                        backend,
                        root,
                        lazy,
                    } => walk_mcp(client, backend, root, lazy, limits, out, req_rx, c),
                    Source::Synthetic { files, seed } => synthetic(files, seed, out),
                    Source::Demo { place, seed, scale } => {
                        let now = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map_or(0, |d| d.as_secs() as i64);
                        emit_demo(crate::demo::entries(place, seed, scale, now), out)
                    }
                    Source::System { kind, root } => {
                        emit_system(crate::systree::read(kind, &root), out)
                    }
                }
            });
        Walker {
            requests: req_tx,
            cancel,
        }
    }

    /// Asks for a folder to be read (when the camera came near).
    pub fn list(&self, dir: NodeId) {
        let _ = self.requests.send(dir);
    }

    pub fn stop(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

impl Drop for Walker {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The stream to the window: entries batched, ids given out here.
struct Out {
    island: u64,
    generation: u32,
    tx: Sender<Msg>,
    wake: Wake,
    batch: Batch,
    next_id: NodeId,
    last_flush: Instant,
    last_status: Instant,
    started: Instant,
    entries: u64,
    cancel: Arc<AtomicBool>,
    skipped_names: u64,
    note: Option<String>,
    unknown_sizes: u64,
    lazy: bool,
}

/// The folders a walk is to read, in order: each handed out once. A
/// folder already queued that is asked for moves to the front; one being
/// read (in pieces or pages) or read already is never queued again - the
/// window asks for a near folder that is not marked read yet, and a big one
/// is not until its last piece.
#[derive(Debug, Default)]
pub struct Line {
    queue: VecDeque<NodeId>,
    queued: HashSet<NodeId>,
    started: HashSet<NodeId>,
}

impl Line {
    pub fn new(first: Option<NodeId>) -> Line {
        let mut l = Line::default();
        if let Some(f) = first {
            l.push_back(f);
        }
        l
    }
    /// Queues `dir` at the end (false: queued, being read or read).
    pub fn push_back(&mut self, dir: NodeId) -> bool {
        if self.started.contains(&dir) || !self.queued.insert(dir) {
            return false;
        }
        self.queue.push_back(dir);
        true
    }
    /// `dir` asked for: first in line (false: being read or read).
    pub fn ask(&mut self, dir: NodeId) -> bool {
        if self.started.contains(&dir) {
            return false;
        }
        if !self.queued.insert(dir)
            && let Some(k) = self.queue.iter().position(|&d| d == dir)
        {
            self.queue.remove(k);
        }
        self.queue.push_front(dir);
        true
    }
    /// The next folder to read: from now on it is being read.
    pub fn pop(&mut self) -> Option<NodeId> {
        let dir = self.queue.pop_front()?;
        self.queued.remove(&dir);
        self.started.insert(dir);
        Some(dir)
    }
    pub fn len(&self) -> usize {
        self.queue.len()
    }
    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }
    pub fn clear(&mut self) {
        self.queue.clear();
        self.queued.clear();
    }
}

const BATCH: usize = 4096;
const FLUSH_EVERY: Duration = Duration::from_millis(40);

impl Out {
    fn push(&mut self, e: Entry) -> NodeId {
        self.push_with(e, Perm::default())
    }
    /// An entry with its permissions (the batch's `perms` keep in step
    /// with its entries).
    fn push_with(&mut self, e: Entry, perm: Perm) -> NodeId {
        let id = self.next_id;
        self.next_id += 1;
        self.entries += 1;
        self.batch.entries.push(e);
        self.batch.perms.push(perm);
        id
    }
    fn listing(&mut self, dir: NodeId, listing: Listing) {
        self.batch.listings.push(ListingUpdate { dir, listing });
    }
    /// Sends the batch when it is big or old enough (`force`: now).
    fn flush(&mut self, force: bool) -> bool {
        let due = self.batch.entries.len() >= BATCH || self.last_flush.elapsed() >= FLUSH_EVERY;
        if (force || due) && (!self.batch.entries.is_empty() || !self.batch.listings.is_empty()) {
            let next = Batch {
                first_id: self.next_id,
                entries: Vec::with_capacity(256),
                listings: Vec::new(),
                perms: Vec::new(),
            };
            let batch = std::mem::replace(&mut self.batch, next);
            if self
                .tx
                .send(Msg {
                    island: self.island,
                    generation: self.generation,
                    event: Event::Batch(batch),
                })
                .is_err()
            {
                self.cancel.store(true, Ordering::Relaxed);
                return false;
            }
            self.last_flush = Instant::now();
            (self.wake)();
        }
        true
    }
    fn status(&mut self, folders_left: usize, done: bool, error: Option<String>, force: bool) {
        if !force && self.last_status.elapsed() < Duration::from_millis(250) {
            return;
        }
        self.last_status = Instant::now();
        let _ = self.tx.send(Msg {
            island: self.island,
            generation: self.generation,
            event: Event::Status(Status {
                entries: self.entries,
                folders_left,
                done,
                error,
                seconds: self.started.elapsed().as_secs_f32(),
                skipped_names: self.skipped_names,
                note: self.note.clone(),
                unknown_sizes: self.unknown_sizes,
                lazy: self.lazy,
            }),
        });
        (self.wake)();
    }
    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
}

#[cfg(not(unix))]
fn mtime_of(m: &std::fs::Metadata) -> i64 {
    m.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(unix)]
fn device_of(m: &std::fs::Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    m.dev()
}
#[cfg(not(unix))]
fn device_of(_m: &std::fs::Metadata) -> u64 {
    0
}

/// One entry of a local folder.
struct Found {
    name: OsString,
    kind: Kind,
    size: u64,
    alloc: u64,
    mtime: i64,
    /// A folder on another device (a mountpoint).
    foreign: bool,
    perm: Perm,
    /// Its device and inode, as read (Unix; 0 elsewhere): a folder is read
    /// later only if it is still this one.
    id: (u64, u64),
}

/// The permissions in `m` (lstat's) for the user running the program.
#[cfg(unix)]
pub fn perm_of(m: &std::fs::Metadata, kind: Kind) -> Perm {
    use std::os::unix::fs::MetadataExt;
    Perm::unix(m.mode(), m.uid(), m.gid(), kind, Me::current())
}
#[cfg(not(unix))]
pub fn perm_of(m: &std::fs::Metadata, kind: Kind) -> Perm {
    // (Windows: the read-only attribute; an ACL that denies shows as a
    // folder that cannot be read, or metadata that cannot be had)
    let _ = Me::current();
    let _ = kind;
    Perm::plain(true, m.permissions().readonly())
}

#[cfg(not(unix))]
fn alloc_of(m: &std::fs::Metadata) -> u64 {
    m.len()
}

/// Whether the file system `path` is on is mounted read-only (an ISO, a
/// snapshot, a read-only export or bind mount).
#[cfg(unix)]
pub fn read_only_fs(path: &Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    let Ok(c) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
        return false;
    };
    // SAFETY: a NUL-ended path and a zeroed struct statvfs fills
    let mut v: libc::statvfs = unsafe { std::mem::zeroed() };
    (unsafe { libc::statvfs(c.as_ptr(), &mut v) } == 0) && v.f_flag & libc::ST_RDONLY != 0
}
#[cfg(not(unix))]
pub fn read_only_fs(_: &Path) -> bool {
    false
}

/// The entries of a local folder are handed on in pieces of this many: a
/// folder of millions streams like a tree of them.
const PIECE: usize = 8192;

/// Reads one local folder, handing its entries on in pieces (`piece(found,
/// more)`; false from it stops): at most `cap`, and whether it was cut.
///
/// `want`: the folder as the walk saw it, and whether a link may stand in
/// its place (the island's own root, as it was named). On Unix the folder
/// is opened without following a link and read only if it still is the
/// folder the walk saw (its device and inode): one swapped meanwhile for a
/// link, or for another folder moved in, is not read through. `root`: the
/// island's root (a path past `path_max` is opened from it, name by name).
fn read_local(
    path: &Path,
    root: &Path,
    want: Want,
    cap: usize,
    device: Option<u64>,
    path_max: usize,
    piece: impl FnMut(Vec<Found>, bool) -> bool,
) -> std::io::Result<bool> {
    #[cfg(unix)]
    {
        let fd = deep::open(path, want.follow, root, path_max)?;
        if let Some(id) = want.id {
            let now = deep::id_of(&fd)?;
            if now != id {
                return Err(std::io::Error::other("changed while it was read"));
            }
        }
        deep::read(fd, cap, device, piece)
    }
    #[cfg(not(unix))]
    {
        let _ = (want, root, path_max);
        read_std(path, cap, device, piece)
    }
}

/// The folder a read expects.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(not(unix), allow(dead_code))]
struct Want {
    /// Device and inode, where known.
    id: Option<(u64, u64)>,
    /// A link may stand in its place (the island's root).
    follow: bool,
}

/// `read_local` by the standard library's folder reading.
#[cfg(not(unix))]
fn read_std(
    path: &Path,
    cap: usize,
    device: Option<u64>,
    mut piece: impl FnMut(Vec<Found>, bool) -> bool,
) -> std::io::Result<bool> {
    let mut out = Vec::new();
    let mut seen = 0usize;
    let mut cut = false;
    let ro = read_only_fs(path);
    for e in std::fs::read_dir(path)? {
        let Ok(e) = e else { continue };
        if seen >= cap {
            cut = true;
            break;
        }
        seen += 1;
        let name = e.file_name();
        // (lstat: a link is the link)
        let meta = e.metadata();
        let ft = match &meta {
            Ok(m) => Some(m.file_type()),
            Err(_) => e.file_type().ok(),
        };
        let kind = match ft {
            Some(t) if t.is_symlink() => Kind::Link,
            Some(t) if t.is_dir() => Kind::Dir,
            Some(t) if t.is_file() => Kind::File,
            Some(_) => Kind::Other,
            None => Kind::Other,
        };
        let (size, alloc, mtime, foreign, perm) = match &meta {
            Ok(m) => (
                if kind == Kind::Dir { 0 } else { m.len() },
                if kind == Kind::Dir { 0 } else { alloc_of(m) },
                mtime_of(m),
                kind == Kind::Dir && device.is_some_and(|d| d != device_of(m)),
                if ro {
                    perm_of(m, kind).on_read_only()
                } else {
                    perm_of(m, kind)
                },
            ),
            // (its metadata denied: nothing can be said - on Windows an
            // ACL that denies)
            Err(_) => (0, 0, 0, false, Perm::plain(false, true)),
        };
        out.push(Found {
            name,
            kind,
            size,
            alloc,
            mtime,
            foreign,
            perm,
            id: (0, 0),
        });
        if out.len() >= PIECE && !piece(std::mem::take(&mut out), true) {
            return Ok(true);
        }
    }
    piece(out, false);
    Ok(cut)
}

#[cfg(unix)]
mod deep {
    use super::{Found, Kind};
    use std::ffi::{CStr, CString, OsStr, OsString};
    use std::os::unix::ffi::{OsStrExt, OsStringExt};
    use std::path::{Component, Path};

    /// An open folder, closed when dropped.
    pub struct Fd(libc::c_int);
    impl Drop for Fd {
        fn drop(&mut self) {
            if self.0 >= 0 {
                // SAFETY: a descriptor this owns
                unsafe { libc::close(self.0) };
            }
        }
    }

    fn last_error() -> std::io::Error {
        std::io::Error::last_os_error()
    }

    thread_local! {
        /// The deep folders this thread opened last (a duplicate of each
        /// descriptor): the next one below is opened from the nearest of
        /// them - a chain thousands of folders deep costs a call a folder,
        /// not one per level above it.
        static OPEN: std::cell::RefCell<Vec<(std::path::PathBuf, Fd)>> =
            const { std::cell::RefCell::new(Vec::new()) };
    }

    /// How many open folders a thread keeps.
    const KEEP: usize = 32;

    /// Folders opened one by one, in all (the tests count them).
    pub static OPENED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    fn dup(fd: &Fd) -> Option<Fd> {
        // SAFETY: an open descriptor this owns
        let d = unsafe { libc::fcntl(fd.0, libc::F_DUPFD_CLOEXEC, 0) };
        (d >= 0).then_some(Fd(d))
    }

    /// Whether `e` says the process (or the system) is out of descriptors.
    fn out_of_descriptors(e: &std::io::Error) -> bool {
        matches!(e.raw_os_error(), Some(libc::EMFILE | libc::ENFILE))
    }

    /// `path`'s folder opened one name at a time, no link followed - from
    /// the nearest folder above it this thread has open, else from the
    /// island's `root` (opened as it was named: on macOS the temporary
    /// folder lies below the link /var, which a start from / refused).
    /// Out of descriptors (macOS gives a program 256), this thread's kept
    /// folders are let go and it is tried once more.
    fn open_dir(path: &Path, root: &Path) -> std::io::Result<Fd> {
        match open_dir_once(path, root) {
            Err(e) if out_of_descriptors(&e) => {
                OPEN.with(|o| o.borrow_mut().clear());
                open_dir_once(path, root)
            }
            done => done,
        }
    }

    fn open_dir_once(path: &Path, root: &Path) -> std::io::Result<Fd> {
        let flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
        let near = OPEN.with(|o| {
            o.borrow()
                .iter()
                .filter(|(p, _)| path.starts_with(p))
                .max_by_key(|(p, _)| p.as_os_str().len())
                .and_then(|(p, fd)| dup(fd).map(|d| (p.components().count(), d)))
        });
        let (skip, mut fd) = match near {
            Some((n, d)) => (n, d),
            None => start(path, root)?,
        };
        let fd = {
            for c in path.components().skip(skip) {
                let Component::Normal(name) = c else { continue };
                let name = CString::new(name.as_bytes()).map_err(std::io::Error::other)?;
                // SAFETY: an open folder and a NUL-ended name
                let next = Fd(unsafe { libc::openat(fd.0, name.as_ptr(), flags) });
                OPENED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if next.0 < 0 {
                    return Err(last_error());
                }
                fd = next;
            }
            fd
        };
        if let Some(d) = dup(&fd) {
            OPEN.with(|o| {
                let mut o = o.borrow_mut();
                if o.len() >= KEEP {
                    o.remove(0);
                }
                o.push((path.to_path_buf(), d));
            });
        }
        Ok(fd)
    }

    /// Where a folder-by-folder opening of `path` starts, and the names of
    /// `path` already passed: the island's root when `path` lies below it
    /// (its own links followed, as the walk's root is), else `/` or `.`.
    fn start(path: &Path, root: &Path) -> std::io::Result<(usize, Fd)> {
        let flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC;
        if path.starts_with(root)
            && let Ok(c) = CString::new(root.as_os_str().as_bytes())
        {
            // SAFETY: a NUL-ended path
            let fd = Fd(unsafe { libc::open(c.as_ptr(), flags) });
            if fd.0 >= 0 {
                return Ok((root.components().count(), fd));
            }
            let e = last_error();
            // (a root itself too long to be opened whole: from / then)
            if e.raw_os_error() != Some(libc::ENAMETOOLONG) {
                return Err(e);
            }
        }
        let start = if path.is_absolute() { c"/" } else { c"." };
        // SAFETY: a NUL-ended path
        let fd = Fd(unsafe { libc::open(start.as_ptr(), flags | libc::O_NOFOLLOW) });
        if fd.0 < 0 {
            return Err(last_error());
        }
        Ok((0, fd))
    }

    /// The folder at `path`, its last name no link unless `follow`. A path
    /// too long to be opened whole - `path_max` or more, or one the system
    /// calls too long - is opened name by name from the island's `root`,
    /// none a link.
    pub fn open(path: &Path, follow: bool, root: &Path, path_max: usize) -> std::io::Result<Fd> {
        // (PATH_MAX counts the NUL at the end)
        if path.as_os_str().len() >= path_max {
            return open_dir(path, root);
        }
        let c = CString::new(path.as_os_str().as_bytes()).map_err(std::io::Error::other)?;
        let mut flags = libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC;
        if !follow {
            flags |= libc::O_NOFOLLOW;
        }
        // SAFETY: a NUL-ended path
        let fd = Fd(unsafe { libc::open(c.as_ptr(), flags) });
        if fd.0 < 0 {
            let e = last_error();
            if e.raw_os_error() == Some(libc::ENAMETOOLONG) {
                return open_dir(path, root);
            }
            return Err(e);
        }
        Ok(fd)
    }

    /// The device and inode of an open folder.
    pub fn id_of(fd: &Fd) -> std::io::Result<(u64, u64)> {
        // SAFETY: an open descriptor and a zeroed struct stat fstat fills
        let mut st: libc::stat = unsafe { std::mem::zeroed() };
        if unsafe { libc::fstat(fd.0, &mut st) } != 0 {
            return Err(last_error());
        }
        #[allow(clippy::unnecessary_cast)]
        Ok((st.st_dev as u64, st.st_ino as u64))
    }

    /// The device and inode `path` names (a link followed: the island's
    /// root as it was named).
    pub fn id_of_path(path: &Path) -> Option<(u64, u64)> {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(path).ok().map(|m| (m.dev(), m.ino()))
    }

    /// Reads an open folder (see `read_local`).
    pub fn read(
        fd: Fd,
        cap: usize,
        device: Option<u64>,
        mut piece: impl FnMut(Vec<Found>, bool) -> bool,
    ) -> std::io::Result<bool> {
        // SAFETY: the descriptor is handed to the stream (closed with it)
        let dir = unsafe { libc::fdopendir(fd.0) };
        if dir.is_null() {
            return Err(last_error());
        }
        std::mem::forget(fd);
        struct Dir(*mut libc::DIR);
        impl Drop for Dir {
            fn drop(&mut self) {
                // SAFETY: a stream this owns
                unsafe { libc::closedir(self.0) };
            }
        }
        let dir = Dir(dir);
        // SAFETY: the stream's own descriptor
        let dfd = unsafe { libc::dirfd(dir.0) };
        // (a file system mounted read-only: nothing written there)
        // SAFETY: an open descriptor and a zeroed struct fstatvfs fills
        let ro = {
            let mut v: libc::statvfs = unsafe { std::mem::zeroed() };
            (unsafe { libc::fstatvfs(dfd, &mut v) } == 0) && v.f_flag & libc::ST_RDONLY != 0
        };
        let mut out = Vec::new();
        let mut seen = 0usize;
        loop {
            // SAFETY: an open stream; the entry is read before the next call
            let ent = unsafe { libc::readdir(dir.0) };
            if ent.is_null() {
                break;
            }
            // SAFETY: readdir's entry holds a NUL-ended name
            let name = unsafe { CStr::from_ptr((*ent).d_name.as_ptr()) };
            let bytes = name.to_bytes();
            if bytes == b"." || bytes == b".." {
                continue;
            }
            if seen >= cap {
                piece(out, false);
                return Ok(true);
            }
            seen += 1;
            // SAFETY: a zeroed stat filled by fstatat
            let mut st: libc::stat = unsafe { std::mem::zeroed() };
            let ok =
                unsafe { libc::fstatat(dfd, name.as_ptr(), &mut st, libc::AT_SYMLINK_NOFOLLOW) }
                    == 0;
            let fmt = st.st_mode & libc::S_IFMT;
            // SAFETY: readdir's entry, read before the next call
            let dtype = unsafe { (*ent).d_type };
            let kind = if !ok {
                // (its metadata denied - a folder that may be listed but
                // not entered: the entry's own type)
                match dtype {
                    libc::DT_LNK => Kind::Link,
                    libc::DT_DIR => Kind::Dir,
                    libc::DT_REG => Kind::File,
                    _ => Kind::Other,
                }
            } else if fmt == libc::S_IFLNK {
                Kind::Link
            } else if fmt == libc::S_IFDIR {
                Kind::Dir
            } else if fmt == libc::S_IFREG {
                Kind::File
            } else {
                Kind::Other
            };
            let (size, alloc, mtime) = if ok && kind != Kind::Dir {
                (
                    st.st_size as u64,
                    (st.st_blocks as u64).saturating_mul(512),
                    st.st_mtime as i64,
                )
            } else if ok {
                (0, 0, st.st_mtime as i64)
            } else {
                (0, 0, 0)
            };
            #[allow(clippy::unnecessary_cast)]
            let foreign = ok && kind == Kind::Dir && device.is_some_and(|d| d != st.st_dev as u64);
            #[allow(clippy::unnecessary_cast)]
            let perm = if ok {
                let p = crate::tree::Perm::unix(
                    st.st_mode as u32,
                    st.st_uid as u32,
                    st.st_gid as u32,
                    kind,
                    crate::tree::Me::current(),
                );
                if ro { p.on_read_only() } else { p }
            } else {
                crate::tree::Perm::plain(false, true)
            };
            out.push(Found {
                name: OsString::from_vec(bytes.to_vec()),
                kind,
                size,
                alloc,
                mtime,
                foreign,
                perm,
                #[allow(clippy::unnecessary_cast)]
                id: (st.st_dev as u64, st.st_ino as u64),
            });
            if out.len() >= super::PIECE && !piece(std::mem::take(&mut out), true) {
                return Ok(true);
            }
        }
        let _ = OsStr::new("");
        piece(out, false);
        Ok(false)
    }
}

fn listing_of(e: &std::io::Error) -> Listing {
    if e.kind() == std::io::ErrorKind::PermissionDenied {
        Listing::Denied
    } else {
        Listing::Failed
    }
}

struct Job {
    dir: NodeId,
    path: PathBuf,
    want: Want,
}

/// A folder the walk knows (to read it later): its parent and name - not
/// its whole path, which for a chain thousands deep is thousands of names
/// a folder (quadratic) - its depth, and what it was when seen.
struct Known {
    parent: NodeId,
    name: Box<OsStr>,
    depth: u32,
    id: Option<(u64, u64)>,
}

/// The path of a folder the walk knows (the names up to the root).
fn path_of(dirs: &HashMap<NodeId, Known>, root: &Path, dir: NodeId) -> Option<PathBuf> {
    let mut names = Vec::new();
    let mut at = dir;
    while at != 0 {
        let k = dirs.get(&at)?;
        names.push(&*k.name);
        at = k.parent;
    }
    let mut p = root.to_path_buf();
    for n in names.into_iter().rev() {
        p.push(n);
    }
    Some(p)
}

struct Done {
    dir: NodeId,
    /// A piece of its entries, and whether more follow; or how it ended
    /// (Ok(cut) after the last piece, or the error).
    found: Vec<Found>,
    more: bool,
    result: Option<std::io::Result<bool>>,
}

/// macOS starts a program with 256 descriptors (its soft limit), and a
/// deep walk keeps up to 32 folders open a reader, four readers an island:
/// the soft limit raised once to what the system allows (OPEN_MAX, 10240,
/// at most) - as Go's runtime does there.
#[cfg(target_os = "macos")]
fn more_descriptors() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        // SAFETY: a zeroed struct getrlimit fills, then setrlimit reads
        unsafe {
            let mut r: libc::rlimit = std::mem::zeroed();
            if libc::getrlimit(libc::RLIMIT_NOFILE, &mut r) == 0 {
                let want = r.rlim_max.min(10240);
                if r.rlim_cur < want {
                    r.rlim_cur = want;
                    libc::setrlimit(libc::RLIMIT_NOFILE, &r);
                }
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn walk_local(
    root: PathBuf,
    skip: Vec<PathBuf>,
    auto_depth: Option<u32>,
    limits: Limits,
    mut out: Out,
    requests: Receiver<NodeId>,
    cancel: Arc<AtomicBool>,
) {
    #[cfg(target_os = "macos")]
    more_descriptors();
    let device = match std::fs::metadata(&root) {
        Ok(m) if m.is_dir() => cfg!(unix).then(|| device_of(&m)),
        Ok(_) => {
            out.status(0, true, Some("not a folder".into()), true);
            return;
        }
        Err(e) => {
            out.listing(0, listing_of(&e));
            out.flush(true);
            out.status(0, true, Some(e.to_string()), true);
            return;
        }
    };
    let skip: HashSet<PathBuf> = skip.into_iter().collect();
    // the folders known (for reading them later)
    let mut dirs: HashMap<NodeId, Known> = HashMap::new();
    #[cfg(unix)]
    let root_id = deep::id_of_path(&root);
    #[cfg(not(unix))]
    let root_id = None;
    dirs.insert(
        0,
        Known {
            parent: crate::tree::NONE,
            name: OsStr::new("").into(),
            depth: 0,
            id: root_id,
        },
    );
    let mut queue = Line::new(Some(0));
    let (job_tx, job_rx) = channel::<Job>();
    let job_rx = Arc::new(Mutex::new(job_rx));
    let (done_tx, done_rx) = channel::<Done>();
    let workers = limits.workers.clamp(1, 16);
    for k in 0..workers {
        let rx = job_rx.clone();
        let tx = done_tx.clone();
        let cap = limits.per_dir;
        let path_max = limits.path_max;
        let root = root.clone();
        let c = cancel.clone();
        let _ = std::thread::Builder::new()
            .name(format!("afm-read-{k}"))
            .spawn(move || {
                crate::diag::register_thread();
                let _phase = crate::diag::phase("read a folder");

                loop {
                    let job = {
                        let guard = rx.lock().unwrap_or_else(|p| p.into_inner());
                        guard.recv()
                    };
                    let Ok(job) = job else { break };
                    if c.load(Ordering::Relaxed) {
                        break;
                    }
                    let dir = job.dir;
                    let result = read_local(
                        &job.path,
                        &root,
                        job.want,
                        cap,
                        device,
                        path_max,
                        |found, more| {
                            // (the last piece goes with the result below)
                            if !more {
                                let _ = tx.send(Done {
                                    dir,
                                    found,
                                    more: true,
                                    result: None,
                                });
                                return true;
                            }
                            tx.send(Done {
                                dir,
                                found,
                                more,
                                result: None,
                            })
                            .is_ok()
                                && !c.load(Ordering::Relaxed)
                        },
                    );
                    if tx
                        .send(Done {
                            dir,
                            found: Vec::new(),
                            more: false,
                            result: Some(result),
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            });
    }
    drop(done_tx);
    let mut inflight = 0usize;
    let mut reported_done = false;
    loop {
        if out.cancelled() {
            break;
        }
        if out.entries >= limits.hard_cap as u64 {
            queue.clear();
        }
        // folders asked for: first in line
        while let Ok(dir) = requests.try_recv() {
            if dirs.contains_key(&dir) && out.entries < limits.hard_cap as u64 && queue.ask(dir) {
                out.listing(dir, Listing::Pending);
                reported_done = false;
            }
        }
        while inflight < workers * 4 {
            let Some(dir) = queue.pop() else { break };
            // (being read: the window asks for it no more)
            out.listing(dir, Listing::Pending);
            let (Some(path), Some(k)) = (path_of(&dirs, &root, dir), dirs.get(&dir)) else {
                continue;
            };
            let want = Want {
                id: k.id,
                follow: dir == 0,
            };
            if job_tx.send(Job { dir, path, want }).is_err() {
                break;
            }
            inflight += 1;
        }
        if inflight == 0 {
            if !out.flush(true) {
                break;
            }
            if !reported_done {
                out.status(0, true, None, true);
                reported_done = true;
            }
            // idle: wait for a folder to be asked for
            match requests.recv_timeout(Duration::from_millis(200)) {
                Ok(dir) => {
                    if dirs.contains_key(&dir)
                        && out.entries < limits.hard_cap as u64
                        && queue.ask(dir)
                    {
                        out.listing(dir, Listing::Pending);
                        reported_done = false;
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            continue;
        }
        let done = match done_rx.recv_timeout(Duration::from_millis(50)) {
            Ok(d) => d,
            Err(RecvTimeoutError::Timeout) => {
                out.flush(false);
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => break,
        };
        if !done.more {
            inflight -= 1;
        }
        let Some(depth) = dirs.get(&done.dir).map(|k| k.depth) else {
            continue;
        };
        // (the folder's path only to tell the folders to skip)
        let path = if skip.is_empty() || done.found.is_empty() {
            None
        } else {
            path_of(&dirs, &root, done.dir)
        };
        for f in done.found {
            if out.entries >= limits.hard_cap as u64 {
                // (the limit of all: said so, the folder read in part)
                out.note = Some(format!(
                    "stopped at the limit of {} entries: the rest is not shown",
                    limits.hard_cap
                ));
                out.listing(done.dir, Listing::Partial);
                break;
            }
            let is_dir = f.kind == Kind::Dir;
            let skipped = is_dir
                && path
                    .as_ref()
                    .is_some_and(|p| skip.contains(&p.join(&f.name)));
            let name = f.name.into_boxed_os_str();
            let kept = is_dir.then(|| name.clone());
            let id = out.push_with(
                Entry {
                    parent: done.dir,
                    name,
                    kind: f.kind,
                    size: f.size,
                    alloc: f.alloc,
                    mtime: f.mtime,
                },
                f.perm,
            );
            let Some(name) = kept else {
                continue;
            };
            if f.foreign || skipped {
                out.listing(id, Listing::Skipped);
                continue;
            }
            let d = depth.saturating_add(1);
            if d > limits.max_depth {
                out.listing(id, Listing::NotEntered);
                continue;
            }
            dirs.insert(
                id,
                Known {
                    parent: done.dir,
                    name,
                    depth: d,
                    id: cfg!(unix).then_some(f.id),
                },
            );
            let auto = auto_depth.is_none_or(|a| d < a);
            if auto && out.entries < limits.budget as u64 {
                queue.push_back(id);
            }
        }
        match done.result {
            None => {}
            Some(Err(e)) => out.listing(done.dir, listing_of(&e)),
            Some(Ok(cut)) => {
                let full = !cut && out.note.is_none();
                out.listing(
                    done.dir,
                    if full {
                        Listing::Listed
                    } else {
                        Listing::Partial
                    },
                );
            }
        }
        if !out.flush(false) {
            break;
        }
        out.status(queue.len() + inflight, false, None, false);
    }
    drop(job_tx);
}

/// A remote child's path: the folder's path, '/', the name.
fn remote_child(parent: &[u8], name: &[u8]) -> Vec<u8> {
    let mut p = parent.to_vec();
    if !p.ends_with(b"/") {
        p.push(b'/');
    }
    p.extend_from_slice(name);
    p
}

const MCP_TIMEOUT: Duration = Duration::from_secs(120);
/// How deep a remote backend is read by itself (then on demand).
const MCP_AUTO_DEPTH: u32 = 3;
/// And how many entries at most, by itself.
const MCP_BUDGET: u64 = 20_000;
/// Entries a page of a remote folder.
const MCP_PAGE: u32 = 5000;

fn remote_kind(e: &RemoteEntry) -> Kind {
    if e.is_link {
        Kind::Link
    } else if e.is_dir {
        Kind::Dir
    } else {
        Kind::File
    }
}

/// A first walk slower than this: the backend lists slowly - the rest is
/// read folder by folder as it is approached.
const MCP_SLOW: Duration = Duration::from_secs(8);

#[allow(clippy::too_many_arguments)]
fn walk_mcp(
    client: Arc<Client>,
    backend: String,
    root: String,
    lazy: bool,
    limits: Limits,
    mut out: Out,
    requests: Receiver<NodeId>,
    cancel: Arc<AtomicBool>,
) {
    let mut dirs: HashMap<NodeId, (Vec<u8>, u32)> = HashMap::new();
    dirs.insert(0, (root.as_bytes().to_vec(), 0));
    let mut queue = Line::new(None);
    let mut lazy = lazy;
    out.lazy = lazy;
    // first a shallow walk in one call (not for a backend read lazily);
    // whatever it does not settle is read folder by folder
    let asked = Instant::now();
    let first = (!lazy).then(|| {
        client.walk(
            &backend,
            &PathArg::Text(root.clone()),
            2,
            5000,
            0,
            MCP_TIMEOUT,
        )
    });
    if asked.elapsed() > MCP_SLOW {
        // (a slow backend: the rest as it is approached)
        lazy = true;
        out.lazy = true;
    }
    // (the walk's error, kept: said when the root cannot be read either)
    let mut first_error: Option<String> = None;
    match first {
        None => {
            queue.push_back(0);
        }
        Some(Ok(page)) if page.next_offset.is_none() => {
            out.skipped_names += page.rejected as u64;
            // (keyed by the paths as the server shows them; the folders'
            // real paths are their parent's and their raw names)
            let mut by_path: HashMap<String, NodeId> = HashMap::new();
            by_path.insert(root.trim_end_matches('/').to_string(), 0);
            let unreadable: HashSet<String> = page.unreadable.iter().cloned().collect();
            for e in page.entries {
                let full = e.path.trim_end_matches('/').to_string();
                let parent_path = match full.rfind('/') {
                    Some(0) => String::new(),
                    Some(i) => full[..i].to_string(),
                    None => continue,
                };
                let Some(&parent) = by_path.get(&parent_path) else {
                    continue;
                };
                // (deeper than asked: a server that ignores the depth)
                let Some((parent_raw, parent_depth)) = dirs.get(&parent).cloned() else {
                    continue;
                };
                if parent_depth >= 2 {
                    continue;
                }
                let kind = remote_kind(&e);
                if kind == Kind::File && !e.size_known {
                    out.unknown_sizes += 1;
                }
                let id = out.push(Entry {
                    parent,
                    name: crate::tree::os_from_bytes(&e.name).into_boxed_os_str(),
                    kind,
                    size: e.size,
                    alloc: e.size,
                    mtime: e.mtime,
                });
                if kind == Kind::Dir {
                    by_path.insert(full.clone(), id);
                    if unreadable.contains(&full) {
                        out.listing(id, Listing::Failed);
                    }
                    dirs.insert(id, (remote_child(&parent_raw, &e.name), parent_depth + 1));
                }
            }
            for (id, (_, depth)) in &dirs {
                if *depth < 2 {
                    out.listing(*id, Listing::Listed);
                } else if *depth < MCP_AUTO_DEPTH && !lazy {
                    queue.push_back(*id);
                }
            }
        }
        Some(Ok(_)) => {
            queue.push_back(0);
        }
        Some(Err(e)) if !client.is_alive() => {
            out.listing(0, Listing::Failed);
            out.flush(true);
            out.status(0, true, Some(e), true);
            return;
        }
        Some(Err(e)) => {
            first_error = Some(e);
            queue.push_back(0);
        }
    }
    out.flush(true);
    let mut reported_done = false;
    loop {
        if cancel.load(Ordering::Relaxed) || !client.is_alive() {
            break;
        }
        while let Ok(dir) = requests.try_recv() {
            if dirs.contains_key(&dir) && queue.ask(dir) {
                out.listing(dir, Listing::Pending);
            }
        }
        let Some(dir) = queue.pop() else {
            out.flush(true);
            if !reported_done {
                out.status(0, true, None, true);
                reported_done = true;
            }
            match requests.recv_timeout(Duration::from_millis(300)) {
                Ok(dir) if dirs.contains_key(&dir) && queue.ask(dir) => {
                    out.listing(dir, Listing::Pending);
                    reported_done = false;
                }
                Ok(_) | Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            continue;
        };
        // (being read, page by page: the window asks for it no more)
        out.listing(dir, Listing::Pending);
        let Some((path, depth)) = dirs.get(&dir).cloned() else {
            continue;
        };
        // the folder a page at a time: a folder of any size, no answer
        // over the bound, each page shown as it comes
        let mut offset = 0u64;
        let mut ended = Listing::Listed;
        loop {
            if out.entries >= limits.hard_cap as u64 {
                out.note = Some(format!(
                    "stopped at the limit of {} entries: the rest is not shown",
                    limits.hard_cap
                ));
                ended = Listing::Partial;
                break;
            }
            let asked = Instant::now();
            let got = client.list_page(
                &backend,
                &PathArg::from_bytes(&path),
                offset,
                MCP_PAGE,
                MCP_TIMEOUT,
            );
            if asked.elapsed() > MCP_SLOW && !lazy {
                // (a slow backend: from here on folder by folder as approached)
                lazy = true;
                out.lazy = true;
            }
            match got {
                Err(e) => {
                    let denied = e.to_ascii_lowercase().contains("permission");
                    ended = if denied {
                        Listing::Denied
                    } else {
                        Listing::Failed
                    };
                    if dir == 0 {
                        // the root cannot be read: said on the island
                        let why = match first_error.take() {
                            Some(w) if w != e => format!("{w}; {e}"),
                            _ => e,
                        };
                        out.listing(0, ended);
                        out.flush(true);
                        out.status(0, true, Some(why), true);
                        reported_done = true;
                    }
                    break;
                }
                Ok(page) => {
                    out.skipped_names += page.rejected as u64;
                    let n = page.entries.len() as u64;
                    for e in page.entries {
                        let kind = remote_kind(&e);
                        if kind == Kind::File && !e.size_known {
                            out.unknown_sizes += 1;
                        }
                        let child = remote_child(&path, &e.name);
                        let id = out.push(Entry {
                            parent: dir,
                            name: crate::tree::os_from_bytes(&e.name).into_boxed_os_str(),
                            kind,
                            size: e.size,
                            alloc: e.size,
                            mtime: e.mtime,
                        });
                        if kind == Kind::Dir && depth >= limits.max_depth {
                            out.listing(id, Listing::NotEntered);
                        } else if kind == Kind::Dir {
                            dirs.insert(id, (child, depth + 1));
                            if depth + 1 < MCP_AUTO_DEPTH && out.entries < MCP_BUDGET && !lazy {
                                queue.push_back(id);
                            }
                        }
                    }
                    out.flush(false);
                    match page.next_offset {
                        Some(next) if next > offset && n > 0 => offset = next,
                        _ => break,
                    }
                }
            }
        }
        if dir != 0 || ended == Listing::Listed || ended == Listing::Partial {
            out.listing(dir, ended);
        }
        out.flush(false);
        out.status(queue.len(), false, None, false);
    }
}

/// A small random number generator (xorshift64*), seeded.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 { 0 } else { self.next_u64() % n }
    }
}

const SYN_DIRS: &[&str] = &[
    "src",
    "assets",
    "build",
    "data",
    "docs",
    "lib",
    "tests",
    "vendor",
    "cache",
    "photos",
    "music",
    "videos",
    "backups",
    "logs",
    "projects",
    "archive",
    "models",
    "config",
    "tools",
    "scripts",
    "share",
    "bin",
    "include",
    "target",
    "node_modules",
    "renders",
    "raw",
    "export",
];
const SYN_EXT: &[&str] = &[
    "rs", "py", "c", "h", "js", "md", "txt", "pdf", "png", "jpg", "mp4", "mkv", "mp3", "flac",
    "zip", "tar.gz", "so", "o", "json", "csv", "toml", "yaml", "log", "db", "bin", "iso",
];

/// A made-up tree of `files` files, streamed like a walk: folders of
/// varied fan-out, names with many extensions, sizes spread over orders of
/// magnitude, times over the last years.
pub fn synthetic_entries(files: usize, seed: u64) -> Vec<Entry> {
    let mut rng = Rng::new(seed);
    let now = crate::layout::now_secs();
    let mut out: Vec<Entry> = Vec::with_capacity(files + files / 8);
    let mut queue: VecDeque<(NodeId, u32)> = VecDeque::from([(0, 0)]);
    let mut made = 0usize;
    let mut next_id: NodeId = 1;
    while made < files {
        let Some((dir, depth)) = queue.pop_front() else {
            queue.push_back((0, 0));
            continue;
        };
        let subdirs = if depth < 7 {
            rng.below(if depth == 0 { 12 } else { 7 }) + u64::from(depth < 2)
        } else {
            0
        };
        for _ in 0..subdirs {
            let name = format!(
                "{}-{}",
                SYN_DIRS[rng.below(SYN_DIRS.len() as u64) as usize],
                rng.below(1000)
            );
            out.push(Entry {
                parent: dir,
                name: OsString::from(name).into_boxed_os_str(),
                kind: Kind::Dir,
                size: 4096,
                alloc: 4096,
                mtime: now - rng.below(86_400 * 900) as i64,
            });
            queue.push_back((next_id, depth + 1));
            next_id += 1;
        }
        let n = (rng.below(60) + 2) as usize;
        for _ in 0..n.min(files - made) {
            let ext = SYN_EXT[rng.below(SYN_EXT.len() as u64) as usize];
            // log-uniform sizes: 100 B .. 4 GB, the big ones rare
            let size = (10f64.powf(2.0 + 7.6 * rng.unit().powf(2.2))) as u64;
            let age = (rng.unit().powf(3.0) * 86_400.0 * 1200.0) as i64;
            out.push(Entry {
                parent: dir,
                name: OsString::from(format!("file{:05}.{ext}", rng.below(100_000)))
                    .into_boxed_os_str(),
                kind: Kind::File,
                size,
                alloc: size,
                mtime: now - age,
            });
            next_id += 1;
            made += 1;
        }
    }
    out
}

fn synthetic(files: usize, seed: u64, out: Out) {
    emit(synthetic_entries(files, seed), out)
}

/// A made-up tree's entries (parents first) sent as a walk sends them.
fn emit(entries: Vec<Entry>, mut out: Out) {
    let dirs: Vec<NodeId> = std::iter::once(0)
        .chain(
            entries
                .iter()
                .enumerate()
                .filter(|(_, e)| e.kind == Kind::Dir)
                .map(|(i, _)| i as NodeId + 1),
        )
        .collect();
    for e in entries {
        if out.cancelled() {
            return;
        }
        out.push(e);
        if out.batch.entries.len() >= BATCH && !out.flush(true) {
            return;
        }
    }
    for d in dirs {
        out.listing(d, Listing::Listed);
    }
    out.flush(true);
    out.status(0, true, None, true);
}

/// The demo town's entries with made-up permissions (the same for every
/// user who runs the demo): its user's own files and folders, a few that
/// another user owns (read only), a few of root's it cannot read, a
/// world-writable one now and then - so its access view says something.
fn emit_demo(entries: Vec<Entry>, mut out: Out) {
    let me = Me {
        uid: 1000,
        gid: 1000,
        groups: vec![1000],
        first_person: 1000,
        override_all: false,
        read_all: false,
    };
    let dirs: Vec<NodeId> = std::iter::once(0)
        .chain(
            entries
                .iter()
                .enumerate()
                .filter(|(_, e)| e.kind == Kind::Dir)
                .map(|(i, _)| i as NodeId + 1),
        )
        .collect();
    for e in entries {
        if out.cancelled() {
            return;
        }
        let h = crate::math::hash32(e.name.as_encoded_bytes()) % 64;
        let (mode, uid) = match (e.kind, h) {
            (Kind::Dir, 0) => (0o040700, 0),
            (Kind::Dir, 1..=3) => (0o040755, 1001),
            (Kind::Dir, _) => (0o040755, 1000),
            (_, 0) => (0o100600, 0),
            (_, 1..=4) => (0o100644, 1001),
            (_, 5) => (0o100666, 1000),
            (_, 6) => (0o100444, 0),
            (_, _) => (0o100644, 1000),
        };
        let perm = Perm::unix(mode, uid, uid, e.kind, &me);
        out.push_with(e, perm);
        if out.batch.entries.len() >= BATCH && !out.flush(true) {
            return;
        }
    }
    for d in dirs {
        out.listing(d, Listing::Listed);
    }
    out.flush(true);
    out.status(0, true, None, true);
}

/// One of the system's trees, as read, sent as a walk sends it.
fn emit_system(r: crate::systree::Reading, mut out: Out) {
    // (ids: the root 0, the k-th found k + 1 - parents come first)
    for f in &r.found {
        if out.cancelled() {
            return;
        }
        out.push_with(
            Entry {
                parent: f.parent as NodeId,
                name: f.name.clone().into_boxed_os_str(),
                kind: f.kind,
                size: f.size,
                alloc: f.size,
                mtime: f.mtime,
            },
            f.perm,
        );
        if out.batch.entries.len() >= BATCH && !out.flush(true) {
            return;
        }
    }
    out.listing(0, r.root_listing.unwrap_or(Listing::Listed));
    for (k, f) in r.found.iter().enumerate() {
        if let Some(l) = f.listing {
            out.listing(k as NodeId + 1, l);
        }
    }
    out.note = r.note;
    out.flush(true);
    out.status(0, true, None, true);
}

/// Walks `source` to the end on this thread (the headless modes): the
/// tree, and the status at the end.
pub fn walk_blocking(
    source: Source,
    limits: Limits,
    root_name: &std::ffi::OsStr,
) -> (crate::tree::Tree, Status) {
    walk_blocking_with(source, limits, root_name, &mut |_| {})
}

/// [`walk_blocking`], telling `progress` the walk's status as it comes
/// (`--dump-city` says how far it got).
pub fn walk_blocking_with(
    source: Source,
    limits: Limits,
    root_name: &std::ffi::OsStr,
    progress: &mut dyn FnMut(&Status),
) -> (crate::tree::Tree, Status) {
    let (tx, rx) = channel();
    let walker = Walker::start(1, 1, source, limits, tx, Arc::new(|| {}));
    let mut tree = crate::tree::Tree::new(root_name, 0);
    let mut status = Status::default();
    loop {
        match rx.recv_timeout(Duration::from_secs(600)) {
            Ok(Msg {
                event: Event::Batch(b),
                ..
            }) => {
                tree.apply(b);
            }
            Ok(Msg {
                event: Event::Status(s),
                ..
            }) => {
                let done = s.done;
                progress(&s);
                status = s;
                if done {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    walker.stop();
    // whatever was sent before the status
    while let Ok(m) = rx.try_recv() {
        if let Event::Batch(b) = m.event {
            tree.apply(b);
        }
    }
    (tree, status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_read_only_mount_is_written_by_nobody() {
        // the mode may say "rw", the mount says no
        let p = Perm::plain(true, false);
        assert!(p.can(Perm::WRITE));
        assert!(!p.on_read_only().can(Perm::WRITE));
        assert!(p.on_read_only().can(Perm::READ));
        // (a read-only mount of this machine, where there is one: its
        // entries listed with no write)
        let Some(ro) = ["/usr/lib", "/etc", "/proc/sys", "/sys"]
            .iter()
            .map(Path::new)
            .find(|p| read_only_fs(p))
        else {
            eprintln!("no read-only mount here: only the rule checked");
            return;
        };
        let mut found = Vec::new();
        let want = Want {
            id: None,
            follow: true,
        };
        read_local(ro, ro, want, 200, None, PATH_MAX, |f, _| {
            found.extend(f);
            true
        })
        .unwrap();
        assert!(!found.is_empty());
        assert!(
            found.iter().all(|f| !f.perm.can(Perm::WRITE)),
            "{}",
            ro.display()
        );
    }
    use crate::testdir::Scratch;
    use serde_json::json;
    use std::ffi::OsStr;

    fn local(root: &Path) -> Source {
        Source::Local {
            root: root.to_path_buf(),
            skip: Vec::new(),
            auto_depth: None,
        }
    }

    fn find<'a>(t: &'a crate::tree::Tree, name: &str) -> Option<&'a crate::tree::Node> {
        t.nodes.iter().find(|n| &*n.name == OsStr::new(name))
    }

    #[test]
    fn walks_a_folder_with_links_loops_and_odd_names() {
        let dir = Scratch::new("walk");
        let root = dir.path();
        std::fs::create_dir_all(root.join("a/b/c")).unwrap();
        std::fs::write(root.join("a/one.txt"), b"12345").unwrap();
        std::fs::write(root.join("a/b/c/two.rs"), vec![0u8; 1000]).unwrap();
        // (names Windows refuses - a control character - and APFS - no
        // UTF-8: made where the file system takes them, always on Linux)
        let newline = crate::testdir::write_odd(root, OsStr::new("new\nline.txt"), b"x");
        #[cfg(unix)]
        let latin1 = {
            use std::os::unix::ffi::OsStrExt;
            crate::testdir::write_odd(root, OsStr::from_bytes(b"caf\xe9.bin"), b"yz")
        };
        #[cfg(unix)]
        {
            // a loop: a link back up, never followed
            std::os::unix::fs::symlink(root, root.join("a/b/loop")).unwrap();
            std::os::unix::fs::symlink("/nonexistent", root.join("dangling")).unwrap();
        }
        let (t, status) = walk_blocking(local(root), Limits::default(), OsStr::new("root"));
        assert!(status.done, "{status:?}");
        assert!(status.error.is_none());
        assert_eq!(find(&t, "one.txt").unwrap().size, 5);
        assert_eq!(find(&t, "two.rs").unwrap().size, 1000);
        assert_eq!(find(&t, "new\nline.txt").is_some(), newline);
        #[cfg(unix)]
        {
            assert_eq!(find(&t, "loop").unwrap().kind, Kind::Link);
            assert_eq!(find(&t, "dangling").unwrap().kind, Kind::Link);
            let raw = crate::tree::os_from_bytes(b"caf\xe9.bin");
            assert_eq!(t.nodes.iter().any(|n| *n.name == *raw), latin1);
        }
        // folders are read; the totals add up
        assert_eq!(find(&t, "c").unwrap().listing, Listing::Listed);
        // (a link's size is its target's length)
        let links: u64 = t
            .nodes
            .iter()
            .filter(|n| n.kind == Kind::Link && &*n.name == OsStr::new("loop"))
            .map(|n| n.size)
            .sum();
        assert_eq!(find(&t, "a").unwrap().total, 1005 + links);
        assert!(t.root().total >= 1005 + u64::from(newline));
        // paths come back from the chain
        let two = t
            .nodes
            .iter()
            .position(|n| &*n.name == OsStr::new("two.rs"))
            .unwrap();
        assert_eq!(t.local_path(root, two as NodeId), root.join("a/b/c/two.rs"));
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_without_permission_is_marked() {
        use std::os::unix::fs::PermissionsExt;
        let dir = Scratch::new("denied");
        let locked = dir.path().join("locked");
        std::fs::create_dir(&locked).unwrap();
        std::fs::write(locked.join("secret"), b"x").unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
        let (t, _) = walk_blocking(local(dir.path()), Limits::default(), OsStr::new("r"));
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
        let l = find(&t, "locked").unwrap();
        // (as root the folder can be read anyway)
        if !running_as_root() {
            assert_eq!(l.listing, Listing::Denied);
        }
    }

    #[cfg(unix)]
    #[test]
    fn the_walk_keeps_each_entry_s_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let dir = Scratch::new("perms");
        let p = dir.path();
        let set = |name: &str, mode: u32| {
            std::fs::write(p.join(name), b"x").unwrap();
            std::fs::set_permissions(p.join(name), std::fs::Permissions::from_mode(mode)).unwrap();
        };
        set("private", 0o000);
        set("suid", 0o4755);
        set("everyone", 0o666);
        std::fs::create_dir(p.join("shared")).unwrap();
        std::fs::set_permissions(p.join("shared"), std::fs::Permissions::from_mode(0o1777))
            .unwrap();
        std::os::unix::fs::symlink("/", p.join("up")).unwrap();
        let (t, _) = walk_blocking(local(p), Limits::default(), OsStr::new("r"));
        let perm = |n: &str| find(&t, n).unwrap().perm;
        use crate::tree::{Access, Owner, Special};
        assert_eq!(perm("private").owner(), Owner::Me);
        assert_eq!(perm("suid").special(Kind::File), Special::SetId);
        assert_eq!(perm("everyone").special(Kind::File), Special::WorldWritable);
        assert_eq!(perm("shared").special(Kind::Dir), Special::Sticky);
        // (a link: never followed - what it points to is not asked)
        assert_eq!(perm("up").access(Kind::Link), Access::Unknown);
        if !running_as_root() {
            assert_eq!(perm("private").access(Kind::File), Access::None);
        }
        std::fs::set_permissions(p.join("private"), std::fs::Permissions::from_mode(0o644))
            .unwrap();
        std::fs::set_permissions(p.join("shared"), std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// Whether the kernel lets this process past the modes (root with its
    /// capabilities - not root in a container without them).
    #[cfg(unix)]
    fn running_as_root() -> bool {
        let me = Me::current();
        me.override_all || me.read_all
    }

    #[test]
    fn huge_folders_are_read_in_part_and_budgets_leave_the_rest_unread() {
        let dir = Scratch::new("huge");
        let root = dir.path();
        for i in 0..300 {
            std::fs::write(root.join(format!("f{i}")), b"").unwrap();
        }
        std::fs::create_dir_all(root.join("deep/er/est")).unwrap();
        let limits = Limits {
            per_dir: 100,
            ..Limits::default()
        };
        let (t, _) = walk_blocking(local(root), limits, OsStr::new("r"));
        assert_eq!(t.root().listing, Listing::Partial);
        assert!(t.len() <= 1 + 100 + 3);
        // a budget: the first level only
        let limits = Limits {
            budget: 1,
            ..Limits::default()
        };
        let dir2 = Scratch::new("budget");
        std::fs::create_dir_all(dir2.path().join("a/b")).unwrap();
        let (t, _) = walk_blocking(local(dir2.path()), limits, OsStr::new("r"));
        assert_eq!(find(&t, "a").unwrap().listing, Listing::Unlisted);
    }

    #[test]
    fn a_folder_bigger_than_a_piece_is_read_whole() {
        // (a big folder streams in pieces of PIECE entries: none is cut)
        let dir = Scratch::new("big-folder");
        let n = PIECE * 2 + 500;
        for i in 0..n {
            std::fs::File::create(dir.path().join(format!("f{i:06}"))).unwrap();
        }
        let (t, status) = walk_blocking(local(dir.path()), Limits::default(), OsStr::new("r"));
        assert_eq!(t.root().children.len(), n);
        assert_eq!(t.root().listing, Listing::Listed);
        assert_eq!(status.note, None);
    }

    /// Walks `source` while asking for `dir` over and over (as the window
    /// does for a near folder not marked read): the tree it ends with.
    fn walk_while_asking(source: Source, dir: NodeId) -> crate::tree::Tree {
        let (tx, rx) = channel();
        let w = Walker::start(1, 1, source, Limits::default(), tx, Arc::new(|| {}));
        let mut t = crate::tree::Tree::new(OsStr::new("r"), 0);
        let start = Instant::now();
        loop {
            assert!(start.elapsed() < Duration::from_secs(60), "the walk ends");
            w.list(dir);
            match rx.recv_timeout(Duration::from_millis(2)) {
                Ok(Msg {
                    event: Event::Batch(b),
                    ..
                }) => assert!(t.apply(b)),
                Ok(Msg {
                    event: Event::Status(s),
                    ..
                }) if s.done => {
                    // (asked once more after the end: nothing more comes)
                    w.list(dir);
                    std::thread::sleep(Duration::from_millis(300));
                    while let Ok(m) = rx.try_recv() {
                        if let Event::Batch(b) = m.event {
                            assert!(t.apply(b));
                        }
                    }
                    return t;
                }
                _ => {}
            }
        }
    }

    #[test]
    fn a_big_folder_asked_for_while_it_streams_is_read_once() {
        let dir = Scratch::new("asked-while-read");
        let n = PIECE * 3 + 17;
        for i in 0..n {
            std::fs::File::create(dir.path().join(format!("f{i:06}"))).unwrap();
        }
        let (plain, _) = walk_blocking(local(dir.path()), Limits::default(), OsStr::new("r"));
        assert_eq!(plain.len(), n + 1);
        for round in 0..5 {
            let t = walk_while_asking(local(dir.path()), 0);
            assert_eq!(t.len(), plain.len(), "round {round}: every entry once");
            assert_eq!(t.root().children.len(), n);
        }
    }

    #[test]
    fn a_paged_remote_folder_asked_for_while_it_streams_is_read_once() {
        // a folder of 6012 entries, 2000 a page, each page slow
        let server = || {
            Arc::new(crate::mcp::tests::tool_server(|name, args| {
                let all: Vec<serde_json::Value> = (0..6012)
                    .map(|i| json!({"path": format!("/f{i}"), "name": format!("f{i}"), "size": 1}))
                    .collect();
                let offset = args["offset"].as_u64().unwrap_or(0) as usize;
                let v = match name {
                    "walk_tree" => {
                        std::thread::sleep(Duration::from_millis(60));
                        let page: Vec<_> = all.iter().skip(offset).take(2000).cloned().collect();
                        let next = (offset + page.len() < all.len()).then_some(offset + page.len());
                        json!({"entries": page, "next_offset": next})
                    }
                    _ => json!(all),
                };
                json!({"content": [{"type": "text", "text": v.to_string()}], "isError": false})
            }))
        };
        let source = |client| Source::Mcp {
            client,
            backend: "b".into(),
            root: "/".into(),
            lazy: false,
        };
        let (plain, _) = walk_blocking(source(server()), Limits::default(), OsStr::new("/"));
        assert_eq!(plain.len(), 6013);
        for round in 0..3 {
            let t = walk_while_asking(source(server()), 0);
            assert_eq!(t.len(), plain.len(), "round {round}: every entry once");
        }
    }

    #[test]
    fn the_limit_of_all_is_said() {
        let dir = Scratch::new("hard-cap");
        for i in 0..3000 {
            std::fs::File::create(dir.path().join(format!("f{i}"))).unwrap();
        }
        let limits = Limits {
            hard_cap: 1000,
            ..Limits::default()
        };
        let (t, status) = walk_blocking(local(dir.path()), limits, OsStr::new("r"));
        assert!(t.len() <= 1001);
        assert_eq!(t.root().listing, Listing::Partial);
        assert!(
            status.note.as_deref().is_some_and(|n| n.contains("1000")),
            "{:?}",
            status.note
        );
    }

    #[cfg(unix)]
    #[test]
    fn folders_past_the_length_of_a_path_are_read() {
        let _one = one_deep_walk();
        // (1500 levels: the path is longer than PATH_MAX; read folder by
        // folder, relative)
        let dir = Scratch::new("past-path-max");
        let made = make_deep(dir.path(), 1500);
        let limits = Limits {
            max_depth: 4000,
            ..Limits::default()
        };
        let (t, status) = walk_blocking(local(dir.path()), limits, OsStr::new("r"));
        assert!(status.error.is_none(), "{status:?}");
        let b = t
            .nodes
            .iter()
            .position(|n| n.name.as_ref() == OsStr::new("bottom.txt"))
            .expect("found at the bottom");
        assert_eq!(t.depth(b as NodeId), made + 1);
        assert!(
            t.nodes
                .iter()
                .all(|n| n.kind != Kind::Dir || n.listing == Listing::Listed)
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_chain_thousands_deep_costs_a_call_a_folder() {
        let _one = one_deep_walk();
        // (2500 levels, far past the length of a path: read from the
        // nearest open folder above, never all the names from / again - not
        // quadratic)
        let dir = Scratch::new("deep-chain");
        let made = make_deep(dir.path(), 2500);
        let before = deep::OPENED.load(std::sync::atomic::Ordering::Relaxed);
        let t0 = std::time::Instant::now();
        let limits = Limits {
            max_depth: 4000,
            ..Limits::default()
        };
        let (t, status) = walk_blocking(local(dir.path()), limits, OsStr::new("r"));
        assert!(status.error.is_none(), "{status:?}");
        assert!(
            t.nodes
                .iter()
                .any(|n| n.name.as_ref() == OsStr::new("bottom.txt"))
        );
        let opened = deep::OPENED.load(std::sync::atomic::Ordering::Relaxed) - before;
        // (a few calls a deep folder - its own name, the readers taking
        // turns, a start from the root for each - never one per level above it:
        // the former way took millions here)
        assert!(opened < made * 8, "{opened} calls for {made} levels");
        eprintln!(
            "{made} levels in {:?}, {opened} folders opened one by one",
            t0.elapsed()
        );
    }

    /// Held by each test whose walk opens folders name by name (a chain
    /// past a PATH_MAX - macOS's 1024 too): one at a time, the count of
    /// [`deep::OPENED`] is one walk's.
    #[cfg(unix)]
    fn one_deep_walk() -> std::sync::MutexGuard<'static, ()> {
        static DEEP: Mutex<()> = Mutex::new(());
        DEEP.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// A chain of `levels` folders "dd" below `root` with bottom.txt at its
    /// end, each made relative to the one above (no path is ever too long);
    /// the levels made.
    #[cfg(unix)]
    fn make_deep(root: &Path, levels: usize) -> usize {
        deep_chain(root, levels, c"dd")
    }

    /// A chain of `levels` folders named `name` below `root`, bottom.txt
    /// at its end; the levels made.
    #[cfg(unix)]
    fn deep_chain(root: &Path, levels: usize, name: &std::ffi::CStr) -> usize {
        use std::os::unix::ffi::OsStrExt;
        let c = std::ffi::CString::new(root.as_os_str().as_bytes()).unwrap();
        // SAFETY: plain descriptor calls on NUL-ended names
        unsafe {
            let mut fd = libc::open(c.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY);
            assert!(fd >= 0);
            for _ in 0..levels {
                assert_eq!(libc::mkdirat(fd, name.as_ptr(), 0o755), 0);
                let next = libc::openat(fd, name.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY);
                assert!(next >= 0);
                libc::close(fd);
                fd = next;
            }
            let f = libc::openat(
                fd,
                c"bottom.txt".as_ptr(),
                libc::O_CREAT | libc::O_WRONLY,
                0o644,
            );
            assert!(f >= 0);
            libc::close(f);
            libc::close(fd);
        }
        levels
    }

    #[test]
    fn folders_hundreds_deep_are_read_to_the_bottom() {
        let dir = Scratch::new("deep");
        let mut p = dir.path().to_path_buf();
        for _ in 0..400 {
            p.push("d");
        }
        std::fs::create_dir_all(&p).unwrap();
        std::fs::write(p.join("bottom.txt"), b"x").unwrap();
        let (t, _) = walk_blocking(local(dir.path()), Limits::default(), OsStr::new("r"));
        let b = t
            .nodes
            .iter()
            .position(|n| n.name.as_ref() == OsStr::new("bottom.txt"))
            .expect("found at the bottom");
        assert_eq!(t.depth(b as NodeId), 401);
        assert!(
            t.nodes
                .iter()
                .all(|n| n.kind != Kind::Dir || n.listing == Listing::Listed)
        );
    }

    #[test]
    fn a_folder_is_read_when_asked() {
        let dir = Scratch::new("lazy");
        std::fs::create_dir_all(dir.path().join("a/b")).unwrap();
        std::fs::write(dir.path().join("a/b/f"), b"abc").unwrap();
        let (tx, rx) = channel();
        let w = Walker::start(
            7,
            1,
            Source::Local {
                root: dir.path().to_path_buf(),
                skip: vec![],
                auto_depth: Some(1),
            },
            Limits::default(),
            tx,
            Arc::new(|| {}),
        );
        let mut t = crate::tree::Tree::new(OsStr::new("r"), 0);
        let mut asked = false;
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            let Ok(m) = rx.recv_timeout(Duration::from_millis(100)) else {
                continue;
            };
            assert_eq!(m.island, 7);
            match m.event {
                Event::Batch(b) => assert!(t.apply(b)),
                Event::Status(s) if s.done => {
                    let a = t
                        .nodes
                        .iter()
                        .position(|n| &*n.name == OsStr::new("a"))
                        .unwrap();
                    if !asked {
                        assert_eq!(t.nodes[a].listing, Listing::Unlisted);
                        w.list(a as NodeId);
                        asked = true;
                    } else if let Some(b) = t.nodes.iter().position(|n| &*n.name == OsStr::new("b"))
                    {
                        if t.nodes[b].listing == Listing::Unlisted {
                            w.list(b as NodeId);
                        } else {
                            break;
                        }
                    }
                }
                _ => {}
            }
        }
        assert_eq!(find(&t, "f").map(|n| n.size), Some(3));
    }

    /// Walks `island` (its first level), swaps its folder `x` by `swap`,
    /// asks for `x` and gives the tree and x's listing.
    #[cfg(unix)]
    fn swapped_then_asked(island: &Path, swap: impl FnOnce(&Path)) -> (crate::tree::Tree, Listing) {
        let (tx, rx) = channel();
        let w = Walker::start(
            8,
            1,
            Source::Local {
                root: island.to_path_buf(),
                skip: vec![],
                auto_depth: Some(1),
            },
            Limits::default(),
            tx,
            Arc::new(|| {}),
        );
        let mut t = crate::tree::Tree::new(OsStr::new("r"), 0);
        let mut swap = Some(swap);
        let mut x = None;
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline {
            let Ok(m) = rx.recv_timeout(Duration::from_millis(100)) else {
                continue;
            };
            match m.event {
                Event::Batch(b) => assert!(t.apply(b)),
                Event::Status(s) if s.done => {
                    let Some(id) = x else {
                        let id = t.nodes.iter().position(|n| &*n.name == OsStr::new("x"));
                        let id = id.expect("x seen") as NodeId;
                        assert_eq!(t.nodes[id as usize].listing, Listing::Unlisted);
                        (swap.take().expect("once"))(&island.join("x"));
                        w.list(id);
                        x = Some(id);
                        continue;
                    };
                    let l = t.nodes[id as usize].listing;
                    if l != Listing::Unlisted && l != Listing::Pending {
                        break;
                    }
                }
                _ => {}
            }
        }
        let l = t.nodes[x.expect("asked") as usize].listing;
        (t, l)
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_swapped_for_a_link_is_not_read_through_it() {
        // (seen as a folder, read later on demand: swapped meanwhile for a
        // link to a folder outside the island - "links listed, never
        // followed")
        let dir = Scratch::new("swap-link");
        let island = dir.path().join("island");
        let outside = dir.path().join("outside");
        std::fs::create_dir_all(island.join("x")).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("SECRET-OUTSIDE.txt"), b"not in the island").unwrap();
        let (t, l) = swapped_then_asked(&island, |x| {
            std::fs::remove_dir(x).unwrap();
            std::os::unix::fs::symlink(&outside, x).unwrap();
        });
        assert!(
            find(&t, "SECRET-OUTSIDE.txt").is_none(),
            "read through the link"
        );
        assert_eq!(l, Listing::Failed);
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_swapped_for_another_moved_in_is_not_read() {
        // (no link at all: another folder renamed into its place - its
        // device and inode are not the ones the walk saw)
        let dir = Scratch::new("swap-move");
        let island = dir.path().join("island");
        let outside = dir.path().join("outside");
        std::fs::create_dir_all(island.join("x")).unwrap();
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("SECRET-OUTSIDE.txt"), b"moved in").unwrap();
        let (t, l) = swapped_then_asked(&island, |x| {
            std::fs::remove_dir(x).unwrap();
            std::fs::rename(&outside, x).unwrap();
        });
        assert!(
            find(&t, "SECRET-OUTSIDE.txt").is_none(),
            "another folder read"
        );
        assert_eq!(l, Listing::Failed);
        // (the folder left as it was is read)
        let dir = Scratch::new("swap-none");
        let island = dir.path().join("island");
        std::fs::create_dir_all(island.join("x")).unwrap();
        std::fs::write(island.join("x/kept.txt"), b"x").unwrap();
        let (t, l) = swapped_then_asked(&island, |_| {});
        assert!(find(&t, "kept.txt").is_some());
        assert_eq!(l, Listing::Listed);
    }

    #[cfg(unix)]
    #[test]
    fn a_root_named_through_a_link_is_read() {
        // (the island's own root as it was named - a link to a folder - is
        // followed; only the folders below are not)
        let dir = Scratch::new("root-link");
        std::fs::create_dir_all(dir.path().join("real/sub")).unwrap();
        std::fs::write(dir.path().join("real/sub/f.txt"), b"abc").unwrap();
        std::os::unix::fs::symlink(dir.path().join("real"), dir.path().join("link")).unwrap();
        let (t, status) = walk_blocking(
            local(&dir.path().join("link")),
            Limits::default(),
            OsStr::new("r"),
        );
        assert!(status.error.is_none(), "{status:?}");
        assert_eq!(find(&t, "f.txt").map(|n| n.size), Some(3));
    }

    #[cfg(unix)]
    #[test]
    fn folders_past_the_deepest_level_are_marked_not_entered() {
        let _one = one_deep_walk();
        // (a chain 1100 deep: read to the default's 1024 levels, the next
        // folder shown as not entered)
        let dir = Scratch::new("past-max-depth");
        deep_chain(dir.path(), 1100, c"d");
        let (t, status) = walk_blocking(local(dir.path()), Limits::default(), OsStr::new("r"));
        assert!(status.error.is_none(), "{status:?}");
        let deepest = (0..t.len() as NodeId).max_by_key(|&i| t.depth(i)).unwrap();
        assert_eq!(t.depth(deepest), MAX_DEPTH as usize + 1);
        assert_eq!(t.nodes[deepest as usize].listing, Listing::NotEntered);
        assert!(find(&t, "bottom.txt").is_none());
        assert!(
            t.nodes
                .iter()
                .filter(|n| n.kind == Kind::Dir && n.listing != Listing::NotEntered)
                .all(|n| n.listing == Listing::Listed)
        );
    }

    /// A chain past macOS's PATH_MAX (1024) below a root named through a
    /// link (macOS's temporary folder lies below the link /var), walked
    /// as macOS walks it: past 1024 bytes name by name from the root.
    /// (Before: whole paths up to 3000 bytes - refused there past 1024, the
    /// walk ended 473 levels down - and a start from /, refused at /var.)
    #[cfg(unix)]
    #[test]
    fn a_chain_past_macos_s_path_max_below_a_linked_root_is_read() {
        let _one = one_deep_walk();
        let dir = Scratch::new("macos-path-max");
        let real = dir.path().join("real");
        std::fs::create_dir(&real).unwrap();
        let made = deep_chain(&real, 1100, c"d");
        let linked = dir.path().join("linked");
        std::os::unix::fs::symlink(&real, &linked).unwrap();
        // (the chain reaches past 1024 bytes well before the deepest level)
        assert!(linked.as_os_str().len() + 2 * 600 > 1024);
        let macos = Limits {
            path_max: 1024,
            ..Limits::default()
        };
        // the default's deepest level reached, the next not entered
        let before = deep::OPENED.load(std::sync::atomic::Ordering::Relaxed);
        let (t, status) = walk_blocking(local(&linked), macos, OsStr::new("r"));
        assert!(status.error.is_none(), "{status:?}");
        // (every folder past 1024 bytes opened name by name: one call
        // each at least)
        let long = (1..=MAX_DEPTH as usize)
            .filter(|d| linked.as_os_str().len() + 2 * d >= 1024)
            .count();
        let opened = deep::OPENED.load(std::sync::atomic::Ordering::Relaxed) - before;
        assert!(opened >= long, "{opened} opened name by name, {long} long");
        let deepest = (0..t.len() as NodeId).max_by_key(|&i| t.depth(i)).unwrap();
        assert_eq!(t.depth(deepest), MAX_DEPTH as usize + 1);
        assert_eq!(t.nodes[deepest as usize].listing, Listing::NotEntered);
        assert!(
            t.nodes
                .iter()
                .filter(|n| n.kind == Kind::Dir && n.listing != Listing::NotEntered)
                .all(|n| n.listing == Listing::Listed)
        );
        // deeper allowed: to the bottom
        let (t, status) = walk_blocking(
            local(&linked),
            Limits {
                max_depth: 4000,
                ..macos
            },
            OsStr::new("r"),
        );
        assert!(status.error.is_none(), "{status:?}");
        let b = t
            .nodes
            .iter()
            .position(|n| n.name.as_ref() == OsStr::new("bottom.txt"))
            .expect("found at the bottom");
        assert_eq!(t.depth(b as NodeId), made + 1);
        assert!(
            t.nodes
                .iter()
                .all(|n| n.kind != Kind::Dir || n.listing == Listing::Listed)
        );
    }

    /// A path the system calls too long though the walk took it for short
    /// enough (a limit it did not know: ENAMETOOLONG) is opened name by
    /// name from the root all the same - here Linux's own 4096, the walk
    /// told of none.
    #[cfg(unix)]
    #[test]
    fn a_path_the_system_calls_too_long_is_opened_name_by_name() {
        let _one = one_deep_walk();
        let dir = Scratch::new("too-long");
        let real = dir.path().join("real");
        std::fs::create_dir(&real).unwrap();
        // (1500 levels of "dd": 4500 bytes, past any PATH_MAX)
        let made = make_deep(&real, 1500);
        let linked = dir.path().join("linked");
        std::os::unix::fs::symlink(&real, &linked).unwrap();
        let limits = Limits {
            path_max: usize::MAX,
            max_depth: 4000,
            ..Limits::default()
        };
        let (t, status) = walk_blocking(local(&linked), limits, OsStr::new("r"));
        assert!(status.error.is_none(), "{status:?}");
        let b = t
            .nodes
            .iter()
            .position(|n| n.name.as_ref() == OsStr::new("bottom.txt"))
            .expect("found at the bottom");
        assert_eq!(t.depth(b as NodeId), made + 1);
        assert!(
            t.nodes
                .iter()
                .all(|n| n.kind != Kind::Dir || n.listing == Listing::Listed)
        );
    }

    #[test]
    fn a_missing_root_is_said_not_thrown() {
        let (t, status) = walk_blocking(
            local(Path::new("/nonexistent/afm")),
            Limits::default(),
            OsStr::new("x"),
        );
        assert!(status.error.is_some());
        assert_eq!(t.len(), 1);
    }

    #[test]
    fn walks_an_mcp_backend() {
        let client = Arc::new(crate::mcp::tests::fake_server(true));
        let (t, status) = walk_blocking(
            Source::Mcp {
                client,
                backend: "sftp-1".into(),
                root: "/".into(),
                lazy: false,
            },
            Limits::default(),
            OsStr::new("/"),
        );
        assert!(status.done);
        let names: Vec<String> = t
            .nodes
            .iter()
            .map(|n| n.name.to_string_lossy().into_owned())
            .collect();
        for want in ["a", "x.txt", "deep", "y.bin", "z.png"] {
            assert!(names.contains(&want.to_string()), "{want} in {names:?}");
        }
        assert_eq!(find(&t, "y.bin").unwrap().size, 2048);
        assert_eq!(t.root().total, 11 + 2048 + 99);
    }

    #[test]
    fn a_failing_remote_walk_is_said_on_the_island() {
        let client = Arc::new(crate::mcp::tests::tool_server(|name, _| {
            let text = match name {
                "walk_tree" => "walk failed: boom",
                _ => "no such folder",
            };
            json!({"content": [{"type": "text", "text": text}], "isError": true})
        }));
        let (t, status) = walk_blocking(
            Source::Mcp {
                client,
                backend: "b".into(),
                root: "/gone".into(),
                lazy: false,
            },
            Limits::default(),
            OsStr::new("/gone"),
        );
        assert!(status.done);
        let e = status.error.expect("an error, not an empty island");
        assert_eq!(e, "walk failed: boom");
        assert_eq!(t.root().listing, Listing::Failed);
    }

    #[test]
    fn remote_names_that_reach_outside_are_left_out_and_counted() {
        let client = Arc::new(crate::mcp::tests::tool_server(|name, _| {
            let entries = json!([
                {"path": "/ok.txt", "name": "ok.txt", "size": 5},
                {"path": "/../../etc/passwd", "name": "../../etc/passwd", "size": 1},
                {"path": "/a/b", "name": "a/b", "size": 1},
            ]);
            let v = match name {
                "walk_tree" => json!({"entries": entries, "next_offset": null}),
                _ => entries,
            };
            json!({"content": [{"type": "text", "text": v.to_string()}], "isError": false})
        }));
        let (t, status) = walk_blocking(
            Source::Mcp {
                client,
                backend: "b".into(),
                root: "/".into(),
                lazy: false,
            },
            Limits::default(),
            OsStr::new("/"),
        );
        let names: Vec<String> = t
            .nodes
            .iter()
            .skip(1)
            .map(|n| n.name.to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["ok.txt"]);
        assert!(status.skipped_names >= 2, "{}", status.skipped_names);
    }

    #[test]
    fn synthetic_trees_are_the_same_each_time() {
        let a = synthetic_entries(5000, 3);
        let b = synthetic_entries(5000, 3);
        assert_eq!(a.len(), b.len());
        assert_eq!(a.iter().filter(|e| e.kind != Kind::Dir).count(), 5000);
        let (t, s) = walk_blocking(
            Source::Synthetic {
                files: 5000,
                seed: 3,
            },
            Limits::default(),
            OsStr::new("syn"),
        );
        assert!(s.done);
        assert_eq!(t.root().count, 5000);
        assert_eq!(t.len(), a.len() + 1);
    }
}
