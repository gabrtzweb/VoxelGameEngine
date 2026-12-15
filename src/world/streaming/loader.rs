use bevy::{
    prelude::*,
    tasks::{AsyncComputeTaskPool, futures::check_ready},
};

use crate::{
    generation::TerrainGenerator,
    simulation::lighting::{VoxelLightRegistry, sync_chunk_lights},
    world::{
        VoxelWorld,
        modifications::WorldModificationStore,
        streaming::{
            ChunkStreamingQueues,
            manager::{
                ChunkGenerationTask, ChunkStreamingState, GeneratedChunk,
                MAX_GENERATION_TASKS_IN_FLIGHT, MAX_GENERATION_TASKS_STARTED_PER_FRAME, neighbors,
            },
        },
    },
};

#[allow(clippy::too_many_arguments)]
fn finalize_generated_chunk(
    commands: &mut Commands,
    coordinate: IVec3,
    mut chunk: std::sync::Arc<crate::world::chunk::Chunk>,
    state: &ChunkStreamingState,
    modifications: &WorldModificationStore,
    world: &mut VoxelWorld,
    queues: &mut ChunkStreamingQueues,
    light_registry: &mut VoxelLightRegistry,
    map_cache: Option<&mut crate::map::MapCache>,
) {
    if !state.desired_chunks.contains(&coordinate) {
        return;
    }

    if modifications.has_modifications(coordinate) {
        modifications.apply_to_chunk(coordinate, std::sync::Arc::make_mut(&mut chunk));
    }
    let is_empty = chunk.is_empty();
    world.insert_chunk_arc(coordinate, chunk);

    if is_empty {
        return;
    }

    if let Some(cache) = map_cache
        && coordinate.y >= -8
        && coordinate.y <= 14
    {
        cache.mark_dirty(IVec2::new(coordinate.x, coordinate.z));
    }

    sync_chunk_lights(commands, world, coordinate, light_registry);

    queues.enqueue_remesh(coordinate);

    for neighbor in neighbors(coordinate) {
        if let Some(neighbor_chunk) = world.get_chunk(neighbor)
            && !neighbor_chunk.is_empty()
        {
            queues.enqueue_remesh(neighbor);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn start_generation_tasks(
    mut commands: Commands,
    terrain_generator: Res<TerrainGenerator>,
    active_tasks: Query<&ChunkGenerationTask>,
    (
        mut queues,
        mut chunk_cache,
        state,
        modifications,
        mut world,
        mut light_registry,
        mut map_cache,
    ): (
        ResMut<ChunkStreamingQueues>,
        Option<ResMut<crate::world::ChunkCache>>,
        Res<ChunkStreamingState>,
        Res<WorldModificationStore>,
        ResMut<VoxelWorld>,
        ResMut<VoxelLightRegistry>,
        Option<ResMut<crate::map::MapCache>>,
    ),
    menu_state: Option<Res<State<crate::menu::MenuState>>>,
    mut cached_gen: Local<Option<(u32, std::sync::Arc<TerrainGenerator>)>>,
) {
    let is_loading = menu_state.is_some_and(|s| *s.get() == crate::menu::MenuState::Loading);
    let max_in_flight = if is_loading {
        48
    } else {
        MAX_GENERATION_TASKS_IN_FLIGHT
    };
    let max_started = if is_loading {
        24
    } else {
        MAX_GENERATION_TASKS_STARTED_PER_FRAME
    };

    let active_count = active_tasks.iter().count();

    if active_count >= max_in_flight {
        return;
    }

    let gen_arc = if let Some((ver, ref arc)) = *cached_gen
        && ver == terrain_generator.version
    {
        arc.clone()
    } else {
        let arc = std::sync::Arc::new(terrain_generator.clone());
        *cached_gen = Some((terrain_generator.version, arc.clone()));
        arc
    };

    let available_slots = max_in_flight - active_count;
    let tasks_to_start = available_slots.min(max_started);
    let pool = AsyncComputeTaskPool::get();
    let mut started = 0;

    while started < tasks_to_start {
        let Some(coordinate) = queues.load.pop_front() else {
            break;
        };

        if let Some(ref mut cache) = chunk_cache
            && let Some(cached_chunk_arc) = cache.take(&coordinate)
        {
            finalize_generated_chunk(
                &mut commands,
                coordinate,
                cached_chunk_arc,
                &state,
                &modifications,
                &mut world,
                &mut queues,
                &mut light_registry,
                map_cache.as_deref_mut(),
            );
            continue;
        }

        let generator = gen_arc.clone();

        let task = pool.spawn(async move {
            let chunk = std::sync::Arc::new(generator.generate_chunk(coordinate));
            GeneratedChunk { coordinate, chunk }
        });

        commands.spawn(ChunkGenerationTask { coordinate, task });
        started += 1;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn collect_generation_tasks(
    mut commands: Commands,
    mut tasks: Query<(Entity, &mut ChunkGenerationTask)>,
    state: Res<ChunkStreamingState>,
    modifications: Res<WorldModificationStore>,
    mut world: ResMut<VoxelWorld>,
    mut queues: ResMut<ChunkStreamingQueues>,
    mut light_registry: ResMut<VoxelLightRegistry>,
    mut map_cache: Option<ResMut<crate::map::MapCache>>,
    menu_state: Option<Res<State<crate::menu::MenuState>>>,
) {
    let is_loading = menu_state.is_some_and(|s| *s.get() == crate::menu::MenuState::Loading);
    let max_collect = if is_loading { 48 } else { 6 };
    let mut collected = 0;

    for (entity, mut generation_task) in &mut tasks {
        if collected >= max_collect {
            break;
        }
        let Some(generated) = check_ready(&mut generation_task.task) else {
            continue;
        };

        collected += 1;
        commands.entity(entity).despawn();

        finalize_generated_chunk(
            &mut commands,
            generated.coordinate,
            generated.chunk,
            &state,
            &modifications,
            &mut world,
            &mut queues,
            &mut light_registry,
            map_cache.as_deref_mut(),
        );
    }
}
