// The city: the sky with its digital rain, the dark sea with its grid, the
// buildings, blocks, district floors and islands (instanced boxes whose
// edges glow), the beams and the search hits' pillars. Linear HDR out;
// post.wgsl makes the bloom, the scanlines and the picture shown.

struct Globals {
    view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    eye: vec4<f32>,          // xyz, w: time (s)
    fog: vec4<f32>,          // rgb, density
    sky_top: vec4<f32>,      // rgb, rain amount
    sky_horizon: vec4<f32>,  // rgb, scanlines
    rain: vec4<f32>,         // rgb, bloom
    edge: vec4<f32>,         // rgb, glow boost
    grid: vec4<f32>,         // rgb, motion (1 normal, 0 reduced)
    highlight: vec4<f32>,    // rgb, warp 0..1
    hover_min: vec4<f32>,    // w: 1 when something is under the pointer
    hover_max: vec4<f32>,
    sel_min: vec4<f32>,      // w: 1 when something is chosen
    sel_max: vec4<f32>,
    viewport: vec4<f32>,     // width, height, 1/width, 1/height (pixels)
    params: vec4<f32>,       // x: write linear, y: exposure, z: veil on, w: frame dt
    debug: vec4<f32>,       // x: the tests' flashing signal
    look: vec4<f32>,        // x: most a far roof is raised (0: never), y: how fast, z: the haze's height (m), w: most fog a box gets
    lens: vec4<f32>,        // x: 2 tan(fov / 2) (metres a pixel = distance * x / height), y: how fast the view moves (0 still .. 1 fast), z: the motion's blend, w: vivid motion (1)
    flow: vec4<f32>,        // xyz: the eye's velocity (m/s), w: how fast the view turns (rad/s)
    overlay: vec4<f32>,     // (the post passes': egui's drawing over the city)
    frame: vec4<f32>,       // (the post passes': the city's place in the frame)
    fade: vec4<f32>,        // (the post passes': a cross-fade begun during one)
    design: vec4<f32>,      // x: the design changed from, y: the design shown, z: how far the change is, w: low detail (1)
};

@group(0) @binding(0) var<uniform> g: Globals;

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q += dot(q, q + 45.32);
    return fract(q.x * q.y);
}

fn hash11(x: f32) -> f32 {
    return fract(sin(x * 91.3458) * 47453.5453);
}

fn unpack_color(c: u32) -> vec3<f32> {
    let v = unpack4x8unorm(c).rgb;
    return pow(v, vec3<f32>(2.2));
}

// One glyph of the rain: a 5 x 7 grid of rounded dots, a third to a half
// lit, chosen by `id`; `p` within the cell (0..1).
fn glyph(p: vec2<f32>, id: f32) -> f32 {
    let cell = floor(p * vec2<f32>(5.0, 7.0));
    if (p.x < 0.0 || p.x >= 1.0 || p.y < 0.0 || p.y >= 1.0) {
        return 0.0;
    }
    // mirrored a little: more like letters
    let cx = select(cell.x, 4.0 - cell.x, hash11(id * 3.1) > 0.6 && cell.x > 2.0);
    let on = step(0.52, hash21(vec2<f32>(cx + id * 7.0, cell.y + id * 13.0)));
    let f = fract(p * vec2<f32>(5.0, 7.0)) - 0.5;
    let dot_ = 1.0 - smoothstep(0.28, 0.48, length(f));
    return on * dot_;
}

// One column's drops: three falling at their own speeds, each a bright
// head and a fading trail; the glyphs change slowly, one cell at a time.
fn rain_column(col: f32, row: f32, x: f32, y: f32, t: f32, fine: f32) -> f32 {
    var best = 0.0;
    for (var k = 0; k < 3; k++) {
        let kk = f32(k);
        let speed = 3.0 + hash11(col * 1.3 + kk * 7.1) * 6.0;
        let phase = hash11(col + 17.0 + kk * 3.3) * 200.0;
        let span = 60.0 + hash11(col + 5.0 + kk * 11.0) * 70.0;
        let length = 10.0 + hash11(col * 0.7 + kk) * 22.0;
        let head = span - fract((t * speed * g.grid.w + phase) / span) * span;
        let behind = row - head;
        if (behind >= 0.0 && behind <= length) {
            let trail = pow(1.0 - behind / length, 1.8);
            best = max(best, trail * select(1.0, 2.4, behind < 1.0));
        }
    }
    if (best <= 0.0) {
        return 0.0;
    }
    let tick = floor(t * (0.4 + hash11(col + row) * 0.6) * g.grid.w + hash11(row * 3.0 + col));
    let glyph_on = glyph(vec2<f32>(x * 1.3 - 0.15, y * 1.12 - 0.06), hash21(vec2<f32>(col, row + tick * 31.0)) * 977.0);
    // (a glyph a few pixels high or less: its dots far below a pixel, each
    // pixel would pick a point of them - on a dot or not as the view moves
    // by a hundredth of a degree, a shimmer the size of a pixel. There it
    // gives way to its mean light, wholly below three pixels a cell; from
    // seven pixels on - every size the window is measured at - it is the
    // glyph exactly)
    let shown = select(mix(RAIN_MEAN, glyph_on, fine), glyph_on, fine >= 1.0);
    return shown * best;
}

// A rain glyph's mean light over its cell (the dots lit about half the
// time, a dot about half its square, the glyph about 0.7 of the cell).
const RAIN_MEAN: f32 = 0.15;

// The rain at angles (around 0..1, up in radians).
fn rain_at(around: f32, up: f32, t: f32) -> f32 {
    let cols = 330.0;
    let col = floor(around * cols);
    let x = fract(around * cols);
    let cell_h = 1.3 / cols * 6.2831;
    let row_f = up / cell_h;
    // (a cell's height in pixels: the view's pixels a radian times it)
    let cell_px = cell_h * g.viewport.y / max(g.lens.x, 1e-3);
    let fine = smoothstep(3.0, 7.0, cell_px);
    return rain_column(col, floor(row_f), x, fract(row_f), t, fine);
}

struct FullOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_full(@builtin(vertex_index) i: u32) -> FullOut {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    var o: FullOut;
    o.ndc = uv * 2.0 - 1.0;
    o.pos = vec4<f32>(o.ndc, 0.0, 1.0);
    return o;
}

fn view_ray(ndc: vec2<f32>) -> vec3<f32> {
    let a = g.inv_view_proj * vec4<f32>(ndc, 1.0, 1.0);
    let b = g.inv_view_proj * vec4<f32>(ndc, 0.5, 1.0);
    return normalize(b.xyz / b.w - a.xyz / a.w);
}

// The horizon's colour (the sky meets the sea's fog in it: no seam).
fn horizon() -> vec3<f32> {
    return g.sky_horizon.rgb * 1.6;
}

// ---------------------------------------------------------------- designs
// (the one shown, the one it changes from; while a change runs - design.z
// under 1 - both are drawn and mixed: a design switched never cuts the
// picture)

// The designs a pipeline draws (pipeline-overridable: a design drawn
// alone is compiled with its own code alone - no other design's branches
// run, on a GPU or a software renderer - and a change of design with
// both; the renderer makes each set when first needed).
override DESIGN_FROM: u32 = 0u;
override DESIGN_TO: u32 = 0u;

fn design_to() -> u32 {
    return DESIGN_TO;
}

fn design_from() -> u32 {
    return DESIGN_FROM;
}

// How far the change from design_from to design_to is (1: the new alone).
fn design_mix() -> f32 {
    if (DESIGN_TO == DESIGN_FROM) {
        return 1.0;
    }
    return clamp(g.design.z, 0.0, 1.0);
}

