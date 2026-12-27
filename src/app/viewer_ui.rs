//! The viewer in the window: a file of the chosen building opened in a
//! panel beside it (a line ties them; a lit screen stands over the
//! building for the look), read off the window's thread from the disk or
//! through axross's server, closed with Esc, read with the keys.

use super::*;
use crate::viewer::{self, Body, Bytes, View, ViewKind};

/// One row of a long body drawn (the rows in sight only).
type RowFn<'a> = dyn FnMut(&mut Ui, usize) + 'a;

/// The most often the viewer's content changes: a new file is shown at
/// most every half second (and fades in) - opening one picture after
/// another as fast as the keys allow is no flashing picture.
pub const SWAP_GAP: f32 = 0.5;
/// How long a new content fades in (and a jump of it cross-fades).
pub const FADE: f32 = 0.3;
/// The viewer panel's least width (points).
const MIN_PANEL: f32 = 320.0;

/// The viewer's state.
pub struct ViewerUi {
    pub island: u64,
    pub node: NodeId,
    pub name: String,
    pub seq: u64,
    pub progress: viewer::Progress,
    pub source: Arc<dyn Bytes>,
    /// What came (None: still reading).
    pub view: Option<Result<View, String>>,
    pub texture: Option<egui::TextureHandle>,
    /// When the content came (its fade in).
    pub shown_at: f32,
    /// The PDF's page, the database's table.
    pub page: usize,
    /// Lines down (the keys' scrolling).
    pub scroll: f32,
    /// Where the keys and buttons ask to go (lines down, the page), not
    /// shown yet (the window's one clock: [`overlay::UI_GAP`]).
    pub pending: Option<(f32, usize)>,
    /// A text's next window being read.
    pub loading_more: bool,
    /// Where the panel, the building and the legend were drawn last (the
    /// screen's points): never one over another where there is room.
    pub drawn: Option<(Rect, Option<Rect>, Option<Rect>)>,
    /// The panel's side (left: true) and when it last changed: it moves
    /// to the other only for clearly more room, at most every half second,
    /// cross-faded - an orbit round the building is no panel jumping
    /// across the picture.
    pub side: Option<(bool, f32)>,
}

impl App {
    /// Opens the chosen file in the viewer (V; the inspector's button) -
    /// or says why not.
    pub fn open_viewer(&mut self) {
        // (asked for at once - a button, a call: what waited for the
        // viewer's turn is let go, it never closes the view just asked)
        self.windows_waiting
            .retain(|(w, _)| *w != overlay::Win::Viewer);
        let Some((i, node)) = self.selected else {
            self.toast(t!("viewer.choose_first"));
            return;
        };
        if crate::anon::on() {
            self.toast(t!("viewer.anonymous_off"));
            return;
        }
        // (one new view every half second at most: see SWAP_GAP)
        let now = self.time();
        if now - self.viewer_last < SWAP_GAP || !self.ui_change_due() {
            self.viewer_pending = Some((i, node));
            return;
        }
        let Some(isl) = self.islands.get(i) else {
            return;
        };
        let Some(n) = isl.tree.get(node) else { return };
        if n.kind == Kind::Dir {
            self.toast(t!("viewer.folder"));
            return;
        }
        // (what the access view says you may not read is not shown - in the
        // demo's made-up town as on a disk)
        if n.perm.known() && !n.perm.can(crate::tree::Perm::READ) {
            self.toast(t!("viewer.no_access"));
            return;
        }
        let name = n.name.to_string_lossy().into_owned();
        // (the reading's cancel, shared with a remote file's calls)
        let progress = viewer::Progress::default();
        let remote =
            |client: Arc<crate::mcp::Client>, backend: String, path: Vec<u8>, size, label| {
                let mut r = viewer::RemoteFile::new(
                    client,
                    backend,
                    crate::mcp::PathArg::from_bytes(&path),
                    size,
                    label,
                );
                r.cancel = progress.cancel.clone();
                Arc::new(r) as Arc<dyn Bytes>
            };
        let source: Result<Arc<dyn Bytes>, String> = match &isl.source {
            // (nothing asked of the disk here: a hung mount never holds
            // the window - the file is checked as it is read, on the
            // viewer's thread)
            IslandSource::Local { root, .. } => {
                viewer::LocalFile::at(isl.tree.local_path(root, node), Some(n.size))
                    .map(|f| Arc::new(f) as Arc<dyn Bytes>)
            }
            IslandSource::Mcp { .. } if isl.walker.is_none() => Err(t!("viewer.err.not_open")),
            IslandSource::Mcp {
                client,
                backend,
                root,
            } => Ok(remote(
                client.clone(),
                backend.id.clone(),
                isl.tree.remote_path_bytes(root, node),
                Some(n.size),
                t!("viewer.through_axross", name = shown_title(isl)),
            )),
            // (the demo's sizes are made up: its server says the real one)
            IslandSource::Demo { .. } => match self.opts.mcp_client.clone() {
                Some(client) => Ok(remote(
                    client,
                    "demo".into(),
                    isl.tree.remote_path_bytes("/", node),
                    None,
                    t!("viewer.demo_made_up"),
                )),
                None => Err(t!("viewer.err.demo_server")),
            },
            IslandSource::System { .. } => Err(t!("viewer.err.system_tree")),
            IslandSource::Synthetic { .. } => Err(t!("viewer.err.synthetic")),
            IslandSource::Hardware => Err(t!("viewer.err.hardware")),
        };
        let source = match source {
            Ok(s) => s,
            Err(e) => {
                self.toast(t!("viewer.not_opened", reason = e));
                return;
            }
        };
        // a viewer before: its reading stops
        if let Some(v) = &self.viewer {
            v.progress
                .cancel
                .store(true, std::sync::atomic::Ordering::Relaxed);
        }
        self.viewer_seq += 1;
        self.viewer_last = now;
        let seq = self.viewer_seq;
        self.viewer = Some(ViewerUi {
            island: isl.id,
            node,
            name: name.clone(),
            seq,
            progress: progress.clone(),
            source: source.clone(),
            view: None,
            texture: None,
            shown_at: now,
            page: 0,
            scroll: 0.0,
            pending: None,
            loading_more: false,
            drawn: None,
            side: None,
        });
        self.world_version += 1;
        let tx = self.bg_tx.clone();
        let wake = self.wake.clone();
        let _ = std::thread::Builder::new()
            .name("afm-viewer".into())
            .spawn(move || {
                crate::diag::register_thread();
                let _phase = crate::diag::phase("view a file");

                let r = viewer::open(&*source, &name, &progress);
                let _ = tx.send(Bg::Viewer(seq, Box::new(r)));
                wake();
            });
        // (a change of the window as a whole: on the one clock)
        self.cross_fade();
    }

