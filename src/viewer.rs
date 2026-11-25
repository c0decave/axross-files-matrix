//! The viewer: a file opened inside the city - an image, text (Markdown,
//! code), a PDF's pages, a sound's waveform and tags, a video's details,
//! an archive's listing, an SQLite database's tables, or a hex dump - read
//! from the local disk or from any backend of axross's MCP server, off the
//! window's thread, in bounded windows, cancellable.
//!
//! What it is is decided by the content (its first bytes: the magic
//! numbers), the name only where the bytes do not say (text: Markdown or
//! code by the extension) - and the same way for a local file and a
//! remote one ([`sniff`]). Every decoder takes untrusted bytes: sizes are
//! read from headers before anything is allocated, every length is
//! checked against what is there, every loop is bounded; nothing is run.
//!
//! What it cannot do here, it says: sound is not played and video not
//! decoded (no decoder or audio output among the program's dependencies) -
//! their details are shown and axross's player offered; a PDF is shown as
//! the text of its pages (no renderer among them either), with "open in
//! axross" for the pages as drawn.

use crate::mcp::{Client, PathArg};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

/// What a file is, by its content.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ViewKind {
    Image,
    Text,
    Markdown,
    Code,
    Pdf,
    Audio,
    Video,
    Archive,
    Sqlite,
    Hex,
    /// Nothing in it.
    Empty,
}

impl ViewKind {
    pub fn label(self) -> &'static str {
        match self {
            ViewKind::Image => "image",
            ViewKind::Text => "text",
            ViewKind::Markdown => "Markdown",
            ViewKind::Code => "source code",
            ViewKind::Pdf => "PDF",
            ViewKind::Audio => "sound",
            ViewKind::Video => "video",
            ViewKind::Archive => "archive",
            ViewKind::Sqlite => "SQLite database",
            ViewKind::Hex => "binary",
            ViewKind::Empty => "empty",
        }
    }
}

/// How many first bytes [`sniff`] looks at.
pub const HEAD: usize = 64 * 1024;
/// The most read of a file for one view (an image, a PDF, a sound's
/// waveform, an archive's listing).
pub const MAX_FILE: u64 = 32 << 20;
/// A text's window (the next one on asking).
pub const TEXT_WINDOW: u64 = 1 << 20;
/// A line longer than this is cut (a minified file, a log of one line).
pub const LINE_MAX: usize = 2000;
/// The most a compressed stream may grow to (a bomb stops here).
pub const INFLATE_MAX: usize = 64 << 20;
/// A remote read's window and time.
pub const REMOTE_WINDOW: u32 = 4 << 20;
pub const REMOTE_TIME: Duration = Duration::from_secs(30);

fn ext(name: &str) -> String {
    name.rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default()
}

/// What `head` (the first bytes of a file named `name`) is - by its
/// magic numbers first, the name only for kinds of text.
pub fn sniff(head: &[u8], name: &str) -> ViewKind {
    let h = head;
    let at = |o: usize, m: &[u8]| h.len() >= o + m.len() && &h[o..o + m.len()] == m;
    if h.is_empty() {
        return ViewKind::Empty;
    }
    if at(0, b"\x89PNG\r\n\x1a\n")
        || at(0, b"\xff\xd8\xff")
        || at(0, b"GIF87a")
        || at(0, b"GIF89a")
        || at(0, b"BM") && h.len() > 14 && at(14, &[40, 0, 0, 0])
        || (at(0, b"RIFF") && at(8, b"WEBP"))
        || at(0, b"II*\0")
        || at(0, b"MM\0*")
    {
        return ViewKind::Image;
    }
    if at(0, b"%PDF-") {
        return ViewKind::Pdf;
    }
    if at(0, b"SQLite format 3\0") {
        return ViewKind::Sqlite;
    }
    if at(0, b"PK\x03\x04")
        || at(0, b"PK\x05\x06")
        || at(0, b"\x1f\x8b")
        || at(257, b"ustar")
        || at(0, b"7z\xbc\xaf\x27\x1c")
        || at(0, b"Rar!\x1a\x07")
        || at(0, b"\xfd7zXZ\0")
        || at(0, b"BZh")
        || at(0, b"\x28\xb5\x2f\xfd")
    {
        return ViewKind::Archive;
    }
    if (at(0, b"RIFF") && at(8, b"WAVE"))
        || at(0, b"ID3")
        || at(0, b"fLaC")
        || (h.len() >= 2 && h[0] == 0xff && h[1] & 0xe0 == 0xe0 && h[1] & 0x06 != 0)
        || (at(4, b"ftyp") && (at(8, b"M4A ") || at(8, b"M4B ")))
    {
        return ViewKind::Audio;
    }
    if at(0, b"OggS") {
        // (Ogg: Theora is video, Vorbis and Opus sound)
        return if h.windows(7).take(256).any(|w| w == b"\x80theora") {
            ViewKind::Video
        } else {
            ViewKind::Audio
        };
    }
    if at(4, b"ftyp") || at(0, b"\x1a\x45\xdf\xa3") || (at(0, b"RIFF") && at(8, b"AVI ")) {
        return ViewKind::Video;
    }
    if crate::preview::looks_like_text(&h[..h.len().min(8192)])
        || crate::preview::other_text(&h[..h.len().min(8192)]).is_some()
    {
        let e = ext(name);
        return match e.as_str() {
            "md" | "markdown" | "mdown" | "mkd" => ViewKind::Markdown,
            _ if crate::tree::FileType::of_name(std::ffi::OsStr::new(name))
                == crate::tree::FileType::Code =>
            {
                ViewKind::Code
            }
            _ => ViewKind::Text,
        };
    }
    ViewKind::Hex
}

/// Where a file's bytes come from.
pub trait Bytes: Send + Sync {
    /// Its size, when known.
    fn size(&self) -> Option<u64>;
    /// Up to `len` bytes from `offset` on (fewer at its end).
    fn read_at(&self, offset: u64, len: usize) -> Result<Vec<u8>, String>;
    /// Where it is, for the panel ("local", "sftp-1:/srv/x").
    fn place(&self) -> String;
}

/// A local file: a regular file only (lstat first; a device, a pipe, a
/// socket or a link is never opened), opened without following a link.
pub struct LocalFile {
    pub path: PathBuf,
    size: Option<u64>,
}

impl LocalFile {
    pub fn new(path: PathBuf) -> Result<LocalFile, String> {
        let m = std::fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if !m.file_type().is_file() {
            return Err("not a regular file: nothing is opened".into());
        }
        if crate::systree::tree_of(&path).is_some() {
            return Err("the system's own trees are not opened in the viewer".into());
        }
        Ok(LocalFile {
            size: Some(m.len()),
            path,
        })
    }
}

impl Bytes for LocalFile {
    fn size(&self) -> Option<u64> {
        self.size
    }
    fn read_at(&self, offset: u64, len: usize) -> Result<Vec<u8>, String> {
        use std::io::{Read, Seek, SeekFrom};
        let mut o = std::fs::OpenOptions::new();
        o.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            o.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW | libc::O_NOCTTY);
        }
        let mut f = o.open(&self.path).map_err(|e| e.to_string())?;
        if !f.metadata().map_err(|e| e.to_string())?.is_file() {
            return Err("not a regular file".into());
        }
        f.seek(SeekFrom::Start(offset)).map_err(|e| e.to_string())?;
        let mut b = Vec::with_capacity(len.min(1 << 24));
        f.take(len as u64)
            .read_to_end(&mut b)
            .map_err(|e| e.to_string())?;
        Ok(b)
    }
    fn place(&self) -> String {
        "this machine".into()
    }
}

/// A remote file, read through axross's MCP server (`read_file` with an
/// offset: a window of at most [`REMOTE_WINDOW`] a call).
pub struct RemoteFile {
    pub client: Arc<Client>,
    pub backend: String,
    pub path: PathArg,
    pub size: Option<u64>,
    pub label: String,
}

impl Bytes for RemoteFile {
    fn size(&self) -> Option<u64> {
        self.size
    }
    fn read_at(&self, offset: u64, len: usize) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        let mut at = offset;
        while out.len() < len {
            let want = ((len - out.len()) as u64).min(REMOTE_WINDOW as u64) as u32;
            let (b, more) =
                self.client
                    .read_at(&self.backend, &self.path, at, want, REMOTE_TIME)?;
            let n = b.len();
            out.extend_from_slice(&b);
            at += n as u64;
            if n == 0 || (!more && (n as u32) < want) {
                break;
            }
        }
        Ok(out)
    }
    fn place(&self) -> String {
        self.label.clone()
    }
}

/// Bytes in memory (the demo's made-up files; tests).
pub struct MemFile(pub Vec<u8>, pub String);

