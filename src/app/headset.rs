//! The App driven by a headset (`--vr`, src/vr/run.rs): the same core the
//! window drives - every island the window has (the mountpoints, the
//! folders added in Sources or named on the command line, the system's
//! own trees, the machine), the walk cache, the search, the inspector and
//! the viewer - with what differs in a headset:
//!
//! - **Nothing on a network.** No axross server is looked for or started
//!   (the demo's neither), no update is checked, the axross program is
//!   not asked (the window's [`StartOptions::headset`]).
//! - **Nothing opened in a desktop program.** A program opened on the
//!   desktop would be where no one looks: Open, Show in file manager and
//!   Open in axross are not offered, nor Copy path.
//! - **The player moves, not a camera.** The inspector's "Teleport here"
//!   and "See the island" are asked of the headset ([`App::take_headset_go`]),
//!   which moves the player on its own clock of cuts; the window's camera
//!   is not used.
//! - **The headset's frames.** Each takes the App's work of a frame in a
//!   bound of a few milliseconds ([`App::headset_step`]): the walks'
//!   batches, the layouts, the cache, the previews and the viewer's reads
//!   come from their threads - a slow disk never holds a frame.

use super::*;
use crate::math::Ray;

/// A move asked from the headset's panel: the headset makes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeadsetGo {
    /// Before a node of an island (its index), facing it.
    Node(usize, NodeId),
    /// An island seen whole.
    Island(usize),
}

/// The window's window a headset's panel tab shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeadsetWindow {
    None,
    Teleport,
    Sources,
    Settings,
}

/// The settings as a start would read them (to know what VR was asked
/// for before the App is made).
fn settings_of(opts: &StartOptions) -> Option<Settings> {
    let config = opts.config_dir.clone().unwrap_or_else(settings::config_dir);
    Some(settings::peek(&config.join(settings::FILE)))
}

/// One island as the headset's list shows it.
#[derive(Clone, Debug)]
pub struct IslandRow {
    pub index: usize,
    pub title: String,
    pub caption: String,
    /// It has a city to go to.
    pub standing: bool,
}

impl App {
    /// The App for a headset: the window's core, `ctx` the headset panel's
    /// egui, nothing on a network (see the module).
    pub fn for_headset(ctx: &egui::Context, mut opts: StartOptions) -> App {
        opts.headset = true;
        // (axross's local server only when asked for in VR: its setting,
        // or `--vr --axross`; never the demo's - and never an update check)
        // (a made-up city - the demo, --synthetic - reads nothing of this
        // machine's: never the setting kept from before; review 12, L-2)
        let made_up = opts.demo || opts.synthetic.is_some();
        let asked =
            opts.headset_axross || (!made_up && settings_of(&opts).is_some_and(|s| s.vr_axross));
        opts.mcp = asked && opts.mcp;
        opts.headset_axross = asked && opts.mcp;
        // (a client given - the tests' - is used only once asked for:
        // `populate` connects nothing in a headset without the opt-in)
        opts.updates = false;
        let mut app = App::with_context(ctx, opts, None);
        if app.opts.headset_axross {
            // (said at each start it applies to - review 12, I-6)
            eprintln!(
                "axross-files-matrix --vr: axross's remote systems are on (asked before; off in the Comfort tab)"
            );
            app.toast("axross's remote systems are on (asked before; off in Comfort)".into());
        }
        app
    }

    /// axross's local server in VR (the remote systems), turned on or off
    /// from the headset's panel: kept in the settings, connected or shut
    /// down at once. The runtime still gets the eyes' pictures only; what
    /// goes over a network is then axross's, as in the window.
    pub fn set_headset_axross(&mut self, on: bool) {
        if on == self.opts.headset_axross || self.opts.demo || self.opts.synthetic.is_some() {
            return;
        }
        self.settings.vr_axross = on;
        let _ = self.save_settings();
        self.opts.headset_axross = on;
        self.opts.mcp = on;
        if on {
            self.toast("VR now talks to axross's local server (its remote systems)".into());
            self.connect_mcp();
            self.probe_axross();
        } else {
            self.shutdown_mcp();
            self.mcp = McpState::Off;
            self.axross = Axross::Missing;
            self.toast("VR no longer talks to axross's server".into());
        }
    }

