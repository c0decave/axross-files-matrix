//! A key held opens or closes no window more than once, and keys open or
//! close windows at most twice a second (review 9: a held H opened and
//! closed Help at every repeat - twenty times a second). Only N and Enter,
//! the next search hit, go on with a key's repeat.

mod support;

use axross_files_matrix::app::App;
use egui_kittest::Harness;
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
