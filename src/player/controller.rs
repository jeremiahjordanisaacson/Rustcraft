use crate::engine::{Camera, InputHandler};
use crate::player::BlockInteraction;
use crate::render::ParticleSystem;
use crate::utils::AABB;
use crate::world::{BlockType, ChunkManager};
use glam::Vec3;
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

/// The block types available in the hotbar for placement
pub const HOTBAR_BLOCKS: [BlockType; 9] = [
    BlockType::Cobblestone,
    BlockType::Stone,
    BlockType::Brick,
    BlockType::Wood,
    BlockType::Glass,
    BlockType::TNT,
    BlockType::Torch,
    BlockType::Obsidian,
    BlockType::Bookshelf,
];

#[derive(Debug, Clone)]
pub enum BlockChange {
    Break { position: [i32; 3] },
    Place { position: [i32; 3], block_type: u8 },
}

pub struct Player {
    pub position: Vec3,
    pub velocity: Vec3,
    pub camera: Camera,
    pub on_ground: bool,
    pub in_water: bool,
    pub selected_slot: usize,
    pub health: f32,
    pub max_health: f32,
    pub hunger: f32,
    pub max_hunger: f32,
    pub saturation: f32,
    pub experience: f32,
    pub level: u32,
    pub interaction: BlockInteraction,
    pub pending_block_changes: Vec<BlockChange>,

    // Fall damage tracking
    fall_start_y: f32,
    was_on_ground: bool,

    // Hunger/regen timers
    hunger_timer: f32,
    regen_timer: f32,

    // Player dimensions
    width: f32,
    height: f32,
    eye_height: f32,

    // Physics
    gravity: f32,
    jump_velocity: f32,
    walk_speed: f32,
    sprint_speed: f32,
    swim_speed: f32,
    water_gravity: f32,
}

impl Player {
    pub fn new(position: Vec3) -> Self {
        Self {
            position,
            velocity: Vec3::ZERO,
            camera: Camera::new(position + Vec3::new(0.0, 1.6, 0.0), 16.0 / 9.0),
            on_ground: false,
            in_water: false,
            selected_slot: 0,
            health: 20.0,
            max_health: 20.0,
            hunger: 20.0,
            max_hunger: 20.0,
            saturation: 5.0,
            experience: 0.0,
            level: 0,
            interaction: BlockInteraction::new(),
            pending_block_changes: Vec::new(),
            fall_start_y: position.y,
            was_on_ground: true,
            hunger_timer: 0.0,
            regen_timer: 0.0,
            width: 0.6,
            height: 1.8,
            eye_height: 1.6,
            gravity: 28.0,
            jump_velocity: 9.0,
            walk_speed: 5.0,
            sprint_speed: 8.0,
            swim_speed: 4.0,
            water_gravity: 4.0,
        }
    }

