//! Moving through the city in VR, comfort first (Meta's and the
//! literature's defaults: teleport and snap turn; smooth motion only when
//! asked for, with a vignette):
//!
//! - **Teleport** to where the controller points (a roof, a district's
//!   floor, the sea) or to a search hit, and **snap turns** of 45 degrees:
//!   each a cut, on one clock - at most twice a second together, as the
//!   window's teleport - so a run of them is at most two changes of the
//!   whole picture a second. No warp: the window's widening of the view
//!   would break the two eyes' agreement. An optional blink (off by
//!   default) only dims, by a fifth at most, over 0.3 s.
//! - **Smooth flight** and **smooth turns** are opt-in, each with a tunnel
//!   vignette that grows with the speed and the turn, eased in and out,
//!   and a speed cap. The flight goes where the head looks.
//! - No 60 Hz blend and no motion blur in VR (src/vr/guard.rs).
//!
//! The rig is the place the player stands in, in the city: the runtime's
//! floor (its STAGE or LOCAL_FLOOR space) set down there, turned about the
//! vertical.

use super::pose::{Pose, Quat};
use crate::math::{Vec3, smoothstep, vec3};

/// The least time between two cuts - teleports and snap turns together
/// (seconds): two a second at most.
pub const CUT_SPACING: f32 = 0.5;
/// A snap turn (degrees).
pub const SNAP_DEG: f32 = 45.0;
/// The smooth turn's rate (degrees a second).
pub const SMOOTH_TURN_DEG_S: f32 = 60.0;
/// The flight's speed (m/s) at the stick's end, boosted (only with the
/// vignette), and the most.
pub const FLY_SPEED: f32 = 12.0;
pub const FLY_BOOST: f32 = 4.0;
pub const FLY_MAX: f32 = 80.0;
/// The blink: the deepest dim (a fifth: over the city's dark picture a
/// swing far below WCAG's 0.1; never black) and its two halves (s).
pub const BLINK_DIM: f32 = 0.2;
pub const BLINK_HALF: f32 = 0.15;
/// How much higher a seated player's head is set (m): a seated head is
/// about this much lower than a standing one.
pub const SEATED_LIFT: f32 = 0.45;
/// The stick: past this a snap turn or a teleport's aim begins; back below
/// the other it is let go.
const STICK_ON: f32 = 0.7;
const STICK_OFF: f32 = 0.35;

/// How the player wants to move (the comfort settings).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Comfort {
    /// Smooth turning with the stick instead of snap turns.
    pub smooth_turn: bool,
    /// Smooth flight with the other stick.
    pub smooth_flight: bool,
    /// The tunnel vignette in smooth motion (only off when asked).
    pub vignette: bool,
    /// A short dim at each cut.
    pub blink: bool,
    /// Seated: the head is set [`SEATED_LIFT`] higher in the city than it
    /// is over the room's floor - a seated player sees from a standing
    /// player's height.
    pub seated: bool,
    /// The panel follows the head gently when it is left out of sight
    /// (off: it stays where it was put until asked).
    pub panel_follows: bool,
}

impl Default for Comfort {
    fn default() -> Comfort {
        Comfort {
            smooth_turn: false,
            smooth_flight: false,
            vignette: true,
            blink: false,
            seated: false,
            panel_follows: false,
        }
    }
}

/// One frame's wishes from the controllers.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wishes {
    /// The turning stick's x (-1 left .. 1 right).
    pub turn: f32,
    /// The flight stick (x right, y ahead), and up / down (-1..1).
    pub fly: [f32; 2],
    pub rise: f32,
    pub boost: bool,
    /// A teleport asked to this place on the ground (the head comes to
    /// stand above it).
    pub teleport: Option<Vec3>,
}

/// What a frame's motion was (the guard and the renderer's calming).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Moved {
    /// The picture was cut (a teleport, a snap turn).
    pub cut: bool,
    /// The place the player stands in moves (a flight, a smooth turn).
    pub travel: bool,
    /// Its velocity (m/s) and its turn (rad/s, about the vertical).
    pub velocity: Vec3,
    pub turn_rate: f32,
}

