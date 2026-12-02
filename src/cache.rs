//! The last walk of each island, kept under the cache folder
//! (`$XDG_CACHE_HOME/axross-files-matrix/walks/`, macOS `~/Library/Caches`,
//! Windows `%LOCALAPPDATA%`) so that the city stands at once on the next
//! start while the new walk runs. Where the system names no such folder,
//! nothing is cached (never in the temporary folder: every user may write
//! there).
//!
//! A file: `AFMWALK3`, a JSON header's length and the header (what was
//! walked, when, how many nodes), the nodes (parent, kind, listing, size,
//! bytes on the disk, time, permissions, name - variable-length integers),
//! and the SHA-256 of all that.
//!
//! Private: the folder is made 0700 and every file 0600 (the names of
//! private folders, removable media and remote backends are in them).
//! Pruned: files not written for [`MAX_AGE_DAYS`] go, and the oldest while
//! the folder is over its size; half-written files of a crash are swept.
//! Remote and removable islands are cached only when the setting says so.
//! Read back, every field is checked (a parent before its child and a
//! folder, sizes in bounds, the checksum): a file that is cut, corrupt or
//! from another version is ignored - the walk simply starts from nothing.

use crate::tree::{Entry, Kind, Listing, Perm, Tree, os_from_bytes, os_to_bytes};
use ring::digest::{SHA256, digest};
use std::path::{Path, PathBuf};

const MAGIC: &[u8; 8] = b"AFMWALK3";
/// No cache file is read beyond this many nodes.
pub const MAX_NODES: usize = 8_000_000;
const MAX_NAME: usize = 4096;
const MAX_HEADER: usize = 64 * 1024;

/// What a cache file says about itself.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Header {
    /// What was walked (`local:/home`, `mcp:sftp-1:/`, ...).
    pub source: String,
    /// When (seconds since 1970).
    pub saved: i64,
    pub nodes: usize,
}

/// The cache folder; None where the system names no cache folder of the
/// user's own (no city is cached then).
pub fn dir() -> Option<PathBuf> {
    dir_in(dirs::cache_dir())
}

/// The cache folder under `base` - never one of the temporary folder's: a
/// folder every user may write to, where another one could have made
/// `axross-files-matrix` first and put cities of their own in it.
fn dir_in(base: Option<PathBuf>) -> Option<PathBuf> {
    Some(base?.join("axross-files-matrix").join("walks"))
}

/// Whether what `meta` describes is the user's own and no one else may
/// write to it (a cache folder or file another user could have filled is
/// not read).
#[cfg(unix)]
pub(crate) fn own(meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    // SAFETY: geteuid only reads the process's id
    meta.uid() == unsafe { libc::geteuid() } && meta.mode() & 0o022 == 0
}
#[cfg(not(unix))]
pub(crate) fn own(_: &std::fs::Metadata) -> bool {
    true
}

/// A folder of the user's own under the temporary folder, for where the
/// system names no folder of theirs (no home): `NAME-UID` - never the
/// shared `NAME`, which any user could have made first. What is read from
/// it is still checked to be the user's ([`own`]).
pub fn private_temp(name: &str) -> PathBuf {
    private_temp_in(std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from), name)
}

/// [`private_temp`] with `runtime` the session's own folder
/// (`$XDG_RUNTIME_DIR`): preferred when it is a folder of the user's own,
/// no link and closed to others - no other user can have made a name
/// there first.
pub fn private_temp_in(runtime: Option<PathBuf>, name: &str) -> PathBuf {
    if let Some(r) = runtime.filter(|r| r.is_absolute())
        && std::fs::symlink_metadata(&r).is_ok_and(|m| m.is_dir() && own(&m))
    {
        return r.join(name);
    }
    #[cfg(unix)]
    {
        // SAFETY: geteuid only reads the process's id
        let uid = unsafe { libc::geteuid() };
        std::env::temp_dir().join(format!("{name}-{uid}"))
    }
    #[cfg(not(unix))]
    {
        // (a user's own temporary folder there)
        std::env::temp_dir().join(name)
    }
}

