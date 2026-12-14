pub mod animation;
pub mod box_builder;
pub mod setup;

pub(crate) use animation::{
    build_head_mesh, build_left_arm_mesh, build_left_leg_mesh, build_right_arm_mesh,
    build_right_leg_mesh, build_torso_mesh,
};
use animation::*;
use box_builder::*;
pub use setup::{setup_player_model, sync_player_race_materials};
use setup::sync_held_item_meshes;


use bevy::prelude::*;

use crate::{
    gameplay::feedback::{BlockBreakEvent, BlockPlaceEvent},
    menu::MenuState,
    world::Voxel,
};

use super::{
    InspectorInteraction, PLAYER_HEIGHT,
};

pub(crate) const PIXEL_SCALE: f32 = PLAYER_HEIGHT / 32.0; // 0.05625m per pixel -> 32 pixels = 1.8m


#[derive(Component)]
pub struct PlayerModelRoot;

#[derive(Component)]
pub struct PlayerHead;

#[derive(Component)]
pub struct PlayerTorso;

#[derive(Component)]
pub struct PlayerLeftArm;

#[derive(Component)]
pub struct PlayerRightArm;

#[derive(Component)]
pub struct PlayerLeftLeg;

#[derive(Component)]
pub struct PlayerRightLeg;

#[derive(Component)]
pub struct PlayerThirdPersonHeldItem;

#[derive(Component)]
pub struct PlayerLeftArmHeldItem;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayerLimb {
    Head,
    Torso,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
}

#[derive(Component, Default)]
pub struct PlayerAnimState {
    pub walk_cycle: f32,
    pub swim_cycle: f32,
    pub body_yaw: f32,
}

#[derive(Resource)]
pub struct PlayerHandAnimState {
    /// Mining / attack swing progress [0.0 .. 1.0], 0.0 = idle
    pub swing_timer: f32,
    pub is_swinging: bool,
    /// Placement dip/recoil progress [0.0 .. 1.0]
    pub place_recoil: f32,
    /// Equip raise progress [0.0 .. 1.0], 1.0 = fully raised
    pub equip_progress: f32,
    pub last_voxel: Option<Voxel>,
    pub last_slot: usize,
    pub displayed_voxel: Option<Voxel>,
    pub displayed_left_voxel: Option<Voxel>,
    pub mesh_initialized: bool,
    pub left_mesh_initialized: bool,
}

impl Default for PlayerHandAnimState {
    fn default() -> Self {
        Self {
            swing_timer: 0.0,
            is_swinging: false,
            place_recoil: 0.0,
            equip_progress: 1.0,
            last_voxel: None,
            last_slot: 0,
            displayed_voxel: None,
            displayed_left_voxel: None,
            mesh_initialized: false,
            left_mesh_initialized: false,
        }
    }
}

pub struct PlayerModelPlugin;

impl Plugin for PlayerModelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerHandAnimState>()
            .add_observer(on_block_break_hand_swing)
            .add_observer(on_block_place_hand_recoil)
            .add_systems(Startup, setup_player_model)
            .add_systems(
                Update,
                (
                    sync_player_race_materials,
                    trigger_hand_swing_on_click,
                    sync_held_item_meshes,
                    update_player_model.after(crate::player::PlayerSet::Movement),
                )
                    .chain(),
            );
    }
}

pub(super) fn on_block_break_hand_swing(
    _event: On<BlockBreakEvent>,
    mut hand_anim: ResMut<PlayerHandAnimState>,
) {
    hand_anim.is_swinging = true;
    hand_anim.swing_timer = 0.0;
}

pub(super) fn on_block_place_hand_recoil(
    _event: On<BlockPlaceEvent>,
    mut hand_anim: ResMut<PlayerHandAnimState>,
) {
    hand_anim.place_recoil = 1.0;
    if !hand_anim.is_swinging {
        hand_anim.is_swinging = true;
        hand_anim.swing_timer = 0.0;
    }
}

pub(super) fn trigger_hand_swing_on_click(
    mouse: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    control_settings: Option<Res<crate::core::ControlSettings>>,
    menu_state: Option<Res<State<MenuState>>>,
    inspector: Option<Res<InspectorInteraction>>,
    mut hand_anim: ResMut<PlayerHandAnimState>,
) {
    if menu_state.is_some_and(|s| *s.get() != MenuState::None)
        || inspector.is_some_and(|i| i.active)
    {
        return;
    }

    let primary_just_pressed = control_settings
        .as_ref()
        .map_or(mouse.just_pressed(MouseButton::Left), |c| {
            c.is_action_just_pressed(crate::core::InputAction::PrimaryAction, &keyboard, &mouse)
        });
    let primary_held = control_settings
        .as_ref()
        .map_or(mouse.pressed(MouseButton::Left), |c| {
            c.is_action_pressed(crate::core::InputAction::PrimaryAction, &keyboard, &mouse)
        });

    if primary_just_pressed || (primary_held && !hand_anim.is_swinging) {
        hand_anim.is_swinging = true;
        hand_anim.swing_timer = 0.0;
    }
}

