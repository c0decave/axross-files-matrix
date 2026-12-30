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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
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
    pub fn label(self) -> String {
        match self {
            ViewKind::Image => t!("viewer.kind.image"),
            ViewKind::Text => t!("viewer.kind.text"),
            ViewKind::Markdown => t!("viewer.kind.markdown"),
            ViewKind::Code => t!("viewer.kind.code"),
            ViewKind::Pdf => t!("viewer.kind.pdf"),
            ViewKind::Audio => t!("viewer.kind.audio"),
            ViewKind::Video => t!("viewer.kind.video"),
            ViewKind::Archive => t!("viewer.kind.archive"),
            ViewKind::Sqlite => t!("viewer.kind.sqlite"),
            ViewKind::Hex => t!("viewer.kind.hex"),
            ViewKind::Empty => t!("viewer.kind.empty"),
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
    // (a text's byte order mark first: FF FE is UTF-16, not an MPEG frame)
    let textual = |h: &[u8]| {
        crate::preview::looks_like_text(&h[..h.len().min(8192)])
            || crate::preview::other_text(&h[..h.len().min(8192)]).is_some()
    };
    // (UTF-8's mark before bytes that are no text: no text either)
    if at(0, b"\xef\xbb\xbf") && !crate::preview::looks_like_text(&h[3..h.len().min(8192)]) {
        return ViewKind::Hex;
    }
    let bom = at(0, b"\xef\xbb\xbf")
        || at(0, b"\xff\xfe")
        || at(0, b"\xfe\xff")
        || at(0, b"\0\0\xfe\xff");
    if bom && textual(h) {
        return text_kind(name);
    }
    if (at(0, b"RIFF") && at(8, b"WAVE"))
        || at(0, b"ID3")
        || at(0, b"fLaC")
        || mpeg_frames(h)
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
    if textual(h) {
        return text_kind(name);
    }
    ViewKind::Hex
}

/// Which kind of text, by the name (Markdown, code, plain).
fn text_kind(name: &str) -> ViewKind {
    match ext(name).as_str() {
        "md" | "markdown" | "mdown" | "mkd" => ViewKind::Markdown,
        _ if crate::tree::FileType::of_name(std::ffi::OsStr::new(name))
            == crate::tree::FileType::Code =>
        {
            ViewKind::Code
        }
        _ => ViewKind::Text,
    }
}

/// The length of the MPEG audio frame whose header is `h` (layers I-III,
/// MPEG 1, 2 and 2.5), if it is one.
fn mpeg_frame_len(h: &[u8]) -> Option<usize> {
    let (b1, b2) = (*h.get(1)?, *h.get(2)?);
    if *h.first()? != 0xff || b1 & 0xe0 != 0xe0 {
        return None;
    }
    let version = (b1 >> 3) & 3; // 3: MPEG 1, 2: MPEG 2, 0: MPEG 2.5
    let layer = (b1 >> 1) & 3; // 3: I, 2: II, 1: III
    let rate = (b2 >> 4) as usize;
    let hz_index = ((b2 >> 2) & 3) as usize;
    if version == 1 || layer == 0 || rate == 0 || rate == 15 || hz_index == 3 {
        return None;
    }
    const V1: [[u32; 15]; 3] = [
        [
            0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448,
        ],
        [
            0, 32, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384,
        ],
        [
            0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320,
        ],
    ];
    const V2: [[u32; 15]; 2] = [
        [
            0, 32, 48, 56, 64, 80, 96, 112, 128, 144, 160, 176, 192, 224, 256,
        ],
        [0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160],
    ];
    let kbps = match (version, layer) {
        (3, 3) => V1[0][rate],
        (3, 2) => V1[1][rate],
        (3, 1) => V1[2][rate],
        (_, 3) => V2[0][rate],
        _ => V2[1][rate],
    } as usize;
    let hz = [44100usize, 48000, 32000][hz_index]
        / if version == 3 {
            1
        } else if version == 2 {
            2
        } else {
            4
        };
    let pad = ((b2 >> 1) & 1) as usize;
    let len = if layer == 3 {
        (12 * kbps * 1000 / hz + pad) * 4
    } else if layer == 1 && version != 3 {
        72 * kbps * 1000 / hz + pad
    } else {
        144 * kbps * 1000 / hz + pad
    };
    (len >= 24).then_some(len)
}

/// Two MPEG audio frames one after the other at the start: a sound
/// without a tag (one frame header alone could be anything - FF FE is
/// UTF-16's mark).
fn mpeg_frames(h: &[u8]) -> bool {
    mpeg_frame_len(h).is_some_and(|n| h.get(n..).and_then(mpeg_frame_len).is_some())
}

/// Where a file's bytes come from.
pub trait Bytes: Send + Sync {
    /// Its size, when known.
    fn size(&self) -> Option<u64>;
    /// Up to `len` bytes from `offset` on (fewer at its end).
    fn read_at(&self, offset: u64, len: usize) -> Result<Vec<u8>, String>;
    /// Where it is, for the panel ("local", "sftp-1:/srv/x").
    fn place(&self) -> String;
    /// Its path on this machine, when it is a local file.
    fn local_path(&self) -> Option<&std::path::Path> {
        None
    }
}

/// A local file: a regular file only (lstat first; a device, a pipe, a
/// socket or a link is never opened), opened without following a link.
pub struct LocalFile {
    pub path: PathBuf,
    size: Option<u64>,
}

impl LocalFile {
    /// A local file (the size as the walk saw it: nothing is asked of the
    /// disk here - the window's thread never waits on a hung mount).
    pub fn at(path: PathBuf, size: Option<u64>) -> Result<LocalFile, String> {
        if crate::systree::tree_of(&path).is_some() {
            crate::ensure_catalogs();
            return Err(t!("view.system_tree"));
        }
        Ok(LocalFile { path, size })
    }
    /// A local file, its size and kind asked of the disk (a regular file
    /// only).
    pub fn new(path: PathBuf) -> Result<LocalFile, String> {
        let f = crate::preview::open_regular(&path).map_err(|e| e.to_string())?;
        let size = f.metadata().map_err(|e| e.to_string())?.len();
        LocalFile::at(path, Some(size))
    }
}

impl Bytes for LocalFile {
    fn size(&self) -> Option<u64> {
        self.size
    }
    fn read_at(&self, offset: u64, len: usize) -> Result<Vec<u8>, String> {
        use std::io::{Read, Seek, SeekFrom};
        // (a regular file only, its type checked before it is opened to
        // be read: crate::preview::open_regular)
        let mut f = crate::preview::open_regular(&self.path).map_err(|e| e.to_string())?;
        f.seek(SeekFrom::Start(offset)).map_err(|e| e.to_string())?;
        let mut b = Vec::with_capacity(len.min(1 << 24));
        f.take(len as u64)
            .read_to_end(&mut b)
            .map_err(|e| e.to_string())?;
        Ok(b)
    }
    fn place(&self) -> String {
        crate::ensure_catalogs();
        t!("view.place.this_machine")
    }
    fn local_path(&self) -> Option<&std::path::Path> {
        Some(&self.path)
    }
}

/// A remote file, read through axross's MCP server (`read_file` with an
/// offset: a window of at most [`REMOTE_WINDOW`] a call; a cancel heard
/// between calls; a server handing out too little a call given up).
pub struct RemoteFile {
    pub client: Arc<Client>,
    pub backend: String,
    pub path: PathArg,
    /// Its size (None: asked of the server, once, when it is needed).
    pub size: Option<u64>,
    pub label: String,
    /// The reading's cancel (the viewer's Progress shares it).
    pub cancel: Arc<AtomicBool>,
    asked: std::sync::Mutex<Option<Option<u64>>>,
}

impl RemoteFile {
    pub fn new(
        client: Arc<Client>,
        backend: String,
        path: PathArg,
        size: Option<u64>,
        label: String,
    ) -> RemoteFile {
        RemoteFile {
            client,
            backend,
            path,
            size,
            label,
            cancel: Arc::new(AtomicBool::new(false)),
            asked: std::sync::Mutex::new(None),
        }
    }
}

/// How many short answers in a row a remote read takes (less than a
/// quarter of what was asked) before it gives up.
const SHORT_ANSWERS: usize = 4;

impl Bytes for RemoteFile {
    fn size(&self) -> Option<u64> {
        if self.size.is_some() {
            return self.size;
        }
        // (not known from the walk - the demo's: asked once)
        let mut a = self.asked.lock().ok()?;
        if a.is_none() {
            *a = Some(
                self.client
                    .stat(&self.backend, &self.path, REMOTE_TIME)
                    .ok()
                    .and_then(|s| s.size),
            );
        }
        a.flatten()
    }
    fn read_at(&self, offset: u64, len: usize) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        crate::ensure_catalogs();
        let mut at = offset;
        let mut short = 0usize;
        while out.len() < len {
            if self.cancel.load(Ordering::Relaxed) {
                return Err(cancelled_words());
            }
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
            if (n as u32) < want / 4 {
                short += 1;
                if short >= SHORT_ANSWERS {
                    return Err(t!("view.slow_server"));
                }
            } else {
                short = 0;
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

/// How long the readers may work on one file (the reading of its bytes
/// not counted), and what they may keep of it.
pub const PARSE_TIME: Duration = Duration::from_secs(8);
pub const MAX_RETAINED: usize = 64 << 20;

/// A loading's cancel flag, its progress (bytes read so far), the
/// readers' deadline and what they have kept (their budget).
#[derive(Clone, Debug, Default)]
pub struct Progress {
    pub cancel: Arc<AtomicBool>,
    pub read: Arc<AtomicU64>,
    /// When the readers must have finished (set as they start).
    pub deadline: Arc<std::sync::Mutex<Option<std::time::Instant>>>,
    /// Bytes the readers keep (text, rows, inflated streams).
    pub kept: Arc<std::sync::atomic::AtomicUsize>,
}

/// "cancelled", in the language.
fn cancelled_words() -> String {
    crate::ensure_catalogs();
    t!("view.cancelled")
}

impl Progress {
    /// Cancelled, or past the deadline: an error (every reader's loops
    /// ask this).
    pub fn check(&self) -> Result<(), String> {
        if self.cancel.load(Ordering::Relaxed) {
            return Err(cancelled_words());
        }
        if let Ok(d) = self.deadline.lock()
            && d.is_some_and(|d| std::time::Instant::now() > d)
        {
            crate::ensure_catalogs();
            return Err(t!("view.too_long_s", seconds = PARSE_TIME.as_secs()));
        }
        Ok(())
    }
    /// Keeps `n` more bytes - or refuses, past [`MAX_RETAINED`].
    pub fn take(&self, n: usize) -> Result<(), String> {
        let before = self.kept.fetch_add(n, Ordering::Relaxed);
        if before.saturating_add(n) > MAX_RETAINED {
            crate::ensure_catalogs();
            return Err(t!("view.too_big"));
        }
        self.check()
    }
    /// The readers start: their deadline from now.
    pub fn start(&self) {
        if let Ok(mut d) = self.deadline.lock() {
            *d = Some(std::time::Instant::now() + PARSE_TIME);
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
        if p.cancel.load(Ordering::Relaxed) {
            return Err(cancelled_words());
        }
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
    /// Each page's text as lines (wrapped at [`WRAP`] characters: the
    /// panel lays out only the lines in view).
    Pdf {
        pages: Vec<Vec<String>>,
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
    Hex(Vec<String>),
    Empty,
}

/// Where a long line is wrapped for the panel (a PDF's text).
pub const WRAP: usize = 120;

/// `text`'s lines, each cut into pieces of at most `width` characters.
pub fn wrap_lines(text: &str, width: usize) -> Vec<String> {
    let mut out = Vec::new();
    for l in text.lines() {
        if l.chars().count() <= width {
            out.push(l.to_string());
            continue;
        }
        let chars: Vec<char> = l.chars().collect();
        for piece in chars.chunks(width.max(1)) {
            out.push(piece.iter().collect());
        }
    }
    out
}

/// A hex dump's lines.
fn hex_lines(b: &[u8], max: usize) -> Vec<String> {
    crate::preview::hex_dump(b, max)
        .lines()
        .map(String::from)
        .collect()
}

/// A table of an SQLite database: its columns and its first rows.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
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
    crate::ensure_catalogs();
    if let Some(exe) = child::program() {
        return child::open(&exe, src, name, p);
    }
    open_here(src, name, p)
}

/// [`open`] in this process (the child's own work; where no child is set
/// up: the tests, Windows and macOS - within the readers' budgets).
pub fn open_here(src: &dyn Bytes, name: &str, p: &Progress) -> Result<View, String> {
    crate::ensure_catalogs();
    open_guarded(src, name, None, p)
}

/// [`open_here`] as `kind` - a kind with nothing to parse (text, hex,
/// empty), as sniffed already: the file is not sniffed again, so one
/// swapped meanwhile for a PDF or a picture is shown as that text, never
/// parsed here, outside the readers' process.
fn open_as(src: &dyn Bytes, name: &str, kind: ViewKind, p: &Progress) -> Result<View, String> {
    open_guarded(src, name, Some(kind), p)
}

fn open_guarded(
    src: &dyn Bytes,
    name: &str,
    kind: Option<ViewKind>,
    p: &Progress,
) -> Result<View, String> {
    // (a reader that panics after all - a case no check foresaw - is an
    // error the panel says, never a thread gone and a panel waiting)
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        open_inner(src, name, kind, p)
    })) {
        Ok(r) => r,
        Err(_) => {
            crate::ensure_catalogs();
            Err(t!("view.reader_stopped"))
        }
    }
}

fn open_inner(
    src: &dyn Bytes,
    name: &str,
    kind: Option<ViewKind>,
    p: &Progress,
) -> Result<View, String> {
    p.start();
    let size = src.size();
    let head = read(src, 0, HEAD as u64, p)?;
    let kind = kind.unwrap_or_else(|| sniff(&head, name));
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
        if n as usize <= head.len() || head.len() < HEAD {
            return Ok(head.clone());
        }
        // (the rest after the head: nothing read twice)
        let mut b = head.clone();
        b.extend(read(src, head.len() as u64, n - head.len() as u64, p)?);
        // (the readers' time from here: the reading was the network's)
        p.start();
        Ok(b)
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
                    note = Some(t!(
                        "viewer.note.picture",
                        reason = match e {
                            image::ImageError::Limits(_) => t!("viewer.note.too_big"),
                            image::ImageError::Unsupported(_) => t!("viewer.note.format"),
                            other => other.to_string(),
                        }
                    ));
                    Body::Hex(hex_lines(&head, 4096))
                }
            }
        }
        ViewKind::Text | ViewKind::Markdown | ViewKind::Code => {
            let (lines, more) = text_window(src, 0, p)?;
            Body::Text { lines, more }
        }
        ViewKind::Pdf => {
            let bytes = whole(p)?;
            let doc = pdf::read(&bytes, p)?;
            info.extend(doc.info);
            info.push(("pages".into(), doc.pages.len().to_string()));
            if too_big {
                note = Some(t!("viewer.note.first_32"));
            }
            let n = note.take();
            note = Some(format!(
                "{}{}",
                n.map(|x| format!("{x}; ")).unwrap_or_default(),
                t!("viewer.note.pages_text")
            ));
            Body::Pdf {
                // (its text as safe text: control and bidirectional
                // characters shown as escapes, as in any text)
                pages: doc
                    .pages
                    .iter()
                    .map(|t| wrap_lines(&crate::preview::safe_text(t.as_bytes()), WRAP))
                    .collect(),
            }
        }
        ViewKind::Audio => {
            let wav = head.starts_with(b"RIFF");
            let bytes = if wav { whole(p)? } else { head.clone() };
            let (i, wave) = audio::read(&bytes, size);
            info.extend(i);
            note = Some(t!("viewer.note.no_sound"));
            Body::Audio { wave }
        }
        ViewKind::Video => {
            info.extend(video::read_info(src, &head, size, p));
            note = Some(t!("viewer.note.no_video"));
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
        ViewKind::Hex => Body::Hex(hex_lines(&head, 64 * 1024)),
    };
    info.insert(0, ("kind".into(), kind.label()));
    // (what a file says of itself - a PDF's title and keys, a song's
    // tags, a film's - shown as safe text on one line: no control or
    // bidirectional character of its own reaches the panel)
    for (k, v) in &mut info {
        *k = one_line(k);
        *v = one_line(v);
    }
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
    // (UTF-16 or UTF-32 by the file's start - a later window has no mark
    // of its own: read the same way, cut at a whole unit's newline)
    let head = if offset == 0 {
        b[..b.len().min(8192)].to_vec()
    } else {
        read(src, 0, 8192, p)?
    };
    let wide = if crate::preview::looks_like_text(&head) {
        None
    } else {
        crate::preview::wide_text(&head)
    };
    if let Some(w) = wide {
        let skip = if offset == 0 { w.mark.min(b.len()) } else { 0 };
        let units = (b.len() - skip) / w.unit;
        let newline = |i: usize| {
            let u = &b[skip + i * w.unit..skip + (i + 1) * w.unit];
            let v = u.iter().fold(0u32, |v, &x| (v << 8) | x as u32);
            let v = if w.le {
                v.swap_bytes() >> (32 - 8 * w.unit)
            } else {
                v
            };
            v == 0x0a
        };
        let cut = if full {
            (0..units)
                .rev()
                .find(|&i| newline(i))
                .map_or(units, |i| i + 1)
        } else {
            units
        };
        let end = skip + cut * w.unit;
        let text =
            crate::preview::safe_text(crate::preview::decode_wide(&b[skip..end], w).as_bytes());
        return Ok((
            long_lines(&text),
            (full && end > 0).then_some(offset + end as u64),
        ));
    }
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
    Ok((long_lines(&text), full.then_some(offset + cut as u64)))
}

