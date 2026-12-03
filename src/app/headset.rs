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
        opts.mcp = false;
        opts.mcp_client = None;
        opts.updates = false;
        opts.axross = None;
        App::with_context(ctx, opts, None)
    }

    /// A headset frame's share of the App's work, within `budget`: what
    /// came from the threads, the preview waiting its turn, a design's
    /// change, the search's next part.
    pub fn headset_step(&mut self, budget: Duration) {
        self.frames += 1;
        // (another design: the panel's colours with it)
        if self.visuals_key != self.theme.key {
            self.visuals_key = self.theme.key;
            self.egui_ctx.set_visuals(theme::visuals(self.theme));
        }
        self.pump(budget);
        self.show_waiting_preview();
        self.step_design();
        self.step_search(Duration::from_millis(2));
        self.say_unsaved();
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

    /// A headset's App never looks for a server, checks for an update or
    /// asks the axross program, whatever the options asked; it opens
    /// nothing in a desktop program.
    #[test]
    fn a_headset_s_app_talks_to_no_network_and_opens_no_program() {
        let dir = crate::testdir::Scratch::new("headset-core");
        let ctx = egui::Context::default();
        let opts = StartOptions {
            paths: vec![dir.path().to_path_buf()],
            mcp: true,
            updates: true,
            hardware: false,
            config_dir: Some(dir.path().join("config")),
            cache_dir: Some(dir.path().join("cache")),
            ..StartOptions::default()
        };
        std::fs::write(dir.path().join("a.txt"), b"hello").unwrap();
        let mut app = App::for_headset(&ctx, opts);
        assert!(app.opts.headset);
        assert!(matches!(app.mcp, McpState::Off));
        assert!(!app.opts.updates && !app.updater.open);
        assert!(matches!(app.axross, Axross::Missing));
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
        assert!(matches!(app.mcp, McpState::Off));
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
        app.select(i, file);
        for how in [
            OpenHow::Axross,
            OpenHow::DefaultProgram,
            OpenHow::FileManager,
        ] {
            assert!(!app.can_open(how), "{how:?}");
        }
    }
}
