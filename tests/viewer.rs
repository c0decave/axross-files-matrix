//! The viewer's opener rule, as axross's: what a file is is decided by its
//! content (the magic numbers), not its name - and the same for a local
//! file and a remote one read through the MCP server. Every kind x {local,
//! remote}: the same viewer, the same body; files named as something
//! else; damaged and hostile files read to a bound.

mod support;

use axross_files_matrix::mcp::PathArg;
use axross_files_matrix::samples;
use axross_files_matrix::viewer::{self, Body, Bytes, LocalFile, Progress, RemoteFile, ViewKind};
use std::sync::Arc;
use support::Scratch;

/// The cases: a name, its bytes, the viewer it must get.
fn cases() -> Vec<(&'static str, Vec<u8>, ViewKind)> {
    let page = |k: usize| vec![format!("Page {k} of the sample"), "second line".to_string()];
    let inner = samples::tar(&[("a.txt", b"alpha"), ("dir/b.txt", b"beta")]);
    vec![
        ("photo.png", samples::png(64, 48, 1), ViewKind::Image),
        ("photo.jpg", samples::jpeg(64, 48, 2), ViewKind::Image),
        // (named as text, but a picture: the content decides)
        ("notes.txt", samples::png(32, 32, 3), ViewKind::Image),
        (
            "readme.txt",
            b"plain text\nsecond line\n".to_vec(),
            ViewKind::Text,
        ),
        // (named as a picture, but text)
        (
            "fake.png",
            b"just some text, not a picture\n".to_vec(),
            ViewKind::Text,
        ),
        (
            "guide.md",
            samples::markdown("The guide"),
            ViewKind::Markdown,
        ),
        (
            "main.rs",
            b"fn main() {\n    println!(\"hi\");\n}\n".to_vec(),
            ViewKind::Code,
        ),
        (
            "paper.pdf",
            samples::pdf("A sample paper", &[page(1), page(2), page(3)]),
            ViewKind::Pdf,
        ),
        (
            "paper.bin",
            samples::pdf("Misnamed", &[page(1)]),
            ViewKind::Pdf,
        ),
        ("tone.wav", samples::wav(1.5), ViewKind::Audio),
        (
            "song.mp3",
            samples::mp3("A Song", "The Band"),
            ViewKind::Audio,
        ),
        ("track.flac", samples::flac(200), ViewKind::Audio),
        ("clip.mp4", samples::mp4(95, 1920, 1080), ViewKind::Video),
        ("clip.dat", samples::mp4(10, 640, 480), ViewKind::Video),
        (
            "bundle.zip",
            samples::zip(&[("one.txt", b"1"), ("two/three.txt", b"33")]),
            ViewKind::Archive,
        ),
        ("backup.tar", inner.clone(), ViewKind::Archive),
        ("backup.tar.gz", samples::gzip(&inner), ViewKind::Archive),
        (
            "data.sqlite",
            samples::sqlite("notes", &[("first", 10), ("second", 20)]),
            ViewKind::Sqlite,
        ),
        (
            "data.db.txt",
            samples::sqlite("notes", &[("only", 1)]),
            ViewKind::Sqlite,
        ),
        (
            "blob.bin",
            (0u8..=255).cycle().take(5000).collect(),
            ViewKind::Hex,
        ),
        ("empty.txt", Vec::new(), ViewKind::Empty),
    ]
}

/// What the body says, in a few words that must be the same both ways.
fn summary(b: &Body) -> String {
    match b {
        Body::Image { size, .. } => format!("image {}x{}", size[0], size[1]),
        Body::Text { lines, .. } => format!("text {} {:?}", lines.len(), lines.first()),
        Body::Pdf { pages } => format!(
            "pdf {} {:?}",
            pages.len(),
            pages.first().and_then(|p| p.first())
        ),
        Body::Audio { wave } => format!("audio {}", wave.len()),
        Body::Video => "video".into(),
        Body::Archive { entries } => format!("archive {entries:?}"),
        Body::Sqlite { tables } => format!(
            "sqlite {:?}",
            tables
                .iter()
                .map(|t| (t.name.clone(), t.columns.clone(), t.rows.clone()))
                .collect::<Vec<_>>()
        ),
        Body::Hex(h) => format!("hex {}", h.len()),
        Body::Empty => "empty".into(),
    }
}

