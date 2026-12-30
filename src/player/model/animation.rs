use super::*;
use std::f32::consts::PI;

use bevy::prelude::*;

use crate::{menu::MenuState, world::Voxel};

use super::super::{
    CharacterRace, GameMode, PLAYER_HEIGHT, Player, PlayerEnvironmentStatus, PlayerStance,
    SelectedRace,
    controller::{PlayerCamera, PlayerMotion},
};

pub(crate) const PIXEL_SCALE: f32 = PLAYER_HEIGHT / 32.0; // 0.05625m per pixel -> 32 pixels = 1.8m

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum HeldItemStyle {
    BareHand,
    Sword,
    Pickaxe,
    Axe,
    Shovel,
    Torch,
    Food,
    Generic,
}

impl HeldItemStyle {
    fn from_voxel(v: Option<Voxel>) -> Self {
        let Some(v) = v else {
            return Self::BareHand;
        };
        if v.is_torch() {
            return Self::Torch;
        }
        let id = v.id();
        if id.contains("sword") || id.contains("blade") || id.contains("dagger") {
            Self::Sword
        } else if id.contains("pickaxe") {
            Self::Pickaxe
        } else if id.contains("axe") {
            Self::Axe
        } else if id.contains("shovel") {
            Self::Shovel
        } else if id.starts_with("food_") || id.starts_with("drink_") {
            Self::Food
        } else {
            Self::Generic
        }
    }

    fn swing_speed(self, combo_step: u8, is_place: bool) -> f32 {
        if is_place {
            return 3.2;
        }
        match self {
            Self::Sword => match combo_step {
                0 => 1.85,
                1 => 1.95,
                _ => 1.55,
            },
            Self::Pickaxe => 1.65,
            Self::Axe => 1.55,
            Self::Shovel => 1.75,
            Self::BareHand => match combo_step {
                0 => 1.95,
                1 => 2.05,
                _ => 1.70,
            },
            Self::Torch | Self::Food | Self::Generic => 2.15,
        }
    }
}

#[inline]
fn shortest_angle_delta(from: f32, to: f32) -> f32 {
    let diff = (to - from).rem_euclid(2.0 * PI);
    if diff > PI { diff - 2.0 * PI } else { diff }
}

/// Nonlinear, weighty per-tool swing curve with 3 distinct phases:
/// - `0.00..0.22`: clear anticipation wind-up
/// - `0.22..0.48`: decisive cubic-out strike snap into contact
/// - `0.48..1.00`: smooth damped follow-through recovery
///
/// Returns `(arm_euler_xyz, item_extra_euler_xyz, torso_twist_y, elbow_extra_x)`.
/// `hand_sign`: `-1.0` for RightArm (x < 0), `+1.0` for LeftArm (x > 0).
fn compute_action_pose(
    t: f32,
    combo_step: u8,
    style: HeldItemStyle,
    is_place: bool,
    hand_sign: f32,
) -> (Vec3, Vec3, f32, f32) {
    if t <= 0.0001 {
        return (Vec3::ZERO, Vec3::ZERO, 0.0, 0.0);
    }
    let t = t.clamp(0.0, 1.0);

    // Weighty asymmetric impulse: deliberate wind-up (-0.34), crisp strike peak (1.0), smooth settle.
    let wave = if t < 0.22 {
        let u = t / 0.22;
        -0.34 * (u * PI * 0.5).sin()
    } else if t < 0.48 {
        let u = (t - 0.22) / 0.26;
        let ease = 1.0 - (1.0 - u) * (1.0 - u) * (1.0 - u);
        -0.34 + 1.34 * ease
    } else {
        let u = (t - 0.48) / 0.52;
        let settle = 1.0 - u;
        let bounce = (u * PI * 1.2).sin() * 0.05 * settle;
        settle * settle - bounce
    };
    let strike_pulse = if t < 0.22 {
        -(t / 0.22) * 0.45
    } else if t < 0.50 {
        let u = (t - 0.22) / 0.28;
        -0.45 + 1.45 * (1.0 - (1.0 - u) * (1.0 - u))
    } else {
        let u = (t - 0.50) / 0.50;
        (1.0 - u) * (1.0 - u)
    };

    if is_place {
        let dip = (t * PI).sin();
        return (
            Vec3::new(-0.56 * dip, hand_sign * 0.12 * dip, -hand_sign * 0.08 * dip),
            Vec3::new(-0.24 * dip, 0.0, 0.0),
            -hand_sign * 0.06 * dip,
            -0.25 * dip,
        );
    }

    match style {
        HeldItemStyle::Sword => match combo_step {
            // Sweeping diagonal slash
            0 => (
                Vec3::new(
                    -1.05 * wave,
                    -hand_sign * 0.62 * wave,
                    -hand_sign * 0.30 * wave,
                ),
                Vec3::new(
                    -0.42 * wave,
                    hand_sign * 0.22 * wave,
                    -hand_sign * 0.24 * wave,
                ),
                -hand_sign * 0.22 * wave,
                -0.26 * strike_pulse,
            ),
            // Backhand cross-sweep
            1 => (
                Vec3::new(
                    -0.92 * wave,
                    hand_sign * 0.72 * wave,
                    hand_sign * 0.28 * wave,
                ),
                Vec3::new(
                    -0.34 * wave,
                    -hand_sign * 0.26 * wave,
                    hand_sign * 0.26 * wave,
                ),
                hand_sign * 0.22 * wave,
                -0.22 * strike_pulse,
            ),
            // Heavy overhead cleave
            _ => (
                Vec3::new(
                    -1.68 * wave,
                    -hand_sign * 0.10 * wave,
                    -hand_sign * 0.12 * wave,
                ),
                Vec3::new(-0.68 * wave, 0.0, 0.0),
                -hand_sign * 0.16 * wave,
                -0.52 * strike_pulse,
            ),
        },
        HeldItemStyle::Pickaxe => {
            // High overhead mining wind-up -> decisive vertical pick strike
            let lift = if t < 0.30 {
                let u = t / 0.30;
                -1.25 * (u * PI * 0.5).sin()
            } else if t < 0.55 {
                let u = (t - 0.30) / 0.25;
                let ease = u * u * (3.0 - 2.0 * u);
                -1.25 + 1.85 * ease
            } else {
                let u = (t - 0.55) / 0.45;
                0.60 * (1.0 - u) * (1.0 - u)
            };
            (
                Vec3::new(
                    lift,
                    -hand_sign * 0.08 * strike_pulse,
                    -hand_sign * 0.06 * strike_pulse,
                ),
                Vec3::new(-0.48 * strike_pulse, 0.0, 0.0),
                -hand_sign * 0.14 * strike_pulse,
                (-0.72 * (-lift).clamp(0.0, 1.0) + 0.22 * lift.max(0.0)).clamp(-0.95, 0.20),
            )
        }
        HeldItemStyle::Axe => {
            // Wide horizontal lumberjack chop pulling from outside shoulder
            (
                Vec3::new(
                    -0.88 * wave,
                    -hand_sign * 0.85 * wave,
                    -hand_sign * 0.48 * wave,
                ),
                Vec3::new(
                    -0.36 * wave,
                    hand_sign * 0.30 * wave,
                    -hand_sign * 0.22 * wave,
                ),
                -hand_sign * 0.32 * wave,
                -0.38 * strike_pulse,
            )
        }
        HeldItemStyle::Shovel => {
            // Low forward digging thrust & upward earth scoop!
            let scoop = (t * PI).sin();
            let push = if t < 0.45 {
                let u = t / 0.45;
                (u * PI * 0.5).sin()
            } else {
                let u = (t - 0.45) / 0.55;
                1.0 - u * u
            };
            (
                Vec3::new(
                    -0.55 * scoop - 0.28 * push,
                    hand_sign * 0.16 * push,
                    -hand_sign * 0.08 * scoop,
                ),
                Vec3::new(0.42 * push - 0.25 * (1.0 - push) * scoop, 0.0, 0.0),
                -hand_sign * 0.12 * scoop,
                -0.58 * scoop,
            )
        }
        HeldItemStyle::Torch => (
            Vec3::new(-0.45 * wave, -hand_sign * 0.10 * wave, 0.0),
            Vec3::new(-0.18 * wave, 0.0, 0.0),
            -hand_sign * 0.06 * wave,
            -0.18 * strike_pulse,
        ),
        HeldItemStyle::BareHand => match combo_step {
            // Weighty jab
            0 => (
                Vec3::new(
                    -1.18 * wave,
                    -hand_sign * 0.22 * wave,
                    -hand_sign * 0.12 * wave,
                ),
                Vec3::ZERO,
                -hand_sign * 0.22 * wave,
                -0.48 * (1.0 - t).max(0.0) * strike_pulse,
            ),
            // Hook cross
            1 => (
                Vec3::new(
                    -1.05 * wave,
                    hand_sign * 0.46 * wave,
                    hand_sign * 0.22 * wave,
                ),
                Vec3::ZERO,
                hand_sign * 0.24 * wave,
                -0.62 * strike_pulse,
            ),
            // Rising uppercut
            _ => (
                Vec3::new(
                    -1.48 * wave,
                    -hand_sign * 0.08 * wave,
                    -hand_sign * 0.14 * wave,
                ),
                Vec3::ZERO,
                -hand_sign * 0.22 * wave,
                -0.78 * strike_pulse,
            ),
        },
        HeldItemStyle::Food | HeldItemStyle::Generic => (
            Vec3::new(
                -0.92 * wave,
                -hand_sign * 0.22 * wave,
                -hand_sign * 0.08 * wave,
            ),
            Vec3::new(-0.28 * wave, hand_sign * 0.10 * wave, 0.0),
            -hand_sign * 0.10 * wave,
            -0.30 * strike_pulse,
        ),
    }
}

