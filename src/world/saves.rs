use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    core::LocalConfig,
    environment::{EnvironmentState, WeatherManager, WeatherType},
    generation::TerrainGenerator,
    map::world_map::{MapWaypoint, WorldWaypoints},
    menu::journal::JournalProgress,
    player::{
        CharacterLifetimeStats, CharacterRoster, GameMode, PLAYER_EYE_HEIGHT, Player, PlayerCamera,
        PlayerExperience, PlayerInventory, PlayerMotion, PlayerVitals, WorldSpawnPoint,
        hotbar::{HOTBAR_SLOT_COUNT, Hotbar},
        inventory::PLAYER_INVENTORY_SLOTS,
    },
    world::{Voxel, WorldModificationStore, WorldSession},
};

pub const SAVES_ROOT_DIR: &str = "saves";
pub const MAX_MANUAL_SAVES: usize = 9;
pub const MAX_AUTO_SAVES: usize = 3;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CampaignSaveMeta {
    pub slot_id: String,
    pub name: String,
    #[serde(default)]
    pub is_autosave: bool,
    #[serde(default)]
    pub autosave_index: Option<u8>,
    pub saved_at_unix: u64,
    pub saved_at_display: String,
    pub seed: u32,
    pub day_count: u32,
    pub time_of_day: f32,
    #[serde(default)]
    pub weather: WeatherType,
    #[serde(default)]
    pub is_time_paused: bool,
    #[serde(default)]
    pub game_mode: GameMode,
    #[serde(default)]
    pub host_character_name: String,
    #[serde(default)]
    pub host_character_id: u64,
    #[serde(default)]
    pub last_character_name: String,
    #[serde(default)]
    pub last_character_level: u32,
    #[serde(default)]
    pub player_pos: [f32; 3],
    #[serde(default)]
    pub player_yaw: f32,
    #[serde(default)]
    pub player_pitch: f32,
    #[serde(default)]
    pub world_stats: CharacterLifetimeStats,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SavedVitals {
    pub health: f32,
    pub mana: f32,
    pub stamina: f32,
    pub hunger: f32,
    pub thirst: f32,
    pub temperature: f32,
    pub oxygen: f32,
    pub rested_timer: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedHotbar {
    pub slots: Vec<Option<String>>,
    pub counts: Vec<u16>,
    pub durabilities: Vec<Option<u16>>,
    pub active_slot: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedSlotItem {
    pub id: String,
    pub count: u16,
    #[serde(default)]
    pub durability: Option<u16>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedInventory {
    pub slots: Vec<Option<String>>,
    pub counts: Vec<u16>,
    pub durabilities: Vec<Option<u16>>,
    pub unlocked_slots: usize,
    pub offhand: Option<SavedSlotItem>,
    pub utility: Option<SavedSlotItem>,
    pub ring: Option<SavedSlotItem>,
    pub necklace: Option<SavedSlotItem>,
    pub gloves: Option<SavedSlotItem>,
    pub cloak: Option<SavedSlotItem>,
    pub helmet: Option<SavedSlotItem>,
    pub chestplate: Option<SavedSlotItem>,
    pub leggings: Option<SavedSlotItem>,
    pub boots: Option<SavedSlotItem>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CampaignWorldState {
    pub hotbar: SavedHotbar,
    pub inventory: SavedInventory,
    pub vitals: SavedVitals,
    #[serde(default)]
    pub waypoints: Vec<MapWaypoint>,
    #[serde(default = "default_next_wp_id")]
    pub next_waypoint_id: u32,
}

fn default_next_wp_id() -> u32 {
    1
}

#[derive(Clone, Debug)]
pub enum SaveWorldRequest {
    NewManual { name: String },
    Overwrite { slot_id: String },
    AutoSave,
}

#[derive(Resource, Clone, Debug, Default)]
pub struct ActiveCampaignSave {
    pub current_slot_id: Option<String>,
    pub current_save_name: String,
    pub host_character_name: String,
    pub host_character_id: u64,
    pub autosave_elapsed_secs: f32,
    pub pending_save: Option<SaveWorldRequest>,
    pub pending_load_slot: Option<String>,
    pub saves_dirty: bool,
}

pub fn slot_dir(slot_id: &str) -> PathBuf {
    Path::new(SAVES_ROOT_DIR).join(slot_id)
}

pub fn is_adventure_world(terrain_gen: &TerrainGenerator) -> bool {
    terrain_gen.adventure_map.is_some() && !terrain_gen.block_lab_mode
}

pub fn list_campaign_saves() -> Vec<CampaignSaveMeta> {
    let root = Path::new(SAVES_ROOT_DIR);
    let Ok(rd) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut saves = Vec::new();
    for entry in rd.flatten() {
        let meta_path = entry.path().join("meta.json");
        let Ok(raw) = std::fs::read_to_string(&meta_path) else {
            continue;
        };
        if let Ok(meta) = serde_json::from_str::<CampaignSaveMeta>(&raw) {
            saves.push(meta);
        }
    }
    saves.sort_by_key(|a| std::cmp::Reverse(a.saved_at_unix));
    saves
}

pub fn manual_save_count() -> usize {
    list_campaign_saves()
        .into_iter()
        .filter(|s| !s.is_autosave)
        .count()
}

pub fn delete_campaign_save(slot_id: &str) -> Result<(), String> {
    let dir = slot_dir(slot_id);
    if !dir.exists() {
        return Ok(());
    }
    std::fs::remove_dir_all(&dir).map_err(|e| e.to_string())
}

pub fn pick_next_autosave_slot() -> (String, u8) {
    let existing = list_campaign_saves();
    for idx in 1..=(MAX_AUTO_SAVES as u8) {
        let id = format!("autosave_{idx}");
        if !existing.iter().any(|s| s.slot_id == id) {
            return (id, idx);
        }
    }
    let oldest = (1..=(MAX_AUTO_SAVES as u8))
        .min_by_key(|idx| {
            let id = format!("autosave_{idx}");
            existing
                .iter()
                .find(|s| s.slot_id == id)
                .map_or(0, |m| m.saved_at_unix)
        })
        .unwrap_or(1);
    (format!("autosave_{oldest}"), oldest)
}

fn make_manual_slot_id(name: &str, unix_secs: u64) -> String {
    let slug: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim_matches('_')
        .chars()
        .take(24)
        .collect();
    let base = if slug.is_empty() {
        "world".to_string()
    } else {
        slug
    };
    let mut id = format!("{base}_{unix_secs}");
    let mut n = 2u32;
    while slot_dir(&id).exists() {
        id = format!("{base}_{unix_secs}_{n}");
        n += 1;
    }
    id
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Pure-Rust UTC `YYYY-MM-DD HH:MM` formatter (Howard Hinnant's civil-from-days algorithm).
pub fn format_unix_timestamp(unix_secs: u64) -> String {
    let secs_in_day = 86_400u64;
    let z = (unix_secs / secs_in_day) as i64 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    let rem = unix_secs % secs_in_day;
    let hh = rem / 3600;
    let mm = (rem % 3600) / 60;
    format!("{year:04}-{m:02}-{d:02} {hh:02}:{mm:02}")
}

fn encode_slot(voxel: Option<Voxel>, count: u16, durability: Option<u16>) -> Option<SavedSlotItem> {
    voxel.map(|v| SavedSlotItem {
        id: v.id().to_string(),
        count,
        durability,
    })
}

fn decode_slot(item: &Option<SavedSlotItem>) -> (Option<Voxel>, u16, Option<u16>) {
    match item {
        Some(si) => match Voxel::from_id(&si.id) {
            Some(v) if v != Voxel::Air => (Some(v), si.count, si.durability),
            _ => (None, 0, None),
        },
        None => (None, 0, None),
    }
}

fn snapshot_world_state(w: &World) -> CampaignWorldState {
    let hb = w.get_resource::<Hotbar>().cloned().unwrap_or_default();
    let inv = w
        .get_resource::<PlayerInventory>()
        .cloned()
        .unwrap_or_default();
    let vit = w
        .get_resource::<PlayerVitals>()
        .cloned()
        .unwrap_or_default();
    let (waypoints, next_waypoint_id) = w
        .get_resource::<WorldWaypoints>()
        .map(|wp| (wp.waypoints.clone(), wp.next_id))
        .unwrap_or_default();

    CampaignWorldState {
        hotbar: SavedHotbar {
            slots: hb
                .slots
                .iter()
                .map(|s| s.map(|v| v.id().to_string()))
                .collect(),
            counts: hb.counts.to_vec(),
            durabilities: hb.durabilities.to_vec(),
            active_slot: hb.active_slot,
        },
        inventory: SavedInventory {
            slots: inv
                .slots
                .iter()
                .map(|s| s.map(|v| v.id().to_string()))
                .collect(),
            counts: inv.counts.to_vec(),
            durabilities: inv.durabilities.to_vec(),
            unlocked_slots: inv.unlocked_slots,
            offhand: encode_slot(inv.offhand_slot, inv.offhand_count, inv.offhand_durability),
            utility: encode_slot(inv.utility_slot, inv.utility_count, inv.utility_durability),
            ring: encode_slot(inv.ring_slot, inv.ring_count, inv.ring_durability),
            necklace: encode_slot(
                inv.necklace_slot,
                inv.necklace_count,
                inv.necklace_durability,
            ),
            gloves: encode_slot(inv.gloves_slot, inv.gloves_count, inv.gloves_durability),
            cloak: encode_slot(inv.cloak_slot, inv.cloak_count, inv.cloak_durability),
            helmet: encode_slot(inv.helmet_slot, 1, inv.helmet_durability),
            chestplate: encode_slot(inv.chestplate_slot, 1, inv.chestplate_durability),
            leggings: encode_slot(inv.leggings_slot, 1, inv.leggings_durability),
            boots: encode_slot(inv.boots_slot, 1, inv.boots_durability),
        },
        vitals: SavedVitals {
            health: vit.health,
            mana: vit.mana,
            stamina: vit.stamina,
            hunger: vit.hunger,
            thirst: vit.thirst,
            temperature: vit.temperature,
            oxygen: vit.oxygen,
            rested_timer: vit.rested_timer,
        },
        waypoints,
        next_waypoint_id,
    }
}

fn restore_world_state(w: &mut World, state: &CampaignWorldState) {
    if let Some(mut hb) = w.get_resource_mut::<Hotbar>() {
        *hb = Hotbar::default();
        for i in 0..HOTBAR_SLOT_COUNT {
            let v = state
                .hotbar
                .slots
                .get(i)
                .and_then(|o| o.as_deref())
                .and_then(Voxel::from_id)
                .filter(|&vx| vx != Voxel::Air);
            hb.slots[i] = v;
            hb.counts[i] = if v.is_some() {
                state.hotbar.counts.get(i).copied().unwrap_or(1)
            } else {
                0
            };
            hb.durabilities[i] = if v.is_some() {
                state.hotbar.durabilities.get(i).copied().flatten()
            } else {
                None
            };
        }
        hb.active_slot = state.hotbar.active_slot % HOTBAR_SLOT_COUNT;
    }

    if let Some(mut inv) = w.get_resource_mut::<PlayerInventory>() {
        *inv = PlayerInventory::default();
        inv.unlocked_slots = state.inventory.unlocked_slots;
        for i in 0..PLAYER_INVENTORY_SLOTS {
            let v = state
                .inventory
                .slots
                .get(i)
                .and_then(|o| o.as_deref())
                .and_then(Voxel::from_id)
                .filter(|&vx| vx != Voxel::Air);
            inv.slots[i] = v;
            inv.counts[i] = if v.is_some() {
                state.inventory.counts.get(i).copied().unwrap_or(1)
            } else {
                0
            };
            inv.durabilities[i] = if v.is_some() {
                state.inventory.durabilities.get(i).copied().flatten()
            } else {
                None
            };
        }
        (inv.offhand_slot, inv.offhand_count, inv.offhand_durability) =
            decode_slot(&state.inventory.offhand);
        (inv.utility_slot, inv.utility_count, inv.utility_durability) =
            decode_slot(&state.inventory.utility);
        (inv.ring_slot, inv.ring_count, inv.ring_durability) = decode_slot(&state.inventory.ring);
        (
            inv.necklace_slot,
            inv.necklace_count,
            inv.necklace_durability,
        ) = decode_slot(&state.inventory.necklace);
        (inv.gloves_slot, inv.gloves_count, inv.gloves_durability) =
            decode_slot(&state.inventory.gloves);
        (inv.cloak_slot, inv.cloak_count, inv.cloak_durability) =
            decode_slot(&state.inventory.cloak);
        (inv.helmet_slot, _, inv.helmet_durability) = decode_slot(&state.inventory.helmet);
        (inv.chestplate_slot, _, inv.chestplate_durability) =
            decode_slot(&state.inventory.chestplate);
        (inv.leggings_slot, _, inv.leggings_durability) = decode_slot(&state.inventory.leggings);
        (inv.boots_slot, _, inv.boots_durability) = decode_slot(&state.inventory.boots);
    }

    if let Some(mut vit) = w.get_resource_mut::<PlayerVitals>() {
        vit.health = state.vitals.health.max(1.0);
        vit.mana = state.vitals.mana.max(0.0);
        vit.stamina = state.vitals.stamina.max(0.0);
        vit.hunger = state.vitals.hunger.clamp(0.0, 100.0);
        vit.thirst = state.vitals.thirst.clamp(0.0, 100.0);
        vit.temperature = state.vitals.temperature;
        vit.oxygen = state.vitals.oxygen.max(0.0);
        vit.rested_timer = state.vitals.rested_timer.max(0.0);
    }

    if let Some(mut wp) = w.get_resource_mut::<WorldWaypoints>() {
        wp.waypoints = state.waypoints.clone();
        wp.next_id = state
            .next_waypoint_id
            .max(wp.waypoints.iter().map(|m| m.id).max().unwrap_or(0) + 1);
        wp.editing_id = None;
        wp.placing_mode = false;
        wp.ui_dirty = true;
    }
}

pub fn tick_campaign_autosave(
    time: Res<Time>,
    world_session: Option<Res<WorldSession>>,
    terrain_gen: Option<Res<TerrainGenerator>>,
    menu_state: Option<Res<State<crate::menu::MenuState>>>,
    local_config: Option<Res<LocalConfig>>,
    mut active_save: ResMut<ActiveCampaignSave>,
) {
    if !world_session.as_ref().is_some_and(|s| s.is_active)
        || !terrain_gen.as_ref().is_some_and(|g| is_adventure_world(g))
        || !menu_state
            .as_ref()
            .is_some_and(|s| *s.get() == crate::menu::MenuState::None)
    {
        return;
    }
    let minutes = local_config.map_or(0, |c| c.auto_save_minutes);
    if minutes == 0 || active_save.pending_save.is_some() {
        return;
    }
    active_save.autosave_elapsed_secs += time.delta_secs();
    if active_save.autosave_elapsed_secs >= (minutes * 60) as f32 {
        active_save.autosave_elapsed_secs = 0.0;
        active_save.pending_save = Some(SaveWorldRequest::AutoSave);
    }
}

pub fn process_campaign_save_request(w: &mut World) {
    let Some(req) = w
        .get_resource_mut::<ActiveCampaignSave>()
        .and_then(|mut s| s.pending_save.take())
    else {
        return;
    };

    let Some(terrain_gen) = w.get_resource::<TerrainGenerator>().cloned() else {
        return;
    };
    if !is_adventure_world(&terrain_gen) {
        return;
    }

    let now = now_unix_secs();
    let existing = list_campaign_saves();
    let (slot_id, save_name, is_autosave, autosave_index, existing_host) = match req {
        SaveWorldRequest::NewManual { name } => {
            if existing.iter().filter(|s| !s.is_autosave).count() >= MAX_MANUAL_SAVES {
                if let Some(mut toast) =
                    w.get_resource_mut::<crate::player::hud::GameModeToastState>()
                {
                    toast.show_message(format!("Manual save limit reached ({MAX_MANUAL_SAVES})!"));
                }
                return;
            }
            let clean_name = {
                let trimmed = name.trim();
                if trimmed.is_empty() {
                    format!("Adventure {}", existing.len() + 1)
                } else {
                    trimmed.to_string()
                }
            };
            (
                make_manual_slot_id(&clean_name, now),
                clean_name,
                false,
                None,
                None,
            )
        }
        SaveWorldRequest::Overwrite { slot_id } => {
            let prev = existing.iter().find(|s| s.slot_id == slot_id);
            let name = prev
                .map(|m| m.name.clone())
                .unwrap_or_else(|| "Adventure Save".to_string());
            let host = prev.map(|m| (m.host_character_name.clone(), m.host_character_id));
            (slot_id, name, false, None, host)
        }
        SaveWorldRequest::AutoSave => {
            let (id, idx) = pick_next_autosave_slot();
            (id, format!("Auto-Save {idx}"), true, Some(idx), None)
        }
    };

    // Persist active character's XP & Journal progress first
    let (char_name, char_id, char_level) = if let (Some(xp), Some(journal)) = (
        w.get_resource::<PlayerExperience>().cloned(),
        w.get_resource::<JournalProgress>().cloned(),
    ) && let Some(mut roster) =
        w.get_resource_mut::<CharacterRoster>()
        && let Some(active) = roster.active_mut()
    {
        xp.write_to_saved(&mut active.progression);
        journal.write_to_saved(&mut active.progression);
        let info = (
            active.appearance.name.clone(),
            active.id,
            active.progression.level.max(1),
        );
        roster.save_to_disk();
        info
    } else {
        ("Adventurer".to_string(), 0, 1)
    };

    let (host_name, host_id) = existing_host
        .filter(|(n, _)| !n.is_empty())
        .or_else(|| {
            w.get_resource::<ActiveCampaignSave>().and_then(|s| {
                (!s.host_character_name.is_empty())
                    .then(|| (s.host_character_name.clone(), s.host_character_id))
            })
        })
        .unwrap_or_else(|| (char_name.clone(), char_id));

    let env = w
        .get_resource::<EnvironmentState>()
        .cloned()
        .unwrap_or_default();
    let weather = w
        .get_resource::<WeatherManager>()
        .map_or(WeatherType::Clear, |wm| wm.current);
    let game_mode = w
        .get_resource::<GameMode>()
        .copied()
        .unwrap_or(GameMode::Survival);
    let world_stats = w
        .get_resource::<JournalProgress>()
        .map(|j| j.world_stats.clone())
        .unwrap_or_default();

    let mut player_pos = [0.0f32; 3];
    let mut pq = w.query_filtered::<&Transform, With<Player>>();
    if let Some(tf) = pq.iter(w).next() {
        player_pos = tf.translation.to_array();
    }
    let (mut player_yaw, mut player_pitch) = (0.0f32, 0.0f32);
    let mut cq = w.query::<&PlayerCamera>();
    if let Some(cam) = cq.iter(w).next() {
        player_yaw = cam.yaw;
        player_pitch = cam.pitch;
    }

    let meta = CampaignSaveMeta {
        slot_id: slot_id.clone(),
        name: save_name.clone(),
        is_autosave,
        autosave_index,
        saved_at_unix: now,
        saved_at_display: format_unix_timestamp(now),
        seed: terrain_gen.seed,
        day_count: env.day_count,
        time_of_day: env.time_of_day,
        weather,
        is_time_paused: env.is_time_paused,
        game_mode,
        host_character_name: host_name.clone(),
        host_character_id: host_id,
        last_character_name: char_name,
        last_character_level: char_level,
        player_pos,
        player_yaw,
        player_pitch,
        world_stats,
    };

    let state = snapshot_world_state(w);
    let chunks_bin = w
        .get_resource::<WorldModificationStore>()
        .map(WorldModificationStore::export_binary)
        .unwrap_or_default();

    let dir = slot_dir(&slot_id);
    let result = (|| -> Result<(), String> {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let meta_json = serde_json::to_string_pretty(&meta).map_err(|e| e.to_string())?;
        let state_json = serde_json::to_string_pretty(&state).map_err(|e| e.to_string())?;
        std::fs::write(dir.join("meta.json"), meta_json).map_err(|e| e.to_string())?;
        std::fs::write(dir.join("world_state.json"), state_json).map_err(|e| e.to_string())?;
        std::fs::write(dir.join("chunks.bin"), chunks_bin).map_err(|e| e.to_string())?;
        Ok(())
    })();

    match result {
        Ok(()) => {
            if let Some(mut active) = w.get_resource_mut::<ActiveCampaignSave>() {
                if !is_autosave {
                    active.current_slot_id = Some(slot_id.clone());
                    active.current_save_name = save_name.clone();
                }
                if active.host_character_name.is_empty() {
                    active.host_character_name = host_name;
                    active.host_character_id = host_id;
                }
                active.autosave_elapsed_secs = 0.0;
                active.saves_dirty = true;
            }
            if let Some(mut toast) = w.get_resource_mut::<crate::player::hud::GameModeToastState>()
            {
                let msg = if is_autosave {
                    format!("Auto-saved: {save_name}")
                } else {
                    format!("Saved: {save_name}")
                };
                toast.show_message(msg);
            }
            info!("Campaign world saved to saves/{slot_id}");
        }
        Err(err) => {
            error!("Failed to save campaign world '{slot_id}': {err}");
            if let Some(mut toast) = w.get_resource_mut::<crate::player::hud::GameModeToastState>()
            {
                toast.show_message("Failed to save world!");
            }
        }
    }
}

pub fn process_campaign_load_request(w: &mut World) {
    let Some(slot_id) = w
        .get_resource_mut::<ActiveCampaignSave>()
        .and_then(|mut s| s.pending_load_slot.take())
    else {
        return;
    };

    let dir = slot_dir(&slot_id);
    let Ok(meta_raw) = std::fs::read_to_string(dir.join("meta.json")) else {
        error!("Load failed: missing saves/{slot_id}/meta.json");
        return;
    };
    let Ok(meta) = serde_json::from_str::<CampaignSaveMeta>(&meta_raw) else {
        error!("Load failed: invalid saves/{slot_id}/meta.json");
        return;
    };
    let state: Option<CampaignWorldState> = std::fs::read_to_string(dir.join("world_state.json"))
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok());
    let chunks_bin = std::fs::read(dir.join("chunks.bin")).ok();

    // Cleanly tear down whatever world/mode is currently active
    crate::menu::loading::teardown_world_session(w, true);

    // Configure TerrainGenerator for Adventure Mode with the saved seed
    if let Some(mut terrain_gen) = w.get_resource_mut::<TerrainGenerator>() {
        let adv = Arc::new(crate::generation::AdventureWorldMap::new());
        crate::generation::biome::set_active_adventure_tint_map(Some(adv.clone()));
        terrain_gen.adventure_map = Some(adv);
        terrain_gen.block_lab_mode = false;
        terrain_gen.seed = meta.seed;
        terrain_gen.version = terrain_gen.version.wrapping_add(1);
    }

    if let (Some(bytes), Some(mut mods)) =
        (chunks_bin, w.get_resource_mut::<WorldModificationStore>())
        && let Err(e) = mods.import_binary(&bytes)
    {
        error!("Failed to import chunks.bin for '{slot_id}': {e}");
    }

    if let Some(mut gm) = w.get_resource_mut::<GameMode>() {
        *gm = meta.game_mode;
    }

    if let Some(mut env) = w.get_resource_mut::<EnvironmentState>() {
        env.day_count = meta.day_count.max(1);
        env.time_of_day = meta.time_of_day;
        env.is_time_paused = meta.is_time_paused;
    }

    if let Some(mut weather) = w.get_resource_mut::<WeatherManager>() {
        weather.current = meta.weather;
    }

    let pos = Vec3::from_array(meta.player_pos);
    if let Some(mut ws) = w.get_resource_mut::<WorldSpawnPoint>() {
        ws.0 = pos;
    }
    let mut pq = w.query_filtered::<(&mut Transform, &mut PlayerMotion), With<Player>>();
    for (mut tf, mut motion) in pq.iter_mut(w) {
        tf.translation = pos;
        motion.velocity = Vec3::ZERO;
    }
    let mut cq = w.query::<(&mut Transform, &mut PlayerCamera)>();
    for (mut tf, mut cam) in cq.iter_mut(w) {
        tf.translation = pos + Vec3::Y * PLAYER_EYE_HEIGHT;
        cam.yaw = meta.player_yaw;
        cam.pitch = meta.player_pitch;
    }

    if let Some(ref st) = state {
        restore_world_state(w, st);
    }

    if let Some(mut journal) = w.get_resource_mut::<JournalProgress>() {
        journal.world_stats = meta.world_stats.clone();
        journal.last_world_day = meta.day_count;
    }

    if let Some(mut active) = w.get_resource_mut::<ActiveCampaignSave>() {
        active.current_slot_id = if meta.is_autosave {
            None
        } else {
            Some(meta.slot_id.clone())
        };
        active.current_save_name = meta.name.clone();
        active.host_character_name = meta.host_character_name.clone();
        active.host_character_id = meta.host_character_id;
        active.autosave_elapsed_secs = 0.0;
        active.saves_dirty = true;
    }

    if let Some(mut session) = w.get_resource_mut::<WorldSession>() {
        session.is_active = true;
    }
    if let Some(mut ret) = w.get_resource_mut::<crate::menu::MenuReturnTarget>() {
        ret.0 = crate::menu::MenuState::Pause;
    }
    if let Some(mut sub) = w.get_resource_mut::<crate::menu::pause::PauseSubmenu>() {
        *sub = crate::menu::pause::PauseSubmenu::None;
    }
    if let Some(mut phase) = w.get_resource_mut::<crate::menu::main_menu::MainMenuPhase>() {
        *phase = crate::menu::main_menu::MainMenuPhase::ActionMenu;
    }
    if let Some(mut next_state) = w.get_resource_mut::<NextState<crate::menu::MenuState>>() {
        next_state.set(crate::menu::MenuState::Loading);
    }

    info!("Loading campaign save '{}' ({slot_id})", meta.name);
}
