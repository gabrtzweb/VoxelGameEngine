use bevy::prelude::*;

use crate::world::{BlockShape, Voxel, VoxelAccess};

#[inline]
fn is_waterlogged_aquatic_fixture(v: Voxel) -> bool {
    v.is_shelf_coral_const()
        || v.is_fan_worm_const()
        || matches!(
            v,
            Voxel::AquaSeaShells
                | Voxel::AquaDeadAlgae
                | Voxel::AquaBarnacles
                | Voxel::AquaSeaUrchin
                | Voxel::AquaSeaPickle
                | Voxel::AquaGiantClam
                | Voxel::CypressKnee
        )
}

#[inline]
pub fn is_same_fluid_type(a: Voxel, b: Voxel) -> bool {
    (a.is_water()
        && (b.is_water() || b.is_marine_flora() || b.is_coral_plant() || b.is_coral_fan()))
        || (a.is_fluid() && a == b)
}

#[inline]
fn is_same_fluid_at(world: &impl VoxelAccess, a: Voxel, b_pos: IVec3, b: Voxel) -> bool {
    if is_same_fluid_type(a, b) {
        return true;
    }
    if !a.is_water() || b.is_empty() || b.is_fluid() {
        return false;
    }
    let shape = world.get_shape(b_pos).0;
    let is_waterloggable = is_waterlogged_aquatic_fixture(b)
        || matches!(
            shape,
            BlockShape::Slab
                | BlockShape::Stair
                | BlockShape::Rubble
                | BlockShape::Pebble
                | BlockShape::PebbleCluster
                | BlockShape::StickPile
                | BlockShape::Shelf
                | BlockShape::Barnacles
                | BlockShape::SeaUrchin
                | BlockShape::SeaPickle
                | BlockShape::FanWorm
                | BlockShape::GiantClam
                | BlockShape::Spire
        );
    if !is_waterloggable {
        return false;
    }
    [IVec3::Y, IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z]
        .into_iter()
        .any(|off| world.get_voxel(b_pos + off).is_some_and(Voxel::is_water))
}

pub fn compute_fluid_corner_offsets(world: &impl VoxelAccess, world_voxel: IVec3) -> [f32; 4] {
    let voxel = world.get_voxel(world_voxel).unwrap_or(Voxel::Air);
    if !voxel.is_fluid() {
        return [0.0; 4];
    }

    // Submerged fluid blocks with fluid above have a completely flat top at Y=1.0.
    let above = world_voxel + IVec3::Y;
    if let Some(above_v) = world.get_voxel(above) {
        if is_same_fluid_at(world, voxel, above, above_v) {
            return [0.0; 4];
        }
        // Submerged beneath an underwater solid overhang/floating block -> flush flat top.
        if above_v.is_solid_opaque() && world.get_shape(above).0 == BlockShape::Full {
            let overhang_submerged = (-1..=1).any(|dx| {
                (-1..=1).any(|dz| {
                    if dx == 0 && dz == 0 {
                        return false;
                    }
                    let p = above + IVec3::new(dx, 0, dz);
                    world
                        .get_voxel(p)
                        .is_some_and(|v| is_same_fluid_at(world, voxel, p, v))
                })
            });
            if overhang_submerged {
                return [0.0; 4];
            }
        }
    }

    let max_spread = voxel.max_fluid_spread().max(1) as f32;
    let base_level = world.get_fluid_level(world_voxel);
    let nominal_offset = |lvl: u8| -> f32 {
        if lvl == 0 {
            0.10
        } else {
            (0.10 + (lvl as f32 / max_spread) * 0.65).clamp(0.10, 0.85)
        }
    };
    let my_nominal = nominal_offset(base_level);

    let corner_sample_dirs = [
        [(0, 0), (-1, 0), (0, -1), (-1, -1)], // NW
        [(0, 0), (-1, 0), (0, 1), (-1, 1)],   // SW
        [(0, 0), (1, 0), (0, 1), (1, 1)],     // SE
        [(0, 0), (1, 0), (0, -1), (1, -1)],   // NE
    ];

    let mut result = [my_nominal; 4];

    for (c_idx, samples) in corner_sample_dirs.iter().enumerate() {
        let has_fluid_above = samples.iter().any(|&(dx, dz)| {
            let col = world_voxel + IVec3::new(dx, 1, dz);
            world
                .get_voxel(col)
                .is_some_and(|v| is_same_fluid_at(world, voxel, col, v))
        });
        if has_fluid_above {
            result[c_idx] = 0.0;
            continue;
        }

        let mut sum = 0.0f32;
        let mut count = 0usize;

        for &(dx, dz) in samples {
            let col = world_voxel + IVec3::new(dx, 0, dz);
            if let Some(v) = world.get_voxel(col) {
                if is_same_fluid_at(world, voxel, col, v) {
                    let lvl = world.get_fluid_level(col);
                    sum += nominal_offset(lvl);
                    count += 1;
                } else if v.is_solid_opaque() {
                    continue;
                } else if v == Voxel::Air {
                    let below_col = col - IVec3::Y;
                    if world
                        .get_voxel(below_col)
                        .is_some_and(|bv| is_same_fluid_at(world, voxel, below_col, bv))
                    {
                        sum += 0.85;
                        count += 1;
                    }
                }
            }
        }

        if count > 0 {
            result[c_idx] = (sum / count as f32).clamp(0.05, 0.88);
        }
    }

    result
}

pub fn water_surface_height_offset(world: &impl VoxelAccess, world_voxel: IVec3) -> f32 {
    let offsets = compute_fluid_corner_offsets(world, world_voxel);
    (offsets[0] + offsets[1] + offsets[2] + offsets[3]) * 0.25
}
