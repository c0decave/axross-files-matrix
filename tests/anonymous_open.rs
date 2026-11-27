//! An Open asked for just before F9 - its checks still on their threads (a
//! slow disk) - never goes on once anonymous mode is on (review 8: the
//! default program was started with the real path, and showed the real
//! name and content).

mod support;

use axross_files_matrix::app::{App, OpenHow};
use egui_kittest::Harness;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use support::{Scratch, options};

/// One test at a time: anonymous mode is the program's.
fn serial() -> std::sync::MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn an_open_under_way_stops_at_f9() {
    let _one = serial();
    let s = Scratch::new("anon-open-race");
    let files = s.0.join("CANARY-files");
    std::fs::create_dir_all(&files).unwrap();
    std::fs::write(files.join("CANARY-diary.txt"), "x").unwrap();
    let log = Arc::new(Mutex::new(Vec::new()));
    let mut o = options(&s);
    o.paths = vec![files.clone()];
    o.opener = Some(s.0.join("opener"));
    o.launch_log = Some(log.clone());
    o.open_check_delay = Some(Duration::from_millis(400));
    o.step = None;
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1100.0, 700.0))
        .with_max_steps(32)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    h.run_steps(3);
    let (i, n) = {
        let app = h.state_mut();
        let i = app.islands.iter().position(|x| x.hw.is_none()).unwrap();
        let n = app.islands[i]
            .tree
            .nodes
            .iter()
            .position(|x| x.name.to_string_lossy() == "CANARY-diary.txt")
            .unwrap();
        (i, n as u32)
    };
    h.state_mut().select(i, n);
    h.state_mut().open_selected(OpenHow::DefaultProgram);
    // F9 a moment later (the check still on its thread)
    h.run_steps(1);
    h.state_mut().set_anonymous(true);
    assert!(axross_files_matrix::anon::on());
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(2) {
        h.state_mut().pump(Duration::from_millis(5));
        h.run_steps(1);
        std::thread::sleep(Duration::from_millis(20));
    }
    let launched = log.lock().unwrap().clone();
    eprintln!("LAUNCHED WHILE ANONYMOUS: {launched:#?}");
    assert!(
        launched.is_empty(),
        "a program was started with the real path while anonymous"
    );
}

/// What was typed into a field before F9 is cleared - and Ctrl+Z there
/// brings none of it back (review 8: the field's undo kept it).
#[test]
fn undo_in_a_cleared_field_brings_back_nothing() {
    let _one = serial();
    let s = Scratch::new("anon-undo");
    let mut o = options(&s);
    o.synthetic = Some(200);
    o.hardware = false;
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1100.0, 700.0))
        .with_max_steps(16)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    h.run_steps(2);
    let key = |h: &mut Harness<'static, App>, key, modifiers| {
        h.event(egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        });
        h.run_steps(2);
    };
    // typed into the search field (/ gives it the keyboard)
    key(&mut h, egui::Key::Slash, egui::Modifiers::NONE);
    h.event(egui::Event::Text("CANARY-secret".into()));
    h.run_steps(3);
    assert_eq!(h.state_mut().search_text, "CANARY-secret");
    // (a second and more: the field's undo keeps the text as a step)
    for _ in 0..120 {
        h.step();
    }
    key(&mut h, egui::Key::Escape, egui::Modifiers::NONE);
    h.state_mut().set_anonymous(true);
    h.run_steps(2);
    assert!(h.state_mut().search_text.is_empty());
    // the field again, and its undo
    key(&mut h, egui::Key::Slash, egui::Modifiers::NONE);
    let mut back = Vec::new();
    for _ in 0..3 {
        key(&mut h, egui::Key::Z, egui::Modifiers::COMMAND);
        back.push(h.state_mut().search_text.clone());
    }
    h.state_mut().set_anonymous(false);
    assert!(
        back.iter().all(|t| !t.contains("CANARY")),
        "undo brought back {back:?}"
    );
}
