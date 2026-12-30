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

/// A cell's side in the picture's pixels: the guard sees a small window
/// as finely as a large one (a pattern of checks a cell wide is seen in
/// any window; a cell a 48th of the width was 13 pixels at the smallest
/// window and 40 at 1080p).
pub const CELL_PX: u32 = 16;
/// The most cells across and down (2560 x 1600 at 16 pixels; a larger
/// picture's cells are larger), and the fewest.
pub const MAX_W: usize = 160;
pub const MAX_H: usize = 100;
const MIN_W: usize = 24;
const MIN_H: usize = 14;
/// The grid of the tests (and before the first picture).
pub const GRID_W: usize = 48;
pub const GRID_H: usize = 27;

/// The cells across and down for a picture of `w` x `h` pixels (the
/// luminance shader works the same out of the viewport: keep them alike).
pub fn grid_for(w: u32, h: u32) -> Grid {
    Grid {
        w: (w.div_ceil(CELL_PX) as usize).clamp(MIN_W, MAX_W),
        h: (h.div_ceil(CELL_PX) as usize).clamp(MIN_H, MAX_H),
        field: None,
    }
}

/// The guard's grid: its cells across and down; a field a third of the
/// picture each way, moved by a twelfth across and a ninth down - or, given
/// a [`FieldShape`], fields of a fixed size and stride (VR: cells of a
/// degree, a field of 10 degrees each way wherever the picture is - src/vr/).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid {
    pub w: usize,
    pub h: usize,
    pub field: Option<FieldShape>,
}

/// A field's size and stride in cells (each at least one; the size at most
/// the grid's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldShape {
    pub w: usize,
    pub h: usize,
    pub step_x: usize,
    pub step_y: usize,
}

impl Grid {
    pub fn n(&self) -> usize {
        self.w * self.h
    }
    fn fw(&self) -> usize {
        match self.field {
            Some(f) => f.w.clamp(1, self.w.max(1)),
            None => self.w / 3,
        }
    }
    fn fh(&self) -> usize {
        match self.field {
            Some(f) => f.h.clamp(1, self.h.max(1)),
            None => self.h / 3,
        }
    }
    fn origins(&self) -> Vec<(usize, usize)> {
        let (sw, sh) = match self.field {
            Some(f) => (f.step_x.max(1), f.step_y.max(1)),
            None => ((self.w / 12).max(1), (self.h / 9).max(1)),
        };
        let (fw, fh) = (self.fw(), self.fh());
        (0..=(self.h - fh) / sh)
            .flat_map(|fy| (0..=(self.w - fw) / sw).map(move |fx| (fx * sw, fy * sh)))
            .collect()
    }
    /// For each cell, the field whose middle is nearest.
    fn nearest(&self) -> Vec<usize> {
        let fields = self.origins();
        let (fw, fh) = (self.fw() as f32, self.fh() as f32);
        (0..self.n())
            .map(|i| {
                let (x, y) = ((i % self.w) as f32 + 0.5, (i / self.w) as f32 + 0.5);
                fields
                    .iter()
                    .enumerate()
                    .min_by(|a, b| {
                        let d = |f: &(usize, usize)| {
                            let cx = f.0 as f32 + fw * 0.5 - x;
                            let cy = f.1 as f32 + fh * 0.5 - y;
                            cx * cx + cy * cy
                        };
                        d(a.1).total_cmp(&d(b.1))
                    })
                    .map_or(0, |(k, _)| k)
            })
            .collect()
    }
}

impl Default for Grid {
    fn default() -> Grid {
        Grid {
            w: GRID_W,
            h: GRID_H,
            field: None,
        }
    }
}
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
/// Where egui's drawing covers a field: two transitions this close (seconds)
/// veil it at once. Nothing the window does on its own changes it twice so
/// fast (its changes come half a second apart) - content jumping under the
/// wheel, a drag or clicks does, and by the fourth it would have flashed.
const UI_FAST: f32 = 0.2;

