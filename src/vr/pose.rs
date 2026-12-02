//! Rotations and poses as OpenXR gives them (right-handed, y up, the view
//! looking along -z: the city's own convention, src/math.rs), and the
//! per-eye projection from a runtime's field of view.

use crate::math::{Mat4, Vec3, vec3};

/// A unit quaternion (x, y, z, w), as `XrQuaternionf`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Quat {
    pub const IDENTITY: Quat = Quat {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    /// A turn of `angle` radians about `axis` (right-handed).
    pub fn from_axis_angle(axis: Vec3, angle: f32) -> Quat {
        let a = axis.normalized();
        let (s, c) = (angle * 0.5).sin_cos();
        Quat {
            x: a.x * s,
            y: a.y * s,
            z: a.z * s,
            w: c,
        }
    }

    /// A turn about the vertical (positive: to the left, as seen from
    /// above - right-handed about +y).
    pub fn yaw(angle: f32) -> Quat {
        Quat::from_axis_angle(Vec3::Y, angle)
    }

    /// `self` after `o` (`self * o`: `o` applied first). (A method, as
    /// `Mat4::mul`: composed turns read as the math is written.)
    #[allow(clippy::should_implement_trait)]
    pub fn mul(self, o: Quat) -> Quat {
        Quat {
            x: self.w * o.x + self.x * o.w + self.y * o.z - self.z * o.y,
            y: self.w * o.y - self.x * o.z + self.y * o.w + self.z * o.x,
            z: self.w * o.z + self.x * o.y - self.y * o.x + self.z * o.w,
            w: self.w * o.w - self.x * o.x - self.y * o.y - self.z * o.z,
        }
    }

    /// The inverse of a unit quaternion.
    pub fn conj(self) -> Quat {
        Quat {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: self.w,
        }
    }

    pub fn normalized(self) -> Quat {
        let n = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        if !n.is_finite() || n <= 1e-12 {
            return Quat::IDENTITY;
        }
        Quat {
            x: self.x / n,
            y: self.y / n,
            z: self.z / n,
            w: self.w / n,
        }
    }

    pub fn rotate(self, v: Vec3) -> Vec3 {
        // v + 2 q x (q x v + w v)
        let q = vec3(self.x, self.y, self.z);
        let t = q.cross(v) * 2.0;
        v + t * self.w + q.cross(t)
    }

    /// The angle of the turn from `self` to `o` (radians, 0..pi).
    pub fn angle_to(self, o: Quat) -> f32 {
        let d = self.conj().mul(o);
        2.0 * vec3(d.x, d.y, d.z).length().atan2(d.w.abs())
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite() && self.w.is_finite()
    }
}

/// A rigid transform: a turn, then a move (as `XrPosef`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub orientation: Quat,
    pub position: Vec3,
}

impl Pose {
    pub const IDENTITY: Pose = Pose {
        orientation: Quat::IDENTITY,
        position: Vec3::ZERO,
    };

    /// `self` after `o`: `o`'s frame placed in `self`'s.
    #[allow(clippy::should_implement_trait)]
    pub fn mul(self, o: Pose) -> Pose {
        Pose {
            orientation: self.orientation.mul(o.orientation).normalized(),
            position: self.position + self.orientation.rotate(o.position),
        }
    }

    pub fn inverse(self) -> Pose {
        let inv = self.orientation.conj();
        Pose {
            orientation: inv,
            position: -inv.rotate(self.position),
        }
    }

    pub fn point(self, p: Vec3) -> Vec3 {
        self.position + self.orientation.rotate(p)
    }

    pub fn dir(self, d: Vec3) -> Vec3 {
        self.orientation.rotate(d)
    }

    /// The view matrix of an eye at this pose (world to eye).
    pub fn view_matrix(self) -> Mat4 {
        let inv = self.inverse();
        let c0 = inv.orientation.rotate(vec3(1.0, 0.0, 0.0));
        let c1 = inv.orientation.rotate(vec3(0.0, 1.0, 0.0));
        let c2 = inv.orientation.rotate(vec3(0.0, 0.0, 1.0));
        let t = inv.position;
        Mat4([
            [c0.x, c0.y, c0.z, 0.0],
            [c1.x, c1.y, c1.z, 0.0],
            [c2.x, c2.y, c2.z, 0.0],
            [t.x, t.y, t.z, 1.0],
        ])
    }
}

/// An eye's field of view as the runtime gives it (`XrFovf`): the angles
/// of its four edges from the view's axis, radians (left and down are
/// negative on a usual headset; they need not be symmetric).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fov {
    pub left: f32,
    pub right: f32,
    pub up: f32,
    pub down: f32,
}