    /// Whether axross's server was asked for in VR.
    pub fn headset_axross(&self) -> bool {
        self.opts.headset_axross
    }

    /// A headset frame's share of the App's work, within `budget` all told
    /// (review 12, I-8): what came from the threads, the preview waiting
    /// its turn, a design's change, the search's next part.
    pub fn headset_step(&mut self, budget: Duration) {
        self.frames += 1;
        // (the window's teleports waiting their turn: the window takes
        // them in its view; a headset here)
        if let Some((p, y, pi)) = self.queued_teleport
            && self.time() - self.last_teleport >= TELEPORT_GAP
        {
            self.queued_teleport = None;
            self.teleport(p, y, pi);
        }
        if let Some((i, n)) = self.queued_target
            && self.time() - self.last_teleport >= TELEPORT_GAP
        {
            self.teleport_to(i, n);
        }
        // (another design: the panel's colours with it)
        if self.visuals_key != self.theme.key {
            self.visuals_key = self.theme.key;
            self.egui_ctx.set_visuals(theme::visuals(self.theme));
        }
        // (the search's share comes out of the budget, not on top of it)
        let search = Duration::from_millis(1).min(budget / 3);
        let t0 = Instant::now();
        self.pump(budget.saturating_sub(search));
        self.show_waiting_preview();
        self.step_design();
        self.step_search(budget.saturating_sub(t0.elapsed()).max(search));
        self.step_pillars();
        self.say_unsaved();
    }

    /// The player's eye as the App's camera (the spots saved, the far view
    /// raised, the search's next hit are measured from it): set each frame,
    /// any flight ended - a move the App makes after it (Home, a spot, a
    /// system's district, the first view) shows as a new destination
    /// ([`Camera::destination`]), which the headset takes as one cut.
    pub fn headset_view(&mut self, eye: Vec3, yaw: f32, pitch: f32) {
        let c = &mut self.camera;
        c.flight = None;
        c.pos = eye;
        c.yaw = yaw;
        c.pitch = pitch;
        c.target = eye + crate::camera::forward_of(yaw, pitch) * c.distance.max(1.0);
    }

    /// Where the windows drawn in the headset's panel stand (its tab's
    /// area, in the panel's points).
    pub fn set_panel_area(&mut self, area: Rect) {
        self.view_rect = area;
        self.view_aspect = area.width() / area.height().max(1.0);
    }

    /// The window's own windows in the headset's panel, as the tab asks:
    /// the Teleport menu (systems, islands, districts, spots, hits), the
    /// Sources, the Settings - and whatever asks a question (vivid motion's
    /// warning, an Open's question), on the window's one clock. True when
    /// the tab's window was closed by its X (the panel then leaves its tab
    /// - review 12, L-10: the X did nothing, the tab opened it again).
    pub fn headset_windows(&mut self, ctx: &egui::Context, tab: HeadsetWindow) -> bool {
        let want = |w: HeadsetWindow| tab == w;
        self.teleport_open = want(HeadsetWindow::Teleport);
        self.sources_open = want(HeadsetWindow::Sources);
        self.settings_open = want(HeadsetWindow::Settings);
        self.windows_in_turn(ctx);
        self.teleport_window(ctx);
        self.sources_window(ctx);
        self.settings_window(ctx);
        self.vivid_dialog(ctx);
        self.open_ask_window(ctx);
        match tab {
            HeadsetWindow::Teleport => !self.teleport_open,
            HeadsetWindow::Sources => !self.sources_open,
            HeadsetWindow::Settings => !self.settings_open,
            HeadsetWindow::None => false,
        }
    }

    /// The colour legend (L in the window) in `rect` of the panel: its
    /// heights' and colours' rows switch them, its access rows search.
    pub fn legend_ui(&mut self, ui: &Ui, rect: Rect) {
        match self.legend(ui, rect) {
            Some(LegendAct::NextSize) => {
                let m = self.size_mode().next();
                self.set_size_mode(m);
            }
            Some(LegendAct::NextColor) => {
                let m = match self.color_mode() {
                    city::ColorMode::Type => city::ColorMode::Access,
                    city::ColorMode::Access => city::ColorMode::Type,
                };
                self.set_color_mode(m);
            }
            Some(LegendAct::Find(q)) => self.run_search(q),
            None => {}
        }
    }

