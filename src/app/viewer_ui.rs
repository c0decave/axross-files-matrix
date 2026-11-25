//! The viewer in the window: a file of the chosen building opened in a
//! panel beside it (a line ties them; a lit screen stands over the
//! building for the look), read off the window's thread from the disk or
//! through axross's server, closed with Esc, read with the keys.

use super::*;
use crate::viewer::{self, Body, Bytes, View, ViewKind};

/// The most often the viewer's content changes: a new file is shown at
/// most every half second (and fades in) - opening one picture after
/// another as fast as the keys allow is no flashing picture.
pub const SWAP_GAP: f32 = 0.5;
/// How long a new content fades in.
pub const FADE: f32 = 0.3;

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
    /// A text's next window being read.
    pub loading_more: bool,
}

impl App {
    /// Opens the chosen file in the viewer (V; the inspector's button) -
    /// or says why not.
    pub fn open_viewer(&mut self) {
        let Some((i, node)) = self.selected else {
            self.toast("Choose a file first (click a building)".into());
            return;
        };
        if crate::anon::on() {
            self.toast(
                "The viewer is off in anonymous mode (a file's content shows what the names hide)"
                    .into(),
            );
            return;
        }
        // (one new view every half second at most: see SWAP_GAP)
        let now = self.time();
        if now - self.viewer_last < SWAP_GAP {
            self.viewer_pending = Some((i, node));
            return;
        }
        let Some(isl) = self.islands.get(i) else {
            return;
        };
        let Some(n) = isl.tree.get(node) else { return };
        if n.kind == Kind::Dir {
            self.toast("The viewer opens files; a folder is a district (fly in)".into());
            return;
        }
        let name = n.name.to_string_lossy().into_owned();
        let source: Result<Arc<dyn Bytes>, String> = match &isl.source {
            IslandSource::Local { root, .. } => viewer::LocalFile::new(isl.tree.local_path(root, node))
                .map(|f| Arc::new(f) as Arc<dyn Bytes>),
            IslandSource::Mcp { .. } if isl.walker.is_none() => {
                Err("this system is not open yet: open it first (Teleport menu)".into())
            }
            IslandSource::Mcp {
                client,
                backend,
                root,
            } => Ok(Arc::new(viewer::RemoteFile {
                client: client.clone(),
                backend: backend.id.clone(),
                path: crate::mcp::PathArg::from_bytes(&isl.tree.remote_path_bytes(root, node)),
                size: Some(n.size),
                label: format!("{} (through axross)", shown_title(isl)),
            }) as Arc<dyn Bytes>),
            IslandSource::Demo { .. } => match self.opts.mcp_client.clone() {
                Some(client) => Ok(Arc::new(viewer::RemoteFile {
                    client,
                    backend: "demo".into(),
                    path: crate::mcp::PathArg::from_bytes(&isl.tree.remote_path_bytes("/", node)),
                    size: None,
                    label: "the demo (made up)".into(),
                }) as Arc<dyn Bytes>),
                None => Err("the demo's server is not there".into()),
            },
            IslandSource::System { .. } => {
                Err("the system's own trees are not opened in the viewer (the inspector shows what is safe)".into())
            }
            IslandSource::Synthetic { .. } => {
                Err("a made-up file: it has no content".into())
            }
            IslandSource::Hardware => Err("a part of the machine: no file".into()),
        };
        let source = match source {
            Ok(s) => s,
            Err(e) => {
                self.toast(format!("Not opened in the viewer: {e}"));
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
        let progress = viewer::Progress::default();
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
            loading_more: false,
        });
        self.world_version += 1;
        let tx = self.bg_tx.clone();
        let wake = self.wake.clone();
        let _ = std::thread::Builder::new()
            .name("afm-viewer".into())
            .spawn(move || {
                let r = viewer::open(&*source, &name, &progress);
                let _ = tx.send(Bg::Viewer(seq, Box::new(r)));
                wake();
            });
    }

