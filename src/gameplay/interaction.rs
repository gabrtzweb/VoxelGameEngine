use bevy::prelude::*;

use super::{
    feedback::{BlockBreakEvent, BlockPlaceEvent},
    targeting::{CurrentTarget, TargetingSet},
};
use crate::{
    menu::MenuState,
    player::{GameMode, InspectorInteraction, PlayerCamera, hotbar::Hotbar},
    simulation::{
        fluid::FluidUpdateQueue,
        lighting::{VoxelLightRegistry, sync_voxel_light},
    },
    world::{
        BlockShape, ChunkStreamingQueues, Voxel, VoxelWorld, WorldModificationStore,
        affected_chunks,
    },
};

const HOLD_DELAY: f32 = 0.25;
const REPEAT_INTERVAL: f32 = 0.16;

type WorldEditResources<'w> = (
    ResMut<'w, VoxelWorld>,
    ResMut<'w, WorldModificationStore>,
    ResMut<'w, VoxelLightRegistry>,
    ResMut<'w, ChunkStreamingQueues>,
);

type OptionalInteractionParams<'w> = (
    Option<ResMut<'w, FluidUpdateQueue>>,
    Option<Res<'w, State<MenuState>>>,
    Option<Res<'w, InspectorInteraction>>,
    Option<ResMut<'w, crate::map::MapCache>>,
    Option<Res<'w, crate::player::FreeCamState>>,
);

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectedVoxel(pub Option<Voxel>);

impl Default for SelectedVoxel {
    fn default() -> Self {
        Self(Some(Voxel::ToolFlintPickaxe))
    }
}

#[derive(Resource, Default, Clone, Copy, Debug)]
pub struct BlockBreakingState {
    pub target: Option<IVec3>,
    pub progress: f32,
}

#[derive(Default)]
struct HoldActionState {
    hold_time: f32,
    repeat_time: f32,
}

impl HoldActionState {
    fn update(&mut self, pressed: bool, just_pressed: bool, delta_seconds: f32) -> bool {
        if just_pressed {
            self.hold_time = 0.0;
            self.repeat_time = 0.0;
            return true;
        }

        if !pressed {
            self.hold_time = 0.0;
            self.repeat_time = 0.0;
            return false;
        }

        self.hold_time += delta_seconds;

        if self.hold_time < HOLD_DELAY {
            return false;
        }

        self.repeat_time += delta_seconds;

        if self.repeat_time >= REPEAT_INTERVAL {
            self.repeat_time -= REPEAT_INTERVAL;
            return true;
        }

        false
    }
}

#[derive(Default)]
struct InteractionState {
    break_action: HoldActionState,
    place_action: HoldActionState,
}

pub struct VoxelInteractionPlugin;

impl Plugin for VoxelInteractionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SelectedVoxel>()
            .init_resource::<BlockBreakingState>()
            .add_systems(
                Update,
                (pick_targeted_voxel, edit_voxels)
                    .chain()
                    .after(TargetingSet::UpdateTarget),
            );
    }
}