#[test]
fn every_kind_opens_the_same_local_and_remote() {
    axross_files_matrix::ensure_catalogs();
    let s = Scratch::new("viewer-matrix");
    let cases = cases();
    let client = axross_files_matrix::memserve::serve(
        cases
            .iter()
            .map(|(n, b, _)| (format!("/srv/{n}"), b.clone()))
            .collect(),
    )
    .expect("the server");
    for (name, bytes, want) in &cases {
        let path = s.0.join(name);
        std::fs::write(&path, bytes).unwrap();
        let local = LocalFile::new(path).unwrap();
        let remote = RemoteFile::new(
            client.clone(),
            "sftp-1".into(),
            PathArg::Text(format!("/srv/{name}")),
            Some(bytes.len() as u64),
            "sftp-1".into(),
        );
        let p = Progress::default();
        let a = viewer::open(&local, name, &p).unwrap_or_else(|e| panic!("{name} local: {e}"));
        let b = viewer::open(&remote, name, &p).unwrap_or_else(|e| panic!("{name} remote: {e}"));
        assert_eq!(a.kind, *want, "{name} local");
        assert_eq!(b.kind, *want, "{name} remote");
        assert_eq!(summary(&a.body), summary(&b.body), "{name}");
        // the details too (but where it is)
        let strip = |v: &viewer::View| -> Vec<(String, String)> {
            v.info
                .iter()
                .filter(|(k, _)| k != "from")
                .cloned()
                .collect()
        };
        assert_eq!(strip(&a), strip(&b), "{name}");
    }
}

#[test]
fn what_each_viewer_shows() {
    axross_files_matrix::ensure_catalogs();
    let p = Progress::default();
    let open = |name: &str, bytes: Vec<u8>| {
        viewer::open(&viewer::MemFile(bytes, "test".into()), name, &p).unwrap()
    };
    let info = |v: &viewer::View, k: &str| {
        v.info
            .iter()
            .find(|(a, _)| a == k)
            .map(|(_, b)| b.clone())
            .unwrap_or_default()
    };
    // a picture: its pixels
    let v = open("a.png", samples::png(64, 48, 1));
    assert!(matches!(v.body, Body::Image { size: [64, 48], .. }));
    // a PDF: its pages' text and its title
    let v = open(
        "a.pdf",
        samples::pdf(
            "Quarterly (report)",
            &[vec!["Hello PDF world".into()], vec!["Page two".into()]],
        ),
    );
    let Body::Pdf { pages } = &v.body else {
        panic!()
    };
    assert_eq!(pages.len(), 2);
    assert!(pages[0].join("\n").contains("Hello PDF world"), "{pages:?}");
    assert!(pages[1].join("\n").contains("Page two"));
    assert_eq!(info(&v, "title"), "Quarterly (report)");
    assert!(v.note.as_deref().unwrap_or("").contains("axross"));
    // a sound: its length and its waveform
    let v = open("t.wav", samples::wav(1.5));
    assert_eq!(info(&v, "length"), "0:01.5");
    let Body::Audio { wave } = &v.body else {
        panic!()
    };
    assert!(wave.len() >= 100 && wave.iter().any(|(_, hi)| *hi > 0.5));
    let v = open("s.mp3", samples::mp3("A Song", "The Band"));
    assert_eq!(info(&v, "title"), "A Song");
    assert_eq!(info(&v, "artist"), "The Band");
    let v = open("t.flac", samples::flac(200));
    assert_eq!(info(&v, "length"), "3:20.0");
    // a video: its length and picture
    let v = open("c.mp4", samples::mp4(95, 1920, 1080));
    assert_eq!(info(&v, "length"), "1:35.0");
    assert_eq!(info(&v, "picture"), "1920 x 1080");
    // archives: their entries
    let v = open(
        "z.zip",
        samples::zip(&[("one.txt", b"1"), ("two/three.txt", b"33")]),
    );
    let Body::Archive { entries } = &v.body else {
        panic!()
    };
    assert_eq!(entries[1], ("two/three.txt".to_string(), 2, false));
    let inner = samples::tar(&[("a.txt", b"alpha"), ("dir/b.txt", b"beta")]);
    let v = open("t.tgz", samples::gzip(&inner));
    let Body::Archive { entries } = &v.body else {
        panic!()
    };
    assert_eq!(entries.len(), 2, "{entries:?}");
    // SQLite: its table, its columns, its rows
    let v = open(
        "d.db",
        samples::sqlite("notes", &[("first", 10), ("second", 20)]),
    );
    let Body::Sqlite { tables } = &v.body else {
        panic!()
    };
    assert_eq!(tables[0].name, "notes");
    assert_eq!(tables[0].columns, ["rowid", "id", "title", "size"]);
    assert_eq!(tables[0].rows[1], ["2", "2", "second", "20"]);
    // Markdown and text: their lines
    let v = open("g.md", samples::markdown("Guide"));
    let Body::Text { lines, more } = &v.body else {
        panic!()
    };
    assert_eq!(lines[0], "# Guide");
    assert!(more.is_none());
}

