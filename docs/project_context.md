# Voxel Game Engine - Current Project Context

This is an attempt to develop an experimental voxel engine and game, built from scratch using Rust and Bevy.

---

## Core Concepts

Built from scratch in Rust on **Bevy 0.20** with custom **WESL** shaders and assembled through `VoxelEnginePlugins` (`src/lib.rs`, with optional `dev-tools` Cargo feature gating `bevy_egui` inspectors & `DevStatsPlugin`), the engine offers three selectable world modes launched from the **New Game** cascade — **Campaign Mode** (curated 3-continent Adventure World prototype in `src/generation/adventure/` + `assets/worlds/adventure_landmass.png` with declarative biome zones, mountain ridges, ocean zones, and POI anchors), **Biome Laboratory** (`2,880 × 2,880` radial 26-biome showcase atlas), and **Display World** (`assets/worlds/display_world.dworld`, a `10×10`-chunk flat showcase gallery displaying every block, liquid, crop, 3D model, bounded distant LODs, and the `133`-plot asset library wing with `133` `.dprefab` assets plus `PrefabSocket` Jigsaw assembly, semantic prefab export, standalone **Prefab Library Editor** inspector, and in-game save support) — alongside a live 3D **Menu Diorama** (`assets/scenes/menu_diorama.dworld`, unified `SCENE_WORLD_V1` format locked to `04:10 AM` with a flowing waterfall and built-in Diorama Editor in Settings). All worlds are built on 1.0 m voxels organized into 16 × 16 × 16 chunks, pairing greedy meshing (`src/meshing/`) with custom 3D block geometry across **1,127 registry entries** (`4` internal markers + `1,123` active blocks & items in `Voxel::ALL`, including `90` `Voxel::Spawn*` summoning miniatures, `15` 3-category walkable 3D `Ore*Cluster` nodes, `4` solid glinted crystal blocks, `11` connected 5-tile CTM glass blocks (`Clear`, darker `Tinted`, `White`, `Black`, and `7` stained colors with multi-step centroid-sorted refraction & rain streaks), `MAX_VOXEL_TYPES = 2048`, `60` `BlockShape` variants, backed by `1,374` block textures, `395` item icons, `119` masks, `57` UI icons, `164` particle sprites, `4` 3D armor atlases, `11` 3D cloak textures, `3` 3D accessory/quiver textures, and complete EN/PT-BR localization — including 3-mode `LeavesStyle` `Blocky`/`Fancy`/`Hybrid` with matte PBR & spherical canopy normals, 3D crops, 4 distinct 3D mushroom species + wall shelf mushrooms, `16` stripped wood logs, Cypress & Banyan tree families (with contextual 1–2 block `CypressKnee` spires and 5-segment hanging/grounded `BanyanRoot` aerial roots), Driftwood coastal prefabs, `11` fur/wool/fabric carpets with overhang side trim, `40` flower entries across `13` single-block species with custom 3D star/splayed/rosette/basal/epiphyte silhouettes, `11` double-tall flowers with stochastic color variants, plus `5` stackable 1..4 `BlockShape::FlowerBed` flowers (3 floor + 2 wall sharing `flower_petal_stem.png`), 3D aloe rosettes, desert bloom, animated double-tall sea whips & pondweed (with floating rooted `AquaPondweedMat`), `ConnectedSheet` 2×2 auto-connected sheets (`AquaAlgae`, `VegeMossClump`, `VegeArcticMossClump`, `VegeLichen`, 3D layered `VegeIvy` with random flowering) conforming to Slabs/Stairs/Columns, `ArcticMossVines`/`ArcticMossSetae`, stackable `AquaDeadAlgae`, sand pile & moss clump drops, standard & large ceramic pots (interactive `FlowerPot` / `FlowerPotLarge` holding all `13` single-block and `11` double-tall flowers with zero extra item IDs), 9-color corals & wall shelf corals, interactive hinged 3D giant clams with pearls, 4-quadrant waterlogged seashells/barnacles/sea urchins/sea pickles, 3-color fan worms, 9 crafting fabrics, stackable candles & candle holders, empty & liquid-filled 3D buckets, books, explosives, recessed barrels/crates/bookshelves/nests, 2-block ant/termite spires, exclusive 3D poop piles, speleothem spikes with exact stepped collision, seamless L/T/cross tree branches, palm skirts, willow strands, 3D sugarcane, 3D wall vines, flat/extruded floating aquatic pads including dwarf lily pads & stackable conferva, floating leaf litter, jungle brake, double-tall elephant ears, flowering stackable clovers, beachgrass, cottongrass with drifting cotton particles on a `128×256` world particle atlas, iron chains/lanterns/gravestones, and crisp 1:1 animated waterfalls), directional placement, multi-layer solid geological strata & ores (legacy caves removed pending v0.4 Phase 5 massive subterranean caverns refactor), 26 surface biomes, elevated lakes & stepped rivers, dynamic fluids (normal-mode pixel-snapped wave normals, Beer-Lambert depth absorption, animated 2-layer pixel-art shoreline foam, waterfall mist/spray particles & looping `waterfall_loop.wav` proximity audio, plus an optional `Off`/`On` experimental Painterly Kuwahara toggle in `Settings → Shaders` left off by default, plus Phase 11 **Hybrid PBR Materials** with 100%-coverage per-layer `2048×2` material LUT, optional `_n`/`_s` sidecar array support, distance-faded texel micro-relief normals, crevice micro-AO, and grazing reflections configurable via `HybridPbrMode` (`Rich` default), and **Phase 17 Atmospheric Visuals** featuring a dedicated centroid-sorted multi-step transmissive `ChunkMaterial.glass` (`glass` + `glass_colored` `AlphaMode::Blend`, `steps: 4`, backing `view_transmission_texture` for glass-behind-glass refraction, Water SSR, and Ice SSR), frosted glacial `FrostIce` refraction & visible Traced Ice Reflections, nighttime-attenuated glass lighting, energy-conserving `Bloom::NATURAL` `BloomMode` (`Off/Subtle/Standard/Rich`, default `0.20`), menu-safe subtle **Depth Blur** (`bool` toggle in `Settings → Camera`), standalone `VignetteMode` (`Off/Low/Medium/High`) and `ChromaticAberrationMode` (`Off/Subtle/High`) in `Settings → Camera`, `CloudMaterial` sunlit silver-lining clouds, drifting clouds in reflections, golden-hour light shafts, volumetric height fog with Mie sun-inscattering, interactive water ripples, half underwater meniscus view, fading pixel-art snow/sand/mud footprints, 3-term analytical voxel GI, and strengthened grounded 3D contact micro-AO (`0.50..1.0` over `0.32m`)), procedural GPU grass, delayed HUD biome discovery banners, per-biome automatic weather rules, and a continuous day/night, lunar, and seasonal simulation.

