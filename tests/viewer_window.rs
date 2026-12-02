//! The viewer in the window: a file of the chosen building opened beside
//! it - local files read from the disk, the demo's (remote) ones through
//! its MCP server - closed with Esc, off in anonymous mode, and no
//! flashing picture however fast one file follows another (the composed
//! picture, the panel included, held to the independent meter).
//! AFM_SHOTS=DIR keeps the pictures.

mod support;

use axross_files_matrix::app::App;
use axross_files_matrix::samples;
use axross_files_matrix::viewer::{Body, ViewKind};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use std::time::{Duration, Instant};
use support::{Scratch, options};

/// One test at a time: anonymous mode is the program's (one test turns it
/// on and off; the viewer is off while it is on, for every window).
fn serial() -> std::sync::MutexGuard<'static, ()> {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

fn files(s: &Scratch) -> std::path::PathBuf {
    let root = s.0.join("things");
    std::fs::create_dir_all(&root).unwrap();
    let page = |k: usize| {
        vec![
            format!("Page {k}: the matrix reads files where they lie."),
            "A second line of text on the page.".to_string(),
        ]
    };
    for (name, bytes) in [
        ("harbour.png", samples::png(480, 320, 4)),
        ("notes.md", samples::markdown("Field notes")),
        (
            "report.pdf",
            samples::pdf("Quarterly report", &[page(1), page(2), page(3)]),
        ),
        ("tone.wav", samples::wav(3.0)),
        (
            "catalogue.sqlite",
            samples::sqlite(
                "photos",
                &[("beach.jpg", 3_200_000), ("hills.jpg", 2_900_000)],
            ),
        ),
        (
            "bundle.zip",
            samples::zip(&[("a.txt", b"one"), ("b/c.txt", b"two")]),
        ),
    ] {
        std::fs::write(root.join(name), bytes).unwrap();
    }
    root
}

fn node_of(h: &mut Harness<'static, App>, name: &str) -> (usize, u32) {
    let app = h.state_mut();
    for (i, isl) in app.islands.iter().enumerate() {
        if let Some(n) = isl
            .tree
            .nodes
            .iter()
            .position(|n| n.name.to_string_lossy() == name)
        {
            return (i, n as u32);
        }
    }
    panic!("no {name}")
}

