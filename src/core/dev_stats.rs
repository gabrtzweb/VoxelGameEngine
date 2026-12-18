use bevy::prelude::*;
#[cfg(feature = "dev-tools")]
use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    text::FontSize,
};

#[cfg(feature = "dev-tools")]
use crate::{
    environment::EnvironmentState,
    gameplay::CurrentTarget,
    generation::TerrainGenerator,
    meshing::{ChunkMeshRegistry, LodMeshRegistry},
    player::{GameMode, Player, PlayerMotion},
    world::{CHUNK_VOLUME, VOXEL_SIZE, VoxelWorld},
};

#[cfg(feature = "dev-tools")]
const STATS_UPDATE_INTERVAL: f32 = 0.25;

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize, Reflect,
)]
pub enum DebugHudMode {
    Hidden,
    FpsOnly,
    #[default]
    Minimal,
    Extended,
}

impl DebugHudMode {
    pub fn next(self) -> Self {
        match self {
            Self::Hidden => Self::FpsOnly,
            Self::FpsOnly => Self::Minimal,
            Self::Minimal => Self::Extended,
            Self::Extended => Self::Hidden,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Hidden => Self::Extended,
            Self::FpsOnly => Self::Hidden,
            Self::Minimal => Self::FpsOnly,
            Self::Extended => Self::Minimal,
        }
    }
}

#[derive(Resource, Debug, Clone)]
pub struct DebugHudSettings {
    pub mode: DebugHudMode,
    pub prev_mode: DebugHudMode,
}

impl Default for DebugHudSettings {
    fn default() -> Self {
        Self::from_mode(DebugHudMode::Minimal)
    }
}

impl DebugHudSettings {
    pub fn from_mode(mode: DebugHudMode) -> Self {
        let prev_mode = if mode == DebugHudMode::Hidden {
            DebugHudMode::Minimal
        } else {
            mode
        };
        Self { mode, prev_mode }
    }

    pub fn toggle_mode(&mut self) {
        match self.mode {
            DebugHudMode::FpsOnly => {
                self.mode = DebugHudMode::Minimal;
                self.prev_mode = DebugHudMode::Minimal;
            }
            DebugHudMode::Minimal => {
                self.mode = DebugHudMode::Extended;
                self.prev_mode = DebugHudMode::Extended;
            }
            DebugHudMode::Extended => {
                self.mode = DebugHudMode::FpsOnly;
                self.prev_mode = DebugHudMode::FpsOnly;
            }
            DebugHudMode::Hidden => {
                self.mode = if self.prev_mode != DebugHudMode::Hidden {
                    self.prev_mode
                } else {
                    DebugHudMode::FpsOnly
                };
            }
        }
    }

    pub fn toggle_hidden(&mut self) {
        if self.mode == DebugHudMode::Hidden {
            self.mode = if self.prev_mode != DebugHudMode::Hidden {
                self.prev_mode
            } else {
                DebugHudMode::Minimal
            };
        } else {
            self.prev_mode = self.mode;
            self.mode = DebugHudMode::Hidden;
        }
    }
}

#[cfg(feature = "dev-tools")]
#[derive(Component)]
struct DevStatsText;

#[cfg(feature = "dev-tools")]
pub struct DevStatsPlugin;

#[cfg(feature = "dev-tools")]
impl Plugin for DevStatsPlugin {
    fn build(&self, app: &mut App) {
        let initial_mode = app
            .world()
            .get_resource::<super::LocalConfig>()
            .map_or(DebugHudMode::Minimal, |cfg| cfg.fps_hud_mode);

        app.insert_resource(DebugHudSettings::from_mode(initial_mode))
            .add_systems(Startup, spawn_dev_stats)
            .add_systems(Update, (handle_debug_hud_input, update_dev_stats).chain());
    }
}

