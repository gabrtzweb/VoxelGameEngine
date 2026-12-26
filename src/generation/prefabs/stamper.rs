use bevy::prelude::IVec3;

use super::format::{AirMode, FoundationMode, PrefabData};
use super::transform::{PaletteSwap, rotate_offset_cw, rotate_shape_orient_cw};
use crate::world::{BlockShape, CHUNK_SIZE, Voxel};

/// Stamps a prefab into a single chunk buffer using exact world-space AABB clipping,
/// deterministic 90° CW rotation, biome palette swapping, and optional slope foundations.
#[allow(clippy::too_many_arguments)]
pub fn stamp_prefab_into_chunk(
    voxels: &mut [Voxel],
    chunk_shapes: &mut Vec<(usize, BlockShape, u8)>,
    chunk_origin: IVec3,
    prefab: &PrefabData,
    anchor_world: IVec3,
    rot_steps: u8,
    swap: &PaletteSwap,
    terrain_height_at: impl Fn(i32, i32) -> i32,
) -> bool {
    let r = prefab.horizontal_radius();
    let min_x = anchor_world.x - r;
    let max_x = anchor_world.x + r;
    let min_z = anchor_world.z - r;
    let max_z = anchor_world.z + r;
    let min_y = anchor_world.y + prefab.min_offset.y - 8; // foundation headroom
    let max_y = anchor_world.y + prefab.max_offset.y;

    let c_max = chunk_origin + IVec3::splat(CHUNK_SIZE as i32 - 1);
    if max_x < chunk_origin.x
        || min_x > c_max.x
        || max_z < chunk_origin.z
        || min_z > c_max.z
        || max_y < chunk_origin.y
        || min_y > c_max.y
    {
        return false;
    }

    let mut wrote_any = false;
    let mut set_local =
        |wx: i32, wy: i32, wz: i32, v: Voxel, sh: BlockShape, orient: u8, is_solid_struct: bool| {
            let lx = wx - chunk_origin.x;
            let ly = wy - chunk_origin.y;
            let lz = wz - chunk_origin.z;
            if !(0..CHUNK_SIZE as i32).contains(&lx)
                || !(0..CHUNK_SIZE as i32).contains(&ly)
                || !(0..CHUNK_SIZE as i32).contains(&lz)
            {
                return;
            }
            let idx =
                lx as usize + lz as usize * CHUNK_SIZE + ly as usize * CHUNK_SIZE * CHUNK_SIZE;
            let existing = voxels[idx];

            if v == Voxel::Air {
                voxels[idx] = Voxel::Air;
                chunk_shapes.retain(|&(i, _, _)| i != idx);
                wrote_any = true;
                return;
            }

            let can_overwrite = if is_solid_struct {
                existing == Voxel::Air
                    || existing.is_leaves()
                    || existing.is_flora_billboard()
                    || existing.is_water()
                    || existing == Voxel::VegeLeafLitter
            } else {
                existing == Voxel::Air
                    || existing.is_flora_billboard()
                    || existing == Voxel::VegeLeafLitter
            };

            if !can_overwrite {
                return;
            }

            voxels[idx] = v;
            chunk_shapes.retain(|&(i, _, _)| i != idx);
            if sh != BlockShape::Full || orient != 0 {
                chunk_shapes.push((idx, sh, orient));
            }
            wrote_any = true;
        };

    for b in &prefab.blocks {
        if b.voxel.is_prefab_marker() {
            continue;
        }
        if b.voxel == Voxel::Air && prefab.air_mode == AirMode::Ignore {
            continue;
        }
        let (rdx, rdz) = rotate_offset_cw(b.dx, b.dz, rot_steps);
        let wx = anchor_world.x + rdx as i32;
        let wy = anchor_world.y + b.dy as i32;
        let wz = anchor_world.z + rdz as i32;
        let v = swap.apply(b.voxel);
        let orient = rotate_shape_orient_cw(v, b.shape, b.orient, rot_steps);
        let is_solid_struct = !v.is_leaves() && !v.is_flora_billboard() && v != Voxel::VegeVines;
        set_local(wx, wy, wz, v, b.shape, orient, is_solid_struct);

        // Automatic foundation extension on slopes
        match prefab.foundation {
            FoundationMode::RootsDown
                if b.dy <= 0
                    && (v.is_wood_block() || v == Voxel::MushroomStem)
                    && !v.is_branch() =>
            {
                let ground_y = terrain_height_at(wx, wz);
                for fy in (ground_y.max(wy - 6))..wy {
                    set_local(wx, fy, wz, v, BlockShape::Full, 0, true);
                }
            }
            FoundationMode::StoneSkirt if b.dy == 0 && v.is_solid_opaque() => {
                let ground_y = terrain_height_at(wx, wz);
                for fy in (ground_y.max(wy - 8))..wy {
                    set_local(wx, fy, wz, v, BlockShape::Full, 0, true);
                }
            }
            _ => {}
        }
    }

    wrote_any
}