impl Bytes for MemFile {
    fn size(&self) -> Option<u64> {
        Some(self.0.len() as u64)
    }
    fn read_at(&self, offset: u64, len: usize) -> Result<Vec<u8>, String> {
        let a = (offset as usize).min(self.0.len());
        let b = a.saturating_add(len).min(self.0.len());
        Ok(self.0[a..b].to_vec())
    }
    fn place(&self) -> String {
        self.1.clone()
    }
}

/// A loading's cancel flag and progress (bytes read so far).
#[derive(Clone, Debug, Default)]
pub struct Progress {
    pub cancel: Arc<AtomicBool>,
    pub read: Arc<AtomicU64>,
}

impl Progress {
    fn check(&self) -> Result<(), String> {
        if self.cancel.load(Ordering::Relaxed) {
            Err("cancelled".into())
        } else {
            Ok(())
        }
    }
}

/// Reads `len` bytes from `offset` (in windows of 4 MiB, the progress
/// counted, a cancel heard between them).
fn read(src: &dyn Bytes, offset: u64, len: u64, p: &Progress) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut at = offset;
    let end = offset.saturating_add(len);
    while at < end {
        p.check()?;
        let want = (end - at).min(4 << 20) as usize;
        let b = src.read_at(at, want)?;
        let n = b.len();
        p.read.fetch_add(n as u64, Ordering::Relaxed);
        out.extend_from_slice(&b);
        at += n as u64;
        if n < want {
            break;
        }
    }
    Ok(out)
}

/// Details: (key, value).
pub type Info = Vec<(String, String)>;

/// What the viewer shows.
#[derive(Clone, Debug)]
pub enum Body {
    Image {
        image: Arc<egui::ColorImage>,
        size: [u32; 2],
        /// Its mean colour (the in-world screen's light).
        mean: [u8; 3],
    },
    Text {
        lines: Vec<String>,
        /// The next window's offset, if the file goes on.
        more: Option<u64>,
    },
    Pdf {
        pages: Vec<String>,
    },
    Audio {
        /// Min and max of each slice of the sound (-1..1), if decodable.
        wave: Vec<(f32, f32)>,
    },
    Video,
    Archive {
        entries: Vec<(String, u64, bool)>,
    },
    Sqlite {
        tables: Vec<Table>,
    },
    Hex(String),
    Empty,
}

/// A table of an SQLite database: its columns and its first rows.
#[derive(Clone, Debug, Default)]
pub struct Table {
    pub name: String,
    pub sql: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// More rows than shown.
    pub more: bool,
}

/// A file as the viewer shows it.
#[derive(Clone, Debug)]
pub struct View {
    pub kind: ViewKind,
    /// Details: (key, value) - a PDF's title, a sound's length, ...
    pub info: Vec<(String, String)>,
    pub body: Body,
    /// What could not be done here (and who can).
    pub note: Option<String>,
}

/// Opens `src` (named `name`) for the viewer: its kind by its content,
/// then the body that kind has.
pub fn open(src: &dyn Bytes, name: &str, p: &Progress) -> Result<View, String> {
    let size = src.size();
    let head = read(src, 0, HEAD as u64, p)?;
    let kind = sniff(&head, name);
    let mut info = Vec::new();
    if let Some(s) = size {
        info.push((
            "size".into(),
            format!("{} ({s} bytes)", crate::hw::human_bytes(s)),
        ));
    }
    info.push(("from".into(), src.place()));
    let whole = |p: &Progress| -> Result<Vec<u8>, String> {
        let n = size.unwrap_or(MAX_FILE).min(MAX_FILE);
        if n as usize <= head.len() {
            return Ok(head.clone());
        }
        read(src, 0, n, p)
    };
    let too_big = size.is_some_and(|s| s > MAX_FILE);
    let mut note = None;
    let body = match kind {
        ViewKind::Empty => Body::Empty,
        ViewKind::Image => {
            let bytes = whole(p)?;
            match crate::preview::decode_image(&bytes) {
                Ok((img, sz)) => {
                    info.push(("pixels".into(), format!("{} x {}", sz[0], sz[1])));
                    let mean = mean_color(&img);
                    Body::Image {
                        image: Arc::new(img),
                        size: sz,
                        mean,
                    }
                }
                Err(e) => {
                    note = Some(format!(
                        "this picture is not drawn here ({}) - open it in axross",
                        match e {
                            image::ImageError::Limits(_) => "too big".to_string(),
                            image::ImageError::Unsupported(_) => {
                                "a format this program does not decode".to_string()
                            }
                            other => other.to_string(),
                        }
                    ));
                    Body::Hex(crate::preview::hex_dump(&head, 4096))
                }
            }
        }
        ViewKind::Text | ViewKind::Markdown | ViewKind::Code => {
            let (lines, more) = text_window(src, 0, p)?;
            Body::Text { lines, more }
        }
        ViewKind::Pdf => {
            let bytes = whole(p)?;
            let doc = pdf::read(&bytes);
            info.extend(doc.info);
            info.push(("pages".into(), doc.pages.len().to_string()));
            if too_big {
                note = Some("only the first 32 MB were read".into());
            }
            let n = note.take();
            note = Some(format!(
                "{}the pages' text - open it in axross to see them as drawn",
                n.map(|x| format!("{x}; ")).unwrap_or_default()
            ));
            Body::Pdf { pages: doc.pages }
        }
        ViewKind::Audio => {
            let wav = head.starts_with(b"RIFF");
            let bytes = if wav { whole(p)? } else { head.clone() };
            let (i, wave) = audio::read(&bytes, size);
            info.extend(i);
            note = Some(
                "not played here (no sound output in this program) - open it in axross's player"
                    .into(),
            );
            Body::Audio { wave }
        }
        ViewKind::Video => {
            info.extend(video::read_info(src, &head, size, p));
            note = Some(
                "not played here (no video decoder in this program) - open it in axross's player"
                    .into(),
            );
            Body::Video
        }
        ViewKind::Archive => {
            let (entries, i, n) = archive::read_list(src, &head, size, p)?;
            info.extend(i);
            note = n;
            Body::Archive { entries }
        }
        ViewKind::Sqlite => {
            let (tables, i) = sqlite::read_db(src, p)?;
            info.extend(i);
            Body::Sqlite { tables }
        }
        ViewKind::Hex => Body::Hex(crate::preview::hex_dump(&head, 64 * 1024)),
    };
    info.insert(0, ("kind".into(), kind.label().into()));
    Ok(View {
        kind,
        info,
        body,
        note,
    })
}

/// A text's window from `offset`: its lines (control characters shown as
/// escapes, long lines cut) and where the next window starts.
pub fn text_window(
    src: &dyn Bytes,
    offset: u64,
    p: &Progress,
) -> Result<(Vec<String>, Option<u64>), String> {
    let b = read(src, offset, TEXT_WINDOW, p)?;
    let full = b.len() as u64 == TEXT_WINDOW;
    // (a window ends at a line's end: the next starts with the next line)
    let cut = if full {
        b.iter()
            .rposition(|&c| c == b'\n')
            .map_or(b.len(), |k| k + 1)
    } else {
        b.len()
    };
    let bytes = &b[..cut];
    let text = if crate::preview::looks_like_text(&bytes[..bytes.len().min(8192)]) {
        crate::preview::safe_text(bytes)
    } else {
        crate::preview::other_text(bytes)
            .map(|t| crate::preview::safe_text(t.as_bytes()))
            .unwrap_or_else(|| crate::preview::safe_text(bytes))
    };
    let lines = text
        .lines()
        .map(|l| {
            if l.chars().count() > LINE_MAX {
                let mut s: String = l.chars().take(LINE_MAX).collect();
                s.push_str(" … (the line goes on)");
                s
            } else {
                l.to_string()
            }
        })
        .collect();
    Ok((lines, full.then_some(offset + cut as u64)))
}

fn mean_color(img: &egui::ColorImage) -> [u8; 3] {
    let (mut r, mut g, mut b, mut n) = (0u64, 0u64, 0u64, 0u64);
    for p in img.pixels.iter().step_by(7) {
        r += p.r() as u64;
        g += p.g() as u64;
        b += p.b() as u64;
        n += 1;
    }
    let n = n.max(1);
    [(r / n) as u8, (g / n) as u8, (b / n) as u8]
}

/// Inflates a zlib stream (PDF's FlateDecode), at most [`INFLATE_MAX`].
fn inflate_zlib(data: &[u8]) -> Option<Vec<u8>> {
    miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(data, INFLATE_MAX)
        .ok()
        .or_else(|| {
            // (some writers leave the zlib header out)
            miniz_oxide::inflate::decompress_to_vec_with_limit(data, INFLATE_MAX).ok()
        })
}

