//! What the check for updates finds is said in the window (review 8: the
//! notice was taken by no one - "say when one is out", the default, said
//! nothing).

mod support;

use axross_files_matrix::update::{self, Reply, UpdateMode, Version};
use axross_files_matrix::update_ui::{Source, Stage, Updater};
use std::sync::Arc;
use std::time::Duration;
use support::{Scratch, options};

/// GitHub as the check sees it: 99.0.0 is out.
struct Out;
impl update::Fetch for Out {
    fn get(&self, _: &str) -> Result<Reply, String> {
        let body = br#"{"tag_name": "v99.0.0", "draft": false, "prerelease": false, "assets": []}"#;
        Ok(Reply {
            status: 200,
            location: None,
            length: Some(body.len() as u64),
            body: Box::new(&body[..]),
        })
    }
}

#[test]
fn a_new_release_is_said_in_the_window() {
    if !support::gpu_available() {
        return;
    }
    let s = Scratch::new("update-notice");
    let mut u = Updater::with_source(
        update::detect(
            "linux",
            "x86_64",
            &s.0.join("bin/axross-files-matrix"),
            None,
            None,
        ),
        Source {
            web: Arc::new(Out),
            keys: vec![[1u8; 32]],
            cache: s.0.join("cache"),
            self_test: |_, _| Ok(()),
            network: update::Network::default,
            current: Version(0, 0, 1),
        },
    );
    // (the check at the start, in the background)
    let ctx = egui::Context::default();
    let end = std::time::Instant::now() + Duration::from_secs(10);
    loop {
        u.tick(&ctx, UpdateMode::Notify);
        u.poll(&ctx);
        if matches!(u.stage, Stage::Available(_)) {
            break;
        }
        assert!(std::time::Instant::now() < end, "{:?}", u.stage);
        std::thread::sleep(Duration::from_millis(20));
    }
    let mut h = support::harness(options(&s), egui::vec2(1280.0, 800.0));
    support::settle(&mut h);
    h.state_mut().set_updater(u);
    for _ in 0..3 {
        h.step();
    }
    let mut shown = Vec::new();
    fn walk(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(t) => out.push(t.galley.text().to_string()),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    for c in &h.output().shapes {
        walk(&c.shape, &mut shown);
    }
    assert!(
        shown.iter().any(|t| t.contains("99.0.0 is out")),
        "not said: {shown:?}"
    );
}
