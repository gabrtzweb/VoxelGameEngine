use bevy::{
    diagnostic::FrameTimeDiagnosticsPlugin,
    prelude::*,
    window::{MonitorSelection, PresentMode, PrimaryWindow, WindowPosition},
    winit::WinitWindows,
};

use bevy_egui::EguiPlugin;

use voxel_game_engine::{
    audio::EngineAudioPlugin,
    core::{
        AdaptiveUiPlugin, DevStatsPlugin, DynamicFpsPlugin, DynamicFpsSettings, FontPlugin,
        InputPromptsPlugin, LocalConfig, LocalizationPlugin, RenderScalePlugin, WindowAspectPlugin,
        WindowClipPlugin,
    },
    entities::EntitiesPlugin,
    environment::EnvironmentPlugin,
    gameplay::GameplayPlugin,
    generation::TerrainInspectorPlugin,
    map::MapPlugin,
    menu::{GameSettings, MenuPlugin, ScreenMode},
    meshing::MeshingPlugin,
    player::PlayerPlugin,
    simulation::SimulationPlugin,
    world::{ChunkStreamingSettings, WorldPlugin},
};

#[cfg(target_os = "windows")]
use winit::platform::windows::WindowExtWindows;
use winit::window::Icon;

fn set_window_icons(
    mut applied: Local<bool>,
    primary_window: Query<Entity, With<PrimaryWindow>>,
    windows: Option<NonSend<WinitWindows>>,
) {
    if *applied {
        return;
    }

    let Some(windows) = windows else {
        return;
    };

    let Ok(entity) = primary_window.single() else {
        return;
    };

    let Some(window) = windows.get_window(entity) else {
        return;
    };

    let rgba_img = match image::open("assets/icon.ico") {
        Ok(img) => img.into_rgba8(),
        Err(err) => {
            warn!("Failed to load application icon 'assets/icon.ico': {err}");
            *applied = true;
            return;
        }
    };

    let (width, height) = rgba_img.dimensions();
    let icon = match Icon::from_rgba(rgba_img.into_raw(), width, height) {
        Ok(icon) => icon,
        Err(err) => {
            warn!("Failed to create application icon: {err}");
            *applied = true;
            return;
        }
    };

    window.set_window_icon(Some(icon.clone()));

    #[cfg(target_os = "windows")]
    window.set_taskbar_icon(Some(icon));

    *applied = true;
}

