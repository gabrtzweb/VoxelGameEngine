# Voxel Game Engine Master Block & Item Catalog (Blocks Design)

This master document catalogs **all blocks and items currently implemented in the Voxel Engine**, synchronized directly with `src/world/block/voxel.rs` and `src/world/block/data.rs`.

> [!IMPORTANT]
> **Project Grand Total: 1,007 Registry Entries (3 Internal System Markers + 1,004 Active Gameplay Entries in `Voxel::ALL`)**  
> Backed by **1,329** block textures in `assets/textures/blocks/`, **395** item icons in `assets/textures/items/`, **119** connected-texture masks in `assets/textures/masks/`, **164** particle sprites in `assets/textures/particles/`, **4** 3D armor atlases in `assets/textures/entity/armor/`, and **11** 3D cloak textures in `assets/textures/entity/cloaks/`.

- **Unified Display Localization:** All 534 non-item block IDs (including `water_occupied`) are localized in both `assets/lang/en_us.json` and `assets/lang/pt_br.json` under clean unified names — multi-part, multi-stage, and toggleable variants share the same display name without technical suffixes (`Tip`, `Body`, `Stage`, `Plant`, `Attached`, `Supporting`, `(Off)`).
- **Selective Stochastic Variations:** Suffix variants (`1`, `2`, `3`) are dynamically sampled per-block by `src/meshing/textures.rs` whenever present.
- **Connected Texture Overlays:** Stored in `assets/textures/masks/` and composited without adding extra voxel IDs.

---

## Master Summary & Block Census

| Section | Domain | Entries | Share |
| :---: | :--- | :---: | :---: |
| **01** | **Technical & System Markers** (`systems`) | **3** | 0.4% |
| **02** | **Hydrosphere, Ice & Liquids** (`fluids`) | **15** | 2.0% |
| **03** | **Soils, Sands, Clays, Gravel & Snow** (`soils`) | **39** | 4.3% |
| **04** | **Geology, Rocks, Cobble, Pebbles, Rubble & Spikes** (`rocks`) | **48** | 5.3% |
| **05** | **Ores & Crystals** (`ores_crystals`) | **27** | 3.0% |
| **06** | **Oceans, Coral Reefs & Marine Flora** (`oceans`) | **76** | 7.5% |
| **07** | **Trees, Logs, Branches, Leaves & Timber** (`trees`) | **127** | 12.6% |
| **08** | **Mushrooms & Fungi** (`mushrooms`) | **11** | 1.1% |
| **09** | **Wild Flora, Vines, Grasses & Groundcover** (`vegetation`) | **56** | 5.6% |
| **09b** | **Flowers & Ornamental Blooms** (`flowers`) | **40** | 4.0% |
| **10** | **Agriculture: Wild & Cultivated Crops** (`crops`) | **102** | 10.1% |
| **11** | **Organics, Fossils, Slimes & Nests** (`organics`) | **31** | 3.1% |
| **12** | **Bricks, Building Materials, Lighting & Decorations** (`decorations`) | **78** | 7.7% |
| **13** | **Utilities, Crates, Elements, Prototypes & Prefab Tools** (`utilities`) | **34** | 3.4% |
| **14** | **Crafting Materials & Drops** (`materials`) | **112** | 11.1% |
| **15** | **Equipment, Armor, Cloaks, Rings & Necklaces** (`equipment`) | **57** | 5.7% |
| **16** | **Foods & Drinks** (`consumables`) | **69** | 6.9% |
| **17** | **Tools, Buckets, Books & Weapons** (`tools`) | **82** | 8.1% |
| **TOTAL** | **All `VOXEL_DATA` Entries (`0..=1006`)** | **1,007** | **100%** |

---

## 01. Technical & System Markers (`systems`) — 3 Entries

Internal non-placeable engine state markers excluded from `Voxel::ALL`.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `0` | `Air` | `air` | Air | *(Internal)* |
| `1` | `Occupied` | `occupied` | Occupied | *(Internal)* |
| `2` | `WaterOccupied` | `water_occupied` | Water | `liquid_water_still` |

---

## 02. Hydrosphere, Ice & Liquids (`fluids`) — 15 Entries

Cryogenic ice variants and dynamic physical liquids (32px 2×2 animated flow strips cropped 1:1 with steady-state waterfall simulation).

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `3` | `LiquidAcid` | `liquid_acid` | Acid | `liquid_acid_still` |
| `4` | `LiquidBlood` | `liquid_blood` | Blood | `liquid_blood_still` |
| `5` | `LiquidCoreMagma` | `liquid_core_magma` | Core Magma | `liquid_core_magma_still` |
| `6` | `LiquidLava` | `liquid_lava` | Lava | `liquid_lava_still` |
| `7` | `LiquidMilk` | `liquid_milk` | Milk | `liquid_milk_still` |
| `8` | `LiquidMolten` | `liquid_molten` | Molten Metal | `liquid_molten_still` |
| `9` | `LiquidOoze` | `liquid_ooze` | Ooze | `liquid_ooze_still` |
| `10` | `LiquidSludge` | `liquid_sludge` | Sludge | `liquid_sludge_still` |
| `11` | `LiquidSpringWater` | `liquid_spring_water` | Spring Water | `liquid_spring_water_still` |
| `12` | `LiquidTar` | `liquid_tar` | Tar | `liquid_tar_still` |
| `13` | `LiquidWater` | `liquid_water` | Water | `liquid_water_still` |
| `14` | `FrostBlackIce` | `liquid_frost_black_ice` | Black Ice | `liquid_frost_black_ice` |
| `15` | `FrostBlueIce` | `liquid_frost_blue_ice` | Blue Ice | `liquid_frost_blue_ice` |
| `16` | `FrostIce` | `liquid_frost_ice` | Ice | `liquid_frost_ice` |
| `17` | `FrostIcePacked` | `liquid_frost_ice_packed` | Packed Ice | `liquid_frost_ice_packed` |

---

## 03. Soils, Sands, Clays, Gravel & Snow (`soils`) — 39 Entries

Surface soils, grass/snow turfs, moss carpets with side overlays, tilled farmland, sands, clays, muds, gravels, mycelium, and ash.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `18` | `Grass` | `soil_grass` | Grass | `soil_grass` |
| `19` | `TundraGrass` | `soil_tundra_grass` | Tundra Grass | `soil_tundra_grass` |
| `20` | `SeagrassSand` | `soil_seagrass` | Seagrass Sand | `soil_sand_common` |
| `21` | `Snow` | `soil_snow` | Snow | `soil_snow` |
| `22` | `Moss` | `soil_moss` | Moss | `soil_moss` |
| `23` | `MossCarpet` | `soil_moss_carpet` | Moss Carpet | `soil_moss` |
| `24` | `ArcticMoss` | `soil_arctic_moss` | Arctic Moss | `soil_arctic_moss` |
| `25` | `ArcticMossCarpet` | `soil_arctic_moss_carpet` | Arctic Moss Carpet | `soil_arctic_moss` |
| `26` | `Ash` | `soil_ash` | Ash | `soil_ash` |
| `27` | `CalicheCoarse` | `soil_caliche_coarse` | Coarse Caliche | `soil_caliche_coarse` |
| `28` | `CalicheDirt` | `soil_caliche_dirt` | Caliche Dirt | `soil_caliche_dirt` |
| `29` | `ClayBluish` | `soil_clay_bluish` | Bluish Clay | `soil_clay_bluish` |
| `30` | `ClayReddish` | `soil_clay_reddish` | Reddish Clay | `soil_clay_reddish` |
| `31` | `GravelDirty` | `soil_gravel_dirty` | Dirty Gravel | `soil_gravel_dirty` |
| `32` | `GravelRocky` | `soil_gravel_rocky` | Rocky Gravel | `soil_gravel_rocky` |
| `33` | `GravelSandy` | `soil_gravel_sandy` | Sandy Gravel | `soil_gravel_sandy` |
| `34` | `LateriteCoarse` | `soil_laterite_coarse` | Coarse Laterite | `soil_laterite_coarse` |
| `35` | `LateriteDirt` | `soil_laterite_dirt` | Laterite Dirt | `soil_laterite_dirt` |
| `36` | `LoamCoarse` | `soil_loam_coarse` | Coarse Loam | `soil_loam_coarse` |
| `37` | `LoamDirt` | `soil_loam_dirt` | Loam Dirt | `soil_loam_dirt` |
| `38` | `LoamTilled` | `soil_loam_tilled` | Tilled Loam | `soil_loam_dirt` |
| `39` | `Mud` | `soil_mud` | Mud | `soil_mud` |
| `40` | `PackedMud` | `soil_packed_mud` | Packed Mud | `soil_packed_mud` |
| `41` | `Mulch` | `soil_mulch` | Mulch | `soil_mulch` |
| `42` | `Mycelium` | `soil_mycelium` | Mycelium | `soil_mycelium` |
| `43` | `PeatCoarse` | `soil_peat_coarse` | Coarse Peat | `soil_peat_coarse` |
| `44` | `PeatDirt` | `soil_peat_dirt` | Peat Dirt | `soil_peat_dirt` |
| `45` | `PeatTilled` | `soil_peat_tilled` | Tilled Peat | `soil_peat_dirt` |
| `46` | `PermafrostCoarse` | `soil_permafrost_coarse` | Coarse Permafrost | `soil_permafrost_coarse` |
| `47` | `PermafrostDirt` | `soil_permafrost_dirt` | Permafrost Dirt | `soil_permafrost_dirt` |
| `48` | `SandCommon` | `soil_sand_common` | Common Sand | `soil_sand_common` |
| `49` | `SandDune` | `soil_sand_dune` | Dune Sand | `soil_sand_dune` |
| `50` | `SandRed` | `soil_sand_red` | Red Sand | `soil_sand_red` |
| `51` | `SandWhite` | `soil_sand_white` | White Sand | `soil_sand_white` |
| `52` | `SiltCoarse` | `soil_silt_coarse` | Coarse Silt | `soil_silt_coarse` |
| `53` | `SiltDirt` | `soil_silt_dirt` | Silt Dirt | `soil_silt_dirt` |
| `54` | `SiltTilled` | `soil_silt_tilled` | Tilled Silt | `soil_silt_dirt` |
| `55` | `Terracotta` | `soil_terracotta` | Terracotta | `soil_terracotta` |
| `893` | `SoilDriedMud` | `soil_dried_mud` | Dried Mud | `soil_dried_mud` |

---

## 04. Geology, Rocks, Cobble, Pebbles, Rubble & Spikes (`rocks`) — 48 Entries

Natural stone strata, cobbled variants, geyserites, obsidian, pebbles, rubble, and 3D speleothem spikes with exact stepped collision.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `56` | `Andesite` | `rock_andesite` | Andesite | `rock_andesite` |
| `57` | `CobbledAndesite` | `rock_andesite_cobbled` | Cobbled Andesite | `rock_andesite_cobbled` |
| `58` | `Argillite` | `rock_argillite` | Argillite | `rock_argillite` |
| `59` | `CobbledArgillite` | `rock_argillite_cobbled` | Cobbled Argillite | `rock_argillite_cobbled` |
| `60` | `Basalt` | `rock_basalt` | Basalt | `rock_basalt_top` |
| `61` | `CobbledBasalt` | `rock_basalt_cobbled` | Cobbled Basalt | `rock_basalt_cobbled` |
| `62` | `Gabbro` | `rock_gabbro` | Gabbro | `rock_gabbro` |
| `63` | `CobbledGabbro` | `rock_gabbro_cobbled` | Cobbled Gabbro | `rock_gabbro_cobbled` |
| `64` | `Granite` | `rock_granite` | Granite | `rock_granite` |
| `65` | `CobbledGranite` | `rock_granite_cobbled` | Cobbled Granite | `rock_granite_cobbled` |
| `66` | `Karst` | `rock_karst` | Karst | `rock_karst` |
| `67` | `CobbledKarst` | `rock_karst_cobbled` | Cobbled Karst | `rock_karst_cobbled` |
| `68` | `Limestone` | `rock_limestone` | Limestone | `rock_limestone` |
| `69` | `CobbledLimestone` | `rock_limestone_cobbled` | Cobbled Limestone | `rock_limestone_cobbled` |
| `70` | `Magma` | `rock_magma` | Magma Rock | `rock_magma` |
| `71` | `CobbledMagma` | `rock_magma_cobbled` | Cobbled Magma | `rock_magma_cobbled` |
| `72` | `Mantle` | `rock_mantle` | Mantle | `rock_mantle` |
| `73` | `CobbledMantle` | `rock_mantle_cobbled` | Cobbled Mantle | `rock_mantle_cobbled` |
| `74` | `Marble` | `rock_marble` | Marble | `rock_marble` |
| `75` | `CobbledMarble` | `rock_marble_cobbled` | Cobbled Marble | `rock_marble_cobbled` |
| `76` | `GeyseriteRed` | `rock_geyserite_red` | Red Geyserite | `rock_geyserite_red` |
| `77` | `GeyseriteWhite` | `rock_geyserite_white` | White Geyserite | `rock_geyserite_white` |
| `78` | `GeyseriteYellow` | `rock_geyserite_yellow` | Yellow Geyserite | `rock_geyserite_yellow` |
| `79` | `Obsidian` | `rock_obsidian` | Obsidian | `rock_obsidian` |
| `80` | `AndesitePebble` | `pebble_andesite` | Andesite Pebble | `rock_andesite` |
| `81` | `AndesiteRubble` | `rubble_andesite` | Andesite Rubble | `rock_andesite` |
| `82` | `AndesiteSpike` | `spike_andesite` | Andesite Spike | `rock_andesite` |
| `83` | `ArgillitePebble` | `pebble_argillite` | Argillite Pebble | `rock_argillite` |
| `84` | `ArgilliteRubble` | `rubble_argillite` | Argillite Rubble | `rock_argillite` |
| `85` | `ArgilliteSpike` | `spike_argillite` | Argillite Spike | `rock_argillite` |
| `86` | `BasaltPebble` | `pebble_basalt` | Basalt Pebble | `rock_basalt_side` |
| `87` | `BasaltRubble` | `rubble_basalt` | Basalt Rubble | `rock_basalt_side` |
| `88` | `BasaltSpike` | `spike_basalt` | Basalt Spike | `rock_basalt_side` |
| `89` | `GabbroPebble` | `pebble_gabbro` | Gabbro Pebble | `rock_gabbro` |
| `90` | `GabbroRubble` | `rubble_gabbro` | Gabbro Rubble | `rock_gabbro` |
| `91` | `GabbroSpike` | `spike_gabbro` | Gabbro Spike | `rock_gabbro` |
| `92` | `GranitePebble` | `pebble_granite` | Granite Pebble | `rock_granite` |
| `93` | `GraniteRubble` | `rubble_granite` | Granite Rubble | `rock_granite` |
| `94` | `GraniteSpike` | `spike_granite` | Granite Spike | `rock_granite` |
| `95` | `KarstPebble` | `pebble_karst` | Karst Pebble | `rock_karst` |
| `96` | `KarstRubble` | `rubble_karst` | Karst Rubble | `rock_karst` |
| `97` | `KarstSpike` | `spike_karst` | Karst Spike | `rock_karst` |
| `98` | `LimestonePebble` | `pebble_limestone` | Limestone Pebble | `rock_limestone` |
| `99` | `LimestoneRubble` | `rubble_limestone` | Limestone Rubble | `rock_limestone` |
| `100` | `LimestoneSpike` | `spike_limestone` | Limestone Spike | `rock_limestone` |
| `101` | `MarblePebble` | `pebble_marble` | Marble Pebble | `rock_marble` |
| `102` | `MarbleRubble` | `rubble_marble` | Marble Rubble | `rock_marble` |
| `103` | `MarbleSpike` | `spike_marble` | Marble Spike | `rock_marble` |

---

## 05. Ores & Crystals (`ores_crystals`) — 24 Entries

