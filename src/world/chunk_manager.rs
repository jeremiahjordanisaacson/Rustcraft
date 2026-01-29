use crate::world::{BlockType, BlockVertex, Chunk, ChunkMesh, ChunkPos, Face, WorldGenerator, CHUNK_SIZE, CHUNK_SIZE_I32};
use crossbeam::channel::{bounded, Receiver, Sender};
use std::collections::{HashMap, HashSet};

pub struct ChunkManager {
    pub chunks: HashMap<ChunkPos, Chunk>,
    #[allow(dead_code)]
    world_gen: WorldGenerator,
    render_distance: i32,
    pending_chunks: HashSet<ChunkPos>,
    mesh_sender: Sender<MeshTask>,
    mesh_receiver: Receiver<MeshResult>,
    chunk_data_sender: Sender<ChunkDataTask>,
    chunk_data_receiver: Receiver<ChunkDataResult>,
}

struct MeshTask {
    pos: ChunkPos,
    blocks: Vec<BlockType>,
    neighbors: [Option<Vec<BlockType>>; 6],
}

struct MeshResult {
    pos: ChunkPos,
    vertices: Vec<BlockVertex>,
    indices: Vec<u32>,
}

struct ChunkDataTask {
    pos: ChunkPos,
}

struct ChunkDataResult {
    pos: ChunkPos,
    blocks: Vec<BlockType>,
}

impl ChunkManager {
    pub fn new() -> Self {
        let (mesh_tx, mesh_rx) = bounded::<MeshTask>(512);
        let (mesh_result_tx, mesh_result_rx) = bounded::<MeshResult>(512);
        let (chunk_tx, chunk_rx) = bounded::<ChunkDataTask>(512);
        let (chunk_result_tx, chunk_result_rx) = bounded::<ChunkDataResult>(512);

        // Spawn multiple mesh generation workers
        for _ in 0..2 {
            let mesh_rx = mesh_rx.clone();
            let mesh_result_tx = mesh_result_tx.clone();
            std::thread::spawn(move || {
                while let Ok(task) = mesh_rx.recv() {
                    let (vertices, indices) = Self::generate_mesh_data(&task);
                    if !vertices.is_empty() {
                        let _ = mesh_result_tx.send(MeshResult {
                            pos: task.pos,
                            vertices,
                            indices,
                        });
                    }
                }
            });
        }

        // Spawn multiple chunk generation workers
        for _ in 0..4 {
            let chunk_rx = chunk_rx.clone();
            let chunk_result_tx = chunk_result_tx.clone();
            std::thread::spawn(move || {
                let gen = WorldGenerator::new(12345);
                while let Ok(task) = chunk_rx.recv() {
                    let mut chunk = Chunk::new(task.pos);
                    gen.generate_chunk(&mut chunk);
                    let _ = chunk_result_tx.send(ChunkDataResult {
                        pos: task.pos,
                        blocks: chunk.blocks,
                    });
                }
            });
        }

        Self {
            chunks: HashMap::new(),
            world_gen: WorldGenerator::new(12345),
            render_distance: 24,
            pending_chunks: HashSet::new(),
            mesh_sender: mesh_tx,
            mesh_receiver: mesh_result_rx,
            chunk_data_sender: chunk_tx,
            chunk_data_receiver: chunk_result_rx,
        }
    }

