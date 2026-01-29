use crate::world::{BlockType, Chunk, CHUNK_SIZE, CHUNK_SIZE_I32};
use noise::{NoiseFn, Perlin};
use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;

pub struct WorldGenerator {
    height_noise: Perlin,
    cave_noise: Perlin,
    cave_noise2: Perlin,
    cave_noise3: Perlin,
    biome_noise: Perlin,
    detail_noise: Perlin,
    seed: u32,
}

impl WorldGenerator {
    pub fn new(seed: u32) -> Self {
        Self {
            height_noise: Perlin::new(seed),
            cave_noise: Perlin::new(seed.wrapping_add(1)),
            cave_noise2: Perlin::new(seed.wrapping_add(4)),
            cave_noise3: Perlin::new(seed.wrapping_add(5)),
            biome_noise: Perlin::new(seed.wrapping_add(2)),
            detail_noise: Perlin::new(seed.wrapping_add(3)),
            seed,
        }
    }

    fn is_cave(&self, x: i32, y: i32, z: i32) -> bool {
        // Don't generate caves too close to surface or at bedrock
        if y <= 1 || y > 55 {
            return false;
        }

        let scale1 = 0.04;
        let scale2 = 0.08;

        // Primary cave system using "Swiss cheese" method
        let cave1 = self.cave_noise.get([
            x as f64 * scale1,
            y as f64 * scale1,
            z as f64 * scale1,
        ]);
        let cave2 = self.cave_noise2.get([
            x as f64 * scale1,
            y as f64 * scale1 * 0.5,
            z as f64 * scale1,
        ]);

        // Combine for spaghetti caves
        let cave_value = cave1 * cave1 + cave2 * cave2;

        // Threshold creates connected tunnels
        if cave_value < 0.02 {
            return true;
        }

        // Secondary smaller cave pockets
        let pocket = self.cave_noise3.get([
            x as f64 * scale2,
            y as f64 * scale2,
            z as f64 * scale2,
        ]);

        if pocket > 0.65 && y < 40 {
            return true;
        }

        // Ravines (tall narrow gaps)
        let ravine_scale = 0.02;
        let ravine = self.cave_noise.get([
            x as f64 * ravine_scale,
            z as f64 * ravine_scale,
        ]);
        let ravine_y = self.cave_noise2.get([
            x as f64 * ravine_scale,
            z as f64 * ravine_scale,
        ]);

        if ravine.abs() < 0.01 && y < 50 && y > (10.0 + ravine_y * 20.0) as i32 {
            return true;
        }

        false
    }

    pub fn generate_chunk(&self, chunk: &mut Chunk) {
        let chunk_world_x = chunk.pos.x * CHUNK_SIZE_I32;
        let chunk_world_y = chunk.pos.y * CHUNK_SIZE_I32;
        let chunk_world_z = chunk.pos.z * CHUNK_SIZE_I32;

        for lz in 0..CHUNK_SIZE {
            for lx in 0..CHUNK_SIZE {
                let world_x = chunk_world_x + lx as i32;
                let world_z = chunk_world_z + lz as i32;

                let height = self.get_height(world_x, world_z);
                let biome = self.get_biome(world_x, world_z);

                for ly in 0..CHUNK_SIZE {
                    let world_y = chunk_world_y + ly as i32;
                    let block = self.get_block_at(world_x, world_y, world_z, height, biome);
                    chunk.set_block(lx, ly, lz, block);
                }
            }
        }

        // Generate trees
        self.generate_trees(chunk);

        // Generate dungeons (underground structures)
        self.generate_dungeons(chunk);
    }

