use bevy::{
    prelude::*,
    window::{MonitorSelection, PrimaryWindow, WindowPosition},
    winit::WinitWindows,
};

use voxel_game_engine::{
    VoxelEnginePlugins,
    core::{DynamicFpsSettings, LocalConfig},
    world::ChunkStreamingSettings,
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
    let present_mode = local_config.present_mode();
    let window_mode = local_config.initial_window_mode();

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

    let dynamic_fps_settings = DynamicFpsSettings {
        enabled: local_config.dynamic_fps_enabled,

        active_target_fps: local_config.target_fps.to_fps(),

        ..default()
    };

    let control_settings = local_config.to_control_settings();

    App::new()
        .insert_resource(local_config)
        .insert_resource(chunk_settings)
        .insert_resource(map_layers)
        .insert_resource(dynamic_fps_settings)
        .insert_resource(control_settings)
        .add_plugins(
            DefaultPlugins
                .build()
                .disable::<bevy::audio::AudioPlugin>()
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
        .add_plugins(voxel_game_engine::audio::SwitchableAudioOutputPlugin::default())
        .add_plugins(VoxelEnginePlugins)
        .add_systems(Update, set_window_icons)
        .run();
}
