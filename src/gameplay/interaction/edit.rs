use super::*;
use bevy::prelude::*;

use super::super::{
    feedback::{BlockBreakEvent, BlockPlaceEvent},
    targeting::CurrentTarget,
};
use crate::{
    menu::MenuState,
    player::{GameMode, PlayerCamera, hotbar::Hotbar},
    simulation::lighting::sync_voxel_light,
    world::{BlockShape, Voxel, affected_chunks},
};

pub fn voxel_box_overlaps_player(
    world_voxel: IVec3,
    shape: BlockShape,
    orient: u8,
    player_min: Vec3,
    player_max: Vec3,
) -> bool {
    const EPS: f32 = 0.002;
    let origin = world_voxel.as_vec3() * crate::world::VOXEL_SIZE;
    let (box_a, box_b) = shape.local_boxes(orient);
    let check = |b: [Vec3; 2]| -> bool {
        let b_min = origin + b[0];
        let b_max = origin + b[1];
        player_min.x < b_max.x - EPS
            && player_max.x > b_min.x + EPS
            && player_min.y < b_max.y - EPS
            && player_max.y > b_min.y + EPS
            && player_min.z < b_max.z - EPS
            && player_max.z > b_min.z + EPS
    };
    check(box_a) || box_b.is_some_and(check)
}

