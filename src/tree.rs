//! What a walk found: one tree per island, its nodes in an arena (a node's
//! id is its index; children only ever after their parent). The walkers
//! allocate the ids - each batch says where it starts - and the window
//! applies the batches in order, so both agree without a lock.
//!
//! Every directory knows the bytes, files and newest change below it (kept
//! up to date as entries arrive: the city's treemap and the glow read them).
//! Names are kept as the system gives them (`OsStr`: bytes that are no
//! UTF-8, newlines and the like are kept, and shown escaped).

use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

pub type NodeId = u32;
/// No node (the root's parent).
pub const NONE: NodeId = u32::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Kind {
    Dir = 0,
    File = 1,
    /// A symbolic link (never followed: no loops).
    Link = 2,
    /// A device, a socket, a pipe.
    Other = 3,
}

impl Kind {
    pub fn from_u8(v: u8) -> Option<Kind> {
        Some(match v {
            0 => Kind::Dir,
            1 => Kind::File,
            2 => Kind::Link,
            3 => Kind::Other,
            _ => return None,
        })
    }
}

/// How far a directory has been read.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Listing {
    /// Not read yet (lazily, when the camera comes near, or past a cap).
    Unlisted = 0,
    /// Asked for; the answer is on its way.
    Pending = 1,
    /// Read in part (a huge folder past the per-folder cap).
    Partial = 2,
    Listed = 3,
    /// Permission denied.
    Denied = 4,
    /// Another error (gone meanwhile, I/O, a remote error).
    Failed = 5,
    /// Not entered on purpose: another file system's mountpoint (its own
    /// island), or another device.
    Skipped = 6,
    /// Not entered on purpose: deeper than is read (/proc's tables, /sys
    /// past its third level; a walk past its deepest level).
    NotEntered = 7,
}

impl Listing {
    pub fn from_u8(v: u8) -> Option<Listing> {
        Some(match v {
            0 => Listing::Unlisted,
            1 => Listing::Pending,
            2 => Listing::Partial,
            3 => Listing::Listed,
            4 => Listing::Denied,
            5 => Listing::Failed,
            6 => Listing::Skipped,
            7 => Listing::NotEntered,
            _ => return None,
        })
    }
    pub fn label(self) -> String {
        match self {
            Listing::Unlisted => t!("tree.listing.unlisted"),
            Listing::Pending => t!("tree.listing.pending"),
            Listing::Partial => t!("tree.listing.partial"),
            Listing::Listed => t!("tree.listing.listed"),
            Listing::Denied => t!("tree.listing.denied"),
            Listing::Failed => t!("tree.listing.failed"),
            Listing::Skipped => t!("tree.listing.skipped"),
            Listing::NotEntered => t!("tree.listing.not_entered"),
        }
    }
}

/// What kind of file, by its name: the building's colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FileType {
    Folder = 0,
    Code = 1,
    Document = 2,
    Image = 3,
    Video = 4,
    Audio = 5,
    Archive = 6,
    Binary = 7,
    Data = 8,
    Config = 9,
    Other = 10,
}

pub const FILE_TYPES: [FileType; 11] = [
    FileType::Folder,
    FileType::Code,
    FileType::Document,
    FileType::Image,
    FileType::Video,
    FileType::Audio,
    FileType::Archive,
    FileType::Binary,
    FileType::Data,
    FileType::Config,
    FileType::Other,
];

impl FileType {
    pub fn from_u8(v: u8) -> FileType {
        FILE_TYPES
            .get(v as usize)
            .copied()
            .unwrap_or(FileType::Other)
    }
    pub fn label(self) -> String {
        match self {
            FileType::Folder => t!("tree.type.folder"),
            FileType::Code => t!("tree.type.code"),
            FileType::Document => t!("tree.type.document"),
            FileType::Image => t!("tree.type.image"),
            FileType::Video => t!("tree.type.video"),
            FileType::Audio => t!("tree.type.audio"),
            FileType::Archive => t!("tree.type.archive"),
            FileType::Binary => t!("tree.type.binary"),
            FileType::Data => t!("tree.type.data"),
            FileType::Config => t!("tree.type.config"),
            FileType::Other => t!("tree.type.misc"),
        }
    }