#[derive(Clone, Debug)]
pub struct Locomotion {
    /// The floor's place in the city (world from stage).
    pub rig: Pose,
    pub comfort: Comfort,
    time: f32,
    last_cut: f32,
    /// A cut asked for before its turn: done when the clock allows.
    pending: Option<Cut>,
    /// The turning stick was let go since the last snap.
    released: bool,
    /// The flight's velocity now (eased) and the smooth turn's rate.
    velocity: Vec3,
    turn_rate: f32,
    /// The vignette now (0..1) and the blink's start.
    vignette: f32,
    blink_at: f32,
    /// Whether the rig carries the seated lift now, and whether the
    /// runtime's floor is known (false on the LOCAL fallback: the head's
    /// height assumed - run.rs).
    lifted: bool,
    pub floor_known: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cut {
    Snap(f32),
    Teleport(Vec3),
    /// A teleport, then turned to face a place.
    Place(Vec3, Vec3),
}

impl Locomotion {
    pub fn new(rig: Pose, comfort: Comfort) -> Locomotion {
        Locomotion {
            rig,
            comfort,
            time: 0.0,
            last_cut: -10.0,
            pending: None,
            released: true,
            velocity: Vec3::ZERO,
            turn_rate: 0.0,
            vignette: 0.0,
            blink_at: -10.0,
            lifted: false,
            floor_known: true,
        }
    }

    /// The vignette's strength now (0: none .. 1: the tunnel at its
    /// narrowest).
    pub fn vignette(&self) -> f32 {
        if self.comfort.vignette {
            self.vignette
        } else {
            0.0
        }
    }

    /// The blink's dim now (0..[`BLINK_DIM`]).
    pub fn blink(&self) -> f32 {
        if !self.comfort.blink {
            return 0.0;
        }
        let t = self.time - self.blink_at;
        if !(0.0..2.0 * BLINK_HALF).contains(&t) {
            return 0.0;
        }
        let k = if t < BLINK_HALF {
            t / BLINK_HALF
        } else {
            2.0 - t / BLINK_HALF
        };
        BLINK_DIM * smoothstep(k.clamp(0.0, 1.0))
    }

