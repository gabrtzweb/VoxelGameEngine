use bevy::{
    platform::collections::HashSet,
    prelude::*,
    tasks::{AsyncComputeTaskPool, Task, futures::check_ready},
};

use super::{
    culling::CaveCullingState,
    greedy::{ChunkMesher, ChunkMeshes},
    pipeline::{
        ChunkMaterial, ChunkMeshRegistry, LodMeshRegistry, apply_chunk_mesh, remove_chunk_render,
        remove_lod_render, setup_chunk_material, sync_voxel_shader_settings,
    },
};
use crate::world::{
    Chunk, ChunkHomogeneity, ChunkNeighborhood, NEIGHBOR_DIRECTIONS, VoxelWorld,
    streaming::{ChunkStreamingQueues, ChunkStreamingSettings, ChunkStreamingState},
};

const DEFAULT_MAX_MESHING_TASKS_IN_FLIGHT: usize = 16;
const DEFAULT_MAX_MESHING_TASKS_STARTED_PER_FRAME: usize = 8;

#[derive(Component)]
pub struct ChunkMeshingTask {
    pub coordinate: IVec3,
    pub task: Task<CompletedChunkMesh>,
}

pub struct CompletedChunkMesh {
    pub coordinate: IVec3,
    pub meshes: ChunkMeshes,
    pub is_subterranean: bool,
}

pub struct AsyncMesherPlugin;

impl Plugin for AsyncMesherPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ChunkMeshRegistry>()
            .add_systems(
                Startup,
                setup_chunk_material
                    .after(crate::environment::foliage::setup_grass_materials),
            )
            .add_systems(Update, sync_voxel_shader_settings)
            .add_systems(
                PostUpdate,
                (collect_meshing_tasks, start_meshing_tasks).chain().run_if(
                    |session: Option<Res<crate::world::WorldSession>>,
                     diorama: Option<Res<crate::menu::diorama::MenuDioramaState>>| {
                        session.is_none_or(|s| s.is_active)
                            || diorama.is_some_and(|d| d.loaded)
                    },
                ),
            );
    }
}

pub fn start_meshing_tasks(
    mut commands: Commands,
    active_tasks: Query<&ChunkMeshingTask>,
    mut queues: ResMut<ChunkStreamingQueues>,
    world: Res<VoxelWorld>,
    material: Res<ChunkMaterial>,
    mut registry: ResMut<ChunkMeshRegistry>,
    mut meshes: ResMut<Assets<Mesh>>,
    streaming_settings: Option<Res<ChunkStreamingSettings>>,
    streaming_state: Option<Res<ChunkStreamingState>>,
    world_session: Option<Res<crate::world::WorldSession>>,
    menu_state: Option<Res<State<crate::menu::MenuState>>>,
    mut scratch: Local<(HashSet<IVec3>, Vec<IVec3>)>,
) {
    let is_loading = menu_state.is_some_and(|s| *s.get() == crate::menu::MenuState::Loading);
    let max_in_flight = if is_loading {
        64
    } else {
        streaming_settings
            .as_ref()
            .map(|s| s.max_meshing_tasks_in_flight)
            .unwrap_or(DEFAULT_MAX_MESHING_TASKS_IN_FLIGHT)
    };
    let max_started = if is_loading {
        32
    } else {
        streaming_settings
            .as_ref()
            .map(|s| s.max_meshing_tasks_started_per_frame)
            .unwrap_or(DEFAULT_MAX_MESHING_TASKS_STARTED_PER_FRAME)
    };

    let active_count = active_tasks.iter().count();
    if active_count >= max_in_flight {
        return;
    }

    let (in_flight, deferred) = &mut *scratch;
    in_flight.clear();
    in_flight.extend(active_tasks.iter().map(|t| t.coordinate));
    let available_slots = (max_in_flight - active_count).min(max_started);

    let pool = AsyncComputeTaskPool::get();
    let mut started = 0;
    deferred.clear();

    while started < available_slots {
        let Some(coordinate) = queues.remesh.pop_front() else {
            break;
        };

        if in_flight.contains(&coordinate) {
            deferred.push(coordinate);
            continue;
        }

        if !queues.remesh_set.remove(&coordinate) {
            continue;
        }

        if world_session.as_ref().is_some_and(|s| s.is_active)
            && let Some(ref state) = streaming_state
            && !state.desired_chunks.is_empty()
            && !state.desired_chunks.contains(&coordinate)
        {
            continue;
        }

        let Some(chunk) = world.get_chunk(coordinate) else {
            continue;
        };

        // Early skip 1: completely empty chunk (100% Air) has no geometry.
        if chunk.homogeneity() == ChunkHomogeneity::Empty {
            if registry.contains(&coordinate) {
                remove_chunk_render(&mut commands, coordinate, &mut registry, &mut meshes);
            }
            continue;
        }

        // Early skip 2: 100% solid chunk surrounded on all 6 faces by solid opaque chunks has zero exposed faces.
        if chunk.is_fully_solid_opaque() {
            let all_neighbors_solid = NEIGHBOR_DIRECTIONS.iter().all(|&dir| {
                world
                    .get_chunk(coordinate + dir)
                    .is_some_and(Chunk::is_fully_solid_opaque)
            });
            if all_neighbors_solid {
                if registry.contains(&coordinate) {
                    remove_chunk_render(&mut commands, coordinate, &mut registry, &mut meshes);
                }
                continue;
            }
        }

        let is_subterranean = chunk.is_subterranean();
        let neighborhood = ChunkNeighborhood::new(&world, coordinate);
        let textures = material.texture_registry.clone();
        let p_chunk = streaming_state.as_ref().and_then(|s| s.last_player_chunk);

        let task = pool.spawn(async move {
            let meshes =
                ChunkMesher::build_meshes_with_lod(&neighborhood, coordinate, &textures, p_chunk);
            CompletedChunkMesh {
                coordinate,
                meshes,
                is_subterranean,
            }
        });

        commands.spawn(ChunkMeshingTask { coordinate, task });
        started += 1;
    }

    for coord in deferred.drain(..).rev() {
        queues.remesh.push_front(coord);
    }
}

