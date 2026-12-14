use std::{path::Path, sync::Arc};

use bevy::{ecs::system::SystemParam, prelude::*, text::FontSize};
use serde::{Deserialize, Serialize};

use crate::{
    core::{AppFont, FontSource, text_shadow_default},
    environment::{EnvironmentState, WeatherManager, WeatherType},
    generation::{BiomeType, LaboratoryWorldMap, TerrainGenerator},
    meshing::{ChunkMaterial, ChunkMeshRegistry, sync_chunk_render},
    player::{
        CharacterReady, GameMode, PLAYER_EYE_HEIGHT, Player, PlayerCamera, PlayerInventory,
        PlayerMotion,
        hotbar::Hotbar,
        model::PlayerModelRoot,
    },
    simulation::{VoxelLightRegistry, lighting::LightState},
    world::{BlockShape, CHUNK_SIZE, Chunk, Voxel, VoxelWorld, WorldSession},
};

use super::{
    MenuState,
    main_menu::MainMenuPhase,
    theme::palette,
};

const DIORAMA_PATH: &str = "assets/scenes/menu_diorama.json";
const DIORAMA_VERSION: u32 = 3;
// Place clearing near the East (+X) edge so looking West (-X) reveals ~45 blocks of deep forest!
const DIORAMA_MIN_CX: i32 = -3;
const DIORAMA_MAX_CX: i32 = 0;
const DIORAMA_MIN_CY: i32 = 0;
const DIORAMA_MAX_CY: i32 = 3;
const DIORAMA_MIN_CZ: i32 = -3;
const DIORAMA_MAX_CZ: i32 = 2;
/// Skip deep solid underground stone below Y=14 when saving so the diorama stays slim and fast.
const DIORAMA_MIN_Y: i32 = 14;

/// Deserializes a `Voxel` resiliently with minimal allocations so removing obsolete block variants
/// from the enum never invalidates the user's hand-edited diorama scene.
fn deserialize_voxel_resilient<'de, D>(deserializer: D) -> Result<Voxel, D::Error>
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
struct DioramaCampfireLight;

#[derive(Component)]
struct DioramaDistantLight;

#[derive(Component)]
struct DioramaEditorBanner;

#[derive(Component)]
struct DioramaEditorStatusText;

#[derive(Component)]
struct DioramaIntroCurtain {
    frames_ready: u8,
    hold_timer: f32,
    fade_timer: f32,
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
                    .run_if(|s: Option<Res<WorldSession>>, d: Res<MenuDioramaState>| {
                        !s.is_some_and(|s| s.is_active) || d.loaded
                    }),
            );
    }
}

