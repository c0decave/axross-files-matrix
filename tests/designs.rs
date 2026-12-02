//! The designs (Matrix, Datastream, Lightgrid): chosen in Settings and
//! kept, switched live - the old and the new mixed over a second, one
//! change at a time and at most two a second - the camera's flights as the
//! design has them (the classic flight with reduced motion), the demo in
//! the user's design, and the real names in the labels whatever the
//! design draws on its towers. No GPU needed (the window's own state).

mod support;

use axross_files_matrix::app::{App, DESIGN_SECONDS, LOOK_GAP};
use axross_files_matrix::theme::{self, FlightStyle};
use egui_kittest::Harness;
use std::time::Duration;
use support::{Scratch, options, painted_texts};

fn window(s: &Scratch, settings: &str, files: usize) -> Harness<'static, App> {
    window_sized(s, settings, files, egui::vec2(1280.0, 800.0))
}

fn window_sized(
    s: &Scratch,
    settings: &str,
    files: usize,
    size: egui::Vec2,
) -> Harness<'static, App> {
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(s.0.join("config/settings.json"), settings).unwrap();
    let mut o = options(s);
    o.synthetic = Some(files);
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(size)
        .with_max_steps(16)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    h.run_steps(3);
    h
}

/// The design kept in the settings file.
fn kept(s: &Scratch) -> String {
    let text = std::fs::read_to_string(s.0.join("config/settings.json")).unwrap();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    v["theme"].as_str().unwrap_or("").to_string()
}

/// Frames for `seconds` of the window's clock (a frame a thirtieth).
fn run(h: &mut Harness<'static, App>, seconds: f32) {
    for _ in 0..(seconds * 30.0).ceil() as usize {
        h.state_mut().pump(Duration::from_millis(2));
        h.run_steps(1);
    }
}

