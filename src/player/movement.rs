use bevy::{input::mouse::AccumulatedMouseScroll, prelude::*};

use crate::world::VoxelWorld;

use super::{
    CharacterRace, GameMode, PLAYER_EYE_HEIGHT, PLAYER_HEIGHT, PLAYER_WIDTH, Player,
    PlayerEnvironmentStatus, SelectedRace, SelectedSubrace,
    camera::{InspectorInteraction, PlayerCamera, resolve_third_person_camera_distance},
    collision::{has_headroom, is_grounded, move_with_collisions},
};

pub const WALK_SPEED: f32 = 5.0;
pub const SPRINT_SPEED: f32 = 8.0;

pub const CROUCH_HEIGHT: f32 = 1.30;
pub const CRAWL_HEIGHT: f32 = 0.45;

pub const CROUCH_EYE_HEIGHT: f32 = 1.20;
pub const CRAWL_EYE_HEIGHT: f32 = 0.40;

pub const CROUCH_SPEED: f32 = WALK_SPEED * 0.55;
pub const CRAWL_SPEED: f32 = WALK_SPEED * 0.35;

pub const FLY_SPEED: f32 = 7.0;
pub const FAST_FLY_SPEED: f32 = 15.0;

pub const GRAVITY: f32 = 24.0;
pub const TERMINAL_VELOCITY: f32 = 50.0;
pub const JUMP_SPEED: f32 = 8.0;

pub const WATER_MOVE_SPEED: f32 = 3.0;
pub const WATER_FAST_MOVE_SPEED: f32 = 4.5;

pub const WATER_GRAVITY: f32 = 4.5;
pub const WATER_BUOYANCY: f32 = 6.5;

pub const WATER_VERTICAL_DRAG: f32 = 2.0;

pub const WATER_SWIM_ACCELERATION: f32 = 12.0;

pub const WATER_MAX_ASCEND_SPEED: f32 = 4.0;
pub const WATER_MAX_DESCEND_SPEED: f32 = 4.0;

pub const WATER_SUBMERSION_THRESHOLD: f32 = 0.05;

pub const DOUBLE_JUMP_WINDOW: f32 = 0.40;

pub const STEP_CAMERA_RECOVERY_SPEED: f32 = 14.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlayerStance {
    #[default]
    Standing,
    Crouching,
    Crawling,
}

#[derive(Component)]
pub struct PlayerMotion {
    pub velocity: Vec3,

    pub grounded: bool,
    pub flying: bool,

    pub facing_yaw: f32,

    pub camera_step_offset: f32,

    pub stance: PlayerStance,
    pub current_eye_height: f32,

    pub bob_timer: f32,
    pub bob_offset: Vec3,
    pub bob_roll: f32,
}

impl Default for PlayerMotion {
    fn default() -> Self {
        Self {
            velocity: Vec3::ZERO,

            grounded: false,

            flying: false,

            facing_yaw: 0.0,

            camera_step_offset: 0.0,

            stance: PlayerStance::Standing,
            current_eye_height: PLAYER_EYE_HEIGHT,

            bob_timer: 0.0,
            bob_offset: Vec3::ZERO,
            bob_roll: 0.0,
        }
    }
}

impl PlayerMotion {
    pub fn stance_height(&self) -> f32 {
        match self.stance {
            PlayerStance::Standing => PLAYER_HEIGHT,
            PlayerStance::Crouching => CROUCH_HEIGHT,
            PlayerStance::Crawling => CRAWL_HEIGHT,
        }
    }

    pub fn stance_height_for_scale(&self, height_scale: f32) -> f32 {
        match self.stance {
            PlayerStance::Standing => PLAYER_HEIGHT * height_scale,
            PlayerStance::Crouching => CROUCH_HEIGHT * height_scale,
            PlayerStance::Crawling => CRAWL_HEIGHT * height_scale.max(0.85),
        }
    }

    pub fn target_eye_height(&self) -> f32 {
        match self.stance {
            PlayerStance::Standing => PLAYER_EYE_HEIGHT,
            PlayerStance::Crouching => CROUCH_EYE_HEIGHT,
            PlayerStance::Crawling => CRAWL_EYE_HEIGHT,
        }
    }

    pub fn target_eye_height_for_scale(&self, height_scale: f32) -> f32 {
        match self.stance {
            PlayerStance::Standing => PLAYER_EYE_HEIGHT * height_scale,
            PlayerStance::Crouching => CROUCH_EYE_HEIGHT * height_scale,
            PlayerStance::Crawling => CRAWL_EYE_HEIGHT * height_scale.max(0.85),
        }
    }
}

#[derive(Default)]
pub struct JumpTapState {
    pub since_last_press: Option<f32>,
}

