//! The bar above: no two of its controls lie over each other at any width
//! and in any state - DEMO, VIVID, a search's hits widen it; where every
//! button does not fit they go into Menu (review of quit-menu, fm M1: at
//! 1000 - 1100 points Quit and Teleport, Sources and Overview overlapped).
//! Quit is reachable in every state: in the bar or in Menu.

mod support;

use axross_files_matrix::app::App;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use std::time::Duration;
use support::{Scratch, options};

#[test]
fn the_bar_s_controls_never_lie_over_each_other() {
    let mut bad = Vec::new();
    for (demo, vivid, search) in [
        (false, false, false),
        (true, false, false),
        (false, true, false),
        (false, false, true),
        (true, true, true),
    ] {
        for w in [
            1000.0f32, 1050.0, 1100.0, 1150.0, 1200.0, 1280.0, 1300.0, 1400.0,
        ] {
            let what = format!("demo {demo}, vivid {vivid}, search {search}, {w}");
            let s = Scratch::new(&format!("bar-{w}-{demo}-{vivid}-{search}"));
            let mut opts = options(&s);
            opts.synthetic = Some(500);
            opts.demo = demo;
            let mut h = Harness::builder()
                .allow_missing_glyphs()
                .with_size(egui::vec2(w, 700.0))
                .with_max_steps(32)
                .build_eframe(move |cc| App::new(cc, opts));
            assert!(h.state_mut().settle(Duration::from_secs(60)));
            if vivid {
                h.state_mut().settings.vivid_motion = true;
                h.state_mut().settings.reduce_motion = false;
            }
            if search {
                h.state_mut().search_text = "a".into();
                h.state_mut().run_search("a");
                h.state_mut().settle(Duration::from_secs(10));
            }
            h.run_steps(4);
            let nodes: Vec<(String, egui::Rect)> = h
                .query_all_by_role(egui::accesskit::Role::Button)
                .chain(h.query_all_by_role(egui::accesskit::Role::TextInput))
                .chain(h.query_all_by_role(egui::accesskit::Role::CheckBox))
                .chain(h.query_all_by_role(egui::accesskit::Role::Label))
                .filter(|n| n.rect().top() < 34.0)
                .map(|n| {
                    (
                        n.accesskit_node().label().unwrap_or_default().to_string(),
                        n.rect(),
                    )
                })
                .collect();
            for (i, a) in nodes.iter().enumerate() {
                for b in &nodes[i + 1..] {
                    if a.1.shrink(1.0).intersects(b.1.shrink(1.0))
                        && !a.1.contains_rect(b.1)
                        && !b.1.contains_rect(a.1)
                    {
                        bad.push(format!(
                            "{what}: '{}' {:?} over '{}' {:?}",
                            a.0, a.1, b.0, b.1
                        ));
                    }
                }
            }
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, 700.0));
            for (name, r) in &nodes {
                if !screen.contains_rect(r.shrink(0.5)) {
                    bad.push(format!("{what}: '{name}' off the window at {r:?}"));
                }
            }
            // Quit: in the bar, or in Menu
            let in_bar = nodes.iter().any(|n| n.0 == "Quit");
            let menu = nodes.iter().any(|n| n.0 == "Menu");
            if !in_bar && !menu {
                bad.push(format!("{what}: neither Quit nor Menu in the bar"));
            }
            if menu {
                h.get_by_label("Menu").click();
                h.run_steps(3);
                let quit = h
                    .query_all_by_role(egui::accesskit::Role::Button)
                    .find(|n| {
                        n.accesskit_node()
                            .label()
                            .unwrap_or_default()
                            .starts_with("Quit")
                    })
                    .map(|n| n.rect());
                match quit {
                    Some(r) if screen.contains_rect(r.shrink(0.5)) => {}
                    other => bad.push(format!("{what}: Menu → Quit at {other:?}")),
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
