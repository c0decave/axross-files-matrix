//! The flash guard in VR held to the independent meter (tests/support/m11.rs,
//! written from WCAG, not from the guard), at a headset's rates - 72, 90
//! and 120 Hz - in both eyes:
//!
//! each eye's picture made from a world (a direction and a time to a
//! colour) as the head turns, the guard's measure of it on the head's
//! angular grid (src/vr/guard.rs's `measure`, the GPU's reference) read two
//! frames late as the GPU's is, the veil laid on each eye as post.wgsl lays
//! it (towards the picture's slow average, dimmed by at most 40 %), and
//! every eye's picture as shown metered - fields of 10 degrees at the
//! eye's middle (smaller ones off its middle: stricter), at a quarter's
//! stride - twice:
//!
//! - **on the display** (each eye's pixels where they are): what a camera
//!   fixed to the headset would see. With the head still that is the
//!   reading; with the head turning it also counts the world sweeping past,
//!   which no guard of flashes calms (the window's tests keep their test
//!   pictures still on the screen; the city calms its own fine detail in
//!   motion, tests/vr_gpu.rs);
//! - **in the world** (each eye's picture read at fixed directions of the
//!   world, a 24-degree window the eyes keep in sight): what an eye held
//!   on the world sees as the head turns - the vestibulo-ocular reflex
//!   keeps it there. The guard's claim with the head moving: a flash in
//!   the world is held to the rule there.
#![cfg(feature = "vr")]

#[path = "support/m11.rs"]
mod m11;

use axross_files_matrix::flash::grid_for;
use axross_files_matrix::math::{Vec3, vec3};
use axross_files_matrix::vr::angular::{EyeView, HeadGrid, angles_of, typical_eyes};
use axross_files_matrix::vr::guard::{StereoGuard, measure_with};
use axross_files_matrix::vr::pose::Quat;
use std::collections::VecDeque;

/// Each eye's picture (pixels).
const W: usize = 128;
const H: usize = 128;
/// The GPU's measure is read this many frames late.
const LATENCY: usize = 2;

/// Linear to sRGB-encoded and back.
fn enc(l: f32) -> f32 {
    let l = l.clamp(0.0, 1.0);
    if l <= 0.0031308 {
        l * 12.92
    } else {
        1.055 * l.powf(1.0 / 2.4) - 0.055
    }
}
fn dec(e: f32) -> f32 {
    if e <= 0.04045 {
        e / 12.92
    } else {
        ((e + 0.055) / 1.055).powf(2.4)
    }
}

/// A headset's eyes, narrowed (each about 48 x 50 degrees: quicker tests,
/// still five fields across).
fn eyes() -> [EyeView; 2] {
    let mut e = typical_eyes(0.0);
    for v in &mut e {
        v.fov.left *= 0.5;
        v.fov.right *= 0.5;
        v.fov.up *= 0.5;
        v.fov.down *= 0.5;
    }
    e
}

type World = dyn Fn(Vec3, f32) -> [f32; 3];

#[derive(Debug, Default)]
struct Report {
    /// The meter's C (luminance, red) in each eye: of the pictures before
    /// the veil and as shown, on the display and in the world.
    raw: [[usize; 2]; 2],
    shown: [[usize; 2]; 2],
    raw_world: [[usize; 2]; 2],
    shown_world: [[usize; 2]; 2],
    engaged: u64,
    /// The largest difference of the veil laid on the two eyes at the same
    /// angles of the head (0..1).
    rivalry: f32,
}

/// The veil at a place of an eye's picture, between its cells (as
/// post.wgsl's `veil_at`).
fn veil_at(v: &[u8], gw: usize, gh: usize, uv: [f32; 2]) -> f32 {
    let p = [uv[0] * gw as f32 - 0.5, uv[1] * gh as f32 - 0.5];
    let (x0, y0) = (p[0].floor(), p[1].floor());
    let (fx, fy) = (p[0] - x0, p[1] - y0);
    let at = |x: f32, y: f32| {
        let xi = (x.max(0.0) as usize).min(gw - 1);
        let yi = (y.max(0.0) as usize).min(gh - 1);
        v[yi * gw + xi] as f32 / 255.0
    };
    let top = at(x0, y0) * (1.0 - fx) + at(x0 + 1.0, y0) * fx;
    let bottom = at(x0, y0 + 1.0) * (1.0 - fx) + at(x0 + 1.0, y0 + 1.0) * fx;
    top * (1.0 - fy) + bottom * fy
}

