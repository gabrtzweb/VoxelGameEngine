use super::*;
use bevy::prelude::*;
use bevy::{picking::hover::Hovered, ui_widgets::Button};

use crate::{
    audio::AudioSettings,
    core::{AppFont, DynamicFpsSettings, LocalConfig, Localization},
    environment::EnvironmentState,
    meshing::{ChunkMaterial, VoxelTextureRegistry},
    world::{ChunkStreamingQueues, ChunkStreamingSettings, VoxelWorld},
};

use super::super::{MenuReturnTarget, MenuState, ScreenMode};

pub(super) fn handle_settings_buttons(
    interaction_query: Query<(&Hovered, &SettingsAction), With<Button>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut chunk_settings: ResMut<ChunkStreamingSettings>,
    mut local_config: ResMut<LocalConfig>,
    (mut audio_settings, mut output_devices): (
        ResMut<AudioSettings>,
        Option<ResMut<crate::audio::AudioOutputDevices>>,
    ),
    mut settings_tab: ResMut<SettingsTab>,
    mut detail_open: ResMut<SettingsDetailOpen>,
    mut loc: ResMut<Localization>,
    _env_state: Option<Res<EnvironmentState>>,
    mut dynamic_fps_settings: Option<ResMut<DynamicFpsSettings>>,
    mut debug_hud_settings: Option<ResMut<crate::core::DebugHudSettings>>,
    menu_return_target: Res<MenuReturnTarget>,
    mut next_state: ResMut<NextState<MenuState>>,
    (mut chunk_material, mut texture_registry, mut streaming_queues, world, mut diorama): (
        Option<ResMut<ChunkMaterial>>,
        Option<ResMut<VoxelTextureRegistry>>,
        Option<ResMut<ChunkStreamingQueues>>,
        Option<Res<VoxelWorld>>,
        Option<ResMut<crate::menu::diorama::MenuDioramaState>>,
    ),
    (mut window_query, monitor_query): (
        Query<&mut Window, With<bevy::window::PrimaryWindow>>,
        Query<&bevy::window::Monitor, With<bevy::window::PrimaryMonitor>>,
    ),
) {
    let primary_monitor = monitor_query.iter().next();
    let left_clicked = mouse.just_pressed(MouseButton::Left);

    for (hovered, action) in &interaction_query {
        let is_hovered = hovered.get();

        if is_hovered && left_clicked {
            let mut sync_config = true;
            match action {
                SettingsAction::SwitchTab(tab) => {
                    if detail_open.0 && *settings_tab == *tab {
                        detail_open.0 = false;
                    } else {
                        *settings_tab = *tab;
                        detail_open.0 = true;
                        if *tab == SettingsTab::Audio
                            && let Some(ref mut devices) = output_devices
                        {
                            devices.refresh();
                        }
                    }
                    sync_config = false;
                }
                SettingsAction::DecLanguage => {
                    let next = loc.active_locale.prev();
                    loc.set_locale(next);
                    local_config.language = next.code().to_string();
                }
                SettingsAction::IncLanguage => {
                    let next = loc.active_locale.next();
                    loc.set_locale(next);
                    local_config.language = next.code().to_string();
                }
                SettingsAction::PrevAudioOutput => {
                    if let Some(ref mut devices) = output_devices {
                        devices.cycle_prev();
                        local_config.audio_output_device = devices.selected_device.clone();
                    }
                }
                SettingsAction::NextAudioOutput => {
                    if let Some(ref mut devices) = output_devices {
                        devices.cycle_next();
                        local_config.audio_output_device = devices.selected_device.clone();
                    }
                }
                SettingsAction::DecMasterVol => {
                    local_config.master_volume =
                        crate::core::config::step_volume_down(local_config.master_volume);
                    audio_settings.master_volume = local_config.master_volume;
                }
                SettingsAction::IncMasterVol => {
                    local_config.master_volume =
                        crate::core::config::step_volume_up(local_config.master_volume);
                    audio_settings.master_volume = local_config.master_volume;
                }
                SettingsAction::DecMusicVol => {
                    local_config.music_volume =
                        crate::core::config::step_volume_down(local_config.music_volume);
                    audio_settings.music_volume = local_config.music_volume;
                }
                SettingsAction::IncMusicVol => {
                    local_config.music_volume =
                        crate::core::config::step_volume_up(local_config.music_volume);
                    audio_settings.music_volume = local_config.music_volume;
                }
                SettingsAction::DecWeatherVol => {
                    local_config.weather_volume =
                        crate::core::config::step_volume_down(local_config.weather_volume);
                    audio_settings.weather_volume = local_config.weather_volume;
                }
                SettingsAction::IncWeatherVol => {
                    local_config.weather_volume =
                        crate::core::config::step_volume_up(local_config.weather_volume);
                    audio_settings.weather_volume = local_config.weather_volume;
                }
                SettingsAction::DecSfxVol => {
                    local_config.sfx_volume =
                        crate::core::config::step_volume_down(local_config.sfx_volume);
                    audio_settings.sfx_volume = local_config.sfx_volume;
                }
                SettingsAction::IncSfxVol => {
                    local_config.sfx_volume =
                        crate::core::config::step_volume_up(local_config.sfx_volume);
                    audio_settings.sfx_volume = local_config.sfx_volume;
                }
                SettingsAction::DecAmbientVol => {
                    local_config.ambient_volume =
                        crate::core::config::step_volume_down(local_config.ambient_volume);
                    audio_settings.ambient_volume = local_config.ambient_volume;
                }
                SettingsAction::IncAmbientVol => {
                    local_config.ambient_volume =
                        crate::core::config::step_volume_up(local_config.ambient_volume);
                    audio_settings.ambient_volume = local_config.ambient_volume;
                }
                SettingsAction::DecRenderScale => {
                    local_config.render_scale =
                        crate::core::config::prev_render_scale(local_config.render_scale);
                }
                SettingsAction::IncRenderScale => {
                    local_config.render_scale =
                        crate::core::config::next_render_scale(local_config.render_scale);
                }
                SettingsAction::DecTargetFps => {
                    local_config.target_fps = local_config.target_fps.prev();
                    if let Some(ref mut dyn_fps) = dynamic_fps_settings {
                        dyn_fps.active_target_fps = local_config.target_fps.to_fps();
                    }
                }
                SettingsAction::IncTargetFps => {
                    local_config.target_fps = local_config.target_fps.next();
                    if let Some(ref mut dyn_fps) = dynamic_fps_settings {
                        dyn_fps.active_target_fps = local_config.target_fps.to_fps();
                    }
                }
                SettingsAction::DecMeshUploadBudget => {
                    local_config.mesh_upload_budget = crate::core::config::prev_mesh_upload_budget(
                        local_config.mesh_upload_budget,
                    );
                    chunk_settings.mesh_upload_budget = local_config.mesh_upload_budget;
                }
                SettingsAction::IncMeshUploadBudget => {
                    local_config.mesh_upload_budget = crate::core::config::next_mesh_upload_budget(
                        local_config.mesh_upload_budget,
                    );
                    chunk_settings.mesh_upload_budget = local_config.mesh_upload_budget;
                }
                SettingsAction::ToggleGodRays => {
                    local_config.god_rays_enabled = !local_config.god_rays_enabled;
                }
                SettingsAction::ToggleTransmission => {
                    local_config.transmission_enabled = !local_config.transmission_enabled;
                }
                SettingsAction::DecAntiAliasing => {
                    local_config.anti_aliasing = local_config.anti_aliasing.prev();
                }
                SettingsAction::IncAntiAliasing => {
                    local_config.anti_aliasing = local_config.anti_aliasing.next();
                }
                SettingsAction::DecShadowQuality => {
                    local_config.shadow_quality = local_config.shadow_quality.prev();
                }
                SettingsAction::IncShadowQuality => {
                    local_config.shadow_quality = local_config.shadow_quality.next();
                }
                SettingsAction::DecCloudQuality => {
                    local_config.cloud_quality = local_config.cloud_quality.prev();
                }
                SettingsAction::IncCloudQuality => {
                    local_config.cloud_quality = local_config.cloud_quality.next();
                }
                SettingsAction::DecLeavesStyle | SettingsAction::IncLeavesStyle => {
                    local_config.leaves_style = if matches!(*action, SettingsAction::DecLeavesStyle)
                    {
                        local_config.leaves_style.prev()
                    } else {
                        local_config.leaves_style.next()
                    };
                    if let Some(ref mut reg) = texture_registry {
                        reg.leaves_style = local_config.leaves_style;
                    }
                    if let Some(ref mut mat) = chunk_material {
                        mat.texture_registry.leaves_style = local_config.leaves_style;
                    }
                    if let Some(ref world) = world
                        && let Some(ref mut queues) = streaming_queues
                    {
                        for (&coord, _) in world.iter_chunks() {
                            queues.enqueue_remesh(coord);
                        }
                    }
                }
                SettingsAction::DecCloudDistance => {
                    local_config.cloud_render_distance =
                        (local_config.cloud_render_distance - 8).max(16);
                }
                SettingsAction::IncCloudDistance => {
                    local_config.cloud_render_distance =
                        (local_config.cloud_render_distance + 8).min(128);
                }
                SettingsAction::ToggleDynamicFov => {
                    local_config.dynamic_fov_enabled = !local_config.dynamic_fov_enabled;
                }
                SettingsAction::DecScreenMode => {
                    let next_mode = local_config.screen_mode_enum().prev();
                    local_config.set_screen_mode(next_mode);
                    if let Ok(mut window) = window_query.single_mut() {
                        window.mode = next_mode.to_window_mode_with_resolution(
                            local_config.fullscreen_resolution,
                            primary_monitor,
                        );
                    }
                }
                SettingsAction::IncScreenMode => {
                    let next_mode = local_config.screen_mode_enum().next();
                    local_config.set_screen_mode(next_mode);
                    if let Ok(mut window) = window_query.single_mut() {
                        window.mode = next_mode.to_window_mode_with_resolution(
                            local_config.fullscreen_resolution,
                            primary_monitor,
                        );
                    }
                }
                SettingsAction::DecFullscreenRes => {
                    let list = available_fullscreen_resolutions(primary_monitor);
                    let cur = if local_config.fullscreen_resolution[0] > 0 {
                        list.iter()
                            .position(|&r| r == local_config.fullscreen_resolution)
                            .unwrap_or(list.len().saturating_sub(1))
                    } else {
                        list.len().saturating_sub(1)
                    };
                    let next = list[(cur + list.len() - 1) % list.len()];
                    local_config.fullscreen_resolution = next;
                    let screen_mode = local_config.screen_mode_enum();
                    if screen_mode == ScreenMode::ExclusiveFullscreen
                        && let Ok(mut window) = window_query.single_mut()
                    {
                        window.mode =
                            screen_mode.to_window_mode_with_resolution(next, primary_monitor);
                    }
                }
                SettingsAction::IncFullscreenRes => {
                    let list = available_fullscreen_resolutions(primary_monitor);
                    let cur = if local_config.fullscreen_resolution[0] > 0 {
                        list.iter()
                            .position(|&r| r == local_config.fullscreen_resolution)
                            .unwrap_or(list.len().saturating_sub(1))
                    } else {
                        list.len().saturating_sub(1)
                    };
                    let next = list[(cur + 1) % list.len()];
                    local_config.fullscreen_resolution = next;
                    let screen_mode = local_config.screen_mode_enum();
                    if screen_mode == ScreenMode::ExclusiveFullscreen
                        && let Ok(mut window) = window_query.single_mut()
                    {
                        window.mode =
                            screen_mode.to_window_mode_with_resolution(next, primary_monitor);
                    }
                }
                SettingsAction::DecMenuBlur => {
                    local_config.menu_blur_intensity = local_config.menu_blur_intensity.prev();
                }
                SettingsAction::IncMenuBlur => {
                    local_config.menu_blur_intensity = local_config.menu_blur_intensity.next();
                }
                SettingsAction::DecBackgroundDimming => {
                    local_config.background_dimming = local_config.background_dimming.prev();
                }
                SettingsAction::IncBackgroundDimming => {
                    local_config.background_dimming = local_config.background_dimming.next();
                }
                SettingsAction::DecRenderDistance => {
                    chunk_settings.render_distance = (chunk_settings.render_distance - 1).max(2);
                }
                SettingsAction::IncRenderDistance => {
                    chunk_settings.render_distance = (chunk_settings.render_distance + 1).min(16);
                }
                SettingsAction::DecLodDistance => {
                    chunk_settings.lod_render_distance =
                        (chunk_settings.lod_render_distance - 2).max(0);
                }
                SettingsAction::IncLodDistance => {
                    chunk_settings.lod_render_distance =
                        (chunk_settings.lod_render_distance + 2).min(64);
                }
                SettingsAction::DecSimulationDistance => {
                    chunk_settings.simulation_distance =
                        (chunk_settings.simulation_distance - 1).max(2);
                }
                SettingsAction::IncSimulationDistance => {
                    chunk_settings.simulation_distance =
                        (chunk_settings.simulation_distance + 1).min(8);
                }
                SettingsAction::DecFov => {
                    local_config.fov_degrees = (local_config.fov_degrees - 5.0).max(60.0);
                }
                SettingsAction::IncFov => {
                    local_config.fov_degrees = (local_config.fov_degrees + 5.0).min(110.0);
                }
                SettingsAction::ToggleFog => {
                    local_config.fog_enabled = !local_config.fog_enabled;
                }
                SettingsAction::ToggleAtmosphericFog => {
                    local_config.atmospheric_fog_enabled = !local_config.atmospheric_fog_enabled;
                }
                SettingsAction::ToggleViewBobbing => {
                    local_config.view_bobbing = !local_config.view_bobbing;
                }
                SettingsAction::DecScreenEffects => {
                    local_config.screen_effects = local_config.screen_effects.prev();
                }
                SettingsAction::IncScreenEffects => {
                    local_config.screen_effects = local_config.screen_effects.next();
                }
                SettingsAction::ToggleProceduralGrass => {
                    local_config.grass_enabled = !local_config.grass_enabled;
                    if let Some(ref mut reg) = texture_registry {
                        reg.grass_enabled = local_config.grass_enabled;
                    }
                    if let Some(ref mut mat) = chunk_material {
                        mat.texture_registry.grass_enabled = local_config.grass_enabled;
                    }
                    if let Some(ref world) = world
                        && let Some(ref mut queues) = streaming_queues
                    {
                        for (&coord, _) in world.iter_chunks() {
                            queues.enqueue_remesh(coord);
                        }
                    }
                }
                SettingsAction::DecGrassDensity => {
                    local_config.grass_density =
                        crate::core::config::prev_grass_density(local_config.grass_density);
                    if let Some(ref mut reg) = texture_registry {
                        reg.grass_density = local_config.grass_density;
                    }
                    if let Some(ref mut mat) = chunk_material {
                        mat.texture_registry.grass_density = local_config.grass_density;
                    }
                    if let Some(ref world) = world
                        && let Some(ref mut queues) = streaming_queues
                    {
                        for (&coord, _) in world.iter_chunks() {
                            queues.enqueue_remesh(coord);
                        }
                    }
                }
                SettingsAction::IncGrassDensity => {
                    local_config.grass_density =
                        crate::core::config::next_grass_density(local_config.grass_density);
                    if let Some(ref mut reg) = texture_registry {
                        reg.grass_density = local_config.grass_density;
                    }
                    if let Some(ref mut mat) = chunk_material {
                        mat.texture_registry.grass_density = local_config.grass_density;
                    }
                    if let Some(ref world) = world
                        && let Some(ref mut queues) = streaming_queues
                    {
                        for (&coord, _) in world.iter_chunks() {
                            queues.enqueue_remesh(coord);
                        }
                    }
                }
                SettingsAction::ToggleVsync => {
                    local_config.vsync_enabled = !local_config.vsync_enabled;
                    if let Ok(mut window) = window_query.single_mut() {
                        window.present_mode = local_config.present_mode();
                    }
                }
                SettingsAction::ToggleDynamicFps => {
                    local_config.dynamic_fps_enabled = !local_config.dynamic_fps_enabled;
                    if let Some(ref mut dyn_fps) = dynamic_fps_settings {
                        dyn_fps.enabled = local_config.dynamic_fps_enabled;
                    }
                }
                SettingsAction::DecCoatedTextures => {
                    local_config.coated_textures = local_config.coated_textures.prev();
                }
                SettingsAction::IncCoatedTextures => {
                    local_config.coated_textures = local_config.coated_textures.next();
                }
                SettingsAction::DecHybridPbr => {
                    local_config.hybrid_pbr = local_config.hybrid_pbr.prev();
                }
                SettingsAction::IncHybridPbr => {
                    local_config.hybrid_pbr = local_config.hybrid_pbr.next();
                }
                SettingsAction::TogglePainterlyMode => {
                    local_config.painterly_enabled = !local_config.painterly_enabled;
                }
                SettingsAction::ToggleWavingFoliage => {
                    local_config.waving_foliage = !local_config.waving_foliage;
                }
                SettingsAction::ToggleLeafCulling => {
                    local_config.leaf_culling = !local_config.leaf_culling;
                    if let Some(ref mut reg) = texture_registry {
                        reg.leaf_culling = local_config.leaf_culling;
                    }
                    if let Some(ref mut mat) = chunk_material {
                        mat.texture_registry.leaf_culling = local_config.leaf_culling;
                    }
                    if let Some(ref world) = world
                        && let Some(ref mut queues) = streaming_queues
                    {
                        for (&coord, _) in world.iter_chunks() {
                            queues.enqueue_remesh(coord);
                        }
                    }
                }
                SettingsAction::ToggleConnectedTextures => {
                    local_config.connected_textures = !local_config.connected_textures;
                    if let Some(ref mut reg) = texture_registry {
                        reg.connected_textures = local_config.connected_textures;
                    }
                    if let Some(ref mut mat) = chunk_material {
                        mat.texture_registry.connected_textures = local_config.connected_textures;
                    }
                    if let Some(ref world) = world
                        && let Some(ref mut queues) = streaming_queues
                    {
                        for (&coord, _) in world.iter_chunks() {
                            queues.enqueue_remesh(coord);
                        }
                    }
                }
                SettingsAction::DecMenuPause => {
                    local_config.menu_pause_mode = local_config.menu_pause_mode.prev();
                }
                SettingsAction::IncMenuPause => {
                    local_config.menu_pause_mode = local_config.menu_pause_mode.next();
                }
                SettingsAction::ToggleMouseLockBorderless => {
                    local_config.mouse_lock_borderless = !local_config.mouse_lock_borderless;
                }
                SettingsAction::DecAutoSave => {
                    let steps = [0u32, 5, 10, 15];
                    let idx = steps
                        .iter()
                        .position(|&m| m == local_config.auto_save_minutes)
                        .unwrap_or(2);
                    local_config.auto_save_minutes = steps[(idx + steps.len() - 1) % steps.len()];
                }
                SettingsAction::IncAutoSave => {
                    let steps = [0u32, 5, 10, 15];
                    let idx = steps
                        .iter()
                        .position(|&m| m == local_config.auto_save_minutes)
                        .unwrap_or(2);
                    local_config.auto_save_minutes = steps[(idx + 1) % steps.len()];
                }
                SettingsAction::DecCameraSmoothing => {
                    local_config.camera_smoothing = local_config.camera_smoothing.saturating_sub(1);
                }
                SettingsAction::IncCameraSmoothing => {
                    local_config.camera_smoothing = (local_config.camera_smoothing + 1).min(3);
                }
                SettingsAction::DecThirdPersonDist => {
                    local_config.third_person_distance =
                        (local_config.third_person_distance - 0.5).clamp(1.5, 8.0);
                }
                SettingsAction::IncThirdPersonDist => {
                    local_config.third_person_distance =
                        (local_config.third_person_distance + 0.5).clamp(1.5, 8.0);
                }
                SettingsAction::ToggleThirdPersonShoulder => {
                    local_config.third_person_over_shoulder =
                        !local_config.third_person_over_shoulder;
                }
                SettingsAction::ToggleThirdPersonFreeOrbit => {
                    local_config.third_person_free_orbit = !local_config.third_person_free_orbit;
                }
                SettingsAction::DecUiVol => {
                    local_config.ui_volume = (local_config.ui_volume - 0.05).clamp(0.0, 1.0);
                    audio_settings.ui_volume = local_config.ui_volume;
                }
                SettingsAction::IncUiVol => {
                    local_config.ui_volume = (local_config.ui_volume + 0.05).clamp(0.0, 1.0);
                    audio_settings.ui_volume = local_config.ui_volume;
                }
                SettingsAction::ToggleMuteUnfocus => {
                    local_config.mute_on_unfocus = !local_config.mute_on_unfocus;
                    audio_settings.mute_on_unfocus = local_config.mute_on_unfocus;
                }
                SettingsAction::DecFpsHud => {
                    local_config.fps_hud_mode = local_config.fps_hud_mode.prev();
                    if let Some(ref mut hud) = debug_hud_settings {
                        hud.mode = local_config.fps_hud_mode;
                        if hud.mode != crate::core::DebugHudMode::Hidden {
                            hud.prev_mode = hud.mode;
                        }
                    }
                }
                SettingsAction::IncFpsHud => {
                    local_config.fps_hud_mode = local_config.fps_hud_mode.next();
                    if let Some(ref mut hud) = debug_hud_settings {
                        hud.mode = local_config.fps_hud_mode;
                        if hud.mode != crate::core::DebugHudMode::Hidden {
                            hud.prev_mode = hud.mode;
                        }
                    }
                }
                SettingsAction::ToggleScreenshotMode => {
                    local_config.screenshot_mode = local_config.screenshot_mode.toggle();
                }
                SettingsAction::ToggleHighContrastCrosshair => {
                    local_config.high_contrast_crosshair = !local_config.high_contrast_crosshair;
                }
                SettingsAction::ToggleDynamicCrosshair => {
                    local_config.dynamic_crosshair = !local_config.dynamic_crosshair;
                }
                SettingsAction::ToggleMainHand => {
                    local_config.left_handed = !local_config.left_handed;
                }
                SettingsAction::TogglePixelatedShadows => {
                    local_config.pixelated_shadows = !local_config.pixelated_shadows;
                }
                SettingsAction::DecBloomMode => {
                    local_config.bloom_mode = local_config.bloom_mode.prev();
                    local_config.hdr_bloom = local_config.bloom_mode != crate::core::BloomMode::Off;
                }
                SettingsAction::IncBloomMode => {
                    local_config.bloom_mode = local_config.bloom_mode.next();
                    local_config.hdr_bloom = local_config.bloom_mode != crate::core::BloomMode::Off;
                }
                SettingsAction::ToggleDepthBlur => {
                    local_config.depth_blur = !local_config.depth_blur;
                }
                SettingsAction::DecVignette => {
                    local_config.vignette = local_config.vignette.prev();
                }
                SettingsAction::IncVignette => {
                    local_config.vignette = local_config.vignette.next();
                }
                SettingsAction::DecChromaticAberration => {
                    local_config.chromatic_aberration = local_config.chromatic_aberration.prev();
                }
                SettingsAction::IncChromaticAberration => {
                    local_config.chromatic_aberration = local_config.chromatic_aberration.next();
                }
                SettingsAction::ToggleDynamicLighting => {
                    local_config.dynamic_lighting = !local_config.dynamic_lighting;
                }
                SettingsAction::ToggleWaterReflections => {
                    local_config.water_reflections_ssr = !local_config.water_reflections_ssr;
                }
                SettingsAction::ToggleCloudShadows => {
                    local_config.cloud_shadows = !local_config.cloud_shadows;
                }
                SettingsAction::ToggleFoliageSss => {
                    local_config.foliage_sss = !local_config.foliage_sss;
                }
                SettingsAction::ToggleAuroraBorealis => {
                    local_config.aurora_borealis = !local_config.aurora_borealis;
                }
                SettingsAction::ToggleRainPuddles => {
                    local_config.rain_puddles = !local_config.rain_puddles;
                }
                SettingsAction::Back => {
                    next_state.set(menu_return_target.0);
                    sync_config = false;
                }
                SettingsAction::EditDiorama => {
                    if let Some(ref mut d) = diorama {
                        d.request_enter_edit = true;
                    }
                    sync_config = false;
                }
            }

            if sync_config {
                local_config.render_distance = chunk_settings.render_distance;
                local_config.lod_render_distance = chunk_settings.lod_render_distance;
                local_config.simulation_distance = chunk_settings.simulation_distance;
                local_config.mesh_upload_budget = chunk_settings.mesh_upload_budget;
                local_config.save_debounced();
            }
        }
    }
}

