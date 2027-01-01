# World Lore & Regional Identity Design (Phase 8 Skeleton)

> [!NOTE]
> **Status: Design Skeleton (Draft)**  
> This document defines the structure for **Version 0.4 — Phase 8 (Lore, Worldbuilding & Regional Identity)**. Content will be authored and finalized in upcoming worldbuilding sessions. All official names must stay synchronized with `assets/lang/en_us.json` and `assets/lang/pt_br.json`.

---

## 1. World Identity & Cosmology

- **Working World Name:** `[TBD]`
- **Genre / Tone / Creative Pillars:** `[TBD]`
- **Sky, Sun, Moons & Seasons Lore:** `[TBD — 12 months / 336-day calendar, 8 lunar phases, 4 seasons]`
- **Magic, Runes & Ancient Relics:** `[TBD]`

---

## 2. Geography: Continents, Oceans & Archipelagos

Maps placeholder geographic labels in `src/generation/adventure/` to official world lore names.

| Current Placeholder | Official Name (EN) | Official Name (PT-BR) | Short Description | Dominant Biomes |
| :--- | :--- | :--- | :--- | :--- |
| Western Continent | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| Central Continent | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| Eastern Continent | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| Southern Archipelago | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| Volcano Archipelago | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| Major Oceans / Seas | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |

---

## 3. Regions & Key Landmarks (`POI_ANCHORS`)

| Region ID | Official Name (EN) | Official Name (PT-BR) | Continent | Signature Landmark / Prefab | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `region_01` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| `region_02` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| `region_03` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| `region_04` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| `region_05` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| `region_06` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| `region_07` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| `region_08` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| `region_09` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| `region_10` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| `region_11` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| `region_12` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |

---

## 4. Playable Races & Origins Lore

Connected directly to the 3 core races × 3 subraces in `src/player/race.rs`.

| Core Race | Origin (`CharacterSubrace`) | Homeland / Region | Cultural Identity | Key Tension / History |
| :--- | :--- | :--- | :--- | :--- |
| Human | Northern Human (`Nordling`) | `[TBD]` | `[TBD]` | `[TBD]` |
| Human | Southern Human (`Sunlander`) | `[TBD]` | `[TBD]` | `[TBD]` |
| Human | Coastal Human (`CoastalHuman`) | `[TBD]` | `[TBD]` | `[TBD]` |
| Elf | Wood Elf (`WoodElf`) | `[TBD]` | `[TBD]` | `[TBD]` |
| Elf | Dark Elf (`DarkElf`) | `[TBD]` | `[TBD]` | `[TBD]` |
| Elf | High Elf (`HighElf`) | `[TBD]` | `[TBD]` | `[TBD]` |
| Dwarf | Mountain Dwarf (`MountainDwarf`) | `[TBD]` | `[TBD]` | `[TBD]` |
| Dwarf | Deep Dwarf (`DeepDwarf`) | `[TBD]` | `[TBD]` | `[TBD]` |
| Dwarf | Hill Dwarf (`HillDwarf`) | `[TBD]` | `[TBD]` | `[TBD]` |

---

## 5. Creatures, Wildlife & Hostile Factions

Connected to `src/entities/`, `assets/models/entities/`, `assets/textures/entities/`, and the Journal Bestiary (**66** total entities: **48** Wildlife, **9** Hostile Enemies, **9** Playable-Race NPCs).

### 5.1 Hostile Factions (9) — `[Lore TBD]`

| Family | Subrace | Entity ID | Habitat / Notes |
| :--- | :--- | :--- | :--- |
| Orcs | Plains Orc | `orc_plains` | Temperate open plains — `[TBD]` |
| Orcs | Ash Orc | `orc_ash` | Volcanic / ashlands — `[TBD]` |
| Orcs | Steppe Orc | `orc_steppe` | Arid steppes & savannas — `[TBD]` |
| Goblins | Forest Goblin | `goblin_forest` | Dense temperate woodlands — `[TBD]` |
| Goblins | Cave Goblin | `goblin_cave` | Caverns & underground ruins — `[TBD]` |
| Goblins | Swamp Goblin | `goblin_swamp` | Wetlands, bayous & marshes — `[TBD]` |
| Trolls | Ice Troll | `troll_ice` | Frozen tundra & glaciers — `[TBD]` |
| Trolls | Rock Troll | `troll_rock` | Highland crags & mountains — `[TBD]` |
| Trolls | Deep Troll | `troll_deep` | Deep subterranean strata — `[TBD]` |

