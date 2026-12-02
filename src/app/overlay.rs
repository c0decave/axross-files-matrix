//! Everything egui draws - the bars, the inspector, the viewer's panel,
//! the names, Help, Settings, the dialogs, tooltips and toasts - handed to
//! the city's renderer instead of egui's painter ([`render::Overlay`]): the
//! city's paint callback covers the whole window, the city in its place,
//! and the frame as shown is measured, averaged and veiled by the flash
//! guard as one picture. No part of the window is drawn after the guard:
//! a file of stripes scrolled, a preview swapped, a window opened and
//! closed at a key's repeat are calmed as a tower's lights are.

use super::*;

/// The least time between two changes of the window as a whole (see
/// [`App::ui_change_due`]).
pub const UI_GAP: f32 = 0.5;

/// A window (or view) opened and closed on the window's one clock
/// ([`App::ask_window`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Win {
    Help,
    Settings,
    Sources,
    Teleport,
    Legend,
    Viewer,
}

/// The most frames running the last overlay stays while a texture of
/// this frame's is not ready (see [`App::route_overlay`]).
pub const KEEP_FRAMES: u32 = 3;

/// What the frame's city callback needs to know of the frame drawn after
/// it: where it covers (the whole window) and the slot it reads.
pub(super) struct OverlayFrame {
    pub rect: Rect,
    pub slot: render::OverlaySlot,
}

