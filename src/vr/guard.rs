//! The flash guard in VR (docs/FLASH_SAFETY.md, "In VR"): the window's
//! guard ([`crate::flash::FlashGuard`]) on the head's angular grid
//! ([`super::angular`]), once for each eye.
//!
//! - **Both eyes are measured**, each on the same grid of the head's
//!   angles (a cell either eye does not see takes the other's measure; one
//!   neither sees, black): a field transits if it transits in either eye.
//! - **A field is 10 degrees** each way wherever it is, not a third of the
//!   picture.
//! - **One veil for both eyes**: the larger of the two guards' veils, laid
//!   on each eye at the same angles of the head (a veil on one eye only
//!   would set the eyes against each other - binocular rivalry) - at its
//!   strongest, 95 %, from the first.
//! - **The head's turn is told exactly** from its pose
//!   ([`super::angular::HeadGrid::known_motion`]): the world turning in the
//!   picture as the head turns changes nothing "in place"; a strobe in the
//!   world does. The veil itself is turned with the head between the frame
//!   measured and the frame it lies on, so it stays on what it calms.
//! - **Every frame** is taken, at the headset's rate (72, 90, 120 Hz):
//!   there is no 60 Hz display to stand in for, and no 60 Hz blend.
//! - Nothing is drawn after it: the panels, the comfort vignette and the
//!   fades are in the picture it measures (no compositor layers).

use super::angular::{EyeView, HeadGrid};
use super::pose::Quat;
use crate::flash::{FlashGuard, Grid, Over};
use crate::math::Vec3;

/// The head's turn from which the view counts as moving (degrees a
/// second): below it - a head held still, the tracker's own tremor -
/// the guard's rules for a still view hold (a flash building up over a
/// few frames too).
pub const MOVING_DEG_S: f32 = 4.0;
/// How long the view still counts as moving after the head slowed below
/// that (s): a head shaken turns back through stillness for a few frames,
/// while what it swept in the last tenth of a second is still counted (as
/// the window's motion is eased out).
pub const MOVING_HOLD: f32 = 0.25;

/// One eye's measure of a frame on the head's grid (each cell: its mean
/// relative luminance, saturated-red value, top and bottom halves, and the
/// share of it the eye sees, 0..1).
#[derive(Clone, Debug, Default)]
pub struct EyeCells {
    pub lum: Vec<f32>,
    pub red: Vec<f32>,
    pub top: Vec<f32>,
    pub bottom: Vec<f32>,
    pub seen: Vec<f32>,
}

impl EyeCells {
    pub fn blank(n: usize) -> EyeCells {
        EyeCells {
            lum: vec![0.0; n],
            red: vec![0.0; n],
            top: vec![0.0; n],
            bottom: vec![0.0; n],
            seen: vec![0.0; n],
        }
    }

    fn len_ok(&self, n: usize) -> bool {
        [&self.lum, &self.red, &self.top, &self.bottom, &self.seen]
            .iter()
            .all(|v| v.len() >= n)
    }
}

/// A cell counts as seen by an eye from this share of it.
const SEEN: f32 = 0.5;

/// The veil in VR is laid at its strongest from the first: the window's
/// guard veils 85 % from four transitions in a second and 95 % from six;
/// in a headset - the whole field of view, the periphery more sensitive,
/// the head turning a pattern under the veil past the eye - 85 % left a
/// strobe's residue swinging by WCAG's 0.1 (tests/vr_flash.rs: a
/// checkerboard behind a turning head read C 7 so). The window's levels
/// scaled so its first is 95 %, its soft edges with them.
const VEIL_SCALE: f32 = 0.95 / 0.85;
const VEIL_MOST: f32 = 0.95;
/// How far (cells, degrees) the veil laid reaches round what the guards
/// veil while the view moves: half a field.
const SPREAD: usize = 5;

/// `v` on a grid `w` x `h`, each cell the most within `r` cells each way.
fn spread(v: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let mut across = vec![0.0f32; v.len()];
    for y in 0..h {
        for x in 0..w {
            let (a, b) = (x.saturating_sub(r), (x + r).min(w - 1));
            across[y * w + x] = v[y * w + a..=y * w + b].iter().copied().fold(0.0, f32::max);
        }
    }
    let mut out = vec![0.0f32; v.len()];
    for y in 0..h {
        let (a, b) = (y.saturating_sub(r), (y + r).min(h - 1));
        for x in 0..w {
            out[y * w + x] = (a..=b).map(|yy| across[yy * w + x]).fold(0.0, f32::max);
        }
    }
    out
}