/// Inflates a gzip member (its header skipped), at most `limit`.
fn gunzip(data: &[u8], limit: usize) -> Option<Vec<u8>> {
    if data.len() < 18 || data[0] != 0x1f || data[1] != 0x8b || data[2] != 8 {
        return None;
    }
    let flags = data[3];
    let mut at = 10usize;
    if flags & 4 != 0 {
        let x = u16::from_le_bytes([*data.get(at)?, *data.get(at + 1)?]) as usize;
        at = at.checked_add(2 + x)?;
    }
    for bit in [8u8, 16] {
        if flags & bit != 0 {
            at += data.get(at..)?.iter().position(|&c| c == 0)? + 1;
        }
    }
    if flags & 2 != 0 {
        at += 2;
    }
    match miniz_oxide::inflate::decompress_to_vec_with_limit(data.get(at..)?, limit) {
        Ok(v) => Some(v),
        // (cut by the limit: what came so far)
        Err(e) if e.status == miniz_oxide::inflate::TINFLStatus::HasMoreOutput => Some(e.output),
        Err(_) => None,
    }
}

/// A PDF's text and details, read by hand: its objects (and those packed
/// in object streams), its page tree in order, each page's content
/// streams inflated and their text operators collected. Fonts with their
/// own encodings give what they give; a damaged file gives what can be
/// found.
pub mod pdf {
    use std::collections::HashMap;

    #[derive(Clone, Debug, PartialEq)]
    pub enum V {
        Null,
        Bool(bool),
        Num(f64),
        Str(Vec<u8>),
        Name(String),
        Arr(Vec<V>),
        Dict(HashMap<String, V>),
        Ref(u32),
    }

    impl V {
        fn get(&self, k: &str) -> Option<&V> {
            match self {
                V::Dict(d) => d.get(k),
                _ => None,
            }
        }
        fn name(&self) -> Option<&str> {
            match self {
                V::Name(n) => Some(n),
                _ => None,
            }
        }
        fn num(&self) -> Option<f64> {
            match self {
                V::Num(n) => Some(*n),
                _ => None,
            }
        }
    }

    pub struct Doc {
        pub info: Vec<(String, String)>,
        pub pages: Vec<String>,
    }

    /// The most pages read; text kept of each.
    pub const MAX_PAGES: usize = 500;
    const PAGE_TEXT: usize = 200_000;

    fn ws(c: u8) -> bool {
        matches!(c, b' ' | b'\t' | b'\n' | b'\r' | b'\x0c' | 0)
    }
    fn delim(c: u8) -> bool {
        matches!(
            c,
            b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
        )
    }

