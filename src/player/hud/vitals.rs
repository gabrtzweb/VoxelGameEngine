use super::*;
use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::{core::Localization, menu::MenuState, world::WorldSession};

use super::super::{
    GameMode, PLAYER_EYE_HEIGHT, Player, PlayerEnvironmentStatus, PlayerInventory, PlayerMotion,
    SelectedSubrace, WorldSpawnPoint, controller::PlayerCamera,
};

#[allow(clippy::too_many_arguments)]
pub(super) fn sync_vitals_with_subrace_and_movement(
    mut commands: Commands,
    time: Res<Time>,
    game_mode: Res<GameMode>,
    world_session: Option<Res<WorldSession>>,
    menu_state: Option<Res<State<MenuState>>>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    env_status: Option<Res<PlayerEnvironmentStatus>>,
    world_spawn: Option<Res<WorldSpawnPoint>>,
    loc: Option<Res<Localization>>,
    mut player_q: Query<(&mut Transform, &mut PlayerMotion), With<Player>>,
    mut camera_q: Query<&mut Transform, (With<PlayerCamera>, Without<Player>)>,
    mut vitals: ResMut<PlayerVitals>,
    mut toast_state: ResMut<GameModeToastState>,
    mut player_inv: Option<ResMut<PlayerInventory>>,
    mut journal: Option<ResMut<crate::menu::journal::JournalProgress>>,
    mut food_buffs: Option<ResMut<crate::gameplay::ActiveConsumableBuffs>>,
) {
    let subrace = selected_subrace.map_or(super::super::CharacterSubrace::default(), |s| s.0);
    let attrs = subrace.attributes();
    let bonus_hp = food_buffs.as_ref().map_or(0.0, |b| b.bonus_max_health());
    let bonus_stam = food_buffs.as_ref().map_or(0.0, |b| b.bonus_max_stamina())
        + if vitals.rested_timer > 0.0 { 15.0 } else { 0.0 };
    let target_max_hp = attrs.max_health as f32 + bonus_hp;
    let target_max_stam = attrs.max_stamina as f32 + bonus_stam;
    let target_max_oxy = if subrace == super::super::CharacterSubrace::CoastalHuman {
        150.0
    } else {
        100.0
    };

    if !vitals.initialized || vitals.last_subrace != Some(subrace) {
        vitals.last_subrace = Some(subrace);
        if let Some(ref mut inv) = player_inv {
            inv.unlocked_slots = (attrs.carry_slots as usize).clamp(
                super::super::inventory::BASE_UNLOCKED_INVENTORY_SLOTS,
                super::super::inventory::PLAYER_INVENTORY_SLOTS,
            );
        }
    }

    if !vitals.initialized {
        vitals.max_health = target_max_hp;
        vitals.health = target_max_hp;
        vitals.max_mana = 100.0;
        vitals.mana = 100.0;
        vitals.max_stamina = target_max_stam;
        vitals.stamina = target_max_stam;
        vitals.max_oxygen = target_max_oxy;
        vitals.oxygen = target_max_oxy;
    } else {
        if (vitals.max_health - target_max_hp).abs() > 0.1 {
            let delta = target_max_hp - vitals.max_health;
            vitals.max_health = target_max_hp;
            if delta > 0.0 {
                vitals.health = (vitals.health + delta).min(vitals.max_health);
            } else {
                vitals.health = vitals.health.min(vitals.max_health);
            }
        }
        if (vitals.max_stamina - target_max_stam).abs() > 0.1 {
            let delta = target_max_stam - vitals.max_stamina;
            vitals.max_stamina = target_max_stam;
            if delta > 0.0 {
                vitals.stamina = (vitals.stamina + delta).min(vitals.max_stamina);
            } else {
                vitals.stamina = vitals.stamina.min(vitals.max_stamina);
            }
        }
        if (vitals.max_oxygen - target_max_oxy).abs() > 0.1 {
            vitals.max_oxygen = target_max_oxy;
            vitals.oxygen = vitals.oxygen.min(target_max_oxy);
        }
    }
    vitals.initialized = true;

    let is_paused = menu_state.as_ref().is_some_and(|s| {
        matches!(
            *s.get(),
            MenuState::Pause
                | MenuState::Settings
                | MenuState::Controls
                | MenuState::MainMenu
                | MenuState::RaceSelection
                | MenuState::Loading
        )
    });

    if *game_mode != GameMode::Survival
        || !world_session.as_ref().is_some_and(|s| s.is_active)
        || is_paused
    {
        vitals.fall_peak_y = None;
        vitals.drown_tick_timer = 0.0;
        return;
    }

    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }

    let mut damage_this_frame = 0.0f32;

    // 0. Non-lethal Hunger, Thirst & Rested Comfort simulation
    if !vitals.near_campfire && vitals.rested_timer > 0.0 {
        vitals.rested_timer = (vitals.rested_timer - dt).max(0.0);
    }
    let sprint_hunger_mul = if vitals.is_sprinting { 2.2 } else { 1.0 };
    let sprint_thirst_mul = if vitals.is_sprinting { 2.5 } else { 1.0 };
    let cold_hunger_mul = if vitals.temperature < 28.0 { 1.5 } else { 1.0 };
    let heat_thirst_mul = if vitals.temperature > 72.0 { 1.8 } else { 1.0 };
    vitals.hunger = (vitals.hunger - 0.13 * sprint_hunger_mul * cold_hunger_mul * dt).max(0.0);
    vitals.thirst = (vitals.thirst - 0.19 * sprint_thirst_mul * heat_thirst_mul * dt).max(0.0);

    // 1. Stamina drain (sprinting on ground or mid-air) & regeneration (scaled by food, rested, hunger/thirst, climate)
    if vitals.stamina_regen_delay > 0.0 {
        vitals.stamina_regen_delay = (vitals.stamina_regen_delay - dt).max(0.0);
    }
    if vitals.is_sprinting {
        vitals.stamina = (vitals.stamina - 16.0 * dt).max(0.0);
        vitals.stamina_regen_delay = 0.55;
        if vitals.stamina <= 0.0 {
            vitals.stamina_exhausted = true;
        }
    } else if vitals.stamina_regen_delay <= 0.0 {
        let mut regen_mul = food_buffs
            .as_ref()
            .map_or(1.0, |b| b.stamina_regen_multiplier());
        if vitals.rested_timer > 0.0 {
            regen_mul *= 1.25;
        }
        if vitals.hunger < 25.0 {
            regen_mul *= 0.70;
        }
        if vitals.thirst < 25.0 {
            regen_mul *= 0.60;
        }
        if vitals.temperature < 20.0 || vitals.temperature > 80.0 {
            regen_mul *= 0.75;
        }
        vitals.stamina = (vitals.stamina + 22.0 * regen_mul * dt).min(vitals.max_stamina);
        if vitals.stamina_exhausted && vitals.stamina >= 15.0 {
            vitals.stamina_exhausted = false;
        }
    }

    // 2. Oxygen drain & drowning damage when empty
    let in_water = env_status.as_ref().is_some_and(|e| e.submersion > 0.25);
    let submerged = env_status
        .as_ref()
        .is_some_and(|e| e.is_camera_in_water || e.submersion > 0.85);
    if submerged {
        vitals.oxygen = (vitals.oxygen - 12.0 * dt).max(0.0);
        if vitals.oxygen <= 0.0 {
            vitals.drown_tick_timer += dt;
            if vitals.drown_tick_timer >= 1.0 {
                vitals.drown_tick_timer -= 1.0;
                damage_this_frame += 12.0;
            }
        } else {
            vitals.drown_tick_timer = 0.0;
        }
    } else {
        vitals.oxygen = (vitals.oxygen + 35.0 * dt).min(vitals.max_oxygen);
        vitals.drown_tick_timer = 0.0;
    }

    // 3. Fall damage (uses racial fall_damage_reduction & safe margin above racial jump height)
    if let Ok((mut player_tf, mut motion)) = player_q.single_mut() {
        let player_y = player_tf.translation.y;
        if motion.flying || in_water {
            vitals.fall_peak_y = None;
        } else if !motion.grounded {
            vitals.fall_peak_y = Some(vitals.fall_peak_y.map_or(player_y, |p| p.max(player_y)));
        } else if !vitals.was_grounded
            && let Some(peak_y) = vitals.fall_peak_y.take()
        {
            let fall_dist = peak_y - player_y;
            let safe_height = 3.5 + attrs.jump_height_blocks;
            if fall_dist > safe_height {
                let raw_dmg = (fall_dist - safe_height) * 10.0;
                let mitigated = raw_dmg * (1.0 - attrs.fall_damage_reduction.clamp(0.0, 0.9));
                damage_this_frame += mitigated;
            }
        }
        vitals.was_grounded = motion.grounded;

        if damage_this_frame > 0.0 {
            vitals.health = (vitals.health - damage_this_frame).max(0.0);
            if let Some(ref mut j) = journal {
                j.damage_taken += damage_this_frame;
            }
            if vitals.health <= 0.0 {
                commands.trigger(crate::audio::PlayerVoiceEvent::Death);
            } else {
                commands.trigger(crate::audio::PlayerVoiceEvent::Hurt);
            }
        } else if vitals.health > 0.0
            && vitals.hunger >= 70.0
            && vitals.thirst >= 45.0
            && !food_buffs.as_ref().is_some_and(|b| b.is_poisoned())
            && vitals.health < vitals.max_health
        {
            // Passive health regeneration when well-fed & hydrated (boosted by Rested comfort)
            let hp_regen = if vitals.rested_timer > 0.0 { 1.8 } else { 0.8 };
            vitals.health = (vitals.health + hp_regen * dt).min(vitals.max_health);
        }

        if vitals.health > 0.0 && vitals.mana < vitals.max_mana {
            let mana_regen = if vitals.rested_timer > 0.0 { 6.0 } else { 4.0 };
            vitals.mana = (vitals.mana + mana_regen * dt).min(vitals.max_mana);
        }

        // 4. Death & Respawn at world spawn
        if vitals.health <= 0.0 {
            if let Some(ref mut j) = journal {
                j.deaths += 1;
            }
            let spawn_pos = world_spawn.map_or(Vec3::new(-10.0, 20.0, 14.0), |s| s.0);
            player_tf.translation = spawn_pos;
            motion.velocity = Vec3::ZERO;
            motion.flying = false;
            motion.grounded = false;
            if let Ok(mut cam_tf) = camera_q.single_mut() {
                cam_tf.translation = spawn_pos + Vec3::Y * PLAYER_EYE_HEIGHT;
            }
            if let Some(ref mut fb) = food_buffs {
                fb.clear();
            }
            vitals.rested_timer = 0.0;
            vitals.near_campfire = false;
            vitals.hunger = 100.0;
            vitals.thirst = 100.0;
            vitals.temperature = 50.0;
            vitals.max_health = attrs.max_health as f32;
            vitals.max_stamina = attrs.max_stamina as f32;
            vitals.health = vitals.max_health;
            vitals.mana = vitals.max_mana;
            vitals.stamina = vitals.max_stamina;
            vitals.oxygen = vitals.max_oxygen;
            vitals.stamina_exhausted = false;
            vitals.stamina_regen_delay = 0.0;
            vitals.drown_tick_timer = 0.0;
            vitals.fall_peak_y = None;
            vitals.was_grounded = false;

            let msg = loc
                .as_ref()
                .map_or("You died! Respawning at world spawn...", |l| {
                    l.t("hud.survival.respawn")
                });
            toast_state.pending_custom_message = Some(msg.to_string());
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn update_player_temperature(
    time: Res<Time>,
    game_mode: Res<GameMode>,
    world_session: Option<Res<WorldSession>>,
    menu_state: Option<Res<State<MenuState>>>,
    (selected_subrace, food_buffs): (
        Option<Res<SelectedSubrace>>,
        Option<Res<crate::gameplay::ActiveConsumableBuffs>>,
    ),
    env_state: Option<Res<crate::environment::EnvironmentState>>,
    weather: Option<Res<crate::environment::WeatherManager>>,
    env_status: Option<Res<PlayerEnvironmentStatus>>,
    terrain_gen: Option<Res<crate::generation::TerrainGenerator>>,
    world: Option<Res<crate::world::VoxelWorld>>,
    player_q: Query<&Transform, With<Player>>,
    mut vitals: ResMut<PlayerVitals>,
    mut sample_timer: Local<f32>,
    mut cached_target_temp: Local<Option<f32>>,
) {
    let is_paused = menu_state.as_ref().is_some_and(|s| {
        matches!(
            *s.get(),
            MenuState::Pause
                | MenuState::Settings
                | MenuState::Controls
                | MenuState::MainMenu
                | MenuState::RaceSelection
                | MenuState::Loading
        )
    });
    if *game_mode != GameMode::Survival
        || !world_session.as_ref().is_some_and(|s| s.is_active)
        || is_paused
    {
        return;
    }

    let dt = time.delta_secs();
    if dt <= 0.0 {
        return;
    }

    *sample_timer -= dt;
    if *sample_timer <= 0.0 || cached_target_temp.is_none() {
        *sample_timer = 0.45;

        let Ok(player_tf) = player_q.single() else {
            return;
        };
        let pos = player_tf.translation;
        let ix = pos.x.floor() as i32;
        let iy = pos.y.floor() as i32;
        let iz = pos.z.floor() as i32;

        // 1. Biome climate baseline (-1..+1 mapped around comfortable 50)
        let biome_temp = terrain_gen
            .as_ref()
            .map_or(0.0, |g| g.sample_column(ix, iz).climate.temperature);
        let mut target = 50.0 + biome_temp * 34.0;

        // 2. Season & Day/Night cycle
        if let Some(ref env) = env_state {
            target += match env.season() {
                crate::environment::time::Season::Winter => -12.0,
                crate::environment::time::Season::Summer => 10.0,
                crate::environment::time::Season::Autumn => -3.0,
                crate::environment::time::Season::Spring => 0.0,
            };
            target += (env.time_of_day * TAU).sin() * 8.0 - 1.0;
        }

        // 3. Altitude cooling & subterranean moderation
        if pos.y > 40.0 {
            target -= ((pos.y - 40.0) * 0.22).min(22.0);
        }
        let underground = env_status.as_ref().map_or(0.0, |e| e.underground_factor);
        if underground > 0.1 {
            target = target * (1.0 - underground * 0.65) + 40.0 * (underground * 0.65);
        }

        // 4. Weather & water immersion
        if let Some(ref w) = weather {
            target -= w.rain_intensity * 5.0 + w.snow_intensity * 10.0;
        }
        if env_status.as_ref().is_some_and(|e| e.submersion > 0.25) {
            target -= 14.0;
        }

        // 5. Nearby heat sources (lit campfires, candles, fire, lava, magma within 4 blocks)
        let mut found_campfire = false;
        if let Some(ref w) = world {
            let mut near_heat = 0.0f32;
            'heat_scan: for dy in -1..=2 {
                for dz in -4..=4 {
                    for dx in -4..=4 {
                        if let Some(v) = w.get_voxel(IVec3::new(ix + dx, iy + dy, iz + dz)) {
                            if v == crate::world::Voxel::Campfire {
                                found_campfire = true;
                            }
                            let heat = match v {
                                crate::world::Voxel::CandleLit
                                | crate::world::Voxel::CandleHolderLit => 8.0,
                                crate::world::Voxel::Campfire
                                | crate::world::Voxel::ElementFire
                                | crate::world::Voxel::ElementBlueFire
                                | crate::world::Voxel::ElementGreenFire
                                | crate::world::Voxel::ElementPurpleFire => 26.0,
                                crate::world::Voxel::Magma
                                | crate::world::Voxel::LiquidCoreMagma
                                | crate::world::Voxel::LiquidMolten => 34.0,
                                _ if v.id().contains("lava") => 34.0,
                                _ => 0.0,
                            };
                            if heat > near_heat {
                                near_heat = heat;
                                if near_heat >= 34.0 && found_campfire {
                                    break 'heat_scan;
                                }
                            }
                        }
                    }
                }
            }
            target += near_heat;
        }
        vitals.near_campfire = found_campfire;
        if found_campfire {
            vitals.rested_timer = vitals.rested_timer.max(180.0);
        }

        // 6. Apply racial + food buff Cold / Heat Resistance toward comfortable 50.0
        let attrs = selected_subrace
            .map_or(super::super::CharacterSubrace::default(), |s| s.0)
            .attributes();
        let cold_resist = (attrs.cold_resistance
            + food_buffs.as_ref().map_or(0.0, |b| b.cold_resist_bonus()))
        .clamp(0.0, 0.90);
        let heat_resist = (attrs.heat_resistance
            + food_buffs.as_ref().map_or(0.0, |b| b.heat_resist_bonus()))
        .clamp(0.0, 0.90);
        if target < 50.0 {
            let cold_delta = 50.0 - target;
            target = 50.0 - cold_delta * (1.0 - cold_resist);
        } else if target > 50.0 {
            let heat_delta = target - 50.0;
            target = 50.0 + heat_delta * (1.0 - heat_resist);
        }

        *cached_target_temp = Some(target.clamp(0.0, 100.0));
    }

    if let Some(target) = *cached_target_temp {
        let blend = 1.0 - (-0.30 * dt).exp();
        vitals.temperature =
            (vitals.temperature + (target - vitals.temperature) * blend).clamp(0.0, 100.0);
    }
}

pub(super) fn sync_hud_portrait_3d(
    mut portrait: ResMut<PortraitPreviewState>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    appearance: Option<Res<super::super::CharacterAppearance>>,
    menu_state: Option<Res<State<MenuState>>>,
    mut last_menu: Local<Option<MenuState>>,
    mut initialized: Local<bool>,
    mut cached_head: Local<
        Option<(
            super::super::CharacterRace,
            super::super::HairStyle,
            super::super::BeardStyle,
        )>,
    >,
    mut cached_torso: Local<Option<(super::super::CharacterRace, super::super::CharacterGender)>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut head_q: Query<&mut Mesh3d, (With<PortraitHeadMesh>, Without<PortraitTorsoMesh>)>,
    mut torso_q: Query<&mut Mesh3d, (With<PortraitTorsoMesh>, Without<PortraitHeadMesh>)>,
    mut cam_q: Query<&mut Camera, With<PortraitCamera>>,
) {
    let cur_menu = menu_state.as_ref().map(|s| *s.get());
    let menu_returned = cur_menu == Some(MenuState::None) && *last_menu != Some(MenuState::None);
    *last_menu = cur_menu;

    let sub_changed = selected_subrace.as_ref().is_some_and(|s| s.is_changed());
    let app_changed = appearance.as_ref().is_some_and(|a| a.is_changed());

    if !*initialized || sub_changed || app_changed {
        *initialized = true;
        let subrace = selected_subrace.map_or(super::super::CharacterSubrace::default(), |s| s.0);
        let app = appearance.map_or_else(super::super::CharacterAppearance::default, |a| a.clone());
        let rig_race = subrace.rig_race();

        if let Some(mut img) = images.get_mut(&portrait.skin_tex) {
            img.data = Some(super::super::appearance::compose_character_skin_bytes(
                &app, subrace,
            ));
        }

        let head_key = (rig_race, app.hair_style, app.beard_style);
        if *cached_head != Some(head_key) {
            *cached_head = Some(head_key);
            let next_head = meshes.add(super::super::model::build_head_mesh(
                rig_race,
                app.hair_style,
                app.beard_style,
            ));
            let mut old_handles = Vec::new();
            for mut mesh3d in &mut head_q {
                old_handles.push(mesh3d.0.id());
                mesh3d.0 = next_head.clone();
            }
            for old_id in old_handles {
                if old_id != next_head.id() {
                    meshes.remove(old_id);
                }
            }
        }

        let torso_key = (rig_race, app.gender);
        if *cached_torso != Some(torso_key) {
            *cached_torso = Some(torso_key);
            let next_torso =
                meshes.add(super::super::model::build_torso_mesh(rig_race, app.gender));
            let mut old_handles = Vec::new();
            for mut mesh3d in &mut torso_q {
                old_handles.push(mesh3d.0.id());
                mesh3d.0 = next_torso.clone();
            }
            for old_id in old_handles {
                if old_id != next_torso.id() {
                    meshes.remove(old_id);
                }
            }
        }
        portrait.frames_remaining = 3;
    } else if menu_returned {
        portrait.frames_remaining = portrait.frames_remaining.max(1);
    }

    let active = portrait.frames_remaining > 0;
    if active {
        portrait.frames_remaining -= 1;
    }
    for mut cam in &mut cam_q {
        if cam.is_active != active {
            cam.is_active = active;
        }
    }
}