#[cfg(feature = "dev-tools")]
fn spawn_dev_stats(mut commands: Commands, app_font: Option<Res<super::AppFont>>) {
    let font_source = app_font.as_ref().map(|f| f.source()).unwrap_or_default();
    commands.spawn((
        Text::new(""),
        TextFont {
            font: font_source,
            font_size: FontSize::Px(16.0),
            ..default()
        },
        TextColor(Color::srgb(0.90, 0.91, 0.94)),
        super::text_shadow_default(),
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            left: px(12),
            padding: UiRect::axes(px(10.0), px(6.0)),
            border: UiRect {
                left: px(2.0),
                right: px(1.0),
                top: px(1.0),
                bottom: px(1.0),
            },
            ..default()
        },
        BorderColor {
            left: Color::srgba(0.62, 0.12, 0.16, 0.90),
            right: Color::srgba(0.48, 0.46, 0.54, 0.55),
            top: Color::srgba(0.48, 0.46, 0.54, 0.55),
            bottom: Color::srgba(0.48, 0.46, 0.54, 0.55),
        },
        BackgroundColor(Color::srgba(0.045, 0.04, 0.065, 0.78)),
        ZIndex(200),
        Visibility::Visible,
        DevStatsText,
    ));
}

#[cfg(feature = "dev-tools")]
fn handle_debug_hud_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut settings: ResMut<DebugHudSettings>,
    mut local_config: Option<ResMut<super::LocalConfig>>,
) {
    let shift_held = keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight);

    if keyboard.just_pressed(KeyCode::F3) {
        if shift_held {
            settings.toggle_hidden();
        } else {
            settings.toggle_mode();
        }
        if let Some(ref mut cfg) = local_config
            && cfg.fps_hud_mode != settings.mode
        {
            cfg.fps_hud_mode = settings.mode;
            cfg.save_debounced();
        }
    }
}

