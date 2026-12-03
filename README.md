# VoxelGameEngine

**Current Version:** `Alpha 0.3.0`

This is an attempt to develop an experimental voxel game engine built from scratch with Rust and Bevy (`0.20`).

The project focuses on a fully editable procedural voxel world with 1.0 m³ blocks.

The long-term goal is to build a performant procedural voxel game with large-world streaming, runtime terrain editing, configurable generation, multiple gameplay modes, dynamic fluids, and extensive development tooling.

More information about how the project works and future plans can be found in:

- [project_context.md](docs/project_context.md) — Current engine architecture and implemented systems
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
Right Mouse       Place block / Hold to eat or drink / Scoop or pour buckets / Milk cows & goats / Toggle lamps & globes
Middle Mouse      Pick block (Creative: clone any block / Survival: pull from hotbar or inventory)

1 - 9             Hotbar slot selection (9 primary slots)
Mouse Wheel       Scroll hotbar slots (when not zooming)
Q                 Drop active hotbar item (3D item drop)
R                 Block shape (Tap: cycle / Hold: 4-slice radial menu; locked on decorative/custom blocks)
T                 Rotate block shape 90° clockwise (locked on non-rotatable blocks)

ESC               System Menu & 6-Tab Top Bar (Inventory, Skills, Journal, Quests, World Map, System)
Q / E (in menu)   Cycle between top bar menu tabs
Tab               Personal Inventory / Creative Catalog
H                 Skills & Character Sheet (60 skills across 4 general trees + dynamic Racial tree)
J                 Journal (Live Almanac, Searchable 7-Tab Compendium: 78 Biomes, Bestiary & Races, Flora, Agriculture & Foods, Blocks, Decorations, Items, Statistics)
K                 Quests & Objectives
M                 World Map (Full-screen interactive map with right sidebar & Adventure Atlas Overlay filters)

F1                Toggle Inspector (bevy_egui: Terrain & World Generation + Entities & Mobs spawner)
F2                Chunk debug borders
F3                Toggle HUD (FPS Only / Compact / Full debug)
Shift + F3        Toggle HUD visibility (Show / Hide)
F4                Cycle Game Mode (Survival / Creative / Spectator)
F5                First / Third person (3-race / 9-subrace custom voxel character rig, head tracking, 3D held items & animations)
F6                Day / Night cycle (Click: step phase / Hold: scrub time)
F7                Weather cycle (Click: step weather / Shift+F7 or Hold: dynamic simulation)
F8                Toggle Free Cam (detached noclip camera without moving player or streaming chunks)
F9                Capture Screenshot (Clean No-HUD or Full HUD mode in Settings -> Accessibility; saved to Pictures/VoxelEngine)
```

## Current Project Structure

```text
assets/
├── fonts/
│   ├── ari-w9500-condensed-bold.ttf
│   ├── ari-w9500-condensed-display.ttf
│   └── ari-w9500-condensed.ttf
├── lang/
│   ├── en_us.json
│   └── pt_br.json
├── maps/
│   └── adventure/
│       ├── heightmap.png
│       ├── macro_biomes.png
│       ├── map_preview.png
│       ├── micro_biomes.png
│       ├── world_continents.png
│       ├── world_landmass.png
│       └── world_regions.png
├── shaders/
│   ├── grass_blades.wesl
│   ├── grass_plant.wesl
│   ├── post_process.wesl
│   ├── sky_dome.wesl
│   ├── voxel_opaque.wesl
│   ├── voxel_prepass.wesl
│   └── voxel_transparent.wesl
├── sounds/
│   ├── ambience/
│   ├── blocks/
│   ├── footsteps/
│   ├── liquids/
│   ├── music/
│   ├── ui/
│   └── weather/
├── textures/
│   ├── blocks/
│   ├── entities/
│   ├── environments/
│   ├── interfaces/
│   ├── items/
│   ├── masks/
│   ├── models/
│   ├── particles/
│   └── shaders/
│       └── foliage/
└── icon.ico

docs/
├── biomes_design.md
├── blocks_design.md
├── project_context.md
└── project_roadmap.md

