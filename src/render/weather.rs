use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use rand::Rng;

const MAX_RAIN_DROPS: usize = 5000;
const RAIN_AREA: f32 = 64.0; // Area around player
const RAIN_HEIGHT: f32 = 50.0;
const RAIN_SPEED: f32 = 30.0;
const DROP_LENGTH: f32 = 0.5;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct RainVertex {
    position: [f32; 3],
    alpha: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WeatherType {
    Clear,
    Rain,
    Snow,
}

pub struct WeatherSystem {
    pipeline: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    drops: Vec<RainDrop>,
    pub weather: WeatherType,
    pub intensity: f32,
    weather_timer: f32,
    next_weather_change: f32,
}

struct RainDrop {
    position: Vec3,
    velocity: f32,
}

impl WeatherSystem {
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        uniform_bind_group_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Weather Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../../assets/shaders/weather.wgsl").into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Weather Pipeline Layout"),
            bind_group_layouts: &[uniform_bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Weather Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<RainVertex>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            offset: 0,
                            shader_location: 0,
                            format: wgpu::VertexFormat::Float32x3,
                        },
                        wgpu::VertexAttribute {
                            offset: 12,
                            shader_location: 1,
                            format: wgpu::VertexFormat::Float32,
                        },
                    ],
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::LineList,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
        });

        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Rain Vertex Buffer"),
            size: (MAX_RAIN_DROPS * 2 * std::mem::size_of::<RainVertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let mut rng = rand::thread_rng();
        let drops: Vec<RainDrop> = (0..MAX_RAIN_DROPS)
            .map(|_| RainDrop {
                position: Vec3::new(
                    rng.gen_range(-RAIN_AREA..RAIN_AREA),
                    rng.gen_range(0.0..RAIN_HEIGHT),
                    rng.gen_range(-RAIN_AREA..RAIN_AREA),
                ),
                velocity: rng.gen_range(0.8..1.2),
            })
            .collect();

        Self {
            pipeline,
            vertex_buffer,
            drops,
            weather: WeatherType::Clear,
            intensity: 0.0,
            weather_timer: 0.0,
            next_weather_change: 60.0 + rng.gen_range(0.0..120.0),
        }
    }

    pub fn update(&mut self, delta_time: f32, player_pos: Vec3) {
        let mut rng = rand::thread_rng();

        // Weather change timer
        self.weather_timer += delta_time;
        if self.weather_timer >= self.next_weather_change {
            self.weather_timer = 0.0;
            self.next_weather_change = 60.0 + rng.gen_range(0.0..180.0);

            // Random weather change
            self.weather = match rng.gen_range(0..10) {
                0..=6 => WeatherType::Clear,
                7..=8 => WeatherType::Rain,
                _ => WeatherType::Snow,
            };
            log::info!("Weather changed to {:?}", self.weather);
        }

        // Update intensity
        let target_intensity = match self.weather {
            WeatherType::Clear => 0.0,
            WeatherType::Rain => 1.0,
            WeatherType::Snow => 0.6,
        };
        self.intensity = self.intensity + (target_intensity - self.intensity) * delta_time * 0.5;

        if self.intensity < 0.01 {
            return;
        }

        // Update rain drops
        let speed = match self.weather {
            WeatherType::Rain => RAIN_SPEED,
            WeatherType::Snow => RAIN_SPEED * 0.2,
            WeatherType::Clear => 0.0,
        };

        for drop in &mut self.drops {
            drop.position.y -= speed * drop.velocity * delta_time;

            // Reset drop if below ground
            if drop.position.y < -5.0 {
                drop.position.y = RAIN_HEIGHT;
                drop.position.x = player_pos.x + rng.gen_range(-RAIN_AREA..RAIN_AREA);
                drop.position.z = player_pos.z + rng.gen_range(-RAIN_AREA..RAIN_AREA);
                drop.velocity = rng.gen_range(0.8..1.2);
            }

            // Keep drops centered around player
            let dx = drop.position.x - player_pos.x;
            let dz = drop.position.z - player_pos.z;
            if dx.abs() > RAIN_AREA {
                drop.position.x = player_pos.x + rng.gen_range(-RAIN_AREA..RAIN_AREA);
            }
            if dz.abs() > RAIN_AREA {
                drop.position.z = player_pos.z + rng.gen_range(-RAIN_AREA..RAIN_AREA);
            }
        }
    }

    pub fn upload(&self, queue: &wgpu::Queue, player_pos: Vec3) {
        if self.intensity < 0.01 {
            return;
        }

        let drop_len = match self.weather {
            WeatherType::Rain => DROP_LENGTH,
            WeatherType::Snow => 0.1,
            WeatherType::Clear => 0.0,
        };

        let active_drops = ((MAX_RAIN_DROPS as f32) * self.intensity) as usize;
        let vertices: Vec<RainVertex> = self.drops.iter()
            .take(active_drops)
            .flat_map(|drop| {
                let pos = drop.position + Vec3::new(player_pos.x, 0.0, player_pos.z) * 0.0; // Already world space
                let alpha = self.intensity * 0.5;
                [
                    RainVertex {
                        position: [drop.position.x, drop.position.y, drop.position.z],
                        alpha,
                    },
                    RainVertex {
                        position: [drop.position.x, drop.position.y - drop_len, drop.position.z],
                        alpha: alpha * 0.3,
                    },
                ]
            })
            .collect();

        if !vertices.is_empty() {
            queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
        }
    }

    pub fn render<'a>(
        &'a self,
        render_pass: &mut wgpu::RenderPass<'a>,
        uniform_bind_group: &'a wgpu::BindGroup,
    ) {
        if self.intensity < 0.01 {
            return;
        }

        let active_drops = ((MAX_RAIN_DROPS as f32) * self.intensity) as u32;
        if active_drops == 0 {
            return;
        }

        render_pass.set_pipeline(&self.pipeline);
        render_pass.set_bind_group(0, uniform_bind_group, &[]);
        render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        render_pass.draw(0..active_drops * 2, 0..1);
    }
}
