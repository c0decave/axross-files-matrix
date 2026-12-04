// What VR lays over the city in each eye, into the eye's overlay (src/
// render/xr.rs: laid over the scene before the eyes' guard measures - no
// compositor layers): the world's panels (egui's drawing, a texture on a
// quad), the pointer's ray, the teleport's ring, and the comfort layer -
// the tunnel vignette and the blink, at the head's angles (the same in both
// eyes). Premultiplied, sRGB-encoded, as egui's drawing in the window.

struct Draw {
    // the quad's corners in the eye's clip space: top left, top right,
    // bottom left, bottom right
    corners: array<vec4<f32>, 4>,
    // premultiplied by its own alpha below
    tint: vec4<f32>,
    // x: 0 the panel's texture, 1 solid, 2 a ring, 3 the comfort layer;
    // y: the panel's cross-fade (1: the new only); z: the vignette (0..1);
    // w: the blink's dim (0..0.2)
    mode: vec4<f32>,
    // the eye's tangents (left, right, up, down) and its turn in the head
    tan: vec4<f32>,
    q: vec4<f32>,
};

@group(0) @binding(0) var<uniform> d: Draw;
@group(1) @binding(0) var now_tex: texture_2d<f32>;
@group(1) @binding(1) var old_tex: texture_2d<f32>;
@group(1) @binding(2) var samp: sampler;

struct Out {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs(@builtin(vertex_index) i: u32) -> Out {
    // two triangles: 0 1 2, 2 1 3
    var idx = array<u32, 6>(0u, 1u, 2u, 2u, 1u, 3u);
    var uvs = array<vec2<f32>, 4>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 1.0),
    );
    let k = idx[i];
    var o: Out;
    o.pos = d.corners[k];
    o.uv = uvs[k];
    return o;
}

// a direction of the eye turned into the head's frame (q * v)
fn to_head(v: vec3<f32>) -> vec3<f32> {
    let q = d.q.xyz;
    let t = 2.0 * cross(q, v);
    return v + d.q.w * t + cross(q, t);
}

// The panel's texture over a pixel's footprint: where the panel is drawn
// smaller than its texture (a low-resolution eye, the low detail, a panel
// far off), one tap would pick a texel of a letter or a swatch here and
// another there as the head moves by a millimetre - text shimmering pixel
// by pixel, finer than the guard's degree cells (the meter found it:
// tests/vr_gpu.rs). So as many taps as texels the pixel covers each way
// (at most 16), averaged; one where the panel is at its own size or larger.
fn footprint(t: texture_2d<f32>, uv: vec2<f32>, ddx: vec2<f32>, ddy: vec2<f32>) -> vec4<f32> {
    let size = vec2<f32>(textureDimensions(t));
    let n = clamp(ceil(max(length(ddx * size), length(ddy * size))), 1.0, 16.0);
    let k = i32(n);
    var acc = vec4<f32>(0.0);
    for (var j = 0; j < k; j++) {
        for (var i = 0; i < k; i++) {
            let o = (vec2<f32>(f32(i), f32(j)) + 0.5) / n - 0.5;
            acc += textureSampleLevel(t, samp, uv + o.x * ddx + o.y * ddy, 0.0);
        }
    }
    return acc / (n * n);
}

@fragment
fn fs(in: Out) -> @location(0) vec4<f32> {
    let mode = i32(d.mode.x + 0.5);
    let a = d.tint.a;
    // (the footprint's derivatives where control flow is uniform)
    let ddx = dpdx(in.uv);
    let ddy = dpdy(in.uv);
    if (mode == 0) {
        let now = footprint(now_tex, in.uv, ddx, ddy);
        let old = footprint(old_tex, in.uv, ddx, ddy);
        let c = mix(old, now, clamp(d.mode.y, 0.0, 1.0));
        return c * a;
    } else if (mode == 1) {
        return vec4<f32>(d.tint.rgb * a, a);
    } else if (mode == 2) {
        let r = length(in.uv * 2.0 - 1.0);
        let ring = smoothstep(0.62, 0.7, r) * (1.0 - smoothstep(0.9, 1.0, r));
        let k = ring * a;
        return vec4<f32>(d.tint.rgb * k, k);
    }
    // the comfort layer: black over the city by the head's angle from its
    // axis (the tunnel narrows as the vignette grows), and the blink's dim
    // over all of it - never black
    let tx = mix(d.tan.x, d.tan.y, in.uv.x);
    let ty = mix(d.tan.z, d.tan.w, in.uv.y);
    let dir = to_head(normalize(vec3<f32>(tx, ty, -1.0)));
    let angle = degrees(acos(clamp(-dir.z, -1.0, 1.0)));
    let v = clamp(d.mode.z, 0.0, 1.0);
    let inner = mix(70.0, 24.0, v);
    let tunnel = smoothstep(inner, inner + 18.0, angle) * 0.92 * smoothstep(0.0, 0.15, v);
    let dim = 1.0 - (1.0 - tunnel) * (1.0 - clamp(d.mode.w, 0.0, 0.3));
    return vec4<f32>(0.0, 0.0, 0.0, dim);
}
