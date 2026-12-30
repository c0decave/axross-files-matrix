//! A language picked in the Settings window does not go over the one of this
//! run's `--lang` (it is saved for the next start). A file of its own: the
//! language is process-wide.

mod support;

use std::time::Duration;

use axross_files_matrix::app::App;
use axross_files_matrix::i18n::{self, Lang};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use support::{Scratch, options};

#[test]
fn the_window_choice_leaves_the_command_line_language() {
    i18n::start(axross_files_matrix::CATALOGS, Some(Lang::De), Some("pl"));
    let s = Scratch::new("lang-menu");
    let mut o = options(&s);
    o.synthetic = Some(100);
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1200.0, 1600.0))
        .with_max_steps(32)
        .build_eframe(move |cc| App::new(cc, o));
    assert!(h.state_mut().settle(Duration::from_secs(60)));
    h.state_mut().settings_open = true;
    h.run_steps(30);
    // (the list may be below the window's scroll area: bring it into view)
    h.get_by_label("Español").scroll_to_me();
    h.run_steps(10);
    h.get_by_label("Español").click();
    h.run_steps(3);
    assert_eq!(h.state_mut().settings.language, "es", "the choice is kept");
    assert_eq!(i18n::lang(), Lang::De);
}
