//! The demo: its town and computer stand without anything of this
//! machine's; its systems show every state; its tour moves the camera
//! until a key takes over; search, preview and the Teleport menu work in
//! it; Open says it is a demo file.

mod support;

use axross_files_matrix::app::App;
use axross_files_matrix::systems::SysState;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use std::time::{Duration, Instant};
use support::{Scratch, options};

fn demo(s: &Scratch) -> Harness<'static, App> {
    let mut o = options(s);
    o.demo = true;
    o.demo_scale = 0.1;
    // (whatever the tests' options say: the demo is its own)
    o.paths = vec![s.0.join("never-read")];
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_max_steps(16)
        .build_eframe(move |cc| App::new(cc, o));
    let frames = axross_files_matrix::diag::frames();
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    h.run_steps(1);
    // (every frame - logic and ui - is a heartbeat of the GUI-stall
    // watchdog: src/diag.rs)
    assert!(axross_files_matrix::diag::frames() > frames);
    h
}

fn wait(h: &mut Harness<'static, App>, what: &str, cond: impl Fn(&App) -> bool) {
    let start = Instant::now();
    while !cond(h.state_mut()) {
        assert!(
            start.elapsed() < Duration::from_secs(40),
            "waited for {what}"
        );
        h.state_mut().pump(Duration::from_millis(5));
        h.run_steps(1);
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn the_demo_town_its_computer_and_its_systems_stand() {
    let s = Scratch::new("demo-town");
    let mut h = demo(&s);
    wait(&mut h, "the systems opened at the start", |a| {
        a.system_state("web-01") == SysState::Open
            && a.system_state("media-bucket") == SysState::Open
    });
    let app = h.state_mut();
    // the computer, the home folder, the NAS, two systems - nothing of this
    // machine's (the folder given is not read)
    assert!(app.islands.iter().any(|i| i.hw.is_some()));
    let titles: Vec<String> = app.islands.iter().map(|i| i.title.clone()).collect();
    assert!(
        titles.iter().any(|t| t.starts_with("/home/alex")),
        "{titles:?}"
    );
    assert!(
        titles.iter().any(|t| t.starts_with("/mnt/nas")),
        "{titles:?}"
    );
    assert!(
        !titles.iter().any(|t| t.contains("never-read")),
        "{titles:?}"
    );
    // (the home folder and the NAS whole; the systems as read so far -
    // a bucket is read as it is approached)
    assert!(
        app.islands
            .iter()
            .filter(|i| i.title.starts_with('/'))
            .all(|i| i.tree.len() > 1000)
    );
    assert!(
        app.islands
            .iter()
            .filter(|i| i.hw.is_none())
            .all(|i| i.tree.len() > 5)
    );
    // its systems in every state
    assert_eq!(app.system_state("lab-printer"), SysState::NeedsSecret);
    app.teleport_system("old-ftp", Vec::new());
    wait(&mut h, "the failing one", |a| {
        matches!(a.system_state("old-ftp"), SysState::Failed(_))
    });
    h.state_mut().teleport_system("archive-tape", Vec::new());
    h.run_steps(2);
    assert_eq!(
        h.state_mut().system_state("archive-tape"),
        SysState::Connecting
    );
    // the badge
    h.get_by_label_contains("DEMO");
}

#[test]
fn search_preview_and_open_work_as_a_demo_should() {
    let s = Scratch::new("demo-use");
    let mut h = demo(&s);
    // (the tour off: the camera is the test's)
    h.state_mut().tour = None;
    h.state_mut().run_search("*.mkv");
    h.state_mut().finish_search();
    let hits = h.state_mut().search.as_ref().map_or(0, |s| s.hits.len());
    assert!(hits > 10, "{hits}");
    // a file of the home folder: its preview says it is the demo's
    let (i, n) = {
        let app = h.state_mut();
        let i = app
            .islands
            .iter()
            .position(|x| x.title.starts_with("/home/alex"))
            .unwrap();
        let n = app.islands[i]
            .tree
            .nodes
            .iter()
            .position(|x| x.name.to_string_lossy().ends_with(".md"))
            .unwrap();
        (i, n as u32)
    };
    h.state_mut().select(i, n);
    wait(&mut h, "the preview", |a| {
        a.preview_text().is_some_and(|t| t.contains("demo town"))
    });
    h.state_mut()
        .open_selected(axross_files_matrix::app::OpenHow::DefaultProgram);
    h.run_steps(2);
    h.get_by_label_contains("A demo file");
}

#[test]
fn the_tour_moves_the_camera_until_a_key_takes_over() {
    let s = Scratch::new("demo-tour");
    let mut h = demo(&s);
    assert!(h.state_mut().tour.is_some(), "the demo starts its tour");
    let first = h.state_mut().tour.as_ref().unwrap().step;
    // (the window's clock: a step every nine seconds)
    for _ in 0..(10.0 * 30.0) as usize {
        h.step();
    }
    let later = h.state_mut().tour.as_ref().map(|t| t.step);
    assert!(
        later.is_some_and(|s| s != first),
        "the tour went on: {later:?}"
    );
    h.get_by_label_contains("any key or click takes over");
    h.key_press(egui::Key::W);
    h.run_steps(2);
    assert!(h.state_mut().tour.is_none(), "a key took over");
}

#[test]
fn the_demo_starts_from_the_window_too() {
    let s = Scratch::new("demo-later");
    let mut o = options(&s);
    o.synthetic = Some(500);
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_max_steps(16)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(30)));
    h.state_mut().start_demo();
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    let app = h.state_mut();
    assert!(app.opts.demo);
    assert!(!app.islands.iter().any(|i| i.title.contains("synthetic")));
    assert!(
        app.islands
            .iter()
            .any(|i| i.title.starts_with("/home/alex"))
    );
}

#[test]
fn the_demo_as_a_picture() {
    // (the README's picture of the demo: AFM_SHOTS=DIR saves it as
    // demo.png - the town, its computer and its systems, nothing of this
    // machine's)
    if !support::gpu_available() {
        return;
    }
    let s = Scratch::new("demo-picture");
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(s.0.join("config/settings.json"), br#"{"hint_seen": true}"#).unwrap();
    let mut o = options(&s);
    o.demo = true;
    o.demo_scale = 0.5;
    o.paths = vec![s.0.join("never-read")];
    let mut h = support::harness(o, egui::vec2(1280.0, 800.0));
    support::settle(&mut h);
    h.state_mut().tour = None;
    wait(&mut h, "the systems opened at the start", |a| {
        a.system_state("web-01") == SysState::Open
            && a.system_state("media-bucket") == SysState::Open
    });
    h.state_mut().overview(true);
    for _ in 0..90 {
        h.step();
    }
    let img = support::shot(&mut h, "demo");
    // green on black, lit
    let (mut green, mut n) = (0usize, 0usize);
    for y in (60..img.height() - 40).step_by(3) {
        for x in (0..img.width()).step_by(3) {
            let p = img.get_pixel(x, y);
            n += 1;
            if p[1] > 90 && p[1] as u32 > p[0] as u32 + 20 && p[1] as u32 > p[2] as u32 + 10 {
                green += 1;
            }
        }
    }
    let share = green as f32 / n as f32;
    assert!(share > 0.03, "the town shows: {share}");
    h.get_by_label_contains("DEMO");
}
