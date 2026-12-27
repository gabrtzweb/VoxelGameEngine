use bevy::{
    prelude::*,
    tasks::{AsyncComputeTaskPool, futures::check_ready},
};

use crate::{
    generation::TerrainGenerator,
    meshing::{ChunkMaterial, LodMeshRegistry, apply_lod_mesh, build_lod_mesh},
    world::streaming::{
        ChunkStreamingQueues,
        manager::{
            ChunkStreamingState, CompletedLodMesh, LodMeshingTask, MAX_LOD_MESH_UPLOADS_PER_FRAME,
            MAX_LOD_TASKS_IN_FLIGHT, MAX_LOD_TASKS_STARTED_PER_FRAME,
        },
    },
};

pub fn start_lod_meshing_tasks(
    mut commands: Commands,
    terrain_generator: Res<TerrainGenerator>,
    material: Option<Res<ChunkMaterial>>,
    modifications: Option<Res<crate::world::WorldModificationStore>>,
    active_tasks: Query<&LodMeshingTask>,
    mut queues: ResMut<ChunkStreamingQueues>,
) {
    let Some(material) = material else {
        return;
    };

    if terrain_generator.block_lab_mode {
        queues.lod_load.clear();
        return;
    }

    let active_count = active_tasks.iter().count();
    if active_count >= MAX_LOD_TASKS_IN_FLIGHT {
        return;
    }

    let available_slots = MAX_LOD_TASKS_IN_FLIGHT - active_count;
    let tasks_to_start = available_slots.min(MAX_LOD_TASKS_STARTED_PER_FRAME);
    let pool = AsyncComputeTaskPool::get();

    for _ in 0..tasks_to_start {
        let Some((coordinate, lod)) = queues.lod_load.pop_front() else {
            break;
        };

        let generator = terrain_generator.clone();
        let textures = material.texture_registry.clone();
        let mod_revision = modifications
            .as_ref()
            .map_or(0, |m| m.region_revision(coordinate, lod.chunk_extent()));
        let region_mods = modifications
            .as_ref()
            .and_then(|m| m.snapshot_lod_region(coordinate, lod.chunk_extent()));

        let task = pool.spawn(async move {
            let meshes = build_lod_mesh(
                coordinate,
                lod,
                &generator,
                &textures,
                region_mods.as_ref(),
            );
            let mut map_chunks = Vec::new();
            for dx in 0..lod.chunk_extent() {
                for dz in 0..lod.chunk_extent() {
                    let sub_coord = coordinate + IVec2::new(dx, dz);
                    let map_chunk =
                        crate::map::cache::generate_lod_map_chunk(sub_coord, &generator);
                    map_chunks.push((sub_coord, map_chunk));
                }
            }
            CompletedLodMesh {
                coordinate,
                lod,
                mod_revision,
                meshes,
                map_chunks,
            }
        });

        commands.spawn(LodMeshingTask {
            coordinate,
            lod,
            mod_revision,
            task,
        });
    }
}

pub fn collect_lod_meshing_tasks(
    mut commands: Commands,
    mut tasks: Query<(Entity, &mut LodMeshingTask)>,
    state: Res<ChunkStreamingState>,
    material: Option<Res<ChunkMaterial>>,
    mut lod_registry: ResMut<LodMeshRegistry>,
    mut map_cache: Option<ResMut<crate::map::MapCache>>,
    mut meshes: ResMut<Assets<Mesh>>,
    menu_state: Option<Res<State<crate::menu::MenuState>>>,
) {
    let Some(material) = material else {
        return;
    };

    let is_loading = menu_state.is_some_and(|s| *s.get() == crate::menu::MenuState::Loading);
    let max_uploads = if is_loading {
        8
    } else {
        MAX_LOD_MESH_UPLOADS_PER_FRAME
    };
    let start_time = std::time::Instant::now();
    let max_frame_budget = std::time::Duration::from_micros(2000);

    let mut uploaded = 0;
    for (entity, mut lod_task) in &mut tasks {
        if uploaded >= max_uploads
            || (!is_loading && uploaded > 0 && start_time.elapsed() >= max_frame_budget)
        {
            break;
        }

        let Some(completed) = check_ready(&mut lod_task.task) else {
            continue;
        };

        commands.entity(entity).despawn();

        // Ensure this LOD column is still desired at this tier
        if state.desired_lod_columns.get(&completed.coordinate) != Some(&completed.lod) {
            continue;
        }

        uploaded += 1;

        apply_lod_mesh(
            &mut commands,
            completed.coordinate,
            completed.lod,
            completed.mod_revision,
            completed.meshes,
            &mut lod_registry,
            &mut meshes,
            &material,
        );

        // Update world map and minimap with newly generated LOD surface terrain & trees
        if let Some(ref mut cache) = map_cache {
            for (sub_coord, map_chunk) in completed.map_chunks {
                if cache.get_chunk(sub_coord).is_none() {
                    cache.insert_lod_chunk(sub_coord, map_chunk);
                }
            }
        }
    }
}