Standalone ore blocks (chemical, gem, and metal) plus crystal solid blocks, clusters, and glinted clusters.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `104` | `OreCoal` | `ore_chem_coal_raw` | Coal Ore | `ore_chem_coal_raw` |
| `105` | `OreSulfur` | `ore_chem_sulfur_raw` | Sulfur Ore | `ore_chem_sulfur_raw` |
| `106` | `OreUranium` | `ore_chem_uranium_raw` | Uranium Ore | `ore_chem_uranium_raw` |
| `107` | `OreDiamond` | `ore_gem_diamond_rough` | Diamond Ore | `ore_gem_diamond_rough` |
| `108` | `OreEmerald` | `ore_gem_emerald_rough` | Emerald Ore | `ore_gem_emerald_rough` |
| `109` | `OreJade` | `ore_gem_jade_rough` | Jade Ore | `ore_gem_jade_rough` |
| `110` | `OreRuby` | `ore_gem_ruby_rough` | Ruby Ore | `ore_gem_ruby_rough` |
| `111` | `OreSapphire` | `ore_gem_sapphire_rough` | Sapphire Ore | `ore_gem_sapphire_rough` |
| `112` | `OreTopaz` | `ore_gem_topaz_rough` | Topaz Ore | `ore_gem_topaz_rough` |
| `113` | `OreCopper` | `ore_metal_copper_raw` | Copper Ore | `ore_metal_copper_raw` |
| `114` | `OreGold` | `ore_metal_gold_raw` | Gold Ore | `ore_metal_gold_raw` |
| `115` | `OreIron` | `ore_metal_iron_raw` | Iron Ore | `ore_metal_iron_raw` |
| `116` | `OreSilver` | `ore_metal_silver_raw` | Silver Ore | `ore_metal_silver_raw` |
| `117` | `OreTungsten` | `ore_metal_tungsten_raw` | Tungsten Ore | `ore_metal_tungsten_raw` |
| `118` | `OreZinc` | `ore_metal_zinc_raw` | Zinc Ore | `ore_metal_zinc_raw` |
| `119` | `CrystalAmethystSolid` | `crystal_solid_amethyst` | Amethyst Block | `crystal_solid_amethyst` |
| `120` | `CrystalAmethystCluster` | `crystal_amethyst_cluster` | Amethyst Cluster | `crystal_amethyst_cluster` |
| `121` | `CrystalAmethystGlinted` | `crystal_glinted_cluster_amethyst` | Glinted Amethyst Cluster | `crystal_glinted_cluster_amethyst` |
| `122` | `CrystalAquamarineSolid` | `crystal_solid_aquamarine` | Aquamarine Block | `crystal_solid_aquamarine` |
| `123` | `CrystalAquamarineCluster` | `crystal_aquamarine_cluster` | Aquamarine Cluster | `crystal_aquamarine_cluster` |
| `124` | `CrystalAquamarineGlinted` | `crystal_glinted_cluster_aquamarine` | Glinted Aquamarine Cluster | `crystal_glinted_cluster_aquamarine` |
| `125` | `CrystalCitrineSolid` | `crystal_solid_citrine` | Citrine Block | `crystal_solid_citrine` |
| `126` | `CrystalCitrineCluster` | `crystal_citrine_cluster` | Citrine Cluster | `crystal_citrine_cluster` |
| `127` | `CrystalCitrineGlinted` | `crystal_glinted_cluster_citrine` | Glinted Citrine Cluster | `crystal_glinted_cluster_citrine` |

---

## 06. Oceans, Coral Reefs & Marine Flora (`oceans`) — 76 Entries

Corals (plant, colony block, and flat fan), coralstone, reefstone, geothermal vents/cobble, algae, seagrass, floating aquatic pads with 1px 3D extruded edges, and water lilies.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `128` | `AlgaeBullwhip` | `aqua_algae_bullwhip` | Bullwhip Algae | `aqua_algae_bullwhip` |
| `129` | `AlgaeBullwhipPlant` | `aqua_algae_bullwhip_plant` | Bullwhip Algae | `aqua_algae_bullwhip_plant` |
| `130` | `AlgaeDelesseria` | `aqua_algae_delesseria` | Delesseria Algae | `aqua_algae_delesseria` |
| `131` | `AlgaeDelesseriaPlant` | `aqua_algae_delesseria_plant` | Delesseria Algae | `aqua_algae_delesseria_plant` |
| `132` | `AlgaeKelp` | `aqua_algae_kelp` | Kelp | `aqua_algae_kelp` |
| `133` | `AlgaeKelpPlant` | `aqua_algae_kelp_plant` | Kelp | `aqua_algae_kelp_plant` |
| `134` | `AlgaeSargassum` | `aqua_algae_sargassum` | Sargassum Algae | `aqua_algae_sargassum` |
| `135` | `AlgaeSargassumPlant` | `aqua_algae_sargassum_plant` | Sargassum Algae | `aqua_algae_sargassum_plant` |
| `136` | `CoralBrain` | `aqua_coral_brain` | Brain Coral | `aqua_coral_brain` |
| `137` | `CoralBrainColony` | `aqua_coral_brain_colony` | Brain Coral Colony | `aqua_coral_brain_colony` |
| `138` | `CoralBrainFan` | `aqua_coral_brain_fan` | Brain Coral Fan | `aqua_coral_brain_fan` |
| `139` | `CoralBubble` | `aqua_coral_bubble` | Bubble Coral | `aqua_coral_bubble` |
| `140` | `CoralBubbleColony` | `aqua_coral_bubble_colony` | Bubble Coral Colony | `aqua_coral_bubble_colony` |
| `141` | `CoralBubbleFan` | `aqua_coral_bubble_fan` | Bubble Coral Fan | `aqua_coral_bubble_fan` |
| `142` | `CoralFire` | `aqua_coral_fire` | Fire Coral | `aqua_coral_fire` |
| `143` | `CoralFireColony` | `aqua_coral_fire_colony` | Fire Coral Colony | `aqua_coral_fire_colony` |
| `144` | `CoralFireFan` | `aqua_coral_fire_fan` | Fire Coral Fan | `aqua_coral_fire_fan` |
| `145` | `CoralHorn` | `aqua_coral_horn` | Horn Coral | `aqua_coral_horn` |
| `146` | `CoralHornColony` | `aqua_coral_horn_colony` | Horn Coral Colony | `aqua_coral_horn_colony` |
| `147` | `CoralHornFan` | `aqua_coral_horn_fan` | Horn Coral Fan | `aqua_coral_horn_fan` |
| `148` | `CoralStaghorn` | `aqua_coral_staghorn` | Staghorn Coral | `aqua_coral_staghorn` |
| `149` | `CoralStaghornColony` | `aqua_coral_staghorn_colony` | Staghorn Coral Colony | `aqua_coral_staghorn_colony` |
| `150` | `CoralStaghornFan` | `aqua_coral_staghorn_fan` | Staghorn Coral Fan | `aqua_coral_staghorn_fan` |
| `151` | `CoralSun` | `aqua_coral_sun` | Sun Coral | `aqua_coral_sun` |
| `152` | `CoralSunColony` | `aqua_coral_sun_colony` | Sun Coral Colony | `aqua_coral_sun_colony` |
| `153` | `CoralSunFan` | `aqua_coral_sun_fan` | Sun Coral Fan | `aqua_coral_sun_fan` |
| `154` | `CoralThorn` | `aqua_coral_thorn` | Thorn Coral | `aqua_coral_thorn` |
| `155` | `CoralThornColony` | `aqua_coral_thorn_colony` | Thorn Coral Colony | `aqua_coral_thorn_colony` |
| `156` | `CoralThornFan` | `aqua_coral_thorn_fan` | Thorn Coral Fan | `aqua_coral_thorn_fan` |
| `157` | `CoralTube` | `aqua_coral_tube` | Tube Coral | `aqua_coral_tube` |
| `158` | `CoralTubeColony` | `aqua_coral_tube_colony` | Tube Coral Colony | `aqua_coral_tube_colony` |
| `159` | `CoralTubeFan` | `aqua_coral_tube_fan` | Tube Coral Fan | `aqua_coral_tube_fan` |
| `160` | `Coralstone` | `aqua_coralstone` | Coralstone | `aqua_coralstone` |
| `161` | `Reefstone` | `aqua_reefstone` | Reefstone | `aqua_reefstone` |
| `162` | `GeothermalCobbled` | `aqua_geothermal_cobbled` | Geothermal Cobble | `aqua_geothermal_cobbled` |
| `163` | `GeothermalVent` | `aqua_geothermal_vent` | Geothermal Vent | `aqua_geothermal_vent_side` |
| `164` | `Duckweed` | `aqua_duckweed` | Duckweed | `aqua_duckweed` |
| `165` | `LilyPad` | `aqua_lily_pad` | Lily Pad | `aqua_lily_pad` |
| `166` | `VictoriaAmazonica` | `aqua_victoria_amazonica` | Victoria Amazonica | `aqua_victoria_amazonica` |
| `167` | `WaterLiliesPink` | `aqua_water_lilies_pink` | Pink Water Lily | `aqua_water_lilies_pink` |
| `168` | `WaterLiliesWhite` | `aqua_water_lilies_white` | White Water Lily | `aqua_water_lilies_white` |
| `169` | `WaterLiliesYellow` | `aqua_water_lilies_yellow` | Yellow Water Lily | `aqua_water_lilies_yellow` |
| `170` | `Seagrass` | `aqua_seagrass` | Seagrass | `aqua_seagrass` |
| `171` | `SeagrassBody` | `aqua_seagrass_body` | Tall Seagrass | `aqua_seagrass_body` |
| `172` | `SeagrassTip` | `aqua_seagrass_tip` | Tall Seagrass | `aqua_seagrass_tip` |
| `173` | `Seaweed` | `aqua_seaweed` | Seaweed | `aqua_seaweed` |
| `767` | `AquaConferva` | `aqua_conferva` | Conferva | `aqua_conferva` |
| `856` | `CoralIvory` | `aqua_coral_ivory` | Ivory Coral | `aqua_coral_ivory` |
| `857` | `CoralIvoryColony` | `aqua_coral_ivory_colony` | Ivory Coral Colony | `aqua_coral_ivory_colony` |
| `858` | `CoralIvoryFan` | `aqua_coral_ivory_fan` | Ivory Coral Fan | `aqua_coral_ivory_fan` |
| `859` | `CoralIvoryShelf` | `aqua_coral_ivory_shelf` | Ivory Shelf Coral | `aqua_coral_ivory_shelf_stage0` |
| `860` | `CoralBrainShelf` | `aqua_coral_brain_shelf` | Brain Shelf Coral | `aqua_coral_brain_shelf_stage0` |
| `861` | `CoralBubbleShelf` | `aqua_coral_bubble_shelf` | Bubble Shelf Coral | `aqua_coral_bubble_shelf_stage0` |
| `862` | `CoralFireShelf` | `aqua_coral_fire_shelf` | Fire Shelf Coral | `aqua_coral_fire_shelf_stage0` |
| `863` | `CoralHornShelf` | `aqua_coral_horn_shelf` | Horn Shelf Coral | `aqua_coral_horn_shelf_stage0` |
| `864` | `CoralStaghornShelf` | `aqua_coral_staghorn_shelf` | Staghorn Shelf Coral | `aqua_coral_staghorn_shelf_stage0` |
| `865` | `CoralSunShelf` | `aqua_coral_sun_shelf` | Sun Shelf Coral | `aqua_coral_sun_shelf_stage0` |
| `866` | `CoralThornShelf` | `aqua_coral_thorn_shelf` | Thorn Shelf Coral | `aqua_coral_thorn_shelf_stage0` |
| `867` | `CoralTubeShelf` | `aqua_coral_tube_shelf` | Tube Shelf Coral | `aqua_coral_tube_shelf_stage0` |
| `869` | `AquaBarnacles` | `aqua_barnacles` | Barnacles | `aqua_barnacles` |
| `870` | `AquaBarnacleMass` | `aqua_barnacle_mass` | Barnacle Mass | `aqua_barnacle_mass` |
| `871` | `AquaSeaUrchin` | `aqua_sea_urchin` | Sea Urchin | `aqua_sea_urchin` |
| `872` | `AquaSeaPickle` | `aqua_sea_pickle` | Sea Pickle | `aqua_sea_pickle` |
| `873` | `AquaFanWormBlue` | `aqua_fan_worm_blue` | Blue Fan Worm | `aqua_fan_worm_blue` |
| `874` | `AquaFanWormMagenta` | `aqua_fan_worm_magenta` | Magenta Fan Worm | `aqua_fan_worm_magenta` |
| `875` | `AquaFanWormOrange` | `aqua_fan_worm_orange` | Orange Fan Worm | `aqua_fan_worm_orange` |
| `896` | `AquaDwarfLilyPad` | `aqua_dwarf_lily_pad` | Dwarf Lily Pad | `aqua_dwarf_lily_pad` |
| `903` | `AquaGiantClam` | `aqua_giant_clam` | Giant Clam | `aqua_giant_clam` |
| `908` | `AquaSeaWhipBody` | `aqua_sea_whip_body` | Sea Whip | `aqua_sea_whip_body` |
| `909` | `AquaSeaWhipTip` | `aqua_sea_whip_tip` | Sea Whip | `aqua_sea_whip_tip` |
| `854` | `AquaSeaShells` | `aqua_sea_shells` | Seashells | `aqua_sea_shells` |
| `989` | `AquaAlgae` | `aqua_algae` | Algae | `aqua_algae` |
| `993` | `AquaPondweed` | `aqua_pondweed` | Pondweed | `aqua_pondweed` |
| `994` | `AquaPondweedPlant` | `aqua_pondweed_plant` | Pondweed Plant | `aqua_pondweed_plant` |
| `995` | `AquaPondweedMat` | `aqua_pondweed_mat` | Pondweed Mat | `aqua_pondweed_mat` |
| `1001` | `AquaDeadAlgae` | `aqua_dead_algae` | Dead Algae | `aqua_dead_algae` |

---

## 07. Trees, Logs, Branches, Leaves & Timber (`trees`) — 127 Entries