fn run(fps: f32, seconds: f32, head: &dyn Fn(f32) -> Quat, world: &World) -> Report {
    run_ex(fps, seconds, head, world, false, 1)
}

/// [`run`] with the view travelling (`moving`: a flight - what the head's
/// turn does not tell) and only every `skip`-th frame measured (the ring
/// full: the next measure takes the dropped one's time, as the guard's
/// thread merges them).
fn run_ex(
    fps: f32,
    seconds: f32,
    head: &dyn Fn(f32) -> Quat,
    world: &World,
    moving: bool,
    skip: usize,
) -> Report {
    let eyes = eyes();
    let hg = HeadGrid::for_eyes(&eyes);
    let mut guard = StereoGuard::new(hg);
    // (the eye's veil texture as the renderer's at a headset's size: about
    // a degree a texel - grid_for(1440, 1600) is 90 x 100 cells over about
    // 100 degrees; this small eye's own size would give 24 x 14)
    let vgrid = {
        let g = grid_for(1440, 1600);
        let [l, r, u, d] = eyes[0].fov.tangents();
        let deg = |a: f32, b: f32| (a.atan() - b.atan()).to_degrees();
        axross_files_matrix::flash::Grid {
            w: deg(r, l).round() as usize,
            h: deg(u, d).round() as usize,
            field: g.field,
        }
    };
    // the meter's field: 10 degrees at the eye's middle, a quarter's stride
    let field = |e: &EyeView| {
        let [l, r, _, _] = e.fov.tangents();
        let px_per_deg = W as f32 / (r - l) * std::f32::consts::PI / 180.0;
        (10.0 * px_per_deg).round() as usize
    };
    let mut meters: Vec<[m11::M11; 2]> = (0..2)
        .map(|k| {
            let f = field(&eyes[k]);
            [0, 1].map(|_| m11::M11::with_field_stride(W, H, fps, false, f, f, f / 4, f / 4))
        })
        .collect();
    // (in the world: a window of WORLD degrees each way, W x H pixels)
    let wf = (10.0 / WORLD * W as f32).round() as usize;
    let mut meters_world: Vec<[m11::M11; 2]> = (0..2)
        .map(|_| {
            [0, 1].map(|_| m11::M11::with_field_stride(W, H, fps, false, wf, wf, wf / 4, wf / 4))
        })
        .collect();
    let mut slow: [Vec<[f32; 3]>; 2] = [vec![[0.0; 3]; W * H], vec![[0.0; 3]; W * H]];
    // (the world's window as last seen by each eye, before and as shown:
    // what leaves the eye's sight keeps what it last showed)
    let mut seen_w: [[Vec<[u8; 3]>; 2]; 2] = Default::default();
    let mut queue: VecDeque<(Quat, [axross_files_matrix::vr::guard::EyeCells; 2])> =
        VecDeque::new();
    let mut rivalry = 0.0f32;
    let mut pend_dt = 0.0f32;
    let dt = 1.0 / fps;
    let frames = (seconds * fps) as usize;
    for n in 0..frames {
        let t = n as f32 * dt;
        let q = head(t);
        // the eyes' pictures as made (sRGB-encoded)
        let pics: [Vec<[f32; 3]>; 2] = [0, 1].map(|k| {
            (0..W * H)
                .map(|i| {
                    let uv = [
                        ((i % W) as f32 + 0.5) / W as f32,
                        ((i / W) as f32 + 0.5) / H as f32,
                    ];
                    let c = world(q.rotate(eyes[k].head_dir_of_uv(uv)), t);
                    [enc(c[0]), enc(c[1]), enc(c[2])]
                })
                .collect()
        });
        // the guard's measure (read LATENCY frames late)
        let cells = [0, 1].map(|k| {
            let pic = &pics[k];
            measure_with(&hg, &eyes[k], 4, &|uv| {
                let x = ((uv[0] * W as f32) as usize).min(W - 1);
                let y = ((uv[1] * H as f32) as usize).min(H - 1);
                let c = pic[y * W + x];
                [dec(c[0]), dec(c[1]), dec(c[2])]
            })
        });
        queue.push_back((q, cells));
        if queue.len() > LATENCY {
            let (mq, c) = queue.pop_front().unwrap();
            pend_dt += dt;
            if n % skip == 0 {
                guard.update([&c[0], &c[1]], mq, moving, pend_dt);
                pend_dt = 0.0;
            }
        }
        // the veil laid on each eye, the picture as shown, metered
        let veils = [0, 1].map(|k| guard.veil_for_eye(&eyes[k], q, vgrid));
        let k_slow = 1.0 - (-dt / 0.3f32).exp();
        for k in 0..2 {
            let mut raw = Vec::with_capacity(W * H);
            let mut shown = Vec::with_capacity(W * H);
            for i in 0..W * H {
                let uv = [
                    ((i % W) as f32 + 0.5) / W as f32,
                    ((i / W) as f32 + 0.5) / H as f32,
                ];
                let v = veil_at(&veils[k], vgrid.w, vgrid.h, uv).min(0.95);
                let p = pics[k][i];
                let s = slow[k][i];
                let mut o = [0.0f32; 3];
                for c in 0..3 {
                    let ground = s[c] * (1.0 - 0.4 * v);
                    o[c] = p[c] + (ground - p[c]) * v;
                    slow[k][i][c] = if n == 0 {
                        p[c]
                    } else {
                        s[c] + (o[c] - s[c]) * k_slow
                    };
                }
                let b = |x: f32| (x.clamp(0.0, 1.0) * 255.0).round() as u8;
                raw.push([b(p[0]), b(p[1]), b(p[2])]);
                shown.push([b(o[0]), b(o[1]), b(o[2])]);
            }
            // the same pictures read at fixed directions of the world
            let mut raw_w = Vec::with_capacity(W * H);
            let mut shown_w = Vec::with_capacity(W * H);
            for i in 0..W * H {
                let ax = (-0.5 + ((i % W) as f32 + 0.5) / W as f32) * WORLD;
                let ay = (0.5 - ((i / W) as f32 + 0.5) / H as f32) * WORLD;
                let d = axross_files_matrix::vr::angular::dir_of(ax.to_radians(), ay.to_radians());
                let px = eyes[k]
                    .uv_of_head_dir(q.conj().rotate(d))
                    .filter(|uv| (0.0..1.0).contains(&uv[0]) && (0.0..1.0).contains(&uv[1]))
                    .map(|uv| {
                        ((uv[1] * H as f32) as usize).min(H - 1) * W
                            + ((uv[0] * W as f32) as usize).min(W - 1)
                    });
                let last = |v: &Vec<[u8; 3]>| v.get(i).copied().unwrap_or([0; 3]);
                match px {
                    Some(j) => {
                        raw_w.push(raw[j]);
                        shown_w.push(shown[j]);
                    }
                    None => {
                        raw_w.push(last(&seen_w[k][0]));
                        shown_w.push(last(&seen_w[k][1]));
                    }
                }
            }
            seen_w[k] = [raw_w.clone(), shown_w.clone()];
            meters[k][0].push(&raw);
            meters[k][1].push(&shown);
            meters_world[k][0].push(&raw_w);
            meters_world[k][1].push(&shown_w);
        }
        // the same veil at the same angles in both eyes
        if guard.active() {
            for ax in (-20..=20).step_by(4) {
                for ay in (-20..=20).step_by(4) {
                    let d = axross_files_matrix::vr::angular::dir_of(
                        (ax as f32).to_radians(),
                        (ay as f32).to_radians(),
                    );
                    if !(eyes[0].sees(d) && eyes[1].sees(d)) {
                        continue;
                    }
                    let a = veil_at(
                        &veils[0],
                        vgrid.w,
                        vgrid.h,
                        eyes[0].uv_of_head_dir(d).unwrap(),
                    );
                    let b = veil_at(
                        &veils[1],
                        vgrid.w,
                        vgrid.h,
                        eyes[1].uv_of_head_dir(d).unwrap(),
                    );
                    rivalry = rivalry.max((a - b).abs());
                }
            }
        }
    }
    let mut r = Report {
        engaged: guard.engaged,
        rivalry,
        ..Default::default()
    };
    for k in 0..2 {
        let raw = meters[k][0].reading();
        let shown = meters[k][1].reading();
        r.raw[k] = raw.c;
        r.shown[k] = shown.c;
        r.raw_world[k] = meters_world[k][0].reading().c;
        r.shown_world[k] = meters_world[k][1].reading().c;
    }
    r
}