    /// By the name's extension (any case).
    pub fn of_name(name: &OsStr) -> FileType {
        let bytes = name.as_encoded_bytes();
        let Some(dot) = bytes.iter().rposition(|&b| b == b'.') else {
            return FileType::Other;
        };
        if dot == 0 || bytes.len() - dot > 12 {
            // a dot file without extension (".bashrc") is configuration
            return if dot == 0 {
                FileType::Config
            } else {
                FileType::Other
            };
        }
        let mut ext = [0u8; 12];
        let raw = &bytes[dot + 1..];
        for (o, b) in ext.iter_mut().zip(raw) {
            *o = b.to_ascii_lowercase();
        }
        let ext = &ext[..raw.len()];
        match ext {
            b"rs" | b"c" | b"h" | b"cc" | b"cpp" | b"hpp" | b"cxx" | b"py" | b"js" | b"ts"
            | b"tsx" | b"jsx" | b"go" | b"java" | b"kt" | b"swift" | b"rb" | b"php" | b"sh"
            | b"bash" | b"zsh" | b"pl" | b"lua" | b"cs" | b"scala" | b"hs" | b"ml" | b"wgsl"
            | b"glsl" | b"sql" | b"html" | b"css" | b"scss" | b"vue" | b"m" | b"mm" | b"s"
            | b"asm" | b"zig" | b"nim" | b"dart" | b"ex" | b"exs" | b"erl" | b"clj" | b"r"
            | b"jl" | b"f90" | b"pyi" | b"mk" | b"cmake" => FileType::Code,
            b"txt" | b"md" | b"rst" | b"pdf" | b"doc" | b"docx" | b"odt" | b"rtf" | b"tex"
            | b"epub" | b"xls" | b"xlsx" | b"ods" | b"ppt" | b"pptx" | b"odp" | b"org"
            | b"adoc" | b"man" | b"1" | b"info" => FileType::Document,
            b"png" | b"jpg" | b"jpeg" | b"gif" | b"bmp" | b"webp" | b"tif" | b"tiff" | b"svg"
            | b"ico" | b"heic" | b"avif" | b"raw" | b"cr2" | b"nef" | b"psd" | b"xcf" => {
                FileType::Image
            }
            b"mp4" | b"mkv" | b"avi" | b"mov" | b"webm" | b"wmv" | b"flv" | b"m4v" | b"mpg"
            | b"mpeg" | b"ts2" | b"3gp" => FileType::Video,
            b"mp3" | b"flac" | b"ogg" | b"opus" | b"wav" | b"aac" | b"m4a" | b"wma" | b"aiff"
            | b"aif" | b"alac" | b"mid" | b"midi" => FileType::Audio,
            b"zip" | b"tar" | b"gz" | b"tgz" | b"bz2" | b"xz" | b"zst" | b"7z" | b"rar" | b"lz"
            | b"lz4" | b"lzma" | b"cab" | b"deb" | b"rpm" | b"jar" | b"whl" | b"crate" | b"iso"
            | b"img" | b"dmg" | b"apk" | b"appimage" | b"snap" | b"pack" | b"qcow2" | b"vmdk"
            | b"vdi" => FileType::Archive,
            b"so" | b"dll" | b"exe" | b"o" | b"a" | b"lib" | b"dylib" | b"bin" | b"elf"
            | b"wasm" | b"pyc" | b"class" | b"rlib" | b"rmeta" | b"ko" | b"efi" | b"sys"
            | b"msi" => FileType::Binary,
            b"json" | b"csv" | b"tsv" | b"xml" | b"db" | b"sqlite" | b"sqlite3" | b"parquet"
            | b"arrow" | b"h5" | b"hdf5" | b"npy" | b"npz" | b"pkl" | b"log" | b"dat"
            | b"jsonl" | b"ndjson" | b"avro" | b"idx" | b"mdb" => FileType::Data,
            b"toml" | b"yaml" | b"yml" | b"ini" | b"conf" | b"cfg" | b"lock" | b"env"
            | b"properties" | b"plist" | b"desktop" | b"service" | b"rules" | b"config"
            | b"gitignore" | b"editorconfig" => FileType::Config,
            _ => FileType::Other,
        }
    }
}

/// Whose an entry is, seen from the user running the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Owner {
    /// Not known (a remote backend, Windows, a failed lstat).
    Unknown = 0,
    /// The user's own.
    Me = 1,
    /// root's (uid 0).
    Root = 2,
    /// A system user's (a uid below the first person's: daemons,
    /// `nobody`, ...).
    System = 3,
    /// Another person's.
    Other = 4,
}

impl Owner {
    pub fn from_u8(v: u8) -> Owner {
        match v {
            1 => Owner::Me,
            2 => Owner::Root,
            3 => Owner::System,
            4 => Owner::Other,
            _ => Owner::Unknown,
        }
    }
    pub fn label(self) -> String {
        match self {
            Owner::Unknown => t!("tree.owner.unknown"),
            Owner::Me => t!("tree.owner.me"),
            Owner::Root => t!("tree.owner.root"),
            Owner::System => t!("tree.owner.system"),
            Owner::Other => t!("tree.owner.another"),
        }
    }
}

/// An entry's permissions as the walk saw them (`lstat`, never through a
/// link): the permission bits of its mode, whose it is, and what the user
/// may do with it - worked out from the mode, the owner, the group and
/// the user's groups (no file is opened for it).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Perm {
    /// The mode's low twelve bits (`0o7777`: set-user-id, set-group-id,
    /// sticky, and rwx for owner, group, others); 0 where not known.
    pub mode: u16,
    /// [`Owner`] as a byte.
    pub owner: u8,
    /// What the user may do: [`Perm::READ`], [`Perm::WRITE`],
    /// [`Perm::EXEC`]; [`Perm::KNOWN`] when it is known at all.
    pub may: u8,
}

impl Perm {
    pub const READ: u8 = 1;
    pub const WRITE: u8 = 2;
    pub const EXEC: u8 = 4;
    pub const KNOWN: u8 = 0x80;
    /// The mode bits are the system's (Unix; a Windows entry has none).
    pub const MODE: u8 = 0x40;

    pub fn owner(self) -> Owner {
        Owner::from_u8(self.owner)
    }
    /// The same on a file system mounted read-only: whatever the mode
    /// says, nobody writes there.
    pub fn on_read_only(mut self) -> Perm {
        if self.known() {
            self.may &= !Perm::WRITE;
        }
        self
    }
    pub fn known(self) -> bool {
        self.may & Perm::KNOWN != 0
    }
    pub fn can(self, what: u8) -> bool {
        self.known() && self.may & what == what
    }
    pub fn has_mode(self) -> bool {
        self.may & Perm::MODE != 0
    }
    pub fn setuid(self) -> bool {
        self.has_mode() && self.mode & 0o4000 != 0
    }
    pub fn setgid(self) -> bool {
        self.has_mode() && self.mode & 0o2000 != 0
    }
    pub fn sticky(self) -> bool {
        self.has_mode() && self.mode & 0o1000 != 0
    }
    pub fn world_writable(self) -> bool {
        self.has_mode() && self.mode & 0o002 != 0
    }
    pub fn executable(self) -> bool {
        self.has_mode() && self.mode & 0o111 != 0
    }

