//! The flash guard's grid in VR: cells of a degree in the head's own
//! angles, over everything either eye sees - so a field is 10 degrees each
//! way wherever it is (WCAG's and ISO 9241-391's field: 0.006 sr is about a
//! quarter of it), not a third of a picture that spans 100 degrees.
//!
//! Angles: `ax` round the vertical (right positive), `ay` up from the
//! horizontal plane of the head (up positive), both from the head's axis
//! (-z). Cell (x, y) of the grid spans `ax0 + x * cell .. + cell` and
//! `ay0 - y * cell .. - cell` (row 0 on top); a place in cells has the
//! cell's middle at `i + 0.5`.

use super::pose::{Fov, Quat};
use crate::flash::{FieldShape, Grid};
use crate::math::{Vec3, vec3};

/// A cell's side (degrees).
pub const CELL_DEG: f32 = 1.0;
/// A field's side (degrees): WCAG's 10-degree field.
pub const FIELD_DEG: f32 = 10.0;
/// The fields' stride (cells): a fifth of a field, finer than the
/// window's quarter.
pub const STRIDE_CELLS: usize = 2;
/// The most cells across and down (a 170 x 150 degree view: more than any
/// headset's both eyes together).
pub const MAX_CELLS_W: usize = 170;
pub const MAX_CELLS_H: usize = 150;

/// An eye as the guard needs it: its field of view and how it is turned
/// in the head (canted displays - Pimax, some Varjo - turn each eye out a
/// little; most headsets: none).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EyeView {
    pub fov: Fov,
    pub in_head: Quat,
}

impl EyeView {
    /// Where a direction in the head's frame lands in this eye's picture
    /// (0..1 each way, v down; None behind it - it may still be outside
    /// 0..1: not in sight).
    pub fn uv_of_head_dir(&self, d: Vec3) -> Option<[f32; 2]> {
        self.fov.uv_of(self.in_head.conj().rotate(d))
    }

    /// The direction in the head's frame through a place of the picture.
    pub fn head_dir_of_uv(&self, uv: [f32; 2]) -> Vec3 {
        self.in_head.rotate(self.fov.dir_of(uv))
    }

    /// Whether the eye sees a direction of the head's frame.
    pub fn sees(&self, d: Vec3) -> bool {
        self.uv_of_head_dir(d)
            .is_some_and(|[u, v]| (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v))
    }
}

/// The head's angles of a direction (radians).
pub fn angles_of(d: Vec3) -> (f32, f32) {
    let len = d.length().max(1e-12);
    let ax = d.x.atan2(-d.z);
    let ay = (d.y / len).clamp(-1.0, 1.0).asin();
    (ax, ay)
}

/// The unit direction of the head's angles.
pub fn dir_of(ax: f32, ay: f32) -> Vec3 {
    let (sx, cx) = ax.sin_cos();
    let (sy, cy) = ay.sin_cos();
    vec3(cy * sx, sy, -cy * cx)
}

/// The grid in the head's angles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadGrid {
    /// The left and top edges (radians) and a cell's side.
    pub ax0: f32,
    pub ay0: f32,
    pub cell: f32,
    pub w: usize,
    pub h: usize,
}

impl HeadGrid {
    /// The grid over everything the eyes see (their fields of view joined,
    /// each turned as it is in the head), in cells of [`CELL_DEG`].
    pub fn for_eyes(eyes: &[EyeView]) -> HeadGrid {
        let cell = CELL_DEG.to_radians();
        let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        // (each eye's border, finely: canted eyes make it a curve in angles)
        const STEPS: usize = 48;
        for e in eyes {
            if !e.fov.is_valid() {
                continue;
            }
            for k in 0..=STEPS {
                let s = k as f32 / STEPS as f32;
                for uv in [[s, 0.0], [s, 1.0], [0.0, s], [1.0, s]] {
                    let (ax, ay) = angles_of(e.head_dir_of_uv(uv));
                    x0 = x0.min(ax);
                    x1 = x1.max(ax);
                    y0 = y0.min(ay);
                    y1 = y1.max(ay);
                }
            }
        }
        if x0 > x1 || y0 > y1 {
            // (no valid eye: a usual headset's view, so a grid exists)
            (x0, x1, y0, y1) = (-0.9, 0.9, -0.85, 0.85);
        }
        let lim_x = 85f32.to_radians();
        let lim_y = 80f32.to_radians();
        let (x0, x1) = (x0.max(-lim_x), x1.min(lim_x));
        let (y0, y1) = (y0.max(-lim_y), y1.min(lim_y));
        let fw = (FIELD_DEG / CELL_DEG).round() as usize;
        let w = (((x1 - x0) / cell).ceil() as usize).clamp(fw, MAX_CELLS_W);
        let h = (((y1 - y0) / cell).ceil() as usize).clamp(fw, MAX_CELLS_H);
        // (centred on what is seen)
        let (cx, cy) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
        HeadGrid {
            ax0: cx - w as f32 * cell * 0.5,
            ay0: cy + h as f32 * cell * 0.5,
            cell,
            w,
            h,
        }
    }

