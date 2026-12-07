# Voxel Game Engine Master Block & Item Catalog (Blocks Design)

This master document catalogs **all blocks and items currently implemented in the Voxel Engine**, synchronized directly with `src/world/block/voxel.rs` and `src/world/block/data.rs`.

> [!IMPORTANT]
> **Project Grand Total: 623 Registry Entries (3 Internal System Markers + 620 Active Gameplay Blocks & Items in `Voxel::ALL`)**  
> Backed by **532** block textures in `assets/textures/blocks/` and **209** item icons in `assets/textures/items/`.

- **Rock Grass/Snow Outcrops Removed:** All 14 grass/snow rock outcrop blocks (`Andesite`, `Argillite`, `Basalt`, `Chalk`, `Dolomite`, `Granite`, `Limestone`) have been removed and their textures archived externally.
- **Selective Stochastic Variations:** Suffix variants (`1`, `2`, `3`) are dynamically sampled per-block by `src/meshing/textures.rs` whenever present, but are no longer mandatory for every block.
- **Connected Texture Overlays:** Live in `assets/textures/blocks/overlays/` and are composited without adding extra voxel IDs.

---

## Master Summary & Block Census

| Section | Domain | Entries | Share |
| :---: | :--- | :---: | :---: |
| **01** | **Technical & System Markers** (`systems`) | **3** | 0.5% |
| **02** | **Hydrosphere, Ice & Liquids** (`fluids`) | **15** | 2.4% |
| **03** | **Soils, Sands, Clays, Gravel & Snow** (`soils`) | **38** | 6.1% |
| **04** | **Geology, Rocks, Cobble & Rubble** (`rocks`) | **51** | 8.2% |
| **05** | **Ores, Mineral Veins & Gem Blocks** (`ores`) | **7** | 1.1% |
| **06** | **Caverns, Crystals & Speleothems** (`caverns`) | **14** | 2.2% |
| **07** | **Trees, Logs, Leaves & Timber** (`trees`) | **67** | 10.8% |
| **08** | **Oceans, Coral Reefs & Marine Flora** (`oceans`) | **25** | 4.0% |
| **09** | **Wild Flora, Grasses & Groundcover** (`vegetation`) | **37** | 5.9% |
| **10** | **Flowers & Flowering Plants** (`flowers`) | **32** | 5.1% |
| **11** | **Mushrooms & Fungi** (`mushrooms`) | **6** | 1.0% |
| **12** | **Organics, Nests & Biomaterials** (`organics`) | **10** | 1.6% |
| **13** | **Agriculture: Cultivated & Wild Crops** (`crops`) | **89** | 14.3% |
| **14** | **Lighting, Furniture & Decorations** (`decorations`) | **80** | 12.8% |
| **15** | **Tools, Buckets & Weapons** (`tools`) | **24** | 3.9% |
| **16** | **Equipment, Rings & Necklaces** (`equipment`) | **18** | 2.9% |
| **17** | **Crafting Materials, Ingots, Gems & Drops** (`materials`) | **44** | 7.1% |
| **18** | **Foods, Drinks & Culinary Containers** (`consumables`) | **63** | 10.1% |
| **TOTAL** | **All `VOXEL_DATA` Entries (`0..=622`)** | **623** | **100%** |

---

## 01. Technical & System Markers (`systems`) — 3 Entries

Internal non-placeable engine state markers excluded from `Voxel::ALL`.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `0` | `Air` | `air` | Air | *(Internal)* |
| `1` | `Occupied` | `occupied` | Occupied | *(Internal)* |
| `2` | `WaterOccupied` | `water_occupied` | Waterlogged Occupied | *(Internal)* |

---

## 02. Hydrosphere, Ice & Liquids (`fluids`) — 15 Entries

Cryogenic ice variants and dynamic physical liquids.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `3` | `FrostBlueIce` | `frost_blue_ice` | Blue Ice | `frost_blue_ice` |
| `4` | `FrostIce` | `frost_ice` | Ice | `frost_ice` |
| `5` | `FrostIcePacked` | `frost_ice_packed` | Packed Ice | `frost_ice_packed` |
| `6` | `LiquidAcid` | `liquid_acid` | Acid | `liquid_acid` |
| `7` | `LiquidBlood` | `liquid_blood` | Blood | `liquid_blood` |
| `8` | `LiquidCoreMagma` | `liquid_core_magma` | Core Magma | `liquid_core_magma` |
| `9` | `LiquidLava` | `liquid_lava` | Lava | `liquid_lava` |
| `10` | `LiquidMolten` | `liquid_molten` | Molten | `liquid_molten` |
| `11` | `LiquidOoze` | `liquid_ooze` | Ooze | `liquid_ooze` |
| `12` | `LiquidSludge` | `liquid_sludge` | Sludge | `liquid_sludge` |
| `13` | `LiquidSpringWater` | `liquid_spring_water` | Spring Water | `liquid_spring_water` |
| `14` | `LiquidTar` | `liquid_tar` | Tar | `liquid_tar` |
| `15` | `LiquidWater` | `liquid_water` | Water | `liquid_water` |
| `170` | `SpeleothemBlueIce` | `speleothem_blue_ice` | Blue Ice Icicle | `speleothem_blue_ice_up_tip` |
| `475` | `LiquidMilk` | `liquid_milk` | Milk | `liquid_milk` |

---

## 03. Soils, Sands, Clays, Gravel & Snow (`soils`) — 38 Entries

Surface soils, grass/snow turfs, sands, clays, muds, gravels, and snow.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `16` | `CalicheCoarse` | `caliche_coarse` | Caliche Coarse | `soil_caliche_coarse` |
| `17` | `CalicheDirt` | `caliche_dirt` | Caliche Dirt | `soil_caliche_dirt` |
| `18` | `ClayBlue` | `clay_blue` | Bluish Clay | `soil_clay_bluish` |
| `19` | `ClayRed` | `clay_red` | Reddish Clay | `soil_clay_reddish` |
| `20` | `GravelDirty` | `gravel_dirty` | Dirty Gravel | `soil_gravel_dirty` |
| `21` | `GravelSandy` | `gravel_sandy` | Sandy Gravel | `soil_gravel_sandy` |
| `22` | `GravelSnowy` | `gravel_snowy` | Snowy Gravel | `soil_gravel_snowy` |
| `23` | `LateriteCoarse` | `laterite_coarse` | Laterite Coarse | `soil_laterite_coarse` |
| `24` | `LateriteDirt` | `laterite_dirt` | Laterite Dirt | `soil_laterite_dirt` |
| `25` | `LoamCoarse` | `loam_coarse` | Loam Coarse | `soil_loam_coarse` |
| `26` | `LoamDirt` | `loam_dirt` | Loam Dirt | `soil_loam_dirt` |
| `27` | `Grass` | `grass` | Grass | `soil_grass` |
| `28` | `Mud` | `mud` | Mud | `soil_mud` |
| `29` | `Mulch` | `mulch` | Mulch | `soil_mulch` |
| `30` | `LoamTilled` | `loam_tilled` | Loam Tilled | `soil_loam_tilled_top` |
| `32` | `PeatCoarse` | `peat_coarse` | Peat Coarse | `soil_peat_coarse` |
| `33` | `PeatDirt` | `peat_dirt` | Peat Dirt | `soil_peat_dirt` |
| `34` | `PeatTilled` | `peat_tilled` | Peat Tilled | `soil_peat_tilled_top` |
| `35` | `PermafrostCoarse` | `permafrost_coarse` | Permafrost Coarse | `soil_permafrost_coarse` |
| `36` | `PermafrostDirt` | `permafrost_dirt` | Permafrost Dirt | `soil_permafrost_dirt` |
| `37` | `SandCommon` | `sand_common` | Sand | `soil_sand_common` |
| `38` | `SandDune` | `sand_dune` | Dune Sand | `soil_sand_dune` |
| `39` | `SandRed` | `sand_red` | Red Sand | `soil_sand_red` |
| `40` | `SandWhite` | `sand_white` | White Sand | `soil_sand_white` |
| `41` | `SiltCoarse` | `silt_coarse` | Silt Coarse | `soil_silt_coarse` |
| `42` | `SiltDirt` | `silt_dirt` | Silt Dirt | `soil_silt_dirt` |
| `43` | `SiltTilled` | `silt_tilled` | Silt Tilled | `soil_silt_tilled_top` |
| `44` | `SnowBlock` | `snow_block` | Snow | `soil_snow` |
| `189` | `Seagrass` | `seagrass` | Seagrass | `vege_seagrass` |
| `461` | `SeagrassSand` | `seagrass_sand` | Seagrass Sand | `soil_sand_common` |
| `462` | `TundraGrass` | `tundra_grass` | Tundra Grass | `soil_tundra_grass` |
| `465` | `TallSeagrassBottom` | `tall_seagrass_bottom` | Tall Seagrass | `vege_tall_seagrass_bottom` |
| `466` | `TallSeagrassTop` | `tall_seagrass_top` | Tall Seagrass Top | `vege_tall_seagrass_top` |
| `467` | `Terracotta` | `terracotta` | Terracotta | `soil_terracotta` |
| `502` | `DropClayClumpBlue` | `drop_clay_ball_bluish` | Bluish Clay Ball | `drop_clay_ball_bluish` |
| `503` | `DropClayClumpRed` | `drop_clay_ball_reddish` | Reddish Clay Ball | `drop_clay_ball_reddish` |
| `542` | `DropMudClump` | `drop_mud_clump` | Mud Clump | `drop_mud_clump` |
| `543` | `DropSnowPile` | `drop_snow_pile` | Snow Pile | `drop_snow_pile` |

---

## 04. Geology, Rocks, Cobble & Rubble (`rocks`) — 51 Entries

