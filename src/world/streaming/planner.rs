use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
};

use crate::{
    generation::TerrainGenerator,
    meshing::{ChunkLod, ChunkMeshRegistry, LodMeshRegistry},
    player::Player,
    world::{
        CHUNK_SIZE, VOXEL_SIZE, VoxelWorld,
        streaming::{
            ChunkStreamingQueues,
            manager::{
                ChunkGenerationTask, ChunkStreamingSettings, ChunkStreamingState, LodMeshingTask,
                WORLD_MAX_CHUNK_Y, WORLD_MIN_CHUNK_Y,
            },
        },
    },
};

pub fn display_world_overlaps_column(block_lab_mode: bool, cx: i32, cz: i32, ext: i32) -> bool {
    if !block_lab_mode {
        return true;
    }
    use crate::generation::generator::chunk_fill::{
        DISPLAY_WORLD_CHUNK_MAX_X, DISPLAY_WORLD_CHUNK_MAX_Z, DISPLAY_WORLD_CHUNK_MIN_X,
        DISPLAY_WORLD_CHUNK_MIN_Z,
    };
    cx + ext > DISPLAY_WORLD_CHUNK_MIN_X
        && cx <= DISPLAY_WORLD_CHUNK_MAX_X
        && cz + ext > DISPLAY_WORLD_CHUNK_MIN_Z
        && cz <= DISPLAY_WORLD_CHUNK_MAX_Z
}

pub fn is_subcolumn_covered_by_other_lod(
    sub: IVec2,
    current_lod: ChunkLod,
    desired_lod: &HashMap<IVec2, ChunkLod>,
    lod_registry: &LodMeshRegistry,
) -> bool {
    let candidates = [
        (sub, ChunkLod::Lod1),
        (IVec2::new(sub.x & !1, sub.y & !1), ChunkLod::Lod2),
        (IVec2::new(sub.x & !3, sub.y & !3), ChunkLod::Lod3),
    ];
    for (key, tier) in candidates {
        if tier != current_lod
            && desired_lod.get(&key) == Some(&tier)
            && lod_registry.get_lod(&key) == Some(tier)
        {
            return true;
        }
    }
    false
}

#[allow(clippy::too_many_arguments)]
pub fn is_lod_entry_covered(
    coord: IVec2,
    current_lod: ChunkLod,
    block_lab_mode: bool,
    desired_lod: &HashMap<IVec2, ChunkLod>,
    state: Option<&ChunkStreamingState>,
    world: &VoxelWorld,
    mesh_registry: &ChunkMeshRegistry,
    lod_registry: &LodMeshRegistry,
    queues: Option<&ChunkStreamingQueues>,
    active_meshing_cols: Option<&HashSet<IVec2>>,
) -> bool {
    let ext = current_lod.chunk_extent();
    for oz in 0..ext {
        for ox in 0..ext {
            let sub = coord + IVec2::new(ox, oz);
            if !display_world_overlaps_column(block_lab_mode, sub.x, sub.y, 1) {
                continue;
            }
            let covered_by_real = crate::meshing::async_mesher::is_column_fully_meshed(
                sub,
                state,
                world,
                mesh_registry,
                queues,
                active_meshing_cols,
            );
            let covered_by_other =
                is_subcolumn_covered_by_other_lod(sub, current_lod, desired_lod, lod_registry);
            if !covered_by_real && !covered_by_other {
                return false;
            }
        }
    }
    true
}