    /// Closes the viewer (Esc): its reading stops.
    pub fn close_viewer(&mut self) {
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
        let now = self.time();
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
            (Err(e), _) => self.toast(format!("The next part could not be read: {e}")),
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
        let Some(v) = self.viewer.as_mut() else {
            return;
        };
        for k in pressed {
            match k {
                Key::ArrowUp => v.scroll = (v.scroll - 1.0).max(0.0),
                Key::ArrowDown => v.scroll += 1.0,
                Key::PageUp => v.scroll = (v.scroll - 30.0).max(0.0),
                Key::PageDown => v.scroll += 30.0,
                Key::Home => v.scroll = 0.0,
                Key::End => v.scroll = f32::MAX,
                Key::ArrowLeft => {
                    v.page = v.page.saturating_sub(1);
                    v.scroll = 0.0;
                }
                Key::ArrowRight => {
                    v.page = (v.page + 1).min(pages.saturating_sub(1));
                    v.scroll = 0.0;
                }
                _ => {}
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
        let Some(v) = self.viewer.as_ref() else {
            return;
        };
        let t = self.theme;
        // where the building is on the screen
        let anchor = self
            .viewer_island()
            .and_then(|i| self.node_box(i, v.node))
            .and_then(|b| {
                let vp = self.camera.proj(aspect).mul(&self.camera.view());
                let c = b.center();
                let p = vp.transform([c.x, b.max.y, c.z, 1.0]);
                (p[3] > 0.1).then(|| {
                    Pos2::new(
                        rect.left() + (p[0] / p[3] * 0.5 + 0.5) * rect.width(),
                        rect.top() + (0.5 - p[1] / p[3] * 0.5) * rect.height(),
                    )
                })
            });
        let w = (rect.width() * 0.48)
            .clamp(320.0, 900.0)
            .min(rect.width() - 24.0);
        let h = (rect.height() * 0.76).min(rect.height() - 24.0);
        // (on the side away from the building)
        let left_side = anchor.is_some_and(|a| a.x > rect.center().x);
        let x = if left_side {
            rect.left() + 12.0
        } else {
            rect.right() - w - 12.0
        };
        let panel = Rect::from_min_size(
            Pos2::new(x, rect.top() + 12.0 + (rect.height() - h - 24.0) * 0.5),
            vec2(w, h),
        );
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
        let mut close = false;
        let mut axross = false;
        let mut more = false;
        let mut cancel = false;
        let can_ax = self.can_open(OpenHow::Axross);
        let theme_text = t.text;
        let muted = t.muted;
        let strong = t.strong;
        let ctx = ui.ctx().clone();
        let v = self.viewer.as_mut().unwrap();
        // the picture's texture, made once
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
        // (the view lent out while the panel is drawn: the panel changes
        // its page and scrolling)
        let shown = v.view.take();
        egui::Area::new(egui::Id::unique("afm-viewer"))
            .fixed_pos(panel.min)
            .order(egui::Order::Foreground)
            .show(&ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .fill(t.surface.gamma_multiply(0.96))
                    .show(ui, |ui| {
                        ui.set_width(panel.width() - 16.0);
                        ui.set_height(panel.height() - 16.0);
                        ui.horizontal(|ui| {
                            let kind = match &shown {
                                Some(Ok(view)) => view.kind.label(),
                                Some(Err(_)) => "could not be read",
                                None => "reading",
                            };
                            ui.label(RichText::new(&v.name).monospace().strong().color(strong));
                            ui.label(RichText::new(format!("· {kind}")).color(muted));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                close = ui.button("Close (Esc)").clicked();
                                if can_ax
                                    && ui
                                        .button("Open in axross")
                                        .on_hover_text("axross's own viewer: its image viewer, Markdown viewer, SQLite browser, media player")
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
                                ui.label(RichText::new(format!(
                                    "reading … {} from {}",
                                    crate::hw::human_bytes(read),
                                    v.source.place()
                                )).color(muted));
                                cancel = ui.button("Cancel").clicked();
                            }
                            Some(Err(e)) => {
                                ui.label(RichText::new(format!("It could not be read: {e}")).color(t.warn));
                            }
                            Some(Ok(view)) => {
                                body(ui, view, v, fade, theme_text, muted, &mut more);
                            }
                        }
                    });
            });
        v.view = shown;
        if close {
            self.close_viewer();
        }
        if cancel {
            if let Some(v) = &self.viewer {
                v.progress
                    .cancel
                    .store(true, std::sync::atomic::Ordering::Relaxed);
            }
            self.close_viewer();
        }
        if axross {
            self.open_selected(OpenHow::Axross);
        }
        if more {
            self.viewer_load_more();
        }
        if fade < 1.0
            || self
                .viewer
                .as_ref()
                .is_some_and(|v| v.view.is_none() || v.loading_more)
        {
            ui.ctx().request_repaint_after(Duration::from_millis(33));
        }
    }
}

/// A grid of details.
fn details(ui: &mut Ui, view: &View, text: Color32, muted: Color32) {
    egui::Grid::new("afm-viewer-info")
        .num_columns(2)
        .spacing(vec2(10.0, 2.0))
        .show(ui, |ui| {
            for (k, val) in view.info.iter().filter(|(k, _)| k != "kind") {
                ui.label(RichText::new(k).color(muted));
                ui.label(RichText::new(val).monospace().color(text));
                ui.end_row();
            }
        });
}

/// The view's body by its kind.
fn body(
    ui: &mut Ui,
    view: &View,
    v: &mut ViewerUi,
    fade: f32,
    text: Color32,
    muted: Color32,
    more: &mut bool,
) {
    let note = |ui: &mut Ui| {
        if let Some(n) = &view.note {
            ui.label(RichText::new(n).italics().color(muted));
        }
    };
    let line_h = 15.0;
    let scroll_to = |sa: egui::ScrollArea, v: &ViewerUi| {
        if v.scroll > 0.0 {
            sa.vertical_scroll_offset(if v.scroll == f32::MAX {
                1e9
            } else {
                v.scroll * line_h
            })
        } else {
            sa
        }
    };
    match (&view.body, view.kind) {
        (Body::Image { .. }, _) => {
            details(ui, view, text, muted);
            if let Some(tex) = &v.texture {
                let avail = ui.available_size() - vec2(0.0, 24.0);
                let tw = tex.size_vec2();
                let k = (avail.x / tw.x).min(avail.y / tw.y).clamp(0.01, 4.0);
                ui.add(
                    egui::Image::new(tex)
                        .fit_to_exact_size(tw * k)
                        .tint(Color32::WHITE.gamma_multiply(fade)),
                );
            }
            note(ui);
        }
        (Body::Text { lines, more: m }, kind) => {
            let md = kind == ViewKind::Markdown;
            let mono = kind != ViewKind::Text || !md;
            let sa = scroll_to(
                egui::ScrollArea::both()
                    .id_salt("afm-viewer-text")
                    .auto_shrink([false, false]),
                v,
            );
            let out = sa.show_rows(ui, line_h, lines.len(), |ui, range| {
                let mut in_code = false;
                // (a fence before the range: the code state at its start)
                for l in &lines[..range.start] {
                    if l.trim_start().starts_with("```") {
                        in_code = !in_code;
                    }
                }
                for l in &lines[range] {
                    let rt = if md {
                        let trimmed = l.trim_start();
                        if trimmed.starts_with("```") {
                            in_code = !in_code;
                            RichText::new(l).monospace().color(muted)
                        } else if in_code {
                            RichText::new(l).monospace().color(text)
                        } else if let Some(h) = trimmed.strip_prefix("# ") {
                            RichText::new(h).strong().size(18.0).color(text)
                        } else if let Some(h) = trimmed.strip_prefix("## ") {
                            RichText::new(h).strong().size(16.0).color(text)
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
                    ui.add(egui::Label::new(rt.color(text.gamma_multiply(fade.max(0.2)))).extend());
                }
            });
            if v.scroll > 0.0 {
                v.scroll = (out.state.clamped_offset().y / line_h).max(0.0);
            }
            if m.is_some() {
                *more = ui
                    .button(if v.loading_more {
                        "reading the next part …"
                    } else {
                        "Read the next megabyte"
                    })
                    .clicked();
            }
        }
        (Body::Pdf { pages }, _) => {
            details(ui, view, text, muted);
            ui.horizontal(|ui| {
                if ui.button("◀").clicked() {
                    v.page = v.page.saturating_sub(1);
                }
                ui.label(
                    RichText::new(format!(
                        "page {} of {}  (← →)",
                        v.page + 1,
                        pages.len().max(1)
                    ))
                    .color(muted),
                );
                if ui.button("▶").clicked() {
                    v.page = (v.page + 1).min(pages.len().saturating_sub(1));
                }
            });
            note(ui);
            let page = pages.get(v.page).map(String::as_str).unwrap_or("");
            let page = if page.trim().is_empty() {
                "(no text on this page - a picture, or a font this reader cannot map)"
            } else {
                page
            };
            scroll_to(
                egui::ScrollArea::vertical()
                    .id_salt(("afm-viewer-pdf", v.page))
                    .auto_shrink([false, false]),
                v,
            )
            .show(ui, |ui| {
                ui.add(
                    egui::Label::new(RichText::new(page).color(text.gamma_multiply(fade.max(0.2))))
                        .wrap(),
                );
            });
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
                        (1.0, text.gamma_multiply(0.8 * fade)),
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
            scroll_to(
                egui::ScrollArea::vertical()
                    .id_salt("afm-viewer-archive")
                    .auto_shrink([false, false]),
                v,
            )
            .show_rows(ui, line_h, entries.len(), |ui, range| {
                for (name, size, dir) in &entries[range] {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(if *dir { "folder" } else { "     " })
                                .monospace()
                                .color(muted),
                        );
                        ui.label(RichText::new(name).monospace().color(text));
                        if !dir {
                            ui.label(RichText::new(crate::hw::human_bytes(*size)).color(muted));
                        }
                    });
                }
            });
        }
        (Body::Sqlite { tables }, _) => {
            details(ui, view, text, muted);
            if tables.is_empty() {
                ui.label(RichText::new("no tables").color(muted));
                return;
            }
            let k = v.page.min(tables.len() - 1);
            ui.horizontal_wrapped(|ui| {
                for (i, t) in tables.iter().enumerate() {
                    if ui.selectable_label(i == k, &t.name).clicked() {
                        v.page = i;
                    }
                }
                ui.label(RichText::new("(← →)").color(muted));
            });
            let t = &tables[k];
            ui.label(RichText::new(&t.sql).monospace().size(11.0).color(muted));
            if t.rows.is_empty() {
                ui.label(
                    RichText::new("(no rows shown - empty, or a table without rowid)").color(muted),
                );
            }
            scroll_to(
                egui::ScrollArea::both()
                    .id_salt(("afm-viewer-sql", k))
                    .auto_shrink([false, false]),
                v,
            )
            .show(ui, |ui| {
                egui::Grid::new(("afm-viewer-table", k))
                    .striped(true)
                    .show(ui, |ui| {
                        for c in &t.columns {
                            ui.label(RichText::new(c).strong().color(text));
                        }
                        ui.end_row();
                        for row in &t.rows {
                            for cell in row {
                                let s: String = cell.chars().take(80).collect();
                                ui.label(RichText::new(s).monospace().size(11.5).color(text));
                            }
                            ui.end_row();
                        }
                    });
                if t.more {
                    ui.label(
                        RichText::new(format!("the first {} rows", viewer::sqlite::MAX_ROWS))
                            .color(muted),
                    );
                }
            });
        }
        (Body::Hex(h), _) => {
            details(ui, view, text, muted);
            scroll_to(
                egui::ScrollArea::both()
                    .id_salt("afm-viewer-hex")
                    .auto_shrink([false, false]),
                v,
            )
            .show(ui, |ui| {
                ui.add(
                    egui::Label::new(RichText::new(h).monospace().size(11.5).color(text)).extend(),
                );
            });
        }
        (Body::Empty, _) => {
            details(ui, view, text, muted);
            ui.label(RichText::new("It is empty.").color(muted));
        }
    }
}