### 5.2 Playable-Race NPCs (9) — `[Lore TBD]`

`npc_nordling`, `npc_sunlander`, `npc_coastal_human`, `npc_wood_elf`, `npc_dark_elf`, `npc_high_elf`, `npc_mountain_dwarf`, `npc_deep_dwarf`, `npc_hill_dwarf` (share the player's articulated 2-segment rig, dynamic skin compositor, hair/beard styles, and voice profiles).

### 5.3 Wildlife Roster Summary (48 Species / 43 Baby Forms)

| Category | Count | Baby Forms | Notes |
| :--- | ---: | ---: | :--- |
| **Aquatic** | 23 | 20 | Most mature group; covers freshwater fish, deep-sea, cephalopods, sharks, cetaceans, sea turtle, and 3-size jellyfish. |
| **Birds / Aerial** | 12 | 12 | Strong coverage across poultry, songbirds, corvids, raptors, seabirds, and scavengers. |
| **Terrestrial Mammals** | 10 | 10 | Core livestock and woodland fauna; primary gap for future expansion. |
| **Insects** | 2 | 0 | Currently ants and termites only; strong candidate for expansion. |
| **Reptiles** | 1 | 1 | Currently crocodile only; strong candidate alongside amphibians. |

#### Aquatic (23)

| Species | ID | Baby | Variants | Role / Habitat |
| :--- | :--- | :---: | :---: | :--- |
| Cod | `cod` | Yes | 1 | Cold/temperate ocean fish |
| Salmon | `salmon` | Yes | 2 | River/cold ocean migratory fish |
| Pufferfish | `pufferfish` | No | 1 | Warm reef defensive fish |
| Anglerfish | `anglerfish` | Yes | 1 | Deep-sea abyssal predator |
| Bass | `bass` | Yes | 1 | Freshwater lake/river fish |
| Carp | `carp` | Yes | 1 | Calm river/pond fish |
| Catfish | `catfish` | Yes | 1 | Murky swamp/riverbed bottom-dweller |
| Cavefish | `cavefish` | No | 1 | Blind subterranean water fish |
| Koi | `koi` | Yes | 1 | Ornamental pond/spring fish |
| Piranha | `piranha` | Yes | 1 | Aggressive jungle river predator |
| Dolphin | `dolphin` | Yes | 1 | Social open-ocean mammal |
| Squid | `squid` | Yes | 1 | Deep/open-ocean cephalopod |
| Sea Turtle | `turtle` | Yes | 1 | Coastal beach & ocean swimmer |
| Octopus | `octopus` | Yes | 1 | Reef/kelp-forest cephalopod |
| Stingray | `stingray` | Yes | 1 | Sandy seafloor giant swimmer |
| Narwhal | `narwhal` | Yes | 1 | Arctic/frozen sea mammal |
| Reef Shark | `reef_shark` | Yes | 1 | Coastal/reef patrol predator |
| Great White Shark | `great_white_shark` | Yes | 1 | Open-ocean apex predator |
| Hammerhead Shark | `hammerhead_shark` | Yes | 1 | Warm-ocean apex predator |
| Orca | `orca` | Yes | 1 | Cold/open-ocean pack predator |
| Whale | `whale` | Yes | 1 | Open-ocean gentle leviathan |
| Giant Squid | `giant_squid` | Yes | 1 | Abyssal deep-ocean cephalopod |
| Jellyfish | `jelly` | No | 3 (S/M/L) | Opaque ocean drifter in 3 size variants |

#### Birds / Aerial (12)

| Species | ID | Baby | Variants | Role / Habitat |
| :--- | :--- | :---: | :---: | :--- |
| Chicken | `chicken` | Yes | 3 | Domestic farm poultry |
| Owl | `owl` | Yes | 2 | Nocturnal forest raptor |
| Eagle | `eagle` | Yes | 1 | Mountain/cliff soaring raptor |
| Gull | `gull` | Yes | 1 | Coastal seabird |
| Vulture | `vulture` | Yes | 1 | Desert/savanna scavenger |
| Raven | `raven` | Yes | 1 | Woodland/highland corvid |
| Blue Jay | `blue_jay` | Yes | 1 | Temperate forest songbird |
| Canary | `canary` | Yes | 1 | Meadow/grove songbird |
| Cardinal | `cardinal` | Yes | 1 | Woodland songbird |
| Finch | `finch` | Yes | 1 | Grassland/orchard songbird |
| Robin | `robin` | Yes | 1 | Temperate garden/forest songbird |
| Sparrow | `sparrow` | Yes | 1 | Plains/settlement songbird |

#### Terrestrial Mammals (10)

| Species | ID | Baby | Variants | Role / Habitat |
| :--- | :--- | :---: | :---: | :--- |
| Cow | `cow` | Yes | 3 | Pastoral livestock (milkable) |
| Pig | `pig` | Yes | 3 | Farm/woodland omnivore |
| Sheep | `sheep` | Yes | 3 | Pastoral wool livestock |
| Rabbit | `rabbit` | Yes | 3 | Skittish plains/forest/snow prey |
| Deer | `deer` | Yes | 3 | Skittish woodland grazer |
| Wolf | `wolf` | Yes | 3 | Neutral pack predator |
| Bear | `bear` | Yes | 1 | Forest/highland heavy predator |
| Fox | `fox` | Yes | 3 | Nimble woodland/taiga/desert forager |
| Boar | `boar` | Yes | 1 | Forest/scrub tusked bruiser |
| Goat | `goat` | Yes | 3 | Mountain cliff grazer (milkable) |

#### Reptiles (1) & Insects (2)

| Species | ID | Baby | Variants | Role / Habitat |
| :--- | :--- | :---: | :---: | :--- |
| Crocodile | `crocodile` | Yes | 1 | Swamp/riverbank ambush reptile |
| Ant | `ant` | No | 1 | Colony insect near ant hills |
| Termite | `termite` | No | 1 | Mound insect in dry biomes |

### 5.4 Expansion Recommendations (Backlog)

- **Aquatic:** Roster is well-rounded; only optional addition is color variants for `jelly` (e.g., pink, amber, violet drifters).
- **Aerial / Birds:** Already diverse; optional future additions include waterfowl (duck/goose) or cave bats.
- **Terrestrial Mammals (Highest Priority):** Add regional megafauna & biome diversity (e.g., bison/buffalo, moose, horse/donkey, squirrel, raccoon, beaver, badger, mountain lion/tiger, desert camel/gazelle).
- **Reptiles, Amphibians & Insects (High Priority):** Add frogs/toads, snakes, lizards, tortoises, crabs, snails, bees, butterflies, beetles, fireflies, and dragonflies to bring forests, swamps, and deserts alive.

---

## 6. History, Eras & Major Events

| Era | Timespan | Defining Events | Ruins / Artifacts Left Behind |
| :--- | :--- | :--- | :--- |
| `[Era I — TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| `[Era II — TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| `[Current Era — TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |

---

## 7. Cultures, Settlements & Trade Routes

- **Major Settlements & Capitals:** `[TBD]`
- **Guilds, Orders & Factions:** `[TBD]`
- **Maritime & Overland Trade Routes:** `[TBD]`

---

## 8. Localization & Naming Conventions

- **Key prefixes in `assets/lang/`:** `[TBD — e.g. lore.continent.*, lore.region.*, lore.landmark.*]`
- **Style Guide (EN vs. PT-BR proper nouns):** `[TBD]`