const DEFAULT_CHUNK_MESH_UPLOADS_PER_FRAME: usize = 12;

pub fn collect_meshing_tasks(
    mut commands: Commands,
    mut tasks: Query<(Entity, &mut ChunkMeshingTask)>,
    world: Res<VoxelWorld>,
    mut material: ResMut<ChunkMaterial>,
    grass_handle: Option<Res<crate::environment::foliage::GrassMaterialHandle>>,
    culling_state: Option<Res<CaveCullingState>>,
    mut registry: ResMut<ChunkMeshRegistry>,
    mut lod_registry: ResMut<LodMeshRegistry>,
    mut meshes: ResMut<Assets<Mesh>>,
    streaming_settings: Option<Res<ChunkStreamingSettings>>,
    streaming_state: Option<Res<ChunkStreamingState>>,
    streaming_queues: Option<Res<ChunkStreamingQueues>>,
    terrain_generator: Option<Res<crate::generation::TerrainGenerator>>,
    menu_state: Option<Res<State<crate::menu::MenuState>>>,
    time: Option<Res<Time>>,
    mut scratch: Local<(Vec<IVec3>, Vec<IVec2>, HashSet<IVec2>)>,
) {
    let block_lab_mode = terrain_generator
        .as_deref()
        .is_some_and(|g| g.block_lab_mode);
    if material.grass.is_none()
        && let Some(ref grass_h) = grass_handle
    {
        material.grass = Some(grass_h.material.clone());
    }

    let is_loading = menu_state.is_some_and(|s| *s.get() == crate::menu::MenuState::Loading);
    let base_budget = if is_loading {
        48
    } else {
        streaming_settings
            .as_ref()
            .map(|s| s.mesh_upload_budget)
            .unwrap_or(DEFAULT_CHUNK_MESH_UPLOADS_PER_FRAME)
    };

    let upload_budget = if is_loading {
        base_budget
    } else {
        let dt = time.as_ref().map(|t| t.delta_secs()).unwrap_or(0.016);
        let target_frame_time = 1.0 / 120.0;
        let fps_multiplier = (target_frame_time / dt.max(0.001)).clamp(0.4, 1.0);
        // Cap active-gameplay uploads to prevent VRAM allocate_and_free_meshes spikes while staying snappy in flight
        ((base_budget.min(12) as f32 * fps_multiplier).round() as usize).clamp(4, 12)
    };

    let start_time = std::time::Instant::now();
    let max_frame_budget = std::time::Duration::from_micros(2000);
    let mut uploaded = 0;
    let (finished_coords, candidate_lod_columns, active_meshing_cols) = &mut *scratch;
    finished_coords.clear();
    candidate_lod_columns.clear();

    for (entity, mut meshing_task) in &mut tasks {
        if uploaded >= upload_budget
            || (!is_loading && uploaded > 0 && start_time.elapsed() >= max_frame_budget)
        {
            break;
        }

        let Some(completed) = check_ready(&mut meshing_task.task) else {
            continue;
        };

        commands.entity(entity).try_despawn();
        finished_coords.push(completed.coordinate);

        if world.get_chunk(completed.coordinate).is_none() {
            remove_chunk_render(
                &mut commands,
                completed.coordinate,
                &mut registry,
                &mut meshes,
            );
            continue;
        }

        uploaded += 1;

        let has_mesh = completed.meshes.opaque.is_some()
            || completed.meshes.transparent.is_some()
            || completed.meshes.glass.is_some()
            || completed.meshes.glass_colored.is_some()
            || completed.meshes.tinted_glass_shadow.is_some()
            || completed.meshes.grass.is_some();

        apply_chunk_mesh(
            &mut commands,
            completed.coordinate,
            completed.meshes,
            completed.is_subterranean,
            culling_state.as_deref(),
            &mut registry,
            &mut meshes,
            &material,
        );

        let column = IVec2::new(completed.coordinate.x, completed.coordinate.z);
        if has_mesh || !completed.is_subterranean {
            if lod_registry.contains(&column) && !candidate_lod_columns.contains(&column) {
                candidate_lod_columns.push(column);
            }
            let p2 = IVec2::new(column.x & !1, column.y & !1);
            if lod_registry.get_lod(&p2) == Some(crate::meshing::ChunkLod::Lod2)
                && !candidate_lod_columns.contains(&p2)
            {
                candidate_lod_columns.push(p2);
            }
            let p3 = IVec2::new(column.x & !3, column.y & !3);
            if lod_registry.get_lod(&p3) == Some(crate::meshing::ChunkLod::Lod3)
                && !candidate_lod_columns.contains(&p3)
            {
                candidate_lod_columns.push(p3);
            }
        }
    }

    // Clean up distant LOD meshes once every desired vertical chunk in that column is generated,
    // not queued for remesh, and has no in-flight meshing task remaining.
    if !candidate_lod_columns.is_empty() {
        active_meshing_cols.clear();
        for (_, task) in tasks.iter() {
            if !finished_coords.contains(&task.coordinate) {
                active_meshing_cols.insert(IVec2::new(task.coordinate.x, task.coordinate.z));
            }
        }
        for &lod_coord in candidate_lod_columns.iter() {
            let Some(cur_lod) = lod_registry.get_lod(&lod_coord) else {
                continue;
            };
            let should_remove = match cur_lod {
                crate::meshing::ChunkLod::Lod1 => is_column_fully_meshed(
                    lod_coord,
                    streaming_state.as_deref(),
                    &world,
                    &registry,
                    streaming_queues.as_deref(),
                    Some(active_meshing_cols),
                ),
                crate::meshing::ChunkLod::Lod2 | crate::meshing::ChunkLod::Lod3 => {
                    let ext = cur_lod.chunk_extent();
                    let mut all_real = true;
                    let mut any_in_bounds = false;
                    for oz in 0..ext {
                        for ox in 0..ext {
                            let sub = lod_coord + IVec2::new(ox, oz);
                            if !crate::world::streaming::planner::display_world_overlaps_column(
                                block_lab_mode,
                                sub.x,
                                sub.y,
                                1,
                            ) {
                                continue;
                            }
                            any_in_bounds = true;
                            if !is_column_fully_meshed(
                                sub,
                                streaming_state.as_deref(),
                                &world,
                                &registry,
                                streaming_queues.as_deref(),
                                Some(active_meshing_cols),
                            ) {
                                all_real = false;
                                break;
                            }
                        }
                        if !all_real {
                            break;
                        }
                    }
                    (any_in_bounds && all_real)
                        || streaming_state.as_deref().is_some_and(|st| {
                            st.desired_lod_columns.get(&lod_coord) != Some(&cur_lod)
                                && crate::world::streaming::planner::is_lod_entry_covered(
                                    lod_coord,
                                    cur_lod,
                                    block_lab_mode,
                                    &st.desired_lod_columns,
                                    Some(st),
                                    &world,
                                    &registry,
                                    &lod_registry,
                                    streaming_queues.as_deref(),
                                    Some(active_meshing_cols),
                                )
                        })
                }
                crate::meshing::ChunkLod::Lod0 => false,
            };
            if should_remove {
                remove_lod_render(&mut commands, lod_coord, &mut lod_registry, &mut meshes);
            }
        }
    }
}