Logs, bark/wood blocks, seamless L/T/cross connectable branches, bushy 3D leaves & dead leaves, planks, saplings, mangrove roots, and stick piles.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `174` | `AcaciaLog` | `tree_acacia_log` | Acacia Log | `tree_acacia_log` |
| `175` | `AcaciaWood` | `tree_acacia_bark` | Acacia Wood | `tree_acacia_bark` |
| `176` | `AcaciaBranch` | `tree_acacia_branch` | Acacia Branch | `tree_acacia_branch` |
| `177` | `AcaciaLeaves` | `tree_acacia_leaves` | Acacia Leaves | `tree_acacia_leaves` |
| `178` | `AcaciaLeavesDead` | `tree_acacia_leaves_dead` | Dead Acacia Leaves | `tree_acacia_leaves_dead` |
| `179` | `AcaciaPlanks` | `tree_acacia_planks` | Acacia Planks | `tree_acacia_planks` |
| `180` | `AcaciaSapling` | `tree_acacia_sapling` | Acacia Sapling | `tree_acacia_sapling` |
| `181` | `BirchLog` | `tree_birch_log` | Birch Log | `tree_birch_log` |
| `182` | `BirchWood` | `tree_birch_bark` | Birch Wood | `tree_birch_bark` |
| `183` | `BirchBranch` | `tree_birch_branch` | Birch Branch | `tree_birch_branch` |
| `184` | `BirchLeaves` | `tree_birch_leaves` | Birch Leaves | `tree_birch_leaves` |
| `185` | `BirchLeavesDead` | `tree_birch_leaves_dead` | Dead Birch Leaves | `tree_birch_leaves_dead` |
| `186` | `BirchPlanks` | `tree_birch_planks` | Birch Planks | `tree_birch_planks` |
| `187` | `BirchSapling` | `tree_birch_sapling` | Birch Sapling | `tree_birch_sapling` |
| `188` | `CherryLog` | `tree_cherry_log` | Cherry Log | `tree_cherry_log` |
| `189` | `CherryWood` | `tree_cherry_bark` | Cherry Wood | `tree_cherry_bark` |
| `190` | `CherryBranch` | `tree_cherry_branch` | Cherry Branch | `tree_cherry_branch` |
| `191` | `CherryLeaves` | `tree_cherry_leaves` | Cherry Leaves | `tree_cherry_leaves` |
| `192` | `CherryLeavesDead` | `tree_cherry_leaves_dead` | Dead Cherry Leaves | `tree_cherry_leaves_dead` |
| `193` | `CherryPlanks` | `tree_cherry_planks` | Cherry Planks | `tree_cherry_planks` |
| `194` | `CherrySapling` | `tree_cherry_sapling` | Cherry Sapling | `tree_cherry_sapling` |
| `195` | `MahoganyLog` | `tree_mahogany_log` | Mahogany Log | `tree_mahogany_log` |
| `196` | `MahoganyWood` | `tree_mahogany_bark` | Mahogany Wood | `tree_mahogany_bark` |
| `197` | `MahoganyBranch` | `tree_mahogany_branch` | Mahogany Branch | `tree_mahogany_branch` |
| `198` | `MahoganyLeaves` | `tree_mahogany_leaves` | Mahogany Leaves | `tree_mahogany_leaves` |
| `199` | `MahoganyLeavesDead` | `tree_mahogany_leaves_dead` | Dead Mahogany Leaves | `tree_mahogany_leaves_dead` |
| `200` | `MahoganyPlanks` | `tree_mahogany_planks` | Mahogany Planks | `tree_mahogany_planks` |
| `201` | `MahoganySapling` | `tree_mahogany_sapling` | Mahogany Sapling | `tree_mahogany_sapling` |
| `202` | `MangroveLog` | `tree_mangrove_log` | Mangrove Log | `tree_mangrove_log` |
| `203` | `MangroveWood` | `tree_mangrove_bark` | Mangrove Wood | `tree_mangrove_bark` |
| `204` | `MangroveBranch` | `tree_mangrove_branch` | Mangrove Branch | `tree_mangrove_branch` |
| `205` | `MangroveLeaves` | `tree_mangrove_leaves` | Mangrove Leaves | `tree_mangrove_leaves` |
| `206` | `MangroveLeavesDead` | `tree_mangrove_leaves_dead` | Dead Mangrove Leaves | `tree_mangrove_leaves_dead` |
| `207` | `MangrovePlanks` | `tree_mangrove_planks` | Mangrove Planks | `tree_mangrove_planks` |
| `208` | `MangroveSapling` | `tree_mangrove_sapling` | Mangrove Sapling | `tree_mangrove_sapling` |
| `209` | `MangroveRoots` | `tree_mangrove_roots` | Mangrove Roots | `tree_mangrove_roots_top` |
| `210` | `MapleLog` | `tree_maple_log` | Maple Log | `tree_maple_log` |
| `211` | `MapleWood` | `tree_maple_bark` | Maple Wood | `tree_maple_bark` |
| `212` | `MapleBranch` | `tree_maple_branch` | Maple Branch | `tree_maple_branch` |
| `213` | `MapleLeavesOrange` | `tree_maple_leaves_orange` | Orange Maple Leaves | `tree_maple_leaves_orange` |
| `214` | `MapleLeavesRed` | `tree_maple_leaves_red` | Red Maple Leaves | `tree_maple_leaves_red` |
| `215` | `MapleLeavesYellow` | `tree_maple_leaves_yellow` | Yellow Maple Leaves | `tree_maple_leaves_yellow` |
| `216` | `MapleLeavesDead` | `tree_maple_leaves_dead` | Dead Maple Leaves | `tree_maple_leaves_dead` |
| `217` | `MaplePlanks` | `tree_maple_planks` | Maple Planks | `tree_maple_planks` |
| `218` | `MapleSapling` | `tree_maple_sapling` | Maple Sapling | `tree_maple_sapling` |
| `219` | `OakLog` | `tree_oak_log` | Oak Log | `tree_oak_log` |
| `220` | `OakWood` | `tree_oak_bark` | Oak Wood | `tree_oak_bark` |
| `221` | `OakBranch` | `tree_oak_branch` | Oak Branch | `tree_oak_branch` |
| `222` | `OakLeaves` | `tree_oak_leaves` | Oak Leaves | `tree_oak_leaves` |
| `223` | `OakLeavesDead` | `tree_oak_leaves_dead` | Dead Oak Leaves | `tree_oak_leaves_dead` |
| `224` | `OakPlanks` | `tree_oak_planks` | Oak Planks | `tree_oak_planks` |
| `225` | `OakSapling` | `tree_oak_sapling` | Oak Sapling | `tree_oak_sapling` |
| `226` | `PalmLog` | `tree_palm_log` | Palm Log | `tree_palm_log` |
| `227` | `PalmWood` | `tree_palm_bark` | Palm Wood | `tree_palm_bark` |
| `228` | `PalmBranch` | `tree_palm_branch` | Palm Branch | `tree_palm_branch` |
| `229` | `PalmLeaves` | `tree_palm_leaves` | Palm Leaves | `tree_palm_leaves` |
| `230` | `PalmLeavesDead` | `tree_palm_leaves_dead` | Dead Palm Leaves | `tree_palm_leaves_dead` |
| `231` | `PalmPlanks` | `tree_palm_planks` | Palm Planks | `tree_palm_planks` |
| `232` | `PalmSapling` | `tree_palm_sapling` | Palm Sapling | `tree_palm_sapling` |
| `233` | `PineLog` | `tree_pine_log` | Pine Log | `tree_pine_log` |
| `234` | `PineWood` | `tree_pine_bark` | Pine Wood | `tree_pine_bark` |
| `235` | `PineBranch` | `tree_pine_branch` | Pine Branch | `tree_pine_branch` |
| `236` | `PineLeaves` | `tree_pine_leaves` | Pine Leaves | `tree_pine_leaves` |
| `237` | `PineLeavesDead` | `tree_pine_leaves_dead` | Dead Pine Leaves | `tree_pine_leaves_dead` |
| `238` | `PinePlanks` | `tree_pine_planks` | Pine Planks | `tree_pine_planks` |
| `239` | `PineSapling` | `tree_pine_sapling` | Pine Sapling | `tree_pine_sapling` |
| `240` | `WillowLog` | `tree_willow_log` | Willow Log | `tree_willow_log` |
| `241` | `WillowWood` | `tree_willow_bark` | Willow Wood | `tree_willow_bark` |
| `242` | `WillowBranch` | `tree_willow_branch` | Willow Branch | `tree_willow_branch` |
| `243` | `WillowLeaves` | `tree_willow_leaves` | Willow Leaves | `tree_willow_leaves` |
| `244` | `WillowLeavesDead` | `tree_willow_leaves_dead` | Dead Willow Leaves | `tree_willow_leaves_dead` |
| `245` | `WillowPlanks` | `tree_willow_planks` | Willow Planks | `tree_willow_planks` |
| `246` | `WillowSapling` | `tree_willow_sapling` | Willow Sapling | `tree_willow_sapling` |
| `247` | `YewLog` | `tree_yew_log` | Yew Log | `tree_yew_log` |
| `248` | `YewWood` | `tree_yew_bark` | Yew Wood | `tree_yew_bark` |
| `249` | `YewBranch` | `tree_yew_branch` | Yew Branch | `tree_yew_branch` |
| `250` | `YewLeaves` | `tree_yew_leaves` | Yew Leaves | `tree_yew_leaves` |
| `251` | `YewLeavesDead` | `tree_yew_leaves_dead` | Dead Yew Leaves | `tree_yew_leaves_dead` |
| `252` | `YewPlanks` | `tree_yew_planks` | Yew Planks | `tree_yew_planks` |
| `253` | `YewSapling` | `tree_yew_sapling` | Yew Sapling | `tree_yew_sapling` |
| `254` | `RootswoodLog` | `tree_rootswood_log` | Rootswood Log | `tree_rootswood_log` |
| `255` | `RootswoodWood` | `tree_rootswood_bark` | Rootswood Wood | `tree_rootswood_bark` |
| `256` | `RootswoodBranch` | `tree_roots_branch` | Rootswood Branch | `tree_roots_branch` |
| `257` | `CharredLog` | `tree_charred_log` | Charred Log | `tree_charred_log` |
| `258` | `CharredWood` | `tree_charred_bark` | Charred Wood | `tree_charred_bark` |
| `259` | `CharredBranch` | `tree_charred_branch` | Charred Branch | `tree_charred_branch` |
| `260` | `CharredPlanks` | `tree_charred_planks` | Charred Planks | `tree_charred_planks` |
| `261` | `StickPile` | `tree_stick_pile` | Stick Pile | `tree_stick_pile` |
| `881` | `DriftwoodLog` | `tree_driftwood_log` | Driftwood Log | `tree_driftwood_bark` |
| `882` | `DriftwoodWood` | `tree_driftwood_wood` | Driftwood | `tree_driftwood_bark` |
| `883` | `DriftwoodBranch` | `tree_driftwood_branch` | Driftwood Branch | `tree_driftwood_branch` |
| `884` | `PalmSkirtTip` | `tree_palm_skirt_tip` | Palm Skirt | `tree_palm_skirt_tip` |
| `885` | `PalmSkirtBody` | `tree_palm_skirt_body` | Palm Skirt | `tree_palm_skirt_body` |
| `886` | `WillowStrandsTip` | `tree_willow_strands_tip` | Willow Strands | `tree_willow_strands_tip` |
| `887` | `WillowStrandsBody` | `tree_willow_strands_body` | Willow Strands | `tree_willow_strands_body` |
| `946` | `AcaciaStripped` | `tree_acacia_stripped` | Stripped Acacia Log | `tree_acacia_stripped` |
| `947` | `BirchStripped` | `tree_birch_stripped` | Stripped Birch Log | `tree_birch_stripped` |
| `948` | `CherryStripped` | `tree_cherry_stripped` | Stripped Cherry Log | `tree_cherry_stripped` |
| `949` | `MahoganyStripped` | `tree_mahogany_stripped` | Stripped Mahogany Log | `tree_mahogany_stripped` |
| `950` | `MangroveStripped` | `tree_mangrove_stripped` | Stripped Mangrove Log | `tree_mangrove_stripped` |
| `951` | `MapleStripped` | `tree_maple_stripped` | Stripped Maple Log | `tree_maple_stripped` |
| `952` | `OakStripped` | `tree_oak_stripped` | Stripped Oak Log | `tree_oak_stripped` |
| `953` | `PalmStripped` | `tree_palm_stripped` | Stripped Palm Log | `tree_palm_stripped` |
| `954` | `PineStripped` | `tree_pine_stripped` | Stripped Pine Log | `tree_pine_stripped` |
| `955` | `WillowStripped` | `tree_willow_stripped` | Stripped Willow Log | `tree_willow_stripped` |
| `956` | `YewStripped` | `tree_yew_stripped` | Stripped Yew Log | `tree_yew_stripped` |
| `957` | `RootswoodStripped` | `tree_rootswood_stripped` | Stripped Rootswood Log | `tree_rootswood_stripped` |
| `958` | `CharredStripped` | `tree_charred_stripped` | Stripped Charred Log | `tree_charred_stripped` |
| `959` | `DriftwoodStripped` | `tree_driftwood_stripped` | Stripped Driftwood Log | `tree_driftwood_stripped` |
| `960` | `CypressStripped` | `tree_cypress_stripped` | Stripped Cypress Log | `tree_cypress_stripped` |
| `961` | `BanyanStripped` | `tree_banyan_stripped` | Stripped Banyan Log | `tree_banyan_stripped` |
| `962` | `CypressLog` | `tree_cypress_log` | Cypress Log | `tree_cypress_log` |
| `963` | `CypressWood` | `tree_cypress_bark` | Cypress Wood | `tree_cypress_bark` |
| `964` | `CypressBranch` | `tree_cypress_branch` | Cypress Branch | `tree_cypress_branch` |
| `965` | `CypressLeaves` | `tree_cypress_leaves` | Cypress Leaves | `tree_cypress_leaves` |
| `966` | `CypressLeavesDead` | `tree_cypress_leaves_dead` | Dead Cypress Leaves | `tree_cypress_leaves_dead` |
| `967` | `CypressPlanks` | `tree_cypress_planks` | Cypress Planks | `tree_cypress_planks` |
| `968` | `CypressSapling` | `tree_cypress_sapling` | Cypress Sapling | `tree_cypress_sapling` |
| `969` | `CypressKnee` | `tree_cypress_knee` | Cypress Knee | `tree_cypress_knee_tip` |
| `970` | `BanyanLog` | `tree_banyan_log` | Banyan Log | `tree_banyan_log` |
| `971` | `BanyanWood` | `tree_banyan_bark` | Banyan Wood | `tree_banyan_bark` |
| `972` | `BanyanBranch` | `tree_banyan_branch` | Banyan Branch | `tree_banyan_branch` |
| `973` | `BanyanLeaves` | `tree_banyan_leaves` | Banyan Leaves | `tree_banyan_leaves` |
| `974` | `BanyanLeavesDead` | `tree_banyan_leaves_dead` | Dead Banyan Leaves | `tree_banyan_leaves_dead` |
| `975` | `BanyanPlanks` | `tree_banyan_planks` | Banyan Planks | `tree_banyan_planks` |
| `976` | `BanyanSapling` | `tree_banyan_sapling` | Banyan Sapling | `tree_banyan_sapling` |
| `977` | `BanyanRoot` | `tree_banyan_root` | Banyan Root | `tree_banyan_root_middle` |

---

## 08. Mushrooms & Fungi (`mushrooms`) — 11 Entries

Species-specific 3D mushrooms (Amanita, Field, Indigo, Porcini), cap blocks, directional stem, and inside flesh.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `262` | `MushroomAmanita` | `mushroom_amanita` | Amanita Mushroom | `mushroom_amanita` |
| `263` | `MushroomAmanitaCap` | `mushroom_amanita_cap` | Amanita Mushroom Cap | `mushroom_amanita_cap` |
| `264` | `MushroomField` | `mushroom_field` | Field Mushroom | `mushroom_field` |
| `265` | `MushroomFieldCap` | `mushroom_field_cap` | Field Mushroom Cap | `mushroom_field_cap` |
| `266` | `MushroomIndigo` | `mushroom_indigo` | Indigo Mushroom | `mushroom_indigo` |
| `267` | `MushroomIndigoCap` | `mushroom_indigo_cap` | Indigo Mushroom Cap | `mushroom_indigo_cap` |
| `268` | `MushroomPorcini` | `mushroom_porcini` | Porcini Mushroom | `mushroom_porcini` |
| `269` | `MushroomPorciniCap` | `mushroom_porcini_cap` | Porcini Mushroom Cap | `mushroom_porcini_cap` |
| `270` | `MushroomStem` | `mushroom_stem` | Mushroom Stem | `mushroom_stem` |
| `271` | `MushroomInside` | `mushroom_inside` | Mushroom Flesh | `mushroom_inside` |
| `868` | `MushroomShelf` | `mushroom_shelf` | Shelf Mushroom | `mushroom_shelf_stage0` |

---

## 09. Wild Flora, Vines, Grasses & Groundcover (`vegetation`) — 56 Entries

