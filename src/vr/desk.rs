//! The headset's panel: the window's own parts in VR - the islands, the
//! Teleport menu (systems, islands, districts, spots, hits), the Sources,
//! the inspector, the search, the viewer, a map of the world from above,
//! the colour legend, the Settings (the window's, shared) - and comfort.
//! The window's windows are drawn in the panel as they are in the window
//! (the App's egui is the panel's); a keyboard of the panel's own types
//! into the search, the Teleport menu's filter and the folder to add
//! (nothing typed leaves the program: no system keyboard).

use super::locomotion::Comfort;
use crate::app::{App, HeadsetGo, HeadsetWindow};
use crate::math::Vec3;
use std::time::Duration;

/// The panel's tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Islands,
    Teleport,
    Sources,
    Inspector,
    Search,
    Viewer,
    Map,
    Legend,
    Settings,
    Comfort,
}

impl Tab {
    pub const ALL: [(Tab, &'static str); 10] = [
        (Tab::Islands, "Islands"),
        (Tab::Teleport, "Teleport"),
        (Tab::Sources, "Sources"),
        (Tab::Inspector, "Inspector"),
        (Tab::Search, "Search"),
        (Tab::Viewer, "Viewer"),
        (Tab::Map, "Map"),
        (Tab::Legend, "Legend"),
        (Tab::Settings, "Settings"),
        (Tab::Comfort, "Comfort"),
    ];

    /// The window's window the tab shows.
    fn window(self) -> HeadsetWindow {
        match self {
            Tab::Teleport => HeadsetWindow::Teleport,
            Tab::Sources => HeadsetWindow::Sources,
            Tab::Settings => HeadsetWindow::Settings,
            _ => HeadsetWindow::None,
        }
    }
}

/// The designs a headset offers (measured in VR: docs/FLASH_SAFETY.md,
/// "In VR").
pub const DESIGNS: [(&str, &str); 3] = [
    ("matrix", "Matrix"),
    ("datastream", "Datastream"),
    ("lightgrid", "Lightgrid"),
];

/// Where the panel's keyboard types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Typing {
    Search,
    Filter,
    Folder,
}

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
    /// A place on the map pointed at (x, z).
    pub map_go: Option<(f32, f32)>,
    /// What the pointer is on (its name), and where the player stands
    /// and looks (the map's mark).
    pub hover: Option<String>,
    pub player: (Vec3, f32),
    /// The keyboard's upper case.
    shift: bool,
    /// Anonymous names were on at the last frame.
    anon_was: bool,
    /// axross's remote systems asked for: the question shown.
    axross_confirm: bool,
    /// The viewer was open last frame (one opened: its tab is shown).
    viewer_was: bool,
}

impl Default for Desk {
    fn default() -> Desk {
        Desk::new()
    }
}

