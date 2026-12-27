# Quests, Objectives & Narrative Tracking Design (Phase 9 Skeleton)

> [!NOTE]
> **Status: Design Skeleton (Draft)**  
> This document defines the structure for **Version 0.4 — Phase 9 (Quests, Objectives & Narrative Tracking)**. Quest count, storylines, objectives, and rewards will be planned alongside `docs/lore_design.md` before implementation in `src/menu/quests.rs`.

---

## 1. Design Goals & Quest Categories

- **Main Story Quests:** `[TBD — core narrative arc across the Adventure World]`
- **Regional / Side Quests:** `[TBD — local stories, settlements, NPC favors]`
- **Exploration & Discovery Quests:** `[TBD — biomes, landmarks, ruins, compendium milestones]`
- **Bounties / Repeatable Tasks:** `[TBD]`

---

## 2. Scope & Pacing Targets

- **Planned Main Quest Count:** `[TBD]`
- **Planned Side / Regional Quest Count:** `[TBD]`
- **Chapter / Act Structure:** `[TBD]`
- **Target Level & Region Progression Curve:** `[TBD]`

---

## 3. Quest State Machine & Objective Types

- **Quest States:** `Locked` → `Available` → `Active` → `Completed` / `Failed` *(draft)*
- **Supported Objective Triggers:**
  - `Visit / Discover` (biome, region, or `POI_ANCHORS` landmark)
  - `Gather / Harvest` (blocks, ores, crops, drops)
  - `Craft / Smelt / Cook` (linked to Phase 6 Crafting)
  - `Defeat / Hunt` (mob kills by kind or faction)
  - `Interact / Talk` (NPCs, campfires, shrines, doors, containers)
  - `Build / Place` (shelter, structures, stations)

---

## 4. Rewards & Progression Integration

- **XP & Skill Points:** `[TBD — hooks into PlayerExperience / GrantXpEvent]`
- **Items, Gear & Loot:** `[TBD]`
- **World / NPC / Recipe Unlocks:** `[TBD]`
- **Reputation / Faction Standing:** `[TBD]`

---

## 5. UI & Tracking UX

- **Quests Tab (`src/menu/quests.rs`):** `[TBD — collapsible groups, completed archive, lore notes]`
- **In-Game HUD Tracker:** `[TBD — optional compact active-objective widget]`
- **World Map Integration:** `[TBD — objective pins & directional markers]`
- **Localization Keys (`assets/lang/en_us.json`, `assets/lang/pt_br.json`):** `[TBD]`

---

## 6. Draft Quest Catalog

### Main Story Chapters

| Quest ID | Chapter | Title (EN / PT-BR) | Region / Trigger | Summary | Objectives | Rewards |
| :--- | :---: | :--- | :--- | :--- | :--- | :--- |
| `main_01` | `I` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| `main_02` | `II` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |
| `main_03` | `III` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |

### Regional & Side Quests

| Quest ID | Region / Faction | Title (EN / PT-BR) | Prerequisites | Objectives | Rewards |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `side_01` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |

### Exploration & Discovery Quests

| Quest ID | Region / Biome | Title (EN / PT-BR) | Target | Rewards |
| :--- | :--- | :--- | :--- | :--- |
| `explore_01` | `[TBD]` | `[TBD]` | `[TBD]` | `[TBD]` |

---

## 7. Data Schema & Persistence Notes

- **Quest Definition Format:** `[TBD — code constants vs JSON/RON data files]`
- **Save Scope:** `[TBD — per-world in saves/<slot_id>/world_state.json vs per-character in characters.json]`
