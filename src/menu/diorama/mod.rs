pub mod scene;
pub mod update;
use scene::*;
use std::path::Path;
use update::*;

use bevy::prelude::*;

use crate::{
    player::{GameMode, PlayerInventory, hotbar::Hotbar},
    world::{BlockShape, Voxel, VoxelWorld, WorldSession},
};

pub(super) const DIORAMA_PATH: &str = "assets/scenes/menu_diorama.dworld";
pub(super) const DIORAMA_VERSION: u32 = 5;
pub(super) const DIORAMA_MIN_CX: i32 = -4;
pub(super) const DIORAMA_MAX_CX: i32 = 1;
pub(super) const DIORAMA_MIN_CY: i32 = 0;
pub(super) const DIORAMA_MAX_CY: i32 = 3;
pub(super) const DIORAMA_MIN_CZ: i32 = -4;
pub(super) const DIORAMA_MAX_CZ: i32 = 1;
/// Skip deep solid underground stone below Y=12 when saving so lake beds and hills stay complete.
pub(super) const DIORAMA_MIN_Y: i32 = 12;
/// Fixed display time for the Main Menu panorama: **04:10 AM** exact (`0.0 = 06:00`).
pub(super) const DIORAMA_DISPLAY_TIME: f32 = 0.75 + (4.0 + 10.0 / 60.0) / 24.0 + 0.0001;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DioramaBlockEntry {
    pub x: i16,
    pub y: i16,
    pub z: i16,
    pub v: Voxel,
    pub s: BlockShape,
    pub o: u8,
}