pub fn creative_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    control_settings: Option<Res<crate::core::ControlSettings>>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
    time: Res<Time>,
    game_mode: Res<GameMode>,
    (selected_race, selected_subrace, fast_flight, free_cam, food_buffs, player_xp): (
        Option<Res<SelectedRace>>,
        Option<Res<SelectedSubrace>>,
        Option<Res<super::FastFlightState>>,
        Option<Res<super::FreeCamState>>,
        Option<Res<crate::gameplay::ActiveConsumableBuffs>>,
        Option<Res<super::PlayerExperience>>,
    ),
    inspector_interaction: Res<InspectorInteraction>,
    menu_state: Option<Res<State<crate::menu::MenuState>>>,
    local_config: Res<crate::core::LocalConfig>,
    world: Res<VoxelWorld>,
    (player, camera, mob_q): (
        Single<(&mut Transform, &mut PlayerMotion), With<Player>>,
        Single<
            (&mut Transform, &mut PlayerCamera, &mut Projection),
            (With<Camera3d>, Without<Player>),
        >,
        Query<
            (&Transform, &crate::entities::MobPhysics),
            (With<crate::entities::Mob>, Without<Player>, Without<Camera3d>),
        >,
    ),
    env_status: Res<PlayerEnvironmentStatus>,
    mut vitals: Option<ResMut<super::PlayerVitals>>,
    mut jump_tap: Local<JumpTapState>,
) {
    let is_paused = menu_state.as_ref().is_some_and(|s| {
        *s.get() == crate::menu::MenuState::Pause
            || *s.get() == crate::menu::MenuState::Settings
            || *s.get() == crate::menu::MenuState::Controls
            || *s.get() == crate::menu::MenuState::MainMenu
            || *s.get() == crate::menu::MenuState::RaceSelection
            || *s.get() == crate::menu::MenuState::Loading
    });

    if inspector_interaction.active || is_paused {
        jump_tap.since_last_press = None;

        return;
    }

    if free_cam.as_ref().is_some_and(|fc| fc.0) {
        jump_tap.since_last_press = None;

        return;
    }

    let is_in_inventory = menu_state
        .as_ref()
        .is_some_and(|s| *s.get() != crate::menu::MenuState::None);

    let delta_seconds = time.delta_secs();

    if let Some(elapsed) = jump_tap.since_last_press.as_mut() {
        *elapsed += delta_seconds;
    }

    let (mut player_transform, mut motion) = player.into_inner();

    let (mut camera_transform, mut camera_controller, camera_projection) = camera.into_inner();

    let race_height_scale = selected_race
        .map_or(CharacterRace::Human, |r| r.0)
        .proportions()
        .root_scale
        .y;
    let standing_height = PLAYER_HEIGHT * race_height_scale;
    let crouching_height = CROUCH_HEIGHT * race_height_scale;

    if *game_mode == GameMode::Survival && motion.flying {
        motion.flying = false;
    }

    if *game_mode == GameMode::Spectator {
        motion.flying = true;
        motion.grounded = false;
        motion.stance = PlayerStance::Standing;
    } else if !motion.flying {
        let on_terrain = is_grounded(
            &world,
            player_transform.translation,
            motion.stance_height_for_scale(race_height_scale),
        );
        let on_mob = is_standing_on_mob(player_transform.translation, &mob_q);
        motion.grounded = on_terrain || on_mob;
    }

    let water_submersion = env_status.submersion;

    let in_water = water_submersion > WATER_SUBMERSION_THRESHOLD;

    // Stance resolution with headroom safety (disabled while in inventory UI)
    if motion.flying {
        motion.stance = PlayerStance::Standing;
    } else if !is_in_inventory {
        let is_crouch = control_settings.as_ref().map_or(
            keyboard.pressed(KeyCode::ControlLeft) || keyboard.pressed(KeyCode::ControlRight),
            |c| c.is_action_pressed(crate::core::InputAction::Crouch, &keyboard, &mouse),
        );
        let is_crawl = control_settings
            .as_ref()
            .map_or(keyboard.pressed(KeyCode::KeyC), |c| {
                c.is_action_pressed(crate::core::InputAction::Crawl, &keyboard, &mouse)
            });
        let requested_stance = if is_crawl {
            PlayerStance::Crawling
        } else if is_crouch {
            PlayerStance::Crouching
        } else {
            PlayerStance::Standing
        };

        match (motion.stance, requested_stance) {
            (PlayerStance::Crawling, PlayerStance::Standing) => {
                if has_headroom(&world, player_transform.translation, standing_height) {
                    motion.stance = PlayerStance::Standing;
                } else if has_headroom(&world, player_transform.translation, crouching_height) {
                    motion.stance = PlayerStance::Crouching;
                }
            }
            (PlayerStance::Crawling, PlayerStance::Crouching) => {
                if has_headroom(&world, player_transform.translation, crouching_height) {
                    motion.stance = PlayerStance::Crouching;
                }
            }
            (PlayerStance::Crouching, PlayerStance::Standing) => {
                if has_headroom(&world, player_transform.translation, standing_height) {
                    motion.stance = PlayerStance::Standing;
                }
            }
            _ => {
                motion.stance = requested_stance;
            }
        }
    }

    // Smooth eye height interpolation adapted to the selected race stature
    let target_eye_height = motion.target_eye_height_for_scale(race_height_scale);
    let eye_smoothing = 1.0 - (-14.0 * delta_seconds).exp();
    motion.current_eye_height += (target_eye_height - motion.current_eye_height) * eye_smoothing;

    let jump_pressed = control_settings
        .as_ref()
        .map_or(keyboard.just_pressed(KeyCode::Space), |c| {
            c.is_action_just_pressed(crate::core::InputAction::Jump, &keyboard, &mouse)
        });

    if !is_in_inventory && jump_pressed {
        let double_tap = *game_mode == GameMode::Creative
            && jump_tap
                .since_last_press
                .is_some_and(|elapsed| elapsed <= DOUBLE_JUMP_WINDOW);

        if double_tap {
            motion.flying = !motion.flying;

            motion.velocity = Vec3::ZERO;
            motion.grounded = false;
            motion.camera_step_offset = 0.0;

            jump_tap.since_last_press = None;

            info!(
                "Creative flight: {}",
                if motion.flying { "enabled" } else { "disabled" }
            );
        } else {
            jump_tap.since_last_press = Some(0.0);

            if motion.grounded && !motion.flying && motion.stance != PlayerStance::Crawling {
                let can_jump = *game_mode != GameMode::Survival
                    || vitals.as_ref().is_none_or(|v| v.stamina >= 5.0);
                if can_jump {
                    let skill_jump_bonus = player_xp
                        .as_deref()
                        .map_or(0.0, |x| x.bonuses.jump_height_bonus);
                    let jump_vel = selected_subrace.as_ref().map_or(
                        (2.0 * GRAVITY * (1.25 + skill_jump_bonus + 0.08)).sqrt(),
                        |s| {
                            let base_h = s.0.attributes().jump_height_blocks + skill_jump_bonus;
                            (2.0 * GRAVITY * (base_h + 0.08)).sqrt()
                        },
                    );
                    motion.velocity.y = jump_vel;
                    motion.grounded = false;
                    if *game_mode == GameMode::Survival
                        && let Some(ref mut v) = vitals
                    {
                        let drain_mult = player_xp
                            .as_deref()
                            .map_or(1.0, |x| x.bonuses.stamina_drain_mult);
                        v.stamina = (v.stamina - 12.0 * drain_mult).max(0.0);
                        v.stamina_regen_delay = 0.65;
                        if v.stamina <= 0.0 {
                            v.stamina_exhausted = true;
                        }
                    }
                }
            }
        }
    }

    let camera_forward = *camera_transform.forward();

    let camera_right = *camera_transform.right();

    let (yaw, _, _) = camera_transform.rotation.to_euler(EulerRot::YXZ);

    let free_orbit_active =
        camera_controller.is_third_person() && local_config.third_person_free_orbit;
    if !free_orbit_active {
        motion.facing_yaw = yaw;
    }

    let sprint_input = !is_in_inventory
        && control_settings.as_ref().map_or(
            keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight),
            |c| c.is_action_pressed(crate::core::InputAction::Sprint, &keyboard, &mouse),
        );
    let can_sprint = *game_mode != GameMode::Survival
        || vitals
            .as_ref()
            .is_none_or(|v| !v.stamina_exhausted && v.stamina > 0.0);
    let is_fast = sprint_input && can_sprint;

    if let Some(ref mut v) = vitals {
        let moving_key = !is_in_inventory
            && control_settings.as_ref().map_or(
                keyboard.pressed(KeyCode::KeyW)
                    || keyboard.pressed(KeyCode::KeyS)
                    || keyboard.pressed(KeyCode::KeyA)
                    || keyboard.pressed(KeyCode::KeyD),
                |c| {
                    c.is_action_pressed(crate::core::InputAction::MoveForward, &keyboard, &mouse)
                        || c.is_action_pressed(
                            crate::core::InputAction::MoveBackward,
                            &keyboard,
                            &mouse,
                        )
                        || c.is_action_pressed(
                            crate::core::InputAction::MoveLeft,
                            &keyboard,
                            &mouse,
                        )
                        || c.is_action_pressed(
                            crate::core::InputAction::MoveRight,
                            &keyboard,
                            &mouse,
                        )
                },
            );
        v.is_sprinting =
            *game_mode == GameMode::Survival && is_fast && moving_key && !motion.flying;
    }

    let input_dirs = if is_in_inventory {
        None
    } else {
        let fwd = control_settings
            .as_ref()
            .map_or(keyboard.pressed(KeyCode::KeyW), |c| {
                c.is_action_pressed(crate::core::InputAction::MoveForward, &keyboard, &mouse)
            });
        let back = control_settings
            .as_ref()
            .map_or(keyboard.pressed(KeyCode::KeyS), |c| {
                c.is_action_pressed(crate::core::InputAction::MoveBackward, &keyboard, &mouse)
            });
        let left = control_settings
            .as_ref()
            .map_or(keyboard.pressed(KeyCode::KeyA), |c| {
                c.is_action_pressed(crate::core::InputAction::MoveLeft, &keyboard, &mouse)
            });
        let right = control_settings
            .as_ref()
            .map_or(keyboard.pressed(KeyCode::KeyD), |c| {
                c.is_action_pressed(crate::core::InputAction::MoveRight, &keyboard, &mouse)
            });
        let up = control_settings
            .as_ref()
            .map_or(keyboard.pressed(KeyCode::Space), |c| {
                c.is_action_pressed(crate::core::InputAction::Jump, &keyboard, &mouse)
            });
        let down = control_settings.as_ref().map_or(
            keyboard.pressed(KeyCode::ControlLeft) || keyboard.pressed(KeyCode::ControlRight),
            |c| c.is_action_pressed(crate::core::InputAction::Crouch, &keyboard, &mouse),
        );
        Some((fwd, back, left, right, up, down))
    };

    let stance_h = motion.stance_height_for_scale(race_height_scale);
    let sb = player_xp.as_deref().map(|x| x.bonuses).unwrap_or_default();
    let (base_move_mult, swim_speed_multiplier) =
        selected_subrace.as_ref().map_or((1.0, 1.0), |s| {
            let a = s.0.attributes();
            (
                a.move_speed_multiplier * sb.move_speed_mult,
                a.swim_speed_multiplier * sb.swim_speed_mult,
            )
        });
    let temp = vitals.as_ref().map_or(50.0, |v| v.temperature);
    let climate_speed_mult = if temp < 36.0 {
        sb.cold_biome_speed_mult
    } else if temp > 64.0 {
        sb.arid_biome_speed_mult
    } else {
        1.0
    };
    let sprint_skill_mult = if is_fast { sb.forest_sprint_mult } else { 1.0 };
    let food_move_mult = food_buffs
        .as_ref()
        .map_or(1.0, |b| b.move_speed_multiplier());
    let thirst_slow = if vitals.as_ref().is_some_and(|v| v.thirst < 20.0) {
        0.90
    } else {
        1.0
    };
    let move_speed_multiplier =
        base_move_mult * climate_speed_mult * sprint_skill_mult * food_move_mult * thirst_slow;
    if motion.flying {
        let boost_mult = if (*game_mode == GameMode::Creative || *game_mode == GameMode::Spectator)
            && fast_flight.as_ref().is_some_and(|f| f.0)
        {
            5.0
        } else {
            1.0
        };
        fly_movement(
            input_dirs,
            delta_seconds,
            &world,
            &mut player_transform,
            &mut motion,
            camera_forward,
            camera_right,
            is_fast,
            boost_mult,
            stance_h,
            *game_mode == GameMode::Spectator,
        );
    } else {
        let fluid_viscosity_mult = match env_status.submerged_fluid {
            Some(
                crate::world::Voxel::LiquidTar
                | crate::world::Voxel::LiquidSludge
                | crate::world::Voxel::LiquidOoze,
            ) => 0.34,
            Some(
                crate::world::Voxel::LiquidLava
                | crate::world::Voxel::LiquidCoreMagma
                | crate::world::Voxel::LiquidMolten,
            ) => 0.48,
            Some(crate::world::Voxel::LiquidAcid | crate::world::Voxel::LiquidBlood) => 0.85,
            Some(crate::world::Voxel::LiquidMilk) => 0.90,
            _ => 1.0,
        };
        grounded_or_water_movement(
            input_dirs,
            delta_seconds,
            &world,
            &mut player_transform,
            &mut motion,
            camera_forward,
            camera_right,
            is_fast,
            water_submersion,
            in_water,
            *game_mode,
            stance_h,
            move_speed_multiplier,
            swim_speed_multiplier * fluid_viscosity_mult,
        );
    }

    // Solid Player <-> Mob collision & stand-on-top riding (skipped in Spectator / flying)
    if *game_mode != GameMode::Spectator && !motion.flying {
        resolve_player_mob_collision(
            &world,
            &mut player_transform,
            &mut motion,
            stance_h,
            delta_seconds,
            &mob_q,
        );
    }

    update_camera_step_offset(&mut motion, delta_seconds);

    // View bobbing calculation
    let horiz_speed = motion.velocity.x.hypot(motion.velocity.z);
    let is_moving = horiz_speed > 0.1;

    if motion.grounded && !motion.flying && is_moving && local_config.view_bobbing {
        let bob_frequency = if is_fast { 14.0 } else { 10.0 };
        motion.bob_timer += delta_seconds * bob_frequency;

        let intensity = (horiz_speed / SPRINT_SPEED).clamp(0.0, 1.0);
        let bob_x = (motion.bob_timer * 0.5).sin() * 0.035 * intensity;
        let bob_y = motion.bob_timer.sin().abs() * 0.025 * intensity;
        let target_bob = Vec3::new(bob_x, -bob_y, 0.0);
        let target_roll = (motion.bob_timer * 0.5).sin() * 0.008 * intensity;

        let bob_smooth = 1.0 - (-12.0 * delta_seconds).exp();
        let current_bob = motion.bob_offset;
        let current_roll = motion.bob_roll;
        motion.bob_offset += (target_bob - current_bob) * bob_smooth;
        motion.bob_roll += (target_roll - current_roll) * bob_smooth;
    } else {
        let bob_smooth = 1.0 - (-10.0 * delta_seconds).exp();
        let current_bob = motion.bob_offset;
        let current_roll = motion.bob_roll;
        motion.bob_offset += (Vec3::ZERO - current_bob) * bob_smooth;
        motion.bob_roll += (0.0 - current_roll) * bob_smooth;
    }

    // Camera zoom (bound Zoom key) & Dynamic FOV Kick
    let zoom_pressed = control_settings.as_ref().map_or_else(
        || keyboard.pressed(KeyCode::KeyZ),
        |c| c.is_action_pressed(crate::core::InputAction::Zoom, &keyboard, &mouse),
    );
    let zoom_just_pressed = control_settings.as_ref().map_or_else(
        || keyboard.just_pressed(KeyCode::KeyZ),
        |c| c.is_action_just_pressed(crate::core::InputAction::Zoom, &keyboard, &mouse),
    );

    let is_zooming = !is_in_inventory
        && zoom_pressed
        && menu_state
            .as_ref()
            .is_none_or(|s| *s.get() == crate::menu::MenuState::None);

    let is_sprinting = is_fast && (is_moving || motion.flying);

    let mut target_fov = local_config.fov_degrees;
    if is_zooming {
        if zoom_just_pressed {
            camera_controller.zoom_factor = 0.35;
        }

        let scroll = mouse_scroll.delta.y;
        if scroll.abs() > 0.001 {
            camera_controller.zoom_factor =
                (camera_controller.zoom_factor - scroll * 0.05).clamp(0.05, 0.85);
        }

        target_fov = (local_config.fov_degrees * camera_controller.zoom_factor).clamp(4.0, 85.0);
    } else if is_sprinting && local_config.dynamic_fov_enabled {
        target_fov += 8.0;
    }

    let fov_smooth = 1.0 - (-14.0 * delta_seconds).exp();
    camera_controller.current_fov_degrees +=
        (target_fov - camera_controller.current_fov_degrees) * fov_smooth;

    if let Projection::Perspective(ref mut perspective) = *camera_projection.into_inner() {
        perspective.fov = camera_controller.current_fov_degrees.to_radians();
    }

    let eye_position = player_transform.translation
        + Vec3::Y * (motion.current_eye_height + motion.camera_step_offset)
        + motion.bob_offset;

    if free_orbit_active {
        let horiz_vel = Vec2::new(motion.velocity.x, motion.velocity.z);
        if horiz_vel.length_squared() > 0.04 {
            let target_yaw = (-horiz_vel.x).atan2(-horiz_vel.y);
            let mut diff = target_yaw - motion.facing_yaw;
            while diff > std::f32::consts::PI {
                diff -= std::f32::consts::TAU;
            }
            while diff < -std::f32::consts::PI {
                diff += std::f32::consts::TAU;
            }
            let turn_t = 1.0 - (-12.0 * delta_seconds).exp();
            motion.facing_yaw += diff * turn_t;
        }
    }

    if camera_controller.is_third_person() {
        let max_dist = local_config.third_person_distance.clamp(1.5, 8.0);
        let pivot = if local_config.third_person_over_shoulder {
            let shoulder_sign = if local_config.left_handed { -1.0 } else { 1.0 };
            eye_position + camera_right * (0.55 * shoulder_sign) - Vec3::Y * 0.12
        } else {
            eye_position
        };
        let actual_distance = if *game_mode == GameMode::Spectator {
            max_dist
        } else {
            resolve_third_person_camera_distance(&world, pivot, camera_forward, max_dist)
        };
        let target_pos = pivot - camera_forward * actual_distance;
        camera_transform.translation = if local_config.camera_smoothing > 0 {
            let speed = match local_config.camera_smoothing {
                1 => 22.0,
                2 => 14.0,
                _ => 8.0,
            };
            let t = 1.0 - (-speed * delta_seconds).exp();
            camera_transform.translation.lerp(target_pos, t)
        } else {
            target_pos
        };
    } else {
        let forward_horiz = Vec3::new(
            -camera_controller.yaw.sin(),
            0.0,
            -camera_controller.yaw.cos(),
        )
        .normalize_or_zero();
        let eye_forward_offset = match motion.stance {
            PlayerStance::Standing => 0.16,
            PlayerStance::Crouching => 0.10,
            PlayerStance::Crawling => 0.18,
        };
        camera_transform.translation = eye_position + forward_horiz * eye_forward_offset;
    }

    camera_transform.rotation = Quat::from_euler(
        EulerRot::YXZ,
        camera_controller.yaw,
        camera_controller.pitch,
        motion.bob_roll,
    );
}