    /// One frame: `dt` seconds, the head's pose in the stage (its floor),
    /// the controllers' wishes; `solid` tells a place inside a building (a
    /// flight stops at walls).
    pub fn step(&mut self, dt: f32, head: Pose, w: &Wishes, solid: &dyn Fn(Vec3) -> bool) -> Moved {
        let dt = dt.clamp(0.0, 0.25);
        self.time += dt;
        let mut moved = Moved::default();
        // the turning stick: a snap each push (let go between), or smooth
        if self.comfort.smooth_turn {
            let want = -w.turn.clamp(-1.0, 1.0) * SMOOTH_TURN_DEG_S.to_radians();
            self.turn_rate += (want - self.turn_rate) * (dt / 0.15).min(1.0);
            if self.turn_rate.abs() > 1e-4 {
                self.turn_about_head(head, self.turn_rate * dt);
                moved.travel = true;
                moved.turn_rate = self.turn_rate;
            }
        } else {
            self.turn_rate = 0.0;
            if w.turn.abs() < STICK_OFF {
                self.released = true;
            } else if w.turn.abs() > STICK_ON && self.released {
                self.released = false;
                let a = -w.turn.signum() * SNAP_DEG.to_radians();
                self.pending = Some(Cut::Snap(a));
            }
        }
        if let Some(p) = w.teleport.filter(|p| p.is_finite()) {
            self.pending = Some(Cut::Teleport(p));
        }
        // a cut when its turn comes (with a blink: at the blink's deepest)
        if let Some(c) = self.pending {
            let blink_ready = !self.comfort.blink || self.time - self.blink_at >= BLINK_HALF;
            if self.time - self.last_cut >= CUT_SPACING {
                if self.comfort.blink && self.time - self.blink_at > 2.0 * BLINK_HALF {
                    // (the blink begins; the cut follows at its deepest)
                    self.blink_at = self.time;
                } else if blink_ready {
                    match c {
                        Cut::Snap(a) => self.turn_about_head(head, a),
                        Cut::Teleport(p) => self.teleport(head, p),
                        Cut::Place(p, face) => {
                            self.teleport(head, p);
                            self.face(head, face);
                        }
                    }
                    self.pending = None;
                    self.last_cut = self.time;
                    self.velocity = Vec3::ZERO;
                    moved.cut = true;
                }
            }
        }
        // the seated lift, waiting apart from the moves (never overwritten
        // by one: review 12, M-5) - a cut of its own on the same clock; a
        // teleport takes it along (`lifted`)
        if !moved.cut
            && self.pending.is_none()
            && self.lifted != self.wants_lift()
            && self.time - self.last_cut >= CUT_SPACING
        {
            let dy = if self.wants_lift() {
                SEATED_LIFT
            } else {
                -SEATED_LIFT
            };
            self.rig.position.y += dy;
            self.lifted = self.wants_lift();
            self.last_cut = self.time;
            self.velocity = Vec3::ZERO;
            moved.cut = true;
        }
        // smooth flight, where the head looks
        if self.comfort.smooth_flight {
            let world_head = self.rig.mul(head);
            let fwd = world_head.dir(vec3(0.0, 0.0, -1.0));
            let right = world_head.dir(vec3(1.0, 0.0, 0.0));
            // (the boost only with the vignette: measured in VR, a flight at
            // its boosted 48 m/s sweeps the edges of the view past the rule
            // without it - C 10 to 13 - and within it with it, C 3 at
            // most; at 12 m/s it reads nought without - tests/vr_gpu.rs)
            let boost = w.boost && self.comfort.vignette;
            let speed = FLY_SPEED * if boost { FLY_BOOST } else { 1.0 };
            let stick = |v: f32| {
                if v.abs() < 0.15 {
                    0.0
                } else {
                    v.clamp(-1.0, 1.0)
                }
            };
            let mut want =
                fwd * stick(w.fly[1]) + right * stick(w.fly[0]) + Vec3::Y * stick(w.rise);
            let len = want.length();
            if len > 1.0 {
                want = want * (1.0 / len);
            }
            want = want * speed;
            if want.length() > FLY_MAX {
                want = want.normalized() * FLY_MAX;
            }
            // (eased: no jolt at a start or a stop)
            self.velocity = self.velocity + (want - self.velocity) * (dt / 0.3).min(1.0);
            if self.velocity.length() < 0.01 {
                self.velocity = Vec3::ZERO;
            }
            if self.velocity != Vec3::ZERO {
                let step = self.velocity * dt;
                let to = world_head.position + step;
                if solid(to) {
                    self.velocity = Vec3::ZERO;
                } else {
                    self.rig.position += step;
                    moved.travel = true;
                    moved.velocity = self.velocity;
                }
            }
        } else {
            self.velocity = Vec3::ZERO;
        }
        // the vignette follows the motion: in over 0.15 s, out over 0.4 s
        let want = smoothstep((self.velocity.length() / (FLY_SPEED * 1.5)).clamp(0.0, 1.0)).max(
            smoothstep((self.turn_rate.abs() / SMOOTH_TURN_DEG_S.to_radians()).clamp(0.0, 1.0)),
        );
        let rate = if want > self.vignette { 0.15 } else { 0.4 };
        self.vignette += (want - self.vignette) * (dt / rate).min(1.0);
        moved
    }

    /// The rig turned about the vertical through the head (the head stays
    /// where it is in the world).
    fn turn_about_head(&mut self, head: Pose, angle: f32) {
        let pivot = self.rig.point(head.position);
        let turn = Pose {
            orientation: Quat::yaw(angle),
            position: Vec3::ZERO,
        };
        let mut rig = turn.mul(self.rig);
        // (the head back where it was)
        rig.position += pivot - rig.point(head.position);
        self.rig = rig;
    }

