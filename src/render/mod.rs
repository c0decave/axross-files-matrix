//! The city on the GPU, inside egui's frame (an egui paint callback on
//! eframe's wgpu renderer): the scene into an HDR picture of its own (sky
//! and rain, sea, instanced boxes - one draw call for every building), the
//! bloom chain, the final picture (tone, scanlines, warp, the flash
//! guard's veil), its slow average, and the coarse luminance grid read
//! back for the guard ([`crate::flash`]). `paint` only copies the final
//! picture into egui's pass.

use crate::city::Instance;
use crate::flash::{FlashGuard, Grid, MAX_H, MAX_W};
use eframe::egui_wgpu::{self, CallbackResources, CallbackTrait, ScreenDescriptor, wgpu};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex};

// (VR: the eyes drawn with this renderer - src/render/xr.rs)
#[cfg(feature = "vr")]
mod xr;

/// The uniforms both shaders read (see city.wgsl's `Globals`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Globals {
    pub view_proj: [[f32; 4]; 4],
    pub inv_view_proj: [[f32; 4]; 4],
    pub eye: [f32; 4],
    pub fog: [f32; 4],
    pub sky_top: [f32; 4],
    pub sky_horizon: [f32; 4],
    pub rain: [f32; 4],
    pub edge: [f32; 4],
    pub grid: [f32; 4],
    pub highlight: [f32; 4],
    pub hover_min: [f32; 4],
    pub hover_max: [f32; 4],
    pub sel_min: [f32; 4],
    pub sel_max: [f32; 4],
    pub viewport: [f32; 4],
    pub params: [f32; 4],
    /// x: a test signal (a flashing picture the guard must veil; 0 in use).
    pub debug: [f32; 4],
    /// The far view ([`far_look`]): x the most a far roof is raised (0:
    /// never), y how fast, z the ground haze's height (m), w the most fog
    /// a box gets.
    pub look: [f32; 4],
    /// x: 2 tan(fov / 2) (metres a pixel at a distance: d * x / height),
    /// y: how fast the view moves (0..1).
    pub lens: [f32; 4],
    /// xyz: the eye's velocity (m/s), w: how fast the view turns (rad/s):
    /// the city's shader calms what streams across the picture by it.
    pub flow: [f32; 4],
    /// What egui draws over the city ([`Overlay`]): x 1 when it is laid
    /// over the picture, y how far its cross-fade from the last is (1: the
    /// new only); zw the whole frame's size (pixels). Set by the renderer.
    pub overlay: [f32; 4],
    /// Where the city lies in the frame (the window): its corner and size,
    /// each a share of the frame's. Set by the renderer.
    pub frame: [f32; 4],
    /// x: how far the cross-fade under way was when a new one began (what
    /// is shown then is what the new one fades from). Set by the renderer.
    pub fade: [f32; 4],
    /// The design ([`crate::theme::Style`]): x the one changed from, y the
    /// one shown, z how far the change is (1: y alone - both are drawn
    /// and mixed while it runs), w the low detail (1: the designs' costly
    /// detail - text glyphs, streams, sheen - as its mean light).
    pub design: [f32; 4],
}

impl Globals {
    /// [`Globals::design`] for a design shown alone.
    pub fn design_alone(style: crate::theme::Style, low_detail: bool) -> [f32; 4] {
        let s = style as u32 as f32;
        [s, s, 1.0, if low_detail { 1.0 } else { 0.0 }]
    }
}

/// How much higher the far city is drawn, at most.
pub const STRETCH_MAX: f32 = 3.5;
/// The most fog a box gets: a city keeps a quarter of its contrast at
/// least, at any distance.
pub const FOG_CAP: f32 = 0.72;

/// The far view's knobs for a world `width` metres wide whose roofs reach
/// `top` (see [`Globals::look`]): a roof the world's width away is raised
/// so the city's relief is about a tenth of its width (1.6 to
/// [`STRETCH_MAX`] times: a wide flat city more than a small tall one).
pub fn far_look(width: f32, top: f32) -> [f32; 4] {
    let width = width.max(600.0);
    let want = (0.12 * width / top.max(1.0)).clamp(1.6, STRETCH_MAX);
    let x = width / 300.0 - 1.0;
    let k = (want - 1.0) / (0.5 * (1.0 + x * x).ln());
    [STRETCH_MAX, k, (top * 0.6).clamp(25.0, 200.0), FOG_CAP]
}

/// What city.wgsl's `stretch_at` gives a box `d` metres away (1 near,
/// growing with the log of the distance from 300 m on, eased in).
pub fn stretch_at(look: [f32; 4], d: f32) -> f32 {
    if look[0] <= 1.0 {
        return 1.0;
    }
    let x = (d / 300.0 - 1.0).max(0.0);
    (1.0 + look[1] * 0.5 * (1.0 + x * x).ln()).min(look[0])
}

/// Where the shader draws a building or a block (city.wgsl's `vs_box`):
/// far towers at least two pixels wide, far roofs raised by
/// [`stretch_at`] (less when looked down on, a slim tower at most twelve
/// of its widths high), far blocks standing back from their plates.
/// Picking, the highlight and the labels use it: they follow what is seen.
#[derive(Clone, Copy, Debug)]
pub struct Raise {
    pub look: [f32; 4],
    /// 2 tan(fov / 2) and the view's height in pixels.
    pub lens: f32,
    pub height: f32,
    pub eye: crate::math::Vec3,
}

impl Raise {
    /// Nothing raised (tests, the machine's island).
    pub const NONE: Raise = Raise {
        look: [0.0; 4],
        lens: 0.0,
        height: 1.0,
        eye: crate::math::Vec3::ZERO,
    };

    fn pixel_at(&self, d: f32) -> f32 {
        d * self.lens / self.height.max(1.0)
    }

    /// The drawn corner and size of a box `shape` ([`crate::city::Shape`]:
    /// 0 a building, 1 a block) at `min`, `size`.
    pub fn apply(
        &self,
        shape: u32,
        hardware: bool,
        min: crate::math::Vec3,
        size: crate::math::Vec3,
    ) -> (crate::math::Vec3, crate::math::Vec3) {
        use crate::math::vec3;
        if shape > 1 || hardware {
            return (min, size);
        }
        let (mut corner, mut size) = (min, size);
        let d = ((min.x + size.x * 0.5 - self.eye.x).powi(2)
            + (min.z + size.z * 0.5 - self.eye.z).powi(2))
        .sqrt();
        if shape == 0 {
            let want = self.pixel_at(d) * 2.0;
            let gx = (want - size.x).max(0.0);
            let gz = (want - size.z).max(0.0);
            corner = vec3(corner.x - gx * 0.5, corner.y, corner.z - gz * 0.5);
            size = vec3(size.x + gx, size.y, size.z + gz);
        }
        let dy = self.eye.y - min.y;
        let down = (dy / (d * d + dy * dy).sqrt().max(1e-3)).clamp(0.0, 1.0);
        let k = 1.0 - crate::math::smoothstep((down - 0.55) / (0.92 - 0.55));
        let mut f = 1.0 + (stretch_at(self.look, d) - 1.0) * k;
        f = f.min((12.0 * size.x.min(size.z) / size.y.max(1e-3)).max(1.0));
        size.y *= f;
        if shape == 1 {
            let inset = (self.pixel_at(d) * 0.9).min(size.x.min(size.z) * 0.22);
            corner = vec3(corner.x + inset, corner.y, corner.z + inset);
            size = vec3(size.x - inset * 2.0, size.y, size.z - inset * 2.0);
        }
        (corner, size)
    }