    /// Closes the viewer (Esc): its reading stops.
    pub fn close_viewer(&mut self) {
        self.windows_waiting
            .retain(|(w, _)| *w != overlay::Win::Viewer);
        if let Some(v) = self.viewer.take() {
            v.progress
                .cancel
                .store(true, std::sync::atomic::Ordering::Relaxed);
            self.world_version += 1;
        }
        self.viewer_pending = None;
    }

    /// A view came from its thread.
    pub(super) fn viewer_got(&mut self, seq: u64, r: Result<View, String>) {
        // (anonymous mode switched on meanwhile: what came is not shown)
        if crate::anon::on() {
            self.close_viewer();
            return;
        }
        let now = self.time();
        // (a file of the demo's town: its size there, and the made-up
        // content's - a picture of 1.1 MiB in the town is a sample of a few
        // KiB, said so)
        let mut r = r;
        if let (Ok(view), Some(v)) = (r.as_mut(), self.viewer.as_ref().filter(|v| v.seq == seq))
            && let Some(isl) = self.islands.iter().find(|i| i.id == v.island)
            && matches!(isl.source, IslandSource::Demo { .. })
            && let Some(n) = isl.tree.get(v.node)
        {
            for (k, val) in view.info.iter_mut() {
                if k == "size" {
                    *val = t!(
                        "viewer.demo_size",
                        size = crate::hw::human_bytes(n.size),
                        content = val.clone()
                    );
                }
            }
        }
        if let Some(v) = self.viewer.as_mut().filter(|v| v.seq == seq) {
            v.view = Some(r);
            v.shown_at = now;
            v.texture = None;
            self.world_version += 1;
        }
    }

    /// A text's next window came.
    pub(super) fn viewer_more(&mut self, seq: u64, r: Result<(Vec<String>, Option<u64>), String>) {
        let Some(v) = self.viewer.as_mut().filter(|v| v.seq == seq) else {
            return;
        };
        v.loading_more = false;
        match (r, v.view.as_mut()) {
            (
                Ok((lines, more)),
                Some(Ok(View {
                    body:
                        Body::Text {
                            lines: have,
                            more: m,
                        },
                    ..
                })),
            ) => {
                have.extend(lines);
                *m = more;
            }
            (Err(e), _) => self.toast(t!("viewer.next_failed", reason = e.to_string())),
            _ => {}
        }
    }

