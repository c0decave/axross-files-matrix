//! The world: the islands (each a laid-out tree) placed on the dark sea -
//! the machine's own in the middle, the local mounts in a ring round it,
//! axross's remote backends in a ring further out - their buildings as GPU
//! instances, the level of detail that picks what is drawn each frame, and
//! picking, the camera's collisions and the roofs under a flight path.

use crate::layout::{CityLayout, Placed};
use crate::math::{Aabb, Frustum, Ray, Vec3, vec3};
use crate::pick::Bvh;
use crate::theme::Theme;
use crate::tree::{Listing, NodeId, Tree};
use std::sync::Arc;

/// One box to draw (32 bytes, as the shader reads it).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Instance {
    /// The corner (x, base y, z); a turned box turns round it.
    pub pos: [f32; 3],
    /// Bits 0-3 the shape ([`Shape`]), 4-7 flags ([`flags`]), 8-15 the
    /// glow, 16-31 the turn about y (a 16-bit angle).
    pub info: u32,
    /// Its extent along x, y (the height) and z.
    pub size: [f32; 3],
    /// RGBA8 (the type's colour).
    pub color: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Shape {
    Building = 0,
    /// A far district drawn as one block.
    Block = 1,
    /// A district's floor (its edges are the streets' lights).
    Plate = 2,
    /// An island's ground.
    Island = 3,
    /// The light between a disk and its mountpoint's island.
    Beam = 4,
    /// A search hit's pillar of light.
    Pillar = 5,
    /// The ring on the ground round a search hit.
    Ring = 6,
}

pub mod flags {
    /// A folder not read yet (a placeholder).
    pub const UNREAD: u32 = 1 << 4;
    /// A folder that could not be read.
    pub const DENIED: u32 = 1 << 5;
    /// The machine's island (its own look).
    pub const HARDWARE: u32 = 1 << 6;
    /// A remote backend's island.
    pub const REMOTE: u32 = 1 << 7;
}

pub fn pack_color(c: egui::Color32) -> u32 {
    u32::from_le_bytes([c.r(), c.g(), c.b(), 255])
}

impl Instance {
    pub fn new(shape: Shape, min: Vec3, size: Vec3, color: u32, glow: f32, flags: u32) -> Instance {
        Instance {
            pos: min.to_array(),
            info: shape as u32 | flags | (((glow.clamp(0.0, 1.0) * 255.0) as u32) << 8),
            size: size.to_array(),
            color,
        }
    }
    pub fn turned(mut self, angle: f32) -> Instance {
        let a = angle.rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
        self.info = (self.info & 0xffff) | (((a * 65536.0) as u32 & 0xffff) << 16);
        self
    }
    pub fn shape(&self) -> u32 {
        self.info & 0xf
    }
    pub fn set_glow(&mut self, glow: f32) {
        self.info = (self.info & !0xff00) | (((glow.clamp(0.0, 1.0) * 255.0) as u32) << 8);
    }
    pub fn aabb(&self) -> Aabb {
        let min = vec3(self.pos[0], self.pos[1], self.pos[2]);
        Aabb {
            min,
            max: min + vec3(self.size[0], self.size[1], self.size[2]),
        }
    }
}

/// An island's kind (its look and where it lies).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ring {
    Hardware,
    /// The system's own trees (/dev, /proc, /sys): next to the machine.
    System,
    Local,
    Remote,
}

/// An island's boxes in world coordinates, made off the window's thread
/// (the layout thread) for one layout at one place: per building, per
/// district (as a block from afar, as its floor), per tile, and the
/// island's ground.
#[derive(Clone, Debug, Default)]
pub struct IslandInstances {
    pub offset: [f32; 2],
    pub buildings: Vec<Instance>,
    pub blocks: Vec<Instance>,
    pub plates: Vec<Instance>,
    pub tiles: Vec<Instance>,
    /// The far districts' and tiles' towers (`CityLayout::tall`'s
    /// buildings, in its order: read in a row, not looked up one by one).
    pub towers: Vec<Instance>,
    pub ground: Instance,
}

fn ring_flags(ring: Ring) -> u32 {
    match ring {
        Ring::Hardware => flags::HARDWARE,
        Ring::Remote => flags::REMOTE,
        Ring::Local | Ring::System => 0,
    }
}

/// What the buildings' colour says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ColorMode {
    /// The file's type (by its name).
    #[default]
    Type,
    /// Whose it is and what you may do with it ([`crate::theme::access_class`]).
    Access,
}

impl ColorMode {
    pub fn key(self) -> &'static str {
        match self {
            ColorMode::Type => "type",
            ColorMode::Access => "access",
        }
    }
    pub fn from_key(k: &str) -> Option<ColorMode> {
        [ColorMode::Type, ColorMode::Access]
            .into_iter()
            .find(|m| m.key() == k)
    }
    pub fn label(self) -> String {
        match self {
            ColorMode::Type => t!("color.mode.type"),
            ColorMode::Access => t!("color.mode.access"),
        }
    }
}

/// The instances of a layout placed at `offset`, coloured by type.
pub fn make_instances(
    l: &CityLayout,
    ring: Ring,
    offset: [f32; 2],
    theme: &Theme,
) -> IslandInstances {
    make_instances_as(l, ring, offset, theme, ColorMode::Type)
}

/// Per district and tile: the access class covering most of it (by area).
fn access_majority(l: &CityLayout) -> (Vec<usize>, Vec<usize>) {
    use crate::theme::{ACCESS_CLASSES, access_class};
    let class = |b: &crate::layout::Building| access_class(b.perm, b.kind);
    let best = |a: &[f32; ACCESS_CLASSES]| {
        a.iter()
            .enumerate()
            .max_by(|x, y| x.1.total_cmp(y.1))
            .filter(|(_, v)| **v > 0.0)
            .map_or(0, |(k, _)| k)
    };
    let n = l.districts.len();
    let mut sums = vec![[0f32; ACCESS_CLASSES]; n];
    // (bottom-up: a district's own buildings, then its direct children's
    // sums - the depth-first order backwards)
    for i in (0..n).rev() {
        let d = &l.districts[i];
        let mut acc = [0f32; ACCESS_CLASSES];
        for b in &l.buildings[d.first as usize..d.own_end as usize] {
            acc[class(b)] += b.rect.area();
        }
        let mut c = i + 1;
        while c < d.end as usize {
            for (a, s) in acc.iter_mut().zip(&sums[c]) {
                *a += s;
            }
            c = l.districts[c].end as usize;
        }
        sums[i] = acc;
    }
    let districts = sums.iter().map(best).collect();
    let tiles = l
        .tiles
        .iter()
        .map(|t| {
            let mut acc = [0f32; ACCESS_CLASSES];
            for &b in &l.tile_items[t.first as usize..t.end as usize] {
                let b = &l.buildings[b as usize];
                acc[class(b)] += b.rect.area();
            }
            best(&acc)
        })
        .collect();
    (districts, tiles)
}

