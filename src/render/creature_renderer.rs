use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use crate::world::{CreatureManager, CreatureInstance, CreatureVertex};

const MAX_CREATURES: usize = 100;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct Vertex {
    position: [f32; 3],
    normal: [f32; 3],
}

pub struct CreatureRenderer {
    pipeline: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    instance_buffer: wgpu::Buffer,
    index_count: u32,
    instance_count: u32,
}

impl CreatureRenderer {
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        uniform_bind_group_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Creature Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../../assets/shaders/creature.wgsl").into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Creature Pipeline Layout"),
            bind_group_layouts: &[uniform_bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Creature Render Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[
                    wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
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
                                format: wgpu::VertexFormat::Float32x3,
                            },
                        ],
                    },
                    wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<CreatureInstance>() as wgpu::BufferAddress,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &[
                            wgpu::VertexAttribute {
                                offset: 0,
                                shader_location: 2,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                            wgpu::VertexAttribute {
                                offset: 16,
                                shader_location: 3,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                            wgpu::VertexAttribute {
                                offset: 32,
                                shader_location: 4,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                            wgpu::VertexAttribute {
                                offset: 48,
                                shader_location: 5,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                            wgpu::VertexAttribute {
                                offset: 64,
                                shader_location: 6,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                        ],
                    },
                ],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: Some(wgpu::Face::Back),
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
        });

        // Create simple box model for creatures
        let (vertices, indices) = Self::create_creature_model();

        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Creature Vertex Buffer"),
            size: (vertices.len() * std::mem::size_of::<Vertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Creature Index Buffer"),
            size: (indices.len() * std::mem::size_of::<u32>()) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Creature Instance Buffer"),
            size: (MAX_CREATURES * std::mem::size_of::<CreatureInstance>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            pipeline,
            vertex_buffer,
            index_buffer,
            instance_buffer,
            index_count: indices.len() as u32,
            instance_count: 0,
        }
    }

    fn create_creature_model() -> (Vec<Vertex>, Vec<u32>) {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        // Simple box body (0.6 x 0.5 x 0.9)
        Self::add_box(&mut vertices, &mut indices,
            [-0.3, 0.0, -0.45],
            [0.3, 0.5, 0.45],
        );

        // Head (0.4 x 0.4 x 0.4)
        Self::add_box(&mut vertices, &mut indices,
            [-0.2, 0.3, 0.45],
            [0.2, 0.7, 0.85],
        );

        // Legs (4 legs)
        for (x, z) in [(-0.2, -0.3), (0.2, -0.3), (-0.2, 0.3), (0.2, 0.3)].iter() {
            Self::add_box(&mut vertices, &mut indices,
                [x - 0.08, -0.4, z - 0.08],
                [x + 0.08, 0.0, z + 0.08],
            );
        }

        (vertices, indices)
    }

    fn add_box(
        vertices: &mut Vec<Vertex>,
        indices: &mut Vec<u32>,
        min: [f32; 3],
        max: [f32; 3],
    ) {
        let base_index = vertices.len() as u32;

        // Front face (+Z)
        vertices.push(Vertex { position: [min[0], min[1], max[2]], normal: [0.0, 0.0, 1.0] });
        vertices.push(Vertex { position: [max[0], min[1], max[2]], normal: [0.0, 0.0, 1.0] });
        vertices.push(Vertex { position: [max[0], max[1], max[2]], normal: [0.0, 0.0, 1.0] });
        vertices.push(Vertex { position: [min[0], max[1], max[2]], normal: [0.0, 0.0, 1.0] });

        // Back face (-Z)
        vertices.push(Vertex { position: [max[0], min[1], min[2]], normal: [0.0, 0.0, -1.0] });
        vertices.push(Vertex { position: [min[0], min[1], min[2]], normal: [0.0, 0.0, -1.0] });
        vertices.push(Vertex { position: [min[0], max[1], min[2]], normal: [0.0, 0.0, -1.0] });
        vertices.push(Vertex { position: [max[0], max[1], min[2]], normal: [0.0, 0.0, -1.0] });

        // Top face (+Y)
        vertices.push(Vertex { position: [min[0], max[1], max[2]], normal: [0.0, 1.0, 0.0] });
        vertices.push(Vertex { position: [max[0], max[1], max[2]], normal: [0.0, 1.0, 0.0] });
        vertices.push(Vertex { position: [max[0], max[1], min[2]], normal: [0.0, 1.0, 0.0] });
        vertices.push(Vertex { position: [min[0], max[1], min[2]], normal: [0.0, 1.0, 0.0] });

        // Bottom face (-Y)
        vertices.push(Vertex { position: [min[0], min[1], min[2]], normal: [0.0, -1.0, 0.0] });
        vertices.push(Vertex { position: [max[0], min[1], min[2]], normal: [0.0, -1.0, 0.0] });
        vertices.push(Vertex { position: [max[0], min[1], max[2]], normal: [0.0, -1.0, 0.0] });
        vertices.push(Vertex { position: [min[0], min[1], max[2]], normal: [0.0, -1.0, 0.0] });

        // Right face (+X)
        vertices.push(Vertex { position: [max[0], min[1], max[2]], normal: [1.0, 0.0, 0.0] });
        vertices.push(Vertex { position: [max[0], min[1], min[2]], normal: [1.0, 0.0, 0.0] });
        vertices.push(Vertex { position: [max[0], max[1], min[2]], normal: [1.0, 0.0, 0.0] });
        vertices.push(Vertex { position: [max[0], max[1], max[2]], normal: [1.0, 0.0, 0.0] });

        // Left face (-X)
        vertices.push(Vertex { position: [min[0], min[1], min[2]], normal: [-1.0, 0.0, 0.0] });
        vertices.push(Vertex { position: [min[0], min[1], max[2]], normal: [-1.0, 0.0, 0.0] });
        vertices.push(Vertex { position: [min[0], max[1], max[2]], normal: [-1.0, 0.0, 0.0] });
        vertices.push(Vertex { position: [min[0], max[1], min[2]], normal: [-1.0, 0.0, 0.0] });

        // Add indices for all 6 faces
        for face in 0..6 {
            let face_base = base_index + face * 4;
            indices.push(face_base);
            indices.push(face_base + 1);
            indices.push(face_base + 2);
            indices.push(face_base);
            indices.push(face_base + 2);
            indices.push(face_base + 3);
        }
    }

    pub fn upload(&mut self, queue: &wgpu::Queue, creatures: &CreatureManager) {
        let (vertices, indices) = Self::create_creature_model();
        queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
        queue.write_buffer(&self.index_buffer, 0, bytemuck::cast_slice(&indices));

        // Create instance data for all creatures
        let instances: Vec<CreatureInstance> = creatures.creatures.iter()
            .take(MAX_CREATURES)
            .map(|creature| {
                let rotation = Mat4::from_rotation_y(creature.yaw);
                let translation = Mat4::from_translation(creature.position);
                let model = translation * rotation;
                let color = creature.color();
                CreatureInstance {
                    model_matrix: model.to_cols_array_2d(),
                    color: [color[0], color[1], color[2], 1.0],
                }
            })
            .collect();

        self.instance_count = instances.len() as u32;
        if !instances.is_empty() {
            queue.write_buffer(&self.instance_buffer, 0, bytemuck::cast_slice(&instances));
        }
    }

    pub fn render<'a>(
        &'a self,
        render_pass: &mut wgpu::RenderPass<'a>,
        uniform_bind_group: &'a wgpu::BindGroup,
    ) {
        if self.instance_count == 0 {
            return;
        }

        render_pass.set_pipeline(&self.pipeline);
        render_pass.set_bind_group(0, uniform_bind_group, &[]);
        render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        render_pass.set_vertex_buffer(1, self.instance_buffer.slice(..));
        render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        render_pass.draw_indexed(0..self.index_count, 0, 0..self.instance_count);
    }
}
