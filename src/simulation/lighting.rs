use std::collections::HashMap;

use bevy::prelude::*;

use crate::world::{CHUNK_SIZE, ChunkHomogeneity, VOXEL_SIZE, Voxel, VoxelWorld};

const LIGHT_INTENSITY: f32 = 450_000.0;
const LIGHT_RANGE: f32 = 16.0;
const MAX_TORCHES_PER_CHUNK: usize = 16;
const MAX_SHADOW_DISTANCE: f32 = 18.0;

/// Marker component attached to voxel fixture point lights so the distance-budgeted
/// shadow selector can prioritize solid lamps and skip shadow maps for open-air lights.
#[derive(Component, Clone, Copy, Debug)]
pub struct FixturePointLight {
    pub priority: u8,
    pub block_coord: IVec3,
    pub has_occluder: bool,
}

fn has_nearby_occluder(world: &VoxelWorld, origin: IVec3) -> bool {
    for dy in 0..=3 {
        for dz in -3..=3 {
            for dx in -3..=3 {
                if dx == 0 && dy == 0 && dz == 0 {
                    continue;
                }
                if let Some(v) = world.get_voxel(origin + IVec3::new(dx, dy, dz))
                    && (v == Voxel::DecoGlassTinted
                        || (v.is_solid_opaque()
                            && !matches!(
                                v,
                                Voxel::LampWarm
                                    | Voxel::LampCold
                                    | Voxel::LampBlue
                                    | Voxel::LampGreen
                                    | Voxel::LampRed
                            )))
                {
                    return true;
                }
            }
        }
    }
    false
}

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
        ChunkHomogeneity::Solid(v)
            if !v.is_point_light_fixture() && !(v.is_fluid() && v.is_light()) =>
        {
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
                } else if may_have_other_light && voxel.is_fluid() && voxel.is_light() {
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
        ChunkHomogeneity::Solid(v) if !v.is_fluid() || !v.is_light() => return,
        _ => {}
    }

    let chunk_origin = chunk_coordinate * CHUNK_SIZE as i32;
    let mut lava_pos_sum = Vec3::ZERO;
    let mut lava_count = 0usize;

    for y in 0..CHUNK_SIZE {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let voxel = chunk.get(x, y, z);
                if voxel.is_fluid() && voxel.is_light() && !voxel.is_point_light_fixture() {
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

        let (x_off, y_off, z_off) = if voxel.is_torch() {
            match orientation % 5 {
                0 => (0.5, 0.74, 0.5),
                1 => (0.5, 0.80, 5.0 / 16.0),
                2 => (0.5, 0.80, 11.0 / 16.0),
                3 => (5.0 / 16.0, 0.80, 0.5),
                _ => (11.0 / 16.0, 0.80, 0.5),
            }
        } else {
            match voxel {
                Voxel::Campfire => (0.5, 0.90, 0.5),
                Voxel::GeothermalVent => (0.5, 1.20, 0.5),
                Voxel::ElementFire
                | Voxel::ElementBlueFire
                | Voxel::ElementGreenFire
                | Voxel::ElementPurpleFire => (0.5, 0.48, 0.5),
                Voxel::CandleLit | Voxel::CandleHolderLit => (0.5, 0.58, 0.5),
                Voxel::DecoIronLantern => (0.5, 0.55, 0.5),
                _ => (0.5, 0.5, 0.5),
            }
        };
        let pos = block_coord.as_vec3() * VOXEL_SIZE + Vec3::new(x_off, y_off, z_off) * VOXEL_SIZE;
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

        let (intensity, range, radius, priority) = if voxel.is_torch() {
            (480_000.0, 15.5, 0.22, 1u8)
        } else {
            match voxel {
                Voxel::LampWarm
                | Voxel::LampCold
                | Voxel::LampBlue
                | Voxel::LampGreen
                | Voxel::LampRed => (1_150_000.0, 24.0, 0.55, 2u8),
                Voxel::DecoIronLantern => (720_000.0, 20.0, 0.25, 2u8),
                Voxel::Campfire => (650_000.0, 18.0, 0.30, 1u8),
                Voxel::ElementFire
                | Voxel::ElementBlueFire
                | Voxel::ElementGreenFire
                | Voxel::ElementPurpleFire => (380_000.0, 14.0, 0.18, 1u8),
                Voxel::CandleLit | Voxel::CandleHolderLit | Voxel::AquaSeaPickle => {
                    (420_000.0 * emission, (14.0 * emission).max(6.0), 0.12, 0u8)
                }
                _ => (
                    LIGHT_INTENSITY * emission,
                    LIGHT_RANGE * emission.max(0.55),
                    0.20,
                    0u8,
                ),
            }
        };

        let has_occluder = has_nearby_occluder(world, block_coord);
        let entity = commands
            .spawn((
                PointLight {
                    color: voxel.light_color(),
                    intensity,
                    range,
                    radius,
                    shadow_maps_enabled: false,
                    shadow_depth_bias: 0.025,
                    shadow_normal_bias: 0.35,
                    shadow_map_near_z: 0.18,
                    ..default()
                },
                FixturePointLight {
                    priority,
                    block_coord,
                    has_occluder,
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

/// Enables real cubemap shadows on the nearest occluded fixture point lights within a strict
/// quality-scaled budget so walls and tinted glass block light without tanking FPS outdoors.
pub fn update_point_light_shadows(
    camera_query: Query<&GlobalTransform, (With<Camera3d>, With<crate::player::PlayerCamera>)>,
    local_config: Option<Res<crate::core::LocalConfig>>,
    world: Option<Res<VoxelWorld>>,
    registry: Res<VoxelLightRegistry>,
    mut lights_query: Query<(
        Entity,
        &GlobalTransform,
        &mut FixturePointLight,
        &mut PointLight,
    )>,
    mut last_cam_pos: Local<Option<Vec3>>,
    mut frame_counter: Local<u32>,
) {
    let Ok(cam_tf) = camera_query.single() else {
        return;
    };
    let cam_pos = cam_tf.translation();
    *frame_counter = frame_counter.wrapping_add(1);

    let moved = last_cam_pos.is_none_or(|p| cam_pos.distance_squared(p) > 0.25);
    let config_changed = local_config.as_ref().is_some_and(|c| c.is_changed());
    let world_changed = world.as_ref().is_some_and(|w| w.is_changed());
    let registry_changed = registry.is_changed();
    let periodic = frame_counter.is_multiple_of(30);
    if !moved && !config_changed && !world_changed && !registry_changed && !periodic {
        return;
    }
    *last_cam_pos = Some(cam_pos);

    let max_shadows = local_config.as_ref().map_or(2usize, |cfg| match cfg.shadow_quality {
        crate::core::ShadowQuality::Off => 0,
        crate::core::ShadowQuality::Low => 1,
        crate::core::ShadowQuality::Medium => 2,
        crate::core::ShadowQuality::High => 3,
        crate::core::ShadowQuality::Ultra => 4,
    });

    if max_shadows == 0 {
        for (_, _, _, mut light) in &mut lights_query {
            if light.shadow_maps_enabled {
                light.shadow_maps_enabled = false;
            }
        }
        return;
    }

    let max_dist_sq = MAX_SHADOW_DISTANCE * MAX_SHADOW_DISTANCE;
    let refresh_occluders = world_changed || periodic;
    let mut candidates: Vec<(f32, Entity)> = Vec::new();
    for (entity, tf, mut fixture, _) in &mut lights_query {
        let dist_sq = cam_pos.distance_squared(tf.translation());
        if dist_sq <= max_dist_sq {
            if refresh_occluders && let Some(ref w) = world {
                fixture.has_occluder = has_nearby_occluder(w, fixture.block_coord);
            }
            if !fixture.has_occluder {
                continue;
            }
            let dist = dist_sq.sqrt();
            let score = match fixture.priority {
                2 => (dist - 3.0).max(0.0),
                1 => dist,
                _ => dist + 2.0,
            };
            candidates.push((score, entity));
        }
    }

    candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
    candidates.truncate(max_shadows);

    for (entity, _, _, mut light) in &mut lights_query {
        let should_cast = candidates.iter().any(|&(_, e)| e == entity);
        if light.shadow_maps_enabled != should_cast {
            light.shadow_maps_enabled = should_cast;
        }
    }
}