    fn viewer_load_more(&mut self) {
        let Some(v) = self.viewer.as_mut() else {
            return;
        };
        let Some(Ok(View {
            body: Body::Text { more: Some(at), .. },
            ..
        })) = &v.view
        else {
            return;
        };
        if v.loading_more {
            return;
        }
        v.loading_more = true;
        let (at, seq, src, p) = (*at, v.seq, v.source.clone(), v.progress.clone());
        let tx = self.bg_tx.clone();
        let wake = self.wake.clone();
        let _ = std::thread::Builder::new()
            .name("afm-viewer-more".into())
            .spawn(move || {
                let r = viewer::text_window(&*src, at, &p);
                let _ = tx.send(Bg::ViewerMore(seq, r));
                wake();
            });
    }

    /// The viewer's keys while it is open: Esc closes; the arrows, Page
    /// Up and Down, Home and End scroll; Left and Right turn a PDF's pages
    /// and a database's tables. (true: a key was the viewer's)
    pub(super) fn viewer_keys(&mut self, ctx: &egui::Context) {
        if self.viewer.is_none() || ctx.text_edit_focused() {
            return;
        }
        let pressed: Vec<Key> = ctx.input(|i| {
            [
                Key::ArrowUp,
                Key::ArrowDown,
                Key::PageUp,
                Key::PageDown,
                Key::Home,
                Key::End,
                Key::ArrowLeft,
                Key::ArrowRight,
            ]
            .into_iter()
            .filter(|k| i.key_pressed(*k))
            .collect()
        });
        let pages = self.viewer_pages();
        let due = self.ui_change_due();
        let Some(v) = self.viewer.as_mut() else {
            return;
        };
        // (what the keys ask adds up to where the last asked: shown at
        // most every UI_GAP, the window's one clock)
        let (mut scroll, mut page) = v.pending.unwrap_or((v.scroll, v.page));
        for k in &pressed {
            match k {
                Key::ArrowUp => scroll = (scroll.min(1e9) - 1.0).max(0.0),
                Key::ArrowDown => scroll = scroll.min(1e9) + 1.0,
                Key::PageUp => scroll = (scroll.min(1e9) - 30.0).max(0.0),
                Key::PageDown => scroll = scroll.min(1e9) + 30.0,
                Key::Home => scroll = 0.0,
                Key::End => scroll = f32::MAX,
                Key::ArrowLeft => {
                    page = page.saturating_sub(1);
                    scroll = 0.0;
                }
                Key::ArrowRight => {
                    page = (page + 1).min(pages.saturating_sub(1));
                    scroll = 0.0;
                }
                _ => {}
            }
        }
        if !pressed.is_empty() {
            // (back where it is shown: nothing waits - Down, Down, Up ends
            // a line down, not two)
            v.pending = ((scroll, page) != (v.scroll, v.page)).then_some((scroll, page));
        }
        if self.viewer_jumps_free {
            // (the tests': every key at once - the guard alone)
            if let Some((sc, pg)) = v.pending.take() {
                (v.scroll, v.page) = (sc, pg);
            }
            return;
        }
        if let Some((sc, pg)) = v.pending {
            if due {
                (v.scroll, v.page) = (sc, pg);
                v.pending = None;
                self.cross_fade();
            } else {
                ctx.request_repaint_after(Duration::from_millis(30));
            }
        }
    }

    /// How many pages (a PDF) or tables (a database) the view has.
    fn viewer_pages(&self) -> usize {
        match self.viewer.as_ref().and_then(|v| v.view.as_ref()) {
            Some(Ok(View {
                body: Body::Pdf { pages },
                ..
            })) => pages.len(),
            Some(Ok(View {
                body: Body::Sqlite { tables },
                ..
            })) => tables.len(),
            _ => 1,
        }
    }

    /// The island index of the viewer's file.
    fn viewer_island(&self) -> Option<usize> {
        let v = self.viewer.as_ref()?;
        self.islands.iter().position(|i| i.id == v.island)
    }

    /// The lit screen over the building (the look: the content itself is
    /// on the panel) - a slab as wide as the building, in the content's
    /// colour.
    pub(super) fn viewer_screen(&self) -> Option<Instance> {
        let v = self.viewer.as_ref()?;
        let b = self.node_box(self.viewer_island()?, v.node)?;
        let w = (b.max.x - b.min.x).max(b.max.z - b.min.z).clamp(8.0, 80.0);
        let h = w * 0.62;
        let c = b.center();
        let color = match v.view.as_ref() {
            Some(Ok(View {
                body: Body::Image { mean, .. },
                ..
            })) => Color32::from_rgb(mean[0], mean[1], mean[2]),
            Some(Err(_)) => Color32::from_rgb(230, 153, 31),
            _ => self.theme.accent,
        };
        Some(Instance::new(
            city::Shape::Block,
            vec3(c.x - w * 0.5, b.max.y + (w * 0.15).max(2.0), c.z - 0.15),
            vec3(w, h, 0.3),
            city::pack_color(color),
            1.0,
            0,
        ))
    }