Hanging mosses/vines/roots, tall multi-part grasses, ferns, bushes, desert cacti, leaf litter, rootlets, and 3D wall vines.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `272` | `VegeArcticMossHangingBody` | `vege_arctic_moss_hanging_body` | Hanging Arctic Moss | `vege_arctic_moss_hanging_body` |
| `273` | `VegeArcticMossHangingTip` | `vege_arctic_moss_hanging_tip` | Hanging Arctic Moss | `vege_arctic_moss_hanging_tip` |
| `274` | `VegeArcticMossgrass` | `vege_arctic_mossgrass` | Arctic Mossgrass | `vege_arctic_mossgrass` |
| `275` | `VegeBracken` | `vege_bracken` | Bracken | `vege_bracken` |
| `276` | `VegeBush` | `vege_bush` | Bush | `vege_bush` |
| `277` | `VegeCactusBarrel` | `vege_cactus_barrel` | Barrel Cactus | `vege_cactus_barrel` |
| `278` | `VegeCactusPrickly` | `vege_cactus_prickly` | Prickly Pear | `vege_cactus_prickly` |
| `279` | `VegeCattailBody` | `vege_cattail_body` | Cattail | `vege_cattail_body` |
| `280` | `VegeCattailBush` | `vege_cattail_bush` | Cattail Bush | `vege_cattail_bush` |
| `281` | `VegeCattailTip` | `vege_cattail_tip` | Cattail | `vege_cattail_tip` |
| `282` | `VegeDeadBush` | `vege_dead_bush` | Dead Bush | `vege_dead_bush` |
| `283` | `VegeDrygrass` | `vege_drygrass` | Dry Grass | `vege_drygrass` |
| `284` | `VegeFern` | `vege_fern` | Fern | `vege_fern` |
| `285` | `VegeHangingCaveVinesBody` | `vege_hanging_cave_vines_body` | Cave Vines | `vege_hanging_cave_vines_body` |
| `286` | `VegeHangingCaveVinesTip` | `vege_hanging_cave_vines_tip` | Cave Vines | `vege_hanging_cave_vines_tip` |
| `287` | `VegeHangingRootsBody` | `vege_hanging_roots_body` | Hanging Roots | `vege_hanging_roots_body` |
| `288` | `VegeHangingRootsTip` | `vege_hanging_roots_tip` | Hanging Roots | `vege_hanging_roots_tip` |
| `289` | `VegeJungleFernBody` | `vege_jungle_fern_body` | Jungle Fern | `vege_jungle_fern_body` |
| `290` | `VegeJungleFernTip` | `vege_jungle_fern_tip` | Jungle Fern | `vege_jungle_fern_tip` |
| `291` | `VegeLeafLitter` | `vege_leaf_litter` | Leaf Litter | `vege_leaf_litter` |
| `292` | `VegeMossHangingBody` | `vege_moss_hanging_body` | Hanging Moss | `vege_moss_hanging_body` |
| `293` | `VegeMossHangingTip` | `vege_moss_hanging_tip` | Hanging Moss | `vege_moss_hanging_tip` |
| `294` | `VegeMossSetaeBody` | `vege_moss_setae_body` | Moss Setae | `vege_moss_setae_body` |
| `295` | `VegeMossSetaeTip` | `vege_moss_setae_tip` | Moss Setae | `vege_moss_setae_tip` |
| `296` | `VegeMossVines` | `vege_moss_vines` | Moss Vines | `vege_moss_vines` |
| `297` | `VegeMossgrass` | `vege_mossgrass` | Mossgrass | `vege_mossgrass` |
| `298` | `VegeMyceliumSprouts` | `vege_mycelium_sprouts` | Mycelium Sprouts | `vege_mycelium_sprouts` |
| `299` | `VegeRootlet` | `vege_rootlet` | Rootlet | `vege_rootlet` |
| `300` | `VegeSandyShrub` | `vege_sandy_shrub` | Sandy Shrub | `vege_sandy_shrub` |
| `301` | `VegeSeaOatsBody` | `vege_sea_oats_body` | Sea Oats | `vege_sea_oats_body` |
| `302` | `VegeSeaOatsTip` | `vege_sea_oats_tip` | Sea Oats | `vege_sea_oats_tip` |
| `303` | `VegeSilvergrassBody` | `vege_silvergrass_body` | Silvergrass | `vege_silvergrass_body` |
| `304` | `VegeSilvergrassTip` | `vege_silvergrass_tip` | Silvergrass | `vege_silvergrass_tip` |
| `305` | `VegeTundraBush` | `vege_tundra_bush` | Tundra Bush | `vege_tundra_bush` |
| `306` | `VegeTundraWildgrass` | `vege_tundra_wildgrass` | Tundra Wildgrass | `vege_tundra_wildgrass` |
| `307` | `VegeVines` | `vege_vines` | Vines | `vege_vines` |
| `308` | `VegeWildgrass` | `vege_wildgrass` | Wildgrass | `vege_wildgrass` |
| `888` | `VegeSedgeGrassBody` | `vege_sedge_grass_body` | Tall Sedge Grass | `vege_sedge_grass_body` |
| `889` | `VegeSedgeGrassTip` | `vege_sedge_grass_tip` | Tall Sedge Grass | `vege_sedge_grass_tip` |
| `897` | `VegeJungleBrake` | `vege_jungle_brake` | Jungle Brake | `vege_jungle_brake` |
| `898` | `VegeElephantEarBottom` | `vege_elephant_ear_bottom` | Elephant Ear | `vege_elephant_ear_bottom` |
| `899` | `VegeElephantEarTop` | `vege_elephant_ear_top` | Elephant Ear | `vege_elephant_ear_west_top` |
| `900` | `VegeClover` | `vege_clover` | Clover | `vege_clover` |
| `901` | `VegeBeachGrass` | `vege_beach_grass` | Beachgrass | `vege_beach_grass` |
| `902` | `VegeCottongrass` | `vege_cottongrass` | Cottongrass | `vege_cottongrass` |
| `910` | `VegeAloe` | `vege_aloe` | Aloe | `vege_aloe` |
| `990` | `VegeMossClump` | `vege_moss_clump` | Moss Clump | `vege_moss_clump` |
| `991` | `VegeLichen` | `vege_lichen` | Lichen | `vege_lichen` |
| `992` | `VegeIvy` | `vege_ivy` | Ivy | `vege_ivy` |
| `996` | `VegeArcticMossClump` | `vege_arctic_moss_clump` | Arctic Moss Clump | `vege_arctic_moss_clump` |
| `997` | `VegeArcticMossVines` | `vege_arctic_moss_vines` | Arctic Moss Vines | `vege_arctic_moss_vines` |
| `998` | `VegeArcticMossSetaeBody` | `vege_arctic_moss_setae_body` | Arctic Moss Setae | `vege_arctic_moss_setae_body` |
| `999` | `VegeArcticMossSetaeTip` | `vege_arctic_moss_setae_tip` | Arctic Moss Setae | `vege_arctic_moss_setae_tip` |
| `1000` | `VegeDesertBloom` | `vege_desert_bloom` | Desert Bloom | `vege_desert_bloom` |

---

## 09b. Flowers & Ornamental Blooms (`flowers`) — 40 Entries

Single-block flowers (including custom 3D star, splayed, rosette, basal, and wall-mounted epiphyte silhouettes plus stochastic color variants) and 11 double-tall flower pairs.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `911` | `FlowerAllium` | `flower_allium` | Allium | `flower_allium` |
| `912` | `FlowerAzureBluet` | `flower_azure_bluet` | Azure Bluet | `flower_azure_bluet` |
| `913` | `FlowerBlueOrchid` | `flower_blue_orchid` | Blue Orchid | `flower_blue_orchid` |
| `914` | `FlowerBluebell` | `flower_bluebell` | Bluebell | `flower_bluebell` |
| `915` | `FlowerCactusFlower` | `flower_cactus_flower` | Cactus Flower | `flower_cactus_flower` |
| `916` | `FlowerCornflower` | `flower_cornflower` | Cornflower | `flower_cornflower` |
| `917` | `FlowerDandelion` | `flower_dandelion` | Dandelion | `flower_dandelion` |
| `918` | `FlowerHeather` | `flower_heather` | Heather | `flower_heather` |
| `919` | `FlowerLilyOfTheValley` | `flower_lily_of_the_valley` | Lily of the Valley | `flower_lily_of_the_valley` |
| `920` | `FlowerLupine` | `flower_lupine` | Lupine | `flower_lupine` |
| `921` | `FlowerMothOrchid` | `flower_moth_orchid` | Moth Orchid | `flower_moth_orchid` |
| `922` | `FlowerOxeyeDaisy` | `flower_oxeye_daisy` | Oxeye Daisy | `flower_oxeye_daisy` |
| `923` | `FlowerPoppy` | `flower_poppy` | Poppy | `flower_poppy_base` |
| `924` | `FlowerBegoniaBody` | `flower_begonia_body` | Begonia | `flower_begonia_body` |
| `925` | `FlowerBegoniaTip` | `flower_begonia_tip` | Begonia | `flower_begonia_tip` |
| `926` | `FlowerFireweedBody` | `flower_fireweed_body` | Fireweed | `flower_fireweed_body` |
| `927` | `FlowerFireweedTip` | `flower_fireweed_tip` | Fireweed | `flower_fireweed_tip` |
| `928` | `FlowerGardeniaBody` | `flower_gardenia_body` | Gardenia | `flower_gardenia_body` |
| `929` | `FlowerGardeniaTip` | `flower_gardenia_tip` | Gardenia | `flower_gardenia_tip` |
| `930` | `FlowerGoldenrodBody` | `flower_goldenrod_body` | Goldenrod | `flower_goldenrod_body` |
| `931` | `FlowerGoldenrodTip` | `flower_goldenrod_tip` | Goldenrod | `flower_goldenrod_tip` |
| `932` | `FlowerHeliconiaBody` | `flower_heliconia_body` | Heliconia | `flower_heliconia_body` |
| `933` | `FlowerHeliconiaTip` | `flower_heliconia_tip` | Heliconia | `flower_heliconia_tip` |
| `934` | `FlowerHydrangeaBody` | `flower_hydrangea_body` | Hydrangea | `flower_hydrangea_body` |
| `935` | `FlowerHydrangeaTip` | `flower_hydrangea_tip` | Hydrangea | `flower_hydrangea_tip` |
| `936` | `FlowerLilacBody` | `flower_lilac_body` | Lilac | `flower_lilac_body` |
| `937` | `FlowerLilacTip` | `flower_lilac_tip` | Lilac | `flower_lilac_tip` |
| `938` | `FlowerMartagonLilyBody` | `flower_martagon_lily_body` | Martagon Lily | `flower_martagon_lily_body` |
| `939` | `FlowerMartagonLilyTip` | `flower_martagon_lily_tip` | Martagon Lily | `flower_martagon_lily_tip` |
| `940` | `FlowerPeonyBody` | `flower_peony_body` | Peony | `flower_peony_body` |
| `941` | `FlowerPeonyTip` | `flower_peony_tip` | Peony | `flower_peony_tip` |
| `942` | `FlowerRoseBushBody` | `flower_rose_bush_body` | Rose Bush | `flower_rose_bush_body` |
| `943` | `FlowerRoseBushTip` | `flower_rose_bush_tip` | Rose Bush | `flower_rose_bush_tip` |
| `944` | `FlowerSnapdragonBody` | `flower_snapdragon_body` | Snapdragon | `flower_snapdragon_body` |
| `945` | `FlowerSnapdragonTip` | `flower_snapdragon_tip` | Snapdragon | `flower_snapdragon_tip` |
| `1002` | `FlowerPinkPetals` | `flower_pink_petals` | Pink Petals | `flower_pink_petals` |
| `1003` | `FlowerWildflowers` | `flower_wildflowers` | Wildflowers | `flower_wildflowers` |
| `1004` | `FlowerForgetMeNot` | `flower_forget_me_not` | Forget-Me-Not | `flower_forget_me_not` |
| `1005` | `FlowerWallRose` | `flower_wall_rose` | Wall Rose | `flower_wall_rose` |
| `1006` | `FlowerWallWisteria` | `flower_wall_wisteria` | Wall Wisteria | `flower_wall_wisteria` |

---

## 10. Agriculture: Wild & Cultivated Crops (`crops`) — 102 Entries

Wild crop patches, bamboo, sugarcane (3D upper-only leaves with collision), cultivated 3D multi-stage crops, stems, hanging fruits, cocoa, and coconuts.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `309` | `WildBambooSapling` | `wild_bamboo_sapling` | Bamboo Sapling | `wild_bamboo_sapling` |
| `310` | `WildBambooStalk` | `wild_bamboo_stalk` | Bamboo | `wild_bamboo_stalk` |
| `311` | `WildCactus` | `wild_cactus` | Cactus | `wild_cactus_side` |
| `312` | `WildSugarCaneBody` | `wild_sugar_cane_body` | Sugar Cane | `wild_sugar_cane_body` |
| `313` | `WildSugarCaneTip` | `wild_sugar_cane_tip` | Sugar Cane | `wild_sugar_cane_tip` |
| `314` | `WildBeetroots` | `wild_crops_beetroots` | Wild Beetroots | `wild_crops_beetroots` |
| `315` | `WildBeetrootsBase` | `wild_crops_beetroots_base` | Wild Beetroots | `wild_crops_beetroots_base` |
| `316` | `WildCabbages` | `wild_crops_cabbages` | Wild Cabbages | `wild_crops_cabbages` |
| `317` | `WildCabbageBase` | `wild_crops_cabbage_base` | Wild Cabbages | `wild_crops_cabbage_base` |
| `318` | `WildCabbageLeaf` | `wild_crops_cabbage_leaf` | Wild Cabbages | `wild_crops_cabbage_leaf` |
| `319` | `WildCarrots` | `wild_crops_carrots` | Wild Carrots | `wild_crops_carrots` |
| `320` | `WildOnions` | `wild_crops_onions` | Wild Onions | `wild_crops_onions` |
| `321` | `WildOnionBase` | `wild_crops_onion_base` | Wild Onions | `wild_crops_onion_base` |
| `322` | `WildOnionLeaf` | `wild_crops_onion_leaf` | Wild Onions | `wild_crops_onion_leaf` |
| `323` | `WildPotatoes` | `wild_crops_potatoes` | Wild Potatoes | `wild_crops_potatoes` |
| `324` | `WildPotatoBase` | `wild_crops_potato_base` | Wild Potatoes | `wild_crops_potato_base` |
| `325` | `WildPotatoLeaf` | `wild_crops_potato_leaf` | Wild Potatoes | `wild_crops_potato_leaf` |
| `326` | `WildRiceBody` | `wild_crops_rice_body` | Wild Rice | `wild_crops_rice_body` |
| `327` | `WildRiceTip` | `wild_crops_rice_tip` | Wild Rice | `wild_crops_rice_tip` |
| `328` | `WildTomatoes` | `wild_crops_tomatoes` | Wild Tomatoes | `wild_crops_tomatoes` |
| `329` | `WildWheat` | `wild_crops_wheat` | Wild Wheat | `wild_crops_wheat` |
| `330` | `MelonBlock` | `crops_melon` | Watermelon | `crops_watermelon_side` |
| `331` | `PumpkinBlock` | `crops_pumpkin` | Pumpkin | `crops_pumpkin_side` |
| `332` | `CropCocoaStage0` | `crops_cocoa_stage0` | Cocoa Pod | `crops_cocoa_stage0` |
| `333` | `CropCocoaStage1` | `crops_cocoa_stage1` | Cocoa Pod | `crops_cocoa_stage1` |
| `334` | `CropCocoaStage2` | `crops_cocoa_stage2` | Cocoa Pod | `crops_cocoa_stage2` |
| `335` | `CropCoconutStage1` | `crops_coconut_hanging_stage1` | Coconut | `crops_coconut_hanging_stage1` |
| `336` | `CropCoconutStage2` | `crops_coconut_hanging_stage2` | Coconut | `crops_coconut_hanging_stage2` |
| `337` | `CropCoconutStage3` | `crops_coconut_hanging_stage3` | Coconut | `crops_coconut_hanging_stage3` |
| `338` | `CropBeetroot` | `crops_beetroot` | Beetroots | `crops_beetroot` |
| `339` | `CropBeetrootsBase` | `crops_beetroots_base` | Beetroots | `crops_beetroots_base` |
| `340` | `CropBeetrootsStage0` | `crops_beetroots_stage0` | Beetroots | `crops_beetroots_stage0` |
| `341` | `CropBeetrootsStage1` | `crops_beetroots_stage1` | Beetroots | `crops_beetroots_stage1` |
| `342` | `CropBeetrootsStage2` | `crops_beetroots_stage2` | Beetroots | `crops_beetroots_stage2` |
| `343` | `CropBeetrootsStage3` | `crops_beetroots_stage3` | Beetroots | `crops_beetroots_stage3` |
| `344` | `CropBuddingTomatoesStage0` | `crops_budding_tomatoes_stage0` | Tomatoes | `crops_budding_tomatoes_stage0` |
| `345` | `CropBuddingTomatoesStage1` | `crops_budding_tomatoes_stage1` | Tomatoes | `crops_budding_tomatoes_stage1` |
| `346` | `CropBuddingTomatoesStage2` | `crops_budding_tomatoes_stage2` | Tomatoes | `crops_budding_tomatoes_stage2` |
| `347` | `CropBuddingTomatoesStage3` | `crops_budding_tomatoes_stage3` | Tomatoes | `crops_budding_tomatoes_stage3` |
| `348` | `CropCabbage` | `crops_cabbage` | Cabbages | `crops_cabbage` |
| `349` | `CropCabbageBase` | `crops_cabbage_base` | Cabbages | `crops_cabbage_base` |
| `350` | `CropCabbageBaseLeafs` | `crops_cabbage_base_leafs` | Cabbages | `crops_cabbage_base_leafs` |
| `351` | `CropCabbagesStage0` | `crops_cabbages_stage0` | Cabbages | `crops_cabbages_stage0` |
| `352` | `CropCabbagesStage1` | `crops_cabbages_stage1` | Cabbages | `crops_cabbages_stage1` |
| `353` | `CropCabbagesStage2` | `crops_cabbages_stage2` | Cabbages | `crops_cabbages_stage2` |
| `354` | `CropCabbagesStage3` | `crops_cabbages_stage3` | Cabbages | `crops_cabbages_stage3` |
| `355` | `CropCarrot` | `crops_carrot` | Carrots | `crops_carrot` |
| `356` | `CropCarrotsStage0` | `crops_carrots_stage0` | Carrots | `crops_carrots_stage0` |
| `357` | `CropCarrotsStage1` | `crops_carrots_stage1` | Carrots | `crops_carrots_stage1` |
| `358` | `CropCarrotsStage2` | `crops_carrots_stage2` | Carrots | `crops_carrots_stage2` |
| `359` | `CropCarrotsStage3` | `crops_carrots_stage3` | Carrots | `crops_carrots_stage3` |
| `360` | `CropOnion` | `crops_onion` | Onions | `crops_onion` |
| `361` | `CropOnionBase` | `crops_onion_base` | Onions | `crops_onion_base` |
| `362` | `CropOnionsStage0` | `crops_onions_stage0` | Onions | `crops_onions_stage0` |
| `363` | `CropOnionsStage1` | `crops_onions_stage1` | Onions | `crops_onions_stage1` |
| `364` | `CropOnionsStage2` | `crops_onions_stage2` | Onions | `crops_onions_stage2` |
| `365` | `CropOnionsStage3` | `crops_onions_stage3` | Onions | `crops_onions_stage3` |
| `366` | `CropPotato` | `crops_potato` | Potatoes | `crops_potato` |
| `367` | `CropPotatoesBase` | `crops_potatoes_base` | Potatoes | `crops_potatoes_base` |
| `368` | `CropPotatoesStage0` | `crops_potatoes_stage0` | Potatoes | `crops_potatoes_stage0` |
| `369` | `CropPotatoesStage1` | `crops_potatoes_stage1` | Potatoes | `crops_potatoes_stage1` |
| `370` | `CropPotatoesStage2` | `crops_potatoes_stage2` | Potatoes | `crops_potatoes_stage2` |
| `371` | `CropPotatoesStage3` | `crops_potatoes_stage3` | Potatoes | `crops_potatoes_stage3` |
| `372` | `CropPumpkinStemAttached` | `crops_pumpkin_stem_attached` | Pumpkin Stem | `crops_pumpkin_stem_attached` |
| `373` | `CropPumpkinStemStage0` | `crops_pumpkin_stem_stage0` | Pumpkin Stem | `crops_pumpkin_stem_stage0` |
| `374` | `CropPumpkinStemStage1` | `crops_pumpkin_stem_stage1` | Pumpkin Stem | `crops_pumpkin_stem_stage1` |
| `375` | `CropPumpkinStemStage2` | `crops_pumpkin_stem_stage2` | Pumpkin Stem | `crops_pumpkin_stem_stage2` |
| `376` | `CropRicePaniclesStage0` | `crops_rice_panicles_stage0` | Rice | `crops_rice_panicles_stage0` |
| `377` | `CropRicePaniclesStage1` | `crops_rice_panicles_stage1` | Rice | `crops_rice_panicles_stage1` |
| `378` | `CropRicePaniclesStage2` | `crops_rice_panicles_stage2` | Rice | `crops_rice_panicles_stage2` |
| `379` | `CropRicePaniclesStage3` | `crops_rice_panicles_stage3` | Rice | `crops_rice_panicles_stage3` |
| `380` | `CropRiceStage0` | `crops_rice_stage0` | Rice | `crops_rice_stage0` |
| `381` | `CropRiceStage1` | `crops_rice_stage1` | Rice | `crops_rice_stage1` |
| `382` | `CropRiceStage2` | `crops_rice_stage2` | Rice | `crops_rice_stage2` |
| `383` | `CropRiceStage3` | `crops_rice_stage3` | Rice | `crops_rice_stage3` |
| `384` | `CropRiceSupporting` | `crops_rice_supporting` | Rice | `crops_rice_supporting` |
| `385` | `CropTomato` | `crops_tomato` | Tomatoes | `crops_tomato` |
| `386` | `CropTomatoBase` | `crops_tomato_base` | Tomatoes | `crops_tomato_base` |
| `387` | `CropTomatoesStage0` | `crops_tomatoes_stage0` | Tomatoes | `crops_tomatoes_stage0` |
| `388` | `CropTomatoesStage1` | `crops_tomatoes_stage1` | Tomatoes | `crops_tomatoes_stage1` |
| `389` | `CropTomatoesStage2` | `crops_tomatoes_stage2` | Tomatoes | `crops_tomatoes_stage2` |
| `390` | `CropTomatoesStage3` | `crops_tomatoes_stage3` | Tomatoes | `crops_tomatoes_stage3` |
| `391` | `CropMelonStemAttached` | `crops_melon_stem_attached` | Watermelon Stem | `crops_watermelon_stem_attached` |
| `392` | `CropMelonStemStage0` | `crops_melon_stem_stage0` | Watermelon Stem | `crops_watermelon_stem_stage0` |
| `393` | `CropMelonStemStage1` | `crops_melon_stem_stage1` | Watermelon Stem | `crops_watermelon_stem_stage1` |
| `394` | `CropMelonStemStage2` | `crops_melon_stem_stage2` | Watermelon Stem | `crops_watermelon_stem_stage2` |
| `395` | `CropWheatStage0` | `crops_wheat_stage0` | Wheat | `crops_wheat_stage0` |
| `396` | `CropWheatStage1` | `crops_wheat_stage1` | Wheat | `crops_wheat_stage1` |
| `397` | `CropWheatStage2` | `crops_wheat_stage2` | Wheat | `crops_wheat_stage2` |
| `398` | `CropWheatStage3` | `crops_wheat_stage3` | Wheat | `crops_wheat_stage3` |
| `748` | `CropHangingAppleStage1` | `crops_hanging_apple_stage1` | Apple | `crops_hanging_apple` |
| `749` | `CropHangingAppleStage2` | `crops_hanging_apple_stage2` | Apple | `crops_hanging_apple` |
| `750` | `CropHangingAppleStage3` | `crops_hanging_apple_stage3` | Apple | `crops_hanging_apple` |
| `751` | `CropHangingLemonStage1` | `crops_hanging_lemon_stage1` | Lemon | `crops_hanging_lemon` |
| `752` | `CropHangingLemonStage2` | `crops_hanging_lemon_stage2` | Lemon | `crops_hanging_lemon` |
| `753` | `CropHangingLemonStage3` | `crops_hanging_lemon_stage3` | Lemon | `crops_hanging_lemon` |
| `754` | `CropHangingOrangeStage1` | `crops_hanging_orange_stage1` | Orange | `crops_hanging_orange` |
| `755` | `CropHangingOrangeStage2` | `crops_hanging_orange_stage2` | Orange | `crops_hanging_orange` |
| `756` | `CropHangingOrangeStage3` | `crops_hanging_orange_stage3` | Orange | `crops_hanging_orange` |
| `764` | `CropHangingPearStage1` | `crops_hanging_pear_stage1` | Pear | `crops_hanging_pear` |
| `765` | `CropHangingPearStage2` | `crops_hanging_pear_stage2` | Pear | `crops_hanging_pear` |
| `766` | `CropHangingPearStage3` | `crops_hanging_pear_stage3` | Pear | `crops_hanging_pear` |

