//! The viewer's readers in a process of their own (Linux): the same view
//! as in this process for every kind, a file read by its path (local) or
//! handed over (remote), and a reader that runs out of its memory or time
//! ending its own process - never this one.

use axross_files_matrix::i18n::{self, Lang};
use axross_files_matrix::samples;
use axross_files_matrix::viewer::{self, Body, LocalFile, MemFile, Progress};

static LANG: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn the_readers_process_gives_the_same_view_and_takes_the_blows() {
    let _g = LANG.lock().unwrap_or_else(|e| e.into_inner());
    axross_files_matrix::ensure_catalogs();
    if !cfg!(target_os = "linux") {
        return;
    }
    viewer::child::isolate_with(env!("CARGO_BIN_EXE_axross-files-matrix").into());
    let p = Progress::default();
    let dir = std::env::temp_dir().join(format!("afm-it-viewer-child-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for (name, bytes) in [
        ("a.png", samples::png(40, 30, 1)),
        ("a.pdf", samples::pdf("Title", &[vec!["first page".into()]])),
        ("a.zip", samples::zip(&[("x.txt", b"x")])),
        ("a.db", samples::sqlite("t", &[("one", 1)])),
        ("a.wav", samples::wav(0.5)),
        ("a.mp4", samples::mp4(5, 640, 480)),
    ] {
        let here = viewer::open_here(&MemFile(bytes.clone(), "test".into()), name, &p).unwrap();
        // remote: handed over
        let there = viewer::open(&MemFile(bytes.clone(), "test".into()), name, &p).unwrap();
        // local: by its path
        let path = dir.join(name);
        std::fs::write(&path, &bytes).unwrap();
        let local = viewer::open(&LocalFile::new(path).unwrap(), name, &p).unwrap();
        for v in [&there, &local] {
            assert_eq!(v.kind, here.kind, "{name}");
            assert_eq!(
                format!("{:?}", std::mem::discriminant(&v.body)),
                format!("{:?}", std::mem::discriminant(&here.body))
            );
        }
        if let (Body::Image { size: a, image, .. }, Body::Image { size: b, .. }) =
            (&here.body, &there.body)
        {
            assert_eq!(a, b);
            assert_eq!(image.size, [40, 30]);
        }
    }
    // a reader that would take more memory than its process may: that
    // process ends, this one says so (its own memory untouched)
    let mut big = b"%PDF-1.4\n".to_vec();
    for i in 0..200 {
        big.extend_from_slice(
            format!("{i} 0 obj\n<< /Filter /FlateDecode /Length 0 >>\nstream\n").as_bytes(),
        );
        let z = miniz_oxide::deflate::compress_to_vec_zlib(&vec![b'('; 16 << 20], 1);
        big.extend_from_slice(&z);
        big.extend_from_slice(b"\nendstream\nendobj\n");
        if big.len() > 20 << 20 {
            break;
        }
    }
    let t = std::time::Instant::now();
    let r = viewer::open(&MemFile(big, "test".into()), "big.pdf", &p);
    assert!(t.elapsed() < std::time::Duration::from_secs(60));
    // (either the budgets stopped it, or its process ended: never this
    // process)
    let _ = r;
    let _ = std::fs::remove_dir_all(&dir);
}

/// The readers' process speaks the window's language, whichever it is now
/// (a change in the menu counts): what the real process answers is what
/// this process reads itself, and never a catalog key.
#[test]
fn the_readers_process_speaks_the_windows_language() {
    if !cfg!(target_os = "linux") {
        return;
    }
    viewer::child::isolate_with(env!("CARGO_BIN_EXE_axross-files-matrix").into());
    let _g = LANG.lock().unwrap_or_else(|e| e.into_inner());
    let p = Progress::default();
    // (the kinds another process reads; a broken picture for a note)
    let files = [
        ("a.png", samples::png(40, 30, 1)),
        ("broken.png", b"\x89PNG\r\n\x1a\nnot a picture".to_vec()),
        ("a.pdf", samples::pdf("Title", &[vec!["first page".into()]])),
        ("a.zip", samples::zip(&[("x.txt", b"x")])),
        ("a.db", samples::sqlite("t", &[("one", 1)])),
        ("a.wav", samples::wav(0.5)),
        ("a.mp4", samples::mp4(5, 640, 480)),
    ];
    axross_files_matrix::ensure_catalogs();
    for lang in Lang::ALL {
        i18n::load(axross_files_matrix::CATALOGS, lang);
        for (name, bytes) in &files {
            let src = MemFile(bytes.clone(), "test".into());
            let here = viewer::open_here(&src, name, &p).unwrap();
            let there = viewer::open(&src, name, &p).unwrap();
            assert_eq!(there.info, here.info, "{} {name}", lang.code());
            assert_eq!(there.note, here.note, "{} {name}", lang.code());
            let said = there
                .info
                .iter()
                .map(|(_, v)| v.as_str())
                .chain(there.note.as_deref());
            for text in said {
                assert!(
                    !text.contains("viewer.") && !text.contains("error."),
                    "{} {name}: a key, not words: {text}",
                    lang.code()
                );
            }
        }
    }
    i18n::load(axross_files_matrix::CATALOGS, Lang::En);
}

/// A source whose first read is text and whose later reads are a PDF: a
/// file swapped (renamed over) between this process's look at its kind and
/// its own reading of it.
struct Swapped {
    path: std::path::PathBuf,
    reads: std::sync::atomic::AtomicUsize,
    text: Vec<u8>,
    pdf: Vec<u8>,
}

impl viewer::Bytes for Swapped {
    fn size(&self) -> Option<u64> {
        Some(self.pdf.len() as u64)
    }
    fn read_at(&self, offset: u64, len: usize) -> Result<Vec<u8>, String> {
        let n = self
            .reads
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let b = if n == 0 { &self.text } else { &self.pdf };
        let a = (offset as usize).min(b.len());
        let e = a.saturating_add(len).min(b.len());
        Ok(b[a..e].to_vec())
    }
    fn place(&self) -> String {
        "this machine".into()
    }
    fn local_path(&self) -> Option<&std::path::Path> {
        Some(&self.path)
    }
}

/// Text is read in this process - and stays text: a file swapped for a PDF
/// meanwhile is not sniffed again here and parsed outside the readers'
/// process (review 8: it was, as a PDF).
#[test]
fn a_file_swapped_while_opened_is_never_parsed_in_this_process() {
    if !cfg!(target_os = "linux") {
        return;
    }
    viewer::child::isolate_with(env!("CARGO_BIN_EXE_axross-files-matrix").into());
    let dir = std::env::temp_dir().join(format!("afm-it-viewer-swap-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("x.pdf");
    let text = b"just some text\n".repeat(400);
    std::fs::write(&path, &text).unwrap();
    let src = Swapped {
        path,
        reads: Default::default(),
        text,
        pdf: samples::pdf("T", &[vec!["page".into()]]),
    };
    let v = viewer::open(&src, "x.pdf", &Progress::default()).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(
        v.kind,
        viewer::ViewKind::Text,
        "parsed here as {:?}",
        v.kind
    );
    assert!(matches!(v.body, Body::Text { .. }));
}
