//! The panels in the world: egui run headless (no window), drawn into a
//! texture, shown on a quad in the world in front of the player, pointed at
//! with a controller's ray (its place on the quad is egui's pointer, the
//! trigger its button, the stick its wheel). The quad is drawn into each
//! eye's overlay with the pointer's ray, the teleport's ring and the
//! comfort layer (panel.wgsl) - all inside the picture the eyes' guard
//! measures.
//!
//! Like the window's own changes, the panel's are spaced and faded: a tab
//! changed, the panel shown or hidden, cross-fade over 0.3 s, at most twice
//! a second on one clock.

use super::pose::{Fov, Pose, Quat};
use crate::math::{Mat4, Vec3, vec3};
use eframe::egui_wgpu;
use eframe::wgpu;

/// A panel's place in the stage: its middle, its right and up (unit), its
/// size (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quad {
    pub center: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub size: [f32; 2],
}

/// How far in front of the head a panel is placed (m), how far below the
/// eyes (degrees), and its size (m: about 40 x 30 degrees there).
pub const DISTANCE: f32 = 1.3;
pub const BELOW_DEG: f32 = 12.0;
pub const SIZE: [f32; 2] = [0.96, 0.72];

impl Quad {
    /// A panel upright in front of a head (its yaw only), a little below
    /// the eyes, facing it.
    pub fn before(head: Pose) -> Quad {
        let f = head.dir(vec3(0.0, 0.0, -1.0));
        let flat = vec3(f.x, 0.0, f.z);
        let ahead = if flat.length() > 1e-3 {
            flat.normalized()
        } else {
            vec3(0.0, 0.0, -1.0)
        };
        let down = BELOW_DEG.to_radians();
        let center =
            head.position + ahead * (DISTANCE * down.cos()) - Vec3::Y * (DISTANCE * down.sin());
        let right = ahead.cross(Vec3::Y).normalized();
        // (tilted back to face the eyes)
        let to_eye = (head.position - center).normalized();
        let up = to_eye.cross(right).normalized();
        Quad {
            center,
            right,
            up,
            size: SIZE,
        }
    }

    /// The four corners: top left, top right, bottom left, bottom right.
    pub fn corners(&self) -> [Vec3; 4] {
        let (rx, uy) = (
            self.right * (self.size[0] * 0.5),
            self.up * (self.size[1] * 0.5),
        );
        [
            self.center - rx + uy,
            self.center + rx + uy,
            self.center - rx - uy,
            self.center + rx - uy,
        ]
    }

    /// Where a ray meets the panel: its distance and the place on it (0..1
    /// each way, v down); None past its edge, behind the ray, or from
    /// behind the panel.
    pub fn hit(&self, origin: Vec3, dir: Vec3) -> Option<(f32, [f32; 2])> {
        let normal = self.right.cross(self.up);
        let denom = dir.dot(normal);
        // (from the front only: the normal faces the viewer)
        if denom >= -1e-6 {
            return None;
        }
        let t = (self.center - origin).dot(normal) / denom;
        if !t.is_finite() || t <= 0.0 {
            return None;
        }
        let p = origin + dir * t - self.center;
        let u = p.dot(self.right) / self.size[0] + 0.5;
        let v = 0.5 - p.dot(self.up) / self.size[1];
        ((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v)).then_some((t, [u, v]))
    }
}

/// A draw of the overlay (panel.wgsl's `Draw`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
struct DrawU {
    corners: [[f32; 4]; 4],
    tint: [f32; 4],
    mode: [f32; 4],
    tan: [f32; 4],
    q: [f32; 4],
}

/// What one eye's overlay holds this frame.
#[derive(Clone, Debug)]
pub enum Item {
    /// The panel: its quad (world), its cross-fade (1: the new only), its
    /// opacity (a fade in or out).
    Panel {
        quad: [Vec3; 4],
        fade: f32,
        alpha: f32,
    },
    /// A ribbon from a to b (world), its width (m) and colour (linear-ish
    /// sRGB, alpha).
    Ray {
        a: Vec3,
        b: Vec3,
        width: f32,
        color: [f32; 4],
    },
    /// A ring lying on the ground at p, its radius (m).
    Ring {
        p: Vec3,
        radius: f32,
        color: [f32; 4],
    },
}

const SLOT: u64 = 256;
const MAX_DRAWS: u64 = 16;

pub struct Painter {
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    uniform_bg: wgpu::BindGroup,
    tex_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    /// A texture group for solid draws (two 1x1 textures).
    blank_bg: wgpu::BindGroup,
}

