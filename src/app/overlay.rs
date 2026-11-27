//! What egui draws over the city - the names, the viewer's panel and its
//! line - handed to the city's renderer instead of egui's painter
//! ([`render::Overlay`]): laid over the scene before the flash guard
//! measures, the panel's content is guarded as the city is. A file of
//! stripes scrolled, a page of blocks turned, is calmed by the same veil
//! as a tower's lights.

use super::*;

/// What the frame's city callback needs to know of the frame drawn after
/// it: the layer it was added to, where, and the slot it reads.
pub(super) struct OverlayFrame {
    pub layer: egui::LayerId,
    pub rect: Rect,
    pub slot: render::OverlaySlot,
}

impl App {
    /// Hands what egui drew over the city this frame to the city's
    /// renderer (and out of egui's painter): the shapes after the city's
    /// callback in its layer and the viewer's panel - moved, tessellated,
    /// with the textures they use lent. Once a frame, after every panel
    /// and window was drawn.
    pub(super) fn route_overlay(&mut self, ctx: &egui::Context) {
        let viewer = self.viewer_layer.take();
        let Some(f) = self.overlay_frame.take() else {
            return;
        };
        let Some(rs) = self.render_state.as_ref() else {
            return;
        };
        let ppp = ctx.pixels_per_point();
        // (the picture's first pixel, as the callback's viewport rounds it)
        let origin = (f.rect.min.to_vec2() * ppp).round() / ppp;
        let mut shapes = Vec::new();
        let mut taken: Vec<(egui::LayerId, usize)> = Vec::new();
        ctx.graphics(|g| {
            let layers = std::iter::once(f.layer).chain(viewer.filter(|v| *v != f.layer));
            for layer in layers {
                let Some(list) = g.get(layer) else { continue };
                let entries: Vec<&egui::epaint::ClippedShape> = list.all_entries().collect();
                // (in the city's layer: what comes after the city)
                let start = if layer == f.layer {
                    match entries
                        .iter()
                        .rposition(|e| matches!(e.shape, egui::Shape::Callback(_)))
                    {
                        Some(k) => k + 1,
                        None => continue,
                    }
                } else {
                    0
                };
                for (k, e) in entries.iter().enumerate().skip(start) {
                    // (all of it - a part left to egui would be drawn over
                    // the rest: what lies past the city is cut off, as its
                    // clip cuts it; a painter's callback of another is
                    // egui's)
                    if matches!(e.shape, egui::Shape::Callback(_) | egui::Shape::Noop) {
                        continue;
                    }
                    let mut e = (*e).clone();
                    e.transform(egui::emath::TSTransform::from_translation(-origin));
                    shapes.push(e);
                    taken.push((layer, k));
                }
            }
        });
        let prims = ctx.tessellate(shapes, ppp);
        // the textures they use, lent by egui's renderer (one it has not
        // made yet - a picture that came this frame, a grown atlas: this
        // frame egui draws them itself, and the last overlay stays)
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
        {
            let renderer = rs.renderer.read();
            for id in ids {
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
        let fade_start = std::mem::take(&mut self.viewer_fade_start);
        let fade = ((self.time() - self.viewer_jump_at) / viewer_ui::FADE).clamp(0.0, 1.0);
        if fade < 1.0 {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        let overlay = if ready {
            ctx.graphics_mut(|g| {
                for (layer, k) in &taken {
                    if let Some(list) = g.get_mut(*layer) {
                        list.reset_shape(egui::layers::ShapeIdx(*k));
                    }
                }
            });
            render::Overlay {
                prims,
                textures,
                pixels_per_point: ppp,
                keep: false,
                fade_start,
                fade,
            }
        } else {
            render::Overlay {
                prims: Vec::new(),
                textures: Vec::new(),
                pixels_per_point: ppp,
                keep: true,
                fade_start,
                fade,
            }
        };
        if let Ok(mut s) = f.slot.lock() {
            *s = Some(overlay);
        }
    }
}