    /// [`Raise::apply`] for a box.
    pub fn aabb(&self, shape: u32, hardware: bool, b: crate::math::Aabb) -> crate::math::Aabb {
        let (min, size) = self.apply(shape, hardware, b.min, b.max - b.min);
        crate::math::Aabb {
            min,
            max: min + size,
        }
    }
}

/// What egui draws over the city - the names, the viewer's panel and its
/// line - tessellated by the window and drawn here into a picture of its
/// own, laid over the scene before the flash guard measures it: the guard
/// sees, and calms, the whole picture over the city (a file's stripes
/// scrolled in the viewer as much as a tower's lights), not the scene
/// alone.
pub struct Overlay {
    pub prims: Vec<egui::ClippedPrimitive>,
    /// The textures they use, lent by egui's renderer (the font atlas, a
    /// picture): its id, the texture, how it is sampled.
    pub textures: Vec<(egui::TextureId, wgpu::Texture, egui::TextureOptions)>,
    pub pixels_per_point: f32,
    /// Nothing drawn this frame: the last overlay stays (a texture egui
    /// had not made yet - egui draws the shapes itself for that frame).
    pub keep: bool,
    /// The changes of the window asked to cross-fade, counted: when the
    /// count differs from the one drawn last, what is shown now is what the
    /// new content fades in over. A count, not a "begins now": the frame a
    /// change came in may never be painted (egui lays a window out twice
    /// when it first opens and paints the second pass only), and the
    /// renderer alone knows what was shown.
    pub fade_id: u64,
    /// How far the cross-fade is (1: the new content only).
    pub fade: f32,
}

/// Where the window leaves a frame's [`Overlay`] for the paint callback
/// (filled after the frame's callback was added: the panel is drawn after
/// the city).
pub type OverlaySlot = Arc<Mutex<Option<Overlay>>>;

/// What one frame draws (shared with the paint callback).
pub struct FrameData {
    pub globals: Globals,
    /// The instances (opaque first, then the glowing ones) and how many
    /// are opaque; `version` changes when they do.
    pub instances: Arc<Vec<Instance>>,
    pub opaque: u32,
    pub version: u64,
    pub guard: bool,
    pub dt: f32,
    /// Smooth edges: the scene drawn with four samples a pixel (where the
    /// GPU can).
    pub msaa: bool,
    /// The camera's jumps (teleports), counted: at a new one the veil's
    /// ground is set to black - what the guard softens fades through black,
    /// never towards a ghost of the view before. A count, as
    /// [`Overlay::fade_id`] is.
    pub cut: u64,
    /// The view moves (a flight, a turn, a zoom, a jump): the flash guard
    /// counts only what changes at the same moment then ([`crate::flash`]).
    pub moving: bool,
    /// What egui draws is being scrolled or dragged by hand
    /// ([`FlashGuard::scrolling`]).
    pub scrolling: bool,
    /// The bloom passes (false: skipped - the benchmark's `--no-bloom`).
    pub bloom: bool,
    /// The sky and its rain (false: skipped - the benchmark's `--no-sky`).
    pub sky: bool,
    /// What egui draws this frame (empty: nothing laid over - the
    /// benchmark, a window without one).
    pub overlay: OverlaySlot,
    /// The city's place in the frame the callback covers (points; None:
    /// all of it). The frame is the whole window: the guard measures and
    /// veils all of it, the city and everything egui draws.
    pub city: Option<egui::Rect>,
    /// The guard's measure of a frame read back exactly a frame later,
    /// waiting for the GPU (tests: the veil does not follow the machine's
    /// load - review 10); false: as soon as it is there, never waiting.
    pub guard_sync: bool,
}

/// What the renderer tells the window (the flash guard's state, the GPU).
#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub veil: bool,
    pub engaged: u64,
    pub adapter: String,
    pub software: bool,
    pub instances: u32,
    pub size: (u32, u32),
    /// Samples a pixel the scene was drawn with.
    pub samples: u32,
}

const SCENE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const FINAL: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// The guard's grid: 8 bits each (luminance, saturated red / 320) - a
/// format every backend can render to and copy.
const LUMA: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const BLOOM_LEVELS: usize = 4;
/// A luminance row padded to wgpu's copy alignment.
const LUMA_ROW: u32 = ((MAX_W as u32 * 4).div_ceil(256)) * 256;
const STAGING: usize = 3;

const FREE: u8 = 0;
const COPIED: u8 = 1;
const MAPPING: u8 = 2;
const MAPPED: u8 = 3;

struct Staging {
    buffer: wgpu::Buffer,
    state: Arc<AtomicU8>,
    /// The time between the frames it measured and the one before.
    dt: f32,
    /// The view moved in any of them.
    moving: bool,
    scrolling: bool,
    /// The grid it measured.
    grid: Grid,
}

struct Targets {
    /// The city's picture (the scene, its bloom) and the whole frame's
    /// (the slow average, the guard's grid and veil, egui's drawing).
    size: (u32, u32),
    frame: (u32, u32),
    samples: u32,
    /// The scene with four samples a pixel, resolved into `scene`.
    scene_ms: Option<wgpu::TextureView>,
    scene: wgpu::TextureView,
    depth: wgpu::TextureView,
    bloom: Vec<wgpu::TextureView>,
    /// The picture's slow average, at half the size (two: read one, write
    /// the other).
    history: [wgpu::TextureView; 2],
    current: usize,
    luma: wgpu::Texture,
    luma_view: wgpu::TextureView,
    /// What egui draws ([`Overlay`]), what it was when a cross-fade began
    /// (the frame's size, premultiplied, sRGB-encoded), and a picture to
    /// mix the two into when a new cross-fade begins during one.
    overlay: [wgpu::Texture; 3],
    overlay_view: [wgpu::TextureView; 3],
    bright_bg: wgpu::BindGroup,
    down_bg: Vec<wgpu::BindGroup>,
    up_bg: Vec<wgpu::BindGroup>,
    /// The frame as shown before the veil (the city, egui's drawing over
    /// it), blended with the last by the frame's share of a sixtieth of a
    /// second, and its pass's textures.
    persist: [wgpu::TextureView; 2],
    persist_bg: [wgpu::BindGroup; 2],
    final_bg: [wgpu::BindGroup; 2],
    history_bg: [wgpu::BindGroup; 2],
    luma_bg: [wgpu::BindGroup; 2],
}

