pub mod edit;
pub mod world_ops;

use edit::*;
use world_ops::remove_block_detailed;
pub use world_ops::{place_block, place_voxel, remove_block, remove_voxel};

use bevy::prelude::*;

use super::targeting::{CurrentTarget, TargetingSet};
use crate::{
    menu::MenuState,
    player::{GameMode, InspectorInteraction, hotbar::Hotbar},
    simulation::{fluid::FluidUpdateQueue, lighting::VoxelLightRegistry},
    world::{ChunkStreamingQueues, Voxel, VoxelWorld, WorldModificationStore},
};

pub(super) const HOLD_DELAY: f32 = 0.25;
pub(super) const REPEAT_INTERVAL: f32 = 0.16;

pub(super) type WorldEditResources<'w> = (
    ResMut<'w, VoxelWorld>,
    ResMut<'w, WorldModificationStore>,
    ResMut<'w, VoxelLightRegistry>,
    ResMut<'w, ChunkStreamingQueues>,
);

pub(super) type OptionalInteractionParams<'w> = (
    Option<ResMut<'w, FluidUpdateQueue>>,
    Option<Res<'w, State<MenuState>>>,
    Option<Res<'w, InspectorInteraction>>,
    Option<ResMut<'w, crate::map::MapCache>>,
    Option<Res<'w, crate::player::FreeCamState>>,
    Option<Res<'w, crate::generation::TerrainGenerator>>,
    Option<ResMut<'w, crate::environment::WorldParticleBurstQueue>>,
    Option<Res<'w, crate::entities::TargetedMob>>,
);

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectedVoxel(pub Option<Voxel>);

impl Default for SelectedVoxel {
    fn default() -> Self {
        Self(Some(Voxel::ToolCopperPickaxe))
    }
}

#[derive(Resource, Default, Clone, Copy, Debug)]
pub struct BlockBreakingState {
    pub target: Option<IVec3>,
    pub progress: f32,
}

#[derive(Default)]
pub(super) struct HoldActionState {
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
pub(super) struct InteractionState {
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

pub(super) fn pick_targeted_voxel(
    (game_mode, current_target): (Res<GameMode>, Res<CurrentTarget>),
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    control_settings: Option<Res<crate::core::ControlSettings>>,
    (menu_state, inspector, free_cam): (
        Option<Res<State<MenuState>>>,
        Option<Res<InspectorInteraction>>,
        Option<Res<crate::player::FreeCamState>>,
    ),
    targeted_mob: Option<Res<crate::entities::TargetedMob>>,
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

    // In Creative mode, picking a targeted mob equips its summoning miniature directly.
    if *game_mode == GameMode::Creative
        && let Some(mob_hit) = targeted_mob.as_deref().and_then(|t| t.hit)
    {
        let block_dist = current_target
            .hit
            .map_or(f32::INFINITY, |t| t.hit_distance);
        if mob_hit.distance <= block_dist + 0.12
            && let Some(spawner_voxel) = Voxel::from_mob_kind(mob_hit.kind)
        {
            if let Some(mut hotbar) = hotbar {
                pick_voxel_creative(&mut hotbar, &mut selected, spawner_voxel);
            } else {
                selected.0 = Some(spawner_voxel);
            }
            info!("Picked mob miniature: {}", spawner_voxel.label());
            return;
        }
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

    let (_, hit_orient) = world.get_shape(target.block_origin);
    let pick_voxel = voxel
        .resolve_placed_bucket_item(hit_orient)
        .or_else(|| voxel.resolve_potted_plant(hit_orient))
        .unwrap_or_else(|| {
            voxel
                .double_tall_bottom_partner()
                .unwrap_or(voxel)
                .canonical_item_voxel()
        });

    if *game_mode == GameMode::Survival {
        if let Some(mut hotbar) = hotbar {
            pick_voxel_survival(
                &mut hotbar,
                player_inv.as_deref_mut(),
                &mut selected,
                pick_voxel,
            );
        }
        return;
    }

    if let Some(mut hotbar) = hotbar {
        pick_voxel_creative(&mut hotbar, &mut selected, pick_voxel);
    } else {
        selected.0 = Some(pick_voxel);
    }

    info!("Selected voxel: {}", pick_voxel.label());
}

/// Smart Creative pick-block:
/// 1. If already in hotbar, switch active slot to it without duplicating.
/// 2. Else if active slot is empty, place it there.
/// 3. Else if another hotbar slot is empty, place it in the first empty slot and select it.
/// 4. Else (all 9 occupied), replace the active slot.
pub fn pick_voxel_creative(hotbar: &mut Hotbar, selected: &mut SelectedVoxel, voxel: Voxel) {
    if let Some(existing_idx) = hotbar.slots.iter().position(|&s| s == Some(voxel)) {
        hotbar.active_slot = existing_idx;
        hotbar.counts[existing_idx] = hotbar.counts[existing_idx].max(1);
    } else if hotbar.slots[hotbar.active_slot].is_none() {
        let active = hotbar.active_slot;
        hotbar.slots[active] = Some(voxel);
        hotbar.counts[active] = voxel.max_stack_size();
        hotbar.durabilities[active] = None;
    } else if let Some(empty_idx) = hotbar.slots.iter().position(|s| s.is_none()) {
        hotbar.slots[empty_idx] = Some(voxel);
        hotbar.counts[empty_idx] = voxel.max_stack_size();
        hotbar.durabilities[empty_idx] = None;
        hotbar.active_slot = empty_idx;
    } else {
        let active = hotbar.active_slot;
        hotbar.slots[active] = Some(voxel);
        hotbar.counts[active] = voxel.max_stack_size();
        hotbar.durabilities[active] = None;
    }
    selected.0 = Some(voxel);
}

/// Smart Survival pick-block:
/// 1. If already in hotbar, switch active slot to it.
/// 2. Else if found in unlocked inventory slots, swap into the active slot (if empty),
///    or the first empty hotbar slot (switching active slot there), or active slot if all 9 are full.
pub fn pick_voxel_survival(
    hotbar: &mut Hotbar,
    player_inv: Option<&mut crate::player::PlayerInventory>,
    selected: &mut SelectedVoxel,
    voxel: Voxel,
) {
    if let Some(hb_idx) = hotbar.slots.iter().position(|&s| s == Some(voxel)) {
        hotbar.active_slot = hb_idx;
        selected.0 = Some(voxel);
    } else if let Some(inv) = player_inv {
        let limit = inv
            .unlocked_slots
            .min(crate::player::inventory::PLAYER_INVENTORY_SLOTS);
        if let Some(inv_idx) = inv.slots[..limit].iter().position(|&s| s == Some(voxel)) {
            let target_slot = if hotbar.slots[hotbar.active_slot].is_none() {
                hotbar.active_slot
            } else if let Some(empty_idx) = hotbar.slots.iter().position(|s| s.is_none()) {
                hotbar.active_slot = empty_idx;
                empty_idx
            } else {
                hotbar.active_slot
            };
            std::mem::swap(&mut hotbar.slots[target_slot], &mut inv.slots[inv_idx]);
            std::mem::swap(&mut hotbar.counts[target_slot], &mut inv.counts[inv_idx]);
            std::mem::swap(
                &mut hotbar.durabilities[target_slot],
                &mut inv.durabilities[inv_idx],
            );
            selected.0 = Some(voxel);
        }
    }
}
