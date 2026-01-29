mod camera;
mod input;
mod renderer;
mod window;

pub use camera::Camera;
pub use input::InputHandler;
pub use renderer::Renderer;
pub use window::Window;

use crate::network::{MultiplayerManager, NetworkEvent};
use crate::player::{BlockChange, Player};
use crate::render::RenderPipeline;
use crate::world::{ChunkManager, CreatureManager};
use std::error::Error;
use std::time::Instant;
use winit::event::{Event, WindowEvent};
use winit::event_loop::EventLoop;

pub struct Engine {
    event_loop: EventLoop<()>,
    window: Window,
    renderer: Renderer,
    render_pipeline: RenderPipeline,
    chunk_manager: ChunkManager,
    creature_manager: CreatureManager,
    player: Player,
    input: InputHandler,
    last_frame: Instant,
    multiplayer: MultiplayerManager,
}

impl Engine {
    pub async fn new() -> Result<Self, Box<dyn Error>> {
        let event_loop = EventLoop::new()?;
        let window = Window::new(&event_loop)?;
        let renderer = Renderer::new(&window).await?;
        let render_pipeline = RenderPipeline::new(&renderer)?;
        let chunk_manager = ChunkManager::new();
        let creature_manager = CreatureManager::new();
        let player = Player::new(glam::Vec3::new(0.0, 80.0, 0.0));
        let input = InputHandler::new();
        let multiplayer = MultiplayerManager::new();

        Ok(Self {
            event_loop,
            window,
            renderer,
            render_pipeline,
            chunk_manager,
            creature_manager,
            player,
            input,
            last_frame: Instant::now(),
            multiplayer,
        })
    }