    /// The rig moved so the player's feet (under the head) stand at `p`.
    fn teleport(&mut self, head: Pose, p: Vec3) {
        // (the floor under the head to `p` - raised by the seated lift
        // when seated: the height kept across teleports, review 12, M-5)
        let feet = self.rig.point(vec3(head.position.x, 0.0, head.position.z));
        let lift = if self.wants_lift() { SEATED_LIFT } else { 0.0 };
        self.rig.position += p + Vec3::Y * lift - feet;
        self.lifted = self.wants_lift();
    }

    /// Whether the rig should carry the seated lift: seated, and the
    /// runtime's floor known (on the LOCAL fallback the head's height is
    /// assumed already - review 12, L-9).
    fn wants_lift(&self) -> bool {
        self.comfort.seated && self.floor_known
    }

    /// The rig turned about the head so that it looks towards `p` (its
    /// yaw only: the floor stays level).
    fn face(&mut self, head: Pose, p: Vec3) {
        let world_head = self.rig.mul(head);
        let f = world_head.dir(vec3(0.0, 0.0, -1.0));
        let to = p - world_head.position;
        let (now, want) = (f.z.atan2(f.x), to.z.atan2(to.x));
        if vec3(to.x, 0.0, to.z).length() < 1e-3 || vec3(f.x, 0.0, f.z).length() < 1e-3 {
            return;
        }
        // (a yaw turns x towards -z: the angle on the floor, the other way)
        let mut a = now - want;
        while a > std::f32::consts::PI {
            a -= std::f32::consts::TAU;
        }
        while a < -std::f32::consts::PI {
            a += std::f32::consts::TAU;
        }
        self.turn_about_head(head, a);
    }

    /// A teleport to `feet`, facing `face` (the panel's "Teleport here", an
    /// island seen whole): one cut, on the cuts' clock.
    pub fn request_place(&mut self, feet: Vec3, face: Vec3) {
        if feet.is_finite() && face.is_finite() {
            self.pending = Some(Cut::Place(feet, face));
        }
    }

    /// Seated or standing (the comfort setting changed): the rig raised or
    /// lowered by [`SEATED_LIFT`] - a cut, on the cuts' clock.
    pub fn set_seated(&mut self, seated: bool) {
        // (the lift follows on the cuts' clock, apart from any move: step)
        self.comfort.seated = seated;
    }

    /// Whether a cut waits for its turn.
    pub fn cut_pending(&self) -> bool {
        self.pending.is_some() || self.lifted != self.wants_lift()
    }

    /// A snap turn asked from the panel (controllers without a stick): as
    /// a push of the stick, on the cuts' clock.
    pub fn request_snap(&mut self, right: bool) {
        let a = if right { -1.0 } else { 1.0 } * SNAP_DEG.to_radians();
        self.pending = Some(Cut::Snap(a));
    }

