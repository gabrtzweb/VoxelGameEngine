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
        mut diorama_stand_blend,
    ): (
        Option<Res<SelectedRace>>,
        Option<Res<super::super::CharacterAppearance>>,
        Option<Res<crate::menu::race_selection::CharacterCreatorCameraState>>,
        Option<Res<crate::core::LocalConfig>>,
        Option<Res<super::super::FreeCamState>>,
        Option<Res<crate::world::WorldSession>>,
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

    let delta_seconds = if is_paused { 0.0 } else { time.delta_secs() };

    // Advance hand swing, placement recoil, and equip raise animations
    if hand_anim.is_swinging {
        hand_anim.swing_timer += delta_seconds * 4.2;
        if hand_anim.swing_timer >= 1.0 {
            hand_anim.swing_timer = 0.0;
            hand_anim.is_swinging = false;
        }
    }
    if hand_anim.place_recoil > 0.0 {
        hand_anim.place_recoil = (hand_anim.place_recoil - delta_seconds * 5.5).max(0.0);
    }
    if hand_anim.equip_progress < 1.0 {
        hand_anim.equip_progress = (hand_anim.equip_progress + delta_seconds * 6.0).min(1.0);
    }

    let swing_phase = if hand_anim.is_swinging {
        (hand_anim.swing_timer * PI).sin()
    } else {
        0.0
    };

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
                PlayerLimb::LeftLeg | PlayerLimb::RightLeg => {}
            }
        }
        return;
    }

    // Update right-arm held item (visible in both 1st and 3rd person)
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
            let is_extruded_item = hand_anim
                .displayed_voxel
                .is_some_and(|v| crate::gameplay::voxel_item_texture_path(v).is_some());
            if is_extruded_item {
                let is_torch = hand_anim.displayed_voxel.is_some_and(Voxel::is_torch);
                tp_tf.translation = Vec3::new(0.0, -10.4 * PIXEL_SCALE, 5.2 * PIXEL_SCALE);
                tp_tf.rotation = if is_torch {
                    Quat::from_euler(EulerRot::YXZ, 1.57, 0.0, 0.22)
                } else {
                    Quat::from_euler(EulerRot::YXZ, -1.57, 0.0, -0.22)
                };
                tp_tf.scale = Vec3::splat(1.0);
            } else {
                tp_tf.translation = Vec3::new(0.0, -10.2 * PIXEL_SCALE, 2.6 * PIXEL_SCALE);
                tp_tf.rotation = Quat::from_euler(EulerRot::YXZ, 0.25, 0.55, 0.0);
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
            let is_extruded_item = hand_anim
                .displayed_left_voxel
                .is_some_and(|v| crate::gameplay::voxel_item_texture_path(v).is_some());
            if is_extruded_item {
                let is_torch = hand_anim.displayed_left_voxel.is_some_and(Voxel::is_torch);
                lt_tf.translation = Vec3::new(0.0, -10.4 * PIXEL_SCALE, 5.2 * PIXEL_SCALE);
                lt_tf.rotation = if is_torch {
                    Quat::from_euler(EulerRot::YXZ, 1.57, 0.0, 0.22)
                } else {
                    Quat::from_euler(EulerRot::YXZ, -1.57, 0.0, -0.22)
                };
                lt_tf.scale = Vec3::splat(1.0);
            } else {
                lt_tf.translation = Vec3::new(0.0, -10.2 * PIXEL_SCALE, 2.6 * PIXEL_SCALE);
                lt_tf.rotation = Quat::from_euler(EulerRot::YXZ, -0.25, 0.55, 0.0);
                lt_tf.scale = Vec3::splat(0.82);
            }
        }
    }

    // 2. Body Yaw Alignment:
    let (_, camera_pitch, _) = camera_transform.rotation.to_euler(EulerRot::YXZ);
    let camera_yaw = camera_controller.yaw;

    let h_vel = Vec2::new(motion.velocity.x, motion.velocity.z);
    let h_speed = h_vel.length();

    let free_orbit_enabled = local_config
        .as_ref()
        .is_some_and(|s| s.third_person_free_orbit);

    if !is_third_person {
        // In first person, body faces directly along camera yaw so looking down shows body centered
        anim_state.body_yaw = camera_yaw;
    } else if h_speed > 0.15 {
        // In third person, body turns smoothly toward movement heading
        let target_yaw = (-motion.velocity.x).atan2(-motion.velocity.z);
        let diff = (target_yaw - anim_state.body_yaw).rem_euclid(2.0 * PI);
        let shortest = if diff > PI { diff - 2.0 * PI } else { diff };
        anim_state.body_yaw += shortest * (1.0 - (-10.0 * delta_seconds).exp());
    } else if !free_orbit_enabled {
        // When stationary (without Free 360° Orbit), keep body aligned within 65 degrees of camera yaw
        let diff = (camera_yaw - anim_state.body_yaw).rem_euclid(2.0 * PI);
        let shortest = if diff > PI { diff - 2.0 * PI } else { diff };
        if shortest.abs() > 1.15 {
            let adjust = shortest - 1.15 * shortest.signum();
            anim_state.body_yaw += adjust * (1.0 - (-8.0 * delta_seconds).exp());
        }
    }

    // Position root at player feet, apply race silhouette scale, and align with world heading
    root_transform.translation = player_transform.translation;
    root_transform.rotation = Quat::from_rotation_y(anim_state.body_yaw + PI);
    root_transform.scale = props.root_scale;

    let water_submersion = env_status.submersion;
    let in_deep_water = water_submersion > 0.45;
    let is_swimming = in_deep_water
        && (!motion.grounded || h_speed > 1.2 || motion.velocity.y.abs() > 0.3 || motion.flying);

    // 3. Stance Offsets & Base Postures:
    let leg_height = 12.0 * PIXEL_SCALE * props.leg_scale.y;
    let (torso_trans, torso_base_rot, leg_y, leg_z, base_head_pitch_offset) = if is_swimming {
        let swim_y = (motion.current_eye_height - 3.0 * PIXEL_SCALE) / props.root_scale.y;
        (
            Vec3::new(0.0, swim_y, -12.0 * PIXEL_SCALE),
            Quat::from_rotation_x(1.50),
            swim_y,
            -12.0 * PIXEL_SCALE,
            -1.35,
        )
    } else {
        match motion.stance {
            PlayerStance::Standing => (
                Vec3::new(0.0, leg_height, 0.0),
                Quat::IDENTITY,
                leg_height,
                0.0,
                0.0,
            ),
            PlayerStance::Crouching => (
                Vec3::new(
                    0.0,
                    7.0 * PIXEL_SCALE * props.leg_scale.y,
                    -2.0 * PIXEL_SCALE,
                ),
                Quat::from_rotation_x(0.22),
                7.0 * PIXEL_SCALE * props.leg_scale.y,
                -2.0 * PIXEL_SCALE,
                -0.22,
            ),
            PlayerStance::Crawling => {
                root_transform.translation += Vec3::Y * 0.05;
                (
                    Vec3::new(0.0, 3.5 * PIXEL_SCALE, -12.0 * PIXEL_SCALE),
                    Quat::from_rotation_x(1.52),
                    3.5 * PIXEL_SCALE,
                    -12.0 * PIXEL_SCALE,
                    -1.35,
                )
            }
        }
    };

    // 4. Locomotion / Procedural Cycles:
    let breathe = (time.elapsed_secs() * 2.0).sin() * 0.02;

    if is_swimming {
        anim_state.swim_cycle += delta_seconds * 4.0;
    } else if motion.stance == PlayerStance::Crawling && h_speed > 0.05 {
        anim_state.walk_cycle += h_speed * delta_seconds * 2.2;
    } else if h_speed > 0.05 {
        anim_state.walk_cycle += h_speed * delta_seconds * 1.7;
    }

    let leg_angle = (anim_state.walk_cycle * 2.0).sin() * 0.65;
    let arm_angle = -(anim_state.walk_cycle * 2.0).sin() * 0.65;
    let swim_stroke = (anim_state.swim_cycle).sin() * 0.7;
    let swim_kick = (anim_state.swim_cycle * 2.0).sin() * 0.45;
    let crawl_swing = (anim_state.walk_cycle * 1.8).sin() * 0.55;

    let crouch_bend = if motion.stance == PlayerStance::Crouching {
        -0.45
    } else {
        0.0
    };

    // Flight animation variables
    let is_flying_fast = motion.flying && h_speed > 5.0;
    let is_flying_up = motion.flying && motion.velocity.y > 1.0;
    let is_flying_down = motion.flying && motion.velocity.y < -1.0;
    let hover = (time.elapsed_secs() * 3.0).sin() * 0.08;

    let shoulder_x = 6.0 * PIXEL_SCALE * props.shoulder_spread;
    let hip_x = 2.0 * PIXEL_SCALE * props.hip_spread;

    // 5. Update Each Limb Entity:
    for (limb, mut transform, mut vis) in &mut limbs_query {
        match limb {
            PlayerLimb::Torso => {
                transform.translation = torso_trans;
                transform.scale = props.torso_scale;
                if motion.flying {
                    if is_flying_fast {
                        let pitch_tilt = (h_speed / 18.0).clamp(0.2, 0.8) * 1.4;
                        transform.rotation = Quat::from_rotation_x(pitch_tilt);
                    } else if is_flying_up {
                        transform.rotation = Quat::from_rotation_x(-0.25);
                    } else if is_flying_down {
                        transform.rotation = Quat::from_rotation_x(0.35);
                    } else {
                        transform.rotation = Quat::from_rotation_x(hover * 0.5);
                    }
                } else {
                    transform.rotation = torso_base_rot * Quat::from_rotation_x(breathe * 0.5);
                }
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
                // Counter-scale torso so head retains its intended racial proportions
                transform.scale = props.head_scale / props.torso_scale;
                transform.translation = Vec3::new(0.0, 12.0 * PIXEL_SCALE, 0.0);
                if motion.flying && is_flying_fast {
                    transform.rotation =
                        Quat::from_rotation_x(-0.8 + camera_pitch.clamp(-0.4, 0.4));
                } else {
                    let look_pitch = (-camera_pitch + base_head_pitch_offset).clamp(-1.45, 1.45);
                    transform.rotation = Quat::from_rotation_x(look_pitch);
                }
            }
            PlayerLimb::LeftArm => {
                transform.scale = props.arm_scale / props.torso_scale;
                transform.translation =
                    Vec3::new(shoulder_x / props.torso_scale.x, 12.0 * PIXEL_SCALE, 0.0);
                let equip_dip = if left_handed {
                    (1.0 - hand_anim.equip_progress) * 0.25
                } else {
                    0.0
                };
                let hold_offset = if has_left_item {
                    -0.38 + equip_dip
                } else {
                    0.0
                };
                let action_swing = if left_handed {
                    -swing_phase * 1.25 - hand_anim.place_recoil * 0.45
                } else {
                    0.0
                };

                if is_swimming {
                    transform.rotation = Quat::from_rotation_x(swim_stroke - 0.3 + action_swing)
                        * Quat::from_rotation_z(0.35 + swim_stroke.abs() * 0.3);
                } else if motion.stance == PlayerStance::Crawling {
                    if h_speed > 0.05 {
                        transform.rotation =
                            Quat::from_rotation_x(1.52 + crawl_swing + action_swing)
                                * Quat::from_rotation_z(0.2);
                    } else {
                        transform.rotation =
                            Quat::from_rotation_x(1.4 + action_swing) * Quat::from_rotation_z(0.2);
                    }
                } else if motion.flying {
                    if is_flying_fast {
                        transform.rotation = Quat::from_rotation_x(-2.6 + action_swing)
                            * Quat::from_rotation_z(0.15);
                    } else if is_flying_up {
                        transform.rotation = Quat::from_rotation_x(-1.8 + action_swing)
                            * Quat::from_rotation_z(0.25);
                    } else if is_flying_down {
                        transform.rotation = Quat::from_rotation_z(0.65)
                            * Quat::from_rotation_x(-0.15 + action_swing);
                    } else {
                        transform.rotation = Quat::from_rotation_z(0.25 + hover * 0.5)
                            * Quat::from_rotation_x(-0.1 + hold_offset + action_swing);
                    }
                } else if !motion.grounded {
                    let target = Quat::from_rotation_z(0.35)
                        * Quat::from_rotation_x(-0.25 + hold_offset * 0.5 + action_swing);
                    let blend = 1.0 - (-12.0 * delta_seconds).exp();
                    transform.rotation = transform.rotation.slerp(target, blend);
                } else if h_speed > 0.05 {
                    let swing_mult = if has_left_item { 0.14 } else { 1.0 };
                    transform.rotation =
                        Quat::from_rotation_x(-arm_angle * swing_mult + hold_offset + action_swing);
                } else {
                    let target = Quat::from_rotation_x(breathe + hold_offset + action_swing);
                    let blend = 1.0 - (-10.0 * delta_seconds).exp();
                    transform.rotation = transform.rotation.slerp(target, blend);
                }
            }
            PlayerLimb::RightArm => {
                // Keep the player's real right arm visible in both 1st and 3rd person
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
                transform.translation =
                    Vec3::new(-shoulder_x / props.torso_scale.x, 12.0 * PIXEL_SCALE, 0.0);

                // Natural resting posture (dominant arm swings on action; off-hand raises gently when holding item)
                let equip_dip = if !left_handed {
                    (1.0 - hand_anim.equip_progress) * 0.25
                } else {
                    0.0
                };
                let hold_offset = if has_right_item {
                    -0.38 + equip_dip
                } else {
                    -0.08
                };
                let action_swing = if !left_handed {
                    -swing_phase * 1.25 - hand_anim.place_recoil * 0.45
                } else {
                    0.0
                };

                if is_swimming {
                    transform.rotation = Quat::from_rotation_x(swim_stroke - 0.3 + action_swing)
                        * Quat::from_rotation_z(-0.35 - swim_stroke.abs() * 0.3);
                } else if motion.stance == PlayerStance::Crawling {
                    if h_speed > 0.05 {
                        transform.rotation =
                            Quat::from_rotation_x(1.52 - crawl_swing + action_swing)
                                * Quat::from_rotation_z(-0.2);
                    } else {
                        transform.rotation =
                            Quat::from_rotation_x(1.4 + action_swing) * Quat::from_rotation_z(-0.2);
                    }
                } else if motion.flying {
                    if is_flying_fast {
                        transform.rotation = Quat::from_rotation_x(-2.6 + action_swing)
                            * Quat::from_rotation_z(-0.15);
                    } else if is_flying_up {
                        transform.rotation = Quat::from_rotation_x(-1.8 + action_swing)
                            * Quat::from_rotation_z(-0.25);
                    } else if is_flying_down {
                        transform.rotation = Quat::from_rotation_z(-0.65)
                            * Quat::from_rotation_x(-0.15 + action_swing);
                    } else {
                        transform.rotation = Quat::from_rotation_z(-0.25 - hover * 0.5)
                            * Quat::from_rotation_x(-0.1 + hold_offset + action_swing);
                    }
                } else if !motion.grounded {
                    let target = Quat::from_rotation_z(-0.35)
                        * Quat::from_rotation_x(-0.25 + hold_offset + action_swing);
                    let blend = 1.0 - (-12.0 * delta_seconds).exp();
                    transform.rotation = transform.rotation.slerp(target, blend);
                } else if h_speed > 0.05 {
                    let swing_mult = if has_right_item { 0.14 } else { 0.75 };
                    transform.rotation =
                        Quat::from_rotation_x(arm_angle * swing_mult + hold_offset + action_swing);
                } else {
                    let target = Quat::from_rotation_x(-breathe + hold_offset + action_swing);
                    let blend = 1.0 - (-12.0 * delta_seconds).exp();
                    transform.rotation = transform.rotation.slerp(target, blend);
                }
            }
            PlayerLimb::LeftLeg => {
                transform.scale = props.leg_scale;
                transform.translation = Vec3::new(hip_x, leg_y, leg_z);
                if is_swimming {
                    transform.rotation = Quat::from_rotation_x(1.50 + swim_kick);
                } else if motion.stance == PlayerStance::Crawling {
                    if h_speed > 0.05 {
                        transform.rotation = Quat::from_rotation_x(1.52 - crawl_swing * 0.25);
                    } else {
                        transform.rotation = Quat::from_rotation_x(1.52);
                    }
                } else if motion.flying {
                    if is_flying_up {
                        transform.rotation = Quat::from_rotation_x(0.30);
                    } else if is_flying_down {
                        transform.rotation =
                            Quat::from_rotation_x(-0.25) * Quat::from_rotation_z(0.1);
                    } else if is_flying_fast {
                        let fly_tilt = (h_speed / 15.0).clamp(0.2, 0.8) * 1.3;
                        transform.rotation = Quat::from_rotation_x(fly_tilt);
                    } else {
                        transform.rotation = Quat::from_rotation_x(0.15 + hover);
                    }
                } else if !motion.grounded {
                    let target = Quat::from_rotation_x(-0.3);
                    let blend = 1.0 - (-12.0 * delta_seconds).exp();
                    transform.rotation = transform.rotation.slerp(target, blend);
                } else if h_speed > 0.05 {
                    transform.rotation = Quat::from_rotation_x(leg_angle + crouch_bend);
                } else {
                    let target = Quat::from_rotation_x(crouch_bend);
                    let blend = 1.0 - (-10.0 * delta_seconds).exp();
                    transform.rotation = transform.rotation.slerp(target, blend);
                }
            }
            PlayerLimb::RightLeg => {
                transform.scale = props.leg_scale;
                transform.translation = Vec3::new(-hip_x, leg_y, leg_z);
                if is_swimming {
                    transform.rotation = Quat::from_rotation_x(1.50 - swim_kick);
                } else if motion.stance == PlayerStance::Crawling {
                    if h_speed > 0.05 {
                        transform.rotation = Quat::from_rotation_x(1.52 + crawl_swing * 0.25);
                    } else {
                        transform.rotation = Quat::from_rotation_x(1.52);
                    }
                } else if motion.flying {
                    if is_flying_up {
                        transform.rotation = Quat::from_rotation_x(0.30);
                    } else if is_flying_down {
                        transform.rotation =
                            Quat::from_rotation_x(-0.25) * Quat::from_rotation_z(-0.1);
                    } else if is_flying_fast {
                        let fly_tilt = (h_speed / 15.0).clamp(0.2, 0.8) * 1.3;
                        transform.rotation = Quat::from_rotation_x(fly_tilt);
                    } else {
                        transform.rotation = Quat::from_rotation_x(0.25 - hover);
                    }
                } else if !motion.grounded {
                    let target = Quat::from_rotation_x(-0.15);
                    let blend = 1.0 - (-12.0 * delta_seconds).exp();
                    transform.rotation = transform.rotation.slerp(target, blend);
                } else if h_speed > 0.05 {
                    transform.rotation = Quat::from_rotation_x(-leg_angle + crouch_bend);
                } else {
                    let target = Quat::from_rotation_x(crouch_bend);
                    let blend = 1.0 - (-10.0 * delta_seconds).exp();
                    transform.rotation = transform.rotation.slerp(target, blend);
                }
            }
        }
        match limb {
            PlayerLimb::Torso => pose_snapshot.torso_rot = transform.rotation,
            PlayerLimb::Head => pose_snapshot.head_rot = transform.rotation,
            PlayerLimb::LeftArm => pose_snapshot.left_arm_rot = transform.rotation,
            PlayerLimb::RightArm => pose_snapshot.right_arm_rot = transform.rotation,
            PlayerLimb::LeftLeg | PlayerLimb::RightLeg => {}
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