fn mob_world_xz_aabb(
    mob_pos: Vec3,
    phys: &crate::entities::MobPhysics,
) -> (f32, f32, f32, f32, f32, f32) {
    let min_l = phys.hitbox_min;
    let max_l = phys.hitbox_max;
    let rot = Quat::from_rotation_y(phys.facing_yaw);
    let mut w_min_x = f32::INFINITY;
    let mut w_max_x = f32::NEG_INFINITY;
    let mut w_min_z = f32::INFINITY;
    let mut w_max_z = f32::NEG_INFINITY;
    for &lx in &[min_l.x, max_l.x] {
        for &lz in &[min_l.z, max_l.z] {
            let p = rot * Vec3::new(lx, 0.0, lz);
            w_min_x = w_min_x.min(mob_pos.x + p.x);
            w_max_x = w_max_x.max(mob_pos.x + p.x);
            w_min_z = w_min_z.min(mob_pos.z + p.z);
            w_max_z = w_max_z.max(mob_pos.z + p.z);
        }
    }
    let bot = mob_pos.y + min_l.y.max(0.0);
    let top = mob_pos.y + max_l.y;
    (w_min_x, w_max_x, w_min_z, w_max_z, bot, top)
}

fn is_standing_on_mob(
    player_pos: Vec3,
    mob_q: &Query<
        (&Transform, &crate::entities::MobPhysics),
        (With<crate::entities::Mob>, Without<Player>, Without<Camera3d>),
    >,
) -> bool {
    let pw = PLAYER_WIDTH * 0.5;
    for (mob_tf, phys) in mob_q {
        if (mob_tf.translation.x - player_pos.x).abs() > 14.0
            || (mob_tf.translation.z - player_pos.z).abs() > 14.0
        {
            continue;
        }
        let (min_x, max_x, min_z, max_z, _, top) = mob_world_xz_aabb(mob_tf.translation, phys);
        let xz_overlap = player_pos.x + pw > min_x
            && player_pos.x - pw < max_x
            && player_pos.z + pw > min_z
            && player_pos.z - pw < max_z;
        if xz_overlap && player_pos.y >= top - 0.36 && player_pos.y <= top + 0.14 {
            return true;
        }
    }
    false
}