Natural stone strata, cobbled/mossy rocks, bricks, sandstone, and surface rubble (grass/snow rock outcrops removed).

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `45` | `Andesite` | `andesite` | Andesite | `rock_andesite` |
| `46` | `Argillite` | `argillite` | Argillite | `rock_argillite` |
| `47` | `Basalt` | `basalt` | Basalt | `rock_basalt` |
| `48` | `CobbledAndesite` | `cobbled_andesite` | Cobbled Andesite | `rock_andesite_cobbled` |
| `49` | `CobbledArgillite` | `cobbled_argillite` | Cobbled Argillite | `rock_argillite_cobbled` |
| `50` | `CobbledBasalt` | `cobbled_basalt` | Cobbled Basalt | `rock_basalt_cobbled` |
| `51` | `CobbledFlintstone` | `cobbled_flintstone` | Cobbled Flintstone | `rock_flintstone_cobbled` |
| `52` | `CobbledGabbro` | `cobbled_gabbro` | Cobbled Gabbro | `rock_gabbro_cobbled` |
| `53` | `CobbledGranite` | `cobbled_granite` | Cobbled Granite | `rock_granite_cobbled` |
| `54` | `CobbledLimestone` | `cobbled_limestone` | Cobbled Limestone | `rock_limestone_cobbled` |
| `55` | `CobbledMagma` | `cobbled_magma` | Cobbled Magma | `rock_magma_cobbled` |
| `56` | `CobbledMantle` | `cobbled_mantle` | Cobbled Mantle | `rock_mantle_cobbled` |
| `57` | `CobbledMarble` | `cobbled_marble` | Cobbled Marble | `rock_marble_cobbled` |
| `58` | `Gabbro` | `gabbro` | Gabbro | `rock_gabbro` |
| `59` | `Granite` | `granite` | Granite | `rock_granite` |
| `60` | `Limestone` | `limestone` | Limestone | `rock_limestone` |
| `61` | `Magma` | `magma` | Magma | `rock_magma` |
| `62` | `Mantle` | `mantle` | Mantle | `rock_mantle` |
| `63` | `Marble` | `marble` | Marble | `rock_marble` |
| `64` | `MossyCobbledAndesite` | `mossy_cobbled_andesite` | Mossy Cobbled Andesite | `rock_andesite_cobbled` |
| `65` | `MossyCobbledArgillite` | `mossy_cobbled_argillite` | Mossy Cobbled Argillite | `rock_argillite_cobbled` |
| `66` | `MossyCobbledBasalt` | `mossy_cobbled_basalt` | Mossy Cobbled Basalt | `rock_basalt_cobbled` |
| `67` | `MossyCobbledFlintstone` | `mossy_cobbled_flintstone` | Mossy Cobbled Flintstone | `rock_flintstone_cobbled` |
| `68` | `MossyCobbledGabbro` | `mossy_cobbled_gabbro` | Mossy Cobbled Gabbro | `rock_gabbro_cobbled` |
| `69` | `MossyCobbledGranite` | `mossy_cobbled_granite` | Mossy Cobbled Granite | `rock_granite_cobbled` |
| `70` | `MossyCobbledLimestone` | `mossy_cobbled_limestone` | Mossy Cobbled Limestone | `rock_limestone_cobbled` |
| `71` | `MossyCobbledMarble` | `mossy_cobbled_marble` | Mossy Cobbled Marble | `rock_marble_cobbled` |
| `72` | `FlintstonePebble` | `flintstone_pebble` | Flintstone Pebble | `rock_flintstone` |
| `73` | `AndesitePebble` | `andesite_pebble` | Andesite Pebble | `rock_andesite` |
| `74` | `ArgillitePebble` | `argillite_pebble` | Argillite Pebble | `rock_argillite` |
| `75` | `BasaltPebble` | `basalt_pebble` | Basalt Pebble | `rock_basalt` |
| `76` | `GabbroPebble` | `gabbro_pebble` | Gabbro Pebble | `rock_gabbro` |
| `77` | `GranitePebble` | `granite_pebble` | Granite Pebble | `rock_granite` |
| `78` | `LimestonePebble` | `limestone_pebble` | Limestone Pebble | `rock_limestone` |
| `79` | `MarblePebble` | `marble_pebble` | Marble Pebble | `rock_marble` |
| `154` | `CaveCalcite` | `rock_calcite` | Calcite | `rock_calcite` |
| `155` | `CaveKarst` | `rock_karst` | Karst | `rock_karst` |
| `156` | `Obsidian` | `rock_obsidian` | Obsidian | `rock_obsidian` |
| `316` | `AndesiteRubble` | `andesite_rubble` | Andesite Rubble | `rock_andesite` |
| `317` | `ArgilliteRubble` | `argillite_rubble` | Argillite Rubble | `rock_argillite` |
| `318` | `BasaltRubble` | `basalt_rubble` | Basalt Rubble | `rock_basalt` |
| `319` | `GabbroRubble` | `gabbro_rubble` | Gabbro Rubble | `rock_gabbro` |
| `320` | `GraniteRubble` | `granite_rubble` | Granite Rubble | `rock_granite` |
| `321` | `LimestoneRubble` | `limestone_rubble` | Limestone Rubble | `rock_limestone` |
| `322` | `MarbleRubble` | `marble_rubble` | Marble Rubble | `rock_marble` |
| `323` | `ObsidianSpike` | `obsidian_spike` | Obsidian Spike | `speleothem_obsidian_spike_up_top` |
| `324` | `Flintstone` | `flintstone` | Flintstone | `rock_flintstone` |
| `325` | `FlintstoneRubble` | `flintstone_rubble` | Flintstone Rubble | `rock_flintstone` |
| `468` | `Geyserite` | `geyserite` | Yellow Geyserite | `rock_geyserite` |
| `469` | `RedGeyserite` | `red_geyserite` | Red Geyserite | `rock_geyserite_red` |
| `470` | `WhiteGeyserite` | `white_geyserite` | White Geyserite | `rock_geyserite_white` |

---

## 05. Ores, Mineral Veins & Gem Blocks (`ores`) — 7 Entries

Raw ore blocks, metal/mineral deposits, and geological ore hosts.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `147` | `OreCoalRaw` | `ore_coal_raw` | Raw Coal Block | `ore_coal_raw` |
| `148` | `OreCopperRaw` | `ore_copper_raw` | Raw Copper Block | `ore_copper_raw` |
| `149` | `OreGoldRaw` | `ore_gold_raw` | Raw Gold Block | `ore_gold_raw` |
| `150` | `OreIronRaw` | `ore_iron_raw` | Raw Iron Block | `ore_iron_raw` |
| `151` | `OreSilverRaw` | `ore_silver_raw` | Raw Silver Block | `ore_silver_raw` |
| `152` | `OreSulfurRaw` | `ore_sulfur_raw` | Raw Sulfur Block | `ore_sulfur_raw` |
| `153` | `OreUraniumRaw` | `ore_uranium_raw` | Raw Uranium Block | `ore_uranium_raw` |

---

## 06. Caverns, Crystals & Speleothems (`caverns`) — 14 Entries

Crystal clusters, geodes, cave stones, and stalactites/stalagmites.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `157` | `CrystalAmethystBlock` | `crystal_amethyst_block` | Amethyst Block | `crystal_solid_amethyst` |
| `158` | `CrystalAmethystCluster` | `crystal_amethyst_cluster` | Amethyst Cluster | `crystal_amethyst_cluster` |
| `159` | `CrystalAmethystGlinted` | `crystal_amethyst_glinted` | Glinted Amethyst Cluster | `crystal_glinted_cluster_amethyst` |
| `160` | `CrystalAquamarineBlock` | `crystal_aquamarine_block` | Aquamarine Block | `crystal_solid_aquamarine` |
| `161` | `CrystalAquamarineCluster` | `crystal_aquamarine_cluster` | Aquamarine Cluster | `crystal_aquamarine_cluster` |
| `162` | `CrystalAquamarineGlinted` | `crystal_aquamarine_glinted` | Glinted Aquamarine Cluster | `crystal_glinted_cluster_aquamarine` |
| `163` | `CrystalCitrineBlock` | `crystal_citrine_block` | Citrine Block | `crystal_solid_citrine` |
| `164` | `CrystalCitrineCluster` | `crystal_citrine_cluster` | Citrine Cluster | `crystal_citrine_cluster` |
| `165` | `CrystalCitrineGlinted` | `crystal_citrine_glinted` | Glinted Citrine Cluster | `crystal_glinted_cluster_citrine` |
| `171` | `SpeleothemCalcite` | `speleothem_calcite` | Calcite Flowstone | `speleothem_calcite_up_tip` |
| `172` | `SpeleothemKarst` | `speleothem_karst` | Karst Dripstone | `speleothem_karst_up_tip` |
| `539` | `DropCrystalAmethystShard` | `drop_crystal_amethyst_shard` | Amethyst Shard | `drop_crystal_amethyst_shard` |
| `540` | `DropCrystalAquamarineShard` | `drop_crystal_aquamarine_shard` | Aquamarine Shard | `drop_crystal_aquamarine_shard` |
| `541` | `DropCrystalCitrineShard` | `drop_crystal_citrine_shard` | Citrine Shard | `drop_crystal_citrine_shard` |

---

## 07. Trees, Logs, Leaves & Timber (`trees`) — 67 Entries

