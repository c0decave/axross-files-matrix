// The eyes' guard's measure (src/vr/measure.rs, src/vr/guard.rs's
// `measure` is its reference): each cell of the head's angular grid - a
// degree each way - taken from one eye's picture as shown (before the
// veil), TAPS x TAPS taps evenly in its angles, each to its place in the
// eye's picture: the cell's mean relative luminance, saturated-red value,
// top and bottom halves, and the share of it the eye sees.

struct Params {
    // ax0, ay0 (radians: the grid's left and top edges), cell (radians), taps
    grid: vec4<f32>,
    // the eye's tangents: left, right, up, down
    tan: vec4<f32>,
    // the eye's turn in the head (a quaternion x, y, z, w)
    q: vec4<f32>,
    // w, h (cells), the first cell of this eye's measures, 0
    dims: vec4<u32>,
};

@group(0) @binding(0) var<uniform> p: Params;
@group(0) @binding(1) var shown: texture_2d<f32>;
// per cell two: (lum, red, top, bottom), (seen, 0, 0, 0)
@group(0) @binding(2) var<storage, read_write> out: array<vec4<f32>>;

fn from_srgb(c: vec3<f32>) -> vec3<f32> {
    let lo = c / 12.92;
    let hi = pow((max(c, vec3<f32>(0.0)) + 0.055) / 1.055, vec3<f32>(2.4));
    return select(hi, lo, c <= vec3<f32>(0.04045));
}

// a direction of the head turned into the eye's frame (q^-1 * d)
fn to_eye(d: vec3<f32>) -> vec3<f32> {
    let q = vec3<f32>(-p.q.x, -p.q.y, -p.q.z);
    let t = 2.0 * cross(q, d);
    return d + p.q.w * t + cross(q, t);
}

@compute @workgroup_size(8, 8, 1)
fn measure(@builtin(global_invocation_id) id: vec3<u32>) {
    let w = p.dims.x;
    let h = p.dims.y;
    if (id.x >= w || id.y >= h) {
        return;
    }
    let taps = max(u32(p.grid.w), 2u);
    let size = textureDimensions(shown);
    let fsize = vec2<f32>(size);
    var l = 0.0;
    var red = 0.0;
    var top = 0.0;
    var bottom = 0.0;
    var seen = 0u;
    var seen_top = 0u;
    var seen_bottom = 0u;
    for (var ty = 0u; ty < taps; ty++) {
        for (var tx = 0u; tx < taps; tx++) {
            let cx = f32(id.x) + (f32(tx) + 0.5) / f32(taps);
            let cy = f32(id.y) + (f32(ty) + 0.5) / f32(taps);
            let ax = p.grid.x + cx * p.grid.z;
            let ay = p.grid.y - cy * p.grid.z;
            let dh = vec3<f32>(cos(ay) * sin(ax), sin(ay), -cos(ay) * cos(ax));
            let d = to_eye(dh);
            if (d.z >= -1e-6) {
                continue;
            }
            let tx_ = d.x / -d.z;
            let ty_ = d.y / -d.z;
            let u = (tx_ - p.tan.x) / (p.tan.y - p.tan.x);
            let v = (p.tan.z - ty_) / (p.tan.z - p.tan.w);
            if (u < 0.0 || u > 1.0 || v < 0.0 || v > 1.0) {
                continue;
            }
            let px = clamp(vec2<i32>(vec2<f32>(u, v) * fsize), vec2<i32>(0), vec2<i32>(size) - vec2<i32>(1));
            let c = from_srgb(clamp(textureLoad(shown, px, 0).rgb, vec3<f32>(0.0), vec3<f32>(1.0)));
            let lum = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
            l += lum;
            let s = c.r + c.g + c.b;
            if (s > 0.0 && c.r / s >= 0.8) {
                red += 320.0 * max(0.0, c.r - c.g - c.b);
            }
            seen++;
            if (ty < taps / 2u) {
                top += lum;
                seen_top++;
            } else {
                bottom += lum;
                seen_bottom++;
            }
        }
    }
    let i = (p.dims.z + id.y * w + id.x) * 2u;
    if (seen == 0u) {
        out[i] = vec4<f32>(0.0);
        out[i + 1u] = vec4<f32>(0.0);
        return;
    }
    let n = f32(seen);
    let mean = l / n;
    let t = select(mean, top / f32(seen_top), seen_top > 0u);
    let b = select(mean, bottom / f32(seen_bottom), seen_bottom > 0u);
    out[i] = vec4<f32>(mean, red / n, t, b);
    out[i + 1u] = vec4<f32>(n / f32(taps * taps), 0.0, 0.0, 0.0);
}