    /// From a Unix mode, owner and group, for `me`.
    pub fn unix(mode: u32, uid: u32, gid: u32, kind: Kind, me: &Me) -> Perm {
        let owner = if uid == me.uid {
            Owner::Me
        } else if uid == 0 {
            Owner::Root
        } else if uid < me.first_person {
            Owner::System
        } else {
            Owner::Other
        };
        let bits = mode & 0o7777;
        let may = if kind == Kind::Link {
            // (a link's own bits say nothing: it is never followed)
            0
        } else if me.override_all {
            // CAP_DAC_OVERRIDE (root, as a rule): reads and writes all,
            // runs what anyone may run, enters every folder
            let x = kind == Kind::Dir || bits & 0o111 != 0;
            Perm::READ | Perm::WRITE | if x { Perm::EXEC } else { 0 }
        } else {
            let class = if uid == me.uid {
                (bits >> 6) & 7
            } else if me.in_group(gid) {
                (bits >> 3) & 7
            } else {
                bits & 7
            };
            let mut m = 0;
            if class & 4 != 0 {
                m |= Perm::READ;
            }
            if class & 2 != 0 {
                m |= Perm::WRITE;
            }
            if class & 1 != 0 {
                m |= Perm::EXEC;
            }
            // CAP_DAC_READ_SEARCH: reads every file, lists and enters
            // every folder (writes only what the mode allows)
            if me.read_all {
                m |= Perm::READ | if kind == Kind::Dir { Perm::EXEC } else { 0 };
            }
            m
        };
        Perm {
            mode: bits as u16,
            owner: owner as u8,
            may: may | Perm::MODE | if kind == Kind::Link { 0 } else { Perm::KNOWN },
        }
    }

    /// What can be said without Unix modes (Windows: the read-only
    /// attribute; an entry whose metadata was denied: nothing at all).
    pub fn plain(readable: bool, read_only: bool) -> Perm {
        let may = if readable {
            Perm::READ | if read_only { 0 } else { Perm::WRITE }
        } else {
            0
        };
        Perm {
            mode: 0,
            owner: Owner::Unknown as u8,
            may: may | Perm::KNOWN,
        }
    }

    /// The access class the access view colours by.
    pub fn access(self, kind: Kind) -> Access {
        if !self.known() {
            return Access::Unknown;
        }
        // (a folder is read when it can be listed and entered)
        let read = if kind == Kind::Dir {
            self.can(Perm::READ | Perm::EXEC) || (!self.has_mode() && self.can(Perm::READ))
        } else {
            self.can(Perm::READ)
        };
        if !read {
            Access::None
        } else if self.can(Perm::WRITE) {
            Access::ReadWrite
        } else {
            Access::ReadOnly
        }
    }

    /// What stands out for safety: set-user-id or set-group-id, writable
    /// by everyone (a folder without the sticky bit the worse), sticky.
    pub fn special(self, kind: Kind) -> Special {
        if !self.has_mode() || kind == Kind::Link {
            return Special::None;
        }
        if kind != Kind::Dir && (self.setuid() || self.setgid()) {
            Special::SetId
        } else if self.world_writable() && !(kind == Kind::Dir && self.sticky()) {
            Special::WorldWritable
        } else if kind == Kind::Dir && self.sticky() {
            Special::Sticky
        } else {
            Special::None
        }
    }

    /// `rwsr-xr-x` and the like (the type letter left to the caller).
    pub fn mode_string(self) -> String {
        if !self.has_mode() {
            return "-".into();
        }
        let m = self.mode as u32;
        let mut s = String::with_capacity(9);
        for (shift, special, lower, upper) in [
            (6, 0o4000, 's', 'S'),
            (3, 0o2000, 's', 'S'),
            (0, 0o1000, 't', 'T'),
        ] {
            let c = (m >> shift) & 7;
            s.push(if c & 4 != 0 { 'r' } else { '-' });
            s.push(if c & 2 != 0 { 'w' } else { '-' });
            s.push(match (c & 1 != 0, m & special != 0) {
                (true, true) => lower,
                (false, true) => upper,
                (true, false) => 'x',
                (false, false) => '-',
            });
        }
        s
    }

    /// "read, write, run" - what the user may do, in words.
    pub fn may_words(self, kind: Kind) -> String {
        if !self.known() {
            return if kind == Kind::Link {
                t!("perm.link")
            } else {
                t!("perm.unknown")
            };
        }
        let mut w = Vec::new();
        if self.can(Perm::READ) {
            w.push(if kind == Kind::Dir {
                t!("perm.list")
            } else {
                t!("perm.read")
            });
        }
        if self.can(Perm::WRITE) {
            w.push(if kind == Kind::Dir {
                t!("perm.add_remove")
            } else {
                t!("perm.write")
            });
        }
        if self.can(Perm::EXEC) && self.has_mode() {
            w.push(if kind == Kind::Dir {
                t!("perm.enter")
            } else {
                t!("perm.run")
            });
        }
        if w.is_empty() {
            t!("perm.nothing")
        } else {
            w.join(", ")
        }
    }
}

/// The access view's classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Access {
    Unknown,
    ReadWrite,
    ReadOnly,
    None,
}

/// What stands out about an entry's permissions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Special {
    None,
    /// Set-user-id or set-group-id: runs with its owner's or group's rights.
    SetId,
    /// Anyone may change it (a folder: and swap what is in it).
    WorldWritable,
    /// A shared folder where only the owner removes what is theirs (/tmp).
    Sticky,
}

/// The user the program runs as: whose files are "mine", which groups
/// count (Unix; elsewhere nobody's).
#[derive(Clone, Debug, Default)]
pub struct Me {
    pub uid: u32,
    pub gid: u32,
    pub groups: Vec<u32>,
    /// The first uid of a person (below: system users): 1000 on Linux,
    /// 500 on macOS.
    pub first_person: u32,
    /// The kernel lets it past every mode (Linux: CAP_DAC_OVERRIDE in its
    /// effective capabilities; elsewhere: root). Root in a container, or
    /// with its capabilities dropped, has not: the modes hold for it too.
    pub override_all: bool,
    /// The kernel lets it read and search everything
    /// (CAP_DAC_READ_SEARCH).
    pub read_all: bool,
}

/// The effective capabilities of a `/proc/self/status` text (its CapEff
/// line): (CAP_DAC_OVERRIDE, CAP_DAC_READ_SEARCH).
pub fn dac_caps(status: &str) -> (bool, bool) {
    let eff = status
        .lines()
        .find_map(|l| l.strip_prefix("CapEff:"))
        .and_then(|v| u64::from_str_radix(v.trim(), 16).ok())
        .unwrap_or(0);
    (eff & (1 << 1) != 0, eff & (1 << 2) != 0)
}