#[derive(Clone, Copy, Debug)]
struct Track {
    /// The last confirmed extreme, and the running extreme since.
    last: f32,
    run: f32,
    /// +1 rising, -1 falling, 0 not yet known.
    dir: i8,
    /// The frame the running extreme was reached in (a transition is a
    /// swing from it: told "in place" against that frame - review 12, H-1).
    run_frame: u64,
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
            run_frame: 0,
            when: -10.0,
            frame: 0,
            which: 0,
            in_place: true,
        }
    }

    /// Feeds a value of frame `frame`; Some(direction, the frame of the
    /// extreme it swung from) when a transition completes.
    fn push(&mut self, v: f32, step: f32, dark_rule: bool, frame: u64) -> Option<(i8, u64)> {
        let counts = |a: f32, b: f32| (a - b).abs() >= step && (!dark_rule || a.min(b) < DARK);
        match self.dir {
            0 => {
                if counts(v, self.last) {
                    let from = self.run_frame;
                    self.dir = if v > self.last { 1 } else { -1 };
                    self.run = v;
                    self.run_frame = frame;
                    let d = self.dir;
                    self.last = v;
                    return Some((d, from));
                }
                None
            }
            d => {
                // still going the same way: a further extreme
                if (d > 0 && v > self.run) || (d < 0 && v < self.run) {
                    self.run = v;
                    self.run_frame = frame;
                    return None;
                }
                // turned back far enough: the swing to the new side counts
                if counts(v, self.run) {
                    let from = self.run_frame;
                    self.last = self.run;
                    self.run = v;
                    self.run_frame = frame;
                    self.dir = -d;
                    return Some((-d, from));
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

/// What egui draws over the city, measured with the picture (per cell):
/// each cell's top and bottom halves, and how much of it egui's drawing
/// covers (over the city alone: the halves are the cell's mean, nothing
/// covered - the guard counts as it always did).
#[derive(Clone, Copy, Debug)]
pub struct Over<'a> {
    pub top: &'a [f32],
    pub bottom: &'a [f32],
    pub cover: &'a [f32],
}

/// `v`, measured on grid `from`, on grid `to`: each cell the nearest of
/// the old grid's by its place in the picture (a frame measured before a
/// resize, read after it).
pub fn resample(v: &[f32], from: Grid, to: Grid) -> Vec<f32> {
    if from == to || v.len() < from.n() || from.w == 0 || from.h == 0 {
        return v.to_vec();
    }
    (0..to.n())
        .map(|i| {
            let x = (((i % to.w) as f32 + 0.5) * from.w as f32 / to.w as f32) as usize;
            let y = (((i / to.w) as f32 + 0.5) * from.h as f32 / to.h as f32) as usize;
            v[y.min(from.h - 1) * from.w + x.min(from.w - 1)]
        })
        .collect()
}

/// A frame's cells, kept to tell the next one's changes against.
#[derive(Clone, Debug, Default)]
struct Past {
    lum: Vec<f32>,
    red: Vec<f32>,
    halves: [Vec<f32>; 2],
}

/// How often the sampled guard takes a frame: as a 60 Hz display shows the
/// picture (the time left over carried to the next: 60 a second at any
/// refresh rate, never in step with what changes at the frame rate).
const SAMPLE: f32 = 1.0 / 60.0;

/// The grace in taking a frame (a 59.5 Hz display is taken whole).
const GRACE: f32 = 0.001;

/// The guard's state.
#[derive(Clone, Debug)]
pub struct FlashGuard {
    /// Its grid (another picture size: begun anew), its fields' origins
    /// and each cell's nearest field.
    pub grid: Grid,
    origins: Vec<(usize, usize)>,
    nearest: Vec<usize>,
    lum: Vec<Track>,
    red: Vec<Track>,
    /// Each cell's top and bottom half followed too (where egui's drawing,
    /// the viewer's text, covers it, the halves are measured; over the city
    /// they are the cell's mean): lines of text a cell apart that reverse
    /// are a flash the cell's mean averages away.
    halves: [Vec<Track>; 2],
    fields: Vec<Field>,
    /// Per cell: the veil now (0..0.95) - the larger of its own (from the
    /// frames taken) and the per-frame guard's (`fast`).
    pub veil: Vec<f32>,
    /// Per cell: the veil of the frames taken, coming and going.
    own: Vec<f32>,
    /// Above 60 Hz: a guard of the frame as shown - each frame blended
    /// with the last by its share of a sixtieth of a second, as the screen
    /// shows it - taking every frame (review 11: flicker at the frame rate
    /// is the same in every frame taken a sixtieth apart, and the screen
    /// still shows it); and its picture so far.
    fast: Option<Box<FlashGuard>>,
    shown: [Vec<f32>; 4],
    /// Whether this guard takes a frame a sixtieth of a second (false:
    /// every frame - the per-frame guard).
    sampling: bool,
    time: f32,
    /// The last frame's cells taken (the picture moving is told from
    /// them).
    prev: Past,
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
    /// What egui draws is being scrolled or dragged by hand (set before
    /// each frame): a field it covers is veiled at its first transition -
    /// content jumping under the hand can flash faster than the veil's
    /// measure comes back.
    pub scrolling: bool,
    /// The time since the last frame the guard took, and the time towards
    /// the next: above 60 Hz it takes a frame every sixtieth of a second
    /// ([`SAMPLE`]), as a 60 Hz display shows the picture.
    since: f32,
    phase: f32,
    /// Where each cell's picture was in the last frame taken, when that is
    /// known exactly (set before each frame, as `moving` is - VR: the
    /// head's turn from its pose, src/vr/guard.rs): the cell's place in the
    /// last frame's grid in cells (x, y; its middle at `i + 0.5`), None
    /// where it was not in that frame. A change is then told against the
    /// last frame there (read between its cells), and no shift is sought:
    /// what the known motion does not explain - a flight's parallax -
    /// counts as in place (stricter; `moving` still turns the still view's
    /// rule off).
    pub known: Option<Vec<Option<[f32; 2]>>>,
    /// How many frames back [`FlashGuard::known`] refers to (1: the last
    /// frame). VR tells a change "in place" against the frame about 40 ms
    /// back (review 12, H-1 - review 10's M-1 for VR): a flash that rises
    /// over several frames changes a cell little from one frame to the
    /// next at 90 or 120 Hz, and much over 40 ms, at any rate.
    pub known_back: usize,
    /// The last frames' cells, newest last (kept when `keeps_history`:
    /// VR's guard, which tells changes against the frame 40 ms back).
    history: std::collections::VecDeque<Past>,
    pub keeps_history: bool,
    /// Where each cell's picture lay in each frame kept, when known
    /// exactly (VR: the head's turn since that frame - set before each
    /// frame, as [`FlashGuard::known`] is). A transition is then told "in
    /// place" against the frame of the extreme it swung from, read where
    /// the cell's picture was then (review 12, H-1: against a frame a fixed
    /// time back, a swing that turned at about half that time looked the
    /// same then as now - a triangle or a ramped square at 4-5 Hz slipped
    /// through at some rates, with the head moving).
    pub known_past: Option<std::sync::Arc<dyn KnownPast>>,
}

/// Where a cell's picture lay `back` frames before the one being measured
/// (1: the last frame), on the grid in cells (its middle at `i + 0.5`;
/// None where it was not in sight then) - kept as many frames back as
/// [`KnownPast::frames`] says (a guard keeping its history in step).
pub trait KnownPast: std::fmt::Debug + Send + Sync {
    fn place(&self, back: usize, cell: usize) -> Option<[f32; 2]>;
    fn frames(&self) -> usize;
}

/// The most frames kept to tell a change against ([`FlashGuard::known_back`],
/// [`FlashGuard::known_past`]): 40 ms at 240 Hz and some, and a quarter
/// of a second at 144 Hz - a swing slower than that from its extreme on
/// is told against the oldest frame kept.
pub const HISTORY: usize = 40;

impl Default for FlashGuard {
    fn default() -> FlashGuard {
        FlashGuard::new()
    }
}

impl FlashGuard {
    pub fn new() -> FlashGuard {
        FlashGuard::with_grid(Grid::default())
    }

    /// A guard for a grid of `grid` cells.
    pub fn with_grid(grid: Grid) -> FlashGuard {
        let origins = grid.origins();
        FlashGuard {
            grid,
            nearest: grid.nearest(),
            fields: vec![Field::default(); origins.len()],
            origins,
            lum: Vec::new(),
            red: Vec::new(),
            halves: [Vec::new(), Vec::new()],
            veil: vec![0.0; grid.n()],
            own: vec![0.0; grid.n()],
            fast: None,
            shown: Default::default(),
            sampling: true,
            time: 0.0,
            prev: Past::default(),
            frame: 0,
            dt_mean: 1.0 / 60.0,
            started: false,
            engaged: 0,
            moving: false,
            scrolling: false,
            since: 0.0,
            phase: 0.0,
            known: None,
            known_back: 1,
            history: std::collections::VecDeque::new(),
            keeps_history: false,
            known_past: None,
        }
    }

    /// A guard taking every frame, at any rate: the per-frame one above 60
    /// Hz (fed the frames as the screen shows them), and VR's (no 60 Hz
    /// display to stand in for - a headset shows each frame at its own
    /// rate, 72 to 120 Hz, and nothing blends them; the 40 ms of "at the
    /// same time" are counted at that rate). It has no per-frame guard of
    /// its own and blends nothing.
    pub fn per_frame(grid: Grid) -> FlashGuard {
        FlashGuard {
            sampling: false,
            ..FlashGuard::with_grid(grid)
        }
    }

    /// This guard on another grid (the window resized): every cell's
    /// tracks, the last frame and the veil taken from the nearest cell of
    /// the old grid, every field's transitions and veil from the nearest
    /// field - the guard goes on where it was, never begun anew (review
    /// 11: a resize dropped the veil and what the guard had seen, and a
    /// strobe showed unveiled while the window was being resized).
    pub fn regrid(&self, grid: Grid) -> FlashGuard {
        let mut g = FlashGuard {
            sampling: self.sampling,
            ..FlashGuard::with_grid(grid)
        };
        let (ow, oh) = (self.grid.w, self.grid.h);
        let (nw, nh) = (grid.w, grid.h);
        if ow == 0 || oh == 0 || nw == 0 || nh == 0 {
            return g;
        }
        // (each new cell's nearest old cell, by its place in the picture)
        let map: Vec<usize> = (0..nw * nh)
            .map(|i| {
                let x = (((i % nw) as f32 + 0.5) * ow as f32 / nw as f32) as usize;
                let y = (((i / nw) as f32 + 0.5) * oh as f32 / nh as f32) as usize;
                y.min(oh - 1) * ow + x.min(ow - 1)
            })
            .collect();
        let pick = |v: &[f32]| -> Vec<f32> {
            if v.len() == ow * oh {
                map.iter().map(|&j| v[j]).collect()
            } else {
                Vec::new()
            }
        };
        g.veil = pick(&self.veil);
        g.own = pick(&self.own);
        if g.veil.is_empty() || g.own.is_empty() {
            return g;
        }
        g.time = self.time;
        g.frame = self.frame;
        g.dt_mean = self.dt_mean;
        g.engaged = self.engaged;
        g.moving = self.moving;
        g.since = self.since;
        g.phase = self.phase;
        if self.started && self.lum.len() == ow * oh {
            g.lum = map.iter().map(|&j| self.lum[j]).collect();
            g.red = map.iter().map(|&j| self.red[j]).collect();
            g.halves = [0, 1].map(|h| map.iter().map(|&j| self.halves[h][j]).collect());
            g.prev = Past {
                lum: pick(&self.prev.lum),
                red: pick(&self.prev.red),
                halves: [0, 1].map(|h| pick(&self.prev.halves[h])),
            };
            // (each new field's nearest old field, by its middle)
            let centre = |gr: Grid, (x, y): (usize, usize)| {
                (
                    (x as f32 + gr.fw() as f32 * 0.5) / gr.w as f32,
                    (y as f32 + gr.fh() as f32 * 0.5) / gr.h as f32,
                )
            };
            let old_centres: Vec<(f32, f32)> =
                self.origins.iter().map(|&o| centre(self.grid, o)).collect();
            g.fields = g
                .origins
                .iter()
                .map(|&o| {
                    let (cx, cy) = centre(grid, o);
                    old_centres
                        .iter()
                        .enumerate()
                        .min_by(|a, b| {
                            let d = |c: &(f32, f32)| (c.0 - cx).powi(2) + (c.1 - cy).powi(2);
                            d(a.1).total_cmp(&d(b.1))
                        })
                        .map_or_else(Field::default, |(k, _)| self.fields[k].clone())
                })
                .collect();
            g.started = true;
        }
        if self.shown.iter().all(|v| v.len() == ow * oh) {
            g.shown = [0, 1, 2, 3].map(|k| pick(&self.shown[k]));
        }
        g.fast = self.fast.as_ref().map(|f| Box::new(f.regrid(grid)));
        g
    }

    /// Whether a veil lies anywhere now.
    pub fn active(&self) -> bool {
        self.veil.iter().any(|v| *v > 0.01)
    }

    /// One measured frame (`lum` and `red` per cell, row by row), `dt`
    /// seconds after the last; the veil per cell.
    pub fn update(&mut self, lum: &[f32], red: &[f32], dt: f32) -> &[f32] {
        self.update_over(lum, red, None, dt)
    }

    /// [`FlashGuard::update`] with what egui draws over the city measured
    /// too ([`Over`]; None: nothing over it).
    pub fn update_over(
        &mut self,
        lum: &[f32],
        red: &[f32],
        over: Option<Over<'_>>,
        dt: f32,
    ) -> &[f32] {
        let n = self.grid.n();
        if lum.len() < n || red.len() < n {
            return &self.veil;
        }
        // above 60 Hz (from the first frame faster than a sixtieth): the
        // frame as shown too, every frame - the measured frame (before the
        // 60 Hz blend) blended as the screen blends it
        if self.sampling && (self.fast.is_some() || (dt > 0.0 && dt + GRACE < SAMPLE)) {
            let share = (dt * 60.0).clamp(0.05, 1.0);
            let over_n =
                over.filter(|o| o.top.len() >= n && o.bottom.len() >= n && o.cover.len() >= n);
            let now: [&[f32]; 4] = match &over_n {
                Some(o) => [&lum[..n], &red[..n], &o.top[..n], &o.bottom[..n]],
                None => [&lum[..n], &red[..n], &lum[..n], &lum[..n]],
            };
            for (s, v) in self.shown.iter_mut().zip(now) {
                if s.len() != n {
                    *s = v.to_vec();
                } else {
                    for (a, b) in s.iter_mut().zip(v) {
                        *a += (b - *a) * share;
                    }
                }
            }
            let grid = self.grid;
            let fast = self
                .fast
                .get_or_insert_with(|| Box::new(FlashGuard::per_frame(grid)));
            fast.moving = self.moving;
            fast.scrolling = self.scrolling;
            let before = fast.engaged;
            let [l, r, t, b] = &self.shown;
            let shown_over = over_n.map(|o| Over {
                top: t,
                bottom: b,
                cover: &o.cover[..n],
            });
            fast.update_over(l, r, shown_over, dt);
            self.engaged += fast.engaged - before;
        }
        self.measure(lum, red, over, dt);
        for i in 0..n {
            let mut v = self.own[i];
            if let Some(f) = &self.fast {
                v = v.max(f.veil[i]);
            }
            self.veil[i] = v;
        }
        &self.veil
    }

    /// One measured frame for the guard's own veil (`own`): a frame every
    /// sixtieth of a second above 60 Hz, every frame else.
    fn measure(&mut self, lum: &[f32], red: &[f32], over: Option<Over<'_>>, dt: f32) {
        let grid = self.grid;
        let (gw, gh) = (grid.w, grid.h);
        let (fw, fh) = (grid.fw(), grid.fh());
        let n = grid.n();
        if lum.len() < n || red.len() < n {
            return;
        }
        let (halves, fixed): ([&[f32]; 2], Vec<bool>) = match over {
            Some(o) if o.top.len() >= n && o.bottom.len() >= n && o.cover.len() >= n => (
                [&o.top[..n], &o.bottom[..n]],
                o.cover[..n].iter().map(|&c| c > 0.5).collect(),
            ),
            _ => ([&lum[..n], &lum[..n]], vec![false; n]),
        };
        // (above 60 Hz: a frame every sixtieth of a second, as a 60 Hz
        // display shows the picture - review 10: taken at 120 and 240 Hz
        // frame by frame, a flash in flight reached the guard over several
        // blended frames, never "in place" at once, and flashed unveiled.
        // The time left over goes on to the next: 60 a second at 75 or 90
        // Hz too, never always the same frame of what changes with the
        // frame rate - review 11; the frames between are the per-frame
        // guard's)
        if self.started && self.sampling {
            self.since += dt.max(0.0);
            self.phase += dt.max(0.0);
            if self.phase + GRACE < SAMPLE {
                return;
            }
            self.phase = (self.phase - SAMPLE).clamp(0.0, SAMPLE - GRACE);
        }
        let dt = if self.started && self.sampling {
            std::mem::take(&mut self.since)
        } else {
            dt
        };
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
            // (the interval between frames taken, from the first: at
            // least a sixtieth of a second - see SAMPLE)
            if dt > 0.0 {
                self.dt_mean = if self.sampling {
                    dt.clamp(SAMPLE - GRACE, 0.5)
                } else {
                    dt.clamp(0.001, 0.5)
                };
            }
            let new = |v: f32| Track {
                run_frame: frame,
                ..Track::new(v)
            };
            self.lum = lum[..n].iter().map(|&v| new(v)).collect();
            self.red = red[..n].iter().map(|&v| new(v)).collect();
            self.halves = halves.map(|h| h.iter().map(|&v| new(v)).collect());
            self.prev = Past {
                lum: lum[..n].to_vec(),
                red: red[..n].to_vec(),
                halves: halves.map(|h| h.to_vec()),
            };
            if self.keeps_history {
                self.history.clear();
                self.history.push_back(self.prev.clone());
            }
            self.started = true;
            return;
        }
        // (what changed in place is told against the last frame taken - a
        // sixtieth of a second back at most rates: the frames taken are
        // the frames before the 60 Hz blend (render), what a 60 Hz display
        // shows - review 10)
        // (the motion known exactly - VR's turn of the head: the last frame
        // as it lies under this one's cells, read between its cells; None
        // where it was not in sight - newly seen, no change in place)
        // (with what reading between cells may miss: a cell's mean over an
        // edge moving across it is no straight line from cell to cell)
        // (VR: against the frame `known_back` frames back, about 40 ms -
        // the known motion is the head's turn since that frame)
        let then = match self.known_back {
            k if k >= 2 && self.history.len() >= k => &self.history[self.history.len() - k],
            _ => &self.prev,
        };
        let warped = self.known.as_ref().filter(|k| k.len() == n).map(|k| {
            let [l, r, h0, h1] =
                [&then.lum, &then.red, &then.halves[0], &then.halves[1]].map(|v| warp(v, grid, k));
            (
                Past {
                    lum: l.0,
                    red: r.0,
                    halves: [h0.0, h1.0],
                },
                [l.1, r.1, h0.1, h1.1],
            )
        });
        let none = vec![0.0f32; n];
        let (back, slack) = match &warped {
            Some((p, t)) => (p, [&t[0], &t[1], &t[2], &t[3]]),
            None => (&self.prev, [&none, &none, &none, &none]),
        };
        // (while the view moves: how far the picture moved since then,
        // field by field - a change it explains is motion, one it does not
        // is in place; known, it is not sought)
        let mut shifts = if self.moving && warped.is_none() {
            motion_shifts(&lum[..n], &back.lum, grid, &self.origins, &self.nearest)
        } else {
            vec![(0, 0); n]
        };
        // (egui's drawing - the viewer's panel - does not move with the
        // view: a scroll of its text is no motion of the city's to be
        // explained away)
        for (s, f) in shifts.iter_mut().zip(&fixed) {
            if *f {
                *s = (0, 0);
            }
        }
        // (a zoom - the wheel, a flight straight ahead - is no free pass:
        // what it turns at the same moment counts as any change does; only
        // a shift, a turn's or a pan's, is lined up - review 9: a wheel
        // spun at 240 Hz flashed, taken for motion)
        let moved = |prev: &[f32], slack: &[f32], now: &[f32], i: usize| -> f32 {
            let (dx, dy) = shifts[i];
            let (x, y) = ((i % gw) as i32 - dx, (i / gw) as i32 - dy);
            let j = if x >= 0 && y >= 0 && (x as usize) < gw && (y as usize) < gh {
                y as usize * gw + x as usize
            } else {
                i
            };
            (now[i] - prev[j]).abs() - slack[j]
        };
        // (known exactly: a swing told against the frame of its extreme
        // too, read where the cell's picture was then)
        let swung = SwingRef {
            history: &self.history,
            known: self
                .known_past
                .as_deref()
                .filter(|k| k.frames() == self.history.len()),
            grid,
            frame,
        };
        for i in 0..n {
            if let Some((d, from)) = self.lum[i].push(lum[i], STEP, true, frame) {
                self.lum[i].when = now;
                self.lum[i].frame = frame;
                self.lum[i].which = d;
                self.lum[i].in_place = moved(&back.lum, slack[0], lum, i) >= STEP * 0.75
                    || swung.in_place(|p| &p.lum, from, lum[i], i, STEP * 0.75);
            }
            if let Some((d, from)) = self.red[i].push(red[i], RED_STEP, false, frame) {
                self.red[i].when = now;
                self.red[i].frame = frame;
                self.red[i].which = d;
                self.red[i].in_place = moved(&back.red, slack[1], red, i) >= RED_STEP * 0.75
                    || swung.in_place(|p| &p.red, from, red[i], i, RED_STEP * 0.75);
            }
            for h in 0..2 {
                let t = &mut self.halves[h][i];
                if let Some((d, from)) = t.push(halves[h][i], STEP, true, frame) {
                    t.when = now;
                    t.frame = frame;
                    t.which = d;
                    t.in_place = moved(&back.halves[h], slack[2 + h], halves[h], i) >= STEP * 0.75
                        || swung.in_place(|p| &p.halves[h], from, halves[h][i], i, STEP * 0.75);
                }
            }
        }
        // (the frames before kept: VR)
        if self.keeps_history {
            // (the oldest frame's buffers taken for the newest)
            let mut kept = if self.history.len() >= HISTORY {
                self.history.pop_front().unwrap_or_default()
            } else {
                Past::default()
            };
            let [h0, h1] = &mut kept.halves;
            for (to, from) in [
                (&mut kept.lum, &lum[..n]),
                (&mut kept.red, &red[..n]),
                (h0, halves[0]),
                (h1, halves[1]),
            ] {
                to.clear();
                to.extend_from_slice(from);
            }
            self.history.push_back(kept);
        } else {
            self.history.clear();
        }
        // (this frame the last one taken now)
        self.prev.lum.copy_from_slice(&lum[..n]);
        self.prev.red.copy_from_slice(&red[..n]);
        for h in 0..2 {
            self.prev.halves[h].copy_from_slice(halves[h]);
        }
        // (each cell's counts once - what transited lately each way, what
        // in place at the same moment, its light - summed over the grid
        // from its corner: a field's counts are then four lookups, not a
        // walk over its hundred cells; the guard's cost a frame in VR was
        // 3.7 ms at a headset's field of view - review 12, H-4)
        let w1 = gw + 1;
        let mut counts = vec![[0u32; 9]; w1 * (gh + 1)];
        let mut sums = vec![0.0f64; w1 * (gh + 1)];
        for y in 0..gh {
            for x in 0..gw {
                let i = y * gw + x;
                // ([up, down] lately, by channel; then at the same moment;
                // and whether egui's drawing covers the cell)
                let mut c = [0u32; 9];
                c[8] = u32::from(fixed[i]);
                for (j, tracks) in [&self.lum, &self.red].into_iter().enumerate() {
                    let t = &tracks[i];
                    if now - t.when <= AT_ONCE {
                        if t.which > 0 {
                            c[2 * j] += 1;
                        } else if t.which < 0 {
                            c[2 * j + 1] += 1;
                        }
                    }
                    // (at the same moment: the luminance by the cell's
                    // halves - two to a cell)
                    let now_tracks: [&Track; 2] = if j == 0 {
                        [&self.halves[0][i], &self.halves[1][i]]
                    } else {
                        [t, t]
                    };
                    for t in now_tracks {
                        if frame - t.frame < conc && t.in_place {
                            if t.which > 0 {
                                c[4 + 2 * j] += 1;
                            } else if t.which < 0 {
                                c[5 + 2 * j] += 1;
                            }
                        }
                    }
                }
                let a = (y + 1) * w1 + x + 1;
                for q in 0..9 {
                    counts[a][q] =
                        c[q] + counts[a - 1][q] + counts[a - w1][q] - counts[a - w1 - 1][q];
                }
                sums[a] = lum[i] as f64 + sums[a - 1] + sums[a - w1] - sums[a - w1 - 1];
            }
        }
        let mut target = vec![0.0f32; n];
        for (k, &(x0, y0)) in self.origins.iter().enumerate() {
            let (a, b, c, d) = (
                y0 * w1 + x0,
                y0 * w1 + x0 + fw,
                (y0 + fh) * w1 + x0,
                (y0 + fh) * w1 + x0 + fw,
            );
            let field =
                |q: usize| (counts[d][q] + counts[a][q] - counts[b][q] - counts[c][q]) as usize;
            let up = [field(0), field(2)];
            let down = [field(1), field(3)];
            let up_now = [field(4), field(6)];
            let down_now = [field(5), field(7)];
            let sum = (sums[d] + sums[a] - sums[b] - sums[c]) as f32;
            let cells = (fw * fh) as f32;
            let f = &mut self.fields[k];
            f.times.retain(|t| now - t <= 1.0);
            let mean = sum / cells;
            let track = f.mean.get_or_insert_with(|| Track::new(mean));
            if let Some((d, _)) = track.push(mean, STEP * AREA, true, frame) {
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
                // (two halves to a cell)
                let (bu, bd) = (
                    up_now[j] as f32 >= 2.0 * cells * AREA,
                    down_now[j] as f32 >= 2.0 * cells * AREA,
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
            // (egui's drawing over a quarter of the field or more, and its
            // second transition within a fifth of a second: the veil now)
            let covered = field(8) as f32;
            let count = f.times.len();
            let ui_fast = covered >= cells * AREA
                && f.times.last() == Some(&now)
                && (self.scrolling || (count >= 2 && now - f.times[count - 2] <= UI_FAST));
            if ui_fast {
                if f.level == 0.0 {
                    self.engaged += 1;
                }
                f.danger_at = now;
                f.level = 0.95;
            } else if count >= VEIL_AT {
                if f.level == 0.0 {
                    self.engaged += 1;
                }
                f.danger_at = now;
                f.level = if count >= CLOSE_AT { 0.95 } else { 0.85 };
            } else if now - f.danger_at > 1.0 {
                f.level = 0.0;
            }
            if f.level > 0.0 {
                for y in y0..y0 + fh {
                    for x in x0..x0 + fw {
                        let c = &mut target[y * gw + x];
                        *c = c.max(f.level);
                    }
                }
            }
        }
        // (soft edges: the veil fades out over two cells round a field,
        // and a little inside it - never a hard-edged block)
        let target = soften(&target, grid);
        // the veil comes at once and goes over about two seconds
        for (v, t) in self.own.iter_mut().zip(target) {
            *v = if t > *v { t } else { (*v - dt * 0.5).max(t) };
        }
    }

    /// The veil as bytes (a texture's rows).
    pub fn veil_bytes(&self) -> Vec<u8> {
        self.veil
            .iter()
            .map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)
            .collect()
    }
}

/// `prev` (a frame on `grid`) read where each cell's picture was ([`FlashGuard::known`]):
/// bilinear between the four cells round that place, and how far that
/// reading may be off for an edge moving across - a cell's mean over a
/// moving edge is a ramp a cell wide, not a line from cell to cell: off by
/// at most half the neighbours' difference half-way between them, nothing
/// on a cell's middle - `2 t (1 - t)` times the difference, each way. NaN
/// where it was not in the frame (a change there is never "in place": NaN
/// compares false).
fn warp(prev: &[f32], grid: Grid, known: &[Option<[f32; 2]>]) -> (Vec<f32>, Vec<f32>) {
    known.iter().map(|k| warp_at(prev, grid, *k)).unzip()
}

/// `prev` read at one place ([`warp`]): the value and its slack (NaN off
/// the grid).
fn warp_at(prev: &[f32], grid: Grid, place: Option<[f32; 2]>) -> (f32, f32) {
    let (gw, gh) = (grid.w, grid.h);
    let Some([x, y]) = place else {
        return (f32::NAN, 0.0);
    };
    // (cell middles at i + 0.5; half a cell past the outer middles still
    // reads the edge cell)
    let (fx, fy) = (x - 0.5, y - 0.5);
    if !(fx > -1.0 && fy > -1.0 && fx < gw as f32 && fy < gh as f32) || prev.len() < gw * gh {
        return (f32::NAN, 0.0);
    }
    let (x0, y0) = (fx.floor(), fy.floor());
    let (tx, ty) = (fx - x0, fy - y0);
    let at = |x: f32, y: f32| {
        let xi = (x.max(0.0) as usize).min(gw - 1);
        let yi = (y.max(0.0) as usize).min(gh - 1);
        prev[yi * gw + xi]
    };
    let (a, b, c, d) = (
        at(x0, y0),
        at(x0 + 1.0, y0),
        at(x0, y0 + 1.0),
        at(x0 + 1.0, y0 + 1.0),
    );
    let top = a * (1.0 - tx) + b * tx;
    let bottom = c * (1.0 - tx) + d * tx;
    let across = (b - a).abs().max((d - c).abs());
    let down = (c - a).abs().max((d - b).abs());
    let slack = 2.0 * tx * (1.0 - tx) * across + 2.0 * ty * (1.0 - ty) * down;
    (top * (1.0 - ty) + bottom * ty, slack)
}

/// A swing told against the frame of the extreme it swung from
/// ([`FlashGuard::known_past`]).
struct SwingRef<'a> {
    history: &'a std::collections::VecDeque<Past>,
    known: Option<&'a dyn KnownPast>,
    grid: Grid,
    frame: u64,
}

impl SwingRef<'_> {
    /// Whether cell `i`, `now` in this frame, changed in place by `step`
    /// or more since frame `from` (older than the frames kept: the oldest
    /// kept) - read where its picture was then, less the slack of reading
    /// between cells.
    fn in_place(
        &self,
        pick: impl Fn(&Past) -> &Vec<f32>,
        from: u64,
        now: f32,
        i: usize,
        step: f32,
    ) -> bool {
        let Some(known) = self.known else {
            return false;
        };
        let len = self.history.len();
        let back = (self.frame.saturating_sub(from) as usize).min(len);
        if back == 0 {
            return false;
        }
        let (then, slack) = warp_at(
            pick(&self.history[len - back]),
            self.grid,
            known.place(back, i),
        );
        (now - then).abs() - slack >= step
    }
}

/// How far the picture moved since the last frame, for each cell: the
/// shift (in cells, at most three each way) that best lines the last
/// frame's field up with this one's - field by field, each cell taking
/// that of the field whose middle is nearest (a flight streams the
/// picture outwards, a turn shifts it whole). A cell that changed by as
/// much after the shift as before it changed where it is.
fn motion_shifts(
    now: &[f32],
    prev: &[f32],
    grid: Grid,
    fields: &[(usize, usize)],
    nearest: &[usize],
) -> Vec<(i32, i32)> {
    const REACH: i32 = 3;
    let (gw, gh, fw, fh) = (grid.w, grid.h, grid.fw(), grid.fh());
    // (a large field's rows sampled every other: as good a fit, half the
    // work)
    let step = if fw * fh > 200 { 2 } else { 1 };
    let best: Vec<(i32, i32)> = fields
        .iter()
        .map(|&(x0, y0)| {
            // (the mean difference of the field's cells against the last
            // frame's shifted by dx, dy - row by row, the overlap only)
            let cost = |dx: i32, dy: i32| -> f32 {
                let (mut sum, mut k) = (0.0f32, 0usize);
                let xa = (x0 as i32).max(dx) as usize;
                let xb = ((x0 + fw) as i32).min(gw as i32 + dx) as usize;
                if xb <= xa {
                    return f32::MAX;
                }
                for y in (y0..y0 + fh).step_by(step) {
                    let py = y as i32 - dy;
                    if py < 0 || py as usize >= gh {
                        continue;
                    }
                    let row = &now[y * gw + xa..y * gw + xb];
                    let p0 = py as usize * gw + (xa as i32 - dx) as usize;
                    let prow = &prev[p0..p0 + (xb - xa)];
                    sum += row
                        .iter()
                        .zip(prow)
                        .map(|(a, b)| (a - b).abs())
                        .sum::<f32>();
                    k += xb - xa;
                }
                if k * 2 * step < fw * fh {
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
    nearest.iter().map(|&k| best[k]).collect()
}

/// A veil's cells with soft edges: the larger of 80 % of a cell's own
/// level and its neighbourhood's mean (five cells each way).
fn soften(target: &[f32], grid: Grid) -> Vec<f32> {
    let (gw, gh) = (grid.w, grid.h);
    let blur = |src: &[f32], dx: usize, dy: usize| -> Vec<f32> {
        let mut out = vec![0.0f32; src.len()];
        for y in 0..gh {
            for x in 0..gw {
                let (mut sum, mut n) = (0.0, 0.0);
                for k in -2i32..=2 {
                    let (xx, yy) = (x as i32 + k * dx as i32, y as i32 + k * dy as i32);
                    if xx >= 0 && yy >= 0 && (xx as usize) < gw && (yy as usize) < gh {
                        sum += src[yy as usize * gw + xx as usize];
                        n += 1.0;
                    }
                }
                out[y * gw + x] = sum / n;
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
        let grid = Grid::default();
        let (origins, nearest) = (grid.origins(), grid.nearest());
        let _ = motion_shifts(&now, &prev, grid, &origins, &nearest);
        // (the best of five batches: the lib's other tests run beside this
        // one and take the processor in turns)
        let each = (0..5)
            .map(|_| {
                let t = std::time::Instant::now();
                for _ in 0..20 {
                    std::hint::black_box(motion_shifts(&now, &prev, grid, &origins, &nearest));
                }
                t.elapsed().as_secs_f64() * 1000.0 / 20.0
            })
            .fold(f64::MAX, f64::min);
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
    fn a_flash_in_motion_is_caught_at_any_refresh_rate() {
        // review 10: at 120 and 240 Hz a strobe behind a flight flashed
        // unveiled. The guard takes a frame every sixtieth of a second -
        // the frame before the 60 Hz blend, what a 60 Hz display shows -
        // and sees at any refresh rate what it sees at 60 Hz; it judges
        // every frame as shown too (review 11). A picture moving smoothly -
        // a soft pattern, 60 cells a second, a little further each frame,
        // as the city moves on the screen - is motion; a strobe or a
        // square flashing in it is caught. (The dense picture stepping a
        // cell a frame is tested at 60 Hz:
        // a_picture_moving_is_told_from_one_changing_in_place.)
        let soft = |x: usize, y: usize, t: f32| -> f32 {
            let xf = x as f32 + t * 60.0;
            let wave = (xf * std::f32::consts::TAU / 12.0).cos();
            let rows = 0.6 + 0.4 * (y as f32 * std::f32::consts::TAU / 7.0).cos();
            0.3 + 0.2 * wave * rows
        };
        let on = |t: f32, hz: f32| ((t * hz * 2.0 + 1e-3) as u32) % 2 == 1;
        for fps in [60.0, 75.0, 120.0, 144.0, 240.0] {
            assert!(
                !engages_as(true, fps, 3.0, soft),
                "{fps} Hz: motion taken for a flash"
            );
            assert!(
                engages_as(true, fps, 2.0, |x, y, t| {
                    soft(x, y, t) + if on(t, 5.0) { 0.3 } else { 0.0 }
                }),
                "{fps} Hz: a strobe in motion missed"
            );
            assert!(
                engages_as(true, fps, 2.0, |x, y, t| {
                    if (8..24).contains(&x) && (4..14).contains(&y) && on(t, 7.5) {
                        0.7
                    } else {
                        soft(x, y, t)
                    }
                }),
                "{fps} Hz: a square flashing in motion missed"
            );
        }
    }

    #[test]
    fn flicker_at_the_frame_rate_is_caught() {
        // review 11: the frames taken a sixtieth of a second apart see the
        // same phase of a picture that changes with every frame (every
        // second at 240 Hz) - a still picture to them, while the screen
        // shows the flicker. The per-frame guard of the frame as shown
        // catches it, still and in motion; a picture that changes slower
        // than the frame rate is not taken for it.
        let texture =
            |x: usize, y: usize| -> f32 { if (x * 7 + y * 3) % 5 < 2 { 0.5 } else { 0.04 } };
        for (fps, run) in [(75.0, 1), (90.0, 1), (120.0, 1), (144.0, 1), (240.0, 2)] {
            let flick = move |t: f32| ((t * fps + 0.5) as usize / run) % 2 == 1;
            for moving in [false, true] {
                assert!(
                    engages_as(moving, fps, 2.0, |x, y, t| {
                        let base = if moving {
                            texture(x + (t * 60.0 + 1e-3) as usize, y)
                        } else {
                            0.1
                        };
                        base + if flick(t) { 0.8 } else { 0.0 }
                    }),
                    "{fps} Hz, {run} on {run} off, moving {moving}: missed"
                );
            }
        }
    }

    #[test]
    fn a_resize_carries_the_guard_over() {
        // review 11: the window resized every 8 frames at 240 Hz (its grid
        // 40 and 38 cells wide in turn) while the whole picture strobes at
        // 5 Hz - begun anew with each grid the guard never saw enough to
        // veil it; carried over to the new grid, it veils it as without
        // the resizes.
        let wide = grid_for(640, 420);
        let narrow = grid_for(608, 420);
        assert_ne!(wide, narrow);
        let fps = 240.0;
        let run = |carry: bool| -> (u64, f32) {
            let mut g = FlashGuard::with_grid(wide);
            for k in 0..(2.0 * fps) as usize {
                let grid = if (k / 8) % 2 == 0 { wide } else { narrow };
                if g.grid != grid {
                    g = if carry {
                        g.regrid(grid)
                    } else {
                        FlashGuard::with_grid(grid)
                    };
                }
                let t = k as f32 / fps;
                let v = if ((t * 10.0 + 1e-3) as u32) % 2 == 1 {
                    0.9
                } else {
                    0.05
                };
                let n = grid.n();
                g.update(&vec![v; n], &vec![0.0; n], 1.0 / fps);
            }
            (g.engaged, g.veil.iter().cloned().fold(0.0, f32::max))
        };
        assert_eq!(run(false).0, 0, "begun anew: never veiled");
        let (engaged, veil) = run(true);
        assert!(engaged > 0 && veil > 0.5, "carried over: {engaged} {veil}");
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
        assert_eq!(Grid::default().origins().len(), 9 * 7);
        assert_eq!(FlashGuard::new().veil_bytes().len(), GRID_W * GRID_H);
    }

    #[test]
    fn a_cell_is_sixteen_pixels_in_any_window() {
        // the smallest window, half a laptop's screen, the default, 1080p
        for (w, h, gw, gh) in [
            (640, 420, 40, 27),
            (683, 700, 43, 44),
            (1280, 800, 80, 50),
            (1920, 1080, 120, 68),
        ] {
            let g = grid_for(w, h);
            assert_eq!((g.w, g.h), (gw, gh), "{w}x{h}");
            // (every field a third each way, about 9 x 7 of them)
            let n = g.origins().len();
            assert!((40..=120).contains(&n), "{w}x{h}: {n} fields");
            let guard = FlashGuard::with_grid(g);
            assert_eq!(guard.veil_bytes().len(), g.w * g.h);
        }
        // (beyond 2560 x 1600 the cells grow; below the smallest, fewer
        // than 24 x 14 never)
        assert_eq!(
            grid_for(3840, 2160),
            Grid {
                w: MAX_W,
                h: MAX_H,
                field: None
            }
        );
        assert_eq!(
            grid_for(100, 100),
            Grid {
                w: 24,
                h: 14,
                field: None
            }
        );
    }

    #[test]
    fn a_fine_pattern_reversing_is_caught_in_a_large_grid_too() {
        // a checkerboard of a cell (16 pixels) reversing at 7.5 Hz in the
        // default window's grid: caught; still and slow: not
        let grid = grid_for(1280, 800);
        let on = |t: f32| ((t * 15.0 + 1e-3) as u32) % 2 == 1;
        let mut g = FlashGuard::with_grid(grid);
        for k in 0..120 {
            let t = k as f32 / 60.0;
            let lum: Vec<f32> = (0..grid.n())
                .map(|i| {
                    if (i % grid.w + i / grid.w).is_multiple_of(2) == on(t) {
                        0.6
                    } else {
                        0.05
                    }
                })
                .collect();
            g.update(&lum, &vec![0.0; grid.n()], 1.0 / 60.0);
        }
        assert!(g.engaged > 0);
        // (the best of three seconds: the lib's other tests run beside
        // this one and take the processor in turns)
        let each = (0..3)
            .map(|_| {
                let t = std::time::Instant::now();
                let mut g = FlashGuard::with_grid(grid);
                g.moving = true;
                for k in 0..60 {
                    let lum: Vec<f32> = (0..grid.n())
                        .map(|i| if (i % grid.w + k) % 20 < 3 { 0.4 } else { 0.03 })
                        .collect();
                    g.update(&lum, &vec![0.0; grid.n()], 1.0 / 60.0);
                }
                assert_eq!(g.engaged, 0, "lit things passing are motion");
                t.elapsed().as_secs_f64() * 1000.0 / 60.0
            })
            .fold(f64::MAX, f64::min);
        eprintln!("the guard at 1280 x 800, moving: {each:.2} ms a frame");
        assert!(each < if cfg!(debug_assertions) { 200.0 } else { 6.0 });
    }

    /// Lines a cell apart reversing (text scrolled a line at a time): each
    /// cell's mean hardly moves - the guard's cells alone are blind to it -
    /// but its halves swing, and the guard veils. (Over the city the
    /// halves are the cell's mean: as before.)
    #[test]
    fn lines_reversing_within_cells_are_caught_by_their_halves() {
        let grid = Grid::default();
        let n = grid.n();
        let run = |with_halves: bool| {
            let mut g = FlashGuard::with_grid(grid);
            let fps = 60.0;
            for k in 0..(2.0 * fps) as usize {
                // a reversal every second frame (15 a second)
                let phase = (k / 2) % 2 == 0;
                let (a, b) = if phase { (0.7, 0.02) } else { (0.02, 0.7) };
                let lum = vec![(a + b) * 0.5; n];
                let red = vec![0.0; n];
                let top = vec![a; n];
                let bottom = vec![b; n];
                let cover = vec![1.0; n];
                let over = with_halves.then_some(Over {
                    top: &top,
                    bottom: &bottom,
                    cover: &cover,
                });
                g.update_over(&lum, &red, over, 1.0 / fps);
            }
            g.engaged
        };
        assert_eq!(run(false), 0, "a cell's mean alone does not see it");
        assert!(run(true) > 0, "its halves do");
    }

    /// The panel's text scrolled a line at a time while the view still
    /// moves (a flight settling): the panel does not move with the view,
    /// and a shift of its lines is no motion of the city's to explain away
    /// (review 8: counted as motion, the stripes went unveiled until the
    /// camera stopped).
    #[test]
    fn lines_reversing_over_a_moving_view_are_no_motion() {
        let grid = Grid::default();
        let n = grid.n();
        let (gw, fps) = (grid.w, 60.0);
        let run = |covered: bool| {
            let mut g = FlashGuard::with_grid(grid);
            g.moving = true;
            for k in 0..(2.0 * fps) as usize {
                // stripes a cell high, moved a cell each second frame: a
                // shift of one cell explains every change
                let phase = (k / 2) % 2;
                let cell = |i: usize| -> f32 {
                    if ((i / gw) + phase).is_multiple_of(2) {
                        0.7
                    } else {
                        0.02
                    }
                };
                let lum: Vec<f32> = (0..n).map(cell).collect();
                let red = vec![0.0; n];
                let cover = vec![if covered { 1.0 } else { 0.0 }; n];
                let over = Over {
                    top: &lum,
                    bottom: &lum,
                    cover: &cover,
                };
                g.update_over(&lum, &red, Some(over), 1.0 / fps);
            }
            g.engaged
        };
        // (over the city too, since review 9: no zoom explains it away -
        // only a shift is lined up, and a pattern reversing at 15 Hz over a
        // whole field is a flash wherever it is)
        assert!(run(false) > 0, "over the city: a flash");
        assert!(run(true) > 0, "over egui's drawing: a flash");
    }

    /// VR's grid: fields of a fixed size and stride anywhere in it (src/vr/).
    #[test]
    fn a_field_shape_gives_fields_of_its_size_and_stride() {
        let grid = Grid {
            w: 40,
            h: 30,
            field: Some(FieldShape {
                w: 10,
                h: 10,
                step_x: 2,
                step_y: 3,
            }),
        };
        assert_eq!((grid.fw(), grid.fh()), (10, 10));
        let o = grid.origins();
        // (0, 2, .. 30 across: 16; 0, 3, .. 18 down: 7)
        assert_eq!(o.len(), 16 * 7);
        assert!(o.iter().all(|&(x, y)| x + 10 <= 40 && y + 10 <= 30));
        assert!(o.contains(&(30, 18)));
        // a field larger than the grid: the grid's
        let small = Grid {
            w: 6,
            h: 4,
            field: grid.field,
        };
        assert_eq!((small.fw(), small.fh()), (6, 4));
        assert_eq!(small.origins(), vec![(0, 0)]);
        // the window's grid is as it was
        assert_eq!(Grid::default().fw(), GRID_W / 3);
    }

    /// The per-frame guard takes every frame at any rate - a flicker of a
    /// single frame at 120 Hz is seen (the sampled guard takes every other
    /// frame at 120 Hz and can miss it).
    #[test]
    fn the_per_frame_guard_takes_every_frame() {
        for fps in [72.0f32, 90.0, 120.0] {
            let n = GRID_W * GRID_H;
            let mut g = FlashGuard::per_frame(Grid::default());
            // a bright frame every fourth frame: at 120 Hz 30 flashes a
            // second, at 72 Hz 18 - each a single frame
            for k in 0..(fps as usize) {
                let l = if k % 4 == 1 { 0.7 } else { 0.05 };
                g.update(&vec![l; n], &vec![0.0; n], 1.0 / fps);
            }
            assert!(g.engaged > 0 && g.active(), "{fps}");
        }
    }

    /// A picture turned by a known amount (VR's head, a fraction of a cell
    /// each frame) changes cells all over - but nothing in place: the guard
    /// told the turn stays out; a strobe behind the same turn is still
    /// caught.
    #[test]
    fn a_known_turn_is_no_flash_but_a_strobe_behind_it_is() {
        let grid = Grid {
            w: 60,
            h: 40,
            field: Some(FieldShape {
                w: 10,
                h: 10,
                step_x: 2,
                step_y: 2,
            }),
        };
        let n = grid.n();
        let fps = 90.0f32;
        // a world of bright and dark bars 3 cells wide, turned 0.4 cells a
        // frame (36 cells a second: a quick turn of the head)
        let world = |x: f32| -> f32 {
            if (x / 3.0).floor().rem_euclid(2.0) == 0.0 {
                0.7
            } else {
                0.03
            }
        };
        // (each cell's mean over its width: 8 taps)
        let cell = |x0: f32| -> f32 {
            (0..8)
                .map(|k| world(x0 + (k as f32 + 0.5) / 8.0))
                .sum::<f32>()
                / 8.0
        };
        let run = |strobe: bool, tell: bool| -> u64 {
            let mut g = FlashGuard::per_frame(grid);
            for k in 0..(2.0 * fps) as usize {
                let off = k as f32 * 0.4;
                let on = strobe && (k / 6) % 2 == 1;
                let lum: Vec<f32> = (0..n)
                    .map(|i| {
                        let v = cell((i % grid.w) as f32 + off);
                        // (the strobe: the whole picture lifted to bright
                        // at 7.5 Hz)
                        if on { v.max(0.75) } else { v }
                    })
                    .collect();
                if tell {
                    // this frame's cell x held what the last frame's held
                    // at x + 0.4
                    g.known = Some(
                        (0..n)
                            .map(|i| {
                                let x = (i % grid.w) as f32 + 0.5 + 0.4;
                                let y = (i / grid.w) as f32 + 0.5;
                                (x < grid.w as f32).then_some([x, y])
                            })
                            .collect(),
                    );
                }
                g.moving = true;
                g.update(&lum, &vec![0.0; n], 1.0 / fps);
            }
            g.engaged
        };
        assert_eq!(run(false, true), 0, "the turn told: nothing in place");
        assert!(run(true, true) > 0, "a strobe behind the turn is caught");
    }
}