pub(super) fn handle_language_changed(
    loc: Res<Localization>,
    mut commands: Commands,
    query: Query<Entity, With<SettingsMenuRoot>>,
    chunk_settings: Res<ChunkStreamingSettings>,
    local_config: Res<LocalConfig>,
    audio_settings: Res<AudioSettings>,
    output_devices: Option<Res<crate::audio::AudioOutputDevices>>,
    settings_tab: Res<SettingsTab>,
    detail_open: Res<SettingsDetailOpen>,
    app_font: Option<Res<AppFont>>,
    kit: Res<crate::menu::theme::DarkFantasyUiKit>,
    menu_return_target: Res<MenuReturnTarget>,
    monitor_query: Query<&bevy::window::Monitor, With<bevy::window::PrimaryMonitor>>,
) {
    if !loc.is_changed() || loc.is_added() {
        return;
    }
    for entity in &query {
        commands.entity(entity).despawn();
    }
    spawn_settings_menu(
        commands,
        chunk_settings,
        local_config,
        audio_settings,
        output_devices,
        settings_tab,
        detail_open,
        loc,
        app_font,
        kit,
        menu_return_target,
        monitor_query,
    );
}

pub(super) fn update_settings_labels(
    chunk_settings: Res<ChunkStreamingSettings>,
    local_config: Res<LocalConfig>,
    loc: Res<Localization>,
    env_state: Option<Res<EnvironmentState>>,
    mut labels_query: Query<
        (
            &mut Text,
            (
                Option<&ScreenModeLabel>,
                Option<&TargetFpsLabel>,
                Option<&VsyncLabel>,
                Option<&DynamicFpsLabel>,
                Option<&RenderDistanceLabel>,
                Option<&LodDistanceLabel>,
                Option<&SimulationDistanceLabel>,
                Option<&MeshUploadBudgetLabel>,
                Option<&FovLabel>,
                Option<&DynamicFovLabel>,
                Option<&ViewBobbingLabel>,
            ),
            (
                Option<&RenderScaleLabel>,
                Option<&AntiAliasingLabel>,
                Option<&ShadowQualityLabel>,
                Option<&CloudQualityLabel>,
                Option<&LeavesStyleLabel>,
                Option<&CloudDistanceLabel>,
                Option<&GodRaysLabel>,
                Option<&FogLabel>,
                Option<&AtmosphericFogLabel>,
                Option<&TransmissionLabel>,
            ),
            (
                Option<&MenuBlurLabel>,
                Option<&BackgroundDimmingLabel>,
                Option<&ProceduralGrassLabel>,
                Option<&GrassDensityLabel>,
                Option<&PainterlyModeLabel>,
                Option<&HybridPbrLabel>,
                Option<&VignetteLabel>,
                Option<&ChromaticAberrationLabel>,
            ),
            (
                Option<&CoatedTexturesLabel>,
                Option<&WavingFoliageLabel>,
                Option<&LeafCullingLabel>,
                Option<&ConnectedTexturesLabel>,
                Option<&MenuPauseLabel>,
                Option<&PixelatedShadowsLabel>,
                Option<&HdrBloomLabel>,
                Option<&DepthBlurLabel>,
                Option<&DynamicLightingLabel>,
                Option<&WaterReflectionsLabel>,
                Option<&CloudShadowsLabel>,
                Option<&FoliageSssLabel>,
                Option<&AuroraBorealisLabel>,
                Option<&RainPuddlesLabel>,
            ),
        ),
        Or<(
            Or<(
                With<ScreenModeLabel>,
                With<TargetFpsLabel>,
                With<VsyncLabel>,
                With<DynamicFpsLabel>,
                With<RenderDistanceLabel>,
                With<LodDistanceLabel>,
                With<SimulationDistanceLabel>,
                With<MeshUploadBudgetLabel>,
                With<FovLabel>,
                With<DynamicFovLabel>,
                With<ViewBobbingLabel>,
            )>,
            Or<(
                With<RenderScaleLabel>,
                With<AntiAliasingLabel>,
                With<ShadowQualityLabel>,
                With<CloudQualityLabel>,
                With<LeavesStyleLabel>,
                With<CloudDistanceLabel>,
                With<GodRaysLabel>,
                With<FogLabel>,
                With<AtmosphericFogLabel>,
                With<TransmissionLabel>,
                With<MenuBlurLabel>,
                With<BackgroundDimmingLabel>,
            Or<(
                With<PainterlyModeLabel>,
                With<HybridPbrLabel>,
                With<DepthBlurLabel>,
                With<VignetteLabel>,
                With<ChromaticAberrationLabel>,
            )>,
            )>,
            Or<(
                With<ProceduralGrassLabel>,
                With<GrassDensityLabel>,
                With<CoatedTexturesLabel>,
                With<WavingFoliageLabel>,
                With<LeafCullingLabel>,
                With<ConnectedTexturesLabel>,
                With<MenuPauseLabel>,
                With<PixelatedShadowsLabel>,
                With<HdrBloomLabel>,
                With<DynamicLightingLabel>,
                With<WaterReflectionsLabel>,
                With<CloudShadowsLabel>,
                With<FoliageSssLabel>,
                With<AuroraBorealisLabel>,
                With<RainPuddlesLabel>,
            )>,
        )>,
    >,
) {
    let chunk_changed = chunk_settings.is_changed();
    let config_changed = local_config.is_changed();
    let env_changed = env_state.as_ref().is_some_and(|e| e.is_changed());

    if !chunk_changed && !config_changed && !env_changed {
        return;
    }

    for (
        mut text,
        (
            screen_mode,
            target_fps,
            vsync,
            dyn_fps,
            render_dist,
            lod_dist,
            sim_dist,
            mesh_uploads,
            fov,
            dynamic_fov,
            bobbing,
        ),
        (
            render_scale,
            anti_aliasing,
            shadow_quality,
            cloud_quality,
            leaves_style,
            cloud_distance,
            god_rays,
            fog,
            atmospheric_fog,
            transmission,
        ),
        (
            menu_blur,
            background_dimming,
            proc_grass,
            grass_density,
            painterly_mode,
            hybrid_pbr,
            vignette,
            chromatic_aberration,
        ),
        (
            coated_textures,
            waving_foliage,
            leaf_culling,
            connected_textures,
            menu_pause,
            pixelated_shadows,
            hdr_bloom,
            depth_blur,
            dynamic_lighting,
            water_reflections,
            cloud_shadows,
            foliage_sss,
            aurora_borealis,
            rain_puddles,
        ),
    ) in &mut labels_query
    {
        if config_changed {
            if render_scale.is_some() {
                text.0 = crate::core::config::format_render_scale(local_config.render_scale);
            } else if target_fps.is_some() {
                text.0 = format_target_fps(local_config.target_fps, &loc);
            } else if anti_aliasing.is_some() {
                text.0 = format_anti_aliasing(local_config.anti_aliasing, &loc);
            } else if shadow_quality.is_some() {
                text.0 = format_shadows(local_config.shadow_quality, &loc);
            } else if cloud_quality.is_some() {
                text.0 = format_clouds(local_config.cloud_quality, &loc);
            } else if leaves_style.is_some() {
                text.0 = format_leaves_style(local_config.leaves_style, &loc);
            } else if cloud_distance.is_some() {
                text.0 = loc.t_fmt(
                    "common.chunks",
                    &[&local_config.cloud_render_distance.to_string()],
                );
            } else if god_rays.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.god_rays"),
                    if local_config.god_rays_enabled {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            } else if transmission.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.transmission"),
                    if local_config.transmission_enabled {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            } else if mesh_uploads.is_some() {
                text.0 = loc.t_fmt(
                    "common.chunks",
                    &[&local_config.mesh_upload_budget.to_string()],
                );
            } else if proc_grass.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.procedural_grass"),
                    if local_config.grass_enabled {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            } else if grass_density.is_some() {
                text.0 = format_grass_density(local_config.grass_density, &loc);
            } else if coated_textures.is_some() {
                text.0 = format_coated_textures(local_config.coated_textures, &loc);
            } else if hybrid_pbr.is_some() {
                text.0 = format_hybrid_pbr(local_config.hybrid_pbr, &loc);
            } else if painterly_mode.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.painterly_mode"),
                    if local_config.painterly_enabled {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            } else if waving_foliage.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.waving_foliage"),
                    if local_config.waving_foliage {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            } else if leaf_culling.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.leaf_culling"),
                    if local_config.leaf_culling {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            } else if connected_textures.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.connected_textures"),
                    if local_config.connected_textures {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            } else if menu_pause.is_some() {
                text.0 = format_menu_pause(local_config.menu_pause_mode, &loc);
            } else if menu_blur.is_some() {
                text.0 = format_blur(local_config.menu_blur_intensity, &loc);
            } else if background_dimming.is_some() {
                text.0 = format_dimming(local_config.background_dimming, &loc);
            } else if screen_mode.is_some() {
                text.0 = format_screen_mode(local_config.screen_mode_enum(), &loc);
            } else if fov.is_some() {
                text.0 = format!("{}°", local_config.fov_degrees as i32);
            } else if dynamic_fov.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.fov_effects"),
                    if local_config.dynamic_fov_enabled {
                        loc.t("common.normal")
                    } else {
                        loc.t("common.reduced")
                    }
                );
            } else if fog.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.fog"),
                    if local_config.fog_enabled {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            } else if atmospheric_fog.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.atmospheric_fog"),
                    if local_config.atmospheric_fog_enabled {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            } else if bobbing.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.view_bobbing"),
                    if local_config.view_bobbing {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            } else if vsync.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.vsync"),
                    if local_config.vsync_enabled {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            } else if dyn_fps.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.dynamic_fps"),
                    if local_config.dynamic_fps_enabled {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            } else if pixelated_shadows.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.pixelated_shadows"),
                    if local_config.pixelated_shadows {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            } else if hdr_bloom.is_some() {
                text.0 = format_bloom_mode(local_config.bloom_mode, &loc);
            } else if depth_blur.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.depth_blur"),
                    if local_config.depth_blur {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            } else if vignette.is_some() {
                text.0 = format_vignette(local_config.vignette, &loc);
            } else if chromatic_aberration.is_some() {
                text.0 = format_chromatic_aberration(local_config.chromatic_aberration, &loc);
            } else if dynamic_lighting.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.dynamic_lighting"),
                    if local_config.dynamic_lighting {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            } else if water_reflections.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.water_reflections"),
                    if local_config.water_reflections_ssr {
                        loc.t("menu.settings.water_refl.ssr")
                    } else {
                        loc.t("menu.settings.water_refl.sky")
                    }
                );
            } else if cloud_shadows.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.cloud_shadows"),
                    if local_config.cloud_shadows {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            } else if foliage_sss.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.foliage_sss"),
                    if local_config.foliage_sss {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            } else if aurora_borealis.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.aurora_borealis"),
                    if local_config.aurora_borealis {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            } else if rain_puddles.is_some() {
                text.0 = format!(
                    "{}: {}",
                    loc.t("menu.settings.rain_puddles"),
                    if local_config.rain_puddles {
                        loc.t("common.enabled")
                    } else {
                        loc.t("common.disabled")
                    }
                );
            }
        }
        if chunk_changed {
            if render_dist.is_some() {
                text.0 = loc.t_fmt(
                    "common.chunks",
                    &[&chunk_settings.render_distance.to_string()],
                );
            } else if lod_dist.is_some() {
                text.0 = if chunk_settings.lod_render_distance == 0 {
                    loc.t("common.disabled").to_string()
                } else {
                    loc.t_fmt(
                        "common.chunks",
                        &[&chunk_settings.lod_render_distance.to_string()],
                    )
                };
            } else if sim_dist.is_some() {
                text.0 = loc.t_fmt(
                    "common.chunks",
                    &[&chunk_settings.simulation_distance.to_string()],
                );
            } else if mesh_uploads.is_some() {
                text.0 = loc.t_fmt(
                    "common.chunks",
                    &[&chunk_settings.mesh_upload_budget.to_string()],
                );
            }
        }
    }
}