fn low_detail() -> bool {
    return g.design.w > 0.5;
}

fn sky(dir: vec3<f32>) -> vec3<f32> {
    let k = design_mix();
    let b = sky_of(dir, design_to());
    if (k >= 0.999) {
        return b;
    }
    return mix(sky_of(dir, design_from()), b, k);
}

fn sky_of(dir: vec3<f32>, design: u32) -> vec3<f32> {
    switch design {
        case 1u: { return sky_datastream(dir); }
        case 2u: { return sky_lightgrid(dir); }
        default: { return sky_matrix(dir); }
    }
}

// Datastream: deep blue-black space, a blue glow low on the horizon, and
// faint vertical streams of light all round - thin lines with soft pulses
// rising up them, slowly (a pulse passes a point every half minute or
// so); calmed as the view turns, gone with reduced motion's still sky
// (they stand), with the low detail and without the rain's setting.
fn sky_datastream(dir: vec3<f32>) -> vec3<f32> {
    let up = clamp(dir.y, 0.0, 1.0);
    var c = mix(horizon(), g.sky_top.rgb, pow(clamp(up * 2.5, 0.0, 1.0), 0.6));
    c += g.grid.rgb * (0.010 * exp(-up * 10.0) + 0.003 * exp(-up * 2.5));
    if (g.sky_top.w > 0.0 && dir.y > -0.02 && !low_detail()) {
        let around = atan2(dir.x, -dir.z) / 6.2831853 + 0.5;
        let elev = asin(clamp(dir.y, -1.0, 1.0));
        let cols = 140.0;
        let col = floor(around * cols);
        let x = fract(around * cols);
        // (a line about a pixel and a half wide, whatever the distance;
        // the seam behind the view keeps its width)
        let w = min(fwidth(around * cols), 0.3);
        let line = 1.0 - smoothstep(0.03, 0.03 + 1.5 * w, abs(x - 0.5));
        let present = step(hash11(col * 1.7 + 3.1), 0.45);
        var pulse = 0.0;
        for (var k = 0; k < 2; k++) {
            let kk = f32(k);
            let speed = 0.012 + hash11(col * 2.3 + kk * 5.7) * 0.025;
            let head = fract(g.eye.w * speed * g.grid.w + hash11(col + kk * 9.1)) * 1.8 - 0.2;
            let d = (elev - head) / 0.14;
            pulse = max(pulse, exp(-d * d));
        }
        let fade = smoothstep(-0.02, 0.1, dir.y) * (1.0 - smoothstep(0.8, 1.4, elev));
        // (the lines a column apart sweep past in a turn: their mean then)
        let spacing = 6.2831853 / cols * g.viewport.y / max(g.lens.x, 1e-3);
        let spin = flips(g.flow.w * g.viewport.y / max(g.lens.x, 1e-3), spacing);
        let mean = 0.03 + 1.5 * w;
        let shown = mix(line, mean, spin);
        c += g.rain.rgb * present * shown * (0.03 + 0.09 * pulse) * fade * g.sky_top.w;
    }
    return c;
}

// Lightgrid: black overhead, a deep teal haze low on the horizon and a
// thin still line of light along it.
fn sky_lightgrid(dir: vec3<f32>) -> vec3<f32> {
    let up = clamp(dir.y, 0.0, 1.0);
    var c = mix(horizon(), g.sky_top.rgb, pow(clamp(up * 3.0, 0.0, 1.0), 0.5));
    c += g.grid.rgb * (0.016 * exp(-up * 28.0) + 0.004 * exp(-up * 4.0));
    let w = max(fwidth(dir.y), 1e-5);
    c += g.edge.rgb * 0.05 * (1.0 - smoothstep(0.0, 2.0 * w, abs(dir.y - 0.0015)));
    return c;
}

fn sky_matrix(dir: vec3<f32>) -> vec3<f32> {
    let up = clamp(dir.y, 0.0, 1.0);
    var c = mix(horizon(), g.sky_top.rgb, pow(clamp(up * 3.0, 0.0, 1.0), 0.55));
    // a faint green glow along the horizon (the city's light in the haze)
    c += g.grid.rgb * (0.012 * exp(-up * 14.0) + 0.004 * exp(-up * 3.0));
    if (g.sky_top.w > 0.0 && dir.y > -0.02) {
        let around = atan2(dir.x, -dir.z) / 6.2831853 + 0.5;
        let elev = asin(clamp(dir.y, -1.0, 1.0));
        let r = rain_at(around, elev, g.eye.w);
        // thinner towards the zenith, gone below the horizon
        let fade = smoothstep(-0.02, 0.08, dir.y) * (1.0 - smoothstep(0.9, 1.45, elev));
        // (calmer while the view turns: the drops' heads sweep less; a
        // flight ahead leaves the sky as it is)
        let turning = smoothstep(0.3, 1.6, g.flow.w / max(g.lens.x, 1e-3));
        // (its glyphs' dots, a few pixels, sweeping by in a turn)
        let spin = flips(g.flow.w * g.viewport.y / max(g.lens.x, 1e-3), 4.0);
        c += g.rain.rgb * r * 0.55 * fade * g.sky_top.w * (1.0 - max(0.5 * turning, 0.9 * spin));
    }
    return c;
}

@fragment
fn fs_sky(in: FullOut) -> @location(0) vec4<f32> {
    let dir = view_ray(in.ndc);
    return vec4<f32>(sky(dir), 1.0);
}

struct SeaOut {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
};

const SEA: f32 = -1.0;

@fragment
fn fs_sea(in: FullOut) -> SeaOut {
    let dir = view_ray(in.ndc);
    var o: SeaOut;
    if (dir.y >= -1e-4) {
        discard;
    }
    let t = (SEA - g.eye.y) / dir.y;
    let p = g.eye.xyz + dir * t;
    let k = design_mix();
    var c = sea_of(dir, p, t, design_to());
    if (k < 0.999) {
        c = mix(sea_of(dir, p, t, design_from()), c, k);
    }
    o.color = vec4<f32>(c, 1.0);
    let clip = g.view_proj * vec4<f32>(p, 1.0);
    o.depth = clip.z / clip.w;
    return o;
}

fn sea_of(dir: vec3<f32>, p: vec3<f32>, t: f32, design: u32) -> vec3<f32> {
    switch design {
        case 1u: { return sea_datastream(dir, p, t); }
        case 2u: { return sea_lightgrid(dir, p, t); }
        default: { return sea_matrix(dir, p, t); }
    }
}

// A grid of lines `cell` metres apart at `p` on the sea (0..1: on a line),
// faded where finer than a pixel and, streaming past faster than the
// rule allows (a low flight over it), given way to its mean light.
fn sea_lines(p: vec3<f32>, cell: f32) -> f32 {
    let q = p.xz / cell;
    let w = fwidth(q);
    let grid_d = abs(fract(q - 0.5) - 0.5) / max(w, vec2<f32>(1e-4));
    let line = 1.0 - smoothstep(0.0, 1.5, min(grid_d.x, grid_d.y));
    let fine = 1.0 - smoothstep(0.2, 0.5, max(w.x, w.y));
    let spacing = 1.0 / max(max(w.x, w.y), 1e-4);
    let mean = min(3.0 * max(w.x, w.y), 1.0);
    return mix(line, mean, flips(px_speed(p), spacing)) * fine;
}