Logs, barks, leaves, planks, and arboreal timber families.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `80` | `AcaciaLeaves` | `acacia_leaves` | Acacia Leaves | `tree_acacia_leaves` |
| `81` | `AcaciaLeavesDead` | `acacia_leaves_dead` | Dead Acacia Leaves | `tree_acacia_leaves_dead` |
| `82` | `AcaciaLog` | `acacia_log` | Acacia Log | `tree_acacia_log` |
| `83` | `AcaciaPlanks` | `acacia_planks` | Acacia Planks | `tree_acacia_planks` |
| `84` | `AcaciaWood` | `acacia_wood` | Acacia Wood | `tree_acacia_bark` |
| `85` | `BambooLeaves` | `bamboo_leaves` | Bamboo Leaves | `tree_bamboo_leaves` |
| `86` | `BambooPlanks` | `bamboo_planks` | Bamboo Planks | `tree_bamboo_planks` |
| `87` | `BambooStalk` | `bamboo_stalk` | Bamboo Stalk | `tree_bamboo_stalk_top` |
| `88` | `BirchLeaves` | `birch_leaves` | Birch Leaves | `tree_birch_leaves` |
| `89` | `BirchLeavesDead` | `birch_leaves_dead` | Dead Birch Leaves | `tree_birch_leaves_dead` |
| `90` | `BirchLog` | `birch_log` | Birch Log | `tree_birch_log` |
| `91` | `BirchPlanks` | `birch_planks` | Birch Planks | `tree_birch_planks` |
| `92` | `BirchWood` | `birch_wood` | Birch Wood | `tree_birch_bark` |
| `93` | `CherryLeaves` | `cherry_leaves` | Cherry Blossom Leaves | `tree_cherry_leaves` |
| `94` | `CherryLeavesDead` | `cherry_leaves_dead` | Dead Cherry Leaves | `tree_cherry_leaves_dead` |
| `95` | `CherryLog` | `cherry_log` | Cherry Log | `tree_cherry_log` |
| `96` | `CherryPlanks` | `cherry_planks` | Cherry Planks | `tree_cherry_planks` |
| `97` | `CherryWood` | `cherry_wood` | Cherry Wood | `tree_cherry_bark` |
| `98` | `MahoganyLeaves` | `mahogany_leaves` | Mahogany Leaves | `tree_mahogany_leaves` |
| `99` | `MahoganyLeavesDead` | `mahogany_leaves_dead` | Dead Mahogany Leaves | `tree_mahogany_leaves_dead` |
| `100` | `MahoganyLog` | `mahogany_log` | Mahogany Log | `tree_mahogany_log` |
| `101` | `MahoganyPlanks` | `mahogany_planks` | Mahogany Planks | `tree_mahogany_planks` |
| `102` | `MahoganyWood` | `mahogany_wood` | Mahogany Wood | `tree_mahogany_bark` |
| `103` | `MangroveLeaves` | `mangrove_leaves` | Mangrove Leaves | `tree_mangrove_leaves` |
| `104` | `MangroveLeavesDead` | `mangrove_leaves_dead` | Dead Mangrove Leaves | `tree_mangrove_leaves_dead` |
| `105` | `MangroveLog` | `mangrove_log` | Mangrove Log | `tree_mangrove_log` |
| `106` | `MangrovePlanks` | `mangrove_planks` | Mangrove Planks | `tree_mangrove_planks` |
| `107` | `MangroveRoots` | `mangrove_roots` | Mangrove Aerial Roots | `tree_mangrove_roots_top` |
| `108` | `MangroveWood` | `mangrove_wood` | Mangrove Wood | `tree_mangrove_bark` |
| `109` | `MapleLeavesDead` | `maple_leaves_dead` | Dead Maple Leaves | `tree_maple_leaves_dead` |
| `110` | `MapleLeavesOrange` | `maple_leaves_orange` | Orange Maple Leaves | `tree_maple_leaves_orange` |
| `111` | `MapleLeavesRed` | `maple_leaves_red` | Red Maple Leaves | `tree_maple_leaves_red` |
| `112` | `MapleLeavesYellow` | `maple_leaves_yellow` | Yellow Maple Leaves | `tree_maple_leaves_yellow` |
| `113` | `MapleLog` | `maple_log` | Maple Log | `tree_maple_log` |
| `114` | `MaplePlanks` | `maple_planks` | Maple Planks | `tree_maple_planks` |
| `115` | `MapleWood` | `maple_wood` | Maple Wood | `tree_maple_bark` |
| `116` | `OakLeaves` | `oak_leaves` | Oak Leaves | `tree_oak_leaves` |
| `117` | `OakLeavesDead` | `oak_leaves_dead` | Dead Oak Leaves | `tree_oak_leaves_dead` |
| `118` | `OakLog` | `oak_log` | Oak Log | `tree_oak_log` |
| `119` | `OakPlanks` | `oak_planks` | Oak Planks | `tree_oak_planks` |
| `120` | `OakWood` | `oak_wood` | Oak Wood | `tree_oak_bark` |
| `121` | `PalmLeaves` | `palm_leaves` | Palm Leaves | `tree_palm_leaves` |
| `122` | `PalmLeavesDead` | `palm_leaves_dead` | Dead Palm Leaves | `tree_palm_leaves_dead` |
| `123` | `PalmLog` | `palm_log` | Palm Log | `tree_palm_log` |
| `124` | `PalmPlanks` | `palm_planks` | Palm Planks | `tree_palm_planks` |
| `125` | `PalmWood` | `palm_wood` | Palm Wood | `tree_palm_bark` |
| `126` | `PineLeaves` | `pine_leaves` | Pine Needles | `tree_pine_leaves` |
| `127` | `PineLeavesDead` | `pine_leaves_dead` | Dead Pine Needles | `tree_pine_leaves_dead` |
| `128` | `PineLog` | `pine_log` | Pine Log | `tree_pine_log` |
| `129` | `PinePlanks` | `pine_planks` | Pine Planks | `tree_pine_planks` |
| `130` | `PineWood` | `pine_wood` | Pine Wood | `tree_pine_bark` |
| `131` | `WillowLeaves` | `willow_leaves` | Weeping Willow Leaves | `tree_willow_leaves` |
| `132` | `WillowLeavesDead` | `willow_leaves_dead` | Dead Willow Leaves | `tree_willow_leaves_dead` |
| `133` | `WillowLog` | `willow_log` | Willow Log | `tree_willow_log` |
| `134` | `WillowPlanks` | `willow_planks` | Willow Planks | `tree_willow_planks` |
| `135` | `WillowWood` | `willow_wood` | Willow Wood | `tree_willow_bark` |
| `136` | `YewLeaves` | `yew_leaves` | Yew Leaves | `tree_yew_leaves` |
| `137` | `YewLeavesDead` | `yew_leaves_dead` | Dead Yew Leaves | `tree_yew_leaves_dead` |
| `138` | `YewLog` | `yew_log` | Yew Log | `tree_yew_log` |
| `139` | `YewPlanks` | `yew_planks` | Yew Planks | `tree_yew_planks` |
| `140` | `YewWood` | `yew_wood` | Yew Wood | `tree_yew_bark` |
| `312` | `TreeCharredLog` | `tree_charred_log` | Charred Log | `tree_charred_log` |
| `313` | `TreeCharredBark` | `tree_charred_bark` | Charred Wood | `tree_charred_bark` |
| `314` | `TreeCharredPlanks` | `tree_charred_planks` | Charred Planks | `tree_charred_planks` |
| `471` | `TreeCharredLogLit` | `tree_charred_log_lit` | Charred Log (Lit) | `tree_charred_log_lit` |
| `472` | `TreeCharredBarkLit` | `tree_charred_bark_lit` | Charred Wood (Lit) | `tree_charred_bark_lit` |
| `473` | `TreeCharredPlanksLit` | `tree_charred_planks_lit` | Charred Planks (Lit) | `tree_charred_planks_lit` |

---

## 08. Oceans, Coral Reefs & Marine Flora (`oceans`) — 25 Entries

Corals, coral fans, reefstone, kelp, seagrass, and benthic formations.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `174` | `BubbleCoral` | `bubble_coral` | Bubble Coral | `aqua_coral_bubble` |
| `175` | `BubbleCoralFan` | `bubble_coral_fan` | Bubble Coral Fan | `aqua_bubble_coral_fan` |
| `176` | `BullKelp` | `bull_kelp` | Bull Kelp | `vege_bull_kelp` |
| `177` | `Coralstone` | `coralstone` | Coralstone | `aqua_coralstone` |
| `179` | `FireCoral` | `fire_coral` | Fire Coral | `aqua_coral_fire` |
| `180` | `FireCoralFan` | `fire_coral_fan` | Fire Coral Fan | `aqua_fire_coral_fan` |
| `181` | `GeothermalVent` | `geothermal_vent` | Geothermal Vent | `aqua_geothermal_vent_side` |
| `182` | `HornCoral` | `horn_coral` | Horn Coral | `aqua_coral_horn` |
| `183` | `HornCoralFan` | `horn_coral_fan` | Horn Coral Fan | `aqua_horn_coral_fan` |
| `184` | `Kelp` | `kelp` | Giant Kelp | `vege_kelp` |
| `186` | `Reefstone` | `reefstone` | Reefstone | `aqua_reefstone` |
| `187` | `Sargassum` | `sargassum` | Sargassum | `vege_sargassum` |
| `188` | `KelpPlant` | `vege_kelp_plant` | Giant Kelp Stalk | `vege_kelp_plant` |
| `190` | `Seaweed` | `seaweed` | Seaweed | `vege_seaweed` |
| `191` | `SpikeCoral` | `spike_coral` | Spike Coral | `aqua_coral_spike` |
| `192` | `SpikeCoralFan` | `spike_coral_fan` | Spike Coral Fan | `aqua_spike_coral_fan` |
| `193` | `BullKelpPlant` | `vege_bull_kelp_plant` | Bull Kelp Stalk | `vege_bull_kelp_plant` |
| `194` | `StaghornCoral` | `staghorn_coral` | Staghorn Coral | `aqua_coral_staghorn` |
| `195` | `StaghornCoralFan` | `staghorn_coral_fan` | Staghorn Coral Fan | `aqua_staghorn_coral_fan` |
| `196` | `SunCoral` | `sun_coral` | Sun Coral | `aqua_coral_sun` |
| `197` | `SunCoralFan` | `sun_coral_fan` | Sun Coral Fan | `aqua_sun_coral_fan` |
| `198` | `TubeCoral` | `tube_coral` | Tube Coral | `aqua_coral_tube` |
| `199` | `TubeCoralFan` | `tube_coral_fan` | Tube Coral Fan | `aqua_tube_coral_fan` |
| `504` | `DropKelp` | `drop_kelp` | Kelp | `drop_kelp` |
| `505` | `DropBullKelp` | `drop_bull_kelp` | Bull Kelp | `drop_bull_kelp` |

---

## 09. Wild Flora, Grasses & Groundcover (`vegetation`) — 37 Entries

