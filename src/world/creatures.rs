use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use rand::Rng;

const MAX_CREATURES: usize = 100;
const MAX_HOSTILE: usize = 30;
const SPAWN_RADIUS: f32 = 48.0;
const DESPAWN_RADIUS: f32 = 80.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CreatureType {
    // Passive mobs
    Pig,
    Sheep,
    Chicken,
    Cow,
    // Hostile mobs (spawn at night)
    Zombie,
    Skeleton,
    Spider,
    Creeper,
}

impl CreatureType {
    pub fn is_hostile(&self) -> bool {
        matches!(self, CreatureType::Zombie | CreatureType::Skeleton | CreatureType::Spider | CreatureType::Creeper)
    }

    pub fn damage(&self) -> f32 {
        match self {
            CreatureType::Zombie => 3.0,
            CreatureType::Skeleton => 4.0,
            CreatureType::Spider => 2.0,
            CreatureType::Creeper => 0.0, // Creeper doesn't melee, it explodes
            _ => 0.0,
        }
    }

    pub fn speed(&self) -> f32 {
        match self {
            CreatureType::Zombie => 2.5,
            CreatureType::Skeleton => 2.0,
            CreatureType::Spider => 4.0,
            CreatureType::Creeper => 1.8,
            CreatureType::Chicken => 2.5,
            _ => 1.5,
        }
    }

    pub fn health(&self) -> f32 {
        match self {
            CreatureType::Zombie => 20.0,
            CreatureType::Skeleton => 16.0,
            CreatureType::Spider => 16.0,
            CreatureType::Creeper => 20.0,
            _ => 10.0,
        }
    }

