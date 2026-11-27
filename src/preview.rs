//! What the inspect panel shows of a file: its details (path, size, times,
//! owner and mode, type) and a preview - text (the first 64 KB, any bytes
//! safe: control characters escaped, bidirectional overrides shown), an
//! image (decoded on a thread of its own, its size capped) or a hex dump.
//! Remote files are read through MCP `read_file` with a byte limit. Nothing
//! here runs on the window's thread.

use crate::mcp::{Client, PathArg};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// The most bytes read for a text or hex preview.
pub const TEXT_BYTES: usize = 64 * 1024;
/// The largest image file decoded (local), and read remotely.
pub const IMAGE_FILE_BYTES: u64 = 32 << 20;
pub const REMOTE_IMAGE_BYTES: u32 = 4 << 20;
/// The largest picture shown (pixels on the long side).
pub const IMAGE_SIDE: u32 = 1024;
/// The most memory a picture may take while it is decoded.
pub const IMAGE_ALLOC: u64 = 128 << 20;
/// The most lines of a text preview (each line costs every frame).
pub const TEXT_LINES: usize = 2000;

#[derive(Clone, Debug)]
pub enum Content {
    Text(String),
    Hex(String),
    Image(Arc<egui::ColorImage>, [u32; 2]),
    Empty,
    Error(String),
}

/// A file's details.
#[derive(Clone, Debug, Default)]
pub struct Details {
    pub rows: Vec<(String, String)>,
}

#[derive(Clone, Debug)]
pub struct Preview {
    pub content: Content,
    /// Read only in part.
    pub truncated: bool,
    pub details: Details,
}

/// Where a file is.
#[derive(Clone, Debug)]
pub enum Where {
    Local(PathBuf),
    Remote {
        client: Arc<Client>,
        backend: String,
        path: Vec<u8>,
    },
}

fn is_image_name(name: &str) -> bool {
    let l = name.to_ascii_lowercase();
    l.ends_with(".png") || l.ends_with(".jpg") || l.ends_with(".jpeg")
}

/// Text or not: no NUL, and few control characters other than white space.
pub fn looks_like_text(b: &[u8]) -> bool {
    if b.contains(&0) {
        return false;
    }
    let text = String::from_utf8_lossy(b);
    let total = text.chars().count().max(1);
    let odd = text
        .chars()
        .filter(|c| {
            (c.is_control() && !matches!(c, '\n' | '\r' | '\t' | '\u{c}')) || *c == '\u{fffd}'
        })
        .count();
    odd * 20 <= total
}

/// Text made safe to show: control characters and bidirectional or
/// invisible formatting as visible escapes (newlines and tabs kept).
pub fn safe_text(b: &[u8]) -> String {
    safe_text_lines(b, usize::MAX).0
}

/// [`safe_text`], at most `max_lines` lines; whether it was cut.
pub fn safe_text_lines(b: &[u8], max_lines: usize) -> (String, bool) {
    let text = String::from_utf8_lossy(b);
    let mut out = String::with_capacity(text.len());
    let mut lines = 0usize;
    for c in text.chars() {
        match c {
            '\n' => {
                lines += 1;
                if lines >= max_lines {
                    return (out, true);
                }
                out.push(c);
            }
            '\t' => out.push(c),
            '\r' => {}
            c if c.is_control() => out.push_str(&format!("\\x{:02x}", c as u32)),
            '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2066}'..='\u{2069}'
            | '\u{feff}' => out.push_str(&format!("\\u{{{:x}}}", c as u32)),
            c => out.push(c),
        }
    }
    (out, false)
}

/// A hex dump: offset, sixteen bytes, their printable characters.
pub fn hex_dump(b: &[u8], max: usize) -> String {
    let mut out = String::new();
    for (row, chunk) in b[..b.len().min(max)].chunks(16).enumerate() {
        out.push_str(&format!("{:08x}  ", row * 16));
        for i in 0..16 {
            match chunk.get(i) {
                Some(v) => out.push_str(&format!("{v:02x} ")),
                None => out.push_str("   "),
            }
            if i == 7 {
                out.push(' ');
            }
        }
        out.push_str(" |");
        for &v in chunk {
            out.push(if (0x20..0x7f).contains(&v) {
                v as char
            } else {
                '.'
            });
        }
        out.push_str("|\n");
    }
    out
}

