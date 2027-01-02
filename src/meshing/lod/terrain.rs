use bevy::prelude::*;

use super::*;
use crate::{
    generation::TerrainGenerator,
    meshing::{
        greedy::{ChunkMeshes, FaceDirection, MeshBuffers},
        textures::VoxelTextureRegistry,
    },
    world::{CHUNK_SIZE, Voxel},
};

#[allow(clippy::too_many_arguments)]
fn emit_lod_axis_walls(
    opaque_buffers: &mut MeshBuffers,
    dir: FaceDirection,
    num_cells: i32,
    stride: i32,
    sample_offset: i32,
    skirt_depth: f32,
    chunk_origin_x: i32,
    chunk_origin_z: i32,
    heights: &[i32],
    materials: &[Voxel],
    in_bounds: &[bool],
    idx: impl Fn(i32, i32) -> usize,
    textures: &VoxelTextureRegistry,
) {
    let is_x_axis = matches!(dir, FaceDirection::NegativeX | FaceDirection::PositiveX);
    let step_sign: i32 = match dir {
        FaceDirection::NegativeX | FaceDirection::NegativeZ => -1,
        FaceDirection::PositiveX | FaceDirection::PositiveZ => 1,
        _ => return,
    };
    let is_boundary = |p: i32| {
        if step_sign < 0 {
            p == 0
        } else {
            p == num_cells - 1
        }
    };
    let cell_idx = |p: i32, q: i32| if is_x_axis { idx(p, q) } else { idx(q, p) };
    let neighbor_idx = |p: i32, q: i32| {
        if is_x_axis {
            idx(p + step_sign, q)
        } else {
            idx(q, p + step_sign)
        }
    };

    for p in 0..num_cells {
        let fixed_coord = if step_sign < 0 {
            (p * stride) as f32
        } else {
            ((p + 1) * stride) as f32
        };

        let mut q = 0;
        while q < num_cells {
            let ck = cell_idx(p, q);
            if !in_bounds[ck] {
                q += 1;
                continue;
            }
            let h_curr = heights[ck];
            let top_y = (h_curr + 1) as f32;
            let nk = neighbor_idx(p, q);
            let h_neigh = heights[nk];
            let mut bot_y = if is_boundary(p) || !in_bounds[nk] {
                ((h_neigh + 1) as f32).min(top_y - skirt_depth)
            } else {
                (h_neigh + 1) as f32
            };
            let voxel = materials[ck];
            if voxel.is_leaves() {
                bot_y = bot_y.max(top_y - 3.5);
            }
            if top_y <= bot_y {
                q += 1;
                continue;
            }
            let mut run = 1;
            while q + run < num_cells {
                let nck = cell_idx(p, q + run);
                if !in_bounds[nck] {
                    break;
                }
                let nh = heights[nck];
                let ntop = (nh + 1) as f32;
                let nnk = neighbor_idx(p, q + run);
                let nneigh = heights[nnk];
                let mut nbot = if is_boundary(p) || !in_bounds[nnk] {
                    ((nneigh + 1) as f32).min(ntop - skirt_depth)
                } else {
                    (nneigh + 1) as f32
                };
                if materials[nck].is_leaves() {
                    nbot = nbot.max(ntop - 3.5);
                }
                if ntop != top_y || nbot != bot_y || materials[nck] != voxel {
                    break;
                }
                run += 1;
            }

            let span_a = (q * stride) as f32;
            let span_b = ((q + run) * stride) as f32;
            let (world_x, world_z) = if is_x_axis {
                (
                    chunk_origin_x + p * stride + sample_offset,
                    chunk_origin_z + q * stride + sample_offset,
                )
            } else {
                (
                    chunk_origin_x + q * stride + sample_offset,
                    chunk_origin_z + p * stride + sample_offset,
                )
            };

            let (p0, p1, p2, p3) = match dir {
                FaceDirection::NegativeX => (
                    [fixed_coord, bot_y, span_b],
                    [fixed_coord, top_y, span_b],
                    [fixed_coord, top_y, span_a],
                    [fixed_coord, bot_y, span_a],
                ),
                FaceDirection::PositiveX => (
                    [fixed_coord, bot_y, span_a],
                    [fixed_coord, top_y, span_a],
                    [fixed_coord, top_y, span_b],
                    [fixed_coord, bot_y, span_b],
                ),
                FaceDirection::NegativeZ => (
                    [span_a, bot_y, fixed_coord],
                    [span_a, top_y, fixed_coord],
                    [span_b, top_y, fixed_coord],
                    [span_b, bot_y, fixed_coord],
                ),
                FaceDirection::PositiveZ => (
                    [span_b, bot_y, fixed_coord],
                    [span_b, top_y, fixed_coord],
                    [span_a, top_y, fixed_coord],
                    [span_a, bot_y, fixed_coord],
                ),
                _ => unreachable!(),
            };

            push_lod_wall(
                opaque_buffers,
                dir,
                p0,
                p1,
                p2,
                p3,
                (run * stride) as f32,
                top_y,
                bot_y,
                voxel,
                textures,
                IVec3::new(world_x, h_curr, world_z),
            );
            q += run;
        }
    }
}

