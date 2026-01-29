// Block rendering shader with day/night lighting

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

@group(1) @binding(0)
var texture_atlas: texture_2d<f32>;

@group(1) @binding(1)
var texture_sampler: sampler;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) tex_coords: vec2<f32>,
    @location(3) tex_index: u32,
    @location(4) ao: f32,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) tex_coords: vec2<f32>,
    @location(3) ao: f32,
    @location(4) fog_factor: f32,
}

// Atlas configuration
const TILES_PER_ROW: f32 = 16.0;
const TILE_SIZE: f32 = 1.0 / 16.0;

@vertex
fn vs_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;

    output.clip_position = uniforms.view_proj * vec4<f32>(input.position, 1.0);
    output.world_position = input.position;
    output.normal = input.normal;
    output.ao = input.ao;

    // Calculate texture atlas UV
    let tile_x = f32(input.tex_index % u32(TILES_PER_ROW));
    let tile_y = f32(input.tex_index / u32(TILES_PER_ROW));
    let atlas_offset = vec2<f32>(tile_x, tile_y) * TILE_SIZE;
    output.tex_coords = atlas_offset + input.tex_coords * TILE_SIZE;

    // Calculate fog
    let dist = distance(uniforms.camera_pos.xyz, input.position);
    output.fog_factor = clamp((dist - uniforms.fog_near) / (uniforms.fog_far - uniforms.fog_near), 0.0, 1.0);

    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    // Sample texture
    var color = textureSample(texture_atlas, texture_sampler, input.tex_coords);

    // Alpha test for transparent blocks
    if color.a < 0.5 {
        discard;
    }

    // Directional lighting from sun
    let sun_dir = normalize(uniforms.sun_direction.xyz);
    let ndotl = max(dot(input.normal, sun_dir), 0.0);

    // Day/night ambient based on sun height
    let day_factor = clamp(sun_dir.y + 0.2, 0.0, 1.0);
    let ambient = mix(0.15, 0.4, day_factor);
    let diffuse = ndotl * 0.6 * day_factor;

    var lighting = ambient + diffuse;

    // Apply ambient occlusion
    lighting *= input.ao;

    // Clamp minimum lighting
    lighting = max(lighting, 0.1);

    // Apply lighting
    color = vec4<f32>(color.rgb * lighting, color.a);

    // Calculate fog color based on time of day
    let fog_day = vec3<f32>(0.6, 0.7, 0.9);
    let fog_night = vec3<f32>(0.05, 0.05, 0.1);
    let current_fog = mix(fog_night, fog_day, day_factor);

    // Apply fog
    color = vec4<f32>(mix(color.rgb, current_fog, input.fog_factor), color.a);

    return color;
}