    pub fn xp_drop(&self) -> f32 {
        match self {
            CreatureType::Zombie => 5.0,
            CreatureType::Skeleton => 5.0,
            CreatureType::Spider => 5.0,
            CreatureType::Creeper => 5.0,
            CreatureType::Pig => 1.0,
            CreatureType::Sheep => 1.0,
            CreatureType::Cow => 1.0,
            CreatureType::Chicken => 1.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Creature {
    pub position: Vec3,
    pub velocity: Vec3,
    pub creature_type: CreatureType,
    pub yaw: f32,
    pub health: f32,
    wander_timer: f32,
    wander_direction: Vec3,
    attack_cooldown: f32,
    hurt_flash: f32,
    pub fuse_timer: f32,      // For creepers: time until explosion
    pub is_fusing: bool,      // For creepers: actively about to explode
}

impl Creature {
    pub fn new(position: Vec3, creature_type: CreatureType) -> Self {
        Self {
            position,
            velocity: Vec3::ZERO,
            creature_type,
            yaw: 0.0,
            health: creature_type.health(),
            wander_timer: 0.0,
            wander_direction: Vec3::ZERO,
            attack_cooldown: 0.0,
            hurt_flash: 0.0,
            fuse_timer: 1.5, // 1.5 seconds fuse time
            is_fusing: false,
        }
    }

    pub fn color(&self) -> [f32; 3] {
        match self.creature_type {
            CreatureType::Pig => [0.95, 0.7, 0.7],       // Pink
            CreatureType::Sheep => [0.9, 0.9, 0.9],      // White
            CreatureType::Chicken => [1.0, 1.0, 0.8],    // Light yellow
            CreatureType::Cow => [0.4, 0.25, 0.15],      // Brown
            CreatureType::Zombie => [0.3, 0.5, 0.3],     // Green
            CreatureType::Skeleton => [0.85, 0.85, 0.8], // Bone white
            CreatureType::Spider => [0.2, 0.15, 0.1],    // Dark brown
            CreatureType::Creeper => [0.2, 0.7, 0.2],    // Bright green
        }
    }

    pub fn take_damage(&mut self, amount: f32) {
        self.health -= amount;
    }

    pub fn is_dead(&self) -> bool {
        self.health <= 0.0
    }
}

/// Explosion event for creepers
#[derive(Debug, Clone)]
pub struct Explosion {
    pub position: Vec3,
    pub radius: f32,
    pub damage: f32,
}

pub struct CreatureManager {
    pub creatures: Vec<Creature>,
    spawn_timer: f32,
    hostile_spawn_timer: f32,
    pub player_damage_queue: Vec<f32>,
    pub xp_queue: Vec<f32>,
    pub explosion_queue: Vec<Explosion>,
}

impl CreatureManager {
    pub fn new() -> Self {
        Self {
            creatures: Vec::with_capacity(MAX_CREATURES),
            spawn_timer: 0.0,
            hostile_spawn_timer: 0.0,
            player_damage_queue: Vec::new(),
            xp_queue: Vec::new(),
            explosion_queue: Vec::new(),
        }
    }

    /// Returns damage dealt to player this frame
    pub fn take_player_damage(&mut self) -> f32 {
        let total: f32 = self.player_damage_queue.iter().sum();
        self.player_damage_queue.clear();
        total
    }

    /// Returns XP earned this frame
    pub fn take_xp(&mut self) -> f32 {
        let total: f32 = self.xp_queue.iter().sum();
        self.xp_queue.clear();
        total
    }

    /// Returns explosions that happened this frame
    pub fn take_explosions(&mut self) -> Vec<Explosion> {
        std::mem::take(&mut self.explosion_queue)
    }

    fn is_night(time_of_day: f32) -> bool {
        // Night is roughly 0.75 to 0.25 (wrapping around midnight at 0.0)
        time_of_day > 0.75 || time_of_day < 0.25
    }

    fn hostile_count(&self) -> usize {
        self.creatures.iter().filter(|c| c.creature_type.is_hostile()).count()
    }

    pub fn update(&mut self, delta_time: f32, player_pos: Vec3, time_of_day: f32, get_height: impl Fn(f32, f32) -> f32) {
        let mut rng = rand::thread_rng();
        let is_night = Self::is_night(time_of_day);

        // Spawn passive creatures during day
        self.spawn_timer += delta_time;
        if self.spawn_timer >= 2.0 && self.creatures.len() < MAX_CREATURES {
            self.spawn_timer = 0.0;

            let angle = rng.gen_range(0.0..std::f32::consts::TAU);
            let dist = rng.gen_range(SPAWN_RADIUS * 0.5..SPAWN_RADIUS);
            let spawn_x = player_pos.x + angle.cos() * dist;
            let spawn_z = player_pos.z + angle.sin() * dist;
            let spawn_y = get_height(spawn_x, spawn_z);

            if spawn_y > 62.0 && spawn_y < 100.0 {
                let creature_type = match rng.gen_range(0..4) {
                    0 => CreatureType::Pig,
                    1 => CreatureType::Sheep,
                    2 => CreatureType::Chicken,
                    _ => CreatureType::Cow,
                };

                self.creatures.push(Creature::new(
                    Vec3::new(spawn_x, spawn_y + 0.5, spawn_z),
                    creature_type,
                ));
            }
        }

        // Spawn hostile mobs at night
        self.hostile_spawn_timer += delta_time;
        if is_night && self.hostile_spawn_timer >= 3.0 && self.hostile_count() < MAX_HOSTILE {
            self.hostile_spawn_timer = 0.0;

            let angle = rng.gen_range(0.0..std::f32::consts::TAU);
            let dist = rng.gen_range(SPAWN_RADIUS * 0.6..SPAWN_RADIUS);
            let spawn_x = player_pos.x + angle.cos() * dist;
            let spawn_z = player_pos.z + angle.sin() * dist;
            let spawn_y = get_height(spawn_x, spawn_z);

            if spawn_y > 50.0 && spawn_y < 100.0 {
                let creature_type = match rng.gen_range(0..4) {
                    0 => CreatureType::Zombie,
                    1 => CreatureType::Skeleton,
                    2 => CreatureType::Spider,
                    _ => CreatureType::Creeper,
                };

                self.creatures.push(Creature::new(
                    Vec3::new(spawn_x, spawn_y + 0.5, spawn_z),
                    creature_type,
                ));
            }
        }

        // Update creatures
        for creature in &mut self.creatures {
            // Update timers
            creature.attack_cooldown = (creature.attack_cooldown - delta_time).max(0.0);
            creature.hurt_flash = (creature.hurt_flash - delta_time).max(0.0);

            let speed = creature.creature_type.speed();
            let to_player = player_pos - creature.position;
            let dist_to_player = to_player.length();

            // Hostile AI: chase player
            if creature.creature_type.is_hostile() {
                // Skeletons try to keep distance, zombies/spiders rush in
                let ideal_dist = match creature.creature_type {
                    CreatureType::Skeleton => 12.0,
                    _ => 2.0,
                };

                if dist_to_player < 32.0 {
                    // Chase/attack mode
                    let chase_dir = Vec3::new(to_player.x, 0.0, to_player.z).normalize_or_zero();

                    if creature.creature_type == CreatureType::Skeleton && dist_to_player < ideal_dist {
                        // Back away
                        creature.wander_direction = -chase_dir;
                    } else if dist_to_player > 2.5 {
                        // Chase
                        creature.wander_direction = chase_dir;
                    } else {
                        creature.wander_direction = Vec3::ZERO;
                    }

                    // Face player
                    creature.yaw = chase_dir.z.atan2(chase_dir.x);

                    // Creeper special behavior
                    if creature.creature_type == CreatureType::Creeper {
                        if dist_to_player < 3.0 {
                            // Start fusing when close
                            creature.is_fusing = true;
                            creature.wander_direction = Vec3::ZERO; // Stop moving
                        } else {
                            // Cancel fuse if player moves away
                            creature.is_fusing = false;
                            creature.fuse_timer = 1.5;
                        }
                    } else {
                        // Normal attack if close enough (non-creeper)
                        if dist_to_player < 2.5 && creature.attack_cooldown <= 0.0 {
                            self.player_damage_queue.push(creature.creature_type.damage());
                            creature.attack_cooldown = 1.0;
                        }
                    }
                } else {
                    // Wander when player is far
                    creature.wander_timer -= delta_time;
                    if creature.wander_timer <= 0.0 {
                        creature.wander_timer = rng.gen_range(2.0..5.0);
                        if rng.gen_bool(0.6) {
                            let angle = rng.gen_range(0.0..std::f32::consts::TAU);
                            creature.wander_direction = Vec3::new(angle.cos(), 0.0, angle.sin());
                            creature.yaw = angle;
                        } else {
                            creature.wander_direction = Vec3::ZERO;
                        }
                    }
                }
            } else {
                // Passive mob AI: wander and flee if attacked
                creature.wander_timer -= delta_time;
                if creature.wander_timer <= 0.0 {
                    creature.wander_timer = rng.gen_range(2.0..6.0);
                    if rng.gen_bool(0.7) {
                        let angle = rng.gen_range(0.0..std::f32::consts::TAU);
                        creature.wander_direction = Vec3::new(angle.cos(), 0.0, angle.sin());
                        creature.yaw = angle;
                    } else {
                        creature.wander_direction = Vec3::ZERO;
                    }
                }
            }

            // Apply movement
            creature.velocity.x = creature.wander_direction.x * speed;
            creature.velocity.z = creature.wander_direction.z * speed;

            // Gravity
            creature.velocity.y -= 20.0 * delta_time;

            // Apply velocity
            creature.position += creature.velocity * delta_time;

            // Ground collision
            let ground_y = get_height(creature.position.x, creature.position.z) + 0.5;
            if creature.position.y < ground_y {
                creature.position.y = ground_y;
                creature.velocity.y = 0.0;

                // Spiders and chickens can jump
                let should_jump = matches!(creature.creature_type, CreatureType::Chicken) && rng.gen_bool(0.02)
                    || matches!(creature.creature_type, CreatureType::Spider) && rng.gen_bool(0.05);
                if should_jump {
                    creature.velocity.y = 6.0;
                }
            }
        }

        // Handle creeper fuse and explosion
        let mut exploded_indices = Vec::new();
        for (i, creature) in self.creatures.iter_mut().enumerate() {
            if creature.creature_type == CreatureType::Creeper && creature.is_fusing {
                creature.fuse_timer -= delta_time;
                creature.hurt_flash = 0.5; // Flash while fusing

                if creature.fuse_timer <= 0.0 {
                    // BOOM!
                    let dist_to_player = (creature.position - player_pos).length();
                    let explosion_radius = 4.0;

                    // Queue explosion for block destruction
                    self.explosion_queue.push(Explosion {
                        position: creature.position,
                        radius: explosion_radius,
                        damage: 25.0,
                    });

                    // Damage player if in range
                    if dist_to_player < explosion_radius {
                        let damage = 25.0 * (1.0 - dist_to_player / explosion_radius);
                        self.player_damage_queue.push(damage);
                    }

                    exploded_indices.push(i);
                }
            }
        }

        // Remove exploded creepers (iterate in reverse to preserve indices)
        for i in exploded_indices.into_iter().rev() {
            self.creatures.remove(i);
        }

        // Burn hostile mobs during day (they take damage and despawn)
        if !is_night {
            for creature in &mut self.creatures {
                if creature.creature_type.is_hostile() {
                    // Burn damage during day
                    creature.health -= delta_time * 5.0;
                    creature.hurt_flash = 0.2;
                }
            }
        }

        // Collect XP from dying creatures and remove dead ones
        self.creatures.retain(|c| {
            if c.is_dead() {
                self.xp_queue.push(c.creature_type.xp_drop());
                false
            } else {
                true
            }
        });

        // Despawn creatures too far from player
        self.creatures.retain(|c| {
            let dist = (c.position - player_pos).length();
            dist < DESPAWN_RADIUS
        });
    }

    /// Attack creature at position, returns true if hit
    pub fn attack_at(&mut self, pos: Vec3, damage: f32, radius: f32) -> bool {
        let mut hit = false;
        for creature in &mut self.creatures {
            let dist = (creature.position - pos).length();
            if dist < radius {
                creature.take_damage(damage);
                creature.hurt_flash = 0.3;
                // Knockback
                let knockback = (creature.position - pos).normalize_or_zero() * 5.0;
                creature.velocity.x = knockback.x;
                creature.velocity.z = knockback.z;
                creature.velocity.y = 3.0;
                hit = true;
            }
        }
        hit
    }
}

impl Default for CreatureManager {
    fn default() -> Self {
        Self::new()
    }
}

// Creature rendering data
#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct CreatureVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 3],
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct CreatureInstance {
    pub model_matrix: [[f32; 4]; 4],
    pub color: [f32; 4],
}