pub struct Renderer {
    globals: wgpu::Buffer,
    globals_bg: wgpu::BindGroup,
    tex_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    /// What the scene's pipelines are made of, and the pipelines made so
    /// far - a set for each design drawn alone and each change from one to
    /// another ([`SceneKit`]), made when first needed.
    scene: SceneKit,
    scenes: Vec<((u32, u32), ScenePipes)>,
    bright: wgpu::RenderPipeline,
    down: wgpu::RenderPipeline,
    up: wgpu::RenderPipeline,
    /// The picture shown, drawn straight into the window's frame.
    final_pipe: wgpu::RenderPipeline,
    /// The cross-fade under way, mixed into one picture.
    overlay_mix: wgpu::RenderPipeline,
    /// The frame as shown, as a 60 Hz display shows it.
    persist: wgpu::RenderPipeline,
    history: wgpu::RenderPipeline,
    luma: wgpu::RenderPipeline,
    instances: wgpu::Buffer,
    capacity: u64,
    version: u64,
    count: u32,
    opaque: u32,
    targets: Option<Targets>,
    veil: wgpu::Texture,
    veil_view: wgpu::TextureView,
    dummy: wgpu::TextureView,
    staging: Vec<Staging>,
    frame: u64,
    guard: FlashGuard,
    pending_dt: f32,
    pending_moving: bool,
    pending_scrolling: bool,
    /// The jumps ([`FrameData::cut`]) and the cross-fade
    /// ([`Overlay::fade_id`]) of the last frame painted, and how far that
    /// cross-fade was as shown.
    cuts_seen: u64,
    fade_id: u64,
    fade_shown: f32,
    /// The overlay's pictures were just made: nothing in them to fade from.
    overlay_fresh: bool,
    linear_target: bool,
    /// egui's renderer of its own for the [`Overlay`] (made at the first),
    /// and the textures lent to it: egui's id, the texture, its id here.
    overlay_egui: Option<egui_wgpu::Renderer>,
    overlay_textures: Vec<(egui::TextureId, wgpu::Texture, egui::TextureId)>,
    /// Whether the last frame laid an overlay over the picture.
    overlay_on: bool,
    /// The veil's texture was made anew (a resize): the guard's veil is
    /// written into it before the next frame.
    veil_fresh: bool,
    /// The frame's pictures were just made (nothing shown in them yet).
    fresh: bool,
    /// An eye of VR (src/render/xr.rs): no 60 Hz blend (a headset shows
    /// every frame at its own rate), no guard of its own (the eyes' guard
    /// measures and veils - src/vr/guard.rs), the panels laid over.
    xr: bool,
    pub stats: Arc<Mutex<Stats>>,
}

fn texture(
    device: &wgpu::Device,
    label: &str,
    size: (u32, u32),
    format: wgpu::TextureFormat,
    extra: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size.0.max(1),
            height: size.1.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::RENDER_ATTACHMENT
            | extra,
        view_formats: &[],
    })
}

fn color(
    v: &wgpu::TextureView,
    load: wgpu::LoadOp<wgpu::Color>,
) -> Option<wgpu::RenderPassColorAttachment<'_>> {
    Some(wgpu::RenderPassColorAttachment {
        view: v,
        depth_slice: None,
        resolve_target: None,
        ops: wgpu::Operations {
            load,
            store: wgpu::StoreOp::Store,
        },
    })
}

/// Whether the adapter draws the scene's formats with four samples a
/// pixel.
pub fn msaa_supported(adapter: &wgpu::Adapter) -> bool {
    [SCENE, DEPTH].iter().all(|f| {
        adapter
            .get_texture_format_features(*f)
            .flags
            .sample_count_supported(4)
    })
}

/// A sampler as egui's renderer makes one for `o`.
fn sampler_for(o: egui::TextureOptions) -> wgpu::SamplerDescriptor<'static> {
    let filter = |f| match f {
        egui::TextureFilter::Nearest => wgpu::FilterMode::Nearest,
        egui::TextureFilter::Linear => wgpu::FilterMode::Linear,
    };
    let address = match o.wrap_mode {
        egui::TextureWrapMode::ClampToEdge => wgpu::AddressMode::ClampToEdge,
        egui::TextureWrapMode::Repeat => wgpu::AddressMode::Repeat,
        egui::TextureWrapMode::MirroredRepeat => wgpu::AddressMode::MirrorRepeat,
    };
    wgpu::SamplerDescriptor {
        label: Some("afm overlay sampler"),
        mag_filter: filter(o.magnification),
        min_filter: filter(o.minification),
        address_mode_u: address,
        address_mode_v: address,
        ..Default::default()
    }
}

