use glam::Vec3;
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct SelectionVertex {
    pub position: [f32; 3],
}

impl SelectionVertex {
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<SelectionVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[wgpu::VertexAttribute {
                offset: 0,
                shader_location: 0,
                format: wgpu::VertexFormat::Float32x3,
            }],
        }
    }
}

pub struct SelectionRenderer {
    pub pipeline: wgpu::RenderPipeline,
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    visible: bool,
    pub mining_progress: f32,
    pub mining_target: Option<Vec3>,
}

impl SelectionRenderer {
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        uniform_bind_group_layout: &wgpu::BindGroupLayout,
    ) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Selection Shader"),
            source: wgpu::ShaderSource::Wgsl(
                include_str!("../../assets/shaders/wireframe.wgsl").into(),
            ),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Selection Pipeline Layout"),
            bind_group_layouts: &[uniform_bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Selection Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[SelectionVertex::desc()],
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
                depth_compare: wgpu::CompareFunction::LessEqual,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState {
                    constant: -1,
                    slope_scale: 0.0,
                    clamp: 0.0,
                },
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
        });

        // Create cube wireframe vertices
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Selection Vertex Buffer"),
            contents: bytemuck::cast_slice(&[SelectionVertex { position: [0.0; 3] }; 8]),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });

        // Line indices for cube wireframe
        let indices: [u16; 24] = [
            0, 1, 1, 2, 2, 3, 3, 0, // Bottom face
            4, 5, 5, 6, 6, 7, 7, 4, // Top face
            0, 4, 1, 5, 2, 6, 3, 7, // Vertical edges
        ];

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Selection Index Buffer"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        Self {
            pipeline,
            vertex_buffer,
            index_buffer,
            visible: false,
            mining_progress: 0.0,
            mining_target: None,
        }
    }

    pub fn update(&mut self, queue: &wgpu::Queue, block_pos: Option<Vec3>, mining_target: Option<Vec3>, mining_progress: f32) {
        self.mining_progress = mining_progress;
        self.mining_target = mining_target;

        if let Some(pos) = block_pos {
            self.visible = true;

            // Slightly expand the wireframe to avoid z-fighting
            let expand = 0.002;
            let min = pos - Vec3::splat(expand);
            let max = pos + Vec3::ONE + Vec3::splat(expand);

            let vertices = [
                SelectionVertex { position: [min.x, min.y, min.z] },
                SelectionVertex { position: [max.x, min.y, min.z] },
                SelectionVertex { position: [max.x, min.y, max.z] },
                SelectionVertex { position: [min.x, min.y, max.z] },
                SelectionVertex { position: [min.x, max.y, min.z] },
                SelectionVertex { position: [max.x, max.y, min.z] },
                SelectionVertex { position: [max.x, max.y, max.z] },
                SelectionVertex { position: [min.x, max.y, max.z] },
            ];

            queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
        } else {
            self.visible = false;
        }
    }

    pub fn render<'a>(
        &'a self,
        render_pass: &mut wgpu::RenderPass<'a>,
        uniform_bind_group: &'a wgpu::BindGroup,
    ) {
        if self.visible {
            render_pass.set_pipeline(&self.pipeline);
            render_pass.set_bind_group(0, uniform_bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            render_pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            render_pass.draw_indexed(0..24, 0, 0..1);
        }
    }
}