fn pick_targeted_voxel(
    (game_mode, current_target): (Res<GameMode>, Res<CurrentTarget>),
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    control_settings: Option<Res<crate::core::ControlSettings>>,
    (menu_state, inspector, free_cam): (
        Option<Res<State<MenuState>>>,
        Option<Res<InspectorInteraction>>,
        Option<Res<crate::player::FreeCamState>>,
    ),
    world: Res<VoxelWorld>,
    mut selected: ResMut<SelectedVoxel>,
    hotbar: Option<ResMut<Hotbar>>,
    mut player_inv: Option<ResMut<crate::player::PlayerInventory>>,
) {
    if menu_state.is_some_and(|s| *s.get() != MenuState::None)
        || inspector.is_some_and(|i| i.active)
    {
        return;
    }

    if *game_mode == GameMode::Spectator || free_cam.is_some_and(|fc| fc.0) {
        return;
    }

    let is_pick = control_settings
        .as_ref()
        .map_or(mouse.just_pressed(MouseButton::Middle), |c| {
            c.is_action_just_pressed(crate::core::InputAction::PickBlock, &keyboard, &mouse)
        });

    if !is_pick {
        return;
    }

    let Some(target) = current_target.hit else {
        return;
    };

    let Some(voxel) = world.get_voxel(target.hit_voxel) else {
        return;
    };

    if voxel.is_empty() {
        return;
    }

    let pick_voxel = voxel.double_tall_bottom_partner().unwrap_or(voxel);

    if *game_mode == GameMode::Survival {
        if let Some(mut hotbar) = hotbar {
            if let Some(hb_idx) = hotbar.slots.iter().position(|&s| s == Some(pick_voxel)) {
                hotbar.active_slot = hb_idx;
                selected.0 = Some(pick_voxel);
            } else if let Some(ref mut inv) = player_inv {
                let limit = inv
                    .unlocked_slots
                    .min(crate::player::inventory::PLAYER_INVENTORY_SLOTS);
                if let Some(inv_idx) = inv.slots[..limit]
                    .iter()
                    .position(|&s| s == Some(pick_voxel))
                {
                    let active = hotbar.active_slot;
                    std::mem::swap(&mut hotbar.slots[active], &mut inv.slots[inv_idx]);
                    std::mem::swap(&mut hotbar.counts[active], &mut inv.counts[inv_idx]);
                    selected.0 = Some(pick_voxel);
                }
            }
        }
        return;
    }

    selected.0 = Some(pick_voxel);
    if let Some(mut hotbar) = hotbar {
        let active = hotbar.active_slot;
        hotbar.slots[active] = Some(pick_voxel);
        hotbar.counts[active] = pick_voxel.max_stack_size();
    }

    info!("Selected voxel: {}", pick_voxel.label());
}

