pub mod audio;
pub mod core;
pub mod entities;
pub mod environment;
pub mod gameplay;
pub mod generation;
pub mod map;
pub mod menu;
pub mod meshing;
pub mod player;
pub mod simulation;
pub mod world;

use bevy::{
    app::{PluginGroup, PluginGroupBuilder},
    prelude::*,
};

#[cfg(feature = "dev-tools")]
struct DevToolsPlugin;

#[cfg(feature = "dev-tools")]
impl Plugin for DevToolsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(bevy_egui::EguiGlobalSettings {
            auto_create_primary_context: false,
            ..default()
        })
        .add_plugins((
            bevy::diagnostic::FrameTimeDiagnosticsPlugin::default(),
            bevy_egui::EguiPlugin::default(),
            generation::TerrainInspectorPlugin,
            core::DevStatsPlugin,
        ));
    }
}

#[cfg(not(feature = "dev-tools"))]
struct DevToolsPlugin;

#[cfg(not(feature = "dev-tools"))]
impl Plugin for DevToolsPlugin {
    fn build(&self, app: &mut App) {
        let initial_mode = app
            .world()
            .get_resource::<core::LocalConfig>()
            .map_or(core::DebugHudMode::Minimal, |cfg| cfg.fps_hud_mode);
        app.insert_resource(core::DebugHudSettings::from_mode(initial_mode));
    }
}

/// Top-level `PluginGroup` registering all Voxel Engine plugins and feature-gated dev tools.
pub struct VoxelEnginePlugins;

impl PluginGroup for VoxelEnginePlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
            .add(core::FontPlugin)
            .add(core::InputPromptsPlugin)
            .add(core::LocalizationPlugin)
            .add(core::AdaptiveUiPlugin)
            .add(core::WindowAspectPlugin)
            .add(core::WindowClipPlugin)
            .add(core::RenderScalePlugin)
            .add(DevToolsPlugin)
            .add(environment::EnvironmentPlugin)
            .add(player::PlayerPlugin)
            .add(world::WorldPlugin)
            .add(meshing::MeshingPlugin)
            .add(simulation::SimulationPlugin)
            .add(generation::PrefabLibraryToolsPlugin)
            .add(gameplay::GameplayPlugin)
            .add(entities::EntitiesPlugin)
            .add(core::DynamicFpsPlugin)
            .add(core::ScreenshotPlugin)
            .add(audio::EngineAudioPlugin)
            .add(map::MapPlugin)
            .add(menu::MenuPlugin)
    }
}