/// The window in the world the second reading takes (degrees each way).
const WORLD: f32 = 24.0;

/// A still world: bars 6 degrees wide, dim and brighter (a city's
/// contrast, far more than its mean).
fn bars(d: Vec3) -> f32 {
    let (ax, ay) = angles_of(d);
    let a = (ax.to_degrees() / 6.0).floor() + (ay.to_degrees() / 9.0).floor() * 0.5;
    if a.rem_euclid(2.0) < 1.0 { 0.25 } else { 0.03 }
}

fn grey(v: f32) -> [f32; 3] {
    [v, v, v]
}

fn on(t: f32, hz: f32) -> bool {
    ((t * hz * 2.0) as u32) % 2 == 1
}

const RATES: [f32; 3] = [72.0, 90.0, 120.0];

fn still(_: f32) -> Quat {
    Quat::IDENTITY
}

/// The head looking about: 8 degrees each way 1.5 times a second (up to
/// 75 degrees a second), with a nod - the world's window in sight of both
/// eyes throughout.
fn turning(t: f32) -> Quat {
    let a = (t * 1.5 * std::f32::consts::TAU).sin() * 8f32.to_radians();
    Quat::yaw(a).mul(Quat::from_axis_angle(
        vec3(1.0, 0.0, 0.0),
        (t * 2.3).sin() * 0.05,
    ))
}