// Datastream: deep space below - the faint blue lines every 100 m, the
// horizon's glow far off.
fn sea_datastream(dir: vec3<f32>, p: vec3<f32>, t: f32) -> vec3<f32> {
    let fade = exp(-t * 0.0012);
    var c = g.fog.rgb * 0.4 + g.grid.rgb * sea_lines(p, 100.0) * 0.06 * fade;
    if (!low_detail()) {
        c += g.grid.rgb * sea_lines(p, 20.0) * 0.015 * fade;
    }
    let fog = 1.0 - exp(-t * g.fog.w * 1.6);
    return mix(c, horizon() + g.grid.rgb * 0.012, fog);
}

// Lightgrid: a dark glossy floor - the horizon's haze mirrored in it as
// the eye looks along it, an emissive grid every 20 m, brighter every
// 100 m.
fn sea_lightgrid(dir: vec3<f32>, p: vec3<f32>, t: f32) -> vec3<f32> {
    let fade = exp(-t * 0.0009);
    var c = vec3<f32>(0.0012, 0.0018, 0.0026);
    if (!low_detail()) {
        let fres = pow(1.0 - clamp(-dir.y, 0.0, 1.0), 5.0);
        c += (horizon() * 1.5 + g.grid.rgb * 0.01) * fres;
    }
    c += g.grid.rgb * sea_lines(p, 100.0) * 0.22 * fade;
    if (!low_detail()) {
        c += g.grid.rgb * sea_lines(p, 20.0) * 0.10 * fade;
    }
    let fog = 1.0 - exp(-t * g.fog.w * 1.6);
    return mix(c, horizon() + g.grid.rgb * 0.016, fog);
}

fn sea_matrix(dir: vec3<f32>, p: vec3<f32>, t: f32) -> vec3<f32> {
    // the grid: every 20 m, brighter every 100 m, fading off
    let q = p.xz / 20.0;
    let w = fwidth(q);
    let grid_d = abs(fract(q - 0.5) - 0.5) / max(w, vec2<f32>(1e-4));
    let line = 1.0 - smoothstep(0.0, 1.5, min(grid_d.x, grid_d.y));
    let q2 = p.xz / 100.0;
    let w2 = fwidth(q2);
    let grid_d2 = abs(fract(q2 - 0.5) - 0.5) / max(w2, vec2<f32>(1e-4));
    let line2 = 1.0 - smoothstep(0.0, 1.5, min(grid_d2.x, grid_d2.y));
    let fade = exp(-t * 0.0012);
    // the lines fade where they are finer than a pixel (no moire, no
    // scribbles at a grazing angle): by the larger of the two derivatives
    let fine = 1.0 - smoothstep(0.2, 0.5, max(w.x, w.y));
    let fine2 = 1.0 - smoothstep(0.15, 0.45, max(w2.x, w2.y));
    var c = g.fog.rgb * 0.5 + g.grid.rgb * (line * 0.08 * fine + line2 * 0.14 * fine2) * fade;
    // far off the sea becomes the horizon (the sky goes on from there)
    let fog = 1.0 - exp(-t * g.fog.w * 1.6);
    // (with the sky's glow at the horizon: no seam where they meet)
    c = mix(c, horizon() + g.grid.rgb * 0.016, fog);
    // the rain mirrored in the far water: never a flat black half
    if (g.sky_top.w > 0.0 && fog > 0.15) {
        let around = atan2(dir.x, -dir.z) / 6.2831853 + 0.5;
        let elev = asin(clamp(-dir.y, 0.0, 1.0));
        let r = rain_at(around, elev, g.eye.w);
        c += g.rain.rgb * r * 0.07 * smoothstep(0.15, 0.7, fog) * g.sky_top.w;
    }
    return c;
}

// ---------------------------------------------------------------- boxes

struct Inst {
    @location(0) pos: vec3<f32>,
    @location(1) info: u32,
    @location(2) size: vec3<f32>,
    @location(3) color: u32,
};

struct BoxOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) local: vec3<f32>,
    @location(2) @interpolate(flat) normal: vec3<f32>,
    @location(3) @interpolate(flat) size: vec3<f32>,
    @location(4) @interpolate(flat) info: u32,
    @location(5) @interpolate(flat) color: vec3<f32>,
    @location(6) @interpolate(flat) bmin: vec3<f32>,
    @location(7) @interpolate(flat) seed: f32,
    // (the instance's own corner and size: the hover's and choice's match)
    @location(8) @interpolate(flat) own_size: vec3<f32>,
    @location(9) @interpolate(flat) own_min: vec3<f32>,
    // (a district between its block and its buildings: a building's
    // colour's alpha is how far it is its own - below 1 it is lit as the
    // block's roof it rises from; a block's is its light, as it sinks; a
    // floor's its outline's light, as its district opens)
    @location(10) @interpolate(flat) form: f32,
};

// How much higher a building or block `d` metres away is drawn: 1 near,
// growing with the log of the distance from 300 m on (eased in: no
// kink), at most look.x - the far city keeps its relief.
fn stretch_at(d: f32) -> f32 {
    if (g.look.x <= 1.0) {
        return 1.0;
    }
    let x = max(d / 300.0 - 1.0, 0.0);
    return min(1.0 + g.look.y * 0.5 * log(1.0 + x * x), g.look.x);
}

// How fast `world` streams across the picture: 0 (the view at rest, or
// far ahead of a flight) .. 1 (crossing more than a picture's height a
// second) - what would flicker as it passes (window specks, code, the
// rain's glyphs) is calmed by it; the skyline ahead keeps its light.
fn sweep(world: vec3<f32>) -> f32 {
    let r = world - g.eye.xyz;
    let d = max(length(r), 1.0);
    let dir = r / d;
    let v = g.flow.xyz;
    let across = length(v - dir * dot(v, dir)) / d + g.flow.w;
    return smoothstep(0.3, 1.6, across / max(g.lens.x, 1e-3));
}

// How fast `world` moves across the picture, in pixels a second - in
// every direction of flight: beside it, and straight ahead too (the
// picture grows out of the point flown towards).
fn px_speed(world: vec3<f32>) -> f32 {
    let r = world - g.eye.xyz;
    let d = max(length(r), 1.0);
    let dir = r / d;
    let v = g.flow.xyz;
    let across = length(v - dir * dot(v, dir)) / d + g.flow.w;
    return across * g.viewport.y / max(g.lens.x, 1e-3);
}

// How much a detail repeating every `feature` pixels, moving `ps` pixels
// a second, gives way to its mean light: from one and a half of them
// passing a point a second (each a rise and a fall: three transitions)
// to all of it from three and a half (seven: past the rule's six). Fine
// detail streaming past - lit windows, specks, edges, a far city's
// outlines - is calm at any frame rate; large faces keep their detail.
fn flips(ps: f32, feature: f32) -> f32 {
    // (vivid motion, the setting: none - outside the flash guarantee)
    return smoothstep(1.5, 3.5, ps / max(feature, 0.5)) * (1.0 - g.lens.w);
}

// Metres a pixel spans `d` metres away.
fn pixel_at(d: f32) -> f32 {
    return d * g.lens.x / max(g.viewport.y, 1.0);
}

// The faces: +x, -x, +y, +z, -z (the bottom is never seen); each with two
// tangents whose cross product is its normal (counter-clockwise outside).
fn face_corner(face: u32, u: f32, v: f32) -> vec3<f32> {
    switch face {
        case 0u: { return vec3<f32>(1.0, u, v); }
        case 1u: { return vec3<f32>(0.0, v, u); }
        case 2u: { return vec3<f32>(v, 1.0, u); }
        case 3u: { return vec3<f32>(u, v, 1.0); }
        default: { return vec3<f32>(v, u, 0.0); }
    }
}