/// `s` as safe text ([`crate::preview::safe_text`]) on one line.
fn one_line(s: &str) -> String {
    crate::preview::safe_text(s.as_bytes()).replace(['\n', '\t'], " ")
}

/// A text's lines, each cut at [`LINE_MAX`] characters.
fn long_lines(text: &str) -> Vec<String> {
    text.lines()
        .map(|l| {
            if l.chars().count() > LINE_MAX {
                let mut s: String = l.chars().take(LINE_MAX).collect();
                crate::ensure_catalogs();
                s.push_str(" … ");
                s.push_str(&t!("view.line_goes_on"));
                s
            } else {
                l.to_string()
            }
        })
        .collect()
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

/// Inflates a zlib stream (PDF's FlateDecode), at most `limit` bytes
/// (past it: nothing).
fn inflate_zlib_to(data: &[u8], limit: usize) -> Option<Vec<u8>> {
    miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(data, limit)
        .ok()
        .or_else(|| {
            // (some writers leave the zlib header out)
            miniz_oxide::inflate::decompress_to_vec_with_limit(data, limit).ok()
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
///
/// Hostile files are expected: the file is scanned once, forward, token
/// by token (an "obj" inside a string or a comment starts nothing); every
/// value parsed is held to a budget of bytes ([`OBJECT_BYTES`] an object,
/// the reading's [`super::Progress`] for all); each stream is inflated
/// once and every inflation counts against [`INFLATE_ALL`]; the text kept
/// is capped by the string, the page and the document; time and Cancel
/// are looked at inside every loop.
pub mod pdf {
    use super::Progress;
    use std::collections::{HashMap, HashSet};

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
                V::Num(n) if n.is_finite() => Some(*n),
                _ => None,
            }
        }
        /// A whole number in `0..=max`.
        fn count(&self, max: usize) -> Option<usize> {
            let n = self.num()?;
            (n >= 0.0 && n.fract() == 0.0 && n <= max as f64).then_some(n as usize)
        }
    }

    pub struct Doc {
        pub info: Vec<(String, String)>,
        pub pages: Vec<String>,
    }

    /// The most pages read; text kept of one string, a page, the document.
    pub const MAX_PAGES: usize = 500;
    pub const STRING_TEXT: usize = 64 * 1024;
    pub const PAGE_TEXT: usize = 200_000;
    pub const DOC_TEXT: usize = 2 << 20;
    /// What one object may hold once parsed (strings, arrays, names).
    pub const OBJECT_BYTES: usize = 1 << 20;
    /// What the inflated streams may come to, each and all together.
    pub const INFLATE_ONE: usize = 16 << 20;
    pub const INFLATE_ALL: usize = 64 << 20;
    /// The most objects kept, and nodes of the page tree visited.
    pub const MAX_OBJECTS: usize = 200_000;
    /// What one object's parsing may read of its strings (kept or not).
    const SCAN: usize = OBJECT_BYTES * 4;
    const MAX_TREE: usize = 100_000;

    fn ws(c: u8) -> bool {
        matches!(c, b' ' | b'\t' | b'\n' | b'\r' | b'\x0c' | 0)
    }
    fn delim(c: u8) -> bool {
        matches!(
            c,
            b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
        )
    }

    /// A parser over `b` from `at`, holding what it builds to `left`
    /// bytes (the values it makes count: a byte of a string one, an
    /// element of an array or a dictionary sixteen).
    struct P<'a> {
        b: &'a [u8],
        at: usize,
        left: usize,
        /// Bytes of strings it may read past (kept or not).
        scan: usize,
    }

    impl P<'_> {
        fn spend(&mut self, n: usize) -> Option<()> {
            self.left = self.left.checked_sub(n)?;
            Some(())
        }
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
            self.spend(16)?;
            match c {
                b'/' => {
                    self.at += 1;
                    let w = self.word();
                    let n = String::from_utf8_lossy(&w[..w.len().min(256)]).into_owned();
                    self.spend(n.len())?;
                    Some(V::Name(n))
                }
                b'(' => Some(V::Str(self.literal()?)),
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
                    let mut bytes = Vec::new();
                    let mut half: Option<u8> = None;
                    while self.at < self.b.len() && self.b[self.at] != b'>' {
                        let c = self.b[self.at];
                        self.at += 1;
                        self.scan = self.scan.checked_sub(1)?;
                        let Some(v) = (c as char).to_digit(16) else {
                            continue;
                        };
                        match half.take() {
                            None => half = Some(v as u8),
                            Some(h) => {
                                // (past the string's cap: read, not kept)
                                if bytes.len() < super::pdf::STRING_TEXT {
                                    self.spend(1)?;
                                    bytes.push(h << 4 | v as u8);
                                }
                            }
                        }
                    }
                    if let Some(h) = half
                        && bytes.len() < STRING_TEXT
                    {
                        bytes.push(h << 4);
                    }
                    self.at += 1;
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
                            if !n.is_finite() {
                                return Some(V::Null);
                            }
                            // (a reference: "12 0 R")
                            let save = self.at;
                            self.skip();
                            let g = self.word().to_vec();
                            self.skip();
                            if !g.is_empty()
                                && g.iter().all(u8::is_ascii_digit)
                                && self.b.get(self.at) == Some(&b'R')
                                && self.b.get(self.at + 1).is_none_or(|c| ws(*c) || delim(*c))
                                && (0.0..4e9).contains(&n)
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
        /// A literal string `( ... )` with nesting and escapes: its bytes
        /// up to [`STRING_TEXT`] kept, the rest read past.
        fn literal(&mut self) -> Option<Vec<u8>> {
            self.at += 1;
            let mut out = Vec::new();
            let keep = |out: &mut Vec<u8>, c: u8, left: &mut usize| -> Option<()> {
                if out.len() < STRING_TEXT {
                    *left = left.checked_sub(1)?;
                    out.push(c);
                }
                Some(())
            };
            let mut depth = 1;
            while self.at < self.b.len() {
                let c = self.b[self.at];
                self.at += 1;
                self.scan = self.scan.checked_sub(1)?;
                match c {
                    b'\\' => {
                        let Some(&e) = self.b.get(self.at) else { break };
                        self.at += 1;
                        let v = match e {
                            b'n' => b'\n',
                            b'r' => b'\r',
                            b't' => b'\t',
                            b'b' => 8,
                            b'f' => 12,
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
                                v as u8
                            }
                            b'\r' | b'\n' => continue,
                            other => other,
                        };
                        keep(&mut out, v, &mut self.left)?;
                    }
                    b'(' => {
                        depth += 1;
                        keep(&mut out, c, &mut self.left)?;
                    }
                    b')' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                        keep(&mut out, c, &mut self.left)?;
                    }
                    _ => keep(&mut out, c, &mut self.left)?,
                }
            }
            Some(out)
        }
    }

    struct Obj {
        dict: V,
        /// The stream's place in the file (its bytes are borrowed there).
        stream: Option<(usize, usize)>,
    }

    fn find(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
        hay.get(from..)?
            .windows(needle.len())
            .position(|w| w == needle)
            .map(|p| p + from)
    }

    /// Skips a literal string from `at` (on its `(`): where it ends.
    fn skip_literal(b: &[u8], mut at: usize) -> usize {
        let mut depth = 0usize;
        while at < b.len() {
            match b[at] {
                b'\\' => at += 1,
                b'(' => depth += 1,
                b')' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return at + 1;
                    }
                }
                _ => {}
            }
            at += 1;
        }
        b.len()
    }

    /// The objects: the file scanned once, forward, token by token - "N G
    /// obj" only where it stands as tokens (never inside a string or a
    /// comment), each object parsed to its budget, each stream's end
    /// found once (by /Length where it holds, else the next "endstream";
    /// none left: the scan ends).
    fn objects(b: &[u8], p: &Progress) -> Result<HashMap<u32, Obj>, String> {
        let mut out: HashMap<u32, Obj> = HashMap::new();
        let mut i = 0usize;
        // the last two whole numbers seen, as tokens: (value, start)
        let mut nums: [Option<u64>; 2] = [None, None];
        let mut steps = 0usize;
        while i < b.len() {
            steps += 1;
            if steps.is_multiple_of(4096) {
                p.check()?;
            }
            let c = b[i];
            if ws(c) {
                i += 1;
                continue;
            }
            match c {
                b'%' => {
                    while i < b.len() && b[i] != b'\n' && b[i] != b'\r' {
                        i += 1;
                    }
                    nums = [None, None];
                }
                b'(' => {
                    i = skip_literal(b, i);
                    nums = [None, None];
                }
                // a hex string is skipped whole too (`<` alone; `<<` is a
                // dictionary): an " obj" inside it starts nothing
                b'<' if b.get(i + 1) != Some(&b'<') => {
                    i = find(b, b">", i + 1).map_or(b.len(), |e| e + 1);
                    nums = [None, None];
                }
                b'<' => {
                    // (`<<`: both brackets at once - the second is no hex)
                    i += 2;
                    nums = [None, None];
                }
                b'0'..=b'9' => {
                    let s = i;
                    while i < b.len() && b[i].is_ascii_digit() {
                        i += 1;
                    }
                    let v = std::str::from_utf8(&b[s..i])
                        .ok()
                        .and_then(|t| t.parse::<u64>().ok());
                    nums = [nums[1], v];
                }
                c if c.is_ascii_alphabetic() => {
                    let s = i;
                    while i < b.len() && b[i].is_ascii_alphabetic() {
                        i += 1;
                    }
                    let word = &b[s..i];
                    if word == b"obj"
                        && let (Some(num), Some(_)) = (nums[0], nums[1])
                        && num < u32::MAX as u64
                    {
                        nums = [None, None];
                        // (the cancel and the deadline heard object by object)
                        p.check()?;
                        let mut q = P {
                            b,
                            at: i,
                            left: OBJECT_BYTES,
                            scan: SCAN,
                        };
                        let Some(dict) = q.value(0) else {
                            // (what it read is no object's start: past it -
                            // an unended value is read once, not again from
                            // each " obj" inside it)
                            i = q.at.max(i);
                            continue;
                        };
                        p.take(OBJECT_BYTES - q.left)?;
                        q.skip();
                        i = q.at;
                        let mut stream = None;
                        if b.get(i..i + 6) == Some(b"stream") {
                            let mut s = i + 6;
                            if b.get(s) == Some(&b'\r') {
                                s += 1;
                            }
                            if b.get(s) == Some(&b'\n') {
                                s += 1;
                            }
                            // (its length where it holds - an endstream
                            // right after it - else the next endstream)
                            let by_length = dict
                                .get("Length")
                                .and_then(|v| v.count(b.len()))
                                .and_then(|n| s.checked_add(n))
                                .filter(|&e| e <= b.len())
                                .filter(|&e| {
                                    let mut k = e;
                                    while k < b.len() && ws(b[k]) {
                                        k += 1;
                                    }
                                    b.get(k..k + 9) == Some(b"endstream")
                                });
                            let end = match by_length {
                                Some(e) => e,
                                None => match find(b, b"endstream", s) {
                                    Some(mut e) => {
                                        while e > s && matches!(b[e - 1], b'\r' | b'\n') {
                                            e -= 1;
                                        }
                                        e
                                    }
                                    // (no end of any stream ahead: nothing
                                    // more to find)
                                    None => break,
                                },
                            };
                            stream = Some((s, end));
                            i = end;
                        }
                        if out.len() < MAX_OBJECTS {
                            out.entry(num as u32).or_insert(Obj { dict, stream });
                        }
                    } else if word == b"stream" {
                        // (a stream of no object: past it)
                        match find(b, b"endstream", i) {
                            Some(e) => i = e + 9,
                            None => break,
                        }
                        nums = [None, None];
                    } else {
                        nums = [None, None];
                    }
                }
                _ => {
                    i += 1;
                    nums = [None, None];
                }
            }
        }
        Ok(out)
    }

    /// The streams inflated so far (each once) and what all have come to.
    struct Streams<'a> {
        b: &'a [u8],
        cache: HashMap<u32, Option<std::rc::Rc<Vec<u8>>>>,
        spent: usize,
    }

    impl Streams<'_> {
        fn get(
            &mut self,
            objs: &HashMap<u32, Obj>,
            k: u32,
            p: &Progress,
        ) -> Result<Option<std::rc::Rc<Vec<u8>>>, String> {
            if let Some(c) = self.cache.get(&k) {
                return Ok(c.clone());
            }
            p.check()?;
            let r = match objs.get(&k) {
                Some(o) => self.decode(o, p)?,
                None => None,
            };
            let r = r.map(std::rc::Rc::new);
            self.cache.insert(k, r.clone());
            Ok(r)
        }
        fn decode(&mut self, o: &Obj, p: &Progress) -> Result<Option<Vec<u8>>, String> {
            let Some((s, e)) = o.stream else {
                return Ok(None);
            };
            let Some(raw) = self.b.get(s..e) else {
                return Ok(None);
            };
            let filters: Vec<String> = match o.dict.get("Filter") {
                None => Vec::new(),
                Some(V::Name(n)) => vec![n.clone()],
                Some(V::Arr(a)) => a
                    .iter()
                    .filter_map(|v| v.name().map(String::from))
                    .collect(),
                _ => return Ok(None),
            };
            let mut data: Vec<u8> = raw.to_vec();
            for f in filters.iter().take(4) {
                data = match f.as_str() {
                    "FlateDecode" | "Fl" => {
                        let room = INFLATE_ALL.saturating_sub(self.spent).min(INFLATE_ONE);
                        if room == 0 {
                            return Ok(None);
                        }
                        match super::inflate_zlib_to(&data, room) {
                            Some(v) => v,
                            None => return Ok(None),
                        }
                    }
                    _ => return Ok(None),
                };
            }
            self.spent += data.len();
            p.take(data.len())?;
            Ok(Some(data))
        }
    }

    /// The objects packed in object streams, unpacked (each object parsed
    /// once, to its budget).
    fn unpack(objs: &mut HashMap<u32, Obj>, st: &mut Streams, p: &Progress) -> Result<(), String> {
        let streams: Vec<u32> = objs
            .iter()
            .filter(|(_, o)| o.dict.get("Type").and_then(V::name) == Some("ObjStm"))
            .map(|(k, _)| *k)
            .take(10_000)
            .collect();
        for k in streams {
            p.check()?;
            let (n, first) = {
                let o = &objs[&k];
                (
                    o.dict.get("N").and_then(|v| v.count(100_000)),
                    o.dict.get("First").and_then(|v| v.count(usize::MAX >> 1)),
                )
            };
            let (Some(n), Some(first)) = (n, first) else {
                continue;
            };
            let Some(data) = st.get(objs, k, p)? else {
                continue;
            };
            let mut q = P {
                b: &data,
                at: 0,
                left: OBJECT_BYTES * 4,
                scan: SCAN,
            };
            let mut index = Vec::new();
            for _ in 0..n {
                let (Some(V::Num(num)), Some(V::Num(off))) = (q.value(0), q.value(0)) else {
                    break;
                };
                if (0.0..4e9).contains(&num) && off >= 0.0 && off.is_finite() {
                    index.push((num as u32, off as usize));
                }
            }
            let mut parsed: HashSet<usize> = HashSet::new();
            for (num, off) in index {
                if objs.contains_key(&num) || objs.len() >= MAX_OBJECTS {
                    continue;
                }
                // (an offset given twice is one object: parsed once)
                if !parsed.insert(off) {
                    continue;
                }
                p.check()?;
                let Some(at) = first.checked_add(off).filter(|&a| a < data.len()) else {
                    continue;
                };
                let mut r = P {
                    b: &data,
                    at,
                    left: OBJECT_BYTES,
                    scan: SCAN,
                };
                if let Some(v) = r.value(0) {
                    p.take(OBJECT_BYTES - r.left)?;
                    objs.insert(
                        num,
                        Obj {
                            dict: v,
                            stream: None,
                        },
                    );
                }
            }
        }
        Ok(())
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

    /// The text of a page's content stream, at most `room` bytes of it.
    fn page_text(content: &[u8], room: usize, p: &Progress) -> Result<String, String> {
        let mut out = String::new();
        let mut q = P {
            b: content,
            at: 0,
            left: usize::MAX,
            scan: usize::MAX,
        };
        let mut operands: Vec<V> = Vec::new();
        let mut steps = 0usize;
        let push = |out: &mut String, t: &str| {
            let room = room.saturating_sub(out.len());
            if t.len() <= room {
                out.push_str(t);
            } else {
                let mut cut = room;
                while cut > 0 && !t.is_char_boundary(cut) {
                    cut -= 1;
                }
                out.push_str(&t[..cut]);
            }
        };
        while q.at < content.len() && out.len() < room {
            steps += 1;
            if steps.is_multiple_of(4096) {
                p.check()?;
            }
            // (each operand to its own budget: one string or array no
            // bigger than an object)
            q.left = OBJECT_BYTES;
            q.skip();
            let Some(&c) = content.get(q.at) else { break };
            let is_operator = c.is_ascii_alphabetic() || c == b'\'' || c == b'"' || c == b'*';
            if is_operator {
                let s = q.at;
                while q.at < content.len()
                    && (content[q.at].is_ascii_alphabetic()
                        || matches!(content[q.at], b'\'' | b'"' | b'*'))
                {
                    q.at += 1;
                }
                let op = &content[s..q.at];
                match op {
                    b"Tj" | b"'" | b"\"" => {
                        if matches!(op, b"'" | b"\"") {
                            push(&mut out, "\n");
                        }
                        if let Some(V::Str(s)) = operands.last() {
                            push(&mut out, &text_of(s));
                        }
                    }
                    b"TJ" => {
                        if let Some(V::Arr(a)) = operands.last() {
                            for v in a {
                                match v {
                                    V::Str(s) => push(&mut out, &text_of(s)),
                                    V::Num(n) if *n < -200.0 => push(&mut out, " "),
                                    _ => {}
                                }
                            }
                        }
                    }
                    b"T*" => push(&mut out, "\n"),
                    b"Td" | b"TD" => {
                        let ty = operands.last().and_then(V::num).unwrap_or(0.0);
                        push(&mut out, if ty.abs() > 0.1 { "\n" } else { " " });
                    }
                    b"ET" => push(&mut out, "\n"),
                    b"BI" => match find(content, b"EI", q.at) {
                        Some(e) => q.at = e + 2,
                        None => break,
                    },
                    _ => {}
                }
                operands.clear();
                continue;
            }
            match q.value(0) {
                Some(v) => {
                    if operands.len() < 64 {
                        operands.push(v);
                    }
                }
                None => q.at += 1,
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
        Ok(tidy)
    }

    /// Reads a PDF's details and its pages' text, within `p`'s budgets.
    pub fn read(b: &[u8], p: &Progress) -> Result<Doc, String> {
        let mut objs = objects(b, p)?;
        let mut st = Streams {
            b,
            cache: HashMap::new(),
            spent: 0,
        };
        unpack(&mut objs, &mut st, p)?;
        let mut info = Vec::new();
        if let Some(v) = b.get(5..8) {
            info.push(("version".into(), String::from_utf8_lossy(v).into_owned()));
        }
        // the trailer (or a cross-reference stream's dictionary)
        let trailer = find(b, b"trailer", b.len().saturating_sub(64 * 1024))
            .and_then(|t| {
                P {
                    b,
                    at: t + 7,
                    left: OBJECT_BYTES,
                    scan: SCAN,
                }
                .value(0)
            })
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
        // the pages, in order: the page tree from the catalogue (each node
        // once, the tree's visits bounded)
        let mut order: Vec<u32> = Vec::new();
        let root = trailer
            .as_ref()
            .and_then(|t| t.get("Root"))
            .and_then(|v| resolve(&objs, v))
            .and_then(|c| c.get("Pages"))
            .cloned();
        let mut stack: Vec<(V, u32)> = root.into_iter().map(|v| (v, 0)).collect();
        let mut seen = HashSet::new();
        let mut visits = 0usize;
        while let Some((node, depth)) = stack.pop() {
            visits += 1;
            if visits > MAX_TREE || order.len() >= MAX_PAGES {
                break;
            }
            if visits.is_multiple_of(1024) {
                p.check()?;
            }
            if depth > 32 {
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
                            // (a kid seen before is not pushed again)
                            if let V::Ref(r) = k
                                && seen.contains(r)
                            {
                                continue;
                            }
                            if stack.len() >= MAX_TREE {
                                break;
                            }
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
        // each content stream's text worked out once; all the text to a cap
        let mut texts: HashMap<u32, std::rc::Rc<String>> = HashMap::new();
        let mut total = 0usize;
        let mut pages = Vec::with_capacity(order.len());
        for k in order {
            p.check()?;
            let contents: Vec<u32> = match objs.get(&k).and_then(|o| o.dict.get("Contents")) {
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
                if total + text.len() >= DOC_TEXT || text.len() >= PAGE_TEXT {
                    break;
                }
                let t = match texts.get(c) {
                    Some(t) => t.clone(),
                    None => {
                        let t = match st.get(&objs, *c, p)? {
                            Some(data) => page_text(&data, PAGE_TEXT, p)?,
                            None => String::new(),
                        };
                        let t = std::rc::Rc::new(t);
                        texts.insert(*c, t.clone());
                        t
                    }
                };
                let room = PAGE_TEXT.min(DOC_TEXT - total).saturating_sub(text.len());
                let mut cut = t.len().min(room);
                while cut > 0 && !t.is_char_boundary(cut) {
                    cut -= 1;
                }
                text.push_str(&t[..cut]);
            }
            total += text.len();
            p.take(text.len())?;
            pages.push(text);
        }
        Ok(Doc { info, pages })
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
                if at.saturating_add(8) > end || p.check().is_err() {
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
                at = match at.checked_add(len) {
                    Some(n) => n,
                    None => break,
                };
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
    /// The most characters of an entry's name kept (the rest said by its
    /// length): a name of 64 KB of control bytes is no row of 262 140
    /// glyphs.
    pub const NAME_CHARS: usize = 240;
    /// The most bytes of names kept over a whole listing.
    pub const NAMES_BYTES: usize = 4 << 20;

    /// An entry's name as shown: control characters escaped, cut at
    /// [`NAME_CHARS`] with its length said; counted against the reading's
    /// budget (and the cancel heard).
    pub fn entry_name(raw: &[u8], total: &mut usize, p: &Progress) -> Result<String, String> {
        p.check()?;
        // (four bytes a character at most: no more is escaped than kept)
        let head = &raw[..raw.len().min(NAME_CHARS * 4)];
        let text = crate::preview::safe_text(head);
        let mut name: String = text.chars().take(NAME_CHARS).collect();
        if name.len() < text.len() || head.len() < raw.len() {
            name.push_str(&format!("… ({} bytes)", raw.len()));
        }
        *total += name.len();
        if *total > NAMES_BYTES {
            crate::ensure_catalogs();
            return Err(t!("view.archive.names"));
        }
        p.take(name.len() + 32)?;
        Ok(name)
    }

    pub fn read_list(
        src: &dyn Bytes,
        head: &[u8],
        size: Option<u64>,
        p: &Progress,
    ) -> Result<Listing, String> {
        crate::ensure_catalogs();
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
            let (e, more) = tar(&b, p)?;
            return Ok((
                e,
                vec![("format".into(), "TAR".into())],
                more.then(|| t!("view.archive.stops32")),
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
                    Some(t!("view.archive.inflate")),
                ));
            };
            if inner.get(257..262) == Some(b"ustar") {
                let (e, more) = tar(&inner, p)?;
                return Ok((
                    e,
                    vec![("format".into(), "TAR in gzip".into())],
                    more.then(|| t!("view.archive.stops64")),
                ));
            }
            return Ok((
                vec![(t!("view.archive.inside"), inner.len() as u64, false)],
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
            Some(t!("view.archive.not_listed", kind = kind)),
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
        let size = size.ok_or_else(|| t!("view.archive.size"))?;
        let tail_len = size.min(65_557);
        let tail = read(src, size - tail_len, tail_len, p)?;
        let Some(eocd) = tail.windows(4).rposition(|w| w == b"PK\x05\x06") else {
            return Ok((
                Vec::new(),
                vec![("format".into(), "ZIP".into())],
                Some(t!("view.archive.no_directory")),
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
            return Ok((Vec::new(), info, Some(t!("view.archive.outside"))));
        }
        let cd = read(src, cd_off, cd_size, p)?;
        let mut out = Vec::new();
        let mut at = 0usize;
        let mut names = 0usize;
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
            let dir = name.ends_with(b"/");
            let name = entry_name(name, &mut names, p)?;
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

    /// A tar's entries (whether the listing stopped short); the names
    /// counted, the cancel and the deadline heard entry by entry.
    #[allow(clippy::type_complexity)]
    pub fn tar(b: &[u8], p: &Progress) -> Result<(Vec<(String, u64, bool)>, bool), String> {
        let mut out = Vec::new();
        let mut at = 0usize;
        let mut long: Option<Vec<u8>> = None;
        let mut names = 0usize;
        while out.len() < MAX_ENTRIES {
            p.check()?;
            // (every header-made offset checked: a size near 2^64 ends it)
            let Some(h) = at.checked_add(512).and_then(|e| b.get(at..e)) else {
                break;
            };
            if h.iter().all(|&c| c == 0) {
                return Ok((out, false));
            }
            let size = octal(&h[124..136]);
            let kind = h[156];
            let trim = |x: &[u8]| -> Vec<u8> {
                let end = x.iter().position(|&c| c == 0).unwrap_or(x.len());
                x[..end].to_vec()
            };
            let mut name = trim(&h[..100]);
            if &h[257..262] == b"ustar" {
                let prefix = trim(&h[345..500]);
                if !prefix.is_empty() {
                    let mut full = prefix;
                    full.push(b'/');
                    full.extend_from_slice(&name);
                    name = full;
                }
            }
            let data = at + 512;
            let blocks = usize::try_from(size)
                .unwrap_or(usize::MAX)
                .div_ceil(512)
                .saturating_mul(512);
            if kind == b'L' {
                long = b
                    .get(data..data.saturating_add((size as usize).min(4096)))
                    .map(trim);
            } else if !matches!(kind, b'x' | b'g') {
                let name = long.take().unwrap_or(name);
                out.push((entry_name(&name, &mut names, p)?, size, kind == b'5'));
            }
            at = match data.checked_add(blocks) {
                Some(n) => n,
                None => break,
            };
        }
        let more = at.checked_add(512).is_some_and(|e| e <= b.len()) || out.len() >= MAX_ENTRIES;
        Ok((out, more))
    }
}

/// An SQLite database's tables, read page by page by hand (the file
/// format's B-trees: its schema from page 1, each table's first rows) -
/// every page checked, loops and depth bounded, nothing written.
pub mod sqlite {
    use super::{Bytes, Progress, Table, read};

    /// The most rows of a table shown, pages visited, bytes of one value,
    /// columns of a row and characters of a cell kept, tables listed.
    pub const MAX_ROWS: usize = 200;
    const MAX_PAGES: usize = 4000;
    const VALUE_MAX: usize = 64 * 1024;
    pub const MAX_COLUMNS: usize = 64;
    pub const CELL_CHARS: usize = 32;
    pub const MAX_TABLES: usize = 64;

    /// A row as read: its rowid, its record's values as text.
    type Row = (i64, Vec<String>);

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
                return Err(t!("view.db.page_outside", page = n));
            }
            self.visited += 1;
            if self.visited > MAX_PAGES {
                return Err(t!("view.db.too_many"));
            }
            let b = read(self.src, (n - 1) * self.page_size, self.page_size, self.p)?;
            if (b.len() as u64) < self.page_size {
                return Err(t!("view.db.cut"));
            }
            Ok(b)
        }

        /// A cell's whole payload: its local part and the overflow pages,
        /// at most VALUE_MAX * 4 (a chain that comes back to a page it
        /// went through ends there: an overflow page naming itself, or
        /// one before it, is read once).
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
                let mut chain = std::collections::HashSet::new();
                while next != 0
                    && (out.len() as u64) < total
                    && out.len() < VALUE_MAX * 4
                    && chain.len() < 256
                    && chain.insert(next)
                {
                    let o = self.page(next).ok()?;
                    next = u32::from_be_bytes(o.get(0..4)?.try_into().ok()?) as u64;
                    let take = ((total as usize) - out.len()).min(u as usize - 4);
                    out.extend_from_slice(o.get(4..4 + take)?);
                }
            }
            Some(out)
        }

        /// The rows of the table B-tree at `root` (rowid, its record as
        /// `parse` makes it), at most `max`. Each payload is parsed as it
        /// is read - only what is kept of it stays, counted against the
        /// budget ([`Progress::take`]): a cell's payload is up to a
        /// quarter of a megabyte, a page holds thousands of cells.
        fn rows(
            &mut self,
            root: u64,
            max: usize,
            parse: &dyn Fn(&[u8]) -> Vec<String>,
        ) -> Result<(Vec<Row>, bool), String> {
            let mut out = Vec::new();
            let mut stack = vec![(root, 0u32)];
            let mut seen = std::collections::HashSet::new();
            while let Some((n, depth)) = stack.pop() {
                if depth > 20 || !seen.insert(n) {
                    continue;
                }
                if self.p.check().is_err() {
                    return Ok((out, true));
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
                        if !seen.contains(&k) && stack.len() < MAX_PAGES {
                            stack.push((k, depth + 1));
                        }
                    }
                    continue;
                }
                // (a cell pointed at twice is one cell)
                let mut cells_seen = std::collections::HashSet::new();
                for c in 0..cells {
                    if out.len() >= max {
                        return Ok((out, true));
                    }
                    if self.p.check().is_err() {
                        return Ok((out, true));
                    }
                    let Some(p) = page.get(ptrs + 2 * c..ptrs + 2 * c + 2) else {
                        break;
                    };
                    let at = u16::from_be_bytes([p[0], p[1]]) as usize;
                    if !cells_seen.insert(at) {
                        continue;
                    }
                    let Some((len, a)) = varint(&page, at) else {
                        continue;
                    };
                    let Some((rowid, b)) = varint(&page, at + a) else {
                        continue;
                    };
                    if let Some(pl) = self.payload(&page, at + a + b, len) {
                        let v = parse(&pl);
                        drop(pl);
                        self.p
                            .take(v.iter().map(|c| c.len() + 24).sum::<usize>() + 32)?;
                        out.push((rowid as i64, v));
                    }
                }
            }
            Ok((out, false))
        }
    }

    /// A record's values as text (a cell to [`CELL_CHARS`]).
    fn record(b: &[u8]) -> Vec<String> {
        record_with(b, CELL_CHARS)
    }

    /// A record's values as text, a cell to `chars` characters.
    fn record_with(b: &[u8], chars: usize) -> Vec<String> {
        let mut out = Vec::new();
        let Some((hlen, n)) = varint(b, 0) else {
            return out;
        };
        let hlen = hlen as usize;
        let mut types = Vec::new();
        let mut at = n;
        while at < hlen.min(b.len()) && types.len() < MAX_COLUMNS {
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
                    let Some(x) = b.get(d..d.saturating_add(len)) else {
                        break;
                    };
                    let mut v: i64 = if x[0] & 0x80 != 0 { -1 } else { 0 };
                    for &c in x {
                        v = (v << 8) | c as i64;
                    }
                    (len, v.to_string())
                }
                7 => {
                    let Some(x) = b.get(d..d.saturating_add(8)) else {
                        break;
                    };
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
                    let x = b.get(d..d.saturating_add(len).min(b.len())).unwrap_or(&[]);
                    let s = crate::preview::safe_text(&x[..x.len().min(chars * 4)]);
                    let s: String = s.chars().take(chars).collect();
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
        crate::ensure_catalogs();
        let h = read(src, 0, 100, p)?;
        if h.len() < 100 || &h[..16] != b"SQLite format 3\0" {
            return Err(t!("view.db.not_sqlite"));
        }
        let ps = u16::from_be_bytes([h[16], h[17]]) as u64;
        let page_size = if ps == 1 { 65536 } else { ps };
        if !(512..=65536).contains(&page_size) || !page_size.is_power_of_two() {
            return Err(t!("view.db.page_size"));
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
        let (schema, _) = db.rows(1, 2000, &|b| {
            // (only a table's entry is kept: its five values)
            let v = record_with(b, 8192);
            if v.first().map(String::as_str) == Some("table") {
                v.into_iter().take(5).collect()
            } else {
                Vec::new()
            }
        })?;
        let mut tables = Vec::new();
        let mut roots = std::collections::HashSet::new();
        for (_, v) in schema {
            p.check()?;
            if v.first().map(String::as_str) != Some("table") || v.len() < 5 {
                continue;
            }
            let name: String = v[1].chars().take(200).collect();
            if name.starts_with("sqlite_") {
                continue;
            }
            let root: u64 = v[3].parse().unwrap_or(0);
            // (one table a root page: a schema that names one twice is
            // shown once)
            if !roots.insert(root) {
                continue;
            }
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
                let (rows, more) = db.rows(root, MAX_ROWS, &record)?;
                t.more = more;
                let ipk = rowid_column(&t.sql);
                for (id, mut v) in rows {
                    if let Some(k) = ipk
                        && v.get(k).map(String::as_str) == Some("NULL")
                    {
                        v[k] = id.to_string();
                    }
                    t.rows
                        .push(std::iter::once(id.to_string()).chain(v).collect());
                }
                t.columns.truncate(MAX_COLUMNS + 1);
            }
            tables.push(t);
            if tables.len() >= MAX_TABLES {
                info.push(("note".into(), format!("the first {MAX_TABLES} tables")));
                break;
            }
        }
        info.push(("tables".into(), tables.len().to_string()));
        Ok((tables, info))
    }
}

/// The readers in a process of their own (Linux): the program started
/// again as `--viewer-child`, its address space and its processor time
/// limited (`setrlimit`), the file handed over (a local file by its
/// path; a remote one's bytes, read here to [`MAX_FILE`]), the view
/// handed back. A file that would take more memory or time than allowed
/// ends that process, never this one: the panel says the file cannot be
/// shown. Text, hex and empty files - nothing to parse - are read here.
pub mod child {
    use super::*;
    use std::io::{Read, Write};
    use std::path::Path;
    use std::process::{Command, Stdio};

    /// The flag the program is started with to be the readers' process.
    pub const FLAG: &str = "--viewer-child";
    /// What the readers' process may take: address space, processor time.
    pub const MEMORY: u64 = 1536 << 20;
    pub const CPU_SECONDS: u64 = 12;
    /// The most its answer may be (a picture's pixels and the rest).
    const ANSWER_MAX: usize = 256 << 20;

    static PROGRAM: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

    /// The readers run in processes of their own, started from `exe`
    /// (the program itself; set once, by `main`, and by tests).
    pub fn isolate_with(exe: PathBuf) {
        if cfg!(target_os = "linux") {
            let _ = PROGRAM.set(exe);
        }
    }

    pub(super) fn program() -> Option<PathBuf> {
        PROGRAM.get().cloned()
    }

    #[derive(serde::Serialize, serde::Deserialize)]
    struct Ask {
        name: String,
        /// A local file's path (its bytes, base64 of them where no UTF-8).
        path: Option<Vec<u8>>,
        size: Option<u64>,
        place: String,
        /// The window's language now ([`crate::i18n::lang`]): what the
        /// readers say is in it.
        lang: String,
    }

    #[derive(serde::Serialize, serde::Deserialize)]
    enum WireBody {
        Image {
            w: usize,
            h: usize,
            size: [u32; 2],
            mean: [u8; 3],
        },
        Text {
            lines: Vec<String>,
            more: Option<u64>,
        },
        Pdf {
            pages: Vec<Vec<String>>,
        },
        Audio {
            wave: Vec<(f32, f32)>,
        },
        Video,
        Archive {
            entries: Vec<(String, u64, bool)>,
        },
        Sqlite {
            tables: Vec<Table>,
        },
        Hex(Vec<String>),
        Empty,
    }

    #[derive(serde::Serialize, serde::Deserialize)]
    struct Answer {
        view: Result<(ViewKind, Info, Option<String>, WireBody), String>,
    }

    /// The readers' process: reads its question, sets its limits, reads
    /// the file, answers - then ends.
    pub fn main() -> ! {
        #[cfg(target_os = "linux")]
        {
            let limit = |what, n: u64| {
                let r = libc::rlimit {
                    rlim_cur: n as libc::rlim_t,
                    rlim_max: n as libc::rlim_t,
                };
                // SAFETY: a plain call with a filled struct
                unsafe { libc::setrlimit(what, &r) };
            };
            limit(libc::RLIMIT_AS, MEMORY);
            limit(libc::RLIMIT_CPU, CPU_SECONDS);
            // (it writes no file)
            limit(libc::RLIMIT_FSIZE, 0);
        }
        // (the words, loaded here as the program does at its start: this
        // process has no window; the question names the language)
        crate::i18n::init(crate::CATALOGS, None);
        let mut input = Vec::new();
        let _ = std::io::stdin()
            .take(MAX_FILE + (1 << 20))
            .read_to_end(&mut input);
        let nl = input
            .iter()
            .position(|&c| c == b'\n')
            .unwrap_or(input.len());
        let answer = match serde_json::from_slice::<Ask>(&input[..nl]) {
            Err(e) => Answer {
                view: Err(format!("the question could not be read: {e}")),
            },
            Ok(ask) => {
                if let Some(lang) = crate::i18n::Lang::from_tag(&ask.lang) {
                    crate::i18n::set_lang(lang);
                }
                let bytes = input.get(nl + 1..).unwrap_or(&[]).to_vec();
                drop(input);
                let src: Result<Box<dyn Bytes>, String> = match &ask.path {
                    Some(p) => {
                        let path = crate::tree::os_from_bytes(p);
                        LocalFile::at(PathBuf::from(path), ask.size)
                            .map(|f| Box::new(f) as Box<dyn Bytes>)
                    }
                    None => Ok(Box::new(MemFile(bytes, ask.place.clone()))),
                };
                let view = src.and_then(|src| open_here(&*src, &ask.name, &Progress::default()));
                Answer {
                    view: view.map(|v| (v.kind, v.info, v.note, wire(v.body))),
                }
            }
        };
        let mut out = std::io::stdout().lock();
        let _ = serde_json::to_writer(&mut out, &answer);
        let _ = out.write_all(b"\n");
        if let Ok((_, _, _, WireBody::Image { .. })) = &answer.view {
            let _ = out.write_all(&IMAGE.with(|i| std::mem::take(&mut *i.borrow_mut())));
        }
        let _ = out.flush();
        std::process::exit(0)
    }

    thread_local! {
        static IMAGE: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    fn wire(b: Body) -> WireBody {
        match b {
            Body::Image { image, size, mean } => {
                let [w, h] = image.size;
                let mut raw = Vec::with_capacity(w * h * 4);
                for p in &image.pixels {
                    raw.extend_from_slice(&p.to_srgba_unmultiplied());
                }
                IMAGE.with(|i| *i.borrow_mut() = raw);
                WireBody::Image { w, h, size, mean }
            }
            Body::Text { lines, more } => WireBody::Text { lines, more },
            Body::Pdf { pages } => WireBody::Pdf { pages },
            Body::Audio { wave } => WireBody::Audio { wave },
            Body::Video => WireBody::Video,
            Body::Archive { entries } => WireBody::Archive { entries },
            Body::Sqlite { tables } => WireBody::Sqlite { tables },
            Body::Hex(h) => WireBody::Hex(h),
            Body::Empty => WireBody::Empty,
        }
    }

    /// [`super::open`] through a readers' process started from `exe`.
    pub fn open(exe: &Path, src: &dyn Bytes, name: &str, p: &Progress) -> Result<View, String> {
        // (the kind first, here: text has nothing to parse)
        let head = read(src, 0, 4096, p)?;
        let kind = sniff(&head, name);
        if matches!(
            kind,
            ViewKind::Text | ViewKind::Markdown | ViewKind::Code | ViewKind::Hex | ViewKind::Empty
        ) {
            // (as that kind: the file is not sniffed again here)
            return open_as(src, name, kind, p);
        }
        let ask = Ask {
            name: name.to_string(),
            path: src
                .local_path()
                .map(|p| crate::tree::os_to_bytes(p.as_os_str())),
            size: src.size(),
            place: src.place(),
            lang: crate::i18n::lang().code().to_string(),
        };
        // a remote file's bytes, read here (the readers' process has no
        // connection of its own)
        let bytes = if ask.path.is_none() {
            let n = src.size().unwrap_or(MAX_FILE).min(MAX_FILE);
            read(src, 0, n, p)?
        } else {
            Vec::new()
        };
        let mut question = serde_json::to_vec(&ask).map_err(|e| e.to_string())?;
        question.push(b'\n');
        let mut command = Command::new(exe);
        // (none of this window's own variables: the GPU it asked for, its
        // marks for the copies it starts as itself)
        crate::offload::for_the_user(&mut command);
        let mut proc_ = command
            .arg(FLAG)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| t!("view.readers.no_start", error = e.to_string()))?;
        let mut stdin = proc_
            .stdin
            .take()
            .ok_or_else(|| t!("view.readers.no_pipe_to"))?;
        let writer = std::thread::spawn(move || {
            let _ = stdin.write_all(&question);
            let _ = stdin.write_all(&bytes);
        });
        let mut stdout = proc_
            .stdout
            .take()
            .ok_or_else(|| t!("view.readers.no_pipe_from"))?;
        let reader = std::thread::spawn(move || {
            let mut out = Vec::new();
            let _ = (&mut stdout).take(ANSWER_MAX as u64).read_to_end(&mut out);
            out
        });
        // waits: a cancel, or past its time, ends it
        let deadline = std::time::Instant::now() + PARSE_TIME + Duration::from_secs(5);
        let status = loop {
            match proc_.try_wait() {
                Ok(Some(st)) => break Some(st),
                Ok(None) => {}
                Err(_) => break None,
            }
            if p.cancel.load(Ordering::Relaxed) || std::time::Instant::now() > deadline {
                let _ = proc_.kill();
                let _ = proc_.wait();
                let _ = writer.join();
                let _ = reader.join();
                return Err(if p.cancel.load(Ordering::Relaxed) {
                    cancelled_words()
                } else {
                    t!("view.too_long")
                });
            }
            std::thread::sleep(Duration::from_millis(15));
        };
        let _ = writer.join();
        let out = reader.join().unwrap_or_default();
        if !status.is_some_and(|s| s.success()) {
            return Err(t!("view.over_limit"));
        }
        let nl = out
            .iter()
            .position(|&c| c == b'\n')
            .ok_or_else(|| t!("view.readers.no_answer"))?;
        let answer: Answer = serde_json::from_slice(&out[..nl])
            .map_err(|e| t!("view.readers.bad_answer", error = e.to_string()))?;
        let (kind, info, note, body) = answer.view?;
        let body = match body {
            WireBody::Image { w, h, size, mean } => {
                let raw = out
                    .get(nl + 1..nl + 1 + w * h * 4)
                    .ok_or_else(|| t!("view.readers.cut"))?;
                Body::Image {
                    image: Arc::new(egui::ColorImage::from_rgba_unmultiplied([w, h], raw)),
                    size,
                    mean,
                }
            }
            WireBody::Text { lines, more } => Body::Text { lines, more },
            WireBody::Pdf { pages } => Body::Pdf { pages },
            WireBody::Audio { wave } => Body::Audio { wave },
            WireBody::Video => Body::Video,
            WireBody::Archive { entries } => Body::Archive { entries },
            WireBody::Sqlite { tables } => Body::Sqlite { tables },
            WireBody::Hex(h) => Body::Hex(h),
            WireBody::Empty => Body::Empty,
        };
        Ok(View {
            kind,
            info,
            body,
            note,
        })
    }
}