/// The veil's texture: a cell a texel.
fn veil_texture(device: &wgpu::Device, grid: Grid) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("afm veil"),
        size: wgpu::Extent3d {
            width: grid.w as u32,
            height: grid.h as u32,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

fn view(t: &wgpu::Texture) -> wgpu::TextureView {
    t.create_view(&wgpu::TextureViewDescriptor::default())
}

/// The scene's pipelines for one design, or one change of design: the
/// sky, the sea, the boxes and the glowing ones, and the same with four
/// samples a pixel (None: the GPU cannot).
struct ScenePipes {
    sky: wgpu::RenderPipeline,
    sea: wgpu::RenderPipeline,
    boxes: wgpu::RenderPipeline,
    glow: wgpu::RenderPipeline,
    ms: Option<[wgpu::RenderPipeline; 4]>,
}

/// What the scene's pipelines are made from. city.wgsl's designs are
/// pipeline-overridable constants (`DESIGN_FROM`, `DESIGN_TO`): a design
/// drawn alone is compiled with its own code alone - a GPU (and a software
/// renderer above all) runs no other design's branches - and a change
/// of design with both.
struct SceneKit {
    layout: wgpu::PipelineLayout,
    module: wgpu::ShaderModule,
    msaa_ok: bool,
}

/// Which pipelines a frame's globals ask for: (from, to) while a change of
/// design runs, (to, to) else.
fn design_key(g: &Globals) -> (u32, u32) {
    let to = g.design[1].max(0.0) as u32;
    let from = g.design[0].max(0.0) as u32;
    if g.design[2] < 0.999 {
        (from, to)
    } else {
        (to, to)
    }
}

impl SceneKit {
    fn build(&self, device: &wgpu::Device, design: (u32, u32)) -> ScenePipes {
        use wgpu::CompareFunction as C;
        let constants = [
            ("DESIGN_FROM", design.0 as f64),
            ("DESIGN_TO", design.1 as f64),
        ];
        let inst_attrs =
            wgpu::vertex_attr_array![0 => Float32x3, 1 => Uint32, 2 => Float32x3, 3 => Uint32];
        let inst_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Instance>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &inst_attrs,
        };
        let depth = |write: bool, compare: wgpu::CompareFunction| {
            Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(write),
                depth_compare: Some(compare),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            })
        };
        let additive = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent::REPLACE,
        };
        let pipeline = |label: &str,
                        vs: &str,
                        fs: &str,
                        blend: Option<wgpu::BlendState>,
                        depth_stencil: Option<wgpu::DepthStencilState>,
                        instanced: bool,
                        cull: Option<wgpu::Face>,
                        samples: u32| {
            let buffers = [Some(inst_layout.clone())];
            let options = wgpu::PipelineCompilationOptions {
                constants: &constants,
                ..Default::default()
            };
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&self.layout),
                vertex: wgpu::VertexState {
                    module: &self.module,
                    entry_point: Some(vs),
                    compilation_options: options.clone(),
                    buffers: if instanced { &buffers } else { &[] },
                },
                primitive: wgpu::PrimitiveState {
                    cull_mode: cull,
                    ..Default::default()
                },
                depth_stencil,
                multisample: wgpu::MultisampleState {
                    count: samples,
                    ..Default::default()
                },
                fragment: Some(wgpu::FragmentState {
                    module: &self.module,
                    entry_point: Some(fs),
                    compilation_options: options,
                    targets: &[Some(wgpu::ColorTargetState {
                        format: SCENE,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let set = |samples: u32| {
            let x = if samples > 1 { " 4x" } else { "" };
            [
                pipeline(
                    &format!("afm sky{x}"),
                    "vs_full",
                    "fs_sky",
                    None,
                    depth(false, C::GreaterEqual),
                    false,
                    None,
                    samples,
                ),
                pipeline(
                    &format!("afm sea{x}"),
                    "vs_full",
                    "fs_sea",
                    None,
                    depth(true, C::Greater),
                    false,
                    None,
                    samples,
                ),
                pipeline(
                    &format!("afm boxes{x}"),
                    "vs_box",
                    "fs_box",
                    None,
                    depth(true, C::Greater),
                    true,
                    Some(wgpu::Face::Back),
                    samples,
                ),
                pipeline(
                    &format!("afm glow{x}"),
                    "vs_box",
                    "fs_box",
                    Some(additive),
                    depth(false, C::Greater),
                    true,
                    None,
                    samples,
                ),
            ]
        };
        let [sky, sea, boxes, glow] = set(1);
        ScenePipes {
            sky,
            sea,
            boxes,
            glow,
            ms: self.msaa_ok.then(|| set(4)),
        }
    }
}

impl Renderer {
    /// Sets the renderer up in egui's wgpu renderer (once, as the window
    /// is made); `stats` is what it reports back.
    pub fn install(rs: &egui_wgpu::RenderState) -> Arc<Mutex<Stats>> {
        let msaa_ok = msaa_supported(&rs.adapter);
        let r = Renderer::new(&rs.device, rs.target_format, msaa_ok);
        let info = rs.adapter.get_info();
        if let Ok(mut s) = r.stats.lock() {
            s.adapter = crate::gpu::describe(&info);
            s.software = crate::gpu::is_software(&info.name, info.device_type);
        }
        let stats = r.stats.clone();
        rs.renderer.write().callback_resources.insert(r);
        stats
    }

    pub fn new(device: &wgpu::Device, target: wgpu::TextureFormat, msaa_ok: bool) -> Renderer {
        let city = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("afm city"),
            source: wgpu::ShaderSource::Wgsl(include_str!("city.wgsl").into()),
        });
        let post = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("afm post"),
            source: wgpu::ShaderSource::Wgsl(include_str!("post.wgsl").into()),
        });
        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("afm globals"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let tex_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let tex_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("afm textures"),
            entries: &[
                tex_entry(0),
                tex_entry(1),
                tex_entry(2),
                tex_entry(3),
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
                    count: None,
                },
                tex_entry(5),
                tex_entry(6),
                tex_entry(7),
            ],
        });
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("afm globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let globals_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("afm globals"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            }],
        });
        // (no filtering: some adapters cannot filter half floats - the
        // shaders take their taps themselves)
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("afm sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let scene_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("afm scene"),
            bind_group_layouts: &[Some(&globals_layout)],
            immediate_size: 0,
        });
        let post_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("afm post"),
            bind_group_layouts: &[Some(&globals_layout), Some(&tex_layout)],
            immediate_size: 0,
        });
        let additive = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent::REPLACE,
        };
        #[allow(clippy::too_many_arguments)]
        let pipeline = |label: &str,
                        layout: &wgpu::PipelineLayout,
                        module: &wgpu::ShaderModule,
                        vs: &str,
                        fs: &str,
                        format: wgpu::TextureFormat,
                        blend: Option<wgpu::BlendState>,
                        depth_stencil: Option<wgpu::DepthStencilState>,
                        buffers: &[Option<wgpu::VertexBufferLayout>],
                        cull: Option<wgpu::Face>,
                        samples: u32| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers,
                },
                primitive: wgpu::PrimitiveState {
                    cull_mode: cull,
                    ..Default::default()
                },
                depth_stencil,
                multisample: wgpu::MultisampleState {
                    count: samples,
                    ..Default::default()
                },
                fragment: Some(wgpu::FragmentState {
                    module,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let scene = SceneKit {
            layout: scene_layout,
            module: city,
            msaa_ok,
        };
        let first = scene.build(device, (0, 0));
        let bright = pipeline(
            "afm bright",
            &post_layout,
            &post,
            "vs_full",
            "fs_bright",
            SCENE,
            None,
            None,
            &[],
            None,
            1,
        );
        let down = pipeline(
            "afm down",
            &post_layout,
            &post,
            "vs_full",
            "fs_down",
            SCENE,
            None,
            None,
            &[],
            None,
            1,
        );
        let up = pipeline(
            "afm up",
            &post_layout,
            &post,
            "vs_full",
            "fs_up",
            SCENE,
            Some(additive),
            None,
            &[],
            None,
            1,
        );
        let final_pipe = pipeline(
            "afm final",
            &post_layout,
            &post,
            "vs_full",
            "fs_final",
            target,
            None,
            None,
            &[],
            None,
            1,
        );
        let persist = pipeline(
            "afm frame shown",
            &post_layout,
            &post,
            "vs_full",
            "fs_frame",
            SCENE,
            None,
            None,
            &[],
            None,
            1,
        );
        let overlay_mix = pipeline(
            "afm overlay mix",
            &post_layout,
            &post,
            "vs_full",
            "fs_overlay_mix",
            FINAL,
            None,
            None,
            &[],
            None,
            1,
        );
        let history = pipeline(
            "afm history",
            &post_layout,
            &post,
            "vs_full",
            "fs_history",
            FINAL,
            None,
            None,
            &[],
            None,
            1,
        );
        let luma = pipeline(
            "afm luma",
            &post_layout,
            &post,
            "vs_full",
            "fs_luma",
            LUMA,
            None,
            None,
            &[],
            None,
            1,
        );
        let capacity = 4096u64;
        let instances = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("afm instances"),
            size: capacity * std::mem::size_of::<Instance>() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let veil = veil_texture(device, Grid::default());
        let veil_view = view(&veil);
        let dummy = view(&texture(
            device,
            "afm dummy",
            (1, 1),
            FINAL,
            wgpu::TextureUsages::empty(),
        ));
        let staging = (0..STAGING)
            .map(|_| Staging {
                buffer: device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("afm luma readback"),
                    size: (LUMA_ROW * MAX_H as u32) as u64,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                }),
                state: Arc::new(AtomicU8::new(FREE)),
                dt: 0.0,
                moving: false,
                scrolling: false,
                grid: Grid::default(),
            })
            .collect();
        Renderer {
            globals,
            globals_bg,
            tex_layout,
            sampler,
            scene,
            scenes: vec![((0, 0), first)],
            bright,
            down,
            up,
            final_pipe,
            overlay_mix,
            persist,
            history,
            luma,
            instances,
            capacity,
            version: u64::MAX,
            count: 0,
            opaque: 0,
            targets: None,
            veil,
            veil_view,
            dummy,
            staging,
            frame: 0,
            guard: FlashGuard::new(),
            pending_dt: 0.0,
            pending_moving: false,
            pending_scrolling: false,
            cuts_seen: 0,
            fade_id: 0,
            fade_shown: 1.0,
            overlay_fresh: true,
            linear_target: target.is_srgb(),
            overlay_egui: None,
            overlay_textures: Vec::new(),
            overlay_on: false,
            veil_fresh: false,
            fresh: true,
            xr: false,
            stats: Arc::new(Mutex::new(Stats::default())),
        }
    }

    /// A pass's textures (the overlay's two always last: the dummy where
    /// the pass does not read them).
    fn group(&self, device: &wgpu::Device, views: [&wgpu::TextureView; 4]) -> wgpu::BindGroup {
        self.group_over(device, views, [&self.dummy, &self.dummy])
    }

    fn group_over(
        &self,
        device: &wgpu::Device,
        views: [&wgpu::TextureView; 4],
        over: [&wgpu::TextureView; 2],
    ) -> wgpu::BindGroup {
        self.group_all(device, views, over, &self.dummy)
    }

    /// A pass's textures, the frame shown before (`last`, binding 7)
    /// included.
    fn group_all(
        &self,
        device: &wgpu::Device,
        views: [&wgpu::TextureView; 4],
        over: [&wgpu::TextureView; 2],
        last: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("afm post textures"),
            layout: &self.tex_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(views[0]),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(views[1]),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(views[2]),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(views[3]),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::TextureView(over[0]),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: wgpu::BindingResource::TextureView(over[1]),
                },
                wgpu::BindGroupEntry {
                    binding: 7,
                    resource: wgpu::BindingResource::TextureView(last),
                },
            ],
        })
    }

    fn ensure_targets(
        &mut self,
        device: &wgpu::Device,
        size: (u32, u32),
        frame: (u32, u32),
        samples: u32,
    ) {
        if self
            .targets
            .as_ref()
            .is_some_and(|t| t.size == size && t.frame == frame && t.samples == samples)
        {
            return;
        }
        let scene_ms = (samples > 1).then(|| {
            view(&device.create_texture(&wgpu::TextureDescriptor {
                label: Some("afm scene 4x"),
                size: wgpu::Extent3d {
                    width: size.0.max(1),
                    height: size.1.max(1),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: samples,
                dimension: wgpu::TextureDimension::D2,
                format: SCENE,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            }))
        });
        let scene_t = texture(
            device,
            "afm scene",
            size,
            SCENE,
            wgpu::TextureUsages::empty(),
        );
        let depth_t = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("afm depth"),
            size: wgpu::Extent3d {
                width: size.0.max(1),
                height: size.1.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let mut bloom = Vec::new();
        let mut s = size;
        for _ in 0..BLOOM_LEVELS {
            s = ((s.0 / 2).max(1), (s.1 / 2).max(1));
            bloom.push(view(&texture(
                device,
                "afm bloom",
                s,
                SCENE,
                wgpu::TextureUsages::empty(),
            )));
        }
        let half = ((frame.0 / 2).max(1), (frame.1 / 2).max(1));
        let history = [
            view(&texture(
                device,
                "afm history",
                half,
                FINAL,
                wgpu::TextureUsages::empty(),
            )),
            view(&texture(
                device,
                "afm history",
                half,
                FINAL,
                wgpu::TextureUsages::empty(),
            )),
        ];
        // (the guard's grid: cells of 16 pixels - another picture size,
        // another grid: the guard carried over to it, its veil written at
        // once - review 11: begun anew, a resize dropped the veil and what
        // the guard had seen, and a strobe being veiled showed)
        let grid = crate::flash::grid_for(frame.0, frame.1);
        if self.guard.grid != grid {
            self.guard = self.guard.regrid(grid);
            self.veil = veil_texture(device, grid);
            self.veil_view = view(&self.veil);
            self.veil_fresh = true;
        }
        let luma = texture(
            device,
            "afm luma",
            (grid.w as u32, grid.h as u32),
            LUMA,
            wgpu::TextureUsages::COPY_SRC,
        );
        let scene = view(&scene_t);
        let overlay = [0, 1, 2].map(|_| {
            texture(
                device,
                "afm overlay",
                frame,
                FINAL,
                wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST,
            )
        });
        let overlay_view = [view(&overlay[0]), view(&overlay[1]), view(&overlay[2])];
        let ov = [&overlay_view[0], &overlay_view[1]];
        let d = &self.dummy;
        let bright_bg = self.group(device, [&scene, d, d, d]);
        let down_bg = (0..BLOOM_LEVELS - 1)
            .map(|i| self.group(device, [&bloom[i], d, d, d]))
            .collect();
        let up_bg = (1..BLOOM_LEVELS)
            .map(|i| self.group(device, [&bloom[i], d, d, d]))
            .collect();
        // the frame as shown before the veil, as a 60 Hz display shows it
        // (two: read the last, write this frame's; the frame's size)
        let persist = [0, 1].map(|_| {
            view(&texture(
                device,
                "afm frame shown",
                frame,
                SCENE,
                wgpu::TextureUsages::empty(),
            ))
        });
        let persist_bg = [
            self.group_all(
                device,
                [&scene, &bloom[0], &history[0], &self.veil_view],
                ov,
                &persist[0],
            ),
            self.group_all(
                device,
                [&scene, &bloom[0], &history[1], &self.veil_view],
                ov,
                &persist[1],
            ),
        ];
        // (the passes after read the frame as shown: frame `i` writes
        // persist[1 - i] - see prepare_frame)
        let final_bg = [
            self.group_over(device, [&persist[1], d, &history[0], &self.veil_view], ov),
            self.group_over(device, [&persist[0], d, &history[1], &self.veil_view], ov),
        ];
        let history_bg = [
            self.group_over(device, [&persist[1], d, &history[0], &self.veil_view], ov),
            self.group_over(device, [&persist[0], d, &history[1], &self.veil_view], ov),
        ];
        // (the picture before the veil: the city as shown, egui's drawing
        // over it)
        // (and the frame shown before it, binding 7: the guard measures the
        // frame before the 60 Hz blend - see fs_luma)
        let luma_bg = [
            self.group_all(device, [&persist[1], d, &history[0], d], ov, &persist[0]),
            self.group_all(device, [&persist[0], d, &history[1], d], ov, &persist[1]),
        ];
        self.fresh = true;
        self.overlay_fresh = true;
        self.targets = Some(Targets {
            size,
            frame,
            samples,
            scene_ms,
            scene,
            depth: view(&depth_t),
            bloom,
            history,
            persist,
            persist_bg,
            current: 0,
            luma_view: view(&luma),
            luma,
            overlay,
            overlay_view,
            bright_bg,
            down_bg,
            up_bg,
            final_bg,
            history_bg,
            luma_bg,
        });
    }

    /// Reads back what the GPU measured, feeds the guard, uploads its veil.
    fn read_guard(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, sync: bool) {
        // (sync: the last frame's copy mapped and read now, waiting for it
        // - a measure exactly a frame late, whatever the machine's load)
        for _ in 0..1 + sync as usize {
            let _ = device.poll(if sync {
                wgpu::PollType::wait_indefinitely()
            } else {
                wgpu::PollType::Poll
            });
            self.read_guard_once(queue);
        }
    }

    /// The guard's veil into its texture.
    fn write_veil(&self, queue: &wgpu::Queue) {
        let (gw, gh) = (self.guard.grid.w, self.guard.grid.h);
        let bytes = self.guard.veil_bytes();
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.veil,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(gw as u32),
                rows_per_image: Some(gh as u32),
            },
            wgpu::Extent3d {
                width: gw as u32,
                height: gh as u32,
                depth_or_array_layers: 1,
            },
        );
    }

    fn read_guard_once(&mut self, queue: &wgpu::Queue) {
        for k in 0..self.staging.len() {
            let st = &self.staging[k];
            match st.state.load(Ordering::Acquire) {
                COPIED => {
                    st.state.store(MAPPING, Ordering::Release);
                    let flag = st.state.clone();
                    st.buffer.map_async(wgpu::MapMode::Read, .., move |r| {
                        flag.store(if r.is_ok() { MAPPED } else { FREE }, Ordering::Release);
                    });
                }
                MAPPED => {
                    let grid = st.grid;
                    let (gw, gh) = (grid.w, grid.h);
                    let (mut lum, mut red) = (vec![0f32; gw * gh], vec![0f32; gw * gh]);
                    let (mut top, mut bottom, mut cover) = (
                        vec![0f32; gw * gh],
                        vec![0f32; gw * gh],
                        vec![0f32; gw * gh],
                    );
                    if let Ok(data) = st.buffer.get_mapped_range(..) {
                        for y in 0..gh {
                            for x in 0..gw {
                                let o = y * LUMA_ROW as usize + x * 4;
                                lum[y * gw + x] = data[o] as f32 / 255.0;
                                red[y * gw + x] = data[o + 1] as f32 / 255.0 * 320.0;
                                // (the top half; the bottom one: twice the
                                // mean less it - the city's: the mean)
                                let (m, t) = (data[o], data[o + 2]);
                                top[y * gw + x] = t as f32 / 255.0;
                                bottom[y * gw + x] = if t == m {
                                    m as f32 / 255.0
                                } else {
                                    ((2.0 * m as f32 - t as f32) / 255.0).clamp(0.0, 1.0)
                                };
                                cover[y * gw + x] = data[o + 3] as f32 / 255.0;
                            }
                        }
                    }
                    st.buffer.unmap();
                    st.state.store(FREE, Ordering::Release);
                    // (measured on another grid than the guard's now - a
                    // picture of the size before a resize: taken onto the
                    // guard's grid, never left out)
                    let to = self.guard.grid;
                    let [lum, red, top, bottom, cover] = [lum, red, top, bottom, cover]
                        .map(|v| crate::flash::resample(&v, grid, to));
                    let dt = st.dt;
                    self.guard.moving = st.moving;
                    self.guard.scrolling = st.scrolling;
                    let over = crate::flash::Over {
                        top: &top,
                        bottom: &bottom,
                        cover: &cover,
                    };
                    self.guard.update_over(&lum, &red, Some(over), dt);
                    self.write_veil(queue);
                    if let Ok(mut s) = self.stats.lock() {
                        s.veil = self.guard.active();
                        s.engaged = self.guard.engaged;
                    }
                }
                _ => {}
            }
        }
    }

    fn prepare_frame(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        f: &FrameData,
        frame: (u32, u32),
        city: (u32, u32, u32, u32),
    ) {
        let samples = if f.msaa && self.scene.msaa_ok { 4 } else { 1 };
        let size = (city.2.max(1), city.3.max(1));
        self.ensure_targets(device, size, frame, samples);
        // (VR: the eyes' guard puts the veil - xr_set_veil, before this -
        // and the renderer's own guard is not used)
        if std::mem::take(&mut self.veil_fresh) && !self.xr {
            self.write_veil(queue);
        }
        self.frame += 1;
        if f.guard && !self.xr {
            self.read_guard(device, queue, f.guard_sync);
        }
        let mut g = f.globals;
        g.viewport = [
            size.0 as f32,
            size.1 as f32,
            1.0 / size.0.max(1) as f32,
            1.0 / size.1.max(1) as f32,
        ];
        g.params[0] = if self.linear_target { 1.0 } else { 0.0 };
        g.params[2] = if f.guard { 1.0 } else { 0.0 };
        // the slow average
        // (a third of a second: the veil's ground holds a flicker of a few
        // a second still)
        g.params[3] = 1.0 - (-f.dt.max(0.001) / 0.3).exp();
        let cut = std::mem::replace(&mut self.cuts_seen, f.cut) != f.cut;
        if cut {
            // (after a cut the ground is the new view at once: a veil
            // never shows the place left, nor black for long)
            g.params[3] = 1.0;
        }
        // (the city as a 60 Hz display shows it: this frame by its share of
        // a sixtieth of a second - all of it at 60 Hz or slower, after a
        // cut, and in vivid motion)
        let vivid = g.lens[3] > 0.5;
        // (a frame just made: nothing shown before it - as a cut)
        let fresh = std::mem::take(&mut self.fresh);
        if fresh {
            g.params[3] = 1.0;
        }
        let share = if cut || vivid || fresh || self.xr {
            1.0
        } else {
            (f.dt * 60.0).clamp(0.05, 1.0)
        };
        // what egui draws over the city, into its own picture (laid over
        // the scene by the passes after: measured, averaged, veiled)
        let overlay = f.overlay.lock().ok().and_then(|mut o| o.take());
        let (fw, fh) = (frame.0.max(1) as f32, frame.1.max(1) as f32);
        g.overlay = [0.0, 1.0, fw, fh];
        g.fade = [1.0, share, 0.0, 0.0];
        g.frame = [
            city.0 as f32 / fw,
            city.1 as f32 / fh,
            size.0 as f32 / fw,
            size.1 as f32 / fh,
        ];
        if let Some(o) = overlay {
            g.overlay = [1.0, o.fade.clamp(0.0, 1.0), fw, fh];
            g.fade[0] = self.fade_shown;
            self.draw_overlay(device, queue, encoder, o, frame);
            self.overlay_on = true;
        } else if self.xr {
            // (VR: the panels, the pointer and the comfort vignette, drawn
            // into the overlay before this - src/render/xr.rs)
            g.overlay = [1.0, 1.0, fw, fh];
            self.overlay_on = true;
        } else {
            self.overlay_on = false;
        }
        queue.write_buffer(&self.globals, 0, bytemuck::bytes_of(&g));
        if f.version != self.version {
            let n = f.instances.len() as u64;
            if n > self.capacity {
                self.capacity = n.next_power_of_two();
                self.instances = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("afm instances"),
                    size: self.capacity * std::mem::size_of::<Instance>() as u64,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
            }
            if n > 0 {
                queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(&f.instances));
            }
            self.count = n as u32;
            self.opaque = f.opaque.min(n as u32);
            self.version = f.version;
        }
        // the design's pipelines (made the first time it is drawn)
        let design = design_key(&f.globals);
        if !self.scenes.iter().any(|(k, _)| *k == design) {
            let pipes = self.scene.build(device, design);
            self.scenes.push((design, pipes));
        }
        let Some(t) = self.targets.as_mut() else {
            return;
        };
        if cut {
            for h in &t.history {
                let _ = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("afm history cleared (a cut)"),
                    color_attachments: &[color(h, wgpu::LoadOp::Clear(wgpu::Color::BLACK))],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
            }
        }
        let cur = t.current;
        // the scene
        {
            let attachment = match &t.scene_ms {
                // (four samples a pixel, resolved into the scene the
                // post passes read)
                Some(ms) => Some(wgpu::RenderPassColorAttachment {
                    view: ms,
                    depth_slice: None,
                    resolve_target: Some(&t.scene),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Discard,
                    },
                }),
                None => color(&t.scene, wgpu::LoadOp::Clear(wgpu::Color::BLACK)),
            };
            let pipes = &self
                .scenes
                .iter()
                .find(|(k, _)| *k == design)
                .expect("made above")
                .1;
            let [sky, sea, boxes, glow] = match (&t.scene_ms, &pipes.ms) {
                (Some(_), Some([a, b, c, d])) => [a, b, c, d],
                _ => [&pipes.sky, &pipes.sea, &pipes.boxes, &pipes.glow],
            };
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("afm scene"),
                color_attachments: &[attachment],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &t.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, &self.globals_bg, &[]);
            pass.set_pipeline(sea);
            pass.draw(0..3, 0..1);
            if self.count > 0 && self.opaque > 0 {
                pass.set_vertex_buffer(0, self.instances.slice(..));
                pass.set_pipeline(boxes);
                pass.draw(0..30, 0..self.opaque);
            }
            // (the sky - its rain the costliest shading of all - only where
            // nothing stands: drawn after the city at the far plane, the
            // depth test turns away every pixel a building or the sea took
            // before it is shaded)
            if f.sky {
                pass.set_pipeline(sky);
                pass.draw(0..3, 0..1);
            }
            if self.count > self.opaque {
                pass.set_vertex_buffer(0, self.instances.slice(..));
                pass.set_pipeline(glow);
                pass.draw(0..30, self.opaque..self.count);
            }
        }
        let post = |encoder: &mut wgpu::CommandEncoder,
                    label: &str,
                    target: &wgpu::TextureView,
                    pipe: &wgpu::RenderPipeline,
                    bg: &wgpu::BindGroup,
                    load: bool| {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(label),
                color_attachments: &[color(
                    target,
                    if load {
                        wgpu::LoadOp::Load
                    } else {
                        wgpu::LoadOp::Clear(wgpu::Color::BLACK)
                    },
                )],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, &self.globals_bg, &[]);
            pass.set_bind_group(1, bg, &[]);
            pass.set_pipeline(pipe);
            pass.draw(0..3, 0..1);
        };
        if f.bloom {
            post(
                encoder,
                "afm bright",
                &t.bloom[0],
                &self.bright,
                &t.bright_bg,
                false,
            );
            for i in 0..BLOOM_LEVELS - 1 {
                post(
                    encoder,
                    "afm down",
                    &t.bloom[i + 1],
                    &self.down,
                    &t.down_bg[i],
                    false,
                );
            }
            for i in (0..BLOOM_LEVELS - 1).rev() {
                post(encoder, "afm up", &t.bloom[i], &self.up, &t.up_bg[i], true);
            }
        }
        // the frame as shown, as a 60 Hz display shows it at any refresh
        // rate: fine detail swept past by a zoom, text scrolled at 240
        // frames a second flicker no faster than at 60 (review 9: C 11,
        // unveiled)
        post(
            encoder,
            "afm frame shown",
            &t.persist[1 - cur],
            &self.persist,
            &t.persist_bg[cur],
            false,
        );
        post(
            encoder,
            "afm history",
            &t.history[1 - cur],
            &self.history,
            &t.history_bg[cur],
            false,
        );
        t.current = 1 - cur;
        if f.guard && !self.xr {
            self.pending_dt += f.dt;
            self.pending_moving |= f.moving || cut;
            self.pending_scrolling |= f.scrolling;
            post(
                encoder,
                "afm luma",
                &t.luma_view,
                &self.luma,
                &t.luma_bg[cur],
                false,
            );
            if let Some(st) = self
                .staging
                .iter_mut()
                .find(|s| s.state.load(Ordering::Acquire) == FREE)
            {
                encoder.copy_texture_to_buffer(
                    wgpu::TexelCopyTextureInfo {
                        texture: &t.luma,
                        mip_level: 0,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    wgpu::TexelCopyBufferInfo {
                        buffer: &st.buffer,
                        layout: wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(LUMA_ROW),
                            rows_per_image: Some(self.guard.grid.h as u32),
                        },
                    },
                    wgpu::Extent3d {
                        width: self.guard.grid.w as u32,
                        height: self.guard.grid.h as u32,
                        depth_or_array_layers: 1,
                    },
                );
                st.grid = self.guard.grid;
                st.dt = self.pending_dt;
                st.moving = self.pending_moving;
                st.scrolling = self.pending_scrolling;
                self.pending_scrolling = false;
                self.pending_dt = 0.0;
                self.pending_moving = false;
                st.state.store(COPIED, Ordering::Release);
            }
        }
        if let Ok(mut s) = self.stats.lock() {
            s.instances = self.count;
            s.size = size;
            s.samples = samples;
        }
    }
}

