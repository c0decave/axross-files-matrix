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
