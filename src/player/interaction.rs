use crate::engine::Camera;
use crate::world::{BlockType, ChunkManager};
use glam::Vec3;

pub struct BlockInteraction {
    pub reach: f32,
    pub selected_block: Option<(Vec3, Vec3)>, // (block_pos, face_normal)
    // Mining progress tracking
    pub mining_target: Option<Vec3>,
    pub mining_progress: f32, // 0.0 to 1.0
}

impl BlockInteraction {
    pub fn new() -> Self {
        Self {
            reach: 6.0,
            selected_block: None,
            mining_target: None,
            mining_progress: 0.0,
        }
    }

    /// Get the break time for a block type (in seconds)
    fn get_break_time(block_type: BlockType) -> f32 {
        match block_type {
            BlockType::Bedrock => 999.0, // Unbreakable
            BlockType::Stone | BlockType::Cobblestone => 1.5,
            BlockType::Dirt | BlockType::Grass | BlockType::Sand | BlockType::Gravel => 0.5,
            BlockType::Wood | BlockType::JungleWood => 2.0,
            BlockType::Leaves | BlockType::JungleLeaves | BlockType::Vine => 0.2,
            BlockType::Glass => 0.3,
            BlockType::CoalOre | BlockType::IronOre => 2.0,
            BlockType::GoldOre | BlockType::DiamondOre => 3.0,
            BlockType::Snow | BlockType::Ice => 0.4,
            BlockType::Brick => 2.0,
            BlockType::Cactus => 0.4,
            BlockType::Mushroom | BlockType::Torch => 0.0, // Instant
            BlockType::Pumpkin => 1.0,
            _ => 1.0,
        }
    }

    /// Update mining progress. Returns Some((pos, block_type)) if block was broken.
    pub fn update_mining(
        &mut self,
        camera: &Camera,
        chunk_manager: &mut ChunkManager,
        is_mining: bool,
        delta_time: f32,
    ) -> Option<(Vec3, BlockType)> {
        if !is_mining {
            // Reset mining progress when not holding click
            self.mining_target = None;
            self.mining_progress = 0.0;
            return None;
        }

        if let Some((block_pos, _)) = self.raycast(camera, chunk_manager) {
            let block = chunk_manager.get_block(block_pos);
            if block == BlockType::Bedrock || block == BlockType::Air {
                self.mining_target = None;
                self.mining_progress = 0.0;
                return None;
            }

            // Check if we're mining a different block
            if self.mining_target != Some(block_pos) {
                self.mining_target = Some(block_pos);
                self.mining_progress = 0.0;
            }

            // Increase mining progress
            let break_time = Self::get_break_time(block);
            if break_time <= 0.0 {
                // Instant break
                chunk_manager.set_block(block_pos, BlockType::Air);
                self.mining_target = None;
                self.mining_progress = 0.0;
                return Some((block_pos, block));
            }

            self.mining_progress += delta_time / break_time;

            if self.mining_progress >= 1.0 {
                // Block broken!
                chunk_manager.set_block(block_pos, BlockType::Air);
                self.mining_target = None;
                self.mining_progress = 0.0;
                log::info!("Mined block at {:?}", block_pos);
                return Some((block_pos, block));
            }
        } else {
            // Looking at nothing, reset
            self.mining_target = None;
            self.mining_progress = 0.0;
        }

        None
    }

    pub fn raycast(&self, camera: &Camera, chunk_manager: &ChunkManager) -> Option<(Vec3, Vec3)> {
        let origin = camera.position;
        let direction = camera.forward();

        // DDA-style raycast with finer steps
        let step = 0.02;
        let max_steps = (self.reach / step) as i32;

        let mut last_air_pos = origin;

        for i in 0..max_steps {
            let t = i as f32 * step;
            let pos = origin + direction * t;
            let block_pos = Vec3::new(
                pos.x.floor(),
                pos.y.floor(),
                pos.z.floor(),
            );

            let block = chunk_manager.get_block(block_pos);
            if block.is_solid() {
                // Calculate face normal from last air position
                let face_normal = self.calculate_face_normal(last_air_pos, block_pos);
                return Some((block_pos, face_normal));
            }

            last_air_pos = pos;
        }

        None
    }

    fn calculate_face_normal(&self, from: Vec3, block_pos: Vec3) -> Vec3 {
        let center = block_pos + Vec3::splat(0.5);
        let diff = from - center;

        // Find the dominant axis
        let abs_diff = diff.abs();
        if abs_diff.x > abs_diff.y && abs_diff.x > abs_diff.z {
            Vec3::new(diff.x.signum(), 0.0, 0.0)
        } else if abs_diff.y > abs_diff.z {
            Vec3::new(0.0, diff.y.signum(), 0.0)
        } else {
            Vec3::new(0.0, 0.0, diff.z.signum())
        }
    }

    /// Attempts to break a block. Returns Some((position, block_type)) if successful.
    pub fn try_break_block(&mut self, camera: &Camera, chunk_manager: &mut ChunkManager) -> Option<(Vec3, BlockType)> {
        if let Some((block_pos, _)) = self.raycast(camera, chunk_manager) {
            // Don't break bedrock
            let block = chunk_manager.get_block(block_pos);
            if block == BlockType::Bedrock {
                return None;
            }

            chunk_manager.set_block(block_pos, BlockType::Air);
            log::info!("Broke block at {:?}", block_pos);
            return Some((block_pos, block));
        }
        None
    }

    pub fn try_place_block(
        &mut self,
        camera: &Camera,
        chunk_manager: &mut ChunkManager,
        block_type: BlockType,
    ) -> Option<Vec3> {
        if let Some((block_pos, face_normal)) = self.raycast(camera, chunk_manager) {
            let place_pos = block_pos + face_normal;

            // Check if placement position is valid (not inside player)
            let player_pos = camera.position - Vec3::new(0.0, 1.6, 0.0); // Approximate player feet
            let player_min = player_pos - Vec3::new(0.3, 0.0, 0.3);
            let player_max = player_pos + Vec3::new(0.3, 1.8, 0.3);

            // Don't place block where player is
            if place_pos.x >= player_min.x - 1.0 && place_pos.x <= player_max.x &&
               place_pos.y >= player_min.y - 1.0 && place_pos.y <= player_max.y &&
               place_pos.z >= player_min.z - 1.0 && place_pos.z <= player_max.z {
                // More precise check
                let block_min = place_pos;
                let block_max = place_pos + Vec3::ONE;

                if block_max.x > player_min.x && block_min.x < player_max.x &&
                   block_max.y > player_min.y && block_min.y < player_max.y &&
                   block_max.z > player_min.z && block_min.z < player_max.z {
                    return None;
                }
            }

            // Check if there's already a solid block there
            let existing = chunk_manager.get_block(place_pos);
            if existing.is_solid() {
                return None;
            }

            chunk_manager.set_block(place_pos, block_type);
            log::info!("Placed {:?} at {:?}", block_type, place_pos);
            return Some(place_pos);
        }
        None
    }

    pub fn update_selection(&mut self, camera: &Camera, chunk_manager: &ChunkManager) {
        self.selected_block = self.raycast(camera, chunk_manager);
    }
}

impl Default for BlockInteraction {
    fn default() -> Self {
        Self::new()
    }
}