/// Held to the rule: on the display with the head still, in the world with
/// it moving (both read, both said).
fn check(name: &str, r: &Report, fps: f32, moving: bool) {
    eprintln!("{name} at {fps} Hz: {r:?}");
    assert!(r.engaged > 0, "{name} {fps}: not veiled");
    let held = if moving { &r.shown_world } else { &r.shown };
    for (k, c) in held.iter().enumerate() {
        assert!(c[0] <= 6 && c[1] <= 6, "{name} {fps} eye {k}: {r:?}");
    }
    assert!(
        r.rivalry <= 0.08,
        "{name} {fps}: the eyes' veils differ by {}",
        r.rivalry
    );
}

/// The whole world flashing at 7.5 Hz (15 transitions a second): caught
/// in both eyes at each rate, still and with the head turning, within the
/// rule as shown.
#[test]
fn a_strobe_is_held_to_the_rule_in_both_eyes_at_72_90_and_120_hz() {
    let world = |d: Vec3, t: f32| grey(if on(t, 7.5) { 0.8 } else { bars(d) });
    for fps in RATES {
        for (how, head) in [
            ("still", &still as &dyn Fn(f32) -> Quat),
            ("turning", &turning),
        ] {
            let r = run(fps, 1.5, head, &world);
            assert!(
                r.raw_world[0][0] > 6 && r.raw_world[1][0] > 6,
                "the test flashes: {r:?}"
            );
            check(&format!("strobe, {how}"), &r, fps, how == "turning");
        }
    }
}