#[allow(clippy::too_many_arguments)]
pub fn plan_chunk_streaming(
    player: Single<&Transform, With<Player>>,
    camera: Option<Single<&Transform, (With<Camera3d>, With<crate::player::PlayerCamera>)>>,
    settings: Res<ChunkStreamingSettings>,
    terrain_generator: Res<TerrainGenerator>,
    mut state: ResMut<ChunkStreamingState>,
    world: Res<VoxelWorld>,
    mesh_registry: Res<ChunkMeshRegistry>,
    generation_tasks: Query<&ChunkGenerationTask>,
    meshing_tasks: Query<&crate::meshing::ChunkMeshingTask>,
    lod_tasks: Query<&LodMeshingTask>,
    lod_registry: Res<LodMeshRegistry>,
    modifications: Option<Res<crate::world::WorldModificationStore>>,
    mut queues: ResMut<ChunkStreamingQueues>,
    mut scratch: Local<StreamingPlannerScratch>,
) {
    let player_chunk = player_chunk_coordinate(player.translation);
    let current_fwd = camera
        .as_ref()
        .map(|c| {
            let f = c.forward();
            Vec2::new(f.x, f.z).normalize_or_zero()
        })
        .unwrap_or(Vec2::ZERO);

    let prev_player_chunk = state.last_player_chunk;
    let moved_chunk = prev_player_chunk != Some(player_chunk);
    let camera_turned = state.last_camera_fwd.is_some_and(|last| {
        current_fwd != Vec2::ZERO && current_fwd.dot(last) < 0.95 // ~18 degrees turn
    });

    // Only replan when settings change, the player crosses a chunk boundary, or the camera turns
    // while queues still have work. Do NOT trigger on `mesh_registry.is_changed()` — `collect_meshing_tasks`
    // already removes covered LOD1 columns immediately when surface chunks finish meshing.
    let mods_changed = modifications.as_ref().is_some_and(|m| m.is_changed());
    let needs_full_replan = settings.is_changed() || moved_chunk || mods_changed;
    if !needs_full_replan
        && (!camera_turned || (queues.load.is_empty() && queues.lod_load.is_empty()))
    {
        return;
    }

    state.last_camera_fwd = Some(current_fwd);
    let center_2d = IVec2::new(player_chunk.x, player_chunk.z);

    // Fast path: when only the camera turned (no chunk crossing or settings change),
    // re-prioritize the existing load queues in-place without rebuilding desired_chunks / LOD maps.
    if !needs_full_replan {
        if !queues.load.is_empty() {
            queues.load.make_contiguous().sort_by_key(|coordinate| {
                let delta = *coordinate - player_chunk;
                let dist_sq = (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z) as f32;
                let weight = if dist_sq <= 2.25 || current_fwd == Vec2::ZERO {
                    1.0
                } else {
                    let dir = Vec2::new(delta.x as f32, delta.z as f32).normalize_or_zero();
                    let dot = dir.dot(current_fwd);
                    (1.0 - 0.6 * dot).max(0.2)
                };
                (dist_sq * weight * 1000.0) as i64
            });
        }
        if !queues.lod_load.is_empty() {
            queues
                .lod_load
                .make_contiguous()
                .sort_by_key(|(coord, lod)| {
                    let half_ext = (lod.chunk_extent() as f32 - 1.0) * 0.5;
                    let col_f = Vec2::new(coord.x as f32 + half_ext, coord.y as f32 + half_ext);
                    let center_f = Vec2::new(center_2d.x as f32, center_2d.y as f32);
                    let delta = col_f - center_f;
                    let dist = delta.length();
                    let weight = if dist <= 1.5 || current_fwd == Vec2::ZERO {
                        1.0
                    } else {
                        let dir = delta.normalize_or_zero();
                        let dot = dir.dot(current_fwd);
                        (1.0 - 0.6 * dot).max(0.2)
                    };
                    (dist * weight * 1000.0) as i64
                });
        }
        return;
    }

    state.last_player_chunk = Some(player_chunk);

    if state.column_height_cache.len() > 8192 {
        let keep_r = settings.render_distance + settings.lod_render_distance + 12;
        state.column_height_cache.retain(|col, _| {
            (col.x - player_chunk.x)
                .abs()
                .max((col.y - player_chunk.z).abs())
                <= keep_r
        });
        if state.column_height_cache.len() > 8192 {
            state.column_height_cache.clear();
        }
    }

    state.desired_chunks = desired_chunk_coordinates_cached(
        player_chunk,
        settings.render_distance,
        &terrain_generator,
        &mut state.column_height_cache,
    );

    // Upgrade procedural grass LOD ONLY when a surface grass chunk newly enters the close hero ring
    // (d <= 2 from d > 2), avoiding full-chunk opaque/transparent/shadow remesh thrashing on every step.
    if moved_chunk && let Some(prev) = prev_player_chunk {
        for (&coord, chunk) in world.iter_chunks() {
            let d_now = (coord.x - player_chunk.x)
                .abs()
                .max((coord.z - player_chunk.z).abs());
            if d_now > 2 {
                continue;
            }
            let d_prev = (coord.x - prev.x).abs().max((coord.z - prev.z).abs());
            if d_prev <= 2 {
                continue;
            }
            if chunk.is_subterranean() || !chunk.has_any_grass_turf() {
                continue;
            }
            if !state.desired_chunks.contains(&coord) {
                continue;
            }
            queues.enqueue_remesh(coord);
        }
    }

    let scratch = &mut *scratch;
    scratch.generating_chunks.clear();
    scratch
        .generating_chunks
        .extend(generation_tasks.iter().map(|task| task.coordinate));

    scratch.chunks_to_load.clear();
    scratch.chunks_to_load.extend(
        state
            .desired_chunks
            .iter()
            .filter(|coordinate| {
                !world.contains_chunk(**coordinate)
                    && !scratch.generating_chunks.contains(*coordinate)
            })
            .copied(),
    );

    scratch.chunks_to_unload.clear();
    scratch.chunks_to_unload.extend(
        world
            .iter_chunks()
            .map(|(&coordinate, _)| coordinate)
            .filter(|coord| !state.desired_chunks.contains(coord)),
    );

    // View-cone forward weighting: chunks in player's forward view cone get up to 2.5x priority
    scratch.chunks_to_load.sort_by_key(|coordinate| {
        let delta = *coordinate - player_chunk;
        let dist_sq = (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z) as f32;
        let weight = if dist_sq <= 2.25 || current_fwd == Vec2::ZERO {
            1.0
        } else {
            let dir = Vec2::new(delta.x as f32, delta.z as f32).normalize_or_zero();
            let dot = dir.dot(current_fwd);
            (1.0 - 0.6 * dot).max(0.2)
        };
        (dist_sq * weight * 1000.0) as i64
    });

    scratch.chunks_to_unload.sort_by_key(|coordinate| {
        std::cmp::Reverse(chunk_distance_squared(*coordinate, player_chunk))
    });

    queues.load.clear();
    queues.load.extend(scratch.chunks_to_load.iter().copied());

    queues.unload.clear();
    queues
        .unload
        .extend(scratch.chunks_to_unload.iter().copied());

    // Dynamic Hierarchical Horizon LOD Column Planning:
    // - Lod1: 1x1m crisp blocks (1x1 chunk) covering near horizon + unmeshed real columns
    // - Lod2: 2x2m blocks (2x2 super-chunks) covering mid horizon
    // - Lod3: 4x4m blocks (4x4 super-chunks) covering far horizon
    let mut desired_lod: HashMap<IVec2, ChunkLod> =
        HashMap::with_capacity(state.desired_lod_columns.len().max(256));

    scratch.active_meshing_cols.clear();
    if settings.lod_render_distance > 0 {
        scratch.active_meshing_cols.extend(
            meshing_tasks
                .iter()
                .map(|t| IVec2::new(t.coordinate.x, t.coordinate.z)),
        );
    }
    let active_meshing_cols = &scratch.active_meshing_cols;

    if settings.lod_render_distance > 0 {
        let lod_dist_f = settings.lod_render_distance as f32;
        let total_r = settings.render_distance + settings.lod_render_distance;
        let r_real = settings.render_distance as f32;
        let lod1_extra = (lod_dist_f * 0.35).clamp(4.0, 12.0).min(lod_dist_f);
        let r_lod1 = r_real + lod1_extra;
        let lod2_extra = (lod_dist_f * 0.72).max(lod1_extra + 4.0).min(lod_dist_f);
        let r_lod2 = r_real + lod2_extra;

        let r_real_sq = r_real * r_real;
        let r_lod1_sq = r_lod1 * r_lod1;
        let r_lod2_sq = r_lod2 * r_lod2;
        let total_r_sq = (total_r * total_r) as f32;

        let min_macro_x = (center_2d.x - total_r) & !3;
        let max_macro_x = (center_2d.x + total_r) & !3;
        let min_macro_z = (center_2d.y - total_r) & !3;
        let max_macro_z = (center_2d.y + total_r) & !3;

        let block_lab_mode = terrain_generator.block_lab_mode;

        let mut mz = min_macro_z;
        while mz <= max_macro_z {
            let mut mx = min_macro_x;
            while mx <= max_macro_x {
                if !display_world_overlaps_column(block_lab_mode, mx, mz, 4) {
                    mx += 4;
                    continue;
                }
                let mut any_in_total = false;
                let mut any_inside_lod2 = false;

                for oz in 0..4 {
                    for ox in 0..4 {
                        let delta = IVec2::new(mx + ox, mz + oz) - center_2d;
                        let dist_sq = (delta.x * delta.x + delta.y * delta.y) as f32;
                        if dist_sq <= total_r_sq {
                            any_in_total = true;
                        }
                        if dist_sq <= r_lod2_sq {
                            any_inside_lod2 = true;
                        }
                    }
                }

                if !any_in_total {
                    mx += 4;
                    continue;
                }

                if !any_inside_lod2 {
                    desired_lod.insert(IVec2::new(mx, mz), ChunkLod::Lod3);
                    mx += 4;
                    continue;
                }

                // Split 4x4 block into 2x2 super-chunks (Lod2 or further split to 1x1 Lod1)
                for sz_off in [0, 2] {
                    for sx_off in [0, 2] {
                        let sx = mx + sx_off;
                        let sz = mz + sz_off;
                        if !display_world_overlaps_column(block_lab_mode, sx, sz, 2) {
                            continue;
                        }
                        let mut sub_in_total = false;
                        let mut any_inside_lod1 = false;

                        for oz in 0..2 {
                            for ox in 0..2 {
                                let delta = IVec2::new(sx + ox, sz + oz) - center_2d;
                                let dist_sq = (delta.x * delta.x + delta.y * delta.y) as f32;
                                if dist_sq <= total_r_sq {
                                    sub_in_total = true;
                                }
                                if dist_sq <= r_lod1_sq {
                                    any_inside_lod1 = true;
                                }
                            }
                        }

                        if !sub_in_total {
                            continue;
                        }

                        if !any_inside_lod1 {
                            desired_lod.insert(IVec2::new(sx, sz), ChunkLod::Lod2);
                        } else {
                            for oz in 0..2 {
                                for ox in 0..2 {
                                    let col = IVec2::new(sx + ox, sz + oz);
                                    if !display_world_overlaps_column(
                                        block_lab_mode,
                                        col.x,
                                        col.y,
                                        1,
                                    ) {
                                        continue;
                                    }
                                    let delta = col - center_2d;
                                    let dist_sq = (delta.x * delta.x + delta.y * delta.y) as f32;
                                    if dist_sq <= r_real_sq {
                                        // NEVER spawn a new Lod1 on top of a column that already has a real surface mesh!
                                        // Only keep/request Lod1 inside render_distance while the column has no real mesh yet.
                                        if !mesh_registry.has_column_surface_mesh(col) {
                                            desired_lod.insert(col, ChunkLod::Lod1);
                                        }
                                    } else if dist_sq <= total_r_sq {
                                        desired_lod.insert(col, ChunkLod::Lod1);
                                    }
                                }
                            }
                        }
                    }
                }

                mx += 4;
            }
            mz += 4;
        }
    }

    // LOD columns to unload:
    // - Always unload LODs that are outside the total horizon radius (no longer desired anywhere).
    // - For LODs inside the horizon whose tier changed (e.g. Lod2 -> Lod1 or Lod1 -> real chunks),
    //   only unload once ALL sub-columns are already covered by real surface meshes or replacement LODs,
    //   preventing transient blue sky holes while flying fast.
    let total_r = settings.render_distance + settings.lod_render_distance;
    let total_r_sq = (total_r * total_r) as f32;
    scratch.lod_to_unload.clear();
    for coord in lod_registry.iter_coordinates() {
        let Some(current_lod) = lod_registry.get_lod(coord) else {
            continue;
        };
        let desired = desired_lod.get(coord).copied();
        if desired == Some(current_lod) {
            continue;
        }

        let ext = current_lod.chunk_extent();
        let mut any_in_radius = false;
        for oz in 0..ext {
            for ox in 0..ext {
                let sub = *coord + IVec2::new(ox, oz);
                let delta = sub - center_2d;
                if (delta.x * delta.x + delta.y * delta.y) as f32 <= total_r_sq {
                    any_in_radius = true;
                    break;
                }
            }
            if any_in_radius {
                break;
            }
        }

        if !any_in_radius
            || is_lod_entry_covered(
                *coord,
                current_lod,
                terrain_generator.block_lab_mode,
                &desired_lod,
                Some(&state),
                &world,
                &mesh_registry,
                &lod_registry,
                Some(&queues),
                Some(active_meshing_cols),
            )
        {
            scratch.lod_to_unload.push(*coord);
        }
    }

    queues.lod_unload.clear();
    queues
        .lod_unload
        .extend(scratch.lod_to_unload.iter().copied());

    // LOD columns to load (including columns whose player-edit revision changed)
    scratch.active_lod.clear();
    scratch.active_lod.extend(
        lod_tasks
            .iter()
            .map(|task| (task.coordinate, (task.lod, task.mod_revision))),
    );

    scratch.lod_to_load.clear();
    scratch.lod_to_load.extend(
        desired_lod
            .iter()
            .filter(|(coord, lod)| {
                let mod_rev = modifications
                    .as_ref()
                    .map_or(0, |m| m.region_revision(**coord, lod.chunk_extent()));
                let up_to_date = lod_registry.get_lod(coord) == Some(**lod)
                    && lod_registry.get_mod_revision(coord) == mod_rev;
                let in_flight = scratch.active_lod.get(*coord) == Some(&(**lod, mod_rev));
                !up_to_date && !in_flight
            })
            .map(|(&coord, &lod)| (coord, lod)),
    );

    scratch.lod_to_load.sort_by_key(|(coord, lod)| {
        let half_ext = (lod.chunk_extent() as f32 - 1.0) * 0.5;
        let offset = Vec2::splat(half_ext);
        let col_f = Vec2::new(coord.x as f32 + offset.x, coord.y as f32 + offset.y);
        let center_f = Vec2::new(center_2d.x as f32, center_2d.y as f32);
        let delta = col_f - center_f;
        let dist = delta.length();
        let weight = if dist <= 1.5 || current_fwd == Vec2::ZERO {
            1.0
        } else {
            let dir = delta.normalize_or_zero();
            let dot = dir.dot(current_fwd);
            (1.0 - 0.6 * dot).max(0.2)
        };
        (dist * weight * 1000.0) as i64
    });

    queues.lod_load.clear();
    queues.lod_load.extend(scratch.lod_to_load.iter().copied());

    state.desired_lod_columns = desired_lod;
}

