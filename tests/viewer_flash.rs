//! The viewer's panel held to the flash meter (review 8: a file of stripes
//! scrolled with a held key read 30 transitions a second - the panel was
//! drawn after the guard, and every key repeat moved it a line).
//!
//! The panel is now part of the picture the guard measures and veils
//! (drawn by the city's renderer, src/app/overlay.rs), and its jumps - a
//! scroll or a page by the keys - come a third of a second apart at most,
//! cross-faded. Each is held here on its own (the guard alone, the
//! cross-fade alone) and both together, as the window has them, with held
//! keys on stripes of text, Markdown, a hex dump, PDF pages and SQLite
//! tables, and with the wheel - in the viewer and in the inspector's
//! preview. AFM_SHOTS=DIR keeps a few frames.

mod support;

use axross_files_matrix::app::App;
use egui_kittest::Harness;
use std::time::{Duration, Instant};
use support::{Scratch, options};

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

fn open(h: &mut Harness<'static, App>, name: &str, viewer: bool) {
    let (i, n) = node_of(h, name);
    h.state_mut().select(i, n);
    for _ in 0..20 {
        h.state_mut().pump(Duration::from_millis(5));
        h.step();
    }
    if !viewer {
        // (the inspector's preview: until its text came)
        let start = Instant::now();
        while h.state_mut().preview_text().is_none() {
            h.state_mut().pump(Duration::from_millis(5));
            h.step();
            assert!(start.elapsed() < Duration::from_secs(30), "no preview");
        }
        for _ in 0..30 {
            h.step();
        }
        return;
    }
    h.state_mut().open_viewer();
    let start = Instant::now();
    loop {
        h.state_mut().pump(Duration::from_millis(5));
        h.step();
        if let Some(v) = &h.state_mut().viewer
            && let Some(r) = &v.view
        {
            assert!(r.is_ok(), "{name}: not read");
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(30));
        std::thread::sleep(Duration::from_millis(2));
    }
    // (faded in)
    for _ in 0..60 {
        h.step();
    }
}

fn files(root: &std::path::Path) {
    std::fs::create_dir_all(root).unwrap();
    let block = "\u{2588}".repeat(160);
    // stripes: a line of full blocks, an empty line, ... (ArrowDown held:
    // every press a line - the stripes reverse)
    let stripes: String = (0..4000)
        .map(|k| {
            if k % 2 == 0 {
                format!("{block}\n")
            } else {
                "\n".into()
            }
        })
        .collect();
    std::fs::write(root.join("stripes.txt"), &stripes).unwrap();
    // ordinary prose (what is read every day: no veil while it scrolls)
    let words = [
        "the", "city", "of", "files", "a", "folder", "stands", "where", "it", "lies",
    ];
    let prose: String = (0..3000)
        .map(|k| {
            let n = 30 + (k * 7) % 50;
            let line: Vec<&str> = (0..n / 4)
                .map(|w| words[(k + w * 3) % words.len()])
                .collect();
            format!("{}\n", line.join(" "))
        })
        .collect();
    std::fs::write(root.join("prose.txt"), prose).unwrap();
    // bands: 30 lines of blocks, 30 empty (PageDown held: a page a press)
    let bands: String = (0..6000)
        .map(|k| {
            if (k / 30) % 2 == 0 {
                format!("{block}\n")
            } else {
                "\n".into()
            }
        })
        .collect();
    std::fs::write(root.join("bands.txt"), bands).unwrap();
    // Markdown: headings of blocks between empty lines
    let md: String = (0..4000)
        .map(|k| {
            if k % 2 == 0 {
                format!("# {}\n", &block[..block.len() / 2])
            } else {
                "\n".into()
            }
        })
        .collect();
    std::fs::write(root.join("stripes.md"), md).unwrap();
    // a binary file: its hex dump, rows of ff and of 00 in turn
    let bin: Vec<u8> = (0..65536)
        .map(|k: usize| {
            if (k / 16).is_multiple_of(2) {
                0xff
            } else {
                0x00
            }
        })
        .collect();
    std::fs::write(root.join("stripes.bin"), bin).unwrap();
    // a PDF whose pages are dense and empty in turn (ArrowRight held)
    let dense: Vec<String> = (0..60).map(|_| "M".repeat(150)).collect();
    let pages: Vec<Vec<String>> = (0..400)
        .map(|k| {
            if k % 2 == 0 {
                dense.clone()
            } else {
                vec![" ".into()]
            }
        })
        .collect();
    std::fs::write(
        root.join("pages.pdf"),
        axross_files_matrix::samples::pdf("pages", &pages),
    )
    .unwrap();
    // a database of tables full of blocks and empty in turn (ArrowRight)
    let cell = "\u{2588}".repeat(32);
    let full: Vec<(&str, i64)> = (0..30).map(|k| (cell.as_str(), k)).collect();
    let names: Vec<String> = (0..12).map(|k| format!("t{k}")).collect();
    let tables: Vec<(&str, &[(&str, i64)])> = names
        .iter()
        .enumerate()
        .map(|(k, n)| (n.as_str(), if k % 2 == 0 { &full[..] } else { &[][..] }))
        .collect();
    std::fs::write(
        root.join("tables.sqlite"),
        axross_files_matrix::samples::sqlite_tables(&tables),
    )
    .unwrap();
}

