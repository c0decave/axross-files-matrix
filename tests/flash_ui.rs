//! Everything egui draws is held to the flash meter, not only the city
//! (review 9: the inspector's preview stepped through white pages read C 40,
//! a held H opened and closed Help twenty times a second, C 20 - both drawn
//! after the guard then). Since review 9 the whole window is one guarded
//! frame (src/app/overlay.rs), the preview changes at most twice a second,
//! cross-faded, and a held key opens or closes no window more than once.
//!
//! At 60, 120 and 240 frames a second in the three window sizes: N held
//! through white scans (and white and black pictures, text of blocks,
//! clicks from file to file), H held; and random input - keys, the wheel,
//! clicks, windows - at 60 and 240 frames a second, held to C 3 at most.
//! AFM_SHOTS=DIR keeps a few frames.

mod support;

use axross_files_matrix::app::App;
use egui_kittest::Harness;
use support::m11::{M11, Reading};
use support::{Scratch, options};

const DEFAULT_WINDOW: egui::Vec2 = egui::vec2(1280.0, 800.0);
const SMALLEST: egui::Vec2 = egui::vec2(640.0, 420.0);
const HALF_SCREEN: egui::Vec2 = egui::vec2(683.0, 700.0);

fn files(root: &std::path::Path) {
    std::fs::create_dir_all(root).unwrap();
    // scans: white pages with a few dark lines (scanned documents, light
    // screenshots - ordinary content)
    let mut scan = image::RgbaImage::from_pixel(400, 550, image::Rgba([250, 250, 250, 255]));
    for y in (60..500).step_by(20) {
        for x in 40..360 {
            scan.put_pixel(x, y, image::Rgba([30, 30, 30, 255]));
        }
    }
    for k in 0..40 {
        scan.save(root.join(format!("scan-{k:02}.png"))).unwrap();
    }
    // alt: white and black pictures in turn
    for k in 0..40 {
        let v = if k % 2 == 0 { 255 } else { 0 };
        image::RgbaImage::from_pixel(400, 400, image::Rgba([v, v, v, 255]))
            .save(root.join(format!("alt-{k:02}.png")))
            .unwrap();
    }
    // blocks: text of full blocks (the preview's monospace text)
    let block = "\u{2588}".repeat(60);
    let text: String = (0..60).map(|_| format!("{block}\n")).collect();
    for k in 0..40 {
        std::fs::write(root.join(format!("blocks-{k:02}.txt")), &text).unwrap();
    }
}

fn window(name: &str, fps: f32, size: egui::Vec2) -> (Scratch, Harness<'static, App>) {
    window_over(name, fps, size, false)
}

/// The window - over the files above, or (`city`) over a bright city of
/// 20 000 made-up files, where a dark window opened and closed shows.
fn window_over(
    name: &str,
    fps: f32,
    size: egui::Vec2,
    city: bool,
) -> (Scratch, Harness<'static, App>) {
    let s = Scratch::new(&format!("flashui-{name}-{fps}-{}", size.x));
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(s.0.join("config/settings.json"), br#"{"hint_seen": true}"#).unwrap();
    let mut o = options(&s);
    if city {
        o.synthetic = Some(20_000);
    } else {
        let root = s.0.join("files");
        files(&root);
        o.paths = vec![root];
    }
    o.flash_guard = true;
    o.hardware = false;
    o.step = Some(1.0 / fps);
    // (a preview or a view being read is waited for each frame, the
    // guard's measure comes a frame later exactly, and the level of detail
    // follows a fixed frame time, not the wall clock: the same input shows
    // the same frames on a busy machine as on an idle one)
    o.settle_reads = true;
    o.fixed_lod = false;
    o.lod_frame_ms = Some(25.0);
    let mut h = support::harness(o, size);
    support::settle(&mut h);
    (s, h)
}

fn key(h: &mut Harness<'static, App>, key: egui::Key, repeat: bool) {
    h.event(egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat,
        modifiers: egui::Modifiers::NONE,
    });
}