#[test]
fn hostile_files_are_read_to_a_bound() {
    axross_files_matrix::ensure_catalogs();
    let p = Progress::default();
    let open =
        |name: &str, bytes: Vec<u8>| viewer::open(&viewer::MemFile(bytes, "test".into()), name, &p);
    let t = std::time::Instant::now();
    // a picture that says it is huge: refused before anything is allocated
    let mut bomb = samples::png(16, 16, 1);
    // (IHDR's width and height: 60000 x 60000)
    bomb[16..20].copy_from_slice(&60000u32.to_be_bytes());
    bomb[20..24].copy_from_slice(&60000u32.to_be_bytes());
    let v = open("bomb.png", bomb).unwrap();
    assert!(!matches!(v.body, Body::Image { .. }));
    // a text of one line of 3 MB: cut, in windows
    let line = vec![b'x'; 3 << 20];
    let v = open("one.txt", line).unwrap();
    let Body::Text { lines, more } = &v.body else {
        panic!()
    };
    assert!(lines[0].ends_with("(the line goes on)"));
    assert!(more.is_some());
    // a deflate bomb in a PDF stream and in a gzip: stopped at the limit
    let zeros = vec![0u8; 80 << 20];
    let z = miniz_oxide::deflate::compress_to_vec_zlib(&zeros, 9);
    let mut pdf =
        b"%PDF-1.4\n1 0 obj\n<< /Type /Page /Contents 2 0 R >>\nendobj\n2 0 obj\n".to_vec();
    pdf.extend_from_slice(
        format!("<< /Length {} /Filter /FlateDecode >>\nstream\n", z.len()).as_bytes(),
    );
    pdf.extend_from_slice(&z);
    pdf.extend_from_slice(b"\nendstream\nendobj\n");
    let v = open("bomb.pdf", pdf).unwrap();
    assert!(matches!(v.body, Body::Pdf { .. }));
    let v = open("bomb.gz", samples::gzip(&zeros)).unwrap();
    assert!(matches!(v.body, Body::Archive { .. }));
    // damaged files: every cut of a PDF, a ZIP, an SQLite database, a WAV
    // and an MP4 opens or says no - never panics, never hangs
    for (name, whole) in [
        ("p.pdf", samples::pdf("x", &[vec!["text".into()]])),
        ("z.zip", samples::zip(&[("a", b"aa")])),
        ("d.db", samples::sqlite("t", &[("x", 1)])),
        ("w.wav", samples::wav(0.1)),
        ("m.mp4", samples::mp4(1, 2, 2)),
    ] {
        for cut in (0..whole.len()).step_by((whole.len() / 97).max(1)) {
            let _ = open(name, whole[..cut].to_vec());
        }
        // and flipped bytes
        for k in (0..whole.len()).step_by((whole.len() / 61).max(1)) {
            let mut b = whole.clone();
            b[k] ^= 0xa5;
            let _ = open(name, b);
        }
    }
    // an SQLite whose page points at itself: no loop
    let mut db = samples::sqlite("t", &[("x", 1)]);
    // (page 2 made an interior page whose right child is page 2)
    db[4096] = 0x05;
    db[4096 + 8..4096 + 12].copy_from_slice(&2u32.to_be_bytes());
    let _ = open("loop.db", db);
    assert!(
        t.elapsed() < std::time::Duration::from_secs(60),
        "{:?}",
        t.elapsed()
    );
}

