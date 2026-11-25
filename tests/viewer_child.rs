//! The viewer's readers in a process of their own (Linux): the same view
//! as in this process for every kind, a file read by its path (local) or
//! handed over (remote), and a reader that runs out of its memory or time
//! ending its own process - never this one.

use axross_files_matrix::samples;
use axross_files_matrix::viewer::{self, Body, LocalFile, MemFile, Progress};

#[test]
fn the_readers_process_gives_the_same_view_and_takes_the_blows() {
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
