#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum BlockType {
    Air = 0,
    Stone = 1,
    Dirt = 2,
    Grass = 3,
    Sand = 4,
    Water = 5,
    Wood = 6,
    Leaves = 7,
    Bedrock = 8,
    Gravel = 9,
    CoalOre = 10,
    IronOre = 11,
    GoldOre = 12,
    DiamondOre = 13,
    Snow = 14,
    Ice = 15,
    Torch = 16,
    Cobblestone = 17,
    Brick = 18,
    Glass = 19,
    Vine = 20,
    Cactus = 21,
    JungleWood = 22,
    JungleLeaves = 23,
    Mushroom = 24,
    Pumpkin = 25,
    MossyCobblestone = 26,
    Spawner = 27,
    Chest = 28,
    TNT = 29,
    Fire = 30,
    Obsidian = 31,
    Bookshelf = 32,
    CraftingTable = 33,
    Furnace = 34,
}

impl BlockType {
    pub fn is_solid(&self) -> bool {
        !matches!(self, BlockType::Air | BlockType::Water | BlockType::Torch | BlockType::Glass | BlockType::Vine | BlockType::Mushroom | BlockType::Fire)
    }

    pub fn is_transparent(&self) -> bool {
        matches!(self, BlockType::Air | BlockType::Water | BlockType::Leaves | BlockType::JungleLeaves | BlockType::Torch | BlockType::Glass | BlockType::Vine | BlockType::Mushroom | BlockType::Fire)
    }

    pub fn is_collidable(&self) -> bool {
        !matches!(self, BlockType::Air | BlockType::Water | BlockType::Torch | BlockType::Vine | BlockType::Mushroom | BlockType::Fire)
    }

    pub fn is_flammable(&self) -> bool {
        matches!(self, BlockType::Wood | BlockType::JungleWood | BlockType::Leaves | BlockType::JungleLeaves | BlockType::Bookshelf)
    }

    pub fn emits_light(&self) -> bool {
        matches!(self, BlockType::Torch)
    }

    pub fn light_level(&self) -> u8 {
        match self {
            BlockType::Torch => 14,
            _ => 0,
        }
    }

    /// XP dropped when mining this block
    pub fn xp_drop(&self) -> f32 {
        match self {
            BlockType::CoalOre => 1.0,
            BlockType::IronOre => 2.0,
            BlockType::GoldOre => 3.0,
            BlockType::DiamondOre => 7.0,
            BlockType::Spawner => 15.0,
            _ => 0.0,
        }
    }

    pub fn texture_indices(&self) -> [u32; 6] {
        // [top, bottom, north, south, east, west]
        match self {
            BlockType::Air => [0, 0, 0, 0, 0, 0],
            BlockType::Stone => [1, 1, 1, 1, 1, 1],
            BlockType::Dirt => [2, 2, 2, 2, 2, 2],
            BlockType::Grass => [0, 2, 3, 3, 3, 3], // top=grass, bottom=dirt, sides=grass_side
            BlockType::Sand => [4, 4, 4, 4, 4, 4],
            BlockType::Water => [5, 5, 5, 5, 5, 5],
            BlockType::Wood => [7, 7, 6, 6, 6, 6], // top/bottom=wood_top, sides=wood_side
            BlockType::Leaves => [8, 8, 8, 8, 8, 8],
            BlockType::Bedrock => [9, 9, 9, 9, 9, 9],
            BlockType::Gravel => [10, 10, 10, 10, 10, 10],
            BlockType::CoalOre => [11, 11, 11, 11, 11, 11],
            BlockType::IronOre => [12, 12, 12, 12, 12, 12],
            BlockType::GoldOre => [13, 13, 13, 13, 13, 13],
            BlockType::DiamondOre => [14, 14, 14, 14, 14, 14],
            BlockType::Snow => [15, 15, 15, 15, 15, 15],
            BlockType::Ice => [16, 16, 16, 16, 16, 16],
            BlockType::Torch => [17, 17, 17, 17, 17, 17],
            BlockType::Cobblestone => [18, 18, 18, 18, 18, 18],
            BlockType::Brick => [19, 19, 19, 19, 19, 19],
            BlockType::Glass => [20, 20, 20, 20, 20, 20],
            BlockType::Vine => [21, 21, 21, 21, 21, 21],
            BlockType::Cactus => [22, 23, 22, 22, 22, 22], // top different from sides
            BlockType::JungleWood => [25, 25, 24, 24, 24, 24], // darker bark
            BlockType::JungleLeaves => [26, 26, 26, 26, 26, 26],
            BlockType::Mushroom => [27, 27, 27, 27, 27, 27],
            BlockType::Pumpkin => [29, 29, 28, 28, 28, 28], // face on sides
            BlockType::MossyCobblestone => [30, 30, 30, 30, 30, 30],
            BlockType::Spawner => [31, 31, 31, 31, 31, 31],
            BlockType::Chest => [33, 32, 32, 32, 32, 32], // top different
            BlockType::TNT => [35, 36, 34, 34, 34, 34], // top, bottom, sides
            BlockType::Fire => [37, 37, 37, 37, 37, 37],
            BlockType::Obsidian => [38, 38, 38, 38, 38, 38],
            BlockType::Bookshelf => [7, 7, 39, 39, 39, 39], // wood top/bottom, books on sides
            BlockType::CraftingTable => [40, 7, 41, 41, 41, 41], // special top
            BlockType::Furnace => [42, 42, 43, 42, 42, 42], // front face different
        }
    }