    /// Whether a cut may happen now (the teleport's aim shows it).
    pub fn cut_ready(&self) -> bool {
        self.time - self.last_cut >= CUT_SPACING
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn head() -> Pose {
        Pose {
            orientation: Quat::yaw(0.3),
            position: vec3(0.4, 1.6, -0.2),
        }
    }

    fn never(_: Vec3) -> bool {
        false
    }

    /// Snap turns: one a push (the stick let go between), about the head
    /// (it stays where it is), at most two cuts a second however fast the
    /// pushes come.
    #[test]
    fn snap_turns_are_cuts_about_the_head_at_most_two_a_second() {
        let mut l = Locomotion::new(Pose::IDENTITY, Comfort::default());
        let h = head();
        let before = l.rig.mul(h);
        let dt = 1.0 / 90.0;
        let mut cuts = Vec::new();
        // pushes 8 times a second for 3 seconds
        for k in 0..270 {
            let t = k as f32 * dt;
            let push = (t * 8.0).fract() < 0.5;
            let m = l.step(
                dt,
                h,
                &Wishes {
                    turn: if push { 1.0 } else { 0.0 },
                    ..Default::default()
                },
                &never,
            );
            if m.cut {
                cuts.push(t);
            }
        }
        assert!(!cuts.is_empty());
        for w in cuts.windows(2) {
            assert!(w[1] - w[0] >= CUT_SPACING - 1e-3, "{cuts:?}");
        }
        assert!(cuts.len() <= 7, "{}", cuts.len());
        let after = l.rig.mul(h);
        // the head stays in place; it turned by a multiple of 45 degrees to
        // the right (each push right)
        assert!((after.position - before.position).length() < 1e-3);
        let turned = before.orientation.angle_to(after.orientation).to_degrees();
        let k = (turned / SNAP_DEG).round();
        assert!((turned - k * SNAP_DEG).abs() < 0.1, "{turned}");
        // a stick held does not repeat
        let mut l = Locomotion::new(Pose::IDENTITY, Comfort::default());
        let n = (0..270)
            .filter(|_| {
                l.step(
                    dt,
                    h,
                    &Wishes {
                        turn: -1.0,
                        ..Default::default()
                    },
                    &never,
                )
                .cut
            })
            .count();
        assert_eq!(n, 1);
    }

    /// A teleport puts the feet where asked, keeps the turn, and shares the
    /// snap turns' clock.
    #[test]
    fn a_teleport_lands_the_feet_and_waits_its_turn() {
        let mut l = Locomotion::new(Pose::IDENTITY, Comfort::default());
        let h = head();
        let dt = 1.0 / 72.0;
        let m = l.step(
            dt,
            h,
            &Wishes {
                turn: 1.0,
                ..Default::default()
            },
            &never,
        );
        assert!(m.cut);
        let target = vec3(120.0, 35.0, -80.0);
        let m = l.step(
            dt,
            h,
            &Wishes {
                teleport: Some(target),
                ..Default::default()
            },
            &never,
        );
        assert!(!m.cut, "waits half a second after the snap");
        let mut t = dt;
        let mut done = false;
        while t < 1.0 {
            t += dt;
            if l.step(dt, h, &Wishes::default(), &never).cut {
                done = true;
                assert!(t >= CUT_SPACING - 1e-3);
                break;
            }
        }
        assert!(done);
        let feet = l.rig.point(vec3(h.position.x, 0.0, h.position.z));
        assert!((feet - target).length() < 1e-3, "{feet:?}");
        // the head stands its height above
        assert!((l.rig.point(h.position).y - (target.y + h.position.y)).abs() < 1e-3);
    }

    /// Smooth flight: off by default; when on, eased, capped, stopped by
    /// walls, with the vignette growing with the speed and going after.
    #[test]
    fn smooth_flight_is_opt_in_eased_capped_with_a_vignette() {
        let h = head();
        let dt = 1.0 / 90.0;
        let ahead = Wishes {
            fly: [0.0, 1.0],
            boost: true,
            ..Default::default()
        };
        let mut l = Locomotion::new(Pose::IDENTITY, Comfort::default());
        for _ in 0..90 {
            assert!(!l.step(dt, h, &ahead, &never).travel);
        }
        assert_eq!(l.rig, Pose::IDENTITY);
        let mut l = Locomotion::new(
            Pose::IDENTITY,
            Comfort {
                smooth_flight: true,
                ..Comfort::default()
            },
        );
        let first = l.step(dt, h, &ahead, &never);
        assert!(
            first.velocity.length() < FLY_SPEED * FLY_BOOST * 0.1,
            "eased in"
        );
        let mut top = 0.0f32;
        for _ in 0..180 {
            let m = l.step(dt, h, &ahead, &never);
            top = top.max(m.velocity.length());
        }
        assert!(top <= FLY_MAX + 1e-3 && top > FLY_SPEED, "{top}");
        assert!(l.vignette() > 0.9, "{}", l.vignette());
        // (where the head looks: yaw 0.3 to the left of -z)
        let d = l.rig.position;
        assert!(d.z < 0.0 && d.x < 0.0, "{d:?}");
        // let go: slows, the vignette goes
        for _ in 0..180 {
            l.step(dt, h, &Wishes::default(), &never);
        }
        assert!(l.vignette() < 0.05);
        // a wall stops it
        let mut l = Locomotion::new(
            Pose::IDENTITY,
            Comfort {
                smooth_flight: true,
                ..Comfort::default()
            },
        );
        for _ in 0..90 {
            l.step(dt, h, &ahead, &|p| p.z < -5.0);
        }
        assert!(l.rig.point(h.position).z >= -5.0 - 1e-3);
        // the vignette can be turned off
        l.comfort.vignette = false;
        assert_eq!(l.vignette(), 0.0);
    }

    /// The blink only dims (a fifth at most), over 0.3 s, the cut at its
    /// deepest - never black, never a hard step.
    #[test]
    fn the_blink_is_a_partial_dim_with_the_cut_at_its_deepest() {
        let mut l = Locomotion::new(
            Pose::IDENTITY,
            Comfort {
                blink: true,
                ..Comfort::default()
            },
        );
        let h = head();
        let dt = 1.0 / 120.0;
        let mut dims = Vec::new();
        let mut cut_at = None;
        for k in 0..60 {
            let w = Wishes {
                turn: if k == 0 { 1.0 } else { 0.0 },
                ..Default::default()
            };
            if l.step(dt, h, &w, &never).cut {
                cut_at = Some(k);
            }
            dims.push(l.blink());
        }
        let cut = cut_at.expect("a cut");
        let max = dims.iter().copied().fold(0.0, f32::max);
        assert!(max <= BLINK_DIM + 1e-6 && max > BLINK_DIM * 0.9);
        assert!(dims[cut] > BLINK_DIM * 0.9, "the cut at the deepest");
        // no step larger than a sixth of the dim a frame at 120 Hz
        for w in dims.windows(2) {
            assert!((w[1] - w[0]).abs() <= BLINK_DIM / 6.0, "{dims:?}");
        }
        assert_eq!(*dims.last().unwrap(), 0.0);
    }

    /// Smooth turning (opt-in) turns about the head at its rate, with the
    /// vignette.
    /// A place asked for (an island seen whole, "Teleport here") is one
    /// cut: the feet there, the head turned to face it; seated lifts the
    /// head as a cut too - each on the cuts' clock.
    #[test]
    fn a_place_faces_its_target_and_seated_lifts_the_head() {
        let mut l = Locomotion::new(
            Pose {
                orientation: Quat::IDENTITY,
                position: vec3(5.0, 0.0, 5.0),
            },
            Comfort::default(),
        );
        let h = head();
        let feet = vec3(100.0, 3.0, -40.0);
        let target = vec3(100.0, 3.0, -140.0);
        l.request_place(feet, target);
        let m = l.step(0.011, h, &Wishes::default(), &never);
        assert!(m.cut);
        let w = l.rig.mul(h);
        let under = l.rig.point(vec3(h.position.x, 0.0, h.position.z));
        assert!((under - feet).length() < 1e-3, "{under:?}");
        let f = w.dir(vec3(0.0, 0.0, -1.0));
        let to = (target - w.position).normalized();
        let flat = |v: Vec3| vec3(v.x, 0.0, v.z).normalized();
        assert!(flat(f).dot(flat(to)) > 0.999, "{f:?} {to:?}");
        // seated: up by the lift, but not before the cuts' clock allows
        let y = l.rig.position.y;
        l.set_seated(true);
        let m = l.step(0.011, h, &Wishes::default(), &never);
        assert!(!m.cut && l.cut_pending());
        let mut t = 0.0;
        while !l.step(0.011, h, &Wishes::default(), &never).cut {
            t += 0.011;
            assert!(t < 1.0);
        }
        assert!((l.rig.position.y - y - SEATED_LIFT).abs() < 1e-4);
        assert!(t >= CUT_SPACING - 0.03, "{t}");
        // asked again: nothing
        l.set_seated(true);
        assert!(!l.cut_pending());
    }

    /// Seated (review 12, M-5): the lift kept across every teleport, and
    /// never dropped by a move waiting at the same time; on a runtime with
    /// no floor (LOCAL: the head put at 1.6 m already) nothing is lifted
    /// (L-9).
    #[test]
    fn seated_height_is_kept_across_teleports_and_never_dropped() {
        let h = head();
        let run_cut = |l: &mut Locomotion| {
            let mut t = 0.0;
            while !l.step(0.011, h, &Wishes::default(), &never).cut {
                t += 0.011;
                assert!(t < 2.0, "no cut");
            }
        };
        let mut l = Locomotion::new(
            Pose::IDENTITY,
            Comfort {
                seated: true,
                ..Comfort::default()
            },
        );
        // the lift, then a teleport: the head as high over the new floor
        run_cut(&mut l);
        let over = |l: &Locomotion, floor: f32| l.rig.mul(h).position.y - floor;
        assert!((over(&l, 0.0) - h.position.y - SEATED_LIFT).abs() < 1e-4);
        l.request_place(vec3(30.0, 7.0, 0.0), vec3(30.0, 7.0, -50.0));
        run_cut(&mut l);
        assert!((over(&l, 7.0) - h.position.y - SEATED_LIFT).abs() < 1e-4);
        // standing again, a snap asked at once: both happen, one cut each
        l.set_seated(false);
        l.request_snap(true);
        run_cut(&mut l);
        assert!(l.cut_pending(), "the lift still waits");
        run_cut(&mut l);
        assert!(!l.cut_pending());
        assert!((over(&l, 7.0) - h.position.y).abs() < 1e-4);
        // no floor known: seated lifts nothing, before or after a teleport
        let mut l = Locomotion::new(
            Pose::IDENTITY,
            Comfort {
                seated: true,
                ..Comfort::default()
            },
        );
        l.floor_known = false;
        assert!(!l.cut_pending());
        l.request_place(vec3(10.0, 2.0, 0.0), vec3(10.0, 2.0, -50.0));
        run_cut(&mut l);
        assert!((over(&l, 2.0) - h.position.y).abs() < 1e-4);
        assert!(!l.cut_pending());
    }

    /// Without the vignette there is no boost: the flight stays at the
    /// stick's speed (the boosted flight is within the rule only with it).
    #[test]
    fn no_boost_without_the_vignette() {
        let top = |vignette: bool| {
            let mut l = Locomotion::new(
                Pose {
                    orientation: Quat::IDENTITY,
                    position: vec3(0.0, 50.0, 0.0),
                },
                Comfort {
                    smooth_flight: true,
                    vignette,
                    ..Comfort::default()
                },
            );
            let w = Wishes {
                fly: [0.0, 1.0],
                boost: true,
                ..Wishes::default()
            };
            let mut v = 0.0f32;
            for _ in 0..300 {
                v = v.max(l.step(0.011, head(), &w, &never).velocity.length());
            }
            v
        };
        assert!(top(false) <= FLY_SPEED + 1e-3, "{}", top(false));
        assert!(top(true) > FLY_SPEED * 3.0, "{}", top(true));
    }

    #[test]
    fn smooth_turns_are_opt_in() {
        let h = head();
        let mut l = Locomotion::new(
            Pose::IDENTITY,
            Comfort {
                smooth_turn: true,
                ..Comfort::default()
            },
        );
        let before = l.rig.mul(h);
        let mut m = Moved::default();
        for _ in 0..90 {
            m = l.step(
                1.0 / 90.0,
                h,
                &Wishes {
                    turn: 1.0,
                    ..Default::default()
                },
                &never,
            );
            assert!(!m.cut);
        }
        assert!(m.travel && m.turn_rate < 0.0);
        let after = l.rig.mul(h);
        let turned = before.orientation.angle_to(after.orientation).to_degrees();
        assert!(turned > 40.0 && turned < SMOOTH_TURN_DEG_S, "{turned}");
        assert!((after.position - before.position).length() < 1e-3);
        assert!(l.vignette() > 0.5);
    }
}