    struct P<'a> {
        b: &'a [u8],
        at: usize,
    }

    impl P<'_> {
        fn skip(&mut self) {
            while self.at < self.b.len() {
                let c = self.b[self.at];
                if ws(c) {
                    self.at += 1;
                } else if c == b'%' {
                    while self.at < self.b.len()
                        && self.b[self.at] != b'\n'
                        && self.b[self.at] != b'\r'
                    {
                        self.at += 1;
                    }
                } else {
                    break;
                }
            }
        }
        fn word(&mut self) -> &[u8] {
            let s = self.at;
            while self.at < self.b.len() && !ws(self.b[self.at]) && !delim(self.b[self.at]) {
                self.at += 1;
            }
            &self.b[s..self.at]
        }
        fn value(&mut self, depth: u32) -> Option<V> {
            if depth > 32 {
                return None;
            }
            self.skip();
            let c = *self.b.get(self.at)?;
            match c {
                b'/' => {
                    self.at += 1;
                    let w = self.word();
                    Some(V::Name(String::from_utf8_lossy(w).into_owned()))
                }
                b'(' => Some(V::Str(self.literal())),
                b'<' if self.b.get(self.at + 1) == Some(&b'<') => {
                    self.at += 2;
                    let mut d = HashMap::new();
                    loop {
                        self.skip();
                        if self.b.get(self.at..self.at + 2) == Some(b">>") {
                            self.at += 2;
                            break;
                        }
                        if self.at >= self.b.len() {
                            break;
                        }
                        let k = match self.value(depth + 1)? {
                            V::Name(n) => n,
                            _ => return None,
                        };
                        let v = self.value(depth + 1)?;
                        d.insert(k, v);
                    }
                    Some(V::Dict(d))
                }
                b'<' => {
                    self.at += 1;
                    let mut hex = Vec::new();
                    while self.at < self.b.len() && self.b[self.at] != b'>' {
                        let c = self.b[self.at];
                        if c.is_ascii_hexdigit() {
                            hex.push(c);
                        }
                        self.at += 1;
                    }
                    self.at += 1;
                    if hex.len() % 2 == 1 {
                        hex.push(b'0');
                    }
                    let bytes = hex
                        .chunks(2)
                        .map(|p| {
                            u8::from_str_radix(std::str::from_utf8(p).unwrap_or("00"), 16)
                                .unwrap_or(0)
                        })
                        .collect();
                    Some(V::Str(bytes))
                }
                b'[' => {
                    self.at += 1;
                    let mut a = Vec::new();
                    loop {
                        self.skip();
                        match self.b.get(self.at) {
                            None => break,
                            Some(b']') => {
                                self.at += 1;
                                break;
                            }
                            _ => {}
                        }
                        a.push(self.value(depth + 1)?);
                        if a.len() > 100_000 {
                            return None;
                        }
                    }
                    Some(V::Arr(a))
                }
                _ => {
                    let w = self.word().to_vec();
                    if w.is_empty() {
                        self.at += 1;
                        return Some(V::Null);
                    }
                    match &w[..] {
                        b"true" => Some(V::Bool(true)),
                        b"false" => Some(V::Bool(false)),
                        b"null" => Some(V::Null),
                        _ => {
                            let n: f64 = std::str::from_utf8(&w).ok()?.parse().ok()?;
                            // (a reference: "12 0 R")
                            let save = self.at;
                            self.skip();
                            let g = self.word().to_vec();
                            self.skip();
                            if !g.is_empty()
                                && g.iter().all(u8::is_ascii_digit)
                                && self.b.get(self.at) == Some(&b'R')
                                && self.b.get(self.at + 1).is_none_or(|c| ws(*c) || delim(*c))
                                && n >= 0.0
                                && n.fract() == 0.0
                            {
                                self.at += 1;
                                return Some(V::Ref(n as u32));
                            }
                            self.at = save;
                            Some(V::Num(n))
                        }
                    }
                }
            }
        }
        fn literal(&mut self) -> Vec<u8> {
            // ( ... ) with nesting and escapes
            self.at += 1;
            let mut out = Vec::new();
            let mut depth = 1;
            while self.at < self.b.len() {
                let c = self.b[self.at];
                self.at += 1;
                match c {
                    b'\\' => {
                        let Some(&e) = self.b.get(self.at) else { break };
                        self.at += 1;
                        match e {
                            b'n' => out.push(b'\n'),
                            b'r' => out.push(b'\r'),
                            b't' => out.push(b'\t'),
                            b'b' => out.push(8),
                            b'f' => out.push(12),
                            b'0'..=b'7' => {
                                let mut v = (e - b'0') as u32;
                                for _ in 0..2 {
                                    match self.b.get(self.at) {
                                        Some(d @ b'0'..=b'7') => {
                                            v = v * 8 + (d - b'0') as u32;
                                            self.at += 1;
                                        }
                                        _ => break,
                                    }
                                }
                                out.push(v as u8);
                            }
                            b'\r' | b'\n' => {}
                            other => out.push(other),
                        }
                    }
                    b'(' => {
                        depth += 1;
                        out.push(c);
                    }
                    b')' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                        out.push(c);
                    }
                    _ => out.push(c),
                }
                if out.len() > 1 << 20 {
                    break;
                }
            }
            out
        }
    }

    struct Obj {
        dict: V,
        stream: Option<Vec<u8>>,
    }

    fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
        hay.get(from..)?
            .windows(needle.len())
            .position(|w| w == needle)
            .map(|p| p + from)
    }

    /// The objects: "N G obj ... endobj" found where they are (no trust
    /// in the cross-reference table: a damaged file is read too).
    fn objects(b: &[u8]) -> HashMap<u32, Obj> {
        let mut out = HashMap::new();
        let mut from = 0;
        while let Some(k) = find(b, b" obj", from) {
            from = k + 4;
            if out.len() > 200_000 {
                break;
            }
            // the two numbers before " obj"
            let mut s = k;
            let mut nums = 0;
            let mut seen_digit = false;
            while s > 0 {
                let c = b[s - 1];
                if c.is_ascii_digit() {
                    seen_digit = true;
                    s -= 1;
                } else if c == b' ' && seen_digit && nums == 0 {
                    nums = 1;
                    seen_digit = false;
                    s -= 1;
                } else {
                    break;
                }
            }
            if nums != 1 || !seen_digit {
                continue;
            }
            let text = String::from_utf8_lossy(&b[s..k]).into_owned();
            let mut it = text.split(' ');
            let Some(num) = it.next().and_then(|n| n.parse::<u32>().ok()) else {
                continue;
            };
            let mut p = P { b, at: k + 4 };
            let Some(dict) = p.value(0) else { continue };
            p.skip();
            let mut stream = None;
            if b.get(p.at..p.at + 6) == Some(b"stream") {
                let mut s = p.at + 6;
                if b.get(s) == Some(&b'\r') {
                    s += 1;
                }
                if b.get(s) == Some(&b'\n') {
                    s += 1;
                }
                let len = dict.get("Length").and_then(V::num).map(|n| n as usize);
                let end = match len {
                    Some(n)
                        if s + n <= b.len()
                            && find(b, b"endstream", s + n).is_some_and(|e| e <= s + n + 4) =>
                    {
                        s + n
                    }
                    _ => match find(b, b"endstream", s) {
                        Some(e) => {
                            let mut e = e;
                            while e > s && matches!(b[e - 1], b'\r' | b'\n') {
                                e -= 1;
                            }
                            e
                        }
                        None => continue,
                    },
                };
                stream = Some(b[s..end].to_vec());
                from = end;
            }
            out.entry(num).or_insert(Obj { dict, stream });
        }
        out
    }

    fn decoded(o: &Obj) -> Option<Vec<u8>> {
        let s = o.stream.as_ref()?;
        let filters: Vec<String> = match o.dict.get("Filter") {
            None => Vec::new(),
            Some(V::Name(n)) => vec![n.clone()],
            Some(V::Arr(a)) => a
                .iter()
                .filter_map(|v| v.name().map(String::from))
                .collect(),
            _ => return None,
        };
        let mut data = s.clone();
        for f in filters {
            data = match f.as_str() {
                "FlateDecode" | "Fl" => super::inflate_zlib(&data)?,
                _ => return None,
            };
        }
        Some(data)
    }

    /// The objects packed in object streams, unpacked.
    fn unpack(objs: &mut HashMap<u32, Obj>) {
        let streams: Vec<u32> = objs
            .iter()
            .filter(|(_, o)| o.dict.get("Type").and_then(V::name) == Some("ObjStm"))
            .map(|(k, _)| *k)
            .collect();
        for k in streams {
            let (Some(data), Some(n), Some(first)) = (
                objs.get(&k).and_then(decoded),
                objs.get(&k).and_then(|o| o.dict.get("N")).and_then(V::num),
                objs.get(&k)
                    .and_then(|o| o.dict.get("First"))
                    .and_then(V::num),
            ) else {
                continue;
            };
            let mut p = P { b: &data, at: 0 };
            let mut index = Vec::new();
            for _ in 0..(n as usize).min(100_000) {
                let (Some(V::Num(num)), Some(V::Num(off))) = (p.value(0), p.value(0)) else {
                    break;
                };
                index.push((num as u32, off as usize));
            }
            for (num, off) in index {
                let mut q = P {
                    b: &data,
                    at: (first as usize).saturating_add(off),
                };
                if let Some(v) = q.value(0) {
                    objs.entry(num).or_insert(Obj {
                        dict: v,
                        stream: None,
                    });
                }
            }
        }
    }

    fn resolve<'a>(objs: &'a HashMap<u32, Obj>, v: &'a V) -> Option<&'a V> {
        let mut v = v;
        for _ in 0..8 {
            match v {
                V::Ref(r) => v = &objs.get(r)?.dict,
                _ => return Some(v),
            }
        }
        None
    }

    /// Bytes of a PDF string as text (UTF-16 with its mark, else Latin-1).
    fn text_of(s: &[u8]) -> String {
        if s.starts_with(&[0xfe, 0xff]) {
            let u: Vec<u16> = s[2..]
                .chunks(2)
                .filter(|c| c.len() == 2)
                .map(|c| u16::from_be_bytes([c[0], c[1]]))
                .collect();
            return String::from_utf16_lossy(&u);
        }
        // (two-byte codes with a zero high byte: a CID font over ASCII)
        if s.len() >= 4 && s.len().is_multiple_of(2) && s.iter().step_by(2).all(|&c| c == 0) {
            return s.iter().skip(1).step_by(2).map(|&c| c as char).collect();
        }
        s.iter()
            .map(|&c| match c {
                0x20..=0x7e | 0xa0..=0xff => c as char,
                b'\n' | b'\t' => c as char,
                _ => ' ',
            })
            .collect()
    }

    /// The text of a page's content stream.
    fn page_text(content: &[u8]) -> String {
        let mut out = String::new();
        let mut p = P { b: content, at: 0 };
        let mut operands: Vec<V> = Vec::new();
        let mut guard = 0usize;
        while p.at < content.len() && out.len() < PAGE_TEXT {
            guard += 1;
            if guard > 2_000_000 {
                break;
            }
            p.skip();
            let Some(&c) = content.get(p.at) else { break };
            let is_operator = c.is_ascii_alphabetic() || c == b'\'' || c == b'"' || c == b'*';
            if is_operator {
                let s = p.at;
                while p.at < content.len()
                    && (content[p.at].is_ascii_alphabetic()
                        || matches!(content[p.at], b'\'' | b'"' | b'*'))
                {
                    p.at += 1;
                }
                let op = &content[s..p.at];
                match op {
                    b"Tj" | b"'" | b"\"" => {
                        if matches!(op, b"'" | b"\"") {
                            out.push('\n');
                        }
                        if let Some(V::Str(s)) = operands.last() {
                            out.push_str(&text_of(s));
                        }
                    }
                    b"TJ" => {
                        if let Some(V::Arr(a)) = operands.last() {
                            for v in a {
                                match v {
                                    V::Str(s) => out.push_str(&text_of(s)),
                                    V::Num(n) if *n < -200.0 => out.push(' '),
                                    _ => {}
                                }
                            }
                        }
                    }
                    b"T*" => out.push('\n'),
                    b"Td" | b"TD" => {
                        let ty = operands.last().and_then(V::num).unwrap_or(0.0);
                        if ty.abs() > 0.1 {
                            out.push('\n');
                        } else {
                            out.push(' ');
                        }
                    }
                    b"ET" => out.push('\n'),
                    b"BI" => {
                        // an inline image: skip to its end
                        match find(content, b"EI", p.at) {
                            Some(e) => p.at = e + 2,
                            None => break,
                        }
                    }
                    _ => {}
                }
                operands.clear();
                continue;
            }
            match p.value(0) {
                Some(v) => {
                    if operands.len() < 64 {
                        operands.push(v);
                    }
                }
                None => p.at += 1,
            }
        }
        // (runs of blank lines folded)
        let mut tidy = String::with_capacity(out.len());
        let mut blank = 0;
        for line in out.lines() {
            let l = line.trim_end();
            if l.trim().is_empty() {
                blank += 1;
                if blank > 1 {
                    continue;
                }
            } else {
                blank = 0;
            }
            tidy.push_str(l);
            tidy.push('\n');
        }
        tidy
    }

    /// Reads a PDF's details and its pages' text.
    pub fn read(b: &[u8]) -> Doc {
        let mut objs = objects(b);
        unpack(&mut objs);
        let mut info = Vec::new();
        if let Some(v) = b.get(5..8) {
            info.push(("version".into(), String::from_utf8_lossy(v).into_owned()));
        }
        // the trailer (or a cross-reference stream's dictionary)
        let trailer = find(b, b"trailer", b.len().saturating_sub(64 * 1024))
            .or_else(|| find(b, b"trailer", 0))
            .and_then(|t| P { b, at: t + 7 }.value(0))
            .or_else(|| {
                objs.values()
                    .find(|o| o.dict.get("Type").and_then(V::name) == Some("XRef"))
                    .map(|o| o.dict.clone())
            });
        if let Some(t) = &trailer
            && let Some(V::Dict(d)) = t.get("Info").and_then(|v| resolve(&objs, v))
        {
            for k in ["Title", "Author", "Subject", "Creator", "Producer"] {
                if let Some(V::Str(s)) = d.get(k) {
                    let t = text_of(s).trim().to_string();
                    if !t.is_empty() {
                        info.push((k.to_lowercase(), t.chars().take(200).collect()));
                    }
                }
            }
        }
        // the pages, in order: the page tree from the catalogue
        let mut order: Vec<u32> = Vec::new();
        let root = trailer
            .as_ref()
            .and_then(|t| t.get("Root"))
            .and_then(|v| resolve(&objs, v))
            .and_then(|c| c.get("Pages"))
            .cloned();
        let mut stack: Vec<(V, u32)> = root.into_iter().map(|v| (v, 0)).collect();
        let mut seen = std::collections::HashSet::new();
        while let Some((node, depth)) = stack.pop() {
            if depth > 32 || order.len() >= MAX_PAGES {
                continue;
            }
            let id = if let V::Ref(r) = node { Some(r) } else { None };
            if let Some(r) = id
                && !seen.insert(r)
            {
                continue;
            }
            let Some(d) = resolve(&objs, &node) else {
                continue;
            };
            match d.get("Type").and_then(V::name) {
                Some("Pages") => {
                    if let Some(V::Arr(kids)) = d.get("Kids").and_then(|k| resolve(&objs, k)) {
                        for k in kids.iter().rev() {
                            stack.push((k.clone(), depth + 1));
                        }
                    }
                }
                Some("Page") => {
                    if let Some(r) = id {
                        order.push(r);
                    }
                }
                _ => {}
            }
        }
        if order.is_empty() {
            // (no page tree found: the page objects as numbered)
            let mut pages: Vec<u32> = objs
                .iter()
                .filter(|(_, o)| o.dict.get("Type").and_then(V::name) == Some("Page"))
                .map(|(k, _)| *k)
                .collect();
            pages.sort_unstable();
            pages.truncate(MAX_PAGES);
            order = pages;
        }
        let pages = order
            .iter()
            .map(|k| {
                let Some(page) = objs.get(k) else {
                    return String::new();
                };
                let contents: Vec<u32> = match page.dict.get("Contents") {
                    Some(V::Ref(r)) => match objs.get(r).map(|o| &o.dict) {
                        Some(V::Arr(a)) => a
                            .iter()
                            .filter_map(|v| if let V::Ref(r) = v { Some(*r) } else { None })
                            .collect(),
                        _ => vec![*r],
                    },
                    Some(V::Arr(a)) => a
                        .iter()
                        .filter_map(|v| if let V::Ref(r) = v { Some(*r) } else { None })
                        .collect(),
                    _ => Vec::new(),
                };
                let mut text = String::new();
                for c in contents.iter().take(64) {
                    if let Some(data) = objs.get(c).and_then(decoded) {
                        text.push_str(&page_text(&data));
                    }
                    if text.len() > PAGE_TEXT {
                        break;
                    }
                }
                text
            })
            .collect();
        Doc { info, pages }
    }
}