#[derive(Clone, Copy, PartialEq)]
enum How {
    /// As the window is: the guard sees the panel, the jumps are spaced.
    Both,
    /// Every key's jump at once: the guard alone.
    GuardOnly,
    /// The guard off: the spacing and the cross-fade alone.
    FadeOnly,
}

#[derive(Clone, Copy)]
enum Input {
    Key(egui::Key),
    /// Wheel notches (lines down) over the viewer's panel or, with false,
    /// over the inspector's preview.
    Wheel(bool),
}

struct Case {
    name: &'static str,
    file: &'static str,
    input: Input,
    /// A press (or notch) every this many frames.
    every: usize,
    fps: f32,
}

fn run(c: &Case, how: How) -> (support::m11::Reading, usize) {
    // (AFM_VIEWER_CASE=name: that case alone - the others read as passing)
    if let Some(only) = std::env::var_os("AFM_VIEWER_CASE")
        && only != c.name
    {
        let none = support::m11::Reading {
            c: [0, 0],
            p: [0.0, 0.0],
            f: [0, 0],
            c_at: 0,
            c_field: (0, 0),
        };
        return (none, 1);
    }
    // (a folder of its own for each way: the tests run side by side)
    let way = match how {
        How::Both => "both",
        How::GuardOnly => "guard",
        How::FadeOnly => "fade",
    };
    let s = Scratch::new(&format!("viewerflash-{}-{way}-{}", c.name, c.fps));
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(s.0.join("config/settings.json"), br#"{"hint_seen": true}"#).unwrap();
    let root = s.0.join("files");
    files(&root);
    let mut o = options(&s);
    o.paths = vec![root];
    o.flash_guard = how != How::FadeOnly;
    o.hardware = false;
    o.step = Some(1.0 / c.fps);
    let size = egui::vec2(1280.0, 800.0);
    let mut h = support::harness(o, size);
    support::settle(&mut h);
    h.state_mut().viewer_jumps_free = how == How::GuardOnly;
    let in_viewer = !matches!(c.input, Input::Wheel(false));
    open(&mut h, c.file, in_viewer);
    // (the pointer over what the wheel turns)
    if let Input::Wheel(viewer) = c.input {
        let at = if viewer {
            let panel = h.state_mut().viewer.as_ref().unwrap().drawn.unwrap().0;
            panel.center()
        } else {
            egui::pos2(size.x - 120.0, size.y * 0.6)
        };
        h.event(egui::Event::PointerMoved(at));
        h.step();
    }
    let mut meter = support::m11::M11::new(size.x as usize, size.y as usize, c.fps);
    let frames = (3.0 * c.fps) as usize;
    let mut veiled = 0;
    for k in 0..frames {
        if k % c.every == 0 {
            match c.input {
                // (a held key's repeat: pressed again and again)
                Input::Key(key) => h.event(egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: k > 0,
                    modifiers: egui::Modifiers::NONE,
                }),
                Input::Wheel(_) => h.event(egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta: egui::vec2(0.0, -1.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                    modifiers: egui::Modifiers::NONE,
                }),
            }
        }
        h.step();
        let img = h.render().expect("rendered");
        // (AFM_SHOTS_AT=N: the frames from N on instead of 30)
        let at: usize = std::env::var("AFM_SHOTS_AT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(30);
        if let Some(dir) = std::env::var_os("AFM_SHOTS")
            && (at..at + 3).contains(&k)
        {
            let dir = std::path::PathBuf::from(dir);
            std::fs::create_dir_all(&dir).unwrap();
            img.save(dir.join(format!("viewer-{}-{k}.png", c.name)))
                .unwrap();
        }
        meter.push_rgba(&img);
        veiled += h.state_mut().guard_veiling() as usize;
        if std::env::var_os("AFM_VIEWER_TRACE").is_some()
            && let Some(p) = h.state_mut().viewer.as_ref().and_then(|v| v.drawn)
        {
            // (a patch of the panel: its mean luminance, frame by frame)
            let (cx, cy) = (p.0.center().x as u32, p.0.center().y as u32);
            let mut sum = 0.0;
            for y in cy - 8..cy + 8 {
                for x in cx - 8..cx + 8 {
                    let px = img.get_pixel(x, y);
                    sum += support::m11::lin(px[1]);
                }
            }
            let v = h.state_mut().viewer.as_ref().map(|v| (v.scroll, v.pending));
            eprintln!(
                "TRACE {k} lum {:.3} veil {} {v:?}",
                sum / 256.0,
                h.state_mut().guard_veiling()
            );
        }
    }
    let r = meter.reading();
    let how_s = match how {
        How::Both => "both",
        How::GuardOnly => "guard only",
        How::FadeOnly => "spacing only",
    };
    eprintln!(
        "VIEWERFLASH {} ({how_s}): every {} frames at {} fps: veiled {veiled}/{frames}; C {:?} P {:.2} F {:?}{}",
        c.name,
        c.every,
        c.fps,
        r.c,
        r.p[0],
        r.f,
        if r.fails() { " FAILS" } else { "" }
    );
    (r, veiled)
}

const fn case(name: &'static str, file: &'static str, input: Input, every: usize) -> Case {
    Case {
        name,
        file,
        input,
        every,
        fps: 60.0,
    }
}

const KEYS: &[Case] = &[
    case(
        "stripes-down-30",
        "stripes.txt",
        Input::Key(egui::Key::ArrowDown),
        2,
    ),
    case(
        "stripes-down-20",
        "stripes.txt",
        Input::Key(egui::Key::ArrowDown),
        3,
    ),
    case(
        "bands-pagedown-30",
        "bands.txt",
        Input::Key(egui::Key::PageDown),
        2,
    ),
    case(
        "bands-pagedown-15",
        "bands.txt",
        Input::Key(egui::Key::PageDown),
        4,
    ),
    case(
        "markdown-down-30",
        "stripes.md",
        Input::Key(egui::Key::ArrowDown),
        2,
    ),
    case(
        "hex-down-30",
        "stripes.bin",
        Input::Key(egui::Key::ArrowDown),
        2,
    ),
    case(
        "pdf-right-30",
        "pages.pdf",
        Input::Key(egui::Key::ArrowRight),
        2,
    ),
    case(
        "tables-right-30",
        "tables.sqlite",
        Input::Key(egui::Key::ArrowRight),
        2,
    ),
    // (a press every half second and a little: each turn shown - pages
    // and tables dense and empty in turn, as fast as they are shown; a
    // held key adds its presses up and goes far)
    case(
        "pdf-right-paced",
        "pages.pdf",
        Input::Key(egui::Key::ArrowRight),
        32,
    ),
    case(
        "tables-right-paced",
        "tables.sqlite",
        Input::Key(egui::Key::ArrowRight),
        32,
    ),
];

/// Held keys on every kind, as the window has it: within the rule
/// without the veil's help.
#[test]
fn held_keys_in_the_viewer_do_not_flash() {
    if !support::gpu_available() {
        return;
    }
    let mut bad = Vec::new();
    for c in KEYS {
        let (r, _) = run(c, How::Both);
        if r.fails() {
            bad.push(c.name);
        }
    }
    assert!(bad.is_empty(), "flashes as shown: {bad:?}");
}

/// Each defence alone holds the worst two: the guard (the panel is in the
/// picture it measures - it veils), the spacing and its cross-fade (the
/// guard off).
#[test]
fn the_guard_and_the_spacing_each_hold_alone() {
    if !support::gpu_available() {
        return;
    }
    let mut bad = Vec::new();
    for c in &KEYS[..3] {
        if c.name == "stripes-down-20" {
            continue;
        }
        let (r, veiled) = run(c, How::GuardOnly);
        if r.fails() || veiled == 0 {
            bad.push(format!("{} guard only (veiled {veiled})", c.name));
        }
        let (r, _) = run(c, How::FadeOnly);
        if r.fails() {
            bad.push(format!("{} spacing only", c.name));
        }
    }
    assert!(bad.is_empty(), "flashes as shown: {bad:?}");
}

/// The wheel - smooth scrolling, not spaced - on the stripes: in the
/// viewer (the guard sees it) and in the inspector's preview; and the
/// stripes at 240 frames a second. Ordinary prose scrolled with the wheel
/// and with the keys is left alone: no veil.
#[test]
fn the_wheel_and_a_fast_display() {
    if !support::gpu_available() {
        return;
    }
    let mut bad = Vec::new();
    for c in [
        case("prose-wheel-viewer", "prose.txt", Input::Wheel(true), 3),
        case(
            "prose-pagedown-viewer",
            "prose.txt",
            Input::Key(egui::Key::PageDown),
            4,
        ),
    ] {
        let (r, veiled) = run(&c, How::Both);
        if r.fails() || veiled > 0 {
            bad.push(c.name);
        }
    }
    for c in [
        case("stripes-wheel-viewer", "stripes.txt", Input::Wheel(true), 3),
        case(
            "stripes-wheel-preview",
            "stripes.txt",
            Input::Wheel(false),
            3,
        ),
        Case {
            fps: 240.0,
            ..case(
                "stripes-down-30-at-240",
                "stripes.txt",
                Input::Key(egui::Key::ArrowDown),
                8,
            )
        },
    ] {
        let (r, _) = run(&c, How::Both);
        if r.fails() {
            bad.push(c.name);
        }
    }
    assert!(bad.is_empty(), "flashes as shown: {bad:?}");
}

/// Orbiting the viewed building swings which side has more room: the
/// panel moves only for clearly more room, at most twice a second,
/// cross-faded (review 9: it crossed the picture 20 times in 3 s at
/// 300°/s, held to the rule only by the veil).
#[test]
fn the_panel_keeps_its_side_while_orbiting() {
    if !support::gpu_available() {
        return;
    }
    let fps = 60.0;
    let s = Scratch::new("viewerflash-orbit");
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(s.0.join("config/settings.json"), br#"{"hint_seen": true}"#).unwrap();
    let root = s.0.join("files");
    std::fs::create_dir_all(&root).unwrap();
    image::RgbaImage::from_pixel(900, 900, image::Rgba([250, 250, 250, 255]))
        .save(root.join("white.png"))
        .unwrap();
    for k in 0..60 {
        std::fs::write(root.join(format!("n{k}.dat")), vec![0u8; 1000 + k * 3000]).unwrap();
    }
    let mut o = options(&s);
    o.paths = vec![root];
    o.hardware = false;
    o.step = Some(1.0 / fps);
    let size = egui::vec2(1280.0, 800.0);
    let mut h = support::harness(o, size);
    support::settle(&mut h);
    open(&mut h, "white.png", true);
    let (i, n) = node_of(&mut h, "white.png");
    let b = h.state_mut().node_box(i, n).unwrap();
    {
        let app = h.state_mut();
        app.auto_frame = false;
        app.camera.mode = axross_files_matrix::camera::Mode::Orbit;
        app.camera.target = b.center();
        app.camera.distance = (b.max - b.min).length() * 3.0;
        app.camera.pitch = -0.35;
    }
    let mut meter = support::m11::M11::new(size.x as usize, size.y as usize, fps);
    let (mut flips, mut last) = (0, None);
    for _ in 0..(3.0 * fps) as usize {
        {
            let app = h.state_mut();
            app.camera.yaw += 300f32.to_radians() / fps;
            let (t, d) = (app.camera.target, app.camera.distance);
            app.camera.pos =
                t - axross_files_matrix::camera::forward_of(app.camera.yaw, app.camera.pitch) * d;
        }
        h.step();
        meter.push_rgba(&h.render().expect("rendered"));
        if let Some(p) = h.state_mut().viewer.as_ref().and_then(|v| v.drawn) {
            let left = p.0.center().x < size.x * 0.5;
            if last.is_some_and(|l| l != left) {
                flips += 1;
            }
            last = Some(left);
        }
    }
    let r = meter.reading();
    eprintln!(
        "VIEWERFLASH orbit 300 deg/s: the panel changed sides {flips} times in 3 s; C {:?}",
        r.c
    );
    assert!(flips <= 6, "{flips} side changes in 3 s");
    assert!(!r.fails(), "{r:?}");
}

/// Down, Down, Up: one line down - a press back where the view is shown
/// leaves nothing waiting (review 9: the pending two lines were shown).
#[test]
fn keys_that_come_back_leave_nothing_waiting() {
    if !support::gpu_available() {
        return;
    }
    let s = Scratch::new("viewerflash-ddu");
    let root = s.0.join("files");
    files(&root);
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(s.0.join("config/settings.json"), br#"{"hint_seen": true}"#).unwrap();
    let mut o = options(&s);
    o.paths = vec![root];
    o.hardware = false;
    o.step = Some(1.0 / 60.0);
    let mut h = support::harness(o, egui::vec2(1280.0, 800.0));
    support::settle(&mut h);
    open(&mut h, "stripes.txt", true);
    let press = |h: &mut Harness<'static, App>, key| {
        h.event(egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.step();
    };
    press(&mut h, egui::Key::ArrowDown);
    press(&mut h, egui::Key::ArrowDown);
    press(&mut h, egui::Key::ArrowUp);
    for _ in 0..60 {
        h.step();
    }
    let v = h.state_mut().viewer.as_ref().map(|v| (v.scroll, v.pending));
    assert_eq!(v, Some((1.0, None)), "Down, Down, Up");
}