impl Renderer {
    /// Draws a frame's [`Overlay`] into its picture, with egui's renderer
    /// of its own (the textures lent by egui's: bound again only when they
    /// change).
    fn draw_overlay(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        o: Overlay,
        size: (u32, u32),
    ) {
        let Some(t) = self.targets.as_ref() else {
            return;
        };
        if o.fade_id != self.fade_id && !self.overlay_fresh {
            // (what was shown is what the new content fades in over: the
            // last overlay - or, a cross-fade under way, the mix of the two
            // as shown)
            let from = if self.fade_shown < 0.999 {
                {
                    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("afm overlay mix"),
                        color_attachments: &[color(
                            &t.overlay_view[2],
                            wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        )],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                        multiview_mask: None,
                    });
                    pass.set_bind_group(0, &self.globals_bg, &[]);
                    pass.set_bind_group(1, &t.final_bg[0], &[]);
                    pass.set_pipeline(&self.overlay_mix);
                    pass.draw(0..3, 0..1);
                }
                &t.overlay[2]
            } else {
                &t.overlay[0]
            };
            encoder.copy_texture_to_texture(
                from.as_image_copy(),
                t.overlay[1].as_image_copy(),
                t.overlay[0].size(),
            );
        }
        self.fade_id = o.fade_id;
        self.fade_shown = o.fade.clamp(0.0, 1.0);
        if o.keep {
            return;
        }
        let r = self.overlay_egui.get_or_insert_with(|| {
            egui_wgpu::Renderer::new(device, FINAL, egui_wgpu::RendererOptions::default())
        });
        // the textures: egui's ids to the ones here (a texture egui made
        // anew - another atlas, another picture - bound anew; one no
        // longer lent, freed)
        let mut map = Vec::with_capacity(o.textures.len());
        for (id, tex, opts) in &o.textures {
            let tv = tex.create_view(&wgpu::TextureViewDescriptor::default());
            let desc = sampler_for(*opts);
            let ours = match self.overlay_textures.iter_mut().find(|e| e.0 == *id) {
                Some(e) if e.1 == *tex => e.2,
                Some(e) => {
                    r.update_egui_texture_from_wgpu_texture_with_sampler_options(
                        device, &tv, desc, e.2,
                    );
                    e.1 = tex.clone();
                    e.2
                }
                None => {
                    let ours = r.register_native_texture_with_sampler_options(device, &tv, desc);
                    self.overlay_textures.push((*id, tex.clone(), ours));
                    ours
                }
            };
            map.push((*id, ours));
        }
        self.overlay_textures.retain(|e| {
            let used = o.textures.iter().any(|(id, _, _)| *id == e.0);
            if !used {
                r.free_texture(&e.2);
            }
            used
        });
        let mut prims = o.prims;
        for p in &mut prims {
            if let egui::epaint::Primitive::Mesh(m) = &mut p.primitive {
                match map.iter().find(|(id, _)| *id == m.texture_id) {
                    Some((_, ours)) => m.texture_id = *ours,
                    // (a texture not lent: not drawn)
                    None => {
                        m.indices.clear();
                        m.vertices.clear();
                    }
                }
            }
        }
        prims.retain(|p| matches!(p.primitive, egui::epaint::Primitive::Mesh(_)));
        let screen = ScreenDescriptor {
            size_in_pixels: [size.0.max(1), size.1.max(1)],
            pixels_per_point: o.pixels_per_point,
        };
        let _ = r.update_buffers(device, queue, encoder, &prims, &screen);
        let mut pass = encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("afm overlay"),
                color_attachments: &[color(
                    &t.overlay_view[0],
                    wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                )],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            })
            .forget_lifetime();
        r.render(&mut pass, &prims, &screen);
        drop(pass);
        // (new pictures: the same on both sides of a cross-fade - one under
        // way across a resize never fades from an empty picture)
        if std::mem::take(&mut self.overlay_fresh) {
            encoder.copy_texture_to_texture(
                t.overlay[0].as_image_copy(),
                t.overlay[1].as_image_copy(),
                t.overlay[0].size(),
            );
        }
    }

    /// Whether the last frame laid egui's drawing over the picture.
    pub fn overlay_on(&self) -> bool {
        self.overlay_on
    }

    /// The draw calls a frame issues: the sky, the sea, the boxes (one
    /// instanced call for every opaque box, one for the glowing ones), the
    /// bloom chain, the picture, its average, the guard's grid, the copy
    /// into the window.
    pub fn draw_calls(&self, guard: bool) -> u32 {
        let boxes = (self.opaque > 0) as u32 + (self.count > self.opaque) as u32;
        2 + boxes + 1 + 2 * (BLOOM_LEVELS as u32 - 1) + 3 + guard as u32 + 1
    }

    /// The boxes drawn in the last frame.
    pub fn instance_count(&self) -> u32 {
        self.count
    }

    /// A whole frame into `target` (of the format given to [`Renderer::new`]),
    /// as egui's pass would get it: the measurements and headless pictures.
    pub fn bench_frame(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        f: &FrameData,
        size: (u32, u32),
        target: &wgpu::TextureView,
    ) {
        self.prepare_frame(device, queue, encoder, f, size, (0, 0, size.0, size.1));
        let Some(t) = self.targets.as_ref() else {
            return;
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("afm final"),
            color_attachments: &[color(target, wgpu::LoadOp::Clear(wgpu::Color::BLACK))],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        self.draw_final(&mut pass, t);
    }

    /// The picture shown (the warp, the veil, scanlines, vignette), drawn
    /// into `pass` - the window's own frame: no texture of its own, no copy.
    fn draw_final(&self, pass: &mut wgpu::RenderPass<'_>, t: &Targets) {
        // (the slow average as it was before this frame's: the one the
        // history pass read)
        pass.set_bind_group(0, &self.globals_bg, &[]);
        pass.set_bind_group(1, &t.final_bg[1 - t.current], &[]);
        pass.set_pipeline(&self.final_pipe);
        pass.draw(0..3, 0..1);
    }
}

