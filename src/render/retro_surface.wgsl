#import bevy_pbr::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::alpha_discard,
}

#ifdef PREPASS_PIPELINE
#import bevy_pbr::{
    prepass_io::{VertexOutput, FragmentOutput},
    pbr_deferred_functions::deferred_output,
}
#else
#import bevy_pbr::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
}
#endif

struct RetroExtension {
    quantize_steps: u32,
}

@group(2) @binding(100)
var<uniform> retro: RetroExtension;

fn ordered_dither(pos: vec2<f32>) -> f32 {
    var m = mat4x4<f32>(
        vec4<f32>(0.0, 8.0, 2.0, 10.0),
        vec4<f32>(12.0, 4.0, 14.0, 6.0),
        vec4<f32>(3.0, 11.0, 1.0, 9.0),
        vec4<f32>(15.0, 7.0, 13.0, 5.0),
    );
    let x = i32(pos.x) % 4;
    let y = i32(pos.y) % 4;
    return m[y][x] / 16.0 - 0.5;
}

fn adjust_color(color: vec3<f32>, frag_pos: vec2<f32>) -> vec3<f32> {
    let luma = dot(color, vec3<f32>(0.299, 0.587, 0.114));
    var c = mix(vec3<f32>(luma), color, 1.01);
    // Soft contrast + pedestal so arenas stay Ultrakill-readable (never pitch black).
    c = (c - 0.5) * 0.92 + 0.62;
    c = max(c, vec3<f32>(0.16));
    let steps = max(f32(retro.quantize_steps), 2.0);
    let dither = ordered_dither(frag_pos) * 0.14;
    c = floor(c * steps + dither + 0.5) / steps;
    return clamp(c, vec3<f32>(0.14), vec3<f32>(1.0));
}

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(pbr_input.material, pbr_input.material.base_color);

#ifdef PREPASS_PIPELINE
    let out = deferred_output(in, pbr_input);
#else
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    let rgb = adjust_color(out.color.rgb, in.position.xy);
    out.color = vec4<f32>(rgb, out.color.a);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
#endif

    return out;
}