    fn generate_dungeons(&self, chunk: &mut Chunk) {
        let chunk_world_x = chunk.pos.x * CHUNK_SIZE_I32;
        let chunk_world_y = chunk.pos.y * CHUNK_SIZE_I32;
        let chunk_world_z = chunk.pos.z * CHUNK_SIZE_I32;

        // Only generate dungeons in underground chunks (y < 50)
        if chunk_world_y > 40 || chunk_world_y < 0 {
            return;
        }

        // Use noise to deterministically decide if this chunk has a dungeon
        let dungeon_noise = self.cave_noise.get([
            chunk.pos.x as f64 * 0.3,
            chunk.pos.y as f64 * 0.3,
            chunk.pos.z as f64 * 0.3,
        ]);

        // ~5% chance of dungeon per underground chunk
        if dungeon_noise > 0.85 {
            let seed = self.seed as u64 ^ (chunk.pos.x as u64) ^ ((chunk.pos.y as u64) << 16) ^ ((chunk.pos.z as u64) << 32);
            let mut rng = StdRng::seed_from_u64(seed);

            // Dungeon parameters
            let room_width = rng.gen_range(5..9);
            let room_height = 4;
            let room_depth = rng.gen_range(5..9);

            // Place dungeon in chunk (centered-ish)
            let start_x = rng.gen_range(2..(CHUNK_SIZE as i32 - room_width - 2).max(3)) as usize;
            let start_y = rng.gen_range(2..(CHUNK_SIZE as i32 - room_height - 2).max(3)) as usize;
            let start_z = rng.gen_range(2..(CHUNK_SIZE as i32 - room_depth - 2).max(3)) as usize;

            // Check if dungeon fits in chunk
            if start_x + room_width as usize > CHUNK_SIZE - 2 ||
               start_y + room_height as usize > CHUNK_SIZE - 2 ||
               start_z + room_depth as usize > CHUNK_SIZE - 2 {
                return;
            }

            // Generate the dungeon room
            for dx in 0..room_width as usize {
                for dy in 0..room_height as usize {
                    for dz in 0..room_depth as usize {
                        let lx = start_x + dx;
                        let ly = start_y + dy;
                        let lz = start_z + dz;

                        let is_wall = dx == 0 || dx == room_width as usize - 1 ||
                                     dy == 0 || dy == room_height as usize - 1 ||
                                     dz == 0 || dz == room_depth as usize - 1;

                        let is_floor = dy == 0;

                        if is_wall {
                            // Walls/floor/ceiling made of mossy cobblestone and cobblestone
                            let block = if rng.gen_bool(0.6) {
                                BlockType::MossyCobblestone
                            } else {
                                BlockType::Cobblestone
                            };
                            chunk.set_block(lx, ly, lz, block);
                        } else {
                            // Interior is air
                            chunk.set_block(lx, ly, lz, BlockType::Air);
                        }

                        // Place spawner in center
                        if dx == room_width as usize / 2 && dy == 1 && dz == room_depth as usize / 2 {
                            chunk.set_block(lx, ly, lz, BlockType::Spawner);
                        }

                        // Place chests in corners
                        if is_floor && !is_wall && dy == 0 {
                            let in_corner = (dx <= 2 || dx >= room_width as usize - 3) &&
                                           (dz <= 2 || dz >= room_depth as usize - 3);
                            if in_corner && rng.gen_bool(0.3) {
                                chunk.set_block(lx, ly + 1, lz, BlockType::Chest);
                            }
                        }
                    }
                }
            }

            log::debug!("Generated dungeon at chunk {:?}", chunk.pos);
        }
    }

    fn get_height(&self, x: i32, z: i32) -> i32 {
        let scale = 0.01;
        let detail_scale = 0.05;

        let base_height = self.height_noise.get([x as f64 * scale, z as f64 * scale]);
        let detail = self.detail_noise.get([x as f64 * detail_scale, z as f64 * detail_scale]);

        let height = base_height * 30.0 + detail * 10.0 + 64.0;
        height as i32
    }

    fn get_biome(&self, x: i32, z: i32) -> Biome {
        let scale = 0.005;
        let temperature = self.biome_noise.get([x as f64 * scale, z as f64 * scale]);
        let moisture = self.biome_noise.get([x as f64 * scale + 1000.0, z as f64 * scale + 1000.0]);

        if temperature < -0.3 {
            Biome::Snow
        } else if temperature > 0.4 && moisture < -0.2 {
            Biome::Desert
        } else if temperature > 0.3 && moisture > 0.3 {
            Biome::Jungle
        } else if moisture > 0.4 && temperature > -0.1 {
            Biome::Swamp
        } else if moisture > 0.2 {
            Biome::Forest
        } else {
            Biome::Plains
        }
    }

