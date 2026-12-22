// Compósito do backdrop borrado: amostra a textura já borrada,
// satura, mistura a tint e recorta cantos arredondados (SDF) na
// profundidade do passo da cena.

struct CompParams {
    rect: vec4<f32>,
    window_size: vec2<f32>,
    radii: vec4<f32>,
    tint: vec4<f32>,
    tint_amount: f32,
    saturation: f32,
    depth: f32,
    premultiplied: f32,
}

@group(0) @binding(0) var<uniform> comp: CompParams;
@group(1) @binding(0) var src: texture_2d<f32>;
@group(1) @binding(1) var samp: sampler;

@vertex
fn vs_comp(@builtin(vertex_index) ix: u32) -> @builtin(position) vec4<f32> {
    var p = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    return vec4<f32>(p[ix], comp.depth, 1.0);
}

fn pick_radius(p: vec2<f32>, center: vec2<f32>, radii: vec4<f32>) -> f32 {
    if (p.x < center.x) {
        if (p.y < center.y) {
            return radii.x;
        }
        return radii.w;
    }
    if (p.y < center.y) {
        return radii.y;
    }
    return radii.z;
}

struct FragOut {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

@fragment
fn fs_composite(@builtin(position) frag: vec4<f32>) -> FragOut {
    let p = frag.xy;
    let center = comp.rect.xy + comp.rect.zw * 0.5;
    let half = comp.rect.zw * 0.5;
    let r = pick_radius(p, center, comp.radii);
    let q = abs(p - center) - (half - vec2<f32>(r, r));
    let sdf = length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
    let coverage = 1.0 - smoothstep(-1.0, 1.0, sdf);
    if (coverage <= 0.0) {
        return FragOut(vec4<f32>(0.0), comp.depth);
    }
    var col = textureSample(src, samp, p / comp.window_size).rgb;
    let luma = dot(col, vec3<f32>(0.2126, 0.7152, 0.0722));
    col = mix(vec3<f32>(luma), col, comp.saturation);
    col = mix(col, comp.tint.rgb, comp.tint_amount);
    let a = coverage * mix(1.0, comp.tint.a, comp.tint_amount);
    if (comp.premultiplied > 0.5) {
        return FragOut(vec4<f32>(col * a, a), comp.depth);
    }
    return FragOut(vec4<f32>(col, a), comp.depth);
}