/// Builds 2D greedy-merged cuboid voxel LOD meshes for a column or super-chunk.
///
/// `Lod1` keeps crisp 1x1m block resolution matching near chunks; `Lod2` (2x2m) and
/// `Lod3` (4x4m) cover mid/far horizons in `16x16` cell super-chunks with full 2D greedy merging.
pub fn build_lod_mesh(
    chunk_coordinate: IVec2,
    lod: ChunkLod,
    generator: &TerrainGenerator,
    textures: &VoxelTextureRegistry,
    region_mods: Option<&crate::world::modifications::LodRegionMods>,
) -> ChunkMeshes {
    let stride = lod.stride();
    let region_size = lod.chunk_extent() * CHUNK_SIZE as i32;
    let num_cells = region_size / stride; // 16x16 cells for Lod1, Lod2, and Lod3
    let grid_dim = num_cells + 2;

    let chunk_origin_x = chunk_coordinate.x * CHUNK_SIZE as i32;
    let chunk_origin_z = chunk_coordinate.y * CHUNK_SIZE as i32;

    let total_samples = (grid_dim * grid_dim) as usize;
    let mut cols = vec![crate::generation::generator::TerrainColumn::default(); total_samples];
    let mut heights = vec![0i32; total_samples];
    let mut materials = vec![Voxel::Air; total_samples];
    let mut water_levels = vec![None; total_samples];
    let mut in_bounds = vec![true; total_samples];

    let idx = |i: i32, j: i32| -> usize { ((i + 1) * grid_dim + (j + 1)) as usize };
    let sample_offset = if stride > 1 { stride / 2 } else { 0 };

    // 1. Sample column heights and materials across the grid + 1-cell border
    for i in -1..=num_cells {
        let world_x = chunk_origin_x + i * stride + sample_offset;
        for j in -1..=num_cells {
            let world_z = chunk_origin_z + j * stride + sample_offset;
            let k = idx(i, j);
            if generator.block_lab_mode {
                if let Some((top_y, top_vox)) =
                    crate::generation::generator::chunk_fill::sample_display_world_top_surface(
                        world_x, world_z,
                    )
                {
                    let mut h = top_y as i32;
                    if let Some(mods) = region_mods
                        && let Some(broken) = mods.broken_blocks.get(&(world_x, world_z))
                    {
                        let mut steps = 0u8;
                        while steps < 16 && broken.contains(&h) {
                            h -= 1;
                            steps += 1;
                        }
                    }
                    heights[k] = h;
                    materials[k] = top_vox;
                    water_levels[k] = if top_vox.is_water() { Some(h) } else { None };
                    in_bounds[k] = true;
                } else {
                    heights[k] = 0;
                    materials[k] = Voxel::Air;
                    water_levels[k] = None;
                    in_bounds[k] = false;
                }
                continue;
            }
            let col = if stride == 1 {
                generator.sample_column_cached(world_x, world_z)
            } else {
                generator.sample_column(world_x, world_z)
            };
            let (mut eff_height, eff_mat) =
                generator.lod_surface_height_and_material(world_x, world_z, col);
            if let Some(mods) = region_mods
                && let Some(broken) = mods.broken_blocks.get(&(world_x, world_z))
            {
                let mut steps = 0u8;
                while steps < 16 && broken.contains(&eff_height) {
                    eff_height -= 1;
                    steps += 1;
                }
            }
            cols[k] = col;
            heights[k] = eff_height;
            water_levels[k] = col.water_level;
            materials[k] = eff_mat;
        }
    }

    let mut opaque_buffers = MeshBuffers::with_capacity(if lod == ChunkLod::Lod1 {
        (num_cells * num_cells * 2) as usize
    } else {
        (num_cells * num_cells) as usize
    });
    let mut transparent_buffers = MeshBuffers::with_capacity(64);

    let n = num_cells as usize;
    let mut top_layers = vec![0u16; n * n];
    let mut top_tints = vec![[1.0f32; 4]; n * n];
    let mut top_tint_q = vec![[0u8; 3]; n * n];

    for i in 0..num_cells {
        let world_x = chunk_origin_x + i * stride + sample_offset;
        for j in 0..num_cells {
            let world_z = chunk_origin_z + j * stride + sample_offset;
            let k = idx(i, j);
            let h_curr = heights[k];
            let voxel = materials[k];
            let world_pos = IVec3::new(world_x, h_curr, world_z);

            let layer = textures
                .get_face_texture_info(voxel, world_pos, FaceDirection::PositiveY)
                .0;
            let mut tint = voxel.tint_color_at(world_pos);
            if h_curr >= 110 {
                let snow_blend = ((h_curr - 110) as f32 / 16.0).clamp(0.0, 1.0);
                tint[0] = tint[0] * (1.0 - snow_blend) + 0.95 * snow_blend;
                tint[1] = tint[1] * (1.0 - snow_blend) + 0.98 * snow_blend;
                tint[2] = tint[2] * (1.0 - snow_blend) + 1.00 * snow_blend;
            }
            tint[3] = if voxel.is_leaves() { 2.0 } else { 1.0 };

            let cell_i = (i as usize) * n + (j as usize);
            top_layers[cell_i] = layer;
            top_tints[cell_i] = tint;
            top_tint_q[cell_i] = [
                (tint[0] * 64.0).round().clamp(0.0, 255.0) as u8,
                (tint[1] * 64.0).round().clamp(0.0, 255.0) as u8,
                (tint[2] * 64.0).round().clamp(0.0, 255.0) as u8,
            ];
        }
    }

    // 2A. 2D Greedy Merge for Top Faces (+Y)
    let mut visited = vec![false; n * n];
    for j in 0..num_cells {
        for i in 0..num_cells {
            let start_ci = (i as usize) * n + (j as usize);
            if visited[start_ci] || !in_bounds[idx(i, j)] {
                visited[start_ci] = true;
                continue;
            }
            let h0 = heights[idx(i, j)];
            let layer0 = top_layers[start_ci];
            let tq0 = top_tint_q[start_ci];
            let tint0 = top_tints[start_ci];

            let mut w = 1i32;
            while i + w < num_cells {
                let ci = ((i + w) as usize) * n + (j as usize);
                if visited[ci]
                    || !in_bounds[idx(i + w, j)]
                    || heights[idx(i + w, j)] != h0
                    || top_layers[ci] != layer0
                    || top_tint_q[ci] != tq0
                {
                    break;
                }
                w += 1;
            }

            let mut d = 1i32;
            'rows: while j + d < num_cells {
                for di in 0..w {
                    let ci = ((i + di) as usize) * n + ((j + d) as usize);
                    if visited[ci]
                        || !in_bounds[idx(i + di, j + d)]
                        || heights[idx(i + di, j + d)] != h0
                        || top_layers[ci] != layer0
                        || top_tint_q[ci] != tq0
                    {
                        break 'rows;
                    }
                }
                d += 1;
            }

            for di in 0..w {
                for dj in 0..d {
                    visited[((i + di) as usize) * n + ((j + dj) as usize)] = true;
                }
            }

            let local_x0 = (i * stride) as f32;
            let local_x1 = ((i + w) * stride) as f32;
            let local_z0 = (j * stride) as f32;
            let local_z1 = ((j + d) * stride) as f32;
            let top_y = if generator.block_lab_mode {
                (h0 + 1) as f32 - 0.04
            } else {
                (h0 + 1) as f32
            };

            push_lod_quad(
                &mut opaque_buffers,
                FaceDirection::PositiveY,
                [local_x0, top_y, local_z0],
                [local_x0, top_y, local_z1],
                [local_x1, top_y, local_z1],
                [local_x1, top_y, local_z0],
                (w * stride) as f32,
                (d * stride) as f32,
                layer0 as f32,
                tint0,
            );
        }
    }

    // In Display World LOD mode, keep a clean floor quad beneath elevated leaf canopies
    // so capping leaf walls doesn't leave empty holes in the ground plane.
    if generator.block_lab_mode {
        for j in 0..num_cells {
            let world_z = chunk_origin_z + j * stride + sample_offset;
            for i in 0..num_cells {
                let k = idx(i, j);
                if in_bounds[k] && materials[k].is_leaves() && heights[k] > 14 {
                    let world_x = chunk_origin_x + i * stride + sample_offset;
                    let floor_vox =
                        crate::generation::generator::chunk_fill::display_world_base_voxel(
                            world_x, 13, world_z,
                        );
                    let floor_pos = IVec3::new(world_x, 13, world_z);
                    let floor_layer = textures
                        .get_face_texture_info(floor_vox, floor_pos, FaceDirection::PositiveY)
                        .0 as f32;
                    let mut floor_tint = floor_vox.tint_color_at(floor_pos);
                    floor_tint[3] = 1.0;
                    let lx0 = (i * stride) as f32;
                    let lx1 = ((i + 1) * stride) as f32;
                    let lz0 = (j * stride) as f32;
                    let lz1 = ((j + 1) * stride) as f32;
                    let fy = 14.0 - 0.04;
                    push_lod_quad(
                        &mut opaque_buffers,
                        FaceDirection::PositiveY,
                        [lx0, fy, lz0],
                        [lx0, fy, lz1],
                        [lx1, fy, lz1],
                        [lx1, fy, lz0],
                        stride as f32,
                        stride as f32,
                        floor_layer,
                        floor_tint,
                    );
                }

                // Restore tree trunks occluded beneath elevated leaf canopies in Display World LODs
                let base_wx = chunk_origin_x + i * stride;
                let base_wz = chunk_origin_z + j * stride;
                let mut found_trunk = None;
                'scan_trunk: for dz in 0..stride {
                    for dx in 0..stride {
                        let tx = base_wx + dx;
                        let tz = base_wz + dz;
                        if let Some(trunk) =
                            crate::generation::generator::chunk_fill::sample_display_world_lod_trunk(
                                tx, tz,
                            )
                        {
                            found_trunk = Some((tx, tz, trunk));
                            break 'scan_trunk;
                        }
                    }
                }
                if let Some((tx, tz, (y0, y1, trunk_vox))) = found_trunk {
                    let trunk_pos = IVec3::new(tx, y1 as i32, tz);
                    let trunk_layer = textures
                        .get_face_texture_info(trunk_vox, trunk_pos, FaceDirection::PositiveX)
                        .0 as f32;
                    let mut trunk_tint = trunk_vox.tint_color_at(trunk_pos);
                    trunk_tint[3] = 1.0;
                    let lx0 = (i * stride) as f32;
                    let lx1 = ((i + 1) * stride) as f32;
                    let lz0 = (j * stride) as f32;
                    let lz1 = ((j + 1) * stride) as f32;
                    push_lod_box(
                        &mut opaque_buffers,
                        lx0,
                        y0 as f32,
                        lz0,
                        lx1,
                        (y1 + 1) as f32,
                        lz1,
                        trunk_layer,
                        trunk_tint,
                        false,
                    );
                }
            }
        }
    }

    // 2B. Greedy-Merged Stepped Vertical Side Walls (merges runs sharing top_y, bot_y, material)
    let skirt_depth = match lod {
        ChunkLod::Lod0 | ChunkLod::Lod1 => 2.0,
        ChunkLod::Lod2 => 5.0,
        ChunkLod::Lod3 => 10.0,
    };

    for dir in [
        FaceDirection::NegativeX,
        FaceDirection::PositiveX,
        FaceDirection::NegativeZ,
        FaceDirection::PositiveZ,
    ] {
        emit_lod_axis_walls(
            &mut opaque_buffers,
            dir,
            num_cells,
            stride,
            sample_offset,
            skirt_depth,
            chunk_origin_x,
            chunk_origin_z,
            &heights,
            &materials,
            &in_bounds,
            idx,
            textures,
        );
    }

    // 2C. 2D Greedy Merge for Water Surface Quads
    visited.fill(false);
    for j in 0..num_cells {
        for i in 0..num_cells {
            let start_ci = (i as usize) * n + (j as usize);
            if visited[start_ci] {
                continue;
            }
            let k = idx(i, j);
            let Some(wl) = water_levels[k] else {
                visited[start_ci] = true;
                continue;
            };
            if heights[k] >= wl {
                visited[start_ci] = true;
                continue;
            }

            let has_same_water = |ci: i32, cj: i32| -> bool {
                let ck = idx(ci, cj);
                water_levels[ck] == Some(wl) && heights[ck] < wl
            };

            let mut w = 1i32;
            while i + w < num_cells {
                let ci = ((i + w) as usize) * n + (j as usize);
                if visited[ci] || !has_same_water(i + w, j) {
                    break;
                }
                w += 1;
            }

            let mut d = 1i32;
            'w_rows: while j + d < num_cells {
                for di in 0..w {
                    let ci = ((i + di) as usize) * n + ((j + d) as usize);
                    if visited[ci] || !has_same_water(i + di, j + d) {
                        break 'w_rows;
                    }
                }
                d += 1;
            }

            for di in 0..w {
                for dj in 0..d {
                    visited[((i + di) as usize) * n + ((j + dj) as usize)] = true;
                }
            }

            let world_x = chunk_origin_x + i * stride + sample_offset;
            let world_z = chunk_origin_z + j * stride + sample_offset;
            let water_y = (wl + 1) as f32 - 0.05;
            let water_layer = textures
                .get_face_texture_info(
                    Voxel::LiquidWater,
                    IVec3::new(world_x, wl, world_z),
                    FaceDirection::PositiveY,
                )
                .0 as f32;

            let local_x0 = (i * stride) as f32;
            let local_x1 = ((i + w) * stride) as f32;
            let local_z0 = (j * stride) as f32;
            let local_z1 = ((j + d) * stride) as f32;

            push_lod_quad(
                &mut transparent_buffers,
                FaceDirection::PositiveY,
                [local_x0, water_y, local_z0],
                [local_x0, water_y, local_z1],
                [local_x1, water_y, local_z1],
                [local_x1, water_y, local_z0],
                (w * stride) as f32,
                (d * stride) as f32,
                water_layer,
                [0.35, 0.65, 0.92, 1.0],
            );
        }
    }

    // --- D. Distant LOD Trees (zero-noise O(1) lookup from sampled grid + opaque Early-Z proxies) ---
    let min_wx = chunk_origin_x;
    let min_wz = chunk_origin_z;
    let max_wx = chunk_origin_x + region_size - 1;
    let max_wz = chunk_origin_z + region_size - 1;

    let sample_grid_idx = |wx: i32, wz: i32| -> usize {
        let gi = ((wx - chunk_origin_x) / stride).clamp(0, num_cells - 1);
        let gj = ((wz - chunk_origin_z) / stride).clamp(0, num_cells - 1);
        idx(gi, gj)
    };

    let lod_trees = if generator.block_lab_mode {
        Vec::new()
    } else {
        crate::generation::features::sample_lod_trees_in_region(
            min_wx,
            min_wz,
            max_wx,
            max_wz,
            generator.seed,
            |wx, wz| cols[sample_grid_idx(wx, wz)],
            |wx, _wy, wz, _col| {
                let g = materials[sample_grid_idx(wx, wz)];
                if g.is_solid_opaque() && !g.is_fluid() && !g.is_empty() {
                    Some(g)
                } else {
                    None
                }
            },
        )
    };

    let is_lod1 = lod == ChunkLod::Lod1;
    let is_lod3 = lod == ChunkLod::Lod3;

    // --- D1. Lightweight LOD Surface Flora & Rubble (Lod1 full detail, Lod2 macro cacti/bamboo) ---
    if !generator.block_lab_mode && (is_lod1 || lod == ChunkLod::Lod2) {
        for i in 0..num_cells {
            let world_x = chunk_origin_x + i * stride + sample_offset;
            let lx_center = (i * stride) as f32 + (stride as f32 * 0.5);
            for j in 0..num_cells {
                let k = idx(i, j);
                let col = cols[k];
                let h_curr = heights[k];
                // Skip columns covered by 3D rock boulders/overhangs (no surface scatter inside overhang solids)
                if h_curr > col.terrain_height {
                    continue;
                }
                let ground = materials[k];
                let world_z = chunk_origin_z + j * stride + sample_offset;

                if region_mods.is_some_and(|m| m.modified_columns.contains(&(world_x, world_z))) {
                    continue;
                }

                let Some(prop) = crate::generation::flora::sample_lod_surface_prop(
                    world_x,
                    world_z,
                    ground,
                    col,
                    generator.seed,
                    is_lod1,
                ) else {
                    continue;
                };

                let lz_center = (j * stride) as f32 + (stride as f32 * 0.5);
                let base_y = (h_curr + 1) as f32;
                let world_pos = IVec3::new(world_x, h_curr + 1, world_z);

                match prop {
                    crate::generation::flora::LodFloraKind::RubbleBox(voxel) => {
                        let layer = textures
                            .get_face_texture_info(voxel, world_pos, FaceDirection::PositiveY)
                            .0 as f32;
                        push_lod_box(
                            &mut opaque_buffers,
                            lx_center - 0.28,
                            base_y,
                            lz_center - 0.28,
                            lx_center + 0.28,
                            base_y + 0.26,
                            lz_center + 0.28,
                            layer,
                            [1.0, 1.0, 1.0, 1.0],
                            true,
                        );
                    }
                    crate::generation::flora::LodFloraKind::TallBox {
                        voxel,
                        height,
                        half_width,
                    } => {
                        let layer = textures
                            .get_face_texture_info(voxel, world_pos, FaceDirection::PositiveX)
                            .0 as f32;
                        let mut tint = voxel.tint_color_at(world_pos);
                        tint[3] = if voxel == Voxel::WildBambooStalk {
                            2.0
                        } else {
                            1.0
                        };
                        push_lod_box(
                            &mut opaque_buffers,
                            lx_center - half_width,
                            base_y,
                            lz_center - half_width,
                            lx_center + half_width,
                            base_y + height,
                            lz_center + half_width,
                            layer,
                            tint,
                            true,
                        );
                    }
                    crate::generation::flora::LodFloraKind::CrossPlant { bot, top } => {
                        let layer = textures
                            .get_face_texture_info(bot, world_pos, FaceDirection::PositiveX)
                            .0 as f32;
                        let tint = lod_flora_tint(bot, ground, world_pos);
                        push_lod_cross_billboard(
                            &mut opaque_buffers,
                            lx_center,
                            base_y,
                            lz_center,
                            1.0,
                            layer,
                            tint,
                        );
                        if let Some(top_vox) = top {
                            let top_pos = world_pos + IVec3::Y;
                            let top_layer = textures
                                .get_face_texture_info(top_vox, top_pos, FaceDirection::PositiveX)
                                .0 as f32;
                            let top_tint = lod_flora_tint(top_vox, ground, top_pos);
                            push_lod_cross_billboard(
                                &mut opaque_buffers,
                                lx_center,
                                base_y + 1.0,
                                lz_center,
                                1.0,
                                top_layer,
                                top_tint,
                            );
                        }
                    }
                    crate::generation::flora::LodFloraKind::FlatCarpet(voxel) => {
                        let layer = textures
                            .get_face_texture_info(voxel, world_pos, FaceDirection::PositiveY)
                            .0 as f32;
                        let mut tint = voxel.tint_color_at(world_pos);
                        tint[3] = 6.0;
                        push_lod_flat_carpet(
                            &mut opaque_buffers,
                            lx_center - 0.5,
                            base_y,
                            lz_center - 0.5,
                            layer,
                            tint,
                        );
                    }
                }
            }
        }
    }

    for tree in lod_trees {
        // In far Lod3 super-chunks (4x4), thin to 50% of trees with wider canopies
        // to preserve dense horizon silhouettes at half the triangle count.
        if is_lod3 && ((tree.root_x.div_euclid(7) ^ tree.root_z.div_euclid(7)) & 1) != 0 {
            continue;
        }
        // Skip procedural trees whose trunk neighborhood was edited (chopped/cleared) by the player.
        if let Some(mods) = region_mods {
            let mut touched = false;
            'check_tree: for dz in -1..=1 {
                for dx in -1..=1 {
                    if mods
                        .modified_columns
                        .contains(&(tree.root_x + dx, tree.root_z + dz))
                    {
                        touched = true;
                        break 'check_tree;
                    }
                }
            }
            if touched {
                continue;
            }
        }

        let lx = (tree.root_x - chunk_origin_x) as f32 + 0.5;
        let lz = (tree.root_z - chunk_origin_z) as f32 + 0.5;
        let base_y = (tree.root_y + 1) as f32;
        let world_pos = IVec3::new(tree.root_x, tree.root_y + 1, tree.root_z);

        // Trunk cuboid (omit top face when a canopy covers it)
        let trunk_half = if is_lod3 { 0.75 } else { 0.5 };
        let trunk_layer = textures
            .get_face_texture_info(tree.log_voxel, world_pos, FaceDirection::PositiveX)
            .0 as f32;
        push_lod_box(
            &mut opaque_buffers,
            lx - trunk_half,
            base_y,
            lz - trunk_half,
            lx + trunk_half,
            base_y + tree.trunk_height,
            lz + trunk_half,
            trunk_layer,
            [1.0, 1.0, 1.0, 1.0],
            tree.leaf_voxel.is_none(),
        );

        // Canopy: LOD1 uses lightweight 3-card bushy crowns matching LOD0 silhouettes (alpha = 1.7:
        // inside is_leaves_block, outside is_lod_leaves/is_wall_decal, no wind sway).
        // LOD2/LOD3 stay solid opaque Early-Z proxies (alpha = 2.0) with 2-tier rounded crowns on LOD2.
        if let Some(leaf_voxel) = tree.leaf_voxel {
            let mut leaf_tint = leaf_voxel.tint_color_at(world_pos);
            let r_scale = if is_lod3 { 1.3 } else { 1.0 };

            if is_lod1 {
                let bushy_layer = textures.get_bushy_leaf_info(leaf_voxel, world_pos).0 as f32;
                leaf_tint[3] = 1.7;
                if tree.is_conifer {
                    let r1 = tree.canopy_radius * 1.15;
                    let y0 = base_y + (tree.trunk_height - tree.canopy_height).max(2.5);
                    let y_mid = y0 + tree.canopy_height * 0.56;
                    let y_top = base_y + tree.trunk_height + 1.6;
                    push_lod1_bushy_crown(
                        &mut opaque_buffers,
                        lx,
                        y0,
                        y_mid,
                        lz,
                        r1,
                        bushy_layer,
                        leaf_tint,
                    );
                    let r2 = (r1 * 0.62).max(1.4);
                    push_lod1_bushy_crown(
                        &mut opaque_buffers,
                        lx,
                        y_mid - 0.5,
                        y_top,
                        lz,
                        r2,
                        bushy_layer,
                        leaf_tint,
                    );
                } else {
                    let r1 = tree.canopy_radius * 1.18;
                    let y0 = base_y + tree.trunk_height - tree.canopy_height * 0.50;
                    let y_mid = y0 + tree.canopy_height * 0.72;
                    let y1 = y0 + tree.canopy_height + 0.7;
                    push_lod1_bushy_crown(
                        &mut opaque_buffers,
                        lx,
                        y0,
                        y_mid,
                        lz,
                        r1,
                        bushy_layer,
                        leaf_tint,
                    );
                    let r2 = (r1 * 0.72).max(1.4);
                    push_lod1_bushy_crown(
                        &mut opaque_buffers,
                        lx,
                        y_mid - 0.6,
                        y1,
                        lz,
                        r2,
                        bushy_layer,
                        leaf_tint,
                    );
                }
            } else {
                let leaf_layer = textures
                    .get_face_texture_info(leaf_voxel, world_pos, FaceDirection::PositiveY)
                    .0 as f32;
                leaf_tint[3] = 2.0;
                let ao_tint = [
                    leaf_tint[0] * 0.86,
                    leaf_tint[1] * 0.86,
                    leaf_tint[2] * 0.86,
                    2.0,
                ];

                if tree.is_conifer && !is_lod3 {
                    let r1 = tree.canopy_radius;
                    let y0 = base_y + (tree.trunk_height - tree.canopy_height).max(2.5);
                    let y_mid = y0 + tree.canopy_height * 0.55;
                    let y_top = base_y + tree.trunk_height + 1.5;
                    push_lod_box(
                        &mut opaque_buffers,
                        lx - r1,
                        y0,
                        lz - r1,
                        lx + r1,
                        y_mid,
                        lz + r1,
                        leaf_layer,
                        ao_tint,
                        true,
                    );
                    let r2 = (r1 * 0.58).max(1.2);
                    push_lod_box(
                        &mut opaque_buffers,
                        lx - r2,
                        y_mid,
                        lz - r2,
                        lx + r2,
                        y_top,
                        lz + r2,
                        leaf_layer,
                        leaf_tint,
                        true,
                    );
                } else if !is_lod3 {
                    // LOD2 rounded 2-tier broadleaf crown with lower canopy AO
                    let r1 = tree.canopy_radius;
                    let r2 = (r1 * 0.68).max(1.2);
                    let y0 = base_y + tree.trunk_height - tree.canopy_height * 0.45;
                    let y_mid = y0 + tree.canopy_height * 0.70;
                    let y1 = y0 + tree.canopy_height + 0.6;
                    push_lod_box(
                        &mut opaque_buffers,
                        lx - r1,
                        y0,
                        lz - r1,
                        lx + r1,
                        y_mid,
                        lz + r1,
                        leaf_layer,
                        ao_tint,
                        true,
                    );
                    push_lod_box(
                        &mut opaque_buffers,
                        lx - r2,
                        y_mid,
                        lz - r2,
                        lx + r2,
                        y1,
                        lz + r2,
                        leaf_layer,
                        leaf_tint,
                        true,
                    );
                } else {
                    let r = tree.canopy_radius * r_scale;
                    let y0 = if tree.is_conifer {
                        base_y + (tree.trunk_height - tree.canopy_height).max(2.5)
                    } else {
                        base_y + tree.trunk_height - tree.canopy_height * 0.45
                    };
                    let y1 = y0 + tree.canopy_height;
                    push_lod_box(
                        &mut opaque_buffers,
                        lx - r,
                        y0,
                        lz - r,
                        lx + r,
                        y1,
                        lz + r,
                        leaf_layer,
                        leaf_tint,
                        true,
                    );
                }
            }
        }
    }

    // --- E. Player-Built 3D Structures (RLE vertical columns for fast distant visibility) ---
    if let Some(mods) = region_mods {
        let pad = if is_lod3 { 0.25 } else { 0.0 };
        let max_x = chunk_origin_x + region_size;
        let max_z = chunk_origin_z + region_size;
        let mut run: Option<(i32, i32, i32, i32, Voxel)> = None;

        let flush_run = |opaque: &mut MeshBuffers,
                         transparent: &mut MeshBuffers,
                         r: (i32, i32, i32, i32, Voxel)| {
            let (wx, wz, y0, y1, voxel) = r;
            let lx = (wx - chunk_origin_x) as f32;
            let lz = (wz - chunk_origin_z) as f32;
            let wpos = IVec3::new(wx, y1, wz);
            let layer = textures
                .get_face_texture_info(voxel, wpos, FaceDirection::PositiveX)
                .0 as f32;
            let mut tint = voxel.tint_color_at(wpos);
            tint[3] = if voxel.is_water() {
                1.0
            } else if voxel == Voxel::LiquidLava {
                4.0
            } else if voxel.is_fluid() {
                2.0
            } else if voxel == Voxel::DecoGlassTinted {
                7.0
            } else if voxel == Voxel::DecoGlassWhite {
                8.0
            } else if voxel == Voxel::DecoGlassBlack {
                9.0
            } else if voxel.is_connected_glass() {
                6.0
            } else if voxel.is_transparent() {
                0.0
            } else {
                1.0
            };
            let buf = if voxel.is_transparent() || voxel.is_fluid_transparent() {
                transparent
            } else {
                opaque
            };
            push_lod_box(
                buf,
                lx - pad,
                y0 as f32,
                lz - pad,
                lx + 1.0 + pad,
                (y1 + 1) as f32,
                lz + 1.0 + pad,
                layer,
                tint,
                true,
            );
        };

        for &(pos, voxel) in &mods.placed_blocks {
            if !(chunk_origin_x..max_x).contains(&pos.x)
                || !(chunk_origin_z..max_z).contains(&pos.z)
            {
                continue;
            }
            if let Some((rx, rz, ry0, ry1, rv)) = run {
                if rx == pos.x && rz == pos.z && rv == voxel && pos.y == ry1 + 1 {
                    run = Some((rx, rz, ry0, pos.y, rv));
                    continue;
                }
                flush_run(
                    &mut opaque_buffers,
                    &mut transparent_buffers,
                    (rx, rz, ry0, ry1, rv),
                );
            }
            run = Some((pos.x, pos.z, pos.y, pos.y, voxel));
        }
        if let Some(r) = run {
            flush_run(&mut opaque_buffers, &mut transparent_buffers, r);
        }
    }

    ChunkMeshes {
        opaque: opaque_buffers.into_mesh(),
        transparent: transparent_buffers.into_mesh(),
        glass: None,
        glass_colored: None,
        tinted_glass_shadow: None,
        grass: None,
        visibility_mask: (1u64 << 36) - 1,
    }
}