#[derive(Debug, Clone)]
pub struct MenuDioramaData {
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
            camera_splash_pos: [7.8, 23.0, 1.2],
            camera_splash_look: [-8.0, 23.8, -0.5],
            camera_action_pos: [6.4, 22.6, 1.0],
            camera_action_look: [-8.0, 23.4, -0.6],
            seat_pos: [8.5, 21.5, 2.5],
            seat_yaw: 0.35, // Sitting on the center of the oak slab bench facing campfire & camera
            campfire_pos: [8.5, 21.92, 5.5],
            time_of_day: DIORAMA_DISPLAY_TIME,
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
    pub request_exit_edit: bool,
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
            request_exit_edit: false,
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

pub(super) fn serialize_diorama_dworld(data: &MenuDioramaData) -> String {
    use std::collections::HashMap;
    use std::fmt::Write as _;

    let mut palette: Vec<Voxel> = Vec::new();
    let mut pal_map: HashMap<Voxel, usize> = HashMap::new();
    for entry in &data.blocks {
        if let std::collections::hash_map::Entry::Vacant(e) = pal_map.entry(entry.v) {
            let idx = palette.len();
            e.insert(idx);
            palette.push(entry.v);
        }
    }

    let mut out = String::with_capacity(data.blocks.len() * 20 + 256);
    let _ = writeln!(out, "SCENE_WORLD_V1");
    let _ = writeln!(out, "VERSION {}", data.version);
    let _ = writeln!(
        out,
        "CAM_SPLASH {} {} {} {} {} {}",
        data.camera_splash_pos[0],
        data.camera_splash_pos[1],
        data.camera_splash_pos[2],
        data.camera_splash_look[0],
        data.camera_splash_look[1],
        data.camera_splash_look[2],
    );
    let _ = writeln!(
        out,
        "CAM_ACTION {} {} {} {} {} {}",
        data.camera_action_pos[0],
        data.camera_action_pos[1],
        data.camera_action_pos[2],
        data.camera_action_look[0],
        data.camera_action_look[1],
        data.camera_action_look[2],
    );
    let _ = writeln!(
        out,
        "SEAT {} {} {} {}",
        data.seat_pos[0], data.seat_pos[1], data.seat_pos[2], data.seat_yaw,
    );
    let _ = writeln!(
        out,
        "CAMPFIRE {} {} {}",
        data.campfire_pos[0], data.campfire_pos[1], data.campfire_pos[2],
    );
    let _ = writeln!(out, "TIME {}", data.time_of_day);
    let _ = writeln!(out, "PALETTE {}", palette.len());
    for v in &palette {
        let _ = writeln!(out, "{}", v.id());
    }
    let _ = writeln!(out, "BLOCKS {}", data.blocks.len());
    for entry in &data.blocks {
        let pi = pal_map[&entry.v];
        let _ = writeln!(
            out,
            "{} {} {} {pi} {} {}",
            entry.x, entry.y, entry.z, entry.s as u8, entry.o,
        );
    }
    out
}

pub(super) fn parse_diorama_dworld(raw: &str) -> Option<MenuDioramaData> {
    let mut lines = raw.lines();
    if lines.next()?.trim() != "SCENE_WORLD_V1" {
        return None;
    }

    let mut data = MenuDioramaData::default();
    let mut palette: Vec<Voxel> = Vec::new();
    let mut blocks: Vec<DioramaBlockEntry> = Vec::new();
    let mut parsing_blocks = false;

    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !parsing_blocks {
            if let Some(rest) = trimmed.strip_prefix("VERSION ") {
                data.version = rest.parse().ok()?;
            } else if let Some(rest) = trimmed.strip_prefix("CAM_SPLASH ") {
                let vals: Vec<f32> = rest
                    .split_whitespace()
                    .filter_map(|s| s.parse().ok())
                    .collect();
                if vals.len() == 6 {
                    data.camera_splash_pos = [vals[0], vals[1], vals[2]];
                    data.camera_splash_look = [vals[3], vals[4], vals[5]];
                }
            } else if let Some(rest) = trimmed.strip_prefix("CAM_ACTION ") {
                let vals: Vec<f32> = rest
                    .split_whitespace()
                    .filter_map(|s| s.parse().ok())
                    .collect();
                if vals.len() == 6 {
                    data.camera_action_pos = [vals[0], vals[1], vals[2]];
                    data.camera_action_look = [vals[3], vals[4], vals[5]];
                }
            } else if let Some(rest) = trimmed.strip_prefix("SEAT ") {
                let vals: Vec<f32> = rest
                    .split_whitespace()
                    .filter_map(|s| s.parse().ok())
                    .collect();
                if vals.len() == 4 {
                    data.seat_pos = [vals[0], vals[1], vals[2]];
                    data.seat_yaw = vals[3];
                }
            } else if let Some(rest) = trimmed.strip_prefix("CAMPFIRE ") {
                let vals: Vec<f32> = rest
                    .split_whitespace()
                    .filter_map(|s| s.parse().ok())
                    .collect();
                if vals.len() == 3 {
                    data.campfire_pos = [vals[0], vals[1], vals[2]];
                }
            } else if let Some(rest) = trimmed.strip_prefix("TIME ") {
                if let Ok(t) = rest.parse::<f32>() {
                    data.time_of_day = t;
                }
            } else if let Some(rest) = trimmed.strip_prefix("PALETTE ") {
                let count: usize = rest.parse().ok()?;
                palette.reserve(count);
                for _ in 0..count {
                    let id = lines.next()?.trim();
                    palette.push(Voxel::from_id(id).unwrap_or(Voxel::Air));
                }
            } else if let Some(rest) = trimmed.strip_prefix("BLOCKS ") {
                let count: usize = rest.parse().ok()?;
                blocks.reserve(count);
                parsing_blocks = true;
            }
        } else {
            let mut parts = trimmed.split_whitespace();
            let (Some(xs), Some(ys), Some(zs), Some(ps), Some(ss), Some(os)) = (
                parts.next(),
                parts.next(),
                parts.next(),
                parts.next(),
                parts.next(),
                parts.next(),
            ) else {
                continue;
            };
            let (Ok(x), Ok(y), Ok(z), Ok(pi), Ok(sh_u8), Ok(o)) = (
                xs.parse::<i16>(),
                ys.parse::<i16>(),
                zs.parse::<i16>(),
                ps.parse::<usize>(),
                ss.parse::<usize>(),
                os.parse::<u8>(),
            ) else {
                continue;
            };
            if let Some(&v) = palette.get(pi)
                && v != Voxel::Air
            {
                let s = BlockShape::all()
                    .get(sh_u8)
                    .copied()
                    .unwrap_or(BlockShape::Full);
                blocks.push(DioramaBlockEntry { x, y, z, v, s, o });
            }
        }
    }

