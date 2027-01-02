# Voxel Game Engine — Development Roadmap

---

## Roadmap Overview & Milestone Structure

The Voxel Game Engine development lifecycle is structured into major evolutionary versions:

- **Version 0.1 — Foundation Era (Phases 1–20) [Completed]**: Established the core engine architecture, multi-chunk streaming, greedy meshing, procedural terrain, physics, fluid dynamics, celestial environments, survival interfaces, and low-level SIMD/memory optimization.
- **Version 0.2 — Modernization, Worldbuilding & Deep Systems (Phases 1–20) [Completed]**: Delivered deep worldbuilding content, standardized 480×270 Dark Iron UI, Bevy 0.20 & WESL shader migration, 6D multi-noise 44-biome worldgen, subterranean strata & geodes, spatial audio, 8-race custom voxel characters, agriculture, weather, smooth fluids, localization, rebindable controls, GPU procedural grass, and multi-chunk world feature generation.
- **Version 0.3 — Gameplay Systems, Visual Overhaul, Dark Fantasy UI & Prefab Foundation (Phases 1–20) [Completed]**: Delivered performance/LOD optimization, terrain polish, batched particle engine, Dark Iron/Dark Fantasy UI overhaul, 3×3 races & 60 skills, Character Creator, Survival vitals, Entities/AI, 26-biome refactor, visual/multi-liquid shader overhaul, block/shape/texture rebuild, Adventure World prototype, Prefab/Display World library (`137` `.dprefab` assets), 3D equipment & durability, audio overhaul, and expanded Bone Meal.
- **Version 0.4 — Adventure World, Massive Caverns, Crafting & Deep Polish [Current]**: Active development milestone covering Inventory/Creative visual rework, menu tabs UX polish, XP progression & functional skill trees, structure worldgen & fixed Adventure POIs, massive subterranean caverns, crafting/workbenches/containers, interactive tools/archery/magic, worldbuilding lore, quests, multi-world save-slot manager, and hybrid PBR materials.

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

## Version 0.3: Gameplay Systems, Visual Overhaul, Dark Fantasy UI & Prefab Foundation (Completed)

This third major milestone completed 20 phases spanning Survival gameplay, Entities/AI, lighting/shader/liquid overhauls, Dark Fantasy UI, the 26-biome world & block overhaul, the Prefab/Display World library, 3D equipment & durability, and audio/gameplay polish:

| Phase | Milestone Title | Summary of Completed Deliverables |
| :---: | :--- | :--- |
| **01** | **Engine-Wide Performance Optimization & LOD Pipeline** | Optimized 6D biome sampling, terrain/flora caching, LOD chunk meshing, streaming planner/loader/unloader, optional `leaf_culling` graphics toggle, and WESL shader/grass hot paths. |
| **02** | **World Terrain Polish & Surface Detail Features** | Added universal dry & underwater slab/stair terrain smoothing, waterlogged slabs/stairs, sculpted rock outcrops & mossy boulders, leaf bushes, ocean biomes & coral reefs, coastal sea stacks, fallen logs, sculpted tree canopies, giant mushrooms, geothermal vents, campfires, and toggleable lamps. |
| **03** | **Atmospheric & Gameplay Particle Engine** | Built single-draw-call falling canopy leaves (21 sprites, selective tint) and the unified batched `WorldParticleBatchMesh` engine (bubbles + pop, footstep/landing dust, blinking fireflies, daytime pollen, water splashes, campfire smoke). |
| **04** | **Pure-Code UI & Menu System Redesign** | Replaced legacy sprite containers with pure Bevy UI themes, shared 6-tab top bar with direct shortcuts, cascading System/Settings/Controls drawers, interactive fullscreen World Map, Skills/Journal/Quests screens, reactive pixel-art input prompts, and 36-slot Inventory with live 3D character render. |
| **05** | **Races, Subraces, Attributes & Skills Redesign** | Streamlined playable origins to 3 core races × 3 subraces (`Human`, `Elf`, `Dwarf`), wired 16-field `RaceAttributes` into movement/jump/stealth/reach, built 3-column Race Selection UI, and finalized 60 localized skills with bespoke 16×16 icons. |
| **06** | **Main Menu Redesign & Live Campfire Diorama** | Built the live 3D moonlit Campfire Diorama Main Menu with curated DoF blur, Diorama Editor (`F10`/`F11`/`F12`), character-gated `New Game`, preloaded scenic loading screens, black startup curtain, `F9` Screenshot capture, and async Screenshots Gallery. |
| **07** | **Dedicated Character Creator & 3-Slot Roster** | Implemented the `128×128` (`16×16` face) procedural pixel-art skin compositor, 27 curated skin ramps, 6 3D hairstyles, 5 modular 3D beards, 3 body builds, split creator drawers with sunrise time-lapse, `Origin` terminology, and persistent 3-slot `characters.json` roster. |
| **08** | **Survival Mode Core Systems** | Made Survival default (`F4` cycles `S → C → E`) with Hunger/Thirst/Climate Temperature & Campfire **Rested** comfort, hold-RMB eating/drinking with 3-slot timed food buffs, block durability, 9-stage crack overlays, harvesting tools, and 64-item stacking. |
| **09** | **Mobs, Wildlife & Entity AI** | Built `src/entities/` with 17 blocky animals (land/aquatic/aerial), 9 hostile Orc/Goblin/Troll subraces (27 tones), 9 randomized playable-race neutral NPCs, editable UV PNGs, stealth-aware AI, melee combat with hit-flash & blood particles, Target HUD portraits, biome spawner, Bestiary, and F1 Inspector. |
| **10** | **Adventure World Foundation, Prefab System & Display World Library** | Created the 3-continent Adventure World prototype (`src/generation/adventure/` + `POI_ANCHORS`), `PREFAB_V1` (`.dprefab`) parser/exporter/stamper, `PrefabSocket` Jigsaw engine, `PrefabRegistry` hot-reload, technical markers (`PrefabAnchor`/`PrefabVoid`/`PrefabSocket`), and the `139`-plot Display World library (`97` nature prefabs + `40` translated mod structures + `2` reserved plots). |
| **11** | **Full Block, Shape & Texture Overhaul** | Rebuilt the voxel catalog from the ground up (`845` registry entries / `842` active in `Voxel::ALL`), adding custom 3D models, 3-mode `LeavesStyle`, 1px extruded aquatic pads, stepped spike collision, seamless L/T/cross branches, unified EN/PT-BR block localization, and `AUTO_MAP_COLORS`. |
| **12** | **Dual-Mode World Architecture, Discovery & Weather** | Delivered the radial `2,880×2,880` 26-biome Laboratory atlas, elevated highland lakes & stepped rivers, World Map Biome Overlay, async map preload, HUD Biome Discovery Banner, and per-biome automatic weather rules (`pick_biome_weather`). |
| **13** | **Architecture Audit, Codebase Cleanup & Modular Refactor** | Purged dead code and legacy modes, unified configuration under `LocalConfig`, decoupled `src/core/` via `CoreRuntimeBridge`, assembled `VoxelEnginePlugins` + `dev-tools` feature flag, optimized hot-path dirty checking, and modularized all monolithic source files into domain submodules. |
| **14** | **Cross-System Revisions, Bug Fixes & Content Polish** | Fixed Exclusive Fullscreen & Win32 Borderless Mouse Lock, audio Mute-on-Unfocus & UI volume, menu movement locking, `Crawl` keybind, localized Creative search & sorting, 7-tab Journal Compendium, Tracy optimization pass, seamless LOD streaming, and item/tool prefix standardization. |
| **15** | **Visual Overhaul — Lighting, Skybox, Atmospheric Fog & Shaders** | Added high-contrast warm/cool lighting with 3-zone climate palettes, `TonyMcMapface` tonemapping, `ColorGrading` & Bloom, 3-zone procedural Sky Dome with rainbows & aurorae, 900 twinkling stars, altitude/biome `DistanceFog` independent of shader Chunk Border Fog, grass gradients, foliage SSS, cloud shadows, and SSR/sky water reflections. |
| **16** | **Water, Underwater & Multi-Liquid Visual Overhaul** | Added rain puddles & pixel-art ripples, underwater projected Voronoi caustics, depth absorption fog & 3D god rays, batched 3D hollow-prism fluid splashes, schooling ambient fish, animated lava/tar/acid surface bubbles, embers, shooting stars, and opaque-fluid culling fixes across all engine liquids. |
| **17** | **26-Biome Visual Overhaul & Environmental Refactor** | Unified biomes into a flat 26-biome architecture (`docs/biomes_design.md`), cleaned up geology/soils, rebuilt 4-size trees with bird/bee nests & anthills, flooded swamps with sludge bogs, shaped geothermal hills, added all-liquid waterlogging, and fixed canopy mob spawning. |
| **18** | **Dark Fantasy UI Overhaul, Living 3D Portrait & Screen Visuals** | Built modular `DarkFantasyUiKit` with `alkhemikal.ttf`, torn-edge banners, crimson ribbons, 5-piece tab underlines, unified `SCENE_WORLD_V1` Menu Diorama, living 30 Hz 3D HUD portrait, procedural facial expressions & injuries, and hybrid pixel-art screen visuals with wet-lens refraction shader across all 11 liquids. |
| **19** | **Equipment, Armor, Farming & Consumables** | Added `Leather`/`Silver` armor sets, `Silver Sword`, `11` Cloaks, 3D Quiver, sculpted textured Necklaces & Rings across all 3 rigs, helmet hair suppression, real `EquipmentStats`, `Copper < Iron < Silver` progression, multi-line stat tooltips, full Survival durability with bars/breakage toasts, Mana food buffs, variable consume times, and raw-food poisoning. |
| **20** | **Audio Overhaul, Gameplay Polish, Bone Meal & v0.3 Release Wrap-Up** | Unified `assets/sounds/materials/` acoustics with underwater muffling & Survival hit cues, added live audio output-device switching, replaced collapsible Journal cards with unified 7-tab hover tooltips, fixed Inventory character name sync & 3D armor inner seams, implemented the compact expanded Bone Meal system with pixel-art sparkles & 3 distinct SFX categories, and closed the v0.3 milestone. |