/// A sound's details (and a WAV's waveform).
pub mod audio {
    fn le16(b: &[u8], at: usize) -> Option<u16> {
        Some(u16::from_le_bytes([*b.get(at)?, *b.get(at + 1)?]))
    }
    fn le32(b: &[u8], at: usize) -> Option<u32> {
        Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
    }

    pub fn seconds(s: f64) -> String {
        let s = s.max(0.0);
        let m = (s / 60.0).floor();
        format!("{}:{:04.1}", m as u64, s - m * 60.0)
    }

    /// Details, and the waveform (WAV: min and max of each of 400 slices).
    pub fn read(b: &[u8], size: Option<u64>) -> (super::Info, Vec<(f32, f32)>) {
        let mut info = Vec::new();
        let mut wave = Vec::new();
        if b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WAVE") {
            info.push(("format".into(), "WAV".into()));
            let mut at = 12usize;
            let (mut ch, mut rate, mut bits, mut tag) = (0u16, 0u32, 0u16, 0u16);
            let mut guard = 0;
            while at + 8 <= b.len() && guard < 64 {
                guard += 1;
                let id = &b[at..at + 4];
                let Some(len) = le32(b, at + 4) else { break };
                let body = at + 8;
                if id == b"fmt " {
                    tag = le16(b, body).unwrap_or(0);
                    ch = le16(b, body + 2).unwrap_or(0);
                    rate = le32(b, body + 4).unwrap_or(0);
                    bits = le16(b, body + 14).unwrap_or(0);
                } else if id == b"data" {
                    let end = body.saturating_add(len as usize).min(b.len());
                    let frame = (ch as usize) * (bits as usize / 8);
                    if frame > 0 && rate > 0 {
                        info.push((
                            "length".into(),
                            seconds(len as f64 / frame as f64 / rate as f64),
                        ));
                    }
                    if tag == 1 && frame > 0 && matches!(bits, 8 | 16 | 24 | 32) {
                        let data = &b[body.min(end)..end];
                        let frames = data.len() / frame;
                        let slices = 400usize.min(frames.max(1));
                        let per = (frames / slices).max(1);
                        for s in 0..slices {
                            let (mut lo, mut hi) = (0f32, 0f32);
                            for f in
                                (s * per..((s + 1) * per).min(frames)).step_by((per / 64).max(1))
                            {
                                let o = f * frame;
                                let v = match bits {
                                    8 => (data[o] as f32 - 128.0) / 128.0,
                                    16 => {
                                        i16::from_le_bytes([data[o], data[o + 1]]) as f32 / 32768.0
                                    }
                                    24 => {
                                        let x = i32::from_le_bytes([
                                            0,
                                            data[o],
                                            data[o + 1],
                                            data[o + 2],
                                        ]);
                                        x as f32 / 2147483648.0
                                    }
                                    _ => {
                                        i32::from_le_bytes([
                                            data[o],
                                            data[o + 1],
                                            data[o + 2],
                                            data[o + 3],
                                        ]) as f32
                                            / 2147483648.0
                                    }
                                };
                                lo = lo.min(v);
                                hi = hi.max(v);
                            }
                            wave.push((lo, hi));
                        }
                    }
                    break;
                }
                at = body.saturating_add(len as usize + (len as usize & 1));
            }
            if ch > 0 {
                info.push(("channels".into(), ch.to_string()));
                info.push(("sample rate".into(), format!("{rate} Hz")));
                info.push(("bits".into(), bits.to_string()));
            }
        } else if b.starts_with(b"fLaC") {
            info.push(("format".into(), "FLAC".into()));
            let mut at = 4usize;
            for _ in 0..32 {
                let Some(h) = b.get(at..at + 4) else { break };
                let last = h[0] & 0x80 != 0;
                let kind = h[0] & 0x7f;
                let len = u32::from_be_bytes([0, h[1], h[2], h[3]]) as usize;
                let body = at + 4;
                if kind == 0
                    && let Some(s) = b.get(body..body + 18)
                {
                    let rate = (u32::from(s[10]) << 12)
                        | (u32::from(s[11]) << 4)
                        | (u32::from(s[12]) >> 4);
                    let ch = ((s[12] >> 1) & 7) + 1;
                    let bps = (((s[12] & 1) << 4) | (s[13] >> 4)) + 1;
                    let total = ((u64::from(s[13]) & 0xf) << 32)
                        | u64::from(u32::from_be_bytes([s[14], s[15], s[16], s[17]]));
                    info.push(("channels".into(), ch.to_string()));
                    info.push(("sample rate".into(), format!("{rate} Hz")));
                    info.push(("bits".into(), bps.to_string()));
                    if rate > 0 && total > 0 {
                        info.push(("length".into(), seconds(total as f64 / rate as f64)));
                    }
                }
                if kind == 4
                    && let Some(body) = b.get(body..body.saturating_add(len).min(b.len()))
                {
                    info.extend(vorbis_comments(body));
                }
                if last {
                    break;
                }
                at = body.saturating_add(len);
            }
        } else if b.starts_with(b"ID3") || (b.len() > 1 && b[0] == 0xff) {
            info.push(("format".into(), "MP3".into()));
            let mut at = 0usize;
            if b.starts_with(b"ID3") && b.len() >= 10 {
                let size = ((b[6] as usize & 0x7f) << 21)
                    | ((b[7] as usize & 0x7f) << 14)
                    | ((b[8] as usize & 0x7f) << 7)
                    | (b[9] as usize & 0x7f);
                info.extend(id3(&b[10..(10 + size).min(b.len())], b[3]));
                at = 10 + size;
            }
            // the first frame: its bitrate (a constant bitrate's length)
            while at + 4 <= b.len() && !(b[at] == 0xff && b[at + 1] & 0xe0 == 0xe0) {
                at += 1;
            }
            if let Some(h) = b.get(at..at + 4) {
                const RATES: [u32; 16] = [
                    0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 0,
                ];
                const HZ: [u32; 4] = [44100, 48000, 32000, 0];
                let mpeg1_l3 = (h[1] >> 3) & 3 == 3 && (h[1] >> 1) & 3 == 1;
                let kbps = RATES[(h[2] >> 4) as usize];
                let hz = HZ[((h[2] >> 2) & 3) as usize];
                if mpeg1_l3 && kbps > 0 && hz > 0 {
                    info.push(("bitrate".into(), format!("{kbps} kbit/s")));
                    info.push(("sample rate".into(), format!("{hz} Hz")));
                    if let Some(s) = size {
                        let audio = s.saturating_sub(at as u64);
                        info.push((
                            "length".into(),
                            format!(
                                "about {}",
                                seconds(audio as f64 * 8.0 / (kbps as f64 * 1000.0))
                            ),
                        ));
                    }
                }
            }
        } else if b.starts_with(b"OggS") {
            if let Some(k) = b.windows(7).position(|w| w == b"\x01vorbis") {
                info.push(("format".into(), "Ogg Vorbis".into()));
                if let (Some(ch), Some(rate)) = (b.get(k + 11), le32(b, k + 12)) {
                    info.push(("channels".into(), ch.to_string()));
                    info.push(("sample rate".into(), format!("{rate} Hz")));
                }
            } else if let Some(k) = b.windows(8).position(|w| w == b"OpusHead") {
                info.push(("format".into(), "Ogg Opus".into()));
                if let Some(ch) = b.get(k + 9) {
                    info.push(("channels".into(), ch.to_string()));
                }
            } else {
                info.push(("format".into(), "Ogg".into()));
            }
            if let Some(k) = b.windows(7).position(|w| w == b"\x03vorbis") {
                info.extend(vorbis_comments(&b[k + 7..]));
            }
        } else {
            info.push(("format".into(), "MPEG-4 audio".into()));
        }
        (info, wave)
    }

    fn vorbis_comments(b: &[u8]) -> Vec<(String, String)> {
        let mut out = Vec::new();
        let Some(vendor) = le32(b, 0) else {
            return out;
        };
        let mut at = 4usize.saturating_add(vendor as usize);
        let Some(n) = le32(b, at) else { return out };
        at += 4;
        for _ in 0..n.min(64) {
            let Some(len) = le32(b, at) else { break };
            let Some(c) = b.get(at + 4..at + 4 + len as usize) else {
                break;
            };
            let t = String::from_utf8_lossy(c);
            if let Some((k, v)) = t.split_once('=') {
                let k = k.to_ascii_lowercase();
                if matches!(k.as_str(), "title" | "artist" | "album" | "date") {
                    out.push((k, v.chars().take(200).collect()));
                }
            }
            at += 4 + len as usize;
        }
        out
    }

    fn id3(b: &[u8], version: u8) -> Vec<(String, String)> {
        let mut out = Vec::new();
        let mut at = 0usize;
        for _ in 0..256 {
            let Some(h) = b.get(at..at + 10) else { break };
            if h[0] == 0 {
                break;
            }
            let id = String::from_utf8_lossy(&h[..4]).into_owned();
            let size = if version >= 4 {
                ((h[4] as usize & 0x7f) << 21)
                    | ((h[5] as usize & 0x7f) << 14)
                    | ((h[6] as usize & 0x7f) << 7)
                    | (h[7] as usize & 0x7f)
            } else {
                u32::from_be_bytes([h[4], h[5], h[6], h[7]]) as usize
            };
            let Some(body) = b.get(at + 10..(at + 10).saturating_add(size)) else {
                break;
            };
            let key = match id.as_str() {
                "TIT2" => Some("title"),
                "TPE1" => Some("artist"),
                "TALB" => Some("album"),
                "TYER" | "TDRC" => Some("date"),
                _ => None,
            };
            if let (Some(k), Some((&enc, text))) = (key, body.split_first()) {
                let t = match enc {
                    1 | 2 => {
                        let be = enc == 2 || text.starts_with(&[0xfe, 0xff]);
                        let t =
                            if text.starts_with(&[0xff, 0xfe]) || text.starts_with(&[0xfe, 0xff]) {
                                &text[2..]
                            } else {
                                text
                            };
                        let u: Vec<u16> = t
                            .chunks(2)
                            .filter(|c| c.len() == 2)
                            .map(|c| {
                                if be {
                                    u16::from_be_bytes([c[0], c[1]])
                                } else {
                                    u16::from_le_bytes([c[0], c[1]])
                                }
                            })
                            .collect();
                        String::from_utf16_lossy(&u)
                    }
                    3 => String::from_utf8_lossy(text).into_owned(),
                    _ => text.iter().map(|&c| c as char).collect(),
                };
                let t = t.trim_matches('\0').trim().to_string();
                if !t.is_empty() {
                    out.push((k.into(), t.chars().take(200).collect()));
                }
            }
            at += 10 + size;
        }
        out
    }
}

