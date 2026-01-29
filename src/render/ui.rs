use crate::player::HOTBAR_BLOCKS;
use wgpu::util::DeviceExt;
use std::collections::VecDeque;

// Maximum vertices we might need (crosshair + hotbar + chat)
const MAX_UI_VERTICES: usize = 2048;
const MAX_CHAT_MESSAGES: usize = 10;
const CHAT_MESSAGE_LIFETIME: f32 = 10.0;

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct UiVertex {
    pub position: [f32; 2],
    pub color: [f32; 4],
}

impl UiVertex {
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<UiVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: 8,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x4,
                },
            ],
        }
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct UiUniforms {
    pub screen_size: [f32; 2],
    pub _padding: [f32; 2],
}

#[derive(Clone)]
pub struct ChatMessage {
    pub sender: String,
    pub text: String,
    pub time_remaining: f32,
}

pub struct UiRenderer {
    pub pipeline: wgpu::RenderPipeline,
    pub vertex_buffer: wgpu::Buffer,
    pub uniform_buffer: wgpu::Buffer,
    pub uniform_bind_group: wgpu::BindGroup,
    vertex_count: u32,
    pub chat_messages: VecDeque<ChatMessage>,
    pub chat_input_active: bool,
    pub chat_input_text: String,
    pub show_debug: bool,
}