pub(super) fn edit_voxels(
    (game_mode, mut selected): (Res<GameMode>, ResMut<SelectedVoxel>),
    mut hotbar: Option<ResMut<Hotbar>>,
    mut player_inv: Option<ResMut<crate::player::PlayerInventory>>,
    mut commands: Commands,
    (keyboard, mouse, time, current_target): (
        Res<ButtonInput<KeyCode>>,
        Res<ButtonInput<MouseButton>>,
        Res<Time>,
        Res<CurrentTarget>,
    ),
    control_settings: Option<Res<crate::core::ControlSettings>>,
    (mut world, mut modifications, mut light_registry, mut queues): WorldEditResources,
    (
        fluid_queue,
        menu_state,
        inspector,
        mut map_cache,
        free_cam,
        terrain_gen,
        mut particle_bursts,
        targeted_mob,
    ): OptionalInteractionParams,
    mut breaking_state: ResMut<BlockBreakingState>,
    (selected_subrace, selected_race, food_buffs, player_xp, mut toast_state, loc): (
        Option<Res<crate::player::SelectedSubrace>>,
        Option<Res<crate::player::SelectedRace>>,
        Option<Res<crate::gameplay::ActiveConsumableBuffs>>,
        Option<Res<crate::player::PlayerExperience>>,
        Option<ResMut<crate::player::GameModeToastState>>,
        Option<Res<crate::core::Localization>>,
    ),
    (camera_query, player_query): (
        Query<&Transform, With<PlayerCamera>>,
        Query<(&Transform, &crate::player::PlayerMotion), (With<crate::player::Player>, Without<PlayerCamera>)>,
    ),
    mut interaction_state: Local<InteractionState>,
) {
    if menu_state.is_some_and(|s| *s.get() != MenuState::None)
        || inspector.is_some_and(|i| i.active)
    {
        if breaking_state.target.is_some() || breaking_state.progress != 0.0 {
            breaking_state.target = None;
            breaking_state.progress = 0.0;
        }
        return;
    }

    if *game_mode == GameMode::Spectator || free_cam.is_some_and(|fc| fc.0) {
        if breaking_state.target.is_some() || breaking_state.progress != 0.0 {
            breaking_state.target = None;
            breaking_state.progress = 0.0;
        }
        return;
    }

    let delta_seconds = time.delta_secs();

    let break_pressed = control_settings
        .as_ref()
        .map_or(mouse.pressed(MouseButton::Left), |c| {
            c.is_action_pressed(crate::core::InputAction::PrimaryAction, &keyboard, &mouse)
        });
    let break_just_pressed = control_settings
        .as_ref()
        .map_or(mouse.just_pressed(MouseButton::Left), |c| {
            c.is_action_just_pressed(crate::core::InputAction::PrimaryAction, &keyboard, &mouse)
        });

    let place_pressed = control_settings
        .as_ref()
        .map_or(mouse.pressed(MouseButton::Right), |c| {
            c.is_action_pressed(crate::core::InputAction::SecondaryAction, &keyboard, &mouse)
        });
    let place_just_pressed = control_settings
        .as_ref()
        .map_or(mouse.just_pressed(MouseButton::Right), |c| {
            c.is_action_just_pressed(crate::core::InputAction::SecondaryAction, &keyboard, &mouse)
        });

    let mob_hit = targeted_mob.as_deref().and_then(|t| t.hit);
    let block_dist = current_target
        .hit
        .map_or(f32::INFINITY, |t| t.hit_distance);
    let melee_reach = if *game_mode == GameMode::Creative {
        5.5
    } else {
        crate::entities::combat::weapon_melee_stats(selected.0)
            .1
            .max(3.6)
    };
    let mob_blocks_break =
        mob_hit.is_some_and(|m| m.distance <= melee_reach && m.distance <= block_dist + 0.12);
    let mob_blocks_milk = mob_hit.is_some_and(|m| {
        m.distance <= 3.5
            && m.distance <= block_dist + 0.12
            && matches!(
                m.kind,
                crate::entities::MobKind::Animal(
                    crate::entities::AnimalKind::Cow | crate::entities::AnimalKind::Goat
                )
            )
            && matches!(
                selected.0,
                Some(Voxel::ToolBucketCeramicEmpty | Voxel::ToolBucketIronEmpty)
            )
    });

    let mut break_action = if *game_mode == GameMode::Survival {
        if break_pressed && let Some(target) = current_target.hit {
            if let Some(hit_voxel) = world.get_voxel(target.hit_voxel)
                && !hit_voxel.is_empty()
                && !hit_voxel.is_fluid()
            {
                let base_time = hit_voxel.base_break_time_secs();
                if base_time.is_infinite() {
                    if breaking_state.target.is_some() || breaking_state.progress != 0.0 {
                        breaking_state.target = None;
                        breaking_state.progress = 0.0;
                    }
                    false
                } else {
                    let racial_mining = selected_subrace
                        .as_ref()
                        .map_or(1.0, |s| s.0.attributes().mining_speed_multiplier);
                    let food_mining = food_buffs
                        .as_ref()
                        .map_or(1.0, |b| b.mining_speed_multiplier());
                    let sb = player_xp.as_deref().map(|x| x.bonuses).unwrap_or_default();
                    let is_rock_or_ore = crate::menu::inventory::CreativeCategory::Rocks
                        .matches(hit_voxel)
                        || crate::menu::inventory::CreativeCategory::Ores.matches(hit_voxel);
                    let is_deep_rock = matches!(
                        hit_voxel,
                        Voxel::Basalt
                            | Voxel::CobbledBasalt
                            | Voxel::Gabbro
                            | Voxel::CobbledGabbro
                            | Voxel::Granite
                            | Voxel::CobbledGranite
                            | Voxel::Karst
                            | Voxel::CobbledKarst
                            | Voxel::Obsidian
                            | Voxel::Mantle
                            | Voxel::CobbledMantle
                    );
                    let skill_mining = sb.mining_speed_mult
                        * if is_rock_or_ore {
                            sb.stone_mining_mult
                        } else {
                            1.0
                        }
                        * if is_deep_rock {
                            sb.deep_stone_mining_mult
                        } else {
                            1.0
                        }
                        * if hit_voxel.is_wood_block() {
                            sb.wood_mining_mult
                        } else {
                            1.0
                        };
                    let speed = (hit_voxel.tool_speed_multiplier(selected.0)
                        * racial_mining
                        * food_mining
                        * skill_mining)
                        .max(0.1);
                    let duration = (base_time / speed).max(0.08);
                    if breaking_state.target != Some(target.hit_voxel) {
                        breaking_state.target = Some(target.hit_voxel);
                        breaking_state.progress = 0.0;
                    }
                    breaking_state.progress += delta_seconds / duration;
                    if breaking_state.progress >= 1.0 {
                        breaking_state.progress = 0.0;
                        breaking_state.target = None;
                        true
                    } else {
                        false
                    }
                }
            } else {
                if breaking_state.target.is_some() || breaking_state.progress != 0.0 {
                    breaking_state.target = None;
                    breaking_state.progress = 0.0;
                }
                false
            }
        } else {
            if breaking_state.target.is_some() || breaking_state.progress != 0.0 {
                breaking_state.target = None;
                breaking_state.progress = 0.0;
            }
            false
        }
    } else {
        if breaking_state.target.is_some() || breaking_state.progress != 0.0 {
            breaking_state.target = None;
            breaking_state.progress = 0.0;
        }
        interaction_state
            .break_action
            .update(break_pressed, break_just_pressed, delta_seconds)
    };

    if mob_blocks_break && (break_action || break_pressed) {
        if breaking_state.target.is_some() || breaking_state.progress != 0.0 {
            breaking_state.target = None;
            breaking_state.progress = 0.0;
        }
        break_action = false;
    }

    let place_action = !mob_blocks_milk
        && interaction_state
            .place_action
            .update(place_pressed, place_just_pressed, delta_seconds);

    if !break_action && !place_action {
        return;
    }

    let Some(target) = current_target.hit else {
        return;
    };

    let offhand_voxel = player_inv.as_ref().and_then(|inv| inv.offhand_slot);
    let main_has_rmb_action = |v: Voxel| {
        !v.is_inventory_only_item()
            || v == Voxel::CraftBoneMeal
            || v == Voxel::ToolWoodenFireStarter
            || matches!(v, Voxel::ToolCopperHoe | Voxel::ToolIronHoe)
            || v == Voxel::ItemBook
            || v == Voxel::ToolThrowableExplosives
            || v == Voxel::DropPoop
            || v.is_mob_spawner()
            || v.is_bucket()
            || crate::gameplay::crops::seed_to_crop(v).is_some()
    };
    let (active_place_voxel, using_offhand) = match selected.0 {
        Some(v) if main_has_rmb_action(v) => (Some(v), false),
        _ => match offhand_voxel {
            Some(ov) if main_has_rmb_action(ov) => (Some(ov), true),
            _ => (selected.0, false),
        },
    };

    let (edited_voxels, broken_details, skip_place_consume) = if break_action {
        let prev_voxel = world.get_voxel(target.hit_voxel);
        let (_, prev_orient) = world.get_shape(target.hit_voxel);
        let has_extra = world.get_extra_slab(target.hit_voxel).is_some();
        if has_extra {
            // Remove the extra slab first, leaving the base slab intact
            let extra = world.get_extra_slab(target.hit_voxel).map(|(v, _)| v);
            world.set_extra_slab(target.hit_voxel, None);
            modifications.record_extra_slab(target.hit_voxel, None);
            let mut details = Vec::new();
            if let Some(ev) = extra {
                details.push((target.hit_voxel, ev, prev_orient));
            }
            (vec![target.hit_voxel], details, true)
        } else {
            let mut edited = Vec::new();
            let details = remove_block_detailed(
                &mut world,
                &mut modifications,
                target.hit_voxel,
                &mut edited,
                *game_mode == GameMode::Creative,
            );
            if edited.is_empty() && prev_voxel.is_some() {
                // Nothing broken
            }
            (edited, details, true)
        }
    } else if place_action
        && place_just_pressed
        && world.get_voxel(target.hit_voxel) == Some(Voxel::Globe)
    {
        // Right-clicking a placed Globe spins the planet 90 degrees
        let (_, cur_orient) = world.get_shape(target.hit_voxel);
        let next_orient = (cur_orient + 1) % 4;
        world.set_shape(target.hit_voxel, BlockShape::Globe, next_orient);
        modifications.record_shape(target.hit_voxel, BlockShape::Globe, next_orient);
        commands.trigger(BlockPlaceEvent {
            position: target.hit_voxel,
            voxel: Voxel::Globe,
        });
        (vec![target.hit_voxel], Vec::new(), true)
    } else if place_action
        && place_just_pressed
        && !(control_settings.as_ref().is_some_and(|c| {
            c.is_action_pressed(crate::core::InputAction::Crouch, &keyboard, &mouse)
        }) || keyboard.pressed(KeyCode::ControlLeft)
            || keyboard.pressed(KeyCode::ControlRight)
            || keyboard.pressed(KeyCode::ShiftLeft)
            || keyboard.pressed(KeyCode::ShiftRight))
        && let Some(hit_book) = world.get_voxel(target.hit_voxel)
        && matches!(hit_book, Voxel::DecoBook | Voxel::DecoBookOpen)
    {
        // Right-click toggles a placed Book between its closed and open 3D models
        // (hold Crouch/Shift to place blocks against it instead).
        let (_, cur_orient) = world.get_shape(target.hit_voxel);
        let (next_voxel, next_shape) = if hit_book == Voxel::DecoBook {
            (Voxel::DecoBookOpen, BlockShape::BookOpen)
        } else {
            (Voxel::DecoBook, BlockShape::Book)
        };
        world.set_voxel(target.hit_voxel, next_voxel);
        modifications.record(target.hit_voxel, next_voxel);
        world.set_shape(target.hit_voxel, next_shape, cur_orient);
        modifications.record_shape(target.hit_voxel, next_shape, cur_orient);
        commands.trigger(BlockPlaceEvent {
            position: target.hit_voxel,
            voxel: next_voxel,
        });
        (vec![target.hit_voxel], Vec::new(), true)
    } else if place_action
        && place_just_pressed
        && !(control_settings.as_ref().is_some_and(|c| {
            c.is_action_pressed(crate::core::InputAction::Crouch, &keyboard, &mouse)
        }) || keyboard.pressed(KeyCode::ControlLeft)
            || keyboard.pressed(KeyCode::ControlRight)
            || keyboard.pressed(KeyCode::ShiftLeft)
            || keyboard.pressed(KeyCode::ShiftRight))
        && world.get_voxel(target.hit_voxel) == Some(Voxel::AquaGiantClam)
    {
        let (_, cur_orient) = world.get_shape(target.hit_voxel);
        let facing = cur_orient & 0x03;
        let is_open = (cur_orient & 0x04) != 0;
        let has_pearl = (cur_orient & 0x08) != 0;
        let next_orient = if *game_mode == GameMode::Creative {
            match (is_open, has_pearl) {
                (true, true) => facing | 0x04,
                (true, false) => facing,
                _ => facing | 0x0C,
            }
        } else if is_open && has_pearl {
            commands.trigger(crate::gameplay::item_drops::SpawnItemDropEvent {
                position: target.hit_voxel.as_vec3() + Vec3::new(0.5, 0.45, 0.5),
                velocity: Vec3::new(0.0, 2.2, 0.0),
                voxel: Voxel::DropPearl,
                pickup_delay: 0.25,
                durability: None,
            });
            facing
        } else {
            cur_orient ^ 0x04
        };
        world.set_shape(target.hit_voxel, BlockShape::GiantClam, next_orient);
        modifications.record_shape(target.hit_voxel, BlockShape::GiantClam, next_orient);
        commands.trigger(BlockPlaceEvent {
            position: target.hit_voxel,
            voxel: Voxel::AquaGiantClam,
        });
        (vec![target.hit_voxel], Vec::new(), true)
    } else if place_action
        && place_just_pressed
        && let Some(pot_voxel) = world
            .get_voxel(target.hit_voxel)
            .filter(|v| matches!(v, Voxel::FlowerPot | Voxel::FlowerPotLarge))
        && {
            let (_, cur_orient) = world.get_shape(target.hit_voxel);
            let sneaking =
                keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight);
            let can_plant = cur_orient == 0
                && active_place_voxel
                    .and_then(|held| pot_voxel.potted_code_for_plant(held))
                    .is_some();
            let can_remove = cur_orient > 0
                && pot_voxel.resolve_potted_plant(cur_orient).is_some()
                && (selected.0.is_none() || !sneaking);
            can_plant || can_remove
        }
    {
        let (pot_shape, cur_orient) = world.get_shape(target.hit_voxel);
        if cur_orient == 0 {
            let held = active_place_voxel.unwrap();
            let code = pot_voxel.potted_code_for_plant(held).unwrap();
            world.set_shape(target.hit_voxel, pot_shape, code);
            modifications.record_shape(target.hit_voxel, pot_shape, code);
            commands.trigger(BlockPlaceEvent {
                position: target.hit_voxel,
                voxel: held,
            });
            (vec![target.hit_voxel], Vec::new(), false)
        } else {
            let plant = pot_voxel.resolve_potted_plant(cur_orient).unwrap();
            world.set_shape(target.hit_voxel, pot_shape, 0);
            modifications.record_shape(target.hit_voxel, pot_shape, 0);
            if *game_mode == GameMode::Survival {
                commands.trigger(crate::gameplay::item_drops::SpawnItemDropEvent {
                    position: target.hit_voxel.as_vec3() + Vec3::new(0.5, 0.45, 0.5),
                    velocity: Vec3::new(0.0, 2.2, 0.0),
                    voxel: plant,
                    pickup_delay: 0.25,
                    durability: None,
                });
            }
            commands.trigger(BlockPlaceEvent {
                position: target.hit_voxel,
                voxel: plant,
            });
            (vec![target.hit_voxel], Vec::new(), true)
        }
    } else if place_action
        && selected.0.is_none()
        && place_just_pressed
        && let Some(hit_voxel) = world.get_voxel(target.hit_voxel)
        && !(*game_mode == GameMode::Survival
            && matches!(
                hit_voxel,
                Voxel::CampfireUnlit | Voxel::Candle | Voxel::CandleHolder
            ))
        && let Some(toggled) = hit_voxel.toggle_light_state()
    {
        // Empty-hand right-click: toggle lamps; extinguish campfires/candles; in Creative also light them
        world.set_voxel(target.hit_voxel, toggled);
        modifications.record(target.hit_voxel, toggled);
        commands.trigger(BlockPlaceEvent {
            position: target.hit_voxel,
            voxel: toggled,
        });
        let world_pos = target.hit_voxel.as_vec3() + Vec3::splat(0.5);
        match toggled {
            Voxel::Campfire | Voxel::CandleLit | Voxel::CandleHolderLit => {
                commands.trigger(crate::audio::FireAudioEvent::Ignite(world_pos));
            }
            Voxel::CampfireUnlit | Voxel::Candle | Voxel::CandleHolder => {
                commands.trigger(crate::audio::FireAudioEvent::Extinguish(world_pos));
            }
            _ => {}
        }
        (vec![target.hit_voxel], Vec::new(), true)
    } else if place_action && active_place_voxel == Some(Voxel::ToolWoodenFireStarter) {
        if !place_just_pressed {
            return;
        }
        if world.get_voxel(target.hit_voxel) == Some(Voxel::CampfireUnlit) {
            world.set_voxel(target.hit_voxel, Voxel::Campfire);
            modifications.record(target.hit_voxel, Voxel::Campfire);
            commands.trigger(BlockPlaceEvent {
                position: target.hit_voxel,
                voxel: Voxel::Campfire,
            });
            commands.trigger(crate::audio::FireAudioEvent::Ignite(
                target.hit_voxel.as_vec3() + Vec3::splat(0.5),
            ));
            (vec![target.hit_voxel], Vec::new(), true)
        } else if world.get_voxel(target.hit_voxel) == Some(Voxel::Candle) {
            world.set_voxel(target.hit_voxel, Voxel::CandleLit);
            modifications.record(target.hit_voxel, Voxel::CandleLit);
            commands.trigger(BlockPlaceEvent {
                position: target.hit_voxel,
                voxel: Voxel::CandleLit,
            });
            commands.trigger(crate::audio::FireAudioEvent::Ignite(
                target.hit_voxel.as_vec3() + Vec3::splat(0.5),
            ));
            (vec![target.hit_voxel], Vec::new(), true)
        } else if world.get_voxel(target.hit_voxel) == Some(Voxel::CandleHolder) {
            world.set_voxel(target.hit_voxel, Voxel::CandleHolderLit);
            modifications.record(target.hit_voxel, Voxel::CandleHolderLit);
            commands.trigger(BlockPlaceEvent {
                position: target.hit_voxel,
                voxel: Voxel::CandleHolderLit,
            });
            commands.trigger(crate::audio::FireAudioEvent::Ignite(
                target.hit_voxel.as_vec3() + Vec3::splat(0.5),
            ));
            (vec![target.hit_voxel], Vec::new(), true)
        } else if let Some(place_pos) = target.place_voxel
            && world.get_voxel(place_pos).is_none_or(Voxel::is_empty)
            && world
                .get_voxel(place_pos - IVec3::Y)
                .is_some_and(Voxel::is_solid_opaque)
        {
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_pos,
                Voxel::ElementFire,
            );
            if !placed.is_empty() {
                world.set_shape(place_pos, BlockShape::CrossBillboard, 0);
                modifications.record_shape(place_pos, BlockShape::CrossBillboard, 0);
                commands.trigger(crate::audio::FireAudioEvent::Ignite(
                    place_pos.as_vec3() + Vec3::splat(0.5),
                ));
            }
            (placed, Vec::new(), false)
        } else {
            return;
        }
    } else if place_action
        && let Some(mob_kind) = active_place_voxel.and_then(Voxel::mob_spawner_kind)
    {
        if !place_just_pressed {
            return;
        }
        let spawn_grid = target.place_voxel.unwrap_or(target.hit_voxel + IVec3::Y);
        let spawn_pos = Vec3::new(
            spawn_grid.x as f32 + 0.5,
            spawn_grid.y as f32 + 0.02,
            spawn_grid.z as f32 + 0.5,
        );
        let yaw = camera_query
            .single()
            .ok()
            .map(|c| {
                let to_player = Vec2::new(c.translation.x - spawn_pos.x, c.translation.z - spawn_pos.z);
                to_player.x.atan2(to_player.y)
            })
            .unwrap_or(0.0);
        let sneaking = keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight);
        let is_baby = sneaking
            && matches!(mob_kind, crate::entities::MobKind::Animal(a) if a.has_baby());
        commands.trigger(crate::entities::SpawnMobItemEvent {
            kind: mob_kind,
            position: spawn_pos,
            yaw,
            is_baby,
            variant: None,
        });
        if *game_mode == GameMode::Survival {
            if using_offhand {
                if let Some(ref mut inv) = player_inv {
                    if inv.offhand_count <= 1 {
                        inv.offhand_slot = None;
                        inv.offhand_count = 0;
                    } else {
                        inv.offhand_count -= 1;
                    }
                }
            } else if let Some(ref mut hb) = hotbar {
                hb.consume_active(1);
            }
        }
        return;
    } else if place_action
        && matches!(
            active_place_voxel,
            Some(Voxel::ItemBook | Voxel::ToolThrowableExplosives | Voxel::DropPoop)
        )
    {
        if !place_just_pressed {
            return;
        }
        let item_vox = active_place_voxel.unwrap();
        let Some(place_pos) = target.place_voxel else {
            return;
        };
        if !world.get_voxel(place_pos).is_none_or(Voxel::is_empty)
            || !world
                .get_voxel(place_pos - IVec3::Y)
                .is_some_and(Voxel::is_solid_opaque)
        {
            return;
        }
        let (placed_vox, placed_shape) = if item_vox == Voxel::ItemBook {
            (Voxel::DecoBook, BlockShape::Book)
        } else if item_vox == Voxel::DropPoop {
            (Voxel::PoopPile, BlockShape::Poop)
        } else {
            (Voxel::DecoExplosive, BlockShape::Explosive)
        };
        let placed = place_block(&mut world, &mut modifications, place_pos, placed_vox);
        if !placed.is_empty() {
            let orient: u8 = if let Ok(cam_tf) = camera_query.single() {
                let fwd = cam_tf.forward();
                if fwd.z.abs() >= fwd.x.abs() {
                    if fwd.z < 0.0 { 0 } else { 2 }
                } else if fwd.x > 0.0 {
                    3
                } else {
                    1
                }
            } else {
                0
            };
            world.set_shape(place_pos, placed_shape, orient);
            modifications.record_shape(place_pos, placed_shape, orient);
            commands.trigger(BlockPlaceEvent {
                position: place_pos,
                voxel: placed_vox,
            });
            if *game_mode == GameMode::Survival {
                if using_offhand {
                    if let Some(ref mut inv) = player_inv {
                        if inv.offhand_count <= 1 {
                            inv.offhand_slot = None;
                            inv.offhand_count = 0;
                        } else {
                            inv.offhand_count -= 1;
                        }
                    }
                } else if let Some(ref mut hb) = hotbar {
                    hb.consume_active(1);
                    selected.0 = hb.slots[hb.active_slot];
                }
            }
        }
        (placed, Vec::new(), true)
    } else if place_action && active_place_voxel.is_some_and(Voxel::is_bucket) {
        if !place_just_pressed {
            return;
        }
        let bucket = active_place_voxel.unwrap();
        if bucket.is_empty_bucket() {
            let is_crouching = control_settings.as_ref().is_some_and(|c| {
                c.is_action_pressed(crate::core::InputAction::Crouch, &keyboard, &mouse)
            }) || keyboard.pressed(KeyCode::ControlLeft)
                || keyboard.pressed(KeyCode::ControlRight);
            // Ctrl/Crouch + Right-Click places the empty bucket as a 3D world block
            if is_crouching
                && let Some(place_pos) = target.place_voxel
                && world.get_voxel(place_pos).is_none_or(Voxel::is_empty)
                && world
                    .get_voxel(place_pos - IVec3::Y)
                    .is_some_and(Voxel::is_solid_opaque)
            {
                let deco_bucket = match bucket {
                    Voxel::ToolBucketCeramicEmpty => Voxel::DecoBucketCeramic,
                    Voxel::ToolBucketIronEmpty => Voxel::DecoBucketIron,
                    Voxel::ToolBucketWoodEmpty => Voxel::DecoBucketWood,
                    _ => unreachable!(),
                };
                let placed = place_block(&mut world, &mut modifications, place_pos, deco_bucket);
                if !placed.is_empty() {
                    let orient: u8 = if let Ok(cam_tf) = camera_query.single() {
                        let fwd = cam_tf.forward();
                        if fwd.z.abs() >= fwd.x.abs() {
                            if fwd.z < 0.0 { 0 } else { 2 }
                        } else if fwd.x > 0.0 {
                            3
                        } else {
                            1
                        }
                    } else {
                        0
                    };
                    world.set_shape(place_pos, BlockShape::Bucket, orient);
                    modifications.record_shape(place_pos, BlockShape::Bucket, orient);
                    commands.trigger(BlockPlaceEvent {
                        position: place_pos,
                        voxel: deco_bucket,
                    });
                    if *game_mode == GameMode::Survival {
                        if using_offhand {
                            if let Some(ref mut inv) = player_inv {
                                if inv.offhand_count <= 1 {
                                    inv.offhand_slot = None;
                                    inv.offhand_count = 0;
                                } else {
                                    inv.offhand_count -= 1;
                                }
                            }
                        } else if let Some(ref mut hb) = hotbar {
                            hb.consume_active(1);
                            selected.0 = hb.slots[hb.active_slot];
                        }
                    }
                }
                (placed, Vec::new(), true)
            } else if let Some(hit_fluid) = world.get_voxel(target.hit_voxel)
                && hit_fluid.is_fluid()
                && world.get_fluid_level(target.hit_voxel) == 0
                && let Some(filled_bucket) = bucket.bucket_filled_with(hit_fluid)
            {
                world.set_voxel(target.hit_voxel, Voxel::Air);
                world.set_fluid_level(target.hit_voxel, 0);
                modifications.record(target.hit_voxel, Voxel::Air);
                modifications.record_fluid_level(target.hit_voxel, 0);
                commands.trigger(crate::audio::GameplaySfxEvent::BucketFill {
                    position: target.hit_voxel.as_vec3() + Vec3::splat(0.5),
                    viscous: !hit_fluid.is_water(),
                });
                if using_offhand {
                    if let Some(ref mut inv) = player_inv {
                        inv.offhand_slot = Some(filled_bucket);
                        inv.offhand_count = 1;
                    }
                } else if let Some(ref mut hb) = hotbar {
                    let slot = hb.active_slot;
                    hb.slots[slot] = Some(filled_bucket);
                    hb.counts[slot] = 1;
                    selected.0 = Some(filled_bucket);
                }
                (vec![target.hit_voxel], Vec::new(), true)
            } else {
                return;
            }
        } else if let Some((fluid_voxel, empty_bucket)) = bucket.bucket_fluid() {
            let is_crouching = keyboard.pressed(KeyCode::ControlLeft)
                || keyboard.pressed(KeyCode::ControlRight)
                || keyboard.pressed(KeyCode::ShiftLeft)
                || keyboard.pressed(KeyCode::ShiftRight);
            let Some(place_pos) = target.place_voxel else {
                return;
            };
            if is_crouching
                && world.get_voxel(place_pos).is_none_or(Voxel::is_empty)
                && world
                    .get_voxel(place_pos - IVec3::Y)
                    .is_some_and(Voxel::is_solid_opaque)
            {
                let deco_bucket = match empty_bucket {
                    Voxel::ToolBucketCeramicEmpty => Voxel::DecoBucketCeramic,
                    Voxel::ToolBucketWoodEmpty => Voxel::DecoBucketWood,
                    _ => Voxel::DecoBucketIron,
                };
                let facing: u8 = if let Ok(cam_tf) = camera_query.single() {
                    let fwd = cam_tf.forward();
                    if fwd.z.abs() >= fwd.x.abs() {
                        if fwd.z < 0.0 { 0 } else { 2 }
                    } else if fwd.x > 0.0 {
                        3
                    } else {
                        1
                    }
                } else {
                    0
                };
                let fluid_code = Voxel::bucket_fluid_to_code(fluid_voxel);
                let packed_orient = (facing & 3) | (fluid_code << 2);
                let placed = place_block(&mut world, &mut modifications, place_pos, deco_bucket);
                if !placed.is_empty() {
                    world.set_shape(place_pos, BlockShape::Bucket, packed_orient);
                    modifications.record_shape(place_pos, BlockShape::Bucket, packed_orient);
                    commands.trigger(BlockPlaceEvent {
                        position: place_pos,
                        voxel: deco_bucket,
                    });
                    if *game_mode == GameMode::Survival {
                        if using_offhand {
                            if let Some(ref mut inv) = player_inv {
                                inv.offhand_slot = None;
                                inv.offhand_count = 0;
                            }
                        } else if let Some(ref mut hb) = hotbar {
                            hb.consume_active(1);
                            selected.0 = hb.slots[hb.active_slot];
                        }
                    }
                }
                (placed, Vec::new(), true)
            } else {
                // Pour fluid source block at place_pos (replaces air or partial fluid flows)
                let existing = world.get_voxel(place_pos).unwrap_or(Voxel::Air);
                if !existing.is_empty() && !existing.is_fluid() {
                    return;
                }
                let placed = place_block(&mut world, &mut modifications, place_pos, fluid_voxel);
                if !placed.is_empty() {
                    world.set_fluid_level(place_pos, 0);
                    modifications.record_fluid_level(place_pos, 0);
                    commands.trigger(BlockPlaceEvent {
                        position: place_pos,
                        voxel: fluid_voxel,
                    });
                    commands.trigger(crate::audio::GameplaySfxEvent::BucketEmpty {
                        position: place_pos.as_vec3() + Vec3::splat(0.5),
                        viscous: !fluid_voxel.is_water(),
                    });
                    if *game_mode == GameMode::Survival {
                        if using_offhand {
                            if let Some(ref mut inv) = player_inv {
                                inv.offhand_slot = Some(empty_bucket);
                                inv.offhand_count = 1;
                            }
                        } else if let Some(ref mut hb) = hotbar {
                            let slot = hb.active_slot;
                            hb.slots[slot] = Some(empty_bucket);
                            hb.counts[slot] = 1;
                            selected.0 = Some(empty_bucket);
                        }
                    }
                }
                (placed, Vec::new(), true)
            }
        } else {
            return;
        }
    } else if place_action
        && matches!(
            active_place_voxel,
            Some(Voxel::ToolCopperHoe | Voxel::ToolIronHoe)
        )
    {
        if !place_just_pressed {
            return;
        }
        let above_empty = world
            .get_voxel(target.hit_voxel + IVec3::Y)
            .is_none_or(Voxel::is_empty);
        if !above_empty {
            return;
        }
        let tilled = match world.get_voxel(target.hit_voxel) {
            Some(Voxel::PeatDirt) => Some(Voxel::PeatTilled),
            Some(Voxel::SiltDirt) => Some(Voxel::SiltTilled),
            Some(v)
                if matches!(v, Voxel::Grass | Voxel::TundraGrass | Voxel::LoamDirt)
                    || (v.texture_name().is_some_and(|t| t.starts_with("soil_"))
                        && !crate::gameplay::crops::is_tilled_soil(v)
                        && !v.id().contains("sand")
                        && !v.id().contains("gravel")
                        && !v.id().contains("clay")) =>
            {
                Some(Voxel::LoamTilled)
            }
            _ => None,
        };
        if let Some(tilled_voxel) = tilled {
            world.set_voxel(target.hit_voxel, tilled_voxel);
            modifications.record(target.hit_voxel, tilled_voxel);
            commands.trigger(BlockPlaceEvent {
                position: target.hit_voxel,
                voxel: tilled_voxel,
            });
            if *game_mode == GameMode::Survival
                && !using_offhand
                && let Some(ref mut hb) = hotbar
                && let Some(broken) = hb.damage_active_tool(1)
            {
                selected.0 = None;
                commands.trigger(crate::audio::GameplaySfxEvent::ArmorEquip(
                    broken
                        .armor_audio_material()
                        .unwrap_or(crate::world::ArmorAudioMaterial::Iron),
                ));
                if let Some(ref mut ts) = toast_state {
                    let name = loc.as_deref().map_or_else(
                        || broken.label().to_string(),
                        |l| l.t_block(broken).to_string(),
                    );
                    let fmt = loc
                        .as_deref()
                        .map_or("{item} broke!", |l| l.t("hud.item_broke"));
                    ts.show_message(fmt.replace("{item}", &name));
                }
            }
            (vec![target.hit_voxel], Vec::new(), true)
        } else {
            return;
        }
    } else if place_action && active_place_voxel == Some(Voxel::CraftBoneMeal) {
        let bm = crate::gameplay::bone_meal::apply_bone_meal_detailed(
            &mut world,
            &mut modifications,
            terrain_gen.as_deref(),
            target.hit_voxel,
            target.face_normal,
            time.elapsed_secs().to_bits() as u64,
        );
        if bm.edited.is_empty() {
            return;
        }
        let (sfx_style, vfx_style, radius) = match bm.category {
            crate::gameplay::bone_meal::BoneMealEffectCategory::Flora => (
                crate::audio::BoneMealSfxStyle::Flora,
                crate::environment::BoneMealParticleStyle::Flora,
                if bm.edited.len() > 2 { 1.85 } else { 0.72 },
            ),
            crate::gameplay::bone_meal::BoneMealEffectCategory::BigGrowth => (
                crate::audio::BoneMealSfxStyle::BigGrowth,
                crate::environment::BoneMealParticleStyle::BigGrowth,
                1.55,
            ),
            crate::gameplay::bone_meal::BoneMealEffectCategory::Aquatic => (
                crate::audio::BoneMealSfxStyle::Aquatic,
                crate::environment::BoneMealParticleStyle::Aquatic,
                if bm.edited.len() > 2 { 1.85 } else { 0.78 },
            ),
        };
        commands.trigger(crate::audio::GameplaySfxEvent::BoneMeal {
            position: bm.center,
            style: sfx_style,
        });
        if let Some(ref mut bursts) = particle_bursts {
            bursts.push_bone_meal(bm.center, radius, vfx_style);
        }
        if *game_mode == GameMode::Survival {
            if using_offhand {
                if let Some(ref mut inv) = player_inv {
                    if inv.offhand_count <= 1 {
                        inv.offhand_slot = None;
                        inv.offhand_count = 0;
                    } else {
                        inv.offhand_count -= 1;
                    }
                }
            } else if let Some(ref mut hb) = hotbar {
                hb.consume_active(1);
                selected.0 = hb.slots[hb.active_slot];
            }
        }
        (bm.edited, Vec::new(), true)
    } else if place_action {
        let Some(raw_place_voxel_type) = active_place_voxel else {
            return;
        };
        let place_voxel_type = match raw_place_voxel_type {
            Voxel::DropAquaAlgaeKelp => Voxel::AlgaeKelp,
            Voxel::DropAquaAlgaeBullwhip => Voxel::AlgaeBullwhip,
            Voxel::DropAquaAlgaeDelesseria => Voxel::AlgaeDelesseria,
            Voxel::DropAquaAlgaeSargassum => Voxel::AlgaeSargassum,
            Voxel::DropMossClump => Voxel::VegeMossClump,
            Voxel::DropArcticMossClump => Voxel::VegeArcticMossClump,
            other => other,
        };

        let Some(place_position) = target.place_voxel else {
            return;
        };

        let (hit_shape, hit_orientation) = world.get_shape(target.hit_voxel);
        let existing_voxel = world.get_voxel(target.hit_voxel);
        let existing_extra = world.get_extra_slab(target.hit_voxel);

        let is_stacking_leaf_litter = place_voxel_type == Voxel::VegeLeafLitter
            && existing_voxel == Some(Voxel::VegeLeafLitter);
        let is_stacking_dwarf_lily = place_voxel_type == Voxel::AquaDwarfLilyPad
            && existing_voxel == Some(Voxel::AquaDwarfLilyPad);
        let is_stacking_conferva =
            place_voxel_type == Voxel::AquaConferva && existing_voxel == Some(Voxel::AquaConferva);
        let is_stacking_clover =
            place_voxel_type == Voxel::VegeClover && existing_voxel == Some(Voxel::VegeClover);
        let is_stacking_floor_flower_bed = place_voxel_type.is_floor_flower_bed_const()
            && existing_voxel == Some(place_voxel_type);
        let is_stacking_wall_flower_bed =
            place_voxel_type.is_wall_flower_bed_const() && existing_voxel == Some(place_voxel_type);
        let is_stacking_shells = place_voxel_type == Voxel::AquaSeaShells
            && existing_voxel == Some(Voxel::AquaSeaShells);
        let is_stacking_dead_algae = place_voxel_type == Voxel::AquaDeadAlgae
            && existing_voxel == Some(Voxel::AquaDeadAlgae);
        let is_stacking_pebble =
            place_voxel_type.is_pebble() && existing_voxel == Some(place_voxel_type);
        let is_stacking_sea_pickle = place_voxel_type == Voxel::AquaSeaPickle
            && existing_voxel == Some(Voxel::AquaSeaPickle);
        let is_stacking_candle = place_voxel_type == Voxel::Candle
            && matches!(existing_voxel, Some(Voxel::Candle | Voxel::CandleLit));
        let is_stacking_barnacles = place_voxel_type == Voxel::AquaBarnacles
            && existing_voxel == Some(Voxel::AquaBarnacles);
        let is_stacking_sea_urchin = place_voxel_type == Voxel::AquaSeaUrchin
            && existing_voxel == Some(Voxel::AquaSeaUrchin);
        let is_upgrading_shelf = place_voxel_type.is_shelf_const()
            && existing_voxel == Some(place_voxel_type)
            && (hit_orientation & 0x04) == 0;
        let is_tufting_sheet = matches!(
            place_voxel_type,
            Voxel::AquaAlgae | Voxel::VegeMossClump | Voxel::VegeArcticMossClump
        ) && existing_voxel == Some(place_voxel_type)
            && hit_shape == BlockShape::ConnectedSheet
            && (hit_orientation & 0x20) != 0
            && (hit_orientation & 0x40) == 0;

        if !is_stacking_dwarf_lily
            && !is_stacking_conferva
            && matches!(
                place_voxel_type,
                Voxel::LilyPad
                    | Voxel::Duckweed
                    | Voxel::VictoriaAmazonica
                    | Voxel::WaterLiliesPink
                    | Voxel::WaterLiliesWhite
                    | Voxel::WaterLiliesYellow
                    | Voxel::AquaConferva
                    | Voxel::AquaDwarfLilyPad
            )
        {
            // Floating aquatic pads can ONLY be placed on water surface (+Y face of a water voxel)
            let is_on_water =
                target.face_normal == IVec3::Y && existing_voxel.is_some_and(Voxel::is_water);
            if !is_on_water {
                return;
            }
        }

        if !is_stacking_leaf_litter
            && !is_stacking_dwarf_lily
            && !is_stacking_conferva
            && !is_stacking_clover
            && !is_stacking_floor_flower_bed
            && !is_stacking_wall_flower_bed
            && !is_stacking_shells
            && !is_stacking_dead_algae
            && !is_stacking_pebble
            && !is_stacking_sea_pickle
            && !is_stacking_candle
            && !is_stacking_barnacles
            && !is_stacking_sea_urchin
            && !is_upgrading_shelf
            && !is_tufting_sheet
            && !place_voxel_type.is_hanging_flora()
            && place_voxel_type != Voxel::VegeRootlet
            && !place_voxel_type.is_inventory_only_item()
        {
            let ground_voxel = world
                .get_voxel(place_position - IVec3::Y)
                .unwrap_or(Voxel::Air);
            if !place_voxel_type.can_be_placed_on_ground(ground_voxel) {
                return;
            }
        }

        let player_aabb = player_query.single().ok().map(|(tf, motion)| {
            let race_h = selected_race
                .as_ref()
                .map_or(crate::player::CharacterRace::Human, |r| r.0)
                .proportions()
                .root_scale
                .y;
            let half_w = crate::player::PLAYER_WIDTH * 0.5;
            let h = motion.stance_height_for_scale(race_h);
            let p = tf.translation;
            (
                Vec3::new(p.x - half_w, p.y, p.z - half_w),
                Vec3::new(p.x + half_w, p.y + h, p.z + half_w),
            )
        });

        let is_in_place_stack = is_stacking_leaf_litter
            || is_stacking_dwarf_lily
            || is_stacking_conferva
            || is_stacking_clover
            || is_stacking_floor_flower_bed
            || is_stacking_wall_flower_bed
            || is_stacking_shells
            || is_stacking_dead_algae
            || is_stacking_pebble
            || is_stacking_sea_pickle
            || is_stacking_candle
            || is_stacking_barnacles
            || is_stacking_sea_urchin
            || is_upgrading_shelf
            || is_tufting_sheet;

        if !is_in_place_stack
            && place_voxel_type.is_collidable()
            && let Some((p_min, p_max)) = player_aabb
        {
            let face_orient = match target.face_normal {
                IVec3::Y => 0u8,
                IVec3::NEG_Y => 1,
                IVec3::Z => 2,
                IVec3::NEG_Z => 3,
                IVec3::X => 4,
                IVec3::NEG_X => 5,
                _ => 0,
            };
            let is_slab_merge = (target.face_normal == IVec3::Y
                && hit_shape == BlockShape::Slab
                && hit_orientation == 0
                && existing_extra.is_none())
                || (target.face_normal == -IVec3::Y
                    && hit_shape == BlockShape::Slab
                    && hit_orientation == 1
                    && existing_extra.is_none());
            if !is_slab_merge {
                let (cand_shape, cand_orient) = if place_voxel_type.is_crystal_cluster() {
                    (BlockShape::CrossBillboard, face_orient)
                } else if place_voxel_type.is_ore_cluster() {
                    (
                        BlockShape::OreCluster,
                        face_orient
                            | (crate::meshing::shapes::ore_cluster_category(place_voxel_type)
                                << 3),
                    )
                } else {
                    (place_voxel_type.default_shape(), 0)
                };
                if voxel_box_overlaps_player(place_position, cand_shape, cand_orient, p_min, p_max)
                    || (place_voxel_type.is_double_tall_bottom()
                        && voxel_box_overlaps_player(
                            place_position + IVec3::Y,
                            cand_shape,
                            cand_orient,
                            p_min,
                            p_max,
                        ))
                {
                    return;
                }
            }
        }

        let edited = if is_stacking_leaf_litter
            || is_stacking_dwarf_lily
            || is_stacking_conferva
            || is_stacking_clover
            || is_stacking_floor_flower_bed
            || is_stacking_shells
            || is_stacking_dead_algae
            || is_stacking_pebble
            || is_stacking_sea_pickle
            || is_stacking_candle
        {
            let facing = hit_orientation & 0x03;
            let seg_idx = (hit_orientation >> 2) & 0x03;
            if seg_idx < 3 {
                let mut new_orient = facing | ((seg_idx + 1) << 2);
                if is_stacking_clover {
                    let existing_flower = hit_orientation & 0x10;
                    let hash = (target.hit_voxel.x.wrapping_mul(73856093)
                        ^ target.hit_voxel.z.wrapping_mul(19349663)
                        ^ ((seg_idx as i32 + 1) * 83492791))
                        .unsigned_abs();
                    let bloom = if seg_idx + 1 == 3 && hash.is_multiple_of(5) {
                        0x10
                    } else {
                        0
                    };
                    new_orient |= existing_flower | bloom;
                }
                let stack_shape = if is_stacking_pebble {
                    BlockShape::Pebble
                } else if is_stacking_sea_pickle {
                    BlockShape::SeaPickle
                } else if is_stacking_candle {
                    BlockShape::Candle
                } else if is_stacking_clover {
                    BlockShape::Clover
                } else if is_stacking_floor_flower_bed {
                    BlockShape::FlowerBed
                } else {
                    BlockShape::FlatPad
                };
                world.set_shape(target.hit_voxel, stack_shape, new_orient);
                modifications.record_shape(target.hit_voxel, stack_shape, new_orient);
                if let Some(ev_v) = existing_voxel
                    && matches!(ev_v, Voxel::CandleLit | Voxel::AquaSeaPickle)
                {
                    commands.trigger(BlockPlaceEvent {
                        position: target.hit_voxel,
                        voxel: ev_v,
                    });
                }
                vec![target.hit_voxel]
            } else {
                Vec::new()
            }
        } else if is_stacking_barnacles || is_stacking_sea_urchin || is_stacking_wall_flower_bed {
            let face_bits = hit_orientation & 0x07;
            let turn_bits = hit_orientation & 0x60;
            let count_idx = (hit_orientation >> 3) & 0x03;
            if count_idx < 3 {
                let flag = if is_stacking_wall_flower_bed { 0x80 } else { 0 };
                let new_orient = flag | face_bits | ((count_idx + 1) << 3) | turn_bits;
                let stack_shape = if is_stacking_barnacles {
                    BlockShape::Barnacles
                } else if is_stacking_sea_urchin {
                    BlockShape::SeaUrchin
                } else {
                    BlockShape::FlowerBed
                };
                world.set_shape(target.hit_voxel, stack_shape, new_orient);
                modifications.record_shape(target.hit_voxel, stack_shape, new_orient);
                vec![target.hit_voxel]
            } else {
                Vec::new()
            }
        } else if is_upgrading_shelf {
            let new_orient = hit_orientation | 0x04;
            world.set_shape(target.hit_voxel, BlockShape::Shelf, new_orient);
            modifications.record_shape(target.hit_voxel, BlockShape::Shelf, new_orient);
            vec![target.hit_voxel]
        } else if is_tufting_sheet {
            let new_orient = hit_orientation | 0x40;
            world.set_shape(target.hit_voxel, BlockShape::ConnectedSheet, new_orient);
            modifications.record_shape(target.hit_voxel, BlockShape::ConnectedSheet, new_orient);
            vec![target.hit_voxel]
        } else if place_voxel_type.is_connected_sheet_const()
            && place_voxel_type != Voxel::AquaPondweedMat
        {
            let face_bit: u8 = if target.face_normal == IVec3::Z {
                0x01 // attached to North (-Z) face
            } else if target.face_normal == IVec3::NEG_X {
                0x02 // attached to East (+X) face
            } else if target.face_normal == IVec3::NEG_Z {
                0x04 // attached to South (+Z) face
            } else if target.face_normal == IVec3::X {
                0x08 // attached to West (-X) face
            } else if target.face_normal == IVec3::NEG_Y {
                0x10 // attached to Up (+Y / ceiling) face
            } else {
                0x20 // attached to Down (-Y / floor) face
            };
            // Ivy cannot attach to ceilings
            if place_voxel_type == Voxel::VegeIvy && face_bit == 0x10 {
                return;
            }
            let support_pos = place_position - target.face_normal;
            if !world
                .get_voxel(support_pos)
                .is_some_and(Voxel::is_solid_opaque)
            {
                return;
            }
            let ivy_auto_flower = place_voxel_type == Voxel::VegeIvy
                && ((place_position.x.wrapping_mul(73_856_093)
                    ^ place_position.y.wrapping_mul(19_349_663)
                    ^ place_position.z.wrapping_mul(83_492_791))
                .unsigned_abs()
                    % 3
                    == 0);
            let cur_at_place = world.get_voxel(place_position);
            if cur_at_place == Some(place_voxel_type) {
                let (cs, co) = world.get_shape(place_position);
                if cs == BlockShape::ConnectedSheet && (co & face_bit) != 0 {
                    if matches!(
                        place_voxel_type,
                        Voxel::AquaAlgae | Voxel::VegeMossClump | Voxel::VegeArcticMossClump
                    ) && face_bit == 0x20
                        && (co & 0x40) == 0
                    {
                        let next_o = co | 0x40;
                        world.set_shape(place_position, BlockShape::ConnectedSheet, next_o);
                        modifications.record_shape(
                            place_position,
                            BlockShape::ConnectedSheet,
                            next_o,
                        );
                        vec![place_position]
                    } else {
                        return;
                    }
                } else {
                    let next_o = (co & 0x7F) | face_bit | if ivy_auto_flower { 0x40 } else { 0 };
                    world.set_shape(place_position, BlockShape::ConnectedSheet, next_o);
                    modifications.record_shape(place_position, BlockShape::ConnectedSheet, next_o);
                    vec![place_position]
                }
            } else {
                let can_replace = if place_voxel_type == Voxel::AquaAlgae {
                    cur_at_place.is_none_or(|v| v.is_empty() || v.is_water())
                } else {
                    cur_at_place.is_none_or(Voxel::is_empty)
                };
                if !can_replace {
                    return;
                }
                let placed = place_block(
                    &mut world,
                    &mut modifications,
                    place_position,
                    place_voxel_type,
                );
                if !placed.is_empty() {
                    let init_o = face_bit | if ivy_auto_flower { 0x40 } else { 0 };
                    world.set_shape(place_position, BlockShape::ConnectedSheet, init_o);
                    modifications.record_shape(place_position, BlockShape::ConnectedSheet, init_o);
                }
                placed
            }
        } else if place_voxel_type == Voxel::AquaPondweed
            && target.face_normal == IVec3::Y
            && existing_voxel.is_some_and(Voxel::is_water)
            && !keyboard.pressed(KeyCode::ControlLeft)
            && !keyboard.pressed(KeyCode::ControlRight)
            && !keyboard.pressed(KeyCode::ShiftLeft)
            && !keyboard.pressed(KeyCode::ShiftRight)
            && !camera_query.single().ok().is_some_and(|tf| {
                let cp = IVec3::new(
                    tf.translation.x.floor() as i32,
                    tf.translation.y.floor() as i32,
                    tf.translation.z.floor() as i32,
                );
                world.get_voxel(cp).is_some_and(Voxel::is_water)
            })
        {
            // Place floating Pondweed Mat on water surface
            if !world.get_voxel(place_position).is_none_or(Voxel::is_empty) {
                return;
            }
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                Voxel::AquaPondweedMat,
            );
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::ConnectedSheet, 0x20);
                modifications.record_shape(place_position, BlockShape::ConnectedSheet, 0x20);
            }
            placed
        } else if place_voxel_type == Voxel::VegeLeafLitter
            || place_voxel_type == Voxel::AquaSeaShells
            || place_voxel_type == Voxel::AquaDeadAlgae
            || place_voxel_type == Voxel::AquaDwarfLilyPad
            || place_voxel_type == Voxel::AquaConferva
            || place_voxel_type == Voxel::VegeClover
            || place_voxel_type.is_floor_flower_bed_const()
        {
            let ground_voxel = world
                .get_voxel(place_position - IVec3::Y)
                .unwrap_or(Voxel::Air);
            let supported = match place_voxel_type {
                Voxel::AquaDwarfLilyPad | Voxel::AquaConferva => ground_voxel.is_water(),
                Voxel::VegeLeafLitter => ground_voxel.is_solid_opaque() || ground_voxel.is_water(),
                v if v.is_floor_flower_bed_const() => ground_voxel.is_fertile_soil(),
                _ => ground_voxel.is_solid_opaque(),
            };
            if !supported {
                return;
            }
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                place_voxel_type,
            );
            if !placed.is_empty() {
                let mut facing: u8 = if let Ok(cam_tf) = camera_query.single() {
                    let fwd = cam_tf.forward();
                    if fwd.z.abs() >= fwd.x.abs() {
                        if fwd.z < 0.0 { 0 } else { 2 }
                    } else if fwd.x > 0.0 {
                        1
                    } else {
                        3
                    }
                } else {
                    0
                };
                if place_voxel_type == Voxel::VegeClover {
                    let hash = (place_position.x.wrapping_mul(73856093)
                        ^ place_position.z.wrapping_mul(19349663))
                    .unsigned_abs();
                    if hash.is_multiple_of(5) {
                        facing |= 0x10;
                    }
                    world.set_shape(place_position, BlockShape::Clover, facing);
                    modifications.record_shape(place_position, BlockShape::Clover, facing);
                } else if place_voxel_type.is_floor_flower_bed_const() {
                    world.set_shape(place_position, BlockShape::FlowerBed, facing);
                    modifications.record_shape(place_position, BlockShape::FlowerBed, facing);
                } else {
                    world.set_shape(place_position, BlockShape::FlatPad, facing);
                    modifications.record_shape(place_position, BlockShape::FlatPad, facing);
                }
            }
            placed
        } else if place_voxel_type.is_shelf_const() {
            if target.face_normal.y != 0 || !existing_voxel.is_some_and(Voxel::is_solid_opaque) {
                return;
            }
            let facing = match target.face_normal {
                IVec3::Z => 0u8,     // Attached to North wall (-Z)
                IVec3::NEG_X => 1u8, // Attached to East wall (+X)
                IVec3::NEG_Z => 2u8, // Attached to South wall (+Z)
                IVec3::X => 3u8,     // Attached to West wall (-X)
                _ => return,
            };
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                place_voxel_type,
            );
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::Shelf, facing);
                modifications.record_shape(place_position, BlockShape::Shelf, facing);
            }
            placed
        } else if matches!(
            place_voxel_type,
            Voxel::AquaBarnacles | Voxel::AquaSeaUrchin
        ) || place_voxel_type.is_wall_flower_bed_const()
        {
            if (place_voxel_type.is_wall_flower_bed_const() && target.face_normal.y != 0)
                || !existing_voxel.is_some_and(Voxel::is_solid_opaque)
            {
                return;
            }
            let face_bits = match target.face_normal {
                IVec3::Y => 0u8,
                IVec3::NEG_Y => 1u8,
                IVec3::Z => 2u8,
                IVec3::NEG_Z => 3u8,
                IVec3::X => 4u8,
                IVec3::NEG_X => 5u8,
                _ => return,
            };
            let spin = ((place_position.x.wrapping_mul(31) ^ place_position.z.wrapping_mul(17)) & 3)
                .unsigned_abs() as u8;
            let orient = if place_voxel_type.is_wall_flower_bed_const() {
                0x80 | face_bits | (spin << 5)
            } else {
                face_bits | (spin << 5)
            };
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                place_voxel_type,
            );
            if !placed.is_empty() {
                let s = place_voxel_type.default_shape();
                world.set_shape(place_position, s, orient);
                modifications.record_shape(place_position, s, orient);
            }
            placed
        } else if matches!(place_voxel_type, Voxel::AquaSeaPickle | Voxel::Candle)
            || place_voxel_type.is_fan_worm_const()
        {
            let ground_voxel = world
                .get_voxel(place_position - IVec3::Y)
                .unwrap_or(Voxel::Air);
            if !ground_voxel.is_solid_opaque() {
                return;
            }
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                place_voxel_type,
            );
            if !placed.is_empty() {
                let rot: u8 = if let Ok(cam_tf) = camera_query.single() {
                    let fwd = cam_tf.forward();
                    if fwd.z.abs() >= fwd.x.abs() {
                        if fwd.z < 0.0 { 0 } else { 2 }
                    } else if fwd.x > 0.0 {
                        1
                    } else {
                        3
                    }
                } else {
                    0
                };
                let s = place_voxel_type.default_shape();
                world.set_shape(place_position, s, rot);
                modifications.record_shape(place_position, s, rot);
            }
            placed
        } else if place_voxel_type.is_spire_const() {
            let ground_voxel = world
                .get_voxel(place_position - IVec3::Y)
                .unwrap_or(Voxel::Air);
            if !ground_voxel.is_solid_opaque() && ground_voxel != place_voxel_type {
                return;
            }
            // Spires have a max height of 2 (bottom body + top tip).
            if ground_voxel == place_voxel_type
                && world.get_voxel(place_position - IVec3::Y * 2) == Some(place_voxel_type)
            {
                return;
            }
            let mut placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                place_voxel_type,
            );
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::Spire, 0);
                modifications.record_shape(place_position, BlockShape::Spire, 0);
                if ground_voxel == place_voxel_type {
                    placed.push(place_position - IVec3::Y);
                }
            }
            placed
        } else if place_voxel_type.is_palm_skirt_const() {
            let above_pos = place_position + IVec3::Y;
            let above_v = world.get_voxel(above_pos);
            let facing_opt = if target.face_normal.y == 0
                && existing_voxel.is_some_and(Voxel::is_solid_opaque)
            {
                Some(match target.face_normal {
                    IVec3::Z => 0u8,
                    IVec3::NEG_X => 1u8,
                    IVec3::NEG_Z => 2u8,
                    IVec3::X => 3u8,
                    _ => return,
                })
            } else if above_v.is_some_and(Voxel::is_palm_skirt_const) {
                Some(world.get_shape(above_pos).1 & 3)
            } else {
                None
            };
            let Some(facing) = facing_opt else {
                return;
            };
            let mut placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                Voxel::PalmSkirtTip,
            );
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::PalmSkirt, facing);
                modifications.record_shape(place_position, BlockShape::PalmSkirt, facing);
                if above_v == Some(Voxel::PalmSkirtTip) {
                    world.set_voxel(above_pos, Voxel::PalmSkirtBody);
                    modifications.record(above_pos, Voxel::PalmSkirtBody);
                    placed.push(above_pos);
                }
            }
            placed
        } else if let Some(crop_voxel) = crate::gameplay::crops::seed_to_crop(place_voxel_type) {
            let can_plant = target.face_normal == IVec3::Y
                && existing_voxel.is_some_and(crate::gameplay::crops::is_tilled_soil);
            if !can_plant {
                return;
            }
            let placed = place_block(&mut world, &mut modifications, place_position, crop_voxel);
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::CrossBillboard, 0);
                modifications.record_shape(place_position, BlockShape::CrossBillboard, 0);
            }
            placed
        } else if place_voxel_type == Voxel::CraftCocoaBeans {
            // Plant Cocoa Pod laterally on MahoganyLog (or any jungle log)
            let is_side = target.face_normal.y == 0;
            if !is_side || existing_voxel != Some(Voxel::MahoganyLog) {
                return;
            }
            // Orientation encodes which face of the pod cell touches the trunk:
            // 0 = North (-Z), 1 = East (+X), 2 = South (+Z), 3 = West (-X)
            let orient = match target.face_normal {
                IVec3::Z => 0,     // clicked +Z face of trunk -> trunk is at -Z of pod
                IVec3::NEG_X => 1, // clicked -X face of trunk -> trunk is at +X of pod
                IVec3::NEG_Z => 2, // clicked -Z face of trunk -> trunk is at +Z of pod
                IVec3::X => 3,     // clicked +X face of trunk -> trunk is at -X of pod
                _ => return,
            };
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                Voxel::CropCocoaStage0,
            );
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::CocoaPod, orient);
                modifications.record_shape(place_position, BlockShape::CocoaPod, orient);
            }
            placed
        } else if matches!(
            place_voxel_type,
            Voxel::FoodApple | Voxel::FoodLemon | Voxel::FoodOrange | Voxel::FoodPear
        ) {
            let is_under = target.face_normal == IVec3::NEG_Y;
            if !is_under || !existing_voxel.is_some_and(|v| v.is_leaves() || v.is_solid_opaque()) {
                return;
            }
            let crop_v = match place_voxel_type {
                Voxel::FoodApple => Voxel::CropHangingAppleStage1,
                Voxel::FoodLemon => Voxel::CropHangingLemonStage1,
                Voxel::FoodOrange => Voxel::CropHangingOrangeStage1,
                _ => Voxel::CropHangingPearStage1,
            };
            let placed = place_block(&mut world, &mut modifications, place_position, crop_v);
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::HangingFruit, 0);
                modifications.record_shape(place_position, BlockShape::HangingFruit, 0);
            }
            placed
        } else if place_voxel_type == Voxel::DropCoconut {
            // Plant Hanging Coconut underneath PalmLeaves or PalmLog
            let is_under = target.face_normal == IVec3::NEG_Y;
            if !is_under || !matches!(existing_voxel, Some(Voxel::PalmLeaves | Voxel::PalmLog)) {
                return;
            }
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                Voxel::CropCoconutStage1,
            );
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::HangingFruit, 0);
                modifications.record_shape(place_position, BlockShape::HangingFruit, 0);
            }
            placed
        } else if place_voxel_type.is_inventory_only_item() {
            // Inventory-only items (sticks, slices, sugar, sugar cane item, etc.)
            // cannot be placed directly as world blocks.
            return;
        } else if existing_voxel.is_some_and(Voxel::is_torch) {
            // Cannot stack or place anything against or on top of a torch
            Vec::new()
        } else if target.face_normal == IVec3::Y
            && hit_shape == BlockShape::Slab
            && hit_orientation == 0
            && existing_extra.is_none()
        {
            // Clicking on top of a bottom slab that has no upper slab yet
            let (cand_shape, cand_orient) = if Some(place_voxel_type) == existing_voxel {
                (BlockShape::Full, 0)
            } else {
                (BlockShape::Slab, 1)
            };
            if let Some((p_min, p_max)) = player_aabb
                && voxel_box_overlaps_player(
                    target.hit_voxel,
                    cand_shape,
                    cand_orient,
                    p_min,
                    p_max,
                )
            {
                return;
            }
            if Some(place_voxel_type) == existing_voxel {
                // Same material: completes the bottom slab into a full block of this material
                world.set_shape(target.hit_voxel, BlockShape::Full, 0);
                modifications.record_shape(target.hit_voxel, BlockShape::Full, 0);
            } else {
                // Different material: place new material as a top slab within the exact same block space!
                world.set_extra_slab(target.hit_voxel, Some((place_voxel_type, 1)));
                modifications.record_extra_slab(target.hit_voxel, Some((place_voxel_type, 1)));
            }
            vec![target.hit_voxel]
        } else if target.face_normal == -IVec3::Y
            && hit_shape == BlockShape::Slab
            && hit_orientation == 1
            && existing_extra.is_none()
        {
            // Clicking underneath a ceiling slab that has no bottom slab yet
            let (cand_shape, cand_orient) = if Some(place_voxel_type) == existing_voxel {
                (BlockShape::Full, 0)
            } else {
                (BlockShape::Slab, 0)
            };
            if let Some((p_min, p_max)) = player_aabb
                && voxel_box_overlaps_player(
                    target.hit_voxel,
                    cand_shape,
                    cand_orient,
                    p_min,
                    p_max,
                )
            {
                return;
            }
            if Some(place_voxel_type) == existing_voxel {
                world.set_shape(target.hit_voxel, BlockShape::Full, 0);
                modifications.record_shape(target.hit_voxel, BlockShape::Full, 0);
            } else {
                world.set_extra_slab(target.hit_voxel, Some((place_voxel_type, 0)));
                modifications.record_extra_slab(target.hit_voxel, Some((place_voxel_type, 0)));
            }
            vec![target.hit_voxel]
        } else if place_voxel_type.is_torch() {
            // Torch placement: check orientation and support
            let supporting_solid =
                existing_voxel.is_some_and(|v| !v.is_empty() && !v.is_fluid() && !v.is_torch());
            if !supporting_solid {
                Vec::new()
            } else if target.face_normal == -IVec3::Y {
                // Cannot place torch on ceiling
                Vec::new()
            } else {
                let torch_orient = match target.face_normal {
                    IVec3::Y => 0,     // Floor standing
                    IVec3::Z => 1,     // Wall North (-Z)
                    IVec3::NEG_Z => 2, // Wall South (+Z)
                    IVec3::X => 3,     // Wall West (-X)
                    IVec3::NEG_X => 4, // Wall East (+X)
                    _ => 0,
                };
                let placed = place_block(
                    &mut world,
                    &mut modifications,
                    place_position,
                    place_voxel_type,
                );
                if !placed.is_empty() {
                    world.set_shape(place_position, BlockShape::Torch, torch_orient);
                    modifications.record_shape(place_position, BlockShape::Torch, torch_orient);
                }
                placed
            }
        } else if let Some((tip_v, body_v)) = match place_voxel_type {
            Voxel::VegeHangingCaveVinesTip | Voxel::VegeHangingCaveVinesBody => Some((
                Voxel::VegeHangingCaveVinesTip,
                Voxel::VegeHangingCaveVinesBody,
            )),
            Voxel::VegeMossHangingTip | Voxel::VegeMossHangingBody => {
                Some((Voxel::VegeMossHangingTip, Voxel::VegeMossHangingBody))
            }
            Voxel::VegeArcticMossHangingTip | Voxel::VegeArcticMossHangingBody => Some((
                Voxel::VegeArcticMossHangingTip,
                Voxel::VegeArcticMossHangingBody,
            )),
            Voxel::VegeHangingRootsTip | Voxel::VegeHangingRootsBody => {
                Some((Voxel::VegeHangingRootsTip, Voxel::VegeHangingRootsBody))
            }
            Voxel::CobwebHanging | Voxel::CobwebHangingBody => {
                Some((Voxel::CobwebHanging, Voxel::CobwebHangingBody))
            }
            Voxel::VegeHangingVinesTip | Voxel::VegeHangingVinesBody => {
                Some((Voxel::VegeHangingVinesTip, Voxel::VegeHangingVinesBody))
            }
            Voxel::WillowStrandsTip | Voxel::WillowStrandsBody => {
                Some((Voxel::WillowStrandsTip, Voxel::WillowStrandsBody))
            }
            _ => None,
        } {
            if target.face_normal == IVec3::Y {
                return; // cannot place hanging flora on floor
            }
            let above_v = world.get_voxel(place_position + IVec3::Y);
            let has_support = above_v.is_some_and(|v| {
                v.is_solid_opaque()
                    || v == tip_v
                    || v == body_v
                    || (tip_v == Voxel::WillowStrandsTip && v.is_leaves())
            });
            if !has_support {
                return;
            }
            let mut placed = place_block(&mut world, &mut modifications, place_position, tip_v);
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::CrossBillboard, 0);
                modifications.record_shape(place_position, BlockShape::CrossBillboard, 0);
                if above_v == Some(tip_v) {
                    let above_pos = place_position + IVec3::Y;
                    world.set_voxel(above_pos, body_v);
                    modifications.record(above_pos, body_v);
                    placed.push(above_pos);
                }
            }
            placed
        } else if let Some((tip_voxel, plant_voxel)) = match place_voxel_type {
            Voxel::AlgaeKelp | Voxel::AlgaeKelpPlant => {
                Some((Voxel::AlgaeKelp, Voxel::AlgaeKelpPlant))
            }
            Voxel::AlgaeBullwhip | Voxel::AlgaeBullwhipPlant => {
                Some((Voxel::AlgaeBullwhip, Voxel::AlgaeBullwhipPlant))
            }
            Voxel::AlgaeDelesseria | Voxel::AlgaeDelesseriaPlant => {
                Some((Voxel::AlgaeDelesseria, Voxel::AlgaeDelesseriaPlant))
            }
            Voxel::AlgaeSargassum | Voxel::AlgaeSargassumPlant => {
                Some((Voxel::AlgaeSargassum, Voxel::AlgaeSargassumPlant))
            }
            Voxel::AquaPondweed | Voxel::AquaPondweedPlant => {
                Some((Voxel::AquaPondweed, Voxel::AquaPondweedPlant))
            }
            _ => None,
        } {
            let in_water = world.get_voxel(place_position).is_some_and(Voxel::is_water);
            let below_v = world.get_voxel(place_position - IVec3::Y);
            let has_support =
                below_v.is_some_and(|v| v.is_solid_opaque() || v == tip_voxel || v == plant_voxel);
            if !in_water || !has_support {
                return;
            }
            let mut placed = place_block(&mut world, &mut modifications, place_position, tip_voxel);
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::CrossBillboard, 0);
                modifications.record_shape(place_position, BlockShape::CrossBillboard, 0);
                if let Some(bv) = below_v
                    && bv == tip_voxel
                {
                    let below_pos = place_position - IVec3::Y;
                    world.set_voxel(below_pos, plant_voxel);
                    modifications.record(below_pos, plant_voxel);
                    placed.push(below_pos);
                }
                if tip_voxel == Voxel::AquaPondweed
                    && world.get_voxel(place_position + IVec3::Y) == Some(Voxel::Air)
                {
                    let mat_pos = place_position + IVec3::Y;
                    world.set_voxel(place_position, Voxel::AquaPondweedPlant);
                    modifications.record(place_position, Voxel::AquaPondweedPlant);
                    world.set_voxel(mat_pos, Voxel::AquaPondweedMat);
                    modifications.record(mat_pos, Voxel::AquaPondweedMat);
                    world.set_shape(mat_pos, BlockShape::ConnectedSheet, 0x20);
                    modifications.record_shape(mat_pos, BlockShape::ConnectedSheet, 0x20);
                    placed.push(mat_pos);
                }
            }
            placed
        } else if matches!(
            place_voxel_type,
            Voxel::WildSugarCaneTip | Voxel::WildSugarCaneBody
        ) {
            let below_pos = place_position - IVec3::Y;
            let below_v = world.get_voxel(below_pos);
            let is_cane =
                |v: Voxel| matches!(v, Voxel::WildSugarCaneTip | Voxel::WildSugarCaneBody);
            let has_support =
                below_v.is_some_and(|v| is_cane(v) || v.is_fertile_soil() || v.is_sandy_soil());
            if !has_support {
                return;
            }
            let mut existing_height = 0u8;
            let mut check = below_pos;
            while let Some(v) = world.get_voxel(check)
                && is_cane(v)
            {
                existing_height += 1;
                if existing_height >= 5 {
                    return; // Max stack height is 5 blocks
                }
                check -= IVec3::Y;
            }
            let mut placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                Voxel::WildSugarCaneTip,
            );
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::CrossBillboard, 0);
                modifications.record_shape(place_position, BlockShape::CrossBillboard, 0);
                if below_v == Some(Voxel::WildSugarCaneTip) {
                    world.set_voxel(below_pos, Voxel::WildSugarCaneBody);
                    modifications.record(below_pos, Voxel::WildSugarCaneBody);
                    placed.push(below_pos);
                }
            }
            placed
        } else if place_voxel_type.is_crystal_cluster() || place_voxel_type.is_ore_cluster() {
            // Crystal and ore clusters can be placed on floor (+Y), ceiling (-Y), or horizontally on all 4 walls (±Z, ±X)
            let supporting_solid = existing_voxel.is_some_and(|v| {
                v.is_solid_opaque()
                    || (v.is_collidable()
                        && !v.is_crystal_cluster()
                        && !v.is_ore_cluster()
                        && !v.is_coral_fan()
                        && !v.is_torch())
            });
            if !supporting_solid {
                Vec::new()
            } else {
                let orient = match target.face_normal {
                    IVec3::Y => 0,     // Floor (standing, growing +Y)
                    IVec3::NEG_Y => 1, // Ceiling (hanging, growing -Y)
                    IVec3::Z => 2,     // North wall (-Z support, growing +Z)
                    IVec3::NEG_Z => 3, // South wall (+Z support, growing -Z)
                    IVec3::X => 4,     // West wall (-X support, growing +X)
                    IVec3::NEG_X => 5, // East wall (+X support, growing -X)
                    _ => 0,
                };
                let (target_shape, final_orient) = if place_voxel_type.is_ore_cluster() {
                    let cat = crate::meshing::shapes::ore_cluster_category(place_voxel_type);
                    (BlockShape::OreCluster, orient | (cat << 3))
                } else {
                    (BlockShape::CrossBillboard, orient)
                };
                let placed = place_block(
                    &mut world,
                    &mut modifications,
                    place_position,
                    place_voxel_type,
                );
                if !placed.is_empty() {
                    world.set_shape(place_position, target_shape, final_orient);
                    modifications.record_shape(place_position, target_shape, final_orient);
                }
                placed
            }
        } else if place_voxel_type.default_shape() == BlockShape::WallDecal {
            if target.face_normal.y != 0 || !existing_voxel.is_some_and(Voxel::is_solid_opaque) {
                return;
            }
            let orient = match target.face_normal {
                IVec3::Z => 2, // Attached to South face of hit_voxel -> North wall (-Z) of place_position
                IVec3::NEG_Z => 3, // Attached to North face of hit_voxel -> South wall (+Z) of place_position
                IVec3::X => 4, // Attached to East face of hit_voxel -> West wall (-X) of place_position
                IVec3::NEG_X => 5, // Attached to West face of hit_voxel -> East wall (+X) of place_position
                _ => return,
            };
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                place_voxel_type,
            );
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::WallDecal, orient);
                modifications.record_shape(place_position, BlockShape::WallDecal, orient);
            }
            placed
        } else if place_voxel_type.default_shape() == BlockShape::Chain {
            let orient = match crate::world::block::PillarAxis::from_normal(target.face_normal) {
                crate::world::block::PillarAxis::Y => 0,
                crate::world::block::PillarAxis::X => 1,
                crate::world::block::PillarAxis::Z => 2,
            };
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                place_voxel_type,
            );
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::Chain, orient);
                modifications.record_shape(place_position, BlockShape::Chain, orient);
            }
            placed
        } else if place_voxel_type.default_shape() == BlockShape::Lantern {
            let orient = if target.face_normal == IVec3::NEG_Y {
                1
            } else if target.face_normal == IVec3::Y
                || world
                    .get_voxel(place_position - IVec3::Y)
                    .is_some_and(Voxel::is_solid_opaque)
            {
                0
            } else if world.get_voxel(place_position + IVec3::Y).is_some_and(|v| {
                let (s, o) = world.get_shape(place_position + IVec3::Y);
                v.is_solid_opaque()
                    || v == Voxel::DecoIronChain
                    || (s == BlockShape::Column && matches!(o % 7, 5 | 6))
                    || (s == BlockShape::Slab && o % 6 == 1)
                    || (s == BlockShape::Stair && o % 8 >= 4)
            }) {
                1
            } else {
                0
            };
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                place_voxel_type,
            );
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::Lantern, orient);
                modifications.record_shape(place_position, BlockShape::Lantern, orient);
            }
            placed
        } else if place_voxel_type == Voxel::CobwebFloor {
            if target.face_normal != IVec3::Y || !existing_voxel.is_some_and(Voxel::is_solid_opaque)
            {
                return;
            }
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                Voxel::CobwebFloor,
            );
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::CoralFan, 0);
                modifications.record_shape(place_position, BlockShape::CoralFan, 0);
            }
            placed
        } else if place_voxel_type == Voxel::CobwebArch {
            if target.face_normal == IVec3::Y {
                return; // cannot place arch cobweb on floor
            }
            let above_ok = world
                .get_voxel(place_position + IVec3::Y)
                .is_some_and(Voxel::is_solid_opaque);
            if !above_ok {
                return;
            }
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                Voxel::CobwebArch,
            );
            if !placed.is_empty() {
                let orient: u8 = if let Ok(cam_tf) = camera_query.single() {
                    let fwd = cam_tf.forward();
                    if fwd.z.abs() >= fwd.x.abs() {
                        if fwd.z < 0.0 { 0 } else { 2 }
                    } else if fwd.x > 0.0 {
                        3
                    } else {
                        1
                    }
                } else {
                    0
                };
                world.set_shape(place_position, BlockShape::CobwebArch, orient);
                modifications.record_shape(place_position, BlockShape::CobwebArch, orient);
            }
            placed
        } else if place_voxel_type == Voxel::VegeRootlet {
            let orient = if target.face_normal == IVec3::Y
                && world
                    .get_voxel(place_position - IVec3::Y)
                    .is_some_and(Voxel::is_solid_opaque)
            {
                0u8
            } else if target.face_normal == -IVec3::Y
                && world
                    .get_voxel(place_position + IVec3::Y)
                    .is_some_and(Voxel::is_solid_opaque)
            {
                1u8
            } else {
                return;
            };
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                Voxel::VegeRootlet,
            );
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::CrossBillboard, orient);
                modifications.record_shape(place_position, BlockShape::CrossBillboard, orient);
            }
            placed
        } else if place_voxel_type.default_shape() == BlockShape::CoralFan {
            if target.face_normal == -IVec3::Y {
                Vec::new()
            } else {
                let fan_orient = match target.face_normal {
                    IVec3::Y => 0,
                    IVec3::Z => 1,     // Wall North (-Z)
                    IVec3::NEG_Z => 2, // Wall South (+Z)
                    IVec3::X => 3,     // Wall West (-X)
                    IVec3::NEG_X => 4, // Wall East (+X)
                    _ => 0,
                };
                let placed = place_block(
                    &mut world,
                    &mut modifications,
                    place_position,
                    place_voxel_type,
                );
                if !placed.is_empty() {
                    world.set_shape(place_position, BlockShape::CoralFan, fan_orient);
                    modifications.record_shape(place_position, BlockShape::CoralFan, fan_orient);
                }
                placed
            }
        } else if place_voxel_type.is_coral_plant() {
            if target.face_normal != IVec3::Y || !existing_voxel.is_some_and(Voxel::is_solid_opaque)
            {
                return;
            }
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                place_voxel_type,
            );
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::CrossBillboard, 0);
                modifications.record_shape(place_position, BlockShape::CrossBillboard, 0);
            }
            placed
        } else if matches!(
            place_voxel_type.default_shape(),
            BlockShape::CeramicPot | BlockShape::Bucket | BlockShape::Gravestone
        ) {
            let def_shape = place_voxel_type.default_shape();
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                place_voxel_type,
            );
            if !placed.is_empty() {
                let orient: u8 = if let Ok(cam_tf) = camera_query.single() {
                    let fwd = cam_tf.forward();
                    if fwd.z.abs() >= fwd.x.abs() {
                        if fwd.z < 0.0 { 0 } else { 2 }
                    } else if fwd.x > 0.0 {
                        3
                    } else {
                        1
                    }
                } else {
                    0
                };
                world.set_shape(place_position, def_shape, orient);
                modifications.record_shape(place_position, def_shape, orient);
            }
            placed
        } else if place_voxel_type.is_pebble()
            || place_voxel_type.is_rubble()
            || place_voxel_type.is_stick_pile()
        {
            if target.face_normal != IVec3::Y {
                return;
            }
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                place_voxel_type,
            );
            if !placed.is_empty() {
                let pebble_shape = place_voxel_type.default_shape();
                let orient =
                    ((place_position.x.wrapping_mul(31) ^ place_position.z.wrapping_mul(17)) & 3)
                        .unsigned_abs() as u8;
                world.set_shape(place_position, pebble_shape, orient);
                modifications.record_shape(place_position, pebble_shape, orient);
            }
            placed
        } else if place_voxel_type.id().ends_with("_branch") {
            let face_orient = match target.face_normal {
                IVec3::Z => 0u8,
                IVec3::NEG_Z => 1,
                IVec3::X => 2,
                IVec3::NEG_X => 3,
                IVec3::Y => 4,
                IVec3::NEG_Y => 5,
                _ => 0,
            };
            let orient = if existing_voxel.is_some_and(|v| v.id().ends_with("_branch")) {
                let hit_orient = world.get_shape(target.hit_voxel).1 % 6;
                let hit_ext = match hit_orient {
                    0 => IVec3::Z,
                    1 => IVec3::NEG_Z,
                    2 => IVec3::X,
                    3 => IVec3::NEG_X,
                    4 => IVec3::Y,
                    _ => IVec3::NEG_Y,
                };
                if target.face_normal == hit_ext {
                    hit_orient
                } else {
                    face_orient
                }
            } else {
                face_orient
            };
            let back_dir = match orient {
                0 => IVec3::NEG_Z,
                1 => IVec3::Z,
                2 => IVec3::NEG_X,
                3 => IVec3::X,
                4 => IVec3::NEG_Y,
                _ => IVec3::Y,
            };
            // Enforce max chain reach of 4 blocks in the same branch direction
            let mut chain_len = 0usize;
            while chain_len < 5
                && world
                    .get_voxel(place_position + back_dir * (chain_len as i32 + 1))
                    .is_some_and(|v| v.id().ends_with("_branch"))
                && world
                    .get_shape(place_position + back_dir * (chain_len as i32 + 1))
                    .1
                    % 6
                    == orient
            {
                chain_len += 1;
            }
            if chain_len >= 4 {
                return;
            }
            let mut placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                place_voxel_type,
            );
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::CrossBillboard, orient);
                modifications.record_shape(place_position, BlockShape::CrossBillboard, orient);
                for i in 1..=3 {
                    let p = place_position + back_dir * i;
                    if world
                        .get_voxel(p)
                        .is_some_and(|v| v.id().ends_with("_branch"))
                    {
                        placed.push(p);
                    } else {
                        break;
                    }
                }
                for pd in [
                    IVec3::X,
                    IVec3::NEG_X,
                    IVec3::Y,
                    IVec3::NEG_Y,
                    IVec3::Z,
                    IVec3::NEG_Z,
                ] {
                    let np = place_position + pd;
                    if np != place_position + back_dir
                        && world
                            .get_voxel(np)
                            .is_some_and(|v| v.id().ends_with("_branch"))
                    {
                        placed.push(np);
                    }
                }
            }
            placed
        } else if place_voxel_type.is_bamboo() {
            if target.face_normal != IVec3::Y {
                return;
            }
            let mut below_count = 0usize;
            while below_count < 12
                && world
                    .get_voxel(place_position - IVec3::Y * (below_count as i32 + 1))
                    .is_some_and(Voxel::is_bamboo)
            {
                below_count += 1;
            }
            if below_count >= 12 {
                return;
            }
            let mut placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                place_voxel_type,
            );
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::Bamboo, 0);
                modifications.record_shape(place_position, BlockShape::Bamboo, 0);
                // Refresh up to 3 stalks below so height-based bamboo leaves update immediately
                for dy in 1..=3.min(below_count) {
                    placed.push(place_position - IVec3::Y * dy as i32);
                }
            }
            placed
        } else if place_voxel_type.is_speleothem() {
            let above_pos = place_position + IVec3::Y;
            let below_pos = place_position - IVec3::Y;
            let above_ok = world
                .get_voxel(above_pos)
                .is_some_and(|v| v.is_solid_opaque() || v.is_speleothem());
            let below_ok = world
                .get_voxel(below_pos)
                .is_some_and(|v| v.is_solid_opaque() || v.is_speleothem());
            if !above_ok && !below_ok {
                return;
            }
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                place_voxel_type,
            );
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::Speleothem, 0);
                modifications.record_shape(place_position, BlockShape::Speleothem, 0);
            }
            placed
        } else if place_voxel_type.is_axis_aligned() {
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                place_voxel_type,
            );
            if !placed.is_empty() {
                let orientation = if target.face_normal.x != 0 {
                    1 // Axis X (horizontal East-West)
                } else if target.face_normal.z != 0 {
                    2 // Axis Z (horizontal North-South)
                } else {
                    0 // Axis Y (vertical Upright)
                };
                let def_shape = place_voxel_type.default_shape();
                world.set_shape(place_position, def_shape, orientation);
                modifications.record_shape(place_position, def_shape, orientation);
            }
            placed
        } else if place_voxel_type.front_texture_name().is_some() {
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                place_voxel_type,
            );
            if !placed.is_empty() {
                let orientation = if let Ok(cam_tf) = camera_query.single() {
                    let fwd = cam_tf.forward();
                    // Block front face points towards the player (opposite to camera horizontal forward)
                    if fwd.z.abs() >= fwd.x.abs() {
                        if fwd.z < 0.0 {
                            0 // Player looks North (-Z) -> block front faces South (+Z, towards player)
                        } else {
                            2 // Player looks South (+Z) -> block front faces North (-Z, towards player)
                        }
                    } else if fwd.x > 0.0 {
                        3 // Player looks East (+X) -> block front faces West (-X, towards player)
                    } else {
                        1 // Player looks West (-X) -> block front faces East (+X, towards player)
                    }
                } else if target.face_normal.x > 0 {
                    1
                } else if target.face_normal.x < 0 {
                    3
                } else if target.face_normal.z < 0 {
                    2
                } else {
                    0
                };
                let def_shape = place_voxel_type.default_shape();
                world.set_shape(place_position, def_shape, orientation);
                modifications.record_shape(place_position, def_shape, orientation);
            }
            placed
        } else {
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                place_voxel_type,
            );
            if !placed.is_empty() {
                let orient: u8 = if place_voxel_type == Voxel::VegeElephantEarBottom
                    || place_voxel_type == Voxel::VegeAloe
                {
                    let h = (place_position.x.wrapping_mul(73_856_093)
                        ^ place_position.y.wrapping_mul(19_349_663)
                        ^ place_position.z.wrapping_mul(83_492_791))
                    .unsigned_abs();
                    (h & 3) as u8
                } else if place_voxel_type == Voxel::FlowerMothOrchid {
                    if target.face_normal.z > 0 {
                        0 // Mounted on North (-Z) wall, blooming toward +Z
                    } else if target.face_normal.x < 0 {
                        1 // Mounted on East (+X) wall, blooming toward -X
                    } else if target.face_normal.z < 0 {
                        2 // Mounted on South (+Z) wall, blooming toward -Z
                    } else if target.face_normal.x > 0 {
                        3 // Mounted on West (-X) wall, blooming toward +X
                    } else if let Ok(cam_tf) = camera_query.single() {
                        let fwd = cam_tf.forward();
                        if fwd.z.abs() >= fwd.x.abs() {
                            if fwd.z < 0.0 { 0 } else { 2 }
                        } else if fwd.x > 0.0 {
                            3
                        } else {
                            1
                        }
                    } else {
                        0
                    }
                } else if place_voxel_type == Voxel::AquaGiantClam {
                    let facing: u8 = if let Ok(cam_tf) = camera_query.single() {
                        let fwd = cam_tf.forward();
                        if fwd.z.abs() >= fwd.x.abs() {
                            if fwd.z < 0.0 { 2 } else { 0 }
                        } else if fwd.x > 0.0 {
                            3
                        } else {
                            1
                        }
                    } else {
                        0
                    };
                    facing | 0x0C
                } else {
                    0
                };
                for &p in &placed {
                    if let Some(v) = world.get_voxel(p) {
                        let def_shape = v.default_shape();
                        if def_shape != BlockShape::Full {
                            world.set_shape(p, def_shape, orient);
                            modifications.record_shape(p, def_shape, orient);
                        }
                    }
                }
            }
            placed
        };
        (edited, Vec::new(), false)
    } else {
        (Vec::new(), Vec::new(), true)
    };

    if edited_voxels.is_empty() {
        return;
    }

    if break_action {
        let sb = player_xp.as_deref().map(|x| x.bonuses).unwrap_or_default();
        for &(broken_pos, v, broken_orientation) in &broken_details {
            let break_voxel = v
                .resolve_placed_bucket_item(broken_orientation)
                .unwrap_or_else(|| v.canonical_item_voxel());
            commands.trigger(BlockBreakEvent {
                position: broken_pos,
                voxel: break_voxel,
            });
            // Skill-driven bonus gathering drops in Survival (ores, crystals, crops/plants)
            if *game_mode == GameMode::Survival {
                let hash = ((broken_pos.x as u32).wrapping_mul(73856093)
                    ^ (broken_pos.y as u32).wrapping_mul(19349663)
                    ^ (broken_pos.z as u32).wrapping_mul(83492791)
                    ^ (v as u32).wrapping_mul(2654435761))
                    % 1000;
                let roll = (hash as f32) / 1000.0;
                let is_crystal = v.id().starts_with("crystal_");
                let is_ore =
                    !is_crystal && crate::menu::inventory::CreativeCategory::Ores.matches(v);
                let is_flora = v.is_crop_stage()
                    || crate::menu::inventory::CreativeCategory::Vegetation.matches(v);
                let bonus_chance = if is_crystal {
                    sb.bonus_crystal_drop_chance + sb.bonus_rare_drop_chance * 0.5
                } else if is_ore {
                    sb.bonus_ore_drop_chance + sb.bonus_rare_drop_chance * 0.5
                } else if is_flora {
                    sb.bonus_crop_drop_chance
                } else {
                    0.0
                };
                if bonus_chance > 0.0 && roll < bonus_chance {
                    commands.trigger(crate::gameplay::item_drops::SpawnItemDropEvent {
                        position: broken_pos.as_vec3() + Vec3::new(0.5, 0.35, 0.5),
                        velocity: Vec3::new(0.35, 2.5, -0.35),
                        voxel: break_voxel,
                        pickup_delay: 0.32,
                        durability: None,
                    });
                }
            }
            // Stacked Leaf Litter, Seashells, Pebbles, Sea Pickles, Candles, Barnacles, Sea Urchins & Shelves drop 1 item per unit in Survival
            if *game_mode == GameMode::Survival {
                let extra_drops: u8 = if matches!(
                    v,
                    Voxel::VegeLeafLitter
                        | Voxel::AquaDwarfLilyPad
                        | Voxel::AquaConferva
                        | Voxel::VegeClover
                        | Voxel::AquaSeaShells
                        | Voxel::AquaDeadAlgae
                        | Voxel::AquaSeaPickle
                        | Voxel::Candle
                        | Voxel::CandleLit
                ) || v.is_pebble()
                    || v.is_floor_flower_bed_const()
                {
                    (broken_orientation >> 2) & 0x03
                } else if matches!(v, Voxel::AquaBarnacles | Voxel::AquaSeaUrchin)
                    || v.is_wall_flower_bed_const()
                {
                    (broken_orientation >> 3) & 0x03
                } else if v.is_shelf_const() && (broken_orientation & 0x04) != 0 {
                    1
                } else {
                    0
                };
                for i in 0..extra_drops {
                    let angle = (i as f32 + 0.5) * 2.1;
                    commands.trigger(crate::gameplay::item_drops::SpawnItemDropEvent {
                        position: broken_pos.as_vec3() + Vec3::new(0.5, 0.35, 0.5),
                        velocity: Vec3::new(angle.cos() * 0.9, 2.4, angle.sin() * 0.9),
                        voxel: break_voxel,
                        pickup_delay: 0.38,
                        durability: None,
                    });
                }
                if let Some(plant) = v.resolve_potted_plant(broken_orientation) {
                    commands.trigger(crate::gameplay::item_drops::SpawnItemDropEvent {
                        position: broken_pos.as_vec3() + Vec3::new(0.5, 0.45, 0.5),
                        velocity: Vec3::new(0.0, 2.5, 0.0),
                        voxel: plant,
                        pickup_delay: 0.35,
                        durability: None,
                    });
                }
            }
        }
        // Survival tool durability wear when breaking blocks (Creative never degrades!)
        if *game_mode == GameMode::Survival
            && let Some(ref mut hb) = hotbar
            && let Some(held) = hb.slots[hb.active_slot]
            && held.max_durability().is_some()
        {
            let save_chance = (sb.tool_wear_save_chance
                + if target.hit_voxel.y < 12 {
                    sb.underground_wear_save_chance
                } else {
                    0.0
                })
            .clamp(0.0, 0.75);
            let wear_roll = (((target.hit_voxel.x as u32).wrapping_mul(374761393)
                ^ (target.hit_voxel.y as u32).wrapping_mul(668265263)
                ^ (target.hit_voxel.z as u32).wrapping_mul(2147483647))
                % 1000) as f32
                / 1000.0;
            let skip_wear = save_chance > 0.0 && wear_roll < save_chance;
            let wear = if matches!(
                held,
                Voxel::ToolWoodenSword
                    | Voxel::ToolCopperSword
                    | Voxel::ToolIronSword
                    | Voxel::ToolSilverSword
                    | Voxel::ToolCopperSpear
                    | Voxel::ToolIronSpear
                    | Voxel::ToolCopperTrident
                    | Voxel::ToolIronTrident
                    | Voxel::ToolCopperMace
                    | Voxel::ToolIronMace
            ) {
                2
            } else {
                1
            };
            if !skip_wear && let Some(broken) = hb.damage_active_tool(wear) {
                selected.0 = None;
                commands.trigger(crate::audio::GameplaySfxEvent::ArmorEquip(
                    broken
                        .armor_audio_material()
                        .unwrap_or(crate::world::ArmorAudioMaterial::Iron),
                ));
                if let Some(ref mut ts) = toast_state {
                    let name = loc.as_deref().map_or_else(
                        || broken.label().to_string(),
                        |l| l.t_block(broken).to_string(),
                    );
                    let fmt = loc
                        .as_deref()
                        .map_or("{item} broke!", |l| l.t("hud.item_broke"));
                    ts.show_message(fmt.replace("{item}", &name));
                }
            }
        }
    } else if !skip_place_consume
        && place_action
        && let (Some(place_voxel_type), Some(place_position)) =
            (active_place_voxel, target.place_voxel)
    {
        let event_pos = if edited_voxels.contains(&target.hit_voxel)
            && !edited_voxels.contains(&place_position)
        {
            target.hit_voxel
        } else {
            place_position
        };
        commands.trigger(BlockPlaceEvent {
            position: event_pos,
            voxel: place_voxel_type,
        });
        // Consume 1 item from active hotbar or off-hand stack in Survival (tools are not consumed)
        if *game_mode == GameMode::Survival && !place_voxel_type.is_tool() {
            if using_offhand {
                if let Some(ref mut inv) = player_inv {
                    if inv.offhand_count <= 1 {
                        inv.offhand_slot = None;
                        inv.offhand_count = 0;
                    } else {
                        inv.offhand_count -= 1;
                    }
                }
            } else if let Some(ref mut hb) = hotbar {
                hb.consume_active(1);
                selected.0 = hb.slots[hb.active_slot];
            }
        }
    }

    if let Some(mut fq) = fluid_queue {
        for &edited_voxel in &edited_voxels {
            fq.enqueue_with_neighbors(edited_voxel);
        }
    }

    let mut dirty_chunks = Vec::new();

    if let Some(ref mut cache) = map_cache {
        for &edited_voxel in &edited_voxels {
            cache.mark_block_dirty(edited_voxel);
        }
    }

    let had_light_break = broken_details.iter().any(|(_, v, _)| v.is_light());
    let mut light_dirty_chunks: Vec<IVec3> = Vec::new();
    for &edited_voxel in &edited_voxels {
        sync_voxel_light(&mut commands, &world, edited_voxel, &mut light_registry);
        sync_voxel_light(
            &mut commands,
            &world,
            edited_voxel - IVec3::Y,
            &mut light_registry,
        );
        let (chunk_coord, _) = VoxelWorld::world_voxel_to_chunk(edited_voxel);
        if (had_light_break
            || world.get_voxel(edited_voxel).is_some_and(Voxel::is_light)
            || light_registry.lava_lights.contains_key(&chunk_coord))
            && !light_dirty_chunks.contains(&chunk_coord)
        {
            light_dirty_chunks.push(chunk_coord);
        }
        dirty_chunks.extend(affected_chunks(edited_voxel));
    }
    for chunk_coord in light_dirty_chunks {
        crate::simulation::lighting::sync_chunk_lava_light(
            &mut commands,
            &world,
            chunk_coord,
            &mut light_registry,
        );
    }

    dirty_chunks.sort_by_key(|chunk| (chunk.x, chunk.y, chunk.z));
    dirty_chunks.dedup();

    for coordinate in dirty_chunks {
        if world.get_chunk(coordinate).is_some() {
            queues.enqueue_priority_remesh(coordinate);
        }
    }
}
