# VoxelGameEngine

**Current Version:** `Alpha 0.4.0`

This is an attempt to develop an experimental voxel game engine built from scratch with Rust and Bevy (`0.20`).

The project focuses on a fully editable procedural voxel world with 1.0 m³ blocks.

The long-term goal is to build a performant procedural voxel game with large-world streaming, runtime terrain editing, configurable generation, multiple gameplay modes, dynamic fluids, and extensive development tooling.

More information about how the project works and future plans can be found in:

- [project_context.md](docs/project_context.md) — Current engine architecture, implemented systems, and full project structure
- [blocks_design.md](docs/blocks_design.md) — Master block & item registry catalog (1,007 entries)
- [biomes_design.md](docs/biomes_design.md) — Biome definitions and design reference
- [lore_design.md](docs/lore_design.md) — World lore, regions, races, and naming skeleton (Phase 8)
- [quests_design.md](docs/quests_design.md) — Quests, objectives, and tracking design skeleton (Phase 9)
- [project_roadmap.md](docs/project_roadmap.md) — Development milestones and active roadmap

## Current Game Controls

All primary controls can also be rebound in-game via **Settings / Controls**.

```text
Mouse             Look

W                 Forward / Swim forward
S                 Backward / Swim backward
A                 Left
D                 Right

Shift             Sprint / Fast swim / Fast flight

Space             Jump / Swim up / Fly up
Double Space      Toggle Creative flight
Ctrl              Crouch (with ledge-fall prevention) / Swim down / Fly down
C                 Crawl (0.45m prone posture through low openings)
Z                 Camera Zoom (Hold Z + Mouse Wheel to adjust magnification)

Left Mouse        Break block / Melee attack mobs
Right Mouse       Place block / Apply Bone Meal / Hold to eat or drink / Scoop or pour buckets / Milk cows & goats / Toggle lamps, books, candles & globes
Ctrl + Right      Place 3D buckets, books, or explosives directly in the world
Middle Mouse      Pick block (Creative: clone any block / Survival: pull from hotbar or inventory)

1 - 9             Hotbar slot selection (9 primary slots)
Mouse Wheel       Scroll hotbar slots (when not zooming)
Q                 Drop active hotbar item (3D item drop)
R                 Block shape (Tap: cycle / Hold: 4-slice radial menu; locked on decorative/custom blocks)
T                 Rotate block shape 90° clockwise (locked on non-rotatable blocks)

ESC               System Menu & Dark Fantasy 6-Tab Top Bar (Inventory, Skills, Journal, Quests, World Map, System)
Q / E (in menu)   Cycle between top bar menu tabs
Tab               Personal Inventory / Creative Catalog
H                 Skills & Character Sheet (60 skills across 4 general trees + dynamic Racial tree)
J                 Journal (Live Almanac, Searchable 7-Tab Compendium: 26 Biomes, Bestiary & Races, Flora, Agriculture & Foods, Blocks, Decorations, Items, Statistics)
K                 Quests (UI placeholder tab)
M                 World Map (Full-screen interactive map with right sidebar & Biome Atlas Overlay filters)

F1                Toggle Inspector (bevy_egui: Terrain & World Generation + Entities & Mobs spawner)
F2                Chunk debug borders
F3                Toggle HUD (FPS + Frametime / Compact / Full debug; synced with Settings)
Shift + F3        Toggle HUD visibility (Show / Hide)
F4                Cycle Game Mode (Survival / Creative / Spectator)
F5                First / Third person (3-race / 9-subrace custom voxel character rig, head tracking, 3D held items & animations)
F6                Day / Night cycle (Click: step phase / Hold: scrub time)
F7                Weather cycle (Click: step weather / Shift+F7 or Hold: dynamic simulation)
F8                Toggle Free Cam (detached noclip camera without moving player or streaming chunks)
F9                Capture Screenshot (Clean No-HUD or Full HUD mode in Settings -> Accessibility; saved to Pictures/VoxelEngine)
F11               Update Main Menu camera viewpoint (while in Diorama Editor via Settings)
```

## Project Structure

The full workspace directory layout (assets, shaders, docs, source modules, and integration test suite) is maintained in [docs/project_context.md](docs/project_context.md#current-project-structure) to keep this README concise.

## Development Commands

Run:

```bash
cargo run
```

Fast optimized dev build:

```bash
cargo run --profile dev-fast
```

Release build:

```bash
cargo run --release
```

Release build without dev-tools (`bevy_egui` inspectors & F3 debug stats disabled):

```bash
cargo run --release --no-default-features
```

Run automated test suite:

```bash
cargo test
```

Recommended before commits:

```bash
cargo fmt
cargo check
cargo clippy
```

## Artificial Intelligence Usage Disclaimer

In the development of this project, I use AI tools as technical assistants. They are utilized across several support workflows, including:

- Code translation and syntax refactoring
- Bug fixing, debugging assistance, and troubleshooting
- Brainstorming technical solutions and architectural planning
- Researching performance optimization strategies and documentation

At the same time, all creative direction, core design concepts, texture creation, and artistic vision remain entirely human-driven.

## Third-Party Assets & Textures Disclaimer

This project is an experimental, independent voxel game engine in active early development. It is not being commercially distributed, monetized, or sold.

The texturing aesthetic and art direction of the game are heavily inspired by the visual style and rustic low-fantasy design found in classic 16x16 resource packs, primarily:

- **Ashen** by [Aim_Boot](https://modrinth.com/resourcepack/ashen) (Visual Style & Art Inspiration)
- **Excalibur** by [Maffhew](https://modrinth.com/resourcepack/excal) (Aesthetic Inspiration & Reference)
- **HackerNoon Pixel Icon Library** ([hackernoon/pixel-icon-library](https://github.com/hackernoon/pixel-icon-library), CC BY 4.0) — Solid UI icon glyphs rasterized under `assets/textures/interfaces/icons/ui/`

While the project adopts this distinctive visual language, the textures are not direct or identical 1:1 copies. Virtually all textures in the engine have been custom-crafted, repainted, recolored, expanded with animation frames, or tailored specifically for this engine. Both creators are credited here as a matter of creative inspiration, artistic acknowledgement, and legal safety.

## License

License not yet defined.
