//! The photosensitivity guard, as axross-amp's (src/viz/flashguard.rs):
//! whatever the city shows - a fast flight past lit towers, the teleport's
//! warp, a search hit's pillar - may not flash more than three times in any
//! second (WCAG 2.3.1: six transitions) nor flash in saturated red (2.3.2).
//!
//! The picture as shown is measured on the GPU on a grid of cells (each
//! cell's mean relative luminance over its area and its saturated-red
//! value, read back two frames later). Each cell's luminance is followed
//! with hysteresis: a transition is a swing of 0.1 or more between two
//! extremes whose darker end is below 0.8 (or 20 in the red value). A
//! *field* - a third of the picture each way, a 10° view when the city
//! fills the screen, at a twelfth's stride - transits, alternating with its
//! last, when a quarter of its cells transit in one direction at the same
//! time (40 ms, as WCAG counts) whatever the rest of the field does - a
//! checkerboard reversing turns a quarter bright and a quarter dark at
//! once, and is a flash; and while the view is still, also when within
//! 100 ms more of its cells turn one way than the other by a quarter of
//! the field and its mean swings that way (a flash that builds up over a
//! few frames). Lit things moving across a field turn its cells one after
//! another, never a quarter at once. Where a field has transited four times in
//! the last second, the guard lays a veil over its cells, with soft edges:
//! the picture there is blended towards its own slow average (a third of a
//! second), 85 % - 95 % once it reaches six, dimmed by at most 40 % (never
//! black) - and the veil lifts a second after the danger has passed,
//! slowly.

/// The grid's cells across and down (the luminance texture's size).
pub const GRID_W: usize = 48;
pub const GRID_H: usize = 27;
/// A field: a third of the picture each way, moved by a twelfth.
const FIELD_W: usize = GRID_W / 3;
const FIELD_H: usize = GRID_H / 3;
const STRIDE_W: usize = GRID_W / 12;
const STRIDE_H: usize = GRID_H / 9;
/// WCAG's thresholds.
const STEP: f32 = 0.1;
const DARK: f32 = 0.8;
const RED_STEP: f32 = 20.0;
/// What happens "at once" (seconds).
const AT_ONCE: f32 = 0.1;
/// What happens "at the same time" (seconds: WCAG's and the meter's),
/// at least the frame itself.
const CONCURRENT: f32 = 0.04;
/// The share of a field that must transit together.
const AREA: f32 = 0.25;
/// Field transitions in the last second from which the veil comes, and
/// from which it closes further.
const VEIL_AT: usize = 4;
const CLOSE_AT: usize = 6;

#[derive(Clone, Copy, Debug)]
struct Track {
    /// The last confirmed extreme, and the running extreme since.
    last: f32,
    run: f32,
    /// +1 rising, -1 falling, 0 not yet known.
    dir: i8,
    /// When it last transited (seconds, and the frame), and which way.
    when: f32,
    frame: u64,
    which: i8,
    /// That transition changed the cell where it is: not explained by the
    /// picture moving (see [`motion_shifts`]).
    in_place: bool,
}

impl Track {
    fn new(v: f32) -> Track {
        Track {
            last: v,
            run: v,
            dir: 0,
            when: -10.0,
            frame: 0,
            which: 0,
            in_place: true,
        }
    }