#[cfg(feature = "dev-tools")]
fn update_dev_stats(
    hud_settings: Res<DebugHudSettings>,
    diagnostics: Res<DiagnosticsStore>,
    time: Res<Time<Real>>,
    world: Res<VoxelWorld>,
    chunk_meshes: Res<ChunkMeshRegistry>,
    lod_meshes: Option<Res<LodMeshRegistry>>,
    game_mode: Res<GameMode>,
    environment: Option<Res<EnvironmentState>>,
    player: Single<(&Transform, &PlayerMotion), With<Player>>,
    camera: Single<
        &Transform,
        (
            With<Camera3d>,
            With<super::MainRenderCamera>,
            Without<Player>,
        ),
    >,
    current_target: Res<CurrentTarget>,
    terrain_generator: Option<Res<TerrainGenerator>>,
    (dynamic_fps, culling_state, bridge): (
        Option<Res<super::DynamicFpsState>>,
        Option<Res<crate::meshing::CaveCullingState>>,
        Option<Res<super::CoreRuntimeBridge>>,
    ),
    (weather, wind): (
        Option<Res<crate::environment::weather::WeatherManager>>,
        Option<Res<crate::environment::weather::WindState>>,
    ),
    text_query: Single<
        (
            &mut Text,
            &mut Visibility,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        With<DevStatsText>,
    >,
    (mut update_timer, mut last_mode, mut fps_history, mut sorted_scratch): (
        Local<f32>,
        Local<Option<DebugHudMode>>,
        Local<std::collections::VecDeque<f32>>,
        Local<Vec<f32>>,
    ),
) {
    let (mut text, mut visibility, mut bg_color, mut border_color) = text_query.into_inner();

    let is_in_menu = bridge.as_ref().is_some_and(|b| b.is_menu_open);

    let mode = hud_settings.mode;
    let mode_changed = *last_mode != Some(mode);
    *last_mode = Some(mode);

    if mode == DebugHudMode::Hidden || is_in_menu {
        *visibility = Visibility::Hidden;
        if !text.0.is_empty() {
            text.0.clear();
        }
        return;
    }

    *visibility = Visibility::Visible;

    let dt = time.delta_secs();
    if dt > 0.0001 {
        fps_history.push_back(dt);
        if fps_history.len() > 120 {
            fps_history.pop_front();
        }
    }

    *update_timer += dt;
    if !mode_changed && *update_timer < STATS_UPDATE_INTERVAL {
        return;
    }
    *update_timer = 0.0;

    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|diagnostic| diagnostic.smoothed())
        .unwrap_or(0.0);

    let frame_time = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FRAME_TIME)
        .and_then(|diagnostic| diagnostic.smoothed())
        .unwrap_or(0.0);

    let (min_fps, max_fps, low_1pct) = if !fps_history.is_empty() {
        sorted_scratch.clear();
        sorted_scratch.extend(fps_history.iter().copied());
        sorted_scratch.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let max_f = 1.0 / sorted_scratch[0].max(0.0001);
        let min_f = 1.0 / sorted_scratch[sorted_scratch.len() - 1].max(0.0001);
        let p99_idx =
            ((sorted_scratch.len() as f32 * 0.99).floor() as usize).min(sorted_scratch.len() - 1);
        let low_1p = 1.0 / sorted_scratch[p99_idx].max(0.0001);
        (min_f, max_f, low_1p)
    } else {
        (fps as f32, fps as f32, fps as f32)
    };

    let (player_transform, player_motion) = player.into_inner();
    let player_position = player_transform.translation;

    let target_text = if let Some(target) = current_target.hit {
        format!(
            "{}, {}, {}",
            target.hit_voxel.x, target.hit_voxel.y, target.hit_voxel.z,
        )
    } else {
        "None".to_string()
    };

    if mode_changed {
        let bg_alpha = match mode {
            DebugHudMode::Extended => 0.86,
            _ => 0.78,
        };
        *bg_color = BackgroundColor(Color::srgba(0.045, 0.04, 0.065, bg_alpha));
        *border_color = BorderColor {
            left: Color::srgba(0.62, 0.12, 0.16, 0.90),
            right: Color::srgba(0.48, 0.46, 0.54, 0.55),
            top: Color::srgba(0.48, 0.46, 0.54, 0.55),
            bottom: Color::srgba(0.48, 0.46, 0.54, 0.55),
        };
    }

    match mode {
        DebugHudMode::FpsOnly => {
            text.0 = format!("FPS: {fps:.0} ({frame_time:.2} ms)");
        }
        DebugHudMode::Minimal => {
            let loaded_chunks = world.iter_chunks().count();
            let mesh_vertices = chunk_meshes.total_vertices();
            let mesh_triangles = chunk_meshes.total_triangles();
            let (lod_chunks, lod_tris) = lod_meshes
                .as_ref()
                .map_or((0, 0), |l| (l.len(), l.total_triangles()));

            let (cull_chunks, cull_verts) = if let Some(ref cs) = culling_state {
                let status = if cs.is_player_underground {
                    "Cave"
                } else {
                    "Surface"
                };
                (
                    format!(
                        " | Culling ({status}): {}R / {}C",
                        cs.rendered_chunks, cs.culled_chunks
                    ),
                    format!(" [Culled: {}k]", cs.culled_vertices / 1000),
                )
            } else {
                (String::new(), String::new())
            };

            text.0 = format!(
                "FPS: {fps:.0} ({frame_time:.2} ms) | 1% Low: {low_1pct:.0} | Min: {min_fps:.0} | Max: {max_fps:.0}\n\
                Chunks: {loaded_chunks}{cull_chunks} | LODs: {lod_chunks}\n\
                Vertices: {mesh_vertices} | Triangles: {mesh_triangles} (+{lod_tris} LOD){cull_verts}"
            );
        }
        DebugHudMode::Extended => {
            let loaded_chunks = world.iter_chunks().count();
            let meshed_chunks = chunk_meshes.len();
            let mesh_vertices = chunk_meshes.total_vertices();
            let mesh_triangles = chunk_meshes.total_triangles();

            let player_block = IVec3::new(
                player_position.x.floor() as i32,
                (player_position.y + 0.05).floor() as i32,
                player_position.z.floor() as i32,
            );

            let player_voxel = IVec3::new(
                (player_position.x / VOXEL_SIZE).floor() as i32,
                (player_position.y / VOXEL_SIZE + 0.05).floor() as i32,
                (player_position.z / VOXEL_SIZE).floor() as i32,
            );

            let (player_chunk, _) = VoxelWorld::world_voxel_to_chunk(player_voxel);
            let camera_position = camera.translation;

            let flight_text = match *game_mode {
                GameMode::Survival | GameMode::Creative => {
                    if player_motion.flying {
                        "On"
                    } else {
                        "Off"
                    }
                }
                GameMode::Spectator => "N/A",
            };

            let f = camera.forward();
            let angle_deg = f.x.atan2(-f.z).to_degrees().rem_euclid(360.0);
            let cardinal = match angle_deg {
                d if (337.5..=360.0).contains(&d) || (0.0..22.5).contains(&d) => {
                    "North (Towards -Z)"
                }
                d if (22.5..67.5).contains(&d) => "North-East (+X, -Z)",
                d if (67.5..112.5).contains(&d) => "East (Towards +X)",
                d if (112.5..157.5).contains(&d) => "South-East (+X, +Z)",
                d if (157.5..202.5).contains(&d) => "South (Towards +Z)",
                d if (202.5..247.5).contains(&d) => "South-West (-X, +Z)",
                d if (247.5..292.5).contains(&d) => "West (Towards -X)",
                _ => "North-West (-X, -Z)",
            };
            let direction_text = format!("{cardinal} ({angle_deg:.1}°)");

            let env_text = if let Some(ref env) = environment {
                let (h, m) = crate::environment::time::clock_hour_minute(env.time_of_day);
                format!(
                    "{:?} ({h:02}:{m:02}), Day {} (M{}, Y{}, {}, Day {}/84), Moon: {}",
                    env.phase,
                    env.day_of_month(),
                    env.month(),
                    env.year(),
                    env.season().name(),
                    env.day_of_season(),
                    env.moon_phase_name()
                )
            } else {
                "N/A".to_string()
            };

            let biome_text = if let Some(ref generator) = terrain_generator {
                if generator.block_lab_mode {
                    "Display World".to_string()
                } else {
                    let (_, biome, _, climate) = generator.laboratory_map.sample_column_data(
                        player_voxel.x,
                        player_voxel.z,
                        generator.seed,
                    );
                    format!(
                        "{} (Cont: {:.2}, Temp: {:.2}, Hum: {:.2})",
                        biome.name(),
                        climate.continentalness,
                        climate.temperature,
                        climate.humidity,
                    )
                }
            } else {
                "Unknown".to_string()
            };

            let weather_text = if let Some(ref w) = weather {
                let mode_str = if w.is_manual_override {
                    " [Manual F7]"
                } else {
                    " [Dynamic]"
                };
                let wind_str = if let Some(ref wind_st) = wind {
                    format!(" | Wind: {:.1} m/s", wind_st.current_speed)
                } else {
                    String::new()
                };
                format!("{}{mode_str}{wind_str}", w.target.name())
            } else {
                "Clear Sky".to_string()
            };

            let power_text = if let Some(ref dyn_fps) = dynamic_fps {
                let kind = dyn_fps.state_kind.label();
                if let Some(target) = dyn_fps.target_fps {
                    format!("{kind} ({target} FPS cap)")
                } else {
                    format!("{kind} (Unconstrained)")
                }
            } else {
                "Disabled".to_string()
            };

            text.0 = format!(
                "FPS: {fps:.1} [1% Low: {low_1pct:.0} | Min: {min_fps:.0} | Max: {max_fps:.0}]\n\
                Frame: {frame_time:.2} ms\n\
                Power: {power_text}\n\
                Mode: {}\n\
                Flight: {}\n\
                Direction: {direction_text}\n\
                Time: {env_text}\n\
                Weather: {weather_text}\n\
                Biome: {biome_text}\n\
                Position: {}, {}, {}\n\
                Player chunk: {}, {}, {}\n\
                Camera: {:.1}, {:.1}, {:.1}\n\
                Environment: {}\n\
                Loaded chunks: {}\n\
                Meshed chunks: {}\n\
                LOD chunks: {}\n\
                Rendered chunks: {}\n\
                Culled chunks: {}\n\
                Rendered vertices: {}\n\
                Culled vertices: {}\n\
                Mesh vertices: {}\n\
                Mesh triangles: {} (+{} LOD)\n\
                Voxel capacity: {}\n\
                Target voxel: {} [F3: Minimal | Shift+F3: Hide]",
                game_mode.label(),
                flight_text,
                player_block.x,
                player_block.y,
                player_block.z,
                player_chunk.x,
                player_chunk.y,
                player_chunk.z,
                camera_position.x,
                camera_position.y,
                camera_position.z,
                if culling_state
                    .as_ref()
                    .is_some_and(|s| s.is_player_underground)
                {
                    "Underground / Cavern"
                } else {
                    "Surface / Open Air"
                },
                loaded_chunks,
                meshed_chunks,
                lod_meshes.as_ref().map_or(0, |l| l.len()),
                culling_state.as_ref().map_or(0, |s| s.rendered_chunks),
                culling_state.as_ref().map_or(0, |s| s.culled_chunks),
                culling_state.as_ref().map_or(0, |s| s.rendered_vertices),
                culling_state.as_ref().map_or(0, |s| s.culled_vertices),
                mesh_vertices,
                mesh_triangles,
                lod_meshes.as_ref().map_or(0, |l| l.total_triangles()),
                loaded_chunks * CHUNK_VOLUME,
                target_text,
            );
        }
        DebugHudMode::Hidden => {}
    }
}