#[test]
fn a_design_chosen_is_kept_and_starts_with_its_own_colours() {
    let s = Scratch::new("designs-kept");
    let mut h = window(&s, r#"{"hint_seen": true, "theme": "datastream"}"#, 3000);
    assert_eq!(h.state_mut().design(), "datastream");
    assert_eq!(
        h.state_mut().design_blend(),
        1.0,
        "at the start: no change runs"
    );
    let v = h.ctx.global_style().visuals.clone();
    assert_eq!(v.override_text_color, Some(theme::DATASTREAM.text));
    assert_eq!(v.panel_fill, theme::DATASTREAM.ground);
    // the curved fly-through and its bank, as the design has them
    assert_eq!(h.state_mut().flight_style(), theme::DATASTREAM.flight);
    // a key not known: Matrix
    let s2 = Scratch::new("designs-unknown");
    let mut h2 = window(
        &s2,
        r#"{"hint_seen": true, "theme": "no-such-design"}"#,
        500,
    );
    assert_eq!(h2.state_mut().design(), "matrix");
}

#[test]
fn a_design_switched_live_is_mixed_in_over_a_second_and_kept() {
    let s = Scratch::new("designs-live");
    let mut h = window(&s, r#"{"hint_seen": true}"#, 3000);
    assert_eq!(h.state_mut().design(), "matrix");
    h.state_mut().set_design("lightgrid");
    assert_eq!(h.state_mut().design(), "lightgrid");
    assert_eq!(kept(&s), "lightgrid", "kept at once");
    // (the old and the new mixed: under way a frame later, done after
    // DESIGN_SECONDS - never a cut)
    run(&mut h, 2.0 / 30.0);
    let k = h.state_mut().design_blend();
    assert!(k > 0.0 && k < 0.2, "under way: {k}");
    run(&mut h, DESIGN_SECONDS * 0.5);
    let k = h.state_mut().design_blend();
    assert!(k > 0.3 && k < 0.9, "halfway: {k}");
    // the buildings' colours morph into the new ones (as a change of
    // colours does)
    assert!(
        h.state_mut().morphing()
            || h.state_mut()
                .islands
                .iter()
                .any(|i| i.morph_next || i.layout_pending),
        "the colours morph"
    );
    run(&mut h, DESIGN_SECONDS);
    assert_eq!(h.state_mut().design_blend(), 1.0);
    let v = h.ctx.global_style().visuals.clone();
    assert_eq!(v.override_text_color, Some(theme::LIGHTGRID.text));
    // the same again: nothing changes
    h.state_mut().set_design("lightgrid");
    assert_eq!(h.state_mut().design_blend(), 1.0);
}

#[test]
fn designs_switched_fast_come_one_at_a_time_at_most_twice_a_second() {
    let s = Scratch::new("designs-fast");
    let mut h = window(&s, r#"{"hint_seen": true}"#, 2000);
    // (a design asked for every tenth of a second, round and round: each
    // change begins only when the one before is over - its mix is never
    // cut short - and the looks' clock spaces them)
    let order = ["datastream", "lightgrid", "matrix"];
    let mut starts = Vec::new();
    let mut last = h.state_mut().design();
    for k in 0..90 {
        if k % 3 == 0 {
            let want = order[(k / 3) % 3];
            h.state_mut().set_design(want);
        }
        let now = h.state_mut().design();
        if now != last {
            starts.push(k as f32 / 30.0);
            // (a change begins from a finished one: from the design shown
            // whole)
            last = now;
        }
        run(&mut h, 1.0 / 30.0);
    }
    assert!(starts.len() >= 2, "the changes came: {starts:?}");
    for w in starts.windows(2) {
        let gap = w[1] - w[0];
        assert!(
            gap >= DESIGN_SECONDS.max(LOOK_GAP) - 0.04,
            "a change before the last was over: {starts:?}"
        );
    }
}

#[test]
fn reduced_motion_flies_the_classic_way_in_any_design() {
    let s = Scratch::new("designs-reduce");
    let mut h = window(
        &s,
        r#"{"hint_seen": true, "theme": "lightgrid", "reduce_motion": true}"#,
        1000,
    );
    assert_eq!(h.state_mut().design(), "lightgrid");
    assert_eq!(h.state_mut().flight_style(), FlightStyle::CLASSIC);
    h.state_mut().settings.reduce_motion = false;
    assert_eq!(h.state_mut().flight_style(), theme::LIGHTGRID.flight);
}

#[test]
fn the_demo_is_shown_in_the_user_s_design() {
    let s = Scratch::new("designs-demo");
    std::fs::create_dir_all(s.0.join("config")).unwrap();
    std::fs::write(
        s.0.join("config/settings.json"),
        r#"{"hint_seen": true, "theme": "datastream", "low_detail": true}"#,
    )
    .unwrap();
    let mut o = options(&s);
    o.demo = true;
    o.demo_scale = 0.1;
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1280.0, 800.0))
        .with_max_steps(16)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    assert_eq!(h.state_mut().design(), "datastream");
    assert!(h.state_mut().settings.low_detail);
}

#[test]
fn the_real_names_are_in_the_labels_whatever_the_towers_show() {
    // (Datastream's text on the towers is a pattern of glyphs, not the
    // files' names: the labels and the inspector name them, as in every
    // design)
    let s = Scratch::new("designs-names");
    let mut h = window(&s, r#"{"hint_seen": true, "theme": "datastream"}"#, 300);
    let (pos, target) = {
        let app = h.state_mut();
        let c = app
            .islands
            .iter()
            .filter_map(|i| i.city.as_ref())
            .find(|c| c.ring != axross_files_matrix::city::Ring::Hardware)
            .unwrap();
        let mid = c.center();
        (
            mid + axross_files_matrix::math::vec3(0.0, c.side() * 0.6, c.side() * 0.6),
            mid,
        )
    };
    h.state_mut().look_from(pos, target);
    run(&mut h, 0.5);
    let texts = painted_texts(&mut h);
    let names: Vec<String> = {
        let app = h.state_mut();
        let i = app
            .islands
            .iter()
            .position(|i| i.hw.is_none() && i.city.is_some())
            .unwrap();
        app.islands[i]
            .tree
            .nodes
            .iter()
            .map(|n| n.name.to_string_lossy().to_string())
            .filter(|n| n.len() > 3)
            .collect()
    };
    assert!(
        texts
            .iter()
            .any(|t| names.iter().any(|n| t.contains(n.as_str()))),
        "a real name in the labels: {texts:?}"
    );
}

#[test]
fn the_design_is_picked_in_settings_and_mixed_in_live() {
    use egui_kittest::kittest::Queryable;
    let s = Scratch::new("designs-settings");
    // (a tall window: the whole of Settings in sight, its Look too)
    let mut h = window_sized(
        &s,
        r#"{"hint_seen": true}"#,
        1000,
        egui::vec2(1280.0, 2400.0),
    );
    h.state_mut().settings_open = true;
    run(&mut h, 0.5);
    // the box shows the design, its words beside it; picked from its list
    h.get_by_value("Matrix").click();
    run(&mut h, 0.2);
    h.get_by_label("Lightgrid").click();
    run(&mut h, 2.0 / 30.0);
    assert_eq!(h.state_mut().design(), "lightgrid");
    assert_eq!(kept(&s), "lightgrid");
    let k = h.state_mut().design_blend();
    assert!(k < 1.0, "mixed in, not cut: {k}");
    // (its words under the box, and the toast that says it)
    assert!(h.query_all_by_label_contains("edge-lit blocks").count() >= 2);
    run(&mut h, DESIGN_SECONDS + 0.2);
    assert_eq!(h.state_mut().design_blend(), 1.0);
}