Wild grasses, ferns, bushes, vines, moss, and leaf litter.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `31` | `MossForest` | `moss_forest` | Moss | `soil_moss_forest` |
| `249` | `VegeWildgrass` | `vege_wildgrass` | Wildgrass | `vege_wildgrass` |
| `250` | `VegeDrygrass` | `vege_drygrass` | Drygrass | `vege_drygrass` |
| `251` | `VegeBluffGrass` | `vege_bluff_grass` | Bluff Grass | `vege_bluff_grass` |
| `252` | `VegeMossgrass` | `vege_mossgrass` | Mossgrass | `vege_mossgrass` |
| `253` | `VegeTallWildgrassBottom` | `vege_tall_wildgrass_bottom` | Tall Wildgrass | `vege_tall_wildgrass_bottom` |
| `254` | `VegeTallWildgrassTop` | `vege_tall_wildgrass_top` | Tall Wildgrass | `vege_tall_wildgrass_top` |
| `255` | `VegeSeaOatsBottom` | `vege_sea_oats_bottom` | Sea Oats | `vege_sea_oats_bottom` |
| `256` | `VegeSeaOatsTop` | `vege_sea_oats_top` | Sea Oats | `vege_sea_oats_top` |
| `257` | `VegeFern` | `vege_fern` | Common Fern | `vege_fern` |
| `258` | `VegeBracken` | `vege_bracken` | Bracken Fern | `vege_bracken` |
| `259` | `VegeTallFernBottom` | `vege_tall_fern_bottom` | Tall Fern | `vege_tall_fern_bottom` |
| `260` | `VegeTallFernTop` | `vege_tall_fern_top` | Tall Fern | `vege_tall_fern_top` |
| `261` | `VegeTallJungleFernBottom` | `vege_tall_jungle_fern_bottom` | Tall Jungle Fern | `vege_tall_jungle_fern_bottom` |
| `262` | `VegeTallJungleFernTop` | `vege_tall_jungle_fern_top` | Tall Jungle Fern | `vege_tall_jungle_fern_top` |
| `263` | `VegeBush` | `vege_bush` | Temperate Bush | `vege_bush` |
| `264` | `VegeRedShrub` | `vege_red_shrub` | Red Shrub | `vege_red_shrub` |
| `265` | `VegeDeadBush` | `vege_dead_bush` | Dead Bush | `vege_dead_bush` |
| `266` | `VegeBarrelCactus` | `vege_barrel_cactus` | Barrel Cactus | `vege_barrel_cactus` |
| `267` | `VegePricklyPearCactus` | `vege_prickly_pear_cactus` | Prickly Pear Cactus | `vege_prickly_pear_cactus` |
| `268` | `VegeCactus` | `vege_cactus` | Saguaro Cactus | `vege_cactus_side` |
| `269` | `VegeCattailBottom` | `vege_cattail_bottom` | Cattail | `vege_cattail_bottom` |
| `270` | `VegeCattailTop` | `vege_cattail_top` | Cattail | `vege_cattail_top` |
| `271` | `VegeLilyPad` | `vege_lily_pad` | Water Lily Pad | `vege_lily_pad` |
| `272` | `VegeVines` | `vege_vines` | Vines | `vege_vines` |
| `273` | `VegeHangingMoss` | `vege_hanging_moss` | Hanging Moss | `vege_hanging_moss` |
| `274` | `VegeHangingRoots` | `vege_hanging_roots` | Hanging Roots | `vege_hanging_roots` |
| `275` | `VegeLichen` | `vege_lichen` | Lichen | `vege_lichen` |
| `276` | `VegeCaveGrowths` | `vege_cave_growths` | Cave Growths | `vege_cave_growths` |
| `277` | `VegeGrainyCaveGrowths` | `vege_grainy_cave_growths` | Grainy Cave Growths | `vege_grainy_cave_growths` |
| `278` | `VegeCaveHyssop` | `vege_cave_hyssop` | Cave Hyssop | `vege_cave_hyssop` |
| `279` | `VegeCaveVines` | `vege_cave_vines` | Cave Vines | `vege_cave_vines` |
| `280` | `VegeCaveVinesPlant` | `vege_cave_vines_plant` | Cave Vines (Plant) | `vege_cave_vines_plant` |
| `442` | `VegeLeafLitter` | `vege_leaf_litter` | Leaf Litter | `vege_leaf_litter` |
| `449` | `MossCarpet` | `moss_carpet` | Moss Carpet | `soil_moss_forest` |
| `463` | `VegeArcticMoss` | `vege_arctic_moss` | Arctic Moss | `vege_arctic_moss` |
| `464` | `VegeArcticGrass` | `vege_arctic_grass` | Arctic Grass | `vege_arctic_grass` |

---

## 10. Flowers & Flowering Plants (`flowers`) — 32 Entries

Single and double-tall wildflowers and ornamental blooms.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `281` | `FlowerAllium` | `flower_allium` | Allium | `flower_allium` |
| `282` | `FlowerBlueHydrangeaBottom` | `flower_blue_hydrangea_bottom` | Blue Hydrangea | `flower_blue_hydrangea_bottom` |
| `283` | `FlowerBlueHydrangeaTop` | `flower_blue_hydrangea_top` | Blue Hydrangea | `flower_blue_hydrangea_top` |
| `284` | `FlowerBlueOrchid` | `flower_blue_orchid` | Blue Orchid | `flower_blue_orchid` |
| `285` | `FlowerCactusFlower` | `flower_cactus_flower` | Cactus Flower | `flower_cactus_flower` |
| `286` | `FlowerClover` | `flower_clover` | Clover | `flower_clover` |
| `287` | `FlowerCornflower` | `flower_cornflower` | Cornflower | `flower_cornflower` |
| `288` | `FlowerDandelion` | `flower_dandelion` | Dandelion | `flower_dandelion` |
| `289` | `FlowerFoxgloveBottom` | `flower_foxglove_bottom` | Foxglove | `flower_foxglove_bottom` |
| `290` | `FlowerFoxgloveTop` | `flower_foxglove_top` | Foxglove | `flower_foxglove_top` |
| `291` | `FlowerGardeniaBottom` | `flower_gardenia_bottom` | Gardenia | `flower_gardenia_bottom` |
| `292` | `FlowerGardeniaTop` | `flower_gardenia_top` | Gardenia | `flower_gardenia_top` |
| `293` | `FlowerGlobeMallow` | `flower_globe_mallow` | Globe Mallow | `flower_globe_mallow` |
| `294` | `FlowerHibiscus` | `flower_hibiscus` | Hibiscus | `flower_hibiscus` |
| `295` | `FlowerIris` | `flower_iris` | Iris | `flower_iris` |
| `296` | `FlowerLavender` | `flower_lavender` | Lavender | `flower_lavender` |
| `297` | `FlowerLilacBottom` | `flower_lilac_bottom` | Lilac | `flower_lilac_bottom` |
| `298` | `FlowerLilacTop` | `flower_lilac_top` | Lilac | `flower_lilac_top` |
| `299` | `FlowerLilyOfTheValley` | `flower_lily_of_the_valley` | Lily of the Valley | `flower_lily_of_the_valley` |
| `300` | `FlowerMarigold` | `flower_marigold` | Marigold | `flower_marigold` |
| `301` | `FlowerOrangeTulip` | `flower_orange_tulip` | Orange Tulip | `flower_orange_tulip` |
| `302` | `FlowerOrchid` | `flower_orchid` | Classic Orchid | `flower_orchid` |
| `303` | `FlowerOxeyeDaisy` | `flower_oxeye_daisy` | Oxeye Daisy | `flower_oxeye_daisy` |
| `304` | `FlowerPeonyBottom` | `flower_peony_bottom` | Peony | `flower_peony_bottom` |
| `305` | `FlowerPeonyTop` | `flower_peony_top` | Peony | `flower_peony_top` |
| `306` | `FlowerPinkTulip` | `flower_pink_tulip` | Pink Tulip | `flower_pink_tulip` |
| `307` | `FlowerPoppy` | `flower_poppy` | Poppy | `flower_poppy` |
| `308` | `FlowerRoseBushBottom` | `flower_rose_bush_bottom` | Rose Bush | `flower_rose_bush_bottom` |
| `309` | `FlowerRoseBushTop` | `flower_rose_bush_top` | Rose Bush | `flower_rose_bush_top` |
| `310` | `FlowerSnapdragonBottom` | `flower_snapdragon_bottom` | Snapdragon | `flower_snapdragon_bottom` |
| `311` | `FlowerSnapdragonTop` | `flower_snapdragon_top` | Snapdragon | `flower_snapdragon_top` |
| `476` | `FlowerPot` | `deco_flower_pot` | Flower Pot | `deco_flower_pot` |

---

## 11. Mushrooms & Fungi (`mushrooms`) — 6 Entries

Small mushrooms and giant mushroom stem/cap blocks.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `243` | `FungiAmanita` | `fungi_amanita` | Amanita | `fungi_amanita` |
| `244` | `FungiAmanitaCap` | `fungi_amanita_cap` | Amanita Cap | `fungi_amanita_cap` |
| `245` | `FungiInside` | `fungi_inside` | Fungi Inside Flesh | `fungi_inside` |
| `246` | `FungiPorcini` | `fungi_porcini` | Porcini | `fungi_porcini` |
| `247` | `FungiPorciniCap` | `fungi_porcini_cap` | Porcini Cap | `fungi_porcini_cap` |
| `248` | `FungiStem` | `fungi_stem` | Fungi Stem | `fungi_stem` |

---

## 12. Organics, Nests & Biomaterials (`organics`) — 10 Entries

Organic nests, webs, bone/hive/moss/shell blocks.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `166` | `FossilAmber` | `fossil_amber` | Fossil Amber | `fossil_amber` |
| `168` | `FossilBones` | `fossil_bones` | Fossil Bones | `fossil_bones` |
| `173` | `BoneWorms` | `bone_worms` | Bone Worms | `vege_bone_worms` |
| `202` | `BeeNest` | `bee_nest` | Wild Bee Nest | `nest_bee_nest_side` |
| `203` | `BirdNest` | `bird_nest` | Bird Nest | `nest_bird_nest_side` |
| `204` | `BoneBlock` | `bone_block` | Bone | `bio_bone_top` |
| `205` | `Cobweb` | `cobweb` | Cobweb | `organic_cobweb` |
| `206` | `HayNest` | `hay_nest` | Hay Nest | `nest_hay_nest_side` |
| `509` | `DropBone` | `drop_bone` | Bone | `drop_bone` |
| `517` | `DropHoneycomb` | `drop_honeycomb` | Honeycomb | `drop_honeycomb` |

---

## 13. Agriculture: Cultivated & Wild Crops (`crops`) — 89 Entries