fn spawn_intro_curtain(mut commands: Commands) {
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

fn update_intro_curtain(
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

fn load_or_generate_diorama() -> MenuDioramaData {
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

fn save_diorama_from_world(world: &VoxelWorld, data: &mut MenuDioramaData) -> Result<usize, String> {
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

/// Generates a lush, dense **Verdant Woods** forest diorama directly from the real
/// `TerrainGenerator` + `LaboratoryWorldMap` biome generator (towering multi-species trees,
/// giant mushrooms, wildflowers, ferns, mossy terrain, and procedural grass blades),
/// then carves a cozy central campfire clearing with a lit campfire and oak log slab bench.
fn build_default_campfire_diorama() -> MenuDioramaData {
    let lab = Arc::new(LaboratoryWorldMap::new());
    let terrain_gen = TerrainGenerator {
        laboratory_map: lab.clone(),
        ..Default::default()
    };

    // Locate a pure Verdant Woods chunk inside LaboratoryWorldMap (Slice 1, Ring 1)
    let mut base_cx = 4i32;
    let mut base_cz = 14i32;
    'search: for r_step in [240.0f32, 215.0, 270.0, 300.0] {
        for a_deg in (45..135).step_by(5) {
            let rad = (a_deg as f32).to_radians();
            let wx = (r_step * rad.cos()).round() as i32;
            let wz = (r_step * rad.sin()).round() as i32;
            let all_verdant = [
                (wx, wz),
                (wx + 32, wz),
                (wx - 32, wz),
                (wx, wz + 32),
                (wx, wz - 32),
            ]
            .iter()
            .all(|&(x, z)| lab.sample_biome(x, z) == BiomeType::VerdantWoods);
            if all_verdant {
                base_cx = wx.div_euclid(CHUNK_SIZE as i32);
                base_cz = wz.div_euclid(CHUNK_SIZE as i32);
                break 'search;
            }
        }
    }

    let mut temp_world = VoxelWorld::default();
    for cy in DIORAMA_MIN_CY..=DIORAMA_MAX_CY {
        for cz in DIORAMA_MIN_CZ..=DIORAMA_MAX_CZ {
            for cx in DIORAMA_MIN_CX..=DIORAMA_MAX_CX {
                let src_cc = IVec3::new(base_cx + cx, cy, base_cz + cz);
                let chunk = terrain_gen.generate_chunk(src_cc);
                temp_world.insert_chunk(IVec3::new(cx, cy, cz), chunk);
            }
        }
    }

    let center_wx = base_cx * CHUNK_SIZE as i32;
    let center_wz = base_cz * CHUNK_SIZE as i32;
    let center_h = terrain_gen
        .sample_column(center_wx, center_wz)
        .terrain_height
        .clamp(14, 28);

    // Gently carve a cozy small forest glade around (0, center_h, 0) while preserving
    // all towering Verdant Woods trees, mushrooms, and dense canopy immediately around it.
    let max_y = (DIORAMA_MAX_CY + 1) * CHUNK_SIZE as i32 - 1;
    for dz in -5..=5i32 {
        for dx in -5..=5i32 {
            let dist = (dx as f32).hypot(dz as f32);
            if dist <= 4.4 {
                // Clear trunks, bushes, and low obstacles inside the campfire glade
                for y in (center_h + 1)..=max_y {
                    temp_world.set_voxel(IVec3::new(dx, y, dz), Voxel::Air);
                }
            }
            if dist <= 3.7 {
                // Smooth grassy clearing floor (sprouts dense procedural grass blades!)
                for y in (center_h - 3)..center_h {
                    temp_world.set_voxel(IVec3::new(dx, y, dz), Voxel::LoamDirt);
                }
                temp_world.set_voxel(IVec3::new(dx, center_h, dz), Voxel::Grass);
            }
        }
    }

    // Central lit Campfire at (0, center_h + 1, 0)
    let cf_pos = IVec3::new(0, center_h + 1, 0);
    temp_world.set_voxel(cf_pos, Voxel::Campfire);
    temp_world.set_shape(cf_pos, BlockShape::Campfire, 0);

    // Two cozy Oak Bark (OakWood) Slab Benches around the fire (facing West):
    // 1. Right-side bench (North, z = -3, x = -1..=1)
    for bx in -1..=1i32 {
        let bp = IVec3::new(bx, center_h + 1, -3);
        temp_world.set_voxel(bp, Voxel::OakWood);
        temp_world.set_shape(bp, BlockShape::Slab, 0);
    }
    // 2. Across-the-fire bench (West, x = -3, z = -1..=1) where the hero sits facing the fire & camera
    for bz in -1..=1i32 {
        let bp = IVec3::new(-3, center_h + 1, bz);
        temp_world.set_voxel(bp, Voxel::OakWood);
        temp_world.set_shape(bp, BlockShape::Slab, 0);
    }

    // Cozy mossy water puddle on the left foreground (South, +Z) reflecting fire & moonlight
    for (px, pz) in [
        (1, 3),
        (2, 3),
        (2, 4),
        (3, 4),
        (1, 4),
        (2, 5),
        (3, 5),
    ] {
        temp_world.set_voxel(IVec3::new(px, center_h - 1, pz), Voxel::LoamDirt);
        temp_world.set_voxel(IVec3::new(px, center_h, pz), Voxel::LiquidWater);
        temp_world.set_voxel(IVec3::new(px, center_h + 1, pz), Voxel::Air);
    }

    // Densify BOTH the far Western horizon (-70..-22) AND the left/right flanking corners
    // (-68..-6 on |z| >= 11) so no bare skybox gaps appear at ground level anywhere in frame.
    for iz in (-42..=42i32).step_by(5) {
        for ix in (-70..=-6i32).step_by(6) {
            // Leave the central clearing & immediate foreground view cone completely untouched
            if ix > -22 && iz.abs() < 11 {
                continue;
            }
            // Deterministic jitter
            let hash = ((ix.wrapping_mul(73856093) ^ iz.wrapping_mul(19349663)) as u32) % 97;
            let tx = ix + (hash % 5) as i32 - 2;
            let tz = iz + ((hash / 5) % 5) as i32 - 2;
            // Find ground surface at (tx, tz)
            let mut surf_y = None;
            for y in (12..=36i32).rev() {
                let v = temp_world.get_voxel(IVec3::new(tx, y, tz)).unwrap_or(Voxel::Air);
                if v.has_grass_turf() || v == Voxel::LoamDirt {
                    surf_y = Some(y);
                    break;
                }
            }
            let Some(ty) = surf_y else { continue };
            // Skip if a trunk/tree is already here
            if temp_world.get_voxel(IVec3::new(tx, ty + 2, tz)).unwrap_or(Voxel::Air) != Voxel::Air {
                continue;
            }
            let is_pine = hash % 3 != 0;
            let trunk_h = 7 + (hash % 5) as i32;
            let (log, leaves) = if is_pine {
                (Voxel::PineLog, Voxel::PineLeaves)
            } else {
                (Voxel::OakLog, Voxel::OakLeaves)
            };
            for dy in 1..=trunk_h {
                temp_world.set_voxel(IVec3::new(tx, ty + dy, tz), log);
            }
            let top = ty + trunk_h;
            for ly in (top - 4)..=(top + 2) {
                let rad: i32 = if ly >= top + 2 {
                    0
                } else if ly >= top {
                    1
                } else if ly >= top - 2 {
                    2
                } else {
                    3
                };
                for dz in -rad..=rad {
                    for dx in -rad..=rad {
                        if dx.abs() + dz.abs() <= rad + 1 && (dx != 0 || dz != 0 || ly > top) {
                            let lp = IVec3::new(tx + dx, ly, tz + dz);
                            if temp_world.get_voxel(lp).unwrap_or(Voxel::Air) == Voxel::Air {
                                temp_world.set_voxel(lp, leaves);
                            }
                        }
                    }
                }
            }
        }
    }

    // 3-sided perimeter backdrop wall (West x=-45/-44, North z=-48/-47, South z=47/46, East x=15/14):
    // Outer 1-block Basalt light-blocker + inner 1-block PineLeaves hedge (~9 blocks tall above terrain)
    // so zero bare skybox ever leaks between tree trunks!
    let mut build_border_col = |bx: i32, bz: i32, lx: i32, lz: i32| {
        let mut surf_y = center_h;
        for y in (10..=38i32).rev() {
            let v = temp_world.get_voxel(IVec3::new(lx, y, lz)).unwrap_or(Voxel::Air);
            if v.is_solid_opaque() && !matches!(v, Voxel::OakLog | Voxel::PineLog | Voxel::BirchLog | Voxel::OakLeaves | Voxel::PineLeaves | Voxel::BirchLeaves) {
                surf_y = y;
                break;
            }
        }
        let h_var = (((bx.wrapping_mul(31) ^ bz.wrapping_mul(17)) & 3) as i32) % 3;
        let top_y = (surf_y + 8 + h_var).min(62);
        for y in surf_y..=top_y {
            temp_world.set_voxel(IVec3::new(bx, y, bz), Voxel::Basalt);
            if temp_world.get_voxel(IVec3::new(lx, y, lz)).unwrap_or(Voxel::Air) == Voxel::Air {
                temp_world.set_voxel(IVec3::new(lx, y, lz), Voxel::PineLeaves);
            }
        }
    };
    // West border (x = -45 Basalt, x = -44 PineLeaves)
    for z in -48..=47i32 {
        build_border_col(-45, z, -44, z);
    }
    // North border (z = -48 Basalt, z = -47 PineLeaves)
    for x in -44..=15i32 {
        build_border_col(x, -48, x, -47);
    }
    // South border (z = 47 Basalt, z = 46 PineLeaves)
    for x in -44..=15i32 {
        build_border_col(x, 47, x, 46);
    }
    // East border (x = 15 Basalt, x = 14 PineLeaves) so turning the camera in Create Character has full 360° depth
    for z in -47..=46i32 {
        build_border_col(15, z, 14, z);
    }

    // Collect all non-Air voxels from the 6x4x6 Verdant Woods forest chunks
    let mut blocks = Vec::with_capacity(96_000);
    for cy in DIORAMA_MIN_CY..=DIORAMA_MAX_CY {
        for cz in DIORAMA_MIN_CZ..=DIORAMA_MAX_CZ {
            for cx in DIORAMA_MIN_CX..=DIORAMA_MAX_CX {
                let cc = IVec3::new(cx, cy, cz);
                let Some(chunk) = temp_world.get_chunk(cc) else {
                    continue;
                };
                let ox = cx * CHUNK_SIZE as i32;
                let oy = cy * CHUNK_SIZE as i32;
                let oz = cz * CHUNK_SIZE as i32;
                for ly in 0..CHUNK_SIZE {
                    for lz in 0..CHUNK_SIZE {
                        for lx in 0..CHUNK_SIZE {
                            let v = chunk.get(lx, ly, lz);
                            if v == Voxel::Air {
                                continue;
                            }
                            let (s, o) = chunk.get_shape(lx, ly, lz);
                            blocks.push(DioramaBlockEntry {
                                x: (ox + lx as i32) as i16,
                                y: (oy + ly as i32) as i16,
                                z: (oz + lz as i32) as i16,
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

    let ground_y = center_h as f32 + 1.0;
    MenuDioramaData {
        version: DIORAMA_VERSION,
        camera_splash_pos: [6.6, ground_y + 1.85, 1.0],
        camera_splash_look: [-4.0, ground_y + 1.65, -0.2],
        camera_action_pos: [5.4, ground_y + 1.45, 0.8],
        camera_action_look: [-4.0, ground_y + 1.45, -0.3],
        seat_pos: [0.3, ground_y + 0.5, -2.5],
        seat_yaw: 0.28,
        campfire_pos: [0.5, ground_y + 0.92, 0.5],
        time_of_day: 0.75 + (3.0 + 40.0 / 60.0) / 24.0, // 03:40 AM — Full Moon clear of campfire smoke
        blocks,
    }
}

fn populate_world_with_diorama(
    commands: &mut Commands,
    world: &mut VoxelWorld,
    registry: &mut ChunkMeshRegistry,
    meshes: &mut Assets<Mesh>,
    material: &ChunkMaterial,
    data: &MenuDioramaData,
) {
    registry.clear(commands);
    world.clear();

    // Ensure all diorama chunks exist
    for cy in DIORAMA_MIN_CY..=DIORAMA_MAX_CY {
        for cz in DIORAMA_MIN_CZ..=DIORAMA_MAX_CZ {
            for cx in DIORAMA_MIN_CX..=DIORAMA_MAX_CX {
                world.insert_chunk(IVec3::new(cx, cy, cz), Chunk::new());
            }
        }
    }

    for entry in &data.blocks {
        let wp = IVec3::new(entry.x as i32, entry.y as i32, entry.z as i32);
        world.set_voxel(wp, entry.v);
        if entry.s != BlockShape::Full || entry.o != 0 {
            world.set_shape(wp, entry.s, entry.o);
        }
    }

    for cy in DIORAMA_MIN_CY..=DIORAMA_MAX_CY {
        for cz in DIORAMA_MIN_CZ..=DIORAMA_MAX_CZ {
            for cx in DIORAMA_MIN_CX..=DIORAMA_MAX_CX {
                sync_chunk_render(
                    commands,
                    world,
                    IVec3::new(cx, cy, cz),
                    registry,
                    meshes,
                    material,
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_diorama_lifecycle(
    mut commands: Commands,
    menu_state: Res<State<MenuState>>,
    world_session: Option<Res<WorldSession>>,
    loading_purpose: Option<Res<super::loading::LoadingPurpose>>,
    mut diorama: ResMut<MenuDioramaState>,
    mut world: ResMut<VoxelWorld>,
    mut registry: ResMut<ChunkMeshRegistry>,
    mut meshes: ResMut<Assets<Mesh>>,
    chunk_material: Option<Res<ChunkMaterial>>,
    mut env_state: Option<ResMut<EnvironmentState>>,
    local_config: Option<Res<crate::core::LocalConfig>>,
    mut light_registry: Option<ResMut<VoxelLightRegistry>>,
    campfire_lights: Query<Entity, Or<(With<DioramaCampfireLight>, With<DioramaDistantLight>)>>,
    editor_banners: Query<Entity, With<DioramaEditorBanner>>,
) {
    let session_active = world_session.as_ref().is_some_and(|s| s.is_active);
    let returning_to_menu = *menu_state.get() == MenuState::Loading
        && loading_purpose.is_some_and(|p| *p == super::loading::LoadingPurpose::ReturningToMainMenu);
    let in_menu_backdrop = !session_active
        && (returning_to_menu
            || matches!(
                *menu_state.get(),
                MenuState::MainMenu
                    | MenuState::RaceSelection
                    | MenuState::Settings
                    | MenuState::Controls
                    | MenuState::Screenshots
            ));
    let need_diorama = in_menu_backdrop || (!session_active && diorama.editing);

    if !need_diorama {
        if diorama.loaded {
            for e in &campfire_lights {
                commands.entity(e).despawn();
            }
            for e in &editor_banners {
                commands.entity(e).despawn();
            }
            if let Some(ref mut lr) = light_registry {
                let cf = diorama.data.campfire_pos;
                let cf_block = IVec3::new(
                    cf[0].floor() as i32,
                    (cf[1] - 0.5).floor() as i32,
                    cf[2].floor() as i32,
                );
                lr.entries.remove(&cf_block);
            }
            diorama.loaded = false;
            diorama.editing = false;
            diorama.cam_initialized = false;
            if let Some(ref mut env) = env_state {
                env.day_count = 1;
                env.time_of_day = crate::environment::time::NEW_WORLD_START_TIME;
                env.phase = crate::environment::DayPhase::Morning;
                env.is_time_paused = local_config.as_ref().is_some_and(|c| c.is_time_paused);
            }
        }
        return;
    }

    // Load diorama chunks on first entry to Main Menu
    if !diorama.loaded
        && let Some(ref mat) = chunk_material
    {
        let data = load_or_generate_diorama();
        populate_world_with_diorama(
            &mut commands,
            &mut world,
            &mut registry,
            &mut meshes,
            mat,
            &data,
        );

        // Spawn warm flickering campfire PointLight right inside the roaring flames (no log self-shadow)
        let cf = Vec3::from_array(data.campfire_pos);
        let cf_entity = commands
            .spawn((
                DioramaCampfireLight,
                PointLight {
                    color: Color::srgb(1.0, 0.58, 0.20),
                    intensity: 175_000.0,
                    range: 22.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_translation(cf),
            ))
            .id();
        // Register the campfire in VoxelLightRegistry so world_particles spawns rising smoke & embers!
        if let Some(ref mut lr) = light_registry {
            let cf_block = IVec3::new(
                cf.x.floor() as i32,
                (cf.y - 0.5).floor() as i32,
                cf.z.floor() as i32,
            );
            lr.entries.insert(
                cf_block,
                LightState {
                    entity: cf_entity,
                    voxel: Voxel::Campfire,
                },
            );
        }
        commands.spawn((
            DioramaDistantLight,
            PointLight {
                color: Color::srgb(1.0, 0.45, 0.14),
                intensity: 45_000.0,
                range: 18.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(Vec3::new(-22.0, cf.y + 1.5, -4.0)),
        ));

        if let Some(ref mut env) = env_state {
            env.time_of_day = data.time_of_day;
            env.phase = crate::environment::DayPhase::from_time(data.time_of_day);
            env.day_count = 16; // Day 16 = Full Moon glowing straight ahead in the West!
        }
        diorama.cam_pos = Vec3::from_array(data.camera_splash_pos);
        diorama.cam_look = Vec3::from_array(data.camera_splash_look);
        diorama.cam_initialized = true;
        diorama.data = data;
        diorama.loaded = true;
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_diorama_camera_and_lights(
    time: Res<Time>,
    menu_state: Res<State<MenuState>>,
    (main_menu_phase, world_session, character_ready, creator_cam, selected_race): (
        Option<Res<MainMenuPhase>>,
        Option<Res<WorldSession>>,
        Option<Res<CharacterReady>>,
        Option<Res<super::race_selection::CharacterCreatorCameraState>>,
        Option<Res<crate::player::SelectedRace>>,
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
    (mut campfire_lit_state, mut fire_fade): (Local<Option<bool>>, Local<f32>),
    mut diorama: ResMut<MenuDioramaState>,
    mut camera_q: Query<&mut Transform, (With<PlayerCamera>, Without<Player>, Without<DioramaCampfireLight>)>,
    mut player_q: Query<(&mut Transform, &mut PlayerMotion), (With<Player>, Without<PlayerCamera>, Without<DioramaCampfireLight>)>,
    mut model_vis_q: Query<&mut Visibility, With<PlayerModelRoot>>,
    mut fire_light_q: Query<(Entity, &mut PointLight), With<DioramaCampfireLight>>,
) {
    let session_active = world_session.as_ref().is_some_and(|s| s.is_active);
    if session_active || !diorama.loaded {
        *campfire_lit_state = None;
        return;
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
            let cf_light_entity = fire_light_q.iter().next().map(|(e, _)| e);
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
                        if want_lit {
                            if let Some(entity) = cf_light_entity {
                                lr.entries.insert(
                                    pos,
                                    LightState {
                                        entity,
                                        voxel: Voxel::Campfire,
                                    },
                                );
                            }
                        } else {
                            lr.entries.remove(&pos);
                        }
                    }
                }
            }
        }

        let target_fade = if want_lit { 1.0f32 } else { 0.0f32 };
        *fire_fade += (target_fade - *fire_fade) * (1.0 - (-6.0 * dt).exp());
    } else {
        *fire_fade = 1.0;
    }

    // Subtle living campfire flicker (fades cleanly to 0 during Character Creator daytime)
    for (_, mut light) in &mut fire_light_q {
        let flicker = (t * 7.3).sin() * 0.08 + (t * 13.7).cos() * 0.05 + (t * 23.1).sin() * 0.03;
        light.intensity = 145_000.0 * (1.0 + flicker) * *fire_fade;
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
            let zoom_t = creator_cam.as_ref().map_or(0.0, |c| c.zoom_t).clamp(0.0, 1.0);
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
struct DioramaEditorWorld<'w> {
    world: ResMut<'w, VoxelWorld>,
    registry: ResMut<'w, ChunkMeshRegistry>,
    meshes: ResMut<'w, Assets<Mesh>>,
    chunk_material: Option<Res<'w, ChunkMaterial>>,
}

#[derive(SystemParam)]
struct DioramaEditorPlayerItems<'w> {
    game_mode: Option<ResMut<'w, GameMode>>,
    hotbar: Option<ResMut<'w, Hotbar>>,
    inventory: Option<ResMut<'w, PlayerInventory>>,
}

#[allow(clippy::too_many_arguments)]
fn handle_diorama_editor_controls(
    mut commands: Commands,
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    menu_state: Res<State<MenuState>>,
    mut next_state: ResMut<NextState<MenuState>>,
    world_session: Option<Res<WorldSession>>,
    mut diorama: ResMut<MenuDioramaState>,
    mut editor_world: DioramaEditorWorld,
    mut player_items: DioramaEditorPlayerItems,
    mut player_q: Query<(&mut Transform, &mut PlayerMotion), (With<Player>, Without<PlayerCamera>)>,
    mut camera_q: Query<(&Transform, &mut PlayerCamera), Without<Player>>,
    banners: Query<Entity, With<DioramaEditorBanner>>,
    mut banner_text: Query<&mut Text, With<DioramaEditorStatusText>>,
    app_font: Option<Res<AppFont>>,
) {
    if world_session.as_ref().is_some_and(|s| s.is_active) || !diorama.loaded {
        return;
    }

    // Update temporary status toast text on editor banner
    if let Some((_, ref mut timer)) = diorama.status_toast {
        *timer -= time.delta_secs();
        if *timer <= 0.0 {
            diorama.status_toast = None;
        }
    }

    // Enter Diorama Edit Mode ONLY via the "Edit Menu Diorama" button in Settings (no accidental F10 trigger)
    if !diorama.editing
        && matches!(
            *menu_state.get(),
            MenuState::MainMenu | MenuState::Settings
        )
        && diorama.request_enter_edit
    {
        diorama.request_enter_edit = false;
        enter_diorama_edit_mode(
            &mut commands,
            &mut diorama,
            &mut next_state,
            player_items.game_mode.as_deref_mut(),
            player_items.hotbar.as_deref_mut(),
            player_items.inventory.as_deref_mut(),
            &mut player_q,
            &mut camera_q,
            app_font.as_deref(),
        );
        return;
    }

    if !diorama.editing {
        return;
    }

    // Ensure editor banner exists while in edit mode
    if banners.is_empty() && *menu_state.get() == MenuState::None {
        spawn_editor_banner(&mut commands, app_font.as_deref());
    }

    // F11: Save current camera viewpoint as Main Menu camera
    if keyboard.just_pressed(KeyCode::F11)
        && let Ok((cam_tf, _)) = camera_q.single()
    {
        let pos = cam_tf.translation;
        let look = pos + cam_tf.forward().as_vec3() * 10.0;
        diorama.data.camera_action_pos = pos.to_array();
        diorama.data.camera_action_look = look.to_array();
        diorama.data.camera_splash_pos = (pos + Vec3::new(1.2, 0.4, 0.2)).to_array();
        diorama.data.camera_splash_look = look.to_array();
        diorama.status_toast = Some(("Menu camera updated!".to_string(), 2.5));
    }

    // F12: Discard unsaved edits & return to Main Menu
    if keyboard.just_pressed(KeyCode::F12) {
        if let Some(ref mat) = editor_world.chunk_material {
            populate_world_with_diorama(
                &mut commands,
                &mut editor_world.world,
                &mut editor_world.registry,
                &mut editor_world.meshes,
                mat,
                &diorama.data,
            );
        }
        restore_diorama_player_items(&mut diorama, &mut player_items);
        diorama.editing = false;
        for e in &banners {
            commands.entity(e).despawn();
        }
        next_state.set(MenuState::MainMenu);
        return;
    }

    // F10: Save diorama to assets/scenes/menu_diorama.json & return to Main Menu!
    if keyboard.just_pressed(KeyCode::F10) {
        let mut data_clone = diorama.data.clone();
        match save_diorama_from_world(&editor_world.world, &mut data_clone) {
            Ok(count) => {
                info!("Saved menu diorama ({count} blocks) to {DIORAMA_PATH}");
                diorama.data = data_clone;
            }
            Err(err) => {
                warn!("Failed to save menu diorama: {err}");
            }
        }
        restore_diorama_player_items(&mut diorama, &mut player_items);
        diorama.editing = false;
        for e in &banners {
            commands.entity(e).despawn();
        }
        next_state.set(MenuState::MainMenu);
        return;
    }

    for mut txt in &mut banner_text {
        if let Some((ref msg, _)) = diorama.status_toast {
            txt.0 = format!("DIORAMA EDITOR  |  {msg}");
        } else {
            txt.0 = "DIORAMA EDITOR (Creative)  |  [F10] Save & Return  |  [F11] Set Camera  |  [F12] Exit Without Saving".to_string();
        }
    }
}

fn restore_diorama_player_items(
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
    if let (Some(saved_inv), Some(inv)) = (backup.inventory, player_items.inventory.as_deref_mut()) {
        *inv = saved_inv;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn enter_diorama_edit_mode(
    commands: &mut Commands,
    diorama: &mut MenuDioramaState,
    next_state: &mut NextState<MenuState>,
    mut game_mode: Option<&mut GameMode>,
    mut hotbar: Option<&mut Hotbar>,
    mut inventory: Option<&mut PlayerInventory>,
    player_q: &mut Query<(&mut Transform, &mut PlayerMotion), (With<Player>, Without<PlayerCamera>)>,
    camera_q: &mut Query<(&Transform, &mut PlayerCamera), Without<Player>>,
    app_font: Option<&AppFont>,
) {
    diorama.saved_backup = Some(DioramaEditorBackup {
        game_mode: game_mode.as_deref().copied(),
        hotbar: hotbar.as_deref().cloned(),
        inventory: inventory.as_deref().cloned(),
    });
    diorama.editing = true;
    if let Some(gm) = game_mode.as_deref_mut() {
        *gm = GameMode::Creative;
    }

    // Clear hotbar & inventory so the editor opens spotless and empty
    if let Some(hb) = hotbar.as_deref_mut() {
        hb.slots.fill(None);
        hb.counts.fill(0);
        hb.active_slot = 0;
    }
    if let Some(inv) = inventory.as_deref_mut() {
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

    spawn_editor_banner(commands, app_font);
    next_state.set(MenuState::None);
}

fn spawn_editor_banner(commands: &mut Commands, app_font: Option<&AppFont>) {
    let font = app_font
        .map(|f| FontSource::from(f.handle.clone()))
        .unwrap_or_default();
    commands
        .spawn((
            DioramaEditorBanner,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(14.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            bevy::picking::Pickable::IGNORE,
            ZIndex(150),
        ))
        .with_children(|wrap| {
            wrap.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(7.0)),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.06, 0.07, 0.10, 0.90)),
                BorderColor::all(palette::ACCENT_LINE),
            ))
            .with_children(|pill| {
                pill.spawn((
                    DioramaEditorStatusText,
                    Text::new(
                        "DIORAMA EDITOR (Creative)  |  [F10] Save & Return  |  [F11] Set Camera  |  [F12] Exit Without Saving",
                    ),
                    TextFont {
                        font,
                        font_size: FontSize::Px(13.0),
                        ..default()
                    },
                    TextColor(palette::ACCENT_LINE),
                    text_shadow_default(),
                ));
            });
        });
}