impl App {
    /// Hands what egui drew this frame to the city's renderer (and out of
    /// egui's painter): every layer's shapes, in the order and with the
    /// transforms egui would paint them, tessellated, with the textures
    /// they use lent - all but the city's own callback, which egui paints
    /// (over the whole window). Once a frame, after every panel and window
    /// was drawn.
    pub(super) fn route_overlay(&mut self, ctx: &egui::Context) {
        let Some(f) = self.overlay_frame.take() else {
            return;
        };
        let Some(rs) = self.render_state.as_ref() else {
            return;
        };
        let ppp = ctx.pixels_per_point();
        // (the frame's first pixel, as the callback's viewport rounds it)
        let origin = (f.rect.min.to_vec2() * ppp).round() / ppp;
        // every layer, as egui would paint it (its order, its transforms)
        let (order, to_global) =
            ctx.memory(|m| (m.layer_ids().collect::<Vec<_>>(), m.to_global.clone()));
        let all = ctx.graphics_mut(|g| g.drain(&order, &to_global));
        if self.opts.keep_drawn {
            self.drawn = all.clone();
        }
        let mut shapes = Vec::with_capacity(all.len());
        let mut callbacks = Vec::new();
        for e in &all {
            if matches!(e.shape, egui::Shape::Callback(_)) {
                callbacks.push(e.clone());
            } else if !matches!(e.shape, egui::Shape::Noop) {
                let mut e = e.clone();
                e.transform(egui::emath::TSTransform::from_translation(-origin));
                shapes.push(e);
            }
        }
        let prims = ctx.tessellate(shapes, ppp);
        // the textures they use, lent by egui's renderer (one it has not
        // made yet - a picture that came this frame, a grown atlas: the last
        // overlay stays a frame longer)
        let mut ids: Vec<egui::TextureId> = Vec::new();
        for p in &prims {
            if let egui::epaint::Primitive::Mesh(m) = &p.primitive
                && !ids.contains(&m.texture_id)
            {
                ids.push(m.texture_id);
            }
        }
        let atlas = ctx.fonts(|fonts| fonts.font_image_size());
        let mut textures = Vec::with_capacity(ids.len());
        let mut ready = true;
        // (a texture whose handle went this frame - the viewer closed after
        // it was drawn - is freed as the frame is painted: not lent; the
        // last overlay stays a frame longer)
        let alive = |id: &egui::TextureId| match id {
            egui::TextureId::Managed(_) => ctx.tex_manager().read().meta(*id).is_some(),
            egui::TextureId::User(_) => true,
        };
        {
            let renderer = rs.renderer.read();
            for id in ids {
                if !alive(&id) {
                    ready = false;
                    continue;
                }
                match renderer.texture(&id) {
                    Some(eframe::egui_wgpu::Texture {
                        texture: Some(tex),
                        options: Some(opts),
                        ..
                    }) => {
                        if id == egui::TextureId::default() {
                            let s = tex.size();
                            ready &= [s.width as usize, s.height as usize] == atlas;
                        }
                        textures.push((id, tex.clone(), *opts));
                    }
                    _ => ready = false,
                }
            }
        }
        let fade_start = std::mem::take(&mut self.ui_fade_start);
        let fade_from = self.ui_fade_from;
        let fade = ((self.time() - self.ui_fade_at) / viewer_ui::FADE).clamp(0.0, 1.0);
        if fade < 1.0 {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        // back into egui's painter: the city's callback over the whole
        // window only - not ready, the last overlay stays a frame longer
        // (egui drawing this frame itself would show a new picture at once,
        // then the cross-fade from nothing: a flash a frame long)
        let whole = f.rect;
        ctx.graphics_mut(|g| {
            let list = g.entry(egui::LayerId::background());
            for c in callbacks {
                list.add(whole, c.shape);
            }
        });
        // (a texture not ready for a few frames running - one that never
        // comes: the window drawn on without it, never frozen on an old
        // picture)
        let keep = !ready && self.overlay_kept < KEEP_FRAMES;
        self.overlay_kept = if keep { self.overlay_kept + 1 } else { 0 };
        let overlay = if !keep {
            render::Overlay {
                prims,
                textures,
                pixels_per_point: ppp,
                keep: false,
                fade_start,
                fade,
                fade_from,
            }
        } else {
            render::Overlay {
                prims: Vec::new(),
                textures: Vec::new(),
                pixels_per_point: ppp,
                keep: true,
                fade_start,
                fade,
                fade_from,
            }
        };
        if let Ok(mut s) = f.slot.lock() {
            *s = Some(overlay);
        }
    }

    /// Whether a change of the window as a whole may come now: half a
    /// second after the last ([`UI_GAP`]), whatever it was - a window
    /// opened by a key, a preview swapped, the viewer's page turned, its
    /// panel moved: one clock for all, so together they change the window
    /// at most twice a second (each its own half second, four times; review
    /// 9's random input read C 4 so).
    pub(super) fn ui_change_due(&self) -> bool {
        self.time() - self.ui_fade_at >= UI_GAP
    }

    /// Something egui draws changes as a whole (a view's content jumped,
    /// a preview was swapped, a window opened or closed): what is shown
    /// cross-fades into it over [`viewer_ui::FADE`] - never a change at
    /// once.
    pub(super) fn cross_fade(&mut self) {
        let now = self.time();
        // (one under way: the new begins from the mix shown now - taken at
        // the first call of a frame: a second in the same frame, which
        // would find a fade just begun and start from the snapshot of the
        // one before, an old picture, changes nothing)
        if !self.ui_fade_start {
            self.ui_fade_from = ((now - self.ui_fade_at) / viewer_ui::FADE).clamp(0.0, 1.0);
        }
        self.ui_fade_at = now;
        self.ui_fade_start = true;
    }

    /// Whether `w` is open now.
    pub(super) fn win_is_open(&self, w: Win) -> bool {
        match w {
            Win::Help => self.help_open,
            Win::Settings => self.settings_open,
            Win::Sources => self.sources_open,
            Win::Teleport => self.teleport_open,
            Win::Legend => self.legend_open,
            Win::Viewer => self.viewer.is_some(),
        }
    }

    /// Whether `w` is to be open: as asked last (waiting for its turn), or
    /// as it is.
    pub(super) fn win_wanted(&self, w: Win) -> bool {
        self.windows_waiting
            .iter()
            .rev()
            .find(|(x, _)| *x == w)
            .map_or_else(|| self.win_is_open(w), |(_, open)| *open)
    }

    fn win_apply(&mut self, w: Win, open: bool) {
        match w {
            Win::Help => self.help_open = open,
            Win::Settings => self.settings_open = open,
            Win::Sources => self.sources_open = open,
            Win::Teleport => {
                self.teleport_open = open;
                self.focus_filter = open;
            }
            Win::Legend => self.legend_open = open,
            Win::Viewer if open => self.open_viewer(),
            Win::Viewer => self.close_viewer(),
        }
        // (the clock taken at once: nothing else changes the window as a
        // whole this frame)
        self.cross_fade();
    }

    /// Asks for `w` open or closed - by a key, a click on the bar, its own
    /// close button, Esc: in its turn on the window's one clock (at once
    /// when it is due and nothing waits). What waits is the state wanted,
    /// not a toggle: asked back to what it is, nothing waits (review 10:
    /// a second H queued before its turn reopened Help after Esc).
    pub(super) fn ask_window(&mut self, w: Win, open: bool) {
        self.windows_waiting.retain(|(x, _)| *x != w);
        if open == self.win_is_open(w) {
            return;
        }
        if self.windows_waiting.is_empty() && self.ui_change_due() {
            self.win_apply(w, open);
        } else {
            self.windows_waiting.push((w, open));
        }
    }

    /// [`App::ask_window`] for the other state than the one wanted now.
    pub(super) fn toggle_window(&mut self, w: Win) {
        let open = !self.win_wanted(w);
        self.ask_window(w, open);
    }

    /// The window asked for first, in its turn (once a frame).
    pub(super) fn windows_in_turn(&mut self, ctx: &egui::Context) {
        while self.ui_change_due() && !self.windows_waiting.is_empty() {
            let (w, open) = self.windows_waiting.remove(0);
            if open != self.win_is_open(w) {
                self.win_apply(w, open);
            }
        }
        if !self.windows_waiting.is_empty() {
            ctx.request_repaint_after(Duration::from_millis(30));
        }
    }

    /// What is open as a whole (windows, the viewer, the menu, anonymous
    /// mode), as one number: its change is a change of the picture as a
    /// whole.
    pub(super) fn ui_state_now(&self) -> u64 {
        let bits = [
            self.help_open,
            self.settings_open,
            self.sources_open,
            self.teleport_open,
            self.legend_open,
            self.viewer.is_some(),
            self.updater.open,
            self.vivid_ask,
            self.ask_mode_open,
            self.open_ask.is_some(),
            crate::anon::on(),
            self.selected.is_some(),
        ];
        bits.iter()
            .enumerate()
            .fold(1u64 << 63, |acc, (k, b)| acc | ((*b as u64) << k))
    }

    /// What egui drew last frame, the city's callback aside (kept with
    /// [`StartOptions::keep_drawn`]; tests read every text shown in it).
    pub fn drawn(&self) -> &[egui::epaint::ClippedShape] {
        &self.drawn
    }
}