fn face_normal(face: u32) -> vec3<f32> {
    switch face {
        case 0u: { return vec3<f32>(1.0, 0.0, 0.0); }
        case 1u: { return vec3<f32>(-1.0, 0.0, 0.0); }
        case 2u: { return vec3<f32>(0.0, 1.0, 0.0); }
        case 3u: { return vec3<f32>(0.0, 0.0, 1.0); }
        default: { return vec3<f32>(0.0, 0.0, -1.0); }
    }
}

@vertex
fn vs_box(@builtin(vertex_index) vi: u32, inst: Inst) -> BoxOut {
    let face = vi / 6u;
    let k = vi % 6u;
    var uv = vec2<f32>(0.0, 0.0);
    switch k {
        case 1u: { uv = vec2<f32>(1.0, 0.0); }
        case 2u, 4u: { uv = vec2<f32>(1.0, 1.0); }
        case 5u: { uv = vec2<f32>(0.0, 1.0); }
        default: {}
    }
    let local = face_corner(face, uv.x, uv.y);
    let shape = inst.info & 15u;
    var size = inst.size;
    var corner = inst.pos;
    let d = length(inst.pos.xz + inst.size.xz * 0.5 - g.eye.xz);
    if (shape <= 1u && (inst.info & 64u) == 0u) {
        // (the same as crate::render::Raise::apply: picking, the highlight
        // and the labels follow what is drawn)
        if (shape == 0u) {
            // a far tower: never thinner than two pixels (no needles)
            let want = pixel_at(d) * 2.0;
            let gx = max(want - size.x, 0.0);
            let gz = max(want - size.z, 0.0);
            corner = vec3<f32>(corner.x - gx * 0.5, corner.y, corner.z - gz * 0.5);
            size = vec3<f32>(size.x + gx, size.y, size.z + gz);
        }
        // far roofs raised a little (never the machine's parts) - seen
        // from aside; looked down on from above, as they are (no towers
        // leaning out of the map); a slim tower at most twelve of its
        // widths high
        let rel = vec3<f32>(d, g.eye.y - inst.pos.y, 0.0);
        let down = clamp(rel.y / max(length(rel), 1e-3), 0.0, 1.0);
        let k = 1.0 - smoothstep(0.55, 0.92, down);
        var f = 1.0 + (stretch_at(d) - 1.0) * k;
        f = min(f, max(1.0, 12.0 * min(size.x, size.z) / max(size.y, 1e-3)));
        size.y *= f;
        if (shape == 1u) {
            // a far block stands back from its plate's edge by at least
            // a pixel and a half: the streets stay lit lines
            let inset = min(pixel_at(d) * 0.9, min(size.x, size.z) * 0.22);
            corner = vec3<f32>(corner.x + inset, corner.y, corner.z + inset);
            size = vec3<f32>(size.x - inset * 2.0, size.y, size.z - inset * 2.0);
        }
    } else if (shape == 5u || shape == 6u) {
        // a pillar and its ring: never thinner than a few pixels
        let want = pixel_at(d) * select(3.0, 14.0, shape == 6u);
        let grow = max(want - inst.size.x, 0.0);
        corner = vec3<f32>(corner.x - grow * 0.5, corner.y, corner.z - grow * 0.5);
        size = vec3<f32>(size.x + grow, size.y, size.z + grow);
    }
    var p = local * size;
    var n = face_normal(face);
    let turn = f32(inst.info >> 16u) / 65536.0 * 6.2831853;
    if (turn != 0.0) {
        let c = cos(turn);
        let s = sin(turn);
        p = vec3<f32>(p.x * c - p.z * s, p.y, p.x * s + p.z * c);
        n = vec3<f32>(n.x * c - n.z * s, n.y, n.x * s + n.z * c);
    }
    let world = corner + p;
    var o: BoxOut;
    o.clip = g.view_proj * vec4<f32>(world, 1.0);
    o.world = world;
    o.local = local;
    o.normal = n;
    o.size = size;
    o.info = inst.info;
    o.color = unpack_color(inst.color);
    o.form = unpack4x8unorm(inst.color).a;
    o.bmin = corner;
    o.own_min = inst.pos;
    o.own_size = inst.size;
    // (by its place and footprint, not its height: a box growing into a
    // new height - a change of look, a district opening - keeps its
    // windows where they are; with the height in it they would be dealt
    // anew every frame of the change, a shimmer)
    o.seed = fract(inst.pos.x * 0.1731 + inst.pos.z * 0.3117 + (inst.size.x + 2.0 * inst.size.z) * 0.071);
    return o;
}

fn same_box(bmin: vec3<f32>, size: vec3<f32>, lo: vec4<f32>, hi: vec4<f32>) -> bool {
    if (lo.w < 0.5) {
        return false;
    }
    let e = 0.02 + 0.001 * length(size);
    return all(abs(bmin - lo.xyz) < vec3<f32>(e)) && all(abs(bmin + size - hi.xyz) < vec3<f32>(e));
}

// How near a point on a face is to the face's edges, in pixels (for
// lines about `width` pixels wide whatever the distance).
fn edge_px(local: vec3<f32>, size: vec3<f32>, n: vec3<f32>) -> f32 {
    let q = local * size;
    let d = min(q, size - q);
    var a = 1e9;
    var b = 1e9;
    let an = abs(n);
    if (an.x > 0.5) { a = d.y; b = d.z; }
    else if (an.y > 0.5) { a = d.x; b = d.z; }
    else { a = d.x; b = d.y; }
    let da = a / max(fwidth(a), 1e-5);
    let db = b / max(fwidth(b), 1e-5);
    return min(da, db);
}

// How many pixels the face spans at this point (its smaller side).
fn face_px(local: vec3<f32>, size: vec3<f32>, n: vec3<f32>) -> f32 {
    let q = local * size;
    let an = abs(n);
    var a = 0.0;
    var b = 0.0;
    var sa = 0.0;
    var sb = 0.0;
    if (an.x > 0.5) { a = q.y; b = q.z; sa = size.y; sb = size.z; }
    else if (an.y > 0.5) { a = q.x; b = q.z; sa = size.x; sb = size.z; }
    else { a = q.x; b = q.y; sa = size.x; sb = size.y; }
    return min(sa / max(fwidth(a), 1e-5), sb / max(fwidth(b), 1e-5));
}

// How much fog lies between the eye and `world`: thicker near the ground
// (towers stand out of the haze), never more than look.w (a city is never
// under a quarter of its contrast).
fn fog_amount(world: vec3<f32>) -> f32 {
    let d = length(world - g.eye.xyz);
    let h = max(g.look.z, 1.0);
    let y0 = max(g.eye.y, 0.0);
    let y1 = max(world.y, 0.0);
    let dy = y1 - y0;
    var low = exp(-y0 / h);
    if (abs(dy) > 0.01 * h) {
        low = h * (exp(-y0 / h) - exp(-y1 / h)) / dy;
    }
    let f = 1.0 - exp(-d * g.fog.w * (0.4 + 0.9 * low));
    return min(f, select(1.0, g.look.w, g.look.w > 0.0));
}

fn fog_mix(c: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    return mix(c, mix(g.fog.rgb, horizon(), 0.6), fog_amount(world));
}

// Lit specks on a far face: cells about three pixels wide (by powers of
// two, each level blending into the next: nothing swims), a share
// `density` of them on.
fn speckle(a: f32, b: f32, seed: f32, density: f32) -> f32 {
    let px = max(max(fwidth(a), fwidth(b)), 1e-4);
    let lv = log2(px * 3.0);
    let l0 = floor(lv);
    let f = lv - l0;
    let s0 = exp2(l0);
    let q = vec2<f32>(a, b);
    let h0 = step(hash21(floor(q / s0) + seed * 57.0), density);
    let h1 = step(hash21(floor(q / (s0 * 2.0)) + seed * 57.0 + 7.0), density);
    return mix(h0, h1, f);
}