    /// Feeds a value; Some(direction) when a transition completes.
    fn push(&mut self, v: f32, step: f32, dark_rule: bool) -> Option<i8> {
        let counts = |a: f32, b: f32| (a - b).abs() >= step && (!dark_rule || a.min(b) < DARK);
        match self.dir {
            0 => {
                if counts(v, self.last) {
                    self.dir = if v > self.last { 1 } else { -1 };
                    self.run = v;
                    let d = self.dir;
                    self.last = v;
                    return Some(d);
                }
                None
            }
            d => {
                // still going the same way: a further extreme
                if (d > 0 && v > self.run) || (d < 0 && v < self.run) {
                    self.run = v;
                    return None;
                }
                // turned back far enough: the swing to the new side counts
                if counts(v, self.run) {
                    self.last = self.run;
                    self.run = v;
                    self.dir = -d;
                    return Some(-d);
                }
                None
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
struct Field {
    /// Its transitions' times in the last second, and the last direction.
    times: Vec<f32>,
    last_dir: [i8; 2],
    /// Its mean luminance followed as a cell's is (with a quarter of the
    /// step: a quarter of its area swinging by 0.1): a flash moves it, lit
    /// things passing across hardly.
    mean: Option<Track>,
    /// When it was last dangerous.
    danger_at: f32,
    level: f32,
    /// (after a transition both ways at once: the frame until which the
    /// same cells are not counted again, per channel)
    both_until: [u64; 2],
}

/// The guard's state.
#[derive(Clone, Debug)]
pub struct FlashGuard {
    lum: Vec<Track>,
    red: Vec<Track>,
    fields: Vec<Field>,
    /// Per cell: the veil now (0..0.95).
    pub veil: Vec<f32>,
    time: f32,
    /// The last frame's cells (the picture moving is told from them).
    prev_lum: Vec<f32>,
    prev_red: Vec<f32>,
    /// Frames measured, and their mean interval (seconds).
    frame: u64,
    dt_mean: f32,
    started: bool,
    /// How many times a field reached the veil (tests, the stats).
    pub engaged: u64,
    /// The view moves (set before each frame): only what changes at the
    /// same moment counts then - over a few frames, motion changes cells
    /// one after another, which is no flash.
    pub moving: bool,
}

impl Default for FlashGuard {
    fn default() -> FlashGuard {
        FlashGuard::new()
    }
}

fn field_origins() -> impl Iterator<Item = (usize, usize)> {
    (0..=(GRID_H - FIELD_H) / STRIDE_H).flat_map(|fy| {
        (0..=(GRID_W - FIELD_W) / STRIDE_W).map(move |fx| (fx * STRIDE_W, fy * STRIDE_H))
    })
}

impl FlashGuard {
    pub fn new() -> FlashGuard {
        FlashGuard {
            lum: Vec::new(),
            red: Vec::new(),
            fields: vec![Field::default(); field_origins().count()],
            veil: vec![0.0; GRID_W * GRID_H],
            time: 0.0,
            prev_lum: Vec::new(),
            prev_red: Vec::new(),
            frame: 0,
            dt_mean: 1.0 / 60.0,
            started: false,
            engaged: 0,
            moving: false,
        }
    }

    /// Whether a veil lies anywhere now.
    pub fn active(&self) -> bool {
        self.veil.iter().any(|v| *v > 0.01)
    }

    /// One measured frame (`lum` and `red` per cell, row by row), `dt`
    /// seconds after the last; the veil per cell.
    pub fn update(&mut self, lum: &[f32], red: &[f32], dt: f32) -> &[f32] {
        let n = GRID_W * GRID_H;
        if lum.len() < n || red.len() < n {
            return &self.veil;
        }
        self.time += dt.clamp(0.0, 0.5);
        self.frame += 1;
        if dt > 0.0 {
            self.dt_mean += (dt.clamp(0.001, 0.5) - self.dt_mean) * 0.1;
        }
        let now = self.time;
        let frame = self.frame;
        // (\"at the same time\": the frames within 40 ms, at least this one)
        let conc = ((CONCURRENT / self.dt_mean).round() as u64).max(1);
        if !self.started {
            self.lum = lum[..n].iter().map(|&v| Track::new(v)).collect();
            self.red = red[..n].iter().map(|&v| Track::new(v)).collect();
            self.prev_lum = lum[..n].to_vec();
            self.prev_red = red[..n].to_vec();
            self.started = true;
            return &self.veil;
        }
        // (while the view moves: how far the picture moved, field by
        // field - a change it explains is motion, one it does not is in
        // place)
        let shifts = if self.moving {
            motion_shifts(&lum[..n], &self.prev_lum)
        } else {
            vec![(0, 0); GRID_W * GRID_H]
        };
        // (and the zoom that lines the whole picture up best: the wheel, a
        // flight straight ahead - the picture grows or shrinks about its
        // middle, which no shift of a field explains near the middle)
        let zoom = if self.moving {
            motion_zoom(&lum[..n], &self.prev_lum)
        } else {
            None
        };
        let moved = |prev: &[f32], now: &[f32], i: usize| -> f32 {
            let (dx, dy) = shifts[i];
            let (x, y) = ((i % GRID_W) as i32 - dx, (i / GRID_W) as i32 - dy);
            let j = if x >= 0 && y >= 0 && (x as usize) < GRID_W && (y as usize) < GRID_H {
                y as usize * GRID_W + x as usize
            } else {
                i
            };
            let shifted = (now[i] - prev[j]).abs();
            match zoom {
                Some(z) => shifted.min((now[i] - zoomed(prev, i, z)).abs()),
                None => shifted,
            }
        };
        for i in 0..n {
            if let Some(d) = self.lum[i].push(lum[i], STEP, true) {
                self.lum[i].when = now;
                self.lum[i].frame = frame;
                self.lum[i].which = d;
                self.lum[i].in_place = moved(&self.prev_lum, lum, i) >= STEP * 0.75;
            }
            if let Some(d) = self.red[i].push(red[i], RED_STEP, false) {
                self.red[i].when = now;
                self.red[i].frame = frame;
                self.red[i].which = d;
                self.red[i].in_place = moved(&self.prev_red, red, i) >= RED_STEP * 0.75;
            }
        }
        self.prev_lum.copy_from_slice(&lum[..n]);
        self.prev_red.copy_from_slice(&red[..n]);
        let mut target = vec![0.0f32; n];
        for (k, (x0, y0)) in field_origins().enumerate() {
            let mut up = [0usize; 2];
            let mut down = [0usize; 2];
            let mut up_now = [0usize; 2];
            let mut down_now = [0usize; 2];
            let mut sum = 0.0f32;
            for y in y0..y0 + FIELD_H {
                for x in x0..x0 + FIELD_W {
                    sum += lum[y * GRID_W + x];
                    for (j, tracks) in [&self.lum, &self.red].into_iter().enumerate() {
                        let t = &tracks[y * GRID_W + x];
                        if now - t.when <= AT_ONCE {
                            if t.which > 0 {
                                up[j] += 1;
                            } else if t.which < 0 {
                                down[j] += 1;
                            }
                        }
                        if frame - t.frame < conc && t.in_place {
                            if t.which > 0 {
                                up_now[j] += 1;
                            } else if t.which < 0 {
                                down_now[j] += 1;
                            }
                        }
                    }
                }
            }
            let cells = (FIELD_W * FIELD_H) as f32;
            let f = &mut self.fields[k];
            f.times.retain(|t| now - t <= 1.0);
            let mean = sum / cells;
            let track = f.mean.get_or_insert_with(|| Track::new(mean));
            if let Some(d) = track.push(mean, STEP * AREA, true) {
                track.when = now;
                track.which = d;
            }
            let (mean_when, mean_which) = (track.when, track.which);
            for j in 0..2 {
                // (by the net share: lit things passing - motion - brighten
                // as many cells as they darken, and the field as a whole
                // does not flash; a flash turns its cells one way)
                let net = up[j] as f32 - down[j] as f32;
                let mut dir = if net >= cells * AREA {
                    1
                } else if -net >= cells * AREA {
                    -1
                } else {
                    0
                };
                // (and the field's own mean swung that way too: a quarter of
                // its area flashing by 0.1 moves it by 0.025 at least)
                if j == 0 && dir != 0 && !(mean_which == dir && now - mean_when <= AT_ONCE * 2.0) {
                    dir = 0;
                }
                // (while the view moves, cells change one after another as
                // things pass: over a few frames that is motion - only
                // what changes at the same moment counts then, below)
                if self.moving {
                    dir = 0;
                }
                // A quarter of the field turning one way at the same time
                // (40 ms) is a transition whatever the rest does: a quarter
                // turning bright while another turns dark - a pattern
                // reversing, two halves in turn - is one too, the other
                // way than the last (counted once for those frames).
                let (bu, bd) = (
                    up_now[j] as f32 >= cells * AREA,
                    down_now[j] as f32 >= cells * AREA,
                );
                if bu && bd {
                    if frame >= f.both_until[j] {
                        dir = if f.last_dir[j] > 0 { -1 } else { 1 };
                        f.both_until[j] = frame + conc;
                    }
                } else if bu {
                    dir = 1;
                } else if bd {
                    dir = -1;
                }
                if dir != 0 && dir != f.last_dir[j] {
                    f.last_dir[j] = dir;
                    f.times.push(now);
                    if std::env::var_os("AFM_GUARD_TRACE").is_some() {
                        eprintln!(
                            "guard {now:.2}s field {k} ({x0},{y0}) {} up {} down {} (at once {} {}) of {cells}, mean {mean:.3}, moving {}, count {}",
                            if j == 0 { "lum" } else { "red" },
                            up[j],
                            down[j],
                            up_now[j],
                            down_now[j],
                            self.moving,
                            f.times.len()
                        );
                    }
                }
            }
            let count = f.times.len();
            if count >= VEIL_AT {
                if f.level == 0.0 {
                    self.engaged += 1;
                }
                f.danger_at = now;
                f.level = if count >= CLOSE_AT { 0.95 } else { 0.85 };
            } else if now - f.danger_at > 1.0 {
                f.level = 0.0;
            }
            if f.level > 0.0 {
                for y in y0..y0 + FIELD_H {
                    for x in x0..x0 + FIELD_W {
                        let c = &mut target[y * GRID_W + x];
                        *c = c.max(f.level);
                    }
                }
            }
        }
        // (soft edges: the veil fades out over two cells round a field,
        // and a little inside it - never a hard-edged block)
        let target = soften(&target);
        // the veil comes at once and goes over about two seconds
        for (v, t) in self.veil.iter_mut().zip(target) {
            *v = if t > *v { t } else { (*v - dt * 0.5).max(t) };
        }
        &self.veil
    }

    /// The veil as bytes (a texture's rows).
    pub fn veil_bytes(&self) -> Vec<u8> {
        self.veil
            .iter()
            .map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)
            .collect()
    }
}

/// How far the picture moved since the last frame, for each cell: the
/// shift (in cells, at most three each way) that best lines the last
/// frame's field up with this one's - field by field, each cell taking
/// that of the field whose middle is nearest (a flight streams the
/// picture outwards, a turn shifts it whole). A cell that changed by as
/// much after the shift as before it changed where it is.
fn motion_shifts(now: &[f32], prev: &[f32]) -> Vec<(i32, i32)> {
    const REACH: i32 = 3;
    let fields: Vec<(usize, usize)> = field_origins().collect();
    let best: Vec<(i32, i32)> = fields
        .iter()
        .map(|&(x0, y0)| {
            // (the mean difference of the field's cells against the last
            // frame's shifted by dx, dy - row by row, the overlap only)
            let cost = |dx: i32, dy: i32| -> f32 {
                let (mut sum, mut k) = (0.0f32, 0usize);
                let xa = (x0 as i32).max(dx) as usize;
                let xb = ((x0 + FIELD_W) as i32).min(GRID_W as i32 + dx) as usize;
                if xb <= xa {
                    return f32::MAX;
                }
                for y in y0..y0 + FIELD_H {
                    let py = y as i32 - dy;
                    if py < 0 || py as usize >= GRID_H {
                        continue;
                    }
                    let row = &now[y * GRID_W + xa..y * GRID_W + xb];
                    let p0 = py as usize * GRID_W + (xa as i32 - dx) as usize;
                    let prow = &prev[p0..p0 + (xb - xa)];
                    sum += row
                        .iter()
                        .zip(prow)
                        .map(|(a, b)| (a - b).abs())
                        .sum::<f32>();
                    k += xb - xa;
                }
                if k * 2 < FIELD_W * FIELD_H {
                    f32::MAX
                } else {
                    sum / k as f32
                }
            };
            let still = cost(0, 0);
            let mut best = ((0, 0), still);
            for dy in -REACH..=REACH {
                for dx in -REACH..=REACH {
                    if (dx, dy) != (0, 0) {
                        let c = cost(dx, dy);
                        if c < best.1 {
                            best = ((dx, dy), c);
                        }
                    }
                }
            }
            // (a shift that explains the change much better than none)
            if best.1 < still * 0.7 { best.0 } else { (0, 0) }
        })
        .collect();
    nearest_field().iter().map(|&k| best[k]).collect()
}

/// The last frame's value at cell `i` were the picture grown by `z` about
/// its middle (bilinear between cells).
fn zoomed(prev: &[f32], i: usize, z: f32) -> f32 {
    let (cx, cy) = (GRID_W as f32 * 0.5, GRID_H as f32 * 0.5);
    let x = ((i % GRID_W) as f32 + 0.5 - cx) / z + cx - 0.5;
    let y = ((i / GRID_W) as f32 + 0.5 - cy) / z + cy - 0.5;
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let at = |xx: f32, yy: f32| {
        let xx = xx.clamp(0.0, GRID_W as f32 - 1.0) as usize;
        let yy = yy.clamp(0.0, GRID_H as f32 - 1.0) as usize;
        prev[yy * GRID_W + xx]
    };
    let top = at(x0, y0) * (1.0 - fx) + at(x0 + 1.0, y0) * fx;
    let bottom = at(x0, y0 + 1.0) * (1.0 - fx) + at(x0 + 1.0, y0 + 1.0) * fx;
    top * (1.0 - fy) + bottom * fy
}

/// The zoom (about the picture's middle, from a sixth smaller to a sixth
/// larger) that explains the change from the last frame much better than
/// none, if one does.
fn motion_zoom(now: &[f32], prev: &[f32]) -> Option<f32> {
    let cost = |z: f32| -> f32 {
        (0..now.len())
            .map(|i| (now[i] - zoomed(prev, i, z)).abs())
            .sum::<f32>()
    };
    let still = cost(1.0);
    let best = [0.85f32, 0.9, 0.95, 0.975, 1.025, 1.05, 1.1, 1.15]
        .into_iter()
        .map(|z| (z, cost(z)))
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    (best.1 < still * 0.7).then_some(best.0)
}

/// For each cell, the field whose middle is nearest (worked out once).
fn nearest_field() -> &'static [usize] {
    static NEAREST: std::sync::OnceLock<Vec<usize>> = std::sync::OnceLock::new();
    NEAREST.get_or_init(|| {
        let fields: Vec<(usize, usize)> = field_origins().collect();
        (0..GRID_W * GRID_H)
            .map(|i| {
                let (x, y) = ((i % GRID_W) as f32 + 0.5, (i / GRID_W) as f32 + 0.5);
                fields
                    .iter()
                    .enumerate()
                    .min_by(|a, b| {
                        let d = |f: &(usize, usize)| {
                            let cx = f.0 as f32 + FIELD_W as f32 * 0.5 - x;
                            let cy = f.1 as f32 + FIELD_H as f32 * 0.5 - y;
                            cx * cx + cy * cy
                        };
                        d(a.1).total_cmp(&d(b.1))
                    })
                    .map_or(0, |(k, _)| k)
            })
            .collect()
    })
}

/// A veil's cells with soft edges: the larger of 80 % of a cell's own
/// level and its neighbourhood's mean (five cells each way).
fn soften(target: &[f32]) -> Vec<f32> {
    let blur = |src: &[f32], dx: usize, dy: usize| -> Vec<f32> {
        let mut out = vec![0.0f32; src.len()];
        for y in 0..GRID_H {
            for x in 0..GRID_W {
                let (mut sum, mut n) = (0.0, 0.0);
                for k in -2i32..=2 {
                    let (xx, yy) = (x as i32 + k * dx as i32, y as i32 + k * dy as i32);
                    if xx >= 0 && yy >= 0 && (xx as usize) < GRID_W && (yy as usize) < GRID_H {
                        sum += src[yy as usize * GRID_W + xx as usize];
                        n += 1.0;
                    }
                }
                out[y * GRID_W + x] = sum / n;
            }
        }
        out
    };
    let b = blur(&blur(target, 1, 0), 0, 1);
    target
        .iter()
        .zip(b)
        .map(|(t, m)| (t * 0.8).max(m))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(
        guard: &mut FlashGuard,
        seconds: f32,
        fps: f32,
        frame: impl Fn(f32) -> (f32, f32),
    ) -> f32 {
        let n = GRID_W * GRID_H;
        let mut max_veil = 0.0f32;
        let frames = (seconds * fps) as usize;
        for k in 0..frames {
            let t = k as f32 / fps;
            let (l, r) = frame(t);
            let veil = guard.update(&vec![l; n], &vec![r; n], 1.0 / fps);
            max_veil = max_veil.max(veil.iter().copied().fold(0.0, f32::max));
        }
        max_veil
    }

    #[test]
    fn a_ten_hertz_flicker_is_veiled_within_a_second() {
        let mut g = FlashGuard::new();
        let v = run(&mut g, 1.0, 60.0, |t| {
            (
                if ((t * 20.0) as u32).is_multiple_of(2) {
                    0.05
                } else {
                    0.6
                },
                0.0,
            )
        });
        assert!(v >= 0.85, "{v}");
        assert!(g.engaged > 0);
    }

    #[test]
    fn calm_pictures_and_slow_changes_are_left_alone() {
        let mut g = FlashGuard::new();
        assert_eq!(run(&mut g, 3.0, 60.0, |_| (0.2, 0.0)), 0.0);
        // one flash a second: two transitions a second, within the rule
        let mut g = FlashGuard::new();
        assert_eq!(
            run(&mut g, 4.0, 60.0, |t| (
                if t.fract() < 0.5 { 0.05 } else { 0.6 },
                0.0
            )),
            0.0
        );
        // small swings (under 0.1) never count
        let mut g = FlashGuard::new();
        assert_eq!(
            run(&mut g, 2.0, 60.0, |t| (
                if ((t * 20.0) as u32).is_multiple_of(2) {
                    0.10
                } else {
                    0.18
                },
                0.0
            )),
            0.0
        );
        // bright swings above 0.8 never count either
        let mut g = FlashGuard::new();
        assert_eq!(
            run(&mut g, 2.0, 60.0, |t| (
                if ((t * 20.0) as u32).is_multiple_of(2) {
                    0.82
                } else {
                    0.95
                },
                0.0
            )),
            0.0
        );
    }

    #[test]
    fn lit_things_moving_across_are_no_flash() {
        // bright towers three cells wide sweeping across the picture a
        // cell a frame (an eighth of a picture's width apart, as a fast
        // turn sweeps them): each cell lit and dark as one passes, but at
        // no time a quarter of a field at once
        let mut g = FlashGuard::new();
        g.moving = true;
        let n = GRID_W * GRID_H;
        for k in 0..120 {
            let lum: Vec<f32> = (0..n)
                .map(|i| {
                    let x = i % GRID_W;
                    if (x + k) % 24 < 4 { 0.4 } else { 0.03 }
                })
                .collect();
            g.update(&lum, &vec![0.0; n], 1.0 / 60.0);
        }
        assert!(!g.active(), "motion veiled");
        assert_eq!(g.engaged, 0);
    }

    /// Frames of a grid picture made by `cell(x, y, t)`, at `fps` for
    /// `seconds`: whether the guard veiled.
    fn engages(fps: f32, seconds: f32, cell: impl Fn(usize, usize, f32) -> f32) -> bool {
        engages_as(false, fps, seconds, cell)
    }

    fn engages_as(
        moving: bool,
        fps: f32,
        seconds: f32,
        cell: impl Fn(usize, usize, f32) -> f32,
    ) -> bool {
        let mut g = FlashGuard::new();
        g.moving = moving;
        let n = GRID_W * GRID_H;
        for k in 0..(seconds * fps) as usize {
            let t = k as f32 / fps;
            let lum: Vec<f32> = (0..n).map(|i| cell(i % GRID_W, i / GRID_W, t)).collect();
            g.update(&lum, &vec![0.0; n], 1.0 / fps);
        }
        g.engaged > 0
    }

    #[test]
    fn a_pattern_reversing_is_a_flash_however_its_parts_turn() {
        // (as many cells turning dark as light, at the same moment: no
        // motion - each cell flashes where it is)
        let on = |t: f32, hz: f32| ((t * hz * 2.0 + 1e-3) as u32) % 2 == 1;
        for fps in [30.0, 60.0, 144.0] {
            for checks in [1, 2, 4, 8, 16] {
                assert!(
                    engages(fps, 2.0, |x, y, t| {
                        if ((x / checks + y / checks) % 2 == 0) == on(t, 7.5) {
                            0.6
                        } else {
                            0.05
                        }
                    }),
                    "checks of {checks} cells at {fps} fps"
                );
            }
            // two halves in turn; stripes; a strobe with 45 % going the
            // other way
            assert!(engages(fps, 2.0, |x, _, t| {
                if (x < GRID_W / 2) == on(t, 7.5) {
                    0.6
                } else {
                    0.05
                }
            }));
            assert!(engages(fps, 2.0, |x, _, t| if (x % 8 < 4) == on(t, 7.5) {
                0.6
            } else {
                0.05
            }));
            assert!(engages(fps, 2.0, |x, y, t| {
                let other = (x * 7 + y * 13) % 20 < 9;
                if on(t, 10.0) != other { 0.6 } else { 0.05 }
            }));
        }
        // while the view moves too (a pattern reversing behind a flight) -
        // checks of eight cells and more: a reversal of smaller ones is
        // nearly the same picture as a shift of a few cells (see
        // FLASH_SAFETY.md)
        for checks in [8, 16] {
            assert!(engages_as(true, 60.0, 2.0, |x, y, t| {
                if ((x / checks + y / checks) % 2 == 0) == on(t, 7.5) {
                    0.6
                } else {
                    0.05
                }
            }));
        }
        assert!(engages_as(true, 60.0, 2.0, |_, _, t| if on(t, 4.0) {
            0.6
        } else {
            0.05
        }));
        // and slower than the rule, never
        assert!(!engages(60.0, 3.0, |x, y, t| {
            if ((x / 4 + y / 4) % 2 == 0) == on(t, 1.0) {
                0.6
            } else {
                0.05
            }
        }));
    }

    #[test]
    fn telling_motion_costs_little() {
        // (every frame while the view moves: well under a millisecond)
        let now: Vec<f32> = (0..GRID_W * GRID_H)
            .map(|i| (i * 37 % 101) as f32 / 101.0)
            .collect();
        let prev: Vec<f32> = (0..GRID_W * GRID_H)
            .map(|i| (i * 41 % 97) as f32 / 97.0)
            .collect();
        let _ = motion_shifts(&now, &prev);
        let t = std::time::Instant::now();
        for _ in 0..20 {
            std::hint::black_box(motion_shifts(&now, &prev));
            std::hint::black_box(motion_zoom(&now, &prev));
        }
        let each = t.elapsed().as_secs_f64() * 1000.0 / 20.0;
        eprintln!("telling motion: {each:.3} ms a frame");
        // (a busy machine's margin: a millisecond and a half)
        let limit = if cfg!(debug_assertions) { 30.0 } else { 1.5 };
        assert!(each < limit, "{each:.3} ms a frame");
    }

    #[test]
    fn a_picture_growing_about_its_middle_is_motion() {
        // the wheel: lit squares growing out from the middle by a twentieth
        // a frame for a second, then shrinking back - no flash; a strobe
        // over it is one
        let picture = |t: f32| -> Vec<f32> {
            let k = (t * 60.0).round();
            let z = 1.05f32.powf(if k <= 60.0 { k } else { 120.0 - k });
            (0..GRID_W * GRID_H)
                .map(|i| {
                    let x = ((i % GRID_W) as f32 + 0.5 - 24.0) / z;
                    let y = ((i / GRID_W) as f32 + 0.5 - 13.5) / z;
                    if (x.abs() as i32 / 3 + y.abs() as i32 / 3) % 2 == 0 {
                        0.5
                    } else {
                        0.04
                    }
                })
                .collect()
        };
        let on = |t: f32| ((t * 15.0 + 1e-3) as u32) % 2 == 1;
        for (strobe, veiled) in [(false, false), (true, true)] {
            let mut g = FlashGuard::new();
            g.moving = true;
            let n = GRID_W * GRID_H;
            for k in 0..120 {
                let t = k as f32 / 60.0;
                let mut lum = picture(t);
                if strobe && on(t) {
                    lum.iter_mut().for_each(|v| *v += 0.3);
                }
                g.update(&lum, &vec![0.0; n], 1.0 / 60.0);
            }
            assert_eq!(g.engaged > 0, veiled, "strobe {strobe}");
        }
    }

    #[test]
    fn a_picture_moving_is_told_from_one_changing_in_place() {
        // a dense picture shifting a cell a frame (a fast turn over rows of
        // lit windows): half its cells turn each frame - motion, explained
        // by the shift
        let texture =
            |x: usize, y: usize| -> f32 { if (x * 7 + y * 3) % 5 < 2 { 0.5 } else { 0.04 } };
        let on = |t: f32, hz: f32| ((t * hz * 2.0 + 1e-3) as u32) % 2 == 1;
        assert!(!engages_as(true, 60.0, 3.0, |x, y, t| {
            texture(x + (t * 60.0) as usize, y)
        }));
        // and the same picture moving with a strobe over it, or a square of
        // a third of the picture flashing in it: in place - caught
        assert!(engages_as(true, 60.0, 2.0, |x, y, t| {
            texture(x + (t * 60.0) as usize, y) + if on(t, 7.5) { 0.3 } else { 0.0 }
        }));
        assert!(engages_as(true, 60.0, 2.0, |x, y, t| {
            if (8..24).contains(&x) && (4..14).contains(&y) && on(t, 7.5) {
                0.7
            } else {
                texture(x + (t * 60.0) as usize, y)
            }
        }));
    }

    #[test]
    fn what_builds_up_over_frames_counts_while_the_view_is_still_only() {
        // each field lit column by column over twelve frames, then
        // darkened so, two and a half times a second (never a quarter of a
        // field at once): as a zoom sweeps lit faces across the picture -
        // motion while the view moves; while it is still, nothing moves:
        // a flash
        let picture = |t: f32| -> Vec<f32> {
            let phase = (t * 2.5).fract();
            let lit = (phase * 2.0).min(2.0 - phase * 2.0) * 16.0;
            (0..GRID_W * GRID_H)
                .map(|i| {
                    if ((i % GRID_W % 16) as f32) < lit {
                        0.6
                    } else {
                        0.05
                    }
                })
                .collect()
        };
        for (moving, veiled) in [(true, false), (false, true)] {
            let mut g = FlashGuard::new();
            g.moving = moving;
            let n = GRID_W * GRID_H;
            for k in 0..180 {
                g.update(&picture(k as f32 / 60.0), &vec![0.0; n], 1.0 / 60.0);
            }
            assert_eq!(g.engaged > 0, veiled, "moving {moving}");
        }
    }

    #[test]
    fn red_flashes_are_veiled_too() {
        let mut g = FlashGuard::new();
        let v = run(&mut g, 1.0, 60.0, |t| {
            (
                0.1,
                if ((t * 16.0) as u32).is_multiple_of(2) {
                    0.0
                } else {
                    60.0
                },
            )
        });
        assert!(v >= 0.85);
    }

    #[test]
    fn the_veil_lifts_after_the_danger() {
        let mut g = FlashGuard::new();
        run(&mut g, 1.0, 60.0, |t| {
            (
                if ((t * 20.0) as u32).is_multiple_of(2) {
                    0.05
                } else {
                    0.6
                },
                0.0,
            )
        });
        assert!(g.active());
        run(&mut g, 4.0, 60.0, |_| (0.3, 0.0));
        assert!(!g.active());
    }

    #[test]
    fn a_flicker_in_one_corner_veils_that_corner_only() {
        let mut g = FlashGuard::new();
        let n = GRID_W * GRID_H;
        for k in 0..60 {
            let mut lum = vec![0.2; n];
            let on = (k / 3) % 2 == 0;
            for y in 0..GRID_H / 3 {
                for x in 0..GRID_W / 3 {
                    lum[y * GRID_W + x] = if on { 0.05 } else { 0.7 };
                }
            }
            g.update(&lum, &vec![0.0; n], 1.0 / 60.0);
        }
        assert!(g.veil[0] > 0.6);
        assert_eq!(g.veil[n - 1], 0.0);
        // with soft edges: the veil's last cells in a row lighter than its
        // middle, none further
        let row = &g.veil[..GRID_W];
        let last = row.iter().rposition(|v| *v > 0.0).unwrap();
        assert!(last + 1 < GRID_W, "{row:?}");
        assert!(row[last] < row[0] * 0.5, "a soft edge: {row:?}");
    }

    #[test]
    fn the_grid_is_cut_evenly() {
        assert_eq!(GRID_W % 12, 0);
        assert_eq!(GRID_H % 9, 0);
        assert_eq!(field_origins().count(), 9 * 7);
        assert_eq!(FlashGuard::new().veil_bytes().len(), GRID_W * GRID_H);
    }
}