---

## 11. Organics, Fossils, Slimes & Nests (`organics`) — 31 Entries

Bone/flesh/fur/honey/jelly/poop blocks, cobwebs (full, arched, floor, hanging), fossils, slimes, ant hills, and 3D recessed nests.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `399` | `BoneBlock` | `organic_bone` | Bone Block | `organic_bone_side` |
| `400` | `FleshBlock` | `organic_flesh` | Flesh Block | `organic_flesh_side` |
| `401` | `FurBlock` | `organic_fur` | Fur Block | `organic_fur_side` |
| `402` | `HoneyBlock` | `organic_honey` | Honey Block | `organic_honey` |
| `403` | `JellyBlock` | `organic_jelly` | Jelly Block | `organic_jelly` |
| `404` | `Cobweb` | `organic_cobweb` | Cobweb | `organic_cobweb` |
| `405` | `CobwebArch` | `organic_cobweb_arch` | Arched Cobweb | `organic_cobweb_arch` |
| `406` | `CobwebFloor` | `organic_cobweb_floor` | Floor Cobweb | `organic_cobweb_floor` |
| `407` | `CobwebHanging` | `organic_cobweb_hanging` | Hanging Cobweb | `organic_cobweb_hanging_tip` |
| `771` | `CobwebHangingBody` | `organic_cobweb_hanging_body` | Hanging Cobweb | `organic_cobweb_hanging_body` |
| `772` | `VegeHangingVinesTip` | `vege_hanging_vines_tip` | Hanging Vines | `vege_hanging_vines_tip` |
| `773` | `VegeHangingVinesBody` | `vege_hanging_vines_body` | Hanging Vines | `vege_hanging_vines_body` |
| `774` | `DecoIronChain` | `deco_iron_chain` | Iron Chain | `deco_iron_chain` |
| `775` | `DecoIronLantern` | `deco_iron_lantern` | Iron Lantern | `deco_iron_lantern` |
| `776` | `DecoGravestone` | `deco_gravestone` | Gravestone | `deco_gravestone` |
| `777` | `CrystalQuartzSolid` | `crystal_solid_quartz` | Quartz Block | `crystal_solid_quartz` |
| `778` | `CrystalQuartzCluster` | `crystal_cluster_quartz` | Quartz Cluster | `crystal_cluster_quartz` |
| `779` | `CrystalQuartzGlinted` | `crystal_glinted_cluster_quartz` | Glinted Quartz Cluster | `crystal_glinted_cluster_quartz` |
| `780` | `CraftAlchemyPaper` | `craft_alchemy_paper` | Alchemy Paper | `craft_alchemy_paper` |
| `781` | `CraftPaper` | `craft_paper` | Paper | `craft_paper` |
| `782` | `CraftDyeBlack` | `craft_dye_black` | Black Dye | `craft_dye_black` |
| `783` | `CraftDyeBlue` | `craft_dye_blue` | Blue Dye | `craft_dye_blue` |
| `784` | `CraftDyeGreen` | `craft_dye_green` | Green Dye | `craft_dye_green` |
| `785` | `CraftDyeOrange` | `craft_dye_orange` | Orange Dye | `craft_dye_orange` |
| `786` | `CraftDyePink` | `craft_dye_pink` | Pink Dye | `craft_dye_pink` |
| `787` | `CraftDyePurple` | `craft_dye_purple` | Purple Dye | `craft_dye_purple` |
| `788` | `CraftDyeRed` | `craft_dye_red` | Red Dye | `craft_dye_red` |
| `789` | `CraftDyeWhite` | `craft_dye_white` | White Dye | `craft_dye_white` |
| `790` | `CraftDyeYellow` | `craft_dye_yellow` | Yellow Dye | `craft_dye_yellow` |
| `791` | `CraftRuneArcane` | `craft_rune_arcane` | Arcane Rune | `craft_rune_arcane` |
| `792` | `CraftRuneBlood` | `craft_rune_blood` | Blood Rune | `craft_rune_blood` |
| `793` | `CraftRuneFire` | `craft_rune_fire` | Fire Rune | `craft_rune_fire` |
| `794` | `CraftRuneFrost` | `craft_rune_frost` | Frost Rune | `craft_rune_frost` |
| `795` | `CraftRuneLightning` | `craft_rune_lightning` | Lightning Rune | `craft_rune_lightning` |
| `796` | `CraftRuneNature` | `craft_rune_nature` | Nature Rune | `craft_rune_nature` |
| `797` | `DropCrystalQuartzShard` | `drop_crystal_quartz_shard` | Quartz Shard | `drop_crystal_quartz_shard` |
| `798` | `EquipNecklaceDiamond` | `equip_necklace_diamond` | Diamond Necklace | `equip_necklace_diamond` |
| `799` | `EquipNecklaceEmerald` | `equip_necklace_emerald` | Emerald Necklace | `equip_necklace_emerald` |
| `800` | `EquipNecklaceJade` | `equip_necklace_jade` | Jade Necklace | `equip_necklace_jade` |
| `801` | `EquipNecklaceRuby` | `equip_necklace_ruby` | Ruby Necklace | `equip_necklace_ruby` |
| `802` | `EquipNecklaceSapphire` | `equip_necklace_sapphire` | Sapphire Necklace | `equip_necklace_sapphire` |
| `803` | `EquipNecklaceTopaz` | `equip_necklace_topaz` | Topaz Necklace | `equip_necklace_topaz` |
| `804` | `EquipRingDiamond` | `equip_ring_diamond` | Diamond Ring | `equip_ring_diamond` |
| `805` | `EquipRingEmerald` | `equip_ring_emerald` | Emerald Ring | `equip_ring_emerald` |
| `806` | `EquipRingJade` | `equip_ring_jade` | Jade Ring | `equip_ring_jade` |
| `807` | `EquipRingRuby` | `equip_ring_ruby` | Ruby Ring | `equip_ring_ruby` |
| `808` | `EquipRingSapphire` | `equip_ring_sapphire` | Sapphire Ring | `equip_ring_sapphire` |
| `809` | `EquipRingTopaz` | `equip_ring_topaz` | Topaz Ring | `equip_ring_topaz` |
| `810` | `LootCoinCopper` | `loot_coin_copper` | Copper Coin | `loot_coin_copper` |
| `811` | `LootCoinSilver` | `loot_coin_silver` | Silver Coin | `loot_coin_silver` |
| `812` | `LootCoinGold` | `loot_coin_gold` | Gold Coin | `loot_coin_gold` |
| `813` | `ToolPaintBrushBlack` | `tool_paint_brush_black` | Black Paint Brush | `tool_paint_brush_black` |
| `814` | `ToolPaintBrushWhite` | `tool_paint_brush_white` | White Paint Brush | `tool_paint_brush_white` |
| `815` | `ToolPouch` | `tool_pouch` | Pouch | `tool_pouch` |
| `816` | `ToolStaffNovice` | `tool_staff_novice` | Novice Staff | `tool_staff_novice` |
| `817` | `ToolStaffAmethyst` | `tool_staff_amethyst` | Amethyst Staff | `tool_staff_amethyst` |
| `818` | `ToolStaffAquamarine` | `tool_staff_aquamarine` | Aquamarine Staff | `tool_staff_aquamarine` |
| `819` | `ToolStaffCitrine` | `tool_staff_citrine` | Citrine Staff | `tool_staff_citrine` |
| `820` | `ToolStaffQuartz` | `tool_staff_quartz` | Quartz Staff | `tool_staff_quartz` |
| `821` | `ToolWandNovice` | `tool_wand_novice` | Novice Wand | `tool_wand_novice` |
| `822` | `ToolWandQuartz` | `tool_wand_quartz` | Quartz Wand | `tool_wand_quartz` |
| `408` | `PoopBlock` | `organic_poop_mass` | Poop Mass | `organic_poop_mass` |
| `895` | `PoopPile` | `organic_poop_pile` | Poop | `organic_poop_mass` |
| `892` | `OrganicPearlBlock` | `organic_pearl` | Pearl Block | `organic_pearl` |
| `978` | `FurCarpet` | `organic_fur_carpet` | Fur Carpet | `organic_fur_top` |
| `409` | `FossilAmber` | `organic_fossil_amber` | Amber Fossil | `organic_fossil_amber` |
| `410` | `FossilBitumen` | `organic_fossil_bitumen` | Bitumen Fossil | `organic_fossil_bitumen` |
| `411` | `FossilBones` | `organic_fossil_bones` | Bone Fossil | `organic_fossil_bones` |
| `412` | `FossilMatrix` | `organic_fossil_matrix` | Matrix Fossil | `organic_fossil_matrix` |
| `413` | `SlimeBlue` | `organic_slime_blue` | Blue Slime | `organic_slime_blue` |
| `414` | `SlimeGreen` | `organic_slime_green` | Green Slime | `organic_slime_green` |
| `415` | `SlimeRed` | `organic_slime_red` | Red Slime | `organic_slime_red` |
| `416` | `AntHill` | `nest_ant_hill` | Ant Hill | `nest_ant_hill` |
| `417` | `AntHillOpen` | `nest_ant_hill_open` | Open Ant Hill | `nest_ant_hill_open` |
| `418` | `BeeNest` | `nest_bee_nest` | Bee Nest | `nest_bee_nest_side` |
| `419` | `BirdNest` | `nest_bird_nest` | Bird Nest | `nest_bird_nest_side` |
| `420` | `HayNest` | `nest_hay_nest` | Hay Nest | `nest_hay_nest_side` |
| `876` | `NestSpider` | `nest_spider` | Spider Nest | `nest_spider_nest_side` |
| `877` | `NestTermiteMound` | `nest_termite_mound` | Termite Mound | `nest_termite_mound` |
| `878` | `NestTermiteMoundOpen` | `nest_termite_mound_open` | Termite Nest | `nest_termite_mound_open` |
| `879` | `NestAntSpire` | `nest_ant_spire` | Ant Hill Spire | `nest_ant_spire_tip` |
| `880` | `NestTermiteSpire` | `nest_termite_spire` | Termite Spire | `nest_termite_spire_tip` |

---

## 12. Bricks, Building Materials, Lighting & Decorations (`decorations`) — 78 Entries

