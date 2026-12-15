pub mod scene;
pub mod update;
use scene::*;
use std::path::Path;
use update::*;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    player::{GameMode, PlayerInventory, hotbar::Hotbar},
    world::{BlockShape, Voxel, VoxelWorld, WorldSession},
};

pub(super) const DIORAMA_PATH: &str = "assets/scenes/menu_diorama.json";
pub(super) const DIORAMA_VERSION: u32 = 3;
// Place clearing near the East (+X) edge so looking West (-X) reveals ~45 blocks of deep forest!
pub(super) const DIORAMA_MIN_CX: i32 = -3;
pub(super) const DIORAMA_MAX_CX: i32 = 0;
pub(super) const DIORAMA_MIN_CY: i32 = 0;
pub(super) const DIORAMA_MAX_CY: i32 = 3;
pub(super) const DIORAMA_MIN_CZ: i32 = -3;
pub(super) const DIORAMA_MAX_CZ: i32 = 2;
/// Skip deep solid underground stone below Y=14 when saving so the diorama stays slim and fast.
pub(super) const DIORAMA_MIN_Y: i32 = 14;

/// Deserializes a `Voxel` resiliently with minimal allocations so removing obsolete block variants
/// from the enum never invalidates the user's hand-edited diorama scene.
pub(super) fn deserialize_voxel_resilient<'de, D>(deserializer: D) -> Result<Voxel, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let name = String::deserialize(deserializer)?;
    let quoted = format!("\"{name}\"");
    if let Ok(v) = serde_json::from_str::<Voxel>(&quoted) {
        return Ok(v);
    }
    if name.ends_with("Grass") {
        return Ok(Voxel::Grass);
    }
    if name.ends_with("Snow") {
        return Ok(Voxel::SnowBlock);
    }
    Ok(Voxel::Air)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DioramaBlockEntry {
    pub x: i16,
    pub y: i16,
    pub z: i16,
    #[serde(deserialize_with = "deserialize_voxel_resilient")]
    pub v: Voxel,
    #[serde(default)]
    pub s: BlockShape,
    #[serde(default)]
    pub o: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuDioramaData {
    #[serde(default)]
    pub version: u32,
    pub camera_splash_pos: [f32; 3],
    pub camera_splash_look: [f32; 3],
    pub camera_action_pos: [f32; 3],
    pub camera_action_look: [f32; 3],
    pub seat_pos: [f32; 3],
    pub seat_yaw: f32,
    pub campfire_pos: [f32; 3],
    pub time_of_day: f32,
    pub blocks: Vec<DioramaBlockEntry>,
}

impl Default for MenuDioramaData {
    fn default() -> Self {
        Self {
            version: DIORAMA_VERSION,
            camera_splash_pos: [6.6, 21.85, 1.0],
            camera_splash_look: [-4.0, 21.65, -0.2],
            camera_action_pos: [5.4, 21.45, 0.8],
            camera_action_look: [-4.0, 21.45, -0.3],
            seat_pos: [0.3, 20.5, -2.5],
            seat_yaw: 0.28, // Sitting on the right-side bench facing campfire & camera
            campfire_pos: [0.5, 20.92, 0.5],
            time_of_day: 0.75 + (3.0 + 40.0 / 60.0) / 24.0, // 03:40 AM — Full Moon clear of campfire smoke
            blocks: Vec::new(),
        }
    }
}

#[derive(Clone)]
pub struct DioramaEditorBackup {
    pub game_mode: Option<GameMode>,
    pub hotbar: Option<Hotbar>,
    pub inventory: Option<PlayerInventory>,
}

#[derive(Resource)]
pub struct MenuDioramaState {
    pub loaded: bool,
    pub editing: bool,
    pub request_enter_edit: bool,
    pub intro_ui_alpha: f32,
    pub data: MenuDioramaData,
    pub cam_pos: Vec3,
    pub cam_look: Vec3,
    pub cam_initialized: bool,
    pub status_toast: Option<(String, f32)>,
    pub saved_backup: Option<DioramaEditorBackup>,
}

impl Default for MenuDioramaState {
    fn default() -> Self {
        let data = MenuDioramaData::default();
        Self {
            loaded: false,
            editing: false,
            request_enter_edit: false,
            intro_ui_alpha: 0.0,
            cam_pos: Vec3::from_array(data.camera_splash_pos),
            cam_look: Vec3::from_array(data.camera_splash_look),
            cam_initialized: false,
            data,
            status_toast: None,
            saved_backup: None,
        }
    }
}

#[derive(Component)]
pub(super) struct DioramaCampfireLight;

#[derive(Component)]
pub(super) struct DioramaDistantLight;

#[derive(Component)]
pub(super) struct DioramaEditorBanner;

#[derive(Component)]
pub(super) struct DioramaEditorStatusText;

#[derive(Component)]
pub(super) struct DioramaIntroCurtain {
    pub(super) frames_ready: u8,
    pub(super) hold_timer: f32,
    pub(super) fade_timer: f32,
}

pub struct MenuDioramaPlugin;

impl Plugin for MenuDioramaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MenuDioramaState>()
            .add_systems(Startup, spawn_intro_curtain)
            .add_systems(
                Update,
                (
                    sync_diorama_lifecycle,
                    update_diorama_camera_and_lights,
                    update_intro_curtain,
                    handle_diorama_editor_controls,
                )
                    .chain()
                    .run_if(
                        |s: Option<Res<WorldSession>>, d: Res<MenuDioramaState>| {
                            !s.is_some_and(|s| s.is_active) || d.loaded
                        },
                    ),
            );
    }
}

