//! "Items below flicker when flying high": the share of the view below
//! whose brightness changes a lot from one frame to the next (more than
//! 0.15 in luminance), high over a big city (200 000 files, 1256 m up),
//! with districts that change form at once (one block, then all its
//! buildings: a pop) and growing and sinking over a third of a second
//! (the default).
//!
//! Three flights: level at 150 m/s (the review's), sinking at 40 m/s
//! along the view, and the view held still while the level of detail's
//! threshold sweeps up and back - every district near it changes form,
//! the picture does not move: what changes is the popping alone. Held:
//! the districts grow and sink in the window; the popping is a small
//! share of the view below; the level flight is no worse growing than
//! popping. (Most "form changes" in a flight are districts coming into
//! the view and leaving it; few cross the threshold.) `FLICKER` lines are
//! the measurements; AFM_FLICKER_ONLY=AtOnce|Morph|Whole runs one way's
//! three flights (Whole: nothing collapsed by choice - a denser, darker
//! picture).

mod support;

use axross_files_matrix::app::App;
use axross_files_matrix::math::vec3;
use egui_kittest::Harness;
use support::{Scratch, options};

fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(d)
}

fn luminance(img: &image::RgbaImage) -> Vec<f32> {
    img.pixels()
        .map(|p| (0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32) / 255.0)
        .collect()
}

/// Frames in which districts were growing or sinking (all flights).
static FORMING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    /// At once (before the geomorph).
    AtOnce,
    /// Growing and sinking (the default).
    Morph,
    /// Nothing collapsed by choice (the budget's knob only).
    Whole,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Flight {
    Level,
    Sinking,
    /// Still; the threshold swept from its value to 2.4 times it and back.
    Knob,
}

