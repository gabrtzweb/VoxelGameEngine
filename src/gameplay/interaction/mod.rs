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
    (targeted_mob, camera_q): (
        Option<Res<crate::entities::TargetedMob>>,
        Query<&GlobalTransform, With<crate::player::PlayerCamera>>,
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

    // In Creative mode, picking a targeted mob equips its summoning miniature directly.
    if *game_mode == GameMode::Creative
        && let Some(mob_hit) = targeted_mob.as_deref().and_then(|t| t.hit)
    {
        let block_dist = current_target
            .hit
            .and_then(|t| {
                camera_q.single().ok().map(|c| {
                    c.translation()
                        .distance(t.hit_voxel.as_vec3() + Vec3::splat(0.5))
                })
            })
            .unwrap_or(f32::INFINITY);
        if mob_hit.distance <= block_dist + 0.15
            && let Some(spawner_voxel) = Voxel::from_mob_kind(mob_hit.kind)
        {
            selected.0 = Some(spawner_voxel);
            if let Some(mut hotbar) = hotbar {
                let active = hotbar.active_slot;
                hotbar.slots[active] = Some(spawner_voxel);
                hotbar.counts[active] = spawner_voxel.max_stack_size();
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
