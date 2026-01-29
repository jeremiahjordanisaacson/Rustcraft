use glam::Vec3;
use rand::Rng;
use wgpu::util::DeviceExt;

const MAX_PARTICLES: usize = 1000;

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Particle {
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub color: [f32; 4],
    pub size: f32,
    pub life: f32,
    pub _padding: [f32; 2],
}

impl Default for Particle {
    fn default() -> Self {
        Self {
            position: [0.0; 3],
            velocity: [0.0; 3],
            color: [1.0, 1.0, 1.0, 1.0],
            size: 0.1,
            life: 0.0,
            _padding: [0.0; 2],
        }
    }
}

impl Particle {
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Particle>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: 12,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: 24,
                    shader_location: 2,
                    format: wgpu::VertexFormat::Float32x4,
                },
                wgpu::VertexAttribute {
                    offset: 40,
                    shader_location: 3,
                    format: wgpu::VertexFormat::Float32,
                },
                wgpu::VertexAttribute {
                    offset: 44,
                    shader_location: 4,
                    format: wgpu::VertexFormat::Float32,
                },
            ],
        }
    }
}

pub struct ParticleSystem {
    pub pipeline: wgpu::RenderPipeline,
    pub particle_buffer: wgpu::Buffer,
    particles: Vec<Particle>,
    active_count: usize,
}

impl ParticleSystem {
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        uniform_bind_group_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Particle Shader"),
            source: wgpu::ShaderSource::Wgsl(
                include_str!("../../assets/shaders/particle.wgsl").into(),
            ),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Particle Pipeline Layout"),
            bind_group_layouts: &[uniform_bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Particle Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[Particle::desc()],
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
                topology: wgpu::PrimitiveTopology::TriangleList,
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

        let particles = vec![Particle::default(); MAX_PARTICLES];
        let particle_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Particle Buffer"),
            contents: bytemuck::cast_slice(&particles),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });

        Self {
            pipeline,
            particle_buffer,
            particles,
            active_count: 0,
        }
    }

    pub fn spawn_block_break(&mut self, position: Vec3, color: [f32; 4]) {
        let mut rng = rand::thread_rng();
        let center = position + Vec3::splat(0.5);

        // Spawn 8-16 particles
        let count = rng.gen_range(8..16);

        for _ in 0..count {
            if self.active_count >= MAX_PARTICLES {
                break;
            }

            let offset = Vec3::new(
                rng.gen_range(-0.3..0.3),
                rng.gen_range(-0.3..0.3),
                rng.gen_range(-0.3..0.3),
            );

            let velocity = Vec3::new(
                rng.gen_range(-2.0..2.0),
                rng.gen_range(1.0..4.0),
                rng.gen_range(-2.0..2.0),
            );

            self.particles[self.active_count] = Particle {
                position: (center + offset).to_array(),
                velocity: velocity.to_array(),
                color,
                size: rng.gen_range(0.05..0.15),
                life: 1.0,
                _padding: [0.0; 2],
            };

            self.active_count += 1;
        }
    }

    pub fn update(&mut self, delta_time: f32) {
        let gravity = -15.0;

        let mut i = 0;
        while i < self.active_count {
            let particle = &mut self.particles[i];

            // Update velocity (gravity)
            particle.velocity[1] += gravity * delta_time;

            // Update position
            particle.position[0] += particle.velocity[0] * delta_time;
            particle.position[1] += particle.velocity[1] * delta_time;
            particle.position[2] += particle.velocity[2] * delta_time;

            // Update life
            particle.life -= delta_time * 2.0; // Particles live ~0.5 seconds

            if particle.life <= 0.0 {
                // Swap with last active particle
                self.particles.swap(i, self.active_count - 1);
                self.active_count -= 1;
            } else {
                i += 1;
            }
        }
    }

    pub fn upload(&self, queue: &wgpu::Queue) {
        if self.active_count > 0 {
            queue.write_buffer(
                &self.particle_buffer,
                0,
                bytemuck::cast_slice(&self.particles[..self.active_count]),
            );
        }
    }

    pub fn render<'a>(
        &'a self,
        render_pass: &mut wgpu::RenderPass<'a>,
        uniform_bind_group: &'a wgpu::BindGroup,
    ) {
        if self.active_count > 0 {
            render_pass.set_pipeline(&self.pipeline);
            render_pass.set_bind_group(0, uniform_bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.particle_buffer.slice(..));
            // 6 vertices per particle (2 triangles for quad)
            render_pass.draw(0..6, 0..self.active_count as u32);
        }
    }

    pub fn active_count(&self) -> usize {
        self.active_count
    }
}
