//! A key held opens or closes no window more than once, and keys open or
//! close windows at most twice a second (review 9: a held H opened and
//! closed Help at every repeat - twenty times a second). Only N and Enter,
//! the next search hit, go on with a key's repeat.

mod support;

use axross_files_matrix::app::App;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use std::time::Duration;
use support::{Scratch, options};

fn key(h: &mut Harness<'static, App>, key: egui::Key, repeat: bool) {
    h.event(egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat,
        modifiers: egui::Modifiers::NONE,
    });
    h.step();
}

/// The key let go (a press after it is a new one).
fn up(h: &mut Harness<'static, App>, key: egui::Key) {
    h.event(egui::Event::Key {
        key,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    h.step();
}

#[test]
fn a_held_key_toggles_a_window_once() {
    let s = Scratch::new("keys-held");
    let mut o = options(&s);
    o.synthetic = Some(300);
    o.hardware = false;
    o.step = Some(1.0 / 60.0);
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1100.0, 700.0))
        .with_max_steps(4)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    for _ in 0..40 {
        h.step();
    }
    // H held: the press, then its repeats for two seconds
    key(&mut h, egui::Key::H, false);
    assert!(h.state_mut().help_open);
    let mut changes = 0;
    let mut was = true;
    for k in 0..120 {
        if k % 3 == 0 {
            key(&mut h, egui::Key::H, true);
        } else {
            h.step();
        }
        let now = h.state_mut().help_open;
        changes += (now != was) as u32;
        was = now;
    }
    assert_eq!(changes, 0, "Help opened or closed by a held key's repeats");
    up(&mut h, egui::Key::H);
    // a window key too soon after another (half a second): it waits for
    // its turn - not lost, not at once
    for _ in 0..40 {
        h.step();
    }
    key(&mut h, egui::Key::L, false);
    up(&mut h, egui::Key::L);
    key(&mut h, egui::Key::H, false);
    up(&mut h, egui::Key::H);
    assert!(h.state_mut().help_open, "not at once");
    for _ in 0..40 {
        h.step();
    }
    assert!(!h.state_mut().help_open, "in its turn");
}

fn window(name: &str) -> (Scratch, Harness<'static, App>) {
    let s = Scratch::new(name);
    let mut o = options(&s);
    o.synthetic = Some(300);
    o.hardware = false;
    o.step = Some(1.0 / 60.0);
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1100.0, 700.0))
        .with_max_steps(4)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    for _ in 0..40 {
        h.step();
    }
    (s, h)
}

/// H, H again a tenth of a second later (before its turn), then Esc: Help
/// is closed and stays closed - the second H waits as "closed", and a
/// window asked open before its turn is taken back by Esc (review 10: the
/// queued H reopened Help after Esc).
#[test]
fn a_window_key_waiting_for_its_turn_never_replays_after_escape() {
    let (_s, mut h) = window("keys-after-esc");
    for key_ in [egui::Key::H, egui::Key::H, egui::Key::Escape] {
        key(&mut h, key_, false);
        up(&mut h, key_);
        for _ in 0..5 {
            h.step();
        }
    }
    for _ in 0..90 {
        h.step();
    }
    assert!(!h.state_mut().help_open, "Help reopened after Esc");
    // a window asked open before its turn (just after a change), then Esc
    // at once: it never opens
    key(&mut h, egui::Key::L, false);
    up(&mut h, egui::Key::L);
    key(&mut h, egui::Key::H, false);
    up(&mut h, egui::Key::H);
    assert!(!h.state_mut().help_open, "not before its turn");
    key(&mut h, egui::Key::Escape, false);
    up(&mut h, egui::Key::Escape);
    for _ in 0..90 {
        h.step();
    }
    assert!(
        !h.state_mut().help_open,
        "Help opened after Esc took it back"
    );
}

/// The bar's "?" clicked ten times a second for three seconds: Help opens
/// and closes on the window's one clock, at most twice a second - as a key
/// does (review 10: clicks changed it at the clicks' rate, 30 times).
#[test]
fn clicks_on_the_bar_open_and_close_a_window_on_the_clock() {
    let (_s, mut h) = window("clicks-on-the-bar");
    let button = h
        .query_by_label("?")
        .map(|n| n.rect().center())
        .expect("the bar's ? button");
    // (judged in the program's own time: the window's clock)
    let mut at: Vec<f32> = Vec::new();
    let mut was = h.state_mut().help_open;
    for k in 0..180 {
        if k % 6 == 0 {
            h.event(egui::Event::PointerMoved(button));
            for pressed in [true, false] {
                h.event(egui::Event::PointerButton {
                    pos: button,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                });
            }
        }
        h.step();
        let now = h.state_mut().help_open;
        if now != was {
            at.push(h.state_mut().time());
        }
        was = now;
    }
    assert!(at.len() >= 2, "the clicks did nothing ({at:?})");
    let closest = at.windows(2).map(|w| w[1] - w[0]).fold(f32::MAX, f32::min);
    assert!(
        closest >= 0.5 - 1e-3,
        "Help changed {closest:.3} s after the last ({at:?})"
    );
}
