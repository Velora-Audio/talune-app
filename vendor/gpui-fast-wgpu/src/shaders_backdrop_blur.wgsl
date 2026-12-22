// Passe de blur do backdrop: downsample em caixa 8x e gaussiano
// separável em baixa resolução (dois passes, um por eixo).

struct BlurParams {
    dir: vec2<f32>,
    texel: vec2<f32>,
    sigma: f32,
    pad0: f32,
    dst_size: vec2<f32>,
    pad1: f32,
}

@group(0) @binding(0) var<uniform> params: BlurParams;
@group(1) @binding(0) var src: texture_2d<f32>;
@group(1) @binding(1) var samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vs_tri(@builtin(vertex_index) ix: u32) -> VsOut {
    var p = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    var out: VsOut;
    out.pos = vec4<f32>(p[ix], 0.0, 1.0);
    out.uv = p[ix] * 0.5 + 0.5;
    return out;
}

@fragment
fn fs_down(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let src_dim = vec2<f32>(textureDimensions(src));
    let ratio = src_dim / params.dst_size;
    var acc = vec3<f32>(0.0);
    var aacc = 0.0;
    for (var j = 0u; j < 8u; j++) {
        for (var i = 0u; i < 8u; i++) {
            let sp = frag.xy * ratio + vec2<f32>(f32(i) + 0.5, f32(j) + 0.5);
            let c = textureSample(src, samp, sp / src_dim);
            acc += c.rgb;
            aacc += c.a;
        }
    }
    return vec4<f32>(acc / 64.0, aacc / 64.0);
}

@fragment
fn fs_blur(@builtin(position) frag: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = frag.xy * params.texel;
    let sigma = max(params.sigma, 0.001);
    var acc = vec3<f32>(0.0);
    var aacc = 0.0;
    var wsum = 0.0;
    for (var k = -6; k <= 6; k++) {
        let fk = f32(k);
        let w = exp(-(fk * fk) / (2.0 * sigma * sigma));
        let c = textureSample(src, samp, uv + params.dir * params.texel * fk);
        acc += c.rgb * w;
        aacc += c.a * w;
        wsum += w;
    }
    return vec4<f32>(acc / wsum, aacc / wsum);
}