/// How fast a veil carried with the world goes (a second's share: as the
/// guard's own veil goes, over about two seconds).
const VEIL_FADE: f32 = 0.5;

/// The guard of both eyes.
#[derive(Clone, Debug)]
pub struct StereoGuard {
    pub head: HeadGrid,
    eyes: [FlashGuard; 2],
    /// Per cell of the head's grid: the veil (0..0.95), the larger of the
    /// two eyes'.
    pub veil: Vec<f32>,
    /// The veil before it is spread while the view moves: what is carried
    /// with the world to the next frame.
    base: Vec<f32>,
    /// The head's turn (in the world) at the frame last measured.
    measured: Option<Quat>,
    /// How many times a field reached the veil in either eye.
    pub engaged: u64,
    /// The cells' directions (made once).
    cell_dirs: std::sync::Arc<Vec<Vec3>>,
    /// How long the head's turn still counts as moving (s).
    turn_hold: f32,
    raster: VeilRaster,
    /// The frames before: the head's turn then and how long before this
    /// one each was (s), newest last - a change "in place" is told
    /// against the one about [`BACK`] before (review 12, H-1).
    past: std::collections::VecDeque<(Quat, f32)>,
}

/// How far back a change "in place" is told (s): the 40 ms in which a
/// field's cells changing count as at the same time. A flash that rises
/// over several frames - a sine, a ramp of 100 ms - changes a cell little
/// from one frame to the next at 90 or 120 Hz, and much over 40 ms.
pub const BACK: f32 = 0.04;

/// The veil as the guard made it last: what the eyes' veil textures are
/// made from (the guard can run on a thread of its own: this is what it
/// hands over).
#[derive(Clone, Debug)]
pub struct Veil {
    pub head: HeadGrid,
    /// Per cell of the head's grid (0..0.95).
    pub veil: Vec<f32>,
    /// The head's turn in the world at the frame it was made from.
    pub measured: Option<Quat>,
    /// How many times a field reached the veil (either eye), so far.
    pub engaged: u64,
}

impl Veil {
    pub fn active(&self) -> bool {
        self.veil.iter().any(|v| *v > 0.01)
    }
}

/// Lays a [`Veil`] on an eye's veil texture: each texel's direction in the
/// head made once for an eye's angles and its texture's grid, the veil
/// turned with the head from the frame measured to now.
#[derive(Clone, Debug, Default)]
pub struct VeilRaster {
    texel_dirs: Vec<(EyeView, Grid, Vec<Vec3>)>,
}

impl VeilRaster {
    /// The veil for one eye's picture on the renderer's grid of it (`grid`:
    /// cells across and down its picture - [`crate::flash::grid_for`] of
    /// its size), as bytes row by row: each cell takes the veil at its
    /// direction - turned from the frame measured to the head's turn `now`,
    /// so it stays on the world it calms - read between the head grid's
    /// cells. Both eyes get the same veil at the same angles.
    pub fn for_eye(&mut self, v: &Veil, eye: &EyeView, now: Quat, grid: Grid) -> Vec<u8> {
        let (gw, gh) = (grid.w.max(1), grid.h.max(1));
        let mut out = vec![0u8; gw * gh];
        if !v.active() {
            return out;
        }
        let then = v.measured.unwrap_or(now);
        // (a direction d of the head now was then^-1 * now * d then)
        let delta = then.conj().mul(now.normalized()).normalized();
        let k = match self
            .texel_dirs
            .iter()
            .position(|(e, g, _)| e == eye && *g == grid)
        {
            Some(k) => k,
            None => {
                let dirs = (0..gw * gh)
                    .map(|i| {
                        let uv = [
                            ((i % gw) as f32 + 0.5) / gw as f32,
                            ((i / gw) as f32 + 0.5) / gh as f32,
                        ];
                        eye.head_dir_of_uv(uv)
                    })
                    .collect();
                // (two eyes, now and then another view: a few kept)
                if self.texel_dirs.len() >= 4 {
                    self.texel_dirs.remove(0);
                }
                self.texel_dirs.push((*eye, grid, dirs));
                self.texel_dirs.len() - 1
            }
        };
        for (o, d) in out.iter_mut().zip(&self.texel_dirs[k].2) {
            let x = v
                .head
                .sample(&v.veil, v.head.place_of(delta.rotate(*d)))
                .unwrap_or(0.0);
            *o = (x.clamp(0.0, 1.0) * 255.0) as u8;
        }
        out
    }
}