    /// The viewer's panel beside the building, a line between them.
    pub(super) fn viewer_panel(&mut self, ui: &Ui, rect: Rect, aspect: f32) {
        // (anonymous: nothing of a file's name or content on the screen)
        if crate::anon::on() && self.viewer.is_some() {
            self.close_viewer();
        }
        let Some(v) = self.viewer.as_ref() else {
            return;
        };
        let t = self.theme;
        // where the building is on the screen: its box's corners
        let vp = self.camera.proj(aspect).mul(&self.camera.view());
        let project = |p: Vec3| -> Option<Pos2> {
            let q = vp.transform([p.x, p.y, p.z, 1.0]);
            (q[3] > 0.1).then(|| {
                Pos2::new(
                    rect.left() + (q[0] / q[3] * 0.5 + 0.5) * rect.width(),
                    rect.top() + (0.5 - q[1] / q[3] * 0.5) * rect.height(),
                )
            })
        };
        let bx = self.viewer_island().and_then(|i| self.node_box(i, v.node));
        let anchor = bx.and_then(|b| project(vec3(b.center().x, b.max.y, b.center().z)));
        let shape = bx.and_then(|b| {
            let mut r = Rect::NOTHING;
            for k in 0..8 {
                let p = vec3(
                    if k & 1 == 0 { b.min.x } else { b.max.x },
                    if k & 2 == 0 { b.min.y } else { b.max.y },
                    if k & 4 == 0 { b.min.z } else { b.max.z },
                );
                r = r.union(Rect::from_min_max(project(p)?, project(p)?));
            }
            Some(r.intersect(rect))
        });
        // (beside the building, on the side with more room - never over
        // it: the building, its label and its screen stay in view)
        let (room_left, room_right) = match shape {
            Some(r) if r.is_positive() => (r.left() - rect.left(), rect.right() - r.right()),
            _ => (rect.width() * 0.5, rect.width() * 0.5),
        };
        let want_left = room_left >= room_right;
        let room_of = |left: bool| if left { room_left } else { room_right };
        let now = self.time();
        let left_side = match v.side {
            None => want_left,
            Some((was, _)) if was == want_left => was,
            Some((was, at)) => {
                // (the other side: only for a quarter of the view more
                // room - or any more when this side has too little for the
                // narrowest panel, which would lie over the building - and
                // not again within half a second)
                let more = room_of(!was) - room_of(was);
                let cramped = room_of(was) - 24.0 < MIN_PANEL;
                if (more > rect.width() * 0.25 || (cramped && more > 0.0))
                    && now - at >= SWAP_GAP
                    && self.ui_change_due()
                {
                    !was
                } else {
                    was
                }
            }
        };
        let side_changed = v.side.is_some_and(|(was, _)| was != left_side);
        // (the room of the side it stands on: kept on the narrower one, it
        // is narrower - never over the building)
        let room = room_of(left_side) - 24.0;
        let w = (rect.width() * 0.48)
            .clamp(MIN_PANEL, 900.0)
            .min(room.max(MIN_PANEL))
            .min(rect.width() - 24.0);
        let mut h = (rect.height() * 0.76).min(rect.height() - 24.0);
        // (a picture: the panel as tall as it and its details, no empty
        // space below it)
        if let Some(Ok(view)) = v.view.as_ref()
            && let Body::Image { size, .. } = &view.body
            && size[0] > 0
            && size[1] > 0
        {
            let inner = w - 24.0;
            let picture = (inner * size[1] as f32 / size[0] as f32).min(size[1] as f32 * 4.0);
            let rows = view.info.iter().filter(|(k, _)| k != "kind").count() as f32;
            let wanted = 64.0 + rows * 20.0 + picture + 48.0;
            h = h.min(wanted.max(220.0));
        }
        let x = if left_side {
            rect.left() + 12.0
        } else {
            rect.right() - w - 12.0
        };
        let mut panel = Rect::from_min_size(
            Pos2::new(x, rect.top() + 12.0 + (rect.height() - h - 24.0) * 0.5),
            vec2(w, h),
        );
        // (never over the legend: on its side, the panel ends above it)
        if let Some(l) = self.legend_rect(rect)
            && panel.intersects(l)
        {
            let bottom = (l.top() - 8.0).max(panel.top() + 200.0);
            panel.max.y = bottom.min(panel.max.y);
            if panel.intersects(l) {
                // (too little room above it: up to the top instead)
                panel = panel.translate(vec2(0.0, rect.top() + 12.0 - panel.top()));
                panel.max.y = panel.max.y.min(l.top() - 8.0).max(panel.top() + 160.0);
            }
        }
        if let Some(a) = anchor
            && rect.contains(a)
        {
            let edge = Pos2::new(
                if left_side {
                    panel.right()
                } else {
                    panel.left()
                },
                a.y.clamp(panel.top() + 20.0, panel.bottom() - 20.0),
            );
            ui.painter()
                .line_segment([a, edge], (1.5, t.accent.gamma_multiply(0.8)));
            ui.painter().circle_filled(a, 3.5, t.accent);
        }
        let now = self.time();
        let fade = ((now - v.shown_at) / FADE).clamp(0.0, 1.0);
        let drawn = Some((panel, shape, self.legend_rect(rect)));
        let ctx = ui.ctx().clone();
        let v = self.viewer.as_mut().unwrap();
        v.drawn = drawn;
        if v.side.is_none_or(|(was, _)| was != left_side) {
            v.side = Some((left_side, now));
        }
        self.viewer_texture(&ctx);
        let mut acts = ViewerActs::default();
        egui::Area::new(egui::Id::unique("afm-viewer"))
            .fixed_pos(panel.min)
            .order(egui::Order::Foreground)
            .show(&ctx, |ui| {
                // (faded in as a whole: nothing laid out again for it)
                ui.multiply_opacity(fade);
                egui::Frame::popup(ui.style())
                    .fill(t.surface)
                    .show(ui, |ui| {
                        ui.set_width(panel.width() - 16.0);
                        ui.set_height(panel.height() - 16.0);
                        acts = self.viewer_contents(ui);
                    });
            });
        if side_changed {
            self.cross_fade();
        }
        self.viewer_acts(acts);
        if fade < 1.0
            || self
                .viewer
                .as_ref()
                .is_some_and(|v| v.view.is_none() || v.loading_more)
        {
            ui.ctx().request_repaint_after(Duration::from_millis(33));
        }
    }