impl Fov {
    /// The same angle each way (tests).
    pub fn symmetric(h: f32, v: f32) -> Fov {
        Fov {
            left: -h * 0.5,
            right: h * 0.5,
            up: v * 0.5,
            down: -v * 0.5,
        }
    }

    /// Whether the angles make a frustum we can draw (each edge inside
    /// +-89 degrees, left of right, down below up).
    pub fn is_valid(&self) -> bool {
        let lim = 89f32.to_radians();
        [self.left, self.right, self.up, self.down]
            .iter()
            .all(|a| a.is_finite() && a.abs() < lim)
            && self.left < self.right
            && self.down < self.up
    }

    /// The tangents of the four edges: left, right, up, down.
    pub fn tangents(&self) -> [f32; 4] {
        [
            self.left.tan(),
            self.right.tan(),
            self.up.tan(),
            self.down.tan(),
        ]
    }

    /// The projection with reversed depth and no far plane (the near plane
    /// at depth 1, infinity at 0: the city's, src/math.rs), off-centre as
    /// the runtime's angles ask.
    pub fn projection(&self, near: f32) -> Mat4 {
        let [l, r, u, d] = self.tangents();
        let (w, h) = ((r - l).max(1e-6), (u - d).max(1e-6));
        Mat4([
            [2.0 / w, 0.0, 0.0, 0.0],
            [0.0, 2.0 / h, 0.0, 0.0],
            [(r + l) / w, (u + d) / h, 0.0, -1.0],
            [0.0, 0.0, near, 0.0],
        ])
    }

    /// Where a direction in the eye's own frame lands in its picture (u to
    /// the right, v down, 0..1 across the picture; None behind the eye).
    pub fn uv_of(&self, d: Vec3) -> Option<[f32; 2]> {
        if d.z >= -1e-6 {
            return None;
        }
        let [l, r, u, dn] = self.tangents();
        let (tx, ty) = (d.x / -d.z, d.y / -d.z);
        Some([(tx - l) / (r - l), (u - ty) / (u - dn)])
    }

    /// The direction (unit, eye frame) through a place of the picture.
    pub fn dir_of(&self, uv: [f32; 2]) -> Vec3 {
        let [l, r, u, dn] = self.tangents();
        let tx = l + uv[0] * (r - l);
        let ty = u - uv[1] * (u - dn);
        vec3(tx, ty, -1.0).normalized()
    }

    /// The vertical extent as the city's shaders take it (`Globals::lens`
    /// x: 2 tan(fov / 2) for a symmetric view - metres a pixel at a
    /// distance, with the picture's height).
    pub fn lens(&self) -> f32 {
        let [_, _, u, d] = self.tangents();
        u - d
    }
}

