// Fullscreen PS2 / early-CRT retro stack: pixelate, dither, band, chroma, scan, vignette.

#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;

struct Ps2PostSettings {
    intensity: f32,
    pixel_scale: f32,
    color_steps: f32,
    aberration: f32,
    scanline: f32,
    vignette: f32,
    dither: f32,
    grain: f32,
    time: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
}

@group(0) @binding(2) var<uniform> settings: Ps2PostSettings;

fn bayer4(pos: vec2<f32>) -> f32 {
    var m = mat4x4<f32>(
        vec4<f32>(0.0, 8.0, 2.0, 10.0),
        vec4<f32>(12.0, 4.0, 14.0, 6.0),
        vec4<f32>(3.0, 11.0, 1.0, 9.0),
        vec4<f32>(15.0, 7.0, 13.0, 5.0),
    );
    let x = i32(pos.x) & 3;
    let y = i32(pos.y) & 3;
    return m[y][x] / 16.0 - 0.5;
}

fn hash21(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

fn soft_sample(uv: vec2<f32>) -> vec3<f32> {
    // Mild bilinear smear — PS2-ish texture filtering.
    let dims = vec2<f32>(textureDimensions(screen_texture));
    let texel = 1.0 / dims;
    let a = textureSample(screen_texture, texture_sampler, uv).rgb;
    let b = textureSample(screen_texture, texture_sampler, uv + vec2<f32>(texel.x, 0.0)).rgb;
    let c = textureSample(screen_texture, texture_sampler, uv + vec2<f32>(0.0, texel.y)).rgb;
    let d = textureSample(screen_texture, texture_sampler, uv + texel).rgb;
    return (a + b + c + d) * 0.25;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let strength = clamp(settings.intensity, 0.0, 1.5);
    let dims = vec2<f32>(textureDimensions(screen_texture));

    // Barrel warp — cheap CRT / PS2 lens.
    var uv = in.uv;
    let centered = uv * 2.0 - 1.0;
    let warp = 1.0 + dot(centered, centered) * (0.045 * strength);
    uv = centered * warp * 0.5 + 0.5;
    uv = clamp(uv, vec2<f32>(0.001), vec2<f32>(0.999));

    // Chunky framebuffer pixelation.
    let scale = max(settings.pixel_scale, 1.0);
    let pixel_uv = floor(uv * dims / scale) * scale / dims;

    // Chromatic aberration on pixel grid.
    let aber = settings.aberration * strength;
    var color = vec3<f32>(
        soft_sample(pixel_uv + vec2<f32>(aber, -aber * 0.35)).r,
        soft_sample(pixel_uv).g,
        soft_sample(pixel_uv + vec2<f32>(-aber, aber * 0.45)).b,
    );

    // Mild warm/green CRT grade.
    color = mix(color, color * vec3<f32>(1.02, 1.04, 0.92), 0.35 * strength);

    // Ordered dither + palette crush (hits player, guns, world, FX).
    let steps = max(settings.color_steps, 2.0);
    let dither = bayer4(pixel_uv * dims / scale) * settings.dither * strength;
    color = floor(color * steps + dither + 0.5) / steps;

    // Scanlines.
    let line = 0.5 + 0.5 * sin(pixel_uv.y * dims.y * 3.14159265);
    color *= 1.0 - settings.scanline * strength * (1.0 - line);

    // Film grain.
    let g = (hash21(pixel_uv * dims + settings.time * 60.0) - 0.5) * settings.grain * strength;
    color += vec3<f32>(g);

    // Vignette.
    let vig = 1.0 - dot(centered, centered) * settings.vignette * strength;
    color *= clamp(vig, 0.35, 1.0);

    // Keep a readable floor so arenas never crush to void.
    color = max(color, vec3<f32>(0.04));
    return vec4<f32>(clamp(color, vec3<f32>(0.0), vec3<f32>(1.2)), 1.0);
}
