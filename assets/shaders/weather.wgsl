// Weather (rain/snow) rendering shader

struct GlobalUniforms {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    sun_direction: vec4<f32>,
    fog_color: vec4<f32>,
    fog_near: f32,
    fog_far: f32,
    time: f32,
    ambient_light: f32,
};

@group(0) @binding(0)
var<uniform> uniforms: GlobalUniforms;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) alpha: f32,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) alpha: f32,
    @location(1) world_pos: vec3<f32>,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip_position = uniforms.view_proj * vec4<f32>(in.position, 1.0);
    out.alpha = in.alpha;
    out.world_pos = in.position;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Distance fade
    let dist = distance(in.world_pos, uniforms.camera_pos.xyz);
    let fade = 1.0 - clamp(dist / 64.0, 0.0, 1.0);

    // Rain/snow color (white-ish blue)
    let color = vec3<f32>(0.8, 0.85, 0.95);

    return vec4<f32>(color, in.alpha * fade);
}
