//! The city's frames held to an independent flash meter (tests/support/m11.rs,
//! from axross-amp: WCAG 2.3.1 / 2.3.2 - at most six transitions in any
//! second in any field of a third of the picture): a boosted flight low
//! over a dense city, a fast orbit, teleports pressed every frame, the
//! search's pillars and the chosen building's highlight - and a picture
//! that flashes on purpose, which the guard must veil (and which the meter
//! must catch without the guard).

mod support;

use axross_files_matrix::app::App;
use axross_files_matrix::math::vec3;
use egui_kittest::Harness;
use support::m11::{M11, Reading};
use support::{Scratch, harness, options, settle};

/// The smallest window the program allows.
const W: f32 = 640.0;
const H: f32 = 420.0;
const FPS: f32 = 30.0;

fn measure(
    h: &mut Harness<'static, App>,
    frames: usize,
    mut each: impl FnMut(&mut App, usize),
) -> Reading {
    let first = h.render().expect("rendered");
    let mut m = M11::new(first.width() as usize, first.height() as usize, FPS);
    for k in 0..frames {
        each(h.state_mut(), k);
        h.step();
        let img = h.render().expect("rendered");
        m.push_rgba(&img);
    }
    m.reading()
}

fn city(name: &str, files: usize, guard: bool) -> (Scratch, Harness<'static, App>) {
    let s = Scratch::new(name);
    let mut opts = options(&s);
    opts.synthetic = Some(files);
    opts.flash_guard = guard;
    let mut h = harness(opts, egui::vec2(W, H));
    settle(&mut h);
    (s, h)
}

#[test]
fn a_boosted_flight_over_the_roofs_stays_within_the_rule() {
    if !support::gpu_available() {
        return;
    }
    let (_s, mut h) = city("flash-flight", 40_000, true);
    let c = h
        .state_mut()
        .islands
        .iter()
        .find_map(|i| {
            i.city
                .as_ref()
                .filter(|c| c.ring != axross_files_matrix::city::Ring::Hardware)
                .map(|c| (c.center(), c.side()))
        })
        .unwrap();
    let (center, side) = c;
    let start = center + vec3(-side * 0.4, 12.0, -side * 0.1);
    h.state_mut()
        .camera
        .set_mode(axross_files_matrix::camera::Mode::Fly);
    h.state_mut()
        .look_from(start, start + vec3(1.0, -0.15, 0.1));
    // five times the flight speed: 125 m/s, 4 m a frame
    let r = measure(&mut h, 90, |app, _| {
        let f = app.camera.forward();
        app.camera.pos += vec3(f.x, 0.0, f.z).normalized() * (125.0 / FPS);
    });
    eprintln!("boosted flight: {r:?}");
    assert!(!r.fails(), "{r:?}");
}

#[test]
fn a_fast_orbit_stays_within_the_rule() {
    if !support::gpu_available() {
        return;
    }
    let (_s, mut h) = city("flash-orbit", 20_000, true);
    h.state_mut().overview(false);
    let r = measure(&mut h, 90, |app, _| {
        app.camera.yaw += 0.12;
        let t = app.camera.target;
        let d = app.camera.distance;
        app.camera.pos = t - app.camera.forward() * d;
    });
    eprintln!("fast orbit: {r:?}");
    assert!(!r.fails(), "{r:?}");
}

#[test]
fn teleports_pressed_every_frame_stay_within_the_rule() {
    if !support::gpu_available() {
        return;
    }
    let (_s, mut h) = city("flash-teleport", 20_000, true);
    let targets: Vec<(usize, u32)> = {
        let app = h.state_mut();
        let mut t = Vec::new();
        for (i, isl) in app.islands.iter().enumerate() {
            t.push((i, 0));
            for &c in isl.tree.root().children.iter().take(6) {
                t.push((i, c));
            }
        }
        t
    };
    let r = measure(&mut h, 90, |app, k| {
        let (i, n) = targets[k % targets.len()];
        app.teleport_to(i, n);
    });
    eprintln!("teleport storm: {r:?}");
    assert!(!r.fails(), "{r:?}");
    // (with room to spare: the strict share well under its limit of 0.25 -
    // a request waiting its turn changes nothing on screen)
    assert!(r.p[0] < 0.1 && r.p[1] < 0.1, "{r:?}");
}

#[test]
fn search_pillars_and_the_highlight_stay_within_the_rule() {
    if !support::gpu_available() {
        return;
    }
    let (_s, mut h) = city("flash-search", 20_000, true);
    h.state_mut().run_search("*.iso");
    h.state_mut().finish_search();
    h.state_mut().overview(false);
    let hit = h
        .state_mut()
        .search
        .as_ref()
        .and_then(|s| s.hits.first().copied());
    if let Some((i, n)) = hit {
        h.state_mut().select(i, n);
    }
    let r = measure(&mut h, 60, |_, _| {});
    eprintln!("search and highlight: {r:?}");
    assert!(!r.fails(), "{r:?}");
}

#[test]
fn a_flashing_picture_is_caught_and_veiled() {
    if !support::gpu_available() {
        return;
    }
    // the signal: the whole picture light and dark at 7.5 Hz (15 transitions
    // a second)
    let strobe = |app: &mut App, k: usize| {
        app.test_signal = if (k / 2).is_multiple_of(2) { 0.0 } else { 1.0 }
    };
    let (_s, mut h) = city("flash-off", 2000, false);
    h.state_mut().overview(false);
    let without = measure(&mut h, 60, strobe);
    eprintln!("strobe without the guard: {without:?}");
    assert!(
        without.fails(),
        "the meter must see the strobe: {without:?}"
    );
    let (_s2, mut h2) = city("flash-on", 2000, true);
    h2.state_mut().overview(false);
    let with = measure(&mut h2, 60, strobe);
    eprintln!("strobe with the guard: {with:?}");
    assert!(!with.fails(), "the guard must veil it: {with:?}");
}

/// A flashing test picture (post.wgsl's `test_picture`: `which`, sizes `a`
/// and `b`) at `hz` (a square wave), over the still map or behind a boosted
/// flight; the meter's reading of what is shown (the last `seconds`
/// after a second's start), and the frames the guard veiled.
struct Pattern {
    name: &'static str,
    which: f32,
    a: f32,
    b: f32,
    hz: f32,
    moving: bool,
    /// Driven by the frames, not the time: `n` frames on, `n` off
    /// (flicker at the frame rate, or half of it).
    flick: usize,
    /// The `hz` square wave dark on every fourth frame `k % 4 == gap - 1`
    /// (0: no gap) - bright except on the frames a 60 Hz sample may take.
    gap: usize,
    /// The window's width changed by 32 points every `resize` frames (0:
    /// never) - the guard's grid with it.
    resize: usize,
}

const fn pat(name: &'static str, which: f32, a: f32, b: f32, hz: f32) -> Pattern {
    Pattern {
        name,
        which,
        a,
        b,
        hz,
        moving: false,
        flick: 0,
        gap: 0,
        resize: 0,
    }
}

fn pattern_run(p: &Pattern, fps: f32, guard: bool, seconds: f32, vivid: bool) -> (Reading, usize) {
    let s = Scratch::new(&format!("pat-{}-{fps}-{guard}-{vivid}", p.name));
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    // (vivid motion as the settings keep it, once confirmed)
    let settings: &[u8] = if vivid {
        br#"{"hint_seen": true, "vivid_motion": true}"#
    } else {
        br#"{"hint_seen": true}"#
    };
    std::fs::write(s.0.join("config/settings.json"), settings).unwrap();
    let mut opts = options(&s);
    opts.synthetic = Some(if p.moving { 20_000 } else { 2000 });
    opts.hardware = false;
    opts.flash_guard = guard;
    opts.step = Some(1.0 / fps);
    let mut h = harness(opts, egui::vec2(W, H));
    settle(&mut h);
    if p.moving {
        let (c, s) = the_city_of(&mut h);
        let app = h.state_mut();
        app.camera.set_mode(axross_files_matrix::camera::Mode::Fly);
        app.look_from(
            c + vec3(-s * 0.45, 40.0, -s * 0.2),
            c + vec3(s * 0.5, 20.0, s * 0.2),
        );
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
        h.key_down(egui::Key::W);
    } else {
        h.state_mut().overview(false);
    }
    for _ in 0..(0.5 * fps) as usize {
        h.step();
        let _ = h.render();
    }
    let frames = ((seconds + 1.0) * fps) as usize;
    // (resized: the part of the window both sizes show)
    let mw = W - if p.resize > 0 { 32.0 } else { 0.0 };
    let mut m = M11::new(mw as usize, H as usize, fps);
    let mut veiled = 0;
    for k in 0..frames {
        let t = k as f32 / fps;
        let on = if let Some(phase) = k.checked_div(p.flick) {
            phase % 2 == 1
        } else {
            p.hz > 0.0
                && ((t * p.hz * 2.0 + 1e-3) as u32) % 2 == 1
                && (p.gap == 0 || k % 4 != p.gap - 1)
        };
        {
            let app = h.state_mut();
            app.test_signal = if on { 1.0 } else { 0.0 };
            app.test_pattern = [p.which, p.a, p.b];
        }
        if p.resize > 0 && k % p.resize == 0 {
            let wide = (k / p.resize).is_multiple_of(2);
            h.set_size(egui::vec2(if wide { W } else { W - 32.0 }, H));
        }
        h.step();
        let img = h.render().expect("rendered");
        if k >= fps as usize {
            if p.resize > 0 {
                m.push_rgba(&image::imageops::crop_imm(&img, 0, 0, mw as u32, H as u32).to_image());
            } else {
                m.push_rgba(&img);
            }
        }
        if h.state_mut().guard_veiling() {
            veiled += 1;
        }
        if std::env::var_os("AFM_PAT_SHOTS").is_some() && guard && k + 2 >= frames {
            let _ = support::shot(&mut h, &format!("pat-{}-{k}", p.name));
        }
    }
    (m.reading(), veiled)
}