/// Returns true once `column` has a real surface mesh AND no desired surface chunk in `column`
/// is still waiting for its initial generation or initial mesh.
/// Crucially, chunks that ALREADY have a mesh in `registry` (e.g. queued for a grass-tier remesh
/// or block edit) or subterranean chunks never block LOD removal.
pub fn is_column_fully_meshed(
    column: IVec2,
    streaming_state: Option<&ChunkStreamingState>,
    world: &VoxelWorld,
    registry: &ChunkMeshRegistry,
    queues: Option<&ChunkStreamingQueues>,
    active_meshing_cols: Option<&HashSet<IVec2>>,
) -> bool {
    if !registry.has_column_surface_mesh(column) {
        return false;
    }
    let Some(state) = streaming_state else {
        return true;
    };
    if state.desired_chunks.is_empty() {
        return true;
    }

    let col_has_active_task = active_meshing_cols.is_some_and(|cols| cols.contains(&column));

    for y in crate::world::WORLD_MIN_CHUNK_Y..=crate::world::WORLD_MAX_CHUNK_Y {
        let coord = IVec3::new(column.x, y, column.y);
        if !state.desired_chunks.contains(&coord) {
            continue;
        }
        let Some(chunk) = world.get_chunk(coord) else {
            return false;
        };
        // Ignore empty, fully solid buried, subterranean, or already-meshed chunks:
        // only wait for surface chunks that haven't received their FIRST mesh yet.
        if chunk.is_subterranean()
            || chunk.homogeneity() == ChunkHomogeneity::Empty
            || chunk.is_fully_solid_opaque()
            || registry.contains(&coord)
        {
            continue;
        }
        if queues.is_some_and(|q| q.remesh_set.contains(&coord)) || col_has_active_task {
            return false;
        }
    }
    true
}
