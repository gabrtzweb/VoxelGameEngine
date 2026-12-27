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
    (world_session, menu_state, world): (
        Option<Res<WorldSession>>,
        Option<Res<State<MenuState>>>,
        Option<Res<crate::world::VoxelWorld>>,
    ),
    (selected_subrace, player_xp): (
        Option<Res<SelectedSubrace>>,
        Option<Res<super::PlayerExperience>>,
    ),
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
    let sb = player_xp.as_deref().map(|x| x.bonuses).unwrap_or_default();
    let bonus_hp = food_buffs.as_ref().map_or(0.0, |b| b.bonus_max_health())
        + player_inv
            .as_ref()
            .map_or(0.0, |inv| inv.total_max_health_bonus())
        + sb.max_health_flat;
    let bonus_stam = food_buffs.as_ref().map_or(0.0, |b| b.bonus_max_stamina())
        + player_inv
            .as_ref()
            .map_or(0.0, |inv| inv.total_max_stamina_bonus())
        + sb.max_stamina_flat
        + if vitals.rested_timer > 0.0 { 15.0 } else { 0.0 };
    let bonus_mana = food_buffs.as_ref().map_or(0.0, |b| b.bonus_max_mana())
        + player_inv
            .as_ref()
            .map_or(0.0, |inv| inv.total_max_mana_bonus())
        + sb.max_mana_flat;
    let target_max_hp = ((attrs.max_health as f32 + bonus_hp) * sb.max_health_mult).round();
    let target_max_stam = attrs.max_stamina as f32 + bonus_stam;
    let target_max_mana = 100.0 + bonus_mana;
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
        vitals.max_mana = target_max_mana;
        vitals.mana = target_max_mana;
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
        if (vitals.max_mana - target_max_mana).abs() > 0.1 {
            let delta = target_max_mana - vitals.max_mana;
            vitals.max_mana = target_max_mana;
            if delta > 0.0 {
                vitals.mana = (vitals.mana + delta).min(vitals.max_mana);
            } else {
                vitals.mana = vitals.mana.min(vitals.max_mana);
            }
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
    let heat_thirst_mul = if vitals.temperature > 72.0 {
        1.8 * sb.heat_thirst_drain_mult
    } else {
        1.0
    };
    vitals.hunger = (vitals.hunger - 0.13 * sprint_hunger_mul * cold_hunger_mul * dt).max(0.0);
    vitals.thirst = (vitals.thirst - 0.19 * sprint_thirst_mul * heat_thirst_mul * dt).max(0.0);

    // 1. Stamina drain (sprinting on ground or mid-air) & regeneration (scaled by food, rested, hunger/thirst, climate, skills)
    if vitals.stamina_regen_delay > 0.0 {
        vitals.stamina_regen_delay = (vitals.stamina_regen_delay - dt).max(0.0);
    }
    if vitals.is_sprinting {
        vitals.stamina = (vitals.stamina - 16.0 * sb.stamina_drain_mult * dt).max(0.0);
        vitals.stamina_regen_delay = 0.55;
        if vitals.stamina <= 0.0 {
            vitals.stamina_exhausted = true;
        }
    } else if vitals.stamina_regen_delay <= 0.0 {
        let mut regen_mul = food_buffs
            .as_ref()
            .map_or(1.0, |b| b.stamina_regen_multiplier())
            * sb.stamina_regen_mult;
        if player_q
            .single()
            .is_ok_and(|(tf, _)| tf.translation.y >= 12.0)
        {
            regen_mul *= sb.outdoor_stamina_regen_mult;
        }
        if vitals.temperature < 42.0 {
            regen_mul *= sb.cold_stamina_regen_mult;
        }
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
        vitals.oxygen = (vitals.oxygen - 12.0 * sb.oxygen_drain_mult * dt).max(0.0);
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
            let safe_height = 3.5 + attrs.jump_height_blocks + sb.jump_height_bonus;
            if fall_dist > safe_height {
                let raw_dmg = (fall_dist - safe_height) * 10.0;
                let total_fall_red =
                    (attrs.fall_damage_reduction + sb.fall_damage_reduction).clamp(0.0, 0.9);
                let mitigated = raw_dmg * (1.0 - total_fall_red);
                damage_this_frame += mitigated;
            }
        }
        vitals.was_grounded = motion.grounded;

        // 3b. Environmental hazard damage (lava, molten, magma, fire, campfire, acid, cacti)
        vitals.hazard_tick_timer = (vitals.hazard_tick_timer - dt).max(0.0);
        if let Some(ref w) = world {
            use crate::world::Voxel;
            let body_h =
                motion.stance_height_for_scale(subrace.rig_race().proportions().root_scale.y);
            let half_w = super::super::PLAYER_WIDTH * 0.5 + 0.06;
            let min_b = Vec3::new(
                player_tf.translation.x - half_w,
                player_tf.translation.y - 0.12,
                player_tf.translation.z - half_w,
            )
            .floor()
            .as_ivec3();
            let max_b = Vec3::new(
                player_tf.translation.x + half_w,
                player_tf.translation.y + body_h - 0.05,
                player_tf.translation.z + half_w,
            )
            .floor()
            .as_ivec3();
            let feet_y = (player_tf.translation.y - 0.12).floor() as i32;

            let mut worst_hazard: Option<(f32, f32)> = None;
            for by in min_b.y..=max_b.y {
                for bz in min_b.z..=max_b.z {
                    for bx in min_b.x..=max_b.x {
                        let Some(v) = w.get_voxel(IVec3::new(bx, by, bz)) else {
                            continue;
                        };
                        let candidate = match v {
                            Voxel::LiquidLava | Voxel::LiquidCoreMagma | Voxel::LiquidMolten => {
                                Some((14.0 * (1.0 - sb.fire_lava_damage_reduction), 0.55))
                            }
                            Voxel::LiquidAcid => Some((8.0, 0.65)),
                            Voxel::ElementFire
                            | Voxel::ElementBlueFire
                            | Voxel::ElementGreenFire
                            | Voxel::ElementPurpleFire => {
                                Some((6.0 * (1.0 - sb.fire_lava_damage_reduction), 0.65))
                            }
                            Voxel::Campfire
                                if by > feet_y || by == player_tf.translation.y.floor() as i32 =>
                            {
                                Some((4.0 * (1.0 - sb.fire_lava_damage_reduction), 0.75))
                            }
                            Voxel::Magma | Voxel::CobbledMagma
                                if by == feet_y
                                    && motion.grounded
                                    && motion.stance != super::super::PlayerStance::Crouching =>
                            {
                                Some((5.0 * (1.0 - sb.fire_lava_damage_reduction), 0.70))
                            }
                            Voxel::WildCactus
                            | Voxel::VegeCactusBarrel
                            | Voxel::VegeCactusPrickly => Some((4.0, 0.65)),
                            _ => None,
                        };
                        if let Some((dmg, cd)) = candidate {
                            let scaled_dmg = dmg * (1.0 - sb.hazard_damage_reduction);
                            if worst_hazard.is_none_or(|(best_d, _)| scaled_dmg > best_d) {
                                worst_hazard = Some((scaled_dmg, cd));
                            }
                        }
                    }
                }
            }

            if let Some((dmg, cd)) = worst_hazard {
                if vitals.hazard_tick_timer <= 0.0 {
                    damage_this_frame += dmg;
                    vitals.hazard_tick_timer = cd;
                }
            } else {
                vitals.hazard_tick_timer = 0.0;
            }
        }

        if damage_this_frame > 0.0 {
            vitals.health = (vitals.health - damage_this_frame).max(0.0);
            if let Some(ref mut j) = journal {
                j.record_damage_taken(damage_this_frame);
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
            let mana_bonus = food_buffs.as_ref().map_or(0.0, |b| b.bonus_mana_regen())
                + player_inv
                    .as_ref()
                    .map_or(0.0, |inv| inv.total_mana_regen_bonus());
            let mana_regen = ((if vitals.rested_timer > 0.0 { 6.0 } else { 4.0 }) + mana_bonus)
                * sb.mana_regen_mult;
            vitals.mana = (vitals.mana + mana_regen * dt).min(vitals.max_mana);
        }

        // 4. Death & Respawn at world spawn
        if vitals.health <= 0.0 {
            if let Some(ref mut j) = journal {
                j.record_death();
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
    (selected_subrace, food_buffs, player_inv, player_xp): (
        Option<Res<SelectedSubrace>>,
        Option<Res<crate::gameplay::ActiveConsumableBuffs>>,
        Option<Res<PlayerInventory>>,
        Option<Res<super::PlayerExperience>>,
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
    if !world_session.as_ref().is_some_and(|s| s.is_active) || is_paused {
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
        if found_campfire && *game_mode == GameMode::Survival {
            vitals.rested_timer = vitals.rested_timer.max(180.0);
        }

        // 6. Apply racial + food buff Cold / Heat Resistance toward comfortable 50.0
        let attrs = selected_subrace
            .map_or(super::super::CharacterSubrace::default(), |s| s.0)
            .attributes();
        let cold_resist = (attrs.cold_resistance
            + food_buffs.as_ref().map_or(0.0, |b| b.cold_resist_bonus())
            + player_inv
                .as_ref()
                .map_or(0.0, |inv| inv.total_cold_resistance())
            + player_xp
                .as_deref()
                .map_or(0.0, |x| x.bonuses.cold_resistance))
        .clamp(0.0, 0.90);
        let heat_resist = (attrs.heat_resistance
            + food_buffs.as_ref().map_or(0.0, |b| b.heat_resist_bonus())
            + player_inv
                .as_ref()
                .map_or(0.0, |inv| inv.total_heat_resistance())
            + player_xp
                .as_deref()
                .map_or(0.0, |x| x.bonuses.heat_resistance))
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
        let blend = 1.0 - (-0.85 * dt).exp();
        vitals.temperature =
            (vitals.temperature + (target - vitals.temperature) * blend).clamp(0.0, 100.0);
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn sync_hud_portrait_3d(
    time: Res<Time>,
    mut portrait: ResMut<PortraitPreviewState>,
    (
        selected_subrace,
        appearance,
        face_state,
        pose_snapshot,
        screen_fx,
        local_config,
        world_session,
        menu_state,
        player_inv,
    ): (
        Option<Res<SelectedSubrace>>,
        Option<Res<super::super::CharacterAppearance>>,
        Option<Res<super::super::CharacterFaceState>>,
        Option<Res<super::super::PlayerPoseSnapshot>>,
        Option<Res<crate::environment::screen_visuals::ScreenVisualsState>>,
        Option<Res<crate::core::LocalConfig>>,
        Option<Res<WorldSession>>,
        Option<Res<State<MenuState>>>,
        Option<Res<PlayerInventory>>,
    ),
    (mut last_menu, mut initialized, mut cached_head, mut cached_torso): (
        Local<Option<MenuState>>,
        Local<bool>,
        Local<
            Option<(
                super::super::CharacterRace,
                super::super::HairStyle,
                super::super::BeardStyle,
                bool,
            )>,
        >,
        Local<Option<(super::super::CharacterRace, super::super::CharacterGender)>>,
    ),
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    (mut rig_q, mut head_q, mut torso_q, mut left_arm_q, mut right_arm_q): (
        Query<
            &mut Transform,
            (
                With<PortraitRigRoot>,
                Without<PortraitHeadMesh>,
                Without<PortraitTorsoMesh>,
                Without<PortraitLeftArmMesh>,
                Without<PortraitRightArmMesh>,
            ),
        >,
        Query<
            (&mut Mesh3d, &mut Transform),
            (
                With<PortraitHeadMesh>,
                Without<PortraitTorsoMesh>,
                Without<PortraitRigRoot>,
                Without<PortraitLeftArmMesh>,
                Without<PortraitRightArmMesh>,
            ),
        >,
        Query<
            (&mut Mesh3d, &mut Transform),
            (
                With<PortraitTorsoMesh>,
                Without<PortraitHeadMesh>,
                Without<PortraitRigRoot>,
                Without<PortraitLeftArmMesh>,
                Without<PortraitRightArmMesh>,
            ),
        >,
        Query<
            &mut Transform,
            (
                With<PortraitLeftArmMesh>,
                Without<PortraitRightArmMesh>,
                Without<PortraitHeadMesh>,
                Without<PortraitTorsoMesh>,
                Without<PortraitRigRoot>,
            ),
        >,
        Query<
            &mut Transform,
            (
                With<PortraitRightArmMesh>,
                Without<PortraitLeftArmMesh>,
                Without<PortraitHeadMesh>,
                Without<PortraitTorsoMesh>,
                Without<PortraitRigRoot>,
            ),
        >,
    ),
    (mut cam_q, mut key_light_q, mut rim_light_q, mut viewport_q): (
        Query<&mut Camera, With<PortraitCamera>>,
        Query<&mut DirectionalLight, With<PortraitKeyLight>>,
        Query<&mut PointLight, With<PortraitRimLight>>,
        Query<&mut Node, With<HudPortraitViewport>>,
    ),
) {
    let dt = time.delta_secs();
    let cur_menu = menu_state.as_ref().map(|s| *s.get());
    let in_gameplay =
        world_session.as_ref().is_some_and(|s| s.is_active) && cur_menu == Some(MenuState::None);
    let menu_returned = cur_menu == Some(MenuState::None) && *last_menu != Some(MenuState::None);
    *last_menu = cur_menu;

    let sub_changed = selected_subrace.as_ref().is_some_and(|s| s.is_changed());
    let app_changed = appearance.as_ref().is_some_and(|a| a.is_changed());
    let face_changed = face_state.as_ref().is_some_and(|f| f.is_changed());
    let inv_changed = player_inv.as_ref().is_some_and(|i| i.is_changed());

    if inv_changed {
        portrait.frames_remaining = portrait.frames_remaining.max(3);
    }

    if !*initialized || sub_changed || app_changed || face_changed || inv_changed {
        *initialized = true;
        let subrace = selected_subrace.map_or(super::super::CharacterSubrace::default(), |s| s.0);
        let app = appearance.map_or_else(super::super::CharacterAppearance::default, |a| a.clone());
        let face = face_state.map_or_else(super::super::CharacterFaceState::default, |f| *f);
        let rig_race = subrace.rig_race();
        let wearing_helmet = player_inv.as_ref().is_some_and(|i| i.helmet_slot.is_some());

        if (sub_changed || app_changed || face_changed || !inv_changed)
            && let Some(mut img) = images.get_mut(&portrait.skin_tex)
        {
            img.data = Some(
                super::super::appearance::compose_character_skin_bytes_with_condition(
                    &app, subrace, face,
                ),
            );
        }

        if sub_changed || app_changed || inv_changed || cached_head.is_none() {
            let head_key = (rig_race, app.hair_style, app.beard_style, wearing_helmet);
            if *cached_head != Some(head_key) {
                *cached_head = Some(head_key);
                let next_head = meshes.add(super::super::model::build_head_mesh_with_helmet(
                    rig_race,
                    app.hair_style,
                    app.beard_style,
                    wearing_helmet,
                ));
                let mut old_handles = Vec::new();
                for (mut mesh3d, _) in &mut head_q {
                    old_handles.push(mesh3d.0.id());
                    mesh3d.0 = next_head.clone();
                }
                for old_id in old_handles {
                    if old_id != next_head.id() {
                        meshes.remove(old_id);
                    }
                }
            }
        }

        if sub_changed || app_changed || cached_torso.is_none() {
            let torso_key = (rig_race, app.gender);
            if *cached_torso != Some(torso_key) {
                *cached_torso = Some(torso_key);
                let next_torso =
                    meshes.add(super::super::model::build_torso_mesh(rig_race, app.gender));
                let mut old_handles = Vec::new();
                for (mut mesh3d, _) in &mut torso_q {
                    old_handles.push(mesh3d.0.id());
                    mesh3d.0 = next_torso.clone();
                }
                for old_id in old_handles {
                    if old_id != next_torso.id() {
                        meshes.remove(old_id);
                    }
                }
            }
        }
        portrait.frames_remaining = 3;
    } else if menu_returned {
        portrait.frames_remaining = portrait.frames_remaining.max(1);
    }

    // Live Doom-style portrait pose animation & reactive environment lighting
    let fx_mult = local_config
        .as_ref()
        .map_or(1.0, |c| c.screen_effects.multiplier());
    let (damage_imp, rain_exp, snow_exp, frost, heat, in_fluid, coat_tint, near_fire) =
        screen_fx.as_ref().map_or(
            (0.0, 0.0, 0.0, 0.0, 0.0, None, [0.35, 0.65, 0.92], false),
            |fx| {
                (
                    fx.recent_damage_impulse,
                    fx.rain_exposure,
                    fx.snow_exposure,
                    fx.frost_strength,
                    fx.heat_strength,
                    fx.in_fluid,
                    fx.fluid_coat_tint,
                    fx.near_campfire,
                )
            },
        );

    if in_gameplay {
        let pose = pose_snapshot.map_or_else(super::super::PlayerPoseSnapshot::default, |p| *p);
        let t = time.elapsed_secs();

        // Doom-style idle head glances when relatively calm
        if pose.walk_speed_norm < 0.15 && pose.swing_phase <= 0.01 && damage_imp <= 0.05 {
            portrait.glance_timer -= dt;
            if portrait.glance_timer <= 0.0 {
                if portrait.rng_state == 0 {
                    portrait.rng_state = 0xA24B_AED4_963E_E407;
                }
                let r = crate::core::FastRng::step_f32(&mut portrait.rng_state);
                portrait.glance_target_yaw = (r - 0.5) * 0.42;
                portrait.glance_timer =
                    1.8 + crate::core::FastRng::step_f32(&mut portrait.rng_state) * 2.4;
            }
        } else {
            portrait.glance_target_yaw = 0.0;
        }
        portrait.glance_yaw +=
            (portrait.glance_target_yaw - portrait.glance_yaw) * (dt * 4.5).min(1.0);

        let damage_flinch = damage_imp * (t * 36.0).sin().abs();
        let walk_bob =
            (t * (8.5 + pose.walk_speed_norm * 5.0)).sin() * 0.018 * pose.walk_speed_norm;
        let idle_breathe = (t * 2.2).sin() * 0.025;

        for mut rig_tf in &mut rig_q {
            rig_tf.rotation = Quat::from_rotation_y(0.42 + portrait.glance_yaw * 0.25)
                * Quat::from_rotation_z((damage_imp * (t * 48.0).sin()) * 0.08);
            rig_tf.translation.y = walk_bob + idle_breathe * 0.3;
        }
        for (_, mut torso_tf) in &mut torso_q {
            let lean_x = (pose.walk_speed_norm * 0.14) + damage_flinch * 0.16;
            torso_tf.rotation = Quat::from_rotation_x(lean_x + idle_breathe * 0.6);
        }
        for (_, mut head_tf) in &mut head_q {
            let head_yaw = portrait.glance_yaw
                + if damage_imp > 0.05 {
                    (t * 42.0).sin() * 0.16 * damage_imp
                } else {
                    0.0
                };
            let head_pitch = (-damage_flinch * 0.22)
                + if pose.is_crouching { 0.12 } else { 0.0 }
                + (t * 2.0).cos() * 0.02;
            head_tf.rotation = Quat::from_euler(EulerRot::YXZ, head_yaw, head_pitch, 0.0);
        }
        for mut l_tf in &mut left_arm_q {
            let target = if pose.is_swimming {
                Quat::from_rotation_x(pose.left_arm_rot.to_euler(EulerRot::XYZ).0 * 0.55)
                    * Quat::from_rotation_z(0.18)
            } else {
                Quat::from_rotation_x(pose.left_arm_rot.to_euler(EulerRot::XYZ).0 * 0.65)
                    * Quat::from_rotation_z(0.06)
            };
            l_tf.rotation = l_tf.rotation.slerp(target, (dt * 12.0).min(1.0));
        }
        for mut r_tf in &mut right_arm_q {
            let swing_boost = -pose.swing_phase * 0.95;
            let base_x = pose.right_arm_rot.to_euler(EulerRot::XYZ).0 * 0.65;
            let target = Quat::from_rotation_x(base_x + swing_boost) * Quat::from_rotation_z(-0.06);
            r_tf.rotation = r_tf.rotation.slerp(target, (dt * 14.0).min(1.0));
        }

        // Subtle portrait viewport damage shake
        for mut vp_node in &mut viewport_q {
            if damage_imp > 0.02 && fx_mult > 0.0 {
                let shake_amp = 4.0 * damage_imp * fx_mult;
                let sx = (t * 62.0).sin() * shake_amp;
                let sy = (t * 53.0).cos() * shake_amp * 0.6;
                vp_node.margin = UiRect {
                    left: px(sx),
                    top: px(sy),
                    ..default()
                };
            } else if vp_node.margin != UiRect::default() {
                vp_node.margin = UiRect::default();
            }
        }
    }

    // Reactive portrait background & lighting
    let mut bg = Vec3::new(0.05, 0.04, 0.07);
    let mut key_rgb = Vec3::new(1.0, 0.95, 0.88);
    let mut rim_rgb = Vec3::new(0.60, 0.75, 1.0);
    if in_fluid.is_some() {
        let ct = Vec3::from_array(coat_tint);
        bg = bg.lerp(ct * 0.34, 0.82);
        key_rgb = key_rgb.lerp(ct * 0.95 + Vec3::splat(0.18), 0.55);
        rim_rgb = rim_rgb.lerp(ct, 0.70);
    } else if rain_exp > 0.1 {
        let k = rain_exp.clamp(0.0, 1.0) * 0.55;
        bg = bg.lerp(Vec3::new(0.06, 0.08, 0.13), k);
        key_rgb = key_rgb.lerp(Vec3::new(0.76, 0.84, 0.98), k * 0.75);
    } else if snow_exp > 0.1 || frost > 0.25 {
        let k = snow_exp.max(frost).clamp(0.0, 1.0) * 0.6;
        bg = bg.lerp(Vec3::new(0.12, 0.16, 0.24), k);
        rim_rgb = rim_rgb.lerp(Vec3::new(0.75, 0.92, 1.0), k);
    }
    if heat > 0.2 || near_fire {
        let flicker = (time.elapsed_secs() * 9.0).sin() * 0.06;
        let k = (heat * 0.65).max(if near_fire { 0.38 } else { 0.0 }) + flicker;
        let k = k.clamp(0.0, 0.75);
        bg = bg.lerp(Vec3::new(0.24, 0.09, 0.03), k * 0.55);
        rim_rgb = rim_rgb.lerp(Vec3::new(1.0, 0.56, 0.18), k);
    }
    if damage_imp > 0.01 {
        let k = (damage_imp * 0.85 * fx_mult.max(0.3)).clamp(0.0, 0.85);
        bg = bg.lerp(Vec3::new(0.38, 0.03, 0.04), k);
        key_rgb = key_rgb.lerp(Vec3::new(1.0, 0.42, 0.38), k * 0.65);
    }

    for mut kl in &mut key_light_q {
        kl.color = Color::srgb(key_rgb.x, key_rgb.y, key_rgb.z);
    }
    for mut rl in &mut rim_light_q {
        rl.color = Color::srgb(rim_rgb.x, rim_rgb.y, rim_rgb.z);
    }

    // Throttle live 3D portrait rendering to ~30 Hz during gameplay; pause in menus unless appearance changed
    let force_frame = portrait.frames_remaining > 0;
    let should_render = if force_frame {
        portrait.frames_remaining -= 1;
        true
    } else if in_gameplay {
        portrait.render_timer += dt;
        if portrait.render_timer >= 1.0 / 30.0 {
            portrait.render_timer = 0.0;
            true
        } else {
            false
        }
    } else {
        false
    };

    for mut cam in &mut cam_q {
        cam.clear_color =
            bevy::camera::ClearColorConfig::Custom(Color::srgba(bg.x, bg.y, bg.z, 1.0));
        if cam.is_active != should_render {
            cam.is_active = should_render;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn update_portrait_overlay_particles(
    time: Res<Time>,
    local_config: Option<Res<crate::core::LocalConfig>>,
    world_session: Option<Res<WorldSession>>,
    menu_state: Option<Res<State<MenuState>>>,
    textures: Option<Res<crate::environment::screen_visuals::ScreenEffectTextures>>,
    mut screen_fx: Option<ResMut<crate::environment::screen_visuals::ScreenVisualsState>>,
    mut pool_q: Query<(
        &mut PortraitOverlayParticle,
        &mut Node,
        &mut ImageNode,
        &mut Visibility,
    )>,
    mut rng_state: Local<u64>,
    mut spawn_accum: Local<f32>,
) {
    let dt = time.delta_secs().clamp(0.0, 0.1);
    let in_gameplay = world_session.as_ref().is_some_and(|s| s.is_active)
        && menu_state
            .as_ref()
            .is_none_or(|s| *s.get() == MenuState::None);
    let fx_mult = local_config
        .as_ref()
        .map_or(1.0, |c| c.screen_effects.multiplier());

    if !in_gameplay || fx_mult <= 0.0 || dt <= 0.0 {
        for (mut slot, _, _, mut vis) in &mut pool_q {
            if slot.active || *vis != Visibility::Hidden {
                slot.active = false;
                *vis = Visibility::Hidden;
            }
        }
        return;
    }

    let (Some(textures), Some(ref mut fx)) = (textures, screen_fx.as_mut()) else {
        return;
    };
    if *rng_state == 0 {
        *rng_state = 0x517C_C1B7_2722_0A95;
    }
    let next = |rng: &mut u64| crate::core::FastRng::step_f32(rng);

    use crate::environment::screen_visuals::ScreenParticleKind;
    let mut queue: Vec<(ScreenParticleKind, Vec2, Vec2, f32, f32, f32, [f32; 3])> = Vec::new();

    if fx.portrait_damage_burst > 0 {
        let count = fx.portrait_damage_burst.min(4);
        fx.portrait_damage_burst = 0;
        for _ in 0..count {
            queue.push((
                ScreenParticleKind::Splatter,
                Vec2::new(
                    0.06 + next(&mut rng_state) * 0.68,
                    0.06 + next(&mut rng_state) * 0.60,
                ),
                Vec2::new(0.0, 0.07 + next(&mut rng_state) * 0.08),
                0.85 + next(&mut rng_state) * 0.55,
                32.0 + next(&mut rng_state) * 24.0,
                0.78,
                [0.68, 0.05, 0.06],
            ));
        }
    }

    if fx.portrait_splash_burst > 0 {
        let count = fx.portrait_splash_burst.min(4);
        fx.portrait_splash_burst = 0;
        let kind = if fx.portrait_splash_viscous {
            ScreenParticleKind::Splatter
        } else {
            ScreenParticleKind::WaterSplash
        };
        for _ in 0..count {
            queue.push((
                kind,
                Vec2::new(
                    0.06 + next(&mut rng_state) * 0.70,
                    0.10 + next(&mut rng_state) * 0.62,
                ),
                Vec2::new((next(&mut rng_state) - 0.5) * 0.08, 0.14),
                0.75 + next(&mut rng_state) * 0.45,
                28.0 + next(&mut rng_state) * 20.0,
                0.68,
                fx.portrait_splash_tint,
            ));
        }
    }

    *spawn_accum += dt * (2.2 + fx_mult * 2.2);
    if *spawn_accum >= 1.0 {
        *spawn_accum -= 1.0;
        if fx.in_fluid.is_some() {
            let is_molten = fx.in_fluid.is_some_and(|f| {
                matches!(
                    f,
                    crate::world::Voxel::LiquidLava
                        | crate::world::Voxel::LiquidCoreMagma
                        | crate::world::Voxel::LiquidMolten
                )
            });
            queue.push((
                if is_molten {
                    ScreenParticleKind::Fire
                } else {
                    ScreenParticleKind::WaterSplash
                },
                Vec2::new(
                    0.08 + next(&mut rng_state) * 0.74,
                    0.74 + next(&mut rng_state) * 0.20,
                ),
                Vec2::new((next(&mut rng_state) - 0.5) * 0.06, -0.35),
                1.0 + next(&mut rng_state) * 0.6,
                if is_molten { 18.0 } else { 22.0 },
                if is_molten { 0.68 } else { 0.34 },
                if is_molten {
                    [1.0, 0.68, 0.28]
                } else {
                    fx.fluid_coat_tint
                },
            ));
        } else if fx.wet_timer > 0.0 {
            queue.push((
                ScreenParticleKind::Drop,
                Vec2::new(
                    0.06 + next(&mut rng_state) * 0.80,
                    next(&mut rng_state) * 0.25,
                ),
                Vec2::new(0.0, 0.44),
                0.95,
                16.0,
                0.56,
                fx.fluid_coat_tint,
            ));
        } else if fx.rain_exposure > 0.15 {
            queue.push((
                ScreenParticleKind::Drop,
                Vec2::new(0.05 + next(&mut rng_state) * 0.84, 0.0),
                Vec2::new(0.0, 0.72),
                0.80,
                14.0,
                0.52,
                [0.78, 0.90, 1.0],
            ));
        } else if fx.sand_exposure > 0.2 {
            queue.push((
                ScreenParticleKind::Sand,
                Vec2::new(0.0, 0.12 + next(&mut rng_state) * 0.74),
                Vec2::new(0.75, 0.06),
                0.85,
                26.0,
                0.54,
                [0.88, 0.76, 0.52],
            ));
        } else if fx.snow_exposure > 0.15 || fx.frost_strength > 0.35 {
            queue.push((
                ScreenParticleKind::Snow,
                Vec2::new(0.06 + next(&mut rng_state) * 0.80, 0.0),
                Vec2::new((next(&mut rng_state) - 0.5) * 0.16, 0.30),
                1.35,
                22.0,
                0.62,
                [0.88, 0.95, 1.0],
            ));
        } else if fx.heat_strength > 0.30 || fx.near_campfire {
            queue.push((
                ScreenParticleKind::Fire,
                Vec2::new(0.10 + next(&mut rng_state) * 0.75, 0.82),
                Vec2::new((next(&mut rng_state) - 0.5) * 0.10, -0.42),
                0.95,
                16.0,
                0.68,
                [1.0, 0.68, 0.28],
            ));
        }
    }

    let mut q_iter = queue.into_iter();
    for (mut slot, mut node, mut img, mut vis) in &mut pool_q {
        if slot.active {
            slot.age += dt;
            if slot.age >= slot.lifetime
                || slot.uv.y > 1.15
                || slot.uv.y < -0.20
                || slot.uv.x > 1.15
            {
                slot.active = false;
                if *vis != Visibility::Hidden {
                    *vis = Visibility::Hidden;
                }
                continue;
            }
            let delta = slot.vel * dt;
            slot.uv += delta;
            let t = (slot.age / slot.lifetime).clamp(0.0, 1.0);
            let alpha = slot.base_alpha * (1.0 - t * t) * fx_mult;
            node.left = percent(slot.uv.x * 100.0);
            node.top = percent(slot.uv.y * 100.0);
            img.color = Color::srgba(
                slot.tint[0],
                slot.tint[1],
                slot.tint[2],
                alpha.clamp(0.0, 1.0),
            );
        } else if let Some((kind, uv, vel, life, size_px, alpha, tint)) = q_iter.next() {
            let rv = next(&mut rng_state);
            slot.active = true;
            slot.uv = uv;
            slot.vel = vel;
            slot.age = 0.0;
            slot.lifetime = life;
            slot.base_alpha = alpha;
            slot.tint = tint;
            img.image = textures.pick_variant(kind, rv);
            img.color = Color::srgba(tint[0], tint[1], tint[2], alpha * fx_mult);
            node.left = percent(uv.x * 100.0);
            node.top = percent(uv.y * 100.0);
            node.width = px(size_px);
            node.height = px(size_px);
            if *vis != Visibility::Visible {
                *vis = Visibility::Visible;
            }
        }
    }
}