    /// The search's hit before the last one gone to (the window's
    /// Shift+N).
    pub fn previous_hit(&mut self, teleport: bool) {
        let Some(len) = self.search.as_ref().map(|s| s.hits.len()) else {
            return;
        };
        if len == 0 {
            return;
        }
        self.search_index = (self.search_index + 2 * len - 2) % len;
        self.next_hit(teleport);
    }

    /// The move the panel asked for, taken.
    pub fn take_headset_go(&mut self) -> Option<HeadsetGo> {
        self.headset_go.take()
    }

    /// Asks the headset for a move (the headset's own panel: the islands'
    /// list, a search hit).
    pub fn ask_headset_go(&mut self, go: HeadsetGo) {
        self.headset_go = Some(go);
    }

    /// The cities standing, as [`city::pick`] and [`city::solid`] take
    /// them.
    pub fn standing_cities(&self) -> Vec<&IslandCity> {
        self.cities()
    }

    /// What a ray in the world meets first (its island the App's index); a
    /// city standing for a tree no longer shown is not picked.
    pub fn pick_ray(&self, ray: &Ray, raise: &render::Raise) -> Option<Hit> {
        let cities = self.cities();
        city::pick(&cities, ray, raise)
            .map(|h| Hit {
                island: self.island_of_city(h.island).unwrap_or(0),
                ..h
            })
            .filter(|h| self.islands.get(h.island).is_some_and(|i| !i.stale))
    }

    /// Whether a place is inside a building.
    pub fn solid_at(&self, p: Vec3) -> bool {
        city::solid(&self.cities(), p)
    }

    /// The world's box (every city standing).
    pub fn world_bounds(&self) -> Option<Aabb> {
        self.world_box()
    }

    /// An island's box (None: no city yet).
    pub fn island_bounds(&self, i: usize) -> Option<Aabb> {
        self.islands.get(i)?.city.as_ref().map(|c| c.aabb())
    }

    /// The city's boxes for a view (the eyes joined): as the window chooses
    /// them, with the beams, the search's pillars and the viewer's screen.
    /// The instances, how many are opaque, their version.
    pub fn instances_for(&mut self, v: &ViewOf) -> (Arc<Vec<Instance>>, u32, u64) {
        self.choose_instances(v);
        (self.instances.clone(), self.opaque, self.version)
    }

    /// The far view's knobs and the fog's density for the world as it is.
    pub fn far_view(&self) -> ([f32; 4], f32) {
        (self.far_look(), self.fog_density())
    }

    /// The design now, the one a change comes from and how far it has come
    /// (1: none under way).
    pub fn design_now(&self) -> (&'static Theme, &'static Theme, f32) {
        (self.design_from, self.theme, self.design_blend())
    }

    /// The chosen thing's box.
    pub fn chosen_box(&self) -> Option<Aabb> {
        self.selected.and_then(|(i, n)| self.node_box(i, n))
    }

    /// Says something in the panel's foot (as the window's toasts).
    pub fn toast_say(&mut self, text: String) {
        self.toast(text);
    }

    /// The last thing said, while it is said (six seconds).
    pub fn toast_now(&self) -> Option<&str> {
        self.toast
            .as_ref()
            .filter(|(_, at)| at.elapsed() < Duration::from_secs(6))
            .map(|(t, _)| t.as_str())
    }

    /// A search hit's name as the list shows it (anonymous mode kept).
    pub fn hit_name(&self, island: usize, node: NodeId) -> String {
        self.node_title(island, node)
    }

    /// The islands, in the App's order.
    pub fn island_rows(&self) -> Vec<IslandRow> {
        (0..self.islands.len())
            .map(|i| IslandRow {
                index: i,
                title: shown_title(&self.islands[i]),
                caption: self.island_caption(i),
                standing: self.islands[i].city.is_some(),
            })
            .collect()
    }

    /// The inspector (the window's, its desktop programs left out).
    pub fn inspector_ui(&mut self, ui: &mut Ui) {
        if self.selected.is_none() {
            ui.label("Point at a building and pull the trigger.");
            return;
        }
        self.inspect_panel(ui);
    }