impl StereoGuard {
    pub fn new(head: HeadGrid) -> StereoGuard {
        let grid = head.grid();
        StereoGuard {
            head,
            eyes: [0, 1].map(|_| {
                let mut g = FlashGuard::per_frame(grid);
                g.keeps_history = true;

                g
            }),
            veil: vec![0.0; head.n()],
            base: vec![0.0; head.n()],
            measured: None,
            engaged: 0,
            cell_dirs: std::sync::Arc::new(head.cell_dirs()),
            turn_hold: 0.0,
            raster: VeilRaster::default(),
            past: std::collections::VecDeque::new(),
        }
    }

    pub fn grid(&self) -> Grid {
        self.head.grid()
    }

    /// Whether a veil lies anywhere now.
    pub fn active(&self) -> bool {
        self.veil.iter().any(|v| *v > 0.01)
    }

    /// The head's turn in the world at the frame the veil was made from.
    pub fn measured_at(&self) -> Option<Quat> {
        self.measured
    }

    /// One frame measured in both eyes (`cells[0]` left, `[1]` right) with
    /// the head turned `head` in the world then (its pose and the turn of
    /// the place it stands in), `dt` seconds after the last; `moving`: the
    /// view travels (a flight, a teleport, a snap turn: what the turn does
    /// not tell) - the head's own turn sets it too, from [`MOVING_DEG_S`].
    pub fn update(&mut self, cells: [&EyeCells; 2], head: Quat, moving: bool, dt: f32) -> &[f32] {
        let n = self.head.n();
        if !cells.iter().all(|c| c.len_ok(n)) || !head.is_finite() {
            return &self.veil;
        }
        let head = head.normalized();
        // (the frames before aged by this one's dt; the one about 40 ms back
        // - or the oldest kept - is what a change is told against)
        for p in self.past.iter_mut() {
            p.1 += dt.max(0.0);
        }
        let back = self
            .past
            .iter()
            .rev()
            .position(|p| p.1 >= BACK * 0.9)
            .map_or(self.past.len(), |k| k + 1);
        let then = (back >= 1)
            .then(|| self.past.len().checked_sub(back))
            .flatten()
            .map(|k| self.past[k].0);
        let known = then.map(|then| self.head.known_motion_of(&self.cell_dirs, then, head));
        // (every frame kept: where each cell's picture lay then - a swing
        // is told against the frame of its extreme, H-1)
        let past_of: std::sync::Arc<dyn crate::flash::KnownPast> =
            std::sync::Arc::new(HeadPast::new(
                self.head,
                self.cell_dirs.clone(),
                head,
                self.past.iter().map(|p| p.0),
            ));
        let fast = self
            .measured
            .is_some_and(|then| dt > 0.0 && then.angle_to(head).to_degrees() / dt > MOVING_DEG_S);
        self.turn_hold = if fast {
            MOVING_HOLD
        } else {
            (self.turn_hold - dt.max(0.0)).max(0.0)
        };
        let turning = self.turn_hold > 0.0;
        // (a cell one eye does not see: the other's measure - it is the
        // same world there; neither: black)
        let fill = |k: usize| -> [Vec<f32>; 4] {
            let (me, other) = (cells[k], cells[1 - k]);
            let pick = |a: &[f32], b: &[f32]| -> Vec<f32> {
                (0..n)
                    .map(|i| {
                        if me.seen[i] >= SEEN {
                            a[i]
                        } else if other.seen[i] >= SEEN {
                            b[i]
                        } else {
                            0.0
                        }
                    })
                    .collect()
            };
            [
                pick(&me.lum, &other.lum),
                pick(&me.red, &other.red),
                pick(&me.top, &other.top),
                pick(&me.bottom, &other.bottom),
            ]
        };
        let cover = vec![0.0f32; n];
        for k in 0..2 {
            let [lum, red, top, bottom] = fill(k);
            let g = &mut self.eyes[k];
            g.known = known.clone();
            g.known_back = back.max(1);
            g.known_past = Some(past_of.clone());
            g.moving = moving || turning;
            let before = g.engaged;
            g.update_over(
                &lum,
                &red,
                Some(Over {
                    top: &top,
                    bottom: &bottom,
                    cover: &cover,
                }),
                dt,
            );
            self.engaged += g.engaged - before;
        }
        // (the veil made before, carried with the world as the head turns:
        // read where that part of the world lay in the last frame, between
        // its cells - going as a veil goes, over two seconds. The eyes'
        // guards keep their veil on the head's cells; with the head looking
        // about, a veil fixed to the head swung off a patch flashing in the
        // world and showed its edges - C 6 - 7 in the world with the veil
        // on. Only more veil, never less)
        let carried: Option<Vec<f32>> = self.measured.filter(|_| self.active()).map(|then| {
            let fade = dt.max(0.0) * VEIL_FADE;
            self.head
                .known_motion_of(&self.cell_dirs, then, head)
                .iter()
                .map(|p| {
                    p.and_then(|p| self.head.sample(&self.base, p))
                        .map_or(0.0, |v| (v - fade).max(0.0))
                })
                .collect()
        });
        for i in 0..n {
            let v = self.eyes[0].veil[i].max(self.eyes[1].veil[i]);
            self.base[i] = (v * VEIL_SCALE).min(VEIL_MOST);
            if let Some(c) = &carried {
                self.base[i] = self.base[i].max(c[i]);
            }
        }
        // (while the head turns, the veil laid reaches half a field
        // further round what the guards veil: a flash the size of a field,
        // its edges swept across the fields' grid by the head, engaged the
        // fields it filled and flickered at its edges - review 12
        // confirmation, L-5. Only more veil; the veil carried on is the
        // guards' own, never grown frame by frame)
        if turning && self.base.iter().any(|v| *v > 0.0) {
            self.veil = spread(&self.base, self.head.w, self.head.h, SPREAD);
        } else {
            self.veil.copy_from_slice(&self.base);
        }
        self.measured = Some(head);
        self.past.push_back((head, 0.0));
        while self.past.len() > crate::flash::HISTORY {
            self.past.pop_front();
        }
        &self.veil
    }