/// A picture from a file's bytes, at most [`IMAGE_SIDE`] on its long side;
/// one that would take more than [`IMAGE_ALLOC`] to decode is refused
/// before anything is allocated.
pub fn decode_image(bytes: &[u8]) -> Result<(egui::ColorImage, [u32; 2]), image::ImageError> {
    // (a PNG's ancillary chunks - a colour profile, compressed text - are
    // left out before decoding: an iCCP chunk of 2 MB inflates to 2 GB)
    let essential = png_essentials(bytes);
    let bytes = essential.as_deref().unwrap_or(bytes);
    let reader = || {
        image::ImageReader::new(std::io::Cursor::new(bytes))
            .with_guessed_format()
            .map_err(image::ImageError::IoError)
    };
    // (its size from the header first: the decoded picture, as RGBA, and
    // its copy must fit)
    let (w, h) = reader()?.into_dimensions()?;
    let need = u64::from(w) * u64::from(h) * 4 * 2;
    if need > IMAGE_ALLOC {
        return Err(image::ImageError::Limits(
            image::error::LimitError::from_kind(image::error::LimitErrorKind::InsufficientMemory),
        ));
    }
    let mut r = reader()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(20_000);
    limits.max_image_height = Some(20_000);
    limits.max_alloc = Some(IMAGE_ALLOC);
    r.limits(limits);
    let img = r.decode()?;
    let size = [img.width(), img.height()];
    let thumb = if img.width().max(img.height()) > IMAGE_SIDE {
        img.thumbnail(IMAGE_SIDE, IMAGE_SIDE)
    } else {
        img
    };
    let rgba = thumb.to_rgba8();
    let ci = egui::ColorImage::from_rgba_unmultiplied(
        [rgba.width() as usize, rgba.height() as usize],
        rgba.as_raw(),
    );
    Ok((ci, size))
}

/// The most characters of a line of a preview laid out (a line of 64 KB
/// of escaped control bytes is a quarter of a million glyphs).
pub const LINE_CHARS: usize = 4000;

/// `text` with every line cut at `max` characters; whether any was.
pub fn cut_lines(text: &str, max: usize) -> (String, bool) {
    let mut cut = false;
    let lines: Vec<String> = text
        .split('\n')
        .map(|l| match l.char_indices().nth(max) {
            Some((at, _)) => {
                cut = true;
                format!("{}…", &l[..at])
            }
            None => l.to_string(),
        })
        .collect();
    (lines.join("\n"), cut)
}

/// A PNG with only the chunks that make its picture (IHDR, PLTE, tRNS,
/// IDAT, IEND); None if it is no PNG or needs nothing left out.
pub fn png_essentials(bytes: &[u8]) -> Option<Vec<u8>> {
    const SIG: &[u8] = b"\x89PNG\r\n\x1a\n";
    if !bytes.starts_with(SIG) {
        return None;
    }
    let mut out = SIG.to_vec();
    let mut at = SIG.len();
    let mut dropped = false;
    while at + 12 <= bytes.len() {
        let len = u32::from_be_bytes(bytes[at..at + 4].try_into().ok()?) as usize;
        let end = at.checked_add(12)?.checked_add(len)?;
        let kind = &bytes[at + 4..at + 8];
        let keep = matches!(kind, b"IHDR" | b"PLTE" | b"tRNS" | b"IDAT" | b"IEND");
        if end > bytes.len() {
            // (cut short: what is there, as it is - the decoder says)
            out.extend_from_slice(&bytes[at..]);
            break;
        }
        if keep {
            out.extend_from_slice(&bytes[at..end]);
        } else {
            dropped = true;
        }
        at = end;
        if kind == b"IEND" {
            break;
        }
    }
    dropped.then_some(out)
}

fn classify(bytes: &[u8], name: &str, total: u64) -> (Content, bool) {
    if bytes.is_empty() {
        return (Content::Empty, false);
    }
    if is_image_name(name) {
        match decode_image(bytes) {
            Ok((img, size)) => return (Content::Image(Arc::new(img), size), false),
            Err(image::ImageError::Limits(_)) => {
                return (
                    Content::Error("the picture is too big to preview here".into()),
                    false,
                );
            }
            // (not a picture after all: its bytes)
            Err(_) => {}
        }
    }
    let shown = &bytes[..bytes.len().min(TEXT_BYTES)];
    let truncated = total > shown.len() as u64 || bytes.len() > shown.len();
    if looks_like_text(shown) {
        let (text, cut) = safe_text_lines(shown, TEXT_LINES);
        let (text, long) = cut_lines(&text, LINE_CHARS);
        (Content::Text(text), truncated || cut || long)
    } else if let Some(utf8) = other_text(shown) {
        // (UTF-16 or Latin-1: shown as the text it is, not as hex)
        let (text, cut) = safe_text_lines(utf8.as_bytes(), TEXT_LINES);
        let (text, long) = cut_lines(&text, LINE_CHARS);
        (Content::Text(text), truncated || cut || long)
    } else {
        (Content::Hex(hex_dump(shown, 4096)), truncated)
    }
}