    /// The picture's texture, made once (in `ctx`: the egui that draws the
    /// viewer).
    pub(super) fn viewer_texture(&mut self, ctx: &egui::Context) {
        let Some(v) = self.viewer.as_mut() else {
            return;
        };
        if v.texture.is_none()
            && let Some(Ok(View {
                body: Body::Image { image, .. },
                ..
            })) = &v.view
        {
            v.texture = Some(ctx.load_texture(
                format!("afm-viewer-{}", v.seq),
                (**image).clone(),
                egui::TextureOptions::LINEAR,
            ));
        }
    }

    /// The viewer's content in `ui` - its name and kind, Close, the body
    /// (the window's panel beside the building; a headset's panel) - and
    /// what was asked of it.
    pub(super) fn viewer_contents(&mut self, ui: &mut Ui) -> ViewerActs {
        let mut close = false;
        let mut axross = false;
        let mut more = false;
        let mut cancel = false;
        let can_ax = self.can_open(OpenHow::Axross);
        let t = self.theme;
        let theme_text = t.text;
        let muted = t.muted;
        let strong = t.strong;
        let Some(v) = self.viewer.as_mut() else {
            return ViewerActs::default();
        };
        // (the view lent out while the panel is drawn: the panel changes
        // its page and scrolling)
        let shown = v.view.take();
        ui.horizontal(|ui| {
            let kind = match &shown {
                Some(Ok(view)) => view.kind.label(),
                Some(Err(_)) => t!("viewer.kind.failed"),
                None => t!("viewer.kind.reading"),
            };
            ui.label(
                RichText::new(cut(&v.name, 80))
                    .monospace()
                    .strong()
                    .color(strong),
            );
            ui.label(RichText::new(format!("· {kind}")).color(muted));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                close = ui.button(t!("viewer.close")).clicked();
                if can_ax
                    && ui
                        .button(t!("viewer.open_axross"))
                        .on_hover_text(t!("viewer.open_axross.tip"))
                        .clicked()
                {
                    axross = true;
                }
            });
        });
        ui.separator();
        match &shown {
            None => {
                let read = v.progress.read.load(std::sync::atomic::Ordering::Relaxed);
                ui.label(
                    RichText::new(t!(
                        "viewer.reading",
                        bytes = crate::hw::human_bytes(read),
                        place = v.source.place()
                    ))
                    .color(muted),
                );
                cancel = ui.button(t!("viewer.cancel")).clicked();
            }
            Some(Err(e)) => {
                ui.label(RichText::new(t!("viewer.failed", reason = e.to_string())).color(t.warn));
            }
            Some(Ok(view)) => {
                body(ui, view, v, theme_text, muted, &mut more);
            }
        }
        v.view = shown;
        ViewerActs {
            close,
            axross,
            more,
            cancel,
        }
    }

    /// What the viewer's content asked for, done.
    pub(super) fn viewer_acts(&mut self, a: ViewerActs) {
        if a.close {
            self.close_viewer();
        }
        if a.cancel {
            if let Some(v) = &self.viewer {
                v.progress
                    .cancel
                    .store(true, std::sync::atomic::Ordering::Relaxed);
            }
            self.close_viewer();
        }
        if a.axross {
            self.open_selected(OpenHow::Axross);
        }
        if a.more {
            self.viewer_load_more();
        }
    }
}