    fn get_block_at(&self, x: i32, y: i32, z: i32, surface_height: i32, biome: Biome) -> BlockType {
        if y <= 0 {
            return BlockType::Bedrock;
        }

        // Cave generation - check if this block should be air
        if y < surface_height - 3 && self.is_cave(x, y, z) {
            // Below water level caves fill with water
            if y <= 30 {
                return BlockType::Water;
            }
            return BlockType::Air;
        }

        if y > surface_height {
            // Water level
            if y <= 62 {
                return BlockType::Water;
            }
            return BlockType::Air;
        }

        // Surface blocks based on biome
        if y == surface_height {
            return match biome {
                Biome::Desert => BlockType::Sand,
                Biome::Snow => BlockType::Snow,
                _ => BlockType::Grass,
            };
        }

        // Below surface
        if y >= surface_height - 3 {
            return match biome {
                Biome::Desert => BlockType::Sand,
                _ => BlockType::Dirt,
            };
        }

        // Deep underground - ore generation
        if y < 50 {
            let ore_noise = self.detail_noise.get([
                x as f64 * 0.1,
                y as f64 * 0.1,
                z as f64 * 0.1,
            ]);

            if ore_noise > 0.7 {
                if y < 16 {
                    return BlockType::DiamondOre;
                } else if y < 32 {
                    return BlockType::GoldOre;
                } else {
                    return BlockType::IronOre;
                }
            }

            if ore_noise > 0.5 {
                return BlockType::CoalOre;
            }
        }

        BlockType::Stone
    }

    fn generate_trees(&self, chunk: &mut Chunk) {
        let chunk_world_x = chunk.pos.x * CHUNK_SIZE_I32;
        let chunk_world_z = chunk.pos.z * CHUNK_SIZE_I32;

        // Use deterministic RNG based on chunk position
        let seed = self.seed as u64 ^ (chunk.pos.x as u64) ^ ((chunk.pos.z as u64) << 32);
        let mut rng = StdRng::seed_from_u64(seed);

        // Determine number of trees/vegetation based on biome
        let center_biome = self.get_biome(chunk_world_x + 16, chunk_world_z + 16);
        let num_trees = match center_biome {
            Biome::Forest => rng.gen_range(6..12),
            Biome::Jungle => rng.gen_range(8..15),
            Biome::Swamp => rng.gen_range(3..7),
            Biome::Plains => rng.gen_range(1..4),
            Biome::Snow => rng.gen_range(0..2),
            Biome::Desert => 0,
        };

        // Generate cacti in desert
        if center_biome == Biome::Desert {
            let num_cacti = rng.gen_range(0..4);
            for _ in 0..num_cacti {
                let lx = rng.gen_range(2..CHUNK_SIZE - 2);
                let lz = rng.gen_range(2..CHUNK_SIZE - 2);

                let mut surface_y = None;
                for ly in (0..CHUNK_SIZE).rev() {
                    if chunk.get_block(lx, ly, lz) == BlockType::Sand {
                        surface_y = Some(ly);
                        break;
                    }
                }

                if let Some(ground_y) = surface_y {
                    let cactus_height = rng.gen_range(2..5);
                    if ground_y + cactus_height < CHUNK_SIZE {
                        for dy in 1..=cactus_height {
                            chunk.set_block(lx, ground_y + dy, lz, BlockType::Cactus);
                        }
                    }
                }
            }
        }

        // Generate trees
        for _ in 0..num_trees {
            let lx = rng.gen_range(3..CHUNK_SIZE - 3);
            let lz = rng.gen_range(3..CHUNK_SIZE - 3);

            let world_x = chunk_world_x + lx as i32;
            let world_z = chunk_world_z + lz as i32;

            let biome = self.get_biome(world_x, world_z);
            if matches!(biome, Biome::Desert) {
                continue;
            }

            // Find surface
            let mut surface_y = None;
            for ly in (0..CHUNK_SIZE).rev() {
                let block = chunk.get_block(lx, ly, lz);
                if block == BlockType::Grass || block == BlockType::Snow {
                    surface_y = Some(ly);
                    break;
                }
            }

            if let Some(ground_y) = surface_y {
                match biome {
                    Biome::Jungle => self.generate_jungle_tree(chunk, lx, ground_y, lz, &mut rng),
                    Biome::Swamp => self.generate_swamp_tree(chunk, lx, ground_y, lz, &mut rng),
                    _ => self.generate_normal_tree(chunk, lx, ground_y, lz, &mut rng),
                }
            }
        }

        // Generate mushrooms in swamp
        if center_biome == Biome::Swamp {
            let num_mushrooms = rng.gen_range(2..6);
            for _ in 0..num_mushrooms {
                let lx = rng.gen_range(1..CHUNK_SIZE - 1);
                let lz = rng.gen_range(1..CHUNK_SIZE - 1);

                let mut surface_y = None;
                for ly in (0..CHUNK_SIZE).rev() {
                    if chunk.get_block(lx, ly, lz) == BlockType::Grass {
                        surface_y = Some(ly);
                        break;
                    }
                }

                if let Some(ground_y) = surface_y {
                    if ground_y + 1 < CHUNK_SIZE {
                        chunk.set_block(lx, ground_y + 1, lz, BlockType::Mushroom);
                    }
                }
            }
        }

        // Generate pumpkins in plains
        if center_biome == Biome::Plains && rng.gen_bool(0.3) {
            let lx = rng.gen_range(1..CHUNK_SIZE - 1);
            let lz = rng.gen_range(1..CHUNK_SIZE - 1);

            for ly in (0..CHUNK_SIZE).rev() {
                if chunk.get_block(lx, ly, lz) == BlockType::Grass {
                    if ly + 1 < CHUNK_SIZE {
                        chunk.set_block(lx, ly + 1, lz, BlockType::Pumpkin);
                    }
                    break;
                }
            }
        }
    }

