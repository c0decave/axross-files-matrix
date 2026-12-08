//! The GPU's device lost (a driver reset, the GPU taken away): what is
//! kept is written, the program is started again, this window closes -
//! not a black or frozen window (review 8: nothing handled the loss).

mod support;

use axross_files_matrix::app::App;
use egui_kittest::Harness;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use support::{Scratch, options};

#[test]
fn a_lost_device_saves_and_starts_again() {
    let s = Scratch::new("device-lost");
    let restarts = Arc::new(Mutex::new(0u32));
    let mut o = options(&s);
    o.synthetic = Some(300);
    o.hardware = false;
    o.restart_log = Some(restarts.clone());
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1000.0, 700.0))
        .with_max_steps(16)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    h.run_steps(2);
    let settings = s.0.join("config/settings.json");
    let _ = std::fs::remove_file(&settings);
    assert_eq!(*restarts.lock().unwrap(), 0);
    // (wgpu's callback: the flag)
    h.state_mut()
        .device_lost
        .store(true, std::sync::atomic::Ordering::Relaxed);
    h.step();
    let closing = h.output().viewport_output.values().any(|v| {
        v.commands
            .iter()
            .any(|c| matches!(c, egui::ViewportCommand::Close))
    });
    assert!(closing, "the window closes");
    assert_eq!(*restarts.lock().unwrap(), 1, "started again, once");
    assert!(settings.exists(), "the settings were written first");
    // (handled once)
    h.step();
    assert_eq!(*restarts.lock().unwrap(), 1);
}

/// The restart after a lost device closes the window even while an update
/// is written: the new copy is up, its close is no question (review of
/// quit-menu, M3).
#[test]
fn a_lost_device_s_close_is_never_held() {
    let s = Scratch::new("device-lost-held");
    let restarts = Arc::new(Mutex::new(0u32));
    let mut o = options(&s);
    o.synthetic = Some(300);
    o.hardware = false;
    o.restart_log = Some(restarts.clone());
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1000.0, 700.0))
        .with_max_steps(16)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    h.run_steps(2);
    h.state_mut().pretend_update_download();
    h.state_mut()
        .device_lost
        .store(true, std::sync::atomic::Ordering::Relaxed);
    h.step();
    // (the platform's answer to the Close: the close asked of the window)
    h.input_mut()
        .viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .events
        .push(egui::ViewportEvent::Close);
    h.step();
    let held = h.output().viewport_output.values().any(|v| {
        v.commands
            .iter()
            .any(|c| matches!(c, egui::ViewportCommand::CancelClose))
    });
    assert!(!held, "the lost device's close was held");
    assert!(!h.state_mut().quit_asked());
}