/// Each picture: the meter must see it flash without the guard, and the
/// guard must keep what is shown within the rule (from its second second).
fn patterns_are_caught(list: &[Pattern], fps: f32) {
    patterns_are_caught_as(list, fps, false);
}

fn patterns_are_caught_as(list: &[Pattern], fps: f32, vivid: bool) {
    patterns_are_veiled_as(list, fps, vivid, false);
}

/// [`patterns_are_caught_as`], and (`must_veil`) the guard must have veiled
/// each - the picture held by the guard, not by chance.
fn patterns_are_veiled_as(list: &[Pattern], fps: f32, vivid: bool, must_veil: bool) {
    patterns_are_veiled_seen(list, fps, vivid, must_veil, true);
}

/// [`patterns_are_veiled_as`]; `one_seen`: at least one of them must be a
/// flash the meter sees unguarded.
fn patterns_are_veiled_seen(
    list: &[Pattern],
    fps: f32,
    vivid: bool,
    must_veil: bool,
    one_seen: bool,
) {
    if !support::gpu_available() {
        return;
    }
    let only = std::env::var("AFM_PAT_ONLY").ok();
    let mut bad = Vec::new();
    let mut seen = 0;
    for p in list {
        if only
            .as_deref()
            .is_some_and(|o| !o.split(',').any(|x| p.name.starts_with(x)))
        {
            continue;
        }
        // (both over 2.5 s: a strobe behind a flight is uneven at first -
        // over 1.5 s the half-strength one read C 4 unguarded, over 2 to
        // 2.5 s C 9 to 11: review 10)
        let (off, _) = pattern_run(p, fps, false, 2.5, vivid);
        let (on, veiled) = pattern_run(p, fps, true, 2.5, vivid);
        eprintln!(
            "{} at {fps} fps: guard off C {:?}, on C {:?} (P {:.2}), veiled {veiled} frames",
            p.name, off.c, on.c, on.p[0]
        );
        // (above 60 Hz the 60 Hz blend and the motion's blend calm a weak
        // strobe in flight: one the meter does not see flash unguarded -
        // the half-strength one at 240 Hz reads C 6 - must still be within
        // the rule; one it sees must be veiled)
        if !off.fails() && !must_veil {
            bad.push(format!("{}: the meter does not see it ({off:?})", p.name));
        }
        if on.fails() {
            bad.push(format!("{}: shown with the guard {:?}", p.name, on.c));
        }
        if must_veil && off.fails() && veiled == 0 {
            bad.push(format!("{}: never veiled (C {:?})", p.name, on.c));
        }
        seen += off.fails() as usize;
    }
    // (at least one of them a flash the meter sees, for the guard to catch)
    if must_veil && one_seen && only.is_none() && seen == 0 {
        bad.push("no picture flashed unguarded".into());
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Checkerboards reversing (a pattern reversal: as many checks turn dark as
/// light - no motion), from 2 to 24 checks across (240 to 20 pixels).
#[test]
fn checkerboards_reversing_are_caught() {
    patterns_are_caught(
        &[
            pat("checks-2-7.5Hz", 2.0, 2.0, 0.0, 7.5),
            pat("checks-4-7.5Hz", 2.0, 4.0, 0.0, 7.5),
            pat("checks-6-4Hz", 2.0, 6.0, 0.0, 4.0),
            pat("checks-6-7.5Hz", 2.0, 6.0, 0.0, 7.5),
            pat("checks-12-10Hz", 2.0, 12.0, 0.0, 10.0),
            pat("checks-12-15Hz", 2.0, 12.0, 0.0, 15.0),
            pat("checks-24-7.5Hz", 2.0, 24.0, 0.0, 7.5),
            pat("checks-24-30Hz", 2.0, 24.0, 0.0, 30.0),
        ],
        60.0,
    );
}

/// Vivid motion (the setting, outside the claimed guarantee) keeps the
/// guard: a strobe, a square, checkerboards and halves - still and behind
/// a boosted flight - are caught and veiled within the rule as in the
/// calm look.
#[test]
fn vivid_motion_keeps_the_guard() {
    let mut list = vec![
        pat("vivid-checks-4-7.5Hz", 2.0, 4.0, 0.0, 7.5),
        pat("vivid-checks-12-10Hz", 2.0, 12.0, 0.0, 10.0),
        pat("vivid-halves-7.5Hz", 5.0, 1.0, 0.5, 7.5),
        pat("vivid-whole-4Hz", 0.0, 0.0, 0.0, 4.0),
        pat("vivid-square-25%-10Hz", 1.0, 0.5, 0.25, 10.0),
    ];
    for (name, which, a, b, hz) in [
        ("vivid-flight+whole-4Hz", 0.0, 0.0, 0.0, 4.0),
        ("vivid-flight+checks-6-7.5Hz", 2.0, 6.0, 0.0, 7.5),
    ] {
        let mut p = pat(name, which, a, b, hz);
        p.moving = true;
        list.push(p);
    }
    patterns_are_caught_as(&list, 60.0, true);
}

/// Two halves in turn, a square, red, a part-strength strobe - and
/// flashes behind a boosted flight.
#[test]
fn halves_squares_red_and_flashes_in_flight_are_caught() {
    let mut list = vec![
        pat("halves-7.5Hz", 5.0, 1.0, 0.5, 7.5),
        pat("halves-band-7.5Hz", 5.0, 0.3, 0.5, 7.5),
        pat("whole-4Hz", 0.0, 0.0, 0.0, 4.0),
        pat("whole-20Hz", 0.0, 0.0, 0.0, 20.0),
        pat("square-25%-10Hz", 1.0, 0.5, 0.25, 10.0),
        pat("red-whole-10Hz", 3.0, 0.0, 0.0, 10.0),
        pat("red-square-10Hz", 4.0, 0.5, 0.25, 10.0),
        pat("half-strength-10Hz", 6.0, 0.5, 0.0, 10.0),
    ];
    list.extend(in_flight());
    patterns_are_caught(&list, 60.0);
}

/// Flashes behind a boosted flight: a half-strength and a three-quarter
/// strobe, the whole picture, a square, a checkerboard.
fn in_flight() -> Vec<Pattern> {
    [
        ("flight+half-strength-5Hz", 6.0, 0.5, 0.0, 5.0),
        ("flight+three-quarters-5Hz", 6.0, 0.75, 0.0, 5.0),
        ("flight+whole-4Hz", 0.0, 0.0, 0.0, 4.0),
        ("flight+square-10Hz", 1.0, 0.5, 0.25, 10.0),
        ("flight+checks-6-7.5Hz", 2.0, 6.0, 0.0, 7.5),
    ]
    .into_iter()
    .map(|(name, which, a, b, hz)| {
        let mut p = pat(name, which, a, b, hz);
        p.moving = true;
        p
    })
    .collect()
}

/// The flashes in flight at 120 and 240 frames a second: above 60 Hz the
/// frame as shown is blended with the last ones (as a 60 Hz display shows
/// it), and the guard must still tell a flash from the view's motion and
/// veil it - every picture the meter sees flash unguarded veiled, and all
/// of them within the rule with the guard (review 10: at 120 and 240 Hz
/// the strobe read C 11, the checkerboard 31, the square 21 - none
/// veiled).
/// Flicker at the frame rate - every frame bright and dark in turn (two
/// and two at 240 Hz) - still and, at 120 Hz, behind a flight; at 240 Hz
/// a 5 Hz strobe dark on every fourth frame, in each of the four phases
/// (bright on every frame but those a sixtieth-of-a-second sample may
/// take). The guard takes a frame every sixtieth of a second and every
/// frame as shown: what the meter sees flash is veiled, all within the
/// rule (review 11: C 75 at 75 Hz, 25 at 120 - 120 in flight - 25 at 240,
/// 30 for the strobe in one phase, none veiled).
fn frame_rate_flicker(fps: f32) -> Vec<Pattern> {
    let mut list = Vec::new();
    let mut flick = |name: &'static str, n: usize, moving: bool| {
        let mut p = pat(name, 0.0, 0.0, 0.0, 0.0);
        p.flick = n;
        p.moving = moving;
        list.push(p);
    };
    flick("flicker-1-1", 1, false);
    if fps == 120.0 {
        flick("flight+flicker-1-1", 1, true);
    }
    if fps == 240.0 {
        flick("flicker-2-2", 2, false);
        for (gap, name) in [
            (1, "strobe-5Hz-dark-phase-0"),
            (2, "strobe-5Hz-dark-phase-1"),
            (3, "strobe-5Hz-dark-phase-2"),
            (4, "strobe-5Hz-dark-phase-3"),
        ] {
            let mut p = pat(name, 0.0, 0.0, 0.0, 5.0);
            p.gap = gap;
            list.push(p);
        }
    }
    list
}

fn frame_rate_flicker_at(fps: f32) {
    // (a flicker the screen's blend leaves under the meter's step needs no
    // veil - at 144 Hz and over a frame's flicker reads C 0 unguarded)
    patterns_are_veiled_seen(&frame_rate_flicker(fps), fps, false, true, false);
}

#[test]
fn flicker_at_the_frame_rate_is_caught_at_60_and_75_hz() {
    frame_rate_flicker_at(60.0);
    frame_rate_flicker_at(75.0);
}

#[test]
fn flicker_at_the_frame_rate_is_caught_at_120_hz() {
    frame_rate_flicker_at(120.0);
}

#[test]
fn flicker_at_the_frame_rate_is_caught_at_144_and_165_hz() {
    frame_rate_flicker_at(144.0);
    frame_rate_flicker_at(165.0);
}

#[test]
fn flicker_at_the_frame_rate_is_caught_at_240_hz() {
    frame_rate_flicker_at(240.0);
}

/// A 5 Hz strobe of the whole picture at 240 Hz while the window is
/// resized every 8 frames (its width by 32 points, the guard's grid with
/// it): the veil is held over the new grid until the guard has seen it
/// again (review 11: each new grid began without a veil - C 21, none
/// veiled).
#[test]
fn a_resized_window_keeps_its_veil() {
    let mut p = pat("strobe-5Hz-resized", 0.0, 0.0, 0.0, 5.0);
    p.resize = 8;
    patterns_are_veiled_as(&[p], 240.0, false, true);
}

#[test]
fn flashes_in_flight_are_caught_at_120_hz() {
    patterns_are_veiled_as(&in_flight(), 120.0, false, true);
}

#[test]
fn flashes_in_flight_are_caught_at_240_hz() {
    patterns_are_veiled_as(&in_flight(), 240.0, false, true);
}

/// What a scenario of ordinary use does each frame (`k` from 0).
type Act = fn(&mut Harness<'static, App>, usize, f32);

/// Frames in which the guard (on or off) veiled any part of the picture
/// while `act` ran for `seconds` (after two calm seconds), in a window of
/// `size` at `fps` (every frame rendered, as the guard sees them), and the
/// meter's reading of what was shown when asked for.
#[allow(clippy::too_many_arguments)]
fn veiled_with(
    files: usize,
    fps: f32,
    size: egui::Vec2,
    name: &str,
    seconds: f32,
    setup: Act,
    act: Act,
    guard: bool,
    metered: bool,
) -> (usize, Option<Reading>) {
    let s = Scratch::new(&format!("veil-{name}-{files}-{fps}-{}-{guard}", size.x));
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(s.0.join("config/settings.json"), br#"{"hint_seen": true}"#).unwrap();
    let mut opts = options(&s);
    opts.synthetic = Some(files);
    opts.hardware = false;
    opts.fixed_lod = false;
    // (the adaptive detail under a slow frame, as the wall clock of a
    // software renderer says - the same on a busy machine as on an idle one)
    opts.lod_frame_ms = Some(25.0);
    // (AFM_NO_GUARD=1 with AFM_VEIL_METER=1: what the scene shows unguarded)
    opts.flash_guard = guard;
    opts.step = Some(1.0 / fps);
    let mut h = harness(opts, size);
    settle(&mut h);
    setup(&mut h, 0, fps);
    for _ in 0..(2.0 * fps) as usize {
        h.step();
        let _ = h.render();
    }
    let calm = !h.state_mut().guard_veiling();
    let mut v = 0;
    // (AFM_VEIL_METER=1: what is shown read by the meter too)
    let mut meter = metered.then(|| M11::new(size.x as usize, size.y as usize, fps));
    let seconds = std::env::var("AFM_VEIL_SECONDS")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
        .unwrap_or(seconds);
    for k in 0..(seconds * fps) as usize {
        act(&mut h, k, fps);
        h.step();
        let every = std::env::var("AFM_VEIL_EVERY")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(6);
        let img = if std::env::var_os("AFM_VEIL_SHOTS").is_some() && k % every == 0 {
            support::shot(&mut h, &format!("veil-{name}-{files}-{k:03}"))
        } else {
            h.render().expect("rendered")
        };
        if let Some(m) = meter.as_mut()
            && img.width() as f32 == size.x
            && img.height() as f32 == size.y
        {
            m.push_rgba(&img);
        }
        if h.state_mut().guard_veiling() {
            v += 1;
        }
        if std::env::var_os("AFM_VEIL_SHOTS").is_some() && k % 10 == 0 {
            let app = h.state_mut();
            eprintln!(
                "{name} {k}: motion {:.2} pos {:?} speed {:.1}",
                app.motion,
                app.camera.pos,
                app.camera.vel.length()
            );
        }
    }
    let reading = meter.map(|mut m| m.reading());
    eprintln!(
        "{name} at {files} files, {fps} fps, {}x{}: calm before {calm}; veiled in {v} of {} frames{}",
        size.x,
        size.y,
        (seconds * fps) as usize,
        reading.map_or(String::new(), |r| format!("; meter {r:?}"))
    );
    (v, reading)
}

fn the_city_of(h: &mut Harness<'static, App>) -> (axross_files_matrix::math::Vec3, f32) {
    h.state_mut()
        .islands
        .iter()
        .find_map(|i| {
            i.city
                .as_ref()
                .filter(|c| c.ring != axross_files_matrix::city::Ring::Hardware)
        })
        .map(|c| (c.center(), c.side()))
        .unwrap()
}

fn high_over_the_city(h: &mut Harness<'static, App>, _: usize, _: f32) {
    let (c, s) = the_city_of(h);
    let app = h.state_mut();
    app.camera.set_mode(axross_files_matrix::camera::Mode::Fly);
    app.look_from(
        c + vec3(-s * 0.45, 150.0, -s * 0.2),
        c + vec3(s * 0.5, 0.0, s * 0.2),
    );
}

fn in_a_street(h: &mut Harness<'static, App>, _: usize, _: f32) {
    let (c, s) = the_city_of(h);
    let app = h.state_mut();
    app.camera.set_mode(axross_files_matrix::camera::Mode::Fly);
    app.look_from(
        c + vec3(s * 0.11, 6.0, -s * 0.07),
        c + vec3(s * 0.4, 6.0, s * 0.2),
    );
}

fn first_view(_: &mut Harness<'static, App>, _: usize, _: f32) {}

fn with_hits(h: &mut Harness<'static, App>, _: usize, _: f32) {
    h.state_mut().run_search("*.iso");
    h.state_mut().finish_search();
}

fn fly(h: &mut Harness<'static, App>, k: usize, _: f32) {
    if k == 0 {
        h.key_down(egui::Key::W);
    }
}

fn boost(h: &mut Harness<'static, App>, k: usize, _: f32) {
    if k == 0 {
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
        h.key_down(egui::Key::W);
    }
}

fn next_hit(h: &mut Harness<'static, App>, k: usize, _: f32) {
    if k == 0 {
        h.state_mut().next_hit(false);
    }
}

fn teleports(h: &mut Harness<'static, App>, k: usize, fps: f32) {
    // a teleport every 1.5 s to the city's districts
    if k.is_multiple_of((1.5 * fps) as usize) {
        let app = h.state_mut();
        let i = app.islands.iter().position(|x| x.hw.is_none()).unwrap();
        let kids: Vec<u32> = app.islands[i]
            .tree
            .root()
            .children
            .iter()
            .copied()
            .take(8)
            .collect();
        let n = kids[(k / (1.5 * fps) as usize) % kids.len()];
        app.teleport_to(i, n);
    }
}

fn orbit(h: &mut Harness<'static, App>, _: usize, fps: f32) {
    // an orbit drag of 90 degrees a second
    let app = h.state_mut();
    app.auto_frame = false;
    app.camera.mode = axross_files_matrix::camera::Mode::Orbit;
    app.camera.yaw += 90f32.to_radians() / fps;
    let (t, d) = (app.camera.target, app.camera.distance);
    app.camera.pos =
        t - axross_files_matrix::camera::forward_of(app.camera.yaw, app.camera.pitch) * d;
}

fn home_from_the_map(h: &mut Harness<'static, App>, k: usize, _: f32) {
    if k == 0 {
        h.state_mut().overview(false);
    }
    if k == 2 {
        h.state_mut().home();
    }
}

fn wheel(h: &mut Harness<'static, App>, k: usize, fps: f32) {
    // the wheel a notch a frame, in for 0.8 s and out again, over the
    // picture's middle
    if k == 0 {
        h.state_mut().home();
    }
    if k < (1.0 * fps) as usize {
        return;
    }
    // (a notch every sixtieth of a second, whatever the frame rate: a
    // wheel spun hard - a screen at 120 Hz does not turn it faster)
    let every = (fps / 60.0).round().max(1.0) as usize;
    if !k.is_multiple_of(every) {
        return;
    }
    let mid = h.ctx.content_rect().center();
    h.hover_at(mid);
    let dir = if ((k as f32 / fps / 0.8) as usize).is_multiple_of(2) {
        1.0
    } else {
        -1.0
    };
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, dir),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    });
}

fn wheel_spun(h: &mut Harness<'static, App>, k: usize, fps: f32) {
    // the wheel spun freely: 240 notches a second at any frame rate (a
    // notch a frame at 240 Hz, four at 60), in for 0.8 s and out again,
    // over the picture's middle (review 9: C 11 at 240 Hz in the
    // half-screen window)
    wheel_lines(h, k, fps, 240.0);
}

fn wheel_spun_hard(h: &mut Harness<'static, App>, k: usize, fps: f32) {
    // the same, two lines a notch: 480 lines a second (review 9: C 10 at
    // 240 Hz in the smallest window, twice)
    wheel_lines(h, k, fps, 480.0);
}

fn wheel_lines(h: &mut Harness<'static, App>, k: usize, fps: f32, per_second: f32) {
    if k == 0 {
        h.state_mut().home();
    }
    if k < (1.0 * fps) as usize {
        return;
    }
    let mid = h.ctx.content_rect().center();
    h.hover_at(mid);
    let dir = if ((k as f32 / fps / 0.8) as usize).is_multiple_of(2) {
        1.0
    } else {
        -1.0
    };
    h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, dir * per_second / fps),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: egui::Modifiers::NONE,
    });
}