pub(super) fn update_audio_settings_labels(
    audio_settings: Res<AudioSettings>,
    local_config: Res<LocalConfig>,
    mut volume_query: Query<
        (
            &mut Text,
            Option<&MasterVolLabel>,
            Option<&MusicVolLabel>,
            Option<&WeatherVolLabel>,
            Option<&SfxVolLabel>,
            Option<&AmbientVolLabel>,
        ),
        Or<(
            With<MasterVolLabel>,
            With<MusicVolLabel>,
            With<WeatherVolLabel>,
            With<SfxVolLabel>,
            With<AmbientVolLabel>,
        )>,
    >,
) {
    if !audio_settings.is_changed() && !local_config.is_changed() {
        return;
    }

    for (mut text, master, music, weather, sfx, ambient) in &mut volume_query {
        let next = if master.is_some() {
            crate::core::config::format_volume(audio_settings.master_volume)
        } else if music.is_some() {
            crate::core::config::format_volume(audio_settings.music_volume)
        } else if weather.is_some() {
            crate::core::config::format_volume(audio_settings.weather_volume)
        } else if sfx.is_some() {
            crate::core::config::format_volume(audio_settings.sfx_volume)
        } else if ambient.is_some() {
            crate::core::config::format_volume(audio_settings.ambient_volume)
        } else {
            continue;
        };
        if text.0 != next {
            text.0 = next;
        }
    }
}