Multi-stage domestic crop blocks, wild crops, and berry bushes.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `326` | `CropCarrotsStage0` | `crop_carrots_stage0` | Carrot Crop Stage 0 | `crops_carrots_stage0` |
| `327` | `CropCarrotsStage1` | `crop_carrots_stage1` | Carrot Crop Stage 1 | `crops_carrots_stage1` |
| `328` | `CropCarrotsStage2` | `crop_carrots_stage2` | Carrot Crop Stage 2 | `crops_carrots_stage2` |
| `329` | `CropCarrotsStage3` | `crop_carrots_stage3` | Carrot Crop Stage 3 | `crops_carrots_stage3` |
| `330` | `CropPotatoesStage0` | `crop_potatoes_stage0` | Potato Crop Stage 0 | `crops_potatoes_stage0` |
| `331` | `CropPotatoesStage1` | `crop_potatoes_stage1` | Potato Crop Stage 1 | `crops_potatoes_stage1` |
| `332` | `CropPotatoesStage2` | `crop_potatoes_stage2` | Potato Crop Stage 2 | `crops_potatoes_stage2` |
| `333` | `CropPotatoesStage3` | `crop_potatoes_stage3` | Potato Crop Stage 3 | `crops_potatoes_stage3` |
| `334` | `CropBeetrootsStage0` | `crop_beetroots_stage0` | Beetroot Crop Stage 0 | `crops_beetroots_stage0` |
| `335` | `CropBeetrootsStage1` | `crop_beetroots_stage1` | Beetroot Crop Stage 1 | `crops_beetroots_stage1` |
| `336` | `CropBeetrootsStage2` | `crop_beetroots_stage2` | Beetroot Crop Stage 2 | `crops_beetroots_stage2` |
| `337` | `CropBeetrootsStage3` | `crop_beetroots_stage3` | Beetroot Crop Stage 3 | `crops_beetroots_stage3` |
| `338` | `CropOnionsStage0` | `crop_onions_stage0` | Onion Crop Stage 0 | `crops_onions_stage0` |
| `339` | `CropOnionsStage1` | `crop_onions_stage1` | Onion Crop Stage 1 | `crops_onions_stage1` |
| `340` | `CropOnionsStage2` | `crop_onions_stage2` | Onion Crop Stage 2 | `crops_onions_stage2` |
| `341` | `CropOnionsStage3` | `crop_onions_stage3` | Onion Crop Stage 3 | `crops_onions_stage3` |
| `342` | `CropGarlicStage0` | `crop_garlic_stage0` | Garlic Crop Stage 0 | `crops_garlic_stage0` |
| `343` | `CropGarlicStage1` | `crop_garlic_stage1` | Garlic Crop Stage 1 | `crops_garlic_stage1` |
| `344` | `CropGarlicStage2` | `crop_garlic_stage2` | Garlic Crop Stage 2 | `crops_garlic_stage2` |
| `345` | `CropGarlicStage3` | `crop_garlic_stage3` | Garlic Crop Stage 3 | `crops_garlic_stage3` |
| `346` | `CropCabbagesStage0` | `crop_cabbages_stage0` | Cabbage Crop Stage 0 | `crops_cabbages_stage0` |
| `347` | `CropCabbagesStage1` | `crop_cabbages_stage1` | Cabbage Crop Stage 1 | `crops_cabbages_stage1` |
| `348` | `CropCabbagesStage2` | `crop_cabbages_stage2` | Cabbage Crop Stage 2 | `crops_cabbages_stage2` |
| `349` | `CropCabbagesStage3` | `crop_cabbages_stage3` | Cabbage Crop Stage 3 | `crops_cabbages_stage3` |
| `350` | `CropLettuceStage0` | `crop_lettuce_stage0` | Lettuce Crop Stage 0 | `crops_lettuce_stage0` |
| `351` | `CropLettuceStage1` | `crop_lettuce_stage1` | Lettuce Crop Stage 1 | `crops_lettuce_stage1` |
| `352` | `CropLettuceStage2` | `crop_lettuce_stage2` | Lettuce Crop Stage 2 | `crops_lettuce_stage2` |
| `353` | `CropLettuceStage3` | `crop_lettuce_stage3` | Lettuce Crop Stage 3 | `crops_lettuce_stage3` |
| `354` | `CropWheatStage0` | `crop_wheat_stage0` | Wheat Crop Stage 0 | `crops_wheat_stage0` |
| `355` | `CropWheatStage1` | `crop_wheat_stage1` | Wheat Crop Stage 1 | `crops_wheat_stage1` |
| `356` | `CropWheatStage2` | `crop_wheat_stage2` | Wheat Crop Stage 2 | `crops_wheat_stage2` |
| `357` | `CropWheatStage3` | `crop_wheat_stage3` | Wheat Crop Stage 3 | `crops_wheat_stage3` |
| `358` | `CropBarleyStage0` | `crop_barley_bottom_stage0` | Barley Crop Stage 0 | `crops_barley_bottom_stage0` |
| `359` | `CropBarleyStage1` | `crop_barley_bottom_stage1` | Barley Crop Stage 1 | `crops_barley_bottom_stage1` |
| `360` | `CropBarleyBottomStage2` | `crop_barley_bottom_stage2` | Barley Crop Lower Stage 2 | `crops_barley_bottom_stage2` |
| `361` | `CropBarleyTopStage2` | `crop_barley_top_stage2` | Barley Crop Upper Stage 2 | `crops_barley_top_stage2` |
| `362` | `CropBarleyBottomStage3` | `crop_barley_bottom_stage3` | Barley Crop Lower Stage 3 | `crops_barley_bottom_stage3` |
| `363` | `CropBarleyTopStage3` | `crop_barley_top_stage3` | Barley Crop Upper Stage 3 | `crops_barley_top_stage3` |
| `364` | `CropTomatoesBuddingStage0` | `crop_tomatoes_budding_stage0` | Tomato Trellis Stage 0 | `crops_budding_tomatoes_stage0` |
| `365` | `CropTomatoesBuddingStage1` | `crop_tomatoes_budding_stage1` | Tomato Trellis Stage 1 | `crops_budding_tomatoes_stage1` |
| `366` | `CropTomatoesBuddingStage2` | `crop_tomatoes_budding_stage2` | Tomato Trellis Stage 2 | `crops_budding_tomatoes_stage2` |
| `367` | `CropTomatoesBuddingStage3` | `crop_tomatoes_budding_stage3` | Tomato Trellis Stage 3 | `crops_budding_tomatoes_stage3` |
| `368` | `CropTomatoesVineStage0` | `crop_tomatoes_vine_stage0` | Tomato Fruiting Vine Stage 0 | `crops_tomatoes_stage0` |
| `369` | `CropTomatoesVineStage1` | `crop_tomatoes_vine_stage1` | Tomato Fruiting Vine Stage 1 | `crops_tomatoes_stage1` |
| `370` | `CropTomatoesVineStage2` | `crop_tomatoes_vine_stage2` | Tomato Fruiting Vine Stage 2 | `crops_tomatoes_stage2` |
| `371` | `CropTomatoesVineStage3` | `crop_tomatoes_vine_stage3` | Tomato Fruiting Vine Stage 3 | `crops_tomatoes_stage3` |
| `372` | `CropRiceStage0` | `crop_rice_stage0` | Rice Paddy Shoot Stage 0 | `crops_rice_stage0` |
| `373` | `CropRiceStage1` | `crop_rice_stage1` | Rice Paddy Shoot Stage 1 | `crops_rice_stage1` |
| `374` | `CropRiceStage2` | `crop_rice_stage2` | Rice Paddy Shoot Stage 2 | `crops_rice_stage2` |
| `375` | `CropRiceStage3` | `crop_rice_stage3` | Rice Paddy Shoot Stage 3 | `crops_rice_stage3` |
| `376` | `CropRiceSupporting` | `crop_rice_supporting` | Rice Supporting Foliage | `crops_rice_supporting` |
| `377` | `CropRicePaniclesStage0` | `crop_rice_panicles_stage0` | Rice Panicle Stage 0 | `crops_rice_panicles_stage0` |
| `378` | `CropRicePaniclesStage1` | `crop_rice_panicles_stage1` | Rice Panicle Stage 1 | `crops_rice_panicles_stage1` |
| `379` | `CropRicePaniclesStage2` | `crop_rice_panicles_stage2` | Rice Panicle Stage 2 | `crops_rice_panicles_stage2` |
| `380` | `CropRicePaniclesStage3` | `crop_rice_panicles_stage3` | Rice Panicle Stage 3 | `crops_rice_panicles_stage3` |
| `381` | `CropMelonStemStage0` | `crop_melon_stem_stage0` | Melon Stem Stage 0 | `crops_melon_stem_stage0` |
| `382` | `CropMelonStemStage1` | `crop_melon_stem_stage1` | Melon Stem Stage 1 | `crops_melon_stem_stage1` |
| `383` | `CropMelonStemStage2` | `crop_melon_stem_stage2` | Melon Stem Stage 2 | `crops_melon_stem_stage2` |
| `384` | `CropMelonStemAttached` | `crop_melon_stem_attached` | Attached Melon Stem | `crops_melon_stem_attached` |
| `385` | `CropPumpkinStemStage0` | `crop_pumpkin_stem_stage0` | Pumpkin Stem Stage 0 | `crops_pumpkin_stem_stage0` |
| `386` | `CropPumpkinStemStage1` | `crop_pumpkin_stem_stage1` | Pumpkin Stem Stage 1 | `crops_pumpkin_stem_stage1` |
| `387` | `CropPumpkinStemStage2` | `crop_pumpkin_stem_stage2` | Pumpkin Stem Stage 2 | `crops_pumpkin_stem_stage2` |
| `388` | `CropPumpkinStemAttached` | `crop_pumpkin_stem_attached` | Attached Pumpkin Stem | `crops_pumpkin_stem_attached` |
| `391` | `WildCarrots` | `wild_carrots` | Wild Carrots | `wild_carrots` |
| `392` | `WildPotatoes` | `wild_potatoes` | Wild Potatoes | `wild_potatoes` |
| `393` | `WildBeetroots` | `wild_beetroots` | Wild Beetroots | `wild_beetroots` |
| `394` | `WildOnions` | `wild_onions` | Wild Onions | `wild_onions` |
| `395` | `WildGarlic` | `wild_garlic` | Wild Garlic | `wild_garlic` |
| `396` | `WildCabbages` | `wild_cabbages` | Wild Cabbages | `wild_cabbages` |
| `397` | `WildLettuce` | `wild_lettuce` | Wild Lettuce | `wild_lettuce` |
| `398` | `WildTomatoes` | `wild_tomatoes` | Wild Tomatoes | `wild_tomatoes` |
| `399` | `WildWheatBottom` | `wild_wheat_bottom` | Wild Wheat | `wild_wheat_bottom` |
| `400` | `WildWheatTop` | `wild_wheat_top` | Wild Wheat | `wild_wheat_top` |
| `401` | `WildBarleyBottom` | `wild_barley_bottom` | Wild Barley | `wild_barley_bottom` |
| `402` | `WildBarleyTop` | `wild_barley_top` | Wild Barley | `wild_barley_top` |
| `403` | `WildRiceBottom` | `wild_rice_bottom` | Wild Rice | `wild_rice_bottom` |
| `404` | `WildRiceTop` | `wild_rice_top` | Wild Rice | `wild_rice_top` |
| `405` | `WildSugarCaneBottom` | `wild_sugar_cane_bottom` | Wild Sugar Cane | `wild_sugar_cane_bottom` |
| `406` | `WildSugarCaneTop` | `wild_sugar_cane_top` | Wild Sugar Cane | `wild_sugar_cane_top` |
| `407` | `WildMelon` | `wild_melon` | Wild Melon | `crops_melon_side` |
| `408` | `WildPumpkin` | `wild_pumpkin` | Wild Pumpkin | `crops_pumpkin_side` |
| `434` | `CropCocoaStage0` | `crop_cocoa_stage0` | Cocoa Pod | `crops_cocoa_stage0` |
| `435` | `CropCocoaStage1` | `crop_cocoa_stage1` | Cocoa Pod | `crops_cocoa_stage1` |
| `436` | `CropCocoaStage2` | `crop_cocoa_stage2` | Cocoa Pod | `crops_cocoa_stage2` |
| `437` | `CropCoconutStage0` | `crop_coconut_stage0` | Coconut | `crops_coconut_hanging_stage1` |
| `438` | `CropCoconutStage1` | `crop_coconut_stage1` | Coconut | `crops_coconut_hanging_stage2` |
| `439` | `CropCoconutStage2` | `crop_coconut_stage2` | Coconut | `crops_coconut_hanging_stage3` |
| `558` | `WildSweetBerries` | `wild_sweet_berries` | Wild Sweet Berries | `wild_sweet_berry` |
| `559` | `WildBlueBerries` | `wild_blue_berries` | Wild Blue Berries | `wild_blue_berry` |

