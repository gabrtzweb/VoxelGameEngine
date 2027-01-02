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

Connected to `src/entities/`, `assets/models/entities/`, `assets/textures/entities/`, and the Journal Bestiary (**90** total entities: **63** Wildlife, **18** Hostile Enemies, **9** Playable-Race NPCs).

### 5.1 Hostile Factions (18) — `[Lore TBD]`

Custom-UV articulated 3D rigs (`assets/models/entities/enemy_*.json`) with **54** hand-shaded pixel-art UV variants (`3` skin/gear tones per subrace), **no baked weapons** (ready for future equipped in-game items), dedicated combat/idle audio, OBB hitboxes, hovering/squash-stretch kinematics, and live 3D isometric portraits.

| Family | Subrace | Entity ID | Model / Scale | Habitat / Notes |
| :--- | :--- | :--- | :--- | :--- |
| Orcs | Plains Orc | `orc_plains` | `enemy_orc.json` (`~2.20 m`) | Temperate open plains — `[TBD]` |
| Orcs | Ash Orc | `orc_ash` | `enemy_orc.json` (`~2.20 m`) | Volcanic / ashlands — `[TBD]` |
| Orcs | Steppe Orc | `orc_steppe` | `enemy_orc.json` (`~2.20 m`) | Arid steppes & savannas — `[TBD]` |
| Goblins | Forest Goblin | `goblin_forest` | `enemy_goblin.json` (`~1.32 m`) | Dense temperate woodlands — `[TBD]` |
| Goblins | Cave Goblin | `goblin_cave` | `enemy_goblin.json` (`~1.32 m`) | Caverns & underground ruins — `[TBD]` |
| Goblins | Swamp Goblin | `goblin_swamp` | `enemy_goblin.json` (`~1.32 m`) | Wetlands, bayous & marshes — `[TBD]` |
| Trolls | Ice Troll | `troll_ice` | `enemy_troll.json` (`~3.07 m`) | Frozen tundra & glaciers — `[TBD]` |
| Trolls | Rock Troll | `troll_rock` | `enemy_troll.json` (`~3.07 m`) | Highland crags & mountains — `[TBD]` |
| Trolls | Deep Troll | `troll_deep` | `enemy_troll.json` (`~3.07 m`) | Deep subterranean strata — `[TBD]` |
| Skeletons | Skeleton Soldier | `skeleton_soldier` | `enemy_skeleton_soldier.json` (`~1.90 m`) | Crypt, mossy & charred variants — `[TBD]` |
| Skeletons | Skeleton Stalker | `skeleton_stalker` | `enemy_skeleton_stalker.json` (`~1.74 m`) | Hooded lean scout (crypt/mossy/charred) — `[TBD]` |
| Skeletons | Skeleton Brute | `skeleton_brute` | `enemy_skeleton_brute.json` (`~2.30 m`) | Heavy iron-bound juggernaut — `[TBD]` |
| Slimes | Green Slime | `slime_green` | `enemy_slime.json` (`~0.95 m`) | Swamps/forests; drops `DropSlimeBallGreen` |
| Slimes | Blue Slime | `slime_blue` | `enemy_slime.json` (`~0.95 m`) | Cold/mountain biomes; drops `DropSlimeBallBlue` |
| Slimes | Red Slime | `slime_red` | `enemy_slime.json` (`~0.95 m`) | Volcanic/ash biomes; drops `DropSlimeBallRed` |
| Undead | Ghoul | `ghoul` | `enemy_ghoul.json` (`~1.62 m`) | Hunched blocky scavenger — `[TBD]` |
| Spectral | Wraith | `wraith` | `enemy_wraith.json` (`~2.10 m`, hover) | Hooded void figure with glowing eyes & exposed ribs |
| Spectral | Banshee | `banshee` | `enemy_banshee.json` (`~2.00 m`, hover) | Translucent wailing spirit with flowing hair |

### 5.2 Playable-Race NPCs (9) — `[Lore TBD]`

