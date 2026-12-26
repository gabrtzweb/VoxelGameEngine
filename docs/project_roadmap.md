# Voxel Game Engine — Development Roadmap

---

## Roadmap Overview & Milestone Structure

The Voxel Game Engine development lifecycle is structured into major evolutionary versions:

- **Version 0.1 — Foundation Era (Phases 1–20) [Completed]**: Established the core engine architecture, multi-chunk streaming, greedy meshing, procedural terrain, physics, fluid dynamics, celestial environments, survival interfaces, and low-level SIMD/memory optimization.
- **Version 0.2 — Modernization, Worldbuilding & Deep Systems (Phases 1–20) [Completed]**: Delivered deep worldbuilding content, standardized 480×270 Dark Iron UI, Bevy 0.20 & WESL shader migration, 6D multi-noise 44-biome worldgen, subterranean strata & geodes, spatial audio, 8-race custom voxel characters, agriculture, weather, smooth fluids, localization, rebindable controls, GPU procedural grass, and multi-chunk world feature generation.
- **Version 0.3 — Next Development Cycle (Phases 1–20) [Current]**: Active development milestone building on top of the completed Version 0.2 engine and worldbuilding foundation.

---

## Version 0.1: Foundation Era (Completed)

This foundational milestone encapsulates the initial 20 engineering phases that built the engine from a clean slate into a robust, high-performance voxel engine:

| Phase | Milestone Title | Summary of Completed Deliverables |
| :---: | :--- | :--- |
| **01** | **Project Initialization & Core Bevy Engine Architecture** | Initialized Bevy engine application pipeline, coordinate systems, base window management, and tick loop infrastructure. |
| **02** | **Voxel Chunk Data Structures & Raycast Interaction** | Implemented 3D chunk array storage, exposed face detection, free-fly developer camera, and runtime raycast block targeting. |
| **03** | **Multi-Chunk World Streaming & Terrain Noise Prototype** | Added multi-chunk boundary handling, fast block placement/breaking highlights, and initial continuous Perlin/simplex heightmap generation. |
| **04** | **Asynchronous Chunk Generation & Persistence** | Introduced background worker thread chunk generation, vertical column streaming, and disk-ready world modification persistence. |
| **05** | **Player Controller Stances, Physics & Creative Flight** | Built dual-mode player controllers (Creative flight and spectator modes), AABB collision detection, and calibrated flight auto-stepping. |
| **06** | **Greedy Chunk Meshing & Voxel Type Architecture** | Implemented greedy quad-merging mesher reducing vertex counts by ~80%, alongside extensible voxel type enum registries. |
| **07** | **Astronomical Day/Night Cycle & Dynamic Atmosphere** | Added 24-minute celestial clock, rotating additive sun/moon billboards with 8 moon phases, dynamic starfields, and horizon fog. |
| **08** | **Dynamic Cellular Automata Fluid Simulation** | Built real-time water propagation with stepped sub-voxel fluid heights, boundary physics, submerged fog, and surface mesh offsets. |
| **09** | **Runtime Developer Diagnostics & Egui World Inspector** | Created the F1 runtime inspector for live noise parameter tuning, entity diagnostics, performance metrics, and instant world reload. |
| **10** | **Hardware 2D Texture Array & WGSL Voxel Shader** | Engineered custom WGSL material extension with nearest-neighbor 2D texture array sampling and spatial variant randomization. |
| **11** | **Sub-Voxel Block Shaping Tools & Centered Placement** | Developed the real-time block shaping tool (`R`/`T` keys) supporting slabs, stairs, corner stairs, and centered vertical column voxels. |
| **12** | **In-Game Calendar, Seasons & Debug HUD** | Implemented a 4-season astronomical calendar, day tracking, and a comprehensive F3 debug overlay with performance metrics. |
| **13** | **Player Model Rigging, Skins & Cursor State Management** | Integrated first/third-person player avatar rendering with texture skin mapping and context-sensitive gameplay cursor states. |
| **14** | **Multi-Biome World Generation & Procedural Caves** | Implemented 11 distinct biomes driven by 2D continuous temperature/moisture noise, 3D cave/ravine density, and procedural trees. |
| **15** | **In-Game Cartography (Minimap HUD & Interactive World Map)** | Built a real-time top-down minimap HUD with player orientation and a full-screen interactive world map supporting panning and zooming. |
| **16** | **Survival Inventory Architecture & 2D Item Tooltips** | Created dual-card container inventories, hotbar item synchronization, 2D pixel-art icon rendering, and hovering tooltips. |
| **17** | **Engine-Wide Subsystem Modularization & Architecture Cleanup** | Refactored monolithic files into clean domain subsystems (`core`, `environment`, `gameplay`, `generation`, `map`, `menu`, `player`, `simulation`, `voxel`). |
| **18** | **Multi-Tier Chunk Mesh LOD & Distance Scaling** | Implemented distance-based chunk mesh Level-of-Detail (LOD), camera-frustum loading prioritization, and dynamic framerate throttling. |
| **19** | **Screen-Space Post-Processing, Water Shaders & Responsive UI** | Added custom post-process pipeline with depth-of-field blur, reflective/refractive water shaders, and DPI-responsive GUI scaling. |
| **20** | **Performance Engineering & Explicit SIMD Vector Acceleration** | Integrated 4-wide vector SIMD noise (3.2x speedup), `Arc<Chunk>` zero-copy meshing, bitwise hardware math, L1 voxel tables, and LRU chunk caching. |

---

## Version 0.2: Modernization, Worldbuilding & Deep Systems (Completed)

This second major milestone expanded the engine across 20 phases into a full-featured voxel world with modern shaders, rich geology and flora, spatial audio, weather, agriculture, and high-throughput streaming:

| Phase | Milestone Title | Summary of Completed Deliverables |
| :---: | :--- | :--- |
| **01** | **Full Block Catalog & Geological Systems Foundation** | Unified 600+ active voxel catalog, 3-axis directional placement, selective biome foliage tinting, shader de-tiling, extended shapes, and shape locking. |
| **02** | **Standardized 9-Slot Interface Architecture & Menu Modernization** | Standardized 9-slot container/HUD geometry on a 480×270 base canvas with integer scaling, Dark Iron button suite, pause menu bar, and menu DoF/dimming. |
| **03** | **Core Engine Upgrade (Bevy 0.19 to Bevy 0.20 Migration)** | Migrated to Bevy 0.20 and `bevy_egui = "0.43"`, adopted retained UI widgets, native WESL shader framework, and `ScreenSpaceTransmission`. |
| **04** | **Architecture, Graphics Modernization & Soundness** | Added multi-tier hardware profiles, lazy chunk variant memory optimization (~92% reduction), dynamic 3D render scaling, and 16:9 window snapping. |
| **05** | **High-Impact Performance & Graphics Pipeline** | Implemented dynamic FPS limiter, hardware-scaled GPU mesh upload budgets, AMD FSR 1.0 upscaling with RCAS, and subterranean occlusion culling. |
| **06** | **Wild Flora, Herbaceous Vegetation & Botanical Systems** | Registered vegetation and flower blocks with cross-billboards, double-tall plants, petal carpets, leaf litter, marine flora, and connected topology. |
| **07** | **Subterranean Strata, Caverns & Geological Generation** | Built multi-tier geological strata down to Mantle bedrock (`Y = -254`), 54 host-rock ore pairings, crystal geodes, speleothems, and subterranean fluid basins. |
| **08** | **Next-Gen 3D World Generation and 6D Multi-Noise Climate** | Engineered 6D SIMD climate noise with Voronoi matching across 44 biomes, subterranean microbiomes, elevated stepped rivers, and slope-aware cliff strata. |
| **09** | **Main Menu, Clean World Session Lifetime & Deferred World Loading** | Created two-phase title screen, deferred `WorldSession` streaming, progress loading screen with rotating tips, shuffled menu soundtrack, and clean world unload. |
| **10** | **Sound Engine & Spatial Audio System** | Built multi-channel audio mixer, material-based 3D block interaction & footstep acoustics, underwater/cave/biome ambience, weather audio, and 39-track soundtrack. |
| **11** | **Custom Voxel Player Character, 8-Race Silhouettes & Hand Item Rendering** | Replaced legacy skins with modular PBR voxel rigs across 8 fantasy races with bespoke silhouettes, race selector screen, and 1st/3rd-person 3D held items. |
| **12** | **Agricultural Simulation, Cultivated Crops & Farmland Systems** | Implemented 16 domestic 4-stage crop families, 18 wild crops, tilled farmland substrates, growth ticks, bone meal fertilization, and cucurbit vine fruiting. |
| **13** | **Physics Engine, Fluid Dynamics & Item Drops** | Added smooth-flow fluid tessellation across all 9 liquids, downhill river hydrology & current forces, and floating 3D item drops with buoyancy and pickup suction. |
| **14** | **Dynamic Weather System & Meteorological Phenomena** | Built climate-routed weather state machine, 3D harmonic wind field, batched precipitation/surface FX particles, lightning with speed-of-sound thunder, and clean resets. |
| **15** | **Visual Aesthetics, Shaders & Atmospheric FX Overhaul** | Integrated per-vertex Voxel Ambient Occlusion, water refraction/caustics/foam, HDR bloom, volumetric crepuscular god rays, and subterranean lighting stabilization. |
| **16** | **Performance Engineering, Chunk Streaming & LOD Enhancements** | Modularized chunk streaming and shape builders, added 36-bit cave visibility culling, extended LOD & cloud distances, and optimized meshing/GPU upload pipelines. |
| **17** | **Localization & Multi-Language Support** | Added flat-key `assets/lang/` localization (`en_us.json`, `pt_br.json`) covering UI, blocks, and items with live reactive in-game language switching. |
| **18** | **Controls & Keybinding System** | Built categorized rebindable keyboard/mouse controls, real-time conflict detection, mouse sensitivity/invert-Y options, and `local_config.json` persistence. |
| **19** | **Dynamic Foliage & Procedural Grass System** | Engineered GPU-accelerated segmented 3D grass blades with Cubic Bezier wind deformation, Voronoi clumping, entity footprint trails, and multi-tier distance LOD. |
| **20** | **World Surface & Subterranean Feature Generation** | Implemented multi-chunk procedural trees (13 archetypes), connected column branches, arboreal pods, wild crops, leaf litter, surface/cave rubble, pebbles, and coral reefs. |

---

## Milestone Transition: Version 0.2 → Version 0.3

> [!NOTE]
> **Version 0.2 Complete — Advancing to Version 0.3**  
> With all 20 phases of Version 0.2 completed, the project advances to **Version 0.3**, resetting the active roadmap cycle to Phases 01–20 for the next wave of gameplay, world, and engine milestones.

---

## Version 0.3: Next Development Cycle

### Phase Directory