/// How text of two- or four-byte units is laid out: the unit's size,
/// little-endian or not, and the bytes of its mark at the start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wide {
    pub unit: usize,
    pub le: bool,
    pub mark: usize,
}

/// UTF-16 or UTF-32 by the start of a file (its byte order mark; without
/// one, UTF-16 by every other byte zero), if that is what it is - the
/// conditions only, not whether it reads as text.
fn wide_of(b: &[u8]) -> Option<Wide> {
    let w = |unit, le, mark| Some(Wide { unit, le, mark });
    if b.starts_with(&[0xff, 0xfe, 0, 0]) {
        w(4, true, 4)
    } else if b.starts_with(&[0, 0, 0xfe, 0xff]) {
        w(4, false, 4)
    } else if b.starts_with(&[0xef, 0xbb, 0xbf]) {
        // (UTF-8's mark: UTF-8 text, or nothing - never Latin-1 of bytes)
        None
    } else if b.starts_with(&[0xff, 0xfe]) {
        w(2, true, 2)
    } else if b.starts_with(&[0xfe, 0xff]) {
        w(2, false, 2)
    } else if b.len() >= 4 {
        // (no mark: the zero high bytes of ASCII text tell the order)
        let pairs = b.len() / 2;
        let odd_zero = b.iter().skip(1).step_by(2).filter(|x| **x == 0).count();
        let even_zero = b.iter().step_by(2).filter(|x| **x == 0).count();
        if odd_zero * 10 >= pairs * 6 && even_zero * 10 <= pairs {
            w(2, true, 0)
        } else if even_zero * 10 >= pairs * 6 && odd_zero * 10 <= pairs {
            w(2, false, 0)
        } else {
            None
        }
    } else {
        None
    }
}

/// Units of `w`'s kind (no mark) as text; a unit cut at the end dropped.
pub fn decode_wide(b: &[u8], w: Wide) -> String {
    if w.unit == 4 {
        return b
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| {
                let v = if w.le {
                    u32::from_le_bytes(*c)
                } else {
                    u32::from_be_bytes(*c)
                };
                char::from_u32(v).unwrap_or('\u{fffd}')
            })
            .collect();
    }
    let units = b.as_chunks::<2>().0.iter().map(|c| {
        if w.le {
            u16::from_le_bytes([c[0], c[1]])
        } else {
            u16::from_be_bytes([c[0], c[1]])
        }
    });
    char::decode_utf16(units)
        .map(|r| r.unwrap_or('\u{fffd}'))
        .collect()
}

fn reads_as_text(t: &str) -> bool {
    !t.is_empty() && looks_like_text(t.replace('\0', "\u{fffd}").as_bytes())
}

/// The layout of a file of UTF-16 or UTF-32 text, by its start (`head`),
/// if it is one and reads as text: a window of it further on (no mark of
/// its own, maybe no ASCII) is read the same way.
pub fn wide_text(head: &[u8]) -> Option<Wide> {
    let w = wide_of(head)?;
    reads_as_text(&decode_wide(&head[w.mark..], w)).then_some(w)
}

/// Text that is no UTF-8: UTF-16 (by its byte order mark, or by every
/// other byte zero) or Latin-1 (single bytes, some over 127, no NUL) - as
/// UTF-8, if it reads as text.
pub fn other_text(b: &[u8]) -> Option<String> {
    let candidate = if let Some(w) = wide_of(b) {
        Some(decode_wide(&b[w.mark..], w))
    } else if b.len() >= 4
        && !b.starts_with(&[0xef, 0xbb, 0xbf])
        && !b.contains(&0)
        && std::str::from_utf8(b).is_err()
    {
        Some(b.iter().map(|&x| x as char).collect())
    } else {
        None
    };
    candidate.filter(|t| reads_as_text(t))
}

