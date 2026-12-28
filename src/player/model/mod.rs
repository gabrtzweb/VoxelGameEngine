pub mod animation;
pub mod box_builder;
pub mod equipment;
pub mod setup;

use animation::*;
pub(crate) use animation::{
    build_head_mesh, build_head_mesh_with_helmet, build_left_arm_mesh, build_left_forearm_mesh,
    build_left_leg_mesh, build_left_shin_mesh, build_left_thigh_mesh, build_left_upper_arm_mesh,
    build_right_arm_mesh, build_right_forearm_mesh, build_right_leg_mesh, build_right_shin_mesh,
    build_right_thigh_mesh, build_right_upper_arm_mesh, build_torso_mesh,
};
use box_builder::*;
use setup::sync_held_item_meshes;
pub use setup::{setup_player_model, sync_player_race_materials};

use bevy::prelude::*;

use crate::{
    gameplay::feedback::{BlockBreakEvent, BlockPlaceEvent},
    menu::MenuState,
    world::Voxel,
};

use super::{InspectorInteraction, PLAYER_HEIGHT};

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
pub struct PlayerLeftForearm;

#[derive(Component)]
pub struct PlayerRightArm;

#[derive(Component)]
pub struct PlayerRightForearm;

#[derive(Component)]
pub struct PlayerLeftLeg;

#[derive(Component)]
pub struct PlayerLeftShin;

#[derive(Component)]
pub struct PlayerRightLeg;

#[derive(Component)]
pub struct PlayerRightShin;

#[derive(Component)]
pub struct PlayerThirdPersonHeldItem;

#[derive(Component)]
pub struct PlayerLeftArmHeldItem;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayerLimb {
    Head,
    Torso,
    LeftArm,
    LeftForearm,
    RightArm,
    RightForearm,
    LeftLeg,
    LeftShin,
    RightLeg,
    RightShin,
}

#[derive(Component)]
pub struct PlayerAnimState {
    pub walk_cycle: f32,
    pub swim_cycle: f32,
    pub body_yaw: f32,
    // Smooth state blends [0..1]
    pub move_blend: f32,
    pub sprint_blend: f32,
    pub air_blend: f32,
    pub crouch_blend: f32,
    // Landing spring & airborne tracking
    pub was_grounded: bool,
    pub peak_fall_speed: f32,
    pub land_impact: f32,
    pub land_vel: f32,
    // Alive idle & inertial sway
    pub idle_time: f32,
    pub strafe_tilt: f32,
    pub prev_cam_yaw: f32,
    pub prev_cam_pitch: f32,
    pub has_prev_cam: bool,
    pub sway_yaw: f32,
    pub sway_pitch: f32,
    pub body_yaw_vel: f32,
    pub prev_world_pos: Vec3,
    pub has_prev_world_pos: bool,
}

impl Default for PlayerAnimState {
    fn default() -> Self {
        Self {
            walk_cycle: 0.0,
            swim_cycle: 0.0,
            body_yaw: 0.0,
            move_blend: 0.0,
            sprint_blend: 0.0,
            air_blend: 0.0,
            crouch_blend: 0.0,
            was_grounded: true,
            peak_fall_speed: 0.0,
            land_impact: 0.0,
            land_vel: 0.0,
            idle_time: 0.0,
            strafe_tilt: 0.0,
            prev_cam_yaw: 0.0,
            prev_cam_pitch: 0.0,
            has_prev_cam: false,
            sway_yaw: 0.0,
            sway_pitch: 0.0,
            body_yaw_vel: 0.0,
            prev_world_pos: Vec3::ZERO,
            has_prev_world_pos: false,
        }
    }
}