#[test]
fn a_dead_server_is_said_never_waited_for() {
    axross_files_matrix::ensure_catalogs();
    // a remote read that fails (no such file): an error, not a hang
    let client = axross_files_matrix::memserve::serve(Vec::new()).unwrap();
    let remote = RemoteFile::new(
        Arc::clone(&client),
        "sftp-1".into(),
        PathArg::Text("/gone".into()),
        Some(10),
        "sftp-1".into(),
    );
    let e = viewer::open(&remote, "gone.txt", &Progress::default());
    assert!(e.is_err());
    // cancelled: stops between windows
    let big = viewer::MemFile(vec![b'a'; 30 << 20], "test".into());
    let p = Progress::default();
    p.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(viewer::open(&big, "big.txt", &p).is_err());
    let _ = big.size();
}

#[test]
fn the_samples_can_be_written_out() {
    axross_files_matrix::ensure_catalogs();
    // (AFM_SAMPLES=DIR writes every case there: to check them with other
    // programs - sqlite3, a PDF reader, a player)
    let Some(dir) = std::env::var_os("AFM_SAMPLES") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (name, bytes, _) in cases() {
        std::fs::write(dir.join(name), bytes).unwrap();
    }
}

#[test]
fn a_file_given_is_opened() {
    axross_files_matrix::ensure_catalogs();
    // (AFM_VIEW=FILE: what the viewer makes of a real file - a check by
    // hand against databases, PDFs and sounds made by other programs)
    let Some(path) = std::env::var_os("AFM_VIEW") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    let v = viewer::open(&LocalFile::new(path).unwrap(), &name, &Progress::default()).unwrap();
    eprintln!("{:?} {:?} {:?}", v.kind, v.info, v.note);
    eprintln!(
        "{}",
        summary(&v.body).chars().take(3000).collect::<String>()
    );
}

#[test]
fn a_server_that_hands_out_a_byte_at_a_time_is_given_up_on() {
    axross_files_matrix::ensure_catalogs();
    // a server that answers every read with one byte, saying there is
    // more: the reading gives up after a few such answers (no million
    // round trips), and a cancel is heard between any two of them
    use axross_files_matrix::memserve::{Mode, serve_as};
    let text = b"line\n".repeat(20_000);
    let client = serve_as(vec![("/slow.txt".into(), text.clone())], Mode::OneByte).unwrap();
    let remote = RemoteFile::new(
        Arc::clone(&client),
        "sftp-1".into(),
        PathArg::Text("/slow.txt".into()),
        Some(text.len() as u64),
        "sftp-1".into(),
    );
    let t = std::time::Instant::now();
    let e = remote.read_at(0, 64 << 10).unwrap_err();
    assert!(e.contains("too little"), "{e}");
    assert!(t.elapsed() < std::time::Duration::from_secs(10));
    let e = viewer::open(&remote, "slow.txt", &Progress::default()).unwrap_err();
    assert!(e.contains("too little"), "{e}");
    // cancelled while it reads: stops at once
    let remote = RemoteFile::new(
        Arc::clone(&client),
        "sftp-1".into(),
        PathArg::Text("/slow.txt".into()),
        Some(text.len() as u64),
        "sftp-1".into(),
    );
    remote
        .cancel
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert_eq!(remote.read_at(0, 100).unwrap_err(), "cancelled");
}