pub(super) fn spawn_intro_curtain(mut commands: Commands) {
    // Fullscreen solid black intro curtain with GlobalZIndex(900) covering EVERY UI node
    // (including MainMenuRoot) until the 3D Campfire Diorama is 100% loaded & uploaded to GPU,
    // then fades smoothly to reveal the diorama first, followed by the Splash title fade-in!
    commands.spawn((
        DioramaIntroCurtain {
            frames_ready: 0,
            hold_timer: 0.0,
            fade_timer: 0.0,
        },
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            right: Val::Px(0.0),
            bottom: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::BLACK),
        bevy::picking::Pickable::IGNORE,
        GlobalZIndex(900),
    ));
}

pub(super) fn update_intro_curtain(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut diorama: ResMut<MenuDioramaState>,
    mut curtain_q: Query<(Entity, &mut DioramaIntroCurtain, &mut BackgroundColor)>,
) {
    let dt = time.delta_secs().min(0.05);
    if curtain_q.is_empty() {
        if diorama.intro_ui_alpha < 1.0 {
            diorama.intro_ui_alpha = (diorama.intro_ui_alpha + dt * 1.4).min(1.0);
        }
        return;
    }
    for (entity, mut curtain, mut bg) in &mut curtain_q {
        if !diorama.loaded {
            diorama.intro_ui_alpha = 0.0;
            continue;
        }
        // Wait for BOTH 12 rendered frames AND 2.2s of wall-clock hold after diorama loads so
        // WGPU finishes compiling voxel_opaque/grass_blades/transparent pipelines 100% before fading in!
        if curtain.frames_ready < 12 {
            curtain.frames_ready += 1;
            diorama.intro_ui_alpha = 0.0;
            continue;
        }
        curtain.hold_timer += dt;
        const SHADER_WARMUP_HOLD: f32 = 2.2;
        if curtain.hold_timer < SHADER_WARMUP_HOLD {
            diorama.intro_ui_alpha = 0.0;
            continue;
        }
        curtain.fade_timer += dt;

        // Stage 1 (0.0s .. 1.30s): Smoothly fade black curtain out to reveal the live 3D diorama first
        const CURTAIN_FADE_DURATION: f32 = 1.30;
        let ct = (curtain.fade_timer / CURTAIN_FADE_DURATION).clamp(0.0, 1.0);
        let curtain_eased = ct * ct * (3.0 - 2.0 * ct);
        let curtain_alpha = (1.0 - curtain_eased).clamp(0.0, 1.0);
        bg.0 = Color::srgba(0.0, 0.0, 0.0, curtain_alpha);

        // Stage 2 (0.95s .. 1.95s): Smoothly fade in the Splash title & "Press any key" over the glowing diorama
        const UI_FADE_START: f32 = 0.95;
        const UI_FADE_DURATION: f32 = 1.00;
        let ut = ((curtain.fade_timer - UI_FADE_START) / UI_FADE_DURATION).clamp(0.0, 1.0);
        diorama.intro_ui_alpha = ut * ut * (3.0 - 2.0 * ut);

        if ct >= 1.0 && ut >= 1.0 {
            diorama.intro_ui_alpha = 1.0;
            commands.entity(entity).despawn();
        }
    }
}

