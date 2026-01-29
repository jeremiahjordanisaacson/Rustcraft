use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use std::collections::HashMap;
use crate::network::PlayerId;

const MAX_PLAYERS: usize = 64;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct PlayerVertex {
    position: [f32; 3],
    normal: [f32; 3],
    color: [f32; 3],
}

#[derive(Debug, Clone)]
pub struct RemotePlayerState {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub name: String,
}

pub struct PlayerRenderer {
    pipeline: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    instance_buffer: wgpu::Buffer,
    index_count: u32,
    pub players: HashMap<PlayerId, RemotePlayerState>,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
struct PlayerInstance {
    model_matrix: [[f32; 4]; 4],
}

impl PlayerRenderer {
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        uniform_bind_group_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Player Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../../assets/shaders/player.wgsl").into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Player Pipeline Layout"),
            bind_group_layouts: &[uniform_bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Player Render Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[
                    wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<PlayerVertex>() as wgpu::BufferAddress,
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
                            wgpu::VertexAttribute {
                                offset: 24,
                                shader_location: 2,
                                format: wgpu::VertexFormat::Float32x3,
                            },
                        ],
                    },
                    wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<PlayerInstance>() as wgpu::BufferAddress,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &[
                            wgpu::VertexAttribute {
                                offset: 0,
                                shader_location: 3,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                            wgpu::VertexAttribute {
                                offset: 16,
                                shader_location: 4,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                            wgpu::VertexAttribute {
                                offset: 32,
                                shader_location: 5,
                                format: wgpu::VertexFormat::Float32x4,
                            },
                            wgpu::VertexAttribute {
                                offset: 48,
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

        // Create player model (simple Minecraft-style character)
        let (vertices, indices) = Self::create_player_model();

        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Player Vertex Buffer"),
            size: (vertices.len() * std::mem::size_of::<PlayerVertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Player Index Buffer"),
            size: (indices.len() * std::mem::size_of::<u32>()) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let instance_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Player Instance Buffer"),
            size: (MAX_PLAYERS * std::mem::size_of::<PlayerInstance>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            pipeline,
            vertex_buffer,
            index_buffer,
            instance_buffer,
            index_count: indices.len() as u32,
            players: HashMap::new(),
        }
    }

    fn create_player_model() -> (Vec<PlayerVertex>, Vec<u32>) {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        // Minecraft-style player dimensions (in blocks, centered at feet)
        // Head: 8x8x8 pixels = 0.5x0.5x0.5 blocks, at y=1.5 to y=2.0
        // Body: 8x12x4 pixels = 0.5x0.75x0.25 blocks, at y=0.75 to y=1.5
        // Arms: 4x12x4 pixels = 0.25x0.75x0.25 blocks
        // Legs: 4x12x4 pixels = 0.25x0.75x0.25 blocks

        let skin_color = [0.87, 0.72, 0.53]; // Light skin tone
        let shirt_color = [0.2, 0.5, 0.8];   // Blue shirt
        let pants_color = [0.2, 0.2, 0.5];   // Dark blue pants

        // Head
        Self::add_box(
            &mut vertices, &mut indices,
            [-0.25, 1.5, -0.25],
            [0.25, 2.0, 0.25],
            skin_color,
        );

        // Body
        Self::add_box(
            &mut vertices, &mut indices,
            [-0.25, 0.75, -0.125],
            [0.25, 1.5, 0.125],
            shirt_color,
        );

        // Left arm
        Self::add_box(
            &mut vertices, &mut indices,
            [-0.375, 0.75, -0.125],
            [-0.25, 1.5, 0.125],
            shirt_color,
        );

        // Right arm
        Self::add_box(
            &mut vertices, &mut indices,
            [0.25, 0.75, -0.125],
            [0.375, 1.5, 0.125],
            shirt_color,
        );

        // Left leg
        Self::add_box(
            &mut vertices, &mut indices,
            [-0.25, 0.0, -0.125],
            [0.0, 0.75, 0.125],
            pants_color,
        );

        // Right leg
        Self::add_box(
            &mut vertices, &mut indices,
            [0.0, 0.0, -0.125],
            [0.25, 0.75, 0.125],
            pants_color,
        );

        (vertices, indices)
    }

    fn add_box(
        vertices: &mut Vec<PlayerVertex>,
        indices: &mut Vec<u32>,
        min: [f32; 3],
        max: [f32; 3],
        color: [f32; 3],
    ) {
        let base_index = vertices.len() as u32;

        // Front face (+Z)
        vertices.push(PlayerVertex { position: [min[0], min[1], max[2]], normal: [0.0, 0.0, 1.0], color });
        vertices.push(PlayerVertex { position: [max[0], min[1], max[2]], normal: [0.0, 0.0, 1.0], color });
        vertices.push(PlayerVertex { position: [max[0], max[1], max[2]], normal: [0.0, 0.0, 1.0], color });
        vertices.push(PlayerVertex { position: [min[0], max[1], max[2]], normal: [0.0, 0.0, 1.0], color });

        // Back face (-Z)
        vertices.push(PlayerVertex { position: [max[0], min[1], min[2]], normal: [0.0, 0.0, -1.0], color });
        vertices.push(PlayerVertex { position: [min[0], min[1], min[2]], normal: [0.0, 0.0, -1.0], color });
        vertices.push(PlayerVertex { position: [min[0], max[1], min[2]], normal: [0.0, 0.0, -1.0], color });
        vertices.push(PlayerVertex { position: [max[0], max[1], min[2]], normal: [0.0, 0.0, -1.0], color });

        // Top face (+Y)
        vertices.push(PlayerVertex { position: [min[0], max[1], max[2]], normal: [0.0, 1.0, 0.0], color });
        vertices.push(PlayerVertex { position: [max[0], max[1], max[2]], normal: [0.0, 1.0, 0.0], color });
        vertices.push(PlayerVertex { position: [max[0], max[1], min[2]], normal: [0.0, 1.0, 0.0], color });
        vertices.push(PlayerVertex { position: [min[0], max[1], min[2]], normal: [0.0, 1.0, 0.0], color });

        // Bottom face (-Y)
        vertices.push(PlayerVertex { position: [min[0], min[1], min[2]], normal: [0.0, -1.0, 0.0], color });
        vertices.push(PlayerVertex { position: [max[0], min[1], min[2]], normal: [0.0, -1.0, 0.0], color });
        vertices.push(PlayerVertex { position: [max[0], min[1], max[2]], normal: [0.0, -1.0, 0.0], color });
        vertices.push(PlayerVertex { position: [min[0], min[1], max[2]], normal: [0.0, -1.0, 0.0], color });

        // Right face (+X)
        vertices.push(PlayerVertex { position: [max[0], min[1], max[2]], normal: [1.0, 0.0, 0.0], color });
        vertices.push(PlayerVertex { position: [max[0], min[1], min[2]], normal: [1.0, 0.0, 0.0], color });
        vertices.push(PlayerVertex { position: [max[0], max[1], min[2]], normal: [1.0, 0.0, 0.0], color });
        vertices.push(PlayerVertex { position: [max[0], max[1], max[2]], normal: [1.0, 0.0, 0.0], color });

        // Left face (-X)
        vertices.push(PlayerVertex { position: [min[0], min[1], min[2]], normal: [-1.0, 0.0, 0.0], color });
        vertices.push(PlayerVertex { position: [min[0], min[1], max[2]], normal: [-1.0, 0.0, 0.0], color });
        vertices.push(PlayerVertex { position: [min[0], max[1], max[2]], normal: [-1.0, 0.0, 0.0], color });
        vertices.push(PlayerVertex { position: [min[0], max[1], min[2]], normal: [-1.0, 0.0, 0.0], color });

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

    pub fn upload(&self, queue: &wgpu::Queue) {
        let (vertices, indices) = Self::create_player_model();
        queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
        queue.write_buffer(&self.index_buffer, 0, bytemuck::cast_slice(&indices));

        // Create instance data for all players
        let instances: Vec<PlayerInstance> = self.players.values()
            .take(MAX_PLAYERS)
            .map(|player| {
                let rotation = Mat4::from_rotation_y(-player.yaw);
                let translation = Mat4::from_translation(player.position);
                let model = translation * rotation;
                PlayerInstance {
                    model_matrix: model.to_cols_array_2d(),
                }
            })
            .collect();

        if !instances.is_empty() {
            queue.write_buffer(&self.instance_buffer, 0, bytemuck::cast_slice(&instances));
        }
    }

    pub fn update_player(&mut self, id: PlayerId, position: Vec3, yaw: f32, pitch: f32, name: String) {
        self.players.insert(id, RemotePlayerState {
            position,
            yaw,
            pitch,
            name,
        });
    }

    pub fn remove_player(&mut self, id: PlayerId) {
        self.players.remove(&id);
    }

    pub fn render<'a>(
        &'a self,
        render_pass: &mut wgpu::RenderPass<'a>,
        uniform_bind_group: &'a wgpu::BindGroup,
    ) {
        let player_count = self.players.len().min(MAX_PLAYERS);
        if player_count == 0 {
            return;
        }

        render_pass.set_pipeline(&self.pipeline);
        render_pass.set_bind_group(0, uniform_bind_group, &[]);
        render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        render_pass.set_vertex_buffer(1, self.instance_buffer.slice(..));
        render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        render_pass.draw_indexed(0..self.index_count, 0, 0..player_count as u32);
    }
}