/// The paint callback: the frame's data and where it is drawn.
pub struct Paint {
    pub frame: Arc<FrameData>,
    pub rect: egui::Rect,
}

impl CallbackTrait for Paint {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen: &ScreenDescriptor,
        encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(r) = resources.get_mut::<Renderer>() else {
            return Vec::new();
        };
        let ppp = screen.pixels_per_point;
        let w = ((self.rect.width() * ppp).round() as u32).clamp(1, 8192);
        let h = ((self.rect.height() * ppp).round() as u32).clamp(1, 8192);
        // (the city's place in the frame, in its pixels)
        let city = match self.frame.city {
            Some(c) => {
                let x0 = (((c.min.x - self.rect.min.x) * ppp).round() as u32).min(w - 1);
                let y0 = (((c.min.y - self.rect.min.y) * ppp).round() as u32).min(h - 1);
                let cw = ((c.width() * ppp).round() as u32).clamp(1, w - x0);
                let ch = ((c.height() * ppp).round() as u32).clamp(1, h - y0);
                (x0, y0, cw, ch)
            }
            None => (0, 0, w, h),
        };
        r.prepare_frame(device, queue, encoder, &self.frame, (w, h), city);
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        let Some(r) = resources.get::<Renderer>() else {
            return;
        };
        let Some(t) = r.targets.as_ref() else { return };
        r.draw_final(pass, t);
    }
}