/// Chooses `name`, opens it in the viewer, waits for its view.
fn view(h: &mut Harness<'static, App>, name: &str) -> ViewKind {
    let (i, n) = node_of(h, name);
    h.state_mut().select(i, n);
    // (one view every half second: the window's clock moves on)
    for _ in 0..20 {
        h.step();
    }
    h.state_mut().open_viewer();
    let island = h.state_mut().islands[i].id;
    let start = Instant::now();
    loop {
        h.state_mut().pump(Duration::from_millis(5));
        h.step();
        let app = h.state_mut();
        // (the view before stays until the new one's turn: the chosen
        // file's view, not the one shown before it)
        if let Some(v) = &app.viewer
            && v.island == island
            && v.node == n
            && let Some(r) = &v.view
        {
            return match r {
                Ok(view) => view.kind,
                Err(e) => panic!("{name}: {e}"),
            };
        }
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "{name} never came"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn local_files_open_in_the_city_and_close_with_esc() {
    let _one = serial();
    let s = Scratch::new("viewer-local");
    let root = files(&s);
    std::fs::write(root.join("panorama.png"), samples::png(960, 200, 2)).unwrap();
    let mut o = options(&s);
    o.paths = vec![root];
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_max_steps(16)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    for (name, kind, says) in [
        ("harbour.png", ViewKind::Image, "480 x 320"),
        ("notes.md", ViewKind::Markdown, "Field notes"),
        ("report.pdf", ViewKind::Pdf, "page 1 of 3"),
        ("tone.wav", ViewKind::Audio, "0:03.0"),
        ("catalogue.sqlite", ViewKind::Sqlite, "beach.jpg"),
        ("bundle.zip", ViewKind::Archive, "b/c.txt"),
    ] {
        assert_eq!(view(&mut h, name), kind, "{name}");
        h.run_steps(3);
        assert!(
            h.query_all_by_label_contains(says).next().is_some(),
            "{name}: no {says:?} in the panel"
        );
    }
    // the panel stands beside the building, never over it; the
    // inspector does not show the same file again
    view(&mut h, "harbour.png");
    h.run_steps(3);
    let (panel, building, legend) = h
        .state_mut()
        .viewer
        .as_ref()
        .and_then(|v| v.drawn)
        .expect("the panel drawn");
    if let Some(b) = building.filter(|b| b.is_positive() && b.width() < 1280.0 - 400.0) {
        assert!(
            !panel.intersects(b),
            "the panel {panel:?} over the building {b:?}"
        );
    }
    if let Some(l) = legend {
        assert!(
            !panel.intersects(l),
            "the panel {panel:?} over the legend {l:?}"
        );
    }
    assert!(
        h.query_all_by_label_contains("shown in the viewer")
            .next()
            .is_some()
    );
    // a wide picture: the panel as tall as the picture and its details,
    // no empty space below it
    view(&mut h, "panorama.png");
    h.run_steps(3);
    let (panel, _, _) = h.state_mut().viewer.as_ref().and_then(|v| v.drawn).unwrap();
    assert!(panel.height() < 800.0 * 0.5, "{panel:?}");
    // the PDF's pages turn with the arrow keys
    view(&mut h, "report.pdf");
    h.run_steps(2);
    h.key_press(egui::Key::ArrowRight);
    // (a page turned at most twice a second, on the window's one clock:
    // the view just came, and the inspector's preview may still swap - the
    // turn waits for its turn, two seconds at most)
    let mut turned = false;
    for _ in 0..60 {
        h.step();
        if h.query_all_by_label_contains("page 2 of 3")
            .next()
            .is_some()
        {
            turned = true;
            break;
        }
    }
    assert!(turned, "page 2 never shown");
    let pages = match &h.state_mut().viewer.as_ref().unwrap().view {
        Some(Ok(v)) => match &v.body {
            Body::Pdf { pages } => pages.clone(),
            _ => panic!(),
        },
        _ => panic!(),
    };
    assert!(pages[1].join("\n").contains("Page 2"));
    // Esc closes it (before anything else), in its turn on the window's
    // one clock
    h.key_press(egui::Key::Escape);
    h.run_steps(40);
    assert!(h.state_mut().viewer.is_none());
    // a folder is no file
    let (i, _) = node_of(&mut h, "harbour.png");
    h.state_mut().select(i, 0);
    h.run_steps(20);
    h.state_mut().open_viewer();
    assert!(h.state_mut().viewer.is_none());
    // anonymous mode: off
    let (i, n) = node_of(&mut h, "notes.md");
    h.state_mut().select(i, n);
    h.state_mut().set_anonymous(true);
    h.run_steps(20);
    h.state_mut().open_viewer();
    assert!(h.state_mut().viewer.is_none());
    h.state_mut().set_anonymous(false);
}

#[test]
fn the_demo_s_remote_files_open_through_its_server() {
    let _one = serial();
    let s = Scratch::new("viewer-demo");
    let mut o = options(&s);
    o.demo = true;
    o.demo_scale = 0.1;
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_max_steps(16)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    h.state_mut().tour = None;
    // a photo and a document of the demo's home folder: made up, read
    // through the demo's MCP server as a remote file is
    let pick = |h: &mut Harness<'static, App>, ext: &str| -> String {
        let app = h.state_mut();
        let isl = app
            .islands
            .iter()
            .find(|i| i.title.starts_with("/home/alex"))
            .unwrap();
        isl.tree
            .nodes
            .iter()
            .find(|n| n.name.to_string_lossy().ends_with(ext))
            .map(|n| n.name.to_string_lossy().into_owned())
            .unwrap_or_else(|| panic!("no {ext}"))
    };
    let jpg = pick(&mut h, ".jpg");
    assert_eq!(view(&mut h, &jpg), ViewKind::Image);
    h.run_steps(2);
    assert!(
        h.query_all_by_label_contains("the demo (made up)")
            .next()
            .is_some()
    );
    let md = pick(&mut h, ".md");
    assert_eq!(view(&mut h, &md), ViewKind::Markdown);
    // every kind the demo has opens (its ZIPs said "its size is not
    // known": the size is asked of its server)
    let mut opened = 0;
    for ext in [
        ".zip", ".tar.gz", ".pdf", ".sqlite", ".db", ".mp4", ".mp3", ".png", ".csv",
    ] {
        let name = {
            let app = h.state_mut();
            app.islands
                .iter()
                .flat_map(|i| i.tree.nodes.iter())
                .find(|n| {
                    n.kind == axross_files_matrix::tree::Kind::File
                        && n.name.to_string_lossy().ends_with(ext)
                })
                .map(|n| n.name.to_string_lossy().into_owned())
        };
        let Some(name) = name else { continue };
        let kind = view(&mut h, &name);
        if ext == ".zip" || ext == ".tar.gz" {
            assert_eq!(kind, ViewKind::Archive, "{name}");
        }
        opened += 1;
    }
    assert!(opened >= 4, "{opened} kinds of the demo opened");
}

/// The pictures of the viewer (AFM_SHOTS=DIR): an image, a text, a PDF
/// and a sound, local - and remote (the demo's server).
#[test]
fn pictures_of_the_viewer() {
    let _one = serial();
    if std::env::var_os("AFM_SHOTS").is_none() || !support::gpu_available() {
        eprintln!("SKIPPED: AFM_SHOTS=DIR (and a GPU) takes the pictures");
        return;
    }
    let s = Scratch::new("viewer-pictures");
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(s.0.join("config/settings.json"), br#"{"hint_seen": true}"#).unwrap();
    let root = files(&s);
    let mut o = options(&s);
    o.paths = vec![root];
    let mut h = support::harness(o, egui::vec2(1280.0, 800.0));
    support::settle(&mut h);
    for (name, shot) in [
        ("harbour.png", "viewer-local-image"),
        ("notes.md", "viewer-local-markdown"),
        ("report.pdf", "viewer-local-pdf"),
        ("tone.wav", "viewer-local-sound"),
        ("catalogue.sqlite", "viewer-local-sqlite"),
    ] {
        let (i, n) = node_of(&mut h, name);
        h.state_mut().fly_to(i, n);
        for _ in 0..90 {
            h.step();
        }
        view(&mut h, name);
        h.run_steps(12);
        support::shot(&mut h, shot);
    }
    drop(h);
    let s2 = Scratch::new("viewer-pictures-demo");
    std::fs::create_dir_all(s2.0.join("config")).unwrap();
    std::fs::write(s2.0.join("config/settings.json"), br#"{"hint_seen": true}"#).unwrap();
    let mut o = options(&s2);
    o.demo = true;
    o.demo_scale = 0.1;
    let mut h = support::harness(o, egui::vec2(1280.0, 800.0));
    support::settle(&mut h);
    h.state_mut().tour = None;
    for (ext, shot) in [
        (".jpg", "viewer-remote-image"),
        (".pdf", "viewer-remote-pdf"),
        (".md", "viewer-remote-text"),
        (".mp3", "viewer-remote-sound"),
        (".flac", "viewer-remote-sound"),
    ] {
        let name = {
            let app = h.state_mut();
            app.islands
                .iter()
                .flat_map(|i| i.tree.nodes.iter())
                .find(|n| n.name.to_string_lossy().ends_with(ext))
                .map(|n| n.name.to_string_lossy().into_owned())
        };
        let Some(name) = name else { continue };
        let (i, n) = node_of(&mut h, &name);
        h.state_mut().fly_to(i, n);
        for _ in 0..90 {
            h.step();
        }
        view(&mut h, &name);
        h.run_steps(12);
        support::shot(&mut h, shot);
    }
}

/// Pictures black and white opened one after another as fast as the keys
/// go: the viewer shows a new one at most twice a second, fading it in -
/// the composed picture (the panel included) is held to the meter.
#[test]
fn opening_pictures_fast_is_no_flashing() {
    let _one = serial();
    if !support::gpu_available() {
        return;
    }
    let s = Scratch::new("viewer-flash");
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(s.0.join("config/settings.json"), br#"{"hint_seen": true}"#).unwrap();
    let root = s.0.join("bw");
    std::fs::create_dir_all(&root).unwrap();
    for k in 0..12 {
        let v = if k % 2 == 0 { 255u8 } else { 0 };
        let img = image::RgbImage::from_pixel(400, 400, image::Rgb([v, v, v]));
        let mut b = Vec::new();
        image::DynamicImage::ImageRgb8(img)
            .write_to(&mut std::io::Cursor::new(&mut b), image::ImageFormat::Png)
            .unwrap();
        std::fs::write(root.join(format!("frame{k:02}.png")), b).unwrap();
    }
    let mut o = options(&s);
    o.paths = vec![root];
    o.flash_guard = false;
    let fps = 30.0;
    o.step = Some(1.0 / fps);
    let size = egui::vec2(640.0, 400.0);
    let mut h = support::harness(o, size);
    support::settle(&mut h);
    let mut meter = support::m11::M11::new(size.x as usize, size.y as usize, fps);
    for k in 0..(4.0 * fps) as usize {
        // a new picture asked for ten times a second (each read in time
        // to be shown at once, were it shown at once)
        if k % 3 == 0 {
            let (i, n) = node_of(&mut h, &format!("frame{:02}.png", (k / 3) % 12));
            h.state_mut().select(i, n);
            h.state_mut().open_viewer();
        }
        let wait = Instant::now();
        while h
            .state_mut()
            .viewer
            .as_ref()
            .is_some_and(|v| v.view.is_none())
            && wait.elapsed() < Duration::from_millis(300)
        {
            h.state_mut().pump(Duration::from_millis(5));
            std::thread::sleep(Duration::from_millis(2));
        }
        h.state_mut().pump(Duration::from_millis(5));
        h.step();
        let img = h.render().expect("rendered");
        meter.push_rgba(&img);
    }
    let r = meter.reading();
    eprintln!("pictures opened every frame: meter {r:?}");
    assert!(!r.fails(), "{r:?}");
}

/// A file that is big to show never holds the window: a PDF page of four
/// million characters in one string (70 KB compressed), a long text and
/// a database of many rows - every frame while it fades in, after it, and
/// while it scrolls, quick (it was 3 to 5 s a frame while the PDF faded
/// in, then half a second a frame).
#[test]
fn a_page_of_millions_of_characters_never_holds_the_window() {
    let _one = serial();
    let s = Scratch::new("viewer-heavy");
    let root = s.0.join("heavy");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("wall.pdf"),
        samples::pdf("Wall", &[vec!["A".repeat(4_000_000)]]),
    )
    .unwrap();
    let mut text = String::new();
    for k in 0..40_000 {
        text.push_str(&format!("line {k}: {}\n", "word ".repeat(30)));
    }
    std::fs::write(root.join("long.txt"), text).unwrap();
    let rows: Vec<(String, i64)> = (0..150).map(|k| (format!("row-{k}"), k as i64)).collect();
    let rows: Vec<(&str, i64)> = rows.iter().map(|(a, b)| (a.as_str(), *b)).collect();
    std::fs::write(root.join("many.sqlite"), samples::sqlite("t", &rows)).unwrap();
    let mut o = options(&s);
    o.paths = vec![root];
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_max_steps(16)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    for name in ["wall.pdf", "long.txt", "many.sqlite"] {
        view(&mut h, name);
        let mut times = Vec::new();
        for k in 0..40 {
            if k >= 20 && k % 2 == 0 {
                h.key_press(egui::Key::PageDown);
            }
            let t = Instant::now();
            h.step();
            times.push(t.elapsed());
        }
        times.sort();
        let most = *times.last().unwrap();
        let median = times[times.len() / 2];
        eprintln!("{name}: frames median {median:?}, at most {most:?}");
        assert!(
            most < Duration::from_millis(400),
            "{name}: a frame took {most:?}"
        );
        assert!(
            median < Duration::from_millis(80),
            "{name}: median {median:?}"
        );
        h.key_press(egui::Key::Escape);
        h.run_steps(40);
    }
}

/// Review 7's crash: a ZIP of 240 entry names of 64 KB of control bytes
/// opened with V, drawn by the real renderer (wgpu) - the panel's rows
/// once made a vertex buffer past the GPU's limit and ended the program;
/// and a 200 KB tgz of 12 000 long names. The window draws on, quickly.
#[test]
fn archives_of_hostile_names_are_drawn_by_the_gpu() {
    let _one = serial();
    if !support::gpu_available() {
        return;
    }
    let s = Scratch::new("viewer-hostile-names");
    let root = s.0.join("names");
    std::fs::create_dir_all(&root).unwrap();
    support::hostile::write_all(&root);
    let mut o = options(&s);
    o.paths = vec![root];
    let mut h = support::harness(o, egui::vec2(1280.0, 800.0));
    support::settle(&mut h);
    for name in ["zip-ctrl-names.zip", "tgz-long-ctrl-names.tar.gz"] {
        assert_eq!(view(&mut h, name), ViewKind::Archive, "{name}");
        let mut most = Duration::ZERO;
        for k in 0..30 {
            if k % 5 == 0 {
                h.key_press(egui::Key::PageDown);
            }
            let t = Instant::now();
            h.step();
            let _ = h.render().expect("rendered");
            most = most.max(t.elapsed());
        }
        eprintln!("{name}: drawn, a frame at most {most:?}");
        assert!(most < Duration::from_secs(2), "{name}: {most:?}");
        h.key_press(egui::Key::Escape);
        h.run_steps(40);
    }
}