    fn generate_normal_tree(&self, chunk: &mut Chunk, lx: usize, ground_y: usize, lz: usize, rng: &mut StdRng) {
        let tree_height = rng.gen_range(4..7);

        if ground_y + tree_height + 3 >= CHUNK_SIZE {
            return;
        }

        // Trunk
        for dy in 1..=tree_height {
            chunk.set_block(lx, ground_y + dy, lz, BlockType::Wood);
        }

        // Leaves
        let leaf_start = ground_y + tree_height - 2;
        for dy in 0..4 {
            let radius = if dy == 0 || dy == 3 { 1 } else { 2 };
            for dx in -radius..=radius {
                for dz in -radius..=radius {
                    if dx == 0 && dz == 0 && dy < 3 {
                        continue;
                    }
                    let nx = (lx as i32 + dx) as usize;
                    let ny = leaf_start + dy;
                    let nz = (lz as i32 + dz) as usize;
                    if nx < CHUNK_SIZE && ny < CHUNK_SIZE && nz < CHUNK_SIZE {
                        if chunk.get_block(nx, ny, nz) == BlockType::Air {
                            chunk.set_block(nx, ny, nz, BlockType::Leaves);
                        }
                    }
                }
            }
        }
    }

    fn generate_jungle_tree(&self, chunk: &mut Chunk, lx: usize, ground_y: usize, lz: usize, rng: &mut StdRng) {
        let tree_height = rng.gen_range(8..14); // Taller trees

        if ground_y + tree_height + 4 >= CHUNK_SIZE {
            return;
        }

        // Thick trunk (2x2 for big trees)
        let is_big = rng.gen_bool(0.3);
        for dy in 1..=tree_height {
            chunk.set_block(lx, ground_y + dy, lz, BlockType::JungleWood);
            if is_big && lx + 1 < CHUNK_SIZE && lz + 1 < CHUNK_SIZE {
                chunk.set_block(lx + 1, ground_y + dy, lz, BlockType::JungleWood);
                chunk.set_block(lx, ground_y + dy, lz + 1, BlockType::JungleWood);
                chunk.set_block(lx + 1, ground_y + dy, lz + 1, BlockType::JungleWood);
            }
        }

        // Large leaf canopy
        let leaf_start = ground_y + tree_height - 3;
        for dy in 0..5 {
            let radius: i32 = if dy == 0 || dy == 4 { 2 } else { 3 };
            for dx in -radius..=radius {
                for dz in -radius..=radius {
                    if dx.abs() == radius && dz.abs() == radius {
                        continue; // Round corners
                    }
                    let nx = (lx as i32 + dx) as usize;
                    let ny = leaf_start + dy;
                    let nz = (lz as i32 + dz) as usize;
                    if nx < CHUNK_SIZE && ny < CHUNK_SIZE && nz < CHUNK_SIZE {
                        if chunk.get_block(nx, ny, nz) == BlockType::Air {
                            chunk.set_block(nx, ny, nz, BlockType::JungleLeaves);
                        }
                    }
                }
            }
        }

        // Vines hanging from leaves
        for dx in -3i32..=3 {
            for dz in -3i32..=3 {
                if rng.gen_bool(0.4) {
                    let nx = (lx as i32 + dx) as usize;
                    let nz = (lz as i32 + dz) as usize;
                    if nx < CHUNK_SIZE && nz < CHUNK_SIZE {
                        // Find bottom of leaves
                        for ly in (ground_y..leaf_start + 5).rev() {
                            if ly < CHUNK_SIZE && chunk.get_block(nx, ly, nz) == BlockType::JungleLeaves {
                                // Add vine below
                                let vine_length = rng.gen_range(2..6);
                                for vdy in 1..=vine_length {
                                    let vy = ly - vdy;
                                    if vy > ground_y && vy < CHUNK_SIZE {
                                        if chunk.get_block(nx, vy, nz) == BlockType::Air {
                                            chunk.set_block(nx, vy, nz, BlockType::Vine);
                                        } else {
                                            break;
                                        }
                                    }
                                }
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    fn generate_swamp_tree(&self, chunk: &mut Chunk, lx: usize, ground_y: usize, lz: usize, rng: &mut StdRng) {
        let tree_height = rng.gen_range(4..7);

        if ground_y + tree_height + 3 >= CHUNK_SIZE {
            return;
        }

        // Trunk
        for dy in 1..=tree_height {
            chunk.set_block(lx, ground_y + dy, lz, BlockType::Wood);
        }

        // Droopy leaves
        let leaf_start = ground_y + tree_height - 1;
        for dy in 0..3 {
            let radius = if dy == 2 { 1 } else { 2 };
            for dx in -radius..=radius {
                for dz in -radius..=radius {
                    if dx == 0 && dz == 0 && dy < 2 {
                        continue;
                    }
                    let nx = (lx as i32 + dx) as usize;
                    let ny = leaf_start + dy;
                    let nz = (lz as i32 + dz) as usize;
                    if nx < CHUNK_SIZE && ny < CHUNK_SIZE && nz < CHUNK_SIZE {
                        if chunk.get_block(nx, ny, nz) == BlockType::Air {
                            chunk.set_block(nx, ny, nz, BlockType::Leaves);
                        }
                    }
                }
            }
        }

        // Vines on swamp trees too
        for dx in -2i32..=2 {
            for dz in -2i32..=2 {
                if rng.gen_bool(0.3) {
                    let nx = (lx as i32 + dx) as usize;
                    let nz = (lz as i32 + dz) as usize;
                    if nx < CHUNK_SIZE && nz < CHUNK_SIZE && (dx != 0 || dz != 0) {
                        for ly in (ground_y..leaf_start + 3).rev() {
                            if ly < CHUNK_SIZE && chunk.get_block(nx, ly, nz) == BlockType::Leaves {
                                let vine_length = rng.gen_range(1..4);
                                for vdy in 1..=vine_length {
                                    let vy = ly - vdy;
                                    if vy > ground_y && vy < CHUNK_SIZE {
                                        if chunk.get_block(nx, vy, nz) == BlockType::Air {
                                            chunk.set_block(nx, vy, nz, BlockType::Vine);
                                        } else {
                                            break;
                                        }
                                    }
                                }
                                break;
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Biome {
    Plains,
    Desert,
    Forest,
    Snow,
    Jungle,
    Swamp,
}