/// Whether `dir` is a folder of the user's own, closed to others - the
/// folder itself, or a link of the user's own to one (a dotfile manager's,
/// GNU stow's), never another's link in its place (another user could have
/// put one under the shared temporary folder and turn it elsewhere; a link
/// the user owns only the user can change).
pub(crate) fn own_dir(dir: &Path) -> bool {
    match std::fs::symlink_metadata(dir) {
        Ok(m) if m.file_type().is_symlink() => {
            own_link(&m) && std::fs::metadata(dir).is_ok_and(|t| t.is_dir() && own(&t))
        }
        Ok(m) => m.is_dir() && own(&m),
        Err(_) => false,
    }
}

/// Whether `link` (a link's own metadata, `symlink_metadata`) is the
/// user's own: only the user (and root) can make or change it.
pub(crate) fn own_link(link: &std::fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        // SAFETY: geteuid only reads the process's id
        link.uid() == unsafe { libc::geteuid() }
    }
    #[cfg(not(unix))]
    {
        let _ = link;
        true
    }
}

/// A stable key for a source's description (its file's name).
pub fn key(source: &str) -> String {
    let d = digest(&SHA256, source.as_bytes());
    d.as_ref()[..10]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub fn path_for(dir: &Path, source: &str) -> PathBuf {
    dir.join(format!("{}.afmwalk", key(source)))
}

fn put_varint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push((v as u8) | 0x80);
        v >>= 7;
    }
    out.push(v as u8);
}

fn zigzag(v: i64) -> u64 {
    ((v << 1) ^ (v >> 63)) as u64
}

fn unzigzag(v: u64) -> i64 {
    ((v >> 1) as i64) ^ -((v & 1) as i64)
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn byte(&mut self) -> Option<u8> {
        let v = *self.b.get(self.at)?;
        self.at += 1;
        Some(v)
    }
    fn varint(&mut self) -> Option<u64> {
        let mut v = 0u64;
        for shift in (0..64).step_by(7) {
            let b = self.byte()?;
            v |= ((b & 0x7f) as u64) << shift;
            if b & 0x80 == 0 {
                return Some(v);
            }
        }
        None
    }
    fn bytes(&mut self, n: usize) -> Option<&[u8]> {
        let end = self.at.checked_add(n)?;
        let s = self.b.get(self.at..end)?;
        self.at = end;
        Some(s)
    }
}

/// The tree as a cache file's bytes.
pub fn encode(tree: &Tree, source: &str, saved: i64) -> Vec<u8> {
    let header = serde_json::to_vec(&Header {
        source: source.to_string(),
        saved,
        nodes: tree.len(),
    })
    .unwrap_or_default();
    let mut out = Vec::with_capacity(tree.len() * 24 + header.len() + 64);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&(header.len() as u32).to_le_bytes());
    out.extend_from_slice(&header);
    for n in &tree.nodes {
        put_varint(&mut out, (n.parent as u64).wrapping_add(1) & 0xffff_ffff);
        out.push(n.kind as u8);
        // (a folder being read is not read in the cache)
        let listing = if n.listing == Listing::Pending {
            Listing::Unlisted
        } else {
            n.listing
        };
        out.push(listing as u8);
        put_varint(&mut out, n.size);
        put_varint(&mut out, n.alloc);
        put_varint(&mut out, zigzag(n.mtime));
        put_varint(&mut out, n.perm.mode as u64);
        out.push(n.perm.owner);
        out.push(n.perm.may);
        let name = os_to_bytes(&n.name);
        let name = &name[..name.len().min(MAX_NAME)];
        put_varint(&mut out, name.len() as u64);
        out.extend_from_slice(name);
    }
    let sum = digest(&SHA256, &out);
    out.extend_from_slice(sum.as_ref());
    out
}