    /// The viewer's content (the window's, in the panel): the file chosen,
    /// read from where it lies off the frames' thread.
    pub fn viewer_ui(&mut self, ui: &mut Ui) {
        // (anonymous: nothing of a file's name or content)
        if crate::anon::on() && self.viewer.is_some() {
            self.close_viewer();
        }
        if self.viewer.is_none() {
            let can = self.selected.is_some_and(|(i, n)| {
                self.islands
                    .get(i)
                    .and_then(|isl| isl.tree.get(n))
                    .is_some_and(|n| n.kind != Kind::Dir)
            });
            if can && ui.button("View the chosen file").clicked() {
                self.open_viewer();
            } else if !can {
                ui.label("Choose a file first (point at a building, pull the trigger).");
            }
            if let Some(t) = self.toast_now() {
                ui.label(RichText::new(t).color(self.theme.muted));
            }
            return;
        }
        let ctx = ui.ctx().clone();
        self.viewer_texture(&ctx);
        let acts = self.viewer_contents(ui);
        self.viewer_acts(acts);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(dir: &std::path::Path) -> StartOptions {
        StartOptions {
            paths: vec![dir.to_path_buf()],
            mcp: true,
            updates: true,
            hardware: false,
            config_dir: Some(dir.join("config")),
            cache_dir: Some(dir.join("cache")),
            ..StartOptions::default()
        }
    }

    fn walked(app: &mut App) -> (usize, NodeId) {
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_secs(20)
            && !app
                .islands
                .iter()
                .any(|i| i.city.is_some() && i.tree.len() > 1)
        {
            app.headset_step(Duration::from_millis(5));
            std::thread::sleep(Duration::from_millis(5));
        }
        let i = app
            .islands
            .iter()
            .position(|i| i.tree.len() > 1)
            .expect("the folder walked");
        let file = (0..app.islands[i].tree.len() as NodeId)
            .find(|&n| {
                app.islands[i]
                    .tree
                    .get(n)
                    .is_some_and(|n| n.kind != Kind::Dir)
            })
            .expect("its file");
        (i, file)
    }

    /// A frame of every window the headset's panel shows - the Teleport
    /// menu, the Sources, the Settings, the legend, the inspector, the
    /// viewer - drawn as the panel draws them.
    fn every_window(app: &mut App, ctx: &egui::Context) {
        for w in [
            HeadsetWindow::Teleport,
            HeadsetWindow::Sources,
            HeadsetWindow::Settings,
            HeadsetWindow::None,
        ] {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                app.set_panel_area(Rect::from_min_size(Pos2::ZERO, vec2(760.0, 560.0)));
                app.inspector_ui(ui);
                app.viewer_ui(ui);
                let r = ui.max_rect();
                app.legend_ui(ui, r);
                let _ = app.headset_windows(ui.ctx(), w);
            });
            // (no painter here: the textures' changes dropped on purpose)
            out.textures_delta.clear();
            app.headset_step(Duration::from_millis(5));
        }
    }

    /// Unless asked for in VR, a headset's App asks nothing of the outside:
    /// no server looked for, no axross run, no program started, no update
    /// checked (its ledger, the one way to each: review 12, M-3), through
    /// every window of the panel, for a folder, --synthetic and --demo,
    /// whatever the options ask.
    #[test]
    fn a_headset_asks_nothing_of_the_outside_unless_asked() {
        let dir = crate::testdir::Scratch::new("headset-core");
        std::fs::write(dir.path().join("a.txt"), b"hello").unwrap();
        let ctx = egui::Context::default();
        for start in [
            opts(dir.path()),
            StartOptions {
                paths: Vec::new(),
                synthetic: Some(500),
                ..opts(dir.path())
            },
            StartOptions {
                paths: Vec::new(),
                demo: true,
                ..opts(dir.path())
            },
        ] {
            let mut app = App::for_headset(&ctx, start);
            assert!(app.opts.headset && !app.opts.headset_axross);
            assert!(!app.opts.updates && !app.updater.open);
            let t0 = Instant::now();
            while t0.elapsed() < Duration::from_secs(3) {
                every_window(&mut app, &ctx);
            }
            if let Some((i, n)) = app
                .islands
                .iter()
                .position(|i| i.tree.len() > 1)
                .map(|i| (i, (app.islands[i].tree.len() - 1) as NodeId))
            {
                app.select(i, n);
                every_window(&mut app, &ctx);
            }
            assert!(matches!(app.mcp, McpState::Off));
            assert_eq!(*app.asked.lock().unwrap(), Vec::<Asked>::new());
        }
    }

    /// The opt-in (a fake server: the demo's, in this process - nothing
    /// real run): asked for, the server is used; off again, it is shut,
    /// and the next start asks nothing.
    #[test]
    fn axross_in_vr_only_when_asked() {
        let dir = crate::testdir::Scratch::new("headset-optin");
        let ctx = egui::Context::default();
        let with_fake = || StartOptions {
            mcp_client: Some(crate::demo_mcp::start(7, 0.05, 0).expect("the fake server")),
            axross: Some(dir.path().join("no-axross-here")),
            ..opts(dir.path())
        };
        let mut app = App::for_headset(&ctx, with_fake());
        assert!(matches!(app.mcp, McpState::Off));
        assert!(app.asked.lock().unwrap().is_empty());
        app.set_headset_axross(true);
        assert!(app.settings.vr_axross && !matches!(app.mcp, McpState::Off));
        assert!(app.asked.lock().unwrap().contains(&Asked::Server));
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_secs(10)
            && !matches!(app.mcp, McpState::Connected { .. })
        {
            app.headset_step(Duration::from_millis(5));
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(
            matches!(&app.mcp, McpState::Connected { label, command, .. }
                if label == "given" || command == "(given)"),
            "the fake server, nothing found on this machine"
        );
        app.set_headset_axross(false);
        assert!(matches!(app.mcp, McpState::Off));
        drop(app);
        let app = App::for_headset(&ctx, with_fake());
        assert!(!app.opts.headset_axross && matches!(app.mcp, McpState::Off));
        assert!(app.asked.lock().unwrap().is_empty());
    }

    /// The setting asked for in VR before: the next headset start looks for
    /// the server - never for a made-up city (the demo, --synthetic).
    #[test]
    fn axross_in_vr_is_kept_once_asked() {
        let dir = crate::testdir::Scratch::new("headset-axross");
        // (the folder made by the save, private as the program makes it)
        let config = dir.path().join("config");
        let s = Settings {
            vr_axross: true,
            ..Settings::default()
        };
        settings::save(&config.join(settings::FILE), &s).unwrap();
        let ctx = egui::Context::default();
        let fake = || crate::demo_mcp::start(7, 0.05, 0).ok();
        let app = App::for_headset(
            &ctx,
            StartOptions {
                mcp_client: fake(),
                axross: Some(dir.path().join("no-axross-here")),
                ..opts(dir.path())
            },
        );
        assert!(app.opts.headset_axross && !matches!(app.mcp, McpState::Off));
        for made_up in [
            StartOptions {
                demo: true,
                mcp_client: fake(),
                ..opts(dir.path())
            },
            StartOptions {
                paths: Vec::new(),
                synthetic: Some(100),
                mcp_client: fake(),
                ..opts(dir.path())
            },
        ] {
            let app = App::for_headset(&ctx, made_up);
            assert!(!app.opts.headset_axross && matches!(app.mcp, McpState::Off));
            assert!(app.asked.lock().unwrap().is_empty());
        }
    }

    /// Open on the PC from a headset: the window's own way (its checks
    /// and questions), the program started on the desktop.
    #[test]
    fn a_headset_opens_on_the_pc_as_the_window_does() {
        let dir = crate::testdir::Scratch::new("headset-open");
        std::fs::write(dir.path().join("a.txt"), b"hello").unwrap();
        let ctx = egui::Context::default();
        let log = Arc::new(Mutex::new(Vec::new()));
        let mut app = App::for_headset(
            &ctx,
            StartOptions {
                launch_log: Some(log.clone()),
                ..opts(dir.path())
            },
        );
        let (i, file) = walked(&mut app);
        app.select(i, file);
        assert!(app.can_open(OpenHow::FileManager));
        app.open_selected(OpenHow::FileManager);
        let t0 = Instant::now();
        while log.lock().unwrap().is_empty() && t0.elapsed() < Duration::from_secs(10) {
            app.headset_step(Duration::from_millis(5));
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(log.lock().unwrap().len(), 1, "launched on the desktop");
    }
}