/// The keyboard's rows (lower case; Shift for upper).
/// (what a path or a name may hold: the signs, German's letters - review
/// 12, L-10; the row with the space last, Shift and Delete after it)
const KEYS: [&str; 5] = [
    "1234567890-+",
    "qwertyuiop/\\",
    "asdfghjkl:~@",
    "\u{e4}\u{f6}\u{fc}\u{df}()',&#",
    "zxcvbnm._ ",
];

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
            map_go: None,
            hover: None,
            player: (Vec3::ZERO, 0.0),
            shift: false,
            anon_was: false,
            axross_confirm: false,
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
        // (anonymous names gone on - here or in the shared Settings: what
        // was typed into the Search tab may be a name, cleared as the
        // window's fields are - review 12, L-3)
        let anon = crate::anon::on();
        if anon && !self.anon_was {
            self.query.clear();
        }
        self.anon_was = anon;
        let ctx = ui.ctx().clone();
        egui::Frame::new()
            .fill(egui::Color32::from_rgba_premultiplied(4, 12, 6, 235))
            .stroke(egui::Stroke::new(1.5, egui::Color32::from_rgb(30, 110, 50)))
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.set_min_size(ui.available_size());
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new("VR").color(green).strong());
                    for (t, label) in Tab::ALL {
                        let on = self.tab == t || self.want_tab == Some(t);
                        if ui.selectable_label(on, label).clicked() && self.tab != t {
                            self.want_tab = Some(t);
                        }
                    }
                });
                ui.separator();
                let typing = match self.tab {
                    Tab::Search => Some(Typing::Search),
                    Tab::Teleport => Some(Typing::Filter),
                    Tab::Sources => Some(Typing::Folder),
                    _ => None,
                };
                let keys_h = if typing.is_some() {
                    4.0 * 30.0 + 8.0
                } else {
                    0.0
                };
                let foot_h = 22.0;
                let body_h = (ui.available_height() - keys_h - foot_h).max(60.0);
                let body = egui::Rect::from_min_size(
                    ui.cursor().min,
                    egui::vec2(ui.available_width(), body_h),
                );
                // (the window's windows stand in the tab's body)
                app.set_panel_area(body.shrink(4.0));
                let w = self.tab.window();
                ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
                    if self.tab == Tab::Legend {
                        // (the legend paints its own place in the body)
                        let r = egui::Rect::from_min_size(
                            ui.cursor().min,
                            egui::vec2(ui.available_width(), body_h - 8.0),
                        );
                        ui.allocate_rect(r, egui::Sense::hover());
                        app.legend_ui(ui, r);
                        return;
                    }
                    // (the scroll bar always there: one that came and went
                    // with the content's height changed the layout every
                    // other frame - text flickering at half the frame rate,
                    // finer than the guard's degree cells, caught by the
                    // meter: tests/vr_gpu.rs)
                    egui::ScrollArea::vertical()
                        .id_salt(("afm vr tab", self.tab as u8))
                        .max_height(body_h)
                        .auto_shrink([false, false])
                        .scroll_bar_visibility(
                            egui::scroll_area::ScrollBarVisibility::AlwaysVisible,
                        )
                        .show(ui, |ui| match self.tab {
                            Tab::Islands => self.islands(ui, app),
                            Tab::Teleport => {
                                ui.label("The Teleport menu - type its filter below.");
                            }
                            Tab::Sources => {
                                ui.label("The Sources - type a folder's path below.");
                            }
                            Tab::Inspector => app.inspector_ui(ui),
                            Tab::Search => self.search_ui(ui, app),
                            Tab::Viewer => app.viewer_ui(ui),
                            Tab::Map => self.map(ui, app),
                            Tab::Legend => {}
                            Tab::Settings => {
                                ui.label(
                                    "The window's Settings, shared with it. In VR: no scanlines \
                                     (a display's rows, seen through lenses), no labels over the \
                                     city (what the pointer is on is said at the panel's foot), \
                                     the headset sets the frame rate; Reduce motion turns smooth \
                                     motion off.",
                                );
                            }
                            Tab::Comfort => self.comfort(ui, app, comfort, low),
                        });
                });
                if app.headset_windows(&ctx, w) {
                    // (its window's X: the panel's first tab)
                    self.want_tab = Some(Tab::Islands);
                }
                if let Some(t) = typing {
                    let at = egui::pos2(body.left(), body.bottom() + 4.0);
                    egui::Area::new(egui::Id::unique("afm vr keys"))
                        .fixed_pos(at)
                        .order(egui::Order::Foreground)
                        .show(&ctx, |ui| self.keyboard(ui, app, t));
                }
                // (what the pointer is on, else what the App said last)
                let foot = egui::pos2(body.left(), body.bottom() + keys_h + 2.0);
                let said = self
                    .hover
                    .clone()
                    .or_else(|| app.toast_now().map(String::from))
                    .unwrap_or_else(|| " ".into());
                egui::Area::new(egui::Id::unique("afm vr foot"))
                    .fixed_pos(foot)
                    .order(egui::Order::Foreground)
                    .show(&ctx, |ui| {
                        ui.add(
                            egui::Label::new(egui::RichText::new(said).color(egui::Color32::GRAY))
                                .truncate(),
                        );
                    });
            });
    }

    /// The panel's keyboard, typing into `t`.
    fn keyboard(&mut self, ui: &mut egui::Ui, app: &mut App, t: Typing) {
        let mut typed: Option<char> = None;
        let mut back = false;
        let mut clear = false;
        for row in KEYS {
            ui.horizontal(|ui| {
                for c in row.chars() {
                    // (ß has no capital of one letter: it stays)
                    let c = if self.shift && c != '\u{df}' {
                        c.to_uppercase().next().unwrap_or(c)
                    } else {
                        c
                    };
                    let label = if c == ' ' {
                        "space".to_string()
                    } else {
                        c.to_string()
                    };
                    if ui
                        .add(egui::Button::new(label).min_size(egui::vec2(28.0, 24.0)))
                        .clicked()
                    {
                        typed = Some(c);
                    }
                }
                if row.ends_with(' ') {
                    if ui.selectable_label(self.shift, "Shift").clicked() {
                        self.shift = !self.shift;
                    }
                    back = ui.button("Delete").clicked();
                    clear = ui.button("Clear").clicked();
                }
            });
        }
        let text: &mut String = match t {
            Typing::Search => &mut self.query,
            Typing::Filter => &mut app.teleport_filter,
            Typing::Folder => &mut app.add_source_text,
        };
        let before = text.clone();
        if let Some(c) = typed
            && text.chars().count() < 200
        {
            text.push(c);
        }
        if back {
            text.pop();
        }
        if clear {
            text.clear();
        }
        if t == Typing::Search && *text != before {
            // (every island's tree, a little each frame: App::headset_step)
            let q = text.clone();
            app.run_search(&q);
        }
    }

    fn islands(&mut self, ui: &mut egui::Ui, app: &mut App) {
        ui.horizontal(|ui| {
            if ui
                .button("Home")
                .on_hover_text("Back to the first view")
                .clicked()
            {
                app.home();
            }
            if ui.button("The world from above").clicked() {
                app.overview(false);
            }
        });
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
                if ui
                    .add_enabled(r.standing, egui::Button::new("Frame"))
                    .on_hover_text("See it whole (Z), kept framed while it grows")
                    .clicked()
                {
                    app.frame_island(r.index);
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
        ui.label(
            egui::RichText::new(
                "Names, and the access view's terms: is:setuid, is:world-writable, \
                 is:unreadable, owner:root ...",
            )
            .color(egui::Color32::GRAY),
        );
        ui.horizontal(|ui| {
            if ui.button("Previous hit").clicked() {
                app.previous_hit(true);
            }
            if ui.button("Next hit (N)").clicked() {
                app.next_hit(true);
            }
        });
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

    /// The world from above: each island's ground, the player's place and
    /// way; pointed at with the trigger, a teleport there.
    fn map(&mut self, ui: &mut egui::Ui, app: &mut App) {
        let Some(world) = app.world_bounds() else {
            ui.label("Reading the disks...");
            return;
        };
        let avail = ui.available_size();
        let side = avail.x.min(avail.y - 24.0).max(80.0);
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(avail.x, side), egui::Sense::click());
        let (w, d) = (world.max.x - world.min.x, world.max.z - world.min.z);
        let k = (rect.width() / w.max(1.0)).min(rect.height() / d.max(1.0)) * 0.94;
        let mid = world.center();
        let to = |x: f32, z: f32| rect.center() + egui::vec2((x - mid.x) * k, (z - mid.z) * k);
        let from = |p: egui::Pos2| {
            let v = p - rect.center();
            (mid.x + v.x / k, mid.z + v.y / k)
        };
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 4.0, egui::Color32::from_rgb(2, 8, 5));
        for r in app.island_rows() {
            let Some(b) = app.island_bounds(r.index) else {
                continue;
            };
            let a = to(b.min.x, b.min.z);
            let c = to(b.max.x, b.max.z);
            painter.rect_filled(
                egui::Rect::from_two_pos(a, c),
                2.0,
                egui::Color32::from_rgb(18, 70, 34),
            );
            painter.text(
                a + egui::vec2(2.0, 2.0),
                egui::Align2::LEFT_TOP,
                &r.title,
                egui::FontId::proportional(10.0),
                egui::Color32::from_rgb(140, 220, 160),
            );
        }
        let (p, yaw) = self.player;
        let here = to(p.x, p.z);
        let way = crate::camera::forward_of(yaw, 0.0);
        painter.circle_filled(here, 4.0, egui::Color32::from_rgb(230, 240, 120));
        painter.line_segment(
            [here, here + egui::vec2(way.x, way.z) * 14.0],
            (2.0, egui::Color32::from_rgb(230, 240, 120)),
        );
        if resp.clicked()
            && let Some(at) = resp.interact_pointer_pos()
        {
            self.map_go = Some(from(at));
        }
        ui.label(
            egui::RichText::new("Point and pull the trigger: a teleport there.")
                .color(egui::Color32::GRAY),
        );
    }

    fn comfort(&mut self, ui: &mut egui::Ui, app: &mut App, c: &mut Comfort, low: &mut bool) {
        ui.label("Teleport and snap turns are the default; smooth motion is asked for here.");
        let calm = app.settings.reduce_motion;
        ui.add_enabled(
            !calm,
            egui::Checkbox::new(&mut c.smooth_turn, "Smooth turning (instead of snap turns)"),
        );
        ui.add_enabled(
            !calm,
            egui::Checkbox::new(&mut c.smooth_flight, "Smooth flight with the left stick"),
        );
        if calm {
            ui.label(
                egui::RichText::new("Reduce motion (Settings) is on: no smooth motion.")
                    .color(egui::Color32::GRAY),
            );
        }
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
            "Low detail (one sample a pixel, simpler shading: for a weaker GPU; the picture's \
             size is the headset's, set at start)",
        );
        let mut anon = crate::anon::on();
        if ui
            .checkbox(&mut anon, "Anonymous names (for casting and recording)")
            .changed()
        {
            app.set_anonymous(anon);
        }
        if super::run::VIVID_IN_VR {
            ui.label("Vivid motion: as the window's setting (Settings).");
        } else {
            ui.label(
                egui::RichText::new(
                    "Vivid motion is not offered in VR: measured in a headset's view, it \
                     flashes past the rule (docs/FLASH_SAFETY.md). The window's setting \
                     stays the window's.",
                )
                .color(egui::Color32::GRAY),
            );
        }
        ui.separator();
        let mut ax = app.headset_axross();
        if ui
            .checkbox(
                &mut ax,
                "axross's remote systems (VR then talks to axross's local server)",
            )
            .changed()
        {
            if ax {
                // (asked once more before it goes on - review 12, I-6)
                self.axross_confirm = true;
            } else {
                self.axross_confirm = false;
                app.set_headset_axross(false);
            }
        }
        ui.label(
            egui::RichText::new(
                "Off by default. On, this program talks to axross's local MCP server, \
                 which reaches your remote systems over the network as in the window - \
                 even if the window's \"Look for axross's MCP server\" is off; an axross \
                 installed already, never downloaded from VR. Kept for the next starts, \
                 said at each. The headset's runtime still gets only the pictures.",
            )
            .color(egui::Color32::GRAY),
        );
        if self.axross_confirm && !app.headset_axross() {
            ui.label(
                "Turn on axross's remote systems in VR - network traffic to your remote systems?",
            );
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    self.axross_confirm = false;
                }
                // (apart from Cancel: a trigger pulled twice lands on nothing)
                ui.add_space(48.0);
                if ui.button("Yes, turn it on").clicked() {
                    self.axross_confirm = false;
                    app.set_headset_axross(true);
                }
            });
        }
        ui.add_space(8.0);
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