/// A video's details (its container: MP4's length and picture size,
/// Matroska's and AVI's kind) - read box by box where they are.
pub mod video {
    use super::{Bytes, Progress, read};

    pub fn read_info(
        src: &dyn Bytes,
        head: &[u8],
        size: Option<u64>,
        p: &Progress,
    ) -> Vec<(String, String)> {
        let mut info = Vec::new();
        if head.get(4..8) == Some(b"ftyp") {
            info.push((
                "format".into(),
                format!(
                    "MPEG-4 / QuickTime ({})",
                    String::from_utf8_lossy(&head[8..12.min(head.len())]).trim()
                ),
            ));
            // the top-level boxes: moov's mvhd and tkhd
            let end = size.unwrap_or(super::MAX_FILE);
            let mut at = 0u64;
            for _ in 0..64 {
                if at + 8 > end {
                    break;
                }
                let Ok(h) = read(src, at, 16, p) else { break };
                if h.len() < 8 {
                    break;
                }
                let mut len = u32::from_be_bytes([h[0], h[1], h[2], h[3]]) as u64;
                let kind = &h[4..8];
                if len == 1 && h.len() >= 16 {
                    len = u64::from_be_bytes(h[8..16].try_into().unwrap_or([0; 8]));
                }
                if len == 0 {
                    len = end - at;
                }
                if len < 8 {
                    break;
                }
                if kind == b"moov" {
                    let Ok(m) = read(src, at, len.min(16 << 20), p) else {
                        break;
                    };
                    info.extend(moov(&m[8.min(m.len())..]));
                    break;
                }
                at += len;
            }
        } else if head.starts_with(b"\x1a\x45\xdf\xa3") {
            let webm = head.windows(4).take(64).any(|w| w == b"webm");
            info.push((
                "format".into(),
                if webm { "WebM" } else { "Matroska" }.into(),
            ));
        } else if head.starts_with(b"RIFF") {
            info.push(("format".into(), "AVI".into()));
            if let Some(k) = head.windows(4).position(|w| w == b"avih")
                && let Some(b) = head.get(k + 8..k + 48)
            {
                let us = u32::from_le_bytes(b[0..4].try_into().unwrap_or([0; 4]));
                let frames = u32::from_le_bytes(b[16..20].try_into().unwrap_or([0; 4]));
                let w = u32::from_le_bytes(b[32..36].try_into().unwrap_or([0; 4]));
                let h = u32::from_le_bytes(b[36..40].try_into().unwrap_or([0; 4]));
                if us > 0 {
                    info.push((
                        "length".into(),
                        super::audio::seconds(frames as f64 * us as f64 / 1e6),
                    ));
                }
                info.push(("picture".into(), format!("{w} x {h}")));
            }
        } else {
            info.push(("format".into(), "Ogg Theora".into()));
        }
        info
    }

    fn moov(b: &[u8]) -> Vec<(String, String)> {
        let mut out = Vec::new();
        let mut stack = vec![(0usize, b.len())];
        let mut guard = 0;
        while let Some((mut at, end)) = stack.pop() {
            while at + 8 <= end && guard < 4096 {
                guard += 1;
                let len = u32::from_be_bytes(b[at..at + 4].try_into().unwrap_or([0; 4])) as usize;
                let kind = &b[at + 4..at + 8];
                if len < 8 || at + len > end {
                    break;
                }
                let body = &b[at + 8..at + len];
                match kind {
                    b"trak" | b"mdia" => stack.push((at + 8, at + len)),
                    b"mvhd" if !body.is_empty() => {
                        let (scale, dur) = if body[0] == 1 && body.len() >= 32 {
                            (
                                u32::from_be_bytes(body[20..24].try_into().unwrap_or([0; 4]))
                                    as f64,
                                u64::from_be_bytes(body[24..32].try_into().unwrap_or([0; 8]))
                                    as f64,
                            )
                        } else if body.len() >= 20 {
                            (
                                u32::from_be_bytes(body[12..16].try_into().unwrap_or([0; 4]))
                                    as f64,
                                u32::from_be_bytes(body[16..20].try_into().unwrap_or([0; 4]))
                                    as f64,
                            )
                        } else {
                            (0.0, 0.0)
                        };
                        if scale > 0.0 {
                            out.push(("length".into(), super::audio::seconds(dur / scale)));
                        }
                    }
                    b"tkhd" if body.len() >= 8 => {
                        let w = u32::from_be_bytes(
                            body[body.len() - 8..body.len() - 4]
                                .try_into()
                                .unwrap_or([0; 4]),
                        ) >> 16;
                        let h =
                            u32::from_be_bytes(body[body.len() - 4..].try_into().unwrap_or([0; 4]))
                                >> 16;
                        if w > 0 && h > 0 && !out.iter().any(|(k, _)| k == "picture") {
                            out.push(("picture".into(), format!("{w} x {h}")));
                        }
                    }
                    _ => {}
                }
                at += len;
            }
        }
        out
    }
}

/// An archive's entries (ZIP's central directory, TAR's headers, a gzip
/// inflated to a bound); other kinds named, listed by axross.
pub mod archive {
    use super::{Bytes, Progress, read};

    type Listing = (
        Vec<(String, u64, bool)>,
        Vec<(String, String)>,
        Option<String>,
    );

    /// The most entries listed.
    pub const MAX_ENTRIES: usize = 20_000;