impl UiRenderer {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("UI Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../../assets/shaders/ui.wgsl").into()),
        });

        let uniform_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("UI Uniform Bind Group Layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("UI Uniform Buffer"),
            contents: bytemuck::cast_slice(&[UiUniforms {
                screen_size: [1280.0, 720.0],
                _padding: [0.0, 0.0],
            }]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let uniform_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("UI Uniform Bind Group"),
            layout: &uniform_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("UI Pipeline Layout"),
            bind_group_layouts: &[&uniform_bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("UI Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[UiVertex::desc()],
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
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
        });

        // Create UI vertex buffer with enough space for all UI elements
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("UI Vertex Buffer"),
            contents: bytemuck::cast_slice(&vec![UiVertex {
                position: [0.0, 0.0],
                color: [1.0, 1.0, 1.0, 1.0],
            }; MAX_UI_VERTICES]),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });

        Self {
            pipeline,
            vertex_buffer,
            uniform_buffer,
            uniform_bind_group,
            vertex_count: 0,
            chat_messages: VecDeque::new(),
            chat_input_active: false,
            chat_input_text: String::new(),
            show_debug: false,
        }
    }

    pub fn add_chat_message(&mut self, sender: String, text: String) {
        self.chat_messages.push_back(ChatMessage {
            sender,
            text,
            time_remaining: CHAT_MESSAGE_LIFETIME,
        });
        while self.chat_messages.len() > MAX_CHAT_MESSAGES {
            self.chat_messages.pop_front();
        }
    }

    pub fn update_chat(&mut self, delta_time: f32) {
        for msg in &mut self.chat_messages {
            msg.time_remaining -= delta_time;
        }
        self.chat_messages.retain(|msg| msg.time_remaining > 0.0 || self.chat_input_active);
    }

    pub fn update(&mut self, queue: &wgpu::Queue, width: u32, height: u32, selected_slot: usize, in_water: bool, health: f32, max_health: f32, hunger: f32, max_hunger: f32, level: u32, xp_progress: f32, fps: f32, player_pos: [f32; 3], is_connected: bool) {
        let w = width as f32;
        let h = height as f32;
        let cx = w / 2.0;
        let cy = h / 2.0;

        let mut vertices = Vec::new();

        // Underwater overlay
        if in_water {
            let water_tint = [0.1, 0.3, 0.6, 0.4];
            Self::add_rect(&mut vertices, 0.0, 0.0, w, h, water_tint);
        }

        // Damage vignette (red edges when low health)
        if health < max_health * 0.5 {
            let damage_intensity = 1.0 - (health / (max_health * 0.5));
            let damage_color = [0.8, 0.0, 0.0, damage_intensity * 0.3];
            // Top edge
            Self::add_rect(&mut vertices, 0.0, 0.0, w, 50.0, damage_color);
            // Bottom edge
            Self::add_rect(&mut vertices, 0.0, h - 50.0, w, 50.0, damage_color);
            // Left edge
            Self::add_rect(&mut vertices, 0.0, 0.0, 50.0, h, damage_color);
            // Right edge
            Self::add_rect(&mut vertices, w - 50.0, 0.0, 50.0, h, damage_color);
        }

        // Crosshair dimensions
        let size = 10.0;
        let thickness = 2.0;
        let gap = 3.0;
        let crosshair_color = [1.0, 1.0, 1.0, 0.8];

        // Create crosshair vertices (4 rectangles with gap in center)
        // Horizontal left
        vertices.push(UiVertex { position: [cx - size, cy - thickness / 2.0], color: crosshair_color });
        vertices.push(UiVertex { position: [cx - gap, cy - thickness / 2.0], color: crosshair_color });
        vertices.push(UiVertex { position: [cx - gap, cy + thickness / 2.0], color: crosshair_color });
        vertices.push(UiVertex { position: [cx - size, cy - thickness / 2.0], color: crosshair_color });
        vertices.push(UiVertex { position: [cx - gap, cy + thickness / 2.0], color: crosshair_color });
        vertices.push(UiVertex { position: [cx - size, cy + thickness / 2.0], color: crosshair_color });
        // Horizontal right
        vertices.push(UiVertex { position: [cx + gap, cy - thickness / 2.0], color: crosshair_color });
        vertices.push(UiVertex { position: [cx + size, cy - thickness / 2.0], color: crosshair_color });
        vertices.push(UiVertex { position: [cx + size, cy + thickness / 2.0], color: crosshair_color });
        vertices.push(UiVertex { position: [cx + gap, cy - thickness / 2.0], color: crosshair_color });
        vertices.push(UiVertex { position: [cx + size, cy + thickness / 2.0], color: crosshair_color });
        vertices.push(UiVertex { position: [cx + gap, cy + thickness / 2.0], color: crosshair_color });
        // Vertical top
        vertices.push(UiVertex { position: [cx - thickness / 2.0, cy - size], color: crosshair_color });
        vertices.push(UiVertex { position: [cx + thickness / 2.0, cy - size], color: crosshair_color });
        vertices.push(UiVertex { position: [cx + thickness / 2.0, cy - gap], color: crosshair_color });
        vertices.push(UiVertex { position: [cx - thickness / 2.0, cy - size], color: crosshair_color });
        vertices.push(UiVertex { position: [cx + thickness / 2.0, cy - gap], color: crosshair_color });
        vertices.push(UiVertex { position: [cx - thickness / 2.0, cy - gap], color: crosshair_color });
        // Vertical bottom
        vertices.push(UiVertex { position: [cx - thickness / 2.0, cy + gap], color: crosshair_color });
        vertices.push(UiVertex { position: [cx + thickness / 2.0, cy + gap], color: crosshair_color });
        vertices.push(UiVertex { position: [cx + thickness / 2.0, cy + size], color: crosshair_color });
        vertices.push(UiVertex { position: [cx - thickness / 2.0, cy + gap], color: crosshair_color });
        vertices.push(UiVertex { position: [cx + thickness / 2.0, cy + size], color: crosshair_color });
        vertices.push(UiVertex { position: [cx - thickness / 2.0, cy + size], color: crosshair_color });

        // Health bar above hotbar
        let heart_size = 16.0;
        let heart_spacing = 2.0;
        let health_start_x = 10.0;
        let health_y = h - 100.0;
        let hearts_total = (max_health / 2.0) as i32; // 10 hearts for 20 HP
        let hearts_full = (health / 2.0) as i32;
        let has_half = (health % 2.0) >= 1.0;

        for i in 0..hearts_total {
            let heart_x = health_start_x + (i as f32) * (heart_size + heart_spacing);

            // Heart background (empty/dark)
            let bg_color = [0.2, 0.0, 0.0, 0.8];
            Self::add_rect(&mut vertices, heart_x, health_y, heart_size, heart_size, bg_color);

            // Filled heart
            if i < hearts_full {
                let heart_color = [0.9, 0.1, 0.1, 1.0];
                Self::add_rect(&mut vertices, heart_x + 2.0, health_y + 2.0, heart_size - 4.0, heart_size - 4.0, heart_color);
            } else if i == hearts_full && has_half {
                // Half heart
                let heart_color = [0.9, 0.1, 0.1, 1.0];
                Self::add_rect(&mut vertices, heart_x + 2.0, health_y + 2.0, (heart_size - 4.0) / 2.0, heart_size - 4.0, heart_color);
            }
        }

        // Hunger bar (drumsticks on right side)
        let hunger_size = 16.0;
        let hunger_spacing = 2.0;
        let hunger_total = (max_hunger / 2.0) as i32; // 10 drumsticks for 20 hunger
        let hunger_full = (hunger / 2.0) as i32;
        let hunger_has_half = (hunger % 2.0) >= 1.0;
        let hunger_start_x = w - 10.0 - (hunger_total as f32 * (hunger_size + hunger_spacing));
        let hunger_y = h - 100.0;

        for i in 0..hunger_total {
            let drum_x = hunger_start_x + (i as f32) * (hunger_size + hunger_spacing);

            // Drumstick background (empty/dark)
            let bg_color = [0.15, 0.1, 0.0, 0.8];
            Self::add_rect(&mut vertices, drum_x, hunger_y, hunger_size, hunger_size, bg_color);

            // Filled drumstick (reversed so it depletes from right to left)
            let display_i = hunger_total - 1 - i;
            if display_i < hunger_full {
                let drum_color = [0.7, 0.5, 0.2, 1.0]; // Brown/tan drumstick color
                Self::add_rect(&mut vertices, drum_x + 2.0, hunger_y + 2.0, hunger_size - 4.0, hunger_size - 4.0, drum_color);
            } else if display_i == hunger_full && hunger_has_half {
                // Half drumstick
                let drum_color = [0.7, 0.5, 0.2, 1.0];
                Self::add_rect(&mut vertices, drum_x + 2.0, hunger_y + 2.0, (hunger_size - 4.0) / 2.0, hunger_size - 4.0, drum_color);
            }
        }

        // XP bar above hotbar
        let xp_bar_height = 6.0;
        let xp_bar_width = 182.0;
        let xp_bar_x = cx - xp_bar_width / 2.0;
        let xp_bar_y = h - 72.0;

        // XP bar background
        Self::add_rect(&mut vertices, xp_bar_x, xp_bar_y, xp_bar_width, xp_bar_height, [0.1, 0.1, 0.1, 0.8]);
        // XP bar fill (green)
        let xp_fill_width = xp_bar_width * xp_progress;
        if xp_fill_width > 0.0 {
            Self::add_rect(&mut vertices, xp_bar_x, xp_bar_y, xp_fill_width, xp_bar_height, [0.3, 0.9, 0.3, 1.0]);
        }

        // Level number (centered above XP bar) - represented as squares
        if level > 0 {
            // Simple level indicator: small colored squares
            let level_indicator_size = 8.0;
            let level_y = xp_bar_y - 12.0;

            // Show level as a series of dots (max 10 shown, then different color)
            let dots_to_show = (level % 10) as usize;
            let is_prestige = level >= 10;
            let dot_color = if is_prestige {
                [1.0, 0.8, 0.2, 1.0] // Gold for 10+
            } else {
                [0.5, 1.0, 0.5, 1.0] // Green
            };

            let total_dots_width = (dots_to_show.max(1) as f32) * (level_indicator_size + 2.0);
            let dots_start_x = cx - total_dots_width / 2.0;

            for d in 0..dots_to_show.max(1) {
                Self::add_rect(
                    &mut vertices,
                    dots_start_x + (d as f32) * (level_indicator_size + 2.0),
                    level_y,
                    level_indicator_size,
                    level_indicator_size,
                    dot_color
                );
            }
        }

        // Hotbar at bottom of screen
        let slot_size = 40.0;
        let slot_padding = 4.0;
        let hotbar_width = 9.0 * slot_size + 8.0 * slot_padding;
        let hotbar_start_x = cx - hotbar_width / 2.0;
        let hotbar_y = h - 50.0;

        // Background for hotbar
        let bg_color = [0.1, 0.1, 0.1, 0.7];
        let bg_padding = 6.0;
        Self::add_rect(&mut vertices,
            hotbar_start_x - bg_padding,
            hotbar_y - bg_padding,
            hotbar_width + bg_padding * 2.0,
            slot_size + bg_padding * 2.0,
            bg_color
        );

        // Draw 9 hotbar slots
        for i in 0..9 {
            let slot_x = hotbar_start_x + (i as f32) * (slot_size + slot_padding);
            let is_selected = i == selected_slot;

            // Slot background
            let slot_bg_color = if is_selected {
                [0.3, 0.3, 0.3, 0.9]
            } else {
                [0.2, 0.2, 0.2, 0.8]
            };
            Self::add_rect(&mut vertices, slot_x, hotbar_y, slot_size, slot_size, slot_bg_color);

            // Selection highlight border
            if is_selected {
                let border = 2.0;
                let highlight_color = [1.0, 1.0, 1.0, 1.0];
                // Top border
                Self::add_rect(&mut vertices, slot_x, hotbar_y, slot_size, border, highlight_color);
                // Bottom border
                Self::add_rect(&mut vertices, slot_x, hotbar_y + slot_size - border, slot_size, border, highlight_color);
                // Left border
                Self::add_rect(&mut vertices, slot_x, hotbar_y, border, slot_size, highlight_color);
                // Right border
                Self::add_rect(&mut vertices, slot_x + slot_size - border, hotbar_y, border, slot_size, highlight_color);
            }

            // Draw block color preview in slot (smaller rectangle inside)
            let preview_margin = 6.0;
            let preview_size = slot_size - preview_margin * 2.0;
            let block_color = HOTBAR_BLOCKS[i].particle_color();
            Self::add_rect(&mut vertices,
                slot_x + preview_margin,
                hotbar_y + preview_margin,
                preview_size,
                preview_size,
                block_color
            );
        }

        // Chat messages (left side of screen)
        let chat_x = 10.0;
        let chat_y_start = h - 160.0;
        let chat_line_height = 18.0;
        let chat_bg_alpha = if self.chat_input_active { 0.6 } else { 0.3 };

        for (i, msg) in self.chat_messages.iter().enumerate() {
            let y = chat_y_start - (i as f32) * chat_line_height;
            let alpha = if self.chat_input_active {
                chat_bg_alpha
            } else {
                (msg.time_remaining / 3.0).min(1.0) * chat_bg_alpha
            };

            if alpha > 0.01 {
                // Chat message background
                let msg_width = ((msg.sender.len() + msg.text.len() + 3) as f32) * 7.0;
                Self::add_rect(&mut vertices, chat_x - 2.0, y - 2.0, msg_width.min(400.0), chat_line_height, [0.0, 0.0, 0.0, alpha]);
            }
        }

        // Chat input box
        if self.chat_input_active {
            let input_y = chat_y_start + chat_line_height;
            Self::add_rect(&mut vertices, chat_x - 2.0, input_y - 2.0, 400.0, chat_line_height + 4.0, [0.0, 0.0, 0.0, 0.7]);
            // Cursor blink
            let cursor_x = chat_x + (self.chat_input_text.len() as f32) * 7.0;
            Self::add_rect(&mut vertices, cursor_x, input_y, 2.0, chat_line_height - 4.0, [1.0, 1.0, 1.0, 0.8]);
        }

        // Debug info (F3 style) - top left
        if self.show_debug {
            let debug_bg = [0.0, 0.0, 0.0, 0.5];
            Self::add_rect(&mut vertices, 5.0, 5.0, 200.0, 80.0, debug_bg);

            // We'll show debug info as colored bars representing values
            // FPS bar (green when good, red when bad)
            let fps_ratio = (fps / 60.0).min(1.0);
            let fps_color = [1.0 - fps_ratio, fps_ratio, 0.0, 1.0];
            Self::add_rect(&mut vertices, 10.0, 10.0, fps_ratio * 100.0, 10.0, fps_color);

            // Position indicator bars
            let pos_color = [0.3, 0.6, 1.0, 0.8];
            Self::add_rect(&mut vertices, 10.0, 25.0, ((player_pos[0].abs() % 100.0) / 100.0) * 100.0, 8.0, pos_color);
            Self::add_rect(&mut vertices, 10.0, 35.0, ((player_pos[1].abs() % 100.0) / 100.0) * 100.0, 8.0, pos_color);
            Self::add_rect(&mut vertices, 10.0, 45.0, ((player_pos[2].abs() % 100.0) / 100.0) * 100.0, 8.0, pos_color);

            // Connection status
            let conn_color = if is_connected { [0.0, 1.0, 0.0, 1.0] } else { [0.5, 0.5, 0.5, 1.0] };
            Self::add_rect(&mut vertices, 10.0, 60.0, 15.0, 15.0, conn_color);
        }

        self.vertex_count = vertices.len() as u32;
        queue.write_buffer(&self.vertex_buffer, 0, bytemuck::cast_slice(&vertices));
        queue.write_buffer(
            &self.uniform_buffer,
            0,
            bytemuck::cast_slice(&[UiUniforms {
                screen_size: [w, h],
                _padding: [0.0, 0.0],
            }]),
        );
    }

    /// Helper to add a rectangle (2 triangles, 6 vertices)
    fn add_rect(vertices: &mut Vec<UiVertex>, x: f32, y: f32, width: f32, height: f32, color: [f32; 4]) {
        vertices.push(UiVertex { position: [x, y], color });
        vertices.push(UiVertex { position: [x + width, y], color });
        vertices.push(UiVertex { position: [x + width, y + height], color });
        vertices.push(UiVertex { position: [x, y], color });
        vertices.push(UiVertex { position: [x + width, y + height], color });
        vertices.push(UiVertex { position: [x, y + height], color });
    }

    pub fn render<'a>(&'a self, render_pass: &mut wgpu::RenderPass<'a>) {
        if self.vertex_count > 0 {
            render_pass.set_pipeline(&self.pipeline);
            render_pass.set_bind_group(0, &self.uniform_bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            render_pass.draw(0..self.vertex_count, 0..1);
        }
    }
}