    pub fn update(&mut self, input: &InputHandler, dt: f32, chunk_manager: &mut ChunkManager, particle_system: &mut ParticleSystem) {
        // Camera rotation - Minecraft-style (non-inverted)
        // Screen Y increases downward, so negate pitch for: mouse up = look up
        let (delta_yaw, delta_pitch) = input.mouse_delta();
        self.camera.rotate(delta_yaw, -delta_pitch);

        // Check if player is in water
        let head_pos = self.position + Vec3::new(0.0, self.eye_height, 0.0);
        let feet_pos = self.position + Vec3::new(0.0, 0.4, 0.0);
        let head_block = chunk_manager.get_block(head_pos);
        let feet_block = chunk_manager.get_block(feet_pos);
        self.in_water = head_block == BlockType::Water || feet_block == BlockType::Water;

        // Calculate movement direction
        let movement = input.movement_vector();
        let base_speed = if self.in_water {
            self.swim_speed
        } else if input.is_sprinting() {
            self.sprint_speed
        } else {
            self.walk_speed
        };

        // Get camera forward/right vectors
        let forward = Vec3::new(
            self.camera.yaw.cos(),
            0.0,
            self.camera.yaw.sin(),
        ).normalize();
        let right = Vec3::new(
            (self.camera.yaw - std::f32::consts::FRAC_PI_2).cos(),
            0.0,
            (self.camera.yaw - std::f32::consts::FRAC_PI_2).sin(),
        ).normalize();

        // Apply horizontal movement
        let move_dir = forward * -movement.z + right * movement.x;
        if move_dir.length_squared() > 0.0 {
            let move_dir = move_dir.normalize() * base_speed;
            self.velocity.x = move_dir.x;
            self.velocity.z = move_dir.z;
        } else {
            // Friction (more in water)
            let friction: f32 = if self.in_water { 0.9 } else { 0.8 };
            self.velocity.x *= friction.powf(dt * 60.0);
            self.velocity.z *= friction.powf(dt * 60.0);
        }

        // Swimming / Jumping
        // Check if at water surface (feet in water but head out)
        let at_water_surface = feet_block == BlockType::Water && head_block != BlockType::Water;

        if self.in_water {
            // Swimming controls
            if input.is_jumping() {
                if at_water_surface {
                    // Jump out of water like Minecraft
                    self.velocity.y = self.jump_velocity * 0.8;
                } else {
                    // Swim up
                    self.velocity.y = self.swim_speed;
                }
            } else if input.is_sneaking() {
                // Swim down
                self.velocity.y = -self.swim_speed;
            } else {
                // Slow sink in water
                self.velocity.y -= self.water_gravity * dt;
                // Water drag
                self.velocity.y *= 0.95_f32.powf(dt * 60.0);
            }
        } else {
            // Normal jumping on ground
            if input.is_jumping() && self.on_ground {
                self.velocity.y = self.jump_velocity;
                self.on_ground = false;
            }

            // Normal gravity
            if !self.on_ground {
                self.velocity.y -= self.gravity * dt;
            }
        }

        // Clamp vertical velocity
        self.velocity.y = self.velocity.y.clamp(-50.0, 20.0);

        // Apply velocity with collision detection
        self.move_with_collision(dt, chunk_manager);

        // Update camera position
        self.camera.set_position(self.position + Vec3::new(0.0, self.eye_height, 0.0));

        // Fall damage calculation
        if !self.was_on_ground && !self.in_water {
            // Track the highest point during fall
            if self.position.y > self.fall_start_y {
                self.fall_start_y = self.position.y;
            }
        }

        // Check for landing
        if self.on_ground && !self.was_on_ground && !self.in_water {
            let fall_distance = self.fall_start_y - self.position.y;
            // Minecraft: fall damage starts after 3 blocks, 1 damage per block after that
            if fall_distance > 3.0 {
                let damage = fall_distance - 3.0;
                self.health = (self.health - damage).max(0.0);
                log::info!("Fall damage! Fell {:.1} blocks, took {:.1} damage. Health: {:.1}",
                    fall_distance, damage, self.health);
            }
        }

        // Reset fall tracking when leaving ground or entering water
        if self.on_ground || self.in_water {
            self.fall_start_y = self.position.y;
        }
        self.was_on_ground = self.on_ground || self.in_water;

        // Hunger system
        self.hunger_timer += dt;
        let hunger_rate = if input.is_sprinting() && move_dir.length_squared() > 0.0 {
            4.0 // Faster hunger when sprinting
        } else if move_dir.length_squared() > 0.0 {
            1.0 // Normal hunger when moving
        } else {
            0.5 // Slow hunger when idle
        };

        // Drain saturation first, then hunger
        if self.hunger_timer >= 4.0 {
            self.hunger_timer = 0.0;
            if self.saturation > 0.0 {
                self.saturation = (self.saturation - 0.5).max(0.0);
            } else {
                self.hunger = (self.hunger - hunger_rate * 0.5).max(0.0);
            }
        }

        // Health regeneration when hunger is high
        if self.hunger >= 18.0 && self.health < self.max_health {
            self.regen_timer += dt;
            if self.regen_timer >= 0.5 {
                self.regen_timer = 0.0;
                self.health = (self.health + 1.0).min(self.max_health);
            }
        } else {
            self.regen_timer = 0.0;
        }

        // Starvation damage when hunger is 0
        if self.hunger <= 0.0 {
            self.hunger_timer += dt;
            if self.hunger_timer >= 4.0 {
                self.hunger_timer = 0.0;
                self.health = (self.health - 1.0).max(1.0); // Don't kill on starvation
            }
        }

        // Can't sprint when hungry
        let actual_speed = if self.hunger < 6.0 && input.is_sprinting() {
            self.walk_speed // Too hungry to sprint
        } else {
            base_speed
        };
        let _ = actual_speed; // Will use in future update

        // Respawn if dead
        if self.health <= 0.0 {
            self.position = Vec3::new(0.0, 80.0, 0.0);
            self.velocity = Vec3::ZERO;
            self.health = self.max_health;
            self.hunger = self.max_hunger;
            self.saturation = 5.0;
            // Lose some XP on death
            self.experience = (self.experience * 0.5).max(0.0);
            while self.level > 0 && self.experience < Self::xp_for_level(self.level) {
                self.level -= 1;
            }
            self.fall_start_y = self.position.y;
            log::info!("Player respawned! Lost some XP.");
        }

        // Hotbar slot selection with number keys
        if input.is_key_just_pressed(KeyCode::Digit1) { self.selected_slot = 0; }
        if input.is_key_just_pressed(KeyCode::Digit2) { self.selected_slot = 1; }
        if input.is_key_just_pressed(KeyCode::Digit3) { self.selected_slot = 2; }
        if input.is_key_just_pressed(KeyCode::Digit4) { self.selected_slot = 3; }
        if input.is_key_just_pressed(KeyCode::Digit5) { self.selected_slot = 4; }
        if input.is_key_just_pressed(KeyCode::Digit6) { self.selected_slot = 5; }
        if input.is_key_just_pressed(KeyCode::Digit7) { self.selected_slot = 6; }
        if input.is_key_just_pressed(KeyCode::Digit8) { self.selected_slot = 7; }
        if input.is_key_just_pressed(KeyCode::Digit9) { self.selected_slot = 8; }

        // Scroll wheel hotbar selection
        let scroll = input.scroll_delta();
        if scroll > 0.5 {
            // Scroll up - previous slot
            self.selected_slot = if self.selected_slot == 0 { 8 } else { self.selected_slot - 1 };
        } else if scroll < -0.5 {
            // Scroll down - next slot
            self.selected_slot = (self.selected_slot + 1) % 9;
        }

        // Block interaction - mining with progress
        let is_mining = input.is_mouse_button_pressed(MouseButton::Left);
        if let Some((pos, block_type)) = self.interaction.update_mining(&self.camera, chunk_manager, is_mining, dt) {
            // Block was broken - spawn particles
            particle_system.spawn_block_break(pos, block_type.particle_color());
            // Queue block change for network sync
            self.pending_block_changes.push(BlockChange::Break {
                position: [pos.x as i32, pos.y as i32, pos.z as i32],
            });
            // Gain XP from mining ores
            let xp = block_type.xp_drop();
            if xp > 0.0 {
                self.add_experience(xp);
            }
        }

        // Block placing
        if input.is_mouse_button_just_pressed(MouseButton::Right) {
            let block_to_place = HOTBAR_BLOCKS[self.selected_slot];
            if let Some(pos) = self.interaction.try_place_block(&self.camera, chunk_manager, block_to_place) {
                // Queue block change for network sync
                self.pending_block_changes.push(BlockChange::Place {
                    position: [pos.x as i32, pos.y as i32, pos.z as i32],
                    block_type: block_to_place.to_u8(),
                });
            }
        }
    }