#[test]
fn an_axross_that_ignores_the_offset_is_named() {
    axross_files_matrix::ensure_catalogs();
    // axross before 0.15.177 reads from the start whatever the offset: the
    // second window would be the first again - said, not shown as content
    use axross_files_matrix::memserve::{Mode, serve_as};
    let mut text = Vec::new();
    for i in 0..60_000 {
        text.extend_from_slice(format!("line {i}\n").as_bytes());
    }
    let client = serve_as(vec![("/old.txt".into(), text.clone())], Mode::IgnoreOffset).unwrap();
    let remote = RemoteFile::new(
        Arc::clone(&client),
        "sftp-1".into(),
        PathArg::Text("/old.txt".into()),
        Some(text.len() as u64),
        "sftp-1".into(),
    );
    // (the first window: as it is)
    assert_eq!(remote.read_at(0, 100).unwrap(), text[..100].to_vec());
    let e = remote.read_at(1000, 100).unwrap_err();
    assert!(e.contains("update axross"), "{e}");
    // a normal server: the same window read right
    let client =
        axross_files_matrix::memserve::serve(vec![("/old.txt".into(), text.clone())]).unwrap();
    let remote = RemoteFile::new(
        client,
        "sftp-1".into(),
        PathArg::Text("/old.txt".into()),
        Some(text.len() as u64),
        "sftp-1".into(),
    );
    assert_eq!(
        remote.read_at(1000, 100).unwrap(),
        text[1000..1100].to_vec()
    );
}

#[test]
fn a_fifo_or_a_device_is_never_opened_and_the_size_is_not_asked_on_the_ui_thread() {
    axross_files_matrix::ensure_catalogs();
    // the check and the open are one (O_NOFOLLOW | O_NONBLOCK, then
    // fstat): a fifo swapped in after the walk never blocks the reading;
    // LocalFile::at asks nothing of the disk
    #[cfg(unix)]
    {
        let s = Scratch::new("viewer-fifo");
        let fifo = s.0.join("pipe.txt");
        let c = std::ffi::CString::new(fifo.as_os_str().as_encoded_bytes()).unwrap();
        // SAFETY: a valid C string; mkfifo only creates the node
        assert_eq!(unsafe { libc::mkfifo(c.as_ptr(), 0o600) }, 0);
        let t = std::time::Instant::now();
        assert!(axross_files_matrix::preview::open_regular(&fifo).is_err());
        let f = LocalFile::at(fifo.clone(), Some(10)).unwrap();
        assert!(f.read_at(0, 10).is_err());
        assert!(viewer::open(&f, "pipe.txt", &Progress::default()).is_err());
        assert!(LocalFile::new(fifo.clone()).is_err());
        assert!(
            axross_files_matrix::preview::open_regular(std::path::Path::new("/dev/null")).is_err()
        );
        // a link is not followed
        let real = s.0.join("real.txt");
        std::fs::write(&real, "x").unwrap();
        let link = s.0.join("link.txt");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        assert!(axross_files_matrix::preview::open_regular(&link).is_err());
        assert!(axross_files_matrix::preview::open_regular(&real).is_ok());
        assert!(t.elapsed() < std::time::Duration::from_secs(2));
        // (a path that is not there: no IO until it is read)
        let gone = LocalFile::at(s.0.join("not-there"), Some(5)).unwrap();
        assert_eq!(gone.size(), Some(5));
        assert!(gone.read_at(0, 5).is_err());
    }
}

