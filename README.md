# RustCraft

A high-performance Minecraft-style voxel engine written in Rust using wgpu for modern GPU rendering.

```
    ____             __  ______            ______
   / __ \__  _______/ /_/ ____/________ _/ __/ /_
  / /_/ / / / / ___/ __/ /   / ___/ __ `/ /_/ __/
 / _, _/ /_/ (__  ) /_/ /___/ /  / /_/ / __/ /_
/_/ |_|\__,_/____/\__/\____/_/   \__,_/_/  \__/
```

## Features

### World Generation
- Procedural infinite terrain using Perlin noise
- **6 Biomes**: Plains, Desert, Forest, Snow, Jungle, Swamp
- **Cave Systems**: Spaghetti caves, ravines, underground water pools
- **Structures**: Trees, jungle trees with vines, cacti, mushrooms, pumpkins
- **Underground Dungeons**: Mossy cobblestone rooms with spawners and chests
- **Ore Generation**: Coal, iron, gold, and diamond at varying depths

### Gameplay
- **Mining System**: Progressive block breaking with different hardness levels
- **Building**: Place and break 30+ block types
- **Combat**: Fight hostile mobs in melee combat
- **Experience System**: Gain XP from mining ores and killing mobs, level up
- **Hunger System**: Manage hunger for health regeneration
- **Fall Damage**: Realistic fall damage after 3+ blocks

### Mobs & Creatures
| Passive | Hostile |
|---------|---------|
| Pig | Zombie |
| Sheep | Skeleton |
| Chicken | Spider |
| Cow | Creeper |

- **Day/Night Cycle**: Hostile mobs spawn at night, burn during day
- **Creeper Explosions**: Destroys blocks in 4-block radius
- **AI Behaviors**: Wandering, chasing, attacking, fleeing

### Rendering
- **Dynamic Sky**: Day/night cycle with realistic colors
- **Weather System**: Rain and snow particles
- **Distance Fog**: Atmospheric depth
- **Particle Effects**: Block breaking, explosions
- **UI**: Health, hunger, XP bar, hotbar, debug overlay (F3)

### Multiplayer (Experimental)
- Server/client architecture
- Player synchronization
- Shared world modifications
- Chat system

## Controls

| Key | Action |
|-----|--------|
| `W` `A` `S` `D` | Move |
| `Mouse` | Look around |
| `Left Click` (hold) | Mine block |
| `Right Click` | Place block |
| `Space` | Jump / Swim up |
| `Shift` | Sneak / Swim down |
| `Ctrl` | Sprint |
| `1`-`9` / `Scroll` | Select hotbar slot |
| `F3` | Toggle debug overlay |
| `M` | Connect to multiplayer |

## Installation

### Prerequisites
- Rust 1.70+ (stable)
- GPU with Vulkan, Metal, DX12, or WebGPU support

### Build & Run

```bash
# Clone the repository
git clone https://github.com/yourusername/rustcraft.git
cd rustcraft

# Run in release mode (recommended)
cargo run --release --bin rustcraft
```

### Multiplayer

```bash
# Terminal 1: Start server
cargo run --release --bin rustcraft-server

# Terminal 2: Start client, press M to connect
cargo run --release --bin rustcraft
```

## Block Types

| Category | Blocks |
|----------|--------|
| **Terrain** | Stone, Dirt, Grass, Sand, Gravel, Snow |
| **Ores** | Coal, Iron, Gold, Diamond |
| **Wood** | Oak Wood, Jungle Wood, Leaves |
| **Building** | Cobblestone, Brick, Glass, Obsidian |
| **Decoration** | Torch, Bookshelf, Pumpkin, Mushroom |
| **Special** | TNT, Spawner, Chest, Bedrock |

## Performance

- **Greedy Meshing**: 80-90% vertex reduction
- **Frustum Culling**: Only renders visible chunks
- **Chunk Streaming**: Dynamic loading around player
- **Parallel Generation**: Multithreaded with rayon
- **LTO Optimization**: Maximum release performance

## Project Structure

```
rustcraft/
├── src/
│   ├── main.rs           # Client entry
│   ├── server_main.rs    # Server entry
│   ├── engine/           # Core systems
│   ├── world/            # World & terrain
│   ├── player/           # Player mechanics
│   ├── render/           # Graphics
│   ├── network/          # Multiplayer
│   └── utils/            # Utilities
└── assets/shaders/       # WGSL shaders
```

## Tech Stack

| Library | Purpose |
|---------|---------|
| [wgpu](https://wgpu.rs/) | Modern GPU API |
| [winit](https://github.com/rust-windowing/winit) | Windowing |
| [glam](https://github.com/bitshifter/glam-rs) | SIMD math |
| [noise](https://docs.rs/noise/) | Terrain generation |
| [rayon](https://github.com/rayon-rs/rayon) | Parallelism |
| [tokio](https://tokio.rs/) | Async networking |

## License

MIT License - see [LICENSE](LICENSE) for details.

---

*Inspired by Minecraft. Built with Rust.*