    /// The veil as made now (to hand to the frames' thread).
    pub fn snapshot(&self) -> Veil {
        Veil {
            head: self.head,
            veil: self.veil.clone(),
            measured: self.measured,
            engaged: self.engaged,
        }
    }

    /// The veil for one eye's picture ([`VeilRaster::for_eye`] of the veil
    /// now).
    pub fn veil_for_eye(&mut self, eye: &EyeView, now: Quat, grid: Grid) -> Vec<u8> {
        let v = Veil {
            head: self.head,
            veil: std::mem::take(&mut self.veil),
            measured: self.measured,
            engaged: self.engaged,
        };
        let out = self.raster.for_eye(&v, eye, now, grid);
        self.veil = v.veil;
        out
    }
}

/// Relative luminance of linear RGB (WCAG; as post.wgsl's `luma`).
pub fn luminance(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// The saturated-red value of linear RGB (WCAG 2.3.2, as post.wgsl's).
pub fn red_value(c: [f32; 3]) -> f32 {
    let s = c[0] + c[1] + c[2];
    if s > 0.0 && c[0] / s >= 0.8 {
        320.0 * (c[0] - c[1] - c[2]).max(0.0)
    } else {
        0.0
    }
}

/// Taps a cell's side (the GPU's measure, measure.wgsl, takes as many).
pub const TAPS: usize = 12;

/// One eye's measure on the head's grid, as the GPU makes it (measure.wgsl;
/// the tests' reference): `pixel(uv)` the eye's picture as shown (linear
/// RGB) at a place of it. Each cell: `TAPS` x `TAPS` taps evenly in its
/// angles, each to its place in the eye's picture.
pub fn measure(head: &HeadGrid, eye: &EyeView, pixel: &dyn Fn([f32; 2]) -> [f32; 3]) -> EyeCells {
    measure_with(head, eye, TAPS, pixel)
}

/// [`measure`] with `taps` x `taps` taps a cell (the tests: fewer).
pub fn measure_with(
    head: &HeadGrid,
    eye: &EyeView,
    taps: usize,
    pixel: &dyn Fn([f32; 2]) -> [f32; 3],
) -> EyeCells {
    let taps = taps.max(2);
    let n = head.n();
    let mut out = EyeCells::blank(n);
    for i in 0..n {
        let (cx, cy) = ((i % head.w) as f32, (i / head.w) as f32);
        let (mut l, mut top, mut bottom, mut red) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let (mut seen, mut seen_top, mut seen_bottom) = (0usize, 0usize, 0usize);
        for ty in 0..taps {
            for tx in 0..taps {
                let p = [
                    cx + (tx as f32 + 0.5) / taps as f32,
                    cy + (ty as f32 + 0.5) / taps as f32,
                ];
                let Some(uv) = eye.uv_of_head_dir(head.dir_at(p)) else {
                    continue;
                };
                if !(0.0..=1.0).contains(&uv[0]) || !(0.0..=1.0).contains(&uv[1]) {
                    continue;
                }
                let c = pixel(uv);
                let v = luminance(c);
                l += v;
                red += red_value(c);
                seen += 1;
                if ty < taps / 2 {
                    top += v;
                    seen_top += 1;
                } else {
                    bottom += v;
                    seen_bottom += 1;
                }
            }
        }
        if seen > 0 {
            let s = seen as f32;
            out.lum[i] = l / s;
            out.red[i] = red / s;
            out.top[i] = if seen_top > 0 {
                top / seen_top as f32
            } else {
                l / s
            };
            out.bottom[i] = if seen_bottom > 0 {
                bottom / seen_bottom as f32
            } else {
                l / s
            };
            out.seen[i] = s / (taps * taps) as f32;
        }
    }
    out
}

/// Where each cell's picture lay in the frames the eyes' guards keep: the
/// head's turn from each frame's to this one's (`turns` oldest first, as
/// the guards keep their frames).
#[derive(Debug)]
struct HeadPast {
    head: HeadGrid,
    dirs: std::sync::Arc<Vec<Vec3>>,
    turns: Vec<Quat>,
}

impl HeadPast {
    fn new(
        head: HeadGrid,
        dirs: std::sync::Arc<Vec<Vec3>>,
        now: Quat,
        then: impl Iterator<Item = Quat>,
    ) -> HeadPast {
        // (a direction d of the head now is the world's now * d; in the
        // head as it was: then^-1 * now * d)
        let turns = then.map(|t| t.conj().mul(now).normalized()).collect();
        HeadPast { head, dirs, turns }
    }
}

impl crate::flash::KnownPast for HeadPast {
    fn place(&self, back: usize, cell: usize) -> Option<[f32; 2]> {
        let turn = *self.turns.get(self.turns.len().checked_sub(back)?)?;
        let d = *self.dirs.get(cell)?;
        let p = self.head.place_of(turn.rotate(d));
        self.head.on_grid(p).then_some(p)
    }

    fn frames(&self) -> usize {
        self.turns.len()
    }
}

#[cfg(test)]
mod tests {
    use super::super::angular::{dir_of, typical_eyes};
    use super::*;
    use crate::math::Vec3;

    /// A world of light by direction (linear grey).
    type World = dyn Fn(Vec3, f32) -> f32;

    /// The frames kept are read where each cell's picture lay in each - the
    /// same places as the known motion from that frame (H-1).
    #[test]
    fn the_frames_kept_are_read_where_the_picture_lay() {
        use crate::flash::KnownPast;
        let hg = HeadGrid::for_eyes(&typical_eyes(0.0));
        let dirs = std::sync::Arc::new(hg.cell_dirs());
        let now = Quat::yaw(0.2);
        let then = [Quat::yaw(0.05), Quat::yaw(0.1), Quat::yaw(0.18)];
        let p = HeadPast::new(hg, dirs, now, then.into_iter());
        assert_eq!(p.frames(), 3);
        for (back, t) in [(3, then[0]), (2, then[1]), (1, then[2])] {
            let m = hg.known_motion(t, now);
            for i in (0..hg.n()).step_by(97) {
                match (p.place(back, i), m[i]) {
                    (Some(a), Some(b)) => {
                        assert!((a[0] - b[0]).abs() < 1e-4 && (a[1] - b[1]).abs() < 1e-4)
                    }
                    (a, b) => assert_eq!(a.is_some(), b.is_some()),
                }
            }
        }
        assert!(p.place(4, 0).is_none() && p.place(0, 0).is_none());
    }

    /// Runs the guard over `seconds` at `fps`, the head turned by
    /// `head(t)`; the world's light `world(dir, t)`. Returns the guard.
    fn run(
        eyes: &[EyeView; 2],
        fps: f32,
        seconds: f32,
        head: &dyn Fn(f32) -> Quat,
        world: &World,
    ) -> StereoGuard {
        let g = HeadGrid::for_eyes(eyes);
        let mut guard = StereoGuard::new(g);
        for k in 0..(seconds * fps) as usize {
            let t = k as f32 / fps;
            let q = head(t);
            let cells = [0, 1].map(|e| {
                let eye = eyes[e];
                measure_with(&g, &eye, 4, &|uv| {
                    let v = world(q.rotate(eye.head_dir_of_uv(uv)), t);
                    [v, v, v]
                })
            });
            guard.update([&cells[0], &cells[1]], q, false, 1.0 / fps);
        }
        guard
    }

    /// Bars in the world, 4 degrees each, bright and dark.
    fn bars(d: Vec3, _t: f32) -> f32 {
        let (ax, _) = super::super::angular::angles_of(d);
        if (ax.to_degrees() / 4.0).floor().rem_euclid(2.0) == 0.0 {
            0.6
        } else {
            0.02
        }
    }

    /// A small (coarse) pair of eyes keeps the tests quick.
    fn small_eyes() -> [EyeView; 2] {
        let mut e = typical_eyes(0.0);
        for v in &mut e {
            v.fov.left *= 0.5;
            v.fov.right *= 0.5;
            v.fov.up *= 0.5;
            v.fov.down *= 0.5;
        }
        e
    }

    #[test]
    fn a_strobe_is_veiled_in_both_eyes_alike_at_72_90_and_120_hz() {
        let eyes = small_eyes();
        for fps in [72.0f32, 90.0, 120.0] {
            // the whole world flashing at 6 Hz (12 transitions a second)
            let world = |d: Vec3, t: f32| {
                if ((t * 12.0) as u32).is_multiple_of(2) {
                    bars(d, t)
                } else {
                    0.7
                }
            };
            let mut g = run(&eyes, fps, 1.2, &|_| Quat::IDENTITY, &world);
            assert!(g.engaged > 0 && g.active(), "{fps}");
            // the same veil at the same angles in both eyes
            let grid = Grid {
                w: 40,
                h: 40,
                field: None,
            };
            let [vl, vr] = [0, 1].map(|e| g.veil_for_eye(&eyes[e], Quat::IDENTITY, grid));
            let ahead = dir_of(0.0, 0.0);
            let at = |e: usize, v: &[u8]| {
                let uv = eyes[e].uv_of_head_dir(ahead).unwrap();
                let (x, y) = ((uv[0] * 40.0) as usize, (uv[1] * 40.0) as usize);
                v[y * 40 + x]
            };
            assert!(at(0, &vl) > 200, "{fps}");
            assert!((at(0, &vl) as i32 - at(1, &vr) as i32).abs() <= 3, "{fps}");
        }
    }

    /// A flash only one eye sees (far to the side): both eyes veiled there.
    #[test]
    fn a_flash_one_eye_sees_veils_both() {
        let eyes = typical_eyes(0.0);
        // a band 45..54 degrees to the right - the left eye sees to 43
        let world = |d: Vec3, t: f32| {
            let (ax, _) = super::super::angular::angles_of(d);
            let a = ax.to_degrees();
            if (45.0..54.0).contains(&a) && ((t * 14.0) as u32).is_multiple_of(2) {
                0.8
            } else {
                0.03
            }
        };
        let mut g = run(&eyes, 90.0, 1.0, &|_| Quat::IDENTITY, &world);
        assert!(g.engaged > 0);
        let p = g.head.place_of(dir_of(50f32.to_radians(), 0.0));
        let v = g.head.sample(&g.veil, p).unwrap();
        assert!(v > 0.8, "{v}");
        // (the left eye's veil reaches as far as it sees: its edge, near
        // the band, is veiled too - the veil's soft edge)
        let grid = Grid {
            w: 40,
            h: 40,
            field: None,
        };
        let vl = g.veil_for_eye(&eyes[0], Quat::IDENTITY, grid);
        assert!(vl[20 * 40 + 39] > 100, "{}", vl[20 * 40 + 39]);
    }

    /// The head turning - quickly, back and forth - over a world of bright
    /// and dark bars: everything changes in the picture, nothing in the
    /// world; never veiled. (Without the turn told, the guard sees the bars
    /// sweep past as change.)
    #[test]
    fn a_turning_head_over_a_still_world_is_never_veiled() {
        let eyes = small_eyes();
        for fps in [72.0f32, 90.0, 120.0] {
            // 120 degrees a second, turning back three times a second, with
            // a nod
            let head = |t: f32| {
                let yaw = (t * 3.0 * std::f32::consts::TAU).sin() * 120f32.to_radians()
                    / (3.0 * std::f32::consts::TAU);
                let pitch = (t * 2.0 * std::f32::consts::TAU).sin() * 0.05;
                Quat::yaw(yaw).mul(Quat::from_axis_angle(
                    crate::math::vec3(1.0, 0.0, 0.0),
                    pitch,
                ))
            };
            let g = run(&eyes, fps, 2.0, &head, &bars);
            assert_eq!(g.engaged, 0, "{fps}");
        }
    }

    /// A strobe in the world while the head turns: caught.
    #[test]
    fn a_strobe_behind_a_turning_head_is_caught() {
        let eyes = small_eyes();
        for fps in [72.0f32, 90.0, 120.0] {
            let head = |t: f32| Quat::yaw(t * 60f32.to_radians());
            let world = |d: Vec3, t: f32| {
                if ((t * 15.0) as u32).is_multiple_of(2) {
                    bars(d, t)
                } else {
                    0.75
                }
            };
            let g = run(&eyes, fps, 1.2, &head, &world);
            assert!(g.engaged > 0, "{fps}");
        }
    }

    /// The veil turns with the head between the frame measured and the one
    /// it lies on: a veil straight ahead, the head since turned 10 degrees
    /// left - it now lies 10 degrees to the right in the picture.
    #[test]
    fn the_veil_stays_on_the_world_as_the_head_turns() {
        let eyes = typical_eyes(0.0);
        let world = |d: Vec3, t: f32| {
            let (ax, ay) = super::super::angular::angles_of(d);
            if ax.abs() < 0.1 && ay.abs() < 0.1 && ((t * 14.0) as u32).is_multiple_of(2) {
                0.9
            } else {
                0.02
            }
        };
        let mut g = run(&eyes, 90.0, 1.0, &|_| Quat::IDENTITY, &world);
        assert!(g.active());
        let grid = Grid {
            w: 100,
            h: 100,
            field: None,
        };
        let now = Quat::yaw(10f32.to_radians());
        let v = g.veil_for_eye(&eyes[1], now, grid);
        let at = |d: Vec3| {
            let uv = eyes[1].uv_of_head_dir(d).unwrap();
            v[(uv[1] * 100.0) as usize * 100 + (uv[0] * 100.0) as usize]
        };
        // (the world's middle is now 10 degrees to the right of the head's)
        assert!(at(dir_of(10f32.to_radians(), 0.0)) > 200);
        assert!(at(dir_of(-25f32.to_radians(), 0.0)) < at(dir_of(10f32.to_radians(), 0.0)) / 2);
    }

    /// The reference measure: a cell's mean, its halves, and how much of
    /// it the eye sees.
    #[test]
    fn the_measure_takes_each_cells_mean_and_halves() {
        let eyes = typical_eyes(0.0);
        let g = HeadGrid::for_eyes(&eyes);
        // the world bright above the middle of row r
        let r = g.h / 2;
        let edge = g.angles_at([0.0, r as f32 + 0.5]).1;
        let cells = measure_with(&g, &eyes[0], 6, &|uv| {
            let d = eyes[0].head_dir_of_uv(uv);
            let v = if super::super::angular::angles_of(d).1 > edge {
                0.5
            } else {
                0.0
            };
            [v, v, v]
        });
        let mid = g.place_of(dir_of(0.0, 0.0));
        let i = mid[1] as usize * g.w + mid[0] as usize;
        assert!(cells.seen[i] > 0.99);
        // (that row's cell: half bright, its top half all of it)
        let j = r * g.w + mid[0] as usize;
        assert!((cells.lum[j] - 0.25).abs() < 0.05, "{}", cells.lum[j]);
        assert!(cells.top[j] > 0.45 && cells.bottom[j] < 0.05);
        // far right: the left eye sees none of it
        let side = g.place_of(dir_of(52f32.to_radians(), 0.0));
        assert_eq!(cells.seen[side[1] as usize * g.w + side[0] as usize], 0.0);
        // red: saturated red counts, white does not
        assert!(red_value([0.9, 0.0, 0.0]) > 280.0);
        assert_eq!(red_value([0.9, 0.9, 0.9]), 0.0);
        assert!((luminance([1.0, 1.0, 1.0]) - 1.0).abs() < 1e-6);
    }
}
