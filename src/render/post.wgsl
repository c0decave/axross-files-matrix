// After the city: the bloom (a bright pass, a chain of downsamples, the
// way back up added), the picture (tone, scanlines, vignette, the warp's
// streaks, the flash guard's veil), its slow average for the veil, the
// coarse luminance grid the flash guard reads, and the copy into egui's
// frame.

struct Globals {
    view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    eye: vec4<f32>,
    fog: vec4<f32>,
    sky_top: vec4<f32>,
    sky_horizon: vec4<f32>,  // w: scanlines
    rain: vec4<f32>,         // w: bloom
    edge: vec4<f32>,
    grid: vec4<f32>,
    highlight: vec4<f32>,    // w: warp 0..1
    hover_min: vec4<f32>,
    hover_max: vec4<f32>,
    sel_min: vec4<f32>,
    sel_max: vec4<f32>,
    viewport: vec4<f32>,
    params: vec4<f32>,       // x: write linear, y: exposure, z: veil on, w: history weight
    debug: vec4<f32>,       // x: the tests' flashing signal
    look: vec4<f32>,
    lens: vec4<f32>,
    flow: vec4<f32>,        // xyz: the eye's velocity (m/s), w: how fast the view turns (rad/s)
    overlay: vec4<f32>,     // x: egui's drawing laid over (1), y: its cross-fade from the last (1: the new only), zw: the frame's size (pixels)
    frame: vec4<f32>,       // the city's corner and size in the frame (shares of it)
    fade: vec4<f32>,        // x: how far the cross-fade under way was when a new one began, y: this frame's share of the city as shown
    design: vec4<f32>,      // x: the design changed from, y: the design shown, z: how far the change is, w: low detail (1)
};

@group(0) @binding(0) var<uniform> g: Globals;
@group(1) @binding(0) var t0: texture_2d<f32>;
@group(1) @binding(1) var t1: texture_2d<f32>;
@group(1) @binding(2) var t2: texture_2d<f32>;
@group(1) @binding(3) var t3: texture_2d<f32>;
@group(1) @binding(4) var s: sampler;
// what egui draws over the city (the names, the viewer's panel), and what
// it was when a cross-fade began: premultiplied, sRGB-encoded
@group(1) @binding(5) var t5: texture_2d<f32>;
@group(1) @binding(6) var t6: texture_2d<f32>;
// the frame as shown the frame before (the frame pass reads it)
@group(1) @binding(7) var t7: texture_2d<f32>;

struct FullOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_full(@builtin(vertex_index) i: u32) -> FullOut {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    var o: FullOut;
    o.uv = vec2<f32>(uv.x, 1.0 - uv.y);
    o.pos = vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0);
    return o;
}

fn texel(t: texture_2d<f32>) -> vec2<f32> {
    return 1.0 / vec2<f32>(textureDimensions(t));
}

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

// the bright parts, at half size (a soft knee)
@fragment
fn fs_bright(in: FullOut) -> @location(0) vec4<f32> {
    let d = texel(t0);
    var c = textureSample(t0, s, in.uv + d * vec2<f32>(-0.5, -0.5)).rgb;
    c += textureSample(t0, s, in.uv + d * vec2<f32>(0.5, -0.5)).rgb;
    c += textureSample(t0, s, in.uv + d * vec2<f32>(-0.5, 0.5)).rgb;
    c += textureSample(t0, s, in.uv + d * vec2<f32>(0.5, 0.5)).rgb;
    c *= 0.25;
    let l = luma(c);
    let knee = 0.15;
    let threshold = 0.3;
    let soft = clamp(l - threshold + knee, 0.0, 2.0 * knee);
    let w = max(soft * soft / (4.0 * knee + 1e-5), l - threshold) / max(l, 1e-5);
    // (a tiny, very bright point gives a small glow, never a blob: what
    // the bloom takes of a pixel is bounded)
    let b = min(max(c * w, vec3<f32>(0.0)), vec3<f32>(40.0));
    return vec4<f32>(b / (1.0 + luma(b) * 0.8), 1.0);
}

// half size again (13 taps, as a box of boxes)
@fragment
fn fs_down(in: FullOut) -> @location(0) vec4<f32> {
    let d = texel(t0);
    let a = textureSample(t0, s, in.uv + d * vec2<f32>(-1.0, -1.0)).rgb;
    let b = textureSample(t0, s, in.uv + d * vec2<f32>(1.0, -1.0)).rgb;
    let c = textureSample(t0, s, in.uv + d * vec2<f32>(-1.0, 1.0)).rgb;
    let e = textureSample(t0, s, in.uv + d * vec2<f32>(1.0, 1.0)).rgb;
    let m = textureSample(t0, s, in.uv).rgb;
    let f = textureSample(t0, s, in.uv + d * vec2<f32>(-2.0, 0.0)).rgb;
    let h = textureSample(t0, s, in.uv + d * vec2<f32>(2.0, 0.0)).rgb;
    let i = textureSample(t0, s, in.uv + d * vec2<f32>(0.0, -2.0)).rgb;
    let j = textureSample(t0, s, in.uv + d * vec2<f32>(0.0, 2.0)).rgb;
    let r = (a + b + c + e) * 0.125 + m * 0.25 + (f + h + i + j) * 0.0625;
    return vec4<f32>(r, 1.0);
}