    pub fn read_list(
        src: &dyn Bytes,
        head: &[u8],
        size: Option<u64>,
        p: &Progress,
    ) -> Result<Listing, String> {
        let at = |o: usize, m: &[u8]| head.len() >= o + m.len() && &head[o..o + m.len()] == m;
        if at(0, b"PK") {
            return zip(src, size, p);
        }
        if at(257, b"ustar") {
            let b = read(
                src,
                0,
                size.unwrap_or(super::MAX_FILE).min(super::MAX_FILE),
                p,
            )?;
            let (e, more) = tar(&b);
            return Ok((
                e,
                vec![("format".into(), "TAR".into())],
                more.then(|| "the listing stops at 32 MB of the archive".into()),
            ));
        }
        if at(0, b"\x1f\x8b") {
            let b = read(
                src,
                0,
                size.unwrap_or(super::MAX_FILE).min(super::MAX_FILE),
                p,
            )?;
            let Some(inner) = super::gunzip(&b, super::INFLATE_MAX) else {
                return Ok((
                    Vec::new(),
                    vec![("format".into(), "gzip".into())],
                    Some("it could not be inflated".into()),
                ));
            };
            if inner.get(257..262) == Some(b"ustar") {
                let (e, more) = tar(&inner);
                return Ok((
                    e,
                    vec![("format".into(), "TAR in gzip".into())],
                    more.then(|| "the listing stops at 64 MB inflated".into()),
                ));
            }
            return Ok((
                vec![("(the file inside)".into(), inner.len() as u64, false)],
                vec![("format".into(), "gzip".into())],
                None,
            ));
        }
        let kind = if at(0, b"7z") {
            "7-Zip"
        } else if at(0, b"Rar!") {
            "RAR"
        } else if at(0, b"\xfd7zXZ") {
            "xz"
        } else if at(0, b"BZh") {
            "bzip2"
        } else {
            "Zstandard"
        };
        Ok((
            Vec::new(),
            vec![("format".into(), kind.into())],
            Some(format!("{kind} is not listed here - open it in axross")),
        ))
    }

    fn le16(b: &[u8], at: usize) -> u64 {
        b.get(at..at + 2)
            .map_or(0, |x| u16::from_le_bytes([x[0], x[1]]) as u64)
    }
    fn le32(b: &[u8], at: usize) -> u64 {
        b.get(at..at + 4)
            .map_or(0, |x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as u64)
    }

    fn zip(src: &dyn Bytes, size: Option<u64>, p: &Progress) -> Result<Listing, String> {
        let size = size.ok_or("its size is not known")?;
        let tail_len = size.min(65_557);
        let tail = read(src, size - tail_len, tail_len, p)?;
        let Some(eocd) = tail.windows(4).rposition(|w| w == b"PK\x05\x06") else {
            return Ok((
                Vec::new(),
                vec![("format".into(), "ZIP".into())],
                Some("no central directory: a damaged ZIP".into()),
            ));
        };
        let count = le16(&tail, eocd + 10);
        let cd_size = le32(&tail, eocd + 12);
        let cd_off = le32(&tail, eocd + 16);
        let mut info = vec![
            ("format".into(), "ZIP".into()),
            ("entries".into(), count.to_string()),
        ];
        if cd_off == 0xffff_ffff || count == 0xffff {
            info.push(("note".into(), "ZIP64: the listing may be short".into()));
        }
        if cd_off.saturating_add(cd_size) > size || cd_size > 16 << 20 {
            return Ok((
                Vec::new(),
                info,
                Some("its directory lies outside it: damaged".into()),
            ));
        }
        let cd = read(src, cd_off, cd_size, p)?;
        let mut out = Vec::new();
        let mut at = 0usize;
        while at + 46 <= cd.len() && out.len() < MAX_ENTRIES {
            if cd[at..at + 4] != *b"PK\x01\x02" {
                break;
            }
            let usize_ = le32(&cd, at + 24);
            let nlen = le16(&cd, at + 28) as usize;
            let elen = le16(&cd, at + 30) as usize;
            let clen = le16(&cd, at + 32) as usize;
            let Some(name) = cd.get(at + 46..at + 46 + nlen) else {
                break;
            };
            let name = crate::preview::safe_text(name);
            let dir = name.ends_with('/');
            out.push((name, usize_, dir));
            at += 46 + nlen + elen + clen;
        }
        let more = (out.len() as u64) < count;
        Ok((
            out,
            info,
            more.then(|| format!("the first {MAX_ENTRIES} entries")),
        ))
    }

    fn octal(b: &[u8]) -> u64 {
        if b.first().is_some_and(|c| c & 0x80 != 0) {
            // base-256
            return b[1..]
                .iter()
                .fold(0u64, |a, &c| a.saturating_mul(256).saturating_add(c as u64));
        }
        let s = String::from_utf8_lossy(b);
        u64::from_str_radix(s.trim_matches(|c: char| c == '\0' || c == ' '), 8).unwrap_or(0)
    }

    /// A tar's entries (whether the listing stopped short).
    pub fn tar(b: &[u8]) -> (Vec<(String, u64, bool)>, bool) {
        let mut out = Vec::new();
        let mut at = 0usize;
        let mut long: Option<String> = None;
        while at + 512 <= b.len() && out.len() < MAX_ENTRIES {
            let h = &b[at..at + 512];
            if h.iter().all(|&c| c == 0) {
                return (out, false);
            }
            let size = octal(&h[124..136]);
            let kind = h[156];
            let mut name = String::from_utf8_lossy(&h[..100])
                .trim_end_matches('\0')
                .to_string();
            if &h[257..262] == b"ustar" {
                let prefix = String::from_utf8_lossy(&h[345..500])
                    .trim_end_matches('\0')
                    .to_string();
                if !prefix.is_empty() {
                    name = format!("{prefix}/{name}");
                }
            }
            let data = at + 512;
            let blocks = (size as usize).div_ceil(512).saturating_mul(512);
            if kind == b'L' {
                long = b.get(data..data + (size as usize).min(4096)).map(|x| {
                    String::from_utf8_lossy(x)
                        .trim_end_matches('\0')
                        .to_string()
                });
            } else if !matches!(kind, b'x' | b'g') {
                let name = long.take().unwrap_or(name);
                out.push((
                    crate::preview::safe_text(name.as_bytes()),
                    size,
                    kind == b'5',
                ));
            }
            at = match data.checked_add(blocks) {
                Some(n) => n,
                None => break,
            };
        }
        let more = at + 512 <= b.len() || out.len() >= MAX_ENTRIES;
        (out, more)
    }
}

/// An SQLite database's tables, read page by page by hand (the file
/// format's B-trees: its schema from page 1, each table's first rows) -
/// every page checked, loops and depth bounded, nothing written.
pub mod sqlite {
    use super::{Bytes, Progress, Table, read};

    /// The most rows of a table shown, pages visited, bytes of one value.
    pub const MAX_ROWS: usize = 200;
    const MAX_PAGES: usize = 4000;
    const VALUE_MAX: usize = 64 * 1024;