/// The callback for egui's painter.
pub fn callback(rect: egui::Rect, frame: Arc<FrameData>) -> egui::PaintCallback {
    egui_wgpu::Callback::new_paint_callback(rect, Paint { frame, rect })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_far_city_is_raised_gently_never_near() {
        for width in [800.0, 2500.0, 9000.0] {
            let look = far_look(width, 60.0);
            // near: as it is
            assert_eq!(stretch_at(look, 0.0), 1.0);
            assert_eq!(stretch_at(look, 300.0), 1.0);
            // eased in: barely more just past 300 m
            assert!(stretch_at(look, 330.0) < 1.01);
            // growing, never shrinking, never past the most
            let mut last = 1.0;
            for k in 1..200 {
                let s = stretch_at(look, k as f32 * 100.0);
                assert!(s >= last && s <= STRETCH_MAX, "{width} {k}: {s}");
                last = s;
            }
            // a world's width away: its relief about a tenth of its width
            let at_width = stretch_at(look, width);
            let want = (0.12 * width / 60.0).clamp(1.6, STRETCH_MAX);
            assert!((at_width - want).abs() < 0.01, "{width}: {at_width} {want}");
            assert!(stretch_at(look, 1e7) <= STRETCH_MAX);
        }
        // off: nothing raised
        assert_eq!(stretch_at([0.0; 4], 5000.0), 1.0);
    }

    #[test]
    fn fog_never_takes_more_than_three_quarters_of_a_city() {
        const { assert!(FOG_CAP <= 0.75) };
        let look = far_look(2500.0, 80.0);
        assert_eq!(look[3], FOG_CAP);
        // the haze's height follows the roofs, within reason
        assert!((25.0..=200.0).contains(&look[2]));
        assert_eq!(far_look(1000.0, 1.0)[2], 25.0);
        assert_eq!(far_look(1000.0, 1e4)[2], 200.0);
    }
}