// up again (a tent), added to the larger level
@fragment
fn fs_up(in: FullOut) -> @location(0) vec4<f32> {
    let d = texel(t0) * 1.0;
    var c = textureSample(t0, s, in.uv).rgb * 4.0;
    c += textureSample(t0, s, in.uv + d * vec2<f32>(-1.0, 0.0)).rgb * 2.0;
    c += textureSample(t0, s, in.uv + d * vec2<f32>(1.0, 0.0)).rgb * 2.0;
    c += textureSample(t0, s, in.uv + d * vec2<f32>(0.0, -1.0)).rgb * 2.0;
    c += textureSample(t0, s, in.uv + d * vec2<f32>(0.0, 1.0)).rgb * 2.0;
    c += textureSample(t0, s, in.uv + d * vec2<f32>(-1.0, -1.0)).rgb;
    c += textureSample(t0, s, in.uv + d * vec2<f32>(1.0, -1.0)).rgb;
    c += textureSample(t0, s, in.uv + d * vec2<f32>(-1.0, 1.0)).rgb;
    c += textureSample(t0, s, in.uv + d * vec2<f32>(1.0, 1.0)).rgb;
    // (each level up weighs a little less: a glow round the lights, not a
    // haze over the whole sky)
    return vec4<f32>(c / 16.0 * 0.6, 1.0);
}

fn to_srgb(c: vec3<f32>) -> vec3<f32> {
    let lo = c * 12.92;
    let hi = 1.055 * pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(hi, lo, c <= vec3<f32>(0.0031308));
}

fn from_srgb(c: vec3<f32>) -> vec3<f32> {
    let lo = c / 12.92;
    let hi = pow((c + 0.055) / 1.055, vec3<f32>(2.4));
    return select(hi, lo, c <= vec3<f32>(0.04045));
}