pub(super) fn load_or_generate_diorama() -> MenuDioramaData {
    let path = Path::new(DIORAMA_PATH);
    if path.exists()
        && let Ok(raw) = std::fs::read_to_string(path)
        && let Ok(mut parsed) = serde_json::from_str::<MenuDioramaData>(&raw)
        && parsed.version >= DIORAMA_VERSION
        && !parsed.blocks.is_empty()
    {
        // Always lock diorama time to 03:40 AM and seat on the right-side bench if migrated from earlier v3
        parsed.time_of_day = 0.75 + (3.0 + 40.0 / 60.0) / 24.0;
        if parsed.seat_pos[0] < -1.0 {
            parsed.seat_pos = [
                parsed.campfire_pos[0] - 0.2,
                parsed.campfire_pos[1] - 0.42,
                parsed.campfire_pos[2] - 3.0,
            ];
            parsed.seat_yaw = 0.28;
        }
        return parsed;
    }
    build_default_campfire_diorama()
}

pub(super) fn save_diorama_from_world(
    world: &VoxelWorld,
    data: &mut MenuDioramaData,
) -> Result<usize, String> {
    let mut blocks = Vec::with_capacity(16_384);
    let mut found_campfire: Option<[f32; 3]> = None;

    for cy in DIORAMA_MIN_CY..=DIORAMA_MAX_CY {
        for cz in DIORAMA_MIN_CZ..=DIORAMA_MAX_CZ {
            for cx in DIORAMA_MIN_CX..=DIORAMA_MAX_CX {
                let cc = IVec3::new(cx, cy, cz);
                let Some(chunk) = world.get_chunk(cc) else {
                    continue;
                };
                let ox = cx * 16;
                let oy = cy * 16;
                let oz = cz * 16;
                for ly in 0..16usize {
                    for lz in 0..16usize {
                        for lx in 0..16usize {
                            let v = chunk.get(lx, ly, lz);
                            if v == Voxel::Air {
                                continue;
                            }
                            let (s, o) = chunk.get_shape(lx, ly, lz);
                            let wx = (ox + lx as i32) as i16;
                            let wy = (oy + ly as i32) as i16;
                            if (wy as i32) < DIORAMA_MIN_Y || (wx as i32) < -45 {
                                continue;
                            }
                            let wz = (oz + lz as i32) as i16;
                            if v == Voxel::Campfire {
                                let d_sq = (wx as f32).powi(2) + (wz as f32).powi(2);
                                if d_sq < 64.0 {
                                    found_campfire =
                                        Some([wx as f32 + 0.5, wy as f32 + 0.92, wz as f32 + 0.5]);
                                }
                            }
                            blocks.push(DioramaBlockEntry {
                                x: wx,
                                y: wy,
                                z: wz,
                                v,
                                s,
                                o,
                            });
                        }
                    }
                }
            }
        }
    }

    if let Some(cf) = found_campfire {
        data.campfire_pos = cf;
    }
    data.version = DIORAMA_VERSION;
    data.blocks = blocks;

    if let Some(parent) = Path::new(DIORAMA_PATH).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let json = serde_json::to_string(data).map_err(|e| e.to_string())?;
    std::fs::write(DIORAMA_PATH, json).map_err(|e| e.to_string())?;
    Ok(data.blocks.len())
}