fn edit_voxels(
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
    (fluid_queue, menu_state, inspector, mut map_cache, free_cam): OptionalInteractionParams,
    mut breaking_state: ResMut<BlockBreakingState>,
    (selected_subrace, food_buffs): (
        Option<Res<crate::player::SelectedSubrace>>,
        Option<Res<crate::gameplay::ActiveConsumableBuffs>>,
    ),
    camera_query: Query<&Transform, With<PlayerCamera>>,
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

    let break_action = if *game_mode == GameMode::Survival {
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
                    let speed = (hit_voxel.tool_speed_multiplier(selected.0)
                        * racial_mining
                        * food_mining)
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

    let place_action =
        interaction_state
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
            || v == Voxel::ItemBoneMeal
            || v == Voxel::ToolFireStarter
            || v == Voxel::ToolFlintHoe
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
            let details =
                remove_block_detailed(&mut world, &mut modifications, target.hit_voxel, &mut edited);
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
        && selected.0.is_none()
        && place_just_pressed
        && let Some(hit_voxel) = world.get_voxel(target.hit_voxel)
        && !(*game_mode == GameMode::Survival
            && matches!(hit_voxel, Voxel::CampfireUnlit | Voxel::Candle))
        && let Some(toggled) = hit_voxel.toggle_light_state()
    {
        // Empty-hand right-click: toggle lamps; extinguish campfires/candles; in Creative also light them
        world.set_voxel(target.hit_voxel, toggled);
        modifications.record(target.hit_voxel, toggled);
        commands.trigger(BlockPlaceEvent {
            position: target.hit_voxel,
            voxel: toggled,
        });
        (vec![target.hit_voxel], Vec::new(), true)
    } else if place_action && active_place_voxel == Some(Voxel::ToolFireStarter) {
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
            (vec![target.hit_voxel], Vec::new(), true)
        } else if world.get_voxel(target.hit_voxel) == Some(Voxel::Candle) {
            world.set_voxel(target.hit_voxel, Voxel::CandleLit);
            modifications.record(target.hit_voxel, Voxel::CandleLit);
            commands.trigger(BlockPlaceEvent {
                position: target.hit_voxel,
                voxel: Voxel::CandleLit,
            });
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
            }
            (placed, Vec::new(), false)
        } else {
            return;
        }
    } else if place_action
        && active_place_voxel.is_some_and(Voxel::is_bucket)
    {
        if !place_just_pressed {
            return;
        }
        let bucket = active_place_voxel.unwrap();
        if bucket.is_empty_bucket() {
            // Scoop fluid source block (fluid_level == 0) into the empty bucket
            if let Some(hit_fluid) = world.get_voxel(target.hit_voxel)
                && hit_fluid.is_fluid()
                && world.get_fluid_level(target.hit_voxel) == 0
                && let Some(filled_bucket) = bucket.bucket_filled_with(hit_fluid)
            {
                world.set_voxel(target.hit_voxel, Voxel::Air);
                world.set_fluid_level(target.hit_voxel, 0);
                modifications.record(target.hit_voxel, Voxel::Air);
                modifications.record_fluid_level(target.hit_voxel, 0);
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
            // Pour fluid source block at place_pos (replaces air or partial fluid flows)
            let Some(place_pos) = target.place_voxel else {
                return;
            };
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
        } else {
            return;
        }
    } else if place_action && active_place_voxel == Some(Voxel::ToolFlintHoe) {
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
            (vec![target.hit_voxel], Vec::new(), true)
        } else {
            return;
        }
    } else if place_action {
        let Some(place_voxel_type) = active_place_voxel else {
            return;
        };

        let Some(place_position) = target.place_voxel else {
            return;
        };

        let (hit_shape, hit_orientation) = world.get_shape(target.hit_voxel);
        let existing_voxel = world.get_voxel(target.hit_voxel);
        let existing_extra = world.get_extra_slab(target.hit_voxel);

        let is_stacking_leaf_litter = place_voxel_type == Voxel::VegeLeafLitter
            && existing_voxel == Some(Voxel::VegeLeafLitter);
        let is_stacking_pebble =
            place_voxel_type.is_pebble() && existing_voxel == Some(place_voxel_type);

        if place_voxel_type == Voxel::VegeLilyPad {
            // Lily pads can ONLY be placed on water surface (+Y face of a water voxel)
            let is_on_water =
                target.face_normal == IVec3::Y && existing_voxel.is_some_and(Voxel::is_water);
            if !is_on_water {
                return;
            }
        }

        if !is_stacking_leaf_litter
            && !is_stacking_pebble
            && !place_voxel_type.is_hanging_flora()
            && !place_voxel_type.is_inventory_only_item()
        {
            let ground_voxel = world
                .get_voxel(place_position - IVec3::Y)
                .unwrap_or(Voxel::Air);
            if !place_voxel_type.can_be_placed_on_ground(ground_voxel) {
                return;
            }
        }

        let edited = if is_stacking_leaf_litter || is_stacking_pebble {
            let facing = hit_orientation & 0x03;
            let seg_idx = (hit_orientation >> 2) & 0x03;
            if seg_idx < 3 {
                let new_orient = facing | ((seg_idx + 1) << 2);
                let stack_shape = if is_stacking_pebble {
                    BlockShape::Pebble
                } else {
                    BlockShape::FlatPad
                };
                world.set_shape(target.hit_voxel, stack_shape, new_orient);
                modifications.record_shape(target.hit_voxel, stack_shape, new_orient);
                vec![target.hit_voxel]
            } else {
                Vec::new()
            }
        } else if place_voxel_type == Voxel::VegeLeafLitter {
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
                Voxel::VegeLeafLitter,
            );
            if !placed.is_empty() {
                let facing: u8 = if let Ok(cam_tf) = camera_query.single() {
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
                world.set_shape(place_position, BlockShape::FlatPad, facing);
                modifications.record_shape(place_position, BlockShape::FlatPad, facing);
            }
            placed
        } else if place_voxel_type == Voxel::ItemBoneMeal {
            let hit_vox = world.get_voxel(target.hit_voxel);
            if crate::gameplay::crops::advance_crop(
                &mut world,
                &mut modifications,
                target.hit_voxel,
            ) {
                let mut edited = vec![target.hit_voxel, target.hit_voxel + IVec3::Y];
                if hit_vox.is_some_and(|v| {
                    matches!(v, Voxel::CropMelonStemStage2 | Voxel::CropPumpkinStemStage2)
                }) {
                    edited.push(target.hit_voxel + IVec3::X);
                    edited.push(target.hit_voxel + IVec3::NEG_X);
                    edited.push(target.hit_voxel + IVec3::Z);
                    edited.push(target.hit_voxel + IVec3::NEG_Z);
                }
                edited
            } else {
                Vec::new()
            }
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
        } else if place_voxel_type == Voxel::ItemCocoaBeans {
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
        } else if place_voxel_type == Voxel::ItemCoconut {
            // Plant Hanging Coconut underneath PalmLeaves or PalmLog
            let is_under = target.face_normal == IVec3::NEG_Y;
            if !is_under || !matches!(existing_voxel, Some(Voxel::PalmLeaves | Voxel::PalmLog)) {
                return;
            }
            let placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                Voxel::CropCoconutStage0,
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
        } else if place_voxel_type == Voxel::VegeCaveVines
            || place_voxel_type == Voxel::VegeCaveVinesPlant
        {
            if target.face_normal == IVec3::Y {
                return; // cannot place hanging vines on floor
            }
            let above_v = world.get_voxel(place_position + IVec3::Y);
            let has_support = above_v.is_some_and(|v| {
                v.is_solid_opaque() || v == Voxel::VegeCaveVines || v == Voxel::VegeCaveVinesPlant
            });
            if !has_support {
                return;
            }
            let mut placed = place_block(
                &mut world,
                &mut modifications,
                place_position,
                Voxel::VegeCaveVines, // bottom tip
            );
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::CrossBillboard, 0);
                modifications.record_shape(place_position, BlockShape::CrossBillboard, 0);
                if let Some(Voxel::VegeCaveVines) = above_v {
                    let above_pos = place_position + IVec3::Y;
                    world.set_voxel(above_pos, Voxel::VegeCaveVinesPlant);
                    modifications.record(above_pos, Voxel::VegeCaveVinesPlant);
                    placed.push(above_pos);
                }
            }
            placed
        } else if place_voxel_type == Voxel::Kelp
            || place_voxel_type == Voxel::KelpPlant
            || place_voxel_type == Voxel::BullKelp
            || place_voxel_type == Voxel::BullKelpPlant
        {
            let below_v = world.get_voxel(place_position - IVec3::Y);
            let is_kelp = place_voxel_type == Voxel::Kelp || place_voxel_type == Voxel::KelpPlant;
            let (tip_voxel, plant_voxel) = if is_kelp {
                (Voxel::Kelp, Voxel::KelpPlant)
            } else {
                (Voxel::BullKelp, Voxel::BullKelpPlant)
            };
            let has_support =
                below_v.is_some_and(|v| v.is_solid_opaque() || v == tip_voxel || v == plant_voxel);
            if !has_support {
                return;
            }
            let mut placed = place_block(&mut world, &mut modifications, place_position, tip_voxel);
            if !placed.is_empty() {
                world.set_shape(place_position, BlockShape::CrossBillboard, 0);
                modifications.record_shape(place_position, BlockShape::CrossBillboard, 0);
                if let Some(bv) = below_v
                    && bv == tip_voxel {
                        let below_pos = place_position - IVec3::Y;
                        world.set_voxel(below_pos, plant_voxel);
                        modifications.record(below_pos, plant_voxel);
                        placed.push(below_pos);
                    }
            }
            placed
        } else if place_voxel_type.is_crystal_cluster() || place_voxel_type.is_coral_fan() {
            // Crystal clusters and coral fans can be placed on floor (+Y), ceiling (-Y), or horizontally on all 4 walls (±Z, ±X)
            let supporting_solid = existing_voxel.is_some_and(|v| {
                v.is_solid_opaque()
                    || (v.is_collidable()
                        && !v.is_crystal_cluster()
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
                let placed = place_block(
                    &mut world,
                    &mut modifications,
                    place_position,
                    place_voxel_type,
                );
                if !placed.is_empty() {
                    world.set_shape(place_position, BlockShape::CrossBillboard, orient);
                    modifications.record_shape(place_position, BlockShape::CrossBillboard, orient);
                }
                placed
            }
        } else if place_voxel_type.default_shape() == BlockShape::WallDecal {
            let orient = match target.face_normal {
                IVec3::Y => 0,     // Floor
                IVec3::NEG_Y => 1, // Ceiling
                IVec3::Z => 2, // Attached to South face of hit_voxel -> North wall (-Z) of place_position
                IVec3::NEG_Z => 3, // Attached to North face of hit_voxel -> South wall (+Z) of place_position
                IVec3::X => 4, // Attached to East face of hit_voxel -> West wall (-X) of place_position
                IVec3::NEG_X => 5, // Attached to West face of hit_voxel -> East wall (+X) of place_position
                _ => 2,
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
        } else if place_voxel_type.is_bamboo() {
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
                world.set_shape(place_position, BlockShape::Bamboo, 0);
                modifications.record_shape(place_position, BlockShape::Bamboo, 0);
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
                world.set_shape(place_position, BlockShape::Full, orientation);
                modifications.record_shape(place_position, BlockShape::Full, orientation);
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
                world.set_shape(place_position, BlockShape::Full, orientation);
                modifications.record_shape(place_position, BlockShape::Full, orientation);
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
                for &p in &placed {
                    if let Some(v) = world.get_voxel(p) {
                        let def_shape = v.default_shape();
                        if def_shape != BlockShape::Full {
                            world.set_shape(p, def_shape, 0);
                            modifications.record_shape(p, def_shape, 0);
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
        for (broken_pos, v, broken_orientation) in broken_details {
            commands.trigger(BlockBreakEvent {
                position: broken_pos,
                voxel: v.canonical_item_voxel(),
            });
            // Stacked Leaf Litter or Pebbles (1..=4 segments) drop 1 item per segment when broken in Survival
            if (v == Voxel::VegeLeafLitter || v.is_pebble())
                && *game_mode == GameMode::Survival
            {
                let extra_drops = (broken_orientation >> 2) & 0x03;
                for i in 0..extra_drops {
                    let angle = (i as f32 + 0.5) * 2.1;
                    commands.trigger(crate::gameplay::item_drops::SpawnItemDropEvent {
                        position: broken_pos.as_vec3() + Vec3::new(0.5, 0.35, 0.5),
                        velocity: Vec3::new(angle.cos() * 0.9, 2.4, angle.sin() * 0.9),
                        voxel: v,
                        pickup_delay: 0.38,
                    });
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

    for &edited_voxel in &edited_voxels {
        sync_voxel_light(&mut commands, &world, edited_voxel, &mut light_registry);
        dirty_chunks.extend(affected_chunks(edited_voxel));
    }

    dirty_chunks.sort_by_key(|chunk| (chunk.x, chunk.y, chunk.z));
    dirty_chunks.dedup();

    for coordinate in dirty_chunks {
        if world.get_chunk(coordinate).is_some() {
            queues.enqueue_priority_remesh(coordinate);
        }
    }
}

pub fn remove_voxel(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    world_voxel: IVec3,
) -> bool {
    let Some(current_voxel) = world.get_voxel(world_voxel) else {
        return false;
    };

    if current_voxel.is_empty() || current_voxel.is_fluid() || current_voxel.is_unbreakable() {
        return false;
    }

    let is_submerged_fixture = (current_voxel.is_rubble()
        || current_voxel.is_pebble()
        || current_voxel.is_marine_flora()
        || current_voxel.is_coral_fan())
        && (world
            .get_voxel(world_voxel + IVec3::Y)
            .is_some_and(|v| v.is_water() || v.is_marine_flora() || v.is_coral_fan())
            || [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z]
                .into_iter()
                .any(|off| {
                    world
                        .get_voxel(world_voxel + off)
                        .is_some_and(Voxel::is_water)
                }));

    let replacement = if current_voxel == Voxel::WaterOccupied || is_submerged_fixture {
        Voxel::LiquidWater
    } else {
        Voxel::Air
    };

    world.set_voxel(world_voxel, replacement);
    world.set_fluid_level(world_voxel, 0);
    world.set_shape(world_voxel, BlockShape::Full, 0);
    world.set_extra_slab(world_voxel, None);
    modifications.record(world_voxel, replacement);
    modifications.record_fluid_level(world_voxel, 0);
    modifications.record_shape(world_voxel, BlockShape::Full, 0);
    modifications.record_extra_slab(world_voxel, None);

    let reverted = crate::gameplay::crops::handle_cucurbit_fruit_harvest(world, modifications, world_voxel);
    let _ = reverted;

    true
}

fn remove_voxel_collecting(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    world_voxel: IVec3,
    extra_edited: &mut Vec<IVec3>,
) -> Option<(Voxel, u8)> {
    let prev_voxel = world.get_voxel(world_voxel)?;
    let (_, prev_orient) = world.get_shape(world_voxel);
    let is_submerged_fixture = (prev_voxel.is_rubble()
        || prev_voxel.is_pebble()
        || prev_voxel.is_marine_flora()
        || prev_voxel.is_coral_fan())
        && (world
            .get_voxel(world_voxel + IVec3::Y)
            .is_some_and(|v| v.is_water() || v.is_marine_flora() || v.is_coral_fan())
            || [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z]
                .into_iter()
                .any(|off| {
                    world
                        .get_voxel(world_voxel + off)
                        .is_some_and(Voxel::is_water)
                }));
    if prev_voxel.is_empty() || prev_voxel.is_fluid() || prev_voxel.is_unbreakable() {
        return None;
    }
    let replacement = if prev_voxel == Voxel::WaterOccupied || is_submerged_fixture {
        Voxel::LiquidWater
    } else {
        Voxel::Air
    };
    world.set_voxel(world_voxel, replacement);
    world.set_fluid_level(world_voxel, 0);
    world.set_shape(world_voxel, BlockShape::Full, 0);
    world.set_extra_slab(world_voxel, None);
    modifications.record(world_voxel, replacement);
    modifications.record_fluid_level(world_voxel, 0);
    modifications.record_shape(world_voxel, BlockShape::Full, 0);
    modifications.record_extra_slab(world_voxel, None);

    extra_edited.extend(
        crate::gameplay::crops::handle_cucurbit_fruit_harvest(world, modifications, world_voxel),
    );
    Some((prev_voxel, prev_orient))
}

pub fn place_voxel(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    world_voxel: IVec3,
    voxel: Voxel,
) -> bool {
    let Some(current_voxel) = world.get_voxel(world_voxel) else {
        return false;
    };

    if !current_voxel.is_empty() && !current_voxel.is_fluid() {
        return false;
    }

    let final_voxel = if current_voxel.is_water() && voxel == Voxel::Occupied {
        Voxel::WaterOccupied
    } else {
        voxel
    };

    let def_shape = final_voxel.default_shape();
    world.set_voxel(world_voxel, final_voxel);
    world.set_fluid_level(world_voxel, 0);
    world.set_shape(world_voxel, def_shape, 0);
    world.set_extra_slab(world_voxel, None);
    modifications.record(world_voxel, final_voxel);
    modifications.record_fluid_level(world_voxel, 0);
    modifications.record_shape(world_voxel, def_shape, 0);
    modifications.record_extra_slab(world_voxel, None);

    let _ = crate::gameplay::crops::handle_cucurbit_fruit_harvest(world, modifications, world_voxel);

    true
}

pub fn remove_block(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    block_pos: IVec3,
) -> Vec<IVec3> {
    let mut edited = Vec::new();
    let _ = remove_block_detailed(world, modifications, block_pos, &mut edited);
    edited
}

fn remove_block_detailed(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    block_pos: IVec3,
    edited_out: &mut Vec<IVec3>,
) -> Vec<(IVec3, Voxel, u8)> {
    let mut extra_reverted = Vec::new();
    let Some((target_voxel, target_orient)) =
        remove_voxel_collecting(world, modifications, block_pos, &mut extra_reverted)
    else {
        return Vec::new();
    };

    let mut broken = vec![(block_pos, target_voxel, target_orient)];
    edited_out.push(block_pos);
    edited_out.extend(extra_reverted);

    let push_removed = |world: &mut VoxelWorld,
                            modifications: &mut WorldModificationStore,
                            pos: IVec3,
                            broken: &mut Vec<(IVec3, Voxel, u8)>,
                            edited_out: &mut Vec<IVec3>|
     -> bool {
        let mut extra = Vec::new();
        if let Some((pv, po)) = remove_voxel_collecting(world, modifications, pos, &mut extra) {
            edited_out.push(pos);
            edited_out.extend(extra);
            broken.push((pos, pv, po));
            true
        } else {
            false
        }
    };

    // If breaking the top half of a double-tall plant, also break the bottom partner
    if target_voxel.is_double_tall_top() {
        let bottom_pos = block_pos - IVec3::Y;
        if let Some(bv) = world.get_voxel(bottom_pos)
            && target_voxel.double_tall_bottom_partner() == Some(bv)
        {
            push_removed(world, modifications, bottom_pos, &mut broken, edited_out);
        }
    }

    // 1. Blocks resting on top of this block (and cascading upwards for stacks like bamboo)
    let mut check_pos = block_pos + IVec3::Y;
    while let Some(v) = world.get_voxel(check_pos) {
        if v.requires_floor_support() {
            if push_removed(world, modifications, check_pos, &mut broken, edited_out) {
                check_pos += IVec3::Y;
            } else {
                break;
            }
        } else if v.is_torch() {
            let (s, o) = world.get_shape(check_pos);
            if s == BlockShape::Torch && o == 0 {
                push_removed(world, modifications, check_pos, &mut broken, edited_out);
            }
            break;
        } else if v.is_bamboo() {
            if push_removed(world, modifications, check_pos, &mut broken, edited_out) {
                check_pos += IVec3::Y;
            } else {
                break;
            }
        } else {
            break;
        }
    }

    // Kelp cascading upwards
    let mut kelp_up_pos = block_pos + IVec3::Y;
    while let Some(v) = world.get_voxel(kelp_up_pos) {
        if v == Voxel::Kelp
            || v == Voxel::KelpPlant
            || v == Voxel::BullKelp
            || v == Voxel::BullKelpPlant
        {
            if push_removed(world, modifications, kelp_up_pos, &mut broken, edited_out) {
                kelp_up_pos += IVec3::Y;
            } else {
                break;
            }
        } else {
            break;
        }
    }

    // If block directly below this was a kelp plant, it is now the top tip
    let kelp_below_pos = block_pos - IVec3::Y;
    if let Some(v) = world.get_voxel(kelp_below_pos) {
        if v == Voxel::KelpPlant {
            world.set_voxel(kelp_below_pos, Voxel::Kelp);
            modifications.record(kelp_below_pos, Voxel::Kelp);
            edited_out.push(kelp_below_pos);
        } else if v == Voxel::BullKelpPlant {
            world.set_voxel(kelp_below_pos, Voxel::BullKelp);
            modifications.record(kelp_below_pos, Voxel::BullKelp);
            edited_out.push(kelp_below_pos);
        }
    }

    // Cave vines hanging below this block (cascade downwards)
    let mut vine_down_pos = block_pos - IVec3::Y;
    while let Some(v) = world.get_voxel(vine_down_pos) {
        if v == Voxel::VegeCaveVines || v == Voxel::VegeCaveVinesPlant {
            if push_removed(world, modifications, vine_down_pos, &mut broken, edited_out) {
                vine_down_pos -= IVec3::Y;
            } else {
                break;
            }
        } else {
            break;
        }
    }

    // Speleothems cascading downwards (hanging stalactites losing support)
    let mut speleo_down_pos = block_pos - IVec3::Y;
    while let Some(v) = world.get_voxel(speleo_down_pos) {
        if v.is_speleothem() {
            let has_floor_support = {
                let mut check = speleo_down_pos - IVec3::Y;
                let mut supported = false;
                while let Some(nv) = world.get_voxel(check) {
                    if nv == v {
                        check -= IVec3::Y;
                    } else {
                        supported = nv.is_solid_opaque();
                        break;
                    }
                }
                supported
            };
            if !has_floor_support
                && push_removed(
                    world,
                    modifications,
                    speleo_down_pos,
                    &mut broken,
                    edited_out,
                )
            {
                speleo_down_pos -= IVec3::Y;
            } else {
                break;
            }
        } else {
            break;
        }
    }

    // Speleothems cascading upwards (standing stalagmites losing support)
    let mut speleo_up_pos = block_pos + IVec3::Y;
    while let Some(v) = world.get_voxel(speleo_up_pos) {
        if v.is_speleothem() {
            let has_ceil_support = {
                let mut check = speleo_up_pos + IVec3::Y;
                let mut supported = false;
                while let Some(nv) = world.get_voxel(check) {
                    if nv == v {
                        check += IVec3::Y;
                    } else {
                        supported = nv.is_solid_opaque();
                        break;
                    }
                }
                supported
            };
            if !has_ceil_support
                && push_removed(world, modifications, speleo_up_pos, &mut broken, edited_out)
            {
                speleo_up_pos += IVec3::Y;
            } else {
                break;
            }
        } else {
            break;
        }
    }

    // If block directly above this was a cave vines plant, it is now the bottom tip
    let vine_above_pos = block_pos + IVec3::Y;
    if let Some(Voxel::VegeCaveVinesPlant) = world.get_voxel(vine_above_pos) {
        world.set_voxel(vine_above_pos, Voxel::VegeCaveVines);
        modifications.record(vine_above_pos, Voxel::VegeCaveVines);
        edited_out.push(vine_above_pos);
    }

    // 2. Wall torches and directional 6-face crystal clusters / coral fans attached to this block:
    // Above (+Y): floor-mounted crystal cluster or coral fan (orientation 0)
    let above_pos = block_pos + IVec3::Y;
    if let Some(v) = world.get_voxel(above_pos)
        && (v.is_crystal_cluster() || v.is_coral_fan())
    {
        let (s, o) = world.get_shape(above_pos);
        if s == BlockShape::CrossBillboard && o == 0 {
            push_removed(world, modifications, above_pos, &mut broken, edited_out);
        }
    }

    // Below (-Y): ceiling-mounted crystal cluster or coral fan (orientation 1)
    let below_pos = block_pos - IVec3::Y;
    if let Some(v) = world.get_voxel(below_pos)
        && (v.is_crystal_cluster() || v.is_coral_fan())
    {
        let (s, o) = world.get_shape(below_pos);
        if s == BlockShape::CrossBillboard && o == 1 {
            push_removed(world, modifications, below_pos, &mut broken, edited_out);
        }
    }

    // South neighbor (+Z) has torch (orientation 1) or crystal cluster/coral fan (orientation 2)
    let south_pos = block_pos + IVec3::Z;
    if let Some(v) = world.get_voxel(south_pos) {
        let (s, o) = world.get_shape(south_pos);
        if (v.is_torch() && s == BlockShape::Torch && o == 1)
            || ((v.is_crystal_cluster() || v.is_coral_fan())
                && s == BlockShape::CrossBillboard
                && o == 2)
        {
            push_removed(world, modifications, south_pos, &mut broken, edited_out);
        }
    }

    // North neighbor (-Z) has torch (orientation 2) or crystal cluster/coral fan (orientation 3)
    let north_pos = block_pos - IVec3::Z;
    if let Some(v) = world.get_voxel(north_pos) {
        let (s, o) = world.get_shape(north_pos);
        if (v.is_torch() && s == BlockShape::Torch && o == 2)
            || ((v.is_crystal_cluster() || v.is_coral_fan())
                && s == BlockShape::CrossBillboard
                && o == 3)
        {
            push_removed(world, modifications, north_pos, &mut broken, edited_out);
        }
    }

    // East neighbor (+X) has torch (orientation 3) or crystal cluster/coral fan (orientation 4)
    let east_pos = block_pos + IVec3::X;
    if let Some(v) = world.get_voxel(east_pos) {
        let (s, o) = world.get_shape(east_pos);
        if (v.is_torch() && s == BlockShape::Torch && o == 3)
            || ((v.is_crystal_cluster() || v.is_coral_fan())
                && s == BlockShape::CrossBillboard
                && o == 4)
        {
            push_removed(world, modifications, east_pos, &mut broken, edited_out);
        }
    }

    // West neighbor (-X) has torch (orientation 4) or crystal cluster/coral fan (orientation 5)
    let west_pos = block_pos - IVec3::X;
    if let Some(v) = world.get_voxel(west_pos) {
        let (s, o) = world.get_shape(west_pos);
        if (v.is_torch() && s == BlockShape::Torch && o == 4)
            || ((v.is_crystal_cluster() || v.is_coral_fan())
                && s == BlockShape::CrossBillboard
                && o == 5)
        {
            push_removed(world, modifications, west_pos, &mut broken, edited_out);
        }
    }

    broken
}

pub fn place_block(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    block_pos: IVec3,
    voxel: Voxel,
) -> Vec<IVec3> {
    if let Some(top_partner) = voxel.double_tall_top_partner() {
        let top_pos = block_pos + IVec3::Y;
        let Some(above_voxel) = world.get_voxel(top_pos) else {
            return Vec::new();
        };
        if !above_voxel.is_empty() && !above_voxel.is_fluid() {
            return Vec::new();
        }

        if place_voxel(world, modifications, block_pos, voxel) {
            if place_voxel(world, modifications, top_pos, top_partner) {
                return vec![block_pos, top_pos];
            } else {
                remove_voxel(world, modifications, block_pos);
                return Vec::new();
            }
        }
        return Vec::new();
    }

    if place_voxel(world, modifications, block_pos, voxel) {
        vec![block_pos]
    } else {
        Vec::new()
    }
}