// the veil between its cells (bilinear: no blocks at its edge)
fn veil_at(uv: vec2<f32>) -> f32 {
    let dims = vec2<i32>(textureDimensions(t3));
    let p = uv * vec2<f32>(dims) - 0.5;
    let i = vec2<i32>(floor(p));
    let f = p - floor(p);
    let hi = dims - vec2<i32>(1, 1);
    let a = textureLoad(t3, clamp(i, vec2<i32>(0, 0), hi), 0).r;
    let b = textureLoad(t3, clamp(i + vec2<i32>(1, 0), vec2<i32>(0, 0), hi), 0).r;
    let c = textureLoad(t3, clamp(i + vec2<i32>(0, 1), vec2<i32>(0, 0), hi), 0).r;
    let d = textureLoad(t3, clamp(i + vec2<i32>(1, 1), vec2<i32>(0, 0), hi), 0).r;
    return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

// the picture as the city makes it at `uv` of the city's own picture:
// the scene and its bloom, toned, sRGB-encoded (and the tests' signal)
fn city_at(uv: vec2<f32>) -> vec3<f32> {
    let c = textureSampleLevel(t0, s, uv, 0.0).rgb + textureSampleLevel(t1, s, uv, 0.0).rgb * g.rain.w;
    let o = to_srgb(1.0 - exp(-c * g.params.y));
    return test_picture(o, uv);
}

// a place of the frame (the whole window) in the city's picture
fn to_city(uv: vec2<f32>) -> vec2<f32> {
    return (uv - g.frame.xy) / max(g.frame.zw, vec2<f32>(1e-6));
}

fn in_city(cuv: vec2<f32>) -> bool {
    return all(cuv >= vec2<f32>(0.0)) && all(cuv <= vec2<f32>(1.0));
}

// egui's drawing over the city at `uv` (premultiplied; none: 0)
fn over_at(uv: vec2<f32>) -> vec4<f32> {
    if (g.overlay.x < 0.5) {
        return vec4<f32>(0.0);
    }
    let now = textureSampleLevel(t5, s, uv, 0.0);
    let fade = g.overlay.y;
    if (fade >= 0.999) {
        return now;
    }
    // (a jump of the viewer's content: the new faded in over the old)
    return mix(textureSampleLevel(t6, s, uv, 0.0), now, fade);
}


// The tests' flashing pictures (debug.x the signal 0..1, .y which, .z and
// .w its sizes; all 0 in use): for the guard's tests.
fn test_picture(o: vec3<f32>, uv: vec2<f32>) -> vec3<f32> {
    let which = i32(g.debug.y + 0.5);
    let a = g.debug.z;
    let b = g.debug.w;
    var k = g.debug.x;
    var col = vec3<f32>(0.85, 0.9, 0.85);
    if (which == 1 || which == 4) {
        // a square [b, b + a] of the picture each way (4: in red)
        let inside = uv.x >= b && uv.x < b + a && uv.y >= b && uv.y < b + a;
        k = select(0.0, g.debug.x, inside);
        if (which == 4) {
            col = vec3<f32>(1.0, 0.0, 0.0);
        }
    } else if (which == 2) {
        // a checkerboard of `a` checks across (square checks), reversing
        let aspect = g.viewport.y * g.viewport.z;
        let cx = i32(floor(uv.x * a));
        let cy = i32(floor(uv.y * a * aspect));
        k = select(1.0 - g.debug.x, g.debug.x, ((cx + cy) & 1) == 0);
    } else if (which == 3) {
        col = vec3<f32>(1.0, 0.0, 0.0);
    } else if (which == 5) {
        // two halves in turn: left of `b` and right of it, in a band `a` high
        if (abs(uv.y - 0.5) < a * 0.5) {
            k = select(1.0 - g.debug.x, g.debug.x, uv.x < b);
        } else {
            k = 0.0;
        }
    } else if (which == 6) {
        // the whole picture, at strength `a` (what is behind still shows)
        k = g.debug.x * a;
    }
    return mix(o, col, k);
}

// the cross-fade under way as shown (a new one begins from it)
@fragment
fn fs_overlay_mix(in: FullOut) -> @location(0) vec4<f32> {
    let now = textureSampleLevel(t5, s, in.uv, 0.0);
    return mix(textureSampleLevel(t6, s, in.uv, 0.0), now, g.fade.x);
}

// the picture shown: the warp, scanlines, vignette, the veil; sRGB out
// The frame as shown, before the veil: the city (the warp's streaks, the
// motion's blend with the slow average) and egui's drawing over it - as a
// 60 Hz display shows it, at any refresh rate: blended with the frame shown
// before (t7) by this frame's share of a sixtieth of a second (all of it at
// 60 Hz): fine detail swept past by a zoom, text scrolled, flicker per
// pixel no faster than a 60 Hz display can show (review 9: the wheel at
// 240 Hz read C 11, unveiled). Alpha: what of it is not the city (egui's
// drawing over it, and all beside it) - no scanlines, no vignette there.
@fragment
fn fs_frame(in: FullOut) -> @location(0) vec4<f32> {
    let warp = g.highlight.w;
    var o = vec3<f32>(0.0);
    let cuv = to_city(in.uv);
    let inside = in_city(cuv);
    if (inside && warp > 0.001) {
        // streaks towards the city's middle
        let center = vec2<f32>(0.5, 0.5);
        for (var k = 0; k < 8; k++) {
            let f = f32(k) / 7.0;
            o += city_at(center + (cuv - center) * (1.0 - warp * 0.12 * f));
        }
        o /= 8.0;
    } else if (inside) {
        o = city_at(cuv);
    }
    // a fast turn or flight: the picture a little towards its slow average
    // (the large shapes sweeping across it change each pixel less sharply;
    // not where egui's drawing was lately - no ghost of a panel moved)
    let mb = g.lens.z;
    if (mb > 0.001) {
        let slow = textureSampleLevel(t2, s, in.uv, 0.0);
        o = mix(o, slow.rgb, mb * (1.0 - slow.a));
    }
    // egui's drawing laid over: the veil, the guard's measure and the slow
    // average take it as part of the picture
    let ov = over_at(in.uv);
    o = o * (1.0 - ov.a) + ov.rgb;
    let not_city = select(1.0, ov.a, inside);
    let last = textureSampleLevel(t7, s, in.uv, 0.0);
    return mix(last, vec4<f32>(o, not_city), g.fade.y);
}

// the picture shown: the frame as shown (t0), the veil, scanlines and the
// vignette on the city; sRGB out
@fragment
fn fs_final(in: FullOut) -> @location(0) vec4<f32> {
    let shown = textureSampleLevel(t0, s, in.uv, 0.0);
    var o = shown.rgb;
    let cuv = to_city(in.uv);
    // the flash guard's veil: towards the picture's own slow average
    // (a third of a second: what flickers is held still), dimmed by at
    // most 40 % - never black: the city stays in sight where it is calmed
    if (g.params.z > 0.5) {
        let v = clamp(veil_at(in.uv), 0.0, 0.95);
        let slow = textureSampleLevel(t2, s, in.uv, 0.0).rgb;
        let ground = slow * mix(1.0, 0.6, v);
        o = mix(o, ground, v);
    }
    // scanlines: every third pixel row a little darker, never flickering
    let row = in.pos.y;
    let line = 0.5 - 0.5 * cos(row * 6.2831853 / 3.0);
    let city = 1.0 - shown.a;
    o *= 1.0 - g.sky_horizon.w * line * city;
    // vignette
    let q = cuv * 2.0 - 1.0;
    o *= mix(1.0, smoothstep(1.6, 0.35, length(q)), 0.4 * city);
    o = clamp(o, vec3<f32>(0.0), vec3<f32>(1.0));
    // (straight into the window's frame: linear where it wants linear)
    if (g.params.x > 0.5) {
        return vec4<f32>(from_srgb(o), 1.0);
    }
    return vec4<f32>(o, 1.0);
}

// the slow average of the picture (the veil's ground, the motion's
// blend), at half the size: t2 the average so far, t0 the frame as shown
@fragment
fn fs_history(in: FullOut) -> @location(0) vec4<f32> {
    let before = textureSample(t2, s, in.uv);
    let prev = before.rgb;
    let frame = textureSample(t0, s, in.uv);
    var now = frame.rgb;
    // (of the picture as shown: where the veil lies, veiled - the average
    // follows what is seen, and a flash under the veil settles in it)
    if (g.params.z > 0.5) {
        let v = clamp(veil_at(in.uv), 0.0, 0.95);
        now = mix(now, prev * mix(1.0, 0.6, v), v);
    }
    // (alpha: where egui's drawing has been lately - the motion's blend
    // leaves it out)
    let cover = frame.a;
    return vec4<f32>(mix(prev, now, g.params.w), mix(before.a, cover, g.params.w));
}

// a cell's mean relative luminance and saturated red (WCAG), over its
// area - 16 x 16 taps, an area's mean: a thin lit line moving a pixel
// changes it by little, as it changes what an eye sees by little (a few
// point taps would swing with every edge that crosses one) - of the
// picture as shown, egui's drawing over the city with it (the viewer's
// panel, the names), before the veil: the guard keeps seeing the danger
// it veils
const LUMA_TAPS: i32 = 16;

@fragment
fn fs_luma(in: FullOut) -> @location(0) vec4<f32> {
    // (the grid's size: cells of 16 pixels, as crate::flash::grid_for)
    // (of the whole frame)
    let cells = clamp(ceil(g.overlay.zw / 16.0), vec2<f32>(24.0, 14.0), vec2<f32>(160.0, 100.0));
    let base = floor(in.pos.xy) / cells;
    let n = f32(LUMA_TAPS);
    var l = 0.0;
    var top = 0.0;
    var red = 0.0;
    var cover = 0.0;
    for (var y = 0; y < LUMA_TAPS; y++) {
        for (var x = 0; x < LUMA_TAPS; x++) {
            let uv = base + (vec2<f32>(f32(x), f32(y)) + 0.5) / (n * cells);
            // the frame before the 60 Hz blend - what a 60 Hz display shows:
            // the frame as shown is the last one shown (t7) moved this
            // frame's share of the way to it, undone here exactly; the
            // guard takes one such frame a sixtieth of a second (flash.rs)
            // and sees at any refresh rate what it sees at 60 Hz (review
            // 10: measured blended, a step reached it over several frames
            // above 60 Hz and a strobe in flight flashed unveiled)
            let now = textureSampleLevel(t0, s, uv, 0.0);
            let last = textureSampleLevel(t7, s, uv, 0.0);
            let share = max(g.fade.y, 0.05);
            let shown = clamp(last + (now - last) / share, vec4<f32>(0.0), vec4<f32>(1.0));
            let c = from_srgb(shown.rgb);
            let v = luma(c);
            l += v;
            if (y < LUMA_TAPS / 2) {
                top += v;
            }
            cover += shown.a;
            let sum = c.r + c.g + c.b;
            if (sum > 0.0 && c.r / sum >= 0.8) {
                red += 320.0 * max(0.0, c.r - c.g - c.b);
            }
        }
    }
    // (8 bits each: the red value over its largest, 320; the cell's top
    // half where egui's drawing covers most of it - lines of text a cell
    // apart - else its mean, so the city's cells count as they always did
    // (the bottom half: twice the mean less the top); whether it covers)
    let taps = n * n;
    let mean = l / taps;
    var half = mean;
    var covered = 0.0;
    if (cover / taps > 0.5) {
        half = top / (taps * 0.5);
        covered = 1.0;
    }
    return vec4<f32>(mean, red / taps / 320.0, half, covered);
}