impl Me {
    pub fn in_group(&self, gid: u32) -> bool {
        gid == self.gid || self.groups.contains(&gid)
    }

    /// The process's own (read once).
    pub fn current() -> &'static Me {
        static ME: std::sync::OnceLock<Me> = std::sync::OnceLock::new();
        ME.get_or_init(|| {
            #[cfg(unix)]
            {
                // SAFETY: plain calls without pointers but the buffer of
                // the size asked for
                let uid = unsafe { libc::geteuid() };
                let gid = unsafe { libc::getegid() };
                let n = unsafe { libc::getgroups(0, std::ptr::null_mut()) };
                let mut groups = vec![0 as libc::gid_t; n.max(0) as usize];
                let got = if n > 0 {
                    unsafe { libc::getgroups(n, groups.as_mut_ptr()) }
                } else {
                    0
                };
                groups.truncate(got.max(0) as usize);
                // (Linux: what the kernel lets it do, not its uid; elsewhere
                // root is root)
                let (override_all, read_all) = if cfg!(target_os = "linux") {
                    dac_caps(&std::fs::read_to_string("/proc/self/status").unwrap_or_default())
                } else {
                    (uid == 0, uid == 0)
                };
                Me {
                    uid,
                    gid,
                    groups,
                    first_person: if cfg!(target_os = "macos") { 500 } else { 1000 },
                    override_all,
                    read_all,
                }
            }
            #[cfg(not(unix))]
            {
                Me {
                    uid: u32::MAX,
                    gid: u32::MAX,
                    groups: Vec::new(),
                    first_person: 1000,
                    override_all: false,
                    read_all: false,
                }
            }
        })
    }
}

/// One file, folder or link.
#[derive(Clone, Debug)]
pub struct Node {
    pub name: Box<OsStr>,
    pub parent: NodeId,
    pub kind: Kind,
    pub listing: Listing,
    pub ftype: FileType,
    /// The entry's own size in bytes (a folder's own entry size is not
    /// counted in its total).
    pub size: u64,
    /// The bytes it takes on the disk (files).
    pub alloc: u64,
    /// Bytes below (folders), the size (files).
    pub total: u64,
    /// Files below (folders), 1 (files and links).
    pub count: u32,
    /// Seconds since 1970 (0: unknown).
    pub mtime: i64,
    /// The newest change below (folders), the mtime (files).
    pub newest: i64,
    /// A hash of the name (the building's variety).
    pub hash: u32,
    /// Its permissions (where the walk knows them).
    pub perm: Perm,
    pub children: Vec<NodeId>,
}

/// An entry as a walker found it.
#[derive(Clone, Debug)]
pub struct Entry {
    pub parent: NodeId,
    pub name: Box<OsStr>,
    pub kind: Kind,
    pub size: u64,
    /// The bytes it takes on the disk (a sparse file takes fewer than its
    /// size; where it is not known, its size).
    pub alloc: u64,
    pub mtime: i64,
}

/// A walker's word on how far a folder has been read.
#[derive(Clone, Copy, Debug)]
pub struct ListingUpdate {
    pub dir: NodeId,
    pub listing: Listing,
}

/// A batch of new entries (ids from `first_id` on, in order) and listing
/// states.
#[derive(Clone, Debug, Default)]
pub struct Batch {
    pub first_id: NodeId,
    pub entries: Vec<Entry>,
    pub listings: Vec<ListingUpdate>,
    /// The entries' permissions, in their order (empty, or shorter: not
    /// known - a remote backend's, a made-up tree's).
    pub perms: Vec<Perm>,
}

#[derive(Clone, Debug, Default)]
pub struct Tree {
    pub nodes: Vec<Node>,
}

impl Tree {
    /// A tree with a root folder named `name`.
    pub fn new(name: &OsStr, mtime: i64) -> Tree {
        Tree {
            nodes: vec![Node {
                name: name.into(),
                parent: NONE,
                kind: Kind::Dir,
                listing: Listing::Unlisted,
                ftype: FileType::Folder,
                size: 0,
                alloc: 0,
                total: 0,
                count: 0,
                mtime,
                newest: mtime,
                hash: crate::math::hash32(name.as_encoded_bytes()),
                perm: Perm::default(),
                children: Vec::new(),
            }],
        }
    }

    /// A tree with room for `n` nodes made at once (untouched memory: used
    /// only as they come - no copy of a big tree while it grows).
    pub fn with_room(name: &OsStr, n: usize) -> Tree {
        let mut t = Tree::new(name, 0);
        t.nodes.reserve(n);
        t
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
    pub fn root(&self) -> &Node {
        &self.nodes[0]
    }
    pub fn get(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id as usize)
    }

    /// Adds one entry; its id, or None when its parent is no folder of this
    /// tree (a batch that does not belong here).
    pub fn push(&mut self, e: Entry) -> Option<NodeId> {
        self.push_with(e, Perm::default())
    }

    /// Adds one entry with its permissions.
    pub fn push_with(&mut self, e: Entry, perm: Perm) -> Option<NodeId> {
        let id = self.push_alone(e, perm)?;
        let n = &self.nodes[id as usize];
        let (total, count, mtime, parent) = (n.total, n.count, n.mtime, n.parent);
        // the folders above: bytes, files and the newest change
        let mut up = parent;
        while up != NONE {
            let n = &mut self.nodes[up as usize];
            n.total = n.total.saturating_add(total);
            n.count = n.count.saturating_add(count);
            n.newest = n.newest.max(mtime);
            up = n.parent;
        }
        Some(id)
    }