fn resolve_player_mob_collision(
    world: &VoxelWorld,
    player_transform: &mut Transform,
    motion: &mut PlayerMotion,
    stance_h: f32,
    dt: f32,
    mob_q: &Query<
        (&Transform, &crate::entities::MobPhysics),
        (With<crate::entities::Mob>, Without<Player>, Without<Camera3d>),
    >,
) {
    let pw = PLAYER_WIDTH * 0.5;
    for (mob_tf, phys) in mob_q {
        let p_pos = player_transform.translation;
        if (mob_tf.translation.x - p_pos.x).abs() > 14.0
            || (mob_tf.translation.z - p_pos.z).abs() > 14.0
        {
            continue;
        }
        let (min_x, max_x, min_z, max_z, bot, top) = mob_world_xz_aabb(mob_tf.translation, phys);
        let ox = (p_pos.x + pw).min(max_x) - (p_pos.x - pw).max(min_x);
        let oz = (p_pos.z + pw).min(max_z) - (p_pos.z - pw).max(min_z);
        if ox <= 0.0 || oz <= 0.0 {
            continue;
        }

        // Stand-on-top & ride moving mobs (turtles, tortoises, whales, trolls, etc.)
        if p_pos.y >= top - 0.36 && p_pos.y <= top + 0.14 && motion.velocity.y <= 0.5 {
            let mut next = p_pos;
            let lift = top - next.y;
            if lift > 0.0 {
                let target_y = Vec3::new(next.x, top, next.z);
                if has_headroom(world, target_y, stance_h) {
                    next.y = top;
                }
            } else {
                next.y = top;
            }
            let carry = Vec3::new(phys.velocity.x, 0.0, phys.velocity.z) * dt;
            if carry.length_squared() > 1e-8 {
                let (carried, _) = move_with_collisions(world, next, carry, false, stance_h);
                next = carried;
            }
            player_transform.translation = next;
            motion.velocity.y = 0.0;
            motion.grounded = true;
            continue;
        }

        // Solid horizontal separation so the player cannot walk straight through mobs
        if p_pos.y < top - 0.14 && p_pos.y + stance_h > bot + 0.05 {
            let cx = (min_x + max_x) * 0.5;
            let cz = (min_z + max_z) * 0.5;
            let push = if ox < oz {
                let sign = if p_pos.x >= cx { 1.0 } else { -1.0 };
                Vec3::X * (ox * sign)
            } else {
                let sign = if p_pos.z >= cz { 1.0 } else { -1.0 };
                Vec3::Z * (oz * sign)
            };
            let (pushed, _) = move_with_collisions(world, p_pos, push, false, stance_h);
            player_transform.translation = pushed;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn fly_movement(
    input_dirs: Option<(bool, bool, bool, bool, bool, bool)>,
    delta_seconds: f32,
    world: &VoxelWorld,
    player_transform: &mut Transform,
    motion: &mut PlayerMotion,
    camera_forward: Vec3,
    camera_right: Vec3,
    is_fast: bool,
    boost_mult: f32,
    stance_height: f32,
    noclip: bool,
) {
    let mut direction = Vec3::ZERO;
    let mut moving_vertically = false;

    if let Some((fwd, back, left, right, up, down)) = input_dirs {
        if fwd {
            direction += camera_forward;
        }
        if back {
            direction -= camera_forward;
        }
        if right {
            direction += camera_right;
        }
        if left {
            direction -= camera_right;
        }
        if up {
            direction += Vec3::Y;
        }
        if down {
            direction -= Vec3::Y;
        }
        moving_vertically = up || down;
    }

    let speed = if is_fast { FAST_FLY_SPEED } else { FLY_SPEED } * boost_mult;

    let movement = if direction == Vec3::ZERO {
        Vec3::ZERO
    } else {
        direction.normalize() * speed * delta_seconds
    };

    if noclip {
        player_transform.translation += movement;
        motion.velocity = Vec3::ZERO;
        motion.grounded = false;
        return;
    }

    let allow_step = !moving_vertically;

    let (new_position, collision) = move_with_collisions(
        world,
        player_transform.translation,
        movement,
        allow_step,
        stance_height,
    );

    player_transform.translation = new_position;

    motion.velocity = Vec3::ZERO;

    motion.grounded = collision.grounded;

    if collision.step_height > 0.0 {
        motion.camera_step_offset -= collision.step_height;
    }
}

fn grounded_or_water_movement(
    input_dirs: Option<(bool, bool, bool, bool, bool, bool)>,
    delta_seconds: f32,
    world: &VoxelWorld,
    player_transform: &mut Transform,
    motion: &mut PlayerMotion,
    camera_forward: Vec3,
    camera_right: Vec3,
    is_fast: bool,
    water_submersion: f32,
    in_water: bool,
    game_mode: GameMode,
    stance_height: f32,
    move_speed_multiplier: f32,
    swim_speed_multiplier: f32,
) {
    let mut forward = Vec3::new(camera_forward.x, 0.0, camera_forward.z);

    let mut right = Vec3::new(camera_right.x, 0.0, camera_right.z);

    if forward.length_squared() > 0.0 {
        forward = forward.normalize();
    }

    if right.length_squared() > 0.0 {
        right = right.normalize();
    }

    let mut direction = Vec3::ZERO;

    if let Some((fwd, back, left, right_dir, _, _)) = input_dirs {
        if fwd {
            direction += forward;
        }
        if back {
            direction -= forward;
        }
        if right_dir {
            direction += right;
        }
        if left {
            direction -= right;
        }
    }

    if direction != Vec3::ZERO {
        direction = direction.normalize();
    }

    let speed = if in_water {
        let water_base = if is_fast {
            WATER_FAST_MOVE_SPEED
        } else {
            WATER_MOVE_SPEED
        };
        water_base * swim_speed_multiplier
    } else {
        let ground_base = match motion.stance {
            PlayerStance::Standing => {
                if is_fast {
                    SPRINT_SPEED
                } else {
                    WALK_SPEED
                }
            }
            PlayerStance::Crouching => {
                if is_fast {
                    CROUCH_SPEED * 1.3
                } else {
                    CROUCH_SPEED
                }
            }
            PlayerStance::Crawling => CRAWL_SPEED,
        };
        ground_base * move_speed_multiplier
    };

    motion.velocity.x = direction.x * speed;

    motion.velocity.z = direction.z * speed;

    let (swim_up, swim_down) =
        input_dirs.map_or((false, false), |(_, _, _, _, up, down)| (up, down));
    if in_water {
        update_water_vertical_velocity(
            swim_up,
            swim_down,
            delta_seconds,
            motion,
            game_mode,
            water_submersion,
        );
    } else {
        motion.velocity.y -= GRAVITY * delta_seconds;

        motion.velocity.y = motion.velocity.y.max(-TERMINAL_VELOCITY);
    }

    // Ledge clamping when crouching on ground
    if motion.stance == PlayerStance::Crouching && motion.grounded && !in_water {
        let mut move_x = motion.velocity.x * delta_seconds;
        let mut move_z = motion.velocity.z * delta_seconds;
        let height = stance_height;
        let pos = player_transform.translation;

        if move_x != 0.0 {
            let cand_x = pos + Vec3::new(move_x, 0.0, 0.0);
            if !is_grounded(world, cand_x, height) {
                move_x = 0.0;
            }
        }
        if move_z != 0.0 {
            let cand_z = pos + Vec3::new(0.0, 0.0, move_z);
            if !is_grounded(world, cand_z, height) {
                move_z = 0.0;
            }
        }
        if move_x != 0.0 && move_z != 0.0 {
            let cand_both = pos + Vec3::new(move_x, 0.0, move_z);
            if !is_grounded(world, cand_both, height) {
                move_x = 0.0;
                move_z = 0.0;
            }
        }
        motion.velocity.x = if delta_seconds > 0.0 {
            move_x / delta_seconds
        } else {
            0.0
        };
        motion.velocity.z = if delta_seconds > 0.0 {
            move_z / delta_seconds
        } else {
            0.0
        };
    }

    let movement = motion.velocity * delta_seconds;

    let allow_step = motion.grounded && motion.velocity.y <= 0.0;

    let (new_position, collision) = move_with_collisions(
        world,
        player_transform.translation,
        movement,
        allow_step,
        stance_height,
    );

    player_transform.translation = new_position;

    if collision.blocked_x {
        motion.velocity.x = 0.0;
    }

    if collision.blocked_z {
        motion.velocity.z = 0.0;
    }

    if collision.blocked_y {
        motion.velocity.y = 0.0;
    }

    // Reliable shoreline climb-out hop when pressing against a 1-block ledge while swimming up near the surface
    if in_water && swim_up && (collision.blocked_x || collision.blocked_z) {
        let head_clear_of_fluid =
            super::water::fluid_at_point(world, new_position + Vec3::Y * (stance_height + 0.15))
                .is_none();
        if water_submersion < 0.85 || head_clear_of_fluid {
            motion.velocity.y = motion.velocity.y.max(6.4);
        }
    }

    motion.grounded = collision.grounded;

    if collision.step_height > 0.0 {
        motion.camera_step_offset -= collision.step_height;
    }
}

fn update_water_vertical_velocity(
    swim_up: bool,
    swim_down: bool,
    delta_seconds: f32,
    motion: &mut PlayerMotion,
    game_mode: GameMode,
    water_submersion: f32,
) {
    match game_mode {
        GameMode::Survival => {
            // Gentle sinking in Survival instead of automatic upward floating
            if !swim_up {
                motion.velocity.y -= 2.4 * delta_seconds;
            }
            let drag = (-WATER_VERTICAL_DRAG * delta_seconds).exp();
            motion.velocity.y *= drag;
        }
        GameMode::Creative | GameMode::Spectator => {
            // Neutral buoyancy in Creative/Spectator: neither sink nor float when idle
            let drag = (-5.0 * delta_seconds).exp();
            motion.velocity.y *= drag;
        }
    }

    if swim_up {
        motion.velocity.y += WATER_SWIM_ACCELERATION * delta_seconds;
    }

    if swim_down {
        motion.velocity.y -= WATER_SWIM_ACCELERATION * delta_seconds;
    }

    let max_ascend = if swim_up && water_submersion < 0.55 {
        5.2
    } else {
        WATER_MAX_ASCEND_SPEED
    };
    motion.velocity.y = motion
        .velocity
        .y
        .clamp(-WATER_MAX_DESCEND_SPEED, max_ascend);
}

fn update_camera_step_offset(motion: &mut PlayerMotion, delta_seconds: f32) {
    let smoothing = 1.0 - (-STEP_CAMERA_RECOVERY_SPEED * delta_seconds).exp();

    motion.camera_step_offset += (0.0 - motion.camera_step_offset) * smoothing;

    if motion.camera_step_offset.abs() < 0.001 {
        motion.camera_step_offset = 0.0;
    }
}