On top of the voxel foundation, the project implements a **Survival-first** gameplay loop (alongside Creative and Spectator modes) featuring non-lethal Hunger/Thirst/Climate Temperature & Campfire Rested comfort systems, hold-RMB eating/drinking with 3-slot timed food buffs, tool-based harvesting, block durability, Survival **item durability** (color-coded bars on Hotbar/Offhand/Inventory/Armor/Accessory slots, mining/combat/armor wear, breakage toasts, and drop/pickup preservation), real `EquipmentStats` (Defense, Cold/Heat resist, Max HP/Stamina/Mana, Mana Regen, Melee Bonus) with differentiated `Copper < Iron < Silver` tool/weapon tiers, full **3D character equipment** across all 3 rigs (`src/player/model/equipment.rs`: `Leather`/`Copper`/`Iron`/`Silver` armor atlases, complete inner limb coverage & helmet hair suppression, `11` cloaks across `9` Woven colors + sculpted `Fur` & `Leaf` with wind/run sway, 3D Quiver, and textured sculpted Necklaces & Rings), an expanded **Bone Meal** system (`src/gameplay/bone_meal.rs` covering crops, hanging tree fruits, saplings, giant mushrooms, vertical stalks, hanging flora/vines, underwater algae/coral walls, clovers, pixel-art sparkle particles, and 3-category SFX), a modular **Entities & Mobs** subsystem (`src/entities/`: **90** total entities across **130** hierarchical JSON models and **230** PNG textures — **63** custom-UV wildlife species with **57** baby forms, **18** custom-UV weapon-free hostile subraces across **54** hand-shaded pixel-art UV PNGs covering Orcs, Goblins, Trolls, 3 distinct Skeleton silhouettes, 3 glossy Slimes matching existing blocks/drops, blocky Ghoul, hovering void-hooded Wraith, and hovering translucent Banshee, plus **9** randomized playable-race neutral NPCs; stealth-aware AI, hover/squash-stretch kinematics, yaw-rotated OBB hitboxes with foot-safe LOS, calm passive wildlife in Creative mode, melee combat with hit-flash & themed impact particles, software-rendered live 3D isometric portraits for Target HUD, Journal Bestiary & **90** Creative summoning miniatures with randomized skin variants, **502** dedicated `.ogg` creature sound assets across **61** folders, and feature-gated `inspector.rs`), a 36-slot inventory (`src/menu/inventory/`) with functional Armor/Cloak/Gloves/Ring/Necklace/Utility slots, live mouse-tracking 3D character render, and multi-line stat/durability tooltips, a 3-race / 9-origin attribute & skill system paired with a full **Character Creator** (`src/menu/race_selection/`), an interactive minimap with right-edge vertical Time/Weather/Biome readout and modular full-screen world map (`src/map/world_map/`), a localized **Dark Fantasy UI** (`src/menu/`, `src/player/hud/`, `alkhemikal.ttf` heading font + `crimson_pro.ttf` body font, Obsidian/Silver/Crimson containers, torn-edge cloth banners with a uniform `540px` cascade/detail width, crimson ribbon buttons, modular 5-piece tab underlines, shared `DarkFantasyUiKit` resource, unified movable-caret text input (`src/menu/text_input.rs`) with global hotkey locking, functional **Phase 3 Skills** (`src/player/skills.rs`: `52` active 3-rank passive skills + `8` gated future-system skills with Respec & per-character persistence in `characters.json`), Campaign save-slot manager (`src/world/saves.rs`, gitignored `saves/`), per-world `Time Flow` in `Pause → World & Session`, and F3 `DebugHudMode` HUD synced cleanly with `LocalConfig`), decoupled `src/core/` infrastructure (`CoreRuntimeBridge` and `LocalConfig` as single settings source of truth), and a spatialized multi-channel audio engine (with tuned `low_pass(1450)` underwater muffling, Survival progressive block-hit audio, vitals heartbeat/ringing cues, and live output-device switching), hybrid pixel-art camera screen visuals (`src/environment/screen_visuals/`), procedural facial expressions & progressive injuries (`CharacterFaceState`), and a live 30 Hz 3D HUD portrait.