---

## 14. Lighting, Furniture & Decorations (`decorations`) — 80 Entries

Torches, lamps, campfires, candles, globes, flower pots, crates, barrels, bookshelves, and architectural blocks.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `167` | `FossilBitumen` | `fossil_bitumen` | Fossil Bitumen | `fossil_bitumen` |
| `169` | `FossilMatrix` | `fossil_matrix` | Fossil Matrix | `fossil_matrix` |
| `178` | `Delesseria` | `delesseria` | Delesseria | `vege_delesseria` |
| `185` | `RedAlgae` | `red_algae` | Red Algae | `vege_red_algae` |
| `200` | `AntHill` | `ant_hill` | Ant Hill | `nest_ant_hill` |
| `201` | `AntHillOpen` | `ant_hill_open` | Ant Hill Open | `nest_ant_hill_open` |
| `207` | `PoopBlock` | `poop_block` | Poop | `organic_poop` |
| `208` | `SilkCocoon` | `silk_cocoon` | Wild Silk Cocoon | `nest_silk_cocoon_side` |
| `209` | `SlimeGreen` | `slime_green` | Green Slime | `organic_slime_green` |
| `210` | `SlimeRed` | `slime_red` | Red Slime | `organic_slime_red` |
| `211` | `SlimeBlue` | `slime_blue` | Blue Slime | `organic_slime_blue` |
| `212` | `SpiderEgg` | `spider_egg` | Spider Egg Sac | `nest_spider_egg_side` |
| `213` | `AndesiteBricks` | `andesite_bricks` | Andesite Bricks | `deco_andesite_bricks` |
| `214` | `ArgilliteBricks` | `argillite_bricks` | Argillite Bricks | `deco_argillite_bricks` |
| `215` | `Barrel` | `barrel` | Barrel | `util_barrel_side` |
| `216` | `BasaltBricks` | `basalt_bricks` | Basalt Bricks | `deco_basalt_bricks` |
| `217` | `Bookshelf` | `bookshelf` | Bookshelf | `util_bookshelf_side` |
| `218` | `BookshelfEmpty` | `bookshelf_empty` | Empty Bookshelf | `util_bookshelf_side` |
| `219` | `BrickBlue` | `brick_blue` | Bluish Clay Bricks | `deco_clay_bricks_bluish` |
| `220` | `BrickRed` | `brick_red` | Reddish Clay Bricks | `deco_clay_bricks_reddish` |
| `221` | `Crate` | `crate` | Empty Crate | `util_crate_side` |
| `222` | `EmitLampBlue` | `emit_lamp_blue` | Blue Lamp | `emit_lamp_blue_side_on` |
| `223` | `EmitLampGreen` | `emit_lamp_green` | Green Lamp | `emit_lamp_green_side_on` |
| `224` | `EmitLampRed` | `emit_lamp_red` | Red Lamp | `emit_lamp_red_side_on` |
| `225` | `EmitLampWarm` | `emit_lamp_warm` | Warm Lamp | `emit_lamp_warm_side_on` |
| `226` | `EmitTorchBlue` | `emit_torch_blue` | Blue Torch | `emit_torch_blue` |
| `227` | `EmitTorchFire` | `emit_torch_fire` | Fire Torch | `emit_torch_fire` |
| `228` | `EmitTorchGreen` | `emit_torch_green` | Green Torch | `emit_torch_green` |
| `229` | `EmitTorchRed` | `emit_torch_red` | Red Torch | `emit_torch_red` |
| `230` | `EmitTorchWarm` | `emit_torch_warm` | Warm Torch | `emit_torch_warm` |
| `231` | `Fabric` | `fabric` | Fabric | `deco_fabric` |
| `232` | `GabbroBricks` | `gabbro_bricks` | Gabbro Bricks | `deco_gabbro_bricks` |
| `233` | `GraniteBricks` | `granite_bricks` | Granite Bricks | `deco_granite_bricks` |
| `234` | `LimestoneBricks` | `limestone_bricks` | Limestone Bricks | `deco_limestone_bricks` |
| `235` | `MarbleBricks` | `marble_bricks` | Marble Bricks | `deco_marble_bricks` |
| `236` | `PathDirty` | `path_dirty` | Dirty Path | `deco_path_dirty` |
| `237` | `PathSandy` | `path_sandy` | Sandy Path | `deco_path_sandy` |
| `238` | `PathSnowy` | `path_snowy` | Snowy Path | `deco_path_snowy` |
| `239` | `PathStony` | `path_stony` | Stony Path | `deco_path_stony` |
| `240` | `Plaster` | `plaster` | Plaster | `deco_plaster` |
| `241` | `Shingles` | `shingles` | Shingles | `deco_shingles` |
| `242` | `Wool` | `wool` | Wool | `deco_wool` |
| `315` | `ElementFire` | `element_fire` | Fire | `element_fire` |
| `389` | `MelonBlock` | `melon_block` | Melon | `crops_melon_side` |
| `390` | `PumpkinBlock` | `pumpkin_block` | Pumpkin | `crops_pumpkin_side` |
| `432` | `StickPile` | `stick_pile` | Pile of Sticks | `stick_pile` |
| `443` | `EmitLampBlueOff` | `emit_lamp_blue_off` | Blue Lamp | `emit_lamp_blue_side` |
| `444` | `EmitLampGreenOff` | `emit_lamp_green_off` | Green Lamp | `emit_lamp_green_side` |
| `445` | `EmitLampRedOff` | `emit_lamp_red_off` | Red Lamp | `emit_lamp_red_side` |
| `446` | `EmitLampWarmOff` | `emit_lamp_warm_off` | Warm Lamp | `emit_lamp_warm_side` |
| `447` | `Campfire` | `deco_campfire` | Campfire | `deco_campfire` |
| `448` | `CampfireUnlit` | `deco_campfire_unlit` | Campfire | `deco_campfire` |
| `474` | `Ceramic` | `ceramic` | Ceramic | `deco_ceramic` |
| `477` | `Globe` | `deco_globe` | Globe | `deco_globe_stand` |
| `478` | `Candle` | `deco_candle` | Candle | `deco_candle` |
| `479` | `CandleLit` | `deco_candle_lit` | Lit Candle | `deco_candle_lit` |
| `506` | `SlimeBallGreen` | `slime_ball_green` | Green Slime Ball | `drop_slime_ball_green` |
| `507` | `SlimeBallRed` | `slime_ball_red` | Red Slime Ball | `drop_slime_ball_red` |
| `508` | `SlimeBallBlue` | `slime_ball_blue` | Blue Slime Ball | `drop_slime_ball_blue` |
| `510` | `DropFeather` | `drop_feather` | Feather | `drop_feather` |
| `511` | `DropLeather` | `drop_leather` | Leather | `drop_leather` |
| `512` | `DropRabbitHide` | `drop_rabbit_hide` | Rabbit Hide | `drop_rabbit_hide` |
| `513` | `DropRabbitFoot` | `drop_rabbit_foot` | Rabbit's Foot | `drop_rabbit_foot` |
| `514` | `DropRicePanicle` | `drop_rice_panicle` | Rice Panicle | `drop_rice_panicle` |
| `515` | `DropMossClump` | `drop_moss_clump` | Moss Clump | `drop_moss_clump` |
| `516` | `DropTallow` | `drop_tallow` | Tallow | `drop_tallow` |
| `526` | `DropRawCoal` | `drop_raw_coal` | Raw Coal | `drop_raw_coal` |
| `527` | `DropRawCopper` | `drop_raw_copper` | Raw Copper | `drop_raw_copper` |
| `528` | `DropRawIron` | `drop_raw_iron` | Raw Iron | `drop_raw_iron` |
| `529` | `DropRawSilver` | `drop_raw_silver` | Raw Silver | `drop_raw_silver` |
| `530` | `DropRawGold` | `drop_raw_gold` | Raw Gold | `drop_raw_gold` |
| `531` | `DropRawSulfur` | `drop_raw_sulfur` | Raw Sulfur | `drop_raw_sulfur` |
| `532` | `DropRawUranium` | `drop_raw_uranium` | Raw Uranium | `drop_raw_uranium` |
| `533` | `DropGemDiamond` | `drop_gem_diamond` | Diamond | `drop_gem_diamond` |
| `534` | `DropGemEmerald` | `drop_gem_emerald` | Emerald | `drop_gem_emerald` |
| `535` | `DropGemJade` | `drop_gem_jade` | Jade | `drop_gem_jade` |
| `536` | `DropGemRuby` | `drop_gem_ruby` | Ruby | `drop_gem_ruby` |
| `537` | `DropGemSapphire` | `drop_gem_sapphire` | Sapphire | `drop_gem_sapphire` |
| `538` | `DropGemTopaz` | `drop_gem_topaz` | Topaz | `drop_gem_topaz` |
| `544` | `DropPoop` | `drop_poop` | Poop Clump | `drop_poop` |

