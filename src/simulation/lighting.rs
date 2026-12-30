use std::collections::HashMap;

use bevy::prelude::*;

use crate::world::{CHUNK_SIZE, ChunkHomogeneity, VOXEL_SIZE, Voxel, VoxelWorld};

const LIGHT_INTENSITY: f32 = 450_000.0;
const LIGHT_RANGE: f32 = 16.0;
const MAX_TORCHES_PER_CHUNK: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LightState {
    pub entity: Entity,
    pub voxel: Voxel,
    pub orientation: u8,
}

#[derive(Resource, Default)]
pub struct VoxelLightRegistry {
    pub entries: HashMap<IVec3, LightState>,
    pub chunk_to_blocks: HashMap<IVec3, Vec<IVec3>>,
    pub lava_lights: HashMap<IVec3, Entity>,
}

impl VoxelLightRegistry {
    pub fn clear(&mut self, commands: &mut Commands) {
        for (_, state) in self.entries.drain() {
            if let Ok(mut entity_cmds) = commands.get_entity(state.entity) {
                entity_cmds.despawn();
            }
        }
        for (_, entity) in self.lava_lights.drain() {
            if let Ok(mut entity_cmds) = commands.get_entity(entity) {
                entity_cmds.despawn();
            }
        }
        self.chunk_to_blocks.clear();
    }
}

pub fn sync_voxel_light(
    commands: &mut Commands,
    world: &VoxelWorld,
    world_voxel: IVec3,
    registry: &mut VoxelLightRegistry,
) {
    sync_block_light(commands, world, world_voxel, registry);
}

pub fn sync_chunk_lights(
    commands: &mut Commands,
    world: &VoxelWorld,
    chunk_coordinate: IVec3,
    registry: &mut VoxelLightRegistry,
) {
    remove_chunk_lights(commands, chunk_coordinate, registry);

    let Some(chunk) = world.get_chunk(chunk_coordinate) else {
        return;
    };

    match chunk.homogeneity() {
        ChunkHomogeneity::Empty => return,
        ChunkHomogeneity::Solid(v) if !v.is_point_light_fixture() && v.emission_level() == 0 => {
            return;
        }
        _ => {}
    }

    let (may_have_fixture, may_have_other_light) = chunk.may_have_emissive();
    if !may_have_fixture && !may_have_other_light {
        return;
    }

    let chunk_origin = chunk_coordinate * CHUNK_SIZE as i32;
    let mut torch_coords = Vec::with_capacity(if may_have_fixture {
        MAX_TORCHES_PER_CHUNK
    } else {
        0
    });
    let mut lava_pos_sum = Vec3::ZERO;
    let mut lava_count = 0usize;

    'scan: for y in 0..CHUNK_SIZE {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let voxel = chunk.get(x, y, z);
                if may_have_fixture
                    && torch_coords.len() < MAX_TORCHES_PER_CHUNK
                    && voxel.is_point_light_fixture()
                {
                    let world_voxel = chunk_origin + IVec3::new(x as i32, y as i32, z as i32);
                    torch_coords.push(world_voxel);
                    if torch_coords.len() >= MAX_TORCHES_PER_CHUNK && !may_have_other_light {
                        break 'scan;
                    }
                } else if may_have_other_light && voxel.is_light() {
                    let world_pos = (chunk_origin + IVec3::new(x as i32, y as i32, z as i32))
                        .as_vec3()
                        + Vec3::splat(0.5);
                    lava_pos_sum += world_pos;
                    lava_count += 1;
                }
            }
        }
    }

    // 1. Point light fixtures (torches, lamps): capped at MAX_TORCHES_PER_CHUNK
    for block_coord in torch_coords.into_iter().take(MAX_TORCHES_PER_CHUNK) {
        sync_block_light(commands, world, block_coord, registry);
    }

    // 2. Lava pools: consolidate all lava blocks in this chunk into at most ONE single
    // representative ambient point light at the centroid.
    // Prevents thousands of overlapping GPU lights that blow up cluster buffers and crash drivers.
    if lava_count > 0 {
        let centroid = (lava_pos_sum / lava_count as f32) * VOXEL_SIZE;

        let entity = commands
            .spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.45, 0.15),
                    intensity: 450_000.0,
                    range: 18.0,
                    radius: 2.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_translation(centroid),
            ))
            .id();

        registry.lava_lights.insert(chunk_coordinate, entity);
    }
}

pub fn sync_chunk_lava_light(
    commands: &mut Commands,
    world: &VoxelWorld,
    chunk_coordinate: IVec3,
    registry: &mut VoxelLightRegistry,
) {
    if let Some(old_entity) = registry.lava_lights.remove(&chunk_coordinate)
        && let Ok(mut entity_cmds) = commands.get_entity(old_entity)
    {
        entity_cmds.despawn();
    }

    let Some(chunk) = world.get_chunk(chunk_coordinate) else {
        return;
    };

    match chunk.homogeneity() {
        ChunkHomogeneity::Empty => return,
        ChunkHomogeneity::Solid(v) if !v.is_light() || v.is_point_light_fixture() => return,
        _ => {}
    }

    let chunk_origin = chunk_coordinate * CHUNK_SIZE as i32;
    let mut lava_pos_sum = Vec3::ZERO;
    let mut lava_count = 0usize;

    for y in 0..CHUNK_SIZE {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let voxel = chunk.get(x, y, z);
                if voxel.is_light() && !voxel.is_point_light_fixture() {
                    let world_pos = (chunk_origin + IVec3::new(x as i32, y as i32, z as i32))
                        .as_vec3()
                        + Vec3::splat(0.5);
                    lava_pos_sum += world_pos;
                    lava_count += 1;
                }
            }
        }
    }

    if lava_count > 0 {
        let centroid = (lava_pos_sum / lava_count as f32) * VOXEL_SIZE;
        let entity = commands
            .spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.45, 0.15),
                    intensity: 450_000.0,
                    range: 18.0,
                    radius: 2.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_translation(centroid),
            ))
            .id();
        registry.lava_lights.insert(chunk_coordinate, entity);
    }
}

