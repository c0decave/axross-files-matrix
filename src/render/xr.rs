//! The city's renderer for one eye of VR (src/vr/): the same scene, bloom
//! and post passes as the window's, into the eye's own pictures, with what
//! differs in a headset -
//!
//! - no 60 Hz blend: each frame is shown at the headset's rate as it is;
//! - no guard of the renderer's own: the eyes' guard (src/vr/guard.rs)
//!   measures the picture as shown ([`Renderer::xr_shown`]) on the head's
//!   angular grid, and the veil it makes is put here
//!   ([`Renderer::xr_set_veil`]) - the same veil at the same angles in
//!   both eyes;
//! - the overlay (egui's drawing over the city in the window) holds the
//!   world's panels, the pointer and the comfort vignette, drawn into it
//!   before the frame ([`Renderer::xr_overlay`]): laid over the scene
//!   before the guard measures, so nothing is drawn after the guard.

use super::{FrameData, Renderer, color, wgpu};
use crate::flash::Grid;

impl Renderer {
    /// A renderer for one eye; `target` the format of the eye's swapchain.
    pub fn for_eye(device: &wgpu::Device, target: wgpu::TextureFormat, msaa_ok: bool) -> Renderer {
        let mut r = Renderer::new(device, target, msaa_ok);
        r.xr = true;
        r
    }

    /// The eye's pictures made for a picture of `size` (before its overlay
    /// is drawn: the overlay is one of them).
    pub fn xr_targets(&mut self, device: &wgpu::Device, size: (u32, u32), msaa: bool) {
        let samples = if msaa && self.scene.msaa_ok { 4 } else { 1 };
        let size = (size.0.max(1), size.1.max(1));
        self.ensure_targets(device, size, size, samples);
    }

    /// The overlay laid over the eye's scene (the eye's size, Rgba8Unorm,
    /// premultiplied and sRGB-encoded - as egui's drawing in the window).
    pub fn xr_overlay(&self) -> Option<&wgpu::TextureView> {
        self.targets.as_ref().map(|t| &t.overlay_view[0])
    }

    /// The grid of the eye's veil texture (cells across and down its
    /// picture, as the window's: [`crate::flash::grid_for`]).
    pub fn xr_veil_grid(&self) -> Grid {
        self.guard.grid
    }

    /// Puts the eye's veil (a byte a cell of [`Renderer::xr_veil_grid`],
    /// row by row).
    pub fn xr_set_veil(&self, queue: &wgpu::Queue, bytes: &[u8]) {
        let g = self.guard.grid;
        if bytes.len() < g.n() || g.n() == 0 {
            return;
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.veil,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &bytes[..g.n()],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(g.w as u32),
                rows_per_image: Some(g.h as u32),
            },
            wgpu::Extent3d {
                width: g.w as u32,
                height: g.h as u32,
                depth_or_array_layers: 1,
            },
        );
    }

    /// Draws the eye: the scene and its passes, the overlay laid over, the
    /// veil, into `target` (the swapchain's image, `size`).
    pub fn xr_eye(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        f: &FrameData,
        size: (u32, u32),
        target: &wgpu::TextureView,
    ) {
        self.xr_targets(device, size, f.msaa);
        self.prepare_frame(device, queue, encoder, f, size, (0, 0, size.0, size.1));
        let Some(t) = self.targets.as_ref() else {
            return;
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("afm eye"),
            color_attachments: &[color(target, wgpu::LoadOp::Clear(wgpu::Color::BLACK))],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        self.draw_final(&mut pass, t);
    }

    /// The city's boxes of `lead` (the other eye, drawn first this frame)
    /// drawn by this eye too: one buffer, uploaded once a frame for both
    /// eyes, not once an eye.
    pub fn xr_share_instances(&mut self, lead: &Renderer) {
        if lead.version == self.version {
            return;
        }
        self.instances = lead.instances.clone();
        self.capacity = lead.capacity;
        self.count = lead.count;
        self.opaque = lead.opaque;
        self.version = lead.version;
    }

    /// The eye's picture as shown this frame, before the veil (the city,
    /// the overlay over it; Rgba16Float, sRGB-encoded): what the eyes'
    /// guard measures.
    pub fn xr_shown(&self) -> Option<&wgpu::TextureView> {
        self.targets.as_ref().map(|t| &t.persist[t.current])
    }
}
