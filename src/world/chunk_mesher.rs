use crate::world::{BlockType, Chunk, ChunkMesh, Face, CHUNK_SIZE};
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Debug, Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct BlockVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub tex_coords: [f32; 2],
    pub tex_index: u32,
    pub ao: f32,
}

impl BlockVertex {
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<BlockVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: 12,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: 24,
                    shader_location: 2,
                    format: wgpu::VertexFormat::Float32x2,
                },
                wgpu::VertexAttribute {
                    offset: 32,
                    shader_location: 3,
                    format: wgpu::VertexFormat::Uint32,
                },
                wgpu::VertexAttribute {
                    offset: 36,
                    shader_location: 4,
                    format: wgpu::VertexFormat::Float32,
                },
            ],
        }
    }
}

pub struct ChunkMesher;

impl ChunkMesher {
    pub fn generate_mesh(
        chunk: &Chunk,
        device: &wgpu::Device,
        neighbors: &[Option<&Chunk>; 6],
    ) -> Option<ChunkMesh> {
        let mut vertices: Vec<BlockVertex> = Vec::new();
        let mut indices: Vec<u32> = Vec::new();

        let chunk_offset = chunk.pos.world_pos();

        for z in 0..CHUNK_SIZE {
            for y in 0..CHUNK_SIZE {
                for x in 0..CHUNK_SIZE {
                    let block = chunk.get_block(x, y, z);
                    if block == BlockType::Air {
                        continue;
                    }

                    let tex_indices = block.texture_indices();
                    let pos = glam::Vec3::new(x as f32, y as f32, z as f32);

                    // Check each face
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

                        let neighbor_block = Self::get_neighbor_block(
                            chunk, neighbors, nx, ny, nz,
                        );

                        // Determine if we should render this face
                        let should_render = if block == BlockType::Water {
                            // Water renders faces toward air and toward solid blocks
                            // (so you can see water surface from both above and below)
                            neighbor_block != BlockType::Water
                        } else {
                            // Solid blocks render faces toward transparent blocks (air, water, leaves)
                            neighbor_block.is_transparent()
                        };

                        if should_render {
                            let tex_index = tex_indices[face.index()];
                            let ao_values = Self::calculate_ao(chunk, neighbors, x, y, z, face);
                            Self::add_face(
                                &mut vertices,
                                &mut indices,
                                chunk_offset + pos,
                                face,
                                tex_index,
                                ao_values,
                            );
                        }
                    }
                }
            }
        }

        if vertices.is_empty() {
            return None;
        }

        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Chunk Vertex Buffer"),
            contents: bytemuck::cast_slice(&vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Chunk Index Buffer"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        Some(ChunkMesh {
            vertex_buffer,
            index_buffer,
            index_count: indices.len() as u32,
        })
    }

    fn get_neighbor_block(
        chunk: &Chunk,
        neighbors: &[Option<&Chunk>; 6],
        x: i32,
        y: i32,
        z: i32,
    ) -> BlockType {
        let size = CHUNK_SIZE as i32;

        // Check if within chunk bounds
        if x >= 0 && x < size && y >= 0 && y < size && z >= 0 && z < size {
            return chunk.get_block(x as usize, y as usize, z as usize);
        }

        // Check neighbor chunks
        if x < 0 {
            if let Some(neighbor) = neighbors[5] {
                return neighbor.get_block((size - 1) as usize, y as usize, z as usize);
            }
        } else if x >= size {
            if let Some(neighbor) = neighbors[4] {
                return neighbor.get_block(0, y as usize, z as usize);
            }
        }

        if y < 0 {
            if let Some(neighbor) = neighbors[1] {
                return neighbor.get_block(x as usize, (size - 1) as usize, z as usize);
            }
        } else if y >= size {
            if let Some(neighbor) = neighbors[0] {
                return neighbor.get_block(x as usize, 0, z as usize);
            }
        }

        if z < 0 {
            if let Some(neighbor) = neighbors[3] {
                return neighbor.get_block(x as usize, y as usize, (size - 1) as usize);
            }
        } else if z >= size {
            if let Some(neighbor) = neighbors[2] {
                return neighbor.get_block(x as usize, y as usize, 0);
            }
        }

        BlockType::Air
    }

    fn calculate_ao(
        chunk: &Chunk,
        neighbors: &[Option<&Chunk>; 6],
        x: usize,
        y: usize,
        z: usize,
        face: Face,
    ) -> [f32; 4] {
        let x = x as i32;
        let y = y as i32;
        let z = z as i32;

        let (dx, dy, dz) = face.offset();

        // Get the 8 blocks around the face for AO calculation
        let samples: Vec<bool> = match face {
            Face::Top | Face::Bottom => {
                vec![
                    Self::get_neighbor_block(chunk, neighbors, x - 1, y + dy, z - 1).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x, y + dy, z - 1).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x + 1, y + dy, z - 1).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x - 1, y + dy, z).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x + 1, y + dy, z).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x - 1, y + dy, z + 1).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x, y + dy, z + 1).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x + 1, y + dy, z + 1).is_solid(),
                ]
            }
            Face::North | Face::South => {
                vec![
                    Self::get_neighbor_block(chunk, neighbors, x - 1, y - 1, z + dz).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x, y - 1, z + dz).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x + 1, y - 1, z + dz).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x - 1, y, z + dz).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x + 1, y, z + dz).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x - 1, y + 1, z + dz).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x, y + 1, z + dz).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x + 1, y + 1, z + dz).is_solid(),
                ]
            }
            Face::East | Face::West => {
                vec![
                    Self::get_neighbor_block(chunk, neighbors, x + dx, y - 1, z - 1).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x + dx, y - 1, z).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x + dx, y - 1, z + 1).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x + dx, y, z - 1).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x + dx, y, z + 1).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x + dx, y + 1, z - 1).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x + dx, y + 1, z).is_solid(),
                    Self::get_neighbor_block(chunk, neighbors, x + dx, y + 1, z + 1).is_solid(),
                ]
            }
        };

        // Calculate AO for each corner
        let ao = |side1: bool, side2: bool, corner: bool| -> f32 {
            if side1 && side2 {
                0.0
            } else {
                let count = side1 as u8 + side2 as u8 + corner as u8;
                1.0 - (count as f32 * 0.25)
            }
        };

        // Map samples to corner AO values based on face orientation
        [
            ao(samples[0], samples[1], samples[3]),
            ao(samples[1], samples[2], samples[4]),
            ao(samples[5], samples[6], samples[3]),
            ao(samples[6], samples[7], samples[4]),
        ]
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

        // Use appropriate winding order based on AO to avoid diagonal artifacts
        if ao[0] + ao[3] > ao[1] + ao[2] {
            indices.extend_from_slice(&[
                base_index,
                base_index + 2,
                base_index + 1,
                base_index + 1,
                base_index + 2,
                base_index + 3,
            ]);
        } else {
            indices.extend_from_slice(&[
                base_index,
                base_index + 2,
                base_index + 3,
                base_index,
                base_index + 3,
                base_index + 1,
            ]);
        }
    }
}