/// Emits 3 double-sided intersecting oversized bushy-leaf cards (2 diagonal vertical + 1 mid horizontal)
/// for LOD1 trees so mid-range forests match LOD0 organic silhouettes without per-voxel card overhead.
#[allow(clippy::too_many_arguments)]
fn push_lod1_bushy_crown(
    buffers: &mut MeshBuffers,
    cx: f32,
    y0: f32,
    y1: f32,
    cz: f32,
    r: f32,
    layer: f32,
    color: [f32; 4],
) {
    const UV_FWD: [[f32; 2]; 4] = [[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
    const UV_REV: [[f32; 2]; 4] = [[1.0, 1.0], [1.0, 0.0], [0.0, 0.0], [0.0, 1.0]];
    const UV_FLAT: [[f32; 2]; 4] = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    let d = r * 0.92;
    let n_up = [0.0, 1.0, 0.0];

    // Diagonal card A (-X,-Z to +X,+Z)
    let a0 = [cx - d, y0, cz - d];
    let a1 = [cx - d, y1, cz - d];
    let a2 = [cx + d, y1, cz + d];
    let a3 = [cx + d, y0, cz + d];
    push_lod_textured_quad(buffers, [a0, a1, a2, a3], n_up, UV_FWD, layer, color);
    push_lod_textured_quad(buffers, [a3, a2, a1, a0], n_up, UV_REV, layer, color);

    // Diagonal card B (-X,+Z to +X,-Z)
    let b0 = [cx - d, y0, cz + d];
    let b1 = [cx - d, y1, cz + d];
    let b2 = [cx + d, y1, cz - d];
    let b3 = [cx + d, y0, cz - d];
    push_lod_textured_quad(buffers, [b0, b1, b2, b3], n_up, UV_FWD, layer, color);
    push_lod_textured_quad(buffers, [b3, b2, b1, b0], n_up, UV_REV, layer, color);

    // Horizontal crown card (double-sided)
    let ym = (y0 + y1) * 0.5;
    let c0 = [cx - r, ym, cz + r];
    let c1 = [cx + r, ym, cz + r];
    let c2 = [cx + r, ym, cz - r];
    let c3 = [cx - r, ym, cz - r];
    push_lod_textured_quad(buffers, [c0, c1, c2, c3], n_up, UV_FLAT, layer, color);
    push_lod_textured_quad(buffers, [c3, c2, c1, c0], n_up, UV_FLAT, layer, color);
}
