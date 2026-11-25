//! Anonymous mode covers /proc: a process named with a canary word is
//! never shown by its name (its own process: the mode is the program's).

mod support;

use axross_files_matrix::anon::Style;
use axross_files_matrix::app::App;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
use std::time::Duration;
use support::{Scratch, options};

const CANARY: &str = "CANARY";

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

#[test]
fn process_names_are_anonymous_too() {
    // /proc leaks what runs: a process named with the canary word, chosen
    let s = Scratch::new("anon-proc");
    let root = s.0.join("sysroot");
    for (pid, comm) in [("1", "init"), ("77", "CANARY-daemon")] {
        let d = root.join("proc").join(pid);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("comm"), format!("{comm}\n")).unwrap();
        std::fs::write(d.join("statm"), "100 50 0 0 0 0 0\n").unwrap();
    }
    std::fs::write(root.join("proc/cpuinfo"), "x").unwrap();
    let mut o = options(&s);
    o.system_root = Some(root);
    o.anonymous = Some(Style::Replace);
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_max_steps(16)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    h.run_steps(4);
    let (i, n) = {
        let app = h.state_mut();
        let i = app
            .islands
            .iter()
            .position(|x| x.title.starts_with("/proc"))
            .expect("the /proc island");
        let n = app.islands[i]
            .tree
            .nodes
            .iter()
            .position(|x| x.name.to_string_lossy().contains(CANARY))
            .expect("the process");
        (i, n as u32)
    };
    let mut found = Vec::new();
    leaks(&h, "the /proc island", &mut found);
    h.state_mut().select(i, n);
    h.run_steps(4);
    leaks(&h, "a process chosen", &mut found);
    h.state_mut().teleport_open = true;
    h.run_steps(3);
    leaks(&h, "the teleport menu", &mut found);
    assert!(found.is_empty(), "{found:#?}");
}
