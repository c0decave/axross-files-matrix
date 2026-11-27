//! The demo shows nothing of this machine's (review 8: with a real
//! settings file it walked the folders added in Sources, showed the saved
//! spots, the server's command and axross's path, ran axross - and
//! "Start the demo" took the folders out of the settings). Canaries in
//! every place the user's settings can name: none may show, nothing of
//! the machine's may run, and the settings file is left as it was.
// (its canaries need an axross that runs: a script - Unix)
#![cfg(unix)]

mod support;

use axross_files_matrix::app::App;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
use std::time::{Duration, Instant};
use support::{Scratch, options};

const CANARY: &str = "CANARY";

/// Every text of the window: what a screen reader is told and what is
/// painted.
fn texts(h: &Harness<'static, App>) -> Vec<String> {
    let mut out = Vec::new();
    for n in std::iter::once(h.root()).chain(h.root().children_recursive()) {
        let a = n.accesskit_node();
        out.extend(a.label());
        out.extend(a.value());
        out.extend(a.description());
    }
    fn walk(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) => out.push(t.galley.text().to_string()),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    for c in &h.output().shapes {
        walk(&c.shape, &mut out);
    }
    out
}

/// A settings file naming canaries everywhere it can: a folder added in
/// Sources (with files in it), a spot, the server's command, a type opened
/// without asking; and an axross of this machine's that notes when it runs.
fn canary_settings(s: &Scratch) -> (std::path::PathBuf, std::path::PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let real = s.0.join(format!("{CANARY}-private-folder"));
    std::fs::create_dir_all(real.join(format!("{CANARY}-taxes"))).unwrap();
    for k in 0..20 {
        std::fs::write(
            real.join(format!("{CANARY}-taxes/{CANARY}-return-{k}.pdf")),
            vec![0u8; 500 + k * 100],
        )
        .unwrap();
    }
    let bin = s.0.join(format!("{CANARY}-bin"));
    std::fs::create_dir_all(&bin).unwrap();
    let ax = bin.join("axross");
    std::fs::write(
        &ax,
        format!(
            "#!/bin/sh\necho ran >> {}\nprintf '%s\\n' 'usage: axross [--profile NAME] [--connection-manager] [PATH ...]'\n",
            s.0.join("axross-ran").display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&ax, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    let spot = format!(
        r#"{{"pos":[0,10,0],"yaw":0,"pitch":0,"label":"{CANARY}-spot-label","system":null,"path_b64":null}}"#
    );
    let path = s.0.join("config/settings.json");
    std::fs::write(
        &path,
        format!(
            r#"{{"hint_seen": true, "mcp": {{"command": ["/opt/{CANARY}/bin/axross", "--mcp-server"]}}, "sources": ["{}"], "open_types": ["{}"], "bookmarks": [{spot}, null, null, null, null, null, null, null, null]}}"#,
            real.display(),
            CANARY.to_lowercase()
        ),
    )
    .unwrap();
    (path, ax)
}

fn run_a_while(h: &mut Harness<'static, App>, seconds: u64) {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(seconds) {
        h.state_mut().pump(Duration::from_millis(5));
        h.run_steps(1);
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// What the demo's islands, Teleport, Sources and Settings show that names
/// a canary.
fn leaks(h: &mut Harness<'static, App>) -> Vec<String> {
    let mut found = Vec::new();
    for isl in &h.state_mut().islands {
        if isl.title.to_uppercase().contains(CANARY) {
            found.push(format!("island: {:?}", isl.title));
        }
    }
    for (step, open) in [
        ("view", 9),
        ("teleport", 0),
        ("sources", 1),
        ("settings", 2),
        ("help", 3),
    ] {
        {
            let app = h.state_mut();
            app.teleport_open = open == 0;
            app.sources_open = open == 1;
            app.settings_open = open == 2;
            app.help_open = open == 3;
        }
        h.run_steps(3);
        for t in texts(h) {
            if t.to_uppercase().contains(CANARY) {
                found.push(format!("{step}: {t:?}"));
            }
        }
    }
    found.sort();
    found.dedup();
    found
}

#[test]
fn the_demo_shows_and_runs_nothing_of_the_machine() {
    let s = Scratch::new("demo-private");
    let (path, ax) = canary_settings(&s);
    let before = std::fs::read(&path).unwrap();
    let mut o = options(&s);
    o.demo = true;
    o.demo_scale = 0.1;
    o.axross = Some(ax);
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_max_steps(16)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    run_a_while(&mut h, 5);
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    // a spot saved in the demo (Ctrl+1): the demo's, never written
    h.event(egui::Event::Key {
        key: egui::Key::Num1,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    });
    h.run_steps(2);
    let found = leaks(&mut h);
    assert!(found.is_empty(), "the demo shows the user's: {found:#?}");
    assert!(
        !s.0.join("axross-ran").exists(),
        "the demo ran axross of this machine"
    );
    h.state_mut().save_all();
    drop(h);
    assert_eq!(
        std::fs::read(&path).unwrap(),
        before,
        "the demo changed the user's settings file"
    );
}

/// "Start the demo" from the window: the folders added in Sources stay in
/// the settings (on the disk), and the demo shows none of them.
#[test]
fn starting_the_demo_leaves_the_settings_alone() {
    let s = Scratch::new("demo-start-private");
    let (path, ax) = canary_settings(&s);
    let mut o = options(&s);
    o.axross = Some(ax);
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_max_steps(16)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    run_a_while(&mut h, 3);
    let before = std::fs::read(&path).unwrap();
    assert!(
        String::from_utf8_lossy(&before).contains("private-folder"),
        "the canary's folder is a source before the demo"
    );
    let _ = std::fs::remove_file(s.0.join("axross-ran"));
    h.state_mut().start_demo();
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    run_a_while(&mut h, 4);
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    let found = leaks(&mut h);
    assert!(found.is_empty(), "the demo shows the user's: {found:#?}");
    assert!(
        !s.0.join("axross-ran").exists(),
        "the demo ran axross of this machine"
    );
    h.state_mut().save_all();
    drop(h);
    assert_eq!(
        std::fs::read(&path).unwrap(),
        before,
        "starting the demo changed the user's settings file"
    );
}

/// The GPU's model, as the status line, the help and the inspector show
/// it: kept back in the demo as in anonymous mode.
#[test]
fn the_demo_does_not_name_the_gpu() {
    use axross_files_matrix::app::shown_adapter_hiding;
    let real = "Vulkan · CANARY GeForce 9000";
    assert_eq!(shown_adapter_hiding(real, false), real);
    let demo = shown_adapter_hiding(real, true);
    assert!(
        !demo.contains("CANARY") && demo.starts_with("Vulkan"),
        "{demo}"
    );
}
