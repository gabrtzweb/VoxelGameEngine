use bevy::prelude::*;

use super::{
    Player, PlayerCamera,
    water::{fluid_at_point, player_submersion},
};
use crate::{
    generation::{BiomeType, TerrainGenerator},
    world::{Voxel, VoxelWorld},
};

#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct PlayerEnvironmentStatus {
    pub is_camera_in_water: bool,
    pub is_camera_fully_underwater: bool,
    pub is_camera_fully_in_fluid: bool,
    pub camera_fluid: Option<Voxel>,
    pub submerged_fluid: Option<Voxel>,
    pub submersion: f32,
    pub current_biome: BiomeType,
    pub is_underground: bool,
    pub underground_factor: f32,
    pub depth_below_surface: f32,
    pub has_roof_overhead: bool,
}

type CameraTransformQuery<'w, 's> =
    Option<Single<'w, 's, &'static GlobalTransform, (With<Camera3d>, With<PlayerCamera>)>>;

pub fn update_player_environment_status(
    time: Option<Res<Time>>,
    world: Option<Res<VoxelWorld>>,
    generator: Option<Res<TerrainGenerator>>,
    diorama: Option<Res<crate::menu::diorama::MenuDioramaState>>,
    selected_race: Option<Res<super::SelectedRace>>,
    player_query: Option<Single<(&Transform, &super::PlayerMotion), With<Player>>>,
    camera_query: CameraTransformQuery,
    mut status: ResMut<PlayerEnvironmentStatus>,
    mut cached_block: Local<Option<(IVec3, BiomeType, bool, f32, bool, f32)>>,
) {
    let Some(world) = world else {
        *status = PlayerEnvironmentStatus::default();
        return;
    };

    let camera_fluid = camera_query
        .as_ref()
        .and_then(|cam| fluid_at_point(&world, cam.translation()));
    let is_camera_in_water = camera_fluid.is_some_and(Voxel::is_water);
    let is_camera_fully_in_fluid = if camera_fluid.is_some()
        && let Some(cam) = camera_query.as_ref()
    {
        let cam_pos = cam.translation();
        let base = IVec3::new(
            cam_pos.x.floor() as i32,
            cam_pos.y.floor() as i32,
            cam_pos.z.floor() as i32,
        );
        let mut fully = true;
        for dy in 0..=1 {
            let p = base + IVec3::Y * dy;
            let Some(v) = world.get_voxel(p) else {
                continue;
            };
            let is_top = v.is_fluid() && !world.get_voxel(p + IVec3::Y).is_some_and(Voxel::is_fluid);
            if is_top {
                let offset = if v.is_water() {
                    crate::world::water_surface_height_offset(&world, p)
                } else {
                    0.125
                };
                let surface_y = (p.y as f32 + 1.0) - offset;
                fully = cam_pos.y < surface_y - 0.045;
                break;
            }
        }
        fully
    } else {
        false
    };
    let is_camera_fully_underwater = is_camera_in_water && is_camera_fully_in_fluid;

    let race_height_scale = selected_race
        .map_or(super::CharacterRace::Human, |r| r.0)
        .proportions()
        .root_scale
        .y;
    let (submersion, submerged_fluid) = player_query
        .as_ref()
        .map(|entry| {
            let (player_tf, motion) = &**entry;
            let body_height = motion.stance_height_for_scale(race_height_scale);
            player_submersion(&world, player_tf.translation, body_height)
        })
        .unwrap_or((0.0, None));

    let (current_biome, is_underground, depth_below_surface, has_roof, target_underground_factor) =
        if let (Some(terrain_gen), Some(pos)) = (
            generator.as_ref(),
            camera_query
                .map(|c| c.translation())
                .or_else(|| player_query.as_ref().map(|p| p.0.translation)),
        ) {
            let block_x = (pos.x / crate::world::VOXEL_SIZE).floor() as i32;
            let block_y = (pos.y / crate::world::VOXEL_SIZE).floor() as i32;
            let block_z = (pos.z / crate::world::VOXEL_SIZE).floor() as i32;
            let block_coord = IVec3::new(block_x, block_y, block_z);

            if let Some((c_coord, c_biome, c_under, c_depth, c_roof, c_factor)) = *cached_block
                && c_coord == block_coord
            {
                (c_biome, c_under, c_depth, c_roof, c_factor)
            } else {
                let col = terrain_gen.sample_column(block_x, block_z);
                let depth = (col.terrain_height as f32 - pos.y).max(0.0);

                // Detect solid opaque roof overhead (cave ceiling, tunnel, or mine roof)
                // Tree leaves are excluded so being under a forest canopy does not trigger cave status.
                let eye_pos = IVec3::new(block_x, block_y + 1, block_z);
                let mut roof = false;
                for dy in 1..=20 {
                    let check_pos = eye_pos + IVec3::new(0, dy, 0);
                    if let Some(vox) = world.get_voxel(check_pos)
                        && vox.is_solid_opaque()
                    {
                        roof = true;
                        break;
                    }
                }

                // Distance to outside openings / sky:
                // Raymarch horizontally in cardinal directions to detect if player is near a cave entrance.
                let mut min_dist_to_outside: f32 = if roof { 28.0 } else { 0.0 };

                if roof {
                    let cardinal_dirs = [
                        IVec3::new(1, 0, 0),
                        IVec3::new(-1, 0, 0),
                        IVec3::new(0, 0, 1),
                        IVec3::new(0, 0, -1),
                    ];

                    for dir in cardinal_dirs {
                        for step in 1..=24 {
                            let p = eye_pos + dir * step;
                            let col_here = terrain_gen.sample_column(p.x, p.z);
                            // Check if outside terrain envelope or open to sky
                            if p.y >= col_here.terrain_height {
                                min_dist_to_outside = min_dist_to_outside.min(step as f32);
                                break;
                            }
                            if let Some(vox) = world.get_voxel(p)
                                && vox.is_solid_opaque()
                            {
                                // Wall reached in this direction
                                break;
                            }
                        }
                    }
                }

                // Only transition to subterranean when deep underground and well away from outside openings.
                // Near cave entrances (min_dist_to_outside <= 10.0), players receive full surface sunlight and daylight.
                let target_factor = if roof {
                    let horizontal_depth_factor =
                        ((min_dist_to_outside - 10.0) / 14.0).clamp(0.0, 1.0);
                    let vertical_depth_factor = ((depth - 8.0) / 16.0).clamp(0.0, 1.0);
                    horizontal_depth_factor * vertical_depth_factor
                } else if pos.y < (col.terrain_height as f32 - 14.0) {
                    // Open vertical chasm/sinkhole without roof
                    ((depth - 14.0) / 24.0).clamp(0.0, 0.30)
                } else {
                    0.0
                };

                let underground = target_factor > 0.40;
                *cached_block = Some((
                    block_coord,
                    col.biome,
                    underground,
                    depth,
                    roof,
                    target_factor,
                ));
                (col.biome, underground, depth, roof, target_factor)
            }
        } else {
            (BiomeType::default(), false, 0.0, false, 0.0)
        };

    let dt = time.as_ref().map(|t| t.delta_secs()).unwrap_or(0.016);
    // Smooth eye adaptation transition into and out of caverns (gentle pupil adjustment)
    let adapt_rate = if target_underground_factor > status.underground_factor {
        0.9
    } else {
        1.6
    };
    status.underground_factor +=
        (target_underground_factor - status.underground_factor) * (adapt_rate * dt).min(1.0);

    status.is_camera_in_water = is_camera_in_water;
    status.is_camera_fully_underwater = is_camera_fully_underwater;
    status.camera_fluid = camera_fluid;
    status.submerged_fluid = submerged_fluid;
    status.submersion = submersion;
    status.current_biome = if diorama.as_ref().is_some_and(|d| d.loaded) {
        BiomeType::VerdantWoods
    } else {
        current_biome
    };
    status.is_underground = is_underground;
    status.depth_below_surface = depth_below_surface;
    status.has_roof_overhead = has_roof;
}
