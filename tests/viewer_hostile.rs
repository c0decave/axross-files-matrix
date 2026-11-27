//! Hostile files through the viewer's readers, held to time and memory:
//! the corpus a review found (PDFs whose objects overlap, whose streams
//! have no end, a length of 1e30, a hex string of millions, object streams
//! naming one offset a hundred thousand times, one stream inflating to
//! 60 MB referenced 32 000 times, a page tree fanning out; an SQLite file
//! pointing every cell at one record of 2000 NULLs; a TAR whose size is
//! near 2^64; an MP4 box as long; a UTF-16 text) - and a fuzzer that
//! mutates every sample a few hundred ways. No reader may panic, take more
//! than its time, or keep more than its budget.
//!
//! One test: the memory is counted for the whole process (a counting
//! allocator), so the cases run one after another.

#[path = "support/hostile.rs"]
mod hostile;

use axross_files_matrix::samples;
use axross_files_matrix::viewer::{self, Body, MemFile, Progress, ViewKind};
use std::alloc::{GlobalAlloc, Layout, System};
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

struct Counting;
static NOW: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            let n = NOW.fetch_add(l.size(), Ordering::Relaxed) + l.size();
            PEAK.fetch_max(n, Ordering::Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) };
        NOW.fetch_sub(l.size(), Ordering::Relaxed);
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let q = unsafe { System.realloc(p, l, n) };
        if !q.is_null() {
            if n > l.size() {
                let now = NOW.fetch_add(n - l.size(), Ordering::Relaxed) + n - l.size();
                PEAK.fetch_max(now, Ordering::Relaxed);
            } else {
                NOW.fetch_sub(l.size() - n, Ordering::Relaxed);
            }
        }
        q
    }
}

#[global_allocator]
static A: Counting = Counting;

/// The most a case may take on top of its own bytes, and the longest.
/// (Twice the readers' budget: the most a case took here is 71 MB - the
/// gzip bomb; review 8's SQLite file took 281 MB under the 600 MB this
/// was.)
const MEMORY: usize = 2 * viewer::MAX_RETAINED;
const TIME: Duration = Duration::from_secs(30);

fn deflate(b: &[u8]) -> Vec<u8> {
    miniz_oxide::deflate::compress_to_vec_zlib(b, 6)
}