/// What the viewer's content asked for this frame.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct ViewerActs {
    close: bool,
    axross: bool,
    more: bool,
    cancel: bool,
}

/// Text that came from a file, as laid out: at most `max` characters
/// (a backstop over every reader's own cut - a row of a quarter of a
/// million glyphs once made a vertex buffer past the GPU's limit).
fn cut(s: &str, max: usize) -> std::borrow::Cow<'_, str> {
    match s.char_indices().nth(max) {
        Some((at, _)) => format!("{}…", &s[..at]).into(),
        None => s.into(),
    }
}

/// The most characters of one line of a body laid out.
const LINE_CHARS: usize = 2000;

/// A detail's name in the language chosen: the words the readers use are
/// translated, a tag's own name (a file's data) is shown as it is.
fn info_key(k: &str) -> String {
    match k {
        "size" => t!("vinfo.size"),
        "from" => t!("vinfo.from"),
        "pixels" => t!("vinfo.pixels"),
        "pages" => t!("vinfo.pages"),
        "page size" => t!("vinfo.page_size"),
        "version" => t!("vinfo.version"),
        "format" => t!("vinfo.format"),
        "channels" => t!("vinfo.channels"),
        "sample rate" => t!("vinfo.sample_rate"),
        "bits" => t!("vinfo.bits"),
        "length" => t!("vinfo.length"),
        "bitrate" => t!("vinfo.bitrate"),
        "picture" => t!("vinfo.picture"),
        "note" => t!("vinfo.note"),
        "tables" => t!("vinfo.tables"),
        "title" => t!("vinfo.title"),
        "artist" => t!("vinfo.artist"),
        "album" => t!("vinfo.album"),
        "date" => t!("vinfo.date"),
        other => other.to_string(),
    }
}

/// A detail's value: the readers' fixed notes translated.
fn info_val(k: &str, v: &str) -> String {
    match (k, v) {
        ("note", "ZIP64: the listing may be short") => t!("vinfo.note.zip64"),
        ("note", "its text is UTF-16: shown as bytes") => t!("vinfo.note.utf16"),
        ("note", v) if v.starts_with("the first ") && v.ends_with(" tables") => {
            let n = v["the first ".len()..v.len() - " tables".len()].to_string();
            t!("vinfo.note.tables", count = n.parse::<u64>().unwrap_or(0))
        }
        ("length", v) if v.starts_with("about ") => t!("vinfo.about", value = v[6..].to_string()),
        _ => v.to_string(),
    }
}

/// A grid of details.
fn details(ui: &mut Ui, view: &View, text: Color32, muted: Color32) {
    egui::Grid::new("afm-viewer-info")
        .num_columns(2)
        .spacing(vec2(10.0, 2.0))
        .show(ui, |ui| {
            for (k, val) in view.info.iter().filter(|(k, _)| k != "kind") {
                ui.label(RichText::new(cut(&info_key(k), 40)).color(muted));
                ui.add(
                    egui::Label::new(
                        RichText::new(cut(&info_val(k, val), 300))
                            .monospace()
                            .color(text),
                    )
                    .truncate(),
                );
                ui.end_row();
            }
        });
}