fn look_shake(h: &mut Harness<'static, App>, k: usize, fps: f32) {
    // the mouse thrown about: 120 degrees a second, turning back every
    // 0.3 s, with a nod
    let d = if ((k as f32 / fps / 0.3) as usize).is_multiple_of(2) {
        1.0
    } else {
        -1.0
    };
    let app = h.state_mut();
    app.camera.yaw += d * 120f32.to_radians() / fps;
    app.camera.pitch = (app.camera.pitch + d * 40f32.to_radians() / fps).clamp(-1.2, 0.6);
}

fn over_the_roofs(h: &mut Harness<'static, App>, _: usize, _: f32) {
    let (c, s) = the_city_of(h);
    let app = h.state_mut();
    app.camera.set_mode(axross_files_matrix::camera::Mode::Fly);
    app.look_from(
        c + vec3(-s * 0.1, 40.0, s * 0.1),
        c + vec3(s * 0.3, 10.0, -s * 0.2),
    );
}

fn turn_left(h: &mut Harness<'static, App>, k: usize, _: f32) {
    // Q held: a steady spin (45 degrees a second)
    if k == 0 {
        h.key_down(egui::Key::Q);
    }
}

fn turn_right_fast(h: &mut Harness<'static, App>, k: usize, _: f32) {
    // Shift+E held: the faster spin (80 degrees a second)
    if k == 0 {
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::SHIFT));
        h.key_down(egui::Key::E);
    }
}