fn pdf_with_objects(objs: &[(usize, Vec<u8>)]) -> Vec<u8> {
    let mut out = b"%PDF-1.4\n".to_vec();
    for (n, body) in objs {
        writeln!(out, "{n} 0 obj").unwrap();
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    out.extend_from_slice(b"trailer\n<</Root 1 0 R>>\n%%EOF\n");
    out
}

fn stream(dict: &str, data: &[u8]) -> Vec<u8> {
    let mut v = format!("<<{dict} /Length {}>>\nstream\n", data.len()).into_bytes();
    v.extend_from_slice(data);
    v.extend_from_slice(b"\nendstream");
    v
}

/// The dup.sqlite of the review: page 1's 200 cell pointers at one schema
/// record, page 2's 200 at one record of 2000 NULLs (pages of 64 KiB).
fn dup_sqlite() -> Vec<u8> {
    fn varint(v: u64) -> Vec<u8> {
        if v < 0x80 {
            return vec![v as u8];
        }
        let mut b = Vec::new();
        let mut v = v;
        while v > 0 {
            b.push((v & 0x7f) as u8);
            v >>= 7;
        }
        b.reverse();
        let n = b.len();
        b.iter()
            .enumerate()
            .map(|(k, x)| if k + 1 < n { x | 0x80 } else { *x })
            .collect()
    }
    fn record(values: &[(u64, Vec<u8>)]) -> Vec<u8> {
        let types: Vec<u8> = values.iter().flat_map(|(t, _)| varint(*t)).collect();
        let mut out = varint(types.len() as u64 + 1);
        out.extend(types);
        for (_, v) in values {
            out.extend_from_slice(v);
        }
        out
    }
    let ps = 65536usize;
    let sql = b"CREATE TABLE t(a)".to_vec();
    let schema = record(&[
        (13 + 10, b"table".to_vec()),
        (13 + 2, b"t".to_vec()),
        (13 + 2, b"t".to_vec()),
        (1, vec![2]),
        (13 + 2 * sql.len() as u64, sql),
    ]);
    let mut cell1 = varint(schema.len() as u64);
    cell1.extend(varint(1));
    cell1.extend(&schema);
    let nulls = record(&vec![(0, Vec::new()); 2000]);
    let mut cell2 = varint(nulls.len() as u64);
    cell2.extend(varint(1));
    cell2.extend(&nulls);
    let page = |head: usize, cell: &[u8]| {
        let mut p = vec![0u8; ps];
        let at = ps - cell.len();
        p[at..].copy_from_slice(cell);
        p[head] = 0x0d;
        p[head + 3..head + 5].copy_from_slice(&200u16.to_be_bytes());
        p[head + 5..head + 7].copy_from_slice(&(at as u16).to_be_bytes());
        for i in 0..200 {
            p[head + 8 + 2 * i..head + 10 + 2 * i].copy_from_slice(&(at as u16).to_be_bytes());
        }
        p
    };
    let mut p1 = page(100, &cell1);
    p1[..16].copy_from_slice(b"SQLite format 3\0");
    p1[16..18].copy_from_slice(&1u16.to_be_bytes());
    p1[18] = 1;
    p1[19] = 1;
    p1[21] = 64;
    p1[22] = 32;
    p1[23] = 32;
    p1[28..32].copy_from_slice(&2u32.to_be_bytes());
    p1[44..48].copy_from_slice(&4u32.to_be_bytes());
    p1[56..60].copy_from_slice(&1u32.to_be_bytes());
    let mut out = p1;
    out.extend(page(0, &cell2));
    out
}

/// The corpus: (name, file name, bytes).
fn corpus() -> Vec<(&'static str, &'static str, Vec<u8>)> {
    let mut v = Vec::new();
    // TAR and gzipped TAR: a base-256 size near 2^64
    let mut h = vec![0u8; 512];
    h[0..5].copy_from_slice(b"a.txt");
    h[124..136].copy_from_slice(&[
        0x80, 0, 0, 0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xfc, 0x00,
    ]);
    h[156] = b'0';
    h[257..263].copy_from_slice(b"ustar\0");
    let mut tar = h.clone();
    tar.extend_from_slice(&[0u8; 512]);
    v.push(("tar-size-overflow", "x.tar", tar.clone()));
    v.push(("tgz-size-overflow", "x.tar.gz", samples::gzip(&tar)));
    // PDFs
    v.push((
        "pdf-length-1e30",
        "x.pdf",
        b"%PDF-1.4\n1 0 obj\n<</Length 1e30>>\nstream\nendstream\nendobj\n".to_vec(),
    ));
    v.push((
        "pdf-length-inf",
        "x.pdf",
        b"%PDF-1.4\n1 0 obj\n<</Length inf>>\nstream\nendstream\nendobj\n".to_vec(),
    ));
    let mut d = b"%PDF-1.4\n".to_vec();
    for i in 0..8000 {
        write!(d, "({i} 0 obj [)(").unwrap();
        d.extend(std::iter::repeat_n(b'A', 900));
        d.push(b')');
    }
    v.push(("pdf-overlap-literals", "x.pdf", d));
    let mut d = b"%PDF-1.4\n".to_vec();
    for _ in 0..60_000 {
        d.extend_from_slice(b"1 0 obj<<>>stream\n");
    }
    v.push(("pdf-no-endstream", "x.pdf", d));
    {
        let mut content = b"BT <".to_vec();
        content.extend(b"41".iter().copied().cycle().take(16_000_000 * 2));
        content.extend_from_slice(b"> Tj ET");
        let z = deflate(&content);
        let mut objs = vec![
            (1usize, b"<</Type/Catalog/Pages 2 0 R>>".to_vec()),
            (5usize, stream("/Filter/FlateDecode", &z)),
        ];
        let kids: Vec<String> = (0..500).map(|k| format!("{} 0 R", 10 + k)).collect();
        objs.push((
            2,
            format!("<</Type/Pages/Count 500/Kids[{}]>>", kids.join(" ")).into_bytes(),
        ));
        for k in 0..500 {
            objs.push((
                10 + k,
                b"<</Type/Page/Parent 2 0 R/Contents 5 0 R>>".to_vec(),
            ));
        }
        v.push(("pdf-hex-bomb-500pages", "x.pdf", pdf_with_objects(&objs)));
    }
    {
        let n = 100_000;
        let mut idx = String::new();
        for i in 0..n {
            idx.push_str(&format!("{} 0 ", 1000 + i));
        }
        let first = idx.len();
        let mut body = idx.into_bytes();
        body.push(b'[');
        for _ in 0..60 {
            body.push(b'(');
            body.extend(std::iter::repeat_n(b'A', 1_000_000));
            body.push(b')');
        }
        body.push(b']');
        let z = deflate(&body);
        let objs = vec![
            (1usize, b"<</Type/Catalog/Pages 2 0 R>>".to_vec()),
            (2, b"<</Type/Pages/Count 0/Kids[]>>".to_vec()),
            (
                3,
                stream(
                    &format!("/Type/ObjStm/N {n}/First {first}/Filter/FlateDecode"),
                    &z,
                ),
            ),
        ];
        v.push(("pdf-objstm-dup", "x.pdf", pdf_with_objects(&objs)));
    }
    {
        let z = deflate(&vec![b' '; 60_000_000]);
        let mut objs = vec![
            (1usize, b"<</Type/Catalog/Pages 2 0 R>>".to_vec()),
            (5usize, stream("/Filter/FlateDecode", &z)),
        ];
        let kids: Vec<String> = (0..500).map(|k| format!("{} 0 R", 10 + k)).collect();
        objs.push((
            2,
            format!("<</Type/Pages/Count 500/Kids[{}]>>", kids.join(" ")).into_bytes(),
        ));
        let refs: Vec<&str> = std::iter::repeat_n("5 0 R", 64).collect();
        for k in 0..500 {
            objs.push((
                10 + k,
                format!("<</Type/Page/Parent 2 0 R/Contents[{}]>>", refs.join(" ")).into_bytes(),
            ));
        }
        v.push(("pdf-many-inflations", "x.pdf", pdf_with_objects(&objs)));
    }
    {
        let n = 20_000;
        let mut objs = vec![(1usize, b"<</Type/Catalog/Pages 10 0 R>>".to_vec())];
        let refs: Vec<String> = (0..n).map(|k| format!("{} 0 R", 10 + k)).collect();
        objs.push((2, format!("[{}]", refs.join(" ")).into_bytes()));
        for k in 0..n {
            objs.push((10 + k, b"<</Type/Pages/Kids 2 0 R>>".to_vec()));
        }
        v.push(("pdf-pages-fanout", "x.pdf", pdf_with_objects(&objs)));
    }
    v.push(("dup-sqlite", "dup.sqlite", dup_sqlite()));
    let mut mp4 = b"\0\0\0\x10ftypisom\0\0\0\0".to_vec();
    mp4.extend_from_slice(b"\0\0\0\x01free");
    mp4.extend_from_slice(&(u64::MAX - 7).to_be_bytes());
    mp4.extend_from_slice(&[0u8; 64]);
    v.push(("mp4-box-overflow", "x.mp4", mp4));
    let names: Vec<(String, Vec<u8>)> = (0..300)
        .map(|i| (format!("{}{i}", "n".repeat(60_000)), b"x".to_vec()))
        .collect();
    let refs: Vec<(&str, &[u8])> = names
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_slice()))
        .collect();
    v.push(("zip-long-names", "names.zip", samples::zip(&refs)));
    v.push((
        "gzip-bomb",
        "bomb.gz",
        samples::gzip(&vec![0u8; 300_000_000]),
    ));
    v
}