    pub fn to_u8(&self) -> u8 {
        *self as u8
    }

    pub fn from_u8(value: u8) -> Self {
        match value {
            0 => BlockType::Air,
            1 => BlockType::Stone,
            2 => BlockType::Dirt,
            3 => BlockType::Grass,
            4 => BlockType::Sand,
            5 => BlockType::Water,
            6 => BlockType::Wood,
            7 => BlockType::Leaves,
            8 => BlockType::Bedrock,
            9 => BlockType::Gravel,
            10 => BlockType::CoalOre,
            11 => BlockType::IronOre,
            12 => BlockType::GoldOre,
            13 => BlockType::DiamondOre,
            14 => BlockType::Snow,
            15 => BlockType::Ice,
            16 => BlockType::Torch,
            17 => BlockType::Cobblestone,
            18 => BlockType::Brick,
            19 => BlockType::Glass,
            20 => BlockType::Vine,
            21 => BlockType::Cactus,
            22 => BlockType::JungleWood,
            23 => BlockType::JungleLeaves,
            24 => BlockType::Mushroom,
            25 => BlockType::Pumpkin,
            26 => BlockType::MossyCobblestone,
            27 => BlockType::Spawner,
            28 => BlockType::Chest,
            29 => BlockType::TNT,
            30 => BlockType::Fire,
            31 => BlockType::Obsidian,
            32 => BlockType::Bookshelf,
            33 => BlockType::CraftingTable,
            34 => BlockType::Furnace,
            _ => BlockType::Air,
        }
    }

    /// Returns the RGBA color for particle effects when breaking this block
    pub fn particle_color(&self) -> [f32; 4] {
        match self {
            BlockType::Air => [1.0, 1.0, 1.0, 0.0],
            BlockType::Stone => [0.5, 0.5, 0.5, 1.0],
            BlockType::Dirt => [0.55, 0.35, 0.2, 1.0],
            BlockType::Grass => [0.3, 0.6, 0.2, 1.0],
            BlockType::Sand => [0.9, 0.85, 0.6, 1.0],
            BlockType::Water => [0.2, 0.4, 0.8, 0.7],
            BlockType::Wood => [0.55, 0.35, 0.15, 1.0],
            BlockType::Leaves => [0.2, 0.5, 0.15, 0.9],
            BlockType::Bedrock => [0.2, 0.2, 0.2, 1.0],
            BlockType::Gravel => [0.55, 0.5, 0.5, 1.0],
            BlockType::CoalOre => [0.25, 0.25, 0.25, 1.0],
            BlockType::IronOre => [0.7, 0.6, 0.55, 1.0],
            BlockType::GoldOre => [0.9, 0.8, 0.3, 1.0],
            BlockType::DiamondOre => [0.4, 0.8, 0.9, 1.0],
            BlockType::Snow => [0.95, 0.95, 0.98, 1.0],
            BlockType::Ice => [0.7, 0.85, 0.95, 0.8],
            BlockType::Torch => [1.0, 0.8, 0.3, 1.0],
            BlockType::Cobblestone => [0.45, 0.45, 0.45, 1.0],
            BlockType::Brick => [0.6, 0.3, 0.25, 1.0],
            BlockType::Glass => [0.8, 0.9, 1.0, 0.3],
            BlockType::Vine => [0.15, 0.4, 0.1, 0.9],
            BlockType::Cactus => [0.2, 0.45, 0.15, 1.0],
            BlockType::JungleWood => [0.4, 0.3, 0.15, 1.0],
            BlockType::JungleLeaves => [0.1, 0.35, 0.1, 0.9],
            BlockType::Mushroom => [0.7, 0.2, 0.15, 1.0],
            BlockType::Pumpkin => [0.85, 0.5, 0.1, 1.0],
            BlockType::MossyCobblestone => [0.35, 0.45, 0.35, 1.0],
            BlockType::Spawner => [0.15, 0.15, 0.2, 1.0],
            BlockType::Chest => [0.55, 0.4, 0.2, 1.0],
            BlockType::TNT => [0.9, 0.2, 0.2, 1.0],
            BlockType::Fire => [1.0, 0.5, 0.1, 0.9],
            BlockType::Obsidian => [0.1, 0.05, 0.15, 1.0],
            BlockType::Bookshelf => [0.5, 0.35, 0.2, 1.0],
            BlockType::CraftingTable => [0.55, 0.4, 0.25, 1.0],
            BlockType::Furnace => [0.4, 0.4, 0.4, 1.0],
        }
    }
}

impl Default for BlockType {
    fn default() -> Self {
        BlockType::Air
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Block {
    pub block_type: BlockType,
}

impl Block {
    pub fn new(block_type: BlockType) -> Self {
        Self { block_type }
    }

    pub fn is_air(&self) -> bool {
        self.block_type == BlockType::Air
    }

    pub fn is_solid(&self) -> bool {
        self.block_type.is_solid()
    }

    pub fn is_transparent(&self) -> bool {
        self.block_type.is_transparent()
    }
}
