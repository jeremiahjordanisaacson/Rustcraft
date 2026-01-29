// Player character rendering shader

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
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
    // Instance data
    @location(3) model_matrix_0: vec4<f32>,
    @location(4) model_matrix_1: vec4<f32>,
    @location(5) model_matrix_2: vec4<f32>,
    @location(6) model_matrix_3: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec3<f32>,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    let model_matrix = mat4x4<f32>(
        in.model_matrix_0,
        in.model_matrix_1,
        in.model_matrix_2,
        in.model_matrix_3,
    );

    let world_pos = model_matrix * vec4<f32>(in.position, 1.0);
    let world_normal = normalize((model_matrix * vec4<f32>(in.normal, 0.0)).xyz);

    var out: VertexOutput;
    out.clip_position = uniforms.view_proj * world_pos;
    out.world_position = world_pos.xyz;
    out.normal = world_normal;
    out.color = in.color;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    // Basic diffuse lighting
    let light_dir = normalize(uniforms.sun_direction.xyz);
    let ambient = 0.3 + 0.4 * uniforms.ambient_light;
    let diffuse = max(dot(in.normal, light_dir), 0.0) * uniforms.ambient_light;
    let lighting = ambient + diffuse * 0.6;

    var color = in.color * lighting;

    // Apply fog
    let dist = distance(in.world_position, uniforms.camera_pos.xyz);
    let fog_factor = clamp((dist - uniforms.fog_near) / (uniforms.fog_far - uniforms.fog_near), 0.0, 1.0);
    color = mix(color, uniforms.fog_color.rgb, fog_factor);

    return vec4<f32>(color, 1.0);
}