---

## Milestone Transition: Version 0.3 → Version 0.4

> [!NOTE]
> **Version 0.3 Complete — Advancing to Version 0.4**  
> With all 20 phases of Version 0.3 completed, the project advances to **Version 0.4**, focusing on the Adventure World gameplay loop, massive subterranean caverns, crafting/containers, interactive tools/magic, worldbuilding lore, quests, multi-world saves, and hybrid PBR materials.

---

## Version 0.4: Adventure World, Massive Caverns, Crafting & Deep Polish

### Phase Directory

| Phase | Milestone Title | Status | Focus / Key Deliverables |
| :---: | :--- | :---: | :--- |
| **01** | **[Inventory & Creative Catalog Visual Rework](#phase-1-inventory--creative-catalog-visual-rework-in-progress)** | **In Progress** | Dedicated Dark Fantasy visual pass on 9×4 storage, pocket crafting layout, equipment silhouettes, and creative catalog (`src/menu/inventory/`) |
| **02** | **[Menu Tabs Visual Redesign & UX Polish](#phase-2-menu-tabs-visual-redesign--ux-polish-in-progress)** | **In Progress** | Centered top menu bar, horizontally collapsible Skills attributes sidebar, and upcoming visual polish across remaining menu tabs |
| **03** | **[XP Progression & Functional Skill Trees](#phase-3-xp-progression--functional-skill-trees-completed)** | **Completed** | XP/leveling awarding `+1` Skill Point per level, per-character persistence, **52** active 3-rank passive skills + Respec, and **8** future-system skills gated as unavailable |
| **04** | **[Structure Worldgen, Biome Spawning & Fixed Adventure POIs](#phase-4-structure-worldgen-biome-spawning--fixed-adventure-pois-planned)** | **Planned** | Biome-driven scatter spawning for small/medium `.dprefab` structures plus explicit `prefab_id` anchors in `POI_ANCHORS` for handcrafted landmarks |
| **05** | **[Massive Subterranean Caverns & Underground Biomes](#phase-5-massive-subterranean-caverns--underground-biomes-planned)** | **Planned** | Colossal 30–70 block tall subterranean hollows across `Y = -254..+16` (with themed chambers) with themed underground biomes, cave entrances, aquifers, lighting, and geodes *(moved from v0.3 Phase 11)* |
| **06** | **[Crafting, Workbenches & Placeable Containers](#phase-6-crafting-workbenches--placeable-containers-planned)** | **Planned** | Functional 3×3 Pocket Crafting, crafting stations (Workbench, Campfire Cooking, Kiln/Furnace, Anvil), and placeable Chests/Containers *(moved from v0.3 Phase 18)* |
| **07** | **[Interactive Tools, Throwables, Archery & Magic Foundations](#phase-7-interactive-tools-throwables-archery--magic-foundations-planned)** | **Planned** | Bombs/explosives, painting/shaping tools, fishing rod & canteen refills, bow/arrow/quiver ammo, wand/staff/rune Mana spells, and coin economy |
| **08** | **[Lore, Worldbuilding & Regional Identity](#phase-8-lore-worldbuilding--regional-identity-planned)** | **Planned** | Official names, history, landmarks, trade routes, and faction territories across continents and regions in EN/PT-BR localization ([lore_design.md](lore_design.md)) |
| **09** | **[Quests, Objectives & Narrative Tracking](#phase-9-quests-objectives--narrative-tracking-planned)** | **Planned** | Functional quest state machine, objective tracking, exploration/gathering/combat triggers, and rewards integrated with the Adventure World ([quests_design.md](quests_design.md)) |
| **10** | **[Multi-World Save-Slot Manager](#phase-10-multi-world-save-slot-manager-completed)** | **Completed** | Campaign save slots (`saves/<slot_id>/` with `meta.json`, `world_state.json`, binary `chunks.bin`), 3 rotating auto-saves + 9 manual saves, per-world inventory/vitals/time-flow, Main Menu `Continue`/`Load Save`, Pause `Save World`/`Load Save` *(moved from v0.3 Phase 20)* |
| **11** | **[Hybrid PBR Materials (`_n`/`_s` Sidecar Maps & Material Presets)](#phase-11-hybrid-pbr-materials-_n_s-sidecar-maps--material-presets-completed)** | **Completed** | Shader-level roughness/metallic presets in `voxel_opaque.wesl` (default `Rich`, 100% block coverage) plus optional LabPBR `_n`/`_s` sidecar support *(moved from v0.3 Phase 20)* |
| **12** | **[Interactive World Blocks (Doors, Beds, Bedrolls & Campfire Rest)](#phase-12-interactive-world-blocks-doors-beds-bedrolls--campfire-rest-planned)** | **Planned** | Functional doors, beds, bedrolls, campfire rest to skip night & restore vitals, and personal respawn points |
| **13** | **[Wildlife, Mobs & Enemy Mechanics Overhaul](#phase-13-wildlife-mobs--enemy-mechanics-overhaul-in-progress)** | **In Progress** | Dynamic day/night wildlife routines, predator/prey behavior, campfire deterrence, redesigned enemy mechanics, and entity UI polish |
| **14** | **[3D Held Items & Equipment Rendering](#phase-14-3d-held-items--equipment-rendering-planned)** | **Planned** | Dedicated 3D first/third-person held models for tools, weapons, swords, shields, bows, and magic implements |
| **15** | **[Character Animations & Locomotion Overhaul](#phase-15-character-animations--locomotion-overhaul-completed)** | **Completed** | 2-segment telescoping limb rig, articulated armor/gauntlets/boots/rings, weighty per-tool swings, eating/drinking & torch poses, 1P full-body eye offset, upright Creative flight with displacement yaw turning, and `1.5 m` min 3P camera |
| **16** | **[Combat Polish, Rebalancing & Interactive Loot Drops](#phase-16-combat-polish-rebalancing--interactive-loot-drops-planned)** | **Planned** | Shield blocking, dodge roll with i-frames, floating damage/crit numbers, hit-stop, combat/mob rebalancing, and lootable pots/barrels/crates |
| **17** | **[Atmospheric Visuals, Reflections & Screen-Space Shaders](#phase-17-atmospheric-visuals-reflections--screen-space-shaders-completed)** | **Completed** | Sky bounce, 3D contact micro-AO, connected stained/tinted glass refraction & rain, light shafts, volumetric fog/mist, all-liquid Kelvin V-wakes, half-submerged lens view, 16×16 pixelated waves, procedural 3D splashes, altitude-aware clouds, footprints, and player arm shadows |

---

### Phase 1: Inventory & Creative Catalog Visual Rework (In Progress)

- [x] **Initial Scale & Border Cleanup**:
  - Increased default inventory scale (`inventory_scale_factor`) and removed legacy rounded borders.
- [ ] **Full Dark Fantasy Visual Pass (`src/menu/inventory/`)**:
  - Rework the 9×4 storage grid, pocket crafting layout, equipment slot silhouettes, and creative catalog panel to match the rest of the Dark Fantasy UI.

---

### Phase 2: Menu Tabs Visual Redesign & UX Polish (In Progress)

- [x] **Centered Top Menu Bar (`src/menu/menu_bar.rs`)**:
  - Removed the right-side Level and Clock status badges from the shared top bar, centered the `[Q] ... [E]` navigation strip across the screen, and kept `[ESC]` pinned to the right edge.
- [x] **Zero-Reflow Collapsible Skills Attributes Sidebar (`src/menu/skills/`)**:
  - Converted the left Character/Attributes/Racial Traits column into a stationary compact left strip (`Race Icon` + `Lv. X` + subtle borderless chevron) with an absolute overlay sliding drawer that never re-layouts the skill tree grid, using deterministic cursor bounds for smooth hover/click pinning.
- [x] **Unified `UiIcon` Pixel Icon Library & Split Light Input Atlases (`src/menu/theme.rs`, `src/core/input_prompts.rs`, `assets/textures/interfaces/icons/ui/`)**:
  - Replaced legacy ASCII/Unicode arrows (`>`, `<`, `v`, `‹`, `›`, `x`) and `icon_diamond_bullet.png` with **57** genuine HackerNoon Pixel Icon Library (Solid, CC BY 4.0) glyphs rasterized as `48×48` pure-white bitmaps with linear filtering (`UiIcon`, `spawn_ui_icon`), including 27 expanded icons for UI actions, media, audio, and social links.
  - Split the legacy dual-theme `inputs_tilemap.png` into two Light-only `48×48` zero-padding sheets (`inputs_kbm.png` `816×432` and `inputs_xbox.png` `432×240`) with linear filtering, matching `UiIcon` scale and brightness across all menus, plus a dedicated `MouseScroll` wheel prompt for Zoom hints.
- [x] **Unified Movable-Caret Text Input & Global Input Lock (`src/menu/text_input.rs`)**:
  - Upgraded shared text editing with a movable `|` caret (`ArrowLeft`/`ArrowRight`/`Home`/`End`/`Backspace`/`Delete`), instant placeholder hiding on focus, UTF-8 safety, and global menu hotkey suppression while typing across Pause Save Name, Journal Search, Creative Search, Character Creator Name, and World Map Waypoint Rename.
- [x] **Per-World `Time Flow` & Display World Distant LODs (`src/menu/pause.rs`, `src/meshing/lod/terrain.rs`, `src/world/modifications.rs`)**:
  - Moved `Time Flow` from `Settings → World` into `Pause → World & Session` with independent per-world persistence (`meta.json` for Campaign, immediate `local_config.json` flush for Display World, always running on Biome Lab start).
  - Enabled bounded Display World distant LODs (`sample_display_world_top_surface`) and added player-built/broken block RLE rendering in distant terrain LODs across all worlds.
- [x] **Subtle Weathered Stone Top Bar & Left Sidebars (`src/menu/theme.rs`, `src/menu/menu_bar.rs`, `assets/textures/interfaces/containers/`)**:
  - Rebuilt `stone_menubar_tile.png` (`864×80`), `stone_sidebar_tile.png` (`312×416`), and `stone_sidebar_edge_right.png` (`20×416`) directly from the smooth weathered stone texture and palette (`#636363` / `#5e5e5e` / `#595959` / `#525252` / `#191919`) of the reference UI, removing all heavy brick seams and oval blotches.
  - Applied fixed, non-collapsible stone sidebars to `Journal` and `Quests` (with vertically centered contents) and collapsible overlay stone sidebars to `Skills` and `World Map`, while preserving the black torn-cloth banner on `System` / Pause / Main Menu.
- [x] **Journal Floating Left Column, Clean Hub & Integrated Sidebar Detail Navigation (`src/menu/journal/`)**:
  - Placed the vertically centered Almanac banner, candlelit Statistics ledger card, dark Compendium summary, and integrated detail back/category/sub-tab navigation (icon-only crimson back arrow + unified `All` tab first across all 4 categories) inside the fixed `310px` carved stone left sidebar beside 4 Valor Mortis-inspired scalloped gothic cards (*Bestiary*, *Locations*, *Blocks*, *Items*) without the redundant `"COMPENDIUM"` header.
- [x] **Quests Screen Visual Rework (`src/menu/quests.rs`)**:
  - Moved the quest list into a fixed `310px` carved stone left sidebar with bright silver typography and borderless crimson hover ribbons, with the 3-column story/objectives/rewards + stacked parchment voxel woodcut card centered vertically beside it.
- [x] **Opaque Interactive 5-Branch Constellation Skill Tree (`src/menu/skills/`)**:
  - Replaced the flat tab grid with an opaque obsidian full-canvas constellation map displaying all 30 subrace skills across 5 radial branches (*Racial*, *Combat*, *Gathering*, *Crafting*, *Exploration*), connected by rotated edge lines, LMB-drag pan, scroll/`+/-`/Space zoom & reset, floating cursor-following hover tooltip (`SkillTooltipBox`, matching `Journal`), and a collapsible carved stone left Attributes/Traits sidebar.
- [x] **World Map Left Collapsible Carved Stone Sidebar & Unified Canvas Controls Bar (`src/map/world_map/`, `src/menu/theme.rs`)**:
  - Moved the World Map sidebar to the left using the same zero-reflow carved stone collapsible overlay strip/drawer as `Skills`, upgraded edit/delete buttons to `UiIcon::Edit`/`Trash`, and guarded map pan/zoom/right-click inputs against hovering the sidebar or controls bar.
  - Added a single shared `spawn_canvas_controls_bar` combining Kenney input prompt hints (LMB Move, optional RMB Actions, Middle/Scroll Zoom, Space Center, Close) with interactive `-` / `%` / `+` / Reset buttons across both `Skills` and `World Map`.
- [x] **Consistent Background Dimming Across Tabs**:
  - Removed opaque `DRAWER_COL2_BG` overlays from `Journal` and `Quests` so Background Dimming & Blur settings behave identically across transparent menus, while `Skills` and `World Map` use matching opaque dark obsidian canvases.
- [ ] **Remaining Dark Fantasy UI Kit Pass**:
  - Refine shared Dark Fantasy containers/frames across the remaining menu tabs (`World Map`, `System`, and `Skills` grid).
- [ ] **Per-Biome × Time-of-Day Painterly Almanac Backdrops**:
  - Future polish: replace the 4 generic time/weather Almanac banners with gouache-styled screenshots of each biome across time-of-day and weather states.

---

### Phase 3: XP Progression & Functional Skill Trees (Completed)

- [x] **Core XP & Leveling Engine (`src/player/hud/mod.rs`, `src/menu/journal/mod.rs`, `src/entities/combat.rs`)**:
  - Extended `PlayerExperience` with `skill_points`, `total_xp`, linear leveling curve (`100 + (level - 1) * 50`), and `GrantXpEvent` observer honoring racial `xp_gain_multiplier`.
  - Wired XP gains for harvesting mature/wild crops, mining ores/crystals, killing mobs (hostile > neutral > passive), discovering new biomes, and first-time Journal discoveries, with throttled `XpOrb` audio, `LevelUp` audio/toast, and `+1` Skill Point per level.
  - Synced live Level, XP progress bar, and Skill Points across the Hotbar and Skills screen, resetting cleanly on world reload.
- [x] **Per-Character Persistent Progression & Journal Sync (`src/player/appearance.rs`, `src/menu/journal/`)**:
  - Persisted `PlayerExperience` (`level`, `xp`, `skill_points`, `total_xp`, `skill_ranks`), Journal discoveries, and lifetime stats per character in `characters.json`, displaying live character levels on Main Menu roster cards and a `This World` / `Character Total` toggle in Journal Statistics.
  - Fixed session teardown XP wipe that previously reset character level on world reload.
- [x] **Functional Skill Point Spending & 52 Active Passive Skills (`src/player/skills.rs`, `src/menu/skills/`)**:
  - Added pre-aggregated `ActiveSkillBonuses` (zero per-frame recalculation), `skill_ranks` persisted per character in `characters.json`, prerequisite validation across `RACIAL_EDGES`/`STANDARD_EDGES`, live constellation node/edge lighting, dynamic tooltip status footer, effective stat display in the Attributes drawer, and a **Reset Skills (Respec)** button.
  - Wired all **52 currently available 3-rank passive skills** into vitals, movement, jumping, fall/hazard/fire damage, climate resistance, cave vision, mining speed/reach, bonus gathering drops, durability wear savings, melee/crit/stealth/executioner combat, knockback resistance, food/drink buff duration & restore, XP gain, and map reveal radius (`pathfinder`).
- [ ] **8 Gated Future-System Skills *(revisit as target phases land)***:
  - `ore_sense` — **Phase 5** (Massive Subterranean Caverns)
  - `neat_joinery`, `stonecutter`, `smelter`, `masterwork` — **Phase 6** (Crafting, Workbenches & Containers)
  - `eagle_eye`, `ancestral_bow` — **Phase 7** (Interactive Tools, Archery & Magic)
  - `cartographer` — **Phase 8** (Lore, Worldbuilding & Landmarks)

---

### Phase 4: Structure Worldgen, Biome Spawning & Fixed Adventure POIs (Planned)

- [ ] **Deterministic Biome Structure Scatter**:
  - Wire `category = "structure"` `.dprefab` assets (`camps`, `ruins`, small `towers`, `supply_cache`) into chunk feature generation with slope/clearance checks and biome filtering.
- [ ] **Handcrafted Fixed POI Anchors (`src/generation/adventure/world_def.rs`)**:
  - Extend `PoiAnchorDef` with explicit `prefab_id` and `rotation` fields so large or story-critical structures (e.g., taverns, chapels, keeps, towers) spawn deterministically on curated map coordinates.
- [ ] **Additional Structure Imports**:
  - Import selected Categoria B/C structures (e.g., `tavern`, `farmstead`, `dark_forest_settlement`, `chapel`) as curated Adventure World POIs.

---

### Phase 5: Massive Subterranean Caverns & Underground Biomes (Planned)

> [!NOTE]
> Moved from Version 0.3 Phase 11. The subterranean layer (`Y = -254..+16`, ~270 blocks deep) is currently 100% solid geological strata and ores, ready for a clean ground-up cavern architecture.

- [ ] **Colossal Open-Vault Cavern Generation**:
  - Design massive 30–70 block tall interconnected underground caverns with monumental layered chambers, featuring deliberate surface entrances, subterranean aquifers, and strict stability protection against draining rivers or oceans.
- [ ] **Themed Subterranean Biomes & Flora**:
  - Add 3–4 cohesive underground biomes (*Lush Hollow* with mossy ceilings/hanging vines/giant mushrooms, *Crystal Vault* with amethyst/quartz clusters, *Volcanic Caldera* with basalt/speleothems/lava basins, and *Glacial Cavern* under polar regions) integrated with Journal Compendium, lighting, and spatial ambience.
- [ ] **Rebalanced Ore Veins, Geodes & Culling**:
  - Tie depth-based ore veins, hollow crystal geodes, and speleothems to the new cavern architecture while maintaining fast subterranean occlusion culling.

---

### Phase 6: Crafting, Workbenches & Placeable Containers (Planned)

- [ ] **Functional Pocket Crafting & Recipe Engine** *(moved from v0.3 Phase 18)*:
  - Power the 3×3 **Pocket Crafting** panel (`Craft`, `x10`, `All`) with live ingredient checks, stack consumption, output placement, and unlockable recipe tiers.
- [ ] **Crafting Stations & Placeable Containers**:
  - Introduce interactive stations (Workbench, Campfire Cooking, Kiln/Furnace, Anvil) and placeable **Chests / Storage Containers** with dual-pane container UI activating **Deposit All** and **Take All**.

---

### Phase 7: Interactive Tools, Throwables, Archery & Magic Foundations (Planned)

- [ ] **Throwables & Explosives**:
  - Implement projectile throwing, fuse timing, explosion blast radius, terrain/entity damage, and audio feedback for `ToolThrowableBomb` and `ToolThrowableExplosives` (reusing `assets/sounds/vitals/ringing_short.ogg`).
- [ ] **Utility, Building & Painting Tools**:
  - Wire gameplay mechanics for `ToolPaintBrush*`, Copper/Iron `Wrench`, `Chisel`, `Saw`, and `ToolPouch`.
- [ ] **Fishing & Container Water Refills**:
  - Implement casting/reeling fishing loop for `ToolWoodenFishingRod` and allow refilling `FoodDrinkWaterCanteenEmpty` and `CraftGlassBottle` at fresh water sources.
- [ ] **Archery, Magic & Economy Foundations**:
  - Add projectile/quiver ammo consumption for `Bow`/`Arrow`/`Quiver`, Mana-consuming spellcasting for `Wand`/`Staff`/`Rune`, and trading/currency loops using `LootCoin*`.

---

### Phase 8: Lore, Worldbuilding & Regional Identity (Planned)

> Skeleton document ready at [lore_design.md](lore_design.md).

- [ ] **Official World Naming & Geography Lore**:
  - Replace generic placeholder names (Western/Central/Eastern Continents, Southern/Volcano Archipelagos, 12 Official Regions) with official lore names, history, and flavor descriptions across `assets/lang/en_us.json`, `assets/lang/pt_br.json`, World Map tooltips, Discovery Banners, and the Journal.
- [ ] **Landmarks, Ruins & Cultural Identity**:
  - Define named points of interest (POIs), ancient ruins, trade routes, faction territories, and regional storytelling hooks tied directly to the Adventure Mode continents and regions (and reactivate `cartographer` skill).

---

### Phase 9: Quests, Objectives & Narrative Tracking (Planned)

> Skeleton document ready at [quests_design.md](quests_design.md).

- [ ] **Quest State Machine & Tracking**:
  - Functional quest state machine, objective tracking, exploration/gathering/combat triggers, and rewards integrated with the Adventure World (building on Phase 3 XP/skill progression).

---

### Phase 10: Multi-World Save-Slot Manager (Completed)

- [x] **Campaign Save-Slot Backend (`src/world/saves.rs`, `src/world/modifications.rs`, `.gitignore`)**:
  - Implemented `saves/<slot_id>/` storage (gitignored) with `meta.json`, `world_state.json` (per-world inventory, hotbar, equipment, vitals, and waypoints), and compact binary chunk delta `chunks.bin` (`VGECHUNK` v1).
  - Supports **3 rotating auto-save slots** (`autosave_1..3` driven by Settings `auto_save_minutes`) and up to **9 manual saves** (`MAX_MANUAL_SAVES = 9`, 12 total), with visual-only `Host` character metadata and any character allowed to enter any save.
  - Keeps `assets/worlds/display_world.dworld` isolated from Campaign saves and prevents untouched `.dprefab` files from being falsely rewritten on Display World save via semantic comparison.
- [x] **Main Menu & Pause Menu Save/Load Drawers (`src/menu/main_menu/`, `src/menu/pause.rs`)**:
  - Main Menu `Continue` loads the newest campaign save; `Load Save` opens a `540px` cascading save-slot drawer with `[AUTO]` badges, Day/Time, `Host`, timestamp, hover feedback (`ThemedButton`), and delete actions.
  - Pause `Save World` opens the Campaign `SaveWorldPanel` (movable-caret name input, 2-click `Overwrite` confirm, `Delete`), keeps direct save in Display World & Diorama Edit mode, and renders disabled in Biome Lab.
  - Pause `Load Save` works from all gameplay world modes and is disabled inside Diorama Edit mode.

---

### Phase 11: Hybrid PBR Materials (`_n`/`_s` Sidecar Maps & Material Presets) (Completed)

- [x] **Per-Layer Hybrid PBR LUT & Optional `_n`/`_s` Sidecar Pipeline (`src/meshing/textures.rs`, `src/meshing/pipeline/`)**:
  - Added `classify_pbr_preset` and `build_voxel_texture_array_with_pbr` generating a `2048×2` linear `pbr_material_lut` (`row 0`: `[roughness, metallic, bump_strength, sheen_flag]`, `row 1`: optional 1-based sidecar indices) plus linear `pbr_normal_array` and `pbr_spec_array` (`>= 2` layers guaranteed for cross-backend compatibility).
  - Automatically loads optional `_n` (tangent normal + cavity AO) and `_s` (smoothness / F0 / metalness / emissive) sidecar maps from `assets/textures/blocks/` when present, falling back seamlessly to per-material presets.
- [x] **Distance-Faded Micro-Relief Normals, Crevice Micro-AO & Specular Sheen (`assets/shaders/voxel_opaque.wesl`)**:
  - Applied per-texel roughness/metallic modulation so bright mineral, gem, crystal, and metal texels glint sharper while dark matrix/mortar stays matte, leaving foliage, leaves, and cross-meshes fully matte.
  - Added a close/medium-range (`26m..46m` smooth fade) 3-tap texel-snapped micro-relief normal perturbation and crevice micro-AO pass for bricks, cobble, carved stone, rock, wood, ores, and crystals, plus subtle analytical sky/sun grazing gloss reflections tinted by metallic albedo.
- [x] **Live Settings Control (`src/core/config.rs`, `src/menu/settings/`)**:
  - Added persistent `HybridPbrMode` (`Off`, `Subtle`, `Standard`, `Rich`, default `Rich`) in `Settings -> Shaders` right below `Coated Textures`, updating both chunk and distant LOD materials live via `sync_voxel_shader_settings`.
  - Expanded `classify_pbr_preset` to cover 100% of gameplay blocks (including `liquid_frost_*`, `crops_*`, glass/lamps, pearls, snow, terracotta, plaster, mushrooms, and fibers). Bundled starter `_n`/`_s` PNGs were removed after visual testing while keeping full engine sidecar support intact.

---

### Phase 12: Interactive World Blocks (Doors, Beds, Bedrolls & Campfire Rest) (Planned)

- [ ] **Doors & Hinged/Interactive Furniture**:
  - Add openable/closable wooden doors, trapdoors, gates, and interactive world props with proper collision toggling and material SFX.
- [ ] **Beds, Bedrolls & Campfire Rest**:
  - Interact with beds, bedrolls, or campfires to fade through the night until dawn, restore Health/Stamina/Comfort, and bind a personal respawn point.

---

### Phase 13: Wildlife, Mobs & Enemy Mechanics Overhaul (In Progress)

- [x] **Custom-UV Wildlife Architecture, Models & Live 3D Portraits (`src/entities/rig/model.rs`, `src/entities/skin/portrait.rs`)**:
  - Replaced procedural wildlife cubes with **63** custom-UV hierarchical JSON species (`assets/models/entities/*.json`, **123** models total including **57** baby variants and **3** hostile rigs — every non-insect species has a baby form) and `BoneDef.scale` inheritance for clean baby proportions without UV distortion.
  - Added software-rendered `64×64` Nearest 3D isometric portraits for Target HUD and Journal Bestiary, plus **203** species-prefixed textures in `assets/textures/entities/` (including glowing eyes on Giant Spiders, fixed Camel head UVs, tuned Gorilla/Polar Bear/Ant/Scorpion/Whale/Orca/Shark scales, and ground clearance for Crocodile/Frog) and an adult + baby Display World paddock (`x=-72..-10, z=72..120`).
- [x] **Custom-UV Hostile Enemy Rig Overhaul & Wave 1 Undead/Slimes (`enemy_*.json`)**:
  - Migrated all **9** core hostile subraces (`Orc`, `Goblin`, `Troll`) onto articulated JSON rigs with **27** hand-shaded pixel-art UV PNGs, `BoneRole::LeftArm`/`RightArm` melee animations, exact OBB hitboxes, and live 3D portraits.
  - Added **9** new weapon-free hostile enemies (**18** total / **90** entities overall, **130** JSON models, **230** PNGs): **3** distinct Skeleton silhouettes (`SkeletonSoldier`, `SkeletonStalker`, `SkeletonBrute` — each with crypt/mossy/charred variants), **3** glossy opaque Slimes matching existing blocks & drops (`SlimeGreen`, `SlimeBlue`, `SlimeRed` with squash-and-stretch hop animation), blocky hunched `Ghoul`, hovering void-hooded `Wraith`, and hovering translucent `Banshee` (`AlphaMode::Blend`, flowing 3D hair), all with dedicated `.ogg` audio and Display World showcase placement (`z = 102.5`).
- [x] **OBB Hitboxes, Combat Targeting, Creative Summoning Miniatures & Creature Audio (`src/entities/combat.rs`, `src/gameplay/interaction/`, `src/audio/entity_audio.rs`)**:
  - Added model-derived yaw-rotated OBB hitboxes with foot-safe voxel LOS checks (`has_voxel_los`) and exact block hit distances (`VoxelTarget::hit_distance`), preventing breaking blocks through mobs (Creative & Survival), preventing accidental bucket dumps while milking, and keeping the dynamic crosshair visible while targeting mobs.
  - Added **90** inventory-only `Voxel::Spawn*` summoning miniature items (`1007..=1096`, `MAX_VOXEL_TYPES = 2048`) displaying live 3D mob portraits (`Right-Click` spawns adult with randomized texture variant via `SpawnMobItemEvent.variant: Option<u8>`, `Shift + Right-Click` spawns baby, Creative `Middle-Click` picks mob miniature).
  - Integrated **502** unique `.ogg` sound assets across **61** creature folders in `assets/sounds/entities/` (covering wildlife + dedicated `EnemyIdle`/`EnemyHurt`/`EnemyDeath`/`EnemyAttack` audio for Orcs, Goblins, Trolls, Skeletons, Slimes, Ghouls, Wraiths, and Banshees), and removed the overlapping player attack grunt on mob hits.
  - Fixed Display World mob respawn on Restart World / Return to Menu via `teardown_world_session` reset.
- [ ] **Dynamic Wildlife Routines, Spawning & Drops Rebalance**:
  - Add day/night animal schedules, predator/prey interactions (e.g., wolves hunting passive wildlife), campfire/torch deterrence against nocturnal hostiles, and a full biome spawn & drop table overhaul (plus expanding terrestrial mammals and insects).
- [ ] **Enemy Mechanics, Future Dark-Fantasy Creature Backlog & Entity UI Redesign**:
  - Rework hostile AI patterns with clearer telegraphed attacks, faction behaviors, and in-game weapon equipping for humanoid/undead rigs; expand into the approved backlog documented in [lore_design.md](lore_design.md) §5.5 (Elemental Golems, Monstrous Vampires, Werewolves, Sirens, Harpies, Gargoyles, Mimics, Imps, Abyssal Demons, Wyverns, Cyclops, Leshen, Bone Lich, Elder Dragons); and upgrade entity/target HUD widgets.

---

### Phase 14: 3D Held Items & Equipment Rendering (Planned)

- [ ] **Dedicated 3D Tool, Weapon & Shield Meshes**:
  - Replace flat extruded held sprites where appropriate with bespoke 3D models for pickaxes, axes, swords, shields, hammers, bows, wands, and staffs across first-person and third-person views.

---

### Phase 15: Character Animations & Locomotion Overhaul (Completed)

- [x] **2-Segment Articulated Limb Rig & Joint Overlap (`src/player/model/mod.rs`, `setup.rs`, `animation.rs`)**:
  - Split arms and legs into upper/lower segments (`LeftForearm`, `RightForearm`, `LeftShin`, `RightShin`) with telescoping inset knee/elbow joint plugs so limbs bend cleanly without gaps, attaching held items to forearms.
- [x] **Articulated 3D Equipment & Armor Sync (`src/player/model/equipment.rs`)**:
  - Split world-player gauntlets, leggings (thigh + knee-overlapping shin), boots (shin), and rings across the 2-segment rig while keeping Inventory/Portrait preview rigs single-piece.
- [x] **Biomechanical Locomotion, Tool Actions & Camera Polish (`src/player/model/animation.rs`, `src/core/config.rs`, `src/player/movement.rs`)**:
  - Added smooth blend weights (`move_blend`, `sprint_blend`, `air_blend`, `crouch_blend`), landing impact springs, inertial camera sway, matched walk/sprint stride cadence with knee recovery bend, and removed excessive torso roll.
  - Added slower, weighty per-tool action animations (`Sword`, `Pickaxe`, `Axe`, `Shovel`, `BareHand`, `Torch`, `Food`, `Generic`) with 3-step combo swings, elbow articulation, raised torch posture, and eating/drinking raised to the mouth.
  - Fixed Creative flight turning using true displacement velocity (`disp_vel`), prevented Creative flight from triggering swimming poses underwater, and kept Creative flight **upright with relaxed arms** (no horizontal "Superman" pose).
  - Added first-person full-body eye offset so looking down frames the chest/arms naturally, and lowered minimum third-person camera distance from `2.5 m` to `1.5 m`.

---

### Cross-Phase Maintenance & Visual Polish (Completed alongside Phase 15)

- [x] **Experimental Painterly Mode Toggle (`src/environment/painterly.rs`, `assets/shaders/painterly_post.wesl`, `sky_dome.wesl`, `voxel_transparent.wesl`)**:
  - Added an optional `Off` / `On` experimental Painterly mode in `Settings → Shaders` (default `Off`, keeping the normal visual pipeline untouched) using a 4-pass depth-aware anisotropic Kuwahara scheduled before bloom (stable Pause/Inventory DoF), paired with painterly sky wash and gouache water.
- [x] **Normal-Mode Water, Shoreline Foam, Waterfalls & Night Fog (`assets/shaders/voxel_transparent.wesl`, `src/meshing/greedy/mod.rs`, `src/environment/particles/world_particles/simulation.rs`, `src/audio/ambience.rs`)**:
  - Replaced plastic-looking water with pixel-snapped 16×16 wave normals, Beer-Lambert depth absorption, Schlick Fresnel, stronger 16×16 texture visibility, and animated 2-layer pixel-art shoreline foam.
  - Removed white blotches/backface artifacts on vertical waterfalls, preserved exposed river/lake top faces beneath falling waterfall columns, added waterfall mist/spray/bubble particles, and added seamless looping `assets/sounds/liquids/waterfall_loop.wav` proximity audio.
  - Feathered `UV_FOG` / `UV_HORIZONTAL_FOG` radial alpha edges in `assets/textures/environments/weather_atlas.png` and tuned night ground-fog tint/opacity.
- [x] **Particle Isolation, Elemental Embers & Fish AI Fixes (`src/environment/particles/`, `src/menu/loading.rs`)**:
  - Fixed spinning/clumped ambient fish spawning and movement, added `.clear()` across all particle pools wired through `clear_all_particle_pools` on world teardown and `MenuState::Loading` to stop cross-world leakage, and added cached direct-`VoxelWorld` ember scanning so all 4 elemental fires emit colored embers.
- [x] **UV Proportions, Buckets, Target HUD, Debris & Icon Cleanup**:
  - Fixed 1:1 proportional UVs on stairs, corners, vertical slabs, and columns (`src/meshing/shapes/helpers.rs`), preserving full end-caps on vertical directional log/pillar columns.
  - Fixed placed bucket Pick Block, break drops, flat 2D Target HUD icons (also for hanging crops), and Target HUD state labels (`Lit`, `Closed`/`Open Book`); added `resolve_debris_voxel` so custom 3D blocks/buckets never spawn null-block debris.
  - Removed legacy `icon_check.png` in favor of `UiIcon::Check`, updated moved `textures/interfaces/icons/inventory/` paths in `src/menu/inventory/ui.rs`, and renamed `"Open Ant Hill"` display text to `"Ant Hill Nest"` / `"Ninho de Formigueiro"` (ID `nest_ant_hill_open` unchanged).
- [x] **Connected Sheets, `FlowerBed`, Display World Paddock, Rendering & Localization Polish**:
  - Added `BlockShape::ConnectedSheet` (`AquaAlgae`, `VegeMossClump`, `VegeArcticMossClump`, `VegeLichen`, 3D layered `VegeIvy` with random flowering, rooted `AquaPondweedMat`) with 2×2 auto-connections, floor tufts, Bone Meal activation, and geometric conformance on `Slab`/`Stair`/`Column` (including stair step risers).
  - Added `VegeArcticMossVines`, double-tall `VegeArcticMossSetae`, `VegeDesertBloom`, waterloggable 1..4 `AquaDeadAlgae`, and `BlockShape::FlowerBed` (`5` stackable 1..4 flowers: 3 floor + 2 wall sharing `flower_petal_stem.png`), bringing the registry to **1,007 entries** (`1,004` in `Voxel::ALL`, `59` `BlockShape` variants, `1,662 / 2,048` texture layers).
  - Fixed camera-relative dark shading cutoff on cross-meshes/crystals, wall-mounted `AquaAlgae` tinting, `SeaUrchin`/`SeaPickle`/`PalmSkirt` backface UV orientation, and neutral/vibrant `ColorGrading`; relocated the Display World mob paddock to a spacious `63×49` grass arena (`x=-72..-10, z=72..120`); and localized all remaining hardcoded English strings across Loading, Main Menu, Quit Modal, Character Creator, and Settings.

---

### Phase 16: Combat Polish, Rebalancing & Interactive Loot Drops (Planned)

- [ ] **Active Defense & Combat Feel**:
  - Add RMB shield/weapon blocking (full `iron_guard` synergy), dodge roll with i-frames (`second_wind` synergy), floating damage/critical numbers, subtle hit-stop, and camera impact impulses.
- [ ] **Balance Pass & Lootable Containers**:
  - Rebalance weapon tiers, mob HP/damage, XP curves, and drop tables; make breaking decorative pots, barrels, and crates in `.dprefab` structures yield coins, seeds, food, and gems.

---

### Phase 17: Atmospheric Visuals, Reflections & Screen-Space Shaders (Completed)

- [x] **3-Term Analytical Voxel GI (`assets/shaders/voxel_opaque.wesl`)**:
  - Combines live sky/horizon hemisphere bounce on shadowed sides, warm earth bounce beneath overhangs/canopies/eaves, and golden-hour sun-wrap glow along vertical faces.
- [x] **3D Contact Micro-AO (`src/meshing/shapes/mod.rs`)**:
  - Darkens the bottom `0.24 m` of grounded decorative/3D prop shapes resting on solid opaque blocks.
- [x] **Connected Glass Family (11 Variants), Multi-Step Centroid-Sorted Pass & Rain on Glass (`src/meshing/`, `assets/shaders/voxel_transparent.wesl`)**:
  - Split chunk glass into centroid-anchored `glass` (clear) and `glass_colored` (10 stained/tinted) `AlphaMode::Blend` meshes rendered with `ScreenSpaceTransmission { steps: 4, quality: Low }` so panes refract cleanly behind one another across all 11 glass blocks (`Clear`, darker ~90%-blocking `Tinted`, `White`, `Black`, and 7 stained colors).
  - Fixed ghost glass persistence across reloads/restarts (`ChunkMeshRegistry::clear` and `LodMeshRegistry::clear` now despawn both glass render parts, `async_mesher` & `culling` track both, and LOD player-placed glass preserves its true glass surface type).
  - Features foreground-depth-guarded voxel-snapped glass refraction, optical color/tinted filtering, procedural cloud blend behind open sky pixels, Fresnel sky/sun reflection, and 16×16 falling raindrop streaks & ripples during active rain.
- [x] **Sunlit Clouds & Clouds in Reflections (`assets/shaders/clouds.wesl`, `src/environment/clouds/`, `assets/shaders/voxel_transparent.wesl`)**:
  - Upgraded clouds to a lightweight custom `CloudMaterial` with directional sunlit/cool-shadow faces, forward Mie silver-lining rim glow, and golden sunset underglow.
  - Projected drifting voxel-stylized clouds into `sample_water_sky_reflection` so water, ice, and glass mirror sunlit/sunset/storm clouds.
- [x] **Enhanced Golden-Hour Light Shafts (`src/environment/post_process.rs`, `assets/shaders/post_process.wesl`, `src/environment/atmosphere.rs`)**:
  - Tuned dynamic golden-hour exposure/threshold/radius, wider vertical mask, forward Mie scatter (`g = 0.72`), warm corona halo, and sunset distance-fog scattering glow.
- [x] **Volumetric Height Fog + Mie Sun-Inscattering (`assets/shaders/voxel_opaque.wesl`, `voxel_transparent.wesl`)**:
  - Low-elevation valley/lake haze that rises smoothly during dawn/dusk with warm Mie glow toward the sun while keeping mountain peaks crisp.
- [x] **Traced Ice Reflections & Frosted Glacial Refraction (`assets/shaders/voxel_transparent.wesl`)**:
  - Discards interior ice backfaces and adds coarser crystalline pixelated refraction, depth-based glacial frost absorption tint (so stacked ice looks solid and glowing), micro-faceted Fresnel sky/cloud/sparkle reflections, `DEPTH_PREPASS` SSR raymarch, and 3D Voxel GI internal glow.
- [x] **Interactive Water Ripples (`src/meshing/pipeline/shader_sync.rs`, `assets/shaders/voxel_transparent.wesl`)**:
  - 8-slot ring buffer stamps expanding pixel-art foam rings wherever the player swims or wades in water (ready to extend to future boats).
- [x] **Half Underwater View (`src/environment/post_process.rs`, `assets/shaders/post_process.wesl`)**:
  - Detects camera intersection with exact water surface height and renders a wave-curved aqua meniscus line with underwater tint/wobble strictly below the waterline.
- [x] **Pixel-Art Footprints (`src/meshing/pipeline/shader_sync.rs`, `assets/shaders/voxel_opaque.wesl`)**:
  - 12-slot alternating left/right ring buffer leaves softly fading 16×16 prints in `Snow`, `Sand*`, `Mud`, `LoamDirt`, `PathSandy`, and `PathSnowy`.
- [x] **Existing Foundation Effects (Verified & Preserved)**:
  - **Caustics** (Voronoi dual pixel-snapped web), **Ground Mist** (feathered night/dawn fog particles), and **Water SSR** (depth-prepass raymarch, now backed by real `view_transmission_texture`).
- [x] **Natural Bloom, Subtle Depth Blur, Vignette & Chromatic Aberration (`src/core/config.rs`, `src/player/mod.rs`, `src/menu/mod.rs`, `src/menu/settings/`)**:
  - Removed experimental 3D `VoxelGi`, `MotionBlur`, `AutoExposure`, and `SSAO` to restore stable lighting, eliminate sky/light flickering, and recover frame rate (`lighting.rs` restored to `LIGHT_RANGE = 16.0`, `MAX_TORCHES_PER_CHUNK = 16`, lava centroid light; `ScreenSpaceTransmission` tuned to `steps: 2`).
  - Kept energy-conserving `Bloom::NATURAL` (`BloomMode`: `Off / Subtle / Standard / Rich`, default `0.20`, threshold `1.05`).
  - Reorganized `Settings → Camera` with simplified **Depth Blur (DOF)** (`bool` On/Off toggle using a gentle `sensor_height: 0.075, f/1.6, max_coc: 6.5` lens that keeps active gameplay crisp and feathers only out-of-focus background), standalone **Vignette** (`Off / Low / Medium / High`), and standalone **Chromatic Aberration** (`Off / Subtle / High`), keeping `Settings → Shaders` compact and fitting cleanly on screen.
  - Preserved Connected Glass (`11` blocks, centroid-sorted `AlphaMode::Blend`), `FrostIce` frosted glacial refraction & SSR, strengthened grounded 3D contact micro-AO (`0.50..1.0` over `0.32 m`), and restored Menu Blur / Background Dimming handoff.
- [x] **Multi-Liquid Surface Overhaul, Procedural 3D Splashes, Altitude-Aware Clouds & Player Arm Shadows**:
  - Expanded 16×16 Kelvin V-wakes (`compute_fluid_wake`), optical lens-blur & refraction Half-Submerged View (`waterline_tint`), and 16×16 pixelated animated wave normals/reflections to all liquids.
  - Replaced legacy splash PNG atlases (27 obsolete textures removed) with a 1-draw-call procedural shader (`assets/shaders/fluid_splash.wesl`) featuring per-splash randomization, sky-matched translucency, and velocity-scaled physical impact energy.
  - Restored soft upward fade on 3D clouds from below with inverted soft-capped tops when viewed from above, and re-enabled player arm shadows in first- and third-person views.