/// A checkerboard of 4-degree checks in the world reversing at 6 Hz.
#[test]
fn a_checkerboard_reversing_is_held_to_the_rule() {
    let world = |d: Vec3, t: f32| {
        let (ax, ay) = angles_of(d);
        let c = ((ax.to_degrees() / 4.0).floor() + (ay.to_degrees() / 4.0).floor()).rem_euclid(2.0)
            < 1.0;
        grey(if c ^ on(t, 6.0) { 0.7 } else { 0.02 })
    };
    for fps in RATES {
        for (how, head) in [
            ("still", &still as &dyn Fn(f32) -> Quat),
            ("turning", &turning),
        ] {
            let r = run(fps, 1.5, head, &world);
            assert!(r.raw_world[0][0] > 6, "the test flashes: {r:?}");
            check(&format!("checkerboard, {how}"), &r, fps, how == "turning");
        }
    }
}

/// Saturated red flashing at 8 Hz over a dark world (WCAG 2.3.2).
#[test]
fn a_red_flash_is_held_to_the_rule() {
    let world = |d: Vec3, t: f32| {
        let (ax, ay) = angles_of(d);
        if ax.abs() < 0.2 && ay.abs() < 0.2 && on(t, 8.0) {
            [0.9, 0.0, 0.0]
        } else {
            grey(bars(d) * 0.2)
        }
    };
    for fps in RATES {
        let r = run(fps, 1.5, &still, &world);
        assert!(r.raw[0][1] > 6, "the test flashes red: {r:?}");
        check("red", &r, fps, false);
    }
}

/// A flash only the right eye sees (beyond the left eye's edge): veiled,
/// and laid on both eyes alike where both see.
#[test]
fn a_flash_one_eye_sees_is_veiled_alike_in_both() {
    let world = |d: Vec3, t: f32| {
        let (ax, _) = angles_of(d);
        let a = ax.to_degrees();
        grey(if (22.5..27.0).contains(&a) && on(t, 7.0) {
            0.85
        } else {
            bars(d)
        })
    };
    for fps in RATES {
        let r = run(fps, 1.5, &still, &world);
        assert!(r.raw[1][0] > 6, "the right eye sees it flash: {r:?}");
        check("one eye", &r, fps, false);
    }
}

/// Ordinary use: the head turning back and forth - quickly, up to about
/// 250 degrees a second - over a still world. Everything moves on the
/// display (the display's reading of these high-contrast bars sweeping
/// past is far over the rule: that is the head's own motion, said, not
/// calmed), nothing in the world: never veiled at any rate, and the world's
/// reading calm.
#[test]
fn a_head_turning_over_a_still_world_is_never_veiled() {
    let world = |d: Vec3, _t: f32| grey(bars(d));
    let shake = |t: f32| {
        Quat::yaw((t * 2.0 * std::f32::consts::TAU).sin() * 0.35).mul(Quat::from_axis_angle(
            vec3(1.0, 0.0, 0.0),
            (t * 3.1).sin() * 0.1,
        ))
    };
    for fps in RATES {
        let r = run(fps, 2.0, &shake, &world);
        eprintln!("ordinary at {fps} Hz: {r:?}");
        assert_eq!(r.engaged, 0, "{fps}: {r:?}");
        assert_eq!(r.raw, r.shown, "nothing laid over");
        // (the shake is wide: the world's window leaves an eye's sight at
        // its ends - what it last showed is kept there)
        assert!(
            r.shown_world[0][0] <= 6 && r.shown_world[1][0] <= 6,
            "{fps}: {r:?}"
        );
    }
}

/// Every rate a headset runs at: the Quest's 72, 80, 90 and 120, the
/// Index's 144 too.
const ALL_RATES: [f32; 5] = [72.0, 80.0, 90.0, 120.0, 144.0];

/// A level in the world at time `t` (0..1 between `lo` and `hi`, as
/// linear light): a sine, a triangle, or a square whose edges are linear
/// ramps `frames` frames long at `fps` - flashes that rise over several
/// frames.
fn level(kind: &str, hz: f32, frames: f32, fps: f32, lo: f32, hi: f32, t: f32) -> f32 {
    let ph = (t * hz).fract();
    let x = match kind {
        "sq" => {
            if ph < 0.5 {
                0.0
            } else {
                1.0
            }
        }
        "sine" => 0.5 - 0.5 * (ph * std::f32::consts::TAU).cos(),
        "tri" => {
            if ph < 0.5 {
                ph * 2.0
            } else {
                2.0 - ph * 2.0
            }
        }
        "ramp" => {
            let r = frames / fps * hz;
            if ph < 0.5 - r {
                0.0
            } else if ph < 0.5 {
                1.0 - (0.5 - ph) / r
            } else if ph < 1.0 - r {
                1.0
            } else {
                (1.0 - ph) / r
            }
        }
        _ => unreachable!(),
    };
    lo + (hi - lo) * x
}