    /// Adds one entry, the folders above it left as they are (their totals
    /// are added afterwards, once for many entries: [`Tree::apply`],
    /// [`Tree::recount`]).
    pub(crate) fn push_alone(&mut self, e: Entry, perm: Perm) -> Option<NodeId> {
        let id = self.nodes.len() as NodeId;
        if id == NONE {
            return None;
        }
        let parent = self.nodes.get(e.parent as usize)?;
        if parent.kind != Kind::Dir {
            return None;
        }
        let ftype = match e.kind {
            Kind::Dir => FileType::Folder,
            _ => FileType::of_name(&e.name),
        };
        let counted = e.kind != Kind::Dir;
        let (total, count) = if counted { (e.size, 1) } else { (0, 0) };
        let hash = crate::math::hash32(e.name.as_encoded_bytes());
        self.nodes.push(Node {
            name: e.name,
            parent: e.parent,
            kind: e.kind,
            listing: if e.kind == Kind::Dir {
                Listing::Unlisted
            } else {
                Listing::Listed
            },
            ftype,
            size: e.size,
            alloc: e.alloc,
            total,
            count,
            mtime: e.mtime,
            newest: e.mtime,
            hash,
            perm,
            children: Vec::new(),
        });
        self.nodes[e.parent as usize].children.push(id);
        Some(id)
    }

    /// Applies a batch; false when it does not start where this tree ends
    /// (nothing applied), or holds an entry whose parent is no folder (the
    /// entries before it applied).
    ///
    /// The folders' totals are added bottom-up once for the whole batch:
    /// each entry adds to its parent alone, each folder touched hands its
    /// sum on to the one above - a batch costs its entries and the folders
    /// above them once, not every entry its whole chain (a chain of folders
    /// tens of thousands deep held the window a second a batch).
    pub fn apply(&mut self, batch: Batch) -> bool {
        if batch.first_id as usize != self.nodes.len() {
            return false;
        }
        let first = self.nodes.len();
        let mut perms = batch.perms.into_iter();
        let mut whole = true;
        for e in batch.entries {
            let perm = perms.next().unwrap_or_default();
            if self.push_alone(e, perm).is_none() {
                whole = false;
                break;
            }
        }
        self.add_up(first);
        if !whole {
            return false;
        }
        for l in batch.listings {
            self.set_listing(l.dir, l.listing);
        }
        true
    }

    /// Adds the nodes from `first` on (pushed alone) into the totals of the
    /// folders above them: a child's id is always above its parent's, so
    /// the folders touched, highest id first, are bottom-up.
    fn add_up(&mut self, first: usize) {
        // (per folder touched: bytes, files, the newest change below)
        let mut sums: std::collections::BTreeMap<NodeId, (u64, u32, i64)> =
            std::collections::BTreeMap::new();
        for n in &self.nodes[first..] {
            if n.parent == NONE {
                continue;
            }
            let s = sums.entry(n.parent).or_insert((0, 0, i64::MIN));
            s.0 = s.0.saturating_add(n.total);
            s.1 = s.1.saturating_add(n.count);
            s.2 = s.2.max(n.newest);
        }
        while let Some((id, (total, count, newest))) = sums.pop_last() {
            let n = &mut self.nodes[id as usize];
            n.total = n.total.saturating_add(total);
            n.count = n.count.saturating_add(count);
            n.newest = n.newest.max(newest);
            if n.parent != NONE {
                let s = sums.entry(n.parent).or_insert((0, 0, i64::MIN));
                s.0 = s.0.saturating_add(total);
                s.1 = s.1.saturating_add(count);
                s.2 = s.2.max(newest);
            }
        }
    }

    /// A folder's listing - one that could not be read is no access,
    /// whatever its mode says (the walk's own evidence wins).
    pub fn set_listing(&mut self, id: NodeId, listing: Listing) {
        if let Some(n) = self.nodes.get_mut(id as usize)
            && n.kind == Kind::Dir
        {
            n.listing = listing;
            if listing == Listing::Denied {
                n.perm.may = (n.perm.may & !(Perm::READ | Perm::EXEC | Perm::WRITE)) | Perm::KNOWN;
            }
        }
    }

    /// The names from the root down to `id` (the root's own name first).
    pub fn chain(&self, id: NodeId) -> Vec<&OsStr> {
        let mut out = Vec::new();
        let mut at = id;
        while let Some(n) = self.nodes.get(at as usize) {
            out.push(&*n.name);
            at = n.parent;
        }
        out.reverse();
        out
    }

    /// The path of `id` below `root` (a local folder).
    pub fn local_path(&self, root: &std::path::Path, id: NodeId) -> PathBuf {
        let mut p = root.to_path_buf();
        for name in self.chain(id).into_iter().skip(1) {
            p.push(name);
        }
        p
    }

    /// The path of `id` below `root` with '/' between the names (a remote
    /// backend's paths).
    pub fn remote_path(&self, root: &str, id: NodeId) -> String {
        let mut p = root.trim_end_matches('/').to_string();
        let chain = self.chain(id);
        if chain.len() <= 1 {
            return if p.is_empty() {
                "/".into()
            } else {
                root.into()
            };
        }
        for name in chain.into_iter().skip(1) {
            p.push('/');
            p.push_str(&name.to_string_lossy());
        }
        p
    }

    /// The path of `id` below `root` as raw bytes (names that are no UTF-8
    /// kept as the server gave them: reads and opens find the very file).
    pub fn remote_path_bytes(&self, root: &str, id: NodeId) -> Vec<u8> {
        let mut p = root.trim_end_matches('/').as_bytes().to_vec();
        let chain = self.chain(id);
        if chain.len() <= 1 {
            return if p.is_empty() {
                b"/".to_vec()
            } else {
                root.as_bytes().to_vec()
            };
        }
        for name in chain.into_iter().skip(1) {
            p.push(b'/');
            p.extend_from_slice(&os_to_bytes(name));
        }
        p
    }

    /// How deep `id` lies (the root: 0).
    pub fn depth(&self, id: NodeId) -> usize {
        let mut d = 0;
        let mut at = self.nodes.get(id as usize).map_or(NONE, |n| n.parent);
        while at != NONE {
            d += 1;
            at = self.nodes[at as usize].parent;
        }
        d
    }

    /// Whether `a` is `b` or lies below it.
    pub fn is_within(&self, a: NodeId, b: NodeId) -> bool {
        let mut at = a;
        while at != NONE {
            if at == b {
                return true;
            }
            at = self.nodes.get(at as usize).map_or(NONE, |n| n.parent);
        }
        false
    }