/// The mean share of the lower part of the picture (what is below) whose
/// luminance changes by more than 0.15 a frame, and the forms changed.
fn flight(files: usize, way: Way, flight: Flight, seconds: f32) -> (f32, f32, usize) {
    let fps = 30.0;
    let s = Scratch::new(&format!("flicker-{way:?}-{flight:?}"));
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(
        s.0.join("config/settings.json"),
        br#"{"hint_seen": true, "msaa": true, "rain": false}"#,
    )
    .unwrap();
    let mut o = options(&s);
    o.synthetic = Some(files);
    o.hardware = false;
    o.fixed_lod = false;
    o.lod_frame_ms = Some(25.0);
    o.debug_lod = true;
    o.lod_morph = way != Way::AtOnce;
    o.step = Some(1.0 / fps);
    let mut h: Harness<'static, App> = support::harness(o, egui::vec2(960.0, 540.0));
    support::settle(&mut h);
    let (c, side) = h
        .state_mut()
        .islands
        .iter()
        .find_map(|i| i.city.as_ref().map(|c| (c.center(), c.side())))
        .unwrap();
    {
        let app = h.state_mut();
        app.camera.set_mode(axross_files_matrix::camera::Mode::Fly);
        let up = side * 0.5;
        app.look_from(
            c + vec3(-side * 0.6, up, -side * 0.6),
            c + vec3(side * 0.1, 0.0, side * 0.1),
        );
        if way == Way::Whole {
            app.lod.collapse = 0.0;
        }
    }
    for _ in 0..(2.0 * fps) as usize {
        h.step();
        let _ = h.render();
    }
    let base = h.state_mut().lod.collapse;
    let frames = (seconds * fps) as usize;
    let speed = match flight {
        Flight::Level => 150.0,
        Flight::Sinking => 40.0,
        Flight::Knob => 0.0,
    };
    let mut before: Option<Vec<f32>> = None;
    let mut shares = Vec::new();
    let mut changes = 0;
    let mut forming = 0;
    for k in 0..frames {
        {
            let app = h.state_mut();
            let f = app.camera.forward();
            match flight {
                Flight::Level => app.camera.pos += vec3(f.x, 0.0, f.z).normalized() * (speed / fps),
                Flight::Sinking => app.camera.pos += f * (speed / fps),
                Flight::Knob => {
                    // up for the first half, back for the second
                    let half = frames / 2;
                    let steps = if k < half { k } else { frames - k };
                    app.lod.collapse = base * 1.02f32.powi(steps as i32);
                    // (a millimetre to and fro: the level of detail is
                    // chosen again, the picture does not move)
                    app.camera.pos.x += if k % 2 == 0 { 0.001 } else { -0.001 };
                }
            }
        }
        h.step();
        let img = h.render().expect("rendered");
        // (AFM_FLICKER_SHOTS=DIR: frames 30 and 31, to look at)
        if let Some(dir) = std::env::var_os("AFM_FLICKER_SHOTS")
            && (k == 30 || k == 31)
        {
            let dir = std::path::PathBuf::from(dir);
            std::fs::create_dir_all(&dir).unwrap();
            img.save(dir.join(format!("{way:?}-{flight:?}-{k}.png")))
                .unwrap();
        }
        changes += h.state_mut().frame_form_changes();
        if h.state_mut().lod_forming() {
            forming += 1;
            FORMING.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        let l = luminance(&img);
        let (w, hgt) = (img.width() as usize, img.height() as usize);
        if let Some(p) = &before {
            let mut n = 0usize;
            let mut all = 0usize;
            for y in (hgt * 4 / 10)..(hgt * 95 / 100) {
                for x in 0..w {
                    let i = y * w + x;
                    all += 1;
                    if (l[i] - p[i]).abs() > 0.15 {
                        n += 1;
                    }
                }
            }
            shares.push(n as f32 / all as f32);
        }
        before = Some(l);
    }
    let mean = shares.iter().sum::<f32>() / shares.len().max(1) as f32;
    let most = shares.iter().copied().fold(0.0f32, f32::max);
    eprintln!(
        "FLICKER {way:?} {flight:?}: {files} files, {:.0} m up, {speed} m/s: {:.3} % of the pixels below change > 0.15 a frame (at most {:.3} % in one); {changes} form changes, {forming} frames growing or sinking",
        side * 0.5,
        mean * 100.0,
        most * 100.0
    );
    (mean, most, changes)
}

#[test]
fn districts_grow_and_sink_instead_of_popping_high_up() {
    if !support::gpu_available() {
        return;
    }
    let files = env("AFM_FLICKER_FILES", 200_000usize);
    let seconds = env("AFM_FLICKER_SECONDS", 3.0f32);
    // (AFM_FLICKER_ONLY=Morph: that way alone, every flight, measured,
    // nothing held)
    if let Ok(only) = std::env::var("AFM_FLICKER_ONLY") {
        for way in [Way::AtOnce, Way::Morph, Way::Whole] {
            if format!("{way:?}") == only {
                for f in [Flight::Level, Flight::Sinking, Flight::Knob] {
                    flight(files, way, f, seconds);
                }
            }
        }
        return;
    }
    // still, the threshold swept: every district near it changes form
    // while the picture holds - at once in one frame, growing over a third
    // of a second (the window shows them between)
    let (knob_at_once, knob_most, popped) = flight(files, Way::AtOnce, Flight::Knob, seconds);
    let (knob_morph, morph_most, _) = flight(files, Way::Morph, Flight::Knob, seconds);
    assert!(popped > 50, "the sweep changes forms: {popped}");
    let forming = FORMING.load(std::sync::atomic::Ordering::Relaxed);
    assert!(forming > 0, "districts grew and sank in the window");
    // (the popping itself is a small share of the view below: a tenth of
    // a per cent even with eighteen districts changing a frame)
    assert!(
        knob_at_once < 0.005 && knob_morph < 0.005,
        "{knob_at_once} {knob_morph}"
    );
    eprintln!(
        "FLICKER popping, the threshold swept: at once {:.3} % (at most {:.3} %), growing {:.3} % (at most {:.3} %)",
        knob_at_once * 100.0,
        knob_most * 100.0,
        knob_morph * 100.0,
        morph_most * 100.0
    );
    // level, the review's flight: no worse
    let (at_once, _, _) = flight(files, Way::AtOnce, Flight::Level, seconds);
    let (morph, _, _) = flight(files, Way::Morph, Flight::Level, seconds);
    assert!(
        morph <= at_once * 1.1,
        "level: at once {at_once:.4}, growing {morph:.4}"
    );
}