/// A tree from a cache file's bytes (None: not one, or not whole).
pub fn decode(bytes: &[u8]) -> Option<(Header, Tree)> {
    if bytes.len() < MAGIC.len() + 4 + 32 || &bytes[..8] != MAGIC {
        return None;
    }
    let (body, sum) = bytes.split_at(bytes.len() - 32);
    if digest(&SHA256, body).as_ref() != sum {
        return None;
    }
    let mut r = Reader { b: body, at: 8 };
    let hlen = u32::from_le_bytes(r.bytes(4)?.try_into().ok()?) as usize;
    if hlen > MAX_HEADER {
        return None;
    }
    let header: Header = serde_json::from_slice(r.bytes(hlen)?).ok()?;
    if header.nodes == 0 || header.nodes > MAX_NODES {
        return None;
    }
    let mut tree: Option<Tree> = None;
    let mut listings: Vec<(u32, Listing)> = Vec::new();
    for i in 0..header.nodes {
        let parent = r.varint()?;
        let kind = Kind::from_u8(r.byte()?)?;
        let listing = Listing::from_u8(r.byte()?)?;
        let size = r.varint()?;
        let alloc = r.varint()?;
        let mtime = unzigzag(r.varint()?);
        let mode = r.varint()?;
        if mode > 0o7777 {
            return None;
        }
        let perm = Perm {
            mode: mode as u16,
            owner: r.byte()?,
            may: r.byte()?,
        };
        let len = r.varint()? as usize;
        if len > MAX_NAME {
            return None;
        }
        let raw = r.bytes(len)?;
        // (a name no walk gives - empty, "." or "..", a separator or a NUL
        // in it - would make a path outside the island: not this file)
        if i > 0 && !plain_name(raw) {
            return None;
        }
        let name = os_from_bytes(raw);
        if i == 0 {
            if parent != 0 || kind != Kind::Dir {
                return None;
            }
            tree = Some(Tree::new(&name, mtime));
        } else {
            let t = tree.as_mut()?;
            let parent = parent.checked_sub(1)? as u32;
            if parent as usize >= i {
                return None;
            }
            // (the folders' totals once, at the end: not each node its
            // whole chain - a chain 60 000 deep took seconds)
            t.push_alone(
                Entry {
                    parent,
                    name: name.into_boxed_os_str(),
                    kind,
                    size,
                    alloc,
                    mtime,
                },
                perm,
            )?;
        }
        if kind == Kind::Dir {
            listings.push((i as u32, listing));
        }
    }
    if r.at != body.len() {
        return None;
    }
    let mut tree = tree?;
    tree.recount();
    for (id, l) in listings {
        tree.set_listing(id, l);
    }
    Some((header, tree))
}

/// Whether `name` is one entry's own name: not empty, not "." or "..",
/// with no separator and no NUL in it.
fn plain_name(name: &[u8]) -> bool {
    let sep = |b: &u8| *b == b'/' || *b == 0 || (cfg!(windows) && *b == b'\\');
    !name.is_empty() && name != b"." && name != b".." && !name.iter().any(sep)
}

/// The folder, made if need be and kept private (0700).
pub fn make_private_dir(dir: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
        // (the folder itself, opened without following a link - a link in
        // its place, another user's, is refused - and looked at and closed
        // to others through that handle: nothing between the look and the
        // change; a link of the user's own - a dotfile manager's - is
        // followed: only the user can change it)
        let linked_by_us = std::fs::symlink_metadata(dir)
            .is_ok_and(|m| m.file_type().is_symlink() && own_link(&m));
        let flags = if linked_by_us {
            libc::O_DIRECTORY
        } else {
            libc::O_NOFOLLOW | libc::O_DIRECTORY
        };
        let folder = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(flags)
            .open(dir)
            .map_err(|e| {
                if e.raw_os_error() == Some(libc::ELOOP) || e.raw_os_error() == Some(libc::ENOTDIR)
                {
                    std::io::Error::new(
                        std::io::ErrorKind::PermissionDenied,
                        "a link of another user's, or a file, stands in the folder's place",
                    )
                } else {
                    e
                }
            })?;
        // (one made before, by an older version or a looser umask - but
        // never one of another user's: nothing is written into it)
        let meta = folder.metadata()?;
        {
            use std::os::unix::fs::MetadataExt;
            // SAFETY: geteuid only reads the process's id
            if meta.uid() != unsafe { libc::geteuid() } {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "the folder belongs to another user",
                ));
            }
        }
        let mode = meta.permissions().mode() & 0o777;
        if mode != 0o700 {
            folder.set_permissions(std::fs::Permissions::from_mode(0o700))?;
        }
        Ok(())
    }
    #[cfg(not(unix))]
    {
        std::fs::create_dir_all(dir)
    }
}

