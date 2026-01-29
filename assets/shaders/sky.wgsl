// Sky shader with sun, atmosphere, and day/night cycle

struct SkyUniforms {
    view_proj_inv: mat4x4<f32>,
    camera_pos: vec4<f32>,
    sun_direction: vec4<f32>,
    time_of_day: f32,  // 0.0 = midnight, 0.5 = noon, 1.0 = midnight
    _padding: vec3<f32>,
}

@group(0) @binding(0)
var<uniform> uniforms: SkyUniforms;

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) view_dir: vec3<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> VertexOutput {
    var output: VertexOutput;

    // Full screen triangle
    let x = f32((vertex_index << 1u) & 2u);
    let y = f32(vertex_index & 2u);
    let clip_pos = vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.9999, 1.0);

    output.clip_position = clip_pos;

    // Calculate view direction
    let ndc = vec4<f32>(clip_pos.x, clip_pos.y, 1.0, 1.0);
    let world_pos = uniforms.view_proj_inv * ndc;
    output.view_dir = normalize(world_pos.xyz / world_pos.w - uniforms.camera_pos.xyz);

    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let dir = normalize(input.view_dir);
    let sun_dir = normalize(uniforms.sun_direction.xyz);

    // Time-based colors
    let day_sky_top = vec3<f32>(0.3, 0.5, 0.9);
    let day_sky_horizon = vec3<f32>(0.6, 0.7, 0.9);
    let sunset_sky = vec3<f32>(0.9, 0.5, 0.3);
    let night_sky_top = vec3<f32>(0.02, 0.02, 0.08);
    let night_sky_horizon = vec3<f32>(0.05, 0.05, 0.15);

    // Calculate day factor (1 = day, 0 = night)
    let day_factor = smoothstep(-0.2, 0.2, sun_dir.y);
    let sunset_factor = smoothstep(0.0, 0.3, sun_dir.y) * (1.0 - smoothstep(0.3, 0.5, sun_dir.y));

    // Blend sky colors based on time
    let sky_top = mix(night_sky_top, day_sky_top, day_factor);
    let sky_horizon = mix(night_sky_horizon, mix(day_sky_horizon, sunset_sky, sunset_factor), day_factor);

    // Vertical gradient
    let height_factor = max(dir.y, 0.0);
    var sky_color = mix(sky_horizon, sky_top, pow(height_factor, 0.5));

    // Sun
    let sun_dot = max(dot(dir, sun_dir), 0.0);
    let sun_disk = smoothstep(0.997, 0.999, sun_dot);
    let sun_glow = pow(sun_dot, 8.0) * 0.5 * day_factor;
    let sun_color = vec3<f32>(1.0, 0.95, 0.8);

    sky_color += sun_color * sun_disk;
    sky_color += sun_color * sun_glow;

    // Moon (opposite to sun)
    let moon_dir = -sun_dir;
    let moon_dot = max(dot(dir, moon_dir), 0.0);
    let moon_disk = smoothstep(0.995, 0.998, moon_dot);
    let moon_glow = pow(moon_dot, 16.0) * 0.1 * (1.0 - day_factor);
    let moon_color = vec3<f32>(0.8, 0.85, 0.9);

    sky_color += moon_color * moon_disk * (1.0 - day_factor);
    sky_color += moon_color * moon_glow;

    // Stars at night
    if day_factor < 0.3 {
        let star_factor = (1.0 - day_factor / 0.3);
        // Simple star pattern using noise-like function
        let star_pos = dir * 1000.0;
        let star_hash = fract(sin(dot(floor(star_pos.xz), vec2<f32>(12.9898, 78.233))) * 43758.5453);
        if star_hash > 0.99 && dir.y > 0.1 {
            sky_color += vec3<f32>(1.0, 1.0, 1.0) * star_factor * 0.8;
        }
    }

    // Clouds - only above horizon during day
    if dir.y > 0.05 && day_factor > 0.2 {
        // Project ray onto cloud plane at height ~200
        let cloud_height = 200.0;
        let t = (cloud_height - uniforms.camera_pos.y) / dir.y;
        if t > 0.0 {
            let cloud_pos = uniforms.camera_pos.xyz + dir * t;

            // Animate clouds slowly
            let time_offset = uniforms.time_of_day * 50.0;
            let uv = (cloud_pos.xz + vec2<f32>(time_offset, time_offset * 0.3)) * 0.003;

            // Multi-octave noise for fluffy clouds
            let n1 = fract(sin(dot(floor(uv * 8.0), vec2<f32>(12.9898, 78.233))) * 43758.5453);
            let n2 = fract(sin(dot(floor(uv * 16.0), vec2<f32>(12.9898, 78.233))) * 43758.5453);
            let n3 = fract(sin(dot(floor(uv * 32.0), vec2<f32>(12.9898, 78.233))) * 43758.5453);
            let noise = n1 * 0.5 + n2 * 0.3 + n3 * 0.2;

            // Cloud density with soft edges
            let cloud_density = smoothstep(0.4, 0.6, noise);

            // Fade clouds at distance
            let dist = length(cloud_pos.xz - uniforms.camera_pos.xz);
            let fade = 1.0 - smoothstep(400.0, 700.0, dist);

            // Cloud color (white during day, slightly darker at sunset)
            let cloud_color = mix(vec3<f32>(0.95, 0.95, 1.0), vec3<f32>(1.0, 0.85, 0.7), sunset_factor);

            // Blend clouds with sky
            let cloud_alpha = cloud_density * fade * day_factor * 0.8;
            sky_color = mix(sky_color, cloud_color, cloud_alpha);
        }
    }

    // Ground color below horizon
    if dir.y < 0.0 {
        let ground_color = vec3<f32>(0.2, 0.25, 0.2) * day_factor + vec3<f32>(0.05, 0.05, 0.08) * (1.0 - day_factor);
        sky_color = mix(sky_horizon, ground_color, min(-dir.y * 5.0, 1.0));
    }

    return vec4<f32>(sky_color, 1.0);
}
