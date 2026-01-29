# Changelog

All notable changes to RustCraft are documented in this file.

## [0.1.0] - 2026-01-28

### World Generation
- **Procedural Terrain**: Infinite world generation using Perlin noise
- **6 Biomes**: Plains, Desert, Forest, Snow, Jungle, Swamp
  - Each biome has unique terrain features and vegetation
  - Jungle biome features tall trees with vines
  - Swamp biome has murky water and dead trees
- **Cave Systems**:
  - Spaghetti caves with natural formations
  - Ravines cutting through terrain
  - Underground water pools
- **Underground Dungeons**:
  - Mossy cobblestone rooms
  - Monster spawners
  - Treasure chests
- **Structure Generation**:
  - Oak and jungle trees
  - Cacti in deserts
  - Mushrooms in caves
  - Pumpkins in plains
- **Ore Distribution**:
  - Coal ore (common, all depths)
  - Iron ore (medium depth)
  - Gold ore (deep underground)
  - Diamond ore (near bedrock)

### Creatures & Combat
- **Passive Mobs**: Pig, Sheep, Chicken, Cow
  - Wander peacefully during day
  - Drop XP when killed
- **Hostile Mobs**: Zombie, Skeleton, Spider, Creeper
  - Spawn at night
  - Chase and attack players
  - Burn in daylight (except spiders)
- **Creeper Explosions**:
  - Destroys blocks in 4-block radius
  - Creates particle effects
- **Combat System**:
  - Melee attacks
  - Mob damage to player
  - Health regeneration when well-fed

### Player Systems
- **Movement**:
  - Walking, sprinting, sneaking
  - Jumping and swimming
  - Smooth camera controls
- **Mining System**:
  - Progressive block breaking with visual feedback
  - Different hardness levels per block type
  - Particle effects on break
- **Building**: Place and break 35+ block types
- **Experience System**:
  - Gain XP from mining ores and killing mobs
  - Level progression with XP bar
  - Minecraft-style XP formula
- **Hunger System**:
  - Hunger depletes over time
  - Sprinting increases hunger drain
  - Health regenerates when hunger is high
  - Starvation damage when hunger is empty
- **Fall Damage**: Realistic damage after falling 3+ blocks

### Block Types
- **Terrain**: Stone, Dirt, Grass, Sand, Gravel, Snow, Ice
- **Ores**: Coal, Iron, Gold, Diamond
- **Wood**: Oak Wood, Jungle Wood, Oak Leaves, Jungle Leaves
- **Building**: Cobblestone, Mossy Cobblestone, Brick, Glass, Obsidian
- **Decoration**: Torch, Bookshelf, Pumpkin, Mushroom, Vine, Cactus
- **Functional**: Crafting Table, Furnace, Chest, Spawner
- **Special**: TNT, Fire, Bedrock, Water

### Rendering
- **Dynamic Sky**: Day/night cycle with realistic sky colors
- **Weather System**: Rain and snow particles based on biome
- **Distance Fog**: Atmospheric depth effect
- **Particle Effects**: Block breaking, explosions, weather
- **UI Elements**:
  - Health bar (hearts)
  - Hunger bar (drumsticks)
  - Experience bar with level display
  - Hotbar with block selection
  - Debug overlay (F3)

### Performance
- **Greedy Meshing**: 80-90% vertex reduction
- **Frustum Culling**: Only renders visible chunks
- **Chunk Streaming**: Dynamic loading/unloading around player
- **Parallel Generation**: Multithreaded world generation with rayon
- **LTO Optimization**: Maximum release build performance

### Multiplayer (Experimental)
- Server/client architecture
- Real-time player synchronization
- Shared world modifications
- Chat system with message history

### Technical
- Built with Rust using wgpu for cross-platform GPU rendering
- Supports Vulkan, Metal, DX12, and WebGPU backends
- WGSL shaders for all rendering
- SIMD-optimized math with glam
- Async networking with tokio

---

*RustCraft - A Minecraft-inspired voxel engine built with Rust*