#[allow(clippy::type_complexity)]
pub fn update_player_model(
    time: Res<Time>,
    env_status: Res<PlayerEnvironmentStatus>,
    game_mode: Res<GameMode>,
    (
        selected_race,
        appearance,
        creator_cam,
        local_config,
        free_cam,
        world_session,
        consuming,
        mut diorama_stand_blend,
    ): (
        Option<Res<SelectedRace>>,
        Option<Res<super::super::CharacterAppearance>>,
        Option<Res<crate::menu::race_selection::CharacterCreatorCameraState>>,
        Option<Res<crate::core::LocalConfig>>,
        Option<Res<super::super::FreeCamState>>,
        Option<Res<crate::world::WorldSession>>,
        Option<Res<crate::gameplay::consumables::ConsumingState>>,
        Local<f32>,
    ),
    menu_state: Option<Res<State<MenuState>>>,
    mut hand_anim: ResMut<PlayerHandAnimState>,
    mut pose_snapshot: ResMut<PlayerPoseSnapshot>,
    player: Single<(&Transform, &PlayerMotion), With<Player>>,
    camera: Single<(&PlayerCamera, &Transform), (With<Camera3d>, Without<Player>)>,
    model_root: Single<
        (&mut Transform, &mut PlayerAnimState),
        (
            With<PlayerModelRoot>,
            Without<Player>,
            Without<Camera3d>,
            Without<PlayerLimb>,
        ),
    >,
    mut limbs_query: Query<
        (&PlayerLimb, &mut Transform, Option<&mut Visibility>),
        (
            Without<PlayerModelRoot>,
            Without<Player>,
            Without<Camera3d>,
            Without<PlayerThirdPersonHeldItem>,
            Without<PlayerLeftArmHeldItem>,
        ),
    >,
    mut tp_item_query: Query<
        (&mut Transform, &mut Visibility),
        (
            With<PlayerThirdPersonHeldItem>,
            Without<PlayerLeftArmHeldItem>,
            Without<PlayerLimb>,
            Without<PlayerModelRoot>,
            Without<Player>,
            Without<Camera3d>,
        ),
    >,
    mut left_item_query: Query<
        (&mut Transform, &mut Visibility),
        (
            With<PlayerLeftArmHeldItem>,
            Without<PlayerThirdPersonHeldItem>,
            Without<PlayerLimb>,
            Without<PlayerModelRoot>,
            Without<Player>,
            Without<Camera3d>,
        ),
    >,
) {
    let (player_transform, motion) = player.into_inner();
    let (camera_controller, camera_transform) = camera.into_inner();
    let (mut root_transform, mut anim_state) = model_root.into_inner();

    let race = selected_race.map_or(CharacterRace::Human, |r| r.0);
    let mut props = race.proportions();
    if let Some(ref app) = appearance {
        let (tx, ax, sh) = app.body_build.width_multipliers();
        let gm = app.gender.shoulder_multiplier();
        props.torso_scale.x *= tx * gm;
        props.arm_scale.x *= ax * gm;
        props.arm_scale.z *= ax;
        props.shoulder_spread *= sh * gm;
    }

    let current_menu = menu_state.as_ref().map(|s| *s.get());
    let is_paused = matches!(
        current_menu,
        Some(
            MenuState::Pause
                | MenuState::Settings
                | MenuState::Controls
                | MenuState::MainMenu
                | MenuState::RaceSelection
                | MenuState::Loading
        )
    );
    let in_pregame_menu = matches!(
        current_menu,
        Some(MenuState::MainMenu | MenuState::RaceSelection | MenuState::Loading)
    );

    let delta_seconds = if is_paused {
        0.0
    } else {
        time.delta_secs().min(0.05)
    };

    // Advance hand swing, combo decay, placement recoil, and equip raise animations
    if hand_anim.combo_reset_timer > 0.0 {
        hand_anim.combo_reset_timer = (hand_anim.combo_reset_timer - delta_seconds).max(0.0);
        if hand_anim.combo_reset_timer == 0.0 && !hand_anim.is_swinging {
            hand_anim.combo_step = 0;
        }
    }
    let right_style_pre = HeldItemStyle::from_voxel(hand_anim.displayed_voxel);
    let left_style_pre = HeldItemStyle::from_voxel(hand_anim.displayed_left_voxel);
    let left_handed_pre = local_config.as_ref().is_some_and(|s| s.left_handed);
    let dom_style_pre = if left_handed_pre {
        left_style_pre
    } else {
        right_style_pre
    };
    let effective_swing_speed =
        dom_style_pre.swing_speed(hand_anim.combo_step, hand_anim.is_place_swing);
    if hand_anim.is_swinging {
        hand_anim.swing_timer += delta_seconds * effective_swing_speed;
        if hand_anim.swing_timer >= 1.0 {
            hand_anim.swing_timer = 0.0;
            hand_anim.is_swinging = false;
            hand_anim.is_place_swing = false;
        }
    }
    if hand_anim.place_recoil > 0.0 {
        hand_anim.place_recoil = (hand_anim.place_recoil - delta_seconds * 5.5).max(0.0);
    }
    if hand_anim.equip_progress < 1.0 {
        hand_anim.equip_progress = (hand_anim.equip_progress + delta_seconds * 5.5).min(1.0);
    }

    let swing_t = if hand_anim.is_swinging {
        hand_anim.swing_timer
    } else {
        0.0
    };
    let swing_phase = if hand_anim.is_swinging {
        (swing_t * PI).sin()
    } else {
        0.0
    };

    // Elastic overshoot curve for equip raise (snappy tactile feel)
    let eq_t = hand_anim.equip_progress.clamp(0.0, 1.0);
    let equip_ease = if eq_t < 1.0 {
        let c1 = 1.70158;
        let c3 = c1 + 1.0;
        let m = eq_t - 1.0;
        1.0 + c3 * m * m * m + c1 * m * m
    } else {
        1.0
    };
    let equip_dip_amt = (1.0 - equip_ease).clamp(-0.18, 1.0);

    // 1. First-Person vs Third-Person Visibility:
    let is_third_person = camera_controller.is_third_person();
    let is_free_cam = free_cam.as_ref().is_some_and(|fc| fc.0);
    let is_spectator = *game_mode == GameMode::Spectator;
    let hide_held_items = is_spectator || is_free_cam;
    let should_show_head = is_free_cam || is_third_person;
    let has_right_item = hand_anim.displayed_voxel.is_some();
    let has_left_item = hand_anim.displayed_left_voxel.is_some();
    let left_handed = local_config.as_ref().is_some_and(|s| s.left_handed);

    // Cozy seated/standing campfire pose across ALL pre-game diorama menus
    // (MainMenu, RaceSelection, Settings, Controls, Screenshots).
    // Smoothly stands up in front of the oak bench in Create Character (RaceSelection)
    // and stays cleanly seated on the bench in MainMenu, Settings, Controls, and Screenshots!
    let in_diorama_menu = !world_session.as_ref().is_some_and(|s| s.is_active)
        && matches!(
            current_menu,
            Some(
                MenuState::MainMenu
                    | MenuState::RaceSelection
                    | MenuState::Settings
                    | MenuState::Controls
                    | MenuState::Screenshots
            )
        );
    if in_diorama_menu {
        let dt = time.delta_secs().min(0.05);
        let target_stand = if current_menu == Some(MenuState::RaceSelection) {
            1.0f32
        } else {
            0.0f32
        };
        let step = 1.0 - (-6.0 * dt).exp();
        *diorama_stand_blend += (target_stand - *diorama_stand_blend) * step;
        let sb = diorama_stand_blend.clamp(0.0, 1.0);
        // Smoothstep easing for natural stand-up / sit-down motion
        let s = sb * sb * (3.0 - 2.0 * sb);

        let breathe = (time.elapsed_secs() * 1.8).sin() * 0.028;
        let head_sway = (time.elapsed_secs() * 0.7).sin() * 0.06;

        // Step comfortably forward off the 0.5m oak slab bench onto the grass as the hero stands up
        // Seated (s=0): drop -0.30m so hips rest flush on the 0.5m oak slab; Standing (s=1): -0.48m onto grass!
        let forward_dir = player_transform.rotation * Vec3::Z;
        let stand_offset = forward_dir * (1.18 * s) + Vec3::Y * (-0.30 * (1.0 - s) - 0.48 * s);
        let preview_yaw = creator_cam.as_ref().map_or(0.0, |c| c.preview_yaw_offset);
        root_transform.translation = player_transform.translation + stand_offset;
        root_transform.rotation =
            player_transform.rotation * Quat::from_rotation_y(preview_yaw * s);

        for (_, mut tp_vis) in &mut tp_item_query {
            *tp_vis = Visibility::Hidden;
        }
        for (_, mut lt_vis) in &mut left_item_query {
            *lt_vis = Visibility::Hidden;
        }

        let seat_hip_y = 6.0 * PIXEL_SCALE * props.leg_scale.y;
        let stand_hip_y = 12.0 * PIXEL_SCALE * props.leg_scale.y;
        let hip_y = seat_hip_y + (stand_hip_y - seat_hip_y) * s;
        let hip_x = 2.0 * PIXEL_SCALE * props.torso_scale.x;

        let torso_lean = 0.08 * (1.0 - s);
        let arm_pitch = -0.55 * (1.0 - s) + -0.06 * s;
        let arm_splay = 0.14 * (1.0 - s) + 0.07 * s;
        let leg_pitch = -1.35 * (1.0 - s);
        let leg_splay = 0.10 * (1.0 - s);

        for (limb, mut transform, mut vis) in &mut limbs_query {
            if let Some(ref mut vis) = vis
                && **vis != Visibility::Inherited
            {
                **vis = Visibility::Inherited;
            }
            match limb {
                PlayerLimb::Torso => {
                    transform.scale = props.torso_scale;
                    transform.translation = Vec3::new(0.0, hip_y, 0.0);
                    transform.rotation = Quat::from_rotation_x(torso_lean + breathe * 0.5);
                }
                PlayerLimb::Head => {
                    transform.scale = props.head_scale / props.torso_scale;
                    transform.translation = Vec3::new(0.0, 12.0 * PIXEL_SCALE, 0.0);
                    transform.rotation = Quat::from_rotation_y(head_sway)
                        * Quat::from_rotation_x(0.04 * (1.0 - s) - breathe * 0.4);
                }
                PlayerLimb::LeftArm => {
                    transform.scale = props.arm_scale / props.torso_scale;
                    transform.rotation = Quat::from_rotation_x(arm_pitch + breathe)
                        * Quat::from_rotation_z(arm_splay);
                }
                PlayerLimb::RightArm => {
                    transform.scale = props.arm_scale / props.torso_scale;
                    transform.rotation = Quat::from_rotation_x(arm_pitch - breathe)
                        * Quat::from_rotation_z(-arm_splay);
                }
                PlayerLimb::LeftForearm | PlayerLimb::RightForearm => {
                    transform.translation = Vec3::new(0.0, -6.0 * PIXEL_SCALE, 0.0);
                    transform.rotation = Quat::from_rotation_x(-0.35 * (1.0 - s) - 0.14 * s);
                }
                PlayerLimb::LeftLeg => {
                    transform.scale = props.leg_scale;
                    transform.translation = Vec3::new(hip_x, hip_y, 0.0);
                    transform.rotation =
                        Quat::from_rotation_x(leg_pitch) * Quat::from_rotation_y(leg_splay);
                }
                PlayerLimb::RightLeg => {
                    transform.scale = props.leg_scale;
                    transform.translation = Vec3::new(-hip_x, hip_y, 0.0);
                    transform.rotation =
                        Quat::from_rotation_x(leg_pitch) * Quat::from_rotation_y(-leg_splay);
                }
                PlayerLimb::LeftShin | PlayerLimb::RightShin => {
                    transform.translation = Vec3::new(0.0, -6.0 * PIXEL_SCALE, 0.0);
                    transform.rotation = Quat::from_rotation_x(1.25 * (1.0 - s));
                }
            }
        }
        return;
    }

    if is_free_cam {
        let breathe = (time.elapsed_secs() * 2.0).sin() * 0.025;
        let leg_height = 12.0 * PIXEL_SCALE * props.leg_scale.y;
        let torso_base_rot = match motion.stance {
            PlayerStance::Crouching => Quat::from_rotation_x(0.22),
            PlayerStance::Crawling => Quat::from_rotation_x(1.52),
            PlayerStance::Standing => Quat::IDENTITY,
        };
        for (limb, mut transform, mut vis) in &mut limbs_query {
            match limb {
                PlayerLimb::Head => {
                    if let Some(ref mut vis) = vis
                        && **vis != Visibility::Inherited
                    {
                        **vis = Visibility::Inherited;
                    }
                }
                PlayerLimb::Torso => {
                    if motion.stance == PlayerStance::Standing && !motion.flying {
                        transform.translation = Vec3::new(0.0, leg_height, 0.0);
                    }
                    transform.rotation = torso_base_rot * Quat::from_rotation_x(breathe * 0.6);
                }
                PlayerLimb::LeftArm => {
                    if motion.grounded && motion.stance == PlayerStance::Standing {
                        transform.rotation = Quat::from_rotation_x(breathe);
                    }
                }
                PlayerLimb::RightArm => {
                    if let Some(ref mut vis) = vis
                        && **vis != Visibility::Inherited
                    {
                        **vis = Visibility::Inherited;
                    }
                    if motion.grounded && motion.stance == PlayerStance::Standing {
                        let hold_offset = if has_right_item { -0.35 } else { -0.08 };
                        transform.rotation = Quat::from_rotation_x(hold_offset - breathe);
                    }
                }
                PlayerLimb::LeftForearm
                | PlayerLimb::RightForearm
                | PlayerLimb::LeftLeg
                | PlayerLimb::LeftShin
                | PlayerLimb::RightLeg
                | PlayerLimb::RightShin => {}
            }
        }
        return;
    }

    let right_style = HeldItemStyle::from_voxel(hand_anim.displayed_voxel);
    let left_style = HeldItemStyle::from_voxel(hand_anim.displayed_left_voxel);
    let dominant_style = if left_handed { left_style } else { right_style };
    let dominant_hand_sign = if left_handed { 1.0 } else { -1.0 };
    let (dom_action_euler, dom_item_euler, torso_action_twist, dom_elbow_extra) =
        compute_action_pose(
            swing_t,
            hand_anim.combo_step,
            dominant_style,
            hand_anim.is_place_swing,
            dominant_hand_sign,
        );

    // Update right-arm held item (visible in both 1st and 3rd person) with style-specific grips
    for (mut tp_tf, mut tp_vis) in &mut tp_item_query {
        let target = if !hide_held_items && !in_pregame_menu && has_right_item {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *tp_vis != target {
            *tp_vis = target;
        }
        if !hide_held_items && !in_pregame_menu && has_right_item {
            let extra_rot = if !left_handed {
                Quat::from_euler(
                    EulerRot::XYZ,
                    dom_item_euler.x,
                    dom_item_euler.y,
                    dom_item_euler.z,
                )
            } else {
                Quat::IDENTITY
            };
            let is_extruded_item = hand_anim
                .displayed_voxel
                .is_some_and(|v| crate::gameplay::voxel_item_texture_path(v).is_some());
            if is_extruded_item {
                let (base_pos, base_rot) = match right_style {
                    HeldItemStyle::Torch => (
                        Vec3::new(0.0, -4.4 * PIXEL_SCALE, 5.2 * PIXEL_SCALE),
                        Quat::from_euler(EulerRot::YXZ, 1.57, 0.0, 0.22),
                    ),
                    HeldItemStyle::Sword => (
                        Vec3::new(0.0, -4.6 * PIXEL_SCALE, 5.5 * PIXEL_SCALE),
                        Quat::from_euler(EulerRot::YXZ, -1.57, -0.18, -0.28),
                    ),
                    HeldItemStyle::Food => (
                        Vec3::new(0.0, -3.8 * PIXEL_SCALE, 4.4 * PIXEL_SCALE),
                        Quat::from_euler(EulerRot::YXZ, -1.25, 0.15, -0.10),
                    ),
                    _ => (
                        Vec3::new(0.0, -4.4 * PIXEL_SCALE, 5.2 * PIXEL_SCALE),
                        Quat::from_euler(EulerRot::YXZ, -1.57, 0.0, -0.22),
                    ),
                };
                tp_tf.translation = base_pos;
                tp_tf.rotation = base_rot * extra_rot;
                tp_tf.scale = Vec3::splat(1.0);
            } else {
                tp_tf.translation = Vec3::new(0.0, -4.2 * PIXEL_SCALE, 2.6 * PIXEL_SCALE);
                tp_tf.rotation = Quat::from_euler(EulerRot::YXZ, 0.25, 0.55, 0.0) * extra_rot;
                tp_tf.scale = Vec3::splat(0.82);
            }
        }
    }

    // Update left-arm held item (off-hand in right-handed mode, main hand in left-handed mode)
    for (mut lt_tf, mut lt_vis) in &mut left_item_query {
        let target = if !hide_held_items && !in_pregame_menu && has_left_item {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *lt_vis != target {
            *lt_vis = target;
        }
        if !hide_held_items && !in_pregame_menu && has_left_item {
            let extra_rot = if left_handed {
                Quat::from_euler(
                    EulerRot::XYZ,
                    dom_item_euler.x,
                    dom_item_euler.y,
                    dom_item_euler.z,
                )
            } else {
                Quat::IDENTITY
            };
            let is_extruded_item = hand_anim
                .displayed_left_voxel
                .is_some_and(|v| crate::gameplay::voxel_item_texture_path(v).is_some());
            if is_extruded_item {
                let (base_pos, base_rot) = match left_style {
                    HeldItemStyle::Torch => (
                        Vec3::new(0.0, -4.4 * PIXEL_SCALE, 5.2 * PIXEL_SCALE),
                        Quat::from_euler(EulerRot::YXZ, 1.57, 0.0, 0.22),
                    ),
                    HeldItemStyle::Sword => (
                        Vec3::new(0.0, -4.6 * PIXEL_SCALE, 5.5 * PIXEL_SCALE),
                        Quat::from_euler(EulerRot::YXZ, -1.57, 0.18, 0.28),
                    ),
                    HeldItemStyle::Food => (
                        Vec3::new(0.0, -3.8 * PIXEL_SCALE, 4.4 * PIXEL_SCALE),
                        Quat::from_euler(EulerRot::YXZ, -1.25, -0.15, 0.10),
                    ),
                    _ => (
                        Vec3::new(0.0, -4.4 * PIXEL_SCALE, 5.2 * PIXEL_SCALE),
                        Quat::from_euler(EulerRot::YXZ, -1.57, 0.0, -0.22),
                    ),
                };
                lt_tf.translation = base_pos;
                lt_tf.rotation = base_rot * extra_rot;
                lt_tf.scale = Vec3::splat(1.0);
            } else {
                lt_tf.translation = Vec3::new(0.0, -4.2 * PIXEL_SCALE, 2.6 * PIXEL_SCALE);
                lt_tf.rotation = Quat::from_euler(EulerRot::YXZ, -0.25, 0.55, 0.0) * extra_rot;
                lt_tf.scale = Vec3::splat(0.82);
            }
        }
    }

    // 2. Body Yaw Alignment & Inertial Camera Sway:
    let (_, camera_pitch, _) = camera_transform.rotation.to_euler(EulerRot::YXZ);
    let camera_yaw = camera_controller.yaw;

    if anim_state.has_prev_cam && delta_seconds > 0.0001 {
        let dyaw = shortest_angle_delta(anim_state.prev_cam_yaw, camera_yaw);
        let dpitch = (camera_pitch - anim_state.prev_cam_pitch).clamp(-0.5, 0.5);
        anim_state.sway_yaw = (anim_state.sway_yaw + dyaw * 0.55).clamp(-0.18, 0.18);
        anim_state.sway_pitch = (anim_state.sway_pitch + dpitch * 0.45).clamp(-0.14, 0.14);
    }
    let sway_decay = (-11.0 * delta_seconds).exp();
    anim_state.sway_yaw *= sway_decay;
    anim_state.sway_pitch *= sway_decay;
    anim_state.prev_cam_yaw = camera_yaw;
    anim_state.prev_cam_pitch = camera_pitch;
    anim_state.has_prev_cam = true;

    // Compute true world displacement velocity so Creative flight (which zeroes `motion.velocity`)
    // turns smoothly into EVERY direction (forward, back, left, right, diagonal)!
    let disp_vel = if anim_state.has_prev_world_pos && delta_seconds > 0.0001 {
        (player_transform.translation - anim_state.prev_world_pos) / delta_seconds
    } else {
        Vec3::ZERO
    };
    anim_state.prev_world_pos = player_transform.translation;
    anim_state.has_prev_world_pos = true;
    let eff_vel = if motion.flying {
        disp_vel
    } else {
        motion.velocity
    };

    let h_vel = Vec2::new(eff_vel.x, eff_vel.z);
    let h_speed = h_vel.length();

    let free_orbit_enabled = local_config
        .as_ref()
        .is_some_and(|s| s.third_person_free_orbit);

    let prev_body_yaw = anim_state.body_yaw;
    if !is_third_person {
        anim_state.body_yaw = camera_yaw;
    } else if motion.flying {
        // In Creative flight, always face actual flight direction (or track camera when hovering)!
        if h_speed > 0.20 {
            let target_yaw = (-eff_vel.x).atan2(-eff_vel.z);
            let shortest = shortest_angle_delta(anim_state.body_yaw, target_yaw);
            anim_state.body_yaw += shortest * (1.0 - (-10.0 * delta_seconds).exp());
        } else if !free_orbit_enabled {
            let shortest = shortest_angle_delta(anim_state.body_yaw, camera_yaw);
            anim_state.body_yaw += shortest * (1.0 - (-8.5 * delta_seconds).exp());
        }
    } else if h_speed > 0.15 {
        let target_yaw = (-eff_vel.x).atan2(-eff_vel.z);
        let shortest = shortest_angle_delta(anim_state.body_yaw, target_yaw);
        anim_state.body_yaw += shortest * (1.0 - (-10.0 * delta_seconds).exp());
    } else if !free_orbit_enabled {
        let shortest = shortest_angle_delta(anim_state.body_yaw, camera_yaw);
        if shortest.abs() > 1.05 {
            let adjust = shortest - 1.05 * shortest.signum();
            anim_state.body_yaw += adjust * (1.0 - (-8.0 * delta_seconds).exp());
        }
    }
    if delta_seconds > 0.0001 {
        let yaw_step = shortest_angle_delta(prev_body_yaw, anim_state.body_yaw);
        let target_yaw_vel = (yaw_step / delta_seconds).clamp(-6.0, 6.0);
        anim_state.body_yaw_vel +=
            (target_yaw_vel - anim_state.body_yaw_vel) * (1.0 - (-10.0 * delta_seconds).exp());
    }

    // Smooth locomotion state blends (expressive articulated feel)
    let water_submersion = env_status.submersion;
    let in_deep_water = water_submersion > 0.45;
    // Never blend swim posture with Creative flight underwater!
    let is_swimming = in_deep_water
        && !motion.flying
        && (!motion.grounded || h_speed > 1.2 || motion.velocity.y.abs() > 0.3);
    let is_crawling = motion.stance == PlayerStance::Crawling;
    let is_crouching = motion.stance == PlayerStance::Crouching;

    let blend_fast = 1.0 - (-12.0 * delta_seconds).exp();
    let blend_med = 1.0 - (-8.5 * delta_seconds).exp();
    let move_target = if !is_swimming && !is_crawling && !motion.flying && h_speed > 0.08 {
        (h_speed / 4.2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let sprint_target = if move_target > 0.2 && !is_crouching && h_speed > 5.4 {
        ((h_speed - 5.4) / 2.2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let air_target = if !motion.grounded && !is_swimming && !motion.flying {
        1.0
    } else {
        0.0
    };
    let crouch_target = if is_crouching && !is_swimming {
        1.0
    } else {
        0.0
    };
    anim_state.move_blend += (move_target - anim_state.move_blend) * blend_fast;
    anim_state.sprint_blend += (sprint_target - anim_state.sprint_blend) * blend_med;
    anim_state.air_blend += (air_target - anim_state.air_blend) * blend_fast;
    anim_state.crouch_blend += (crouch_target - anim_state.crouch_blend) * blend_fast;

    // Lateral strafe tilt relative to body heading + banking on rapid turns
    let body_right = Vec2::new(anim_state.body_yaw.cos(), -anim_state.body_yaw.sin());
    let lateral_speed = if !is_third_person {
        h_vel.dot(body_right)
    } else {
        0.0
    };
    let tilt_target =
        ((lateral_speed / 6.0) * 0.65 + anim_state.body_yaw_vel * 0.14).clamp(-1.0, 1.0);
    anim_state.strafe_tilt += (tilt_target - anim_state.strafe_tilt) * blend_med;

    // Critically-damped landing impact spring (squash & dip proportional to fall speed)
    if !motion.grounded && !is_swimming && !motion.flying {
        if motion.velocity.y < 0.0 {
            anim_state.peak_fall_speed = anim_state.peak_fall_speed.max(-motion.velocity.y);
        }
    } else if !anim_state.was_grounded && motion.grounded && !is_swimming && !motion.flying {
        let strength = ((anim_state.peak_fall_speed - 2.2) / 11.0).clamp(0.22, 1.0);
        anim_state.land_vel += strength * 9.5;
        anim_state.peak_fall_speed = 0.0;
    } else {
        anim_state.peak_fall_speed = 0.0;
    }
    anim_state.was_grounded = motion.grounded;

    if delta_seconds > 0.0001 {
        let stiffness = 190.0;
        let damping = 19.0;
        let accel = -stiffness * anim_state.land_impact - damping * anim_state.land_vel;
        anim_state.land_vel += accel * delta_seconds;
        anim_state.land_impact =
            (anim_state.land_impact + anim_state.land_vel * delta_seconds).clamp(-0.25, 1.25);
        if anim_state.land_impact.abs() < 0.001 && anim_state.land_vel.abs() < 0.001 {
            anim_state.land_impact = 0.0;
            anim_state.land_vel = 0.0;
        }
    }

    // Idle curiosity timer (subtle weight-shift and micro-glance when standing still)
    if h_speed < 0.08 && motion.grounded && !is_swimming && !motion.flying {
        anim_state.idle_time += delta_seconds;
    } else {
        anim_state.idle_time = 0.0;
    }

    // Position root at player feet; in 1st person, pull body slightly behind eye line so looking down
    // shows your natural chest front, arms, and legs instead of the flat hollow neck/shoulder top!
    root_transform.translation = player_transform.translation;
    if !is_third_person && !is_swimming && !is_crawling {
        let horiz_fwd = Vec3::new(-camera_yaw.sin(), 0.0, -camera_yaw.cos());
        let down_t = (-camera_pitch / 1.35).clamp(0.0, 1.0);
        root_transform.translation -= horiz_fwd * (0.20 + down_t * 0.14);
    }
    root_transform.rotation = Quat::from_rotation_y(anim_state.body_yaw + PI);
    let jump_stretch =
        if !motion.grounded && !is_swimming && !motion.flying && motion.velocity.y > 1.5 {
            ((motion.velocity.y - 1.5) / 8.0).clamp(0.0, 0.04)
        } else {
            0.0
        };
    let squash_y = (1.0 - anim_state.land_impact * 0.12 + jump_stretch).clamp(0.84, 1.06);
    let squash_xz = (1.0 + anim_state.land_impact * 0.06 - jump_stretch * 0.45).clamp(0.96, 1.09);
    root_transform.scale = Vec3::new(
        props.root_scale.x * squash_xz,
        props.root_scale.y * squash_y,
        props.root_scale.z * squash_xz,
    );

    // 3. Stance Offsets & Base Postures (smoothly blended standing <-> crouching):
    let leg_height = 12.0 * PIXEL_SCALE * props.leg_scale.y;
    let crouch_b = anim_state.crouch_blend;
    let move_b = anim_state.move_blend;
    let sprint_b = anim_state.sprint_blend;
    let air_b = anim_state.air_blend;

    let (mut torso_trans, torso_base_rot, mut leg_y, leg_z, base_head_pitch_offset) = if is_swimming
    {
        let swim_y = (motion.current_eye_height - 3.0 * PIXEL_SCALE) / props.root_scale.y;
        (
            Vec3::new(0.0, swim_y, -12.0 * PIXEL_SCALE),
            Quat::from_rotation_x(1.50),
            swim_y,
            -12.0 * PIXEL_SCALE,
            -1.35,
        )
    } else if is_crawling {
        root_transform.translation += Vec3::Y * 0.05;
        (
            Vec3::new(0.0, 3.5 * PIXEL_SCALE, -12.0 * PIXEL_SCALE),
            Quat::from_rotation_x(1.52),
            3.5 * PIXEL_SCALE,
            -12.0 * PIXEL_SCALE,
            -1.35,
        )
    } else {
        let hy = leg_height * (1.0 - crouch_b) + (7.0 * PIXEL_SCALE * props.leg_scale.y) * crouch_b;
        let hz = -2.0 * PIXEL_SCALE * crouch_b;
        (
            Vec3::new(0.0, hy, hz),
            Quat::from_rotation_x(0.24 * crouch_b),
            hy,
            hz,
            -0.22 * crouch_b,
        )
    };

    // 4. Locomotion / Procedural Cycles (double-bounce + counter-rotation):
    let t_now = time.elapsed_secs();
    let breathe = (t_now * 2.1).sin() * 0.024;
    let breathe_head = ((t_now - 0.35) * 2.1).sin() * 0.018;
    let idle_shift_fade = ((anim_state.idle_time - 0.8) / 1.4).clamp(0.0, 1.0);
    let weight_shift = (t_now * 0.72).sin() * 0.045 * idle_shift_fade;
    let idle_glance_fade = ((anim_state.idle_time - 2.4) / 1.2).clamp(0.0, 1.0);
    let idle_glance = (t_now * 0.43).sin().powi(3)
        * 0.24
        * idle_glance_fade
        * if is_third_person { 1.0 } else { 0.0 };

    if is_swimming {
        anim_state.swim_cycle += delta_seconds * (3.2 + (h_speed * 0.30).min(2.0));
    } else if is_crawling && h_speed > 0.05 {
        anim_state.walk_cycle += h_speed * delta_seconds * 2.2;
    } else if h_speed > 0.05 && motion.grounded {
        // Biomechanically matched stride cadence (eliminates frantic short "running in place" steps!)
        let stride_rate = 1.90 * (1.0 - sprint_b) + 1.42 * sprint_b;
        anim_state.walk_cycle += h_speed * delta_seconds * stride_rate;
    }

    let stride_phase = anim_state.walk_cycle;
    let stride_amp = (0.76 + sprint_b * 0.34) * (1.0 - crouch_b * 0.30);
    let leg_angle = stride_phase.sin() * stride_amp * move_b;
    // Phase-lagged arm swing (-0.22 rad) for relaxed, athletic follow-through
    let arm_swing_phase = (stride_phase - 0.22).sin();
    let arm_amp = (0.68 + sprint_b * 0.36) * (1.0 - crouch_b * 0.32);
    let arm_angle = -arm_swing_phase * arm_amp * move_b;

    // Smooth double-frequency stride bounce (no sharp abs() cusp) + landing dip
    let stride_bounce = if !is_swimming && !is_crawling && !motion.flying {
        ((0.5 - 0.5 * (stride_phase * 2.0).cos()) * (0.015 + 0.030 * sprint_b) * move_b)
            - anim_state.land_impact * 0.11
            - weight_shift.abs() * 0.06
    } else {
        0.0
    };
    torso_trans.y += stride_bounce;
    leg_y += stride_bounce * 0.65;

    // Athletic subtle counter-rotation & minimal lateral roll (kills the hula-hoop wobble!)
    let walk_torso_lean = (0.04 + 0.16 * sprint_b) * move_b + anim_state.land_impact * 0.14;
    let walk_torso_twist = stride_phase.sin() * (0.045 + 0.045 * sprint_b) * move_b;
    let walk_torso_roll = stride_phase.cos() * 0.012 * move_b;

    let swim_stroke = (anim_state.swim_cycle).sin() * 0.78;
    let swim_kick = (anim_state.swim_cycle * 2.0).sin() * 0.50;
    let swim_roll = (anim_state.swim_cycle).sin() * 0.18;
    let crawl_swing = (anim_state.walk_cycle * 1.4).sin() * 0.58;
    let crouch_bend = -0.45 * crouch_b;

    // First-person Punch-style figure-8 stride bob & landing dip baked onto dominant arm
    let fp_bob_x = if !is_third_person {
        stride_phase.cos() * 0.026 * (1.0 + sprint_b * 0.35) * move_b
    } else {
        0.0
    };
    let fp_bob_y = if !is_third_person {
        (0.5 - 0.5 * (stride_phase * 2.0).cos()) * 0.032 * (1.0 + sprint_b * 0.45) * move_b
            + anim_state.land_impact * 0.085
    } else {
        0.0
    };

    // Flight hover oscillation (character stays upright with normal arms)
    let hover = (t_now * 2.8).sin() * 0.08;

    let shoulder_x = 6.0 * PIXEL_SCALE * props.shoulder_spread;
    let hip_x = 2.0 * PIXEL_SCALE * props.hip_spread;
    let fall_t = ((-motion.velocity.y) / 10.0).clamp(0.0, 1.0);
    let air_flutter = (t_now * 9.0).sin() * 0.08 * fall_t;

    // Head tracks camera smoothly in 3P (up to ±0.95 rad relative to body yaw)
    let head_yaw_rel = if is_third_person {
        shortest_angle_delta(anim_state.body_yaw, camera_yaw).clamp(-0.95, 0.95)
    } else {
        0.0
    };

    // Eating & drinking pose state (raises consuming arm right up to the mouth!)
    let (consume_left, consume_right, consume_env, consume_is_drink, consume_progress) =
        if let Some(ref c) = consuming
            && let Some(cv) = c.active_voxel
        {
            let p = c.progress.clamp(0.0, 1.0);
            let env = (p / 0.18).min(1.0) * ((1.0 - p) / 0.15).clamp(0.0, 1.0);
            let is_drink = crate::gameplay::consumables::consumable_spec(cv).is_some_and(|s| {
                s.category == crate::gameplay::consumables::ConsumableCategory::Drink
            });
            let use_left = c.using_offhand ^ left_handed;
            (use_left, !use_left, env, is_drink, p)
        } else {
            (false, false, 0.0, false, 0.0)
        };
    let eat_chew = if !consume_is_drink {
        (t_now * 20.0).sin() * 0.14 * consume_env
    } else {
        0.0
    };
    let drink_sip = if consume_is_drink {
        -0.32 * consume_progress * consume_env
    } else {
        0.0
    };
    let head_consume_pitch = if consume_is_drink {
        -0.28 * consume_env
    } else {
        (t_now * 20.0).sin() * 0.05 * consume_env
    };

    // 5. Update Each Limb Entity (with 2-segment Elbows & Knees):
    let mut active_torso_rot = Quat::IDENTITY;
    for (limb, mut transform, mut vis) in &mut limbs_query {
        match limb {
            PlayerLimb::Torso => {
                transform.translation = torso_trans;
                transform.scale = props.torso_scale;
                if motion.flying {
                    let bank = Quat::from_rotation_z(anim_state.strafe_tilt * 0.12);
                    let gentle_lean = 0.03 * (h_speed / 12.0).min(1.0);
                    transform.rotation =
                        Quat::from_rotation_x(hover * 0.4 + breathe * 0.5 + gentle_lean) * bank;
                } else if is_swimming {
                    transform.rotation = torso_base_rot * Quat::from_rotation_z(swim_roll);
                } else if is_crawling {
                    transform.rotation = torso_base_rot * Quat::from_rotation_z(crawl_swing * 0.14);
                } else {
                    let rot = torso_base_rot
                        * Quat::from_euler(
                            EulerRot::YXZ,
                            walk_torso_twist + torso_action_twist,
                            walk_torso_lean + breathe * 0.55,
                            walk_torso_roll + anim_state.strafe_tilt * 0.12 + weight_shift * 0.5,
                        );
                    transform.rotation = rot;
                }
                active_torso_rot = transform.rotation;
            }
            PlayerLimb::Head => {
                if let Some(ref mut vis) = vis {
                    let target_vis = if should_show_head {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    };
                    if **vis != target_vis {
                        **vis = target_vis;
                    }
                }
                transform.scale = props.head_scale / props.torso_scale;
                transform.translation = Vec3::new(0.0, 12.0 * PIXEL_SCALE, 0.0);
                let look_pitch =
                    (-camera_pitch + base_head_pitch_offset + breathe_head + head_consume_pitch)
                        .clamp(-1.45, 1.45);
                let stabilize_y = -walk_torso_twist * 0.72 - torso_action_twist * 0.65;
                let stabilize_x = -walk_torso_lean * 0.45;
                let stabilize_z = -walk_torso_roll * 0.60 - weight_shift * 0.45;
                transform.rotation = Quat::from_euler(
                    EulerRot::YXZ,
                    head_yaw_rel + stabilize_y + idle_glance,
                    look_pitch + stabilize_x,
                    stabilize_z,
                );
            }
            PlayerLimb::LeftArm => {
                transform.scale = props.arm_scale / props.torso_scale;
                let base_tx = shoulder_x / props.torso_scale.x;
                let sway_x = if left_handed { fp_bob_x } else { 0.0 };
                let sway_y = if left_handed { -fp_bob_y } else { 0.0 };
                transform.translation =
                    Vec3::new(base_tx + sway_x, 12.0 * PIXEL_SCALE + sway_y, 0.0);

                let is_dom = left_handed;
                let equip_dip = if is_dom { equip_dip_amt * 0.36 } else { 0.0 };
                let hold_offset = if has_left_item {
                    match left_style {
                        HeldItemStyle::Torch => -1.05 + equip_dip,
                        HeldItemStyle::Sword => -0.46 + equip_dip,
                        _ => -0.38 + equip_dip,
                    }
                } else {
                    -0.04
                };
                let (act_euler, _, _) = if is_dom {
                    (dom_action_euler, dom_item_euler, torso_action_twist)
                } else {
                    (
                        Vec3::new(swing_phase * 0.22, 0.0, swing_phase * 0.14),
                        Vec3::ZERO,
                        0.0,
                    )
                };
                let sway_rot = if is_dom && !is_third_person {
                    Quat::from_euler(
                        EulerRot::YXZ,
                        -anim_state.sway_yaw,
                        -anim_state.sway_pitch,
                        anim_state.strafe_tilt * 0.08,
                    )
                } else {
                    Quat::IDENTITY
                };
                let act_q = Quat::from_euler(EulerRot::XYZ, act_euler.x, act_euler.y, act_euler.z);

                let target_rot = if consume_left && consume_env > 0.001 {
                    Quat::from_euler(
                        EulerRot::YXZ,
                        -0.52 * consume_env,
                        -1.18 * consume_env + eat_chew * 0.25 + drink_sip * 0.5,
                        0.12 * consume_env,
                    )
                } else if is_swimming {
                    Quat::from_rotation_x(swim_stroke - 0.32)
                        * Quat::from_rotation_z(0.35 + swim_stroke.abs() * 0.32)
                        * act_q
                } else if is_crawling {
                    let cs = if h_speed > 0.05 { crawl_swing } else { -0.12 };
                    Quat::from_rotation_x(1.52 + cs) * Quat::from_rotation_z(0.22) * act_q
                } else if motion.flying {
                    let x = breathe * 0.6 + hold_offset;
                    let z = 0.08 + hover.abs() * 0.4;
                    Quat::from_rotation_x(x) * Quat::from_rotation_z(z) * sway_rot * act_q
                } else {
                    let swing_mult = if has_left_item { 0.16 } else { 1.0 };
                    let ground_x = -arm_angle * swing_mult + breathe * (1.0 - move_b) + hold_offset;
                    let ground_z = 0.06 + (1.0 - move_b) * weight_shift * 0.25 + sprint_b * 0.08;
                    let air_x = -0.28 - fall_t * 0.55 + hold_offset * 0.55;
                    let air_z = 0.38 + fall_t * 0.25 + air_flutter;
                    let x = ground_x * (1.0 - air_b) + air_x * air_b;
                    let z = ground_z * (1.0 - air_b) + air_z * air_b;
                    Quat::from_rotation_x(x) * Quat::from_rotation_z(z) * sway_rot * act_q
                };
                let blend = if (hand_anim.is_swinging && is_dom) || consume_left {
                    1.0
                } else {
                    1.0 - (-16.0 * delta_seconds).exp()
                };
                transform.rotation = transform.rotation.slerp(target_rot, blend);
            }
            PlayerLimb::LeftForearm => {
                transform.translation = Vec3::new(0.0, -6.0 * PIXEL_SCALE, 0.0);
                let is_dom = left_handed;
                let elbow_x = if consume_left && consume_env > 0.001 {
                    -1.15 * consume_env + eat_chew + drink_sip
                } else if is_swimming {
                    -0.38 - swim_stroke.max(0.0) * 0.55
                } else if is_crawling {
                    -0.55 - crawl_swing.max(0.0) * 0.35
                } else if motion.flying {
                    let hold_bend = if has_left_item {
                        match left_style {
                            HeldItemStyle::Torch => -0.48,
                            HeldItemStyle::Sword => -0.34,
                            _ => -0.28,
                        }
                    } else {
                        0.0
                    };
                    let action_bend = if is_dom && hand_anim.is_swinging {
                        dom_elbow_extra
                    } else {
                        0.0
                    };
                    (-0.14 - hover.abs() * 0.35 + hold_bend + action_bend).clamp(-1.55, -0.04)
                } else {
                    let hold_bend = if has_left_item {
                        match left_style {
                            HeldItemStyle::Torch => -0.48,
                            HeldItemStyle::Sword => -0.34,
                            _ => -0.28,
                        }
                    } else {
                        0.0
                    };
                    let stride_bend = (-arm_angle).max(0.0) * (0.45 + sprint_b * 0.48) * move_b;
                    let action_bend = if is_dom && hand_anim.is_swinging {
                        dom_elbow_extra
                    } else {
                        0.0
                    };
                    (-0.14 - crouch_b * 0.30 - stride_bend - air_b * 0.25 + hold_bend + action_bend)
                        .clamp(-1.55, -0.04)
                };
                let target_rot = Quat::from_rotation_x(elbow_x);
                let blend = if (hand_anim.is_swinging && is_dom) || consume_left {
                    1.0
                } else {
                    1.0 - (-16.0 * delta_seconds).exp()
                };
                transform.rotation = transform.rotation.slerp(target_rot, blend);
            }
            PlayerLimb::RightArm => {
                if let Some(ref mut vis) = vis {
                    let target_vis = if in_pregame_menu {
                        Visibility::Hidden
                    } else {
                        Visibility::Inherited
                    };
                    if **vis != target_vis {
                        **vis = target_vis;
                    }
                }

                transform.scale = props.arm_scale / props.torso_scale;
                let base_tx = -shoulder_x / props.torso_scale.x;
                let sway_x = if !left_handed { fp_bob_x } else { 0.0 };
                let sway_y = if !left_handed { -fp_bob_y } else { 0.0 };
                transform.translation =
                    Vec3::new(base_tx + sway_x, 12.0 * PIXEL_SCALE + sway_y, 0.0);

                let is_dom = !left_handed;
                let equip_dip = if is_dom { equip_dip_amt * 0.36 } else { 0.0 };
                let hold_offset = if has_right_item {
                    match right_style {
                        HeldItemStyle::Torch => -1.05 + equip_dip,
                        HeldItemStyle::Sword => -0.46 + equip_dip,
                        _ => -0.38 + equip_dip,
                    }
                } else {
                    -0.08
                };
                let (act_euler, _, _) = if is_dom {
                    (dom_action_euler, dom_item_euler, torso_action_twist)
                } else {
                    (
                        Vec3::new(swing_phase * 0.22, 0.0, -swing_phase * 0.14),
                        Vec3::ZERO,
                        0.0,
                    )
                };
                let sway_rot = if is_dom && !is_third_person {
                    Quat::from_euler(
                        EulerRot::YXZ,
                        -anim_state.sway_yaw,
                        -anim_state.sway_pitch,
                        anim_state.strafe_tilt * 0.08,
                    )
                } else {
                    Quat::IDENTITY
                };
                let act_q = Quat::from_euler(EulerRot::XYZ, act_euler.x, act_euler.y, act_euler.z);

                let target_rot = if consume_right && consume_env > 0.001 {
                    Quat::from_euler(
                        EulerRot::YXZ,
                        0.52 * consume_env,
                        -1.18 * consume_env + eat_chew * 0.25 + drink_sip * 0.5,
                        -0.12 * consume_env,
                    )
                } else if is_swimming {
                    Quat::from_rotation_x(swim_stroke - 0.32)
                        * Quat::from_rotation_z(-0.35 - swim_stroke.abs() * 0.32)
                        * act_q
                } else if is_crawling {
                    let cs = if h_speed > 0.05 { -crawl_swing } else { -0.12 };
                    Quat::from_rotation_x(1.52 + cs) * Quat::from_rotation_z(-0.22) * act_q
                } else if motion.flying {
                    let x = -breathe * 0.6 + hold_offset;
                    let z = -0.08 - hover.abs() * 0.4;
                    Quat::from_rotation_x(x) * Quat::from_rotation_z(z) * sway_rot * act_q
                } else {
                    let swing_mult = if has_right_item { 0.16 } else { 0.85 };
                    let ground_x = arm_angle * swing_mult - breathe * (1.0 - move_b) + hold_offset;
                    let ground_z = -0.06 + (1.0 - move_b) * weight_shift * 0.25 - sprint_b * 0.08;
                    let air_x = -0.28 - fall_t * 0.55 + hold_offset * 0.7;
                    let air_z = -0.38 - fall_t * 0.25 - air_flutter;
                    let x = ground_x * (1.0 - air_b) + air_x * air_b;
                    let z = ground_z * (1.0 - air_b) + air_z * air_b;
                    Quat::from_rotation_x(x) * Quat::from_rotation_z(z) * sway_rot * act_q
                };
                let blend = if (hand_anim.is_swinging && is_dom) || consume_right {
                    1.0
                } else {
                    1.0 - (-16.0 * delta_seconds).exp()
                };
                transform.rotation = transform.rotation.slerp(target_rot, blend);
            }
            PlayerLimb::RightForearm => {
                transform.translation = Vec3::new(0.0, -6.0 * PIXEL_SCALE, 0.0);
                let is_dom = !left_handed;
                let elbow_x = if consume_right && consume_env > 0.001 {
                    -1.15 * consume_env + eat_chew + drink_sip
                } else if is_swimming {
                    -0.38 - swim_stroke.max(0.0) * 0.55
                } else if is_crawling {
                    -0.55 - (-crawl_swing).max(0.0) * 0.35
                } else if motion.flying {
                    let hold_bend = if has_right_item {
                        match right_style {
                            HeldItemStyle::Torch => -0.48,
                            HeldItemStyle::Sword => -0.34,
                            _ => -0.28,
                        }
                    } else {
                        0.0
                    };
                    let action_bend = if is_dom && hand_anim.is_swinging {
                        dom_elbow_extra
                    } else {
                        0.0
                    };
                    (-0.14 - hover.abs() * 0.35 + hold_bend + action_bend).clamp(-1.55, -0.04)
                } else {
                    let hold_bend = if has_right_item {
                        match right_style {
                            HeldItemStyle::Torch => -0.48,
                            HeldItemStyle::Sword => -0.34,
                            _ => -0.28,
                        }
                    } else {
                        0.0
                    };
                    let stride_bend = arm_angle.max(0.0) * (0.45 + sprint_b * 0.48) * move_b;
                    let action_bend = if is_dom && hand_anim.is_swinging {
                        dom_elbow_extra
                    } else {
                        0.0
                    };
                    (-0.14 - crouch_b * 0.30 - stride_bend - air_b * 0.25 + hold_bend + action_bend)
                        .clamp(-1.55, -0.04)
                };
                let target_rot = Quat::from_rotation_x(elbow_x);
                let blend = if (hand_anim.is_swinging && is_dom) || consume_right {
                    1.0
                } else {
                    1.0 - (-16.0 * delta_seconds).exp()
                };
                transform.rotation = transform.rotation.slerp(target_rot, blend);
            }
            PlayerLimb::LeftLeg => {
                transform.scale = props.leg_scale;
                transform.translation = Vec3::new(hip_x, leg_y, leg_z);
                let target_rot = if is_swimming {
                    Quat::from_rotation_x(1.50 + swim_kick)
                } else if is_crawling {
                    let cs = if h_speed > 0.05 {
                        -crawl_swing * 0.28
                    } else {
                        0.0
                    };
                    Quat::from_rotation_x(1.52 + cs)
                } else if motion.flying {
                    Quat::from_rotation_x(0.04 + hover * 0.35) * Quat::from_rotation_z(0.03)
                } else {
                    let ground_x = leg_angle + crouch_bend - anim_state.land_impact * 0.34;
                    let ground_z = (1.0 - move_b) * (0.025 + weight_shift * 0.35);
                    let air_x = -0.45 + air_flutter * 0.7;
                    Quat::from_rotation_x(ground_x * (1.0 - air_b) + air_x * air_b)
                        * Quat::from_rotation_z(ground_z * (1.0 - air_b))
                };
                let blend = 1.0 - (-14.0 * delta_seconds).exp();
                transform.rotation = transform.rotation.slerp(target_rot, blend);
            }
            PlayerLimb::LeftShin => {
                transform.translation = Vec3::new(0.0, -6.0 * PIXEL_SCALE, 0.0);
                let knee_x = if is_swimming {
                    0.18 + swim_kick.max(0.0) * 0.65
                } else if is_crawling {
                    0.18 + crawl_swing.max(0.0) * 0.35
                } else if motion.flying {
                    0.08 + hover.max(0.0) * 0.25
                } else {
                    // Biomechanical knee bend during swing-forward recovery, straightening before heel-strike
                    let recovery_bend =
                        (-stride_phase.cos()).max(0.0) * (0.52 + sprint_b * 0.43) * move_b;
                    let ground_k =
                        0.04 + crouch_b * 0.72 + recovery_bend + anim_state.land_impact * 0.68;
                    let air_k = 0.72 - air_flutter.abs() * 0.4;
                    (ground_k * (1.0 - air_b) + air_k * air_b).clamp(0.02, 1.45)
                };
                let blend = 1.0 - (-14.0 * delta_seconds).exp();
                transform.rotation = transform
                    .rotation
                    .slerp(Quat::from_rotation_x(knee_x), blend);
            }
            PlayerLimb::RightLeg => {
                transform.scale = props.leg_scale;
                transform.translation = Vec3::new(-hip_x, leg_y, leg_z);
                let target_rot = if is_swimming {
                    Quat::from_rotation_x(1.50 - swim_kick)
                } else if is_crawling {
                    let cs = if h_speed > 0.05 {
                        crawl_swing * 0.28
                    } else {
                        0.0
                    };
                    Quat::from_rotation_x(1.52 + cs)
                } else if motion.flying {
                    Quat::from_rotation_x(0.08 - hover * 0.35) * Quat::from_rotation_z(-0.03)
                } else {
                    let ground_x = -leg_angle + crouch_bend - anim_state.land_impact * 0.34;
                    let ground_z = (1.0 - move_b) * (-0.025 + weight_shift * 0.35);
                    let air_x = 0.22 - air_flutter * 0.7;
                    Quat::from_rotation_x(ground_x * (1.0 - air_b) + air_x * air_b)
                        * Quat::from_rotation_z(ground_z * (1.0 - air_b))
                };
                let blend = 1.0 - (-14.0 * delta_seconds).exp();
                transform.rotation = transform.rotation.slerp(target_rot, blend);
            }
            PlayerLimb::RightShin => {
                transform.translation = Vec3::new(0.0, -6.0 * PIXEL_SCALE, 0.0);
                let knee_x = if is_swimming {
                    0.18 + (-swim_kick).max(0.0) * 0.65
                } else if is_crawling {
                    0.18 + (-crawl_swing).max(0.0) * 0.35
                } else if motion.flying {
                    0.10 + (-hover).max(0.0) * 0.25
                } else {
                    // Biomechanical knee bend during swing-forward recovery, straightening before heel-strike
                    let recovery_bend =
                        stride_phase.cos().max(0.0) * (0.52 + sprint_b * 0.43) * move_b;
                    let ground_k =
                        0.04 + crouch_b * 0.72 + recovery_bend + anim_state.land_impact * 0.68;
                    let air_k = 0.24 + air_flutter.abs() * 0.4;
                    (ground_k * (1.0 - air_b) + air_k * air_b).clamp(0.02, 1.45)
                };
                let blend = 1.0 - (-14.0 * delta_seconds).exp();
                transform.rotation = transform
                    .rotation
                    .slerp(Quat::from_rotation_x(knee_x), blend);
            }
        }
        match limb {
            PlayerLimb::Torso => pose_snapshot.torso_rot = active_torso_rot,
            PlayerLimb::Head => pose_snapshot.head_rot = transform.rotation,
            PlayerLimb::LeftArm => pose_snapshot.left_arm_rot = transform.rotation,
            PlayerLimb::RightArm => pose_snapshot.right_arm_rot = transform.rotation,
            PlayerLimb::LeftForearm
            | PlayerLimb::RightForearm
            | PlayerLimb::LeftLeg
            | PlayerLimb::LeftShin
            | PlayerLimb::RightLeg
            | PlayerLimb::RightShin => {}
        }
    }
    pose_snapshot.walk_speed_norm = (h_speed / 8.0).clamp(0.0, 1.0);
    pose_snapshot.is_swimming = is_swimming;
    pose_snapshot.is_crouching = motion.stance == PlayerStance::Crouching;
    pose_snapshot.is_crawling = motion.stance == PlayerStance::Crawling;
    pose_snapshot.is_flying = motion.flying;
    pose_snapshot.swing_phase = swing_phase;
    pose_snapshot.breathe = breathe;
    pose_snapshot.left_handed = left_handed;
}

// ---------------------------------------------------------------------------
// Procedural Voxel Humanoid & Race Silhouette Mesh Construction
// ---------------------------------------------------------------------------

pub(crate) fn build_head_mesh(
    race: CharacterRace,
    hair_style: super::super::HairStyle,
    beard_style: super::super::BeardStyle,
) -> Mesh {
    build_head_mesh_with_helmet(race, hair_style, beard_style, false)
}

pub(crate) fn build_head_mesh_with_helmet(
    race: CharacterRace,
    hair_style: super::super::HairStyle,
    beard_style: super::super::BeardStyle,
    wearing_helmet: bool,
) -> Mesh {
    use super::super::{BeardStyle, HairStyle};

    let mut builder = VoxelBoxBuilder::default();
    let s = PIXEL_SCALE;
    let swatch_box_uv = |ox: u32, oy: u32, size_px: Vec3| -> BoxUvFaces {
        let tx = (size_px.x * 2.0).round().clamp(1.0, 16.0) as u32;
        let ty = (size_px.y * 2.0).round().clamp(1.0, 16.0) as u32;
        let tz = (size_px.z * 2.0).round().clamp(1.0, 16.0) as u32;
        BoxUvFaces {
            front: [ox, oy, tx, ty],
            back: [ox, oy, tx, ty],
            right: [ox, oy, tz, ty],
            left: [ox, oy, tz, ty],
            top: [ox, oy, tx, tz],
            bottom: [ox, oy, tx, tz],
        }
    };
    let add_swatch_box =
        |builder: &mut VoxelBoxBuilder, ox: u32, oy: u32, size_px: Vec3, center_px: Vec3| {
            builder.add_box_uv(size_px * s, center_px * s, swatch_box_uv(ox, oy, size_px));
        };

    // Base head: 8x8x8 px (mapped to 16x16 texels per face in the 128x128 atlas!), pivot at neck base
    builder.add_box_uv(
        Vec3::new(8.0 * s, 8.0 * s, 8.0 * s),
        Vec3::new(0.0, 4.0 * s, 0.0),
        BoxUvFaces {
            front: [16, 16, 16, 16],
            back: [48, 16, 16, 16],
            right: [0, 16, 16, 16],
            left: [32, 16, 16, 16],
            top: [16, 0, 16, 16],
            bottom: [32, 0, 16, 16],
        },
    );

    // Racial head geometry (ears, horns, etc. — beard is now modular via BeardStyle!)
    match race {
        CharacterRace::Human => {}
        CharacterRace::Elf => {
            // Long swept-back pointed elven ears on left (+X) and right (-X)
            for sign in [-1.0, 1.0] {
                add_swatch_box(
                    &mut builder,
                    0,
                    96,
                    Vec3::new(1.2, 1.8, 2.2),
                    Vec3::new(sign * 4.5, 4.4, -0.5),
                );
                add_swatch_box(
                    &mut builder,
                    0,
                    96,
                    Vec3::new(1.0, 1.4, 2.8),
                    Vec3::new(sign * 5.2, 5.1, -2.2),
                );
                add_swatch_box(
                    &mut builder,
                    0,
                    96,
                    Vec3::new(0.8, 1.0, 1.8),
                    Vec3::new(sign * 5.7, 5.7, -3.8),
                );
            }
        }
        CharacterRace::Dwarf => {
            // Sturdy Dwarf nose (skin-textured)
            add_swatch_box(
                &mut builder,
                0,
                96,
                Vec3::new(1.8, 1.6, 1.0),
                Vec3::new(0.0, 3.6, 4.2),
            );
        }
    }

    // ---- 3D Voxel Hair Geometry ----
    // When wearing a helmet, suppress crown/forehead/side hair that would clip through the shell,
    // while keeping lower back hair strands for long styles and always rendering beards.
    match hair_style {
        HairStyle::Bald => {}
        HairStyle::ShortCropped => {
            if !wearing_helmet {
                // Crisp layered crown cap + back volume
                add_swatch_box(
                    &mut builder,
                    16,
                    96,
                    Vec3::new(8.7, 1.5, 8.7),
                    Vec3::new(0.0, 7.9, -0.1),
                );
                add_swatch_box(
                    &mut builder,
                    16,
                    96,
                    Vec3::new(8.6, 4.4, 1.1),
                    Vec3::new(0.0, 5.4, -4.1),
                );
                for sign in [-1.0, 1.0] {
                    add_swatch_box(
                        &mut builder,
                        16,
                        96,
                        Vec3::new(0.8, 2.4, 5.4),
                        Vec3::new(sign * 4.15, 6.4, -1.2),
                    );
                }
            }
        }
        HairStyle::Adventurer => {
            if !wearing_helmet {
                // Full tousled crown + swept bangs + side locks
                add_swatch_box(
                    &mut builder,
                    16,
                    96,
                    Vec3::new(8.9, 1.8, 8.9),
                    Vec3::new(0.0, 8.0, -0.1),
                );
                // Swept bangs overhanging upper forehead
                add_swatch_box(
                    &mut builder,
                    16,
                    96,
                    Vec3::new(5.4, 1.5, 1.1),
                    Vec3::new(-1.2, 7.1, 4.15),
                );
                add_swatch_box(
                    &mut builder,
                    16,
                    96,
                    Vec3::new(3.2, 1.9, 1.1),
                    Vec3::new(2.5, 6.8, 4.15),
                );
                // Back volume & layered nape
                add_swatch_box(
                    &mut builder,
                    16,
                    96,
                    Vec3::new(8.8, 6.4, 1.4),
                    Vec3::new(0.0, 4.4, -4.2),
                );
                for sign in [-1.0, 1.0] {
                    add_swatch_box(
                        &mut builder,
                        16,
                        96,
                        Vec3::new(1.0, 4.6, 4.2),
                        Vec3::new(sign * 4.2, 5.2, -1.7),
                    );
                }
            }
        }
        HairStyle::LongFlowing => {
            if !wearing_helmet {
                // Crown + side-parted bangs
                add_swatch_box(
                    &mut builder,
                    16,
                    96,
                    Vec3::new(8.9, 1.7, 8.9),
                    Vec3::new(0.0, 7.95, -0.1),
                );
                for sign in [-1.0, 1.0] {
                    add_swatch_box(
                        &mut builder,
                        16,
                        96,
                        Vec3::new(3.4, 1.6, 1.0),
                        Vec3::new(sign * 2.5, 7.0, 4.1),
                    );
                    add_swatch_box(
                        &mut builder,
                        16,
                        96,
                        Vec3::new(1.1, 9.6, 2.2),
                        Vec3::new(sign * 4.25, 2.6, 1.6),
                    );
                    add_swatch_box(
                        &mut builder,
                        16,
                        96,
                        Vec3::new(1.0, 8.8, 4.2),
                        Vec3::new(sign * 4.25, 3.0, -1.8),
                    );
                }
                add_swatch_box(
                    &mut builder,
                    16,
                    96,
                    Vec3::new(8.8, 11.4, 1.6),
                    Vec3::new(0.0, 1.9, -4.3),
                );
            } else {
                // Lower back curtain emerging cleanly below the helmet rim
                add_swatch_box(
                    &mut builder,
                    16,
                    96,
                    Vec3::new(8.4, 3.4, 1.4),
                    Vec3::new(0.0, -2.0, -4.3),
                );
            }
            add_swatch_box(
                &mut builder,
                16,
                96,
                Vec3::new(7.4, 3.4, 1.4),
                Vec3::new(0.0, -4.2, -4.2),
            );
        }
        HairStyle::HighPonytail => {
            if !wearing_helmet {
                // Sleek crown + side framing wisps + top knot
                add_swatch_box(
                    &mut builder,
                    16,
                    96,
                    Vec3::new(8.7, 1.6, 8.7),
                    Vec3::new(0.0, 7.9, -0.1),
                );
                add_swatch_box(
                    &mut builder,
                    16,
                    96,
                    Vec3::new(8.6, 5.2, 1.1),
                    Vec3::new(0.0, 5.0, -4.1),
                );
                for sign in [-1.0, 1.0] {
                    add_swatch_box(
                        &mut builder,
                        16,
                        96,
                        Vec3::new(0.9, 4.2, 1.6),
                        Vec3::new(sign * 4.15, 5.4, 2.4),
                    );
                }
                add_swatch_box(
                    &mut builder,
                    16,
                    96,
                    Vec3::new(2.8, 2.4, 2.4),
                    Vec3::new(0.0, 6.2, -5.2),
                );
                add_swatch_box(
                    &mut builder,
                    16,
                    96,
                    Vec3::new(3.2, 5.6, 2.2),
                    Vec3::new(0.0, 3.2, -6.1),
                );
            } else {
                // Lower hanging ponytail emerging below the helmet rim
                add_swatch_box(
                    &mut builder,
                    16,
                    96,
                    Vec3::new(2.8, 3.0, 2.0),
                    Vec3::new(0.0, 1.5, -5.9),
                );
            }
            add_swatch_box(
                &mut builder,
                16,
                96,
                Vec3::new(2.4, 3.2, 1.8),
                Vec3::new(0.0, -0.6, -6.2),
            );
        }
        HairStyle::WarriorBun => {
            if !wearing_helmet {
                // Tight sleek crown + top/back samurai warrior bun
                add_swatch_box(
                    &mut builder,
                    16,
                    96,
                    Vec3::new(8.6, 1.5, 8.6),
                    Vec3::new(0.0, 7.85, -0.1),
                );
                add_swatch_box(
                    &mut builder,
                    16,
                    96,
                    Vec3::new(8.5, 4.6, 1.0),
                    Vec3::new(0.0, 5.3, -4.05),
                );
                // Top-back bun volume
                add_swatch_box(
                    &mut builder,
                    16,
                    96,
                    Vec3::new(3.6, 2.8, 3.4),
                    Vec3::new(0.0, 8.4, -3.4),
                );
                add_swatch_box(
                    &mut builder,
                    16,
                    96,
                    Vec3::new(2.4, 1.4, 2.2),
                    Vec3::new(0.0, 9.9, -3.6),
                );
            }
        }
    }

    // ---- 3D Voxel Beard Geometry ----
    match beard_style {
        BeardStyle::None => {}
        BeardStyle::ShortTrim => {
            add_swatch_box(
                &mut builder,
                16,
                96,
                Vec3::new(5.4, 1.0, 0.9),
                Vec3::new(0.0, 2.2, 4.15),
            );
            add_swatch_box(
                &mut builder,
                16,
                96,
                Vec3::new(7.4, 1.8, 1.1),
                Vec3::new(0.0, 0.7, 4.1),
            );
        }
        BeardStyle::Goatee => {
            add_swatch_box(
                &mut builder,
                16,
                96,
                Vec3::new(5.0, 0.9, 0.9),
                Vec3::new(0.0, 2.2, 4.15),
            );
            add_swatch_box(
                &mut builder,
                16,
                96,
                Vec3::new(3.4, 2.4, 1.3),
                Vec3::new(0.0, 0.3, 4.1),
            );
        }
        BeardStyle::FullBeard => {
            add_swatch_box(
                &mut builder,
                16,
                96,
                Vec3::new(7.4, 1.6, 1.5),
                Vec3::new(0.0, 2.2, 4.2),
            );
            add_swatch_box(
                &mut builder,
                16,
                96,
                Vec3::new(8.0, 2.8, 2.0),
                Vec3::new(0.0, 0.4, 3.8),
            );
            add_swatch_box(
                &mut builder,
                16,
                96,
                Vec3::new(6.0, 2.0, 1.7),
                Vec3::new(0.0, -1.6, 3.8),
            );
        }
        BeardStyle::BraidedDwarf => {
            add_swatch_box(
                &mut builder,
                16,
                96,
                Vec3::new(7.6, 1.8, 1.8),
                Vec3::new(0.0, 2.2, 4.3),
            );
            add_swatch_box(
                &mut builder,
                16,
                96,
                Vec3::new(8.2, 3.2, 2.4),
                Vec3::new(0.0, 0.3, 3.8),
            );
            add_swatch_box(
                &mut builder,
                16,
                96,
                Vec3::new(6.6, 3.2, 2.2),
                Vec3::new(0.0, -2.2, 3.8),
            );
            add_swatch_box(
                &mut builder,
                16,
                96,
                Vec3::new(4.4, 2.2, 1.8),
                Vec3::new(0.0, -4.3, 3.8),
            );
        }
    }

    builder.build()
}

pub(crate) fn build_torso_mesh(race: CharacterRace, gender: super::super::CharacterGender) -> Mesh {
    let mut builder = VoxelBoxBuilder::default();
    let s = PIXEL_SCALE;
    let torso_uv = BoxUvFaces {
        front: [40, 40, 16, 24],
        back: [64, 40, 16, 24],
        right: [32, 40, 8, 24],
        left: [56, 40, 8, 24],
        top: [40, 32, 16, 8],
        bottom: [56, 32, 16, 8],
    };
    let _skin_uv = BoxUvFaces::uniform(0, 96, 16, 16);

    // Base torso: 8x12x4 px, pivot at waist (y = 0.0 to 12*scale)
    builder.add_box_uv(
        Vec3::new(8.0 * s, 12.0 * s, 4.0 * s),
        Vec3::new(0.0, 6.0 * s, 0.0),
        torso_uv,
    );

    // Subtle, tasteful voxel feminine chest contour (matches tunic fabric seamlessly)
    if gender == super::super::CharacterGender::Feminine {
        let chest_uv = BoxUvFaces {
            front: [40, 45, 16, 6],
            back: [40, 45, 16, 6],
            right: [36, 45, 4, 6],
            left: [56, 45, 4, 6],
            top: [40, 44, 16, 2],
            bottom: [40, 50, 16, 2],
        };
        builder.add_box_uv(
            Vec3::new(7.4 * s, 2.7 * s, 1.15 * s),
            Vec3::new(0.0, 8.2 * s, 2.40 * s),
            chest_uv,
        );
        // Soft upper bevel transition into upper chest
        builder.add_box_uv(
            Vec3::new(7.2 * s, 0.7 * s, 0.65 * s),
            Vec3::new(0.0, 9.75 * s, 2.15 * s),
            chest_uv,
        );
    }

    let _ = race;
    builder.build()
}

pub(crate) fn build_left_arm_mesh() -> Mesh {
    let mut builder = VoxelBoxBuilder::default();
    builder.add_box_uv(
        Vec3::new(4.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 4.0 * PIXEL_SCALE),
        Vec3::new(0.0, -6.0 * PIXEL_SCALE, 0.0),
        BoxUvFaces {
            front: [72, 104, 8, 24],
            back: [88, 104, 8, 24],
            right: [64, 104, 8, 24],
            left: [80, 104, 8, 24],
            top: [72, 96, 8, 8],
            bottom: [80, 96, 8, 8],
        },
    );
    builder.build()
}

pub(crate) fn build_right_arm_mesh() -> Mesh {
    let mut builder = VoxelBoxBuilder::default();
    builder.add_box_uv(
        Vec3::new(4.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 4.0 * PIXEL_SCALE),
        Vec3::new(0.0, -6.0 * PIXEL_SCALE, 0.0),
        BoxUvFaces {
            front: [88, 40, 8, 24],
            back: [104, 40, 8, 24],
            right: [80, 40, 8, 24],
            left: [96, 40, 8, 24],
            top: [88, 32, 8, 8],
            bottom: [96, 32, 8, 8],
        },
    );
    builder.build()
}

pub(crate) fn build_left_leg_mesh() -> Mesh {
    let mut builder = VoxelBoxBuilder::default();
    builder.add_box_uv(
        Vec3::new(4.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 4.0 * PIXEL_SCALE),
        Vec3::new(0.0, -6.0 * PIXEL_SCALE, 0.0),
        BoxUvFaces {
            front: [40, 104, 8, 24],
            back: [56, 104, 8, 24],
            right: [32, 104, 8, 24],
            left: [48, 104, 8, 24],
            top: [40, 96, 8, 8],
            bottom: [48, 96, 8, 8],
        },
    );
    builder.build()
}

pub(crate) fn build_right_leg_mesh() -> Mesh {
    let mut builder = VoxelBoxBuilder::default();
    builder.add_box_uv(
        Vec3::new(4.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 4.0 * PIXEL_SCALE),
        Vec3::new(0.0, -6.0 * PIXEL_SCALE, 0.0),
        BoxUvFaces {
            front: [8, 40, 8, 24],
            back: [24, 40, 8, 24],
            right: [0, 40, 8, 24],
            left: [16, 40, 8, 24],
            top: [8, 32, 8, 8],
            bottom: [16, 32, 8, 8],
        },
    );
    builder.build()
}

// ---------------------------------------------------------------------------
// Gap-Free Telescoping 2-Segment Articulated Limb Meshes (Elbow & Knee Pivots)
// Each lower segment includes an inset 3.92x1.8x3.92 telescoping plug extending
// upward inside the upper segment so bent elbows/knees NEVER reveal an open gap.
// ---------------------------------------------------------------------------

fn build_upper_limb_mesh(uvs: BoxUvFaces) -> Mesh {
    let mut builder = VoxelBoxBuilder::default();
    builder.add_box_uv(
        Vec3::new(4.0 * PIXEL_SCALE, 6.0 * PIXEL_SCALE, 4.0 * PIXEL_SCALE),
        Vec3::new(0.0, -3.0 * PIXEL_SCALE, 0.0),
        uvs,
    );
    builder.build()
}

fn build_lower_limb_mesh(uvs: BoxUvFaces, plug_uvs: BoxUvFaces) -> Mesh {
    let mut builder = VoxelBoxBuilder::default();
    builder.add_box_uv(
        Vec3::new(4.0 * PIXEL_SCALE, 6.0 * PIXEL_SCALE, 4.0 * PIXEL_SCALE),
        Vec3::new(0.0, -3.0 * PIXEL_SCALE, 0.0),
        uvs,
    );
    // Slightly inset telescoping joint plug (hidden cleanly when straight, seals V-gap when bent!)
    builder.add_box_uv(
        Vec3::new(3.92 * PIXEL_SCALE, 1.8 * PIXEL_SCALE, 3.92 * PIXEL_SCALE),
        Vec3::new(0.0, 0.9 * PIXEL_SCALE, 0.0),
        plug_uvs,
    );
    builder.build()
}

pub(crate) fn build_left_upper_arm_mesh() -> Mesh {
    build_upper_limb_mesh(BoxUvFaces {
        front: [72, 104, 8, 12],
        back: [88, 104, 8, 12],
        right: [64, 104, 8, 12],
        left: [80, 104, 8, 12],
        top: [72, 96, 8, 8],
        bottom: [72, 112, 8, 4],
    })
}

pub(crate) fn build_left_forearm_mesh() -> Mesh {
    build_lower_limb_mesh(
        BoxUvFaces {
            front: [72, 116, 8, 12],
            back: [88, 116, 8, 12],
            right: [64, 116, 8, 12],
            left: [80, 116, 8, 12],
            top: [72, 116, 8, 4],
            bottom: [80, 96, 8, 8],
        },
        BoxUvFaces {
            front: [72, 112, 8, 4],
            back: [88, 112, 8, 4],
            right: [64, 112, 8, 4],
            left: [80, 112, 8, 4],
            top: [72, 112, 8, 4],
            bottom: [72, 112, 8, 4],
        },
    )
}

pub(crate) fn build_right_upper_arm_mesh() -> Mesh {
    build_upper_limb_mesh(BoxUvFaces {
        front: [88, 40, 8, 12],
        back: [104, 40, 8, 12],
        right: [80, 40, 8, 12],
        left: [96, 40, 8, 12],
        top: [88, 32, 8, 8],
        bottom: [88, 48, 8, 4],
    })
}

pub(crate) fn build_right_forearm_mesh() -> Mesh {
    build_lower_limb_mesh(
        BoxUvFaces {
            front: [88, 52, 8, 12],
            back: [104, 52, 8, 12],
            right: [80, 52, 8, 12],
            left: [96, 52, 8, 12],
            top: [88, 52, 8, 4],
            bottom: [96, 32, 8, 8],
        },
        BoxUvFaces {
            front: [88, 48, 8, 4],
            back: [104, 48, 8, 4],
            right: [80, 48, 8, 4],
            left: [96, 48, 8, 4],
            top: [88, 48, 8, 4],
            bottom: [88, 48, 8, 4],
        },
    )
}

pub(crate) fn build_left_thigh_mesh() -> Mesh {
    build_upper_limb_mesh(BoxUvFaces {
        front: [40, 104, 8, 12],
        back: [56, 104, 8, 12],
        right: [32, 104, 8, 12],
        left: [48, 104, 8, 12],
        top: [40, 96, 8, 8],
        bottom: [40, 112, 8, 4],
    })
}

pub(crate) fn build_left_shin_mesh() -> Mesh {
    build_lower_limb_mesh(
        BoxUvFaces {
            front: [40, 116, 8, 12],
            back: [56, 116, 8, 12],
            right: [32, 116, 8, 12],
            left: [48, 116, 8, 12],
            top: [40, 116, 8, 4],
            bottom: [48, 96, 8, 8],
        },
        BoxUvFaces {
            front: [40, 112, 8, 4],
            back: [56, 112, 8, 4],
            right: [32, 112, 8, 4],
            left: [48, 112, 8, 4],
            top: [40, 112, 8, 4],
            bottom: [40, 112, 8, 4],
        },
    )
}

pub(crate) fn build_right_thigh_mesh() -> Mesh {
    build_upper_limb_mesh(BoxUvFaces {
        front: [8, 40, 8, 12],
        back: [24, 40, 8, 12],
        right: [0, 40, 8, 12],
        left: [16, 40, 8, 12],
        top: [8, 32, 8, 8],
        bottom: [8, 48, 8, 4],
    })
}

pub(crate) fn build_right_shin_mesh() -> Mesh {
    build_lower_limb_mesh(
        BoxUvFaces {
            front: [8, 52, 8, 12],
            back: [24, 52, 8, 12],
            right: [0, 52, 8, 12],
            left: [16, 52, 8, 12],
            top: [8, 52, 8, 4],
            bottom: [16, 32, 8, 8],
        },
        BoxUvFaces {
            front: [8, 48, 8, 4],
            back: [24, 48, 8, 4],
            right: [0, 48, 8, 4],
            left: [16, 48, 8, 4],
            top: [8, 48, 8, 4],
            bottom: [8, 48, 8, 4],
        },
    )
}
