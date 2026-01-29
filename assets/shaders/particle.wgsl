// Particle shader for block breaking effects

struct GlobalUniforms {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    sun_direction: vec4<f32>,
    fog_color: vec4<f32>,
    fog_near: f32,
    fog_far: f32,
    time: f32,
    ambient_light: f32,
}

@group(0) @binding(0)
var<uniform> uniforms: GlobalUniforms;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) velocity: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) size: f32,
    @location(4) life: f32,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) uv: vec2<f32>,
}

// Helper function to get quad vertex by index (WGSL doesn't allow runtime array indexing)
fn get_quad_vert(idx: u32) -> vec2<f32> {
    switch idx {
        case 0u: { return vec2<f32>(-0.5, -0.5); }
        case 1u: { return vec2<f32>(0.5, -0.5); }
        case 2u: { return vec2<f32>(0.5, 0.5); }
        case 3u: { return vec2<f32>(-0.5, -0.5); }
        case 4u: { return vec2<f32>(0.5, 0.5); }
        case 5u: { return vec2<f32>(-0.5, 0.5); }
        default: { return vec2<f32>(0.0, 0.0); }
    }
}

@vertex
fn vs_main(
    input: VertexInput,
    @builtin(vertex_index) vertex_index: u32,
) -> VertexOutput {
    var output: VertexOutput;

    // Get billboard quad vertex
    let local_vert = get_quad_vert(vertex_index % 6u);
    output.uv = local_vert + vec2<f32>(0.5, 0.5);

    // Calculate billboard orientation
    let to_camera = normalize(uniforms.camera_pos.xyz - input.position);
    let right = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), to_camera));
    let up = cross(to_camera, right);

    // Scale based on life remaining
    let scale = input.size * input.life;
    let world_pos = input.position + right * local_vert.x * scale + up * local_vert.y * scale;

    output.clip_position = uniforms.view_proj * vec4<f32>(world_pos, 1.0);
    output.color = input.color * vec4<f32>(1.0, 1.0, 1.0, input.life);

    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    // Circular particle shape
    let dist = length(input.uv - vec2<f32>(0.5, 0.5));
    if dist > 0.5 {
        discard;
    }

    // Soft edge
    let alpha = input.color.a * (1.0 - dist * 2.0);
    return vec4<f32>(input.color.rgb, alpha);
}