Stone/clay/mud bricks, ceramics, dyed fabrics, plaster framing, shingles, wool, paths, 3D books, 3D buckets, explosives, campfires, candles & holders, pots, globes, lamps, and torches.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `421` | `AndesiteBricks` | `deco_andesite_bricks` | Andesite Bricks | `deco_andesite_bricks` |
| `422` | `ArgilliteBricks` | `deco_argillite_bricks` | Argillite Bricks | `deco_argillite_bricks` |
| `423` | `BasaltBricks` | `deco_basalt_bricks` | Basalt Bricks | `deco_basalt_bricks` |
| `424` | `ClayBricksBluish` | `deco_clay_bricks_bluish` | Bluish Clay Bricks | `deco_clay_bricks_bluish` |
| `425` | `ClayBricksReddish` | `deco_clay_bricks_reddish` | Reddish Clay Bricks | `deco_clay_bricks_reddish` |
| `426` | `GabbroBricks` | `deco_gabbro_bricks` | Gabbro Bricks | `deco_gabbro_bricks` |
| `427` | `GraniteBricks` | `deco_granite_bricks` | Granite Bricks | `deco_granite_bricks` |
| `428` | `KarstBricks` | `deco_karst_bricks` | Karst Bricks | `deco_karst_bricks` |
| `429` | `LimestoneBricks` | `deco_limestone_bricks` | Limestone Bricks | `deco_limestone_bricks` |
| `430` | `MarbleBricks` | `deco_marble_bricks` | Marble Bricks | `deco_marble_bricks` |
| `431` | `MudBricks` | `deco_mud_bricks` | Mud Bricks | `deco_mud_bricks` |
| `432` | `Ceramic` | `deco_ceramic` | Ceramic | `deco_ceramic` |
| `433` | `Fabric` | `deco_fabric` | Fabric | `deco_fabric` |
| `434` | `FabricBlack` | `deco_fabric_black` | Black Fabric | `deco_fabric_black` |
| `435` | `FabricBlue` | `deco_fabric_blue` | Blue Fabric | `deco_fabric_blue` |
| `436` | `FabricGreen` | `deco_fabric_green` | Green Fabric | `deco_fabric_green` |
| `437` | `FabricOrange` | `deco_fabric_orange` | Orange Fabric | `deco_fabric_orange` |
| `438` | `FabricPink` | `deco_fabric_pink` | Pink Fabric | `deco_fabric_pink` |
| `439` | `FabricPurple` | `deco_fabric_purple` | Purple Fabric | `deco_fabric_purple` |
| `440` | `FabricRed` | `deco_fabric_red` | Red Fabric | `deco_fabric_red` |
| `441` | `FabricYellow` | `deco_fabric_yellow` | Yellow Fabric | `deco_fabric_yellow` |
| `980` | `FabricCarpet` | `deco_fabric_carpet` | Fabric Carpet | `deco_fabric` |
| `981` | `FabricCarpetBlack` | `deco_fabric_black_carpet` | Black Fabric Carpet | `deco_fabric_black` |
| `982` | `FabricCarpetBlue` | `deco_fabric_blue_carpet` | Blue Fabric Carpet | `deco_fabric_blue` |
| `983` | `FabricCarpetGreen` | `deco_fabric_green_carpet` | Green Fabric Carpet | `deco_fabric_green` |
| `984` | `FabricCarpetOrange` | `deco_fabric_orange_carpet` | Orange Fabric Carpet | `deco_fabric_orange` |
| `985` | `FabricCarpetPink` | `deco_fabric_pink_carpet` | Pink Fabric Carpet | `deco_fabric_pink` |
| `986` | `FabricCarpetPurple` | `deco_fabric_purple_carpet` | Purple Fabric Carpet | `deco_fabric_purple` |
| `987` | `FabricCarpetRed` | `deco_fabric_red_carpet` | Red Fabric Carpet | `deco_fabric_red` |
| `988` | `FabricCarpetYellow` | `deco_fabric_yellow_carpet` | Yellow Fabric Carpet | `deco_fabric_yellow` |
| `442` | `Plaster` | `deco_plaster` | Plaster | `deco_plaster` |
| `443` | `PlasterFrame` | `deco_plaster_frame` | Plaster Frame | `deco_plaster_frame` |
| `444` | `PlasterFrameBraceL` | `deco_plaster_frame_brace_l` | Plaster Brace Left | `deco_plaster_frame_brace_l` |
| `445` | `PlasterFrameBraceR` | `deco_plaster_frame_brace_r` | Plaster Brace Right | `deco_plaster_frame_brace_r` |
| `446` | `PlasterFrameCross` | `deco_plaster_frame_cross` | Plaster Cross | `deco_plaster_frame_cross` |
| `447` | `Shingles` | `deco_shingles` | Shingles | `deco_shingles` |
| `448` | `Wool` | `deco_wool` | Wool | `deco_wool` |
| `979` | `WoolCarpet` | `deco_wool_carpet` | Wool Carpet | `deco_wool` |
| `449` | `PathDirty` | `deco_path_dirty` | Dirt Path | `deco_path_dirty` |
| `450` | `PathSandy` | `deco_path_sandy` | Sand Path | `deco_path_sandy` |
| `451` | `PathSnowy` | `deco_path_snowy` | Snow Path | `deco_path_snowy` |
| `452` | `DecoBook` | `deco_book_closed` | Book | `deco_book_closed` |
| `453` | `DecoBookOpen` | `deco_book_open` | Book | `deco_book_open` |
| `454` | `DecoBucketCeramic` | `deco_bucket_ceramic` | Ceramic Bucket | `deco_bucket_ceramic` |
| `455` | `DecoBucketIron` | `deco_bucket_iron` | Iron Bucket | `deco_bucket_iron` |
| `456` | `DecoBucketWood` | `deco_bucket_wood` | Wooden Bucket | `deco_bucket_wood` |
| `457` | `DecoExplosive` | `deco_throwable_explosives` | Explosive | `deco_throwable_explosives` |
| `458` | `Campfire` | `deco_campfire_lit` | Campfire | `deco_campfire` |
| `459` | `CampfireUnlit` | `deco_campfire` | Campfire | `deco_campfire` |
| `460` | `Candle` | `deco_candle` | Candle | `deco_candle` |
| `461` | `CandleLit` | `deco_candle_lit` | Candle | `deco_candle` |
| `462` | `CandleHolder` | `deco_candle_holder` | Candle Holder | `deco_candle_holder` |
| `463` | `CandleHolderLit` | `deco_candle_holder_lit` | Candle Holder | `deco_candle_holder` |
| `464` | `CeramicPot` | `deco_ceramic_pot` | Ceramic Pot | `deco_ceramic_pot_side` |
| `465` | `FlowerPot` | `deco_flower_pot` | Flower Pot | `deco_flower_pot` |
| `466` | `Globe` | `deco_globe` | Globe | `deco_globe_stand` |
| `467` | `LampWarm` | `deco_lamp_warm_on` | Warm Lamp | `deco_lamp_warm_side_on` |
| `468` | `LampWarmOff` | `deco_lamp_warm` | Warm Lamp | `deco_lamp_warm_side` |
| `469` | `LampCold` | `deco_lamp_cold_on` | Cold Lamp | `deco_lamp_cold_side_on` |
| `470` | `LampColdOff` | `deco_lamp_cold` | Cold Lamp | `deco_lamp_cold_side` |
| `471` | `LampBlue` | `deco_lamp_blue_on` | Blue Lamp | `deco_lamp_blue_side_on` |
| `472` | `LampBlueOff` | `deco_lamp_blue` | Blue Lamp | `deco_lamp_blue_side` |
| `473` | `LampGreen` | `deco_lamp_green_on` | Green Lamp | `deco_lamp_green_side_on` |
| `474` | `LampGreenOff` | `deco_lamp_green` | Green Lamp | `deco_lamp_green_side` |
| `475` | `LampRed` | `deco_lamp_red_on` | Red Lamp | `deco_lamp_red_side_on` |
| `476` | `LampRedOff` | `deco_lamp_red` | Red Lamp | `deco_lamp_red_side` |
| `477` | `TorchFire` | `deco_torch_fire` | Torch | `deco_torch_fire` |
| `478` | `TorchWarm` | `deco_torch_warm` | Warm Torch | `deco_torch_warm` |
| `479` | `TorchCold` | `deco_torch_cold` | Cold Torch | `deco_torch_cold` |
| `480` | `TorchBlue` | `deco_torch_blue` | Blue Torch | `deco_torch_blue` |
| `481` | `TorchGreen` | `deco_torch_green` | Green Torch | `deco_torch_green` |
| `482` | `TorchRed` | `deco_torch_red` | Red Torch | `deco_torch_red` |
| `890` | `DecoThatch` | `deco_thatch` | Thatch | `deco_thatch_side` |
| `891` | `DecoWicker` | `deco_wicker` | Wicker | `deco_wicker` |
| `855` | `FlowerPotLarge` | `deco_flower_pot_large` | Large Flower Pot | `deco_flower_pot_large` |

---

## 13. Utilities, Crates, Elements, Prototypes & Prefab Tools (`utilities`) — 34 Entries

Recessed barrels, bookshelves, empty & produce crates, hay/rice/straw bales, TNT, colored fires, and prototype test blocks.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `483` | `Barrel` | `util_barrel` | Barrel | `util_barrel_side` |
| `484` | `Bookshelf` | `util_bookshelf` | Bookshelf | `util_bookshelf_side` |
| `485` | `BookshelfEmpty` | `util_bookshelf_empty` | Empty Bookshelf | `util_bookshelf_side` |
| `486` | `CrateEmpty` | `util_crate_empty` | Empty Crate | `util_crate_side_empty` |
| `487` | `CrateBeetroot` | `util_crate_beetroot` | Beetroot Crate | `util_crate_side_beetroot` |
| `488` | `CrateCabbage` | `util_crate_cabbage` | Cabbage Crate | `util_crate_side_cabbage` |
| `489` | `CrateCarrot` | `util_crate_carrot` | Carrot Crate | `util_crate_side_carrot` |
| `490` | `CrateOnion` | `util_crate_onion` | Onion Crate | `util_crate_side_onion` |
| `491` | `CratePotato` | `util_crate_potato` | Potato Crate | `util_crate_side_potato` |
| `492` | `CrateTomato` | `util_crate_tomato` | Tomato Crate | `util_crate_side_tomato` |
| `493` | `HayBale` | `util_hay_bale` | Hay Bale | `util_hay_bale_side` |
| `494` | `RiceBale` | `util_rice_bale` | Rice Bale | `util_rice_bale_side` |
| `495` | `StrawBale` | `util_straw_bale` | Straw Bale | `util_straw_bale_side` |
| `496` | `Tnt` | `util_tnt` | TNT | `util_tnt_side` |
| `497` | `ElementFire` | `element_fire` | Fire | `element_fire` |
| `498` | `ElementBlueFire` | `element_blue_fire` | Blue Fire | `element_blue_fire` |
| `499` | `ElementGreenFire` | `element_green_fire` | Green Fire | `element_green_fire` |
| `500` | `ElementPurpleFire` | `element_purple_fire` | Purple Fire | `element_purple_fire` |
| `501` | `NullBlockPrototypeBlack` | `null_block_prototype_black` | Black Prototype | `null_block_prototype_black` |
| `502` | `NullBlockPrototypeBlue` | `null_block_prototype_blue` | Blue Prototype | `null_block_prototype_blue` |
| `503` | `NullBlockPrototypeGreen` | `null_block_prototype_green` | Green Prototype | `null_block_prototype_green` |
| `504` | `NullBlockPrototypeOrange` | `null_block_prototype_orange` | Orange Prototype | `null_block_prototype_orange` |
| `505` | `NullBlockPrototypePink` | `null_block_prototype_pink` | Pink Prototype | `null_block_prototype_pink` |
| `506` | `NullBlockPrototypePurple` | `null_block_prototype_purple` | Purple Prototype | `null_block_prototype_purple` |
| `507` | `NullBlockPrototypeRed` | `null_block_prototype_red` | Red Prototype | `null_block_prototype_red` |
| `508` | `NullBlockPrototypeWhite` | `null_block_prototype_white` | White Prototype | `null_block_prototype_white` |
| `509` | `NullBlockPrototypeYellow` | `null_block_prototype_yellow` | Yellow Prototype | `null_block_prototype_yellow` |
| `744` | `CrateApple` | `util_crate_apple` | Apple Crate | `util_crate_side_apple` |
| `745` | `CrateLemon` | `util_crate_lemon` | Lemon Crate | `util_crate_side_lemon` |
| `746` | `CrateOrange` | `util_crate_orange` | Orange Crate | `util_crate_side_orange` |
| `747` | `CratePear` | `util_crate_pear` | Pear Crate | `util_crate_side_pear` |
| `768` | `PrefabAnchor` | `prefab_anchor` | Prefab Anchor | `prefab_anchor` |
| `769` | `PrefabVoid` | `prefab_void` | Prefab Void | `prefab_void` |
| `770` | `PrefabSocket` | `prefab_socket` | Prefab Socket | `prefab_socket` |

---

## 14. Crafting Materials & Drops (`materials`) — 112 Entries

