//! The headset's panel: the App's own inspector and viewer, the islands,
//! the search with a keyboard of the panel's own (nothing typed leaves the
//! program: no system keyboard), and comfort - egui drawn into the panel's
//! texture ([`super::panel`]).

use super::locomotion::Comfort;
use crate::app::{App, HeadsetGo};
use std::time::Duration;

/// The panel's tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Islands,
    Inspector,
    Search,
    Viewer,
    Comfort,
}

impl Tab {
    pub const ALL: [(Tab, &'static str); 5] = [
        (Tab::Islands, "Islands"),
        (Tab::Inspector, "Inspector"),
        (Tab::Search, "Search"),
        (Tab::Viewer, "Viewer"),
        (Tab::Comfort, "Comfort"),
    ];
}

/// The designs a headset offers (measured in VR: docs/FLASH_SAFETY.md,
/// "In VR").
pub const DESIGNS: [(&str, &str); 3] = [
    ("matrix", "Matrix"),
    ("datastream", "Datastream"),
    ("lightgrid", "Lightgrid"),
];

/// What the panel shows and asks.
pub struct Desk {
    pub tab: Tab,
    /// A tab asked for (changed on the panel's clock: a cross-fade, at
    /// most twice a second).
    pub want_tab: Option<Tab>,
    pub query: String,
    /// Asked from the panel this frame.
    pub snap: Option<bool>,
    pub seated: Option<bool>,
    pub bring_panel: bool,
    pub leave: bool,
    leave_armed: bool,
    /// The viewer was open last frame (one opened: its tab is shown).
    viewer_was: bool,
}

impl Default for Desk {
    fn default() -> Desk {
        Desk::new()
    }
}

impl Desk {
    pub fn new() -> Desk {
        Desk {
            tab: Tab::Islands,
            want_tab: None,
            query: String::new(),
            snap: None,
            seated: None,
            bring_panel: false,
            leave: false,
            leave_armed: false,
            viewer_was: false,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, app: &mut App, comfort: &mut Comfort, low: &mut bool) {
        let green = egui::Color32::from_rgb(90, 230, 120);
        // (a file opened in the viewer - the inspector's View here: its tab)
        let viewer = app.viewer.is_some();
        if viewer && !self.viewer_was && self.tab != Tab::Viewer {
            self.want_tab = Some(Tab::Viewer);
        }
        self.viewer_was = viewer;
        egui::Frame::new()
            .fill(egui::Color32::from_rgba_premultiplied(4, 12, 6, 235))
            .stroke(egui::Stroke::new(1.5, egui::Color32::from_rgb(30, 110, 50)))
            .inner_margin(12.0)
            .show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("files-matrix VR").color(green).strong());
                    ui.separator();
                    for (t, label) in Tab::ALL {
                        let on = self.tab == t || self.want_tab == Some(t);
                        if ui.selectable_label(on, label).clicked() && self.tab != t {
                            self.want_tab = Some(t);
                        }
                    }
                });
                ui.separator();
                let rest = ui.available_height() - 24.0;
                egui::ScrollArea::vertical()
                    .id_salt(("afm vr tab", self.tab as u8))
                    .max_height(rest.max(40.0))
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.tab {
                        Tab::Islands => self.islands(ui, app),
                        Tab::Inspector => app.inspector_ui(ui),
                        Tab::Search => self.search_ui(ui, app),
                        Tab::Viewer => app.viewer_ui(ui),
                        Tab::Comfort => self.comfort(ui, app, comfort, low),
                    });
                // (what the App said last: one line at the foot)
                let said = app.toast_now().unwrap_or(" ").to_string();
                ui.add(
                    egui::Label::new(egui::RichText::new(said).color(egui::Color32::GRAY))
                        .truncate(),
                );
            });
    }

    fn islands(&mut self, ui: &mut egui::Ui, app: &mut App) {
        let rows = app.island_rows();
        if rows.is_empty() {
            ui.label("Reading the disks...");
            return;
        }
        for r in rows {
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(r.standing, egui::Button::new("Go"))
                    .clicked()
                {
                    app.ask_headset_go(HeadsetGo::Island(r.index));
                }
                ui.label(egui::RichText::new(&r.title).strong());
            });
            ui.label(egui::RichText::new(&r.caption).color(egui::Color32::GRAY));
            ui.add_space(4.0);
        }
    }

    fn search_ui(&mut self, ui: &mut egui::Ui, app: &mut App) {
        ui.horizontal(|ui| {
            ui.label("Find:");
            ui.label(
                egui::RichText::new(format!("{}_", self.query))
                    .monospace()
                    .strong(),
            );
        });
        // our own keyboard on the panel (no system keyboard: nothing typed
        // leaves the program)
        let mut changed = false;
        for row in ["1234567890", "qwertyuiop", "asdfghjkl.", "zxcvbnm-_ "] {
            ui.horizontal(|ui| {
                for c in row.chars() {
                    let label = if c == ' ' {
                        "space".to_string()
                    } else {
                        c.to_string()
                    };
                    if ui
                        .add(egui::Button::new(label).min_size(egui::vec2(34.0, 28.0)))
                        .clicked()
                        && self.query.len() < 64
                    {
                        self.query.push(c);
                        changed = true;
                    }
                }
            });
        }
        ui.horizontal(|ui| {
            if ui.button("Delete").clicked() {
                self.query.pop();
                changed = true;
            }
            if ui.button("Clear").clicked() {
                self.query.clear();
                changed = true;
            }
        });
        if changed {
            // (every island's tree, a little each frame: App::headset_step)
            app.run_search(&self.query);
        }
        ui.separator();
        let Some(s) = app.search.as_ref() else {
            return;
        };
        ui.label(format!(
            "{} found{}",
            s.hits.len(),
            if s.done { "" } else { " (still looking)" }
        ));
        let hits: Vec<_> = s.hits.iter().take(40).copied().collect();
        for (i, n) in hits {
            if ui.button(app.hit_name(i, n)).clicked() {
                app.select(i, n);
                app.ask_headset_go(HeadsetGo::Node(i, n));
            }
        }
    }

    fn comfort(&mut self, ui: &mut egui::Ui, app: &mut App, c: &mut Comfort, low: &mut bool) {
        ui.label("Teleport and snap turns are the default; smooth motion is asked for here.");
        ui.checkbox(&mut c.smooth_turn, "Smooth turning (instead of snap turns)");
        ui.checkbox(&mut c.smooth_flight, "Smooth flight with the left stick");
        ui.checkbox(
            &mut c.vignette,
            "Vignette in smooth motion (off: no boost - the flight stays slow)",
        );
        ui.checkbox(&mut c.blink, "A short dim at teleports and snap turns");
        ui.horizontal(|ui| {
            ui.label("Height:");
            if ui.selectable_label(!c.seated, "Standing").clicked() && c.seated {
                self.seated = Some(false);
            }
            if ui.selectable_label(c.seated, "Seated").clicked() && !c.seated {
                self.seated = Some(true);
            }
        });
        ui.horizontal(|ui| {
            ui.checkbox(&mut c.panel_follows, "The panel follows me");
            if ui.button("Bring the panel here").clicked() {
                self.bring_panel = true;
            }
        });
        ui.horizontal(|ui| {
            if ui.button("Snap left").clicked() {
                self.snap = Some(false);
            }
            if ui.button("Snap right").clicked() {
                self.snap = Some(true);
            }
        });
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Design:");
            let now = app.design();
            for (key, label) in DESIGNS {
                if ui.selectable_label(now == key, label).clicked() && now != key {
                    // (the window's change: drawn and mixed over 1.2 s, one
                    // at a time)
                    app.set_design(key);
                }
            }
        });
        ui.checkbox(
            low,
            "Low detail (one sample a pixel, a smaller picture: for a weaker GPU)",
        );
        let mut anon = crate::anon::on();
        if ui
            .checkbox(&mut anon, "Anonymous names (for casting and recording)")
            .changed()
        {
            app.set_anonymous(anon);
        }
        ui.label("Vivid motion is not offered in VR.");
        ui.add_space(12.0);
        if self.leave_armed {
            ui.horizontal(|ui| {
                if ui.button("Yes, leave VR").clicked() {
                    self.leave = true;
                }
                if ui.button("Stay").clicked() {
                    self.leave_armed = false;
                }
            });
        } else if ui.button("Leave VR").clicked() {
            self.leave_armed = true;
        }
    }
}

/// How long a headset frame lets the App work (the walks' batches, the
/// layouts, the cache): a frame at 90 Hz is 11 ms.
pub const APP_BUDGET: Duration = Duration::from_millis(3);