---

## 15. Tools, Buckets & Weapons (`tools`) — 24 Entries

Flint tools, spears, fire starter, and ceramic/iron liquid buckets.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `453` | `ToolFireStarter` | `tool_fire_starter` | Fire Starter | `tool_fire_starter` |
| `454` | `ToolFlintAxe` | `tool_flint_axe` | Flint Axe | `tool_flint_axe` |
| `455` | `ToolFlintHammer` | `tool_flint_hammer` | Flint Hammer | `tool_flint_hammer` |
| `456` | `ToolFlintHoe` | `tool_flint_hoe` | Flint Hoe | `tool_flint_hoe` |
| `457` | `ToolFlintKnife` | `tool_flint_knife` | Flint Knife | `tool_flint_knife` |
| `458` | `ToolFlintPickaxe` | `tool_flint_pickaxe` | Flint Pickaxe | `tool_flint_pickaxe` |
| `459` | `ToolFlintShears` | `tool_flint_shears` | Flint Shears | `tool_flint_shears` |
| `460` | `ToolFlintShovel` | `tool_flint_shovel` | Flint Shovel | `tool_flint_shovel` |
| `480` | `ToolFlintSpear` | `tool_flint_spear` | Flint Spear | `tool_flint_spear` |
| `481` | `ToolCeramicBucketEmpty` | `tool_ceramic_bucket_empty` | Ceramic Bucket | `tool_ceramic_bucket_empty` |
| `482` | `ToolCeramicBucketWater` | `tool_ceramic_bucket_water` | Ceramic Water Bucket | `tool_ceramic_bucket_water` |
| `484` | `ToolCeramicBucketMilk` | `tool_ceramic_bucket_milk` | Ceramic Milk Bucket | `tool_ceramic_bucket_milk` |
| `485` | `ToolCeramicBucketBlood` | `tool_ceramic_bucket_blood` | Ceramic Blood Bucket | `tool_ceramic_bucket_blood` |
| `486` | `ToolIronBucketEmpty` | `tool_iron_bucket_empty` | Iron Bucket | `tool_iron_bucket_empty` |
| `487` | `ToolIronBucketWater` | `tool_iron_bucket_water` | Iron Water Bucket | `tool_iron_bucket_water` |
| `489` | `ToolIronBucketMilk` | `tool_iron_bucket_milk` | Iron Milk Bucket | `tool_iron_bucket_milk` |
| `490` | `ToolIronBucketLava` | `tool_iron_bucket_lava` | Iron Lava Bucket | `tool_iron_bucket_lava` |
| `491` | `ToolIronBucketCoreMagma` | `tool_iron_bucket_core_magma` | Iron Core Magma Bucket | `tool_iron_bucket_core_magma` |
| `492` | `ToolIronBucketMolten` | `tool_iron_bucket_molten` | Iron Molten Metal Bucket | `tool_iron_bucket_molten` |
| `493` | `ToolIronBucketAcid` | `tool_iron_bucket_acid` | Iron Acid Bucket | `tool_iron_bucket_acid` |
| `494` | `ToolIronBucketBlood` | `tool_iron_bucket_blood` | Iron Blood Bucket | `tool_iron_bucket_blood` |
| `495` | `ToolIronBucketOoze` | `tool_iron_bucket_ooze` | Iron Ooze Bucket | `tool_iron_bucket_ooze` |
| `496` | `ToolIronBucketSludge` | `tool_iron_bucket_sludge` | Iron Sludge Bucket | `tool_iron_bucket_sludge` |
| `497` | `ToolIronBucketTar` | `tool_iron_bucket_tar` | Iron Tar Bucket | `tool_iron_bucket_tar` |

---

## 16. Equipment, Rings & Necklaces (`equipment`) — 18 Entries

Wearable utility gear, rings, and gem/crystal necklaces.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `452` | `ItemPlantString` | `item_plant_string` | Plant String | `craft_plant_string` |
| `483` | `ToolCeramicBucketSpringWater` | `tool_ceramic_bucket_spring_water` | Ceramic Spring Water Bucket | `tool_ceramic_bucket_spring_water` |
| `488` | `ToolIronBucketSpringWater` | `tool_iron_bucket_spring_water` | Iron Spring Water Bucket | `tool_iron_bucket_spring_water` |
| `498` | `CraftString` | `craft_string` | String | `craft_string` |
| `518` | `EquipQuiver` | `equip_quiver` | Quiver | `equip_quiver` |
| `545` | `EquipRingCopper` | `equip_ring_copper` | Copper Ring | `equip_ring_copper` |
| `546` | `EquipRingIron` | `equip_ring_iron` | Iron Ring | `equip_ring_iron` |
| `547` | `EquipRingSilver` | `equip_ring_silver` | Silver Ring | `equip_ring_silver` |
| `548` | `EquipRingGold` | `equip_ring_gold` | Gold Ring | `equip_ring_gold` |
| `549` | `EquipRingSapphire` | `equip_ring_sapphire` | Sapphire Ring | `equip_ring_sapphire` |
| `550` | `EquipRingCitrine` | `equip_ring_citrine` | Citrine Ring | `equip_ring_citrine` |
| `551` | `EquipRingJade` | `equip_ring_jade` | Jade Ring | `equip_ring_jade` |
| `552` | `EquipRingDiamond` | `equip_ring_diamond` | Diamond Ring | `equip_ring_diamond` |
| `553` | `EquipRingAmethyst` | `equip_ring_amethyst` | Amethyst Ring | `equip_ring_amethyst` |
| `554` | `EquipRingAquamarine` | `equip_ring_aquamarine` | Aquamarine Ring | `equip_ring_aquamarine` |
| `555` | `EquipRingEmerald` | `equip_ring_emerald` | Emerald Ring | `equip_ring_emerald` |
| `556` | `EquipRingRuby` | `equip_ring_ruby` | Ruby Ring | `equip_ring_ruby` |
| `557` | `EquipRingTopaz` | `equip_ring_topaz` | Topaz Ring | `equip_ring_topaz` |

---

## 17. Crafting Materials, Ingots, Gems & Drops (`materials`) — 44 Entries

Raw ores, ingots, gems, crystal shards, clay/mud clumps, seeds, and crafting ingredients.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `141` | `GemDiamondRough` | `gem_diamond_rough` | Rough Diamond Block | `gem_diamond_rough` |
| `142` | `GemEmeraldRough` | `gem_emerald_rough` | Rough Emerald Block | `gem_emerald_rough` |
| `143` | `GemJadeRough` | `gem_jade_rough` | Rough Jade Block | `gem_jade_rough` |
| `144` | `GemRubyRough` | `gem_ruby_rough` | Rough Ruby Block | `gem_ruby_rough` |
| `145` | `GemSapphireRough` | `gem_sapphire_rough` | Rough Sapphire Block | `gem_sapphire_rough` |
| `146` | `GemTopazRough` | `gem_topaz_rough` | Rough Topaz Block | `gem_topaz_rough` |
| `409` | `ItemWheatSeeds` | `item_wheat_seeds` | Wheat Seeds | `seed_wheat` |
| `410` | `ItemBarleySeeds` | `item_barley_seeds` | Barley Seeds | `seed_barley` |
| `411` | `ItemBeetrootSeeds` | `item_beetroot_seeds` | Beetroot Seeds | `seed_beetroot` |
| `412` | `ItemCabbageSeeds` | `item_cabbage_seeds` | Cabbage Seeds | `seed_cabbage` |
| `413` | `ItemTomatoSeeds` | `item_tomato_seeds` | Tomato Seeds | `seed_tomato` |
| `414` | `ItemMelonSeeds` | `item_melon_seeds` | Melon Seeds | `seed_melon` |
| `415` | `ItemPumpkinSeeds` | `item_pumpkin_seeds` | Pumpkin Seeds | `seed_pumpkin` |
| `416` | `ItemWheat` | `item_wheat` | Wheat | `food_wheat` |
| `417` | `ItemBarley` | `item_barley` | Barley | `food_barley` |
| `418` | `ItemRice` | `item_rice` | Rice | `food_rice` |
| `419` | `ItemCarrot` | `item_carrot` | Carrot | `food_carrot` |
| `420` | `ItemPotato` | `item_potato` | Potato | `food_potato` |
| `421` | `ItemBeetroot` | `item_beetroot` | Beetroot | `food_beetroot` |
| `422` | `ItemOnion` | `item_onion` | Onion | `food_onion` |
| `423` | `ItemGarlicBulb` | `item_garlic_bulb` | Garlic Bulb | `food_garlic_bulb` |
| `424` | `ItemCabbage` | `item_cabbage` | Cabbage | `food_cabbage` |
| `425` | `ItemLettuce` | `item_lettuce` | Lettuce | `food_lettuce` |
| `426` | `ItemTomato` | `item_tomato` | Tomato | `food_tomato` |
| `427` | `ItemMelonSlice` | `item_melon_slice` | Melon Slice | `food_melon_slice` |
| `428` | `ItemPumpkinSlice` | `item_pumpkin_slice` | Pumpkin Slice | `food_pumpkin_slice` |
| `429` | `ItemSugarCane` | `item_sugar_cane` | Sugar Cane | `drop_sugar_cane` |
| `430` | `ItemSugar` | `item_sugar` | Sugar | `food_sugar` |
| `431` | `ItemBoneMeal` | `item_bone_meal` | Bone Meal | `craft_bone_meal` |
| `433` | `ItemStick` | `item_stick` | Stick | `drop_stick` |
| `440` | `ItemCocoaBeans` | `item_cocoa_beans` | Cocoa Beans | `food_cocoa_beans` |
| `441` | `ItemCoconut` | `item_coconut` | Coconut | `food_coconut` |
| `450` | `ItemFlintShard` | `item_flint_shard` | Flint Shard | `craft_flint_shard` |
| `451` | `ItemPlantFiber` | `item_plant_fiber` | Plant Fiber | `drop_plant_fiber` |
| `499` | `CraftCeramic` | `craft_ceramic` | Raw Ceramic | `craft_ceramic` |
| `500` | `CraftClayBrickBlue` | `craft_clay_brick_bluish` | Bluish Clay Brick | `craft_clay_brick_bluish` |
| `501` | `CraftClayBrickRed` | `craft_clay_brick_reddish` | Reddish Clay Brick | `craft_clay_brick_reddish` |
| `519` | `CraftCharcoal` | `craft_charcoal` | Charcoal | `craft_charcoal` |
| `520` | `CraftCopperIngot` | `craft_copper_ingot` | Copper Ingot | `craft_copper_ingot` |
| `521` | `CraftIronIngot` | `craft_iron_ingot` | Iron Ingot | `craft_iron_ingot` |
| `522` | `CraftSilverIngot` | `craft_silver_ingot` | Silver Ingot | `craft_silver_ingot` |
| `523` | `CraftGoldIngot` | `craft_gold_ingot` | Gold Ingot | `craft_gold_ingot` |
| `524` | `CraftSulfurPowder` | `craft_sulfur_powder` | Sulfur Powder | `craft_sulfur_powder` |
| `525` | `CraftUraniumRod` | `craft_uranium_rod` | Uranium Rod | `craft_uranium_rod` |

