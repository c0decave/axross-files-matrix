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
            pages.first().map(|p| p.lines().next())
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
        Body::Hex(h) => format!("hex {}", h.lines().count()),
        Body::Empty => "empty".into(),
    }
}

#[test]
fn every_kind_opens_the_same_local_and_remote() {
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
        let remote = RemoteFile {
            client: client.clone(),
            backend: "sftp-1".into(),
            path: PathArg::Text(format!("/srv/{name}")),
            size: Some(bytes.len() as u64),
            label: "sftp-1".into(),
        };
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
    assert!(pages[0].contains("Hello PDF world"), "{pages:?}");
    assert!(pages[1].contains("Page two"));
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
    // a remote read that fails (no such file): an error, not a hang
    let client = axross_files_matrix::memserve::serve(Vec::new()).unwrap();
    let remote = RemoteFile {
        client: Arc::clone(&client),
        backend: "sftp-1".into(),
        path: PathArg::Text("/gone".into()),
        size: Some(10),
        label: "sftp-1".into(),
    };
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
