use super::*;

use bevy::{ecs::system::SystemParam, prelude::*};

use crate::{
    environment::{EnvironmentState, WeatherManager, WeatherType},
    meshing::{ChunkMaterial, ChunkMeshRegistry, sync_chunk_render},
    player::{
        CharacterReady, GameMode, PLAYER_EYE_HEIGHT, Player, PlayerCamera, PlayerInventory,
        PlayerMotion, hotbar::Hotbar, model::PlayerModelRoot,
    },
    simulation::VoxelLightRegistry,
    world::{CHUNK_SIZE, Voxel, VoxelWorld, WorldSession},
};

use super::super::{MenuState, main_menu::MainMenuPhase};

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update_diorama_camera_and_lights(
    time: Res<Time>,
    menu_state: Res<State<MenuState>>,
    (main_menu_phase, world_session, character_ready, creator_cam, selected_race, local_config): (
        Option<Res<MainMenuPhase>>,
        Option<Res<WorldSession>>,
        Option<Res<CharacterReady>>,
        Option<Res<super::super::race_selection::CharacterCreatorCameraState>>,
        Option<Res<crate::player::SelectedRace>>,
        Option<Res<crate::core::LocalConfig>>,
    ),
    (mut weather, mut env_state, mut light_registry, mut world): (
        Option<ResMut<WeatherManager>>,
        Option<ResMut<EnvironmentState>>,
        Option<ResMut<VoxelLightRegistry>>,
        Option<ResMut<VoxelWorld>>,
    ),
    (mut commands, mut mesh_registry, mut meshes, chunk_material): (
        Commands,
        Option<ResMut<ChunkMeshRegistry>>,
        ResMut<Assets<Mesh>>,
        Option<Res<ChunkMaterial>>,
    ),
    (mut campfire_lit_state, mut fire_fade, mut last_leaves_style): (
        Local<Option<bool>>,
        Local<f32>,
        Local<Option<crate::core::LeavesStyle>>,
    ),
    mut diorama: ResMut<MenuDioramaState>,
    mut camera_q: Query<
        &mut Transform,
        (
            With<PlayerCamera>,
            Without<Player>,
            Without<DioramaCampfireLight>,
        ),
    >,
    mut player_q: Query<
        (&mut Transform, &mut PlayerMotion),
        (
            With<Player>,
            Without<PlayerCamera>,
            Without<DioramaCampfireLight>,
        ),
    >,
    mut model_vis_q: Query<&mut Visibility, With<PlayerModelRoot>>,
    mut point_lights: Query<&mut PointLight>,
) {
    let session_active = world_session.as_ref().is_some_and(|s| s.is_active);
    if session_active || !diorama.loaded {
        *campfire_lit_state = None;
        *last_leaves_style = None;
        return;
    }

    // Live-rebuild diorama chunks if the player switches LeavesStyle while in Settings
    let cur_leaves_style = local_config
        .as_ref()
        .map_or(crate::core::LeavesStyle::Fancy, |c| c.leaves_style);
    if *last_leaves_style != Some(cur_leaves_style) {
        let should_rebuild = last_leaves_style.is_some();
        *last_leaves_style = Some(cur_leaves_style);
        if should_rebuild
            && let (Some(w), Some(reg), Some(mat)) = (
                world.as_deref(),
                mesh_registry.as_mut(),
                chunk_material.as_deref(),
            )
        {
            for cy in DIORAMA_MIN_CY..=DIORAMA_MAX_CY {
                for cz in DIORAMA_MIN_CZ..=DIORAMA_MAX_CZ {
                    for cx in DIORAMA_MIN_CX..=DIORAMA_MAX_CX {
                        sync_chunk_render(
                            &mut commands,
                            w,
                            IVec3::new(cx, cy, cz),
                            reg,
                            &mut meshes,
                            mat,
                        );
                    }
                }
            }
        }
    }

    // Lock weather strictly to Clear Sky while in the Main Menu or Diorama Editor (never rain!)
    if let Some(ref mut w) = weather {
        w.current = WeatherType::Clear;
        w.target = WeatherType::Clear;
        w.transition = 1.0;
        w.rain_intensity = 0.0;
        w.thunder_intensity = 0.0;
        w.snow_intensity = 0.0;
        w.dust_intensity = 0.0;
        w.after_weather_timer = 0.0;
        w.cycle_timer = 0.0;
    }

    let t = time.elapsed_secs();
    let dt = time.delta_secs().min(0.05);
    let state = *menu_state.get();

    // Dynamic Sunrise <-> Moonlight time-lapse & Campfire lit/unlit transition!
    // In Character Creator (RaceSelection): fast-forward smoothly to 08:30 AM (0.1042) & extinguish campfire
    // for crystal-clear daylight visibility. On return to Main Menu: advance through sunset back to 03:40 AM
    // and re-ignite the campfire!
    if !diorama.editing {
        let in_creator = state == MenuState::RaceSelection;
        let target_tod = if in_creator {
            2.5 / 24.0 // 08:30 AM (0.0 = 06:00 AM)
        } else {
            diorama.data.time_of_day
        };

        if let Some(ref mut env) = env_state {
            let fwd = (target_tod - env.time_of_day).rem_euclid(1.0);
            let step = (if in_creator { 0.22 } else { 0.68 }) * dt;
            if fwd > 0.002 && fwd < 0.998 {
                if fwd <= step {
                    env.time_of_day = target_tod;
                } else {
                    env.time_of_day = (env.time_of_day + step).rem_euclid(1.0);
                }
            } else {
                env.time_of_day = target_tod;
            }
        }

        let want_lit = !in_creator;
        if *campfire_lit_state != Some(want_lit) {
            *campfire_lit_state = Some(want_lit);
            let cf = diorama.data.campfire_pos;
            let cf_pos = IVec3::new(
                cf[0].floor() as i32,
                (cf[1] - 0.5).floor() as i32,
                cf[2].floor() as i32,
            );
            let target_voxel = if want_lit {
                Voxel::Campfire
            } else {
                Voxel::CampfireUnlit
            };
            if let Some(ref mut w) = world {
                let mut swapped_pos = None;
                for dy in -1..=1 {
                    let probe = cf_pos + IVec3::new(0, dy, 0);
                    let cur = w.get_voxel(probe);
                    if cur.is_some_and(|v| v.is_campfire()) {
                        w.set_voxel(probe, target_voxel);
                        swapped_pos = Some(probe);
                        break;
                    }
                }
                if let Some(pos) = swapped_pos {
                    let cpos = IVec3::new(
                        pos.x.div_euclid(CHUNK_SIZE as i32),
                        pos.y.div_euclid(CHUNK_SIZE as i32),
                        pos.z.div_euclid(CHUNK_SIZE as i32),
                    );
                    if let (Some(reg), Some(mat)) =
                        (mesh_registry.as_mut(), chunk_material.as_deref())
                    {
                        sync_chunk_render(&mut commands, w, cpos, reg, &mut meshes, mat);
                    }
                    if let Some(ref mut lr) = light_registry {
                        crate::simulation::lighting::sync_voxel_light(&mut commands, w, pos, lr);
                    }
                }
            }
        }

        let target_fade = if want_lit { 1.0f32 } else { 0.0f32 };
        *fire_fade += (target_fade - *fire_fade) * (1.0 - (-6.0 * dt).exp());
    } else {
        *fire_fade = 1.0;
    }

    // Subtle living campfire flicker (tracks only Voxel::Campfire in VoxelLightRegistry;
    // lanterns, candles, and torches stay crisp and never leave ghost lights when removed!)
    if let Some(ref lr) = light_registry {
        let flicker = (t * 7.3).sin() * 0.08 + (t * 13.7).cos() * 0.05 + (t * 23.1).sin() * 0.03;
        for state in lr.entries.values() {
            if state.voxel == Voxel::Campfire
                && let Ok(mut light) = point_lights.get_mut(state.entity)
            {
                light.intensity = 145_000.0 * (1.0 + flicker) * *fire_fade;
            }
        }
    }

    // When editing the diorama, let the player move & look freely!
    if diorama.editing {
        return;
    }

    let phase = main_menu_phase
        .as_deref()
        .copied()
        .unwrap_or(MainMenuPhase::Splash);

    let has_character = character_ready.as_ref().is_some_and(|r| r.0);

    // Choose cinematic camera target based on current menu screen
    let (target_pos, target_look, show_character) = match state {
        MenuState::RaceSelection => {
            let seat = Vec3::from_array(diorama.data.seat_pos);
            let zoom_t = creator_cam
                .as_ref()
                .map_or(0.0, |c| c.zoom_t)
                .clamp(0.0, 1.0);
            let h_scale = selected_race
                .as_ref()
                .map_or(1.0, |r| r.0.proportions().root_scale.y);
            let head_y = -0.48 + 1.56 * h_scale;

            // Hero stepped slightly further forward off the wooden bench (1.18m along seat forward)
            let full_look = seat + Vec3::new(0.28, 0.64, 1.12);
            let full_pos = seat + Vec3::new(1.56, 0.98, 3.88);
            let face_look = seat + Vec3::new(0.28, head_y, 1.14);
            let face_pos = seat + Vec3::new(0.76, head_y + 0.08, 2.30);

            (
                full_pos.lerp(face_pos, zoom_t),
                full_look.lerp(face_look, zoom_t),
                true,
            )
        }
        MenuState::MainMenu if phase == MainMenuPhase::Splash => (
            Vec3::from_array(diorama.data.camera_splash_pos),
            Vec3::from_array(diorama.data.camera_splash_look),
            false,
        ),
        _ => (
            Vec3::from_array(diorama.data.camera_action_pos),
            Vec3::from_array(diorama.data.camera_action_look),
            has_character, // Only show the hero on the bench once a character is created (or in Create Character)
        ),
    };

    // Silky exponential glide + subtle breathing parallax
    let blend = 1.0 - (-3.5 * dt).exp();
    diorama.cam_pos = diorama.cam_pos.lerp(target_pos, blend);
    diorama.cam_look = diorama.cam_look.lerp(target_look, blend);

    let sway = Vec3::new((t * 0.35).sin() * 0.14, (t * 0.25).cos() * 0.06, 0.0);
    if let Ok(mut cam_tf) = camera_q.single_mut() {
        cam_tf.translation = diorama.cam_pos + sway;
        cam_tf.look_at(diorama.cam_look, Vec3::Y);
    }

    // Place the live 3D character by the campfire log (hidden on Splash, visible on Action Menu & Race Selection)
    if let Ok((mut player_tf, mut motion)) = player_q.single_mut() {
        player_tf.translation = Vec3::from_array(diorama.data.seat_pos);
        player_tf.rotation = Quat::from_rotation_y(diorama.data.seat_yaw);
        motion.velocity = Vec3::ZERO;
        motion.grounded = true;
    }
    for mut vis in &mut model_vis_q {
        *vis = if show_character {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

#[derive(SystemParam)]
pub(super) struct DioramaEditorWorld<'w> {
    pub(super) world: ResMut<'w, VoxelWorld>,
    pub(super) registry: ResMut<'w, ChunkMeshRegistry>,
    pub(super) meshes: ResMut<'w, Assets<Mesh>>,
    pub(super) chunk_material: Option<Res<'w, ChunkMaterial>>,
}

#[derive(SystemParam)]
pub(super) struct DioramaEditorPlayerItems<'w> {
    pub(super) game_mode: Option<ResMut<'w, GameMode>>,
    pub(super) hotbar: Option<ResMut<'w, Hotbar>>,
    pub(super) inventory: Option<ResMut<'w, PlayerInventory>>,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn handle_diorama_editor_controls(
    mut commands: Commands,
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    menu_state: Res<State<MenuState>>,
    mut next_state: ResMut<NextState<MenuState>>,
    mut menu_return_target: Option<ResMut<super::super::MenuReturnTarget>>,
    world_session: Option<Res<WorldSession>>,
    mut diorama: ResMut<MenuDioramaState>,
    mut editor_world: DioramaEditorWorld,
    mut player_items: DioramaEditorPlayerItems,
    mut fluid_queue: Option<ResMut<crate::simulation::fluid::FluidUpdateQueue>>,
    mut toast_state: Option<ResMut<crate::player::hud::GameModeToastState>>,
    mut player_q: Query<(&mut Transform, &mut PlayerMotion), (With<Player>, Without<PlayerCamera>)>,
    mut camera_q: Query<(&Transform, &mut PlayerCamera), Without<Player>>,
) {
    if world_session.as_ref().is_some_and(|s| s.is_active) || !diorama.loaded {
        return;
    }

    // Update temporary status toast timer
    if let Some((_, ref mut timer)) = diorama.status_toast {
        *timer -= time.delta_secs();
        if *timer <= 0.0 {
            diorama.status_toast = None;
        }
    }

    // Enter Diorama Edit Mode ONLY via the "Edit Menu Diorama" button in Settings
    if !diorama.editing
        && matches!(*menu_state.get(), MenuState::MainMenu | MenuState::Settings)
        && diorama.request_enter_edit
    {
        diorama.request_enter_edit = false;
        if let Some(ref mut rt) = menu_return_target {
            rt.0 = MenuState::Pause;
        }
        enter_diorama_edit_mode(
            &mut diorama,
            &mut next_state,
            player_items.game_mode.as_deref_mut(),
            player_items.hotbar.as_deref_mut(),
            player_items.inventory.as_deref_mut(),
            &mut player_q,
            &mut camera_q,
        );
        return;
    }

    if !diorama.editing {
        return;
    }

    // Exit editor cleanly when ESC -> Quit / Return to Main Menu sets `request_exit_edit`
    if diorama.request_exit_edit {
        diorama.request_exit_edit = false;
        if let Some(ref mat) = editor_world.chunk_material {
            populate_world_with_diorama(
                &mut commands,
                &mut editor_world.world,
                &mut editor_world.registry,
                &mut editor_world.meshes,
                mat,
                &diorama.data,
                fluid_queue.as_deref_mut(),
            );
        }
        restore_diorama_player_items(&mut diorama, &mut player_items);
        diorama.editing = false;
        if let Some(ref mut rt) = menu_return_target {
            rt.0 = MenuState::MainMenu;
        }
        next_state.set(MenuState::MainMenu);
        return;
    }

    // F11: Update current camera viewpoint as Main Menu camera (use ESC -> Save World to persist)
    if keyboard.just_pressed(KeyCode::F11)
        && let Ok((cam_tf, _)) = camera_q.single()
    {
        let pos = cam_tf.translation;
        let look = pos + cam_tf.forward().as_vec3() * 10.0;
        diorama.data.camera_action_pos = pos.to_array();
        diorama.data.camera_action_look = look.to_array();
        diorama.data.camera_splash_pos = (pos + Vec3::new(1.2, 0.4, 0.2)).to_array();
        diorama.data.camera_splash_look = look.to_array();
        if let Some(ref mut toast) = toast_state {
            toast.show_message("Menu camera updated! Press ESC -> Save World to save.");
        }
    }
}

pub(super) fn restore_diorama_player_items(
    diorama: &mut MenuDioramaState,
    player_items: &mut DioramaEditorPlayerItems,
) {
    let Some(backup) = diorama.saved_backup.take() else {
        return;
    };
    if let (Some(saved_gm), Some(gm)) = (backup.game_mode, player_items.game_mode.as_deref_mut()) {
        *gm = saved_gm;
    }
    if let (Some(saved_hb), Some(hb)) = (backup.hotbar, player_items.hotbar.as_deref_mut()) {
        *hb = saved_hb;
    }
    if let (Some(saved_inv), Some(inv)) = (backup.inventory, player_items.inventory.as_deref_mut())
    {
        *inv = saved_inv;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn enter_diorama_edit_mode(
    diorama: &mut MenuDioramaState,
    next_state: &mut NextState<MenuState>,
    game_mode: Option<&mut GameMode>,
    hotbar: Option<&mut Hotbar>,
    inventory: Option<&mut PlayerInventory>,
    player_q: &mut Query<
        (&mut Transform, &mut PlayerMotion),
        (With<Player>, Without<PlayerCamera>),
    >,
    camera_q: &mut Query<(&Transform, &mut PlayerCamera), Without<Player>>,
) {
    diorama.saved_backup = Some(DioramaEditorBackup {
        game_mode: game_mode.as_deref().copied(),
        hotbar: hotbar.as_deref().cloned(),
        inventory: inventory.as_deref().cloned(),
    });
    diorama.editing = true;
    diorama.request_exit_edit = false;
    if let Some(gm) = game_mode {
        *gm = GameMode::Creative;
    }

    // Clear hotbar & inventory so the editor opens spotless and empty
    if let Some(hb) = hotbar {
        hb.slots.fill(None);
        hb.counts.fill(0);
        hb.active_slot = 0;
    }
    if let Some(inv) = inventory {
        inv.slots.fill(None);
        inv.counts.fill(0);
        inv.offhand_slot = None;
        inv.offhand_count = 0;
        inv.utility_slot = None;
        inv.utility_count = 0;
        inv.ring_slot = None;
        inv.ring_count = 0;
        inv.necklace_slot = None;
        inv.necklace_count = 0;
    }

    // Spawn at the EXACT current menu camera position & look direction (hovering in flight)
    let mut spawn_pos = diorama.cam_pos - Vec3::Y * PLAYER_EYE_HEIGHT;
    if let Ok((cam_tf, mut ctrl)) = camera_q.single_mut() {
        spawn_pos = cam_tf.translation - Vec3::Y * PLAYER_EYE_HEIGHT;
        let (yaw, pitch, _) = cam_tf.rotation.to_euler(EulerRot::YXZ);
        ctrl.yaw = yaw;
        ctrl.pitch = pitch;
    }
    if let Ok((mut tf, mut motion)) = player_q.single_mut() {
        tf.translation = spawn_pos;
        motion.velocity = Vec3::ZERO;
        motion.flying = true;
        motion.grounded = false;
    }

    next_state.set(MenuState::None);
}