---

## Current World Scale, Time & Environment

### Spatial & Vertical Scale

- **Voxel & Chunk Geometry**:
  - 1.0 m voxels; full 1 m³ blocks form the base unit of the world (0.5 m sub-voxels removed).
  - Each chunk contains 16 × 16 × 16 voxels (4,096 voxels, 16 m × 16 m × 16 m physical section).
- **Horizontal Streaming**: Bounded worlds across **Campaign Mode** (curated 3-continent `adventure_landmass.png` prototype with declarative `world_def.rs` zones), **Biome Laboratory** (`2,880 × 2,880` radial 26-biome atlas auto-preloaded on World Map), and **Display World** (`10×10` chunks flat showcase gallery).
- **Vertical Limits**: Chunk Y `-16` to `+16` (`-256` to `+256` blocks; 512 blocks total playable height).
- **Elevation Landmarks**:
  - Indestructible Bedrock / Mantle floor: `Y = -254` (100% solid rock & ore strata below surface; subterranean caves & underground biomes removed until the v0.4 Phase 5 massive subterranean caverns refactor)
  - Sea level: `Y = 12` (baseline terrain elevation: `Y = 16`, plus elevated inland lakes/oases and stepped rivers above `Y = 12`)
  - Cloud layers: 2 active layers at `Y = 168.0 m` (cumulus) and `Y = 215.0 m` (altocumulus), with a 3rd configurable cirrus layer at `Y = 275.0 m`, rendered in `Fancy3D` with vertical **Gradient Clouds** top-fade transparency and camera-relative particle sorting so smoke & embers always render cleanly in front of clouds.