src/
├── audio/
│   ├── ambience.rs
│   ├── block_audio.rs
│   ├── footsteps.rs
│   ├── material.rs
│   ├── mod.rs
│   ├── music.rs
│   ├── settings.rs
│   ├── sfx.rs
│   ├── ui.rs
│   └── weather_audio.rs
├── core/
│   ├── config.rs
│   ├── controls.rs
│   ├── dev_stats.rs
│   ├── dynamic_fps.rs
│   ├── font.rs
│   ├── input_prompts.rs
│   ├── localization.rs
│   ├── math.rs
│   ├── mod.rs
│   ├── noise.rs
│   ├── render_scale.rs
│   ├── screenshots.rs
│   ├── ui_scale.rs
│   ├── window_aspect.rs
│   └── window_clip.rs
├── entities/
│   ├── ai.rs
│   ├── combat.rs
│   ├── mod.rs
│   ├── physics.rs
│   ├── rig.rs
│   ├── skin.rs
│   ├── spawner.rs
│   └── species.rs
├── environment/
│   ├── foliage/
│   │   ├── config.rs
│   │   ├── generator.rs
│   │   ├── material.rs
│   │   ├── mod.rs
│   │   ├── particles.rs
│   │   ├── trail.rs
│   │   └── uniforms.rs
│   ├── weather/
│   │   ├── particles/
│   │   │   ├── buffer.rs
│   │   │   ├── emitters.rs
│   │   │   ├── mod.rs
│   │   │   └── renderer.rs
│   │   ├── lightning.rs
│   │   ├── mod.rs
│   │   ├── state.rs
│   │   └── wind.rs
│   ├── particles/
│   │   ├── ambient_fish.rs
│   │   ├── dragonflies.rs
│   │   ├── fluid_bubbles.rs
│   │   ├── fluid_splashes.rs
│   │   ├── mod.rs
│   │   ├── shooting_stars.rs
│   │   ├── water_godrays.rs
│   │   ├── wind_streaks.rs
│   │   └── world_particles.rs
│   ├── atmosphere.rs
│   ├── celestial.rs
│   ├── clouds.rs
│   ├── mod.rs
│   ├── post_process.rs
│   ├── sky.rs
│   ├── stars.rs
│   └── time.rs
├── gameplay/
│   ├── consumables.rs
│   ├── crops.rs
│   ├── debug.rs
│   ├── feedback.rs
│   ├── icon.rs
│   ├── interaction.rs
│   ├── item_drops.rs
│   ├── mod.rs
│   ├── radial_menu.rs
│   ├── shaping.rs
│   ├── target_hud.rs
│   └── targeting.rs
├── generation/
│   ├── adventure_map.rs
│   ├── biome.rs
│   ├── flora.rs
│   ├── generator.rs
│   ├── inspector.rs
│   ├── laboratory_map.rs
│   ├── mod.rs
│   ├── ores.rs
│   ├── strata.rs
│   └── trees.rs
├── map/
│   ├── cache.rs
│   ├── color.rs
│   ├── minimap.rs
│   ├── mod.rs
│   └── world_map.rs
├── menu/
│   ├── controls.rs
│   ├── creative_inventory.rs
│   ├── journal.rs
│   ├── loading.rs
│   ├── main_menu.rs
│   ├── menu_bar.rs
│   ├── mod.rs
│   ├── pause.rs
│   ├── quests.rs
│   ├── race_selection.rs
│   ├── screenshots.rs
│   ├── settings.rs
│   ├── skills.rs
│   └── theme.rs
├── meshing/
│   ├── shapes/
│   │   ├── fixtures.rs
│   │   ├── mod.rs
│   │   ├── pillars_walls.rs
│   │   └── slabs_stairs.rs
│   ├── async_mesher.rs
│   ├── culling.rs
│   ├── greedy.rs
│   ├── lod.rs
│   ├── mod.rs
│   ├── pipeline.rs
│   └── textures.rs
├── player/
│   ├── appearance.rs
│   ├── camera.rs
│   ├── collision.rs
│   ├── controller.rs
│   ├── dynamic_light.rs
│   ├── game_mode.rs
│   ├── hotbar.rs
│   ├── inventory.rs
│   ├── mod.rs
│   ├── model.rs
│   ├── movement.rs
│   ├── race.rs
│   ├── spectator.rs
│   ├── state.rs
│   ├── survival_hud.rs
│   └── water.rs
├── simulation/
│   ├── crops.rs
│   ├── fluid.rs
│   ├── lighting.rs
│   └── mod.rs
├── world/
│   ├── block/
│   │   ├── catalog.rs
│   │   ├── connection.rs
│   │   ├── data.rs
│   │   ├── mod.rs
│   │   ├── props.rs
│   │   ├── shape.rs
│   │   └── voxel.rs
│   ├── streaming/
│   │   ├── loader.rs
│   │   ├── lod_scheduler.rs
│   │   ├── manager.rs
│   │   ├── mod.rs
│   │   ├── planner.rs
│   │   ├── queues.rs
│   │   └── unloader.rs
│   ├── cache.rs
│   ├── chunk.rs
│   ├── mod.rs
│   ├── modifications.rs
│   └── storage.rs
├── lib.rs
└── main.rs

tests/
├── suite/
│   ├── audio.rs
│   ├── block.rs
│   ├── chunk.rs
│   ├── config.rs
│   ├── connection.rs
│   ├── controls.rs
│   ├── crop_gameplay.rs
│   ├── crops.rs
│   ├── culling.rs
│   ├── foliage.rs
│   ├── localization.rs
│   ├── menu.rs
│   ├── noise.rs
│   ├── ores.rs
│   ├── texture.rs
│   └── weather.rs
└── integration_tests.rs
```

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

While the project adopts this distinctive visual language, the textures are not direct or identical 1:1 copies. Virtually all textures in the engine have been custom-crafted, repainted, recolored, expanded with animation frames, or tailored specifically for this engine. Both creators are credited here as a matter of creative inspiration, artistic acknowledgement, and legal safety.

## License

License not yet defined.