    data.blocks = blocks;
    Some(data)
}

pub(super) fn load_or_generate_diorama() -> MenuDioramaData {
    let path = Path::new(DIORAMA_PATH);
    if path.exists()
        && let Ok(raw) = std::fs::read_to_string(path)
        && let Some(mut parsed) = parse_diorama_dworld(&raw)
        && parsed.version >= DIORAMA_VERSION
        && !parsed.blocks.is_empty()
    {
        parsed.time_of_day = DIORAMA_DISPLAY_TIME;
        return parsed;
    }
    let data = build_default_campfire_diorama();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, serialize_diorama_dworld(&data));
    data
}

pub fn save_diorama_from_world(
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
                            let (s, raw_o) = chunk.get_shape(lx, ly, lz);
                            let o = if v.is_fluid() {
                                chunk.get_fluid_level(lx, ly, lz)
                            } else {
                                raw_o
                            };
                            let wx = (ox + lx as i32) as i16;
                            let wy = (oy + ly as i32) as i16;
                            if (wy as i32) < DIORAMA_MIN_Y
                                || !(-64..=31).contains(&(wx as i32))
                                || !(-64..=31).contains(&(oz + lz as i32))
                            {
                                continue;
                            }
                            let wz = (oz + lz as i32) as i16;
                            if v == Voxel::Campfire {
                                let d_sq = (wx as f32).powi(2) + (wz as f32).powi(2);
                                if d_sq < 400.0 {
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
    let text = serialize_diorama_dworld(data);
    std::fs::write(DIORAMA_PATH, text).map_err(|e| e.to_string())?;
    Ok(data.blocks.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_diorama_dworld_round_trip() {
        let sample = MenuDioramaData {
            version: DIORAMA_VERSION,
            camera_splash_pos: [6.6, 22.85, 1.0],
            camera_splash_look: [-4.0, 22.65, -0.2],
            camera_action_pos: [5.4, 22.45, 0.8],
            camera_action_look: [-4.0, 22.45, -0.3],
            seat_pos: [0.3, 21.5, -2.5],
            seat_yaw: 0.28,
            campfire_pos: [0.5, 21.92, 0.5],
            time_of_day: 0.9027778,
            blocks: vec![
                DioramaBlockEntry {
                    x: 0,
                    y: 20,
                    z: 0,
                    v: Voxel::Grass,
                    s: BlockShape::Full,
                    o: 0,
                },
                DioramaBlockEntry {
                    x: 0,
                    y: 21,
                    z: 0,
                    v: Voxel::Campfire,
                    s: BlockShape::Campfire,
                    o: 0,
                },
                DioramaBlockEntry {
                    x: -3,
                    y: 21,
                    z: 0,
                    v: Voxel::OakWood,
                    s: BlockShape::Slab,
                    o: 0,
                },
            ],
        };
        let serialized = serialize_diorama_dworld(&sample);
        assert!(serialized.starts_with("SCENE_WORLD_V1\n"));
        let parsed = parse_diorama_dworld(&serialized).expect("parse must succeed");
        assert_eq!(parsed.version, sample.version);
        assert_eq!(parsed.camera_splash_pos, sample.camera_splash_pos);
        assert_eq!(parsed.camera_action_look, sample.camera_action_look);
        assert_eq!(parsed.seat_pos, sample.seat_pos);
        assert_eq!(parsed.seat_yaw, sample.seat_yaw);
        assert_eq!(parsed.campfire_pos, sample.campfire_pos);
        assert_eq!(parsed.blocks, sample.blocks);
    }

    #[test]
    fn test_default_diorama_dworld_in_memory() {
        let data = build_default_campfire_diorama();
        let text = serialize_diorama_dworld(&data);
        assert!(!data.blocks.is_empty());
        assert!(text.starts_with("SCENE_WORLD_V1\n"));
        let parsed = parse_diorama_dworld(&text).expect("round-trip parse must succeed");
        assert_eq!(parsed.blocks.len(), data.blocks.len());
    }
}