| Phase | Milestone Title | Status | Focus / Key Deliverables |
| :---: | :--- | :---: | :--- |
| **01** | **[Engine-Wide Performance Optimization & LOD Pipeline](#phase-1-engine-wide-performance-optimization--lod-pipeline-completed)** | **Completed** | Terrain/biome generation caching, LOD meshing overhaul, optional leaf culling, shader/grass/celestial optimizations, streaming & chunk cache improvements |
| **02** | **[World Terrain Polish & Surface Detail Features](#phase-2-world-terrain-polish--surface-detail-features-completed)** | **Completed** | Universal slab/stair terrain smoothing, sculpted outcrops & boulders, ground bushes, ocean biomes & coral/reefstone formations, fallen logs & forest moss, sculpted tree canopies, campfire, toggleable lamps, geothermal vents |
| **03** | **[Atmospheric & Gameplay Particle Engine](#phase-3-atmospheric--gameplay-particle-engine-completed)** | **Completed** | Falling canopy leaves (21 sprites, selective tint), underwater geothermal/magma bubbles + pop, footstep/landing dust, blinking night fireflies, daytime pollen, player/item water splashes, campfire smoke |
| **04** | **[Pure-Code UI & Menu System Redesign](#phase-4-pure-code-ui--menu-system-redesign-completed)** | **Completed** | Pure Bevy UI Dark Iron theme (`src/menu/theme.rs`), 6-tab top bar with icons & live status HUD, 3-column cascading System/Settings/Controls drawers, Hytale-inspired centered Inventory & Pocket Crafting preview + live 3D mouse-tracking/rotatable Character panel with true race proportions & silhouette slots, detached Creative scrollbar, fullscreen World Map with Atlas Overlays, searchable localized Journal Compendium (26 biomes), Skills/Quests screens, and expanded Display/Audio/Camera/Controls Settings |
| **05** | **[Races, Subraces, Attributes & Skills Redesign](#phase-5-races-subraces-attributes--skills-redesign-completed)** | **Completed** | 3 classic core races × 3 subraces each (9 playable subraces) with face-portrait icons, 16-field `RaceAttributes` (live jump height, move/swim speed, footstep stealth, mining reach), 3-column Race Selection UI, and 60 localized skills (4 general trees + dynamic racial/subracial tree) with 60 bespoke pixel-art icons |
| **06** | **[Main Menu Redesign](#phase-6-main-menu-redesign-completed)** | **Completed** | Live 3D **Verdant Woods** moonlit Campfire Diorama (`03:40 AM`, Full Moon, drifting Gradient Clouds, clear-sky lock, 360° forest perimeter & in-game Diorama Editor in Settings), staged 2-step startup reveal, 6 preloaded blurred scenic Loading Screens (enter & return-to-menu), BG3-style split Race Selection preview with standing/sitting hero animation, Splash `ESC` Quit modal, curated per-screen DoF blur, and async Screenshots Gallery |
| **07** | **[Dedicated Character Creator](#phase-7-dedicated-character-creator-completed)** | **Completed** | Hybrid `128×128` (`16×16` face) procedural pixel-art skin compositor (`src/player/appearance.rs`), 27 curated skin tone ramps (3 locked per Origin), 3 body builds + tasteful gender expression, 6 3D voxel hairstyles + 5 modular 3D beards, 10 hair/eye/outfit colors, Settings-style cascading creator drawers, 360° drag & scroll-wheel zoom, dynamic sunrise/daylight diorama time-lapse (`CampfireUnlit` remesh), `Origin` terminology, creation confirmation modal, and persistent 3-slot Character Roster (`characters.json`) |
| **08** | **[Survival Mode Core Systems](#phase-8-survival-mode-core-systems-completed)** | **Completed** | Default Survival mode (`S → C → E`), floating GUI-scaled Vitals HUD + active food buff & Rested pills, non-lethal Hunger/Thirst/Climate Temperature & Campfire Comfort loop, racial cold/heat resistance, hold-RMB eating/drinking with container return & 3-slot Enshrouded-style timed buffs, Journal Compendium food stats, flint tools & 9-stage block cracking |
| **09** | **[Mobs, Wildlife & Entity AI](#phase-9-mobs-wildlife--entity-ai-completed)** | **Completed** | Dedicated `src/entities/` module: 17 blocky animals (11 land + 4 aquatic fish + 2 flying birds: `Songbird`, `Owl`), 9 hostile enemy subraces (3 Orcs, 3 Goblins, 3 Trolls with 27 skin tones), 9 randomized playable-race neutral NPCs, editable UV PNGs in `assets/textures/entities/`, land/aquatic/aerial physics & stealth AI, melee combat with red hit-flash & pixel-art blood/impact particles, Target HUD + overhead HP bars, biome spawner, Bestiary, and F1 Inspector |
| **10** | **[Adventure World Return (Scope TBD)](#phase-10-adventure-world-return-planned)** | **Planned** | Return of the primary Adventure World mode (exact scope to be defined; Quests & Progression moved to Version 0.4 Phase 3) |
| **11** | **[Subterranean World, Caves & Underground Biomes Refactor](#phase-11-subterranean-world-caves--underground-biomes-refactor-planned)** | **Planned** | Ground-up redesign of subterranean caverns, underground biomes, surface cave entrances, crystal geodes, speleothems, subterranean fluids, and depth-based ore progression (legacy caves removed; world below surface is currently 100% solid rock & ores) |
| **12** | **[Dual-Mode World Architecture, Discovery & Weather](#phase-12-dual-mode-world-architecture-discovery--weather-completed)** | **Completed** | Dual-Mode (`Laboratory` radial `2,880×2,880` 26-biome atlas + infinite procedural `Sandbox` with random seeds, elevated lakes & stepped rivers), World Map Biome Overlay, async Laboratory Map Preload, HUD Biome Discovery Banner, and per-biome automatic weather rules *(legacy Adventure Mode archived externally to focus on Sandbox + Laboratory)* |
| **13** | **[Architecture Audit, Codebase Cleanup & Modular Refactor](#phase-13-architecture-audit-codebase-cleanup--modular-refactor-completed)** | **Completed** | Dead code & legacy system removal (`Sandbox`, `PerformancePreset`, `GrassStyle`, `gui_scale`, FSR 1.0), lifecycle/persistence fixes (`fps_hud_mode`, `TimeFlow`, `MenuPauseMode::Never`, `SoundMaterial`), UI/HUD dirty-checking & hot-path optimization, `LocalConfig`/`CoreRuntimeBridge`/`VoxelEnginePlugins` + `dev-tools` flag, and full monolith modularization (`generation/features/`, `menu/inventory/`, `player/hud/`, `meshing/`, `entities/`, `environment/`, `gameplay/`, `map/`, `menu/`) |
| **14** | **[Cross-System Revisions, Bug Fixes & Content Polish](#phase-14-cross-system-revisions-bug-fixes--content-polish-completed)** | **Completed** | Display/Fullscreen/Mouse-Lock fixes, Audio Mute-on-Unfocus & UI volume tuning, Movement input lock in all menus, `Crawl` keybind, Creative Inventory localized search & family sorting, 7-tab Journal Compendium, Free Cam (`F8`) vs Spectator (`F4`), Tracy optimization pass, and expanded item/block catalog (`913` active voxels) |
| **15** | **[Visual Overhaul: Lighting, Skybox, Atmospheric Fog & Shaders](#phase-15-visual-overhaul--lighting-skybox-atmospheric-fog--shaders-completed)** | **Completed** | High-contrast lighting (warm sun vs cool ambient), `TonyMcMapface` tonemapping + `ColorGrading` vibrance & HDR Bloom tuning, 3-zone procedural Sky Dome, altitude-aware & per-biome `Atmospheric Fog` separate from `Chunk Border Fog`, sky-reflective Fresnel water with active organic foam/caustics/sun speculars, grass depth gradient + foliage SSS + procedural cloud shadows |
| **16** | **[Water, Underwater & Multi-Liquid Visual Overhaul](#phase-16-water-underwater--multi-liquid-visual-overhaul-completed)** | **Completed** | Rain Puddles & pixel-art ripples on puddles and all liquids, 16×16 pixel-art projected underwater caustics, 3D world-anchored underwater god rays & depth-aware fog, universal 3D hollow-prism fluid splashes (`fluid_splash*.png`), animated surface fluid bubbles (`fluid_bubble*.png`), embers, underwater dust, night shooting stars, dedicated Sandstorm/Blizzard sprites, recolored violet-black Tar, fluid culling fixes, and bespoke physics & submersion visuals across all 9 engine liquids |
| **17** | **[26-Biome Visual Overhaul & Environmental Refactor](#phase-17-26-biome-visual-overhaul--environmental-refactor-completed)** | **Completed** | Unified flat 26-biome architecture (`docs/biomes_design.md`, macro/micro hierarchy removed), rebuilt Laboratory atlas, Yellowstone-style hilly Geothermal Basin, flooded Swamps with isolated sludge bogs, dark Yew-only Misty Woods, 4-size trees (Medium X-cross flared trunks, Giant 2×2) with mid-trunk boughs, Bird/Bee nests, ant hills, fluid-logging for every liquid, geology/block catalog cleanup (`620` active voxels) and many visual/spawn fixes |
| **18** | **[Crafting, Workbenches & Containers](#phase-18-crafting-workbenches--containers-planned)** | **Planned** | Functional Pocket Crafting (wiring the Hytale-style 3×3 recipe grid & preview pane), crafting stations (Workbench, Campfire Cooking, Kiln/Furnace, Anvil), and placeable Chests/Containers activating the inventory Quick-Deposit & Take-All transfer actions |
| **19** | **[Equipment, Armor, Farming & Consumables](#phase-19-equipment-armor-farming--consumables-completed)** | **Completed** | Armor/accessory/cloak slots, real `EquipmentStats`, 3D gear & durability, complete consumable catalog with Mana buffs, variable consume durations, poisoned raw meats/fish, inventory tooltips, and Copper/Iron tool parity |
| **20** | **[Multi-World Save Management, Polish & v0.3 Release Prep](#phase-20-multi-world-save-management-polish--v03-release-prep-planned)** | **Planned** | Dedicated Multi-World Save-Slot Manager (create, load, rename, delete worlds separated by Laboratory/Sandbox/Adventure mode), cross-system polish, performance pass, and Version 0.3 milestone release wrap-up |

---

### Phase 1: Engine-Wide Performance Optimization & LOD Pipeline (Completed)

- [x] **Terrain, Biome & Flora Generation Optimization**:
  - Optimized 6D biome sampling, column terrain evaluation, and flora generation in `src/generation/` to reduce per-chunk CPU work and allocation overhead.
- [x] **LOD Meshing & Streaming Pipeline Overhaul**:
  - Improved LOD chunk generation and meshing throughput (`src/meshing/lod.rs`), refined streaming planner/loader/unloader scheduling, and optimized chunk storage and disk cache paths.
- [x] **Greedy Meshing, Culling & Optional Leaf Culling**:
  - Streamlined greedy meshing, visibility culling, and texture lookup paths (`src/meshing/`); added an optional `leaf_culling` graphics setting (disabled by default) persisted in `local_config.json`.
- [x] **Shaders, Procedural Grass & Per-Frame Systems Cleanup**:
  - Optimized WESL shaders (`grass_blades.wesl`, `voxel_opaque.wesl`, `voxel_prepass.wesl`), grass trail updates, player state queries, celestial/atmosphere updates, and dev stats overhead.

---

### Phase 2: World Terrain Polish & Surface Detail Features (Completed)

- [x] **Universal Slab & Stair Terrain Smoothing (Dry & Underwater)**:
  - Extended smooth slab/stair surface transitions across all dry terrain (sandy beaches, riverbanks, clay, mud) and submerged riverbeds, lakebeds, and seafloors.
- [x] **Waterlogged Slabs & Stairs Meshing**:
  - Extended `is_submerged_fixture` and `mesh_waterlogged_envelope` to seamlessly waterlog submerged slabs and stairs, rendering the water surface over shallow slabs/stairs and eliminating underwater air pockets and side water walls.
- [x] **Sculpted Basalt & 3D Rock Outcrops**:
  - Added a surface overhang shaping pass applying stairs, slabs, and inverted overhang shapes along curves, crests, and edges of 3D rock/basalt mounds seamlessly across chunk borders.
- [x] **Surface Cobble & Mossy Boulder Clusters**:
  - Added multi-chunk regional cobble and mossy cobble rock clusters (`Cobbled*` + `MossyCobbled*`) scattered across forests, valleys, plains, and highlands with slope footing.
- [x] **Ground Leaf Bushes**:
  - Added multi-chunk woodland and meadow bushes (single central biome log wrapped by top and cardinal leaf blocks) scattered across vegetated biomes.
- [x] **Ocean Biome Resolution, Varied Seabed & Multi-Block Coral Reefs**:
  - Resolved open ocean bodies (`terrain_height < sea_level`, non-river/non-lake) to authentic ocean biomes (`DeepWarmOcean`, `ColdOcean`, `CoralReef`, `OceanTrench`) so the minimap HUD and worldgen never misreport terrestrial biomes over open sea.
  - Enriched ocean floors with multi-scale organic sediment variety (white/common/dune sands, sandy/dirty gravel, blue/yellow/white clay, silt/peat mud, loam dirt, reefstone, and abyssal basalt).
  - Added `Coralstone` seabed patches beneath coral colonies and underwater `Coralstone` boulder clusters around reef formations.
- [x] **Coastal Reefstone Boulders & Sea-Stack Spires**:
  - Added multi-chunk sculpted `Reefstone` boulder clusters (concentrated in coastal/submerged waters with sparse dark-rubble-ringed dry beach outcrops) plus column-anchored tapered `Reefstone` sea stacks sculpted with slabs and stairs.
- [x] **Fallen Forest Logs, Forest Moss Patches & Coastal Beach Grass**:
  - Added multi-chunk fallen forest trunks (with optional stumps, top mushrooms, and adjacent moss), organic `MossForest` floor patches across woodlands, `VegeDrygrass` across sandy beaches, and green `VegeWildgrass` tufts around coastal palm trees.
- [x] **Sculpted Tree Canopies (Slabs & Stairs), Giant Mushrooms & LOD `full_grass` Tinting**:
  - Sculpted the outer silhouette rims of deciduous leaf clouds, acacia umbrellas, palm fronds, and conifer boughs with `Slab` and upright/inverted `Stair` shapes while preserving full interior blocks for greedy-meshing performance.
  - Added multi-chunk Giant Mushrooms (`FungiStem` stalk, `FungiInside` interior gills, and domed/umbrella `Fungi*Cap` canopies across all 5 species) with sparse regional spawns in swamps, cloud forests, jungles, taigas, and woodlands (including LOD proxies).
  - Fixed LOD vertical side wall tinting (`push_lod_wall` in `src/meshing/lod.rs`) so `full_grass` renders biome-tinted grass sides on distant LOD chunks instead of grayscale.
  - Upgraded coral reefs into clustered multi-block 3D spires, branching trees, and reef mounds, with 6-direction wall/floor/ceiling attachment support for coral fans in both worldgen and player placement.
- [x] **Underwater Geothermal Vents, Campfire & Toggleable Lamps**:
  - Added natural hydrothermal `GeothermalVent` chimneys and submerged `Magma` clusters in deep oceans and trenches (`src/generation/flora.rs`).
  - Implemented 3D crossed-log `Campfire` (`Campfire` / `CampfireUnlit`) and off-state `EmitLamp*Off` blocks with empty-hand right-click toggling, alongside weather fog/dust/streak textures in `weather_atlas.png`.

---

### Phase 3: Atmospheric & Gameplay Particle Engine (Completed)

- [x] **Falling Canopy Leaf Particles (`src/environment/foliage/particles.rs`)**:
  - Packed all 21 leaf particle sprites into a crisp runtime nearest-neighbor atlas rendered in a single batched draw call (`FallingLeafBatchMesh`), with selective biome/conifer tinting (`common_leaf*`, `conifer_leaf*`), `64×64×24` sampling range, sinusoidal flutter, ground landing, and smooth cubic fade-out.
- [x] **Unified Batched World Particle Engine (`src/environment/particles.rs`)**:
  - Packed all 27 atmospheric and gameplay particle sprites into a single `128×64` nearest-neighbor atlas rendered via `WorldParticleBatchMesh` with `WorldParticleBurstQueue`.
- [x] **Underwater Bubbles & Surface Pop (`bubble*`, `bubble_pop*`)**:
  - Emitted rising wobble bubbles from submerged `GeothermalVent` and `Magma` blocks, automatically transitioning into 3-frame `bubble_pop` animations at the water surface.
- [x] **Footstep & Landing Dust (`dust_gust*`)**:
  - Spawned 6-frame animated dust puffs tinted by the floor block material when walking, sprinting, or landing from falls.
- [x] **Blinking Night Fireflies & Daytime Pollen (`firefly*`, `pollen*`)**:
  - Added dusk/night bioluminescent fireflies in forests and `OrchidSwamp` with pulsing HDR emissive blinking tint, plus sunny daytime pollen motes drifting over floral and forested biomes.
- [x] **Player & 3D Item Drop Water Splashes (`splash*`)**:
  - Emitted ballistic water-tinted splash droplets whenever the player enters/wades in water or dropped 3D items hit water surfaces (`src/audio/footsteps.rs`, `src/gameplay/item_drops.rs`).
- [x] **Campfire Smoke Plumes (`smoke*`)**:
  - Emitted rising, expanding smoke puffs strictly above lit `Campfire` blocks (`Voxel::Campfire`), excluded from torches and unlit campfires.

---

### Phase 4: Pure-Code UI & Menu System Redesign (Completed)

- [x] **Unified Pure-Code Dark Iron Theme (`src/menu/theme.rs`)**:
  - Introduced a centralized Dark Iron / Forged Obsidian color palette (`palette`), standardized `310px` drawer column dimensions, and reusable `ThemedButton` component via Bevy UI `BackgroundColor`, `BorderColor`, and `BorderRadius`.
  - Removed the legacy `MenuButtonTexture` sprite-swapping component from `src/menu/mod.rs` and deleted `assets/textures/interfaces/containers/` (retaining `main_menu_bg.png`, `cursors/`, `icons/`, and `atlases/`).
- [x] **Shared 6-Tab Top Bar & Direct Shortcuts (`src/menu/menu_bar.rs`)**:
  - Redesigned the top navigation bar with clean text-only tabs, gold active underline, 16×16 pixel-art icons (`Inventory`, `Skills`, `Journal`, `Quests`, `World Map`, `System`), `[Q]`/`[E]` tab cycling, and a live right-side status bar (Level, live Clock with time-of-day icon, Gold Coins, and clickable `[ESC]` close keycap).
  - Added direct rebindable shortcuts: `Tab` (Inventory), `H` (Skills), `J` (Journal), `K` (Quests), `M` (World Map), and `Esc` (System / step-back drawer navigation).
- [x] **Left-Docked 3-Column Cascading System, Settings & Controls Drawers**:
  - Rebuilt `System` (`src/menu/pause.rs`), `Settings` (`src/menu/settings.rs`), and `Controls` (`src/menu/controls.rs`) into full-height left-docked cascading drawers (up to 3 columns), adding `Save World`, `Restart World`, functional `Game Mode` switching inside `World & Session`, and direct `Exit Game`.
  - Reorganized Settings into 6 prioritized categories (`World`, `Graphics` with Display at top, numeric `Fullscreen Resolution`, and conditional `Borderless Mouse Lock`, `Shaders & FX` including `Procedural Grass` & `Grass Density`, `Camera` with `Camera Smoothing`, `Third-Person Distance`, `Over-the-Shoulder` style, and `Free 360° Orbit`, `Audio` with `UI Volume` & `Mute on Unfocus`, and `Accessibility & UI` with `Menu Pause`, `Auto-Save Interval`, 4-tier `FPS / Debug HUD`, functional `High-Contrast Crosshair`, and fade-animated `Dynamic Crosshair`).
- [x] **Interactive Fullscreen World Map, Skills, Journal & Quests Screens**:
  - Rebuilt the World Map (`src/map/world_map.rs`) to fill the full viewport below the top bar with 1:1 aspect-corrected terrain rendering, UI-scale-accurate cursor projection, RMB context menu (`Add Waypoint Here` + Creative-only `Teleport Here`), 7-icon waypoint system with cursor-following placement mode and scrollable/inline-renamable sidebar list, and 5 persisted layers in `local_config.json` (`Player Marker`, `Waypoints`, subtle `16x16 Chunk Grid`, `Day / Night Lighting`, and smoothed `Elevation Contours`).
  - Built dedicated `Skills` (`src/menu/skills.rs`), fully localized scrollable & searchable `Journal` (`src/menu/journal.rs` with F6-synchronized live season/day/clock/weather almanac card, `COMPENDIUM` discovery tracking via `JournalProgress` across all 26 surface biomes with 26 unique 16×16 icons in `icons/biomes/`, `Bestiary & Races` with expandable cards, subcategorized live-unlocked `Flora & Agriculture`, `Blocks & Minerals`, and `Items & Equipment` with per-category counters, plus 27 categorized `Statistics` with 27 bespoke pixel-art icons and 16 live trackers), and localized `Quests` (`src/menu/quests.rs`) screens.
- [x] **Hotbar, Dynamic Input Prompts & 36-Slot Inventory Overhaul**:
  - Added reactive Dark Steel pixel-art input prompts (`src/core/input_prompts.rs`, `assets/textures/interfaces/atlases/inputs_tilemap.png`) replacing top-bar `[Q]`/`[E]`/`[ESC]` text keycaps and automatically syncing with rebindable `ControlSettings` (gamepad-ready).
  - Removed the placeholder XP bar from `src/player/hotbar.rs`, grouped the 2 auxiliary slots (`Off-hand` + `Quick Utility`) into a separated right-side tray, fixed the active selection highlight to a border-only gold frame, and added bottom-right stack count numbers across Hotbar & Inventory.
  - Expanded Personal Inventory (`src/player/inventory.rs`, `src/menu/creative_inventory.rs`) to 36 slots (4×9) with a locked 4th row partially unlocked by subrace (`carry_slots` shown as the 16th attribute in both `src/menu/race_selection.rs` and `src/menu/skills.rs`), and disabled/hid the Creative Catalog toggle during Survival mode.
- [x] **Hytale-Inspired Inventory, Pocket Crafting Preview & Live 3D Character Showcase (`src/menu/creative_inventory.rs`)**:
  - Redesigned the Personal Inventory into a centered 2-panel column (**Pocket Crafting** 3×3 recipe grid + preview pane on top, **Inventory** 9×4 storage + hotbar below) paired with a left-docked **Character Panel** featuring a single-line `Name - Subrace` header, live rotatable & Minecraft-style mouse-tracking 3D character render with true racial proportions and ground contact shadow (`RenderLayers::layer(7)`), symmetric 4+4+2 subtle pixel-art silhouette slots (auto-hiding when equipped), compact 2×2 **Stats** cards with icons, and pixel-art toolbar actions (localized A–Z Sort, Lock, and dimmed container transfer buttons).
  - Detached the Creative Catalog scrollbar into a floating right-side rail mirroring the left category tabs, persisted the last opened Creative vs. Personal Inventory tab across `Tab` toggles, and localized all new UI labels across `en_us.json` and `pt_br.json`.

---

### Phase 5: Races, Subraces, Attributes & Skills Redesign (Completed)

- [x] **3 Core Playable Races × 3 Subraces Each (9 Playable Subraces)**:
  - Streamlined playable lineages in `src/player/race.rs` to **Humans** (`Northern Human`, `Southern Human`, `Coastal Human`), **Elves** (`Wood Elf`, `Dark Elf`, `High Elf`), and **Dwarves** (`Mountain Dwarf`, `Deep Dwarf`, `Hill Dwarf`), while retaining `Orc`, `Dragonborn`, and `Tiefling` rigs for future NPCs/mobs and removing `Halfling` and legacy standalone `Drow`.
  - Created 9 dedicated 16×16 face-portrait subrace icons (`subrace_*.png`) separate from the 3 core race icons (`race_human.png`, `race_elf.png`, `race_dwarf.png`), plus full EN/PT-BR lore descriptions and 2 racial traits per subrace.
- [x] **16-Attribute `RaceAttributes` & Live Gameplay Modifiers**:
  - Defined distinct per-subrace profiles covering Health, Stamina, Defense, Move Speed, Swim Speed, Jump Height, Footstep Noise (Stealth), Mining Speed, Mining Reach, Cave Vision, Fall Resistance, Knockback Resistance, Cold Resistance, Heat Resistance, XP Gain, and Carry Slots.
  - Wired immediately playable modifiers directly into gameplay: movement & swim speed (`src/player/movement.rs`), 2-block elven jump impulse (`RaceAttributes::jump_speed`), footstep/landing audio stealth volume (`src/audio/footsteps.rs`), block targeting reach bonus (`src/gameplay/targeting.rs`), and subrace 3D character palettes (`src/player/model.rs`).
- [x] **3-Column Race Selection & 60-Skill Official Catalog**:
  - Redesigned `src/menu/race_selection.rs` into a pure-code Dark Iron 3-column selector (Core Races → Race Lore & 3 Subraces → Subrace Details, 15-stat Attributes Grid & Traits).
  - Officialized 60 localized skills across 4 general trees (`Combat`, `Gathering`, `Crafting`, `Exploration` — 24 skills) and a dynamic `Racial` tree (3 core race base skills + 3 subrace-exclusive Tier III skills — 36 racial/subracial skills), each paired with a bespoke 16×16 pixel-art icon in `assets/textures/interfaces/icons/skills/`.

---

### Phase 6: Main Menu Redesign (Completed)

- [x] **Live 3D Campfire Diorama Main Menu & In-Game Diorama Editor (`src/menu/diorama.rs`, `assets/scenes/menu_diorama.json`)**:
  - Replaced the static placeholder menu background across **Main Menu**, **Create Character**, **Settings**, **Controls**, and **Screenshots** with a live, real-time 3D **Verdant Woods** moonlit campfire diorama (`03:40 AM`, Full Moon, animated procedural grass, rising campfire smoke & embers, fireflies, starry sky, Gradient Clouds, clear-sky weather lock, and 3-sided Basalt + PineLeaves depth perimeter).
  - Added curated per-screen Depth-of-Field blur on the pre-game menu (`Medium` on Splash, `Low` on Action Menu / Settings / Controls / Screenshots, `Off` on Create Character zoom-in) while keeping in-game blur governed by the player's Accessibility setting, and kept `Time<Virtual>` unpaused across all pre-game menus so the scene never freezes.
  - Added an interactive in-game Creative **Diorama Editor** accessible via **Settings → Edit Menu Diorama** (spawning at the exact menu camera pose with an empty hotbar; `F10` saves to `assets/scenes/menu_diorama.json`, `F11` updates the menu camera viewpoint, `F12` discards unsaved edits and returns to the menu).
- [x] **2-Side Main Menu, Splash Quit Modal & Character-Gated New Game Flow (`src/menu/main_menu.rs`)**:
  - Redesigned the Action Phase into a 2-side layout: Left side displays title, primary `New Game` button (locked via `CharacterReady(false)` with localized hint until a character is selected), `Settings`, `Controls`, `Screenshots`, and `Quit`; Right side displays the Dark Iron Character Panel with subrace portrait, player name, subrace title, stat summary pills, and `Create Character >` / `Change Character >` routing to `MenuState::RaceSelection` (with live seated 3D character by the campfire once created).
  - Added a startup input grace guard and an `ESC` **Quit to Desktop?** confirmation modal on the Splash screen.
- [x] **World Mode Selection Screen (`Laboratory`, `Sandbox`)**:
  - Added `MainMenuPhase::NewGameModeSelect` and `SelectedWorldMode` in `src/menu/main_menu.rs` with two Dark Iron cards presenting **Laboratory** (compact radial 26-biome showcase atlas, Creative default) and **Sandbox World** (infinite procedurally generated world with random seeds), complete with EN/PT-BR localization and `ESC` / Back navigation.
- [x] **Preloaded Scenic Loading Screens, Staged Intro Reveal & Render Pipeline Polish (`src/menu/loading.rs`, `src/menu/race_selection.rs`, `src/player/model.rs`)**:
  - Imported 6 softly blurred in-game scenic backgrounds (`assets/textures/interfaces/loading/loading_bg_01..06.png`) preloaded at `Startup` for zero-flash randomized rotation both when **entering** a world and when **returning to the Main Menu** (`LoadingPurpose::ReturningToMainMenu`, deferring world teardown until the opaque loading screen is on-screen).
  - Added a `GlobalZIndex(900)` black startup intro curtain that holds until diorama chunks & WGPU shaders finish compiling, then fades smoothly to reveal the live campfire diorama first, followed by a gentle Splash title & prompt fade-in.
  - Redesigned `MenuState::RaceSelection` into a **Baldur's Gate 3–style split left/right layout** leaving the center 100% open for the live 3D character (who smoothly stands up in front of the oak bench in Create Character and sits back down on the Main Menu), and added startup PBR pipeline warm-up meshes eliminating initial blue/gray flashes on held tools and character limbs.
- [x] **Screenshot Capture (`F9`) & Lag-Free In-Game Screenshots Gallery (`src/core/screenshot.rs`, `src/menu/screenshots.rs`)**:
  - Added rebindable `InputAction::Screenshot` (`F9`) saving timestamped PNGs to `Pictures/VoxelEngine` with `Clean (No HUD)` and `Full (With HUD)` modes in *Settings → Accessibility & UI*, shutter flash feedback, and a centered save toast.
  - Built a Dark Iron Screenshots Gallery accessible from both the Main Menu (below *Controls*) and System Menu (below *World & Session*) featuring cached async-decoded thumbnails, multi-select batch delete, quick individual delete, full-size preview lightbox, and *Open Folder*.

---

### Phase 7: Dedicated Character Creator (Completed)

- [x] **Procedural `128×128` (`16×16` Face) Pixel-Art Skin Compositor & 27 Curated Skin Ramps (`src/player/appearance.rs`, `src/player/model.rs`)**:
  - Replaced flat-colored character limbs with a `Nearest`-filtered `128×128` UV-mapped pixel-art skin atlas (`16×16` pixels per head face) shared automatically across the Main Menu Campfire Diorama, In-Game 3rd/1st-Person, and the Inventory 3D Preview (`PlayerCharacterMaterial`).
  - Implemented 27 organic shaded 3-stop skin tone ramps (3 locked per Origin), expressive `16×16` eyes (sclera, colored iris, pupil + specular highlight, eyebrows, gender nuance), and shaded starter outfits (tunic with V-neck collar, leather belt with brass buckle, trousers, and boots).
  - Renamed user-facing `Subrace` / `Sub-raça` terminology to **`Origin`** / **`Origem`** across EN and PT-BR localization (`assets/lang/en_us.json`, `assets/lang/pt_br.json`) and balanced Dwarf height (`root_scale.y = 0.86`, `1.55m` tall / `1.39m` 1st-person eye height).
- [x] **3D Voxel Hairstyles, Modular Beards & Body Silhouette (`src/player/model.rs`, `src/player/appearance.rs`)**:
  - Built 6 3D voxel hairstyles (`Bald`, `Short`, `Adventurer`, `Long Flowing`, `Ponytail`, `Warrior Bun`) and 5 modular 3D voxel beards (`None`, `Short Beard`, `Goatee`, `Full Beard`, `Dwarf Beard` — freeing Dwarves from a hardcoded beard), plus 3 body builds (`Slim`, `Standard`, `Broad`) and subtle `Masculine` / `Feminine` silhouette contours.
- [x] **Cascading Character Creator UI, Sunrise Time-Lapse & 3-Slot Roster (`src/menu/race_selection.rs`, `src/menu/main_menu.rs`, `src/menu/diorama.rs`)**:
  - Built a symmetric `370px` split-panel Character Creator with Settings-style cascading left sub-drawers (`Body & Gender >`, `Hair & Face >`, `Outfit Colors >`), **Randomize**, 360° center turntable drag, continuous scroll-wheel zoom (Full Body ↔ Face Close-Up), and a smooth sunrise-to-08:30 AM time-lapse that extinguishes and remeshes the campfire (`CampfireUnlit`) for crystal-clear daylight visibility (returning to moonlit `03:40 AM` + lit campfire on exit).
  - Added a persistent **3-slot Character Roster** saved to `characters.json` on the Main Menu (`Select`, `Edit`, `Delete`, `+ New Character`), a creation confirmation modal warning that Name/Race/Origin are permanent, a clean static Identity header in Edit Mode (hiding Name/Race/Origin selectors), and synced custom hero names across Main Menu, Inventory, and Skills.

---

### Phase 8: Survival Mode Core Systems (Completed)

- [x] **Survival Game Mode, HUD & Core Vitals Loop (`src/player/survival_hud.rs`, `src/player/game_mode.rs`)**:
  - Made `GameMode::Survival` the default starting mode with `F4` cycling `Survival → Creative → Spectator` and a centered Dark Iron mode/respawn toast popup (Spectator starts in a 3rd-person offset while keeping the player model in place with idle breathing).
  - Built the floating bottom-left Survival Vitals HUD (horizontally aligned with and dynamically scaled by `gui_scale` to match the hotbar) featuring Health, Stamina, vertical circular progress rings for Hunger/Thirst/Temperature (`assets/textures/interfaces/icons/hud/`), a dynamic submerged Oxygen ring, a Campfire **Rested** comfort badge, and up to 3 active food buff icon pills with live countdown timers.
  - Wired live stamina consumption on sprinting (ground & mid-air) and jumping with exhaustion gating, underwater oxygen drain + periodic drowning damage, fall damage mitigated by racial `fall_damage_reduction` and safe-jump height, death & respawn at `WorldSpawnPoint` with live `JournalProgress` stats (`deaths`, `damage_taken`), and Survival-accurate middle-click Pick Block (`src/gameplay/interaction.rs`).
- [x] **Flint Tools, Block Durability, 9-Stage Crack Overlay & 64-Item Stacking (`src/world/block/props.rs`, `src/gameplay/feedback.rs`, `src/gameplay/interaction.rs`, `src/gameplay/item_drops.rs`)**:
  - Registered 11 new inventory-only crafting materials & flint tools (`ItemFlintShard`, `ItemPlantFiber`, `ItemPlantString`, `ToolFireStarter`, `ToolFlintAxe/Hammer/Hoe/Knife/Pickaxe/Shears/Shovel`) with starting hotbar kit (Pickaxe, Axe, Shovel, 8 Torches).
  - Implemented per-material block hardness, tool speed multipliers + racial `mining_speed_multiplier`, 9-stage grayscale crack overlay (`assets/textures/masks/break_stages/`) with subtle block shake/pulse, and an under-crosshair mining progress bar.
  - Wired tool actions (`ToolFireStarter` lights campfires & places fire, required for Survival campfires; `ToolFlintHoe` tills grass/dirt into farmland; `ToolFlintShears` harvests original vegetation instead of `ItemPlantFiber`) and full 64-item stacking (1 for tools) with Survival block consumption, merge/split, and single-item `Q` dropping.
- [x] **Hunger, Thirst, Climate Temperature, Campfire Comfort & Enshrouded-Style Consumable Buffs (`src/gameplay/consumables.rs`, `src/player/survival_hud.rs`, `src/player/movement.rs`, `src/menu/journal.rs`)**:
  - Implemented cohesive non-lethal Hunger & Thirst drain (scaled by sprinting, heat, and cold) with low-vitals debuffs (stamina regen slowdown and mild dehydration movement penalty) and passive HP regeneration when well-fed, hydrated, and warm.
  - Connected biome/season/weather/altitude/water/heat-source Temperature simulation (`Campfire`, `CandleLit`, `LiquidLava`/`LiquidCoreMagma`/`LiquidMolten`) with racial `cold_resistance`/`heat_resistance`, food thermal shifts (warming/cooling) + thermal resistance buffs, and a `180s` **Rested** comfort buff near lit campfires (`+15` Max Stamina, `+25%` Stamina Regen, faster well-fed healing).
  - Implemented hold-RMB Minecraft-style eating & drinking with an under-crosshair progress bar, Survival item consumption, automatic `CraftBowl` / `CraftGlassBottle` return, and 3-slot Enshrouded-style timed stat buffs (`MaxHealth`, `MaxStamina`, `StaminaRegen`, `MiningSpeed`, `MoveSpeed`, `ColdResist`, `HeatResist`, `Poisoned`) covering all 79 edible/drinkable foods, drinks, and crops — with expandable localized nutrition & buff cards in the Journal Compendium.

---

### Phase 9: Mobs, Wildlife & Entity AI (Completed)

- [x] **Legacy Race Cleanup & Core Entity Architecture (`src/entities/`, `src/player/race.rs`, `src/player/model.rs`)**:
  - Removed discarded playable race variants (`Dragonborn`, `Tiefling`, and legacy playable `Orc`) so `CharacterRace` strictly holds the 3 playable core races (`Human`, `Elf`, `Dwarf`).
  - Built `src/entities/` (`species.rs`, `physics.rs`, `skin.rs`, `rig.rs`, `ai.rs`, `combat.rs`, `spawner.rs`) with AABB voxel collision, gravity, aquatic swimming, aerial flight, 1-block auto-stepping/jumping, and chunk-loaded safety guards.
- [x] **9 Hostile Enemy Subraces (27 Skin Tones), 17 Blocky Animals, 9 Race NPCs & Editable UV PNGs (`src/entities/skin.rs`, `src/entities/rig.rs`, `assets/textures/entities/`)**:
  - Implemented all 9 enemy subraces (`PlainsOrc`, `AshOrc`, `SteppeOrc`, `ForestGoblin`, `CaveGoblin`, `SwampGoblin`, `IceTroll`, `RockTroll`, `DeepTroll`) with 27 curated skin tones, 17 blocky animals (11 land: `Cow`, `Pig`, `Sheep`, `Chicken`, `Rabbit`, `Deer`, `Wolf`, `Bear`, `Fox`, `Boar`, `Goat`; 4 aquatic fish: `Cod`, `Salmon`, `TropicalFish`, `Pufferfish`; 2 flying birds: `Songbird`, `Owl`), and 9 neutral playable-race NPCs reusing the randomized Character Creator skin & 3D hair/beard/proportion meshes.
  - Exported all 78 mob UV atlases (`<id>_0..2.png`) + `player_uv_reference.png` to `assets/textures/entities/` with live disk loading (editing any mob PNG automatically updates both the 3D mob and its `16×16` Target HUD portrait).
- [x] **Stealth-Aware AI, Combat FX, Target HUD, Biome Spawner, Bestiary & F1 Inspector (`src/entities/ai.rs`, `src/entities/combat.rs`, `src/entities/spawner.rs`, `src/gameplay/target_hud.rs`, `src/menu/journal.rs`)**:
  - Implemented land, aquatic, and aerial AI (`Idle`, `Wander`, `Graze`, `Flee`, `Suspicious`, `Chase`, `AttackWindup`, `AttackCooldown`, `ReturnHome`) integrating vision + hearing scaled by racial `footstep_noise_multiplier` and `Crouch`/`Crawl` stances, pack-alert Wolves, low-HP fleeing Goblins, regenerating Trolls, egg-laying Chickens, and bucket-milkable Cows & Goats.
  - Added player melee combat (tool/spear reach & damage, knockback, red hit-flash, pixel-art blood & impact particles, loot drops via `SpawnItemDropEvent`), top **Target HUD** mob/NPC display with `16×16` face portrait & HP, subtle overhead health bars on damaged mobs, automatic Journal Bestiary discovery, natural land & water biome spawning, and an F1 **Entities & Mobs Inspector** (deferred to v0.4+: full audio pass, taming, village NPC spawning, and Phase 19 shared 3D weapon models).

---

### Phase 10: Adventure World Return (Planned)

- [ ] **Curated Adventure World Foundation** *(Quests, Objectives & Progression Engine moved to Version 0.4 Phase 3)*:
  - Bring back the finite, handcrafted 3-continent Adventure World as the game's primary world mode with maintainable region definitions and biomes.

---

### Phase 11: Subterranean World, Caves & Underground Biomes Refactor (Planned)

> [!NOTE]
> All legacy cave carvers (`src/generation/caves.rs`), surface cave entrances, hollow geodes, speleothems, cave flora, and the 4 legacy subterranean biomes (`ThermalCaves`, `UndergroundJungle`, `IceCaves`, `MushroomCaves`) have been completely removed so the world below the surface is currently 100% solid geological strata and ores. This entire layer will be redesigned from scratch in Phase 11.

- [ ] **Ground-Up Subterranean Cavern & Entrance Architecture**:
  - Design a brand-new 3D subterranean cavern network (cheese/spaghetti/noodle chambers, deliberate surface cave entrances, underground aquifers, and structural stability without breaking rivers/lakes or floating trees).
- [ ] **New Subterranean Biomes & Compendium Integration**:
  - Design and register a cohesive set of subterranean biomes with bespoke surface/wall/ceiling materials, dedicated pixel-art icons, Journal Compendium category, cave flora, lighting, and spatial ambience.
- [ ] **Ore Veins, Crystal Geodes & Mining Progression**:
  - Rebalance procedural ore veins, reintroduce crystal geodes and speleothems tailored to the new cave architecture (`src/generation/ores.rs`), and tie depth-based mineral progression into Survival tool tiers.

---

### Phase 12: Dual-Mode World Architecture, Discovery & Weather (Completed)

> [!NOTE]
> **Adventure Mode Retired (Archived Externally):** The handcrafted 6-layer PNG Adventure Mode (`src/generation/adventure_map.rs` and `assets/maps/adventure/`) was archived outside the repository (`unused_textures/v0.3/adventure_map/`) so development focuses squarely on polishing **Sandbox** and **Laboratory** worlds.

- [x] **Pure-Code Radial Laboratory World (`src/generation/laboratory_map.rs`)**:
  - Built the `2,880 × 2,880` radial showcase atlas containing all 26 surface biomes (central spawn hub + moat, 6 terrestrial climate slices separated by meandering rivers, coastal ring, ocean sectors, and outer islands), starting in Creative Mode with automatic `[M]` World Map preloading and bounded border limits.
- [x] **Elevated Highland Lakes & Stepped Mountain Rivers (`src/generation/generator.rs`)**:
  - Implemented elevated highland lakes/oases and smoothed stepped inland rivers so highland water bodies sit naturally at their true terrain elevation without carving deep chasms down to `SEA_LEVEL (Y = 12)`.
- [x] **Dual-Mode World Routing (`Laboratory` / `Sandbox`) & World Map Biome Overlay (`src/map/world_map.rs`, `src/menu/main_menu.rs`)**:
  - Wired `SelectedWorldMode` so **Laboratory** loads the radial 26-biome testbed and **Sandbox** uses infinite 6D procedural generation with randomized seeds and `find_safe_land_spawn()` dry-land spawn safety.
  - Added interactive `Terrain` / `Biomes` overlay filtering on the `[M]` World Map, fixed-height cursor biome readout, `PreloadedWorldMap` background map caching, and persisted `Show Undiscovered Compendium` toggle in System → World & Session (`local_config.json`).
- [x] **HUD Biome Discovery Banner & Per-Biome Weather Rules (`src/menu/journal.rs`, `src/environment/weather/state.rs`)**:
  - Added a top-center animated HUD **Biome Discovery Banner** (`NEW BIOME DISCOVERED` / `NOVO BIOMA DESCOBERTO` + live `discovered / 26` counter) integrated with `JournalProgress::discovered_biomes`.
  - Implemented `pick_biome_weather()` and `adapt_weather_to_biome()` across all 26 biomes so freezing biomes favor `Snow`/`Blizzard`, deserts favor `DustStorm`/`Clear`, wetlands/rainforests/Misty Woods favor heavier rain cycles, and crossing biome borders adapts incompatible automatic weather smoothly.

---

### Phase 13: Architecture Audit, Codebase Cleanup & Modular Refactor (Completed)

- [x] **Dead Code Removal & Legacy System Cleanup**:
  - Purged unused structs, resources, functions, obsolete shaders/modes (including infinite-seed Sandbox / PerformancePreset / GrassStyle / `gui_scale` / FSR 1.0 remnants, duplicate `simulation/crops.rs`, and coarse slab fallen logs), leaving a lean, warning-free codebase.
- [x] **World Lifecycle, Input & Persistence Fixes (`src/menu/`, `src/core/`, `src/audio/`)**:
  - Fixed world-return cleanup (diorama reload, queues/caches/lights reset), enforced `MenuPauseMode::Never` across settings, set default world spawn clock to `08:00` with `TimeFlow::Running` persisted cleanly, restored persistent `fps_hud_mode` initialization (`DebugHudSettings::from_mode`), and fixed `SoundMaterial::from_voxel` matching (`Voxel::GravelSandy`).
- [x] **Hot-Path Allocation & Frame-Budget Optimization**:
  - Replaced per-frame UI/HUD text reformatting and unconditional material/style writes with dirty-checked synchronization across menus, HUDs, audio ambience/weather loops (`<= 0.0001` pause), `fluid.rs` scratch reuse, and `lighting.rs` palette early-exits.
- [x] **Shared Engine Infrastructure, Config Unification & Domain Decoupling (`src/core/`, `src/lib.rs`, `Cargo.toml`)**:
  - Converted `DarkFantasyUiKit` into a `Resource`, unified text input (`src/menu/text_input.rs`), centralized clock/weather/pause helpers, migrated 53 hardcoded strings to `assets/lang/`, unified `FastRng` (`src/core/noise.rs`) and `UvBoxBuilder` (`src/meshing/box_builder.rs`), eliminated `GameSettings` in favor of `LocalConfig`, decoupled `src/core/` via `CoreRuntimeBridge` / `MainRenderCamera` / `LocalizedVoxel`, isolated footstep VFX via `FootstepVfxEvent`, assembled `VoxelEnginePlugins` (`PluginGroup`), and gated `bevy_egui` inspectors + `DevStatsPlugin` behind the default-on `dev-tools` Cargo feature flag.
- [x] **Monolithic File Modularization & Module Renames**:
  - Renamed and split misleading or oversized files into domain submodules across `src/generation/` (`trees.rs` → `features/`, `flora/`, `generator/`), `src/meshing/` (`shapes/fixtures/`, `shapes/helpers.rs`, `greedy/`, `lod/`, `pipeline/`), `src/player/` (`survival_hud.rs` → `hud/`, `model/`, `hotbar/`), `src/entities/` (`inspector.rs`, `rig/`, `skin/`), `src/environment/` (`particles/world_particles/`, `clouds/`), `src/gameplay/` (`interaction/`, `icon/`, `consumables/`, `drops.rs`), `src/map/world_map/`, and `src/menu/` (`creative_inventory.rs` → `inventory/`, `settings/`, `journal/`, `race_selection/`, `main_menu/`, `controls/`, `diorama/`, `skills/`).

---

### Phase 14: Cross-System Revisions, Bug Fixes & Content Polish (Completed)

- [x] **Display, Fullscreen & Mouse Lock Fixes (`src/menu/settings.rs`, `src/menu/mod.rs`, `src/core/window_clip.rs`)**:
  - Added a numeric-only **Fullscreen Resolution** selector capped at the monitor's native resolution, resolved native Exclusive Fullscreen Independent Flip FPS/180Hz throttling, added automatic minimize on Alt+Tab/unfocus in Exclusive Fullscreen, and fixed Win32 `ClipCursor` enforcement for `Borderless Mouse Lock`.
- [x] **Audio Mixer & UI Volume Polish (`src/audio/`)**:
  - Fixed **Mute on Unfocus** across all active `AudioSink` channels (music, ambience, weather, footsteps, SFX, UI), wired `UI Volume` slider reactivity, and attenuated base UI click gain for a cleaner soundscape.
- [x] **Controls, System Drawer & Input Locking (`src/core/controls.rs`, `src/menu/controls.rs`, `src/menu/pause.rs`, `src/player/movement.rs`)**:
  - Added `InputAction::Crawl` (`C`) to the Movement keybinds category, moved `Restart World` directly below `Save World`, wired live `Game Mode` switching inside `World & Session`, removed unfinished multiplayer/difficulty/Subtitles placeholders, fixed player Y-coordinate flicker (`minimap.rs`, `dev_stats.rs`, `world_map.rs`), and locked player movement input whenever any menu (`Inventory`, `Skills`, `Journal`, `Quests`, `WorldMap`) is open.
- [x] **Creative Inventory & Journal Compendium Overhaul (`src/menu/creative_inventory.rs`, `src/menu/journal.rs`)**:
  - Upgraded Creative Inventory search to localized, accent-insensitive display-name matching (excluding internal IDs) and replaced raw enum order with language-independent canonical English sorting grouped by structural sub-families (`sub_family_rank`).
  - Standardized all Journal Compendium cards (`235px` / `36×36` icons, subtle `+` expand indicators, uniform expandable descriptions), added `Bestiary & Races` *Native Peoples* category, filtered unlit duplicate variants (`Campfire (Unlit)`), added per-subcategory `(discovered / total)` counters across all 5 Compendium tabs, added a `Statistics` subtitle, and built real-time localized search bars in all 5 Compendium tabs with full menu-hotkey blocking while typing.
- [x] **New Geological, Coastal, Thermal & Palm Blocks (`736` Active Blocks, `docs/blocks_design.md`)**:
  - Added 19 new blocks with full texture variants, 2D icons, and EN/PT-BR localization: `Terracotta`, `WhiteTerracotta`, `YellowTerracotta`, `SandPink`, `SandBlack` (+ Pink/Black `Sandstone`, `CobbledSandstone`, `SandstoneBricks`, `SandstoneRubble`), Yellowstone-toned `Geyserite`, `RedGeyserite`, `WhiteGeyserite`, revamped Palm bark/log/colored leaves + `DeadPalmLeaves` + colored leaf particles, and unlit-default right-click-toggleable `TreeCharred*` / `TreeCharred*Lit` blocks. Synced `docs/blocks_design.md` to all `739/739` voxel entries.
- [x] **Tracy Profiling Optimization Pass & Seamless LOD Streaming (`src/meshing/culling.rs`, `src/meshing/async_mesher.rs`, `src/meshing/pipeline.rs`, `src/world/streaming/planner.rs`, `src/map/cache.rs`, `src/environment/weather/particles/emitters.rs`)**:
  - Added a fast surface culling path (skipping sky BFS above ground), deduplicated and time-budgeted chunk/LOD uploads, isolated distant LODs onto a dedicated `lod_opaque` material to stop per-step material re-specialization, reduced walking grass-tier remesh churn, budgeted 2D map tint sampling, and added a clear-sky weather particle early-return (lifting walking FPS from ~100–110 to ~150–180 FPS).
  - Fixed transient 16×16 blue sky holes and overlapping LOD canopies during flight by keeping existing LODs alive until all desired surface chunks in a column finish their initial mesh while never spawning new LODs over already-meshed columns.
- [x] **Catalog Expansion, Item Prefix Standardization, 3D Fixtures, Functional Buckets & 7-Tab Compendium (`913` Active Voxels)**:
  - Standardized item textures into clean prefixes (`item_`, `seed_`, `food_`, `drink_`, `drop_`, `craft_`, `tool_`, `equip_`), kept automatic `16×16`/`32×32` texture-pack detection, and skipped inventory-only items in the GPU `Texture2DArray` atlas to preserve layer headroom.
  - Added `HoneyBlock`, `Ceramic`, `LiquidMilk`, 4 clay-derived bricks (replacing 16 painted bricks), `BlockShape::Nest` (0.25 height), connected textures for `deco_path` blocks, `WildSweetBerries`/`WildBlueBerries`, and 3 custom 3D blocks (`FlowerPot`, spinning-sphere `Globe`, and right-click-toggleable `Candle`/`CandleLit`).
  - Added `ToolFlintSpear`, 17 functional scoop/pour ceramic & iron buckets, `EquipQuiver` (Utility slot), 32 ingot-matched rings & necklaces (Ring/Necklace equipment slots), 66 foods/drinks/containers, and world-break drops across clays, sands, muds, ores, gems, crystal shards, kelp, organic clumps, rice panicles, berries, and survival tree leaves (sticks & oak apples without shears).
  - Reorganized the Journal Compendium into 7 clean tabs (`Biomes & Regions`, `Bestiary & Races`, `Flora & Nature`, `Food & Agriculture`, `Blocks & Minerals` including `Ice & Liquids`, `Decorations & Utility`, and `Items & Equipment`).

---

### Phase 15: Visual Overhaul — Lighting, Skybox, Atmospheric Fog & Shaders (Completed)

- [x] **Step 1 — Lighting Contrast, Dynamic Warm/Cool Palette, 3-Zone Climate & Post-Processing (`src/environment/atmosphere.rs`, `src/environment/celestial.rs`, `src/player/mod.rs`, `src/environment/post_process.rs`, `assets/shaders/post_process.wesl`)**:
  - Adopted high-contrast warm-sun vs. sky-derived cool-ambient lighting (`DAY_SUN_ILLUMINANCE = 16,500 lx` with an overhead midday radiance boost up to `+48%` leaving dawn/dusk untouched, `DAY_AMBIENT_BRIGHTNESS = 1,420 lx`, `EV100 = 11.76`), quantized shadow-casting light orientation (`480` steps/day) to eliminate standing-still shadow shimmer, fixed the nocturnal duration plateau (`21:00–04:15` genuinely dark night), and added smooth 3-zone climate lighting (`Cold`, `Temperate`, `Warm`).
  - Switched camera tonemapping to `Tonemapping::TonyMcMapface` + native `ColorGrading` vibrance (`post_saturation = 1.14`) and tuned HDR `Bloom` alongside crepuscular God Rays.
- [x] **Step 2 — 3-Zone Procedural Sky Dome, Post-Rain Rainbow, Aurora Borealis, Twinkling Stars & Nocturnal/Storm Clouds (`src/environment/sky.rs`, `assets/shaders/sky_dome.wesl`, `src/environment/stars.rs`, `src/environment/clouds.rs`)**:
  - Replaced flat `ClearColor` sky with a lightweight `ico(2)` procedural 3-zone Sky Dome (`enable_prepass = false`) featuring sunrise/sunset horizon ribbons, subtle smooth-gliding cold/warm climate tints, forward-scattered Sun/Moon Glare, post-rain 42° rainbows, and smooth polar night Aurora Borealis (toggleable in Settings).
  - Upgraded the night sky to 900 batched colored twinkling stars (4 draw calls) and dark nocturnal/storm-tinted clouds driven by weather wind speed, synchronized with `F6` time scrubbing, and smoothly muted/faded by depth when viewed from underwater.
- [x] **Step 3 — Altitude-Aware Atmospheric Fog, Per-Biome Fog & Independent Shader-Side Chunk Border Fog (`src/environment/atmosphere.rs`, `src/meshing/pipeline.rs`, `assets/shaders/voxel_opaque.wesl`, `assets/shaders/voxel_transparent.wesl`, `src/menu/settings.rs`)**:
  - Dedicated Bevy's `DistanceFog` exclusively to altitude-aware & per-biome **Atmospheric Fog** (with slow ~3–4s biome border transitions), while moving **Chunk Border Fog** into the terrain and fluid shaders (squared-distance outer rim `72%–98%` horizon dissolve) so both toggles operate 100% independently.
- [x] **Step 4 — Grass Depth Gradient, Foliage Subsurface Scattering, Cloud Shadows & Ambient Particles (`assets/shaders/grass_blades.wesl`, `assets/shaders/voxel_opaque.wesl`, `assets/shaders/voxel_prepass.wesl`, `src/environment/foliage/generator.rs`, `src/environment/particles/`, `src/environment/weather/particles/emitters.rs`)**:
  - Expanded grass blade root-to-tip shading (`mix(0.48, 1.12)`), eliminated per-block grass grid gaps (`[0.0..1.0]` full-block coverage), added fast pow-free backlit Subsurface Scattering on leaves/flora/grass, 1-octave smooth procedural drifting cloud shadows (with Settings toggles), storm wind sway boosts, and player parting/push on cross-mesh flora & crops.
  - Added animated horizontal wind swirl ribbons (`wind*.png`), sky-exposed raindrop ground splashes (`rain_drop*.png`), daytime butterflies (`ambience_butterfly*.png`), dart-and-hover ambient dragonflies (`ambience_dragonfly*.png` across swamps, jungles, lakes, and forests), and fixed ground fog to stay world-aligned horizontally.
- [x] **Step 5 — Real Water Reflections (SSR), Sky-Matched Fresnel, Organic Foam, Caustics & Specular Sun Glints (`assets/shaders/voxel_transparent.wesl`, `src/meshing/pipeline.rs`, `src/player/mod.rs`, `src/menu/settings.rs`)**:
  - Implemented toggleable Screen-Space Water Reflections (`Water Reflections: Real (SSR) / Sky Only`) using fast `ScreenSpaceTransmissionQuality::Low` when Transmission blur is off, falling back cleanly into the procedural Sky Dome reflection at screen edges, activated domain-rotated organic shoreline foam and shallow caustics, and raised `max_fluid_luma` to `3.20` for crisp sunlit speculars.

---

### Phase 16: Water, Underwater & Multi-Liquid Visual Overhaul (Completed)

- [x] **Step 1 — Rain Puddles & Wet Ground Reflections (`assets/shaders/voxel_opaque.wesl`, `assets/shaders/voxel_transparent.wesl`, `src/meshing/pipeline.rs`, `src/core/config.rs`, `src/menu/settings.rs`, `assets/lang/`)**:
  - Added smooth weather-driven ground wetness (`rain_intensity`, `thunder_intensity`, and lingering post-rain drying via `after_weather_timer`) with procedural world-space puddles on upward-facing terrain, non-repetitive 16×16 pixel-art raindrop ripples on both puddles and all liquid surfaces (visible from both above and underwater), `rain_drop` splashes on exposed liquid surfaces, and a `Rain Puddles` toggle in *Settings → Shaders*.
- [x] **Step 2 — Underwater Projected Caustics on Submerged Terrain & Shapes (`assets/shaders/voxel_opaque.wesl`, `assets/shaders/voxel_prepass.wesl`, `src/meshing/greedy.rs`, `src/meshing/shapes/mod.rs`)**:
  - Tagged opaque faces and submerged shapes (slabs, stairs, rubbles, pebbles, marine flora, coral fans) via `uv_b.y + 4096.0` (decoded identically in both `voxel_opaque.wesl` and `voxel_prepass.wesl`) and projected 16×16 texel-snapped dual-layer rotated Voronoi caustic light webs with smooth late-afternoon dimming and depth attenuation down to ocean trenches.
- [x] **Step 3 — Underwater Depth Absorption Fog, Smooth Celestial & Cloud Fade, 3D Sunbeams & Gentle Refraction (`assets/shaders/post_process.wesl`, `src/environment/post_process.rs`, `src/environment/atmosphere.rs`, `src/environment/celestial.rs`, `src/environment/clouds.rs`, `src/player/water.rs`)**:
  - Added time-of-day and depth-aware turquoise-to-abyssal underwater absorption fog, depth-attenuated sunlight & smooth underwater sun/moon/cloud fade, 3D world-anchored turquoise underwater god rays (`water_godray.png`), balanced translucent pixel-art underside view across all 9 liquids, gentle sinusoidal refraction shimmer, and subtle deep-water vignette.
- [x] **Step 4 — Universal 3D Fluid Splashes, Surface Bubbles, Ambient Fish & Modular Particle Architecture (`src/environment/particles/`, `src/environment/weather/particles/`, `src/audio/footsteps.rs`, `src/gameplay/item_drops.rs`, `assets/textures/particles/`)**:
  - Modularized the monolithic particle engine into `src/environment/particles/` (`mod.rs`, `world_particles.rs`, `wind_streaks.rs`, `fluid_splashes.rs`, `fluid_bubbles.rs`, `shooting_stars.rs`, `water_godrays.rs`, `ambient_fish.rs`, `dragonflies.rs`).
  - Implemented 1-draw-call batched 3D hollow-prism fluid splashes (`fluid_splash*.png` + `fluid_splash_foam*.png` + `fluid_splash_ring*.png` + flying droplets) using per-fluid color palettes with impact-speed height scaling and a tall secondary central plume for both the player and dropped items.
  - Added 1-draw-call schooling ambient swimming fish (`ambience_shallow_fish*.png` & `ambience_deep_fish*.png` — 6 sheets, 48 shaded pixel-art fish rendered via `AlphaMode::Mask(0.5)` underneath water reflections with mid/far donut spawning, shy fleeing, and seabed/flora exit), 10-frame animated surface bubbles (`fluid_bubble*.png` on `Lava`, `CoreMagma`, `Molten`, `Tar`, and `Acid`), glowing embers (`ambience_ember*.png`), floating underwater dust (`underwater_dust*.png`), night shooting stars (`shooting_star*.png`), dedicated `Sandstorm` & `Blizzard` sprites in `weather_atlas.png` (removing legacy ripple cells), recolored violet-black `liquid_tar*.png`, and regenerated `liquid_molten_flow.png`.
- [x] **Step 5 — All-Liquids Physics, Opaque-Fluid Culling Fix & Submersion Visuals (`src/meshing/greedy.rs`, `src/player/water.rs`, `src/player/state.rs`, `src/player/movement.rs`, `src/environment/atmosphere.rs`)**:
  - Removed opaque-fluid solid face culling so all 7 opaque liquids no longer expose `0.10m` void slits on adjacent blocks, preserved fluid top faces under overhanging solid blocks, and routed all 9 liquids to the transparent pass so their top texture is visible from underneath.
  - Generalized player fluid detection (`submerged_fluid` / `camera_fluid`) across all engine liquids (including `LiquidMilk`) with per-liquid swimming viscosity and custom submersion visuals, added Minecraft-style non-solid fluid placement, procedural slow-drifting hardened crusts on `LiquidLava`, boosted lava embers & underwater dust, water plunge bubbles, 3-variant `water_godray*.png` atlas, pixel-stepped lightning bolts, suppressed submerged item-break splashes, and removed legacy still-water river push currents (`river_flow_velocity`).

---

### Phase 17: 26-Biome Visual Overhaul & Environmental Refactor (Completed)

- [x] **Unified 26-Biome Architecture (`src/generation/biome.rs`, `docs/biomes_design.md`)**:
  - Replaced the 27 macro / 78 micro biome hierarchy with a single flat `BiomeType` enum of 26 surface biomes (rivers/lakes/islands inherit the surrounding land biome; `RedrockBadlands` → `Badlands`; `GeothermalBasin` split from volcanic lands; `WitheredMire` → dense foggy `MistyWoods`; new `CoralReefs`) and removed all macro/micro biome logic; rebuilt the Laboratory atlas around the 26 biomes and fixed the Laboratory biome tint mode (`set_active_lab_tint_map`) so Lab swamps no longer show Sandbox cyan water.
- [x] **Geology, Soil & Block Catalog Cleanup (`620` active voxels, `docs/blocks_design.md`)**:
  - Removed `Slate` family and mossy plain rocks (kept mossy *cobbled* variants), re-tinted Flintstone / Gabbro / Granite textures and softened rubble edge glare, darkened `Mulch`, made slime blocks opaque, restored the `Yew` wood set, restored self-dropping `Dirt`/`Sand`/`Gravel`, added `BeeNest` → honeycomb and `BoneBlock` → bone drops, and fixed grass tint/connected-texture and first-frame grayscale placement bugs.
- [x] **Trees, Nests & Forest Structures (`src/generation/trees.rs`)**:
  - Four trunk sizes (slender column, standard, Medium slab-ringed trunk with a flared X-cross root base, Giant 2×2), mid-trunk boughs and side foliage layers on tall trees, Yew-only dark Misty Woods with obsidian spires / Gabbro monoliths / tar pits, denser Rainforest and Misty Woods ground bushes, rare `BirdNest` on canopies and `BeeNest` under the foliage of any tree species, `AntHill` / `AntHillOpen` mounds in Rainforest, Bamboo Grove and Savanna, thicker fallen logs (Medium slab-capped logs with mushrooms / moss only on open tops, and Giant 2×2 logs), swamp trees on `Mudflats`, and reef features restricted to ocean / coastal biomes.
- [x] **Wetlands, Geothermal & Desert Terrain Polish (`src/generation/generator.rs`, `laboratory_map.rs`, `flora.rs`)**:
  - Flooded swamps (~48% murky-green water) with isolated Mud-rimmed `LiquidSludge` bogs and reduced cattails, hilly Yellowstone-style `GeothermalBasin` with flush hot-spring pools and grass patches, rare `LiquidTar` pits in Misty Woods, gentler dune Desert with cactus flowers only atop cacti and sugar cane only on real oasis banks.
- [x] **Meshing, Fluids & Mob Spawning Fixes (`src/meshing/shapes/`, `src/entities/spawner.rs`)**:
  - Horizontal branch columns now extend flush into vertical trunk slabs, slabs/stairs are waterlogged by every fluid type (acid, spring water, sludge, tar, lava), and ground mobs no longer spawn on tree canopies (only birds may; fish stay underwater).

---

### Phase 18: Crafting, Workbenches & Containers (Planned)

- [ ] **Functional Pocket Crafting & Recipe Engine**:
  - Power the Hytale-inspired 3×3 **Pocket Crafting** panel already built in `src/menu/inventory/` (`Craft`, `x10`, `All`) with live ingredient checks, stack consumption, output placement, and unlockable recipe tiers.
- [ ] **Crafting Stations & Placeable Containers**:
  - Introduce interactive stations (Workbench, Campfire Cooking, Kiln/Furnace, Anvil) and placeable **Chests / Storage Containers** with dual-pane container UI activating the inventory's **Deposit All** and **Take All** transfer buttons.

---

### Phase 19: Equipment, Armor, Farming & Consumables (Completed)

- [x] **Accessory Slots, Jewelry & Consumable Item Catalog (`src/player/inventory.rs`, `src/menu/inventory/`, `assets/textures/items/`)**:
  - Activated the Character Panel **Utility** (`EquipQuiver`), **Ring**, and **Necklace** equipment slots with live icons, dynamic silhouette hiding, and tooltips, alongside 32 ingot-matched rings & necklaces (4 metal bases + 12 gem/crystal pairings each).
  - Added 66 pixel-art consumable & kitchen items (`CraftBowl`, `CraftGlassBottle`, 10 drinks, and 54 foods/dishes), `WildSweetBerries`/`WildBlueBerries` bushes, and survival leaf apple/stick drops.
- [x] **Functional Armor, Accessory Slots & Consumable Audio (`src/player/inventory.rs`, `src/menu/inventory/`, `src/entities/ai.rs`, `src/gameplay/consumables/`)**:
  - Activated the 4 **Armor** slots (`Helmet`, `Chestplate`, `Leggings`, `Boots`) plus **Gloves** (`slot_gloves.png`), **Ring**, and **Necklace** equipment slots with live validation, Shift+Click quick-equip/unequip, material-matched equip/unequip SFX (`copper`, `iron`, `gold`, `chain`), `Defense` mitigation wired into mob damage, and `Equip*` stack limit `1`.
  - Added eating/drinking tick and finish SFX in `src/gameplay/consumables/systems.rs` and vertical chain-break support for `WildCactus` in `src/gameplay/interaction/world_ops.rs`.
- [x] **Equipment Sets, Stat Bonuses, 3D Character Gear & Item Durability (`src/player/model/equipment.rs`, `src/world/block/props.rs`, `src/player/inventory.rs`, `src/player/hotbar/`, `src/menu/inventory/`, `src/entities/`, `assets/textures/entity/`)**:
  - Added 22 new equipment items (IDs `823..=844`, bringing `Voxel::ALL` to `842` / `VOXEL_DATA` to `845`): `Leather` & `Silver` 5-piece armor sets, `Silver Sword`, and 11 **Cloaks** (`9` Woven fabric colors matching `deco_fabric*`, `Fur`, and `Leaf`), plus activated the Character Panel **Cloak** slot with live Defense updates.
  - Built unified **3D Equipment** across all 3 character rigs (World Player, Inventory 3D Showcase, and HUD 3D Portrait bust): Excalibur-adapted `64×64` armor atlases with dedicated Gauntlet UV region and mirrored LeftArm/LeftLeg UVs, helmet hair suppression (`build_head_mesh_with_helmet`), distinct 3D Cloak meshes (`Woven` cloth, bulky Nordic `Fur` ruff, 3-tier shingled `Leaf` mantle) with movement/wind sway and anti-clipping offsets, Excalibur Supplementaries 3D `Quiver` (`equip_quiver_model.png` with crossed arrow quads when full), and textured sculpted 3D `Necklaces` & `Rings` (`equip_necklace_model.png`, `equip_ring_model.png`).
  - Wired real `EquipmentStats` (Defense, Cold/Heat resist, Max HP/Stamina/Mana, Mana Regen, Melee Bonus), differentiated `Copper < Iron < Silver` tool mining speeds & melee weapon stats, localized multi-line stat/durability tooltips (`en_us.json`, `pt_br.json`), and full Survival **Item Durability** (`max_durability()` tiers, color-coded bars across Hotbar/Offhand/Inventory/Armor/Accessory slots, mining/combat/armor wear with auto-unequip & break toasts, and preservation across swaps, Q-drops, and pickups).
- [x] **Consumables & Drinks Polish, Mana Buffs, Tooltips & Tool Parity (`src/gameplay/consumables/`, `src/player/hud/`, `src/menu/inventory/tooltip.rs`, `src/gameplay/interaction/edit.rs`, `src/gameplay/item_drops.rs`)** *(cooking/kitchen recipes deferred to Phase 18 Crafting)*:
  - Removed edible behavior from whole `DropCoconut`, added all 10 missing `food_*` profiles (`FoodCoconutOpen`, `FoodApple`, `FoodLemon`, `FoodOrange`, `FoodPear`, `FoodDrinkLemonJuice`, `FoodDrinkOrangeJuice`, `FoodDrinkPearJuice`, `FoodFishFilletRaw`, `FoodFishFilletCooked`), and fixed `FoodDrinkMilkJar` to return `CraftGlassJar`.
  - Added per-item variable `consume_secs` (quick snacks `0.75s`–`0.95s`, drinks `0.95s`–`1.30s`, meals `1.25s`–`1.80s`, and slow `3.20s` whole `FoodCheeseWheel`), `MaxMana`/`ManaRegen` food buffs wired into vitals & arcane-blue HUD buff borders, `Poisoned` (`12s`) on raw meats/fish, and full nutrition/buff lines inside inventory hover tooltips.
  - Fixed `ToolIronHoe` tilling parity (with Survival durability wear) and `ToolIronShears` leaf/flora harvesting parity.

---

### Phase 20: Multi-World Save Management, Polish & v0.3 Release Prep (Planned)

- [ ] **Multi-World Save-Slot Manager**:
  - Add a dedicated World Selection & Save Management screen allowing players to create, load, rename, and delete multiple saved worlds cleanly separated by mode (`Laboratory`, `Adventure`) with world thumbnails, timestamps, and character links.
- [x] **Audio System Overhaul & Polish (`src/audio/`, `assets/sounds/`)**:
  - Unified block and footstep acoustics under `assets/sounds/materials/` across all 768 voxels (replacing legacy `blocks/` and `footsteps/` folders; restored original `mud` footsteps and remapped tilled soils to soft earthy crunch), including Survival progressive block-hit audio (`BlockHitEvent` synced to crack stages with `0.18s` cooldown).
  - Tuned underwater acoustics (`low_pass(1450)`, `0.88×` pitch, `0.95×` volume) so submerged aquatic plants, corals, dirt, and stone remain clearly audible while warmly muffled, eliminated underwater air-pocket splash spam via instant fluid backfill in `src/gameplay/interaction/world_ops.rs` and splash debouncing (`src/audio/footsteps.rs`), and fixed underwater vertical buoyancy (gentle sinking in Survival, neutral buoyancy in Creative) plus Creative flight reset on entering Survival (`src/player/movement.rs`).
  - Synthesized cohesive procedural Dark-Iron UI audio (`assets/sounds/ui/*.wav`: hover, click, confirm, back, tab, open/close, slot pick/place, error), rebalanced music vs. SFX volume, and tuned spatial audio scale so distant block breaks/placements stay audible.
  - Added gameplay SFX (`bucket_fill`/`empty`, `item_drop`/`pickup`, `eat`/`drink`, `xp_orb`, `level_up`, `armor`), ambient spatial fire/campfire/torch/candle audio (`src/audio/fire_audio.rs`), spatial audio for all 17 animal species (`src/audio/entity_audio.rs`), and real human voice grunts with 6 selectable tones and race pitch multipliers for both the player and playable-race NPCs (`src/audio/voice.rs`, `src/menu/race_selection/`).
  - Implemented live **Audio Output Device** switching (`src/audio/output.rs`, `SwitchableAudioOutputPlugin` replacing `bevy::audio::AudioPlugin`) with a selector at the top of Audio Settings (`System Default` + detected OS speakers/headphones), seamless hot-migration of active music/ambience sinks, automatic Windows/OS default-device change tracking, and `local_config.json` persistence (`audio_output_device`).
- [x] **Journal Hover Tooltips, Inventory Name Sync & 3D Armor Seam Fix (`src/menu/journal/`, `src/menu/inventory/`, `src/player/model/equipment.rs`)**:
  - Replaced collapsible click-to-expand Journal Compendium cards with unified hover tooltips matching Inventory style across all 7 tabs (consumable nutrition/buffs, tool/equipment stats, required harvest tools, mob HP/stats, and NPC summaries).
  - Synced live custom character name and origin/subrace immediately on opening the Player Inventory (resetting cached panel state on recreation), and sealed inner torso/arm/leg armor seams visible during running animations.
- [x] **Expanded Bone Meal System, Pixel-Art Particles & Categorized SFX (`src/gameplay/bone_meal.rs`, `src/gameplay/crops.rs`, `src/gameplay/feedback.rs`, `src/gameplay/interaction/edit.rs`, `src/environment/particles/world_particles/`, `src/audio/gameplay_sfx.rs`)**:
  - Refactored Bone Meal into a compact zero-allocation-offset module supporting crops & hanging tree fruits (`Apple`, `Lemon`, `Orange`, `Pear`), saplings, floor-to-giant mushroom prefabs, vertical stalks (`Bamboo`, `Cactus`, `Sugar Cane`), downward hanging flora & wall vines, upward underwater algae & seagrass, flora/coral/floating-pad spreading, reef-wall `CoralFan` orientation-preserving propagation, and biome/substrate-aware bare terrain & seabed population (including mushrooms on `Mycelium`, `Moss`, and rarer on `Grass`).
  - Eliminated the transient null-block `BlockPlacementPop` flash by routing `CraftBoneMeal` through its own interaction path and guarding `is_inventory_only_item()` inside `handle_block_place_feedback`, paired with 4 crisp `8×8` pixel-art sparkle/leaf mote sprites (`bonemeal_sparkle0..3.png`) and 3 distinct audio categories (`Flora`, `BigGrowth`, `Aquatic`) in `assets/sounds/gameplay/`.
- [ ] **Cross-System Polish & Version 0.3 Wrap-Up**:
  - Final bug-fix sweep, cross-mechanic integration polish, performance verification, and full documentation sync closing the 20-phase Version 0.3 cycle.
- [ ] **Hybrid PBR Materials (Material Presets & Optional `_n`/`_s` Maps)**:
  - Add shader-level per-material roughness/metallic presets in `assets/shaders/voxel_opaque.wesl` (matte stone/wood/foliage vs. reflective ores/crystals/metals/ice) with zero extra texture authoring overhead.
  - Later extend the texture loader (`src/meshing/textures.rs`) with optional LabPBR-style `_n` (Normal Map) and `_s` (Specular/Roughness/Metallic) texture support strictly for high-impact blocks (bricks, carved stone, ores, metals, crystals), falling back cleanly to flat normals and default presets when absent.

---

## Version 0.4 — Dark Fantasy UI, Adventure World & Deep Polish (Early Progress)

### Phase 1: Dark Fantasy UI Overhaul, Asset Architecture & Gameplay Polish (In Progress)

- [x] **Modular Dark Fantasy UI Kit & Typography (`src/menu/theme.rs`, `assets/fonts/alkhemikal.ttf`, `assets/textures/interfaces/`)**:
  - Replaced legacy sans-serif pixel fonts with the medieval-serif `alkhemikal.ttf` across menus and HUDs, unified the Obsidian / Cold Silver / Crimson palette, organized `assets/textures/interfaces/icons/{races,mobs,decorations,stats}` and `assets/textures/interfaces/containers/`, and recolored UI cursors and `inputs_tilemap.png` to match the theme.
  - Built crisp true-1x pixel-art modular assets: `banner_center_tile.png` + `banner_edge_left.png` / `banner_edge_right.png`, `panel_9slice.png` & `card_9slice.png`, horizontal/vertical silver-and-crimson dividers, crimson ribbon hover/active button frames, and non-stretching 5-piece modular tab underlines (`tab_underline_{left,line,center,right}.png`).
- [x] **Main Menu, Character Creator & Expandable Banner Flow (`src/menu/main_menu.rs`, `src/menu/settings.rs`, `src/menu/controls.rs`, `src/menu/race_selection.rs`, `src/menu/screenshots.rs`)**:
  - Redesigned the Main Menu around a full-height Witcher-3 style torn-edge banner on top of a tightened diorama (`X: -45..=15`) with cascading **New Game**, **Settings**, **Controls**, and **Screenshots** views, fixed 3-slot persistent character selector (non-shifting layout when full), disabled dark-vision lighting shift while on the Main Menu, and updated Race Selection popup & card framing.
- [x] **Gameplay HUD Overhaul (`src/player/hud/`, `src/player/hotbar/`, `src/gameplay/target_hud.rs`, `src/map/minimap.rs`, `src/core/dev_stats.rs`)**:
  - Rebuilt the Survival & Creative HUD (visible in Creative without stat drain): framed 3D player portrait alongside Health / Mana / Stamina bars, reshaped Hotbar with tighter Dark Fantasy slots, integrated XP bar + diamond level badge, right-edge vertically centered Time+Day/Season, Weather & Biome readout, Target HUD powered by dedicated mob icons, delayed 3.5s Biome Discovery banner on world spawn, Creative calm passive wildlife, and `F3` cycling `FPS + ms → Compact → Full` synced with Settings.
- [x] **In-Game Screens & Loading Screen Redesign (`src/menu/menu_bar.rs`, `src/menu/pause.rs`, `src/menu/skills/`, `src/menu/journal/`, `src/menu/quests.rs`, `src/menu/loading.rs`, `src/map/world_map/`)**:
  - Updated the top Menu Bar with dark banner backing, text-only tabs, non-stretching crimson underlines, fixed-width clock, and removed coins; cascaded Dark Fantasy banners across Pause, Settings, Controls, Skills, Journal, and Quests (with overhanging torn edges); applied right-docked torn-edge banner sidebar to World Map; redesigned the Loading screen card & tip box; and stripped Quest detail placeholders.
- [x] **Sandbox / Infinite Procedural Mode Removal**:
  - Removed infinite random-seed **Sandbox** world generation and menu options so **Laboratory** remains as the inspection showcase while paving the way for the curated 3-continent **Adventure Mode**.
- [x] **Full Block, Shape & Texture Overhaul (`src/world/block/`, `src/meshing/`, `assets/textures/`, `assets/worlds/display_world.dworld`)**:
  - Rebuilt the voxel catalog from the ground up (`765` active voxels, `524` world blocks), removing legacy/unused blocks and aligning naming conventions across `blocks/`, `items/`, and `masks/`.
  - Added bespoke 3D models inspired by Excalibur, Bountiful Fares, FreshVines, Rays Better Sugarcane, and Rainbow's Foliage: 3D bushy leaves (with hybrid LOD1 crowns), 3-stage crops, hanging tree fruits (apple, lemon, orange, pear), bamboo (column offset + height-based leaves), 3D sugarcane (collision + upper-only leaves), seamless L/T/cross tree branches (4-block max, 1:1 bark UVs, cascade break), FreshVines 3D (wall flaps + fringe + ceiling drapes), rock spikes (Z-fighting fix + exact stepped collision), 3D filled buckets (all 11 liquids), ceramic/flower pots, recessed crates/barrels/bookshelves, and true 1-pixel extruded 3D floating aquatic surface pads.
  - Added automatic real-texture map colors (`AUTO_MAP_COLORS`) and rebuilt the centered 10×10 `Display World` campus (`assets/worlds/display_world.dworld`) displaying every block, state variant, fluid, bucket, and mob line-up.
- [ ] **Inventory & Creative Catalog Visual Rework (`src/menu/inventory/`)**:
  - Increased default inventory scale (`inventory_scale_factor`) and removed legacy rounded borders as step one; a dedicated full visual pass on the 9×4 storage, pocket crafting, equipment silhouettes, and creative catalog layout remains upcoming.

---

### Phase 2: Lore, Worldbuilding & Regional Identity (Planned)

- [ ] **Official World Naming & Geography Lore**:
  - Replace generic placeholder names (Western/Central/Eastern Continents, Southern/Volcano Archipelagos, 12 Official Regions) with official lore names, history, and flavor descriptions across `assets/lang/en_us.json`, `assets/lang/pt_br.json`, World Map tooltips, Discovery Banners, and the Journal.
- [ ] **Landmarks, Ruins & Cultural Identity**:
  - Define named points of interest (POIs), ancient ruins, trade routes, faction territories, and regional storytelling hooks tied directly to the Adventure Mode continents and regions.

---

### Phase 3: Quests, Objectives & Progression Engine (Planned)

- [ ] **Quest State Machine & Tracking** *(moved from v0.3 Phase 10)*:
  - Functional quest state machine, objective tracking, exploration/gathering/combat triggers, XP/leveling, skill point spending, and rewards integrated with the Adventure World.

---

### Phase 4: Display World — Prefab & Asset Library (Completed — Starter Library Ready)

- [x] **Technical Prefab Marker Blocks (`src/world/block/`, `assets/textures/blocks/prefab_*.png`)**:
  - Added `PrefabAnchor` (`768`), `PrefabVoid` (`769`, transparent & non-collidable), and `PrefabSocket` (`770`, directional connector for future Jigsaw structures) with EN/PT-BR localization (`768` active entries in `Voxel::ALL`).
- [x] **Core Prefab System (`src/generation/prefabs/`)**:
  - Implemented `PREFAB_V1` (`.dprefab`) parser/serializer with `air_mode` (`ignore` / `carve`), `foundation` (`none` / `roots_down` / `stone_skirt`), `palette_binding`, `sockets`, `markers`, and automatic `LOD` metrics calculation.
  - Added exact 90° CW Y-axis rotation for offsets, shapes, and directional `tree_*_branch` orientations plus biome/material `PaletteSwap` remapping and global thread-safe `PrefabRegistry` with hot-reload.
- [x] **Worldgen & LOD Integration (`src/generation/features/`)**:
  - Wired `stamp_prefab_into_chunk` into `trees.rs` (trees + giant mushrooms + `canopy_extras`), `boulders_bushes.rs` (boulders, bushes, fallen logs), and `lod.rs` (LOD1/LOD2 tree proxies matching prefab dimensions) with automatic fallback to procedural generation when a family has no prefabs.
- [x] **Expanded Display World Asset Library Wing (`assets/worlds/display_world.dworld`, `assets/prefabs/library_plots.json`)**:
  - Expanded Display World eastward (`X: 96..=415`, `Z: -80..=239`, `Y <= 79`) preserving 100% of the existing Block Gallery (`X: -80..=79`).
  - Added **99 starter new-gen `.dprefab` assets** (`62` trees across 13 species using 100% Full 3D bushy leaves & connectable 3D branches, `5` bushes, `6` boulders, `4` fallen logs, `12` mushrooms, `8` marine formations, `2` starter ruins) plus `4` reserved empty structure plots (`103` plots total).
  - Added 3D wireframe plot `Gizmos` (`PrefabLibraryToolsPlugin`), F1 Inspector plot editor/export controls (`src/generation/inspector.rs`), and automatic prefab export + hot-reload on `ESC -> Save World`.

---

### Phase 5: Immersive Screen Visuals & Living 3D HUD Portrait (Completed)

- [x] **Hybrid Pixel-Art Screen Effects (`src/environment/screen_visuals/`, `assets/textures/effects/screen/`, `assets/shaders/post_process.wesl`)**:
  - Built a zero-allocation pooled 2D particle overlay (`52` multi-variant Nearest-filtered pixel-art sprites adapted from Enhanced Visuals with randomized cling/slide/rotation physics) paired with pixel-dithered post-process edge vignettes, concentric dive ripples, heat shimmer, and a **procedural wet-lens droplet/streak refraction shader** (`PostProcessSettings::wet_lens_strength`, `screen_fx_params`, `screen_fx_tint`).
  - Covered rain lens streaks, sand/desert dust, snow/frost crystals (aligned to Glacier/cold temperatures in both modes), heat shimmer & campfire/molten embers, damage blood splatters + crimson pulse, and **distinct texture-matched profiles across all 11 liquids** (`ThinClear`, `Creamy`, `Viscous`, `Molten` — including mossy-green `LiquidOoze`).
  - Added `assets/sounds/vitals/` (`heartbeat_in.ogg`, `heartbeat_out.ogg` wired to low-HP pulses; `ringing_short.ogg` reserved for future explosions), `Screen Effects` (`Off` / `Subtle` / `Full`) stepper under Camera Settings (`local_config.json`: `screen_effects`), responsive **water shoreline climb-out hop** (`src/player/movement.rs`), and **Survival environmental hazard damage** (lava, molten, magma, fire, campfire, acid, cacti in `src/player/hud/vitals.rs`).
- [x] **Procedural Facial Expressions & Progressive Injuries (`src/player/appearance.rs`, `src/player/model/`)**:
  - Added `CharacterFaceState` (`FacialExpression`: `Neutral`, `Blink`, `Pain`, `Attack`, `Underwater`, `Cold`, `Exhausted` + `injury_tier: 0..=3`) rendered directly into the `128×128` skin atlas (face + exposed forearms/hands) and synced live across both the 3D world model and the HUD portrait.
- [x] **Living 3D Doom-Style HUD Portrait (`src/player/hud/`)**:
  - Replaced the static portrait snapshot with a `~30 Hz` live 3D rig driven by `PlayerPoseSnapshot` (idle breathing/glances, walk bob, swim/attack arm swing, damage flinch & shake), reactive background/lighting (fluid tint, rain, frost, heat/campfire, damage crimson), and a clipped `14`-slot mini pixel-art particle overlay behind the gothic frame.

---

### Phase 6: Interactive Tools, Throwables, Archery & Magic Foundations (Planned)

- [ ] **Throwables & Explosives**:
  - Implement projectile throwing, fuse timing, explosion blast radius, terrain/entity damage, and audio feedback for `ToolThrowableBomb` and `ToolThrowableExplosives` (reusing `assets/sounds/vitals/ringing_short.ogg`).
- [ ] **Utility, Building & Painting Tools**:
  - Wire gameplay mechanics for `ToolPaintBrush*` (block painting/dyeing), Copper/Iron `Wrench`, `Chisel`, and `Saw` (rotation, fine shaping, and material work), and `ToolPouch` (portable storage utility).
- [ ] **Fishing & Container Water Refills**:
  - Implement casting/reeling fishing loop for `ToolWoodenFishingRod` and allow refilling `FoodDrinkWaterCanteenEmpty` and `CraftGlassBottle` at fresh water sources.
- [ ] **Archery, Magic & Economy Foundations**:
  - Add projectile/quiver ammo consumption for `Bow`/`Arrow`/`Quiver`, Mana-consuming spellcasting for `Wand`/`Staff`/`Rune`, and trading/currency loops using `LootCoin*`.