/// `rwxr-x---` and the like, with the type's letter first (`d` a folder,
/// `l` a link, `b` and `c` devices, `p` a pipe, `s` a socket) and the
/// special bits where they are (`s`/`S` set-user-id and set-group-id,
/// `t`/`T` sticky).
pub fn mode_string(mode: u32, dir: bool, link: bool) -> String {
    let mut s = String::with_capacity(10);
    let fmt = mode & 0o170000;
    s.push(if link {
        'l'
    } else if dir {
        'd'
    } else {
        match fmt {
            0o060000 => 'b',
            0o020000 => 'c',
            0o010000 => 'p',
            0o140000 => 's',
            _ => '-',
        }
    });
    let perm = crate::tree::Perm {
        mode: (mode & 0o7777) as u16,
        owner: 0,
        may: crate::tree::Perm::MODE,
    };
    s.push_str(&perm.mode_string());
    s
}

/// A group's name from a group text (`/etc/group`), by its id.
pub fn group_name(group: &str, gid: u32) -> Option<String> {
    group.lines().find_map(|l| {
        let mut f = l.split(':');
        let name = f.next()?;
        let _ = f.next();
        let id: u32 = f.next()?.parse().ok()?;
        (id == gid).then(|| name.to_string())
    })
}

/// A device number's major and minor parts (Linux's encoding; macOS's
/// and the BSDs' eight and twenty-four bits).
pub fn dev_numbers(rdev: u64) -> (u64, u64) {
    if cfg!(any(target_os = "macos", target_os = "freebsd")) {
        ((rdev >> 24) & 0xff, rdev & 0xff_ffff)
    } else {
        (
            ((rdev >> 8) & 0xfff) | ((rdev >> 32) & !0xfff),
            (rdev & 0xff) | ((rdev >> 12) & !0xff),
        )
    }
}

/// What stands out about an entry's permissions, in words.
pub fn special_words(perm: crate::tree::Perm, kind: crate::tree::Kind) -> Vec<&'static str> {
    let mut w = Vec::new();
    if kind == crate::tree::Kind::Link || !perm.has_mode() {
        return w;
    }
    if kind != crate::tree::Kind::Dir && perm.setuid() {
        w.push("set-user-id: runs with its owner's rights");
    }
    if perm.setgid() {
        w.push(if kind == crate::tree::Kind::Dir {
            "set-group-id: what is made in it takes its group"
        } else {
            "set-group-id: runs with its group's rights"
        });
    }
    if perm.world_writable() {
        w.push(if kind == crate::tree::Kind::Dir && perm.sticky() {
            "anyone may add to it; sticky: only an owner removes theirs"
        } else if kind == crate::tree::Kind::Dir {
            "anyone may add, remove and swap what is in it"
        } else {
            "anyone may change it"
        });
    } else if kind == crate::tree::Kind::Dir && perm.sticky() {
        w.push("sticky: only an owner removes theirs");
    }
    w
}

/// A user's name from a passwd text (`/etc/passwd`), by its id.
pub fn user_name(passwd: &str, uid: u32) -> Option<String> {
    passwd.lines().find_map(|l| {
        let mut f = l.split(':');
        let name = f.next()?;
        let _ = f.next();
        let id: u32 = f.next()?.parse().ok()?;
        (id == uid).then(|| name.to_string())
    })
}

/// A time for people (UTC; seconds since 1970).
pub fn time_string(secs: i64) -> String {
    if secs <= 0 {
        return "unknown".into();
    }
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    // civil from days (H. Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02} UTC",
        rem / 3600,
        (rem / 60) % 60
    )
}

/// The local time's offset from UTC at `secs` (seconds; None where it
/// cannot be known).
pub fn local_offset(secs: i64) -> Option<i64> {
    #[cfg(unix)]
    {
        let t = secs as libc::time_t;
        // SAFETY: localtime_r writes only into the tm given
        let mut tm: libc::tm = unsafe { std::mem::zeroed() };
        let ok = unsafe { !libc::localtime_r(&t, &mut tm).is_null() };
        ok.then_some(tm.tm_gmtoff)
    }
    #[cfg(not(unix))]
    {
        let _ = secs;
        None
    }
}

/// A time for people: local (with its offset) where the offset is known,
/// else UTC.
pub fn time_local(secs: i64) -> String {
    match local_offset(secs) {
        Some(off) if secs > 0 && off != 0 => {
            let s = time_string(secs + off);
            let sign = if off < 0 { '-' } else { '+' };
            let a = off.abs();
            format!(
                "{} (UTC{sign}{:02}:{:02})",
                s.trim_end_matches(" UTC"),
                a / 3600,
                (a / 60) % 60
            )
        }
        _ => time_string(secs),
    }
}