    pub fn n(&self) -> usize {
        self.w * self.h
    }

    /// The guard's grid: these cells, fields of [`FIELD_DEG`] at a stride
    /// of [`STRIDE_CELLS`].
    pub fn grid(&self) -> Grid {
        let f = (FIELD_DEG / CELL_DEG).round() as usize;
        Grid {
            w: self.w,
            h: self.h,
            field: Some(FieldShape {
                w: f,
                h: f,
                step_x: STRIDE_CELLS,
                step_y: STRIDE_CELLS,
            }),
        }
    }

    /// The head's angles at a place of the grid (in cells).
    pub fn angles_at(&self, p: [f32; 2]) -> (f32, f32) {
        (self.ax0 + p[0] * self.cell, self.ay0 - p[1] * self.cell)
    }

    /// The direction (head frame) at a place of the grid (in cells).
    pub fn dir_at(&self, p: [f32; 2]) -> Vec3 {
        let (ax, ay) = self.angles_at(p);
        dir_of(ax, ay)
    }

    /// The place in the grid (in cells) of a direction of the head's frame
    /// (it may lie outside the grid).
    pub fn place_of(&self, d: Vec3) -> [f32; 2] {
        let (ax, ay) = angles_of(d);
        [(ax - self.ax0) / self.cell, (self.ay0 - ay) / self.cell]
    }

    /// Whether a place (in cells) lies on the grid.
    pub fn on_grid(&self, p: [f32; 2]) -> bool {
        p[0] >= 0.0 && p[1] >= 0.0 && p[0] < self.w as f32 && p[1] < self.h as f32
    }

    /// Where each cell's picture was in an earlier frame, the head then at
    /// `then` and now at `now` (both in the world - the head's turn and the
    /// turn of the place it stands in, a snap or smooth turn - exactly, as
    /// the runtime gives the pose): the guard's [`crate::flash::FlashGuard::known`].
    /// A cell whose direction was outside the grid then: None.
    pub fn known_motion(&self, then: Quat, now: Quat) -> Vec<Option<[f32; 2]>> {
        self.known_motion_of(&self.cell_dirs(), then, now)
    }

    /// Each cell's middle as a direction of the head (row by row).
    pub fn cell_dirs(&self) -> Vec<Vec3> {
        (0..self.n())
            .map(|i| self.dir_at([(i % self.w) as f32 + 0.5, (i / self.w) as f32 + 0.5]))
            .collect()
    }

    /// [`HeadGrid::known_motion`] with the cells' directions made once
    /// ([`HeadGrid::cell_dirs`]: a frame then costs a turn and two angles a
    /// cell).
    pub fn known_motion_of(&self, dirs: &[Vec3], then: Quat, now: Quat) -> Vec<Option<[f32; 2]>> {
        // (a direction d of the head now is the world's now * d; in the
        // head as it was: then^-1 * now * d)
        let delta = then.conj().mul(now).normalized();
        dirs.iter()
            .map(|d| {
                let p = self.place_of(delta.rotate(*d));
                self.on_grid(p).then_some(p)
            })
            .collect()
    }