/// [`make_instances`] in a colour mode.
pub fn make_instances_as(
    l: &CityLayout,
    ring: Ring,
    offset: [f32; 2],
    theme: &Theme,
    color: ColorMode,
) -> IslandInstances {
    let [ox, oz] = offset;
    let access = color == ColorMode::Access;
    let (district_class, tile_class) = if access {
        access_majority(l)
    } else {
        (Vec::new(), Vec::new())
    };
    // (what you cannot read has an amber edge in every view; slivers -
    // smaller than drawn - are dashed)
    let building_flags = |b: &crate::layout::Building| {
        let none = b.perm.access(b.kind) == crate::tree::Access::None;
        (if none { flags::DENIED } else { 0 }) | if b.sliver { flags::UNREAD } else { 0 }
    };
    let building_color = |b: &crate::layout::Building| {
        if access {
            crate::theme::access_class_color(crate::theme::access_class(b.perm, b.kind))
        } else if ring == Ring::System {
            // the system's own trees: their own colours - devices teal,
            // processes violet, the kernel's files steel blue, links grey
            match b.kind {
                crate::tree::Kind::Other => crate::theme::SYSTEM_DEVICE,
                crate::tree::Kind::Link => crate::theme::SYSTEM_LINK,
                _ if b.perm.has_mode() && b.perm.mode & 0o111 != 0 => crate::theme::SYSTEM_PROCESS,
                _ => crate::theme::SYSTEM_FILE,
            }
        } else {
            theme.type_color(b.ftype)
        }
    };
    // (the access view: what is yours to read and change - most of a home
    // folder - lit as a lived-in building, the exceptions keep their
    // dimmer tones and stand out)
    let building_glow = |b: &crate::layout::Building| {
        if access
            && b.perm.owner() == crate::tree::Owner::Me
            && b.perm.access(b.kind) == crate::tree::Access::ReadWrite
        {
            b.glow.max(0.3)
        } else {
            b.glow
        }
    };
    let ring_flags = ring_flags(ring);
    let listing_flags = |listing: Listing| {
        let unread = matches!(listing, Listing::Unlisted | Listing::Pending);
        let denied = matches!(listing, Listing::Denied | Listing::Failed);
        ring_flags | if unread { flags::UNREAD } else { 0 } | if denied { flags::DENIED } else { 0 }
    };
    let buildings: Vec<Instance> = l
        .buildings
        .iter()
        .map(|b| {
            Instance::new(
                Shape::Building,
                vec3(ox + b.rect.x0, b.base, oz + b.rect.z0),
                vec3(b.rect.w().max(0.0), b.height, b.rect.h().max(0.0)),
                pack_color(building_color(b)),
                building_glow(b),
                ring_flags | building_flags(b),
            )
        })
        .collect();
    let blocks = l
        .districts
        .iter()
        .enumerate()
        .map(|(i, d)| {
            let r = d.rect.shrunk(0.06);
            let c = match district_class.get(i) {
                Some(&k) => crate::theme::access_class_color(k),
                None => theme.type_color(d.ftype),
            };
            Instance::new(
                Shape::Block,
                vec3(ox + r.x0, d.floor, oz + r.z0),
                vec3(r.w().max(0.0), d.block_height, r.h().max(0.0)),
                pack_color(c),
                d.glow,
                listing_flags(d.listing),
            )
        })
        .collect();
    let plates = l
        .districts
        .iter()
        .map(|d| {
            let r = d.rect;
            Instance::new(
                Shape::Plate,
                vec3(ox + r.x0, d.floor - 0.05, oz + r.z0),
                vec3(r.w().max(0.0), 0.05, r.h().max(0.0)),
                pack_color(theme.type_color(crate::tree::FileType::Folder)),
                (d.depth as f32 / 12.0).min(1.0),
                listing_flags(d.listing),
            )
        })
        .collect();
    let tiles = l
        .tiles
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let c = match tile_class.get(i) {
                Some(&k) => crate::theme::access_class_color(k),
                None => theme.type_color(t.ftype),
            };
            Instance::new(
                Shape::Block,
                vec3(ox + t.rect.x0, t.base, oz + t.rect.z0),
                vec3(t.rect.w().max(0.0), t.height, t.rect.h().max(0.0)),
                pack_color(c),
                t.glow,
                ring_flags,
            )
        })
        .collect();
    let s = l.side.max(1.0);
    let ground = Instance::new(
        Shape::Island,
        vec3(ox - 4.0, -2.0, oz - 4.0),
        vec3(s + 8.0, 2.0, s + 8.0),
        pack_color(theme.type_color(crate::tree::FileType::Folder)),
        0.5,
        ring_flags,
    );
    let towers = l
        .tall
        .iter()
        .filter_map(|&b| buildings.get(b as usize).copied())
        .collect();
    IslandInstances {
        offset,
        buildings,
        blocks,
        plates,
        tiles,
        towers,
        ground,
    }
}

/// A change of how the city looks (the size mode, the colour mode) shown
/// over [`MORPH_SECONDS`]: the heights grow or shrink and the colours fade
/// into the new ones - never a jump of the whole picture (the flash rules).
#[derive(Clone, Debug)]
pub struct Morph {
    pub from: Arc<IslandInstances>,
    pub to: Arc<IslandInstances>,
    /// When it began (the window's clock).
    pub start: f32,
}

pub const MORPH_SECONDS: f32 = 1.2;