fn main() {
    let local_config = LocalConfig::load_or_default();

    let backends = local_config.resolve_backends();

    let present_mode = if local_config.vsync_enabled {
        PresentMode::AutoVsync
    } else {
        PresentMode::AutoNoVsync
    };

    let screen_mode = match local_config.screen_mode.to_lowercase().as_str() {
        "borderless" | "borderlessfullscreen" | "borderless fullscreen" => {
            ScreenMode::BorderlessFullscreen
        }

        "fullscreen" | "exclusivefullscreen" | "exclusive fullscreen" => {
            ScreenMode::ExclusiveFullscreen
        }

        _ => ScreenMode::Windowed,
    };

    // For Exclusive Fullscreen, initialize as BorderlessFullscreen on frame 0 so `winit` does
    // not emit a "Could not find valid fullscreen video mode for Primary Current" warning before
    // monitor video modes are enumerated; `apply_startup_fullscreen_mode` immediately switches
    // to the exact `VideoModeSelection::Specific` on frame 1.
    let window_mode = match screen_mode {
        ScreenMode::ExclusiveFullscreen => {
            bevy::window::WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Primary)
        }
        other => other.to_window_mode(),
    };

    let mesh_budget = local_config.mesh_upload_budget.max(1);

    let chunk_settings = ChunkStreamingSettings {
        render_distance: local_config.render_distance,

        lod_render_distance: local_config.lod_render_distance,

        simulation_distance: local_config.simulation_distance,

        mesh_upload_budget: mesh_budget,

        max_meshing_tasks_in_flight: (mesh_budget * 2).clamp(4, 64),

        max_meshing_tasks_started_per_frame: mesh_budget.clamp(2, 32),
    };

    let map_layers = voxel_game_engine::map::world_map::WorldMapLayers {
        show_player_marker: local_config.map_show_player_marker,
        show_waypoints: local_config.map_show_waypoints,
        show_chunk_grid: local_config.map_show_chunk_grid,
        follow_day_night: local_config.map_follow_day_night,
        show_elevation: local_config.map_show_elevation,
        overlay_mode: Default::default(),
    };

    let game_settings = GameSettings {
        fov_degrees: local_config.fov_degrees,

        dynamic_fov_enabled: local_config.dynamic_fov_enabled,

        fog_enabled: local_config.fog_enabled,
        atmospheric_fog_enabled: local_config.atmospheric_fog_enabled,

        view_bobbing: local_config.view_bobbing,

        leaf_culling: local_config.leaf_culling,

        connected_textures: local_config.connected_textures,

        menu_pause_mode: local_config.menu_pause_mode,

        mouse_lock_borderless: local_config.mouse_lock_borderless,

        camera_smoothing: local_config.camera_smoothing,

        third_person_distance: local_config.third_person_distance,
        third_person_over_shoulder: local_config.third_person_over_shoulder,
        third_person_free_orbit: local_config.third_person_free_orbit,

        ui_volume: local_config.ui_volume,

        mute_on_unfocus: local_config.mute_on_unfocus,

        auto_save_minutes: local_config.auto_save_minutes,

        high_contrast_crosshair: local_config.high_contrast_crosshair,

        dynamic_crosshair: local_config.dynamic_crosshair,
        left_handed: local_config.left_handed,

        subtitles_enabled: local_config.subtitles_enabled,

        screen_mode,
        fullscreen_resolution: local_config.fullscreen_resolution,

        vsync_enabled: local_config.vsync_enabled,

        dynamic_fps_enabled: local_config.dynamic_fps_enabled,

        menu_blur_intensity: local_config.menu_blur_intensity,

        background_dimming: local_config.background_dimming,

        show_undiscovered_compendium: local_config.show_undiscovered_compendium,
        preload_full_world_map: local_config.preload_full_world_map,
    };

    let dynamic_fps_settings = DynamicFpsSettings {
        enabled: local_config.dynamic_fps_enabled,

        active_target_fps: local_config.target_fps.to_fps(),

        ..default()
    };

    let control_settings = local_config.to_control_settings();

    App::new()
        .insert_resource(local_config)
        .insert_resource(chunk_settings)
        .insert_resource(game_settings)
        .insert_resource(map_layers)
        .insert_resource(dynamic_fps_settings)
        .insert_resource(control_settings)
        .add_plugins(
            DefaultPlugins
                .set(bevy::log::LogPlugin {
                    filter: "wgpu=error,naga=warn".into(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Voxel Game".to_string(),

                        resolution: (1280, 720).into(),

                        position: WindowPosition::Centered(MonitorSelection::Primary),

                        present_mode,

                        mode: window_mode,

                        resize_constraints: bevy::window::WindowResizeConstraints {
                            min_width: 640.0,

                            min_height: 360.0,

                            ..default()
                        },

                        ..default()
                    }),

                    ..default()
                })
                .set(ImagePlugin::default_nearest())
                .set(bevy::render::RenderPlugin {
                    render_creation: bevy::render::settings::RenderCreation::Automatic(Box::new(
                        bevy::render::settings::WgpuSettings {
                            backends: Some(backends),

                            limits: bevy::render::settings::WgpuLimits {
                                max_texture_array_layers: 2048,

                                ..default()
                            },

                            ..default()
                        },
                    )),

                    ..default()
                }),
        )
        .add_plugins(FontPlugin)
        .add_plugins(InputPromptsPlugin)
        .add_plugins(LocalizationPlugin)
        .add_plugins(AdaptiveUiPlugin)
        .add_plugins(WindowAspectPlugin)
        .add_plugins(WindowClipPlugin)
        .add_plugins(RenderScalePlugin)
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .insert_resource(bevy_egui::EguiGlobalSettings {
            auto_create_primary_context: false,

            ..default()
        })
        .add_plugins(EguiPlugin::default())
        .add_plugins(TerrainInspectorPlugin)
        .add_plugins(EnvironmentPlugin)
        .add_plugins(PlayerPlugin)
        .add_plugins(WorldPlugin)
        .add_plugins(MeshingPlugin)
        .add_plugins(SimulationPlugin)
        .add_plugins(GameplayPlugin)
        .add_plugins(EntitiesPlugin)
        .add_plugins(DevStatsPlugin)
        .add_plugins(DynamicFpsPlugin)
        .add_plugins(voxel_game_engine::core::ScreenshotPlugin)
        .add_plugins(EngineAudioPlugin)
        .add_plugins(MapPlugin)
        .add_plugins(MenuPlugin)
        .add_systems(Update, set_window_icons)
        .run();
}