Processed crafting intermediates, ingots, bricks, powders, seeds, gems, raw ore drops, organic drops, and plant fibers.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `510` | `CraftArrow` | `craft_arrow` | Craft Arrow | `craft_arrow` |
| `511` | `CraftBoneMeal` | `craft_bone_meal` | Craft Bone Meal | `craft_bone_meal` |
| `512` | `CraftBowl` | `craft_bowl` | Craft Bowl | `craft_bowl` |
| `513` | `CraftCeramicClump` | `craft_ceramic_clump` | Craft Ceramic Clump | `craft_ceramic_clump` |
| `514` | `CraftCharcoal` | `craft_charcoal` | Craft Charcoal | `craft_charcoal` |
| `515` | `CraftClayBrickBluish` | `craft_clay_brick_bluish` | Craft Clay Brick Bluish | `craft_clay_brick_bluish` |
| `516` | `CraftClayBrickReddish` | `craft_clay_brick_reddish` | Craft Clay Brick Reddish | `craft_clay_brick_reddish` |
| `517` | `CraftCocoaBeans` | `craft_cocoa_beans` | Craft Cocoa Beans | `craft_cocoa_beans` |
| `518` | `CraftDriedAlgae` | `craft_dried_algae` | Craft Dried Algae | `craft_dried_algae` |
| `519` | `CraftGlassBottle` | `craft_glass_bottle` | Craft Glass Bottle | `craft_glass_bottle` |
| `520` | `CraftGlassJar` | `craft_glass_jar` | Craft Glass Jar | `craft_glass_jar` |
| `521` | `CraftIngotCopper` | `craft_ingot_copper` | Craft Ingot Copper | `craft_ingot_copper` |
| `522` | `CraftIngotGold` | `craft_ingot_gold` | Craft Ingot Gold | `craft_ingot_gold` |
| `523` | `CraftIngotIron` | `craft_ingot_iron` | Craft Ingot Iron | `craft_ingot_iron` |
| `524` | `CraftIngotSilver` | `craft_ingot_silver` | Craft Ingot Silver | `craft_ingot_silver` |
| `525` | `CraftIngotTungsten` | `craft_ingot_tungsten` | Craft Ingot Tungsten | `craft_ingot_tungsten` |
| `526` | `CraftIngotZinc` | `craft_ingot_zinc` | Craft Ingot Zinc | `craft_ingot_zinc` |
| `527` | `CraftIronHook` | `craft_iron_hook` | Craft Iron Hook | `craft_iron_hook` |
| `528` | `CraftPlantString` | `craft_plant_string` | Craft Plant String | `craft_plant_string` |
| `529` | `CraftRice` | `craft_rice` | Craft Rice | `craft_rice` |
| `530` | `CraftString` | `craft_string` | Craft String | `craft_string` |
| `531` | `CraftSugar` | `craft_sugar` | Craft Sugar | `craft_sugar` |
| `532` | `CraftSulfurPowder` | `craft_sulfur_powder` | Craft Sulfur Powder | `craft_sulfur_powder` |
| `533` | `CraftUraniumRod` | `craft_uranium_rod` | Craft Uranium Rod | `craft_uranium_rod` |
| `534` | `CraftWheatFlour` | `craft_wheat_flour` | Craft Wheat Flour | `craft_wheat_flour` |
| `535` | `DropAquaAlgaeBullwhip` | `drop_aqua_algae_bullwhip` | Drop Aqua Algae Bullwhip | `drop_aqua_algae_bullwhip` |
| `536` | `DropAquaAlgaeDelesseria` | `drop_aqua_algae_delesseria` | Drop Aqua Algae Delesseria | `drop_aqua_algae_delesseria` |
| `537` | `DropAquaAlgaeKelp` | `drop_aqua_algae_kelp` | Drop Aqua Algae Kelp | `drop_aqua_algae_kelp` |
| `538` | `DropAquaAlgaeSargassum` | `drop_aqua_algae_sargassum` | Drop Aqua Algae Sargassum | `drop_aqua_algae_sargassum` |
| `539` | `DropBone` | `drop_bone` | Drop Bone | `drop_bone` |
| `540` | `DropClayBallBluish` | `drop_clay_ball_bluish` | Drop Clay Ball Bluish | `drop_clay_ball_bluish` |
| `541` | `DropClayBallReddish` | `drop_clay_ball_reddish` | Drop Clay Ball Reddish | `drop_clay_ball_reddish` |
| `542` | `DropCoconut` | `drop_coconut` | Drop Coconut | `drop_coconut` |
| `543` | `DropCrystalAmethystShard` | `drop_crystal_amethyst_shard` | Drop Crystal Amethyst Shard | `drop_crystal_amethyst_shard` |
| `544` | `DropCrystalAquamarineShard` | `drop_crystal_aquamarine_shard` | Drop Crystal Aquamarine Shard | `drop_crystal_aquamarine_shard` |
| `545` | `DropCrystalCitrineShard` | `drop_crystal_citrine_shard` | Drop Crystal Citrine Shard | `drop_crystal_citrine_shard` |
| `546` | `DropEgg` | `drop_egg` | Drop Egg | `drop_egg` |
| `547` | `DropFeather` | `drop_feather` | Drop Feather | `drop_feather` |
| `548` | `DropFishBones` | `drop_fish_bones` | Drop Fish Bones | `drop_fish_bones` |
| `549` | `DropGemDiamond` | `drop_gem_diamond` | Drop Gem Diamond | `drop_gem_diamond` |
| `550` | `DropGemEmerald` | `drop_gem_emerald` | Drop Gem Emerald | `drop_gem_emerald` |
| `551` | `DropGemJade` | `drop_gem_jade` | Drop Gem Jade | `drop_gem_jade` |
| `552` | `DropGemRuby` | `drop_gem_ruby` | Drop Gem Ruby | `drop_gem_ruby` |
| `553` | `DropGemSapphire` | `drop_gem_sapphire` | Drop Gem Sapphire | `drop_gem_sapphire` |
| `554` | `DropGemTopaz` | `drop_gem_topaz` | Drop Gem Topaz | `drop_gem_topaz` |
| `555` | `DropGrassClump` | `drop_grass_clump` | Drop Grass Clump | `drop_grass_clump` |
| `556` | `DropHoneycomb` | `drop_honeycomb` | Drop Honeycomb | `drop_honeycomb` |
| `557` | `DropJelly` | `drop_jelly` | Drop Jelly | `drop_jelly` |
| `558` | `DropLeather` | `drop_leather` | Drop Leather | `drop_leather` |
| `559` | `DropMudClump` | `drop_mud_clump` | Drop Mud Clump | `drop_mud_clump` |
| `560` | `DropPlantFiber` | `drop_plant_fiber` | Drop Plant Fiber | `drop_plant_fiber` |
| `561` | `DropPoop` | `item_poop` | Poop | `item_poop` |
| `562` | `DropRabbitFoot` | `drop_rabbit_foot` | Drop Rabbit Foot | `drop_rabbit_foot` |
| `563` | `DropRawCoal` | `drop_raw_coal` | Drop Raw Coal | `drop_raw_coal` |
| `564` | `DropRawCopper` | `drop_raw_copper` | Drop Raw Copper | `drop_raw_copper` |
| `565` | `DropRawGold` | `drop_raw_gold` | Drop Raw Gold | `drop_raw_gold` |
| `566` | `DropRawIron` | `drop_raw_iron` | Drop Raw Iron | `drop_raw_iron` |
| `567` | `DropRawSilver` | `drop_raw_silver` | Drop Raw Silver | `drop_raw_silver` |
| `568` | `DropRawSulfur` | `drop_raw_sulfur` | Drop Raw Sulfur | `drop_raw_sulfur` |
| `569` | `DropRawTungsten` | `drop_raw_tungsten` | Drop Raw Tungsten | `drop_raw_tungsten` |
| `570` | `DropRawUranium` | `drop_raw_uranium` | Drop Raw Uranium | `drop_raw_uranium` |
| `571` | `DropRawZinc` | `drop_raw_zinc` | Drop Raw Zinc | `drop_raw_zinc` |
| `572` | `DropRicePanicle` | `drop_rice_panicle` | Drop Rice Panicle | `drop_rice_panicle` |
| `573` | `DropSeedBeetroot` | `drop_seed_beetroot` | Drop Seed Beetroot | `drop_seed_beetroot` |
| `574` | `DropSeedCabbage` | `drop_seed_cabbage` | Drop Seed Cabbage | `drop_seed_cabbage` |
| `575` | `DropSeedMelon` | `drop_seed_melon` | Drop Seed Melon | `drop_seed_melon` |
| `576` | `DropSeedPumpkin` | `drop_seed_pumpkin` | Drop Seed Pumpkin | `drop_seed_pumpkin` |
| `577` | `DropSeedTomato` | `drop_seed_tomato` | Drop Seed Tomato | `drop_seed_tomato` |
| `578` | `DropSeedWheat` | `drop_seed_wheat` | Drop Seed Wheat | `drop_seed_wheat` |
| `579` | `DropSlimeBallBlue` | `drop_slime_ball_blue` | Drop Slime Ball Blue | `drop_slime_ball_blue` |
| `580` | `DropSlimeBallGreen` | `drop_slime_ball_green` | Drop Slime Ball Green | `drop_slime_ball_green` |
| `581` | `DropSlimeBallRed` | `drop_slime_ball_red` | Drop Slime Ball Red | `drop_slime_ball_red` |
| `582` | `DropSnowPile` | `drop_snow_pile` | Drop Snow Pile | `drop_snow_pile` |
| `583` | `DropArcticMossClump` | `drop_arctic_moss_clump` | Arctic Moss Clump | `drop_arctic_moss_clump` |
| `584` | `DropMossClump` | `drop_moss_clump` | Moss Clump | `drop_moss_clump` |
| `904` | `DropSandCommonPile` | `drop_sand_common_pile` | Common Sand Pile | `drop_sand_common_pile` |
| `905` | `DropSandDunePile` | `drop_sand_dune_pile` | Dune Sand Pile | `drop_sand_dune_pile` |
| `906` | `DropSandRedPile` | `drop_sand_red_pile` | Red Sand Pile | `drop_sand_red_pile` |
| `907` | `DropSandWhitePile` | `drop_sand_white_pile` | White Sand Pile | `drop_sand_white_pile` |
| `585` | `DropStick` | `drop_stick` | Drop Stick | `drop_stick` |
| `586` | `DropSugarCane` | `drop_sugar_cane` | Drop Sugar Cane | `drop_sugar_cane` |
| `587` | `DropTundraGrassClump` | `drop_tundra_grass_clump` | Drop Tundra Grass Clump | `drop_tundra_grass_clump` |
| `588` | `DropWheat` | `drop_wheat` | Drop Wheat | `drop_wheat` |
| `589` | `DropWorm` | `drop_worm` | Drop Worm | `drop_worm` |
| `894` | `DropPearl` | `drop_pearl` | Pearl | `drop_pearl` |
| `845` | `CraftFabric` | `craft_fabric` | Fabric | `craft_fabric` |
| `846` | `CraftFabricBlack` | `craft_fabric_black` | Black Fabric | `craft_fabric_black` |
| `847` | `CraftFabricBlue` | `craft_fabric_blue` | Blue Fabric | `craft_fabric_blue` |
| `848` | `CraftFabricGreen` | `craft_fabric_green` | Green Fabric | `craft_fabric_green` |
| `849` | `CraftFabricOrange` | `craft_fabric_orange` | Orange Fabric | `craft_fabric_orange` |
| `850` | `CraftFabricPink` | `craft_fabric_pink` | Pink Fabric | `craft_fabric_pink` |
| `851` | `CraftFabricPurple` | `craft_fabric_purple` | Purple Fabric | `craft_fabric_purple` |
| `852` | `CraftFabricRed` | `craft_fabric_red` | Red Fabric | `craft_fabric_red` |
| `853` | `CraftFabricYellow` | `craft_fabric_yellow` | Yellow Fabric | `craft_fabric_yellow` |

---

## 15. Equipment, Armor, Rings & Necklaces (`equipment`) — 24 Entries

Copper and iron armor pieces, quivers, and metal rings/necklaces.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `590` | `EquipCopperBoots` | `equip_copper_boots` | Equip Copper Boots | `equip_copper_boots` |
| `591` | `EquipCopperChestplate` | `equip_copper_chestplate` | Equip Copper Chestplate | `equip_copper_chestplate` |
| `592` | `EquipCopperGloves` | `equip_copper_gloves` | Equip Copper Gloves | `equip_copper_gloves` |
| `593` | `EquipCopperHelmet` | `equip_copper_helmet` | Equip Copper Helmet | `equip_copper_helmet` |
| `594` | `EquipCopperLeggings` | `equip_copper_leggings` | Equip Copper Leggings | `equip_copper_leggings` |
| `595` | `EquipIronBoots` | `equip_iron_boots` | Equip Iron Boots | `equip_iron_boots` |
| `596` | `EquipIronChestplate` | `equip_iron_chestplate` | Equip Iron Chestplate | `equip_iron_chestplate` |
| `597` | `EquipIronGloves` | `equip_iron_gloves` | Equip Iron Gloves | `equip_iron_gloves` |
| `598` | `EquipIronHelmet` | `equip_iron_helmet` | Equip Iron Helmet | `equip_iron_helmet` |
| `599` | `EquipIronLeggings` | `equip_iron_leggings` | Equip Iron Leggings | `equip_iron_leggings` |
| `600` | `EquipNecklaceCopper` | `equip_necklace_copper` | Equip Necklace Copper | `equip_necklace_copper` |
| `601` | `EquipNecklaceGold` | `equip_necklace_gold` | Equip Necklace Gold | `equip_necklace_gold` |
| `602` | `EquipNecklaceIron` | `equip_necklace_iron` | Equip Necklace Iron | `equip_necklace_iron` |
| `603` | `EquipNecklaceSilver` | `equip_necklace_silver` | Equip Necklace Silver | `equip_necklace_silver` |
| `604` | `EquipNecklaceTungsten` | `equip_necklace_tungsten` | Equip Necklace Tungsten | `equip_necklace_tungsten` |
| `605` | `EquipNecklaceZinc` | `equip_necklace_zinc` | Equip Necklace Zinc | `equip_necklace_zinc` |
| `606` | `EquipQuiver` | `equip_quiver` | Equip Quiver | `equip_quiver` |
| `607` | `EquipQuiverEmpty` | `equip_quiver_empty` | Equip Quiver Empty | `equip_quiver_empty` |
| `608` | `EquipRingCopper` | `equip_ring_copper` | Equip Ring Copper | `equip_ring_copper` |
| `609` | `EquipRingGold` | `equip_ring_gold` | Equip Ring Gold | `equip_ring_gold` |
| `610` | `EquipRingIron` | `equip_ring_iron` | Equip Ring Iron | `equip_ring_iron` |
| `611` | `EquipRingSilver` | `equip_ring_silver` | Equip Ring Silver | `equip_ring_silver` |
| `612` | `EquipRingTungsten` | `equip_ring_tungsten` | Equip Ring Tungsten | `equip_ring_tungsten` |
| `613` | `EquipRingZinc` | `equip_ring_zinc` | Equip Ring Zinc | `equip_ring_zinc` |
| `823` | `EquipLeatherHelmet` | `equip_leather_helmet` | Leather Helmet | `equip_leather_helmet` |
| `824` | `EquipLeatherChestplate` | `equip_leather_chestplate` | Leather Chestplate | `equip_leather_chestplate` |
| `825` | `EquipLeatherLeggings` | `equip_leather_leggings` | Leather Leggings | `equip_leather_leggings` |
| `826` | `EquipLeatherBoots` | `equip_leather_boots` | Leather Boots | `equip_leather_boots` |
| `827` | `EquipLeatherGloves` | `equip_leather_gloves` | Leather Gloves | `equip_leather_gloves` |
| `828` | `EquipSilverHelmet` | `equip_silver_helmet` | Silver Helmet | `equip_silver_helmet` |
| `829` | `EquipSilverChestplate` | `equip_silver_chestplate` | Silver Chestplate | `equip_silver_chestplate` |
| `830` | `EquipSilverLeggings` | `equip_silver_leggings` | Silver Leggings | `equip_silver_leggings` |
| `831` | `EquipSilverBoots` | `equip_silver_boots` | Silver Boots | `equip_silver_boots` |
| `832` | `EquipSilverGloves` | `equip_silver_gloves` | Silver Gloves | `equip_silver_gloves` |
| `834` | `EquipCloakWoven` | `equip_cloak_woven` | Woven Cloak | `equip_cloak_woven` |
| `835` | `EquipCloakWovenBlack` | `equip_cloak_woven_black` | Black Woven Cloak | `equip_cloak_woven_black` |
| `836` | `EquipCloakWovenBlue` | `equip_cloak_woven_blue` | Blue Woven Cloak | `equip_cloak_woven_blue` |
| `837` | `EquipCloakWovenGreen` | `equip_cloak_woven_green` | Green Woven Cloak | `equip_cloak_woven_green` |
| `838` | `EquipCloakWovenOrange` | `equip_cloak_woven_orange` | Orange Woven Cloak | `equip_cloak_woven_orange` |
| `839` | `EquipCloakWovenPink` | `equip_cloak_woven_pink` | Pink Woven Cloak | `equip_cloak_woven_pink` |
| `840` | `EquipCloakWovenPurple` | `equip_cloak_woven_purple` | Purple Woven Cloak | `equip_cloak_woven_purple` |
| `841` | `EquipCloakWovenRed` | `equip_cloak_woven_red` | Red Woven Cloak | `equip_cloak_woven_red` |
| `842` | `EquipCloakWovenYellow` | `equip_cloak_woven_yellow` | Yellow Woven Cloak | `equip_cloak_woven_yellow` |
| `843` | `EquipCloakFur` | `equip_cloak_fur` | Fur Cloak | `equip_cloak_fur` |
| `844` | `EquipCloakLeaf` | `equip_cloak_leaf` | Leaf Cloak | `equip_cloak_leaf` |

---

## 16. Foods & Drinks (`consumables`) — 69 Entries