// What every design needs of a face (fs_box's first part).
struct Face {
    shape: u32,
    unread: bool,
    denied: bool,
    hardware: bool,
    glow: f32,
    base: vec3<f32>,
    n: vec3<f32>,
    t: f32,
    across_face: f32,
    mv0: f32,
    mv: f32,
    ps: f32,
    lit: f32,
    is_top: bool,
};

// What a design makes of a face before its outline: its colour, the
// outline's strength and colour, and its shape (x, y: from lit to gone,
// in pixels from the edge; z: the halo's strength).
struct Lit {
    c: vec3<f32>,
    gain: f32,
    edge_color: vec3<f32>,
    crisp: vec3<f32>,
};

@fragment
fn fs_box(in: BoxOut) -> @location(0) vec4<f32> {
    let shape = in.info & 15u;
    let unread = (in.info & 16u) != 0u;
    let denied = (in.info & 32u) != 0u;
    let hardware = (in.info & 64u) != 0u;
    let remote = (in.info & 128u) != 0u;
    let glow = f32((in.info >> 8u) & 255u) / 255.0;
    let n = in.normal;
    let t = g.eye.w;
    var base = in.color;
    if (remote) {
        base = mix(base, vec3<f32>(0.05, 0.6, 0.85), 0.45);
    }
    let ep = edge_px(in.local, in.size, n);
    // how many pixels the face spans: a face of a few pixels is mostly
    // edge - its light is turned down, or the far city turns white
    let across_face = face_px(in.local, in.size, n);
    // (how fast this point streams past: see sweep)
    let mv0 = sweep(in.world);
    let ps = px_speed(in.world);
    // (a face of few pixels moving is a speck that flickers - a small
    // window, a dense city: its lit detail calmed the more, the smaller it
    // is on the screen; a large near face only as it streams past)
    let mv = min(max(mv0, mv0 * 2.0 * (1.0 - smoothstep(8.0, 40.0, across_face))), 1.0);
    // (below two pixels a face is its flat average: no shimmer; a floor's
    // edge - the street - stays a line)
    var small = clamp((across_face - 2.0) / 10.0, 0.0, 1.0);
    if (shape == 2u) {
        // (a floor of a few pixels: its outline fades to the floor's glow
        // - tiny districts' lines would shimmer as the view moves)
        small = max(small, 0.45 * smoothstep(3.0, 9.0, across_face));
    }
    let lit = 0.35 + 0.65 * max(dot(n, normalize(vec3<f32>(0.35, 0.9, 0.25))), 0.0);
    let is_top = n.y > 0.5;
    // the beams, the search hits' pillars and rings: the same in every
    // design (their colours the theme's)
    switch shape {
        // the beam: light that runs from the disk to the island
        case 4u: {
            let along = in.local.x * in.size.x;
            let pulse = smoothstep(0.85, 1.0, fract(along / 60.0 - t * 0.25 * g.grid.w));
            let core = 1.0 - abs(in.local.z - 0.5) * 2.0;
            let e = (0.6 + 0.5 * pulse) * core;
            return vec4<f32>(fog_mix(base * e * 1.6, in.world), 1.0);
        }
        // a search hit's pillar: fading as it rises, breathing slowly
        case 5u: {
            let k = pow(1.0 - in.local.y, 2.0);
            let breathe = 0.85 + 0.15 * sin(t * 2.0 * g.grid.w);
            let across = select(in.local.x, in.local.z, abs(n.x) > 0.5);
            let side = 1.0 - abs(across - 0.5) * 2.0;
            // (close by it fades: a beam, never a white wall; fainter where
            // it streams past fast - beams sweeping by are no flicker)
            let near = clamp(length(in.world - g.eye.xyz) / 250.0, 0.05, 1.0) * (1.0 - 0.85 * max(mv, flips(ps, across_face * 4.0)));
            // tinted by what was found, its core a little whiter
            let tint = mix(g.highlight.rgb, base, 0.75 - 0.35 * side * side);
            return vec4<f32>(tint * k * breathe * 0.6 * near * (0.25 + 0.75 * side), 1.0);
        }
        // its ring on the ground: bright near, fading with distance
        case 6u: {
            if (!is_top) {
                return vec4<f32>(0.0, 0.0, 0.0, 1.0);
            }
            let r = length(in.local.xz - vec2<f32>(0.5)) * 2.0;
            let w = max(fwidth(r), 1e-4);
            let ring = smoothstep(0.78 - w, 0.78 + w, r) * (1.0 - smoothstep(0.92 - w, 0.92 + w, r));
            let inner = (1.0 - smoothstep(0.0, 0.8, r)) * 0.15;
            let away = exp(-length(in.world - g.eye.xyz) / 2500.0);
            let tint = mix(g.highlight.rgb, base, 0.5);
            return vec4<f32>(tint * (ring + inner) * (0.25 + 0.75 * away) * 0.9, 1.0);
        }
        default: {}
    }
    let f = Face(shape, unread, denied, hardware, glow, base, n, t, across_face, mv0, mv, ps, lit, is_top);
    var l = lit_of(in, f, design_to());
    let dk = design_mix();
    if (dk < 0.999) {
        // (a design changing: both, mixed - never a cut)
        let a = lit_of(in, f, design_from());
        l.c = mix(a.c, l.c, dk);
        l.gain = mix(a.gain, l.gain, dk);
        l.edge_color = mix(a.edge_color, l.edge_color, dk);
        l.crisp = mix(a.crisp, l.crisp, dk);
    }
    var c = l.c;
    let edge = 1.0 - smoothstep(l.crisp.x, l.crisp.y, ep);
    let halo = exp(-ep * 0.6) * l.crisp.z;
    var edge_color = l.edge_color;
    if (denied) {
        // amber, never saturated red
        edge_color = vec3<f32>(0.9, 0.6, 0.12);
    }
    var gain = l.gain;
    if (same_box(in.own_min, in.own_size, g.hover_min, g.hover_max)) {
        gain *= 2.0;
        c += base * 0.025;
    }
    if (same_box(in.own_min, in.own_size, g.sel_min, g.sel_max)) {
        edge_color = g.highlight.rgb;
        gain = 2.6 + 0.4 * sin(t * 2.6);
        c += g.highlight.rgb * 0.05;
    }
    // (the edges' glow a little softer where they stream past fast: lit
    // lines sweeping across the picture, not flashing)
    let calm = 1.0 - 0.2 * mv0 - 0.45 * max(mv - mv0, 0.0);
    // (lit outlines streaming past more often than the rule allows - a
    // dense city below a fast flight or a dive - give way to their
    // average light over the face: by the face's size on the screen, the
    // lines' spacing)
    let keep = 1.0 - 0.85 * flips(ps, across_face);
    c += edge_color * (edge * gain * 1.3 + halo * gain * 0.25) * small * calm * keep;
    // (what the edges give a face too small to draw them: their average;
    // and the lines calmed away from a larger one, spread over it as they
    // cover it - a couple of pixels of its width - so a face in motion is
    // as bright as at rest, its outline against the sky no starker)
    let spread = clamp(6.0 / max(across_face, 1.0), 0.0, 1.0);
    c += edge_color * gain * 0.08 * ((1.0 - small) + small * (1.0 - keep) * spread);
    // far away, bright points are pressed down (no blown-out specks for the
    // bloom to spread); near, nothing changes
    // (and never more than a bright light: no infinity reaches the bloom)
    c = min(max(c, vec3<f32>(0.0)), vec3<f32>(48.0));
    let far = clamp(length(in.world - g.eye.xyz) / 1200.0, 0.0, 1.5);
    c = c / (1.0 + far * max(max(c.r, c.g), c.b));
    return vec4<f32>(fog_mix(c, in.world), 1.0);
}