- **Render Distance**: Default 12 chunks (LOD chunk radius also set to 12); chunks are generated, meshed, and unloaded dynamically as the player moves.

### Time, Calendar & Seasons

- **Day / Night Cycle**: 24 real-world minutes (`1440.0 s`, 1 real minute = 1 in-game hour), divided into 4 phases (`Morning`, `Noon`, `Evening`, `Night`). Tap `F6` to step phases or hold `F6` to scrub time continuously.
- **Lunar Cycle & Months**: 28 days per month across 8 moon phases (`New Moon`, `Waxing Crescent`, `First Quarter`, `Waxing Gibbous`, `Full Moon`, `Waning Gibbous`, `Last Quarter`, `Waning Crescent`), each lasting 3–4 days with night illuminance scaling from `0.05` (New Moon) to `1.0` (Full Moon).
- **Seasons & Year**: 4 seasons (`Spring`, `Summer`, `Autumn`, `Winter`) lasting 3 months (84 days) each, totaling 12 months / 336 days per year.

### Weather & Wind

- **Weather States (7 total)**: `Clear`, `Rain`, `HeavyRain`, `Thunderstorm`, `Snow`, `Blizzard`, and `DustStorm` (tap `F7` to cycle manually; `Shift+F7` or hold `F7` to restore automatic simulation).
- **Dynamic Cycle & Transitions**: Smooth ~3 s cross-fades between states, 45 s of post-precipitation ground mist after rain/storms, and automatic scheduling (60% Clear for 8–16 min, 20% Rain for 4–8 min, 10% Heavy Rain, 10% Thunderstorm).
- **3D Harmonic Wind**: Continuous dual-harmonic wind field scaling with elevation (`Y = 50` calm valleys to `Y = 90` mountain gusts) and amplified during storms, blizzards, and dust storms.

### World Physics

- **Gravity & Jumping**: Gravity `24.0 m/s²`, terminal velocity `50.0 m/s`, base jump velocity `8.0 m/s`.
- **Base Movement Speeds**: Walk `5.0 m/s`, Sprint `8.0 m/s`, Crouch `55%` (`2.75 m/s`), Crawl `35%` (`1.75 m/s`), Fly `7.0 m/s`, Fast Fly `15.0 m/s`.
- **Water Physics**: Water gravity `4.5 m/s²`, buoyancy `6.5 m/s²`, swim speed `3.0 m/s` (`4.5 m/s` fast swim), max ascend/descend speed `4.0 m/s`.

---

## Player System

The engine has a dedicated player system separate from the voxel engine.

Current dimensions & stances:

- Width: 0.60 m
- Standing: height 1.80 m, eye height 1.62 m
- Crouching: height 1.30 m, eye height 1.20 m, speed reduced to 55%, edge drop/ledge prevention
- Crawling: height 0.45 m, eye height 0.40 m, speed reduced to 35%, 1-voxel high openings (0.5 m) with headroom safety checks preventing uncrawling under ceilings

Camera System:

- Default FOV: 90 degrees (configurable 60°..=110° via in-game Settings)
- Dynamic FOV Kick: smooth +8° expansion when sprinting or flying fast
- View Bobbing: subtle sinusoidal head bobbing during grounded movement (toggleable in Settings)
- Camera Zoom: dynamic magnification (`Z` + Mouse Wheel up to 20x zoom) with mouse sensitivity dampening
- First-Person Camera: true first-person body view with eye offset (head hidden to prevent interior clipping; looking down frames the animated chest, arms, and legs naturally)
- Third-Person Camera (`F5`): orbiting camera with configurable distance (1.5 m–8.0 m), optional camera smoothing, selectable `Centered` or `Over-the-Shoulder` framing, optional `Free 360° Orbit` (rotates freely around the stationary character without turning the body), dynamic raycast block collision prevention to avoid clipping underground/walls, and independent head pitch/yaw tracking

Player Model, 3-Race / 9-Subrace System & Held Items:

- Modular 2-segment articulated voxel character rig (`LeftForearm`/`RightForearm`/`LeftShin`/`RightShin` with telescoping knee/elbow plugs for gap-free bending; preview/portrait rigs remain single-piece) with reactive PBR materials driven by `SelectedSubrace` palettes and `CharacterRace` silhouettes.
- **3 classic playable core races × 3 subraces each (9 playable origins)**:
  - **Humans**: `Northern Human` (`Nordling`), `Southern Human` (`Sunlander`), `Coastal Human` (`CoastalHuman`)
  - **Elves**: `Wood Elf` (`WoodElf`), `Dark Elf` (`DarkElf`), `High Elf` (`HighElf`)
  - **Dwarves**: `Mountain Dwarf` (`MountainDwarf`), `Deep Dwarf` (`DeepDwarf`), `Hill Dwarf` (`HillDwarf`)
  - Legacy discarded race variants (`Dragonborn`, `Tiefling`, and playable `Orc`) have been removed from `CharacterRace`; Orcs, Goblins, and Trolls now live exclusively in `src/entities/` as 9 hostile enemy subraces.
- **16-Attribute `RaceAttributes` Profile**: Per-subrace stats covering Health, Stamina, Defense, Move Speed, Swim Speed, Jump Height (2-block elven leap), Footstep Noise (stealth audio & mob hearing scaling), Mining Speed, Mining Reach, Cave Vision, Fall Resistance, Knockback Resistance, Cold/Heat Resistance, XP Gain, and Carry Slots — actively wired into movement, survival temperature/comfort, block breaking, and entity perception.
- 1st-person and 3rd-person held item rendering directly attached to the player's hand with natural resting posture and action swing/recoil animations.
- Full 3D character equipment (`src/player/model/equipment.rs`) shared across World Player, Inventory 3D Showcase (layer 7), and HUD 3D Portrait (layer 8 bust): `Leather`/`Copper`/`Iron`/`Silver` armor atlases (`64×64` armor atlases with dedicated Gauntlets UV region, mirrored LeftArm/LeftLeg UVs, helmet hair suppression), `11` cloaks (`9` Woven colors + sculpted `Fur` & `Leaf` with wind/run sway), 3D Quiver (`EquipQuiver`/`EquipQuiverEmpty`), and textured sculpted 3D Necklaces & Rings (`equip_necklace_model.png`/`equip_ring_model.png`) with dynamic anti-clipping offsets when layering over armor.
- Procedural locomotion & actions (v0.4 Phase 15): smooth blend weights, landing impact springs, inertial camera sway, matched walk/sprint stride cadence with knee recovery bend, crouch torso tilt, prone crawling strokes, streamlined flutter-kick swimming, airborne jump poses, upright Creative flight with relaxed arms and true displacement-velocity (`disp_vel`) directional yaw turning, raised torch stance, eating/drinking to the mouth, and slower weighty per-tool 3-step combo swings (`Sword`, `Pickaxe`, `Axe`, `Shovel`, `BareHand`, `Torch`, `Food`, `Generic`) with articulated armor/gauntlets/leggings/boots/rings.

Game Modes Currently Implemented (`F4` cycles `Survival → Creative → Spectator`):

- **Survival** (default on world start — stamina, oxygen, fall damage, non-lethal Hunger/Thirst/Climate Temperature & Campfire Rested comfort, hold-RMB eating/drinking with 3-slot timed food buffs, block durability, tool harvesting, melee combat, item consumption, and respawn at `WorldSpawnPoint`)
- **Creative** (flight, map teleport, unlimited catalog & conjuring pick-block, clean no-drop block breaking)
- **Spectator** (noclip flight mode in 3rd-person offset while the character remains standing in place)

The player uses a custom AABB collision system that directly queries voxel data. Individual physics colliders are not created for terrain voxels.

---

## Roadmap Status & Development Transition

The engine has concluded two full 20-phase development milestones:

- **Version 0.1 — Foundation Era (Phases 1–20, Completed)**: Core engine architecture, multi-chunk streaming, greedy meshing, procedural terrain, physics, fluid dynamics, celestial environments, survival interfaces, and SIMD/memory optimizations.
- **Version 0.2 — Modernization, Worldbuilding & Deep Systems (Phases 1–20, Completed)**: Full voxel catalog and geological strata, 9-slot 480×270 Dark Iron UI, Bevy 0.20 and WESL migration, hardware profiles and FSR 1.0, wild flora and botanical systems, 6D multi-noise 44-biome generation, Main Menu and deferred loading, spatial audio, 8-race custom voxel characters, agricultural crop simulation, smooth fluid dynamics and 3D item drops, dynamic weather, AO/water/bloom/god-ray shaders, streaming and LOD performance engineering, multi-language localization, rebindable controls, GPU procedural grass, and multi-chunk world feature generation.
- **Version 0.3 — Gameplay Systems, Visual Overhaul, Dark Fantasy UI & Prefab Foundation (Phases 1–20, Completed)**: Delivered engine-wide performance optimization, world terrain polish, modularized atmospheric/gameplay particle systems (`src/environment/particles/` including schooling ambient fish, dragonflies, 3D fluid splashes, embers, shooting stars, and 3D underwater god rays), searchable 7-tab Journal Compendium (`src/menu/journal/`: 26 biomes, Bestiary, Flora, Agriculture & Foods, Blocks, Decorations, Items with unified hover tooltips), the 3×3 race/origin attribute & 60-skill system, Character Creator & 3-slot roster, full Survival Mode Core Systems (Hunger/Thirst/Climate Temperature, Campfire Rested comfort, hold-RMB eating/drinking with 3-slot timed food buffs), the `src/entities/` Mobs, Wildlife & Entity AI subsystem, the 3-continent Adventure World prototype, the `PREFAB_V1` `.dprefab` & Jigsaw system with `137` assets across `139` Display World plots (`97` nature + `40` translated structures), the full block/shape/texture overhaul (`845` registry entries / `842` active in `Voxel::ALL`, custom 3D models, 3-mode `LeavesStyle`, complete EN/PT-BR localization), cross-system display/audio/input/UI polish, a full lighting/skybox/fog/water/multi-liquid visual & shader overhaul, HUD biome discovery banners, per-biome weather rules, the unified 26-biome world refactor, **Architecture Audit & Modular Refactor** (`LocalConfig`, `CoreRuntimeBridge`, `VoxelEnginePlugins` + `dev-tools` flag, modularized domain submodules), the **Dark Fantasy UI Overhaul** (`DarkFantasyUiKit`, `alkhemikal.ttf`, torn-edge banners, crimson ribbons, modular tab underlines, unified `SCENE_WORLD_V1` Menu Diorama, living 30 Hz 3D HUD portrait, procedural facial expressions/injuries, and hybrid pixel-art screen visuals + wet-lens shader), **Equipment, 3D Gear & Durability** (`Leather`/`Silver` armor sets with full inner limb coverage, `Silver Sword`, `11` Cloaks, 3D Quiver, sculpted textured Necklaces & Rings across all 3 character rigs, helmet hair suppression, real `EquipmentStats`, `Copper < Iron < Silver` progression, tooltips, and Survival durability), and **Audio Overhaul, Gameplay Polish & Expanded Bone Meal** (unified `assets/sounds/materials/`, live audio output-device switching, Journal hover tooltips, Inventory name sync, and zero-allocation Bone Meal system with pixel-art sparkle particles & 3 distinct SFX categories).
- **Version 0.4 — Adventure World, Massive Caverns, Crafting & Deep Polish (Current)**: Focuses on finishing the Inventory/Creative Catalog visual rework, spawning `.dprefab` structures by biome & fixed Adventure World `POI_ANCHORS`, massive subterranean caverns & underground biomes (`Y = -254..+16`), functional crafting/workbenches/containers, interactive tools/archery/magic, worldbuilding lore, quests/progression, multi-world save-slot manager, and hybrid PBR materials.

Individual phases and detailed milestones are tracked exclusively in `docs/project_roadmap.md`.

---

## Current Project Structure

