use crate::engine::{Camera, Window};
use crate::render::{CreatureRenderer, ParticleSystem, PlayerRenderer, RenderPipeline, SelectionRenderer, SkyRenderer, UiRenderer, WeatherSystem};
use crate::world::{ChunkManager, CreatureManager};
use glam::Vec3;
use std::error::Error;
use wgpu::util::DeviceExt;

pub struct Renderer {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub surface: wgpu::Surface<'static>,
    pub config: wgpu::SurfaceConfiguration,
    pub depth_texture: wgpu::TextureView,
    pub uniform_buffer: wgpu::Buffer,
    pub uniform_bind_group: wgpu::BindGroup,
    pub uniform_bind_group_layout: wgpu::BindGroupLayout,
    pub sky_renderer: SkyRenderer,
    pub ui_renderer: UiRenderer,
    pub selection_renderer: SelectionRenderer,
    pub particle_system: ParticleSystem,
    pub player_renderer: PlayerRenderer,
    pub weather_system: WeatherSystem,
    pub creature_renderer: CreatureRenderer,
    pub time_of_day: f32,
    pub day_cycle_speed: f32,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GlobalUniforms {
    pub view_proj: [[f32; 4]; 4],
    pub camera_pos: [f32; 4],
    pub sun_direction: [f32; 4],
    pub fog_color: [f32; 4],
    pub fog_near: f32,
    pub fog_far: f32,
    pub time: f32,
    pub ambient_light: f32,
}

impl Renderer {
    pub async fn new(window: &Window) -> Result<Self, Box<dyn Error>> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        let surface = instance.create_surface(window.window.clone())?;

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .ok_or("Failed to find an appropriate adapter")?;