fn lit_of(in: BoxOut, f: Face, design: u32) -> Lit {
    switch design {
        case 1u: { return lit_datastream(in, f); }
        case 2u: { return lit_lightgrid(in, f); }
        default: { return lit_matrix(in, f); }
    }
}

// Matrix: dark green glass, lit windows, code running down the tallest
// faces, glowing edges.
fn lit_matrix(in: BoxOut, f: Face) -> Lit {
    let shape = f.shape;
    let unread = f.unread;
    let hardware = f.hardware;
    let denied = f.denied;
    let glow = f.glow;
    let base = f.base;
    let n = f.n;
    let t = f.t;
    let mv = f.mv;
    let ps = f.ps;
    let lit = f.lit;
    let is_top = f.is_top;
    var c = vec3<f32>(0.0);
    var edge_gain = 1.0;
    switch shape {
        // a building: dark glass, lit windows, glowing edges
        case 0u, 1u: {
            let block = shape == 1u;
            // (how much of a block's roof it has: 1 a block, 0 a building
            // standing as itself)
            let bk = select(1.0 - in.form, 1.0, block);
            c = base * (0.035 + 0.03 * lit);
            if (!is_top) {
                // windows: by the face's width and the height in metres
                let across = select(in.local.x * in.size.x, in.local.z * in.size.z, abs(n.x) > 0.5);
                let h = in.local.y * in.size.y;
                let cw = select(0.7, 0.45, block);
                let ch = select(0.9, 0.6, block);
                let cell = vec2<f32>(floor(across / cw), floor(h / ch));
                let f = vec2<f32>(fract(across / cw), fract(h / ch));
                let p_on = 0.12 + 0.45 * glow;
                let on = step(hash21(cell + in.seed * 113.0), p_on);
                let win = on * step(0.3, f.x) * step(f.x, 0.7) * step(0.34, f.y) * step(f.y, 0.66);
                // too small to see: lit specks (the far city's windows)
                let fine = smoothstep(0.35, 0.9, max(fwidth(across) / cw, fwidth(h) / ch));
                // (fainter where they stream past fast: specks sweeping by
                // are no flicker)
                let far_lit = mix(speckle(across, h, in.seed, p_on * 0.55), p_on * 0.55, flips(ps, 3.0)) * 0.7 * (1.0 - 0.5 * mv);
                var w = mix(win, far_lit, fine);
                // windows streaming past: their mean light - a wall flown
                // along is no strobe (lit squares of more than a few pixels
                // sweeping by are what the eye takes as flicker - back the
                // moment the view rests)
                let px = min(fwidth(across) / cw, fwidth(h) / ch);
                let big = 1.0 - smoothstep(0.06, 0.2, px);
                // (and any lit window pattern passing faster than the rule
                // allows, by the cells' size on the screen)
                let cell_px = 1.0 / max(max(fwidth(across) / cw, fwidth(h) / ch), 1e-4);
                w = mix(w, p_on * 0.15, max(big * mv * mv, flips(ps, cell_px)));
                c += base * w * (0.22 + 0.55 * glow);
                // darker towards the street, lighter up high: depth
                c *= 0.55 + 0.6 * in.local.y;
                // code running down some of the tallest faces
                if (in.size.y > 6.0 && g.sky_top.w > 0.0 && in.seed < 0.45) {
                    let col = floor(across / 0.55);
                    let speed = 1.2 + hash11(col + in.seed * 50.0) * 2.0;
                    let head = fract(-(h / in.size.y) + t * speed * 0.03 * g.grid.w + hash11(col * 1.7 + in.seed));
                    let col_px = 0.55 / max(fwidth(across), 1e-4);
                    let tr = pow(head, 10.0) * (1.0 - fine) * (1.0 - max(mv, flips(ps, col_px)));
                    c += base * tr * 0.45 * (0.3 + glow);
                }
            } else {
                // the roof: a lit rim inside the edge; a far block's roof
                // in its type's colour with specks of light (the city from
                // afar is never black, never grey)
                c = base * mix(0.025 + 0.05 * glow, 0.09 + 0.12 * glow, bk);
                if (bk > 0.0) {
                    let q = in.local.xz * in.size.xz;
                    let dens = 0.18 + 0.3 * glow;
                    c += base * mix(speckle(q.x, q.y, in.seed + 0.5, dens), dens, flips(ps, 3.0)) * (0.25 + 0.4 * glow) * (1.0 - 0.65 * mv) * bk;
                }
            }
            edge_gain = select(1.0, 0.75, block) * (0.55 + 1.6 * glow);
            // (a building rising from a block: its outline comes as it
            // does; a sinking block's light goes as it sinks)
            let fade = select(1.0 - bk, in.form, block);
            c *= select(1.0, fade, block);
            edge_gain *= fade;
            if (unread) {
                // a folder not read yet: dashed and dim
                let s = (in.local.x * in.size.x + in.local.y * in.size.y + in.local.z * in.size.z) * 0.8;
                edge_gain *= 0.35 + 0.65 * step(0.5, fract(s));
                c *= 0.4;
            }
        }
        // a district's floor: almost black, its outline the street light
        case 2u: {
            // (from afar only its edges and the streets between far blocks
            // show: a faint glow, so the districts read as a lit board)
            let away = smoothstep(150.0, 900.0, length(in.world - g.eye.xyz));
            c = base * 0.02 + g.grid.rgb * 0.035 * away;
            // (a district opening: its outline comes as it does)
            edge_gain = 0.55 * (1.0 - glow * 0.6) * (1.0 + away) * in.form;
        }
        // an island: its ground and its rim
        case 3u: {
            c = vec3<f32>(0.004, 0.012, 0.006);
            if (is_top && hardware) {
                // the mainboard: traces between pads
                let q = in.local.xz * in.size.xz;
                let lane = floor(q / 2.5);
                let f = fract(q / 2.5);
                let w = fwidth(q.x) / 2.5;
                let along_x = step(hash21(lane.yy * 1.7 + 3.0), 0.55) * step(hash21(vec2<f32>(floor(q.x / 14.0), lane.y)), 0.6);
                let along_z = step(hash21(lane.xx * 2.3 + 9.0), 0.35) * step(hash21(vec2<f32>(lane.x, floor(q.y / 18.0))), 0.5);
                let tx = along_x * (1.0 - smoothstep(0.06, 0.06 + w * 1.5, abs(f.y - 0.5)));
                let tz = along_z * (1.0 - smoothstep(0.06, 0.06 + w * 1.5, abs(f.x - 0.5)));
                let pad = step(hash21(lane + 41.0), 0.06) * (1.0 - smoothstep(0.16, 0.2, length(f - 0.5)));
                let fine = 1.0 - smoothstep(0.15, 0.4, w);
                c += g.grid.rgb * (max(tx, tz) * 0.16 + pad * 0.3) * fine;
            } else if (is_top) {
                let q = (in.local.xz * in.size.xz) / 10.0;
                let w = fwidth(q);
                let grid_d = abs(fract(q - 0.5) - 0.5) / max(w, vec2<f32>(1e-4));
                let line = 1.0 - smoothstep(0.0, 1.5, min(grid_d.x, grid_d.y));
                // (thinned with distance, gone below half a pixel)
                let fine = 1.0 - smoothstep(0.15, 0.45, max(w.x, w.y));
                c += g.grid.rgb * line * 0.05 * fine;
                if (denied) {
                    // failed: amber hatching across the plot
                    let s = (in.local.x * in.size.x + in.local.z * in.size.z) / 9.0;
                    let sw = max(fwidth(s), 1e-4);
                    let stripe = smoothstep(0.5 - sw, 0.5 + sw, fract(s)) * (1.0 - smoothstep(0.8 - sw, 0.8 + sw, fract(s)));
                    let hfine = 1.0 - smoothstep(0.2, 0.5, sw);
                    c += vec3<f32>(0.5, 0.3, 0.04) * stripe * 0.09 * hfine + vec3<f32>(0.02, 0.012, 0.0);
                }
            }
            edge_gain = 1.4;
            if (unread) {
                // connecting: the outline breathes (half a second's swell,
                // well under three a second; still with reduced motion)
                edge_gain *= 0.7 + 0.6 * (0.5 + 0.5 * sin(t * 3.0 * g.grid.w));
            }
        }
        default: {}
    }
    var edge_color = mix(base, g.edge.rgb, 0.35) * g.edge.w;
    if (hardware) {
        edge_color = mix(edge_color, vec3<f32>(0.4, 1.0, 0.8), 0.3);
    }
    return Lit(c, edge_gain, edge_color, vec3<f32>(0.6, 1.9, 0.18));
}
// ------------------------------------------------- the designs' faces