    /// Recomputes every folder's totals from the files (after a cache was
    /// read: what it says is not trusted).
    pub fn recount(&mut self) {
        for n in &mut self.nodes {
            if n.kind == Kind::Dir {
                n.total = 0;
                n.count = 0;
                n.newest = n.mtime;
            } else {
                n.total = n.size;
                n.count = 1;
                n.newest = n.mtime;
            }
        }
        // children always come after their parent: backwards is bottom-up
        for i in (1..self.nodes.len()).rev() {
            let (total, count, newest, parent) = {
                let n = &self.nodes[i];
                (n.total, n.count, n.newest, n.parent)
            };
            if let Some(p) = self.nodes.get_mut(parent as usize) {
                p.total = p.total.saturating_add(total);
                p.count = p.count.saturating_add(count);
                p.newest = p.newest.max(newest);
            }
        }
    }
}

/// A name as it is shown: lossy UTF-8, control characters (a newline in a
/// file name) as visible escapes, never more than `max` characters.
pub fn display_name(name: &OsStr, max: usize) -> String {
    // (bytes that are no UTF-8 shown as \xNN - exact, and drawn with any
    // font: U+FFFD has no glyph in egui's)
    let raw = os_to_bytes(name);
    let mut out = String::with_capacity(raw.len().min(max.saturating_mul(4)));
    let mut n = 0usize;
    let mut push = |out: &mut String, s: &str| -> bool {
        if n >= max {
            out.push('…');
            return false;
        }
        n += 1;
        out.push_str(s);
        true
    };
    for chunk in raw.utf8_chunks() {
        for c in chunk.valid().chars() {
            let piece = match c {
                '\n' => "\\n".to_string(),
                '\r' => "\\r".to_string(),
                '\t' => "\\t".to_string(),
                c if c.is_control() => format!("\\u{{{:x}}}", c as u32),
                // (bidirectional overrides and invisible formatting: shown)
                '\u{200b}'..='\u{200f}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2066}'..='\u{2069}'
                | '\u{feff}' => {
                    format!("\\u{{{:x}}}", c as u32)
                }
                c => c.to_string(),
            };
            if !push(&mut out, &piece) {
                return out;
            }
        }
        for b in chunk.invalid() {
            if !push(&mut out, &format!("\\x{b:02x}")) {
                return out;
            }
        }
    }
    out
}

/// Text made safe to show in a label (a path, a link's target): control
/// characters, invisible formatting and bytes that are no UTF-8 escaped.
pub fn display_text(text: &OsStr) -> String {
    display_name(text, usize::MAX)
}

/// An `OsString` from raw bytes as a remote backend or the cache gives them
/// (on Windows: UTF-8, lossily).
pub fn os_from_bytes(bytes: &[u8]) -> OsString {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        OsStr::from_bytes(bytes).to_os_string()
    }
    #[cfg(not(unix))]
    {
        OsString::from(String::from_utf8_lossy(bytes).into_owned())
    }
}

