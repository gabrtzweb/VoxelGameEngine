use std::collections::{HashSet, VecDeque};

use bevy::prelude::*;

use super::lighting::{VoxelLightRegistry, sync_chunk_lava_light, sync_voxel_light};
use crate::{
    player::Player,
    world::{
        ChunkStreamingQueues, VOXEL_SIZE, Voxel, VoxelAccess, VoxelWorld, WorldModificationStore,
        affected_chunks,
        streaming::manager::{ChunkStreamingSettings, DEFAULT_SIMULATION_DISTANCE},
    },
};

const FLUID_TICK_SECONDS: f32 = 0.25;
const MAX_UPDATES_PER_TICK: usize = 256;

/// Returns true if `voxel_pos` is within `simulation_distance` chunks of `player_chunk`.
/// Uses horizontal Euclidean distance squared `dx*dx + dz*dz <= sim_dist*sim_dist` and vertical delta `dy <= sim_dist`.
pub fn is_in_simulation_radius(
    voxel_pos: IVec3,
    player_chunk: IVec3,
    simulation_distance: i32,
) -> bool {
    let (chunk_coord, _) = VoxelWorld::world_voxel_to_chunk(voxel_pos);
    let dx = chunk_coord.x - player_chunk.x;
    let dz = chunk_coord.z - player_chunk.z;
    let dy = (chunk_coord.y - player_chunk.y).abs();
    dx * dx + dz * dz <= simulation_distance * simulation_distance && dy <= simulation_distance
}

#[derive(Resource, Default)]
pub struct FluidUpdateQueue {
    queue: VecDeque<IVec3>,
    in_queue: HashSet<IVec3>,
}

impl FluidUpdateQueue {
    pub fn enqueue(&mut self, position: IVec3) {
        if self.in_queue.insert(position) {
            self.queue.push_back(position);
        }
    }

    pub fn enqueue_with_neighbors(&mut self, position: IVec3) {
        self.enqueue(position);
        self.enqueue(position + IVec3::X);
        self.enqueue(position - IVec3::X);
        self.enqueue(position + IVec3::Y);
        self.enqueue(position - IVec3::Y);
        self.enqueue(position + IVec3::Z);
        self.enqueue(position - IVec3::Z);
    }

    pub fn clear(&mut self) {
        self.queue.clear();
        self.in_queue.clear();
    }
}

#[derive(Resource)]
struct FluidTickTimer(Timer);

impl Default for FluidTickTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(
            FLUID_TICK_SECONDS,
            TimerMode::Repeating,
        ))
    }
}

pub struct FluidSimulationPlugin;

impl Plugin for FluidSimulationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FluidUpdateQueue>()
            .init_resource::<FluidTickTimer>()
            .add_systems(Update, run_fluid_simulation);
    }
}