#[derive(Default)]
pub struct StreamingPlannerScratch {
    generating_chunks: HashSet<IVec3>,
    chunks_to_load: Vec<IVec3>,
    chunks_to_unload: Vec<IVec3>,
    active_meshing_cols: HashSet<IVec2>,
    lod_to_unload: Vec<IVec2>,
    active_lod: HashMap<IVec2, (ChunkLod, u64)>,
    lod_to_load: Vec<(IVec2, ChunkLod)>,
}

pub fn player_chunk_coordinate(player_position: Vec3) -> IVec3 {
    let player_voxel = IVec3::new(
        (player_position.x / VOXEL_SIZE).floor() as i32,
        (player_position.y / VOXEL_SIZE).floor() as i32,
        (player_position.z / VOXEL_SIZE).floor() as i32,
    );

    let (chunk_coordinate, _) = VoxelWorld::world_voxel_to_chunk(player_voxel);
    chunk_coordinate
}

pub fn desired_chunk_coordinates(
    center: IVec3,
    render_distance: i32,
    generator: &TerrainGenerator,
) -> HashSet<IVec3> {
    let mut cache = HashMap::new();
    desired_chunk_coordinates_cached(center, render_distance, generator, &mut cache)
}

pub fn desired_chunk_coordinates_cached(
    center: IVec3,
    render_distance: i32,
    generator: &TerrainGenerator,
    height_cache: &mut HashMap<IVec2, (i32, i32)>,
) -> HashSet<IVec3> {
    let radius_squared = render_distance * render_distance;

    let diameter = (render_distance * 2 + 1) as usize;
    let est_cols = diameter * diameter;
    let est_chunks = (est_cols * 6).max(32);
    let mut chunks = HashSet::with_capacity(est_chunks);

    let max_y = (center.y + render_distance).min(WORLD_MAX_CHUNK_Y);

    for z in -render_distance..=render_distance {
        for x in -render_distance..=render_distance {
            let horizontal_dist_sq = x * x + z * z;
            if horizontal_dist_sq > radius_squared {
                continue;
            }

            let col_chunk_x = center.x + x;
            let col_chunk_z = center.z + z;
            let (est_min_chunk_y, est_max_chunk_y) = *height_cache
                .entry(IVec2::new(col_chunk_x, col_chunk_z))
                .or_insert_with(|| {
                    let (min_h, max_h) =
                        generator.estimate_chunk_height_bounds(col_chunk_x, col_chunk_z);
                    (
                        min_h.div_euclid(CHUNK_SIZE as i32),
                        max_h.div_euclid(CHUNK_SIZE as i32),
                    )
                });

            let (col_min_y, col_max_y) = if horizontal_dist_sq <= 16 {
                // Near player: load deeper for caves & ravines the player can enter
                let min_y = (center.y - 4)
                    .min(est_min_chunk_y - 1)
                    .max(WORLD_MIN_CHUNK_Y);
                let max_y_col = (est_max_chunk_y + 1).max(center.y + 2).min(max_y);
                (min_y, max_y_col)
            } else {
                // Distant columns: only load the visible surface terrain envelope
                let min_y = (est_min_chunk_y - 1).max(WORLD_MIN_CHUNK_Y);
                let max_y_col = (est_max_chunk_y + 1).min(max_y);
                (min_y, max_y_col)
            };

            for y in col_min_y..=col_max_y {
                chunks.insert(IVec3::new(col_chunk_x, y, col_chunk_z));
            }
        }
    }

    chunks
}

pub fn chunk_distance_squared(a: IVec3, b: IVec3) -> i32 {
    let delta = a - b;
    delta.x * delta.x + delta.y * delta.y + delta.z * delta.z
}