    /// A value of the grid read between its cells at a place (in cells;
    /// None off the grid).
    pub fn sample(&self, v: &[f32], p: [f32; 2]) -> Option<f32> {
        if v.len() < self.n() || !self.on_grid(p) {
            return None;
        }
        let (fx, fy) = (p[0] - 0.5, p[1] - 0.5);
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - x0, fy - y0);
        let at = |x: f32, y: f32| {
            let xi = (x.max(0.0) as usize).min(self.w - 1);
            let yi = (y.max(0.0) as usize).min(self.h - 1);
            v[yi * self.w + xi]
        };
        let top = at(x0, y0) * (1.0 - tx) + at(x0 + 1.0, y0) * tx;
        let bottom = at(x0, y0 + 1.0) * (1.0 - tx) + at(x0 + 1.0, y0 + 1.0) * tx;
        Some(top * (1.0 - ty) + bottom * ty)
    }
}

/// A headset's usual eyes (tests and the meter): Valve Index-like angles,
/// each eye wider to its own side; `cant` turns each eye out by that much
/// (radians: Pimax-like canted displays).
pub fn typical_eyes(cant: f32) -> [EyeView; 2] {
    let r = |d: f32| d.to_radians();
    let left = Fov {
        left: r(-54.0),
        right: r(43.0),
        up: r(48.0),
        down: r(-52.0),
    };
    let right = Fov {
        left: -left.right,
        right: -left.left,
        ..left
    };
    [
        EyeView {
            fov: left,
            in_head: Quat::yaw(cant),
        },
        EyeView {
            fov: right,
            in_head: Quat::yaw(-cant),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angles_and_directions_round_trip() {
        for (ax, ay) in [(0.0, 0.0), (0.7, -0.3), (-1.2, 0.9), (0.1, -1.3)] {
            let (bx, by) = angles_of(dir_of(ax, ay));
            assert!((ax - bx).abs() < 1e-5 && (ay - by).abs() < 1e-5);
        }
        // ahead is -z, right is +x, up is +y
        assert!((dir_of(0.0, 0.0) - vec3(0.0, 0.0, -1.0)).length() < 1e-6);
        assert!(angles_of(vec3(1.0, 0.0, -1.0)).0 > 0.0);
        assert!(angles_of(vec3(0.0, 1.0, -1.0)).1 > 0.0);
    }

    /// The grid covers both eyes, a field is ten degrees anywhere, and a
    /// canted pair widens it.
    #[test]
    fn the_grid_covers_both_eyes_in_cells_of_a_degree() {
        let eyes = typical_eyes(0.0);
        let g = HeadGrid::for_eyes(&eyes);
        // Index-like: 54 + 54 across (each eye wider to its own side),
        // 48 + 52 down - a degree a cell
        assert!((108..=112).contains(&g.w), "{}", g.w);
        assert!((100..=104).contains(&g.h), "{}", g.h);
        assert!((g.cell.to_degrees() - 1.0).abs() < 1e-5);
        let grid = g.grid();
        let f = grid.field.unwrap();
        assert_eq!((f.w, f.h), (10, 10));
        assert!(f.w as f32 * g.cell.to_degrees() >= 9.99);
        // every place either eye sees is on the grid
        for e in &eyes {
            for k in 0..=20 {
                for j in 0..=20 {
                    let uv = [k as f32 / 20.0, j as f32 / 20.0];
                    let p = g.place_of(e.head_dir_of_uv(uv));
                    assert!(
                        p[0] >= -0.01
                            && p[1] >= -0.01
                            && p[0] <= g.w as f32 + 0.01
                            && p[1] <= g.h as f32 + 0.01,
                        "{uv:?} {p:?}"
                    );
                }
            }
        }
        let canted = HeadGrid::for_eyes(&typical_eyes(10f32.to_radians()));
        assert!(canted.w >= g.w + 18, "{} {}", canted.w, g.w);
        // places and directions agree
        let p = [33.3, 61.7];
        let q = g.place_of(g.dir_at(p));
        assert!((p[0] - q[0]).abs() < 1e-3 && (p[1] - q[1]).abs() < 1e-3);
        // bounded, even for absurd views
        let wide = EyeView {
            fov: Fov::symmetric(176f32.to_radians(), 176f32.to_radians()),
            in_head: Quat::IDENTITY,
        };
        let w = HeadGrid::for_eyes(&[wide]);
        assert!(w.w <= MAX_CELLS_W && w.h <= MAX_CELLS_H);
        let none = HeadGrid::for_eyes(&[]);
        assert!(none.w >= 10 && none.h >= 10);
    }

    /// A turn of the head (or the place it stands in) moves each cell's
    /// picture by exactly the turn: yaw shifts it across by the angle (in
    /// cells), pitch down near the middle; no turn, nowhere.
    #[test]
    fn the_known_motion_is_the_turn_exactly() {
        let g = HeadGrid::for_eyes(&typical_eyes(0.0));
        let still = g.known_motion(Quat::yaw(0.3), Quat::yaw(0.3));
        for (i, p) in still.iter().enumerate() {
            let p = p.unwrap();
            let c = [(i % g.w) as f32 + 0.5, (i / g.w) as f32 + 0.5];
            assert!((p[0] - c[0]).abs() < 1e-3 && (p[1] - c[1]).abs() < 1e-3);
        }
        // the head turned 2 degrees to the left since: what is now at the
        // middle was 2 cells to the left of it (the world went right)
        let then = Quat::IDENTITY;
        let now = Quat::yaw(2f32.to_radians());
        let m = g.known_motion(then, now);
        let mid = (g.h / 2) * g.w + g.w / 2;
        let c = [(g.w / 2) as f32 + 0.5, (g.h / 2) as f32 + 0.5];
        let p = m[mid].unwrap();
        assert!((p[0] - (c[0] - 2.0)).abs() < 0.02, "{p:?} {c:?}");
        assert!((p[1] - c[1]).abs() < 0.02);
        // the leftmost column was off the grid then
        assert!(m[(g.h / 2) * g.w].is_none());
        // a nod down by 3 degrees: the middle's picture was 3 cells lower
        let nod = Quat::from_axis_angle(vec3(1.0, 0.0, 0.0), -3f32.to_radians());
        let p = g.known_motion(then, nod)[mid].unwrap();
        assert!((p[1] - (c[1] + 3.0)).abs() < 0.05, "{p:?}");
        // the same turn of the place the head stands in (a smooth turn) on
        // top of a head already turned: the same motion
        let base = Quat::yaw(0.8).mul(Quat::from_axis_angle(vec3(1.0, 0.0, 0.0), 0.2));
        let a = g.known_motion(base, Quat::yaw(0.05).mul(base));
        let b = g.known_motion(base, base.mul(Quat::yaw(0.05)));
        // (about the world's vertical, not the head's: they differ when the
        // head is pitched - each is told exactly)
        assert!(a[mid].unwrap()[0] < c[0] && b[mid].unwrap()[0] < c[0]);
    }

    #[test]
    fn sampling_reads_between_cells() {
        let g = HeadGrid {
            ax0: 0.0,
            ay0: 0.0,
            cell: 0.01,
            w: 4,
            h: 3,
        };
        let v: Vec<f32> = (0..12).map(|i| (i % 4) as f32).collect();
        assert_eq!(g.sample(&v, [0.5, 0.5]), Some(0.0));
        assert_eq!(g.sample(&v, [2.0, 1.5]), Some(1.5));
        assert_eq!(g.sample(&v, [3.9, 2.9]), Some(3.0));
        assert_eq!(g.sample(&v, [4.1, 1.0]), None);
        assert_eq!(g.sample(&v, [-0.1, 1.0]), None);
    }

    #[test]
    fn an_eye_maps_head_directions_through_its_cant() {
        let [l, r] = typical_eyes(10f32.to_radians());
        // straight ahead of the head: in both eyes, off the middle of each
        let ahead = vec3(0.0, 0.0, -1.0);
        assert!(l.sees(ahead) && r.sees(ahead));
        let ul = l.uv_of_head_dir(ahead).unwrap();
        let ur = r.uv_of_head_dir(ahead).unwrap();
        // (the left eye is turned left: ahead is to the right of its axis)
        assert!(ul[0] > 0.6 && ur[0] < 0.4, "{ul:?} {ur:?}");
        let d = l.head_dir_of_uv([0.3, 0.6]);
        let uv = l.uv_of_head_dir(d).unwrap();
        assert!((uv[0] - 0.3).abs() < 1e-4 && (uv[1] - 0.6).abs() < 1e-4);
        // far to the right: only the right eye
        let side = dir_of(60f32.to_radians(), 0.0);
        assert!(!l.sees(side) && r.sees(side));
        assert!(!l.sees(vec3(0.0, 0.0, 1.0)));
    }
}