fn size_switch(h: &mut Harness<'static, App>, k: usize, fps: f32) {
    // B: the heights grow into true size, and back two seconds later
    if k == 0 {
        h.state_mut()
            .set_size_mode(axross_files_matrix::layout::SizeMode::True);
    }
    if k == (2.0 * fps) as usize {
        h.state_mut()
            .set_size_mode(axross_files_matrix::layout::SizeMode::Skyline);
    }
    h.state_mut().pump(std::time::Duration::from_millis(20));
}

fn colour_switch(h: &mut Harness<'static, App>, k: usize, fps: f32) {
    // P pressed twice a second: by access, by type, ...
    if k.is_multiple_of((fps * 0.5) as usize) {
        let app = h.state_mut();
        let next = match app.color_mode() {
            axross_files_matrix::city::ColorMode::Type => {
                axross_files_matrix::city::ColorMode::Access
            }
            axross_files_matrix::city::ColorMode::Access => {
                axross_files_matrix::city::ColorMode::Type
            }
        };
        app.set_color_mode(next);
    }
    h.state_mut().pump(std::time::Duration::from_millis(20));
}

fn colour_key_held(h: &mut Harness<'static, App>, k: usize, fps: f32) {
    // P held (a key's repeat): pressed every 0.15 s
    if k.is_multiple_of((fps * 0.15).round().max(1.0) as usize) {
        let app = h.state_mut();
        let next = match app.color_mode() {
            axross_files_matrix::city::ColorMode::Type => {
                axross_files_matrix::city::ColorMode::Access
            }
            axross_files_matrix::city::ColorMode::Access => {
                axross_files_matrix::city::ColorMode::Type
            }
        };
        app.set_color_mode(next);
    }
    h.state_mut().pump(std::time::Duration::from_millis(20));
}

/// P held: the looks change at most twice a second (each a blend of the
/// whole picture), and the picture unguarded is well within the strict
/// per-pixel reading (it was 0.244 of a limit of 0.25 at a change every
/// 0.15 s).
#[test]
fn a_held_colour_key_changes_the_look_twice_a_second_at_most() {
    if !support::gpu_available() {
        return;
    }
    let size = egui::vec2(960.0, 600.0);
    let (v, r) = veiled_with(
        20_000,
        30.0,
        size,
        "colour-key-held",
        4.0,
        first_view,
        colour_key_held,
        false,
        true,
    );
    let r = r.expect("metered");
    assert_eq!(v, 0);
    assert!(!r.fails(), "{r:?}");
    assert!(r.p[0] < 0.15, "per-pixel {:?}", r.p);
}

const SCENARIOS: [(&str, f32, Act, Act); 13] = [
    ("fly", 4.0, high_over_the_city, fly),
    ("boost", 3.0, high_over_the_city, boost),
    ("street", 4.0, in_a_street, fly),
    ("next-hit", 4.0, with_hits, next_hit),
    ("teleports", 4.5, first_view, teleports),
    ("orbit", 4.0, first_view, orbit),
    ("home", 4.0, first_view, home_from_the_map),
    ("wheel", 6.0, first_view, wheel),
    ("look-shake", 4.0, over_the_roofs, look_shake),
    ("turn-q", 4.0, over_the_roofs, turn_left),
    ("turn-shift-e", 4.0, in_a_street, turn_right_fast),
    ("size-switch", 4.0, first_view, size_switch),
    ("colour-switch", 4.0, first_view, colour_switch),
];

fn ordinary_use_is_never_veiled(files: usize, fps: f32) {
    ordinary_use_is_never_veiled_in(files, fps, egui::vec2(1280.0, 800.0));
}