/// The head turning steadily at `deg_s` degrees a second.
fn yawing(deg_s: f32) -> impl Fn(f32) -> Quat {
    move |t: f32| Quat::yaw((t - 1.0) * deg_s.to_radians())
}

/// A slow-rising flash - a 4 Hz sine, a 4 Hz triangle, a 5 Hz square with
/// edges 9 frames long, C 8 to 10 - over the whole view (or a patch 16
/// degrees wide ahead), the head looking about or turning at `deg_s`:
/// caught at every rate, within the rule in the world (review 12, H-1:
/// told only against the last frame, at 80 to 144 Hz such a flash changed
/// each cell too little a frame to count as "in place" while the head
/// moved, and was never veiled; against a fixed time back, a swing that
/// turned at about half that time slipped through at some rates).
fn slow_rising(
    kind: &'static str,
    head: &dyn Fn(f32) -> Quat,
    how: &str,
    patch: f32,
    moving: bool,
) {
    let frames = if kind == "ramp" { 9.0 } else { 0.0 };
    let hz = if kind == "ramp" { 5.0 } else { 4.0 };
    for fps in ALL_RATES {
        let world = move |d: Vec3, t: f32| {
            let (ax, ay) = angles_of(d);
            let inside =
                patch <= 0.0 || (ax.to_degrees().abs() < patch && ay.to_degrees().abs() < patch);
            grey(if inside {
                level(kind, hz, frames, fps, 0.03, 0.7, t)
            } else {
                bars(d)
            })
        };
        let r = run_ex(fps, 2.0, head, &world, moving, 1);
        assert!(r.raw_world[0][0] > 6, "the test flashes: {r:?}");
        check(&format!("{kind}, {how}"), &r, fps, true);
    }
}

#[test]
fn a_slow_rising_sine_is_held_while_the_head_looks_about() {
    slow_rising("sine", &turning, "looking about", 0.0, false);
}

#[test]
fn a_slow_rising_triangle_is_held_while_the_head_looks_about() {
    slow_rising("tri", &turning, "looking about", 0.0, false);
}

#[test]
fn a_square_with_ramped_edges_is_held_while_the_head_looks_about() {
    slow_rising("ramp", &turning, "looking about", 0.0, false);
}

#[test]
fn slow_rising_flashes_are_held_while_the_head_turns_slowly_or_fast() {
    for kind in ["sine", "tri", "ramp"] {
        for deg_s in [6.0, 30.0] {
            slow_rising(kind, &yawing(deg_s), &format!("{deg_s} deg/s"), 0.0, false);
        }
    }
}

#[test]
fn slow_rising_flashes_are_held_in_flight() {
    for kind in ["sine", "tri", "ramp"] {
        slow_rising(kind, &still, "in flight", 0.0, true);
    }
    slow_rising("tri", &turning, "in flight, looking about", 0.0, true);
}

#[test]
fn a_slow_rising_patch_ahead_is_held_while_the_head_looks_about() {
    for kind in ["sine", "tri", "ramp"] {
        slow_rising(kind, &turning, "a patch, looking about", 8.0, false);
    }
}

