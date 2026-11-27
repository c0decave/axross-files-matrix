//! Vivid motion (Settings): the city's full sparkle in flight - outside the
//! flash guarantee, so it is on only after its warning is confirmed, never
//! by the checkbox alone, and Reduce motion overrides it. It survives a
//! restart (kept in the settings) and is not touched by anonymous mode.
//! (The guard in vivid motion: `tests/flash.rs`, vivid_motion_keeps_the_guard.)

mod support;

use axross_files_matrix::app::App;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use std::time::Duration;
use support::{Scratch, options};

fn window(s: &Scratch) -> Harness<'static, App> {
    let mut o = options(s);
    o.synthetic = Some(500);
    o.hardware = false;
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_max_steps(16)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    h
}

/// Clicks what is labelled `label` (scrolled into sight first: the
/// settings window scrolls).
fn click(h: &mut Harness<'static, App>, label: &str) {
    h.get_by_label_contains(label).scroll_to_me();
    h.run_steps(3);
    h.get_by_label_contains(label).click();
    h.run_steps(3);
}

#[test]
fn vivid_motion_is_on_only_after_its_warning_is_confirmed() {
    let s = Scratch::new("vivid-confirm");
    let mut h = window(&s);
    assert!(!h.state_mut().vivid(), "off by default");
    // the checkbox: a warning, nothing on yet
    h.state_mut().settings_open = true;
    h.run_steps(3);
    click(&mut h, "Vivid motion (full sparkle");
    assert!(h.state_mut().vivid_ask, "the warning shown");
    assert!(!h.state_mut().vivid(), "not on before it is confirmed");
    assert!(
        h.query_all_by_label_contains("may flash on fast motion")
            .next()
            .is_some()
    );
    // declined: still off, and kept off
    click(&mut h, "Keep the calm look");
    assert!(!h.state_mut().vivid_ask && !h.state_mut().vivid());
    // (the program's own call: the same - a warning, not the setting)
    h.state_mut().ask_vivid(true);
    assert!(!h.state_mut().vivid());
    h.state_mut().answer_vivid(false);
    assert!(!h.state_mut().vivid());
    // (an answer with no warning open changes nothing)
    h.state_mut().answer_vivid(true);
    assert!(!h.state_mut().vivid());
    // confirmed: on, and kept for the next start
    click(&mut h, "Vivid motion (full sparkle");
    click(&mut h, "I understand - turn on Vivid motion");
    assert!(h.state_mut().vivid());
    let kept = std::fs::read_to_string(s.0.join("config/settings.json")).unwrap();
    assert!(kept.contains("\"vivid_motion\": true"), "{kept}");
    // anonymous mode leaves it as it is
    h.state_mut().set_anonymous(true);
    assert!(h.state_mut().vivid());
    h.state_mut().set_anonymous(false);
    // off at once, no question
    h.state_mut().ask_vivid(false);
    assert!(!h.state_mut().vivid() && !h.state_mut().vivid_ask);
}

#[test]
fn reduce_motion_overrides_vivid_motion() {
    let s = Scratch::new("vivid-reduce");
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(
        s.0.join("config/settings.json"),
        br#"{"hint_seen": true, "vivid_motion": true, "reduce_motion": true}"#,
    )
    .unwrap();
    let mut h = window(&s);
    assert!(h.state_mut().settings.vivid_motion);
    assert!(!h.state_mut().vivid(), "Reduce motion wins");
    // (the camera turns at the calm rate, the motion blend stays)
    h.run_steps(2);
    assert!(!h.state_mut().camera.vivid);
    h.state_mut().settings.reduce_motion = false;
    h.run_steps(2);
    assert!(h.state_mut().vivid());
    assert!(h.state_mut().camera.vivid);
}

/// While it is on, the bar says so (it outlasts a restart: whoever sits at
/// the machine next sees it), and a click there turns it off.
#[test]
fn the_bar_shows_vivid_motion_and_turns_it_off() {
    let s = Scratch::new("vivid-badge");
    let mut h = window(&s);
    h.run_steps(3);
    assert!(
        h.query_all_by_label_contains("VIVID").next().is_none(),
        "no badge while it is off"
    );
    h.state_mut().ask_vivid(true);
    h.state_mut().answer_vivid(true);
    assert!(h.state_mut().vivid());
    h.run_steps(3);
    assert!(
        h.query_all_by_label_contains("VIVID").next().is_some(),
        "the bar shows it"
    );
    // (Reduce motion over it: not vivid, no badge)
    h.state_mut().settings.reduce_motion = true;
    h.run_steps(3);
    assert!(h.query_all_by_label_contains("VIVID").next().is_none());
    h.state_mut().settings.reduce_motion = false;
    h.run_steps(3);
    h.get_by_label_contains("VIVID").click();
    h.run_steps(3);
    assert!(!h.state_mut().vivid(), "a click turns it off");
    assert!(h.query_all_by_label_contains("VIVID").next().is_none());
}