    pub fn take_block_changes(&mut self) -> Vec<BlockChange> {
        std::mem::take(&mut self.pending_block_changes)
    }

    /// XP required to reach a given level (Minecraft-style formula)
    pub fn xp_for_level(level: u32) -> f32 {
        if level <= 16 {
            (level * level + 6 * level) as f32
        } else if level <= 31 {
            (2.5 * (level * level) as f32 - 40.5 * level as f32 + 360.0)
        } else {
            (4.5 * (level * level) as f32 - 162.5 * level as f32 + 2220.0)
        }
    }

    /// Add experience points and handle leveling up
    pub fn add_experience(&mut self, amount: f32) {
        self.experience += amount;

        // Check for level up
        while self.experience >= Self::xp_for_level(self.level + 1) {
            self.level += 1;
            log::info!("Level up! Now level {}", self.level);
        }
    }

    /// Get XP progress within current level (0.0 to 1.0)
    pub fn xp_progress(&self) -> f32 {
        let current_level_xp = Self::xp_for_level(self.level);
        let next_level_xp = Self::xp_for_level(self.level + 1);
        let xp_in_level = self.experience - current_level_xp;
        let xp_needed = next_level_xp - current_level_xp;
        (xp_in_level / xp_needed).clamp(0.0, 1.0)
    }

