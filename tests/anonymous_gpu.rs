//! Anonymous mode names no GPU model (a part of the machine, as its disks
//! are): not in the status line, the settings, help or `--debug-lod`'s
//! line - and names it again when switched off. (Its own process: the
//! mode is the program's.)

mod support;

use axross_files_matrix::anon::Style;
use axross_files_matrix::app::App;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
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
fn the_gpus_model_is_a_part_too() {
    if !support::gpu_available() {
        return;
    }
    let s = Scratch::new("anon-gpu");
    let mut o = options(&s);
    o.paths = vec![s.0.clone()];
    o.debug_lod = true;
    o.anonymous = Some(Style::Replace);
    let mut h = support::harness(o, egui::vec2(1280.0, 800.0));
    support::settle(&mut h);
    h.state_mut()
        .name_gpu(&format!("Vulkan · {CANARY} RTX 9000 (discrete)"));
    let mut found = Vec::new();
    for (step, open) in [("the view", 9), ("settings", 2), ("help", 3)] {
        {
            let app = h.state_mut();
            app.settings_open = open == 2;
            app.help_open = open == 3;
        }
        h.run_steps(3);
        let _ = h.render();
        leaks(&h, step, &mut found);
    }
    // (the level of detail's line, as written to stderr)
    for _ in 0..40 {
        h.step();
    }
    let line = h.state_mut().lod_debug_line().to_string();
    assert!(!line.to_uppercase().contains(CANARY), "{line}");
    assert!(found.is_empty(), "{found:#?}");
    // and named when it is off
    h.state_mut().set_anonymous(false);
    h.state_mut().settings_open = true;
    h.run_steps(3);
    assert!(texts(&h).iter().any(|t| t.contains(CANARY)));
}