#[test]
fn the_demos_archives_open() {
    axross_files_matrix::ensure_catalogs();
    // the demo's files come from its own server, their sizes not known
    // from a walk: asked of it, and the ZIP's end found (they said "its
    // size is not known")
    let client = axross_files_matrix::demo_mcp::start(7, 0.1, 1_790_000_000).unwrap();
    for name in [
        "photos.zip",
        "backup.tar.gz",
        "notes.pdf",
        "library.sqlite",
        "song.mp3",
    ] {
        let remote = RemoteFile::new(
            Arc::clone(&client),
            "profile:web-01".into(),
            PathArg::Text(format!("/home/demo/{name}")),
            None,
            "web-01".into(),
        );
        let v = viewer::open(&remote, name, &Progress::default())
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(
            v.note.is_none() || !v.note.as_ref().unwrap().contains("not known"),
            "{name}"
        );
        eprintln!("demo {name}: {:?}", v.kind);
        if name.ends_with(".zip") || name.ends_with(".tar.gz") {
            assert_eq!(v.kind, ViewKind::Archive, "{name}");
        }
    }
}

/// A UTF-16 or UTF-32 text over a megabyte (with its mark, or none): the
/// second window is read as the first - cut at a whole unit's newline,
/// in the file's own encoding (review 8: it came garbled, cut at a byte).
#[test]
fn a_wide_text_reads_the_same_past_its_first_window() {
    axross_files_matrix::ensure_catalogs();
    let line = "abc 上海 def ünï";
    for (what, mark, enc) in [
        (
            "UTF-16LE",
            &[0xff, 0xfe][..],
            (|u: u16| u.to_le_bytes().to_vec()) as fn(u16) -> Vec<u8>,
        ),
        (
            "UTF-16BE",
            &[0xfe, 0xff][..],
            (|u: u16| u.to_be_bytes().to_vec()) as fn(u16) -> Vec<u8>,
        ),
    ] {
        let mut b = mark.to_vec();
        while b.len() < (1 << 20) + 4096 {
            for u in format!("{line}\n").encode_utf16() {
                b.extend(enc(u));
            }
        }
        let src = viewer::MemFile(b, "t".into());
        let p = Progress::default();
        let (l1, more) = viewer::text_window(&src, 0, &p).unwrap();
        assert!(l1.iter().all(|l| l == line), "{what}: window 1");
        let (l2, _) = viewer::text_window(&src, more.expect("a second window"), &p).unwrap();
        assert!(
            l2.len() > 100 && l2.iter().all(|l| l == line),
            "{what}: window 2 garbled: {:?}",
            &l2[..l2.len().min(3)]
        );
    }
    // UTF-32 with its mark; UTF-16LE with none (ASCII: every other byte 0)
    let mut b = vec![0xff, 0xfe, 0, 0];
    while b.len() < (1 << 20) + 4096 {
        for c in format!("{line}\n").chars() {
            b.extend((c as u32).to_le_bytes());
        }
    }
    let src = viewer::MemFile(b, "t".into());
    let p = Progress::default();
    let (_, more) = viewer::text_window(&src, 0, &p).unwrap();
    let (l2, _) = viewer::text_window(&src, more.unwrap(), &p).unwrap();
    assert!(l2.iter().all(|l| l == line), "UTF-32: {:?}", &l2[..3]);
    let mut b = Vec::new();
    while b.len() < (1 << 20) + 4096 {
        for u in "plain words, line by line\n".encode_utf16() {
            b.extend(u.to_le_bytes());
        }
    }
    let src = viewer::MemFile(b, "t".into());
    let (_, more) = viewer::text_window(&src, 0, &p).unwrap();
    let (l2, _) = viewer::text_window(&src, more.unwrap(), &p).unwrap();
    assert!(
        l2.iter().all(|l| l == "plain words, line by line"),
        "UTF-16 without a mark: {:?}",
        &l2[..3]
    );
}

