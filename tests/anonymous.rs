//! Anonymous mode shows no real name anywhere: a tree whose every name
//! carries a canary word (names that are no UTF-8, a link, a folder that
//! cannot be read), a machine whose host, board, disks, network ports and
//! USB devices carry it, saved connections whose names, hosts and users
//! carry it - every panel and window opened, a building chosen, a system
//! opened, the search tried - and neither the accessibility tree's text
//! nor any text painted holds the word; nor does `--dump-city --anonymous`.
//! The server's errors carry it too (a profile that needs a secret, one
//! refused, one whose listing fails), the configured server command, the
//! GPU's model, and a file's text in the viewer switched to anonymous
//! (F9) while it is open.
//! (One test a process: the mode is the program's.)

mod support;

use axross_files_matrix::anon::Style;
use axross_files_matrix::app::App;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
use std::time::Duration;
use support::{Scratch, fake_mcp, options};

const CANARY: &str = "CANARY";

fn machine() -> axross_files_matrix::hw::Machine {
    let mut m = axross_files_matrix::hw::demo_machine();
    m.host = format!("{CANARY}-host");
    m.board.vendor = Some(format!("{CANARY}-vendor"));
    m.board.name = Some(format!("{CANARY}-board"));
    m.cpu.model = format!("{CANARY} CPU");
    for d in &mut m.disks {
        d.model = Some(format!("{CANARY}-model"));
    }
    for n in &mut m.nics {
        n.name = format!("{CANARY}{}", n.name);
    }
    for u in &mut m.usb {
        u.product = format!("{CANARY}-usb");
    }
    m
}

fn tree(s: &Scratch) -> std::path::PathBuf {
    let root = s.0.join(format!("{CANARY}-root"));
    for d in ["a", "b", "c"] {
        let dir = root.join(format!("{CANARY}-dir-{d}"));
        std::fs::create_dir_all(&dir).unwrap();
        for k in 0..30 {
            std::fs::write(
                dir.join(format!("{CANARY}-file-{k}.heic")),
                vec![0u8; 1000 + k * 700],
            )
            .unwrap();
        }
    }
    std::fs::write(
        root.join(format!("{CANARY}-note.txt")),
        format!("{CANARY} the text of a private note\n").repeat(20),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let odd = std::ffi::OsStr::from_bytes(b"CANARY\xff\nodd.txt");
        std::fs::write(root.join(odd), "x").unwrap();
        std::os::unix::fs::symlink(root.join("CANARY-dir-a"), root.join("CANARY-link")).unwrap();
        let locked = root.join("CANARY-locked");
        std::fs::create_dir_all(&locked).unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    }
    root
}

/// Every text the last frame showed: the accessibility tree's labels and
/// values, and every text the painter drew.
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

fn leaks(h: &Harness<'static, App>, step: &str, found: &mut Vec<String>) {
    for t in texts(h) {
        if t.to_uppercase().contains(CANARY) {
            found.push(format!("{step}: {t:?}"));
        }
    }
}