// Lines of text on a face (`a`, `b`: across and up it in metres, `width`
// its width): rows `lh` high of glyph cells `cw` wide, each row a line of
// its own indent and length, as code is (now and then an empty one), in
// the rain's dot glyphs - one cell's glyph changes every few seconds
// (none with reduced motion). Too small to read, a row is its mean
// light, a soft band with a quarter of its light modulated - never
// stripes of high contrast; rows under sixteen pixels give way to the
// face's mean more the smaller they are, rows streaming past faster than
// the rule allows wholly, dots streaming past to their row's. 0..1.
fn text_lines(a: f32, b: f32, width: f32, seed: f32, lh: f32, cw: f32, ps: f32) -> f32 {
    // (the low detail: the lines' mean light alone - no rows dealt)
    if (low_detail()) {
        return 0.065;
    }
    let row = floor(b / lh);
    let fy = fract(b / lh);
    let indent = floor(hash21(vec2<f32>(row, seed * 91.0)) * 4.0) * 2.0 * cw;
    let len = (0.25 + 0.7 * hash21(vec2<f32>(row * 1.7, seed * 37.0 + 3.0))) * max(width - indent, 0.0);
    let blank = step(0.84, hash21(vec2<f32>(row + 5.0, seed * 13.0)));
    let x = a - indent;
    let on_line = step(0.0, x) * step(x, len) * (1.0 - blank);
    // (a glyph's dots light about a seventh of its cell: a row's mean;
    // about half a face's rows are lit that way)
    let band = 1.0 - smoothstep(0.3, 0.5, abs(fy - 0.5));
    let row_mean = on_line * 0.14 * (0.8 + 0.25 * band);
    let face_mean = 0.065;
    let glyph_px = cw / max(fwidth(a), 1e-5);
    let row_px = lh / max(fwidth(b), 1e-5);
    // (a row of a few pixels gives way to the face's mean: from 16 pixels
    // down to 4 its lines' light is spread over the face - rows a few
    // pixels high would be stripes; under 4, the mean alone)
    var v = mix(face_mean, row_mean, smoothstep(4.0, 16.0, row_px));
    if (!low_detail()) {
        let legible = smoothstep(5.0, 8.0, glyph_px) * smoothstep(7.0, 10.0, row_px) * (1.0 - flips(ps, glyph_px * 0.2));
        if (legible > 0.0) {
            let cell = floor(x / cw);
            let tick = floor(g.eye.w * 0.15 * g.grid.w + hash21(vec2<f32>(cell, row + seed)) * 7.0);
            let id = hash21(vec2<f32>(cell + row * 131.0, seed * 17.0 + tick * 3.1)) * 977.0;
            let dots = glyph(vec2<f32>(fract(x / cw) * 1.25 - 0.12, fy * 1.3 - 0.15), id);
            v = mix(v, dots * on_line, legible);
        }
    }
    // (rows streaming past faster than the rule allows: the face's mean)
    return mix(v, face_mean, flips(ps, row_px));
}

// The ground's own detail for every design (as Matrix draws it, in the
// design's grid colour): the mainboard's traces between pads on the
// machine's island, an amber hatching across a plot that failed.
fn board(in: BoxOut, k: f32) -> vec3<f32> {
    let q = in.local.xz * in.size.xz;
    let lane = floor(q / 2.5);
    let f = fract(q / 2.5);
    let w = fwidth(q.x) / 2.5;
    let along_x = step(hash21(lane.yy * 1.7 + 3.0), 0.55) * step(hash21(vec2<f32>(floor(q.x / 14.0), lane.y)), 0.6);
    let along_z = step(hash21(lane.xx * 2.3 + 9.0), 0.35) * step(hash21(vec2<f32>(lane.x, floor(q.y / 18.0))), 0.5);
    let tx = along_x * (1.0 - smoothstep(0.06, 0.06 + w * 1.5, abs(f.y - 0.5)));
    let tz = along_z * (1.0 - smoothstep(0.06, 0.06 + w * 1.5, abs(f.x - 0.5)));
    let pad = step(hash21(lane + 41.0), 0.06) * (1.0 - smoothstep(0.16, 0.2, length(f - 0.5)));
    let fine = 1.0 - smoothstep(0.15, 0.4, w);
    return g.grid.rgb * (max(tx, tz) * 0.16 + pad * 0.3) * fine * k;
}

fn hatching(in: BoxOut) -> vec3<f32> {
    let s = (in.local.x * in.size.x + in.local.z * in.size.z) / 9.0;
    let sw = max(fwidth(s), 1e-4);
    let stripe = smoothstep(0.5 - sw, 0.5 + sw, fract(s)) * (1.0 - smoothstep(0.8 - sw, 0.8 + sw, fract(s)));
    let hfine = 1.0 - smoothstep(0.2, 0.5, sw);
    return vec3<f32>(0.5, 0.3, 0.04) * stripe * 0.09 * hfine + vec3<f32>(0.02, 0.012, 0.0);
}

// An island's ground in a design: `ground` its colour, `grid` its lines'
// strength (every 10 m), the machine's board and a failed plot's hatching
// on top; its rim lit, breathing while it connects.
fn island_lit(in: BoxOut, f: Face, ground: vec3<f32>, grid: f32) -> Lit {
    var c = ground;
    if (f.is_top && f.hardware) {
        c += board(in, 1.0);
    } else if (f.is_top) {
        if (!low_detail()) {
            c += g.grid.rgb * sea_lines(in.world, 10.0) * grid;
        }
        if (f.denied) {
            c += hatching(in);
        }
    }
    var gain = 1.4;
    if (f.unread) {
        // connecting: the outline breathes (half a second's swell, well
        // under three a second; still with reduced motion)
        gain *= 0.7 + 0.6 * (0.5 + 0.5 * sin(f.t * 3.0 * g.grid.w));
    }
    return Lit(c, gain, vec3<f32>(0.0), vec3<f32>(0.0));
}

// A folder not read yet: its outline dashed, its face dim.
fn dashed(in: BoxOut) -> f32 {
    let s = (in.local.x * in.size.x + in.local.y * in.size.y + in.local.z * in.size.z) * 0.8;
    return 0.35 + 0.65 * step(0.5, fract(s));
}