/// A square flash the size of a field - a patch 10 degrees wide, half a
/// field off the fields' grid - at 2.9 to 5 Hz, the head looking about
/// (review 12 confirmation, L-5: at 3.0 Hz the world read C 7 with the
/// guard as without it - the flash's edges swept across the fields by the
/// head flickered beside the fields it filled; the veil now reaches half a
/// field further while the view moves). From 3.0 Hz: within the rule at
/// every rate. At 2.9 Hz - under three flashes a second, within WCAG
/// itself (unguarded C 6 at most) - the guard veils it from its fourth
/// transition in a second, and the veil's arrival is one change of the
/// picture more: C 7 in one eye at one rate, held at no more than the
/// flash's own reading and one (docs/FLASH_SAFETY.md, "In VR").
#[test]
fn a_flash_the_size_of_a_field_is_held_while_the_head_looks_about() {
    for hz in [2.9f32, 3.0, 3.3, 4.0, 5.0] {
        for fps in ALL_RATES {
            let world = move |d: Vec3, t: f32| {
                let (ax, ay) = angles_of(d);
                let inside = ax.to_degrees().abs() < 5.0 && ay.to_degrees().abs() < 5.0;
                grey(if inside {
                    level("sq", hz, 0.0, fps, 0.03, 0.7, t)
                } else {
                    bars(d)
                })
            };
            let r = run_ex(fps, 2.0, &turning, &world, false, 1);
            let name = format!("a field's square at {hz} Hz, looking about");
            if hz >= 3.0 {
                assert!(r.raw_world[0][0] >= 6, "the test flashes: {r:?}");
                check(&name, &r, fps, true);
            } else {
                eprintln!("{name} at {fps} Hz: {r:?}");
                assert!(r.engaged > 0, "{name} {fps}: not veiled");
                for k in 0..2 {
                    let (raw, shown) = (r.raw_world[k][0], r.shown_world[k][0]);
                    assert!(raw <= 6, "the flash itself is within the rule: {r:?}");
                    assert!(shown <= (raw + 1).max(6), "{name} {fps} eye {k}: {r:?}");
                }
            }
        }
    }
}

/// The guard's thread behind: every second frame's measure dropped, its
/// time going to the next (the thread merges what it cannot keep up
/// with) - a slow-rising flash still caught at every rate.
#[test]
fn a_slow_rising_flash_is_held_with_every_other_measure_dropped() {
    for kind in ["sine", "tri"] {
        for fps in ALL_RATES {
            let world = move |d: Vec3, t: f32| {
                let _ = d;
                grey(level(kind, 4.0, 0.0, fps, 0.03, 0.7, t))
            };
            let r = run_ex(fps, 2.0, &turning, &world, false, 2);
            assert!(r.raw_world[0][0] > 6, "the test flashes: {r:?}");
            check(&format!("{kind}, every other measure"), &r, fps, true);
        }
    }
}

/// The guard's cost a frame at a headset's real field of view (typical
/// eyes, about 100 degrees each), the head turning and a fifth of the
/// cells swinging every frame - what its thread must keep up with at 72 to
/// 144 Hz (review 12, H-4). A measure, said: `--ignored --nocapture`.
#[test]
#[ignore]
fn the_guard_s_cost_a_frame_at_a_headset_s_field_of_view() {
    let eyes = typical_eyes(0.0);
    let hg = HeadGrid::for_eyes(&eyes);
    let mut g = StereoGuard::new(hg);
    let n = hg.n();
    let mut cells = [0, 1].map(|_| axross_files_matrix::vr::guard::EyeCells::blank(n));
    for c in &mut cells {
        for i in 0..n {
            let v = ((i * 7919) % 97) as f32 / 97.0 * 0.4;
            c.lum[i] = v;
            c.top[i] = v;
            c.bottom[i] = v;
            c.seen[i] = 1.0;
        }
    }
    let frames = 300;
    let t0 = std::time::Instant::now();
    for k in 0..frames {
        let q = Quat::yaw((k as f32 / 90.0 * 3.0).sin() * 0.3);
        for c in &mut cells {
            for i in (k % 5..n).step_by(5) {
                c.lum[i] = (c.lum[i] + 0.13).fract() * 0.5;
            }
        }
        g.update([&cells[0], &cells[1]], q, k % 2 == 0, 1.0 / 90.0);
    }
    let ms = t0.elapsed().as_secs_f64() * 1000.0 / frames as f64;
    eprintln!(
        "the guard's cost: grid {} x {} ({} cells), {:.2} ms a frame (a frame at 90 Hz: 11.1 ms, at 144 Hz: 6.9 ms)",
        hg.w, hg.h, n, ms
    );
}