fn ordinary_use_is_never_veiled_in(files: usize, fps: f32, size: egui::Vec2) {
    if !support::gpu_available() {
        return;
    }
    let only = std::env::var("AFM_VEIL_ONLY").ok();
    let mut bad = Vec::new();
    for (name, seconds, setup, act) in SCENARIOS {
        if only
            .as_deref()
            .is_some_and(|o| !o.split(',').any(|x| x == name))
        {
            continue;
        }
        // (what is shown - veiled or not - held to the meter always)
        let guard = std::env::var_os("AFM_NO_GUARD").is_none();
        let (v, shown) = veiled_with(files, fps, size, name, seconds, setup, act, guard, true);
        if let Some(r) = shown.filter(|r| r.fails()) {
            bad.push(format!("{name}: as shown C {:?}", r.c));
        }
        if v > 0 {
            // (veiled: only where the picture, unguarded, flashes by the
            // independent meter - then the veil is the guard's job)
            let (_, r) = veiled_with(files, fps, size, name, seconds, setup, act, false, true);
            match r {
                Some(r) if r.fails() => eprintln!(
                    "{name}: veiled {v} frames where the picture unguarded flashes by the meter ({:?}): the guard's job",
                    r.c
                ),
                _ => bad.push(format!("{name}: {v} frames (the meter unguarded: {r:?})")),
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{files} files at {fps} fps, {size:?}: veiled in {bad:?}"
    );
}

#[test]
fn ordinary_use_is_never_veiled_in_a_small_window_200k_60fps() {
    // (the smallest window the program allows)
    ordinary_use_is_never_veiled_in(200_000, 60.0, egui::vec2(640.0, 420.0));
}

#[test]
fn ordinary_use_is_never_veiled_20k_30fps() {
    ordinary_use_is_never_veiled(20_000, 30.0);
}

#[test]
fn ordinary_use_is_never_veiled_200k_30fps() {
    ordinary_use_is_never_veiled(200_000, 30.0);
}

/// The slower ones (AFM_BIG=1): 60 frames a second, and two million files.
fn big() -> bool {
    let on = std::env::var_os("AFM_BIG").is_some();
    if !on {
        eprintln!("SKIPPED: AFM_BIG=1 runs the 60 fps and 2M flights");
    }
    on
}

#[test]
fn ordinary_use_is_never_veiled_20k_60fps() {
    if big() {
        ordinary_use_is_never_veiled(20_000, 60.0);
    }
}

#[test]
fn ordinary_use_is_never_veiled_200k_60fps() {
    if big() {
        ordinary_use_is_never_veiled(200_000, 60.0);
    }
}

#[test]
fn ordinary_use_is_never_veiled_2m_30fps() {
    if big() {
        ordinary_use_is_never_veiled(2_000_000, 30.0);
    }
}

#[test]
fn ordinary_use_is_never_veiled_2m_60fps() {
    if big() {
        ordinary_use_is_never_veiled(2_000_000, 60.0);
    }
}

/// The look of the 3D view: its mean luminance, its contrast (the
/// luminance's standard deviation) and the share of pixels brighter than
/// 0.2 - the bars, the panels and the status line left out.
fn look_of(img: &image::RgbaImage) -> (f32, f32, f32) {
    let (w, h) = (img.width(), img.height());
    let (mut s, mut s2, mut bright, mut n) = (0.0f64, 0.0f64, 0u32, 0u32);
    for y in 40..h - 32 {
        for x in 0..w {
            if x < 210 && y > h - 265 {
                continue;
            }
            let p = img.get_pixel(x, y);
            let l = (0.2126 * support::m11::lin(p[0])
                + 0.7152 * support::m11::lin(p[1])
                + 0.0722 * support::m11::lin(p[2])) as f64;
            s += l;
            s2 += l * l;
            if l > 0.2 {
                bright += 1;
            }
            n += 1;
        }
    }
    let m = s / n as f64;
    (
        m as f32,
        (s2 / n as f64 - m * m).max(0.0).sqrt() as f32,
        bright as f32 / n as f32,
    )
}

/// A flight keeps the city's look: in flight the picture keeps at least
/// half its mean light and 40 % of the contrast it has standing still at
/// the same place (what streams past is calmed to its mean light - no dark
/// or grey picture in motion).
#[test]
fn flight_keeps_the_look_of_the_city() {
    if !support::gpu_available() {
        return;
    }
    let fps = 30.0;
    let s = Scratch::new("look-in-flight");
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(s.0.join("config/settings.json"), br#"{"hint_seen": true}"#).unwrap();
    let mut opts = options(&s);
    opts.synthetic = Some(200_000);
    opts.hardware = false;
    opts.fixed_lod = false;
    // (the adaptive detail under a slow frame, as the wall clock of a
    // software renderer says - the same on a busy machine as on an idle one)
    opts.lod_frame_ms = Some(25.0);
    opts.step = Some(1.0 / fps);
    let mut h = harness(opts, egui::vec2(1280.0, 800.0));
    settle(&mut h);
    let (c, side) = the_city_of(&mut h);
    // (the pointer at the edge: no hover light)
    h.hover_at(egui::pos2(1275.0, 400.0));
    let mut bad = Vec::new();
    for (name, from, to, turn, held) in [
        (
            "roofs-60m",
            c + vec3(-side * 0.45, 60.0, -side * 0.2),
            c + vec3(side * 0.5, 20.0, side * 0.2),
            false,
            true,
        ),
        (
            "high-150m",
            c + vec3(-side * 0.45, 150.0, -side * 0.2),
            c + vec3(side * 0.5, 0.0, side * 0.2),
            false,
            true,
        ),
        (
            "turn-90deg-s",
            c + vec3(-side * 0.3, 45.0, side * 0.25),
            c + vec3(side * 0.2, 10.0, -side * 0.1),
            true,
            false,
        ),
    ] {
        {
            let app = h.state_mut();
            app.camera.set_mode(axross_files_matrix::camera::Mode::Fly);
            app.look_from(from, to);
        }
        for _ in 0..60 {
            h.step();
            let _ = h.render();
        }
        if !turn {
            h.key_down(egui::Key::W);
        }
        let mut moving = None;
        for k in 1..=75 {
            if turn {
                h.state_mut().camera.yaw += 90f32.to_radians() / fps;
            }
            h.step();
            if k == 75 {
                moving = Some(support::shot(&mut h, &format!("look-{name}-moving")));
            } else {
                let _ = h.render();
            }
        }
        // the same view a frame later, standing still (the rain, the code
        // on the towers, the clock all as they were)
        h.key_up(egui::Key::W);
        let motion = h.state_mut().motion;
        {
            let app = h.state_mut();
            app.camera.vel = axross_files_matrix::math::Vec3::ZERO;
            app.test_still = true;
        }
        h.step();
        let still = support::shot(&mut h, &format!("look-{name}-still"));
        h.state_mut().test_still = false;
        let (a, b) = (look_of(&moving.unwrap()), look_of(&still));
        let (contrast, bright) = (a.1 / b.1.max(1e-6), a.2 / b.2.max(1e-6));
        eprintln!(
            "{name}: motion {motion:.2}; in flight against still: mean x{:.2}, contrast x{contrast:.2}, bright pixels x{bright:.2}",
            a.0 / b.0.max(1e-6)
        );
        // (fast motion trades the fine sparkle - lit windows, specks, the
        // outlines' glow - for its mean light, and blends the picture a
        // little with its slow average: at 120 frames a second that
        // sparkle flashed by the meter. The city keeps its light and
        // half its contrast: no dark or grey mush)
        let mean = a.0 / b.0.max(1e-6);
        if held && (contrast < 0.4 || mean < 0.5) {
            bad.push(format!(
                "{name}: mean x{mean:.2}, contrast x{contrast:.2}, bright x{bright:.2}"
            ));
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

/// How calm the picture is: the frames cut into cells of 16 x 16 pixels
/// (the 3D view only), each cell's mean luminance followed; a flicker is a
/// cell that changes by more than `T` one way and right back (within two
/// frames) - what motion does not do at the speed these flights go.
struct Calm {
    cols: usize,
    rows: usize,
    last: Vec<f32>,
    delta: Vec<f32>,
    flickers: usize,
    frames: usize,
}

impl Calm {
    const T: f32 = 0.012;

    fn new(img: &image::RgbaImage) -> Calm {
        let (cols, rows) = (img.width() as usize / 16, (img.height() as usize - 72) / 16);
        Calm {
            cols,
            rows,
            last: Vec::new(),
            delta: vec![0.0; cols * rows],
            flickers: 0,
            frames: 0,
        }
    }

    fn push(&mut self, img: &image::RgbaImage) {
        let mut cells = vec![0f32; self.cols * self.rows];
        for (k, c) in cells.iter_mut().enumerate() {
            let (cx, cy) = (k % self.cols, k / self.cols);
            let mut s = 0.0;
            for y in 0..16 {
                for x in 0..16 {
                    let p = img.get_pixel((cx * 16 + x) as u32, (40 + cy * 16 + y) as u32);
                    s += 0.2126 * support::m11::lin(p[0])
                        + 0.7152 * support::m11::lin(p[1])
                        + 0.0722 * support::m11::lin(p[2]);
                }
            }
            *c = s / 256.0;
        }
        if !self.last.is_empty() {
            // (the change the camera's motion does not explain: each cell
            // against the last frame's cell its 3 x 3 neighbourhood lines
            // up with best, two cells either way)
            let (cols, rows) = (self.cols as i32, self.rows as i32);
            let at = |v: &[f32], x: i32, y: i32| {
                v[(y.clamp(0, rows - 1) * cols + x.clamp(0, cols - 1)) as usize]
            };
            let mut moved = vec![0f32; cells.len()];
            for (k, m) in moved.iter_mut().enumerate() {
                let (x, y) = ((k % self.cols) as i32, (k / self.cols) as i32);
                let mut best = (f32::MAX, 0.0);
                for dy in -2..=2 {
                    for dx in -2..=2 {
                        let mut cost = 0.0;
                        for oy in -1..=1 {
                            for ox in -1..=1 {
                                cost += (at(&cells, x + ox, y + oy)
                                    - at(&self.last, x + ox - dx, y + oy - dy))
                                .abs();
                            }
                        }
                        if cost < best.0 {
                            best = (cost, cells[k] - at(&self.last, x - dx, y - dy));
                        }
                    }
                }
                *m = best.1;
            }
            for k in 0..cells.len() {
                let d = moved[k];
                if d.abs() > Self::T
                    && self.delta[k].abs() > Self::T
                    && d.signum() != self.delta[k].signum()
                {
                    self.flickers += 1;
                    self.delta[k] = 0.0;
                } else {
                    self.delta[k] = if d.abs() > Self::T {
                        d
                    } else {
                        self.delta[k] * 0.5
                    };
                }
            }
        }
        self.last = cells;
        self.frames += 1;
    }

    /// Flickers per second per thousand cells.
    fn rate(&self, fps: f32) -> f32 {
        self.flickers as f32 / (self.frames.max(1) as f32 / fps) / (self.cols * self.rows) as f32
            * 1000.0
    }
}

/// High over the city looking down - climbing slowly, then hovering: the
/// picture below stays calm (no district flipping between a block and its
/// buildings, no boxes chosen differently from frame to frame).
fn high_up_is_calm(files: usize) {
    if !support::gpu_available() {
        return;
    }
    let fps = 30.0;
    let s = Scratch::new(&format!("calm-high-{files}"));
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(s.0.join("config/settings.json"), br#"{"hint_seen": true}"#).unwrap();
    let mut opts = options(&s);
    opts.synthetic = Some(files);
    opts.hardware = false;
    opts.fixed_lod = false;
    // (the adaptive detail under a slow frame, as the wall clock of a
    // software renderer says - the same on a busy machine as on an idle one)
    opts.lod_frame_ms = Some(25.0);
    opts.step = Some(1.0 / fps);
    let mut h = harness(opts, egui::vec2(960.0, 600.0));
    settle(&mut h);
    let (c, side) = the_city_of(&mut h);
    h.hover_at(egui::pos2(955.0, 300.0));
    let mut bad = Vec::new();
    for (name, from, to, frames) in [
        // a slow climb from the roofs to high above, looking down
        ("climb", 40.0, side * 0.6, 150usize),
        // hovering high up: the camera all but still
        ("hover", side * 0.45, side * 0.4502, 150),
    ] {
        let mut calm: Option<Calm> = None;
        for k in 0..frames + 20 {
            let y = from + (to - from) * (k.saturating_sub(20) as f32 / frames as f32);
            {
                let app = h.state_mut();
                app.camera.set_mode(axross_files_matrix::camera::Mode::Fly);
                let eye = c + vec3(-side * 0.1, y, side * 0.15);
                app.look_from(eye, c + vec3(side * 0.05, 0.0, -side * 0.05));
            }
            h.step();
            let img = if k + 1 == frames + 20 {
                support::shot(&mut h, &format!("calm-{name}-{files}"))
            } else {
                h.render().expect("rendered")
            };
            if k >= 20 {
                calm.get_or_insert_with(|| Calm::new(&img)).push(&img);
            }
        }
        let calm = calm.unwrap();
        let rate = calm.rate(fps);
        eprintln!(
            "{name} at {files} files: {} flickers in {} frames, {rate:.2} a second per thousand cells",
            calm.flickers, calm.frames
        );
        // (hovering: none at all, give or take a cell - what changes there
        // is no motion; climbing, cells change as towers pass through them:
        // said, for the record)
        if name == "hover" && rate > 0.5 {
            bad.push(format!("{name}: {rate:.2}"));
        }
    }
    assert!(bad.is_empty(), "{files} files: {bad:?}");
}

#[test]
fn high_up_is_calm_20k() {
    high_up_is_calm(20_000);
}

#[test]
fn high_up_is_calm_200k() {
    high_up_is_calm(200_000);
}

#[test]
fn high_up_is_calm_2m() {
    if big() {
        high_up_is_calm(2_000_000);
    }
}

/// The demo's town flown through, turned in and toured: no frame veiled,
/// and what is shown within the rule.
#[test]
fn the_demo_is_never_veiled() {
    if !support::gpu_available() {
        return;
    }
    let fps = 30.0;
    let mut bad = Vec::new();
    let tour_seconds = std::env::var("AFM_TOUR_SECONDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(20.0);
    for (name, seconds, tour) in [("tour", tour_seconds, true), ("fly-and-turn", 6.0, false)] {
        let s = Scratch::new(&format!("demo-veil-{name}"));
        std::fs::create_dir_all(s.0.join("config")).unwrap();
        std::fs::write(s.0.join("config/settings.json"), br#"{"hint_seen": true}"#).unwrap();
        let mut opts = options(&s);
        opts.demo = true;
        opts.demo_scale = 0.3;
        // (AFM_NO_GUARD: the town as drawn, the meter's P read on it)
        opts.flash_guard = std::env::var_os("AFM_NO_GUARD").is_none();
        opts.fixed_lod = false;
        // (the adaptive detail under a slow frame, as the wall clock of a
        // software renderer says - the same on a busy machine as on an idle one)
        opts.lod_frame_ms = Some(25.0);
        opts.step = Some(1.0 / fps);
        let mut h = harness(opts, egui::vec2(1280.0, 800.0));
        settle(&mut h);
        if !tour {
            h.state_mut().tour = None;
            let (c, side) = the_city_of(&mut h);
            let app = h.state_mut();
            app.camera.set_mode(axross_files_matrix::camera::Mode::Fly);
            app.look_from(c + vec3(-side * 0.4, 50.0, 0.0), c);
        }
        for _ in 0..(2.0 * fps) as usize {
            h.step();
            let _ = h.render();
        }
        let first = h.render().expect("rendered");
        let mut m = M11::new(first.width() as usize, first.height() as usize, fps);
        let mut v = 0;
        for k in 0..(seconds * fps) as usize {
            if !tour {
                if k == 0 {
                    h.key_down(egui::Key::W);
                }
                if k == (3.0 * fps) as usize {
                    h.key_up(egui::Key::W);
                    h.key_down(egui::Key::Q);
                }
            }
            h.step();
            let img = h.render().expect("rendered");
            m.push_rgba(&img);
            if h.state_mut().guard_veiling() {
                v += 1;
            }
            if k == 45 && std::env::var_os("AFM_SHOTS").is_some() {
                let _ = support::shot(&mut h, &format!("demo-{name}"));
            }
        }
        let r = m.reading();
        eprintln!("demo {name}: veiled {v} frames, meter {r:?}");
        if v > 0 || r.fails() {
            bad.push(format!("{name}: veiled {v}, meter {:?}", r.c));
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

/// What a display at `fps` frames a second shows, held to the meter
/// whether the guard veils or not (the picture as shown): ordinary use -
/// a flight, a boosted flight, Q and Shift+E held, the wheel, teleports -
/// over a city of 200 000 files in a window of `size`. Real screens run
/// at 60 to 240 Hz: fine detail streaming past at 30 frames a second is
/// sampled too coarsely to show what they show. AFM_RATES_ONLY=boost,...
/// runs some; AFM_RATES_SECONDS the metered seconds (3).
fn shown_within_the_rule_at(fps: f32, size: egui::Vec2) {
    shown_within_the_rule_in(fps, size, None, true);
}

/// [`shown_within_the_rule_at`] in a design (None: the default, Matrix),
/// with the flash guard or without it (`guard`: the designs must keep the
/// rule by themselves - the guard is a net, not the design). A design is
/// flown through as well (curved flights to search hits, one every 3 s)
/// and switched (a design asked for every 0.15 s, round the three).
/// "DESIGN+low": the design in its low detail (one sample a pixel).
fn shown_within_the_rule_in(fps: f32, size: egui::Vec2, design: Option<&str>, guard: bool) {
    let low = design.is_some_and(|d| d.ends_with("+low"));
    let design = design.map(|d| d.trim_end_matches("+low"));
    if !support::gpu_available() {
        return;
    }
    let s = Scratch::new(&format!(
        "rates-{fps}-{}-{}{}-{guard}",
        size.x,
        design.unwrap_or("default"),
        if low { "-low" } else { "" }
    ));
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    let settings = match design {
        Some(d) => format!(r#"{{"hint_seen": true, "theme": "{d}", "low_detail": {low}}}"#),
        None => r#"{"hint_seen": true}"#.to_string(),
    };
    std::fs::write(s.0.join("config/settings.json"), settings).unwrap();
    let mut opts = options(&s);
    opts.synthetic = Some(200_000);
    opts.hardware = false;
    opts.fixed_lod = false;
    // (the adaptive detail under a slow frame, as the wall clock of a
    // software renderer says - the same on a busy machine as on an idle one)
    opts.lod_frame_ms = Some(25.0);
    opts.flash_guard = guard;
    opts.step = Some(1.0 / fps);
    let mut h = harness(opts, size);
    settle(&mut h);
    if let Some(d) = design {
        assert_eq!(h.state_mut().design(), d);
        assert_eq!(h.state_mut().settings.low_detail, low);
    }
    let only = std::env::var("AFM_RATES_ONLY").ok();
    let seconds: f32 = std::env::var("AFM_RATES_SECONDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3.0);
    let mut scenarios: Vec<(&str, Act, Act)> = vec![
        ("fly", high_over_the_city, fly),
        ("boost", high_over_the_city, boost),
        ("turn-q", over_the_roofs, turn_left),
        ("turn-shift-e", in_a_street, turn_right_fast),
        ("wheel", first_view, wheel),
        ("wheel-240", first_view, wheel_spun),
        ("wheel-480", first_view, wheel_spun_hard),
        ("teleports", first_view, teleports),
    ];
    if design.is_some() {
        scenarios.push(("flythrough", with_hits, flights_to_hits));
        scenarios.push(("switch", first_view, designs_switched));
    }
    let mut bad = Vec::new();
    let mut worst = 0;
    for (name, setup, act) in scenarios {
        if only
            .as_deref()
            .is_some_and(|o| !o.split(',').any(|x| x == name))
        {
            continue;
        }
        // (from rest, nothing held)
        for k in [egui::Key::W, egui::Key::Q, egui::Key::E] {
            h.key_up(k);
        }
        h.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
        h.state_mut()
            .camera
            .set_mode(axross_files_matrix::camera::Mode::Orbit);
        h.state_mut().overview(false);
        h.state_mut().camera.vel = axross_files_matrix::math::Vec3::ZERO;
        setup(&mut h, 0, fps);
        for _ in 0..(1.0 * fps) as usize {
            h.step();
            let _ = h.render();
        }
        let mut m = M11::new(size.x as usize, size.y as usize, fps);
        let extra = match name {
            n if n.starts_with("wheel") => 1.0,
            // (two whole flights)
            "flythrough" => 3.0,
            _ => 0.0,
        };
        let frames = ((seconds + extra) * fps) as usize;
        let mut veiled = 0;
        for k in 0..frames {
            act(&mut h, k, fps);
            h.step();
            let img = h.render().expect("rendered");
            if img.width() as f32 == size.x && img.height() as f32 == size.y {
                m.push_rgba(&img);
            }
            // (AFM_RATES_SHOTS=DIR: three frames in a row, to look at;
            // AFM_RATES_ALL=1: every frame)
            if let Some(dir) = std::env::var_os("AFM_RATES_SHOTS")
                && (std::env::var_os("AFM_RATES_ALL").is_some()
                    || (frames / 2..frames / 2 + 3).contains(&k))
            {
                let dir = std::path::PathBuf::from(dir);
                std::fs::create_dir_all(&dir).unwrap();
                img.save(dir.join(format!("{name}-{}-{fps}-{k}.png", size.x)))
                    .unwrap();
            }
            veiled += h.state_mut().guard_veiling() as usize;
        }
        let r = m.reading();
        worst = worst.max(r.c.iter().copied().max().unwrap_or(0));
        eprintln!(
            "RATES {}{} {name} {}x{} {fps} fps: veiled {veiled} of {frames}; as shown C {:?} P {:.2} F {:?} (worst at frame {}, field {:?}){}",
            design.unwrap_or("matrix"),
            if guard { "" } else { " (guard off)" },
            size.x,
            size.y,
            r.c,
            r.p[0],
            r.f,
            r.c_at,
            r.c_field,
            if r.fails() { " FAILS" } else { "" }
        );
        if r.fails() {
            bad.push(format!("{name}: C {:?}", r.c));
        }
    }
    eprintln!(
        "RATES {}{} {}x{} {fps} fps: worst C {worst}",
        design.unwrap_or("matrix"),
        if guard { "" } else { " (guard off)" },
        size.x,
        size.y
    );
    assert!(
        bad.is_empty(),
        "{}x{} at {fps} fps: {bad:?}",
        size.x,
        size.y
    );
}

/// Curved flights to the search's hits, one every 3 s (the design's
/// fly-through, banked).
fn flights_to_hits(h: &mut Harness<'static, App>, k: usize, fps: f32) {
    if k.is_multiple_of((3.0 * fps) as usize) {
        h.state_mut().next_hit(false);
    }
}

/// The design switched every 0.15 s, round the three (as a held key would
/// - each change waits for the last to be over).
fn designs_switched(h: &mut Harness<'static, App>, k: usize, fps: f32) {
    let every = ((0.15 * fps) as usize).max(1);
    if k.is_multiple_of(every) {
        let order = ["matrix", "datastream", "lightgrid"];
        let app = h.state_mut();
        let now = order.iter().position(|d| *d == app.design()).unwrap_or(0);
        app.set_design(order[(now + 1) % 3]);
    }
}

/// The demo's tour (offered at the first start), its first 30 s (or
/// `whole`: every step of its round, the machine's and the free flight's
/// too - 56 s) as a display at `fps` shows it, held to the meter.
fn the_tour_within_the_rule_at(fps: f32, size: egui::Vec2) {
    tour_for(fps, size, None);
}

fn tour_for(fps: f32, size: egui::Vec2, whole: Option<f32>) {
    tour_in(fps, size, whole, None, true);
}

/// [`tour_for`] in a design, with the guard or without it.
fn tour_in(fps: f32, size: egui::Vec2, whole: Option<f32>, design: Option<&str>, guard: bool) {
    if !support::gpu_available() {
        return;
    }
    let s = Scratch::new(&format!(
        "rates-tour-{fps}-{}-{}-{guard}",
        size.x,
        design.unwrap_or("default")
    ));
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    let settings = match design {
        Some(d) => format!(r#"{{"hint_seen": true, "theme": "{d}"}}"#),
        None => r#"{"hint_seen": true}"#.to_string(),
    };
    std::fs::write(s.0.join("config/settings.json"), settings).unwrap();
    let mut opts = options(&s);
    opts.demo = true;
    opts.demo_scale = 0.3;
    opts.flash_guard = guard;
    opts.fixed_lod = false;
    // (the adaptive detail under a slow frame, as the wall clock of a
    // software renderer says - the same on a busy machine as on an idle one)
    opts.lod_frame_ms = Some(25.0);
    opts.step = Some(1.0 / fps);
    let mut h = harness(opts, size);
    settle(&mut h);
    let seconds: f32 = whole.unwrap_or_else(|| {
        std::env::var("AFM_TOUR_SECONDS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(30.0)
    });
    let mut m = M11::new(size.x as usize, size.y as usize, fps);
    let mut veiled = 0;
    let frames = (seconds * fps) as usize;
    for _ in 0..frames {
        h.step();
        let img = h.render().expect("rendered");
        if img.width() as f32 == size.x && img.height() as f32 == size.y {
            m.push_rgba(&img);
        }
        veiled += h.state_mut().guard_veiling() as usize;
    }
    let r = m.reading();
    eprintln!(
        "RATES {}{} tour {}x{} {fps} fps: veiled {veiled} of {frames}; as shown C {:?} P {:.2} F {:?}{}",
        design.unwrap_or("matrix"),
        if guard { "" } else { " (guard off)" },
        size.x,
        size.y,
        r.c,
        r.p[0],
        r.f,
        if r.fails() { " FAILS" } else { "" }
    );
    assert!(!r.fails(), "the tour at {fps} fps, {size:?}: {r:?}");
}

const DEFAULT_WINDOW: egui::Vec2 = egui::vec2(1280.0, 800.0);
/// The smallest window the program allows.
const SMALLEST: egui::Vec2 = egui::vec2(640.0, 420.0);
/// Half a 1366 x 768 laptop's screen.
const HALF_SCREEN: egui::Vec2 = egui::vec2(683.0, 700.0);

#[test]
fn ordinary_use_at_60_hz_default_window() {
    shown_within_the_rule_at(60.0, DEFAULT_WINDOW);
}
#[test]
fn ordinary_use_at_60_hz_smallest_window() {
    shown_within_the_rule_at(60.0, SMALLEST);
}
#[test]
fn ordinary_use_at_60_hz_half_screen() {
    shown_within_the_rule_at(60.0, HALF_SCREEN);
}
#[test]
fn ordinary_use_at_120_hz_default_window() {
    shown_within_the_rule_at(120.0, DEFAULT_WINDOW);
}
#[test]
fn ordinary_use_at_120_hz_smallest_window() {
    shown_within_the_rule_at(120.0, SMALLEST);
}
#[test]
fn ordinary_use_at_120_hz_half_screen() {
    shown_within_the_rule_at(120.0, HALF_SCREEN);
}
#[test]
fn ordinary_use_at_240_hz_default_window() {
    shown_within_the_rule_at(240.0, DEFAULT_WINDOW);
}
#[test]
fn ordinary_use_at_240_hz_smallest_window() {
    shown_within_the_rule_at(240.0, SMALLEST);
}
#[test]
fn ordinary_use_at_240_hz_half_screen() {
    shown_within_the_rule_at(240.0, HALF_SCREEN);
}
#[test]
fn the_tour_at_60_hz() {
    the_tour_within_the_rule_at(60.0, DEFAULT_WINDOW);
}
#[test]
fn the_tour_at_120_hz() {
    the_tour_within_the_rule_at(120.0, DEFAULT_WINDOW);
}
#[test]
fn the_tour_at_240_hz() {
    the_tour_within_the_rule_at(240.0, DEFAULT_WINDOW);
}
#[test]
fn the_tour_at_60_hz_smallest_window() {
    the_tour_within_the_rule_at(60.0, SMALLEST);
}
#[test]
fn the_tour_at_60_hz_half_screen() {
    the_tour_within_the_rule_at(60.0, HALF_SCREEN);
}
/// The tour's whole round (the machine's steps and the free flight after
/// 36 s too) at 120 frames a second, in the smallest window.
#[test]
fn the_whole_tour_at_120_hz_smallest_window() {
    tour_for(120.0, SMALLEST, Some(56.0));
}

// The designs, each in every window at 60, 120 and 240 Hz without the
// guard (they keep the rule by themselves), with it (the net: nothing
// veiled in ordinary use), and their tour.

macro_rules! design_rows {
    ($($name:ident: $design:literal, $fps:literal, $size:ident, $guard:literal;)*) => {
        $(
            #[test]
            fn $name() {
                shown_within_the_rule_in($fps, $size, Some($design), $guard);
            }
        )*
    };
}

design_rows! {
    datastream_at_60_hz_default_window: "datastream", 60.0, DEFAULT_WINDOW, false;
    datastream_at_60_hz_smallest_window: "datastream", 60.0, SMALLEST, false;
    datastream_at_60_hz_half_screen: "datastream", 60.0, HALF_SCREEN, false;
    datastream_at_120_hz_default_window: "datastream", 120.0, DEFAULT_WINDOW, false;
    datastream_at_120_hz_smallest_window: "datastream", 120.0, SMALLEST, false;
    datastream_at_120_hz_half_screen: "datastream", 120.0, HALF_SCREEN, false;
    datastream_at_240_hz_default_window: "datastream", 240.0, DEFAULT_WINDOW, false;
    datastream_at_240_hz_smallest_window: "datastream", 240.0, SMALLEST, false;
    datastream_at_240_hz_half_screen: "datastream", 240.0, HALF_SCREEN, false;
    lightgrid_at_60_hz_default_window: "lightgrid", 60.0, DEFAULT_WINDOW, false;
    lightgrid_at_60_hz_smallest_window: "lightgrid", 60.0, SMALLEST, false;
    lightgrid_at_60_hz_half_screen: "lightgrid", 60.0, HALF_SCREEN, false;
    lightgrid_at_120_hz_default_window: "lightgrid", 120.0, DEFAULT_WINDOW, false;
    lightgrid_at_120_hz_smallest_window: "lightgrid", 120.0, SMALLEST, false;
    lightgrid_at_120_hz_half_screen: "lightgrid", 120.0, HALF_SCREEN, false;
    lightgrid_at_240_hz_default_window: "lightgrid", 240.0, DEFAULT_WINDOW, false;
    lightgrid_at_240_hz_smallest_window: "lightgrid", 240.0, SMALLEST, false;
    lightgrid_at_240_hz_half_screen: "lightgrid", 240.0, HALF_SCREEN, false;
    datastream_guarded_at_60_hz_default_window: "datastream", 60.0, DEFAULT_WINDOW, true;
    datastream_guarded_at_60_hz_smallest_window: "datastream", 60.0, SMALLEST, true;
    datastream_guarded_at_60_hz_half_screen: "datastream", 60.0, HALF_SCREEN, true;
    datastream_guarded_at_120_hz_default_window: "datastream", 120.0, DEFAULT_WINDOW, true;
    datastream_guarded_at_120_hz_smallest_window: "datastream", 120.0, SMALLEST, true;
    datastream_guarded_at_120_hz_half_screen: "datastream", 120.0, HALF_SCREEN, true;
    datastream_guarded_at_240_hz_default_window: "datastream", 240.0, DEFAULT_WINDOW, true;
    datastream_guarded_at_240_hz_smallest_window: "datastream", 240.0, SMALLEST, true;
    datastream_guarded_at_240_hz_half_screen: "datastream", 240.0, HALF_SCREEN, true;
    lightgrid_guarded_at_60_hz_default_window: "lightgrid", 60.0, DEFAULT_WINDOW, true;
    lightgrid_guarded_at_60_hz_smallest_window: "lightgrid", 60.0, SMALLEST, true;
    lightgrid_guarded_at_60_hz_half_screen: "lightgrid", 60.0, HALF_SCREEN, true;
    lightgrid_guarded_at_120_hz_default_window: "lightgrid", 120.0, DEFAULT_WINDOW, true;
    lightgrid_guarded_at_120_hz_smallest_window: "lightgrid", 120.0, SMALLEST, true;
    lightgrid_guarded_at_120_hz_half_screen: "lightgrid", 120.0, HALF_SCREEN, true;
    lightgrid_guarded_at_240_hz_default_window: "lightgrid", 240.0, DEFAULT_WINDOW, true;
    lightgrid_guarded_at_240_hz_smallest_window: "lightgrid", 240.0, SMALLEST, true;
    lightgrid_guarded_at_240_hz_half_screen: "lightgrid", 240.0, HALF_SCREEN, true;
    datastream_low_detail_at_60_hz_smallest_window: "datastream+low", 60.0, SMALLEST, false;
    datastream_low_detail_at_240_hz_smallest_window: "datastream+low", 240.0, SMALLEST, false;
    lightgrid_low_detail_at_60_hz_smallest_window: "lightgrid+low", 60.0, SMALLEST, false;
    lightgrid_low_detail_at_240_hz_smallest_window: "lightgrid+low", 240.0, SMALLEST, false;
}

#[test]
fn the_tour_in_datastream_at_60_hz_smallest_window() {
    tour_in(60.0, SMALLEST, None, Some("datastream"), false);
}
#[test]
fn the_tour_in_datastream_at_240_hz_smallest_window() {
    tour_in(240.0, SMALLEST, None, Some("datastream"), false);
}
#[test]
fn the_tour_in_lightgrid_at_60_hz_smallest_window() {
    tour_in(60.0, SMALLEST, None, Some("lightgrid"), false);
}
#[test]
fn the_tour_in_lightgrid_at_240_hz_smallest_window() {
    tour_in(240.0, SMALLEST, None, Some("lightgrid"), false);
}
