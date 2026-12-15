use super::*;
use std::sync::Arc;

use bevy::prelude::*;

use crate::{
    environment::EnvironmentState,
    generation::{BiomeType, LaboratoryWorldMap, TerrainGenerator},
    meshing::{ChunkMaterial, ChunkMeshRegistry, sync_chunk_render},
    simulation::{VoxelLightRegistry, lighting::LightState},
    world::{BlockShape, CHUNK_SIZE, Chunk, Voxel, VoxelWorld, WorldSession},
};

use super::super::MenuState;

/// Generates a lush, dense **Verdant Woods** forest diorama directly from the real
/// `TerrainGenerator` + `LaboratoryWorldMap` biome generator (towering multi-species trees,
/// giant mushrooms, wildflowers, ferns, mossy terrain, and procedural grass blades),
/// then carves a cozy central campfire clearing with a lit campfire and oak log slab bench.
pub(super) fn build_default_campfire_diorama() -> MenuDioramaData {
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
    for (px, pz) in [(1, 3), (2, 3), (2, 4), (3, 4), (1, 4), (2, 5), (3, 5)] {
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
                let v = temp_world
                    .get_voxel(IVec3::new(tx, y, tz))
                    .unwrap_or(Voxel::Air);
                if v.has_grass_turf() || v == Voxel::LoamDirt {
                    surf_y = Some(y);
                    break;
                }
            }
            let Some(ty) = surf_y else { continue };
            // Skip if a trunk/tree is already here
            if temp_world
                .get_voxel(IVec3::new(tx, ty + 2, tz))
                .unwrap_or(Voxel::Air)
                != Voxel::Air
            {
                continue;
            }
            let is_pine = !hash.is_multiple_of(3);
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
            let v = temp_world
                .get_voxel(IVec3::new(lx, y, lz))
                .unwrap_or(Voxel::Air);
            if v.is_solid_opaque()
                && !matches!(
                    v,
                    Voxel::OakLog
                        | Voxel::PineLog
                        | Voxel::BirchLog
                        | Voxel::OakLeaves
                        | Voxel::PineLeaves
                        | Voxel::BirchLeaves
                )
            {
                surf_y = y;
                break;
            }
        }
        let h_var = ((bx.wrapping_mul(31) ^ bz.wrapping_mul(17)) & 3) % 3;
        let top_y = (surf_y + 8 + h_var).min(62);
        for y in surf_y..=top_y {
            temp_world.set_voxel(IVec3::new(bx, y, bz), Voxel::Basalt);
            if temp_world
                .get_voxel(IVec3::new(lx, y, lz))
                .unwrap_or(Voxel::Air)
                == Voxel::Air
            {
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

pub(super) fn populate_world_with_diorama(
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
pub(super) fn sync_diorama_lifecycle(
    mut commands: Commands,
    menu_state: Res<State<MenuState>>,
    world_session: Option<Res<WorldSession>>,
    loading_purpose: Option<Res<super::super::loading::LoadingPurpose>>,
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
        && loading_purpose
            .is_some_and(|p| *p == super::super::loading::LoadingPurpose::ReturningToMainMenu);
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