    fn move_with_collision(&mut self, dt: f32, chunk_manager: &ChunkManager) {
        let delta = self.velocity * dt;

        // Move on each axis separately for proper collision response
        // X axis
        self.position.x += delta.x;
        if self.check_collision(chunk_manager) {
            self.position.x -= delta.x;
            self.velocity.x = 0.0;
        }

        // Y axis
        self.position.y += delta.y;
        if self.check_collision(chunk_manager) {
            self.position.y -= delta.y;
            if self.velocity.y < 0.0 {
                self.on_ground = true;
            }
            self.velocity.y = 0.0;
        } else {
            self.on_ground = false;
        }

        // Z axis
        self.position.z += delta.z;
        if self.check_collision(chunk_manager) {
            self.position.z -= delta.z;
            self.velocity.z = 0.0;
        }
    }

    fn check_collision(&self, chunk_manager: &ChunkManager) -> bool {
        let player_aabb = self.get_aabb();

        // Check all blocks the player might be intersecting
        let min_block = Vec3::new(
            (player_aabb.min.x - 0.5).floor(),
            (player_aabb.min.y - 0.5).floor(),
            (player_aabb.min.z - 0.5).floor(),
        );
        let max_block = Vec3::new(
            (player_aabb.max.x + 0.5).ceil(),
            (player_aabb.max.y + 0.5).ceil(),
            (player_aabb.max.z + 0.5).ceil(),
        );

        for y in (min_block.y as i32)..=(max_block.y as i32) {
            for z in (min_block.z as i32)..=(max_block.z as i32) {
                for x in (min_block.x as i32)..=(max_block.x as i32) {
                    let block_pos = Vec3::new(x as f32, y as f32, z as f32);
                    let block = chunk_manager.get_block(block_pos);

                    if block.is_collidable() {
                        let block_aabb = AABB::new(
                            block_pos,
                            block_pos + Vec3::ONE,
                        );

                        if player_aabb.intersects(&block_aabb) {
                            return true;
                        }
                    }
                }
            }
        }

        false
    }

    fn get_aabb(&self) -> AABB {
        let half_width = self.width / 2.0;
        AABB::new(
            Vec3::new(
                self.position.x - half_width,
                self.position.y,
                self.position.z - half_width,
            ),
            Vec3::new(
                self.position.x + half_width,
                self.position.y + self.height,
                self.position.z + half_width,
            ),
        )
    }

    pub fn get_selected_block(&self, chunk_manager: &ChunkManager) -> Option<Vec3> {
        self.interaction.raycast(&self.camera, chunk_manager)
            .map(|(block_pos, _)| block_pos)
    }
}