impl Morph {
    /// From `from` to `to`, if they are the same boxes (the same layout's
    /// footprints - else nothing to morph: the new ones at once).
    pub fn new(from: Arc<IslandInstances>, to: Arc<IslandInstances>, start: f32) -> Option<Morph> {
        // (the towers over far blocks may be others at the new heights:
        // those are taken as they come)
        let same = from.buildings.len() == to.buildings.len()
            && from.blocks.len() == to.blocks.len()
            && from.tiles.len() == to.tiles.len()
            && from.offset == to.offset;
        same.then_some(Morph { from, to, start })
    }
    /// How far it is at `now` (0..1, eased in and out).
    pub fn at(&self, now: f32) -> f32 {
        let t = ((now - self.start) / MORPH_SECONDS).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
    /// Whether boxes grow or shrink on the way (false: colours alone).
    pub fn moves(&self) -> bool {
        let pairs = |a: &[Instance], b: &[Instance]| {
            a.iter()
                .zip(b)
                .any(|(a, b)| a.pos[1] != b.pos[1] || a.size[1] != b.size[1])
        };
        pairs(&self.from.buildings, &self.to.buildings)
            || pairs(&self.from.blocks, &self.to.blocks)
            || pairs(&self.from.tiles, &self.to.tiles)
            || pairs(&self.from.towers, &self.to.towers)
    }
    pub fn done(&self, now: f32) -> bool {
        now - self.start >= MORPH_SECONDS
    }
    /// The instances `t` of the way.
    pub fn blend(&self, t: f32) -> IslandInstances {
        let mix = |a: &[Instance], b: &[Instance]| -> Vec<Instance> {
            a.iter().zip(b).map(|(a, b)| blend_one(a, b, t)).collect()
        };
        IslandInstances {
            offset: self.to.offset,
            buildings: mix(&self.from.buildings, &self.to.buildings),
            blocks: mix(&self.from.blocks, &self.to.blocks),
            plates: self.to.plates.clone(),
            tiles: mix(&self.from.tiles, &self.to.tiles),
            towers: if self.from.towers.len() == self.to.towers.len() {
                mix(&self.from.towers, &self.to.towers)
            } else {
                self.to.towers.clone()
            },
            ground: self.to.ground,
        }
    }
}

/// One box `t` of the way from `a` to `b`: its height and its colour.
pub fn blend_one(a: &Instance, b: &Instance, t: f32) -> Instance {
    let mut o = *b;
    o.size[1] = a.size[1] + (b.size[1] - a.size[1]) * t;
    o.pos[1] = a.pos[1] + (b.pos[1] - a.pos[1]) * t;
    let (ca, cb) = (a.color.to_le_bytes(), b.color.to_le_bytes());
    let mut c = [0u8; 4];
    for ((v, x), y) in c.iter_mut().zip(ca).zip(cb) {
        *v = (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    }
    o.color = u32::from_le_bytes(c);
    o
}

/// An island's world data: its layout, instances and picking.
pub struct IslandCity {
    pub ring: Ring,
    pub layout: Arc<CityLayout>,
    pub bvh: Arc<Bvh>,
    /// The buildings' boxes (island coordinates; the BVH's items).
    pub boxes: Arc<Vec<Aabb>>,
    /// Where the instances stand (picking and culling follow them).
    pub offset: [f32; 2],
    pub inst: Arc<IslandInstances>,
    /// This frame's level of detail: the collapsed districts (sorted by
    /// index; their building ranges are hidden) and tiles.
    pub collapsed: Vec<u32>,
    pub collapsed_tiles: Vec<u32>,
    /// The districts and tiles chosen to be blocks this frame (the
    /// drawn ones are `collapsed`: a district whose buildings are still
    /// sinking is chosen, not yet drawn so).
    pub chosen: Vec<u32>,
    pub chosen_tiles: Vec<u32>,
    /// Last frame's collapsed districts and tiles, as flags (the level of
    /// detail's memory: a district near its threshold keeps its form
    /// until it is clearly past it - never a block one frame and its
    /// buildings the next).
    pub was_collapsed: Vec<bool>,
    pub was_tile: Vec<bool>,
    /// The towers drawn over this frame's blocks (building indices):
    /// picked as they are drawn.
    pub towers_drawn: Vec<u32>,
    tile_hidden: Vec<bool>,
    /// Where the island is to stand (instances for it asked of the layout
    /// thread; None: where it stands).
    pub target: Option<[f32; 2]>,
    /// Drawn: a new island only once it stands where it belongs.
    pub shown: bool,
    /// Its ground's state ([`flags::UNREAD`]: connecting - its outline
    /// pulses; [`flags::DENIED`]: failed - amber hatching).
    pub state: u32,
    /// A change of look under way (`inst` is its blend meanwhile).
    pub morph: Option<Morph>,
    /// Each district's and tile's form between one block (0) and its
    /// buildings (1): moved towards what the level of detail chose over
    /// [`FORM_SECONDS`] - the buildings grow out of the block and sink
    /// back into it, never a snap (the geomorph). With the frame each
    /// was last seen in (one not seen for a while starts where it is
    /// meant to be).
    pub form: Vec<f32>,
    pub form_seen: Vec<u32>,
    pub tile_form: Vec<f32>,
    pub tile_seen: Vec<u32>,
    /// The selections made (frames), and the clock of the last.
    pub frame: u32,
    pub form_clock: f32,
}

/// How long a district's buildings take to grow out of its block, or
/// sink back into it.
pub const FORM_SECONDS: f32 = 0.35;

/// Moves `form` towards `open` by `dt` (a form not seen in the last frame
/// starts at `start`); its value now.
fn advance(
    form: &mut f32,
    seen: &mut u32,
    frame: u32,
    open: bool,
    dt: f32,
    start: f32,
    morph: bool,
) -> f32 {
    let target = if open { 1.0 } else { 0.0 };
    if !morph || *seen + 1 < frame || form.is_nan() {
        *form = if morph { start } else { target };
    }
    *seen = frame;
    let step = dt / FORM_SECONDS;
    *form = if *form < target {
        (*form + step).min(target)
    } else {
        (*form - step).max(target)
    };
    *form
}

/// Colour `a` moved `t` of the way to `b` (RGBA8, channel by channel).
fn mix_color(a: u32, b: u32, t: f32) -> u32 {
    let mut out = 0u32;
    for k in 0..4 {
        let x = ((a >> (8 * k)) & 0xff) as f32;
        let y = ((b >> (8 * k)) & 0xff) as f32;
        out |= ((x + (y - x) * t).round().clamp(0.0, 255.0) as u32) << (8 * k);
    }
    out
}

/// A district or tile between its block and its buildings, `t` of the way
/// open: its block sinks into its floor, its light going ([`sinking`]);
/// its boxes `out[from..]` (buildings, the blocks of districts inside)
/// rise from just under the block's top, in its colour and lit as its roof
/// (the colour's alpha: the shader's form), to their own heights, colours
/// and light - nothing appears or vanishes at once. Boxes taller than
/// `seen` stood over the block as its towers: they stay as they are.
fn geomorph(out: &mut [Instance], t: f32, top: f32, seen: f32, block: u32) {
    for i in out {
        let light = |c: u32| ((((c >> 24) & 0xff) as f32 * t).round() as u32).min(255);
        if i.shape() == Shape::Plate as u32 {
            // (a floor's lit outline - the streets - comes as it opens)
            i.color = (i.color & 0x00ff_ffff) | (light(i.color) << 24);
            continue;
        }
        if i.shape() > Shape::Block as u32 {
            continue;
        }
        let base = i.pos[1];
        let own = base + i.size[1];
        if own > top && i.size[1] > seen {
            continue;
        }
        // (from a hundredth under the top: inside the block, no roof
        // drawn twice at one height)
        let from = top - (top - base).max(0.0) * 0.01;
        let now = from + (own - from) * t;
        i.size[1] = (now - base).max(0.05);
        let form = light(i.color);
        i.color = (mix_color(block, i.color, t) & 0x00ff_ffff) | (form << 24);
    }
}

/// The block of a district or tile `t` of the way open: sunk that far
/// into its floor, its light that far gone.
fn sinking(block: Instance, t: f32) -> Instance {
    let mut b = block;
    b.size[1] = (b.size[1] * (1.0 - t)).max(0.05);
    let light = (((block.color >> 24) & 0xff) as f32 * (1.0 - t)).round() as u32;
    b.color = (block.color & 0x00ff_ffff) | (light.min(255) << 24);
    b
}

/// The building boxes of a layout (island coordinates).
pub fn boxes_of(l: &CityLayout) -> Vec<Aabb> {
    l.buildings
        .iter()
        .map(|b| Aabb {
            min: vec3(b.rect.x0, b.base, b.rect.z0),
            max: vec3(b.rect.x1, b.base + b.height, b.rect.z1),
        })
        .collect()
}

impl IslandCity {
    pub fn new(
        ring: Ring,
        layout: Arc<CityLayout>,
        bvh: Arc<Bvh>,
        boxes: Arc<Vec<Aabb>>,
    ) -> IslandCity {
        let tiles = layout.tiles.len();
        IslandCity {
            ring,
            layout,
            bvh,
            boxes,
            offset: [0.0, 0.0],
            inst: Arc::new(IslandInstances::default()),
            collapsed: Vec::new(),
            collapsed_tiles: Vec::new(),
            chosen: Vec::new(),
            chosen_tiles: Vec::new(),
            was_collapsed: Vec::new(),
            was_tile: Vec::new(),
            towers_drawn: Vec::new(),
            tile_hidden: vec![false; tiles],
            target: None,
            shown: true,
            state: 0,
            morph: None,
            form: Vec::new(),
            form_seen: Vec::new(),
            tile_form: Vec::new(),
            tile_seen: Vec::new(),
            frame: 0,
            form_clock: f32::NAN,
        }
    }

    /// Takes instances `to`, morphing from what is shown now when they are
    /// the same boxes.
    pub fn morph_to(&mut self, to: Arc<IslandInstances>, now: f32) {
        let from = self.inst.clone();
        match Morph::new(from, to.clone(), now) {
            Some(m) => {
                self.morph = Some(m);
                self.set_instances(to);
                // (shown: the start of the way)
                let first = self.morph.as_ref().map(|m| m.blend(0.0));
                if let Some(first) = first {
                    self.inst = Arc::new(first);
                }
            }
            None => {
                self.morph = None;
                self.set_instances(to);
            }
        }
    }

    /// Moves a morph on (true while it runs: draw again).
    pub fn step_morph(&mut self, now: f32) -> bool {
        let Some(m) = &self.morph else {
            return false;
        };
        if m.done(now) {
            self.inst = m.to.clone();
            self.morph = None;
            return true;
        }
        self.inst = Arc::new(m.blend(m.at(now)));
        true
    }

    pub fn side(&self) -> f32 {
        self.layout.side.max(1.0)
    }

    pub fn aabb(&self) -> Aabb {
        let [ox, oz] = self.offset;
        Aabb {
            min: vec3(ox - 4.0, -2.0, oz - 4.0),
            max: vec3(
                ox + self.side() + 4.0,
                self.layout.top.max(1.0),
                oz + self.side() + 4.0,
            ),
        }
    }

    pub fn center(&self) -> Vec3 {
        vec3(
            self.offset[0] + self.side() * 0.5,
            0.0,
            self.offset[1] + self.side() * 0.5,
        )
    }

    /// Makes the instances here, now (tests, the machine's small island;
    /// the window has the layout thread make them).
    pub fn rebuild(&mut self, theme: &Theme) {
        let inst = make_instances(&self.layout, self.ring, self.offset, theme);
        self.set_instances(Arc::new(inst));
    }

    /// [`IslandCity::rebuild`] for another design, the colours morphing
    /// from what is shown (the machine's island: made here, small).
    pub fn rebuild_morphing(&mut self, theme: &Theme, now: f32) {
        let inst = make_instances(&self.layout, self.ring, self.offset, theme);
        self.morph_to(Arc::new(inst), now);
    }

    /// Takes instances made for this layout; the island stands where they
    /// were made for.
    pub fn set_instances(&mut self, inst: Arc<IslandInstances>) {
        self.offset = inst.offset;
        if self.target.is_some_and(|t| t == inst.offset) {
            self.shown = true;
        }
        self.inst = inst;
    }

    /// Whether building `b` is hidden in a collapsed district or tile this
    /// frame.
    pub fn hidden(&self, b: u32) -> bool {
        if let Some(&t) = self.layout.tile_of.get(b as usize)
            && t != u32::MAX
            && self.tile_hidden.get(t as usize).copied().unwrap_or(false)
        {
            return true;
        }
        // the collapsed districts' building ranges are disjoint and in
        // order of their index - which is depth-first, so in order of range
        let ds = &self.layout.districts;
        let i = self
            .collapsed
            .partition_point(|&d| ds[d as usize].first <= b);
        i > 0 && {
            let d = &ds[self.collapsed[i - 1] as usize];
            b >= d.first && b < d.sub_end
        }
    }
}

/// A label the level of detail found worth showing.
#[derive(Clone, Copy, Debug)]
pub struct LabelCand {
    pub island: usize,
    pub node: NodeId,
    pub at: Vec3,
    /// How large it is on the screen (radians): the bigger, the first.
    pub weight: f32,
    pub kind: LabelKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelKind {
    Island,
    District,
    Building,
}

/// What the level of detail chose for a frame.
#[derive(Default)]
pub struct FrameSet {
    pub opaque: Vec<Instance>,
    pub glow: Vec<Instance>,
    pub labels: Vec<LabelCand>,
    /// Unread folders close enough to be read now: (island, node).
    pub want: Vec<(usize, NodeId)>,
    pub districts_drawn: usize,
    pub collapsed: usize,
    /// Some district's or tile's buildings are growing or sinking: the
    /// next frame chooses again (they move on).
    pub morphing: bool,
    /// Districts and tiles whose form (one block, or its buildings)
    /// changed since the last frame (`--debug-lod`).
    pub form_changes: usize,
}

/// The level of detail's knobs.
#[derive(Clone, Copy, Debug)]
pub struct Lod {
    /// A district smaller than this on the screen (radians) is one block.
    pub collapse: f32,
    /// An unread folder larger than this is read.
    pub open: f32,
    /// Labels: districts and buildings larger than these.
    pub label_district: f32,
    pub label_building: f32,
    /// How the shader raises far roofs and widens far towers
    /// ([`crate::render::Raise`]; NONE: not at all): what is culled is
    /// that high, the labels stand on the roofs drawn.
    pub raise: crate::render::Raise,
    /// The window's clock (the forms move with it), and whether they
    /// move at all (off: a district is a block or its buildings at once).
    pub now: f32,
    pub morph: bool,
}

impl Default for Lod {
    fn default() -> Lod {
        Lod {
            // (the app's clock and its choice: at once without them)
            now: 0.0,
            morph: false,
            // (a little sooner than without the far towers: as many boxes
            // as before them, the skyline kept)
            collapse: 0.052,
            open: 0.12,
            label_district: 0.2,
            label_building: 0.08,
            raise: crate::render::Raise::NONE,
        }
    }
}

fn distance_to(b: &Aabb, p: Vec3) -> f32 {
    let dx = (b.min.x - p.x).max(p.x - b.max.x).max(0.0);
    let dy = (b.min.y - p.y).max(p.y - b.max.y).max(0.0);
    let dz = (b.min.z - p.z).max(p.z - b.max.z).max(0.0);
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Chooses what to draw: per island the districts in view, near ones
/// opened into their buildings, far ones as one block.
pub fn select(
    islands: &mut [&mut IslandCity],
    eye: Vec3,
    frustum: &Frustum,
    lod: &Lod,
    out: &mut FrameSet,
) {
    select_again(islands, eye, frustum, lod, out, true);
}

/// [`select`]; `fresh`: the first choice of a frame (the last frame's forms
/// are remembered first), else a choice again in the same frame (they stay
/// the last frame's).
fn select_again(
    islands: &mut [&mut IslandCity],
    eye: Vec3,
    frustum: &Frustum,
    lod: &Lod,
    out: &mut FrameSet,
    fresh: bool,
) {
    out.opaque.clear();
    out.glow.clear();
    out.labels.clear();
    out.want.clear();
    out.districts_drawn = 0;
    out.collapsed = 0;
    out.morphing = false;
    let hold = hold_at(eye.y);
    for (k, island) in islands.iter_mut().enumerate() {
        // (last frame's forms remembered, then cleared)
        let nd = island.layout.districts.len();
        let nt = island.layout.tiles.len();
        if island.was_collapsed.len() != nd || island.was_tile.len() != nt {
            island.was_collapsed = vec![false; nd];
            island.was_tile = vec![false; nt];
        } else if fresh {
            island.was_collapsed.fill(false);
            island.was_tile.fill(false);
            for &d in &island.chosen {
                if let Some(w) = island.was_collapsed.get_mut(d as usize) {
                    *w = true;
                }
            }
            for &t in &island.chosen_tiles {
                if let Some(w) = island.was_tile.get_mut(t as usize) {
                    *w = true;
                }
            }
        }
        island.collapsed.clear();
        island.chosen.clear();
        island.chosen_tiles.clear();
        island.towers_drawn.clear();
        for &t in &island.collapsed_tiles {
            if let Some(h) = island.tile_hidden.get_mut(t as usize) {
                *h = false;
            }
        }
        island.collapsed_tiles.clear();
        if island.tile_hidden.len() != island.layout.tiles.len() {
            island.tile_hidden = vec![false; island.layout.tiles.len()];
        }
        // (culled as high as the shader may raise it; its distance and
        // size on the screen as it is - the level of detail unchanged)
        let ab = island.aabb();
        let mut raised = ab;
        raised.max.y *= crate::render::stretch_at(lod.raise.look, f32::MAX);
        if !island.shown || !frustum.intersects(&raised) {
            continue;
        }
        let inst = island.inst.clone();
        // (instances of another layout: not drawn until theirs come)
        if inst.blocks.len() != island.layout.districts.len()
            || inst.buildings.len() != island.layout.buildings.len()
            || inst.towers.len() != island.layout.tall.len()
        {
            continue;
        }
        // the forms' clock: they move on with the first choice of a frame
        if island.form.len() != nd {
            island.form = vec![f32::NAN; nd];
            island.form_seen = vec![0; nd];
        }
        if island.tile_form.len() != nt {
            island.tile_form = vec![f32::NAN; nt];
            island.tile_seen = vec![0; nt];
        }
        let dt = if fresh {
            let d = if island.form_clock.is_nan() {
                0.0
            } else {
                (lod.now - island.form_clock).clamp(0.0, 0.1)
            };
            island.form_clock = lod.now;
            island.frame = island.frame.wrapping_add(1).max(2);
            d
        } else {
            0.0
        };
        let frame = island.frame;
        // (districts whose buildings are growing or sinking: the end of
        // their subtree, their first box, how far, their block's top)
        let mut morphs: Vec<(usize, usize, f32, f32, f32, u32)> = Vec::new();
        let mut ground = inst.ground;
        ground.info |= island.state & (flags::UNREAD | flags::DENIED);
        out.opaque.push(ground);
        let size = island.side();
        let d = distance_to(&ab, eye).max(1.0);
        let [ox, oz] = island.offset;
        // the title at the island's edge nearest the eye (never floating
        // over the middle of the city one flies in)
        let margin = size * 0.08;
        out.labels.push(LabelCand {
            island: k,
            node: 0,
            at: vec3(
                eye.x.clamp(ox + margin, ox + size - margin),
                2.0,
                eye.z.clamp(oz + margin, oz + size - margin),
            ),
            weight: 10.0 + size / d,
            kind: LabelKind::Island,
        });
        let layout = island.layout.clone();
        let ds = &layout.districts;
        let mut i = 0usize;
        // (the end of the outermost district wholly in view: those below it
        // need no test)
        let mut inside_until = 0usize;
        while i < ds.len() {
            // a growing or sinking district's subtree ended: its boxes
            // brought to its form
            while let Some(&(end, from, t, top, seen, color)) = morphs.last() {
                if i < end {
                    break;
                }
                geomorph(&mut out.opaque[from..], t, top, seen, color);
                morphs.pop();
            }
            let dist = &ds[i];
            let r = dist.rect;
            let b = Aabb {
                min: vec3(ox + r.x0, 0.0, oz + r.z0),
                max: vec3(ox + r.x1, dist.top.max(dist.floor + 0.2), oz + r.z1),
            };
            let near = distance_to(&b, eye).max(0.5);
            // (in view as it is - most are - or as high as the shader may
            // draw its farthest corner: the raise's cost only for the rest;
            // inside a district wholly in view, no test at all)
            let inside = i < inside_until;
            if !inside && i > 0 && frustum.contains(&b) {
                inside_until = dist.end as usize;
            }
            if !inside && !frustum.intersects(&b) {
                let mut raised = b;
                let reach = near + r.w() + r.h();
                raised.max.y *= crate::render::stretch_at(lod.raise.look, reach);
                if !frustum.intersects(&raised) {
                    i = dist.end as usize;
                    continue;
                }
            }
            let extent = r.w().max(r.h());
            let angle = extent / near;
            let has_content = dist.sub_end > dist.first || dist.end as usize > i + 1;
            let unread = matches!(dist.listing, Listing::Unlisted | Listing::Pending);
            if unread && angle > lod.open && dist.listing == Listing::Unlisted {
                out.want.push((k, dist.node));
            }
            // (the root too: a whole island far off is one block; one that
            // was a block stays one until it is a tenth past the threshold,
            // one that was open opens until a tenth below it)
            let keep = if island.was_collapsed[i] {
                hold
            } else {
                1.0 / hold
            };
            let open = !(angle < lod.collapse * keep || (i > 0 && !has_content));
            if !open {
                island.chosen.push(i as u32);
            }
            // (the form between block and buildings: moved towards the one
            // chosen; a district seen anew starts with its parent's)
            let start = morphs.last().map_or(if open { 1.0 } else { 0.0 }, |m| m.2);
            let form = if i > 0 && !has_content {
                0.0
            } else {
                advance(
                    &mut island.form[i],
                    &mut island.form_seen[i],
                    frame,
                    open,
                    dt,
                    start,
                    lod.morph,
                )
            };
            if form > 0.0 && form < 1.0 {
                out.morphing = true;
                let block = inst.blocks[i];
                out.opaque.push(sinking(block, form));
                morphs.push((
                    dist.end as usize,
                    out.opaque.len(),
                    form,
                    dist.floor + dist.block_height,
                    TOWER_SEEN * near,
                    block.color,
                ));
            }
            if form <= 0.0 {
                out.opaque.push(inst.blocks[i]);
                // its tallest buildings still stand over the block
                towers(
                    &layout,
                    &inst,
                    dist.tall,
                    near,
                    angle < lod.collapse * 0.5,
                    &mut out.opaque,
                    &mut island.towers_drawn,
                );
                island.collapsed.push(i as u32);
                out.collapsed += 1;
                i = dist.end as usize;
                continue;
            }
            out.districts_drawn += 1;
            if i > 0 {
                out.opaque.push(inst.plates[i]);
                if angle > lod.label_district {
                    let (cx, cz) = r.center();
                    out.labels.push(LabelCand {
                        island: k,
                        node: dist.node,
                        at: vec3(ox + cx, dist.floor + 0.5, oz + cz),
                        weight: angle,
                        kind: LabelKind::District,
                    });
                }
            }
            let own = dist.first as usize..dist.own_end as usize;
            if dist.tiles.1 > dist.tiles.0 {
                // a big district: tile by tile, far ones as one block
                for t in dist.tiles.0..dist.tiles.1 {
                    let tile = &layout.tiles[t as usize];
                    let tr = tile.rect;
                    let tb = Aabb {
                        min: vec3(ox + tr.x0, tile.base, oz + tr.z0),
                        max: vec3(ox + tr.x1, tile.top.max(tile.base + 0.2), oz + tr.z1),
                    };
                    let tnear = distance_to(&tb, eye).max(0.5);
                    if !frustum.intersects(&tb) {
                        let mut raised = tb;
                        raised.max.y *=
                            crate::render::stretch_at(lod.raise.look, tnear + tr.w() + tr.h());
                        if !frustum.intersects(&raised) {
                            continue;
                        }
                    }
                    let ta = tr.w().max(tr.h()) / tnear;
                    let keep = if island.was_tile[t as usize] {
                        hold
                    } else {
                        1.0 / hold
                    };
                    let open = ta >= lod.collapse * keep;
                    if !open {
                        island.chosen_tiles.push(t);
                    }
                    let start = morphs.last().map_or(if open { 1.0 } else { 0.0 }, |m| m.2);
                    let tform = advance(
                        &mut island.tile_form[t as usize],
                        &mut island.tile_seen[t as usize],
                        frame,
                        open,
                        dt,
                        start,
                        lod.morph,
                    );
                    if tform <= 0.0 {
                        out.opaque.push(inst.tiles[t as usize]);
                        towers(
                            &layout,
                            &inst,
                            tile.tall,
                            tnear,
                            ta < lod.collapse * 0.5,
                            &mut out.opaque,
                            &mut island.towers_drawn,
                        );
                        island.collapsed_tiles.push(t);
                        island.tile_hidden[t as usize] = true;
                        out.collapsed += 1;
                    } else {
                        let from = out.opaque.len();
                        for &bi in &layout.tile_items[tile.first as usize..tile.end as usize] {
                            out.opaque.push(inst.buildings[bi as usize]);
                        }
                        if tform < 1.0 {
                            out.morphing = true;
                            let block = inst.tiles[t as usize];
                            geomorph(
                                &mut out.opaque[from..],
                                tform,
                                tile.base + tile.height,
                                TOWER_SEEN * tnear,
                                block.color,
                            );
                            out.opaque.push(sinking(block, tform));
                        }
                    }
                }
            } else {
                out.opaque.extend_from_slice(&inst.buildings[own.clone()]);
            }
            // labels for the buildings that are big on the screen (checked
            // for the larger ones only: they come largest first)
            if angle > lod.label_building * 2.0 {
                for (bi, b) in layout.buildings[own.clone()].iter().enumerate().take(12) {
                    if island.hidden((own.start + bi) as u32) {
                        continue;
                    }
                    let (cx, cz) = b.rect.center();
                    // (on the roof as drawn: raised far away)
                    let (rmin, rsize) = lod.raise.apply(
                        0,
                        island.ring == Ring::Hardware,
                        vec3(ox + b.rect.x0, b.base, oz + b.rect.z0),
                        vec3(b.rect.w().max(0.0), b.height, b.rect.h().max(0.0)),
                    );
                    let top = vec3(ox + cx, rmin.y + rsize.y, oz + cz);
                    let s = b.rect.w().max(b.rect.h()).max(b.height * 0.5);
                    let a = s / (top - eye).length().max(0.5);
                    if a > lod.label_building {
                        out.labels.push(LabelCand {
                            island: k,
                            node: b.node,
                            at: top + vec3(0.0, 0.3, 0.0),
                            weight: a,
                            kind: LabelKind::Building,
                        });
                    }
                }
            }
            i += 1;
        }
        while let Some((_, from, t, top, seen, color)) = morphs.pop() {
            geomorph(&mut out.opaque[from..], t, top, seen, color);
        }
    }
}

/// How far past its threshold a district or tile must be to change its
/// form (a tenth either way).
const HOLD: f32 = 1.1;

/// The hysteresis at the eye's height `y`: a tenth near the ground, a
/// quarter from 2 km up (high up many districts sit near their threshold
/// at once as the view moves: a wider band, fewer of them change).
pub fn hold_at(y: f32) -> f32 {
    HOLD + 0.15 * crate::math::smoothstep((y - 200.0) / 1800.0)
}

/// A tower this small on the screen (radians, its height) is not drawn
/// over its block: about three pixels of a 800-pixel-high view.
const TOWER_SEEN: f32 = 0.0045;

/// The towers `tall` of a far district or tile `near` away (tallest
/// first: the first too small to see ends them); a district less than half
/// the size that collapses (`small`) keeps only its tallest - the skyline
/// at the price of a few boxes.
fn towers(
    layout: &CityLayout,
    inst: &IslandInstances,
    tall: (u32, u32),
    near: f32,
    small: bool,
    out: &mut Vec<Instance>,
    drawn: &mut Vec<u32>,
) {
    let seen = TOWER_SEEN * near;
    let range = tall.0 as usize..tall.1 as usize;
    let all = inst.towers.get(range.clone()).unwrap_or(&[]);
    let which = layout.tall.get(range).unwrap_or(&[]);
    for (i, b) in all
        .iter()
        .zip(which)
        .take(if small { 1 } else { all.len() })
    {
        if i.size[1] <= seen {
            break;
        }
        out.push(*i);
        drawn.push(*b);
    }
}

/// The most boxes the window draws a frame (about 5 MB of instances).
pub const FRAME_BUDGET: usize = 160_000;

/// [`select`] within a budget of boxes: where it chose more, again with
/// far things collapsing sooner (at most three times). The knob it ended
/// with.
pub fn select_within(
    islands: &mut [&mut IslandCity],
    eye: Vec3,
    frustum: &Frustum,
    lod: &Lod,
    budget: usize,
    out: &mut FrameSet,
) -> Lod {
    let l = select_within_budget(islands, eye, frustum, lod, budget, out);
    // (how many changed form since the last frame: the last frame's forms
    // are still in `was_collapsed` and `was_tile`)
    let mut changes = 0;
    for island in islands.iter() {
        let now = island.chosen.len() + island.chosen_tiles.len();
        let kept = island
            .chosen
            .iter()
            .filter(|&&d| island.was_collapsed.get(d as usize) == Some(&true))
            .count()
            + island
                .chosen_tiles
                .iter()
                .filter(|&&t| island.was_tile.get(t as usize) == Some(&true))
                .count();
        let before = island.was_collapsed.iter().filter(|w| **w).count()
            + island.was_tile.iter().filter(|w| **w).count();
        changes += (now - kept) + before.saturating_sub(kept);
    }
    out.form_changes = changes;
    l
}

fn select_within_budget(
    islands: &mut [&mut IslandCity],
    eye: Vec3,
    frustum: &Frustum,
    lod: &Lod,
    budget: usize,
    out: &mut FrameSet,
) -> Lod {
    let mut l = *lod;
    select_again(islands, eye, frustum, &l, out, true);
    for _ in 0..4 {
        if out.opaque.len() <= budget {
            return l;
        }
        let over = out.opaque.len() as f32 / budget.max(1) as f32;
        // (from at least a small knob: no cliff from all opened to one block)
        let from = l.collapse.max(0.01);
        l.collapse = (from * over.sqrt() * 1.3).max(from * 1.3);
        select_again(islands, eye, frustum, &l, out, false);
    }
    if out.opaque.len() > budget {
        // (the hard bound: every district a block, every island its root)
        l.collapse = f32::MAX;
        select_again(islands, eye, frustum, &l, out, false);
    }
    l
}

/// What a ray hits first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub island: usize,
    pub node: NodeId,
    pub t: f32,
    /// The box it hit (world coordinates: the highlight).
    pub aabb: Aabb,
}

/// The first building, collapsed block or district floor along `ray` -
/// as drawn (`raise`: far roofs raised, far towers widened, as the shader
/// does; the hit's box is the thing's own, for the highlight).
pub fn pick(islands: &[&IslandCity], ray: &Ray, raise: &crate::render::Raise) -> Option<Hit> {
    let mut best: Option<Hit> = None;
    let most = raise.look[0].max(1.0);
    for (k, island) in islands.iter().enumerate() {
        let hw = island.ring == Ring::Hardware;
        let mut ab = island.aabb();
        ab.max.y *= if hw { 1.0 } else { most };
        if !island.shown || ray.hit_aabb(&ab, f32::MAX).is_none() {
            continue;
        }
        let [ox, oz] = island.offset;
        let off = vec3(ox, 0.0, oz);
        let local = Ray {
            origin: ray.origin - off,
            dir: ray.dir,
        };
        let here = crate::render::Raise {
            eye: raise.eye - off,
            ..*raise
        };
        let limit = best.map_or(f32::MAX, |h| h.t);
        let keep = |b: u32| !island.hidden(b);
        let item = |b: u32| here.aabb(0, hw, island.boxes[b as usize]);
        // (a node grown as its items may be: higher, and wider by a pixel
        // at its far side)
        let grow = |n: &Aabb| {
            if hw {
                return *n;
            }
            let c = n.center();
            let far = ((c.x - here.eye.x).powi(2) + (c.z - here.eye.z).powi(2)).sqrt()
                + (n.max.x - n.min.x).max(n.max.z - n.min.z);
            let px = far * here.lens / here.height.max(1.0);
            Aabb {
                min: vec3(n.min.x - px, n.min.y, n.min.z - px),
                max: vec3(n.max.x + px, n.max.y.max(0.0) * most + 0.01, n.max.z + px),
            }
        };
        let found = |b: u32, t: f32, best: &mut Option<Hit>| {
            let bld = &island.layout.buildings[b as usize];
            let mut aabb = island.boxes[b as usize];
            aabb.min += off;
            aabb.max += off;
            *best = Some(Hit {
                island: k,
                node: bld.node,
                t,
                aabb,
            });
        };
        if let Some((b, t)) = island.bvh.raycast_drawn(&local, limit, &grow, &item, &keep) {
            found(b, t, &mut best);
        }
        // the towers standing over far blocks, as drawn
        for &b in &island.towers_drawn {
            let Some(bx) = island.boxes.get(b as usize) else {
                continue;
            };
            if let Some(t) = local.hit_aabb(&here.aabb(0, hw, *bx), best.map_or(f32::MAX, |h| h.t))
            {
                found(b, t, &mut best);
            }
        }
        for &t in &island.collapsed_tiles {
            let Some(inst) = island.inst.tiles.get(t as usize) else {
                continue;
            };
            let aabb = inst.aabb();
            if let Some(tt) = ray.hit_aabb(&raise.aabb(1, hw, aabb), best.map_or(f32::MAX, |h| h.t))
            {
                let tile = &island.layout.tiles[t as usize];
                best = Some(Hit {
                    island: k,
                    node: island.layout.districts[tile.district as usize].node,
                    t: tt,
                    aabb,
                });
            }
        }
        for &d in &island.collapsed {
            let Some(inst) = island.inst.blocks.get(d as usize) else {
                continue;
            };
            let aabb = inst.aabb();
            if let Some(t) = ray.hit_aabb(&raise.aabb(1, hw, aabb), best.map_or(f32::MAX, |h| h.t))
            {
                best = Some(Hit {
                    island: k,
                    node: island.layout.districts[d as usize].node,
                    t,
                    aabb,
                });
            }
        }
    }
    if best.is_none() {
        best = pick_ground(islands, ray);
    }
    best
}

/// The deepest district drawn under the point where the ray meets the
/// ground.
fn pick_ground(islands: &[&IslandCity], ray: &Ray) -> Option<Hit> {
    if ray.dir.y >= -1e-4 {
        return None;
    }
    let t = -ray.origin.y / ray.dir.y;
    let p = ray.at(t);
    for (k, island) in islands.iter().enumerate() {
        let [ox, oz] = island.offset;
        let (x, z) = (p.x - ox, p.z - oz);
        let ds = &island.layout.districts;
        if ds.is_empty()
            || !(0.0..=island.side()).contains(&x)
            || !(0.0..=island.side()).contains(&z)
        {
            continue;
        }
        // down the tree while a child holds the point
        let mut at = 0usize;
        'down: loop {
            if island.collapsed.binary_search(&(at as u32)).is_ok() {
                break;
            }
            let mut c = at + 1;
            while c < ds[at].end as usize {
                let r = ds[c].rect;
                if x >= r.x0 && x <= r.x1 && z >= r.z0 && z <= r.z1 {
                    at = c;
                    continue 'down;
                }
                c = ds[c].end as usize;
            }
            break;
        }
        let r = ds[at].rect;
        // (the district's plate, as drawn: its highlight)
        let aabb = Aabb {
            min: vec3(ox + r.x0, ds[at].floor - 0.05, oz + r.z0),
            max: vec3(ox + r.x1, ds[at].floor, oz + r.z1),
        };
        return Some(Hit {
            island: k,
            node: ds[at].node,
            t,
            aabb,
        });
    }
    None
}

/// Whether a building stands between `eye` and `at` (a label there is
/// hidden behind it).
pub fn occluded(islands: &[&IslandCity], eye: Vec3, at: Vec3) -> bool {
    let d = at - eye;
    let dist = d.length();
    if dist < 1e-3 {
        return false;
    }
    let ray = Ray {
        origin: eye,
        dir: d * (1.0 / dist),
    };
    // (a little short of the point: its own building is not in the way)
    let limit = dist * 0.97 - 0.5;
    islands.iter().any(|island| {
        if ray.hit_aabb(&island.aabb(), limit).is_none() {
            return false;
        }
        let [ox, oz] = island.offset;
        let local = Ray {
            origin: eye - vec3(ox, 0.0, oz),
            dir: ray.dir,
        };
        island
            .bvh
            .raycast(&local, &island.boxes, limit, &|b| !island.hidden(b))
            .is_some()
    })
}

/// Whether the camera at `p` would be inside a building (or a block).
pub fn solid(islands: &[&IslandCity], p: Vec3) -> bool {
    islands.iter().any(|island| {
        if !island.aabb().grown(1.0).contains(p) {
            return false;
        }
        let [ox, oz] = island.offset;
        let local = p - vec3(ox, 0.0, oz);
        let grown = |b: u32| !island.hidden(b);
        // (a little room round the walls)
        let near = [
            vec3(0.0, 0.0, 0.0),
            vec3(0.4, 0.0, 0.0),
            vec3(-0.4, 0.0, 0.0),
            vec3(0.0, 0.0, 0.4),
            vec3(0.0, 0.0, -0.4),
        ];
        near.iter()
            .any(|d| island.bvh.contains(local + *d, &island.boxes, &grown))
            || island.collapsed.iter().any(|&d| {
                island
                    .inst
                    .blocks
                    .get(d as usize)
                    .is_some_and(|b| b.aabb().grown(0.4).contains(p))
            })
    })
}

/// The highest roof under the line from `a` to `b` (on the ground plane):
/// districts down to the fourth level whose ground the line's box touches.
pub fn ceiling(islands: &[&IslandCity], a: Vec3, b: Vec3) -> f32 {
    let (x0, x1) = (a.x.min(b.x) - 2.0, a.x.max(b.x) + 2.0);
    let (z0, z1) = (a.z.min(b.z) - 2.0, a.z.max(b.z) + 2.0);
    let mut top = 0.0f32;
    for island in islands {
        let ab = island.aabb();
        if ab.max.x < x0 || ab.min.x > x1 || ab.max.z < z0 || ab.min.z > z1 {
            continue;
        }
        let [ox, oz] = island.offset;
        let ds = &island.layout.districts;
        let mut i = 0usize;
        while i < ds.len() {
            let d = &ds[i];
            let r = d.rect;
            let miss = ox + r.x1 < x0 || ox + r.x0 > x1 || oz + r.z1 < z0 || oz + r.z0 > z1;
            if miss || d.top <= top {
                i = d.end as usize;
                continue;
            }
            if d.depth >= 4 || d.end as usize == i + 1 {
                top = top.max(d.top);
                i = d.end as usize;
                continue;
            }
            // its own buildings, then its children
            for bld in &island.layout.buildings[d.first as usize..d.own_end as usize] {
                let r = bld.rect;
                if !(ox + r.x1 < x0 || ox + r.x0 > x1 || oz + r.z1 < z0 || oz + r.z0 > z1) {
                    top = top.max(bld.base + bld.height);
                }
            }
            i += 1;
        }
    }
    top
}

/// Places the islands: the machine in the middle, the local mounts in a
/// ring round it, the remote backends in a ring further out; each ring
/// wide enough for its islands side by side. Returns the offsets.
pub fn place(sides: &[(Ring, f32)]) -> Vec<[f32; 2]> {
    let mut out = vec![[0.0, 0.0]; sides.len()];
    let gap = 60.0;
    let hw: Vec<usize> = (0..sides.len())
        .filter(|&i| sides[i].0 == Ring::Hardware)
        .collect();
    let mut inner = 0.0f32;
    for &i in &hw {
        let s = sides[i].1;
        out[i] = [-s * 0.5, -s * 0.5];
        inner = inner.max(s * 0.5);
    }
    for ring in [Ring::System, Ring::Local, Ring::Remote] {
        let members: Vec<usize> = (0..sides.len()).filter(|&i| sides[i].0 == ring).collect();
        if members.is_empty() {
            continue;
        }
        let widest = members.iter().map(|&i| sides[i].1).fold(0.0, f32::max);
        // (the half-diagonals side by side round the circle)
        let around: f32 = members
            .iter()
            .map(|&i| sides[i].1 * std::f32::consts::SQRT_2 + gap)
            .sum();
        let radius = (inner + gap + widest * 0.75).max(around / std::f32::consts::TAU);
        let mut angle = -std::f32::consts::FRAC_PI_2;
        for &i in &members {
            let s = sides[i].1;
            let share = (s * std::f32::consts::SQRT_2 + gap) / (radius * std::f32::consts::TAU);
            let a = angle + share * std::f32::consts::PI;
            let (cx, cz) = (radius * a.cos(), radius * a.sin());
            out[i] = [cx - s * 0.5, cz - s * 0.5];
            angle += share * std::f32::consts::TAU;
        }
        inner = radius + widest * 0.75;
    }
    out
}

/// The light from a disk on the machine's island to an island: a thin,
/// turned box at the ground.
pub fn beam(from: Vec3, to: Vec3, color: u32) -> Instance {
    let d = to - from;
    let len = (d.x * d.x + d.z * d.z).sqrt();
    let angle = d.z.atan2(d.x);
    // the shader turns x into the direction (cos, sin) of the angle
    Instance::new(
        Shape::Beam,
        vec3(from.x, 0.25, from.z),
        vec3(len, 0.5, 1.2),
        color,
        0.8,
        0,
    )
    .turned(-angle)
}

/// The world position of node `id`'s building, block or district.
pub fn node_box(island: &IslandCity, id: NodeId) -> Option<Aabb> {
    let [ox, oz] = island.offset;
    let off = vec3(ox, 0.0, oz);
    match island.layout.placed.get(id as usize)? {
        Placed::Building(b) => {
            let mut a = island.boxes[*b as usize];
            a.min += off;
            a.max += off;
            Some(a)
        }
        Placed::District(d) => {
            let dist = &island.layout.districts[*d as usize];
            let r = dist.rect;
            Some(Aabb {
                min: vec3(ox + r.x0, dist.floor, oz + r.z0),
                max: vec3(
                    ox + r.x1,
                    dist.top.max(dist.floor + dist.block_height),
                    oz + r.z1,
                ),
            })
        }
        Placed::Nowhere => None,
    }
}

/// The node or its nearest ancestor that the layout placed.
pub fn placed_ancestor(island: &IslandCity, tree: &Tree, id: NodeId) -> Option<NodeId> {
    let mut at = id;
    while at != crate::tree::NONE {
        if island
            .layout
            .placed
            .get(at as usize)
            .is_some_and(|p| *p != Placed::Nowhere)
        {
            return Some(at);
        }
        at = tree.get(at)?.parent;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::{Params, layout, snapshot};
    use crate::math::Mat4;
    use crate::tree::{Entry, Kind};
    use std::ffi::OsStr;

    fn island_of(files: usize) -> (Tree, IslandCity) {
        let mut t = Tree::new(OsStr::new("/"), 0);
        for e in crate::walk::synthetic_entries(files, 1) {
            t.push(e);
        }
        for n in &mut t.nodes {
            if n.kind == Kind::Dir {
                n.listing = Listing::Listed;
            }
        }
        let l = Arc::new(layout(&snapshot(&t), &Params::default()));
        let boxes = Arc::new(boxes_of(&l));
        let bvh = Arc::new(Bvh::build(&boxes));
        let mut c = IslandCity::new(Ring::Local, l, bvh, boxes);
        c.rebuild(&crate::theme::MATRIX);
        (t, c)
    }

    fn view(eye: Vec3, at: Vec3) -> Frustum {
        let f = (at - eye).normalized();
        let v = Mat4::look_to(eye, f, Vec3::Y);
        let p = Mat4::perspective_reversed_infinite(1.0, 1.6, 0.1);
        Frustum::from_view_proj(&p.mul(&v))
    }

    #[test]
    fn a_view_held_near_a_threshold_keeps_its_districts_forms() {
        // the eye trembling (a hand on the mouse, the adaptive knob moving
        // by a few per cent): no district flips between a block and its
        // buildings from one frame to the next
        let (_, mut c) = island_of(20_000);
        let center = c.center();
        let eye = center + vec3(0.0, 700.0, 1600.0);
        let mut set = FrameSet::default();
        let base = Lod::default();
        select(&mut [&mut c], eye, &view(eye, center), &base, &mut set);
        let first = c.collapsed.clone();
        assert!(!first.is_empty());
        let mut flips = 0;
        for k in 0..40 {
            let wobble = if k % 2 == 0 { 1.06 } else { 0.94 };
            let lod = Lod {
                collapse: base.collapse * wobble,
                ..base
            };
            let e = eye + vec3(0.0, if k % 2 == 0 { 3.0 } else { -3.0 }, 0.0);
            let before = c.collapsed.clone();
            select(&mut [&mut c], e, &view(e, center), &lod, &mut set);
            // (the first tremble may settle a district once; after that
            // nothing changes back and forth)
            if k > 0 && c.collapsed != before {
                flips += 1;
            }
        }
        assert_eq!(flips, 0, "districts flipped while the view trembled");
        // a real change of the view still changes them
        let far = eye * 3.0 - center * 2.0;
        select(&mut [&mut c], far, &view(far, center), &base, &mut set);
        assert_ne!(c.collapsed, first);
    }

    #[test]
    fn a_district_grows_into_its_buildings_over_a_few_frames() {
        // a view that comes nearer: the districts that open grow from their
        // block's top (it sinks) over FORM_SECONDS (never all at once), then stand as
        // without the morph; high up the band of no change is wider
        let (_, mut c) = island_of(20_000);
        let center = c.center();
        let far = center + vec3(0.0, 1500.0, 3400.0);
        let near = center + vec3(0.0, 700.0, 1600.0);
        let mut set = FrameSet::default();
        let mut lod = Lod {
            morph: true,
            ..Lod::default()
        };
        select(&mut [&mut c], far, &view(far, center), &lod, &mut set);
        assert!(!set.morphing, "the first look: every form as it is");
        let (mut lowered, mut standing) = (0.0, 0.0);
        let mut steps = 0;
        for k in 1..=20 {
            lod.now = k as f32 * 0.05;
            select(&mut [&mut c], near, &view(near, center), &lod, &mut set);
            let tall: f32 = set
                .opaque
                .iter()
                .filter(|i| i.shape() == Shape::Building as u32)
                .map(|i| i.size[1])
                .sum();
            if k == 2 {
                lowered = tall;
            } else if k == 20 {
                standing = tall;
            }
            if set.morphing {
                steps += 1;
            }
        }
        assert!(
            (lowered - standing).abs() > standing * 0.02,
            "buildings on their way: {lowered} {standing}"
        );
        assert!((5..=9).contains(&steps), "{steps} frames of growing");
        let mut instant = FrameSet::default();
        let (_, mut d) = island_of(20_000);
        select(
            &mut [&mut d],
            far,
            &view(far, center),
            &Lod::default(),
            &mut instant,
        );
        select(
            &mut [&mut d],
            near,
            &view(near, center),
            &Lod::default(),
            &mut instant,
        );
        assert_eq!(set.opaque.len(), instant.opaque.len());
        assert_eq!(set.collapsed, instant.collapsed);
        assert!(hold_at(100.0) < 1.11 && hold_at(2500.0) > 1.24);
    }

    #[test]
    fn far_towers_stand_and_raising_changes_no_level_of_detail() {
        let (_, mut c) = island_of(20_000);
        let center = c.center();
        let eye = center + vec3(0.0, 900.0, 2200.0);
        let lod = Lod::default();
        let mut flat = FrameSet::default();
        select(&mut [&mut c], eye, &view(eye, center), &lod, &mut flat);
        let collapsed = flat.collapsed;
        assert!(collapsed > 0, "some districts far enough to be blocks");
        // the collapsed districts' towers are drawn over their blocks
        let blocks = flat
            .opaque
            .iter()
            .filter(|i| i.shape() == Shape::Block as u32)
            .count();
        let towers_possible: usize = c
            .collapsed
            .iter()
            .map(|&d| {
                let t = c.layout.districts[d as usize].tall;
                (t.1 - t.0) as usize
            })
            .sum();
        assert!(blocks > 0 && towers_possible > 0);
        let buildings = flat
            .opaque
            .iter()
            .filter(|i| i.shape() == Shape::Building as u32)
            .count();
        assert!(buildings > 0, "towers over the far blocks");
        // raised roofs (the shader's stretch): the same choice of what is
        // a block and what opens - only the culling is taller
        let raised = Lod {
            raise: crate::render::Raise {
                look: crate::render::far_look(c.side(), c.layout.top),
                eye,
                ..crate::render::Raise::NONE
            },
            ..lod
        };
        let mut tall = FrameSet::default();
        select(&mut [&mut c], eye, &view(eye, center), &raised, &mut tall);
        // (a few more pass the culling: their raised roofs reach the view)
        assert!(tall.collapsed >= collapsed && tall.collapsed <= collapsed + collapsed / 10 + 2);
        assert!(tall.districts_drawn >= flat.districts_drawn);
        assert!(tall.districts_drawn <= flat.districts_drawn + flat.districts_drawn / 10 + 2);
        assert!(tall.opaque.len() >= flat.opaque.len());
        assert!(tall.opaque.len() <= flat.opaque.len() + flat.opaque.len() / 10);
    }

    #[test]
    fn far_away_collapses_near_opens() {
        let (_, mut c) = island_of(20_000);
        let center = c.center();
        let lod = Lod::default();
        let mut far = FrameSet::default();
        let eye_far = center + vec3(0.0, 20_000.0, 20_000.0);
        select(
            &mut [&mut c],
            eye_far,
            &view(eye_far, center),
            &lod,
            &mut far,
        );
        let mut near = FrameSet::default();
        let eye_near = center + vec3(0.0, 40.0, 60.0);
        select(
            &mut [&mut c],
            eye_near,
            &view(eye_near, center),
            &lod,
            &mut near,
        );
        assert!(far.opaque.len() < 200, "far: {}", far.opaque.len());
        assert!(
            near.opaque.len() > far.opaque.len() * 5,
            "near {} far {}",
            near.opaque.len(),
            far.opaque.len()
        );
        // all from above: the whole island, every building of the open districts
        let mut all = FrameSet::default();
        let lod_all = Lod {
            collapse: 0.0,
            ..lod
        };
        let eye_top = center + vec3(0.0, 3000.0, 1.0);
        select(
            &mut [&mut c],
            eye_top,
            &view(eye_top, center),
            &lod_all,
            &mut all,
        );
        let buildings = all
            .opaque
            .iter()
            .filter(|i| i.shape() == Shape::Building as u32)
            .count();
        assert_eq!(buildings, c.layout.buildings.len());
        assert!(c.collapsed.iter().all(|&d| d > 0));
    }

    #[test]
    fn behind_the_camera_nothing_is_drawn() {
        let (_, mut c) = island_of(2000);
        let center = c.center();
        let eye = center + vec3(0.0, 10.0, 5000.0);
        let away = eye + vec3(0.0, 0.0, 10.0);
        let mut f = FrameSet::default();
        select(
            &mut [&mut c],
            eye,
            &view(eye, away),
            &Lod::default(),
            &mut f,
        );
        assert!(f.opaque.is_empty());
    }

    #[test]
    fn picking_finds_the_building_under_the_ray() {
        let (t, mut c) = island_of(3000);
        // the tallest building, from straight above
        let (bi, b) = c
            .layout
            .buildings
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.height.total_cmp(&b.1.height))
            .map(|(i, b)| (i, *b))
            .unwrap();
        let (cx, cz) = b.rect.center();
        let top = vec3(cx, b.base + b.height + 50.0, cz);
        let mut f = FrameSet::default();
        let lod = Lod {
            collapse: 0.0,
            ..Default::default()
        };
        select(
            &mut [&mut c],
            top,
            &view(top, top - vec3(0.0, 1.0, 0.001)),
            &lod,
            &mut f,
        );
        let ray = Ray {
            origin: top,
            dir: vec3(0.0, -1.0, 0.0),
        };
        let hit = pick(&[&c], &ray, &crate::render::Raise::NONE).unwrap();
        assert_eq!(hit.node, b.node);
        assert!((hit.t - 50.0).abs() < 1e-2);
        assert!(t.get(hit.node).is_some());
        assert!(!c.hidden(bi as u32));
        // inside it is solid; high above is not
        assert!(solid(&[&c], vec3(cx, b.base + b.height * 0.5, cz)));
        assert!(!solid(&[&c], top));
        // a flight over it clears it
        assert!(
            ceiling(&[&c], vec3(cx - 5.0, 0.0, cz), vec3(cx + 5.0, 0.0, cz)) >= b.base + b.height
        );
        // the ground under an empty spot: a district
        let miss = Ray {
            origin: vec3(-100.0, 10.0, -100.0),
            dir: vec3(0.0, -1.0, 0.0),
        };
        assert!(pick(&[&c], &miss, &crate::render::Raise::NONE).is_none());
    }

    #[test]
    fn hidden_follows_the_collapsed_ranges() {
        let (_, mut c) = island_of(3000);
        let ds = c.layout.districts.clone();
        let d = (1..ds.len())
            .find(|&i| ds[i].sub_end > ds[i].first + 2)
            .unwrap();
        c.collapsed = vec![d as u32];
        assert!(c.hidden(ds[d].first));
        assert!(c.hidden(ds[d].sub_end - 1));
        assert!(!c.hidden(ds[d].sub_end));
        if ds[d].first > 0 {
            assert!(!c.hidden(ds[d].first - 1));
        }
    }

    #[test]
    fn islands_do_not_overlap() {
        let mut sides = vec![(Ring::Hardware, 220.0)];
        for s in [2000.0, 40.0, 300.0, 300.0, 90.0, 1200.0] {
            sides.push((Ring::Local, s));
        }
        for s in [500.0, 30.0] {
            sides.push((Ring::Remote, s));
        }
        let at = place(&sides);
        for i in 0..sides.len() {
            for j in i + 1..sides.len() {
                let (a, b) = (at[i], at[j]);
                let (sa, sb) = (sides[i].1, sides[j].1);
                let apart = a[0] + sa <= b[0]
                    || b[0] + sb <= a[0]
                    || a[1] + sa <= b[1]
                    || b[1] + sb <= a[1];
                assert!(apart, "{i} and {j} overlap: {a:?} {sa} / {b:?} {sb}");
            }
        }
    }

    #[test]
    fn instances_pack_their_bits() {
        let i = Instance::new(
            Shape::Pillar,
            Vec3::ZERO,
            vec3(1.0, 2.0, 3.0),
            0xff00ff00,
            1.0,
            flags::UNREAD,
        )
        .turned(std::f32::consts::PI);
        assert_eq!(i.shape(), Shape::Pillar as u32);
        assert_eq!((i.info >> 8) & 0xff, 255);
        assert_eq!(i.info & flags::UNREAD, flags::UNREAD);
        assert_eq!(i.info >> 16, 32768);
        assert_eq!(std::mem::size_of::<Instance>(), 32);
        let _ = Entry {
            parent: 0,
            name: OsStr::new("x").into(),
            kind: Kind::File,
            size: 0,
            alloc: 0,
            mtime: 0,
        };
    }

    #[test]
    fn a_change_of_look_morphs_heights_and_colours_never_jumps() {
        let (t, mut c) = island_of(3000);
        let true_size = Arc::new(layout(
            &snapshot(&t),
            &Params {
                size: crate::layout::SizeMode::True,
                ..Params::default()
            },
        ));
        let to = Arc::new(make_instances_as(
            &true_size,
            Ring::Local,
            c.offset,
            &crate::theme::MATRIX,
            ColorMode::Access,
        ));
        let from = c.inst.clone();
        c.morph_to(to.clone(), 10.0);
        // at its start: what was shown
        assert_eq!(c.inst.buildings[5].size[1], from.buildings[5].size[1]);
        // half way: between, for heights and colours
        assert!(c.step_morph(10.0 + MORPH_SECONDS * 0.5));
        let changed = (0..from.buildings.len())
            .find(|&k| (from.buildings[k].size[1] - to.buildings[k].size[1]).abs() > 1.0)
            .expect("a height that changes");
        let (a, b, m) = (
            from.buildings[changed].size[1],
            to.buildings[changed].size[1],
            c.inst.buildings[changed].size[1],
        );
        assert!((m - a) * (b - m) > 0.0, "{a} {m} {b}");
        // and the frame after the end: the new look itself
        assert!(c.step_morph(10.0 + MORPH_SECONDS + 0.01));
        assert!(c.morph.is_none());
        assert!(Arc::ptr_eq(&c.inst, &to));
        assert!(!c.step_morph(20.0));
        // other boxes (another layout): no morph, the new ones at once
        let (_, other) = island_of(500);
        c.morph_to(other.inst.clone(), 30.0);
        assert!(c.morph.is_none());
    }

    #[test]
    fn the_access_view_colours_whose_it_is_and_what_you_may() {
        use crate::tree::{Me, Perm};
        let me = Me::current();
        let mut t = Tree::new(OsStr::new("/"), 0);
        for (name, mode, uid) in [
            ("mine", 0o100644u32, me.uid),
            ("roots-private", 0o100600, 0),
            ("setuid", 0o104755, 0),
        ] {
            t.push_with(
                Entry {
                    parent: 0,
                    name: OsStr::new(name).into(),
                    kind: Kind::File,
                    size: 1000,
                    alloc: 1000,
                    mtime: 0,
                },
                Perm::unix(mode, uid, 0, Kind::File, me),
            );
        }
        t.nodes[0].listing = Listing::Listed;
        let l = layout(&snapshot(&t), &Params::default());
        let by = |mode| make_instances_as(&l, Ring::Local, [0.0, 0.0], &crate::theme::MATRIX, mode);
        let (typed, access) = (by(ColorMode::Type), by(ColorMode::Access));
        let at = |name: &str| {
            let id = t
                .nodes
                .iter()
                .position(|n| &*n.name == OsStr::new(name))
                .unwrap();
            let Placed::Building(b) = l.placed[id] else {
                panic!()
            };
            b as usize
        };
        let color = |i: &IslandInstances, name| i.buildings[at(name)].color;
        assert_eq!(
            color(&access, "setuid"),
            pack_color(crate::theme::ACCESS_SETID)
        );
        if me.uid != 0 {
            // (root reads everything: nothing is dim for root)
            let mine = color(&access, "mine");
            let private = color(&access, "roots-private");
            assert_ne!(mine, private);
            // what you cannot read: an amber edge in every view
            assert!(typed.buildings[at("roots-private")].info & flags::DENIED != 0);
            assert!(access.buildings[at("roots-private")].info & flags::DENIED != 0);
            assert!(typed.buildings[at("mine")].info & flags::DENIED == 0);
        }
        // the type view keeps the types' colours
        assert_eq!(
            color(&typed, "mine"),
            pack_color(crate::theme::MATRIX.type_color(crate::tree::FileType::Other))
        );
    }
}
