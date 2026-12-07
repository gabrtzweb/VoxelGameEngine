# Biomes Design — Unified 26-Biome Architecture

The world is organized into **26 surface biomes** (`BiomeType` in `src/generation/biome.rs`), grouped into 8 climate/terrain families, plus **4 preserved underground biomes** (`ThermalCaves`, `UndergroundJungle`, `IceCaves`, `MushroomCaves`) that stay dormant until the Phase 11 Subterranean Refactor.

> [!NOTE]
> The old macro/micro biome hierarchy (27 macro + 78 micro biomes) was **fully removed**. A single flat `BiomeType` enum now drives terrain, surface materials, trees, flora, strata, weather, ambience, tints, the Journal compendium, the minimap/world-map legend and localization.
>
> Water bodies and islands are **not** separate biomes: rivers and lakes inherit the surrounding land biome (carved bed + `Mudflats` banks), and islands are simply land biomes (`Rainforest`, `SandyBeach`, `Grasslands`, ...) surrounded by ocean biomes.

---

## 1. Official Biome Catalog

### Oceans *(3)*

| Biome | Highlights |
| :--- | :--- |
| **Warm Ocean** | Turquoise tropical shelf; sand / seagrass-sand / clay seabed, kelp and seagrass meadows, schooling fish. |
| **Cold Ocean** | Deep dark-blue water; gravel / mud / clay seabed, cold-water fauna. |
| **Coral Reefs** | Shallow bright-teal water; `Coralstone` clusters, `Reefstone` boulders and sea-stack spires (reef features are restricted to ocean / coastal biomes only). |

### Coasts *(3)*

| Biome | Highlights |
| :--- | :--- |
| **Sandy Beach** | Pale sand shores with coastal palm groves (also used for coral islands). |
| **Gravel Beach** | Dirty / sandy gravel shingle, sparse palms only in temperate and warm zones. |
| **Mudflats** | Freshwater river / lake banks and estuaries; murky green water, mud and clay, and sparse swamp trees (`Mangrove` in warm zones, `Willow` otherwise) in the same spirit as beach palms. |

### Temperate Plains & Forests *(6)*

| Biome | Highlights |
| :--- | :--- |
| **Grasslands** | Default biome; rolling plains with Oak / Birch clusters, bushes, wildflowers and fallen logs. |
| **Flower Meadow** | Dense flower fields, silt soil patches and Oak / Birch trees. |
| **Verdant Woods** | Mixed Oak, Birch, Pine and Maple forest with peat floor, mulch patches, bushes, fallen logs (including medium and giant variants) and giant mushrooms. |
| **Autumn Forest** | Birch, Oak and Maple (orange / red / yellow) canopies with leaf litter. |
| **Sakura Grove** | Cherry-blossom trees with pink leaf litter and soft meadow ground. |
| **Misty Woods** | Dark, Mirkwood-style forest of towering **Yew-only** trees (Medium slab trunks and Giant 2×2 trunks) with overlapping near-closed canopies, hanging moss and vines, dense ground bushes (`0.44`), Gabbro monoliths, tall `Obsidian` spires topped with `ObsidianSpike`, rare `LiquidTar` bog pits, atmospheric fog and a dim forest floor. |

### Wetlands & Tropics *(4)*

| Biome | Highlights |
| :--- | :--- |
| **Willow Marsh** | Flooded swamp: ~48% shallow murky-green water with grass / mud / peat islands, Willow trees, isolated **Mud-rimmed `LiquidSludge` bog pools** on islands (sludge never touches open water), sparse cattails. |
| **Mangrove Swamp** | Like Willow Marsh but with stilt-root **Mangrove** trees that grow inside shallow water, darker grass and giant mushrooms. |
| **Rainforest** | Emergent Mahogany (Giant 2×2 / Medium / Standard) and palms with hanging vines, mid-trunk boughs and side foliage layers, very dense ground bushes (`0.50`), giant mushrooms, giant 2×2 fallen logs and `AntHill` / `AntHillOpen` mounds. |
| **Bamboo Grove** | Bamboo thickets with Mahogany / Oak understory bushes, fallen logs and ant hills. |

### Arid *(3)*

| Biome | Highlights |
| :--- | :--- |
| **Desert** | Smooth rolling dunes (no mountains), very rare palms, cacti (about a third crowned with a `FlowerCactusFlower`), barrel / prickly-pear cacti, oases with palms, and `WildSugarCane` only on real oasis / riverbanks. |
| **Savanna** | Flat-topped Acacia trees, dry grass, laterite patches and frequent `AntHill` mounds. |
| **Badlands** | Terraced red-rock canyons with strata banding, red sand / clay and dead bushes (formerly *RedrockBadlands*). |

### Mountains *(2)*

| Biome | Highlights |
| :--- | :--- |
| **Alpine Peaks** | Tall snow-capped rock spires, exposed stone and cliffs. |
| **Highland Plateau** | High flat tablelands with sparse pines and rocky cliffs. |

### Cold & Polar *(3)*

| Biome | Highlights |
| :--- | :--- |
| **Taiga** | Pine forest with permafrost / tundra-grass floor, giant mushrooms and fallen pine logs (including giant ones). |
| **Tundra** | Treeless frozen plains with permafrost soil, arctic moss and arctic grass. |
| **Glacier** | Ice spires, packed ice and snow; blue ice speleothems. |

### Volcanic & Geothermal *(2)*

| Biome | Highlights |
| :--- | :--- |
| **Volcanic Wastes** | Basalt / obsidian peaks and craters, charred dead trees, grey water. |
| **Geothermal Basin** | Yellowstone-style hydrothermal field: **rolling hills and knolls with varied elevation**, hot `LiquidSpringWater` pools (and rare `LiquidAcid` ones) **sunken flush into the terrain**, concentric `WhiteGeyserite` / `Geyserite` / `RedGeyserite` sinter rings, vent cores, `CalicheDirt` crust and scattered `Grass` patches (~60% of cells host a pool). |

---

## 2. Cross-Biome Rules

- **Water tints:** Swamp-family biomes (`WillowMarsh`, `MangroveSwamp`, `Mudflats`) use a murky deep-green water tint `[0.13, 0.25, 0.12]`; the Laboratory world samples its own biome map for tints (`set_active_lab_tint_map`) so tints match the biome you are standing in.
- **Fluid logging:** slabs, stairs and other partial shapes are waterlogged by **any** adjacent fluid (water, spring water, acid, sludge, tar, lava).
- **Reef features** (`Coralstone`, `Reefstone` boulders and sea stacks) spawn only in `CoralReefs`, `WarmOcean`, `ColdOcean`, `SandyBeach` and `GravelBeach`.
- **Tree sizes:** most species come in 4 trunk sizes — Slender column, Standard 1×1, **Medium** (1×1 core + flared X-cross root base + 4 hugging vertical slabs) and **Giant 2×2**; tall trees add mid-trunk boughs with side foliage.
- **Tree attachments:** rare `BirdNest` on canopy tops and `BeeNest` hanging under foliage next to the trunk on **any** tree species.
- **Mob spawning:** ground animals and hostiles spawn only on true ground; aerial birds (`Songbird`, `Owl`) may use canopies; fish spawn only in water.

---

## 3. Laboratory Atlas

The Laboratory world (`src/generation/laboratory_map.rs`) is a radial `2,880 × 2,880` showcase containing all 26 surface biomes (central spawn hub + moat, six climate sectors, coastal arcs and floating islands) so every biome can be inspected side-by-side alongside the infinite **Sandbox** procedural world.
