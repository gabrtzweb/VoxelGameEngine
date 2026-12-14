use super::*;
use crate::generation::{features, flora};
use crate::world::{CHUNK_VOLUME, Chunk};

impl TerrainGenerator {
    pub fn generate_chunk(&self, chunk_coordinate: IVec3) -> Chunk {
        let chunk_origin = chunk_coordinate * CHUNK_SIZE as i32;
        let chunk_min_y = chunk_origin.y;
        let chunk_max_y = chunk_min_y + CHUNK_SIZE as i32 - 1;

        // 1. Bedrock floor fast path: bottom layers below bedrock are 100% solid Dreadstone
        if chunk_max_y <= self.strata.bedrock_min_block_y {
            let mut chunk = Chunk::filled(Voxel::Mantle);
            chunk.set_subterranean(true);
            return chunk;
        }

        // 2. Sky fast path: if chunk is strictly above estimated max terrain height + canopy, return Air in O(1)
        let est_max = self.estimate_chunk_max_height(chunk_coordinate.x, chunk_coordinate.z);
        if chunk_min_y > est_max {
            return Chunk::filled(Voxel::Air);
        }

        let columns = self.get_or_build_chunk_columns(chunk_coordinate.x, chunk_coordinate.z);
        let mut maximum_filled_height = i32::MIN;
        let mut minimum_filled_height = i32::MAX;

        for col in columns.iter() {
            let col_top = col.terrain_height;
            let filled_height = col.water_level.unwrap_or(col_top).max(col_top) + 16;
            maximum_filled_height = maximum_filled_height.max(filled_height);
            minimum_filled_height = minimum_filled_height.min(col_top);
        }

        // Entire chunk is above terrain, water, AND any potential tree canopies
        if chunk_min_y > maximum_filled_height + 16 {
            return Chunk::filled(Voxel::Air);
        }

        let mut voxels = vec![Voxel::Air; CHUNK_VOLUME];
        let mut chunk_shapes: Vec<(usize, BlockShape, u8)> = Vec::new();
        let mut has_solid_voxels = false;
        let mut has_surface_overhang = false;

        if chunk_min_y <= maximum_filled_height {
            has_solid_voxels = true;

            for z in 0..CHUNK_SIZE {
                for x in 0..CHUNK_SIZE {
                    let column = columns[column_index(x, z)];
                    let world_x = chunk_origin.x + x as i32;
                    let world_z = chunk_origin.z + z as i32;
                    let mut cached_surface: Option<Voxel> = None;

                    for y in 0..CHUNK_SIZE {
                        let world_y = chunk_origin.y + y as i32;

                        let voxel = self.voxel_at_with_surface(
                            column,
                            world_x,
                            world_y,
                            world_z,
                            &mut cached_surface,
                        );
                        if voxel != Voxel::Air {
                            let idx = x + z * CHUNK_SIZE + y * CHUNK_SIZE * CHUNK_SIZE;
                            voxels[idx] = voxel;

                            if world_y > column.terrain_height
                                && voxel.is_collidable()
                                && !voxel.is_fluid()
                            {
                                has_surface_overhang = true;
                            }

                            if world_y == column.terrain_height
                                && column.surface_shape != BlockShape::Full
                            {
                                chunk_shapes.push((
                                    idx,
                                    column.surface_shape,
                                    column.shape_orientation,
                                ));
                            }
                        }
                    }
                }
            }

            // Surface Overhang & Basalt Outcrop Shaping: sculpt 3D surface rock mounds/outcrops
            // with stairs and slabs along curves, crests, and overhang undersides.
            if has_surface_overhang {
                let is_solid_world = |voxels_buf: &[Voxel], wx: i32, wy: i32, wz: i32| -> bool {
                    let lx = wx - chunk_origin.x;
                    let ly = wy - chunk_origin.y;
                    let lz = wz - chunk_origin.z;
                    if (0..CHUNK_SIZE as i32).contains(&lx)
                        && (0..CHUNK_SIZE as i32).contains(&ly)
                        && (0..CHUNK_SIZE as i32).contains(&lz)
                    {
                        let v = voxels_buf[lx as usize
                            + lz as usize * CHUNK_SIZE
                            + ly as usize * CHUNK_SIZE * CHUNK_SIZE];
                        v.is_collidable() && !v.is_fluid()
                    } else {
                        let col = if (0..CHUNK_SIZE as i32).contains(&lx)
                            && (0..CHUNK_SIZE as i32).contains(&lz)
                        {
                            columns[column_index(lx as usize, lz as usize)]
                        } else {
                            self.sample_column_cached(wx, wz)
                        };
                        let v = self.voxel_at(col, wx, wy, wz);
                        v.is_collidable() && !v.is_fluid()
                    }
                };

                for z in 0..CHUNK_SIZE {
                    for x in 0..CHUNK_SIZE {
                        let column = columns[column_index(x, z)];
                        let world_x = chunk_origin.x + x as i32;
                        let world_z = chunk_origin.z + z as i32;

                        for y in 0..CHUNK_SIZE {
                            let world_y = chunk_origin.y + y as i32;
                            if world_y <= column.terrain_height {
                                continue;
                            }
                            let idx = x + z * CHUNK_SIZE + y * CHUNK_SIZE * CHUNK_SIZE;
                            let voxel = voxels[idx];
                            if !voxel.is_collidable()
                                || voxel.is_fluid()
                                || voxel.is_shape_locked()
                                || voxel.is_crystal_solid_block()
                            {
                                continue;
                            }

                            let above_solid =
                                is_solid_world(&voxels, world_x, world_y + 1, world_z);
                            let below_solid =
                                is_solid_world(&voxels, world_x, world_y - 1, world_z);
                            let air_east = !is_solid_world(&voxels, world_x + 1, world_y, world_z);
                            let air_west = !is_solid_world(&voxels, world_x - 1, world_y, world_z);
                            let air_south = !is_solid_world(&voxels, world_x, world_y, world_z + 1);
                            let air_north = !is_solid_world(&voxels, world_x, world_y, world_z - 1);
                            let air_count = (air_east as u8)
                                + (air_west as u8)
                                + (air_south as u8)
                                + (air_north as u8);

                            if air_count == 0 {
                                continue;
                            }

                            let h = (world_x.wrapping_mul(374_761_393)
                                ^ world_y.wrapping_mul(265_443_576)
                                ^ world_z.wrapping_mul(668_265_263)
                                ^ (self.seed as i32))
                                .unsigned_abs()
                                % 100;

                            if !above_solid && below_solid {
                                if air_count == 1 {
                                    let stair_orient = if air_east {
                                        1 // Air at +X, step ascends toward -X
                                    } else if air_west {
                                        0 // Air at -X, step ascends toward +X
                                    } else if air_south {
                                        3 // Air at +Z, step ascends toward -Z
                                    } else {
                                        2 // Air at -Z, step ascends toward +Z
                                    };
                                    if h < 45 {
                                        chunk_shapes.push((idx, BlockShape::Stair, stair_orient));
                                    } else if h < 80 {
                                        chunk_shapes.push((idx, BlockShape::Slab, 0));
                                    }
                                } else if air_count == 2 {
                                    // Outer corner (adjacent air faces, not a thin wall)
                                    let is_opposite =
                                        (air_east && air_west) || (air_north && air_south);
                                    if !is_opposite && h < 75 {
                                        chunk_shapes.push((idx, BlockShape::Slab, 0));
                                    }
                                } else if air_count >= 3 && h < 65 {
                                    chunk_shapes.push((idx, BlockShape::Slab, 0));
                                }
                            } else if above_solid && !below_solid && air_count == 1 && h < 40 {
                                let inv_orient = if air_east {
                                    5
                                } else if air_west {
                                    4
                                } else if air_south {
                                    7
                                } else {
                                    6
                                };
                                if h < 25 {
                                    chunk_shapes.push((idx, BlockShape::Stair, inv_orient));
                                } else {
                                    chunk_shapes.push((idx, BlockShape::Slab, 1));
                                }
                            }
                        }
                    }
                }
            }
        }

        // Phase 20.5: Multi-Chunk Procedural Trees & Arboreal Crops (run BEFORE flora so pebbles,
        // rubble, and wild crops never spawn underneath tree trunks or buttress roots!)
        let wrote_trees = features::populate_chunk_trees(
            &mut voxels,
            &mut chunk_shapes,
            chunk_origin,
            self.seed,
            |wx, wz| {
                let lx = wx - chunk_origin.x;
                let lz = wz - chunk_origin.z;
                if (0..CHUNK_SIZE as i32).contains(&lx) && (0..CHUNK_SIZE as i32).contains(&lz) {
                    columns[column_index(lx as usize, lz as usize)]
                } else {
                    self.sample_column_cached(wx, wz)
                }
            },
            |wx, wy, wz, col| {
                let g = self.voxel_at(col, wx, wy, wz);
                if g.is_solid_opaque() && !g.is_fluid() && !g.is_empty() {
                    Some(g)
                } else {
                    None
                }
            },
        );
        if wrote_trees {
            has_solid_voxels = true;
        }

        // Surface Cobble/Mossy Rock Clusters & Ground Leaf Bushes (after trees so they never
        // collide with tree trunks, before flora so grass/flowers scatter cleanly around them)
        let wrote_surface_features = features::populate_chunk_boulders_and_bushes(
            &mut voxels,
            &mut chunk_shapes,
            chunk_origin,
            self.seed,
            |wx, wz| {
                let lx = wx - chunk_origin.x;
                let lz = wz - chunk_origin.z;
                if (0..CHUNK_SIZE as i32).contains(&lx) && (0..CHUNK_SIZE as i32).contains(&lz) {
                    columns[column_index(lx as usize, lz as usize)]
                } else {
                    self.sample_column_cached(wx, wz)
                }
            },
            |wx, wy, wz, col| {
                let g = self.voxel_at(col, wx, wy, wz);
                if g.is_solid_opaque() && !g.is_fluid() && !g.is_empty() {
                    Some(g)
                } else {
                    None
                }
            },
        );
        if wrote_surface_features {
            has_solid_voxels = true;
        }

        // Phase 20 (Blocks 1..4): Surface Scatter, Flora, Wild Crops, Marine & Cave Features
        let shapes_before_flora = chunk_shapes.len();
        flora::populate_chunk_flora(
            &mut voxels,
            &mut chunk_shapes,
            &columns,
            chunk_origin,
            self.seed,
            |wx, wy, wz, col| self.voxel_at(col, wx, wy, wz),
        );
        if !has_solid_voxels && chunk_shapes.len() > shapes_before_flora {
            has_solid_voxels = true;
        }

        if !has_solid_voxels {
            return Chunk::filled(Voxel::Air);
        }

        let mut chunk = Chunk::from_voxels(voxels);
        for (idx, shape, orientation) in chunk_shapes {
            let (lx, ly, lz) = Chunk::index_to_xyz(idx);
            chunk.set_shape(lx, ly, lz, shape, orientation);
        }

        let is_subterranean = chunk_max_y < minimum_filled_height;
        chunk.set_subterranean(is_subterranean);

        chunk
    }

}
