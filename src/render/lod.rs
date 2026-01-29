use crate::world::ChunkPos;
use glam::Vec3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LodLevel {
    Full = 0,    // 0-64 blocks
    Half = 1,    // 64-128 blocks
    Quarter = 2, // 128-256 blocks
    Octree = 3,  // 256+ blocks
}

impl LodLevel {
    pub fn from_distance(distance: f32) -> Self {
        if distance < 64.0 {
            LodLevel::Full
        } else if distance < 128.0 {
            LodLevel::Half
        } else if distance < 256.0 {
            LodLevel::Quarter
        } else {
            LodLevel::Octree
        }
    }

    pub fn block_scale(&self) -> u32 {
        match self {
            LodLevel::Full => 1,
            LodLevel::Half => 2,
            LodLevel::Quarter => 4,
            LodLevel::Octree => 8,
        }
    }
}

pub struct LodSystem {
    pub lod_distances: [f32; 4],
}

impl LodSystem {
    pub fn new() -> Self {
        Self {
            lod_distances: [64.0, 128.0, 256.0, 512.0],
        }
    }

    pub fn get_lod_level(&self, camera_pos: Vec3, chunk_pos: &ChunkPos) -> LodLevel {
        let chunk_center = chunk_pos.world_pos() + Vec3::splat(16.0);
        let distance = camera_pos.distance(chunk_center);
        LodLevel::from_distance(distance)
    }

    pub fn should_update_mesh(&self, camera_pos: Vec3, chunk_pos: &ChunkPos, current_lod: LodLevel) -> bool {
        let new_lod = self.get_lod_level(camera_pos, chunk_pos);
        new_lod != current_lod
    }
}

impl Default for LodSystem {
    fn default() -> Self {
        Self::new()
    }
}