fn run_fluid_simulation(
    time: Res<Time>,
    world_session: Option<Res<crate::world::WorldSession>>,
    diorama: Option<Res<crate::menu::diorama::MenuDioramaState>>,
    mut timer: ResMut<FluidTickTimer>,
    mut queue: ResMut<FluidUpdateQueue>,
    mut commands: Commands,
    mut world: ResMut<VoxelWorld>,
    mut modifications: ResMut<WorldModificationStore>,
    mut light_registry: ResMut<VoxelLightRegistry>,
    mut queues: ResMut<ChunkStreamingQueues>,
    player_query: Query<&Transform, With<Player>>,
    settings: Option<Res<ChunkStreamingSettings>>,
) {
    let session_active = world_session.as_ref().is_some_and(|s| s.is_active);
    let diorama_active = diorama.as_ref().is_some_and(|d| d.loaded);
    if (!session_active && !diorama_active) || time.delta_secs() <= 0.0 {
        return;
    }

    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }

    if queue.queue.is_empty() {
        return;
    }

    let player_sim_ctx = if session_active {
        player_query.iter().next().map(|transform| {
            let player_voxel = (transform.translation / VOXEL_SIZE).floor().as_ivec3();
            let (player_chunk, _) = VoxelWorld::world_voxel_to_chunk(player_voxel);
            let sim_distance = settings
                .as_ref()
                .map_or(DEFAULT_SIMULATION_DISTANCE, |s| s.simulation_distance);
            (player_chunk, sim_distance)
        })
    } else {
        None
    };

    let mut edited_voxels = Vec::with_capacity(32);
    let count = queue.queue.len();
    let mut updates_this_tick = 0;

    for _ in 0..count {
        if updates_this_tick >= MAX_UPDATES_PER_TICK {
            break;
        }

        let Some(pos) = queue.queue.pop_front() else {
            break;
        };
        queue.in_queue.remove(&pos);

        if let Some((player_chunk, sim_dist)) = player_sim_ctx
            && !is_in_simulation_radius(pos, player_chunk, sim_dist)
        {
            // Beyond decoupled simulation radius: drop non-visible dynamic fluid tick
            continue;
        }

        let Some(current_voxel) = world.get_voxel(pos) else {
            continue;
        };

        if current_voxel.is_fluid() {
            process_fluid(
                &mut world,
                &mut modifications,
                &mut queue,
                pos,
                current_voxel,
                &mut edited_voxels,
            );
        } else if current_voxel == Voxel::Air {
            check_infinite_source(
                &mut world,
                &mut modifications,
                &mut queue,
                pos,
                &mut edited_voxels,
            );
        }

        updates_this_tick += 1;
    }

    if edited_voxels.is_empty() {
        return;
    }

    if !session_active {
        modifications.clear();
    }

    let mut dirty_chunks = Vec::with_capacity(16);
    let mut lava_dirty_chunks = Vec::new();

    for edited in edited_voxels {
        sync_voxel_light(&mut commands, &world, edited, &mut light_registry);
        let (owning_chunk, _) = VoxelWorld::world_voxel_to_chunk(edited);
        if world.get_voxel(edited) == Some(Voxel::LiquidLava)
            || light_registry.lava_lights.contains_key(&owning_chunk)
        {
            lava_dirty_chunks.push(owning_chunk);
        }
        dirty_chunks.extend(affected_chunks(edited));
    }

    lava_dirty_chunks.sort_by_key(|chunk| (chunk.x, chunk.y, chunk.z));
    lava_dirty_chunks.dedup();
    for chunk_coord in lava_dirty_chunks {
        sync_chunk_lava_light(&mut commands, &world, chunk_coord, &mut light_registry);
    }

    dirty_chunks.sort_by_key(|chunk| (chunk.x, chunk.y, chunk.z));
    dirty_chunks.dedup();

    for coordinate in dirty_chunks {
        if world.get_chunk(coordinate).is_some() {
            queues.enqueue_remesh(coordinate);
        }
    }
}

pub use crate::world::fluid_geom::{
    compute_fluid_corner_offsets, is_same_fluid_type, water_surface_height_offset,
};