fn release(h: &mut Harness<'static, App>, key: egui::Key) {
    h.event(egui::Event::Key {
        key,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
}

/// `seconds` of frames, `act` before each, held to the meter.
fn metered(
    h: &mut Harness<'static, App>,
    name: &str,
    fps: f32,
    size: egui::Vec2,
    seconds: f32,
    mut act: impl FnMut(&mut Harness<'static, App>, usize),
) -> (Reading, usize) {
    let mut m = M11::new(size.x as usize, size.y as usize, fps);
    let frames = (seconds * fps) as usize;
    let mut veiled = 0;
    for k in 0..frames {
        act(h, k);
        h.state_mut().pump(std::time::Duration::from_millis(2));
        h.step();
        let img = h.render().expect("rendered");
        // (AFM_SHOTS_AT=N, AFM_SHOTS_N=M: M frames from N on instead)
        let at: usize = std::env::var("AFM_SHOTS_AT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(frames / 2);
        let many: usize = std::env::var("AFM_SHOTS_N")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(3);
        if let Some(dir) = std::env::var_os("AFM_SHOTS")
            && (at..at + many).contains(&k)
        {
            let dir = std::path::PathBuf::from(dir);
            std::fs::create_dir_all(&dir).unwrap();
            img.save(dir.join(format!("ui-{name}-{fps}-{}-{k}.png", size.x)))
                .unwrap();
        }
        if img.width() as f32 == size.x && img.height() as f32 == size.y {
            m.push_rgba(&img);
        }
        veiled += h.state_mut().guard_veiling() as usize;
    }
    let r = m.reading();
    eprintln!(
        "FLASHUI {name} {}x{} {fps} fps: veiled {veiled} of {frames}; as shown C {:?} P {:.2} F {:?}{}",
        size.x,
        size.y,
        r.c,
        r.p[0],
        r.f,
        if r.fails() { " FAILS" } else { "" }
    );
    (r, veiled)
}

/// N held (twenty presses a second) through search hits of `prefix` -
/// or, `clicks`, a file chosen after another as fast.
fn inspector_scan(fps: f32, size: egui::Vec2, prefix: &str, clicks: bool) -> Reading {
    let (_s, mut h) = window(&format!("insp-{prefix}"), fps, size);
    let nodes: Vec<(usize, u32)> = {
        let app = h.state_mut();
        let mut v = Vec::new();
        for (i, isl) in app.islands.iter().enumerate() {
            for (n, node) in isl.tree.nodes.iter().enumerate() {
                if node.name.to_string_lossy().starts_with(prefix) {
                    v.push((i, n as u32));
                }
            }
        }
        v
    };
    assert!(nodes.len() >= 20, "found {}", nodes.len());
    if clicks {
        h.state_mut().select(nodes[0].0, nodes[0].1);
    } else {
        h.state_mut().run_search(prefix);
        h.state_mut().finish_search();
        h.state_mut().next_hit(false);
    }
    for _ in 0..(1.5 * fps) as usize {
        h.state_mut().pump(std::time::Duration::from_millis(5));
        h.step();
        let _ = h.render();
    }
    let every = (fps / 20.0).round().max(1.0) as usize;
    let mut presses = 0;
    let name = if clicks { "insp-clicks" } else { prefix };
    let (r, _) = metered(&mut h, name, fps, size, 3.0, |h, k| {
        if k % every == 0 {
            presses += 1;
            if clicks {
                let (i, n) = nodes[presses % nodes.len()];
                h.state_mut().select(i, n);
            } else {
                key(h, egui::Key::N, k > 0);
            }
        }
    });
    r
}

/// H held: twenty repeats a second, over a bright city (review 9: C 20
/// at 60 Hz - Help opened and closed at every repeat).
fn help_held(fps: f32, size: egui::Vec2) -> Reading {
    let (_s, mut h) = window_over("help", fps, size, true);
    for _ in 0..(0.5 * fps) as usize {
        h.step();
    }
    let every = (fps / 20.0).round().max(1.0) as usize;
    let (r, _) = metered(&mut h, "help-held", fps, size, 3.0, |h, k| {
        if k % every == 0 {
            key(h, egui::Key::H, k > 0);
        }
    });
    r
}

fn the_ui_within_the_rule_at(fps: f32, size: egui::Vec2) {
    if !support::gpu_available() {
        return;
    }
    let only = std::env::var("AFM_UI_ONLY").ok();
    let wanted = |n: &str| only.as_deref().is_none_or(|o| o.split(',').any(|x| x == n));
    let mut bad = Vec::new();
    if wanted("scans") {
        let r = inspector_scan(fps, size, "scan-", false);
        if r.fails() {
            bad.push(format!("inspector, N through scans: C {:?}", r.c));
        }
    }
    if wanted("help") {
        let r = help_held(fps, size);
        if r.fails() {
            bad.push(format!("Help, H held: C {:?}", r.c));
        }
    }
    assert!(bad.is_empty(), "{size:?} at {fps} fps: {bad:?}");
}

#[test]
fn the_ui_at_60_hz_default_window() {
    the_ui_within_the_rule_at(60.0, DEFAULT_WINDOW);
}
#[test]
fn the_ui_at_60_hz_smallest_window() {
    the_ui_within_the_rule_at(60.0, SMALLEST);
}
#[test]
fn the_ui_at_60_hz_half_screen() {
    the_ui_within_the_rule_at(60.0, HALF_SCREEN);
}
#[test]
fn the_ui_at_120_hz_default_window() {
    the_ui_within_the_rule_at(120.0, DEFAULT_WINDOW);
}
#[test]
fn the_ui_at_120_hz_smallest_window() {
    the_ui_within_the_rule_at(120.0, SMALLEST);
}
#[test]
fn the_ui_at_120_hz_half_screen() {
    the_ui_within_the_rule_at(120.0, HALF_SCREEN);
}
#[test]
fn the_ui_at_240_hz_default_window() {
    the_ui_within_the_rule_at(240.0, DEFAULT_WINDOW);
}
#[test]
fn the_ui_at_240_hz_smallest_window() {
    the_ui_within_the_rule_at(240.0, SMALLEST);
}
#[test]
fn the_ui_at_240_hz_half_screen() {
    the_ui_within_the_rule_at(240.0, HALF_SCREEN);
}

/// The worst content for the preview: white and black pictures in turn,
/// text of blocks, and clicking from file to file - at 60 Hz.
#[test]
fn the_preview_s_worst_content() {
    if !support::gpu_available() {
        return;
    }
    let mut bad = Vec::new();
    for (prefix, clicks) in [("alt-", false), ("blocks-", false), ("scan-", true)] {
        let r = inspector_scan(60.0, DEFAULT_WINDOW, prefix, clicks);
        if r.fails() {
            bad.push(format!("{prefix} clicks {clicks}: C {:?}", r.c));
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

/// A small random number source (the same sequence every run).
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as u32
    }
    fn below(&mut self, n: u32) -> u32 {
        self.next() % n
    }
}

/// Random input for `seconds` at 60 and at 240 frames a second - keys
/// pressed and held (windows, the viewer, the looks, flights and turns,
/// next hits, the viewer's scrolling), the wheel spun, clicks here and
/// there - and the whole window as shown reads C 3 at most: half the
/// rule's six.
#[test]
fn random_input_at_240_hz_stays_calm() {
    random_input_at(240.0);
}

#[test]
fn random_input_at_60_hz_stays_calm() {
    random_input_at(60.0);
}

fn random_input_at(fps: f32) {
    if !support::gpu_available() {
        return;
    }
    let size = SMALLEST;
    let seconds: f32 = std::env::var("AFM_RANDOM_SECONDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8.0);
    let seeds: Vec<u64> = match std::env::var("AFM_RANDOM_SEED")
        .ok()
        .and_then(|v| v.parse().ok())
    {
        Some(seed) => vec![seed],
        None => vec![2026, 7, 99],
    };
    for seed in seeds {
        random_input(fps, size, seconds, seed);
    }
}

fn random_input(fps: f32, size: egui::Vec2, seconds: f32, seed: u64) {
    let (_s, mut h) = window(&format!("random-{seed}"), fps, size);
    h.state_mut().run_search("scan-");
    h.state_mut().finish_search();
    let mut rng = Lcg(seed);
    // (the same input in seconds at any frame rate: a decision every
    // twentieth of a second, holds of quarters of a second, the wheel at
    // 240 notches a second)
    let every = (fps / 20.0).round().max(1.0) as usize;
    let quarter = (fps / 4.0).round() as usize;
    let notches = 240.0 / fps;
    let taps = [
        egui::Key::H,
        egui::Key::T,
        egui::Key::L,
        egui::Key::V,
        egui::Key::N,
        egui::Key::B,
        egui::Key::P,
        egui::Key::F,
        egui::Key::Z,
        egui::Key::Escape,
        egui::Key::ArrowDown,
        egui::Key::PageDown,
        egui::Key::ArrowRight,
    ];
    let holds = [egui::Key::W, egui::Key::Q, egui::Key::E, egui::Key::S];
    let mut held: Option<egui::Key> = None;
    let mut tap: Option<(egui::Key, usize)> = None;
    let (r, _) = metered(&mut h, "random", fps, size, seconds, |h, k| {
        // (a decision every twentieth of a second, as fast as hands go)
        if k % every == 0 {
            match rng.below(6) {
                // a key tapped, or held (its repeats)
                0 | 1 => {
                    if let Some((k0, _)) = tap.take() {
                        release(h, k0);
                    }
                    let key_ = taps[rng.below(taps.len() as u32) as usize];
                    tap = Some((key_, k + (rng.below(3) as usize) * quarter));
                    key(h, key_, false);
                }
                // a flight or a turn, held or let go
                2 => {
                    if let Some(k0) = held.take() {
                        h.key_up(k0);
                    } else {
                        let k0 = holds[rng.below(holds.len() as u32) as usize];
                        h.key_down(k0);
                        held = Some(k0);
                    }
                }
                // a click somewhere
                3 => {
                    let at = egui::pos2(
                        rng.below(size.x as u32) as f32,
                        rng.below(size.y as u32) as f32,
                    );
                    h.hover_at(at);
                    h.event(egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: egui::Modifiers::NONE,
                    });
                    h.event(egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
                _ => {}
            }
        }
        // the wheel spun hard now and then (a notch a frame, a burst of
        // half a second)
        if (k / (quarter * 2)) % 3 == 1 {
            let mid = h.ctx.content_rect().center();
            h.hover_at(mid);
            let dir = if (k / (quarter / 2).max(1)).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            h.event(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: egui::vec2(0.0, dir * notches),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::NONE,
            });
        }
        // a tapped key held a while: its repeats, twenty a second
        if let Some((key_, until)) = tap {
            if k < until {
                if k % every == every / 2 {
                    key(h, key_, true);
                }
            } else {
                release(h, key_);
                tap = None;
            }
        }
    });
    // (C 3 at most, half the rule: the window's own changes come at most
    // twice a second, each cross-faded. The reads a frame shows are waited
    // for, the guard's measure comes exactly a frame later and the level
    // of detail follows a fixed frame time, so the same seed reads the
    // same on a busy machine as on an idle one - review 10: before, 2 to 4
    // by load)
    assert!(
        r.c[0] <= 3 && r.c[1] <= 3,
        "random input at {fps} Hz (seed {seed}): {r:?}"
    );
}