pub fn remove_chunk_lights(
    commands: &mut Commands,
    chunk_coordinate: IVec3,
    registry: &mut VoxelLightRegistry,
) {
    if let Some(blocks) = registry.chunk_to_blocks.remove(&chunk_coordinate) {
        for block_coord in blocks {
            if let Some(state) = registry.entries.remove(&block_coord)
                && let Ok(mut entity_cmds) = commands.get_entity(state.entity)
            {
                entity_cmds.despawn();
            }
        }
    }
    if let Some(lava_entity) = registry.lava_lights.remove(&chunk_coordinate)
        && let Ok(mut entity_cmds) = commands.get_entity(lava_entity)
    {
        entity_cmds.despawn();
    }
}

fn sync_block_light(
    commands: &mut Commands,
    world: &VoxelWorld,
    block_coord: IVec3,
    registry: &mut VoxelLightRegistry,
) {
    if let Some(voxel) = world
        .get_voxel(block_coord)
        .filter(|v| v.is_point_light_fixture())
    {
        let (_, orientation) = world.get_shape(block_coord);
        // Sea Pickles only glow when submerged underwater!
        if voxel == Voxel::AquaSeaPickle {
            let underwater = crate::meshing::shapes::submerged_fluid_for(world, block_coord, voxel)
                .is_some_and(Voxel::is_water);
            if !underwater {
                if let Some(existing) = registry.entries.remove(&block_coord) {
                    if let Ok(mut entity_cmds) = commands.get_entity(existing.entity) {
                        entity_cmds.despawn();
                    }
                    let (chunk_coord, _) = VoxelWorld::world_voxel_to_chunk(block_coord);
                    if let Some(blocks) = registry.chunk_to_blocks.get_mut(&chunk_coord) {
                        blocks.retain(|&c| c != block_coord);
                    }
                }
                return;
            }
        }
        if voxel == Voxel::GeothermalVent
            && world.get_voxel(block_coord + IVec3::Y) == Some(Voxel::GeothermalVent)
        {
            if let Some(existing) = registry.entries.remove(&block_coord) {
                if let Ok(mut entity_cmds) = commands.get_entity(existing.entity) {
                    entity_cmds.despawn();
                }
                let (chunk_coord, _) = VoxelWorld::world_voxel_to_chunk(block_coord);
                if let Some(blocks) = registry.chunk_to_blocks.get_mut(&chunk_coord) {
                    blocks.retain(|&c| c != block_coord);
                }
            }
            return;
        }
        if let Some(&existing) = registry.entries.get(&block_coord) {
            if existing.voxel == voxel && existing.orientation == orientation {
                return;
            }
            if let Ok(mut entity_cmds) = commands.get_entity(existing.entity) {
                entity_cmds.despawn();
            }
        }

        let y_offset = match voxel {
            Voxel::Campfire => VOXEL_SIZE * 0.90,
            Voxel::GeothermalVent => VOXEL_SIZE * 1.20,
            _ => VOXEL_SIZE * 0.5,
        };
        let pos = block_coord.as_vec3() * VOXEL_SIZE
            + Vec3::new(VOXEL_SIZE * 0.5, y_offset, VOXEL_SIZE * 0.5);
        let base_emission = (voxel.emission_level().max(1) as f32) / 15.0;
        let emission = if matches!(voxel, Voxel::CandleLit | Voxel::AquaSeaPickle) {
            let count = ((orientation >> 2) & 3) + 1;
            let scale = match count {
                1 => 0.45,
                2 => 0.65,
                3 => 0.85,
                _ => 1.0,
            };
            base_emission * scale
        } else {
            base_emission
        };

        let entity = commands
            .spawn((
                PointLight {
                    color: voxel.light_color(),
                    intensity: LIGHT_INTENSITY * emission,
                    range: LIGHT_RANGE * emission.max(0.55),
                    radius: 0.0,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_translation(pos),
            ))
            .id();

        let (chunk_coord, _) = VoxelWorld::world_voxel_to_chunk(block_coord);
        let blocks = registry.chunk_to_blocks.entry(chunk_coord).or_default();
        if !blocks.contains(&block_coord) {
            blocks.push(block_coord);
        }

        registry.entries.insert(
            block_coord,
            LightState {
                entity,
                voxel,
                orientation,
            },
        );
    } else if let Some(existing) = registry.entries.remove(&block_coord) {
        if let Ok(mut entity_cmds) = commands.get_entity(existing.entity) {
            entity_cmds.despawn();
        }
        let (chunk_coord, _) = VoxelWorld::world_voxel_to_chunk(block_coord);
        if let Some(blocks) = registry.chunk_to_blocks.get_mut(&chunk_coord) {
            blocks.retain(|&c| c != block_coord);
        }
    }
}