/// Bytes `os_from_bytes` turns back into the same name (Unix: the raw
/// bytes; elsewhere UTF-8, lossily).
pub fn os_to_bytes(name: &OsStr) -> Vec<u8> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        name.as_bytes().to_vec()
    }
    #[cfg(not(unix))]
    {
        name.to_string_lossy().into_owned().into_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(parent: NodeId, name: &str, kind: Kind, size: u64, mtime: i64) -> Entry {
        Entry {
            parent,
            name: OsStr::new(name).into(),
            kind,
            size,
            alloc: size,
            mtime,
        }
    }

    #[test]
    fn totals_follow_the_entries() {
        let mut t = Tree::new(OsStr::new("/"), 10);
        let a = t.push(entry(0, "a", Kind::Dir, 4096, 5)).unwrap();
        t.push(entry(a, "x.rs", Kind::File, 100, 50)).unwrap();
        t.push(entry(0, "y.png", Kind::File, 7, 20)).unwrap();
        assert_eq!(t.root().total, 107);
        assert_eq!(t.root().count, 2);
        assert_eq!(t.root().newest, 50);
        assert_eq!(t.nodes[a as usize].total, 100);
        assert_eq!(t.nodes[2].ftype, FileType::Code);
        assert_eq!(t.nodes[3].ftype, FileType::Image);
        let before: Vec<_> = t
            .nodes
            .iter()
            .map(|n| (n.total, n.count, n.newest))
            .collect();
        t.recount();
        let after: Vec<_> = t
            .nodes
            .iter()
            .map(|n| (n.total, n.count, n.newest))
            .collect();
        assert_eq!(before, after);
    }

    #[test]
    fn a_batch_must_start_where_the_tree_ends() {
        let mut t = Tree::new(OsStr::new("r"), 0);
        let bad = Batch {
            first_id: 5,
            entries: vec![entry(0, "a", Kind::File, 1, 0)],
            listings: vec![],
            perms: vec![],
        };
        assert!(!t.apply(bad));
        assert_eq!(t.len(), 1);
        let good = Batch {
            first_id: 1,
            entries: vec![entry(0, "a", Kind::File, 1, 0)],
            listings: vec![ListingUpdate {
                dir: 0,
                listing: Listing::Listed,
            }],
            perms: vec![],
        };
        assert!(t.apply(good));
        assert_eq!(t.root().listing, Listing::Listed);
        // a file is no parent
        assert!(t.push(entry(1, "b", Kind::File, 1, 0)).is_none());
    }

    #[test]
    fn a_batch_adds_up_as_its_entries_one_by_one() {
        // (folders and files of a batch below folders of earlier batches,
        // and below each other: the same totals as pushed one at a time)
        let mut rng = crate::walk::Rng::new(7);
        let mut one = Tree::new(OsStr::new("r"), 3);
        let mut batched = Tree::new(OsStr::new("r"), 3);
        let mut dirs: Vec<NodeId> = vec![0];
        for round in 0..20 {
            let mut entries = Vec::new();
            let first = one.len() as NodeId;
            for k in 0..200 {
                let parent = dirs[rng.below(dirs.len() as u64) as usize];
                let dir = rng.below(4) == 0;
                let e = entry(
                    parent,
                    &format!("n{round}-{k}"),
                    if dir { Kind::Dir } else { Kind::File },
                    rng.below(1 << 20),
                    rng.below(1_000_000) as i64 - 500,
                );
                let id = one.push(e.clone()).unwrap();
                if dir {
                    dirs.push(id);
                }
                entries.push(e);
            }
            assert!(batched.apply(Batch {
                first_id: first,
                entries,
                listings: vec![],
                perms: vec![],
            }));
        }
        let sums = |t: &Tree| -> Vec<(u64, u32, i64)> {
            t.nodes
                .iter()
                .map(|n| (n.total, n.count, n.newest))
                .collect()
        };
        assert_eq!(sums(&one), sums(&batched));
        batched.recount();
        assert_eq!(sums(&one), sums(&batched));
    }

    #[test]
    fn a_batch_under_a_chain_60000_deep_is_applied_at_once() {
        // (a chain of folders 60 000 deep - mkdir -p in a loop, a hostile
        // archive - then a batch of 4096 files at its bottom: each entry
        // walking the whole chain took over a second a batch, on the
        // window's thread)
        const DEPTH: u32 = 60_000;
        let mut t = Tree::new(OsStr::new("r"), 0);
        let chain = (0..DEPTH)
            .map(|i| entry(i, "dd", Kind::Dir, 0, 0))
            .collect();
        let start = std::time::Instant::now();
        assert!(t.apply(Batch {
            first_id: 1,
            entries: chain,
            listings: vec![],
            perms: vec![],
        }));
        let files = (0..4096)
            .map(|i| entry(DEPTH, &format!("f{i}"), Kind::File, 1, 9))
            .collect();
        let batch = std::time::Instant::now();
        assert!(t.apply(Batch {
            first_id: DEPTH + 1,
            entries: files,
            listings: vec![],
            perms: vec![],
        }));
        let (all, one) = (start.elapsed(), batch.elapsed());
        eprintln!("chain of {DEPTH} in {all:?}, a batch of 4096 at its bottom in {one:?}");
        assert_eq!(
            (t.root().total, t.root().count, t.root().newest),
            (4096, 4096, 9)
        );
        assert_eq!(t.nodes[DEPTH as usize / 2].count, 4096);
        assert!(one < std::time::Duration::from_millis(100), "{one:?}");
        assert!(all < std::time::Duration::from_millis(500), "{all:?}");
    }

    #[test]
    fn odd_names_are_shown_escaped() {
        assert_eq!(display_name(OsStr::new("a\nb"), 80), "a\\nb");
        assert_eq!(display_name(OsStr::new("x\u{202e}y"), 80), "x\\u{202e}y");
        assert_eq!(display_name(OsStr::new("abcdef"), 3), "abc…");
        #[cfg(unix)]
        {
            let raw = os_from_bytes(b"caf\xe9");
            assert_eq!(
                display_name(&raw, 80),
                "caf\\xe9",
                "exact, and drawable with any font"
            );
            assert_eq!(os_to_bytes(&raw), b"caf\xe9");
        }
    }

    #[test]
    fn file_types_by_extension() {
        assert_eq!(FileType::of_name(OsStr::new("A.TAR.GZ")), FileType::Archive);
        assert_eq!(FileType::of_name(OsStr::new(".bashrc")), FileType::Config);
        assert_eq!(FileType::of_name(OsStr::new("Makefile")), FileType::Other);
        assert_eq!(
            FileType::of_name(OsStr::new("x.verylongextension")),
            FileType::Other
        );
    }

    #[test]
    fn paths_from_the_chain() {
        let mut t = Tree::new(OsStr::new("root"), 0);
        let a = t.push(entry(0, "a", Kind::Dir, 0, 0)).unwrap();
        let f = t.push(entry(a, "f", Kind::File, 0, 0)).unwrap();
        assert_eq!(t.remote_path("/data", f), "/data/a/f");
        assert_eq!(t.remote_path("/", f), "/a/f");
        assert_eq!(t.remote_path("/", 0), "/");
        assert_eq!(
            t.local_path(std::path::Path::new("/x"), f),
            PathBuf::from("/x/a/f")
        );
        assert_eq!(t.depth(f), 2);
        assert!(t.is_within(f, a));
        assert!(!t.is_within(a, f));
    }

    fn me(uid: u32) -> Me {
        Me {
            uid,
            gid: 100,
            groups: vec![20],
            first_person: 1000,
            override_all: false,
            read_all: false,
        }
    }

    #[test]
    fn what_i_may_do_comes_from_the_mode_owner_and_groups() {
        let alice = me(1000);
        // mine, rw
        let p = Perm::unix(0o100644, 1000, 100, Kind::File, &alice);
        assert_eq!(p.owner(), Owner::Me);
        assert_eq!(p.access(Kind::File), Access::ReadWrite);
        // root's, readable by others only
        let p = Perm::unix(0o100644, 0, 0, Kind::File, &alice);
        assert_eq!(p.owner(), Owner::Root);
        assert_eq!(p.access(Kind::File), Access::ReadOnly);
        // root's, private
        let p = Perm::unix(0o100600, 0, 0, Kind::File, &alice);
        assert_eq!(p.access(Kind::File), Access::None);
        // a group I am in (a supplementary one) may write
        let p = Perm::unix(0o100664, 1001, 20, Kind::File, &alice);
        assert_eq!(p.owner(), Owner::Other);
        assert_eq!(p.access(Kind::File), Access::ReadWrite);
        // a system user's (a daemon)
        let p = Perm::unix(0o100640, 33, 33, Kind::File, &alice);
        assert_eq!(p.owner(), Owner::System);
        assert_eq!(p.access(Kind::File), Access::None);
        // a folder needs r and x to be read
        let p = Perm::unix(0o040744, 1001, 1001, Kind::Dir, &alice);
        assert_eq!(p.access(Kind::Dir), Access::None);
        let p = Perm::unix(0o040755, 1001, 1001, Kind::Dir, &alice);
        assert_eq!(p.access(Kind::Dir), Access::ReadOnly);
        // the owner's class counts even when others may more (Unix asks
        // the owner's bits first)
        let p = Perm::unix(0o100077, 1000, 100, Kind::File, &alice);
        assert_eq!(p.access(Kind::File), Access::None);
        // root with CAP_DAC_OVERRIDE may read and write anything, run what
        // anyone may run
        let root = Me {
            override_all: true,
            read_all: true,
            ..me(0)
        };
        let p = Perm::unix(0o100000, 1000, 100, Kind::File, &root);
        assert_eq!(p.access(Kind::File), Access::ReadWrite);
        assert!(!p.can(Perm::EXEC));
        // root without capabilities (a container, this sandbox): the
        // modes hold - a 0000 file is no access, a 0444 one read only
        let bare = me(0);
        assert_eq!(
            Perm::unix(0o100000, 0, 0, Kind::File, &bare).access(Kind::File),
            Access::None
        );
        assert_eq!(
            Perm::unix(0o100444, 0, 0, Kind::File, &bare).access(Kind::File),
            Access::ReadOnly
        );
        assert_eq!(
            Perm::unix(0o040000, 42, 42, Kind::Dir, &bare).access(Kind::Dir),
            Access::None
        );
        // CAP_DAC_READ_SEARCH alone: reads and enters all, writes by mode
        let reader = Me {
            read_all: true,
            ..me(0)
        };
        assert_eq!(
            Perm::unix(0o100000, 42, 42, Kind::File, &reader).access(Kind::File),
            Access::ReadOnly
        );
        assert_eq!(
            Perm::unix(0o040000, 42, 42, Kind::Dir, &reader).access(Kind::Dir),
            Access::ReadOnly
        );
        // the capabilities from a status text
        assert_eq!(
            dac_caps("Name:\tx\nCapEff:\t0000003fffffffff\n"),
            (true, true)
        );
        assert_eq!(dac_caps("CapEff:\t0000000000000000\n"), (false, false));
        assert_eq!(dac_caps("CapEff:\t0000000000000004\n"), (false, true));
        // a link's bits say nothing: not known, never followed
        let p = Perm::unix(0o120777, 1000, 100, Kind::Link, &alice);
        assert_eq!(p.access(Kind::Link), Access::Unknown);
        assert_eq!(p.may_words(Kind::Link), "a link: not followed");
        // nothing known (a remote backend)
        assert_eq!(Perm::default().access(Kind::File), Access::Unknown);
        // Windows: the read-only attribute
        assert_eq!(Perm::plain(true, true).access(Kind::File), Access::ReadOnly);
        assert_eq!(Perm::plain(false, true).access(Kind::File), Access::None);
    }

    #[test]
    fn set_id_world_writable_and_sticky_stand_out() {
        let alice = me(1000);
        let suid = Perm::unix(0o104755, 0, 0, Kind::File, &alice);
        assert_eq!(suid.special(Kind::File), Special::SetId);
        assert_eq!(suid.mode_string(), "rwsr-xr-x");
        assert_eq!(suid.may_words(Kind::File), "read, run");
        let sgid = Perm::unix(0o102711, 0, 5, Kind::File, &alice);
        assert_eq!(sgid.special(Kind::File), Special::SetId);
        assert_eq!(sgid.mode_string(), "rwx--s--x");
        let ww = Perm::unix(0o100666, 1001, 1001, Kind::File, &alice);
        assert_eq!(ww.special(Kind::File), Special::WorldWritable);
        // /tmp: anyone may add, only owners remove theirs - sticky, not the
        // worse world-writable
        let tmp = Perm::unix(0o041777, 0, 0, Kind::Dir, &alice);
        assert_eq!(tmp.special(Kind::Dir), Special::Sticky);
        assert_eq!(tmp.mode_string(), "rwxrwxrwt");
        let open_dir = Perm::unix(0o040777, 0, 0, Kind::Dir, &alice);
        assert_eq!(open_dir.special(Kind::Dir), Special::WorldWritable);
        assert_eq!(
            Perm::unix(0o100644, 0, 0, Kind::File, &alice).special(Kind::File),
            Special::None
        );
        // (a capital S: the bit without x)
        assert_eq!(
            Perm::unix(0o104644, 0, 0, Kind::File, &alice).mode_string(),
            "rwSr--r--"
        );
    }

    #[test]
    fn a_batch_carries_permissions_in_step_with_its_entries() {
        let mut t = Tree::new(OsStr::new("r"), 0);
        let alice = me(1000);
        let b = Batch {
            first_id: 1,
            entries: vec![
                entry(0, "a", Kind::File, 1, 0),
                entry(0, "b", Kind::File, 1, 0),
            ],
            listings: vec![],
            // (shorter than the entries: the rest not known)
            perms: vec![Perm::unix(0o104755, 0, 0, Kind::File, &alice)],
        };
        assert!(t.apply(b));
        assert!(t.nodes[1].perm.setuid());
        assert_eq!(t.nodes[2].perm, Perm::default());
    }

    #[test]
    fn a_folder_that_could_not_be_listed_is_no_access_whatever_its_mode() {
        let mut t = Tree::new(OsStr::new("r"), 0);
        let me = me(1000);
        let d = t
            .push_with(
                entry(0, "d", Kind::Dir, 0, 0),
                Perm::unix(0o040777, 1000, 100, Kind::Dir, &me),
            )
            .unwrap();
        assert_eq!(
            t.nodes[d as usize].perm.access(Kind::Dir),
            Access::ReadWrite
        );
        t.set_listing(d, Listing::Denied);
        assert_eq!(t.nodes[d as usize].perm.access(Kind::Dir), Access::None);
        // (a remote folder, its mode not known: no access too)
        let r = t.push(entry(0, "remote", Kind::Dir, 0, 0)).unwrap();
        t.set_listing(r, Listing::Denied);
        assert_eq!(t.nodes[r as usize].perm.access(Kind::Dir), Access::None);
    }
}