impl Painter {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Painter {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("afm vr panel"),
            source: wgpu::ShaderSource::Wgsl(include_str!("panel.wgsl").into()),
        });
        let ulayout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("afm vr draw"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(std::mem::size_of::<DrawU>() as u64),
                },
                count: None,
            }],
        });
        let tex = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let tex_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("afm vr panel textures"),
            entries: &[
                tex(0),
                tex(1),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("afm vr panel"),
            bind_group_layouts: &[Some(&ulayout), Some(&tex_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("afm vr panel"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("afm vr draws"),
            size: SLOT * MAX_DRAWS,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let uniform_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("afm vr draws"),
            layout: &ulayout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &uniforms,
                    offset: 0,
                    size: wgpu::BufferSize::new(std::mem::size_of::<DrawU>() as u64),
                }),
            }],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("afm vr panel"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let blank = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("afm vr blank"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            blank.as_image_copy(),
            &[0, 0, 0, 0],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4),
                rows_per_image: Some(1),
            },
            blank.size(),
        );
        let bv = blank.create_view(&wgpu::TextureViewDescriptor::default());
        let blank_bg = Self::textures_with(device, &tex_layout, &sampler, &bv, &bv);
        Painter {
            pipeline,
            uniforms,
            uniform_bg,
            tex_layout,
            sampler,
            blank_bg,
        }
    }

    fn textures_with(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        now: &wgpu::TextureView,
        old: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("afm vr panel textures"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(now),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(old),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    /// The group for a panel's two pictures (the new and the one it fades
    /// from).
    pub fn panel_textures(
        &self,
        device: &wgpu::Device,
        now: &wgpu::TextureView,
        old: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        Self::textures_with(device, &self.tex_layout, &self.sampler, now, old)
    }

    /// One eye's overlay: cleared, the items drawn, the comfort layer over
    /// all (`vignette` 0..1, `blink` 0..0.2). `view_proj` the eye's (world
    /// to clip); `fov` and `in_head` its angles and turn in the head (the
    /// comfort layer is at the head's angles: alike in both eyes). `slot`
    /// is the eye (each eye's draws have uniforms of their own).
    #[allow(clippy::too_many_arguments)]
    pub fn paint(
        &self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        slot: usize,
        view_proj: &Mat4,
        eye_pos: Vec3,
        fov: &Fov,
        in_head: Quat,
        items: &[Item],
        panel: Option<&wgpu::BindGroup>,
        vignette: f32,
        blink: f32,
    ) {
        let clip = |p: Vec3| view_proj.transform([p.x, p.y, p.z, 1.0]);
        let [l, r, u, d] = fov.tangents();
        let tan = [l, r, u, d];
        let q = [in_head.x, in_head.y, in_head.z, in_head.w];
        let mut draws: Vec<(DrawU, bool)> = Vec::new();
        for it in items {
            let (corners, tint, mode, tex) = match it {
                Item::Panel { quad, fade, alpha } => (
                    quad.map(clip),
                    [1.0, 1.0, 1.0, alpha.clamp(0.0, 1.0)],
                    [0.0, *fade, 0.0, 0.0],
                    true,
                ),
                Item::Ray { a, b, width, color } => {
                    // (a ribbon facing the eye)
                    let along = *b - *a;
                    let side = along.cross(eye_pos - *a);
                    let side = if side.length() > 1e-6 {
                        side.normalized() * (width * 0.5)
                    } else {
                        vec3(width * 0.5, 0.0, 0.0)
                    };
                    (
                        [*a - side, *a + side, *b - side, *b + side].map(clip),
                        *color,
                        [1.0, 1.0, 0.0, 0.0],
                        false,
                    )
                }
                Item::Ring { p, radius, color } => {
                    let (x, z) = (vec3(*radius, 0.0, 0.0), vec3(0.0, 0.0, *radius));
                    (
                        [*p - x - z, *p + x - z, *p - x + z, *p + x + z].map(clip),
                        *color,
                        [2.0, 1.0, 0.0, 0.0],
                        false,
                    )
                }
            };
            draws.push((
                DrawU {
                    corners,
                    tint,
                    mode,
                    tan,
                    q,
                },
                tex,
            ));
        }
        // the comfort layer over everything
        draws.push((
            DrawU {
                corners: [
                    [-1.0, 1.0, 0.0, 1.0],
                    [1.0, 1.0, 0.0, 1.0],
                    [-1.0, -1.0, 0.0, 1.0],
                    [1.0, -1.0, 0.0, 1.0],
                ],
                tint: [0.0, 0.0, 0.0, 1.0],
                mode: [3.0, 1.0, vignette, blink],
                tan,
                q,
            },
            false,
        ));
        let per_eye = MAX_DRAWS / 2;
        draws.truncate(per_eye as usize);
        let base = slot as u64 * per_eye;
        for (k, (du, _)) in draws.iter().enumerate() {
            queue.write_buffer(
                &self.uniforms,
                (base + k as u64) * SLOT,
                bytemuck::bytes_of(du),
            );
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("afm vr overlay"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        for (k, (du, tex)) in draws.iter().enumerate() {
            // (the comfort layer with nothing to do is skipped)
            if du.mode[0] == 3.0 && du.mode[2] <= 0.0 && du.mode[3] <= 0.0 {
                continue;
            }
            let tg = if *tex {
                match panel {
                    Some(bg) => bg,
                    None => continue,
                }
            } else {
                &self.blank_bg
            };
            pass.set_bind_group(0, &self.uniform_bg, &[((base + k as u64) * SLOT) as u32]);
            pass.set_bind_group(1, tg, &[]);
            pass.draw(0..6, 0..1);
        }
    }
}

/// The panel's pictures: egui headless, its drawing into a texture (and
/// the last one kept for the cross-fade).
pub struct PanelUi {
    pub ctx: egui::Context,
    renderer: egui_wgpu::Renderer,
    /// The picture now, and the one a cross-fade comes from.
    now: wgpu::Texture,
    old: wgpu::Texture,
    now_view: wgpu::TextureView,
    pub bind: wgpu::BindGroup,
    /// Pixels and points.
    pub px: [u32; 2],
    pub ppp: f32,
    /// The time (s), and the cross-fade's start.
    time: f64,
    fade_at: f64,
    /// The last change of the panel as a whole (a tab, shown or hidden): the
    /// next waits half a second.
    last_change: f64,
    events: Vec<egui::Event>,
    pointer: Option<egui::Pos2>,
    /// When the panel is next drawn again without an input ([`REFRESH`]).
    next_due: f64,
    /// Frames the panel was drawn (tests, the frame's parts).
    pub drawn: u64,
}

/// While nothing is asked of the panel (no pointer on it, no tab changed),
/// its content changes at most this often (s): what the App changes in it
/// (a walk's counts, a line said) shows within half a second - and
/// whatever came and went faster (a layout that flips between two sizes,
/// an animation) can change the picture no more than twice a second, the
/// window's own clock for its changes (`overlay::UI_GAP`), below the
/// guard's four transitions a second. In between, its picture stays as it
/// is - 960 x 720 pixels not drawn again at 90 frames a second.
pub const REFRESH: f64 = 0.5;

/// A cross-fade's length and the least time between two (s).
pub const FADE: f64 = 0.3;
pub const SPACING: f64 = 0.5;

impl PanelUi {
    pub fn new(device: &wgpu::Device, painter: &Painter) -> PanelUi {
        // (about the display's own pixels at the panel's distance: no
        // shimmer of minified text)
        let px = [960u32, 720u32];
        let make = |label| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: px[0],
                    height: px[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::COPY_SRC
                    | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            })
        };
        let now = make("afm vr panel");
        let old = make("afm vr panel before");
        let now_view = now.create_view(&wgpu::TextureViewDescriptor::default());
        let old_view = old.create_view(&wgpu::TextureViewDescriptor::default());
        let bind = painter.panel_textures(device, &now_view, &old_view);
        let ctx = egui::Context::default();
        ctx.set_visuals(egui::Visuals::dark());
        PanelUi {
            ctx,
            renderer: egui_wgpu::Renderer::new(
                device,
                wgpu::TextureFormat::Rgba8Unorm,
                egui_wgpu::RendererOptions::default(),
            ),
            now,
            old,
            now_view,
            bind,
            px,
            // (768 x 576 points: room for the window's own windows - the
            // Teleport menu, Sources, Settings - in the panel)
            ppp: 1.25,
            time: 0.0,
            fade_at: -10.0,
            last_change: -10.0,
            events: Vec::new(),
            pointer: None,
            next_due: 0.0,
            drawn: 0,
        }
    }

    /// The pointer on the panel (0..1 each way; None: off it).
    pub fn point(&mut self, uv: Option<[f32; 2]>) {
        let p = uv.map(|[u, v]| {
            egui::pos2(
                u * self.px[0] as f32 / self.ppp,
                v * self.px[1] as f32 / self.ppp,
            )
        });
        match p {
            Some(p) => self.events.push(egui::Event::PointerMoved(p)),
            None if self.pointer.is_some() => self.events.push(egui::Event::PointerGone),
            None => {}
        }
        self.pointer = p;
    }

    /// The trigger pressed or let go (on the panel).
    pub fn button(&mut self, down: bool) {
        if let Some(p) = self.pointer {
            self.events.push(egui::Event::PointerButton {
                pos: p,
                button: egui::PointerButton::Primary,
                pressed: down,
                modifiers: egui::Modifiers::NONE,
            });
        }
    }

    /// The stick as a wheel (points this frame; capped by the caller).
    pub fn scroll(&mut self, dy: f32) {
        if self.pointer.is_some() && dy.abs() > 0.01 {
            self.events.push(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, dy),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: egui::Modifiers::NONE,
            });
        }
    }

    /// Whether the panel may change as a whole now (half a second after
    /// the last change).
    pub fn may_change(&self) -> bool {
        self.time - self.last_change >= SPACING
    }

    /// The panel's cross-fade now (1: none under way).
    pub fn fade(&self) -> f32 {
        ((self.time - self.fade_at) / FADE).clamp(0.0, 1.0) as f32
    }

    /// One frame of the panel: `dt` seconds, `change` whether its content
    /// changes as a whole this frame (a tab: the cross-fade begins - the
    /// caller asked [`PanelUi::may_change`]), `ui` draws it - when it is
    /// due: an input came, a change, egui asked to be drawn again (an
    /// animation, a hover), a cross-fade under way, or [`REFRESH`] passed.
    /// Whether it was drawn.
    pub fn frame(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        dt: f32,
        change: bool,
        ui: impl FnMut(&mut egui::Ui),
    ) -> bool {
        self.time += dt.max(0.0) as f64;
        // (a cross-fade is the shader's mix of the picture before and the
        // new one: the content is drawn once, at the change)
        if !(change || !self.events.is_empty() || self.time >= self.next_due) {
            return false;
        }
        if change {
            // (the picture shown now is what the new one fades in over)
            encoder.copy_texture_to_texture(
                self.now.as_image_copy(),
                self.old.as_image_copy(),
                self.now.size(),
            );
            self.fade_at = self.time;
            self.last_change = self.time;
        }
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(self.px[0] as f32 / self.ppp, self.px[1] as f32 / self.ppp),
            )),
            time: Some(self.time),
            predicted_dt: dt.max(1e-3),
            focused: true,
            events: std::mem::take(&mut self.events),
            ..Default::default()
        };
        self.ctx.set_pixels_per_point(self.ppp);
        let egui::FullOutput {
            textures_delta: mut textures,
            shapes,
            pixels_per_point,
            ..
        } = self.ctx.run_ui(input, ui);
        // (never sooner than the panel's clock while nothing is asked of
        // it, whatever egui would like: an input draws it at once)
        self.next_due = self.time + REFRESH;
        self.drawn += 1;
        for (id, deltas) in &textures.set {
            for delta in deltas {
                self.renderer.update_texture(device, queue, *id, delta);
            }
        }
        let prims = self.ctx.tessellate(shapes, pixels_per_point);
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: self.px,
            pixels_per_point,
        };
        let _ = self
            .renderer
            .update_buffers(device, queue, encoder, &prims, &screen);
        {
            let mut pass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("afm vr panel"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &self.now_view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                })
                .forget_lifetime();
            self.renderer.render(&mut pass, &prims, &screen);
        }
        for id in &textures.free {
            self.renderer.free_texture(id);
        }
        // (applied: egui wants it said)
        textures.clear();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A panel stands before the head, faces it, and a ray from the eyes
    /// meets it where it points; from behind or past the edge, not.
    #[test]
    fn a_panel_faces_the_head_and_rays_meet_it() {
        let head = Pose {
            orientation: Quat::yaw(0.6).mul(Quat::from_axis_angle(vec3(1.0, 0.0, 0.0), 0.4)),
            position: vec3(1.0, 1.6, 2.0),
        };
        let q = Quad::before(head);
        // upright: its right is level; in front of the head, below the eyes
        assert!(q.right.y.abs() < 1e-5);
        assert!(q.center.y < head.position.y);
        let d = (q.center - head.position).length();
        assert!((d - DISTANCE).abs() < 1e-3, "{d}");
        // facing the head
        let normal = q.right.cross(q.up);
        assert!(normal.dot(head.position - q.center) > 0.0);
        // a ray to its middle hits it there, to a corner near the corner
        let (t, uv) = q
            .hit(head.position, (q.center - head.position).normalized())
            .unwrap();
        assert!((t - DISTANCE).abs() < 1e-3);
        assert!((uv[0] - 0.5).abs() < 1e-4 && (uv[1] - 0.5).abs() < 1e-4);
        let c = q.corners();
        let near_tl = c[0] * 0.98 + c[3] * 0.02;
        let (_, uv) = q
            .hit(head.position, (near_tl - head.position).normalized())
            .unwrap();
        assert!(uv[0] < 0.05 && uv[1] < 0.05, "{uv:?}");
        // past the edge, away from it, from behind: none
        let beyond = c[1] + q.right * 0.1;
        assert!(
            q.hit(head.position, (beyond - head.position).normalized())
                .is_none()
        );
        assert!(
            q.hit(head.position, (head.position - q.center).normalized())
                .is_none()
        );
        let behind = q.center + normal * -1.0;
        assert!(q.hit(behind, (q.center - behind).normalized()).is_none());
    }
}
