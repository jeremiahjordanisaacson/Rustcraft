use crate::utils::AABB;
use crate::world::{BlockType, ChunkPos, CHUNK_SIZE, CHUNK_SIZE_F32};

pub struct ChunkMesh {
    pub vertex_buffer: wgpu::Buffer,
    pub index_buffer: wgpu::Buffer,
    pub index_count: u32,
}

pub struct Chunk {
    pub pos: ChunkPos,
    pub blocks: Vec<BlockType>,
    pub mesh: Option<ChunkMesh>,
    pub dirty: bool,
    pub aabb: AABB,
}

impl Chunk {
    pub fn new(pos: ChunkPos) -> Self {
        let world_pos = pos.world_pos();
        let aabb = AABB::new(
            world_pos,
            world_pos + glam::Vec3::splat(CHUNK_SIZE_F32),
        );

        Self {
            pos,
            blocks: vec![BlockType::Air; CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE],
            mesh: None,
            dirty: true,
            aabb,
        }
    }

    #[inline]
    pub fn index(x: usize, y: usize, z: usize) -> usize {
        x + y * CHUNK_SIZE + z * CHUNK_SIZE * CHUNK_SIZE
    }

    #[inline]
    pub fn get_block(&self, x: usize, y: usize, z: usize) -> BlockType {
        if x >= CHUNK_SIZE || y >= CHUNK_SIZE || z >= CHUNK_SIZE {
            return BlockType::Air;
        }
        self.blocks[Self::index(x, y, z)]
    }

    #[inline]
    pub fn set_block(&mut self, x: usize, y: usize, z: usize, block: BlockType) {
        if x >= CHUNK_SIZE || y >= CHUNK_SIZE || z >= CHUNK_SIZE {
            return;
        }
        self.blocks[Self::index(x, y, z)] = block;
        self.dirty = true;
    }

    pub fn get_block_checked(&self, x: i32, y: i32, z: i32) -> Option<BlockType> {
        if x < 0 || y < 0 || z < 0 {
            return None;
        }
        let (x, y, z) = (x as usize, y as usize, z as usize);
        if x >= CHUNK_SIZE || y >= CHUNK_SIZE || z >= CHUNK_SIZE {
            return None;
        }
        Some(self.blocks[Self::index(x, y, z)])
    }

    pub fn is_empty(&self) -> bool {
        self.blocks.iter().all(|b| *b == BlockType::Air)
    }

    pub fn count_non_air(&self) -> usize {
        self.blocks.iter().filter(|b| **b != BlockType::Air).count()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Top,    // +Y
    Bottom, // -Y
    North,  // +Z
    South,  // -Z
    East,   // +X
    West,   // -X
}

impl Face {
    pub fn normal(&self) -> glam::Vec3 {
        match self {
            Face::Top => glam::Vec3::Y,
            Face::Bottom => glam::Vec3::NEG_Y,
            Face::North => glam::Vec3::Z,
            Face::South => glam::Vec3::NEG_Z,
            Face::East => glam::Vec3::X,
            Face::West => glam::Vec3::NEG_X,
        }
    }

    pub fn offset(&self) -> (i32, i32, i32) {
        match self {
            Face::Top => (0, 1, 0),
            Face::Bottom => (0, -1, 0),
            Face::North => (0, 0, 1),
            Face::South => (0, 0, -1),
            Face::East => (1, 0, 0),
            Face::West => (-1, 0, 0),
        }
    }

    pub fn index(&self) -> usize {
        match self {
            Face::Top => 0,
            Face::Bottom => 1,
            Face::North => 2,
            Face::South => 3,
            Face::East => 4,
            Face::West => 5,
        }
    }
}