fn process_fluid(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    queue: &mut FluidUpdateQueue,
    pos: IVec3,
    current_voxel: Voxel,
    edited: &mut Vec<IVec3>,
) {
    let current_level = world.get_fluid_level(pos);

    let horizontals = [
        pos + IVec3::X,
        pos - IVec3::X,
        pos + IVec3::Z,
        pos - IVec3::Z,
    ];

    // 1. Upstream validation for flowing blocks:
    // If this is a flowing block (level > 0), verify that it is still fed by an upstream source/column.
    // If not, drain back to Air (or Occupied for waterlogged slabs).
    if current_level > 0 {
        let has_upstream_above = world
            .get_voxel(pos + IVec3::Y)
            .is_some_and(|v| is_same_fluid_type(current_voxel, v));

        let has_upstream_horizontal = horizontals.iter().any(|&n| {
            world
                .get_voxel(n)
                .is_some_and(|v| is_same_fluid_type(current_voxel, v))
                && world.get_fluid_level(n) < current_level
        });

        if !has_upstream_above && !has_upstream_horizontal {
            let replacement = if current_voxel == Voxel::WaterOccupied {
                Voxel::Occupied
            } else {
                Voxel::Air
            };
            world.set_voxel(pos, replacement);
            world.set_fluid_level(pos, 0);
            modifications.record(pos, replacement);
            modifications.record_fluid_level(pos, 0);
            queue.enqueue_with_neighbors(pos);
            edited.push(pos);
            return;
        }
    }

    // 2. Downward flow (vertical gravity priority):
    let below = pos - IVec3::Y;
    if let Some(voxel_below) = world.get_voxel(below) {
        if voxel_below == Voxel::Air {
            let flow_voxel = if current_voxel == Voxel::WaterOccupied {
                Voxel::LiquidWater
            } else {
                current_voxel
            };
            world.set_voxel(below, flow_voxel);
            world.set_fluid_level(below, 1);
            modifications.record(below, flow_voxel);
            modifications.record_fluid_level(below, 1);
            queue.enqueue_with_neighbors(below);
            edited.push(below);
            return;
        } else if voxel_below == Voxel::Occupied && current_voxel.is_water() {
            world.set_voxel(below, Voxel::WaterOccupied);
            world.set_fluid_level(below, 1);
            modifications.record(below, Voxel::WaterOccupied);
            modifications.record_fluid_level(below, 1);
            queue.enqueue_with_neighbors(below);
            edited.push(below);
            return;
        }
    }

    // 3. Falling column / mid-air lip check:
    // A falling stream descending through mid-air or flowing water directly over another fluid
    // block must not branch sideways into a floating sheet over a waterfall or lake.
    let is_falling_column = world
        .get_voxel(pos + IVec3::Y)
        .is_some_and(|v| is_same_fluid_type(current_voxel, v));
    let below_is_solid = world
        .get_voxel(below)
        .is_some_and(|v| !v.is_empty() && !v.is_fluid());
    let below_is_same_fluid = world
        .get_voxel(below)
        .is_some_and(|v| is_same_fluid_type(current_voxel, v));

    if (is_falling_column && !below_is_solid) || (below_is_same_fluid && current_level > 0) {
        return;
    }

    // 4. Ground support check:
    if !is_supported_by_ground(world, pos) {
        return;
    }

    // 5. Horizontal spreading:
    let effective_level = if current_level == 0 {
        0
    } else if is_falling_column {
        1
    } else {
        current_level
    };

    let max_spread = current_voxel.max_fluid_spread();
    if effective_level < max_spread {
        let next_level = effective_level + 1;
        let spread_voxel = if current_voxel == Voxel::WaterOccupied {
            Voxel::LiquidWater
        } else {
            current_voxel
        };

        for neighbor in horizontals {
            let Some(v) = world.get_voxel(neighbor) else {
                continue;
            };

            if v == Voxel::Air {
                world.set_voxel(neighbor, spread_voxel);
                world.set_fluid_level(neighbor, next_level);
                modifications.record(neighbor, spread_voxel);
                modifications.record_fluid_level(neighbor, next_level);
                queue.enqueue_with_neighbors(neighbor);
                edited.push(neighbor);
            } else if v == Voxel::Occupied && current_voxel.is_water() {
                world.set_voxel(neighbor, Voxel::WaterOccupied);
                world.set_fluid_level(neighbor, next_level);
                modifications.record(neighbor, Voxel::WaterOccupied);
                modifications.record_fluid_level(neighbor, next_level);
                queue.enqueue_with_neighbors(neighbor);
                edited.push(neighbor);
            } else if is_same_fluid_type(current_voxel, v) {
                let existing_level = world.get_fluid_level(neighbor);
                if existing_level > next_level {
                    world.set_fluid_level(neighbor, next_level);
                    modifications.record_fluid_level(neighbor, next_level);
                    queue.enqueue_with_neighbors(neighbor);
                    edited.push(neighbor);
                }
            }
        }
    }
}

fn check_infinite_source(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    queue: &mut FluidUpdateQueue,
    pos: IVec3,
    edited: &mut Vec<IVec3>,
) {
    let below = pos - IVec3::Y;
    let Some(v_below) = world.get_voxel(below) else {
        return;
    };
    if v_below.is_empty() {
        return;
    }

    let horizontals = [
        pos + IVec3::X,
        pos - IVec3::X,
        pos + IVec3::Z,
        pos - IVec3::Z,
    ];

    // Source only when enclosed: infinite fluid sources can only form in basins or enclosed pools.
    // If any horizontal neighbor is open Air, fluid is spilling or flowing down and must NOT form an infinite source!
    if horizontals
        .iter()
        .any(|&n| world.get_voxel(n) == Some(Voxel::Air))
    {
        return;
    }

    let source_count = horizontals
        .iter()
        .filter(|&&n| {
            world.get_voxel(n) == Some(Voxel::LiquidWater) && world.get_fluid_level(n) == 0
        })
        .count();

    if source_count >= 2 {
        world.set_voxel(pos, Voxel::LiquidWater);
        world.set_fluid_level(pos, 0);
        modifications.record(pos, Voxel::LiquidWater);
        modifications.record_fluid_level(pos, 0);
        queue.enqueue_with_neighbors(pos);
        edited.push(pos);
    }
}

fn is_supported_by_ground(world: &VoxelWorld, pos: IVec3) -> bool {
    let below = pos - IVec3::Y;
    let Some(v_below) = world.get_voxel(below) else {
        return false;
    };

    if v_below.is_empty() {
        return false;
    }

    if !v_below.is_fluid() {
        return true;
    }

    let mut check_pos = below - IVec3::Y;
    while let Some(v) = world.get_voxel(check_pos) {
        if v.is_empty() {
            return false;
        }
        if !v.is_fluid() {
            return true;
        }
        check_pos -= IVec3::Y;
    }

    false
}