        log::info!("Using adapter: {:?}", adapter.get_info().name);

        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("RustCraft Device"),
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                },
                None,
            )
            .await?;

        let size = window.inner_size();
        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.0,
            height: size.1,
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let depth_texture = Self::create_depth_texture(&device, size.0, size.1);

        let uniform_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("Uniform Bind Group Layout"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });

        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Uniform Buffer"),
            contents: bytemuck::cast_slice(&[GlobalUniforms {
                view_proj: glam::Mat4::IDENTITY.to_cols_array_2d(),
                camera_pos: [0.0, 0.0, 0.0, 1.0],
                sun_direction: [0.5, 1.0, 0.3, 0.0],
                fog_color: [0.6, 0.7, 0.9, 1.0],
                fog_near: 600.0,
                fog_far: 750.0,
                time: 0.0,
                ambient_light: 1.0,
            }]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let uniform_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Uniform Bind Group"),
            layout: &uniform_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        let sky_renderer = SkyRenderer::new(&device, surface_format);
        let ui_renderer = UiRenderer::new(&device, surface_format);
        let selection_renderer =
            SelectionRenderer::new(&device, surface_format, &uniform_bind_group_layout);
        let particle_system =
            ParticleSystem::new(&device, surface_format, &uniform_bind_group_layout);
        let player_renderer =
            PlayerRenderer::new(&device, surface_format, &uniform_bind_group_layout);
        let weather_system =
            WeatherSystem::new(&device, surface_format, &uniform_bind_group_layout);
        let creature_renderer =
            CreatureRenderer::new(&device, surface_format, &uniform_bind_group_layout);

        Ok(Self {
            device,
            queue,
            surface,
            config,
            depth_texture,
            uniform_buffer,
            uniform_bind_group,
            uniform_bind_group_layout,
            sky_renderer,
            ui_renderer,
            selection_renderer,
            particle_system,
            player_renderer,
            weather_system,
            creature_renderer,
            time_of_day: 0.35, // Start at morning
            day_cycle_speed: 0.01, // Full day in ~100 seconds
        })
    }

    fn create_depth_texture(device: &wgpu::Device, width: u32, height: u32) -> wgpu::TextureView {
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Depth Texture"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        texture.create_view(&wgpu::TextureViewDescriptor::default())
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
            self.depth_texture = Self::create_depth_texture(&self.device, width, height);
        }
    }

    pub fn update(&mut self, delta_time: f32) {
        // Update day/night cycle
        self.time_of_day += delta_time * self.day_cycle_speed;
        if self.time_of_day >= 1.0 {
            self.time_of_day -= 1.0;
        }

        // Update particles
        self.particle_system.update(delta_time);
    }

    pub fn render(
        &mut self,
        pipeline: &RenderPipeline,
        camera: &Camera,
        chunk_manager: &ChunkManager,
        creature_manager: &CreatureManager,
        selected_block: Option<Vec3>,
        selected_slot: usize,
        in_water: bool,
        health: f32,
        max_health: f32,
        hunger: f32,
        max_hunger: f32,
        level: u32,
        xp_progress: f32,
        fps: f32,
        is_connected: bool,
    ) -> Result<(), wgpu::SurfaceError> {
        let output = self.surface.get_current_texture()?;
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // Calculate sun direction based on time of day
        let sun_direction = SkyRenderer::get_sun_direction(self.time_of_day);
        let day_factor = (sun_direction.y + 0.2).clamp(0.0, 1.0);

        // Update sky uniforms
        self.sky_renderer.update(
            &self.queue,
            camera.view_projection_matrix(),
            camera.position,
            self.time_of_day,
        );

        // Update block uniforms with dynamic lighting
        let fog_day = [0.6f32, 0.7, 0.9, 1.0];
        let fog_night = [0.05f32, 0.05, 0.1, 1.0];
        let fog_color = [
            fog_night[0] + (fog_day[0] - fog_night[0]) * day_factor,
            fog_night[1] + (fog_day[1] - fog_night[1]) * day_factor,
            fog_night[2] + (fog_day[2] - fog_night[2]) * day_factor,
            1.0,
        ];

        let uniforms = GlobalUniforms {
            view_proj: camera.view_projection_matrix().to_cols_array_2d(),
            camera_pos: [camera.position.x, camera.position.y, camera.position.z, 1.0],
            sun_direction: [sun_direction.x, sun_direction.y, sun_direction.z, 0.0],
            fog_color,
            fog_near: 400.0,
            fog_far: 550.0,
            time: self.time_of_day,
            ambient_light: day_factor,
        };
        self.queue
            .write_buffer(&self.uniform_buffer, 0, bytemuck::cast_slice(&[uniforms]));

        // Update UI
        let player_pos = [camera.position.x, camera.position.y, camera.position.z];
        self.ui_renderer
            .update(&self.queue, self.config.width, self.config.height, selected_slot, in_water, health, max_health, hunger, max_hunger, level, xp_progress, fps, player_pos, is_connected);

        // Update selection (mining_target and progress will be updated from engine)
        self.selection_renderer.update(&self.queue, selected_block, self.selection_renderer.mining_target, self.selection_renderer.mining_progress);

        // Upload particle data
        self.particle_system.upload(&self.queue);

        // Upload remote player data
        self.player_renderer.upload(&self.queue);

        // Upload weather data
        self.weather_system.upload(&self.queue, camera.position);

        // Upload creature data
        self.creature_renderer.upload(&self.queue, creature_manager);

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Main Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_texture,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            // Render sky first (at far depth)
            self.sky_renderer.render(&mut render_pass);

            // Render blocks
            render_pass.set_pipeline(&pipeline.block_pipeline);
            render_pass.set_bind_group(0, &self.uniform_bind_group, &[]);
            render_pass.set_bind_group(1, &pipeline.texture_bind_group, &[]);

            for (_, chunk) in chunk_manager.chunks.iter() {
                if let Some(ref mesh) = chunk.mesh {
                    if mesh.index_count > 0 {
                        if !camera.frustum().intersects_aabb(&chunk.aabb) {
                            continue;
                        }

                        render_pass.set_vertex_buffer(0, mesh.vertex_buffer.slice(..));
                        render_pass.set_index_buffer(
                            mesh.index_buffer.slice(..),
                            wgpu::IndexFormat::Uint32,
                        );
                        render_pass.draw_indexed(0..mesh.index_count, 0, 0..1);
                    }
                }
            }

            // Render remote players
            self.player_renderer
                .render(&mut render_pass, &self.uniform_bind_group);

            // Render creatures
            self.creature_renderer
                .render(&mut render_pass, &self.uniform_bind_group);

            // Render block selection wireframe
            self.selection_renderer
                .render(&mut render_pass, &self.uniform_bind_group);

            // Render particles
            self.particle_system
                .render(&mut render_pass, &self.uniform_bind_group);

            // Render weather (rain/snow)
            self.weather_system
                .render(&mut render_pass, &self.uniform_bind_group);
        }

        // UI pass (no depth)
        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("UI Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            self.ui_renderer.render(&mut render_pass);
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }
}