fn measured(name: &str, file: &str, bytes: Vec<u8>) -> Result<viewer::View, String> {
    let len = bytes.len();
    let before = NOW.load(Ordering::Relaxed);
    PEAK.store(before, Ordering::Relaxed);
    let t = Instant::now();
    let r = viewer::open_here(&MemFile(bytes, "test".into()), file, &Progress::default());
    let took = t.elapsed();
    let peak = PEAK.load(Ordering::Relaxed).saturating_sub(before);
    eprintln!(
        "{name}: {len} bytes, {:.2} s, {} MB more at most; {}",
        took.as_secs_f64(),
        peak >> 20,
        match &r {
            Ok(v) => format!("{:?}", v.kind),
            Err(e) => format!("Err({e})"),
        }
    );
    assert!(took < TIME, "{name}: {took:?}");
    assert!(peak < MEMORY + len, "{name}: {} MB", peak >> 20);
    r
}

#[test]
fn hostile_files_are_read_to_their_budgets_and_fuzzed_samples_never_panic() {
    // (a panic anywhere - even one the reader's guard turns into an
    // error - is counted: none may happen)
    static PANICS: AtomicUsize = AtomicUsize::new(0);
    std::panic::set_hook(Box::new(|i| {
        PANICS.fetch_add(1, Ordering::Relaxed);
        eprintln!("PANIC: {i}");
    }));
    for (name, file, bytes) in corpus() {
        let r = measured(name, file, bytes);
        match name {
            "pdf-hex-bomb-500pages" => {
                // the text kept is capped (2 MB over all pages)
                if let Ok(v) = &r
                    && let Body::Pdf { pages } = &v.body
                {
                    let chars: usize = pages.iter().flatten().map(|l| l.len()).sum();
                    assert!(chars <= 3 << 20, "{chars}");
                }
            }
            "dup-sqlite" => {
                let v = r.expect("read");
                let Body::Sqlite { tables } = &v.body else {
                    panic!()
                };
                assert_eq!(tables.len(), 1, "one table, pointed at 200 times");
                assert!(tables[0].rows.len() <= 1);
                assert!(tables[0].rows.iter().all(|r| r.len() <= 66));
            }
            _ => {}
        }
    }
    // a UTF-16 text with its mark: text, not MP3
    let mut d = vec![0xff, 0xfe];
    for c in "hello, a Windows text file\r\nsecond line\r\n".encode_utf16() {
        d.extend_from_slice(&c.to_le_bytes());
    }
    let v = measured("utf16-bom-text", "notes.txt", d).unwrap();
    assert_eq!(v.kind, ViewKind::Text);
    // UTF-32 with its mark: text; UTF-8's mark before random bytes: hex
    let v = measured("utf32le-bom", "u.txt", hostile::utf32le_bom()).unwrap();
    assert_eq!(v.kind, ViewKind::Text);
    let v = measured("utf8bom-binary", "b.txt", hostile::utf8bom_binary()).unwrap();
    assert_eq!(v.kind, ViewKind::Hex);
    // review 7: names of 64 KB of control bytes, 12 000 long names in
    // 200 KB, a PDF re-scanned from each of three million objects, a PNG
    // whose colour profile inflates to 400 MB - each name cut, each case
    // quick and small
    let v = measured("zip-ctrl-names", "c.zip", hostile::zip_ctrl_names()).unwrap();
    let Body::Archive { entries } = &v.body else {
        panic!("{:?}", v.kind)
    };
    assert_eq!(entries.len(), 240);
    for (name, _, _) in entries {
        assert!(
            name.chars().count() <= viewer::archive::NAME_CHARS + 24,
            "{}",
            name.len()
        );
        assert!(name.ends_with("(65535 bytes)"), "{name}");
    }
    let t = Instant::now();
    let before = NOW.load(Ordering::Relaxed);
    PEAK.store(before, Ordering::Relaxed);
    let r = measured(
        "tgz-long-ctrl-names",
        "t.tgz",
        hostile::tgz_long_ctrl_names(),
    );
    let peak = PEAK.load(Ordering::Relaxed).saturating_sub(before);
    // (0.5 s and 0.04 s here; a busy machine's margin)
    assert!(t.elapsed() < Duration::from_secs(8), "{:?}", t.elapsed());
    assert!(peak < 150 << 20, "{} MB", peak >> 20);
    if let Ok(v) = &r
        && let Body::Archive { entries } = &v.body
    {
        let chars: usize = entries.iter().map(|e| e.0.len()).sum();
        assert!(chars <= viewer::archive::NAMES_BYTES, "{chars}");
    }
    let t = Instant::now();
    let _ = measured("pdf-hex-reparse", "h.pdf", hostile::pdf_hex_reparse());
    // (0.5 s and 0.04 s here; a busy machine's margin)
    assert!(t.elapsed() < Duration::from_secs(8), "{:?}", t.elapsed());
    let bomb = hostile::png_iccp_bomb(400);
    let before = NOW.load(Ordering::Relaxed);
    PEAK.store(before, Ordering::Relaxed);
    let v = measured("png-iccp-400m", "i.png", bomb.clone()).unwrap();
    let peak = PEAK.load(Ordering::Relaxed).saturating_sub(before);
    assert_eq!(v.kind, ViewKind::Image);
    assert!(
        matches!(v.body, Body::Image { .. }),
        "the picture shown: {:?}",
        v.note
    );
    assert!(peak < 64 << 20, "{} MB", peak >> 20);
    // review 8: an SQLite file of 128 KiB whose 2000 cells each overflow
    // into a page that names itself - each payload parsed as it is read,
    // a chain that comes back ends: within the readers' budget (it held
    // 281 MB)
    let before = NOW.load(Ordering::Relaxed);
    PEAK.store(before, Ordering::Relaxed);
    let v = measured(
        "sqlite-overflow-loop",
        "o.db",
        hostile::sqlite_overflow_loop(),
    )
    .unwrap();
    let peak = PEAK.load(Ordering::Relaxed).saturating_sub(before);
    assert_eq!(v.kind, ViewKind::Sqlite);
    assert!(
        peak < viewer::MAX_RETAINED,
        "sqlite-overflow-loop: {} MB",
        peak >> 20
    );
    // (the inspector's preview decodes the same way)
    let before = NOW.load(Ordering::Relaxed);
    PEAK.store(before, Ordering::Relaxed);
    assert!(axross_files_matrix::preview::decode_image(&bomb).is_ok());
    assert!(PEAK.load(Ordering::Relaxed).saturating_sub(before) < 64 << 20);
    // a cancel is heard within a moment in every loop, in this process
    // (macOS and Windows read here)
    for (name, file, bytes) in [
        (
            "tgz-long-ctrl-names",
            "t.tgz",
            hostile::tgz_long_ctrl_names(),
        ),
        ("pdf-hex-reparse", "h.pdf", hostile::pdf_hex_reparse()),
        ("zip-ctrl-names", "c.zip", hostile::zip_ctrl_names()),
    ] {
        let p = Progress::default();
        let cancel = p.cancel.clone();
        let src = MemFile(bytes, "test".into());
        let t = Instant::now();
        let stop = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(30));
            cancel.store(true, Ordering::Relaxed);
        });
        let r = viewer::open_here(&src, file, &p);
        stop.join().unwrap();
        eprintln!(
            "{name}: cancelled after 30 ms, back after {:?}: {}",
            t.elapsed(),
            r.is_err()
        );
        assert!(
            t.elapsed() < Duration::from_millis(1500),
            "{name}: {:?}",
            t.elapsed()
        );
    }
    // the fuzzer: every sample mutated 300 ways (flipped bytes, numbers
    // made huge, cut, a piece repeated), each within its time
    let samples = [
        (
            "p.pdf",
            samples::pdf("x", &[vec!["text one".into()], vec!["text two".into()]]),
        ),
        ("z.zip", samples::zip(&[("a", b"aa"), ("b/c", b"cc")])),
        ("t.tar", samples::tar(&[("a", b"aa"), ("b", b"bb")])),
        ("t.tgz", samples::gzip(&samples::tar(&[("a", b"aa")]))),
        ("d.db", samples::sqlite("t", &[("x", 1), ("y", 2)])),
        ("w.wav", samples::wav(0.2)),
        ("s.mp3", samples::mp3("a", "b")),
        ("f.flac", samples::flac(3)),
        ("m.mp4", samples::mp4(2, 4, 4)),
        ("i.png", samples::png(16, 16, 1)),
    ];
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let t = Instant::now();
    for (file, whole) in &samples {
        for _ in 0..300 {
            let mut b = whole.clone();
            match next() % 5 {
                0 => {
                    for _ in 0..1 + next() % 8 {
                        let k = (next() as usize) % b.len();
                        b[k] ^= (next() & 0xff) as u8 | 1;
                    }
                }
                1 => {
                    // a run of digits made enormous, or a length field
                    let k = (next() as usize) % b.len();
                    let n = (b.len() - k).min(8);
                    for x in &mut b[k..k + n] {
                        *x = if next() % 2 == 0 { b'9' } else { 0xff };
                    }
                }
                2 => b.truncate((next() as usize) % b.len()),
                3 => {
                    let a = (next() as usize) % b.len();
                    let e = (a + 1 + (next() as usize) % 64).min(b.len());
                    let piece = b[a..e].to_vec();
                    for _ in 0..(next() % 200) {
                        b.splice(a..a, piece.iter().copied());
                    }
                }
                _ => {
                    let k = (next() as usize) % b.len();
                    b.insert(k, (next() & 0xff) as u8);
                }
            }
            let t1 = Instant::now();
            let _ = viewer::open_here(&MemFile(b, "fuzz".into()), file, &Progress::default());
            assert!(
                t1.elapsed() < Duration::from_secs(10),
                "{file}: {:?}",
                t1.elapsed()
            );
        }
    }
    eprintln!("fuzzed 3000 files in {:.1} s", t.elapsed().as_secs_f64());
    let _ = std::panic::take_hook();
    assert_eq!(PANICS.load(Ordering::Relaxed), 0, "readers panicked");
}