/// The view's body by its kind. Every long thing - text, a PDF page, a
/// database's rows, an archive's entries, a hex dump - is laid out only
/// where it is seen (`show_rows`): a page of millions of characters costs
/// a frame what a screenful does.
fn body(
    ui: &mut Ui,
    view: &View,
    v: &mut ViewerUi,
    text: Color32,
    muted: Color32,
    more: &mut bool,
) {
    let note = |ui: &mut Ui| {
        if let Some(n) = &view.note {
            ui.label(RichText::new(cut(n, 400)).italics().color(muted));
        }
    };
    let line_h = 15.0;
    // the keys' scrolling: a line a step, read back from what is shown
    let rows =
        |ui: &mut Ui, v: &mut ViewerUi, salt: (&str, usize), n: usize, mut row: Box<RowFn<'_>>| {
            let mut sa = egui::ScrollArea::both()
                .id_salt(salt)
                .auto_shrink([false, false]);
            if v.scroll > 0.0 {
                sa = sa.vertical_scroll_offset(if v.scroll == f32::MAX {
                    1e9
                } else {
                    v.scroll * line_h
                });
            }
            let out = sa.show_rows(ui, line_h, n, |ui, range| {
                for k in range {
                    row(ui, k);
                }
            });
            if v.scroll > 0.0 {
                v.scroll = (out.state.clamped_offset().y / line_h).max(0.0);
            }
        };
    match (&view.body, view.kind) {
        (Body::Image { .. }, _) => {
            details(ui, view, text, muted);
            if let Some(tex) = &v.texture {
                let avail = ui.available_size() - vec2(0.0, 24.0);
                let tw = tex.size_vec2();
                let k = (avail.x / tw.x).min(avail.y / tw.y).clamp(0.01, 4.0);
                ui.add(egui::Image::new(tex).fit_to_exact_size(tw * k));
            }
            note(ui);
        }
        (Body::Text { lines, more: m }, kind) => {
            let md = kind == ViewKind::Markdown;
            let mono = !md;
            // (Markdown's code fences: which lines are inside one, once a
            // frame for the lines in view only - from the last fence)
            rows(
                ui,
                v,
                ("afm-viewer-text", 0),
                lines.len(),
                Box::new(|ui, k| {
                    let l = &*cut(&lines[k], LINE_CHARS);
                    let rt = if md {
                        let in_code = lines[..k]
                            .iter()
                            .rev()
                            .take(400)
                            .filter(|x| x.trim_start().starts_with("```"))
                            .count()
                            % 2
                            == 1;
                        let trimmed = l.trim_start();
                        if trimmed.starts_with("```") {
                            RichText::new(l).monospace().color(muted)
                        } else if in_code {
                            RichText::new(l).monospace().color(text)
                        } else if let Some(h) = trimmed.strip_prefix("# ") {
                            RichText::new(h).strong().size(17.0).color(text)
                        } else if let Some(h) = trimmed.strip_prefix("## ") {
                            RichText::new(h).strong().size(15.5).color(text)
                        } else if let Some(h) = trimmed.strip_prefix("### ") {
                            RichText::new(h).strong().color(text)
                        } else if let Some(b) = trimmed
                            .strip_prefix("- ")
                            .or_else(|| trimmed.strip_prefix("* "))
                        {
                            RichText::new(format!("  • {b}")).color(text)
                        } else {
                            RichText::new(l.replace("**", "")).color(text)
                        }
                    } else if mono {
                        RichText::new(l).monospace().size(12.0).color(text)
                    } else {
                        RichText::new(l).color(text)
                    };
                    ui.add(egui::Label::new(rt).extend());
                }),
            );
            if m.is_some() {
                *more = ui
                    .button(if v.loading_more {
                        t!("viewer.reading_next")
                    } else {
                        t!("viewer.read_next")
                    })
                    .clicked();
            }
        }
        (Body::Pdf { pages }, _) => {
            details(ui, view, text, muted);
            ui.horizontal(|ui| {
                if ui.button("◀").clicked() {
                    let (_, at) = v.pending.unwrap_or((v.scroll, v.page));
                    v.pending = Some((0.0, at.saturating_sub(1)));
                }
                ui.label(
                    RichText::new(t!(
                        "viewer.page",
                        page = (v.page + 1) as u64,
                        pages = pages.len().max(1) as u64
                    ))
                    .color(muted),
                );
                if ui.button("▶").clicked() {
                    let (_, at) = v.pending.unwrap_or((v.scroll, v.page));
                    v.pending = Some((0.0, (at + 1).min(pages.len().saturating_sub(1))));
                }
            });
            note(ui);
            let page = v.page;
            let empty = vec![t!("viewer.no_text")];
            let lines = pages
                .get(page)
                .filter(|l| l.iter().any(|x| !x.trim().is_empty()))
                .unwrap_or(&empty);
            rows(
                ui,
                v,
                ("afm-viewer-pdf", page),
                lines.len(),
                Box::new(|ui, k| {
                    ui.add(
                        egui::Label::new(RichText::new(cut(&lines[k], LINE_CHARS)).color(text))
                            .extend(),
                    );
                }),
            );
        }
        (Body::Audio { wave }, _) => {
            details(ui, view, text, muted);
            if !wave.is_empty() {
                let (r, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 120.0), Sense::hover());
                let p = ui.painter_at(r);
                p.rect_filled(r, 3.0, Color32::from_rgb(4, 14, 8));
                let n = wave.len() as f32;
                for (k, (lo, hi)) in wave.iter().enumerate() {
                    let x = r.left() + (k as f32 + 0.5) / n * r.width();
                    let y0 = r.center().y - hi * r.height() * 0.48;
                    let y1 = r.center().y - lo * r.height() * 0.48;
                    p.line_segment(
                        [Pos2::new(x, y0), Pos2::new(x, y1.max(y0 + 1.0))],
                        (1.0, text.gamma_multiply(0.8)),
                    );
                }
            }
            note(ui);
        }
        (Body::Video, _) => {
            details(ui, view, text, muted);
            note(ui);
        }
        (Body::Archive { entries }, _) => {
            details(ui, view, text, muted);
            note(ui);
            rows(
                ui,
                v,
                ("afm-viewer-archive", 0),
                entries.len(),
                Box::new(|ui, k| {
                    let (name, size, dir) = &entries[k];
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(if *dir {
                                t!("tree.type.folder")
                            } else {
                                "     ".to_string()
                            })
                            .monospace()
                            .color(muted),
                        );
                        if !dir {
                            ui.label(RichText::new(crate::hw::human_bytes(*size)).color(muted));
                        }
                        ui.add(
                            egui::Label::new(
                                RichText::new(cut(name, viewer::archive::NAME_CHARS + 24))
                                    .monospace()
                                    .color(text),
                            )
                            .truncate(),
                        );
                    });
                }),
            );
        }
        (Body::Sqlite { tables }, _) => {
            details(ui, view, text, muted);
            if tables.is_empty() {
                ui.label(RichText::new(t!("viewer.no_tables")).color(muted));
                return;
            }
            let k = v.page.min(tables.len() - 1);
            egui::ScrollArea::horizontal()
                .id_salt("afm-viewer-tabs")
                .max_height(26.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (i, t) in tables.iter().enumerate() {
                            if ui.selectable_label(i == k, cut(&t.name, 48)).clicked() {
                                v.pending = Some((0.0, i));
                            }
                        }
                        ui.label(RichText::new("(← →)").color(muted));
                    });
                });
            let t = &tables[k];
            let sql: String = t.sql.chars().take(300).collect();
            ui.label(RichText::new(sql).monospace().size(11.0).color(muted));
            if t.rows.is_empty() {
                ui.label(RichText::new(t!("viewer.no_rows")).color(muted));
            }
            // the rows: each a line of cells of one width, only those in
            // view laid out
            let cell = |ui: &mut Ui, s: &str, strong: bool| {
                let s: String = s.chars().take(32).collect();
                let rt = RichText::new(s).monospace().size(11.5).color(text);
                ui.add_sized(
                    vec2(150.0, line_h),
                    egui::Label::new(if strong { rt.strong() } else { rt }).truncate(),
                );
            };
            egui::ScrollArea::horizontal()
                .id_salt(("afm-viewer-sql-cols", k))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for c in &t.columns {
                            cell(ui, c, true);
                        }
                    });
                    rows(
                        ui,
                        v,
                        ("afm-viewer-sql", k),
                        t.rows.len(),
                        Box::new(|ui, r| {
                            ui.horizontal(|ui| {
                                for c in &t.rows[r] {
                                    cell(ui, c, false);
                                }
                            });
                        }),
                    );
                });
            if t.more {
                ui.label(
                    RichText::new(t!(
                        "viewer.first_rows",
                        count = viewer::sqlite::MAX_ROWS as u64
                    ))
                    .color(muted),
                );
            }
        }
        (Body::Hex(h), _) => {
            details(ui, view, text, muted);
            rows(
                ui,
                v,
                ("afm-viewer-hex", 0),
                h.len(),
                Box::new(|ui, k| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(cut(&h[k], LINE_CHARS))
                                .monospace()
                                .size(11.5)
                                .color(text),
                        )
                        .extend(),
                    );
                }),
            );
        }
        (Body::Empty, _) => {
            details(ui, view, text, muted);
            ui.label(RichText::new(t!("viewer.empty")).color(muted));
        }
    }
}