    pub fn update(
        &mut self,
        player_pos: glam::Vec3,
        device: &wgpu::Device,
        _queue: &wgpu::Queue,
    ) {
        let player_chunk = ChunkPos::from_world_pos(player_pos);

        // Process received chunk data
        while let Ok(result) = self.chunk_data_receiver.try_recv() {
            self.pending_chunks.remove(&result.pos);
            let mut chunk = Chunk::new(result.pos);
            chunk.blocks = result.blocks;
            chunk.dirty = true;
            self.chunks.insert(result.pos, chunk);
        }

        // Process received mesh data
        while let Ok(result) = self.mesh_receiver.try_recv() {
            if let Some(chunk) = self.chunks.get_mut(&result.pos) {
                if !result.vertices.is_empty() {
                    use wgpu::util::DeviceExt;
                    let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("Chunk Vertex Buffer"),
                        contents: bytemuck::cast_slice(&result.vertices),
                        usage: wgpu::BufferUsages::VERTEX,
                    });
                    let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("Chunk Index Buffer"),
                        contents: bytemuck::cast_slice(&result.indices),
                        usage: wgpu::BufferUsages::INDEX,
                    });
                    chunk.mesh = Some(ChunkMesh {
                        vertex_buffer,
                        index_buffer,
                        index_count: result.indices.len() as u32,
                    });
                }
                chunk.dirty = false;
            }
        }

        // Load new chunks
        let mut chunks_to_load: Vec<ChunkPos> = Vec::new();
        for y in -2..=4 {
            for z in -self.render_distance..=self.render_distance {
                for x in -self.render_distance..=self.render_distance {
                    let pos = ChunkPos::new(
                        player_chunk.x + x,
                        player_chunk.y + y,
                        player_chunk.z + z,
                    );

                    if !self.chunks.contains_key(&pos) && !self.pending_chunks.contains(&pos) {
                        chunks_to_load.push(pos);
                    }
                }
            }
        }

        // Sort by distance and load closest first
        chunks_to_load.sort_by_key(|pos| pos.distance_squared(&player_chunk));

        for pos in chunks_to_load.into_iter().take(16) {
            self.pending_chunks.insert(pos);
            let _ = self.chunk_data_sender.send(ChunkDataTask { pos });
        }

        // Queue mesh generation for dirty chunks
        let mut dirty_chunks: Vec<ChunkPos> = self.chunks
            .iter()
            .filter(|(_, c)| c.dirty && c.mesh.is_none())
            .map(|(pos, _)| *pos)
            .collect();
        dirty_chunks.sort_by_key(|pos| pos.distance_squared(&player_chunk));

        for pos in dirty_chunks.into_iter().take(16) {
            if let Some(chunk) = self.chunks.get(&pos) {
                let neighbors = self.get_neighbor_blocks(&pos);
                let _ = self.mesh_sender.send(MeshTask {
                    pos,
                    blocks: chunk.blocks.clone(),
                    neighbors,
                });
            }
        }

        // Unload distant chunks
        let chunks_to_unload: Vec<ChunkPos> = self.chunks
            .keys()
            .filter(|pos| {
                let dist = pos.distance_squared(&player_chunk);
                dist > (self.render_distance + 4).pow(2)
            })
            .cloned()
            .collect();

        for pos in chunks_to_unload {
            self.chunks.remove(&pos);
        }
    }

    fn get_neighbor_blocks(&self, pos: &ChunkPos) -> [Option<Vec<BlockType>>; 6] {
        let offsets = [
            (0, 1, 0),  // Top
            (0, -1, 0), // Bottom
            (0, 0, 1),  // North
            (0, 0, -1), // South
            (1, 0, 0),  // East
            (-1, 0, 0), // West
        ];

        let mut neighbors = [None, None, None, None, None, None];
        for (i, (dx, dy, dz)) in offsets.iter().enumerate() {
            let neighbor_pos = ChunkPos::new(pos.x + dx, pos.y + dy, pos.z + dz);
            if let Some(chunk) = self.chunks.get(&neighbor_pos) {
                neighbors[i] = Some(chunk.blocks.clone());
            }
        }
        neighbors
    }

    fn generate_mesh_data(task: &MeshTask) -> (Vec<BlockVertex>, Vec<u32>) {
        let mut vertices: Vec<BlockVertex> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();

        let chunk_offset = task.pos.world_pos();

        let get_block = |x: i32, y: i32, z: i32| -> BlockType {
            let size = CHUNK_SIZE as i32;

            if x >= 0 && x < size && y >= 0 && y < size && z >= 0 && z < size {
                return task.blocks[Chunk::index(x as usize, y as usize, z as usize)];
            }

            if x < 0 {
                if let Some(ref blocks) = task.neighbors[5] {
                    return blocks[Chunk::index((size - 1) as usize, y as usize, z as usize)];
                }
            } else if x >= size {
                if let Some(ref blocks) = task.neighbors[4] {
                    return blocks[Chunk::index(0, y as usize, z as usize)];
                }
            }

            if y < 0 {
                if let Some(ref blocks) = task.neighbors[1] {
                    return blocks[Chunk::index(x as usize, (size - 1) as usize, z as usize)];
                }
            } else if y >= size {
                if let Some(ref blocks) = task.neighbors[0] {
                    return blocks[Chunk::index(x as usize, 0, z as usize)];
                }
            }

            if z < 0 {
                if let Some(ref blocks) = task.neighbors[3] {
                    return blocks[Chunk::index(x as usize, y as usize, (size - 1) as usize)];
                }
            } else if z >= size {
                if let Some(ref blocks) = task.neighbors[2] {
                    return blocks[Chunk::index(x as usize, y as usize, 0)];
                }
            }

            BlockType::Air
        };

        for z in 0..CHUNK_SIZE {
            for y in 0..CHUNK_SIZE {
                for x in 0..CHUNK_SIZE {
                    let block = task.blocks[Chunk::index(x, y, z)];
                    if block == BlockType::Air {
                        continue;
                    }

                    let tex_indices = block.texture_indices();
                    let pos = chunk_offset + glam::Vec3::new(x as f32, y as f32, z as f32);

                    for face in [
                        Face::Top,
                        Face::Bottom,
                        Face::North,
                        Face::South,
                        Face::East,
                        Face::West,
                    ] {
                        let (dx, dy, dz) = face.offset();
                        let nx = x as i32 + dx;
                        let ny = y as i32 + dy;
                        let nz = z as i32 + dz;

                        let neighbor_block = get_block(nx, ny, nz);

                        if neighbor_block.is_transparent() {
                            let tex_index = tex_indices[face.index()];
                            let ao = [1.0, 1.0, 1.0, 1.0]; // Simplified AO for worker thread
                            Self::add_face(&mut vertices, &mut indices, pos, face, tex_index, ao);
                        }
                    }
                }
            }
        }

        (vertices, indices)
    }

    fn add_face(
        vertices: &mut Vec<BlockVertex>,
        indices: &mut Vec<u32>,
        pos: glam::Vec3,
        face: Face,
        tex_index: u32,
        ao: [f32; 4],
    ) {
        let normal = face.normal();
        let base_index = vertices.len() as u32;

        let (positions, uvs) = match face {
            Face::Top => (
                [
                    [pos.x, pos.y + 1.0, pos.z],
                    [pos.x + 1.0, pos.y + 1.0, pos.z],
                    [pos.x, pos.y + 1.0, pos.z + 1.0],
                    [pos.x + 1.0, pos.y + 1.0, pos.z + 1.0],
                ],
                [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]],
            ),
            Face::Bottom => (
                [
                    [pos.x, pos.y, pos.z + 1.0],
                    [pos.x + 1.0, pos.y, pos.z + 1.0],
                    [pos.x, pos.y, pos.z],
                    [pos.x + 1.0, pos.y, pos.z],
                ],
                [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]],
            ),
            Face::North => (
                [
                    [pos.x + 1.0, pos.y, pos.z + 1.0],
                    [pos.x, pos.y, pos.z + 1.0],
                    [pos.x + 1.0, pos.y + 1.0, pos.z + 1.0],
                    [pos.x, pos.y + 1.0, pos.z + 1.0],
                ],
                [[0.0, 1.0], [1.0, 1.0], [0.0, 0.0], [1.0, 0.0]],
            ),
            Face::South => (
                [
                    [pos.x, pos.y, pos.z],
                    [pos.x + 1.0, pos.y, pos.z],
                    [pos.x, pos.y + 1.0, pos.z],
                    [pos.x + 1.0, pos.y + 1.0, pos.z],
                ],
                [[0.0, 1.0], [1.0, 1.0], [0.0, 0.0], [1.0, 0.0]],
            ),
            Face::East => (
                [
                    [pos.x + 1.0, pos.y, pos.z],
                    [pos.x + 1.0, pos.y, pos.z + 1.0],
                    [pos.x + 1.0, pos.y + 1.0, pos.z],
                    [pos.x + 1.0, pos.y + 1.0, pos.z + 1.0],
                ],
                [[0.0, 1.0], [1.0, 1.0], [0.0, 0.0], [1.0, 0.0]],
            ),
            Face::West => (
                [
                    [pos.x, pos.y, pos.z + 1.0],
                    [pos.x, pos.y, pos.z],
                    [pos.x, pos.y + 1.0, pos.z + 1.0],
                    [pos.x, pos.y + 1.0, pos.z],
                ],
                [[0.0, 1.0], [1.0, 1.0], [0.0, 0.0], [1.0, 0.0]],
            ),
        };

        for i in 0..4 {
            vertices.push(BlockVertex {
                position: positions[i],
                normal: normal.to_array(),
                tex_coords: uvs[i],
                tex_index,
                ao: ao[i],
            });
        }

        indices.extend_from_slice(&[
            base_index,
            base_index + 2,
            base_index + 1,
            base_index + 1,
            base_index + 2,
            base_index + 3,
        ]);
    }

    pub fn get_block(&self, world_pos: glam::Vec3) -> BlockType {
        let chunk_pos = ChunkPos::from_world_pos(world_pos);
        if let Some(chunk) = self.chunks.get(&chunk_pos) {
            let local_x = (world_pos.x.floor() as i32).rem_euclid(CHUNK_SIZE_I32) as usize;
            let local_y = (world_pos.y.floor() as i32).rem_euclid(CHUNK_SIZE_I32) as usize;
            let local_z = (world_pos.z.floor() as i32).rem_euclid(CHUNK_SIZE_I32) as usize;
            chunk.get_block(local_x, local_y, local_z)
        } else {
            BlockType::Air
        }
    }

    pub fn set_block(&mut self, world_pos: glam::Vec3, block: BlockType) {
        let chunk_pos = ChunkPos::from_world_pos(world_pos);
        if let Some(chunk) = self.chunks.get_mut(&chunk_pos) {
            let local_x = (world_pos.x.floor() as i32).rem_euclid(CHUNK_SIZE_I32) as usize;
            let local_y = (world_pos.y.floor() as i32).rem_euclid(CHUNK_SIZE_I32) as usize;
            let local_z = (world_pos.z.floor() as i32).rem_euclid(CHUNK_SIZE_I32) as usize;
            chunk.set_block(local_x, local_y, local_z, block);
            chunk.mesh = None; // Force remesh
        }
    }

    pub fn set_block_network(
        &mut self,
        x: i32,
        y: i32,
        z: i32,
        block_type: u8,
        _device: &wgpu::Device,
        _queue: &wgpu::Queue,
    ) {
        let world_pos = glam::Vec3::new(x as f32, y as f32, z as f32);
        let block = BlockType::from_u8(block_type);
        self.set_block(world_pos, block);
    }
}

impl Default for ChunkManager {
    fn default() -> Self {
        Self::new()
    }
}
