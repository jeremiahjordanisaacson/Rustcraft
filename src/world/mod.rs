mod block;
pub mod chunk;
mod chunk_manager;
pub mod chunk_mesher;
mod creatures;
mod worldgen;

pub use block::{Block, BlockType};
pub use chunk::{Chunk, ChunkMesh, Face};
pub use chunk_manager::ChunkManager;
pub use chunk_mesher::{BlockVertex, ChunkMesher};
pub use creatures::{Creature, CreatureManager, CreatureType, CreatureInstance, CreatureVertex, Explosion};
pub use worldgen::WorldGenerator;

pub const CHUNK_SIZE: usize = 32;
pub const CHUNK_SIZE_I32: i32 = CHUNK_SIZE as i32;
pub const CHUNK_SIZE_F32: f32 = CHUNK_SIZE as f32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChunkPos {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl ChunkPos {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    pub fn from_world_pos(pos: glam::Vec3) -> Self {
        Self {
            x: (pos.x / CHUNK_SIZE_F32).floor() as i32,
            y: (pos.y / CHUNK_SIZE_F32).floor() as i32,
            z: (pos.z / CHUNK_SIZE_F32).floor() as i32,
        }
    }

    pub fn world_pos(&self) -> glam::Vec3 {
        glam::Vec3::new(
            self.x as f32 * CHUNK_SIZE_F32,
            self.y as f32 * CHUNK_SIZE_F32,
            self.z as f32 * CHUNK_SIZE_F32,
        )
    }

    pub fn distance_squared(&self, other: &ChunkPos) -> i32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        dx * dx + dy * dy + dz * dz
    }
}