    struct Db<'a> {
        src: &'a dyn Bytes,
        p: &'a Progress,
        page_size: u64,
        usable: u64,
        pages: u64,
        visited: usize,
    }

    fn varint(b: &[u8], at: usize) -> Option<(u64, usize)> {
        let mut v = 0u64;
        for i in 0..9 {
            let c = *b.get(at + i)?;
            if i == 8 {
                return Some(((v << 8) | c as u64, 9));
            }
            v = (v << 7) | (c & 0x7f) as u64;
            if c & 0x80 == 0 {
                return Some((v, i + 1));
            }
        }
        None
    }

    impl Db<'_> {
        fn page(&mut self, n: u64) -> Result<Vec<u8>, String> {
            if n == 0 || n > self.pages {
                return Err(format!("page {n} is outside the file"));
            }
            self.visited += 1;
            if self.visited > MAX_PAGES {
                return Err("too many pages".into());
            }
            let b = read(self.src, (n - 1) * self.page_size, self.page_size, self.p)?;
            if (b.len() as u64) < self.page_size {
                return Err("a page is cut".into());
            }
            Ok(b)
        }

        /// A cell's whole payload: its local part and the overflow pages,
        /// at most VALUE_MAX * 4.
        fn payload(&mut self, page: &[u8], at: usize, total: u64) -> Option<Vec<u8>> {
            let u = self.usable;
            let x = u - 35;
            let local = if total <= x {
                total
            } else {
                let m = ((u - 12) * 32 / 255) - 23;
                let k = m + ((total - m) % (u - 4));
                if k <= x { k } else { m }
            } as usize;
            let mut out = page.get(at..at + local)?.to_vec();
            if (local as u64) < total {
                let mut next =
                    u32::from_be_bytes(page.get(at + local..at + local + 4)?.try_into().ok()?)
                        as u64;
                let mut guard = 0;
                while next != 0
                    && (out.len() as u64) < total
                    && out.len() < VALUE_MAX * 4
                    && guard < 256
                {
                    guard += 1;
                    let o = self.page(next).ok()?;
                    next = u32::from_be_bytes(o.get(0..4)?.try_into().ok()?) as u64;
                    let take = ((total as usize) - out.len()).min(u as usize - 4);
                    out.extend_from_slice(o.get(4..4 + take)?);
                }
            }
            Some(out)
        }

        /// The rows of the table B-tree at `root` (rowid, payload), at most
        /// `max`.
        fn rows(&mut self, root: u64, max: usize) -> (Vec<(i64, Vec<u8>)>, bool) {
            let mut out = Vec::new();
            let mut stack = vec![(root, 0u32)];
            let mut seen = std::collections::HashSet::new();
            while let Some((n, depth)) = stack.pop() {
                if depth > 20 || !seen.insert(n) {
                    continue;
                }
                let Ok(page) = self.page(n) else { continue };
                let h = if n == 1 { 100 } else { 0 };
                let Some(&kind) = page.get(h) else { continue };
                let cells = u16::from_be_bytes([page[h + 3], page[h + 4]]) as usize;
                let (head, interior) = match kind {
                    0x0d => (8, false),
                    0x05 => (12, true),
                    _ => continue,
                };
                let ptrs = h + head;
                if interior {
                    let mut kids = Vec::new();
                    for c in 0..cells {
                        let Some(p) = page.get(ptrs + 2 * c..ptrs + 2 * c + 2) else {
                            break;
                        };
                        let at = u16::from_be_bytes([p[0], p[1]]) as usize;
                        if let Some(k) = page.get(at..at + 4) {
                            kids.push(u32::from_be_bytes(k.try_into().unwrap_or([0; 4])) as u64);
                        }
                    }
                    if let Some(r) = page.get(h + 8..h + 12) {
                        kids.push(u32::from_be_bytes(r.try_into().unwrap_or([0; 4])) as u64);
                    }
                    for k in kids.into_iter().rev() {
                        stack.push((k, depth + 1));
                    }
                    continue;
                }
                for c in 0..cells {
                    if out.len() >= max {
                        return (out, true);
                    }
                    let Some(p) = page.get(ptrs + 2 * c..ptrs + 2 * c + 2) else {
                        break;
                    };
                    let at = u16::from_be_bytes([p[0], p[1]]) as usize;
                    let Some((len, a)) = varint(&page, at) else {
                        continue;
                    };
                    let Some((rowid, b)) = varint(&page, at + a) else {
                        continue;
                    };
                    if let Some(pl) = self.payload(&page, at + a + b, len) {
                        out.push((rowid as i64, pl));
                    }
                }
            }
            (out, false)
        }
    }

    /// A record's values as text.
    fn record(b: &[u8]) -> Vec<String> {
        let mut out = Vec::new();
        let Some((hlen, n)) = varint(b, 0) else {
            return out;
        };
        let hlen = hlen as usize;
        let mut types = Vec::new();
        let mut at = n;
        while at < hlen.min(b.len()) && types.len() < 2000 {
            let Some((t, k)) = varint(b, at) else { break };
            types.push(t);
            at += k;
        }
        let mut d = hlen;
        for t in types {
            let (len, v): (usize, String) = match t {
                0 => (0, "NULL".into()),
                1..=6 => {
                    let len = [0, 1, 2, 3, 4, 6, 8][t as usize];
                    let Some(x) = b.get(d..d + len) else { break };
                    let mut v: i64 = if x[0] & 0x80 != 0 { -1 } else { 0 };
                    for &c in x {
                        v = (v << 8) | c as i64;
                    }
                    (len, v.to_string())
                }
                7 => {
                    let Some(x) = b.get(d..d + 8) else { break };
                    (
                        8,
                        f64::from_be_bytes(x.try_into().unwrap_or([0; 8])).to_string(),
                    )
                }
                8 => (0, "0".into()),
                9 => (0, "1".into()),
                t if t >= 12 && t % 2 == 0 => {
                    let len = ((t - 12) / 2) as usize;
                    (len, format!("(blob, {len} bytes)"))
                }
                t if t >= 13 => {
                    let len = ((t - 13) / 2) as usize;
                    let x = b.get(d..(d + len).min(b.len())).unwrap_or(&[]);
                    let s = crate::preview::safe_text(&x[..x.len().min(VALUE_MAX)]);
                    let s: String = s.chars().take(500).collect();
                    (len, s)
                }
                _ => (0, "?".into()),
            };
            out.push(v);
            d = d.saturating_add(len);
        }
        out
    }

    /// The column that is the rowid (`INTEGER PRIMARY KEY`: stored as
    /// NULL, shown as the rowid), if one is.
    pub fn rowid_column(sql: &str) -> Option<usize> {
        let (a, b) = (sql.find('(')?, sql.rfind(')')?);
        let body = sql.get(a + 1..b)?;
        let mut depth = 0i32;
        let mut parts = Vec::new();
        let mut start = 0usize;
        for (i, c) in body.char_indices() {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                ',' if depth == 0 => {
                    parts.push(&body[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
        parts.push(&body[start..]);
        parts.iter().position(|p| {
            let up = p.to_ascii_uppercase();
            let words: Vec<&str> = up.split_whitespace().collect();
            words.get(1) == Some(&"INTEGER") && up.contains("PRIMARY KEY")
        })
    }

    /// The column names of a CREATE TABLE statement.
    pub fn columns(sql: &str) -> Vec<String> {
        let (Some(a), Some(b)) = (sql.find('('), sql.rfind(')')) else {
            return Vec::new();
        };
        if b <= a {
            return Vec::new();
        }
        let body = &sql[a + 1..b];
        let mut parts = Vec::new();
        let (mut depth, mut start) = (0i32, 0usize);
        for (i, c) in body.char_indices() {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                ',' if depth == 0 => {
                    parts.push(&body[start..i]);
                    start = i + 1;
                }
                _ => {}
            }
        }
        parts.push(&body[start..]);
        parts
            .into_iter()
            .filter_map(|p| {
                let w = p
                    .split_whitespace()
                    .next()?
                    .trim_matches(|c| matches!(c, '"' | '`' | '[' | ']'));
                let up = w.to_ascii_uppercase();
                (!matches!(
                    up.as_str(),
                    "PRIMARY" | "UNIQUE" | "CHECK" | "FOREIGN" | "CONSTRAINT"
                ))
                .then(|| w.to_string())
            })
            .collect()
    }

    pub fn read_db(src: &dyn Bytes, p: &Progress) -> Result<(Vec<Table>, super::Info), String> {
        let h = read(src, 0, 100, p)?;
        if h.len() < 100 || &h[..16] != b"SQLite format 3\0" {
            return Err("not an SQLite database".into());
        }
        let ps = u16::from_be_bytes([h[16], h[17]]) as u64;
        let page_size = if ps == 1 { 65536 } else { ps };
        if !(512..=65536).contains(&page_size) || !page_size.is_power_of_two() {
            return Err("its page size is no SQLite page size".into());
        }
        let reserved = h[20] as u64;
        let size = src.size().unwrap_or(0);
        let pages = (size / page_size).max(u32::from_be_bytes([h[28], h[29], h[30], h[31]]) as u64);
        let mut db = Db {
            src,
            p,
            page_size,
            usable: page_size - reserved,
            pages: pages.max(1),
            visited: 0,
        };
        let mut info = vec![
            ("page size".into(), page_size.to_string()),
            ("pages".into(), pages.to_string()),
        ];
        if h[56..60] != [0, 0, 0, 1] && h[56..60] != [0, 0, 0, 0] {
            info.push(("note".into(), "its text is UTF-16: shown as bytes".into()));
        }
        // the schema (sqlite_master): type, name, tbl_name, rootpage, sql
        let (schema, _) = db.rows(1, 2000);
        let mut tables = Vec::new();
        for (_, rec) in schema {
            let v = record(&rec);
            if v.first().map(String::as_str) != Some("table") || v.len() < 5 {
                continue;
            }
            let name = v[1].clone();
            if name.starts_with("sqlite_") {
                continue;
            }
            let root: u64 = v[3].parse().unwrap_or(0);
            let sql = v[4].clone();
            let mut t = Table {
                columns: std::iter::once("rowid".to_string())
                    .chain(columns(&sql))
                    .collect(),
                name,
                sql,
                ..Default::default()
            };
            if root > 0 && !t.sql.to_ascii_uppercase().contains("WITHOUT ROWID") {
                let (rows, more) = db.rows(root, MAX_ROWS);
                t.more = more;
                let ipk = rowid_column(&t.sql);
                t.rows = rows
                    .into_iter()
                    .map(|(id, r)| {
                        let mut v = record(&r);
                        if let Some(k) = ipk
                            && v.get(k).map(String::as_str) == Some("NULL")
                        {
                            v[k] = id.to_string();
                        }
                        std::iter::once(id.to_string()).chain(v).collect()
                    })
                    .collect();
            }
            tables.push(t);
            if tables.len() >= 200 {
                break;
            }
        }
        info.push(("tables".into(), tables.len().to_string()));
        Ok((tables, info))
    }
}