Raw/cooked meats, fish, crops, fruits, soups, breads, cookies, cheeses, and bottled drinks/juices.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `614` | `FoodBaconAndEggs` | `food_bacon_and_eggs` | Food Bacon And Eggs | `food_bacon_and_eggs` |
| `615` | `FoodBaconCooked` | `food_bacon_cooked` | Food Bacon Cooked | `food_bacon_cooked` |
| `616` | `FoodBaconRaw` | `food_bacon_raw` | Food Bacon Raw | `food_bacon_raw` |
| `617` | `FoodBeefCooked` | `food_beef_cooked` | Food Beef Cooked | `food_beef_cooked` |
| `618` | `FoodBeefRaw` | `food_beef_raw` | Food Beef Raw | `food_beef_raw` |
| `619` | `FoodBeetroot` | `food_beetroot` | Food Beetroot | `food_beetroot` |
| `620` | `FoodBeetrootSoup` | `food_beetroot_soup` | Food Beetroot Soup | `food_beetroot_soup` |
| `621` | `FoodBread` | `food_bread` | Food Bread | `food_bread` |
| `622` | `FoodCabbage` | `food_cabbage` | Food Cabbage | `food_cabbage` |
| `623` | `FoodCarrot` | `food_carrot` | Food Carrot | `food_carrot` |
| `624` | `FoodCheeseSlice` | `food_cheese_slice` | Food Cheese Slice | `food_cheese_slice` |
| `625` | `FoodCheeseWheel` | `food_cheese_wheel` | Food Cheese Wheel | `food_cheese_wheel` |
| `626` | `FoodChickenCooked` | `food_chicken_cooked` | Food Chicken Cooked | `food_chicken_cooked` |
| `627` | `FoodChickenCuts` | `food_chicken_cuts` | Food Chicken Cuts | `food_chicken_cuts` |
| `628` | `FoodChickenCutsCooked` | `food_chicken_cuts_cooked` | Food Chicken Cuts Cooked | `food_chicken_cuts_cooked` |
| `629` | `FoodChickenRaw` | `food_chicken_raw` | Food Chicken Raw | `food_chicken_raw` |
| `630` | `FoodChocolateBar` | `food_chocolate_bar` | Food Chocolate Bar | `food_chocolate_bar` |
| `631` | `FoodCoconutOpen` | `food_coconut_open` | Food Coconut Open | `food_coconut_open` |
| `632` | `FoodCodCooked` | `food_cod_cooked` | Food Cod Cooked | `food_cod_cooked` |
| `633` | `FoodCodRaw` | `food_cod_raw` | Food Cod Raw | `food_cod_raw` |
| `634` | `FoodCookedRice` | `food_cooked_rice` | Food Cooked Rice | `food_cooked_rice` |
| `635` | `FoodCookie` | `food_cookie` | Food Cookie | `food_cookie` |
| `636` | `FoodDrinkAppleJuice` | `food_drink_apple_juice` | Food Drink Apple Juice | `food_drink_apple_juice` |
| `637` | `FoodDrinkBerryJuice` | `food_drink_berry_juice` | Food Drink Berry Juice | `food_drink_berry_juice` |
| `638` | `FoodDrinkCactusJuice` | `food_drink_cactus_juice` | Food Drink Cactus Juice | `food_drink_cactus_juice` |
| `639` | `FoodDrinkHoneyBottle` | `food_drink_honey_bottle` | Food Drink Honey Bottle | `food_drink_honey_bottle` |
| `640` | `FoodDrinkHotChocolate` | `food_drink_hot_chocolate` | Food Drink Hot Chocolate | `food_drink_hot_chocolate` |
| `641` | `FoodDrinkMelonJuice` | `food_drink_melon_juice` | Food Drink Melon Juice | `food_drink_melon_juice` |
| `642` | `FoodDrinkMilkJar` | `food_drink_milk_jar` | Food Drink Milk Jar | `food_drink_milk_jar` |
| `643` | `FoodDrinkWaterBottle` | `food_drink_water_bottle` | Food Drink Water Bottle | `food_drink_water_bottle` |
| `644` | `FoodDrinkWaterCanteen` | `food_drink_water_canteen` | Food Drink Water Canteen | `food_drink_water_canteen` |
| `645` | `FoodDrinkWaterCanteenEmpty` | `food_drink_water_canteen_empty` | Food Drink Water Canteen Empty | `food_drink_water_canteen_empty` |
| `646` | `FoodFishFilletCooked` | `food_fish_fillet_cooked` | Food Fish Fillet Cooked | `food_fish_fillet_cooked` |
| `647` | `FoodFishFilletRaw` | `food_fish_fillet_raw` | Food Fish Fillet Raw | `food_fish_fillet_raw` |
| `648` | `FoodFriedEgg` | `food_fried_egg` | Food Fried Egg | `food_fried_egg` |
| `649` | `FoodFriedRice` | `food_fried_rice` | Food Fried Rice | `food_fried_rice` |
| `650` | `FoodHamCooked` | `food_ham_cooked` | Food Ham Cooked | `food_ham_cooked` |
| `651` | `FoodHamRaw` | `food_ham_raw` | Food Ham Raw | `food_ham_raw` |
| `652` | `FoodMelonSlice` | `food_melon_slice` | Food Melon Slice | `food_melon_slice` |
| `653` | `FoodMixedSalad` | `food_mixed_salad` | Food Mixed Salad | `food_mixed_salad` |
| `654` | `FoodMushroomStew` | `food_mushroom_stew` | Food Mushroom Stew | `food_mushroom_stew` |
| `655` | `FoodMutton` | `food_mutton` | Food Mutton | `food_mutton` |
| `656` | `FoodMuttonChops` | `food_mutton_chops` | Food Mutton Chops | `food_mutton_chops` |
| `657` | `FoodMuttonChopsCooked` | `food_mutton_chops_cooked` | Food Mutton Chops Cooked | `food_mutton_chops_cooked` |
| `658` | `FoodMuttonCooked` | `food_mutton_cooked` | Food Mutton Cooked | `food_mutton_cooked` |
| `659` | `FoodOnion` | `food_onion` | Food Onion | `food_onion` |
| `660` | `FoodPorkchopCooked` | `food_porkchop_cooked` | Food Porkchop Cooked | `food_porkchop_cooked` |
| `661` | `FoodPorkchopRaw` | `food_porkchop_raw` | Food Porkchop Raw | `food_porkchop_raw` |
| `662` | `FoodPotato` | `food_potato` | Food Potato | `food_potato` |
| `663` | `FoodPotatoBaked` | `food_potato_baked` | Food Potato Baked | `food_potato_baked` |
| `664` | `FoodPumpkinSlice` | `food_pumpkin_slice` | Food Pumpkin Slice | `food_pumpkin_slice` |
| `665` | `FoodRabbitCooked` | `food_rabbit_cooked` | Food Rabbit Cooked | `food_rabbit_cooked` |
| `666` | `FoodRabbitRaw` | `food_rabbit_raw` | Food Rabbit Raw | `food_rabbit_raw` |
| `667` | `FoodRottenFlesh` | `food_rotten_flesh` | Food Rotten Flesh | `food_rotten_flesh` |
| `668` | `FoodSalmonCooked` | `food_salmon_cooked` | Food Salmon Cooked | `food_salmon_cooked` |
| `669` | `FoodSalmonRaw` | `food_salmon_raw` | Food Salmon Raw | `food_salmon_raw` |
| `670` | `FoodSalmonRoll` | `food_salmon_roll` | Food Salmon Roll | `food_salmon_roll` |
| `671` | `FoodSalmonSlice` | `food_salmon_slice` | Food Salmon Slice | `food_salmon_slice` |
| `672` | `FoodSweetBerries` | `food_sweet_berries` | Food Sweet Berries | `food_sweet_berries` |
| `673` | `FoodTomato` | `food_tomato` | Food Tomato | `food_tomato` |
| `674` | `FoodTropicalFish` | `food_tropical_fish` | Food Tropical Fish | `food_tropical_fish` |
| `675` | `FoodVegetableSoup` | `food_vegetable_soup` | Food Vegetable Soup | `food_vegetable_soup` |
| `757` | `FoodApple` | `food_apple` | Apple | `food_apple` |
| `758` | `FoodLemon` | `food_lemon` | Lemon | `food_lemon` |
| `759` | `FoodOrange` | `food_orange` | Orange | `food_orange` |
| `760` | `FoodPear` | `food_pear` | Pear | `food_pear` |
| `761` | `FoodDrinkLemonJuice` | `food_drink_lemon_juice` | Lemon Juice | `food_drink_lemon_juice` |
| `762` | `FoodDrinkOrangeJuice` | `food_drink_orange_juice` | Orange Juice | `food_drink_orange_juice` |
| `763` | `FoodDrinkPearJuice` | `food_drink_pear_juice` | Pear Juice | `food_drink_pear_juice` |

---

## 17. Tools, Buckets, Books & Weapons (`tools`) — 68 Entries

Empty and liquid-filled buckets, copper/iron/wooden tools & weapons, paint brushes, throwables, wands, and the placeable book item.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `676` | `ItemBook` | `item_book` | Item Book | `item_book` |
| `677` | `ToolBucketCeramicBlood` | `tool_bucket_ceramic_blood` | Tool Bucket Ceramic Blood | `tool_bucket_ceramic_blood` |
| `678` | `ToolBucketCeramicEmpty` | `tool_bucket_ceramic_empty` | Tool Bucket Ceramic Empty | `tool_bucket_ceramic_empty` |
| `679` | `ToolBucketCeramicMilk` | `tool_bucket_ceramic_milk` | Tool Bucket Ceramic Milk | `tool_bucket_ceramic_milk` |
| `680` | `ToolBucketCeramicSpringWater` | `tool_bucket_ceramic_spring_water` | Tool Bucket Ceramic Spring Water | `tool_bucket_ceramic_spring_water` |
| `681` | `ToolBucketCeramicWater` | `tool_bucket_ceramic_water` | Tool Bucket Ceramic Water | `tool_bucket_ceramic_water` |
| `682` | `ToolBucketIronAcid` | `tool_bucket_iron_acid` | Tool Bucket Iron Acid | `tool_bucket_iron_acid` |
| `683` | `ToolBucketIronBlood` | `tool_bucket_iron_blood` | Tool Bucket Iron Blood | `tool_bucket_iron_blood` |
| `684` | `ToolBucketIronCoreMagma` | `tool_bucket_iron_core_magma` | Tool Bucket Iron Core Magma | `tool_bucket_iron_core_magma` |
| `685` | `ToolBucketIronEmpty` | `tool_bucket_iron_empty` | Tool Bucket Iron Empty | `tool_bucket_iron_empty` |
| `686` | `ToolBucketIronLava` | `tool_bucket_iron_lava` | Tool Bucket Iron Lava | `tool_bucket_iron_lava` |
| `687` | `ToolBucketIronMilk` | `tool_bucket_iron_milk` | Tool Bucket Iron Milk | `tool_bucket_iron_milk` |
| `688` | `ToolBucketIronMolten` | `tool_bucket_iron_molten` | Tool Bucket Iron Molten | `tool_bucket_iron_molten` |
| `689` | `ToolBucketIronOoze` | `tool_bucket_iron_ooze` | Tool Bucket Iron Ooze | `tool_bucket_iron_ooze` |
| `690` | `ToolBucketIronSludge` | `tool_bucket_iron_sludge` | Tool Bucket Iron Sludge | `tool_bucket_iron_sludge` |
| `691` | `ToolBucketIronSpringWater` | `tool_bucket_iron_spring_water` | Tool Bucket Iron Spring Water | `tool_bucket_iron_spring_water` |
| `692` | `ToolBucketIronTar` | `tool_bucket_iron_tar` | Tool Bucket Iron Tar | `tool_bucket_iron_tar` |
| `693` | `ToolBucketIronWater` | `tool_bucket_iron_water` | Tool Bucket Iron Water | `tool_bucket_iron_water` |
| `694` | `ToolBucketWoodBlood` | `tool_bucket_wood_blood` | Tool Bucket Wood Blood | `tool_bucket_wood_blood` |
| `695` | `ToolBucketWoodEmpty` | `tool_bucket_wood_empty` | Tool Bucket Wood Empty | `tool_bucket_wood_empty` |
| `696` | `ToolBucketWoodMilk` | `tool_bucket_wood_milk` | Tool Bucket Wood Milk | `tool_bucket_wood_milk` |
| `697` | `ToolBucketWoodSpringWater` | `tool_bucket_wood_spring_water` | Tool Bucket Wood Spring Water | `tool_bucket_wood_spring_water` |
| `698` | `ToolBucketWoodWater` | `tool_bucket_wood_water` | Tool Bucket Wood Water | `tool_bucket_wood_water` |
| `699` | `ToolCopperAxe` | `tool_copper_axe` | Tool Copper Axe | `tool_copper_axe` |
| `700` | `ToolCopperChisel` | `tool_copper_chisel` | Tool Copper Chisel | `tool_copper_chisel` |
| `701` | `ToolCopperHammer` | `tool_copper_hammer` | Tool Copper Hammer | `tool_copper_hammer` |
| `702` | `ToolCopperHoe` | `tool_copper_hoe` | Tool Copper Hoe | `tool_copper_hoe` |
| `703` | `ToolCopperKnife` | `tool_copper_knife` | Tool Copper Knife | `tool_copper_knife` |
| `704` | `ToolCopperMace` | `tool_copper_mace` | Tool Copper Mace | `tool_copper_mace` |
| `705` | `ToolCopperPickaxe` | `tool_copper_pickaxe` | Tool Copper Pickaxe | `tool_copper_pickaxe` |
| `706` | `ToolCopperSaw` | `tool_copper_saw` | Tool Copper Saw | `tool_copper_saw` |
| `707` | `ToolCopperShears` | `tool_copper_shears` | Tool Copper Shears | `tool_copper_shears` |
| `708` | `ToolCopperShovel` | `tool_copper_shovel` | Tool Copper Shovel | `tool_copper_shovel` |
| `709` | `ToolCopperSpear` | `tool_copper_spear` | Tool Copper Spear | `tool_copper_spear` |
| `710` | `ToolCopperSword` | `tool_copper_sword` | Tool Copper Sword | `tool_copper_sword` |
| `711` | `ToolCopperTrident` | `tool_copper_trident` | Tool Copper Trident | `tool_copper_trident` |
| `712` | `ToolCopperWrench` | `tool_copper_wrench` | Tool Copper Wrench | `tool_copper_wrench` |
| `713` | `ToolIronAxe` | `tool_iron_axe` | Tool Iron Axe | `tool_iron_axe` |
| `714` | `ToolIronChisel` | `tool_iron_chisel` | Tool Iron Chisel | `tool_iron_chisel` |
| `715` | `ToolIronHammer` | `tool_iron_hammer` | Tool Iron Hammer | `tool_iron_hammer` |
| `716` | `ToolIronHoe` | `tool_iron_hoe` | Tool Iron Hoe | `tool_iron_hoe` |
| `717` | `ToolIronKnife` | `tool_iron_knife` | Tool Iron Knife | `tool_iron_knife` |
| `718` | `ToolIronMace` | `tool_iron_mace` | Tool Iron Mace | `tool_iron_mace` |
| `719` | `ToolIronPickaxe` | `tool_iron_pickaxe` | Tool Iron Pickaxe | `tool_iron_pickaxe` |
| `720` | `ToolIronSaw` | `tool_iron_saw` | Tool Iron Saw | `tool_iron_saw` |
| `721` | `ToolIronShears` | `tool_iron_shears` | Tool Iron Shears | `tool_iron_shears` |
| `722` | `ToolIronShovel` | `tool_iron_shovel` | Tool Iron Shovel | `tool_iron_shovel` |
| `723` | `ToolIronSpear` | `tool_iron_spear` | Tool Iron Spear | `tool_iron_spear` |
| `724` | `ToolIronSword` | `tool_iron_sword` | Tool Iron Sword | `tool_iron_sword` |
| `725` | `ToolIronTrident` | `tool_iron_trident` | Tool Iron Trident | `tool_iron_trident` |
| `726` | `ToolIronWrench` | `tool_iron_wrench` | Tool Iron Wrench | `tool_iron_wrench` |
| `727` | `ToolPaintBrush` | `tool_paint_brush` | Tool Paint Brush | `tool_paint_brush` |
| `728` | `ToolPaintBrushBlue` | `tool_paint_brush_blue` | Tool Paint Brush Blue | `tool_paint_brush_blue` |
| `729` | `ToolPaintBrushGreen` | `tool_paint_brush_green` | Tool Paint Brush Green | `tool_paint_brush_green` |
| `730` | `ToolPaintBrushOrange` | `tool_paint_brush_orange` | Tool Paint Brush Orange | `tool_paint_brush_orange` |
| `731` | `ToolPaintBrushPink` | `tool_paint_brush_pink` | Tool Paint Brush Pink | `tool_paint_brush_pink` |
| `732` | `ToolPaintBrushPurple` | `tool_paint_brush_purple` | Tool Paint Brush Purple | `tool_paint_brush_purple` |
| `733` | `ToolPaintBrushRed` | `tool_paint_brush_red` | Tool Paint Brush Red | `tool_paint_brush_red` |
| `734` | `ToolPaintBrushYellow` | `tool_paint_brush_yellow` | Tool Paint Brush Yellow | `tool_paint_brush_yellow` |
| `735` | `ToolThrowableBomb` | `tool_throwable_bomb` | Tool Throwable Bomb | `tool_throwable_bomb` |
| `736` | `ToolThrowableExplosives` | `tool_throwable_explosives` | Tool Throwable Explosives | `tool_throwable_explosives` |
| `737` | `ToolWandAmethyst` | `tool_wand_amethyst` | Tool Wand Amethyst | `tool_wand_amethyst` |
| `738` | `ToolWandAquamarine` | `tool_wand_aquamarine` | Tool Wand Aquamarine | `tool_wand_aquamarine` |
| `739` | `ToolWandCitrine` | `tool_wand_citrine` | Tool Wand Citrine | `tool_wand_citrine` |
| `740` | `ToolWoodenBow` | `tool_wooden_bow` | Tool Wooden Bow | `tool_wooden_bow` |
| `741` | `ToolWoodenFireStarter` | `tool_wooden_fire_starter` | Tool Wooden Fire Starter | `tool_wooden_fire_starter` |
| `742` | `ToolWoodenFishingRod` | `tool_wooden_fishing_rod` | Tool Wooden Fishing Rod | `tool_wooden_fishing_rod` |
| `743` | `ToolWoodenSword` | `tool_wooden_sword` | Tool Wooden Sword | `tool_wooden_sword` |
| `833` | `ToolSilverSword` | `tool_silver_sword` | Silver Sword | `tool_silver_sword` |