fn system_time(t: std::io::Result<std::time::SystemTime>) -> i64 {
    t.ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs() as i64)
}

/// A local file's details (lstat: a link is described as the link).
pub fn local_details(path: &Path) -> Details {
    let mut rows = vec![(
        "path".to_string(),
        crate::tree::display_text(path.as_os_str()),
    )];
    match std::fs::symlink_metadata(path) {
        Err(e) => rows.push(("error".into(), e.to_string())),
        Ok(m) => {
            let ft = m.file_type();
            rows.push((
                "kind".into(),
                if ft.is_symlink() {
                    "symbolic link".into()
                } else if ft.is_dir() {
                    "folder".into()
                } else if ft.is_file() {
                    "file".into()
                } else {
                    "special file".into()
                },
            ));
            if ft.is_symlink()
                && let Ok(target) = std::fs::read_link(path)
            {
                rows.push((
                    "points to".into(),
                    crate::tree::display_text(target.as_os_str()),
                ));
            }
            if !ft.is_dir() {
                rows.push((
                    "size".into(),
                    format!("{} ({} bytes)", crate::hw::human_bytes(m.len()), m.len()),
                ));
            }
            rows.push(("changed".into(), time_local(system_time(m.modified()))));
            rows.push(("accessed".into(), time_local(system_time(m.accessed()))));
            if let Ok(t) = m.created() {
                rows.push(("created".into(), time_local(system_time(Ok(t)))));
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                rows.push((
                    "mode".into(),
                    format!(
                        "{} ({:04o})",
                        mode_string(m.mode(), ft.is_dir(), ft.is_symlink()),
                        m.mode() & 0o7777
                    ),
                ));
                let passwd = std::fs::read_to_string("/etc/passwd").unwrap_or_default();
                let groups = std::fs::read_to_string("/etc/group").unwrap_or_default();
                let owner = user_name(&passwd, m.uid()).unwrap_or_else(|| m.uid().to_string());
                let group = group_name(&groups, m.gid()).unwrap_or_else(|| m.gid().to_string());
                rows.push(("owner".into(), format!("{owner} (uid {})", m.uid())));
                rows.push(("group".into(), format!("{group} (gid {})", m.gid())));
                let kind = if ft.is_symlink() {
                    crate::tree::Kind::Link
                } else if ft.is_dir() {
                    crate::tree::Kind::Dir
                } else if ft.is_file() {
                    crate::tree::Kind::File
                } else {
                    crate::tree::Kind::Other
                };
                let perm = crate::walk::perm_of(&m, kind);
                rows.push(("you can".into(), perm.may_words(kind)));
                for w in special_words(perm, kind) {
                    rows.push(("note".into(), w.into()));
                }
                use std::os::unix::fs::FileTypeExt;
                if ft.is_block_device() || ft.is_char_device() {
                    let (major, minor) = dev_numbers(m.rdev());
                    rows.push((
                        "device".into(),
                        format!(
                            "{} device {major}:{minor}",
                            if ft.is_block_device() {
                                "block"
                            } else {
                                "character"
                            }
                        ),
                    ));
                }
            }
            #[cfg(not(unix))]
            {
                rows.push(("read-only".into(), m.permissions().readonly().to_string()));
                rows.push((
                    "you can".into(),
                    if m.permissions().readonly() {
                        "read (the read-only attribute; the access lists are not read)".into()
                    } else {
                        "read, write (the access lists are not read)".into()
                    },
                ));
            }
        }
    }
    Details { rows }
}