---

## 18. Foods, Drinks & Culinary Containers (`consumables`) — 63 Entries

Prepared meals, roasted/cooked meats, soups, pastries, drinks, bowls, and bottles.

| ID | Variant | Block/Item ID | Display Name | Primary Texture |
| :-: | :--- | :--- | :--- | :--- |
| `560` | `CraftBowl` | `craft_bowl` | Wooden Bowl | `craft_bowl` |
| `561` | `CraftGlassBottle` | `craft_glass_bottle` | Glass Bottle | `craft_glass_bottle` |
| `562` | `DrinkAppleCider` | `drink_apple_cider` | Apple Cider | `drink_apple_cider` |
| `563` | `DrinkBerryJuice` | `drink_berry_juice` | Berry Juice | `drink_berry_juice` |
| `564` | `DrinkCoconutWater` | `drink_coconut_water` | Coconut Water | `drink_coconut_water` |
| `565` | `DrinkHerbalTea` | `drink_herbal_tea` | Herbal Tea | `drink_herbal_tea` |
| `566` | `DrinkHoneyBottle` | `drink_honey_bottle` | Honey Bottle | `drink_honey_bottle` |
| `567` | `DrinkHotCocoa` | `drink_hot_cocoa` | Hot Cocoa | `drink_hot_cocoa` |
| `568` | `DrinkMelonJuice` | `drink_melon_juice` | Melon Juice | `drink_melon_juice` |
| `569` | `DrinkMilkBottle` | `drink_milk_bottle` | Milk Bottle | `drink_milk_bottle` |
| `570` | `DrinkWaterBottle` | `drink_water_bottle` | Water Bottle | `drink_water_bottle` |
| `571` | `FoodApple` | `food_apple` | Apple | `food_apple` |
| `572` | `FoodApplePie` | `food_apple_pie` | Apple Pie | `food_apple_pie` |
| `573` | `FoodApplePieSlice` | `food_apple_pie_slice` | Apple Pie Slice | `food_apple_pie_slice` |
| `574` | `FoodBacon` | `food_bacon` | Raw Bacon | `food_bacon` |
| `575` | `FoodBaconAndEggs` | `food_bacon_and_eggs` | Bacon & Eggs | `food_bacon_and_eggs` |
| `576` | `FoodBaconCooked` | `food_bacon_cooked` | Cooked Bacon | `food_bacon_cooked` |
| `577` | `FoodBakedPotato` | `food_baked_potato` | Baked Potato | `food_baked_potato` |
| `578` | `FoodBeef` | `food_beef` | Raw Beef | `food_beef` |
| `579` | `FoodBeefCooked` | `food_beef_cooked` | Cooked Beef | `food_beef_cooked` |
| `580` | `FoodBeetrootSoup` | `food_beetroot_soup` | Beetroot Soup | `food_beetroot_soup` |
| `581` | `FoodBlueBerries` | `food_blue_berries` | Blueberries | `food_blue_berries` |
| `582` | `FoodBread` | `food_bread` | Bread | `food_bread` |
| `583` | `FoodCake` | `food_cake` | Cake | `food_cake` |
| `584` | `FoodCakeSlice` | `food_cake_slice` | Cake Slice | `food_cake_slice` |
| `585` | `FoodChicken` | `food_chicken` | Raw Chicken | `food_chicken` |
| `586` | `FoodChickenCooked` | `food_chicken_cooked` | Cooked Chicken | `food_chicken_cooked` |
| `587` | `FoodChickenCuts` | `food_chicken_cuts` | Raw Chicken Cuts | `food_chicken_cuts` |
| `588` | `FoodChickenCutsCooked` | `food_chicken_cuts_cooked` | Cooked Chicken Cuts | `food_chicken_cuts_cooked` |
| `589` | `FoodCod` | `food_cod` | Raw Cod | `food_cod` |
| `590` | `FoodCodCooked` | `food_cod_cooked` | Cooked Cod | `food_cod_cooked` |
| `591` | `FoodCookedRice` | `food_cooked_rice` | Cooked Rice | `food_cooked_rice` |
| `592` | `FoodCookie` | `food_cookie` | Cookie | `food_cookie` |
| `593` | `FoodEgg` | `food_egg` | Egg | `food_egg` |
| `594` | `FoodFriedEgg` | `food_fried_egg` | Fried Egg | `food_fried_egg` |
| `595` | `FoodFriedRice` | `food_fried_rice` | Fried Rice | `food_fried_rice` |
| `596` | `FoodFruitSalad` | `food_fruit_salad` | Fruit Salad | `food_fruit_salad` |
| `597` | `FoodGarlicBread` | `food_garlic_bread` | Garlic Bread | `food_garlic_bread` |
| `598` | `FoodHam` | `food_ham` | Raw Ham | `food_ham` |
| `599` | `FoodHamSmoked` | `food_ham_smoked` | Smoked Ham | `food_ham_smoked` |
| `600` | `FoodMixedSalad` | `food_mixed_salad` | Mixed Salad | `food_mixed_salad` |
| `601` | `FoodMushroomStew` | `food_mushroom_stew` | Mushroom Stew | `food_mushroom_stew` |
| `602` | `FoodMutton` | `food_mutton` | Raw Mutton | `food_mutton` |
| `603` | `FoodMuttonChops` | `food_mutton_chops` | Raw Mutton Chops | `food_mutton_chops` |
| `604` | `FoodMuttonChopsCooked` | `food_mutton_chops_cooked` | Cooked Mutton Chops | `food_mutton_chops_cooked` |
| `605` | `FoodMuttonCooked` | `food_mutton_cooked` | Cooked Mutton | `food_mutton_cooked` |
| `606` | `FoodPorkchop` | `food_porkchop` | Raw Porkchop | `food_porkchop` |
| `607` | `FoodPorkchopCooked` | `food_porkchop_cooked` | Cooked Porkchop | `food_porkchop_cooked` |
| `608` | `FoodPufferfish` | `food_pufferfish` | Pufferfish | `food_pufferfish` |
| `609` | `FoodRabbit` | `food_rabbit` | Raw Rabbit | `food_rabbit` |
| `610` | `FoodRabbitCooked` | `food_rabbit_cooked` | Cooked Rabbit | `food_rabbit_cooked` |
| `611` | `FoodRottenFlesh` | `food_rotten_flesh` | Rotten Flesh | `food_rotten_flesh` |
| `612` | `FoodSalmon` | `food_salmon` | Raw Salmon | `food_salmon` |
| `613` | `FoodSalmonCooked` | `food_salmon_cooked` | Cooked Salmon | `food_salmon_cooked` |
| `614` | `FoodSalmonRoll` | `food_salmon_roll` | Salmon Roll | `food_salmon_roll` |
| `615` | `FoodSalmonSlice` | `food_salmon_slice` | Salmon Slice | `food_salmon_slice` |
| `616` | `FoodStuffedPumpkin` | `food_stuffed_pumpkin` | Stuffed Pumpkin | `food_stuffed_pumpkin` |
| `617` | `FoodSweetBerries` | `food_sweet_berries` | Sweet Berries | `food_sweet_berries` |
| `618` | `FoodSweetBerryCheesecake` | `food_sweet_berry_cheesecake` | Berry Cheesecake | `food_sweet_berry_cheesecake` |
| `619` | `FoodSweetBerryCheesecakeSlice` | `food_sweet_berry_cheesecake_slice` | Berry Cheesecake Slice | `food_sweet_berry_cheesecake_slice` |
| `620` | `FoodTropicalFish` | `food_tropical_fish` | Tropical Fish | `food_tropical_fish` |
| `621` | `FoodVegetableSoup` | `food_vegetable_soup` | Vegetable Soup | `food_vegetable_soup` |
| `622` | `FoodWheatDough` | `food_wheat_dough` | Wheat Dough | `food_wheat_dough` |

---