// Datastream: towers of text. A building's walls and roof are dark blue
// glass carrying lines of glowing text in its type's colour (a far
// folder's block - a folder standing as one tower - the same, its rows
// denser); now and then a soft stream of light rises slowly up a few
// columns of text (a pass every half minute or so at any one place);
// the edges glow pale blue.
fn lit_datastream(in: BoxOut, f: Face) -> Lit {
    var edge_color = mix(f.base, g.edge.rgb, 0.45) * g.edge.w;
    if (f.hardware) {
        edge_color = mix(edge_color, g.edge.rgb, 0.3);
    }
    let crisp = vec3<f32>(0.6, 1.9, 0.18);
    let base = f.base;
    let glow = f.glow;
    switch f.shape {
        case 0u, 1u: {
            let block = f.shape == 1u;
            let bk = select(1.0 - in.form, 1.0, block);
            let lh = select(0.55, 0.42, block);
            let cw = lh * 0.62;
            let k = 0.9 * (0.3 + 0.6 * glow);
            var c = vec3<f32>(0.0);
            if (!f.is_top) {
                let side_x = abs(f.n.x) > 0.5;
                let across = select(in.local.x * in.size.x, in.local.z * in.size.z, side_x);
                let width = select(in.size.x, in.size.z, side_x);
                let h = in.local.y * in.size.y;
                // the glass lighter up high: the tower lit from within
                c = (base * 0.018 + g.sky_horizon.rgb * 0.9) * (0.6 + 0.8 * in.local.y);
                let text = text_lines(across, h, width, in.seed, lh, cw, f.ps);
                var stream = 0.0;
                if (!low_detail()) {
                    let sc = floor(across / (cw * 6.0));
                    let on = step(hash11(sc * 7.7 + in.seed * 5.0), 0.5);
                    let speed = 0.018 + 0.03 * hash11(sc * 1.3 + in.seed * 31.0);
                    let head = fract(f.t * speed * g.grid.w + hash11(sc + in.seed * 3.0)) * 1.4 - 0.2;
                    let d = (in.local.y - head) / 0.12;
                    stream = on * exp(-d * d) * (1.0 - f.mv);
                }
                c += base * text * k * (1.0 + 1.5 * stream);
            } else {
                let q = in.local.xz * in.size.xz;
                c = base * mix(0.02 + 0.03 * glow, 0.06 + 0.08 * glow, bk) + g.sky_horizon.rgb * 0.9;
                c += base * text_lines(q.x, q.y, in.size.x, in.seed + 0.5, lh, cw, f.ps) * 0.6 * k;
            }
            var gain = select(1.0, 0.75, block) * (0.5 + 1.4 * glow);
            // (a building rising from a block: its outline comes as it
            // does; a sinking block's light goes as it sinks)
            let fade = select(1.0 - bk, in.form, block);
            c *= select(1.0, fade, block);
            gain *= fade;
            if (f.unread) {
                gain *= dashed(in);
                c *= 0.4;
            }
            return Lit(c, gain, edge_color, crisp);
        }
        // a district's floor: deep blue, its outline the street's light
        case 2u: {
            let away = smoothstep(150.0, 900.0, length(in.world - g.eye.xyz));
            var c = base * 0.015 + g.sky_horizon.rgb * 0.6 + g.grid.rgb * 0.03 * away;
            if (f.is_top && !low_detail()) {
                c += g.grid.rgb * sea_lines(in.world, 10.0) * 0.025;
            }
            return Lit(c, 0.55 * (1.0 - glow * 0.6) * (1.0 + away) * in.form, edge_color, crisp);
        }
        case 3u: {
            var l = island_lit(in, f, g.sky_horizon.rgb * 0.5, 0.04);
            l.edge_color = edge_color;
            l.crisp = crisp;
            return l;
        }
        default: {}
    }
    return Lit(vec3<f32>(0.0), 1.0, edge_color, crisp);
}

// Lightgrid: dark matte blocks traced by crisp lines of light - the
// edges, a band under each wall's top, a rim inset on the roof - in the
// type's colour (cyan, orange, white), the horizon's haze in their sheen
// as they turn from the eye; the floors dark and glossy with the grid.
fn lit_lightgrid(in: BoxOut, f: Face) -> Lit {
    var edge_color = mix(f.base, g.edge.rgb, 0.2) * g.edge.w;
    if (f.hardware) {
        edge_color = mix(edge_color, g.edge.rgb, 0.3);
    }
    let crisp = vec3<f32>(0.45, 1.3, 0.1);
    let base = f.base;
    let glow = f.glow;
    let trace = mix(base, g.edge.rgb, 0.3);
    // (lines streaming past more often than the rule allows give way to
    // their mean - as the edges do)
    let keep = 1.0 - 0.85 * flips(f.ps, f.across_face);
    let v = normalize(g.eye.xyz - in.world);
    var sheen = 0.0;
    if (!low_detail()) {
        sheen = pow(1.0 - max(dot(v, f.n), 0.0), 4.0);
    }
    switch f.shape {
        case 0u, 1u: {
            let block = f.shape == 1u;
            let bk = select(1.0 - in.form, 1.0, block);
            var c = vec3<f32>(0.0026, 0.0032, 0.0045) + base * 0.006;
            if (!f.is_top) {
                let h = in.local.y * in.size.y;
                // (the floor's glow on the walls' feet, the haze in their
                // sheen)
                c += g.grid.rgb * 0.01 * exp(-h / 4.0) + horizon() * sheen * 2.0;
                if (!low_detail()) {
                    let ph = max(fwidth(h), 1e-5);
                    let band = 1.0 - smoothstep(0.5, 1.4, abs(h - in.size.y * 0.88) / ph);
                    // (only where the wall is tall enough on the screen to
                    // set the band apart from the top edge)
                    let tall = smoothstep(16.0, 36.0, in.size.y / ph);
                    c += trace * band * tall * keep * (0.5 + 0.9 * glow);
                }
            } else {
                c = vec3<f32>(0.002, 0.0025, 0.0035) + base * mix(0.008, 0.05 + 0.05 * glow, bk) + horizon() * sheen;
                if (!low_detail()) {
                    let q = in.local.xz * in.size.xz;
                    let dmin = min(min(q.x, in.size.x - q.x), min(q.y, in.size.z - q.y));
                    let inset = 0.15 * min(in.size.x, in.size.z);
                    let rim = 1.0 - smoothstep(0.5, 1.4, abs(dmin - inset) / max(fwidth(dmin), 1e-5));
                    let show = smoothstep(16.0, 40.0, f.across_face);
                    c += trace * rim * show * keep * (0.4 + 0.8 * glow);
                }
            }
            var gain = select(1.0, 0.8, block) * (0.9 + 1.2 * glow);
            let fade = select(1.0 - bk, in.form, block);
            c *= select(1.0, fade, block);
            gain *= fade;
            if (f.unread) {
                gain *= dashed(in);
                c *= 0.4;
            }
            return Lit(c, gain, edge_color, crisp);
        }
        // a district's floor: dark and glossy, the grid in it, its outline
        // the street's light
        case 2u: {
            let away = smoothstep(150.0, 900.0, length(in.world - g.eye.xyz));
            var c = vec3<f32>(0.0018, 0.0024, 0.0032) + base * 0.008 + g.grid.rgb * 0.03 * away;
            if (f.is_top && !low_detail()) {
                c += horizon() * sheen * 1.5 + g.grid.rgb * sea_lines(in.world, 10.0) * 0.06;
            }
            return Lit(c, 0.7 * (1.0 - glow * 0.5) * (1.0 + away) * in.form, edge_color, crisp);
        }
        case 3u: {
            var l = island_lit(in, f, vec3<f32>(0.0015, 0.002, 0.003) + horizon() * sheen, 0.08);
            l.edge_color = edge_color;
            l.crisp = crisp;
            return l;
        }
        default: {}
    }
    return Lit(vec3<f32>(0.0), 1.0, edge_color, crisp);
}