fn run(style: Style) {
    let s = Scratch::new(&format!("anon-{}", style.word()));
    let root = tree(&s);
    let (client, _) = fake_mcp::start_with_canary(CANARY);
    let mut o = options(&s);
    o.paths = vec![root];
    o.machine = Some(machine());
    o.mcp = true;
    o.mcp_client = Some(client);
    o.anonymous = Some(style);
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(
        s.0.join("config/settings.json"),
        format!(r#"{{"hint_seen": true, "mcp": {{"command": ["/opt/{CANARY}/bin/axross", "--mcp-server"]}}}}"#),
    )
    .unwrap();
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_max_steps(16)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    let start = std::time::Instant::now();
    while h.state_mut().system_profiles().is_empty() && start.elapsed() < Duration::from_secs(20) {
        h.state_mut().pump(Duration::from_millis(5));
        std::thread::sleep(Duration::from_millis(10));
    }
    h.run_steps(4);
    let mut found = Vec::new();
    leaks(&h, "the first view", &mut found);
    // every window
    for (step, open) in [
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
        leaks(&h, step, &mut found);
    }
    // a building chosen (the inspect panel), the island and the machine's
    // parts too
    let (i, n) = {
        let app = h.state_mut();
        let i = app
            .islands
            .iter()
            .position(|x| x.hw.is_none() && x.tree.len() > 10)
            .expect("the island");
        let n = app.islands[i]
            .tree
            .nodes
            .iter()
            .position(|x| x.kind == axross_files_matrix::tree::Kind::File)
            .unwrap();
        (i, n as u32)
    };
    for (step, (isl, node)) in [("a file", (i, n)), ("the island", (i, 0))] {
        h.state_mut().select(isl, node);
        h.run_steps(3);
        leaks(&h, step, &mut found);
    }
    let hw = h.state_mut().islands.iter().position(|x| x.hw.is_some());
    if let Some(hw) = hw {
        let nodes = h.state_mut().islands[hw].tree.len() as u32;
        for node in 0..nodes {
            h.state_mut().select(hw, node);
            h.run_steps(1);
            leaks(&h, "a part of the machine", &mut found);
        }
    }
    // a system opened, the search tried, Open tried
    let name = h.state_mut().system_profiles()[0].name.clone();
    h.state_mut().teleport_system(&name, Vec::new());
    for _ in 0..40 {
        h.state_mut().pump(Duration::from_millis(5));
        h.run_steps(1);
    }
    h.state_mut().teleport_open = true;
    h.run_steps(3);
    leaks(&h, "a system opened", &mut found);
    // systems whose server answers with errors naming them (a secret
    // needed, refused, a listing that fails): only the kind of trouble
    for odd in ["locked", "broken", "erroring"] {
        h.state_mut()
            .teleport_system(&format!("{CANARY}-{odd}"), Vec::new());
        for _ in 0..40 {
            h.state_mut().pump(Duration::from_millis(5));
            h.run_steps(1);
        }
        for (step, open) in [("teleport", 0), ("sources", 1), ("settings", 2)] {
            {
                let app = h.state_mut();
                app.teleport_open = open == 0;
                app.sources_open = open == 1;
                app.settings_open = open == 2;
            }
            h.run_steps(3);
            leaks(&h, &format!("{odd}: {step}"), &mut found);
        }
    }
    {
        let app = h.state_mut();
        app.teleport_open = false;
        app.sources_open = false;
        app.settings_open = false;
    }
    h.state_mut().run_search(CANARY);
    h.run_steps(3);
    leaks(&h, "the search", &mut found);
    assert!(h.state_mut().search.is_none(), "the search is off");
    h.state_mut()
        .open_selected(axross_files_matrix::app::OpenHow::DefaultProgram);
    h.run_steps(3);
    leaks(&h, "Open", &mut found);
    // and the real names come back when it is switched off
    h.state_mut().set_anonymous(false);
    h.run_steps(3);
    let back = texts(&h).iter().any(|t| t.contains(CANARY));
    assert!(back, "the real names shown again");
    // a file open in the viewer, then F9: the viewer closes, its text
    // gone with it
    let note = {
        let app = h.state_mut();
        let isl = &app.islands[i];
        isl.tree
            .nodes
            .iter()
            .position(|x| x.name.to_string_lossy().ends_with("note.txt"))
            .expect("the note") as u32
    };
    h.state_mut().select(i, note);
    h.run_steps(20);
    h.state_mut().open_viewer();
    let start = std::time::Instant::now();
    while h
        .state_mut()
        .viewer
        .as_ref()
        .is_some_and(|v| v.view.is_none())
        && start.elapsed() < Duration::from_secs(20)
    {
        h.run_steps(1);
        std::thread::sleep(Duration::from_millis(10));
    }
    h.run_steps(3);
    let shown = texts(&h)
        .iter()
        .any(|t| t.contains("the text of a private note"));
    assert!(shown, "the note is shown in the viewer");
    // (F9 works whatever has the keys - here the Open dialog left from
    // above, which names the file: closed with it)
    h.key_press(egui::Key::F9);
    h.run_steps(3);
    assert!(h.state_mut().viewer.is_none(), "the viewer closed by F9");
    leaks(&h, "the viewer, then F9", &mut found);
    found.sort();
    found.dedup();
    assert!(
        found.is_empty(),
        "{} shown: {:#?}",
        found.len(),
        &found[..found.len().min(20)]
    );
}

#[test]
fn nothing_real_is_shown_made_up_or_hidden() {
    run(Style::Replace);
    run(Style::Hide);
}

#[test]
fn the_dump_is_anonymous_too() {
    let s = Scratch::new("anon-dump");
    let root = tree(&s);
    for json in [false, true] {
        let mut c = std::process::Command::new(env!("CARGO_BIN_EXE_axross-files-matrix"));
        c.env("AXROSS_FILES_MATRIX_NO_UPDATE_CHECK", "1")
            .args(["--dump-city"])
            .arg(&root)
            .args(["--anonymous", "--depth", "9"]);
        if json {
            c.arg("--json");
        }
        let out = c.output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).to_uppercase()
            + &String::from_utf8_lossy(&out.stderr).to_uppercase();
        assert!(!text.contains(CANARY), "{text}");
        assert!(text.len() > 100, "{text}");
    }
}