pub(super) fn update_audio_output_label(
    output_devices: Option<Res<crate::audio::AudioOutputDevices>>,
    loc: Res<Localization>,
    mut query: Query<&mut Text, With<AudioOutputLabel>>,
) {
    let Some(devices) = output_devices else {
        return;
    };
    if !devices.is_changed() && !loc.is_changed() {
        return;
    }
    let next = devices.display_label(loc.t("menu.settings.audio_output_default"));
    for mut text in &mut query {
        if text.0 != next {
            text.0 = next.clone();
        }
    }
}

pub(super) fn update_language_label(
    loc: Res<Localization>,
    mut query: Query<&mut Text, With<LanguageLabel>>,
) {
    if !loc.is_changed() {
        return;
    }
    let next = loc.active_locale.display_name();
    for mut text in &mut query {
        if text.0 != next {
            text.0 = next.to_string();
        }
    }
}

pub(super) fn update_settings_tab_view(
    settings_tab: Res<SettingsTab>,
    detail_open: Res<SettingsDetailOpen>,
    mut tab_buttons_query: Query<(&TabButton, &mut crate::menu::theme::FantasyButtonStyle)>,
    mut detail_panel_query: Query<&mut Node, (With<SettingsDetailPanel>, Without<SettingsSection>)>,
    mut sections_query: Query<(&SettingsSection, &mut Node), Without<SettingsDetailPanel>>,
) {
    if !settings_tab.is_changed() && !detail_open.is_changed() {
        return;
    }

    for (tab_btn, mut fantasy) in &mut tab_buttons_query {
        let next = detail_open.0 && tab_btn.0 == *settings_tab;
        if fantasy.active != next {
            fantasy.active = next;
        }
    }

    for mut node in &mut detail_panel_query {
        let next = if detail_open.0 {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != next {
            node.display = next;
        }
    }

    for (sec, mut node) in &mut sections_query {
        let next = if sec.0 == *settings_tab {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != next {
            node.display = next;
        }
    }
}

pub(super) fn update_extended_settings_labels(
    local_config: Res<LocalConfig>,
    loc: Res<Localization>,
    monitor_query: Query<&bevy::window::Monitor, With<bevy::window::PrimaryMonitor>>,
    mut borderless_row_q: Query<
        &mut Node,
        (
            With<BorderlessMouseLockRow>,
            Without<FullscreenResolutionRow>,
        ),
    >,
    mut fullscreen_res_row_q: Query<
        &mut Node,
        (
            With<FullscreenResolutionRow>,
            Without<BorderlessMouseLockRow>,
        ),
    >,
    mut labels_q: Query<
        (
            &mut Text,
            (
                Option<&MouseLockBorderlessLabel>,
                Option<&FullscreenResolutionLabel>,
                Option<&AutoSaveLabel>,
                Option<&CameraSmoothingLabel>,
                Option<&ThirdPersonDistLabel>,
                Option<&ThirdPersonShoulderLabel>,
                Option<&ThirdPersonFreeOrbitLabel>,
                Option<&UiVolLabel>,
                Option<&MuteUnfocusLabel>,
                Option<&FpsHudLabel>,
                Option<&ScreenshotModeLabel>,
                Option<&HighContrastCrosshairLabel>,
                Option<&DynamicCrosshairLabel>,
                Option<&MainHandLabel>,
                Option<&ScreenEffectsLabel>,
            ),
        ),
        Or<(
            With<MouseLockBorderlessLabel>,
            With<FullscreenResolutionLabel>,
            With<AutoSaveLabel>,
            With<CameraSmoothingLabel>,
            With<ThirdPersonDistLabel>,
            With<ThirdPersonShoulderLabel>,
            With<ThirdPersonFreeOrbitLabel>,
            With<UiVolLabel>,
            With<MuteUnfocusLabel>,
            With<FpsHudLabel>,
            With<ScreenshotModeLabel>,
            With<HighContrastCrosshairLabel>,
            With<DynamicCrosshairLabel>,
            With<MainHandLabel>,
            With<ScreenEffectsLabel>,
        )>,
    >,
) {
    if !local_config.is_changed() && !loc.is_changed() {
        return;
    }

    let primary_monitor = monitor_query.iter().next();
    let current_screen_mode = local_config.screen_mode_enum();
    let is_borderless = current_screen_mode == ScreenMode::BorderlessFullscreen;
    for mut node in &mut borderless_row_q {
        node.display = if is_borderless {
            Display::Flex
        } else {
            Display::None
        };
    }
    let is_exclusive = current_screen_mode == ScreenMode::ExclusiveFullscreen;
    for mut node in &mut fullscreen_res_row_q {
        node.display = if is_exclusive {
            Display::Flex
        } else {
            Display::None
        };
    }

    for (
        mut text,
        (
            mouse_lock,
            fullscreen_res,
            auto_save,
            cam_smooth,
            tp_dist,
            tp_shoulder,
            tp_free_orbit,
            ui_vol,
            mute_unfocus,
            fps_hud,
            screenshot_mode,
            crosshair,
            dyn_crosshair,
            main_hand,
            screen_effects,
        ),
    ) in &mut labels_q
    {
        if screen_effects.is_some() {
            text.0 = loc.t(local_config.screen_effects.loc_key()).to_string();
        } else if mouse_lock.is_some() {
            text.0 = format!(
                "{}: {}",
                loc.t("menu.settings.mouse_lock_borderless"),
                if local_config.mouse_lock_borderless {
                    loc.t("common.enabled")
                } else {
                    loc.t("common.disabled")
                }
            );
        } else if fullscreen_res.is_some() {
            text.0 = format_fullscreen_resolution(
                local_config.fullscreen_resolution,
                primary_monitor,
                &loc,
            );
        } else if auto_save.is_some() {
            text.0 = format_auto_save(local_config.auto_save_minutes, &loc);
        } else if cam_smooth.is_some() {
            text.0 = format_camera_smoothing(local_config.camera_smoothing, &loc);
        } else if tp_dist.is_some() {
            text.0 = format!("{:.1}m", local_config.third_person_distance);
        } else if tp_shoulder.is_some() {
            text.0 = format!(
                "{}: {}",
                loc.t("menu.settings.third_person_style"),
                if local_config.third_person_over_shoulder {
                    loc.t("menu.settings.third_person_shoulder")
                } else {
                    loc.t("menu.settings.third_person_centered")
                }
            );
        } else if tp_free_orbit.is_some() {
            text.0 = format!(
                "{}: {}",
                loc.t("menu.settings.third_person_free_orbit"),
                if local_config.third_person_free_orbit {
                    loc.t("common.enabled")
                } else {
                    loc.t("common.disabled")
                }
            );
        } else if ui_vol.is_some() {
            text.0 = crate::core::config::format_volume(local_config.ui_volume);
        } else if mute_unfocus.is_some() {
            text.0 = format!(
                "{}: {}",
                loc.t("menu.settings.mute_on_unfocus"),
                if local_config.mute_on_unfocus {
                    loc.t("common.enabled")
                } else {
                    loc.t("common.disabled")
                }
            );
        } else if fps_hud.is_some() {
            text.0 = format_fps_hud(local_config.fps_hud_mode, &loc);
        } else if screenshot_mode.is_some() {
            text.0 = format!(
                "{}: {}",
                loc.t("menu.settings.screenshot_mode"),
                match local_config.screenshot_mode {
                    crate::core::ScreenshotMode::Clean => loc.t("screenshot.mode.clean"),
                    crate::core::ScreenshotMode::Full => loc.t("screenshot.mode.full"),
                }
            );
        } else if crosshair.is_some() {
            text.0 = format!(
                "{}: {}",
                loc.t("menu.settings.high_contrast_crosshair"),
                if local_config.high_contrast_crosshair {
                    loc.t("common.enabled")
                } else {
                    loc.t("common.disabled")
                }
            );
        } else if dyn_crosshair.is_some() {
            text.0 = format!(
                "{}: {}",
                loc.t("menu.settings.dynamic_crosshair"),
                if local_config.dynamic_crosshair {
                    loc.t("common.enabled")
                } else {
                    loc.t("common.disabled")
                }
            );
        } else if main_hand.is_some() {
            text.0 = format!(
                "{}: {}",
                loc.t("menu.settings.main_hand"),
                if local_config.left_handed {
                    loc.t("menu.settings.hand_left")
                } else {
                    loc.t("menu.settings.hand_right")
                }
            );
        }
    }
}