/// A regular file opened to be read - its type checked before anything
/// opens it for reading, so a device, a pipe or a socket is never opened
/// (opening one can act: a watchdog armed, a tape rewound), whatever
/// swapped a folder above it meanwhile. On Linux: opened as a bare
/// reference first (`O_PATH`, which runs no driver), its type read from
/// that, then opened again through it - the same inode, checked again.
/// Elsewhere: `lstat`, then opened without following a link or waiting,
/// then the handle compared with what `lstat` saw.
///
/// On Linux, too, a file of the kernel's own file systems (`/proc`,
/// `/sys`, debugfs, tracefs and the like: [`system_fs`]) is opened only
/// where its path says it lies there - one reached through a folder
/// swapped for a link (`dir/sub` now `/proc/self`) is refused, whatever
/// the path's text says: the rules of [`crate::systree`] judge by that
/// text.
pub fn open_regular(path: &Path) -> std::io::Result<std::fs::File> {
    let not_regular = || {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "not a regular file: not opened",
        )
    };
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
        use std::os::unix::io::FromRawFd;
        let c = std::ffi::CString::new(path.as_os_str().as_bytes()).map_err(|_| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "a NUL in the path")
        })?;
        // SAFETY: a NUL-ended path; the descriptor is owned by the File
        let fd = unsafe {
            libc::open(
                c.as_ptr(),
                libc::O_PATH | libc::O_NOFOLLOW | libc::O_CLOEXEC,
            )
        };
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        let reference = unsafe { std::fs::File::from_raw_fd(fd) };
        let m = reference.metadata()?;
        if !m.file_type().is_file() {
            return Err(not_regular());
        }
        if let Some(fs) = system_fs(&reference)
            && crate::systree::tree_of(path) != Some(fs)
        {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "a file of the system's own trees, reached through a link: not read",
            ));
        }
        let f = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY | libc::O_CLOEXEC)
            .open(format!("/proc/self/fd/{fd}"))
            .or_else(|_| {
                // (no /proc: opened by its path, the handle compared below)
                std::fs::OpenOptions::new()
                    .read(true)
                    .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW | libc::O_NOCTTY)
                    .open(path)
            })?;
        let n = f.metadata()?;
        if !n.file_type().is_file() || n.dev() != m.dev() || n.ino() != m.ino() {
            return Err(not_regular());
        }
        Ok(f)
    }
    #[cfg(all(unix, not(target_os = "linux")))]
    {
        use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
        let m = std::fs::symlink_metadata(path)?;
        if !m.file_type().is_file() {
            return Err(not_regular());
        }
        let f = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW | libc::O_NOCTTY)
            .open(path)?;
        let n = f.metadata()?;
        if !n.file_type().is_file() || n.dev() != m.dev() || n.ino() != m.ino() {
            return Err(not_regular());
        }
        Ok(f)
    }
    #[cfg(not(unix))]
    {
        let m = std::fs::symlink_metadata(path)?;
        if !m.file_type().is_file() {
            return Err(not_regular());
        }
        let f = std::fs::File::open(path)?;
        if !f.metadata()?.is_file() {
            return Err(not_regular());
        }
        Ok(f)
    }
}

/// The system tree an open file lies in by its file system (`fstatfs`):
/// `/proc`'s, or one of the kernel's own that live under `/sys` (sysfs,
/// debugfs, tracefs, securityfs, the cgroups', bpf, configfs, pstore,
/// efivarfs) - None for any other.
#[cfg(target_os = "linux")]
fn system_fs(f: &std::fs::File) -> Option<crate::systree::SysKind> {
    use crate::systree::SysKind;
    use std::os::unix::io::AsRawFd;
    let mut st = std::mem::MaybeUninit::<libc::statfs>::zeroed();
    // SAFETY: an open descriptor (an O_PATH one does) and room for the answer
    if unsafe { libc::fstatfs(f.as_raw_fd(), st.as_mut_ptr()) } != 0 {
        return None;
    }
    // SAFETY: filled by the call that succeeded
    let magic = (unsafe { st.assume_init() }.f_type as u64 & 0xffff_ffff) as u32;
    match magic {
        0x9fa0 => Some(SysKind::Proc),
        0x6265_6572 // sysfs
        | 0x6462_6720 // debugfs
        | 0x7472_6163 // tracefs
        | 0x7363_6673 // securityfs
        | 0x0027_e0eb // cgroup
        | 0x6367_7270 // cgroup2
        | 0xcafe_4a11 // bpf
        | 0x6265_6570 // configfs
        | 0x6165_676c // pstore
        | 0xde5e_81e4 // efivarfs
        => Some(SysKind::Sys),
        _ => None,
    }
}

/// Up to `cap` bytes of a regular file - nothing of a pipe, a device, a
/// socket or a link ([`open_regular`]: none of them is opened).
pub fn read_regular(path: &Path, cap: u64) -> std::io::Result<Vec<u8>> {
    let f = match open_regular(path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::InvalidInput => return Ok(Vec::new()),
        // (a link: O_NOFOLLOW refuses it - nothing to show)
        #[cfg(unix)]
        Err(e) if e.raw_os_error() == Some(libc::ELOOP) => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut b = Vec::new();
    f.take(cap).read_to_end(&mut b)?;
    Ok(b)
}

/// `/proc/PID` (a process's folder: its summary is shown).
fn is_process_dir(path: &Path) -> bool {
    let mut c = path.components();
    c.next() == Some(std::path::Component::RootDir)
        && c.next() == Some(std::path::Component::Normal("proc".as_ref()))
        && matches!(c.next(), Some(std::path::Component::Normal(p)) if p.to_str().is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())))
        && c.next().is_none()
}