/// What a file says of itself - a PDF's title and its pages' text, an
/// MP3's tags - is shown with its control and bidirectional characters as
/// escapes (review 8: a title "U+202E txt.exe" reached the panel raw).
#[test]
fn a_file_s_own_words_are_shown_as_safe_text() {
    axross_files_matrix::ensure_catalogs();
    let bad = |s: &str| {
        s.chars()
            .any(|c| c == '\u{202e}' || (c.is_control() && c != '\n' && c != '\t'))
    };
    // a title: U+202E, "txt.exe", a newline, U+0007; a page: U+202E abc U+0007
    let title = "<FEFF202E007400780074002E006500780065000A0007>";
    let content = b"BT <FEFF202E0061006200630007> Tj ET".to_vec();
    let mut b = b"%PDF-1.4\n".to_vec();
    b.extend_from_slice(b"1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n");
    b.extend_from_slice(b"2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n");
    b.extend_from_slice(b"3 0 obj << /Type /Page /Parent 2 0 R /Contents 4 0 R >> endobj\n");
    b.extend_from_slice(format!("4 0 obj << /Length {} >> stream\n", content.len()).as_bytes());
    b.extend_from_slice(&content);
    b.extend_from_slice(b"\nendstream endobj\n");
    b.extend_from_slice(format!("5 0 obj << /Title {title} >> endobj\n").as_bytes());
    b.extend_from_slice(b"trailer << /Root 1 0 R /Info 5 0 R >>\n%%EOF\n");
    let v = viewer::open_here(
        &viewer::MemFile(b, "t".into()),
        "x.pdf",
        &Progress::default(),
    )
    .unwrap();
    let t = v
        .info
        .iter()
        .find(|(k, _)| k == "title")
        .map(|(_, v)| v.clone());
    let t = t.expect("a title");
    assert!(!bad(&t) && !t.contains('\n'), "the title: {t:?}");
    assert!(t.contains("\\u{202e}"), "the mark shown: {t:?}");
    let Body::Pdf { pages } = &v.body else {
        panic!("{:?}", v.kind)
    };
    assert!(!pages[0].iter().any(|l| bad(l)), "the page: {:?}", pages[0]);
    assert!(pages[0].iter().any(|l| l.contains("abc")));
    // an MP3's ID3 title
    let b = samples::mp3("evil\u{202e}gpj.exe\u{7}", "a\u{2066}b");
    let v = viewer::open_here(
        &viewer::MemFile(b, "t".into()),
        "x.mp3",
        &Progress::default(),
    )
    .unwrap();
    assert_eq!(v.kind, ViewKind::Audio);
    for (k, val) in &v.info {
        assert!(!bad(k) && !bad(val), "{k}: {val:?}");
    }
    assert!(v.info.iter().any(|(k, _)| k == "title"));
}

/// A folder of the walked tree swapped for a link into /proc after the
/// walk: the path the viewer and the inspector are handed goes through
/// it, its text names no system tree - the file is refused, not read
/// (review 8: /proc/self/status was shown).
#[cfg(target_os = "linux")]
#[test]
fn a_folder_swapped_for_a_link_into_proc_is_not_read_through() {
    axross_files_matrix::ensure_catalogs();
    let s = Scratch::new("viewer-proc-swap");
    let dir = s.0.clone();
    std::os::unix::fs::symlink("/proc/self", dir.join("sub")).unwrap();
    let path = dir.join("sub").join("status");
    let r = LocalFile::at(path.clone(), Some(100))
        .and_then(|f| viewer::open_here(&f, "status", &Progress::default()));
    assert!(
        r.is_err(),
        "the viewer read /proc/self/status through a swapped folder: {:?}",
        r.map(|v| v.kind)
    );
    assert!(LocalFile::new(path.clone()).is_err());
    let p = axross_files_matrix::preview::load(
        &axross_files_matrix::preview::Where::Local(path),
        "status",
        100,
        false,
    );
    let shown = format!("{:?}", p.content);
    assert!(!shown.contains("Name:"), "the inspector: {shown}");
    // and /proc itself, by its own path, is read as before
    let own =
        axross_files_matrix::preview::read_regular(std::path::Path::new("/proc/self/status"), 4096)
            .unwrap();
    assert!(String::from_utf8_lossy(&own).contains("Name:"));
}