/// The inverse of a 4 x 4 matrix (column-major; the sky's rays need the
/// view-projection's): Gauss-Jordan in f64; the identity for a singular one.
pub fn invert(m: &Mat4) -> Mat4 {
    let mut a = [[0f64; 8]; 4];
    for (r, row) in a.iter_mut().enumerate() {
        for c in 0..4 {
            row[c] = m.0[c][r] as f64;
        }
        row[4 + r] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4)
            .max_by(|&x, &y| a[x][col].abs().total_cmp(&a[y][col].abs()))
            .unwrap_or(col);
        if a[pivot][col].abs() < 1e-12 {
            return Mat4::IDENTITY;
        }
        a.swap(col, pivot);
        let p = a[col][col];
        for v in a[col].iter_mut() {
            *v /= p;
        }
        for r in 0..4 {
            if r != col {
                let f = a[r][col];
                if f != 0.0 {
                    for c in 0..8 {
                        a[r][c] -= f * a[col][c];
                    }
                }
            }
        }
    }
    let mut out = [[0f32; 4]; 4];
    for (c, col) in out.iter_mut().enumerate() {
        for (r, v) in col.iter_mut().enumerate() {
            *v = a[r][4 + c] as f32;
        }
    }
    Mat4(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_inverse_undoes_a_view_projection() {
        let p = Pose {
            orientation: Quat::yaw(-0.8),
            position: vec3(10.0, 40.0, -3.0),
        };
        let m = Fov::symmetric(1.6, 1.5)
            .projection(0.1)
            .mul(&p.view_matrix());
        let inv = invert(&m);
        let x = [3.0, 38.0, -20.0, 1.0];
        let c = m.transform(x);
        let back = inv.transform(c);
        for k in 0..3 {
            assert!((back[k] / back[3] - x[k]).abs() < 1e-2, "{back:?}");
        }
        assert_eq!(invert(&Mat4([[0.0; 4]; 4])), Mat4::IDENTITY);
    }

    fn close(a: Vec3, b: Vec3) -> bool {
        (a - b).length() < 1e-4
    }

    #[test]
    fn turns_compose_and_invert() {
        let a = Quat::yaw(0.7);
        let b = Quat::from_axis_angle(vec3(1.0, 0.0, 0.0), -0.3);
        let v = vec3(0.3, -0.2, -1.0);
        assert!(close(a.mul(b).rotate(v), a.rotate(b.rotate(v))));
        assert!(close(a.conj().rotate(a.rotate(v)), v));
        // a yaw to the left turns -z (ahead) towards -x
        let ahead = Quat::yaw(std::f32::consts::FRAC_PI_2).rotate(vec3(0.0, 0.0, -1.0));
        assert!(close(ahead, vec3(-1.0, 0.0, 0.0)), "{ahead:?}");
        assert!((a.angle_to(a.mul(Quat::yaw(0.25))) - 0.25).abs() < 1e-4);
        assert!(a.angle_to(a) < 1e-3);
        // never NaN from a zero quaternion
        let z = Quat {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        };
        assert_eq!(z.normalized(), Quat::IDENTITY);
    }

    #[test]
    fn a_pose_and_its_inverse_and_view_matrix_agree() {
        let p = Pose {
            orientation: Quat::yaw(0.4).mul(Quat::from_axis_angle(vec3(1.0, 0.0, 0.0), 0.2)),
            position: vec3(3.0, 1.7, -2.0),
        };
        let x = vec3(-1.0, 2.0, 5.0);
        assert!(close(p.inverse().point(p.point(x)), x));
        assert!(close(p.mul(p.inverse()).position, Vec3::ZERO));
        let v = p.view_matrix().transform([x.x, x.y, x.z, 1.0]);
        let e = p.inverse().point(x);
        assert!(close(vec3(v[0], v[1], v[2]), e), "{v:?} {e:?}");
        assert!((v[3] - 1.0).abs() < 1e-6);
    }

    /// The runtime's asymmetric angles: each edge maps to the picture's
    /// edge, the near plane to depth 1, far to nearly 0 - and a symmetric
    /// field gives the city's own projection.
    #[test]
    fn the_projection_puts_each_edge_where_the_runtime_said() {
        let fov = Fov {
            left: -0.95,
            right: 0.78,
            up: 0.82,
            down: -0.9,
        };
        let near = 0.1;
        let m = fov.projection(near);
        let ndc = |d: Vec3| {
            let c = m.transform([d.x, d.y, d.z, 1.0]);
            [c[0] / c[3], c[1] / c[3], c[2] / c[3]]
        };
        let z = -2.0f32;
        let at = |ax: f32, ay: f32| vec3(ax.tan() * -z, ay.tan() * -z, z);
        assert!((ndc(at(fov.left, 0.0))[0] + 1.0).abs() < 1e-4);
        assert!((ndc(at(fov.right, 0.0))[0] - 1.0).abs() < 1e-4);
        assert!((ndc(at(0.0, fov.up))[1] - 1.0).abs() < 1e-4);
        assert!((ndc(at(0.0, fov.down))[1] + 1.0).abs() < 1e-4);
        assert!((ndc(vec3(0.0, 0.0, -near))[2] - 1.0).abs() < 1e-5);
        assert!(ndc(vec3(0.0, 0.0, -1e6))[2] < 1e-6);
        // the picture's places agree with the projection
        for d in [at(-0.5, 0.3), at(0.6, -0.7), at(0.0, 0.0)] {
            let uv = fov.uv_of(d).unwrap();
            let n = ndc(d);
            assert!((uv[0] - (n[0] * 0.5 + 0.5)).abs() < 1e-4);
            assert!((uv[1] - (0.5 - n[1] * 0.5)).abs() < 1e-4);
            assert!(close(fov.dir_of(uv), d.normalized()));
        }
        assert!(fov.uv_of(vec3(0.0, 0.0, 1.0)).is_none());
        // symmetric: as Mat4::perspective_reversed_infinite
        let s = Fov::symmetric(1.4, 1.1);
        let a = s.projection(near);
        let b = Mat4::perspective_reversed_infinite(1.1, (0.7f32).tan() / (0.55f32).tan(), near);
        for c in 0..4 {
            for r in 0..4 {
                assert!((a.0[c][r] - b.0[c][r]).abs() < 1e-4, "{c} {r}");
            }
        }
        assert!(fov.is_valid());
        assert!(!Fov::symmetric(3.2, 1.0).is_valid());
        assert!((s.lens() - 2.0 * 0.55f32.tan()).abs() < 1e-5);
    }
}