/// Writes the tree's cache file (a file beside it first, then renamed over:
/// a crash leaves the old one or the new one, never half of one), private
/// (0600) in a private folder.
pub fn save(dir: &Path, source: &str, bytes: &[u8]) -> std::io::Result<()> {
    make_private_dir(dir)?;
    let target = path_for(dir, source);
    let tmp = target.with_extension(format!("tmp{}", std::process::id()));
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let written = opts.open(&tmp).and_then(|mut f| {
        use std::io::Write;
        f.write_all(bytes)
    });
    if let Err(e) = written {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    std::fs::rename(&tmp, &target).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

/// Reads a source's cache file; None when there is none or it is not good
/// (or is another source's: a key collision).
pub fn load(dir: &Path, source: &str) -> Option<(Header, Tree)> {
    let path = path_for(dir, source);
    // (the folder and the file the user's own, written by no one else;
    // the file no link)
    if !own_dir(dir) {
        return None;
    }
    let meta = std::fs::symlink_metadata(&path).ok()?;
    if !meta.is_file() || !own(&meta) {
        return None;
    }
    // (no more than the most nodes could take)
    if meta.len() > (MAX_NODES as u64) * (MAX_NAME as u64 / 8) {
        return None;
    }
    let bytes = std::fs::read(&path).ok()?;
    let (h, t) = decode(&bytes)?;
    (h.source == source).then_some((h, t))
}

/// Cache files older than this (days since written) are removed.
pub const MAX_AGE_DAYS: u64 = 60;

/// What [`prune`] removed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pruned {
    pub files: usize,
    pub bytes: u64,
}

/// Keeps the cache folder in bounds: half-written files (`*.tmp*`) and
/// files older than `max_age` go, then the oldest while the folder holds
/// more than `max_bytes`; the folder is made private again.
pub fn prune(dir: &Path, max_bytes: u64, max_age: std::time::Duration) -> Pruned {
    let mut pruned = Pruned::default();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return pruned;
    };
    let _ = make_private_dir(dir);
    let now = std::time::SystemTime::now();
    let mut kept: Vec<(std::time::SystemTime, u64, PathBuf)> = Vec::new();
    for e in entries.flatten() {
        let path = e.path();
        let Ok(meta) = e.metadata() else { continue };
        if !meta.is_file() {
            continue;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        let ours =
            name.ends_with(".afmwalk") || name.contains(".tmp") || name.ends_with(".afmwalk1");
        if !ours {
            continue;
        }
        let modified = meta.modified().unwrap_or(now);
        let age = now.duration_since(modified).unwrap_or_default();
        let half_written = name.contains(".tmp") && age > std::time::Duration::from_secs(600);
        if half_written || age > max_age || !name.ends_with(".afmwalk") {
            if !name.ends_with(".afmwalk") && !half_written && name.contains(".tmp") {
                continue; // (a save under way right now)
            }
            if std::fs::remove_file(&path).is_ok() {
                pruned.files += 1;
                pruned.bytes += meta.len();
            }
            continue;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if meta.permissions().mode() & 0o077 != 0 {
                let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
            }
        }
        kept.push((modified, meta.len(), path));
    }
    let mut total: u64 = kept.iter().map(|k| k.1).sum();
    kept.sort_by_key(|k| k.0);
    for (_, len, path) in kept {
        if total <= max_bytes {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            total -= len;
            pruned.files += 1;
            pruned.bytes += len;
        }
    }
    pruned
}

/// Removes every cache file (Settings > Clear the cache); how many.
pub fn clear(dir: &Path) -> Pruned {
    prune(dir, 0, std::time::Duration::ZERO)
}

/// The cache folder's size (bytes) and files.
pub fn usage(dir: &Path) -> (u64, usize) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return (0, 0);
    };
    entries
        .flatten()
        .filter_map(|e| e.metadata().ok().filter(|m| m.is_file()))
        .fold((0, 0), |(b, n), m| (b + m.len(), n + 1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testdir::Scratch;
    use std::ffi::OsStr;

    fn sample() -> Tree {
        let mut t = Tree::new(OsStr::new("/"), 77);
        let a = t
            .push(Entry {
                parent: 0,
                name: OsStr::new("a").into(),
                kind: Kind::Dir,
                size: 4096,
                alloc: 4096,
                mtime: -5,
            })
            .unwrap();
        t.push(Entry {
            parent: a,
            name: os_from_bytes(b"odd\nname\xff").into_boxed_os_str(),
            kind: Kind::File,
            size: u64::MAX / 3,
            alloc: u64::MAX / 3,
            mtime: 1_700_000_000,
        });
        t.push(Entry {
            parent: 0,
            name: OsStr::new("link").into(),
            kind: Kind::Link,
            size: 12,
            alloc: 12,
            mtime: 0,
        });
        t.nodes[0].listing = Listing::Listed;
        t.set_listing(a, Listing::Denied);
        // (the permissions as the walk saw them)
        t.nodes[2].perm = Perm {
            mode: 0o4755,
            owner: crate::tree::Owner::Root as u8,
            may: Perm::KNOWN | Perm::MODE | Perm::READ | Perm::EXEC,
        };
        t
    }

    #[test]
    fn round_trips() {
        let t = sample();
        let bytes = encode(&t, "local:/", 123);
        let (h, back) = decode(&bytes).unwrap();
        assert_eq!(h.source, "local:/");
        assert_eq!(h.saved, 123);
        assert_eq!(back.len(), t.len());
        for (x, y) in t.nodes.iter().zip(&back.nodes) {
            assert_eq!(x.name, y.name);
            assert_eq!(
                (x.parent, x.kind, x.listing, x.size, x.mtime),
                (y.parent, y.kind, y.listing, y.size, y.mtime)
            );
            assert_eq!((x.total, x.count, x.newest), (y.total, y.count, y.newest));
            assert_eq!(x.perm, y.perm);
        }
        assert!(back.nodes[2].perm.setuid());
    }

    #[test]
    fn corrupt_files_are_refused() {
        let bytes = encode(&sample(), "s", 1);
        // every cut and every flipped byte
        for cut in 0..bytes.len() {
            assert!(decode(&bytes[..cut]).is_none(), "cut at {cut}");
        }
        for i in 0..bytes.len() {
            let mut b = bytes.clone();
            b[i] ^= 0x41;
            assert!(decode(&b).is_none(), "flip at {i}");
        }
        assert!(decode(b"").is_none());
        assert!(decode(&[0u8; 100]).is_none());
    }

    #[test]
    fn a_forged_file_with_a_good_checksum_is_still_checked() {
        // a child before its parent, with a correct checksum
        let mut body = Vec::new();
        body.extend_from_slice(MAGIC);
        let header = serde_json::to_vec(&Header {
            source: "s".into(),
            saved: 0,
            nodes: 2,
        })
        .unwrap();
        body.extend_from_slice(&(header.len() as u32).to_le_bytes());
        body.extend_from_slice(&header);
        for (parent, kind) in [(0u64, 0u8), (5, 1)] {
            put_varint(&mut body, parent);
            body.push(kind);
            body.push(3);
            put_varint(&mut body, 1);
            put_varint(&mut body, 1);
            put_varint(&mut body, 0);
            put_varint(&mut body, 1);
            body.push(b'x');
        }
        let sum = digest(&SHA256, &body);
        body.extend_from_slice(sum.as_ref());
        assert!(decode(&body).is_none());
    }

    #[test]
    fn names_no_walk_gives_are_refused() {
        // (a well-formed file, encoded by the program itself, of a tree
        // whose names would make paths outside the island)
        for bad in [
            &b"../../../etc/passwd"[..],
            b"a/b",
            b"..",
            b".",
            b"",
            b"x\0y",
        ] {
            let mut t = Tree::new(OsStr::new("r"), 0);
            t.push(Entry {
                parent: 0,
                name: os_from_bytes(bad).into_boxed_os_str(),
                kind: Kind::File,
                size: 1,
                alloc: 1,
                mtime: 0,
            })
            .unwrap();
            assert!(
                decode(&encode(&t, "local:/home/me", 1)).is_none(),
                "{bad:?} taken"
            );
        }
        // (odd names a walk does give are kept)
        assert!(decode(&encode(&sample(), "s", 1)).is_some());
    }

    #[test]
    fn a_cache_of_a_chain_60000_deep_is_read_at_once() {
        // (each node pushed with its whole chain above: 8 s to read)
        let mut t = Tree::new(OsStr::new("r"), 0);
        let chain = (0..60_000u32)
            .map(|i| Entry {
                parent: i,
                name: OsStr::new("dd").into(),
                kind: Kind::Dir,
                size: 0,
                alloc: 0,
                mtime: 0,
            })
            .chain(std::iter::once(Entry {
                parent: 60_000,
                name: OsStr::new("bottom.txt").into(),
                kind: Kind::File,
                size: 5,
                alloc: 5,
                mtime: 3,
            }))
            .collect();
        assert!(t.apply(crate::tree::Batch {
            first_id: 1,
            entries: chain,
            listings: vec![],
            perms: vec![],
        }));
        let bytes = encode(&t, "local:/x", 1);
        let start = std::time::Instant::now();
        let (_, back) = decode(&bytes).expect("decodes");
        let took = start.elapsed();
        eprintln!("a chain of 60 000 read back in {took:?}");
        assert_eq!(back.len(), 60_002);
        assert_eq!(
            (back.root().total, back.root().count, back.root().newest),
            (5, 1, 3)
        );
        assert!(took < std::time::Duration::from_secs(1), "{took:?}");
    }

    #[test]
    fn the_temporary_folder_is_never_the_cache() {
        // (no cache folder of the user's: nothing cached - the temporary
        // folder is everyone's, another user could have filled it first)
        assert_eq!(dir_in(None), None);
        let home = PathBuf::from("/home/me/.cache");
        assert!(dir_in(Some(home.clone())).unwrap().starts_with(&home));
    }

    #[cfg(unix)]
    #[test]
    fn a_cache_another_user_could_write_is_not_read() {
        use std::os::unix::fs::PermissionsExt;
        let dir = Scratch::new("cache-own");
        let walks = dir.path().join("walks");
        save(&walks, "local:/p", &encode(&sample(), "local:/p", 1)).unwrap();
        assert!(load(&walks, "local:/p").is_some());
        let chmod = |p: &Path, m: u32| {
            std::fs::set_permissions(p, std::fs::Permissions::from_mode(m)).unwrap()
        };
        let file = path_for(&walks, "local:/p");
        // a folder everyone may write to
        chmod(&walks, 0o777);
        assert!(load(&walks, "local:/p").is_none());
        chmod(&walks, 0o700);
        // a file everyone may write to
        chmod(&file, 0o666);
        assert!(load(&walks, "local:/p").is_none());
        chmod(&file, 0o600);
        assert!(load(&walks, "local:/p").is_some());
        // a link in the file's place (to a good file elsewhere)
        let elsewhere = dir.path().join("elsewhere.afmwalk");
        std::fs::rename(&file, &elsewhere).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &file).unwrap();
        assert!(load(&walks, "local:/p").is_none());
        std::fs::remove_file(&file).unwrap();
        std::fs::rename(&elsewhere, &file).unwrap();
        // another user's file (only root can make one, where that user
        // exists: not in every sandbox)
        use std::os::unix::ffi::OsStrExt;
        let c = std::ffi::CString::new(file.as_os_str().as_bytes()).unwrap();
        // SAFETY: a NUL-ended path
        if unsafe { libc::chown(c.as_ptr(), 65534, 65534) } == 0 {
            assert!(load(&walks, "local:/p").is_none());
        } else {
            eprintln!("no file of another user's can be made here: not checked");
        }
    }

    #[cfg(unix)]
    #[test]
    fn the_cache_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let dir = Scratch::new("cache-private");
        let walks = dir.path().join("walks");
        // (a folder an older version left open to everyone)
        std::fs::create_dir_all(&walks).unwrap();
        std::fs::set_permissions(&walks, std::fs::Permissions::from_mode(0o755)).unwrap();
        save(&walks, "local:/p", &encode(&sample(), "local:/p", 1)).unwrap();
        let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&walks), 0o700);
        assert_eq!(mode(&path_for(&walks, "local:/p")), 0o600);
    }

    #[test]
    fn pruning_sweeps_old_half_written_and_too_much() {
        let dir = Scratch::new("cache-prune");
        let d = dir.path();
        for k in 0..5 {
            save(d, &format!("s{k}"), &vec![7u8; 1000]).unwrap();
        }
        std::fs::write(d.join("x.tmp123"), b"half").unwrap();
        std::fs::write(d.join("unrelated.txt"), b"keep").unwrap();
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(90 * 86_400);
        let f = std::fs::File::options()
            .write(true)
            .open(path_for(d, "s0"))
            .unwrap();
        f.set_modified(old).unwrap();
        let t = std::fs::File::options()
            .write(true)
            .open(d.join("x.tmp123"))
            .unwrap();
        t.set_modified(old).unwrap();
        // the old one and the half-written one go; then the oldest while
        // over 2500 bytes
        let p = prune(
            d,
            2500,
            std::time::Duration::from_secs(MAX_AGE_DAYS * 86_400),
        );
        assert_eq!(p.files, 4, "{p:?}");
        assert!(!path_for(d, "s0").exists());
        assert!(!d.join("x.tmp123").exists());
        assert!(d.join("unrelated.txt").exists(), "only its own files");
        assert_eq!(usage(d).1, 3, "two cache files and the unrelated one");
        assert_eq!(clear(d).files, 2);
        assert_eq!(usage(d).1, 1);
    }

    #[test]
    fn sparse_sizes_round_trip() {
        let mut t = sample();
        t.nodes[2].alloc = 4096;
        let (_, back) = decode(&encode(&t, "s", 1)).unwrap();
        assert_eq!(back.nodes[2].alloc, 4096);
        assert_eq!(back.nodes[2].size, t.nodes[2].size);
    }

    #[test]
    fn saves_and_loads_by_source() {
        let dir = Scratch::new("cache");
        let t = sample();
        save(dir.path(), "local:/x", &encode(&t, "local:/x", 5)).unwrap();
        assert!(load(dir.path(), "local:/x").is_some());
        assert!(load(dir.path(), "local:/y").is_none());
        // a file of another source under this key's name is not taken
        std::fs::copy(
            path_for(dir.path(), "local:/x"),
            path_for(dir.path(), "local:/z"),
        )
        .unwrap();
        assert!(load(dir.path(), "local:/z").is_none());
        assert_eq!(key("a").len(), 20);
    }

    /// Without a home, the session's own folder is preferred for what
    /// would go under the shared temporary one - when it is the user's own
    /// and no link; else the temporary folder's `NAME-UID`.
    #[cfg(unix)]
    #[test]
    fn the_session_s_own_folder_is_preferred_to_the_shared_one() {
        use std::os::unix::fs::PermissionsExt;
        let s = Scratch::new("runtime-dir");
        let run = s.path().join("run");
        make_private_dir(&run).unwrap();
        assert_eq!(private_temp_in(Some(run.clone()), "afm"), run.join("afm"));
        let shared = |p: PathBuf| {
            p.starts_with(std::env::temp_dir())
                && p.ends_with(format!(
                    "afm-{}",
                    // SAFETY: geteuid only reads the process's id
                    unsafe { libc::geteuid() }
                ))
        };
        // none, a relative one, a link, one others may write to: not used
        assert!(shared(private_temp_in(None, "afm")));
        assert!(shared(private_temp_in(Some("run".into()), "afm")));
        let link = s.path().join("link");
        std::os::unix::fs::symlink(&run, &link).unwrap();
        assert!(shared(private_temp_in(Some(link), "afm")));
        std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o777)).unwrap();
        assert!(shared(private_temp_in(Some(run), "afm")));
    }
}