`npc_nordling`, `npc_sunlander`, `npc_coastal_human`, `npc_wood_elf`, `npc_dark_elf`, `npc_high_elf`, `npc_mountain_dwarf`, `npc_deep_dwarf`, `npc_hill_dwarf` (share the player's articulated 2-segment rig, dynamic skin compositor, hair/beard styles, and voice profiles).

### 5.3 Wildlife Roster Summary (63 Species / 57 Baby Forms)

| Category | Count | Baby Forms | Notes |
| :--- | ---: | ---: | :--- |
| **Aquatic** | 23 | 23 | Complete coverage across freshwater fish, deep-sea, cephalopods, sharks, cetaceans, sea turtle, and opaque jellyfish (adult + baby). |
| **Terrestrial Mammals** | 16 | 16 | Livestock, woodland fauna, primates, polar/bamboo bears, savanna predators, and desert mounts. |
| **Birds & Aerial** | 14 | 14 | Poultry, songbirds, corvids, raptors, seabirds, scavengers, waterfowl, and cave bats. |
| **Insects & Arachnids** | 6 | 0 | Adult-only group: ants, termites, small bees, scorpions, woodland spiders, and giant spiders. |
| **Reptiles, Amphibians & Crustaceans** | 4 | 4 | Crocodiles, tortoises, tree frogs, and coastal crabs. |

#### Aquatic (23)

| Species | ID | Baby | Variants | Role / Habitat |
| :--- | :--- | :---: | :---: | :--- |
| Cod | `cod` | Yes | 1 | Cold/temperate ocean fish |
| Salmon | `salmon` | Yes | 2 | River/cold ocean migratory fish |
| Pufferfish | `pufferfish` | Yes | 1 | Warm reef defensive fish |
| Anglerfish | `anglerfish` | Yes | 1 | Deep-sea abyssal predator |
| Bass | `bass` | Yes | 1 | Freshwater lake/river fish |
| Carp | `carp` | Yes | 1 | Calm river/pond fish |
| Catfish | `catfish` | Yes | 1 | Murky swamp/riverbed bottom-dweller |
| Cavefish | `cavefish` | Yes | 1 | Blind subterranean water fish |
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
| Jellyfish | `jelly` | Yes | 1 | Opaque ocean drifter (adult + baby) |

#### Birds & Aerial (14)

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
| Duck | `duck` | Yes | 1 | Pond/river waterfowl |
| Bat | `bat` | Yes | 1 | Nocturnal mountain/cave flier |

#### Terrestrial Mammals (16)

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
| Horse | `horse` | Yes | 3 | Open plains/meadow mount |
| Camel | `camel` | Yes | 1 | Resilient desert herbivore |
| Gorilla | `gorilla` | Yes | 2 | Powerful forest/jungle primate |
| Panda | `panda` | Yes | 2 | Calm bamboo grove bear |
| Polar Bear | `polar_bear` | Yes | 1 | Arctic/tundra apex predator |
| Lion | `lion` | Yes | 1 | Savanna/steppe apex predator |

#### Reptiles, Amphibians & Crustaceans (4) & Insects/Arachnids (6)

| Species | ID | Baby | Variants | Role / Habitat |
| :--- | :--- | :---: | :---: | :--- |
| Crocodile | `crocodile` | Yes | 1 | Swamp/riverbank ambush reptile |
| Tortoise | `tortoise` | Yes | 3 | Slow shelled land reptile |
| Frog | `frog` | Yes | 3 | Wetland/lily-pad amphibian |
| Crab | `crab` | Yes | 3 | Coastal shoreline crustacean |
| Ant | `ant` | No | 1 | Colony insect near ant hills |
| Termite | `termite` | No | 1 | Mound insect in dry biomes |
| Bee | `bee` | No | 1 | Small wildflower pollinator |
| Scorpion | `scorpion` | No | 2 | Desert/jungle venomous arachnid |
| Spider | `spider` | No | 2 | Small woodland/swamp spider |
| Giant Spider | `giant_spider` | No | 2 | Large dark-forest/cave ambusher |

### 5.4 Expansion Recommendations (Backlog)

- **Aquatic:** Complete; optional color variants for `jelly` if more visual variety is desired.
- **Birds & Aerial:** Strong coverage across 14 species; optional goose/owl/eagle variants later.
- **Terrestrial Mammals:** Core roster now solid at 16 species; optional smaller critters (squirrel, raccoon, beaver, badger) or herd megafauna (bison, moose).
- **Reptiles, Amphibians & Insects:** Greatly improved with tortoise, frog, crab, bee, scorpion, and both spiders; optional butterflies, fireflies, dragonflies, snakes, and lizards for future ambient life.

### 5.5 Planned Dark-Fantasy Hostile Backlog (Not Yet Implemented)

Approved future concepts saved for upcoming content waves (kept weapon-free on base rigs so entities can eventually wield in-game items):

| Category | Creature Concept | Archetype / Habitat |
| :--- | :--- | :--- |
| **Constructs & Elementals** | Elemental Golems (*Stone*, *Ice/Frost*, *Magma/Ash*, *Moss/Forest*) | Heavy elite guardians with distinct silhouettes per biome |
| **Beasts & Night Horrors** | Monstrous Vampire (feral winged night hunter, hunched silhouette) | Nocturnal predator in caverns, ruins, and mountain crags |
| **Beasts & Night Horrors** | Werewolf | Bipedal full-moon apex predator tied to the 8-phase lunar cycle |
| **Beasts & Night Horrors** | Siren (abyssal/reef hunter) | Aquatic/coastal supernatural threat around reefs and sea stacks |
| **Beasts & Night Horrors** | Harpy | Airborne cliff & mountain skirmisher |
| **Beasts & Night Horrors** | Gargoyle | Statue ambush guardian perched on ruins, towers, and peaks |
| **Dungeon & Ambush** | Mimic | Disguised chest/container ambush (pairs with v0.4 Phase 6 containers) |
| **Infernal & Draconic** | Imp | Small fast horned skirmisher in volcanic & deep subterranean strata |
| **Infernal & Draconic** | Abyssal Demon | Large horned elite threat in calderas and deepest rock layers |
| **Infernal & Draconic** | Wyvern / Drake | Winged mountain/canyon draconic predator (smaller than Elder Dragons) |
| **Mini-Bosses & Bosses** | Cyclops | One-eyed giant for rare highland/steppe/cavern encounters |
| **Mini-Bosses & Bosses** | Leshen / Corrupted Ancient Ent | Antlered bark-and-branch forest guardian amid ancient groves |
| **Mini-Bosses & Bosses** | Bone Lich | Crypt boss commanding skeletons & arcane runes |
| **Mini-Bosses & Bosses** | Elder Dragon (*Fire/Ash*, *Frost*) | Endgame territorial boss guarding peaks or colossal Phase 5 caverns |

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