#[derive(Resource)]
pub struct PlayerHandAnimState {
    /// Mining / attack swing progress [0.0 .. 1.0], 0.0 = idle
    pub swing_timer: f32,
    pub is_swinging: bool,
    pub swing_speed: f32,
    pub is_place_swing: bool,
    /// 3-hit melee / action combo index [0..=2]
    pub combo_step: u8,
    pub combo_reset_timer: f32,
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
            swing_speed: 4.2,
            is_place_swing: false,
            combo_step: 0,
            combo_reset_timer: 0.0,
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

impl PlayerHandAnimState {
    /// Starts a weighty action swing. Non-place swings cycle a 3-step melee combo while chained.
    pub fn trigger_swing(&mut self, is_place: bool) {
        self.is_swinging = true;
        self.swing_timer = 0.0;
        self.is_place_swing = is_place;
        if is_place {
            self.swing_speed = 4.2;
        } else {
            if self.combo_reset_timer > 0.0 {
                self.combo_step = (self.combo_step + 1) % 3;
            } else {
                self.combo_step = 0;
            }
            self.combo_reset_timer = 1.35;
            self.swing_speed = match self.combo_step {
                0 => 2.45,
                1 => 2.60,
                _ => 2.10, // heavier overhead finisher
            };
        }
    }
}

/// Snapshot of the player's animated 3D pose shared with the live Doom-style HUD portrait.
#[derive(Resource, Debug, Clone, Copy)]
pub struct PlayerPoseSnapshot {
    pub torso_rot: Quat,
    pub head_rot: Quat,
    pub left_arm_rot: Quat,
    pub right_arm_rot: Quat,
    pub walk_speed_norm: f32,
    pub is_swimming: bool,
    pub is_crouching: bool,
    pub is_crawling: bool,
    pub is_flying: bool,
    pub swing_phase: f32,
    pub breathe: f32,
    pub left_handed: bool,
}

impl Default for PlayerPoseSnapshot {
    fn default() -> Self {
        Self {
            torso_rot: Quat::IDENTITY,
            head_rot: Quat::IDENTITY,
            left_arm_rot: Quat::IDENTITY,
            right_arm_rot: Quat::IDENTITY,
            walk_speed_norm: 0.0,
            is_swimming: false,
            is_crouching: false,
            is_crawling: false,
            is_flying: false,
            swing_phase: 0.0,
            breathe: 0.0,
            left_handed: false,
        }
    }
}

pub struct PlayerModelPlugin;

impl Plugin for PlayerModelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerHandAnimState>()
            .init_resource::<super::CharacterFaceState>()
            .init_resource::<PlayerPoseSnapshot>()
            .add_observer(on_block_break_hand_swing)
            .add_observer(on_block_place_hand_recoil)
            .add_systems(PreStartup, equipment::init_equipment_render_assets)
            .add_systems(Startup, setup_player_model)
            .add_systems(
                Update,
                (
                    update_character_face_state,
                    sync_player_race_materials,
                    trigger_hand_swing_on_click,
                    sync_held_item_meshes,
                    equipment::sync_equipped_3d_visuals,
                    update_player_model.after(crate::player::PlayerSet::Movement),
                    equipment::animate_equipped_cloaks.after(update_player_model),
                )
                    .chain(),
            );
    }
}

#[allow(clippy::too_many_arguments)]
fn update_character_face_state(
    time: Res<Time>,
    game_mode: Res<super::GameMode>,
    vitals: Option<Res<super::hud::PlayerVitals>>,
    env_status: Option<Res<super::PlayerEnvironmentStatus>>,
    screen_fx: Option<Res<crate::environment::screen_visuals::ScreenVisualsState>>,
    hand_anim: Res<PlayerHandAnimState>,
    mut face_state: ResMut<super::CharacterFaceState>,
    mut blink_timer: Local<f32>,
    mut blink_active: Local<f32>,
    mut rng_state: Local<u64>,
) {
    let dt = time.delta_secs();
    if *rng_state == 0 {
        *rng_state = 0x94D0_49BB_1331_11EB;
    }

    let is_survival = *game_mode == super::GameMode::Survival;
    let (hp_ratio, exhausted, temp) = vitals.as_ref().map_or((1.0, false, 50.0), |v| {
        (
            (v.health / v.max_health.max(1.0)).clamp(0.0, 1.0),
            v.stamina_exhausted,
            v.temperature,
        )
    });

    let injury_tier = if is_survival {
        if hp_ratio >= 0.75 {
            0
        } else if hp_ratio >= 0.50 {
            1
        } else if hp_ratio >= 0.25 {
            2
        } else {
            3
        }
    } else {
        0
    };

    // Periodic natural blink timer (every 3.2 - 5.5s, lasts 0.13s)
    if *blink_active > 0.0 {
        *blink_active = (*blink_active - dt).max(0.0);
    } else {
        *blink_timer -= dt;
        if *blink_timer <= 0.0 {
            *blink_active = 0.13;
            let r = crate::core::FastRng::step_f32(&mut rng_state);
            *blink_timer = 3.2 + r * 2.3;
        }
    }

    let in_pain = screen_fx
        .as_ref()
        .is_some_and(|fx| fx.recent_damage_impulse > 0.15);
    let underwater = env_status
        .as_ref()
        .is_some_and(|e| e.camera_fluid.is_some());

    let expression = if in_pain {
        super::FacialExpression::Pain
    } else if underwater {
        super::FacialExpression::Underwater
    } else if hand_anim.is_swinging {
        super::FacialExpression::Attack
    } else if is_survival && temp < 26.0 {
        super::FacialExpression::Cold
    } else if is_survival && (exhausted || hp_ratio < 0.25) {
        super::FacialExpression::Exhausted
    } else if *blink_active > 0.0 {
        super::FacialExpression::Blink
    } else {
        super::FacialExpression::Neutral
    };

    let next = super::CharacterFaceState {
        expression,
        injury_tier,
    };
    if *face_state != next {
        *face_state = next;
    }
}

pub(super) fn on_block_break_hand_swing(
    _event: On<BlockBreakEvent>,
    mut hand_anim: ResMut<PlayerHandAnimState>,
) {
    hand_anim.trigger_swing(false);
}

pub(super) fn on_block_place_hand_recoil(
    _event: On<BlockPlaceEvent>,
    mut hand_anim: ResMut<PlayerHandAnimState>,
) {
    hand_anim.place_recoil = 1.0;
    if !hand_anim.is_swinging {
        hand_anim.trigger_swing(true);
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
        hand_anim.trigger_swing(false);
    }
}