```text
assets/
├── fonts/
│   ├── alkhemikal.ttf
│   └── crimson_pro.ttf
├── lang/
│   ├── en_us.json
│   └── pt_br.json
├── prefabs/
│   ├── library_plots.json
│   └── structures/
├── scenes/
│   └── menu_diorama.dworld
├── shaders/
│   ├── grass_blades.wesl
│   ├── grass_plant.wesl
│   ├── painterly_post.wesl
│   ├── post_process.wesl
│   ├── sky_dome.wesl
│   ├── voxel_opaque.wesl
│   ├── voxel_prepass.wesl
│   └── voxel_transparent.wesl
├── sounds/
│   ├── ambience/
│   ├── armor/
│   ├── entities/
│   ├── fire/
│   ├── gameplay/
│   ├── liquids/
│   ├── materials/
│   ├── music/
│   ├── ui/
│   ├── vitals/
│   ├── voices/
│   └── weather/
├── textures/
│   └── entity/             # 3D armor atlases, cloaks, quiver/necklace/ring models
├── worlds/
│   ├── adventure_landmass.png
│   └── display_world.dworld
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
│   ├── entity_audio.rs
│   ├── fire_audio.rs
│   ├── footsteps.rs
│   ├── gameplay_sfx.rs
│   ├── material.rs
│   ├── mod.rs
│   ├── music.rs
│   ├── output.rs
│   ├── settings.rs
│   ├── sfx.rs
│   ├── ui.rs
│   ├── voice.rs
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
│   ├── screenshot.rs
│   ├── ui_scale.rs
│   ├── window_aspect.rs
│   └── window_clip.rs
├── entities/
│   ├── rig/
│   │   ├── animation.rs
│   │   ├── builders.rs
│   │   └── mod.rs
│   ├── skin/
│   │   ├── mod.rs
│   │   └── procedural.rs
│   ├── ai.rs
│   ├── combat.rs
│   ├── inspector.rs
│   ├── mod.rs
│   ├── physics.rs
│   ├── spawner.rs
│   └── species.rs
├── environment/
│   ├── clouds/
│   │   ├── mesh.rs
│   │   └── mod.rs
│   ├── foliage/
│   │   ├── config.rs
│   │   ├── generator.rs
│   │   ├── material.rs
│   │   ├── mod.rs
│   │   ├── particles.rs
│   │   ├── trail.rs
│   │   └── uniforms.rs
│   ├── particles/
│   │   ├── world_particles/
│   │   │   ├── mod.rs
│   │   │   ├── setup.rs
│   │   │   └── simulation.rs
│   │   ├── ambient_fish.rs
│   │   ├── dragonflies.rs
│   │   ├── fluid_bubbles.rs
│   │   ├── fluid_splashes.rs
│   │   ├── mod.rs
│   │   ├── shooting_stars.rs
│   │   ├── water_godrays.rs
│   │   └── wind_streaks.rs
│   ├── screen_visuals/
│   │   ├── liquids.rs
│   │   └── mod.rs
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
│   ├── atmosphere.rs
│   ├── celestial.rs
│   ├── mod.rs
│   ├── painterly.rs
│   ├── post_process.rs
│   ├── sky.rs
│   ├── stars.rs
│   └── time.rs
├── gameplay/
│   ├── consumables/
│   │   ├── catalog.rs
│   │   ├── mod.rs
│   │   └── systems.rs
│   ├── icon/
│   │   ├── item_paths.rs
│   │   ├── mod.rs
│   │   └── render.rs
│   ├── interaction/
│   │   ├── edit.rs
│   │   ├── mod.rs
│   │   └── world_ops.rs
│   ├── bone_meal.rs
│   ├── crops.rs
│   ├── debug.rs
│   ├── drops.rs
│   ├── feedback.rs
│   ├── item_drops.rs
│   ├── mod.rs
│   ├── radial_menu.rs
│   ├── shaping.rs
│   ├── target_hud.rs
│   └── targeting.rs
├── generation/
│   ├── adventure/
│   │   ├── mod.rs
│   │   └── world_def.rs
│   ├── features/
│   │   ├── boulders_bushes.rs
│   │   ├── canopy_extras.rs
│   │   ├── lod.rs
│   │   ├── mod.rs
│   │   ├── mushrooms.rs
│   │   └── trees.rs
│   ├── flora/
│   │   ├── geology_crops.rs
│   │   ├── marine.rs
│   │   ├── mod.rs
│   │   └── surface.rs
│   ├── generator/
│   │   ├── chunk_fill.rs
│   │   ├── column.rs
│   │   ├── micro_biomes.rs
│   │   ├── mod.rs
│   │   └── surface.rs
│   ├── prefabs/
│   │   ├── exporter.rs
│   │   ├── format.rs
│   │   ├── jigsaw.rs
│   │   ├── mod.rs
│   │   ├── registry.rs
│   │   ├── stamper.rs
│   │   ├── tools.rs
│   │   └── transform.rs
│   ├── biome.rs
│   ├── inspector.rs
│   ├── laboratory_map.rs
│   ├── mod.rs
│   └── strata.rs
├── map/
│   ├── world_map/
│   │   ├── input.rs
│   │   ├── mod.rs
│   │   ├── preload.rs
│   │   ├── render.rs
│   │   ├── ui.rs
│   │   └── waypoints.rs
│   ├── cache.rs
│   ├── color.rs
│   ├── minimap.rs
│   └── mod.rs
├── menu/
│   ├── controls/
│   │   ├── interactions.rs
│   │   ├── mod.rs
│   │   └── ui.rs
│   ├── diorama/
│   │   ├── mod.rs
│   │   ├── scene.rs
│   │   └── update.rs
│   ├── inventory/
│   │   ├── catalog.rs
│   │   ├── interactions.rs
│   │   ├── mod.rs
│   │   ├── tooltip.rs
│   │   └── ui.rs
│   ├── journal/
│   │   ├── interactions.rs
│   │   ├── mod.rs
│   │   └── ui.rs
│   ├── main_menu/
│   │   ├── interactions.rs
│   │   ├── mod.rs
│   │   └── ui.rs
│   ├── race_selection/
│   │   ├── interactions.rs
│   │   ├── mod.rs
│   │   └── ui.rs
│   ├── settings/
│   │   ├── handlers.rs
│   │   ├── mod.rs
│   │   └── ui.rs
│   ├── skills/
│   │   ├── interactions.rs
│   │   ├── mod.rs
│   │   └── ui.rs
│   ├── loading.rs
│   ├── menu_bar.rs
│   ├── mod.rs
│   ├── pause.rs
│   ├── quests.rs
│   ├── screenshots.rs
│   ├── text_input.rs
│   └── theme.rs
├── meshing/
│   ├── greedy/
│   │   ├── culling_masks.rs
│   │   ├── mod.rs
│   │   └── transitions.rs
│   ├── lod/
│   │   ├── mod.rs
│   │   └── terrain.rs
│   ├── pipeline/
│   │   ├── mesh_sync.rs
│   │   ├── mod.rs
│   │   └── shader_sync.rs
│   ├── shapes/
│   │   ├── fixtures/
│   │   │   ├── flora_crops.rs
│   │   │   ├── geology.rs
│   │   │   ├── lighting_craft.rs
│   │   │   └── mod.rs
│   │   ├── helpers.rs
│   │   ├── mod.rs
│   │   ├── mushroom.rs
│   │   ├── pillars_walls.rs
│   │   └── slabs_stairs.rs
│   ├── async_mesher.rs
│   ├── box_builder.rs
│   ├── culling.rs
│   ├── mod.rs
│   └── textures.rs
├── player/
│   ├── hotbar/
│   │   ├── input.rs
│   │   ├── mod.rs
│   │   └── ui.rs
│   ├── hud/
│   │   ├── mod.rs
│   │   ├── spawn.rs
│   │   ├── update.rs
│   │   └── vitals.rs
│   ├── model/
│   │   ├── animation.rs
│   │   ├── box_builder.rs
│   │   ├── equipment.rs
│   │   ├── mod.rs
│   │   └── setup.rs
│   ├── appearance.rs
│   ├── camera.rs
│   ├── collision.rs
│   ├── controller.rs
│   ├── dynamic_light.rs
│   ├── game_mode.rs
│   ├── inventory.rs
│   ├── mod.rs
│   ├── movement.rs
│   ├── race.rs
│   ├── skills.rs
│   ├── spectator.rs
│   ├── state.rs
│   └── water.rs
├── simulation/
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
│   ├── fluid_geom.rs
│   ├── mod.rs
│   ├── modifications.rs
│   ├── saves.rs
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

## Important Rules for Assistance and Collaboration

- Inspect current files first before replacing systems.
- Current controls can be found inside `README.md` and the full project structure is documented above.
- Keep the engine fully functional during migration.
- Validate changes with `cargo fmt`, `cargo check`, and `cargo clippy`.
- Do not add unnecessary comments to the code.
- Keep the code 100% in English.