    pub fn run(mut self) {
        let mut frame_count = 0u64;
        let mut fps_timer = Instant::now();
        let mut current_fps = 0.0f32;

        self.event_loop
            .run(move |event, target| {
                match event {
                    Event::WindowEvent { event, .. } => match event {
                        WindowEvent::CloseRequested => {
                            target.exit();
                        }
                        WindowEvent::Resized(size) => {
                            self.renderer.resize(size.width, size.height);
                            self.player.camera.set_aspect(
                                size.width as f32 / size.height as f32,
                            );
                        }
                        WindowEvent::KeyboardInput { event, .. } => {
                            self.input.process_keyboard(&event);
                        }
                        WindowEvent::MouseInput { state, button, .. } => {
                            self.input.process_mouse_button(button, state);
                        }
                        WindowEvent::CursorMoved { position, .. } => {
                            self.input.process_mouse_move(position.x, position.y);
                        }
                        WindowEvent::MouseWheel { delta, .. } => {
                            let scroll = match delta {
                                winit::event::MouseScrollDelta::LineDelta(_, y) => y,
                                winit::event::MouseScrollDelta::PixelDelta(pos) => pos.y as f32 / 100.0,
                            };
                            self.input.process_scroll(scroll);
                        }
                        WindowEvent::Focused(focused) => {
                            self.input.set_focused(focused);
                            if focused {
                                self.window.capture_cursor(true);
                            } else {
                                self.window.capture_cursor(false);
                            }
                        }
                        WindowEvent::RedrawRequested => {
                            let now = Instant::now();
                            let delta_time = (now - self.last_frame).as_secs_f32();
                            self.last_frame = now;

                            // FPS counter
                            frame_count += 1;
                            if fps_timer.elapsed().as_secs_f32() >= 1.0 {
                                current_fps = frame_count as f32 / fps_timer.elapsed().as_secs_f32();
                                frame_count = 0;
                                fps_timer = Instant::now();
                                log::debug!("FPS: {:.1}", current_fps);
                            }

                            // Check for multiplayer connect key (M)
                            if self.input.is_key_just_pressed(winit::keyboard::KeyCode::KeyM) && !self.multiplayer.is_connected {
                                log::info!("Attempting to connect to server...");
                                if let Err(e) = self.multiplayer.connect("127.0.0.1:25565", "Player") {
                                    log::error!("Failed to connect: {}", e);
                                }
                            }

                            // Update player
                            self.player.update(&self.input, delta_time, &mut self.chunk_manager, &mut self.renderer.particle_system);
                            self.input.end_frame();

                            // Send block changes to network
                            if self.multiplayer.is_connected {
                                for change in self.player.take_block_changes() {
                                    match change {
                                        BlockChange::Break { position } => {
                                            self.multiplayer.send_block_break(position);
                                        }
                                        BlockChange::Place { position, block_type } => {
                                            self.multiplayer.send_block_place(position, block_type);
                                        }
                                    }
                                }
                            } else {
                                // Clear block changes if not connected
                                self.player.take_block_changes();
                            }

                            // Update multiplayer
                            self.multiplayer.update(
                                delta_time,
                                self.player.position,
                                self.player.camera.yaw,
                                self.player.camera.pitch,
                            );

                            // Sync remote players to renderer
                            for (id, player_info) in &self.multiplayer.remote_players {
                                self.renderer.player_renderer.update_player(
                                    *id,
                                    player_info.position,
                                    player_info.yaw,
                                    player_info.pitch,
                                    player_info.name.clone(),
                                );
                            }

                            // Remove players that left
                            let remote_ids: std::collections::HashSet<_> =
                                self.multiplayer.remote_players.keys().copied().collect();
                            let renderer_ids: Vec<_> =
                                self.renderer.player_renderer.players.keys().copied().collect();
                            for id in renderer_ids {
                                if !remote_ids.contains(&id) {
                                    self.renderer.player_renderer.remove_player(id);
                                }
                            }

                            // Handle block changes from network
                            for event in self.multiplayer.take_block_events() {
                                if let NetworkEvent::BlockChanged { position, block_type } = event {
                                    self.chunk_manager.set_block_network(
                                        position[0], position[1], position[2],
                                        block_type,
                                        &self.renderer.device,
                                        &self.renderer.queue,
                                    );
                                }
                            }

                            // Update renderer (day/night cycle)
                            self.renderer.update(delta_time);

                            // Update weather
                            self.renderer.weather_system.update(delta_time, self.player.position);

                            // Update creatures
                            let player_pos = self.player.position;
                            let time_of_day = self.renderer.time_of_day;
                            self.creature_manager.update(delta_time, player_pos, time_of_day, |x, z| {
                                // Simple height lookup - find ground level
                                for y in (0..128).rev() {
                                    let pos = glam::Vec3::new(x, y as f32, z);
                                    let block = self.chunk_manager.get_block(pos);
                                    if block.is_solid() {
                                        return y as f32 + 1.0;
                                    }
                                }
                                64.0
                            });

                            // Apply damage from hostile mobs to player
                            let mob_damage = self.creature_manager.take_player_damage();
                            if mob_damage > 0.0 {
                                self.player.health = (self.player.health - mob_damage).max(0.0);
                                log::info!("Player hit by mob! Damage: {:.1}, Health: {:.1}", mob_damage, self.player.health);
                            }

                            // Collect XP from killed mobs
                            let xp_gained = self.creature_manager.take_xp();
                            if xp_gained > 0.0 {
                                self.player.add_experience(xp_gained);
                                log::info!("Gained {:.0} XP! Total: {:.0}, Level: {}", xp_gained, self.player.experience, self.player.level);
                            }

                            // Handle creeper explosions
                            for explosion in self.creature_manager.take_explosions() {
                                log::info!("Explosion at {:?}!", explosion.position);
                                // Destroy blocks in radius
                                let radius = explosion.radius as i32;
                                for dx in -radius..=radius {
                                    for dy in -radius..=radius {
                                        for dz in -radius..=radius {
                                            let dist = ((dx*dx + dy*dy + dz*dz) as f32).sqrt();
                                            if dist <= explosion.radius {
                                                let pos = glam::Vec3::new(
                                                    explosion.position.x + dx as f32,
                                                    explosion.position.y + dy as f32,
                                                    explosion.position.z + dz as f32,
                                                );
                                                let block = self.chunk_manager.get_block(pos);
                                                // Don't destroy bedrock or water
                                                if block != crate::world::BlockType::Bedrock && block != crate::world::BlockType::Water && block != crate::world::BlockType::Air {
                                                    self.chunk_manager.set_block(pos, crate::world::BlockType::Air);
                                                    // Spawn particles
                                                    self.renderer.particle_system.spawn_block_break(pos, block.particle_color());
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            // Update chunks around player
                            self.chunk_manager.update(
                                self.player.position,
                                &self.renderer.device,
                                &self.renderer.queue,
                            );

                            // Get selected block for highlight and sync mining progress
                            let selected_block = self.player.get_selected_block(&self.chunk_manager);
                            self.renderer.selection_renderer.mining_target = self.player.interaction.mining_target;
                            self.renderer.selection_renderer.mining_progress = self.player.interaction.mining_progress;

                            // Update chat message timers
                            self.renderer.ui_renderer.update_chat(delta_time);

                            // Toggle debug with F3
                            if self.input.is_key_just_pressed(winit::keyboard::KeyCode::F3) {
                                self.renderer.ui_renderer.show_debug = !self.renderer.ui_renderer.show_debug;
                            }

                            // Render
                            match self.renderer.render(
                                &self.render_pipeline,
                                &self.player.camera,
                                &self.chunk_manager,
                                &self.creature_manager,
                                selected_block,
                                self.player.selected_slot,
                                self.player.in_water,
                                self.player.health,
                                self.player.max_health,
                                self.player.hunger,
                                self.player.max_hunger,
                                self.player.level,
                                self.player.xp_progress(),
                                current_fps,
                                self.multiplayer.is_connected,
                            ) {
                                Ok(_) => {}
                                Err(wgpu::SurfaceError::Lost) => {
                                    let size = self.window.inner_size();
                                    self.renderer.resize(size.0, size.1);
                                }
                                Err(wgpu::SurfaceError::OutOfMemory) => {
                                    log::error!("Out of memory!");
                                    target.exit();
                                }
                                Err(e) => log::warn!("Render error: {:?}", e),
                            }

                            self.window.request_redraw();
                        }
                        _ => {}
                    },
                    Event::AboutToWait => {
                        self.window.request_redraw();
                    }
                    _ => {}
                }
            })
            .expect("Event loop failed");
    }
}