/// Reads a preview of `at` (named `name`, `size` bytes as the walk saw it).
pub fn load(at: &Where, name: &str, size: u64, is_dir: bool) -> Preview {
    match at {
        Where::Local(path) => {
            let details = local_details(path);
            // (the system's own trees: crate::systree's rules)
            let rule = crate::systree::preview_rule(path);
            if let crate::systree::PreviewRule::Off(why) = rule {
                return Preview {
                    content: Content::Error(why.into()),
                    truncated: false,
                    details,
                };
            }
            if rule != crate::systree::PreviewRule::Normal && is_process_dir(path) {
                return Preview {
                    content: Content::Text(crate::systree::process_summary(path)),
                    truncated: false,
                    details,
                };
            }
            if is_dir {
                return Preview {
                    content: Content::Empty,
                    truncated: false,
                    details,
                };
            }
            let image = is_image_name(name) && size <= IMAGE_FILE_BYTES;
            let cap = if image {
                IMAGE_FILE_BYTES
            } else {
                TEXT_BYTES as u64
            };
            let read = match rule {
                crate::systree::PreviewRule::Bounded { cap: c, time } => {
                    crate::systree::read_bounded(path, c.min(cap), time)
                }
                _ => read_regular(path, cap),
            };
            let (content, truncated) = match read {
                Ok(b) => classify(&b, name, size),
                Err(e) => (Content::Error(e.to_string()), false),
            };
            Preview {
                content,
                truncated,
                details,
            }
        }
        Where::Remote {
            client,
            backend,
            path,
        } => {
            let shown = crate::tree::display_text(&crate::tree::os_from_bytes(path));
            let mut rows = vec![
                ("path".to_string(), shown),
                ("backend".to_string(), backend.clone()),
            ];
            let arg = PathArg::from_bytes(path);
            if let Ok(v) = client.stat(backend, &arg, Duration::from_secs(30)) {
                if let Some(s) = v.size {
                    rows.push((
                        "size".into(),
                        format!("{} ({s} bytes)", crate::hw::human_bytes(s)),
                    ));
                }
                if let Some(m) = v.modified {
                    rows.push(("changed".into(), time_local(m)));
                }
                if let Some(m) = v.mode {
                    rows.push(("mode".into(), m));
                }
            }
            let details = Details { rows };
            if is_dir {
                return Preview {
                    content: Content::Empty,
                    truncated: false,
                    details,
                };
            }
            let image = is_image_name(name) && size <= REMOTE_IMAGE_BYTES as u64;
            let cap = if image {
                REMOTE_IMAGE_BYTES
            } else {
                TEXT_BYTES as u32
            };
            let (content, truncated) =
                match client.read(backend, &arg, cap, Duration::from_secs(60)) {
                    Ok(b) => classify(&b, name, size),
                    Err(e) => (Content::Error(e), false),
                };
            Preview {
                content,
                truncated,
                details,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testdir::Scratch;

    #[test]
    fn latin1_and_utf16_text_is_shown_as_text() {
        let latin1 = b"Gr\xfc\xdfe aus K\xf6ln, \xe0 bient\xf4t\n".to_vec();
        assert_eq!(
            other_text(&latin1).as_deref(),
            Some("Grüße aus Köln, à bientôt\n")
        );
        let mut le = vec![0xff, 0xfe];
        for u in "Hallo Welt\nzweite Zeile".encode_utf16() {
            le.extend_from_slice(&u.to_le_bytes());
        }
        assert_eq!(other_text(&le).as_deref(), Some("Hallo Welt\nzweite Zeile"));
        let be: Vec<u8> = "no mark here"
            .encode_utf16()
            .flat_map(|u| u.to_be_bytes())
            .collect();
        assert_eq!(other_text(&be).as_deref(), Some("no mark here"));
        // through the preview: text, not hex
        let (c, _) = classify(&latin1, "brief.txt", latin1.len() as u64);
        assert!(
            matches!(c, Content::Text(ref t) if t.contains("Köln")),
            "{c:?}"
        );
        let (c, _) = classify(&le, "notes.txt", le.len() as u64);
        assert!(
            matches!(c, Content::Text(ref t) if t.contains("zweite")),
            "{c:?}"
        );
        // a program stays hex
        let elf = b"\x7fELF\x02\x01\x01\x00\x00\x00\x00\x00\x00\x00\x00\x00\x02\x00\x3e\x00";
        assert!(matches!(classify(elf, "a.out", 20).0, Content::Hex(_)));
    }

    #[test]
    fn text_binary_and_odd_characters() {
        assert!(looks_like_text(b"hello\nworld\t!"));
        assert!(!looks_like_text(b"hel\x00lo"));
        assert!(!looks_like_text(&[0xffu8; 100]));
        let t = safe_text("a\u{1b}[31mred\u{202e}x\r\n".as_bytes());
        assert_eq!(t, "a\\x1b[31mred\\u{202e}x\n");
        let h = hex_dump(b"ABC\x00\x01", 100);
        assert!(h.starts_with("00000000  41 42 43 00 01"));
        assert!(h.trim_end().ends_with("|ABC..|"));
    }

    #[test]
    fn previews_local_files() {
        let dir = Scratch::new("preview");
        let text = dir.path().join("a.txt");
        std::fs::write(&text, "x".repeat(100_000)).unwrap();
        let p = load(&Where::Local(text.clone()), "a.txt", 100_000, false);
        match p.content {
            // (one line of 100 000: cut where it is laid out)
            Content::Text(t) => assert_eq!(t.chars().count(), LINE_CHARS + 1),
            other => panic!("{other:?}"),
        }
        assert!(p.truncated);
        assert!(p.details.rows.iter().any(|(k, _)| k == "size"));
        let bin = dir.path().join("b.bin");
        std::fs::write(&bin, [0u8, 1, 2, 255]).unwrap();
        assert!(matches!(
            load(&Where::Local(bin), "b.bin", 4, false).content,
            Content::Hex(_)
        ));
        // a picture, scaled down
        let png = dir.path().join("p.png");
        image::RgbaImage::from_pixel(2000, 500, image::Rgba([0, 255, 0, 255]))
            .save(&png)
            .unwrap();
        match load(&Where::Local(png), "p.png", 1, false).content {
            Content::Image(img, size) => {
                assert_eq!(size, [2000, 500]);
                assert_eq!(img.size[0], IMAGE_SIDE as usize);
            }
            other => panic!("{other:?}"),
        }
        // a broken picture falls back to hex
        let bad = dir.path().join("bad.png");
        std::fs::write(&bad, b"\x89PNG\r\n\x1a\nnot really").unwrap();
        assert!(matches!(
            load(&Where::Local(bad), "bad.png", 10, false).content,
            Content::Hex(_)
        ));
        let gone = load(
            &Where::Local(dir.path().join("missing")),
            "missing",
            0,
            false,
        );
        assert!(gone.details.rows.iter().any(|(k, _)| k == "error"));
    }

    #[cfg(unix)]
    #[test]
    fn a_fifo_is_not_read() {
        let dir = Scratch::new("preview-fifo");
        let fifo = dir.path().join("pipe");
        let c = std::ffi::CString::new(fifo.to_string_lossy().as_bytes()).unwrap();
        // SAFETY: a valid NUL-terminated path
        let made = unsafe { libc::mkfifo(c.as_ptr(), 0o600) } == 0;
        if made {
            let t = std::time::Instant::now();
            let p = load(&Where::Local(fifo), "pipe", 0, false);
            assert!(matches!(p.content, Content::Empty));
            assert!(t.elapsed() < Duration::from_secs(2));
        }
    }

    #[test]
    fn previews_remote_files() {
        let client = Arc::new(crate::mcp::tests::fake_server(true));
        let p = load(
            &Where::Remote {
                client,
                backend: "sftp-1".into(),
                path: b"/z.png".to_vec(),
            },
            "z.txt",
            10,
            false,
        );
        assert!(matches!(p.content, Content::Hex(_)));
    }

    #[test]
    fn modes_owners_times() {
        assert_eq!(mode_string(0o755, true, false), "drwxr-xr-x");
        assert_eq!(mode_string(0o640, false, false), "-rw-r-----");
        assert_eq!(
            user_name(
                "daemon:x:1:1::/usr/sbin:/bin/sh\nme:x:1000:1000::/h:/bin/sh\n",
                1000
            )
            .as_deref(),
            Some("me")
        );
        assert_eq!(user_name("garbage", 0), None);
        assert_eq!(time_string(0), "unknown");
        assert_eq!(time_string(951_868_800), "2000-03-01 00:00 UTC");
        assert_eq!(time_string(1_795_430_755), "2026-11-23 10:45 UTC");
    }
}
