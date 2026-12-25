use super::*;
use crate::generation::{features, flora};
use crate::world::{CHUNK_VOLUME, Chunk};

impl TerrainGenerator {
    pub fn generate_chunk(&self, chunk_coordinate: IVec3) -> Chunk {
        if self.block_lab_mode {
            return self.generate_block_lab_chunk(chunk_coordinate);
        }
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

    fn generate_block_lab_chunk(&self, chunk_coordinate: IVec3) -> Chunk {
        if chunk_coordinate.x < DISPLAY_WORLD_CHUNK_MIN_X
            || chunk_coordinate.x > DISPLAY_WORLD_CHUNK_MAX_X
            || chunk_coordinate.z < DISPLAY_WORLD_CHUNK_MIN_Z
            || chunk_coordinate.z > DISPLAY_WORLD_CHUNK_MAX_Z
        {
            return Chunk::filled(Voxel::Air);
        }

        let chunk_origin = chunk_coordinate * CHUNK_SIZE as i32;
        let chunk_min_y = chunk_origin.y;
        let chunk_max_y = chunk_min_y + CHUNK_SIZE as i32 - 1;

        if chunk_min_y > DISPLAY_WORLD_MAX_Y || chunk_max_y < 0 {
            return Chunk::filled(Voxel::Air);
        }

        let layout = get_or_init_display_world_layout();

        let mut voxels = vec![Voxel::Air; CHUNK_VOLUME];
        let mut chunk_shapes: Vec<(usize, BlockShape, u8)> = Vec::new();

        for y in 0..CHUNK_SIZE {
            let wy = chunk_min_y + y as i32;
            if !(0..=DISPLAY_WORLD_MAX_Y).contains(&wy) {
                continue;
            }

            for z in 0..CHUNK_SIZE {
                let wz = chunk_origin.z + z as i32;
                for x in 0..CHUNK_SIZE {
                    let wx = chunk_origin.x + x as i32;
                    let idx = x + z * CHUNK_SIZE + y * CHUNK_SIZE * CHUNK_SIZE;

                    if let Some(&(v, sh, orient)) = layout.overrides.get(&(wx, wy, wz)) {
                        voxels[idx] = v;
                        if sh != BlockShape::Full || orient != 0 {
                            chunk_shapes.push((idx, sh, orient));
                        }
                    } else {
                        voxels[idx] = display_world_base_voxel(wx, wy, wz);
                    }
                }
            }
        }

        let mut chunk = Chunk::from_voxels(voxels);
        for (idx, shape, orientation) in chunk_shapes {
            let (lx, ly, lz) = Chunk::index_to_xyz(idx);
            chunk.set_shape(lx, ly, lz, shape, orientation);
        }
        chunk
    }
}

pub const DISPLAY_WORLD_CHUNK_MIN_X: i32 = -5;
pub const DISPLAY_WORLD_CHUNK_MAX_X: i32 = 25;
pub const DISPLAY_WORLD_CHUNK_MIN_Z: i32 = -5;
pub const DISPLAY_WORLD_CHUNK_MAX_Z: i32 = 14;
pub const DISPLAY_WORLD_CHUNK_MAX_Y: i32 = 4;
pub const DISPLAY_WORLD_MAX_Y: i32 = 79;
pub const DISPLAY_WORLD_LAYOUT_PATH: &str = "assets/worlds/display_world.dworld";

#[derive(Clone)]
struct BlockLabLayout {
    overrides: std::collections::HashMap<(i32, i32, i32), (Voxel, BlockShape, u8)>,
    top_surface: std::collections::HashMap<(i32, i32), (i16, Voxel)>,
}

impl BlockLabLayout {
    fn from_overrides(
        overrides: std::collections::HashMap<(i32, i32, i32), (Voxel, BlockShape, u8)>,
    ) -> Self {
        let mut top_surface: std::collections::HashMap<(i32, i32), (i16, Voxel)> =
            std::collections::HashMap::with_capacity(overrides.len() / 2 + 64);
        for (&(wx, wy, wz), &(v, _, _)) in &overrides {
            if wy < 13 || v == Voxel::Air || v.is_prefab_marker() {
                continue;
            }
            let h = wy as i16;
            top_surface
                .entry((wx, wz))
                .and_modify(|cur| {
                    if h > cur.0 {
                        *cur = (h, v);
                    }
                })
                .or_insert((h, v));
        }
        Self {
            overrides,
            top_surface,
        }
    }
}

/// Fast O(1) lookup into the cached Display World layout (never regenerates chunks).
pub fn sample_display_world_cached(wx: i32, wy: i32, wz: i32) -> (Voxel, BlockShape, u8) {
    let layout = get_or_init_display_world_layout();
    if let Some(&entry) = layout.overrides.get(&(wx, wy, wz)) {
        entry
    } else {
        (display_world_base_voxel(wx, wy, wz), BlockShape::Full, 0)
    }
}

/// Fast O(1) top-surface lookup for World Map & Minimap inside Display World bounds.
pub fn sample_display_world_top_surface(wx: i32, wz: i32) -> Option<(i16, Voxel)> {
    let min_x = DISPLAY_WORLD_CHUNK_MIN_X * CHUNK_SIZE as i32;
    let max_x = (DISPLAY_WORLD_CHUNK_MAX_X + 1) * CHUNK_SIZE as i32 - 1;
    let min_z = DISPLAY_WORLD_CHUNK_MIN_Z * CHUNK_SIZE as i32;
    let max_z = (DISPLAY_WORLD_CHUNK_MAX_Z + 1) * CHUNK_SIZE as i32 - 1;
    if !(min_x..=max_x).contains(&wx) || !(min_z..=max_z).contains(&wz) {
        return None;
    }
    let layout = get_or_init_display_world_layout();
    if let Some(&top) = layout.top_surface.get(&(wx, wz)) {
        Some(top)
    } else {
        Some((13, display_world_base_voxel(wx, 13, wz)))
    }
}

static DISPLAY_WORLD_CACHE: std::sync::OnceLock<
    std::sync::RwLock<Option<std::sync::Arc<BlockLabLayout>>>,
> = std::sync::OnceLock::new();

#[inline]
pub fn display_world_base_voxel(wx: i32, wy: i32, wz: i32) -> Voxel {
    match wy {
        0 => Voxel::Mantle,
        1..=3 => Voxel::Basalt,
        4..=6 => Voxel::Gabbro,
        7..=9 => Voxel::Limestone,
        10..=12 => Voxel::LoamDirt,
        13 => {
            if (10..=66).contains(&wx) && (-74..=-64).contains(&wz) {
                Voxel::Grass
            } else {
                Voxel::NullBlockPrototypeBlack
            }
        }
        _ => Voxel::Air,
    }
}

fn get_or_init_display_world_layout() -> std::sync::Arc<BlockLabLayout> {
    let lock = DISPLAY_WORLD_CACHE.get_or_init(|| std::sync::RwLock::new(None));
    if let Ok(guard) = lock.read()
        && let Some(ref arc) = *guard
    {
        return arc.clone();
    }
    let loaded = load_display_world_file()
        .unwrap_or_else(build_default_display_world_layout);
    let arc = std::sync::Arc::new(loaded);
    if let Ok(mut guard) = lock.write() {
        *guard = Some(arc.clone());
    }
    arc
}

fn load_display_world_file() -> Option<BlockLabLayout> {
    let text = std::fs::read_to_string(DISPLAY_WORLD_LAYOUT_PATH).ok()?;
    let mut lines = text.lines();
    if lines.next()?.trim() != "DISPLAY_WORLD_V1" {
        return None;
    }
    let pal_header = lines.next()?.trim();
    let pal_count: usize = pal_header.strip_prefix("PALETTE ")?.parse().ok()?;
    let mut palette = Vec::with_capacity(pal_count);
    for _ in 0..pal_count {
        let id = lines.next()?.trim();
        palette.push(Voxel::from_id(id).unwrap_or(Voxel::Air));
    }
    let blk_header = lines.next()?.trim();
    let blk_count: usize = blk_header.strip_prefix("BLOCKS ")?.parse().ok()?;
    let mut overrides = std::collections::HashMap::with_capacity(blk_count);
    for line in lines {
        let mut parts = line.split_whitespace();
        let (Some(x_s), Some(y_s), Some(z_s), Some(p_s), Some(s_s), Some(o_s)) = (
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
        ) else {
            continue;
        };
        let (Ok(wx), Ok(wy), Ok(wz), Ok(pi), Ok(sh_u8), Ok(orient)) = (
            x_s.parse::<i32>(),
            y_s.parse::<i32>(),
            z_s.parse::<i32>(),
            p_s.parse::<usize>(),
            s_s.parse::<usize>(),
            o_s.parse::<u8>(),
        ) else {
            continue;
        };
        if let Some(&v) = palette.get(pi) {
            let sh = BlockShape::all().get(sh_u8).copied().unwrap_or(BlockShape::Full);
            overrides.insert((wx, wy, wz), (v, sh, orient));
        }
    }
    Some(BlockLabLayout::from_overrides(overrides))
}

/// Saves the current Display World island (including all user edits) to `assets/worlds/display_world.dworld`
/// and refreshes the in-memory generator layout cache. Unloaded chunks are preserved directly from cache
/// in O(1) so saves remain near-instant regardless of island size.
pub fn save_display_world_layout(
    world: &crate::world::VoxelWorld,
    _generator: &TerrainGenerator,
) -> Result<usize, String> {
    use std::collections::{HashMap, HashSet};
    use std::fmt::Write as _;

    let cached_layout = get_or_init_display_world_layout();
    let mut loaded_coords: HashSet<IVec3> = HashSet::new();
    let mut entries: Vec<(i32, i32, i32, Voxel, BlockShape, u8)> =
        Vec::with_capacity(cached_layout.overrides.len() + 2048);

    // 1. Scan only chunks that are currently loaded in memory
    for cx in DISPLAY_WORLD_CHUNK_MIN_X..=DISPLAY_WORLD_CHUNK_MAX_X {
        for cz in DISPLAY_WORLD_CHUNK_MIN_Z..=DISPLAY_WORLD_CHUNK_MAX_Z {
            for cy in 0..=DISPLAY_WORLD_CHUNK_MAX_Y {
                let coord = IVec3::new(cx, cy, cz);
                let Some(chunk) = world.get_chunk(coord) else {
                    continue;
                };
                loaded_coords.insert(coord);
                let origin = coord * CHUNK_SIZE as i32;
                for y in 0..CHUNK_SIZE {
                    let wy = origin.y + y as i32;
                    for z in 0..CHUNK_SIZE {
                        let wz = origin.z + z as i32;
                        for x in 0..CHUNK_SIZE {
                            let wx = origin.x + x as i32;
                            let v = chunk.get(x, y, z);
                            let (sh, orient) = chunk.get_shape(x, y, z);
                            if v != display_world_base_voxel(wx, wy, wz)
                                || sh != BlockShape::Full
                                || orient != 0
                            {
                                entries.push((wx, wy, wz, v, sh, orient));
                            }
                        }
                    }
                }
            }
        }
    }

    // 2. Preserve all cached overrides belonging to unloaded chunks verbatim
    for (&(wx, wy, wz), &(v, sh, orient)) in &cached_layout.overrides {
        let coord = IVec3::new(
            wx.div_euclid(CHUNK_SIZE as i32),
            wy.div_euclid(CHUNK_SIZE as i32),
            wz.div_euclid(CHUNK_SIZE as i32),
        );
        if !loaded_coords.contains(&coord) {
            entries.push((wx, wy, wz, v, sh, orient));
        }
    }

    entries.sort_by_key(|e| (e.1, e.2, e.0));

    let mut palette: Vec<Voxel> = Vec::new();
    let mut pal_map: HashMap<Voxel, usize> = HashMap::new();
    for &(_, _, _, v, _, _) in &entries {
        if let std::collections::hash_map::Entry::Vacant(e) = pal_map.entry(v) {
            let idx = palette.len();
            e.insert(idx);
            palette.push(v);
        }
    }

    let mut out = String::with_capacity(entries.len() * 24 + 256);
    let _ = writeln!(out, "DISPLAY_WORLD_V1");
    let _ = writeln!(out, "PALETTE {}", palette.len());
    for v in &palette {
        let _ = writeln!(out, "{}", v.id());
    }
    let _ = writeln!(out, "BLOCKS {}", entries.len());
    for (wx, wy, wz, v, sh, orient) in &entries {
        let pi = pal_map[v];
        let _ = writeln!(out, "{wx} {wy} {wz} {pi} {} {orient}", *sh as u8);
    }

    if let Some(parent) = std::path::Path::new(DISPLAY_WORLD_LAYOUT_PATH).parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(DISPLAY_WORLD_LAYOUT_PATH, out).map_err(|e| e.to_string())?;

    let saved_count = entries.len();
    let mut overrides = HashMap::with_capacity(saved_count);
    for (wx, wy, wz, v, sh, orient) in entries {
        overrides.insert((wx, wy, wz), (v, sh, orient));
    }
    let lock = DISPLAY_WORLD_CACHE.get_or_init(|| std::sync::RwLock::new(None));
    if let Ok(mut guard) = lock.write() {
        *guard = Some(std::sync::Arc::new(BlockLabLayout::from_overrides(overrides)));
    }
    Ok(saved_count)
}

fn build_default_display_world_layout() -> BlockLabLayout {
            use std::collections::{HashMap, HashSet};
            let mut map: HashMap<(i32, i32, i32), (Voxel, BlockShape, u8)> = HashMap::new();
            let mut placed: HashSet<Voxel> = HashSet::new();

            let mut set_block_orient =
                |wx: i32, wy: i32, wz: i32, v: Voxel, orient: u8| {
                    map.insert((wx, wy, wz), (v, v.default_shape(), orient));
                };
            macro_rules! set_block {
                ($wx:expr, $wy:expr, $wz:expr, $v:expr) => {{
                    let v = $v;
                    let orient = if v.is_pebble() || v == Voxel::VegeLeafLitter {
                        3 << 2
                    } else {
                        0
                    };
                    set_block_orient($wx, $wy, $wz, v, orient);
                }};
            }

            // Collect ordered world blocks from catalog groups
            let mut all_world_blocks: Vec<Voxel> = Vec::new();
            let mut soils_and_rocks: Vec<Voxel> = Vec::new();
            let mut aquatic_blocks: Vec<Voxel> = Vec::new();

            for &(group_name, blocks) in Voxel::catalog_groups() {
                for &v in blocks {
                    if v.is_empty() || v.is_inventory_only_item() {
                        continue;
                    }
                    all_world_blocks.push(v);
                    if (group_name == "Soils & Turfs"
                        || group_name == "Rocks & Pebbles"
                        || v.id().contains("_bricks")
                        || v.id().ends_with("_planks"))
                        && v.default_shape() == BlockShape::Full
                        && !v.is_carpet()
                    {
                        soils_and_rocks.push(v);
                    } else if group_name == "Aquatic & Corals" {
                        aquatic_blocks.push(v);
                    }
                }
            }

            // 1. Liquids Zone: 2x2 pools, 2 blocks deep (wy=12..=13 liquid, wy=11 floor, NullBlockPrototypeBlack rim)
            let liquids = [
                Voxel::LiquidWater,
                Voxel::LiquidSpringWater,
                Voxel::LiquidLava,
                Voxel::LiquidCoreMagma,
                Voxel::LiquidMolten,
                Voxel::LiquidAcid,
                Voxel::LiquidBlood,
                Voxel::LiquidMilk,
                Voxel::LiquidOoze,
                Voxel::LiquidSludge,
                Voxel::LiquidTar,
            ];
            let liq_z0 = 4;
            // First lay NullBlockPrototypeBlack surround & pool bottoms so adjacent pools stay cleanly separated
            for i in 0..liquids.len() {
                let bx = 4 + (i as i32) * 3;
                for dz in -1..=2 {
                    for dx in -1..=2 {
                        for wy in 11..=13 {
                            set_block!(bx + dx, wy, liq_z0 + dz, Voxel::NullBlockPrototypeBlack);
                        }
                    }
                }
            }
            // Carve each 2x2x2 liquid volume
            for (i, &liq) in liquids.iter().enumerate() {
                placed.insert(liq);
                let bx = 4 + (i as i32) * 3;
                for dz in 0..=1 {
                    for dx in 0..=1 {
                        for wy in 12..=13 {
                            set_block!(bx + dx, wy, liq_z0 + dz, liq);
                        }
                    }
                }
            }

            // 2. Soils & Rocks Zone: 2-wide x 3-deep floor (wy=13) + 2-wide x 2-tall back wall (wy=14..=15)
            let sr_cols = 12i32;
            let sr_z0 = 8i32;
            for (i, &v) in soils_and_rocks.iter().enumerate() {
                placed.insert(v);
                let col = (i as i32) % sr_cols;
                let row = (i as i32) / sr_cols;
                let bx = 4 + col * 3;
                let bz = sr_z0 + row * 4;
                for dx in 0..=1 {
                    for dz in 0..=2 {
                        set_block!(bx + dx, 13, bz + dz, v);
                    }
                    for wy in 14..=15 {
                        set_block!(bx + dx, wy, bz + 2, v);
                    }
                }
            }
            let sr_rows = ((soils_and_rocks.len() as i32) + sr_cols - 1) / sr_cols;

            // 3. Columns (1x3 pillars) & Leaves (2x2x2 cubes)
            let mut columns: Vec<Voxel> = Vec::new();
            let mut leaves: Vec<Voxel> = Vec::new();
            for &v in &all_world_blocks {
                if placed.contains(&v) {
                    continue;
                }
                if v.is_leaves() {
                    leaves.push(v);
                } else if v.is_axis_aligned() && v != Voxel::GeothermalVent
                    && !matches!(v, Voxel::HayBale | Voxel::RiceBale | Voxel::StrawBale)
                    || matches!(v, Voxel::WildCactus | Voxel::WildBambooStalk | Voxel::MushroomStem)
                {
                    columns.push(v);
                }
            }

            let col_z0 = sr_z0 + sr_rows * 4 + 2;
            let col_per_row = 18i32;
            for (i, &v) in columns.iter().enumerate() {
                placed.insert(v);
                let col = (i as i32) % col_per_row;
                let row = (i as i32) / col_per_row;
                let wx = 4 + col * 2;
                let wz = col_z0 + row * 2;
                for wy in 14..=16 {
                    set_block!(wx, wy, wz, v);
                }
            }
            let col_rows = ((columns.len() as i32) + col_per_row - 1) / col_per_row;

            let leaves_z0 = col_z0 + col_rows * 2 + 2;
            let leaves_per_row = 12i32;
            for (i, &v) in leaves.iter().enumerate() {
                placed.insert(v);
                let col = (i as i32) % leaves_per_row;
                let row = (i as i32) / leaves_per_row;
                let bx = 4 + col * 3;
                let bz = leaves_z0 + row * 3;
                for dx in 0..=1 {
                    for dz in 0..=1 {
                        for wy in 14..=15 {
                            set_block!(bx + dx, wy, bz + dz, v);
                        }
                    }
                }
            }
            let leaves_rows = ((leaves.len() as i32) + leaves_per_row - 1) / leaves_per_row;

            // 4. Aquatic Trench Zone: 5-block-deep water trench (wy=9..=13 LiquidWater, wy=8 NullBlockPrototypeBlack floor)
            enum AquaticExhibit {
                Single(Voxel),
                StackedAlgae(Voxel, Voxel),
                Double(Voxel, Voxel),
                Floating(Voxel),
            }
            let mut aq_exhibits: Vec<AquaticExhibit> = Vec::new();
            let algae_pairs = [
                (Voxel::AlgaeBullwhipPlant, Voxel::AlgaeBullwhip),
                (Voxel::AlgaeDelesseriaPlant, Voxel::AlgaeDelesseria),
                (Voxel::AlgaeKelpPlant, Voxel::AlgaeKelp),
                (Voxel::AlgaeSargassumPlant, Voxel::AlgaeSargassum),
            ];
            for (body, tip) in algae_pairs {
                placed.insert(body);
                placed.insert(tip);
                aq_exhibits.push(AquaticExhibit::StackedAlgae(body, tip));
            }
            placed.insert(Voxel::SeagrassBody);
            placed.insert(Voxel::SeagrassTip);
            aq_exhibits.push(AquaticExhibit::Double(Voxel::SeagrassBody, Voxel::SeagrassTip));

            for &v in &aquatic_blocks {
                if placed.contains(&v) {
                    continue;
                }
                placed.insert(v);
                if v.is_flat_pad_const() {
                    aq_exhibits.push(AquaticExhibit::Floating(v));
                } else {
                    aq_exhibits.push(AquaticExhibit::Single(v));
                }
            }

            let aq_cols = 12i32;
            let aq_rows = ((aq_exhibits.len() as i32) + aq_cols - 1) / aq_cols;
            let trench_x0 = 4i32;
            let trench_x1 = 4 + aq_cols * 2 + 1;
            let trench_z0 = leaves_z0 + leaves_rows * 3 + 2;
            let trench_z1 = trench_z0 + aq_rows * 2 + 1;

            // Carve trench water and NullBlockPrototypeBlack basin
            for wx in (trench_x0 - 1)..=(trench_x1 + 1) {
                for wz in (trench_z0 - 1)..=(trench_z1 + 1) {
                    let is_wall =
                        wx < trench_x0 || wx > trench_x1 || wz < trench_z0 || wz > trench_z1;
                    set_block!(wx, 8, wz, Voxel::NullBlockPrototypeBlack);
                    for wy in 9..=13 {
                        set_block!(
                            wx,
                            wy,
                            wz,
                            if is_wall {
                                Voxel::NullBlockPrototypeBlack
                            } else {
                                Voxel::LiquidWater
                            }
                        );
                    }
                }
            }
            // Place aquatic exhibits inside trench
            for (i, ex) in aq_exhibits.into_iter().enumerate() {
                let col = (i as i32) % aq_cols;
                let row = (i as i32) / aq_cols;
                let wx = trench_x0 + 1 + col * 2;
                let wz = trench_z0 + 1 + row * 2;
                match ex {
                    AquaticExhibit::Single(v) => {
                        if v == Voxel::GeothermalVent {
                            for wy in 9..=11 {
                                set_block!(wx, wy, wz, v);
                            }
                        } else {
                            set_block!(wx, 9, wz, v);
                        }
                    }
                    AquaticExhibit::StackedAlgae(body, tip) => {
                        for wy in 9..=11 {
                            set_block!(wx, wy, wz, body);
                        }
                        set_block!(wx, 12, wz, tip);
                    }
                    AquaticExhibit::Double(body, tip) => {
                        set_block!(wx, 9, wz, body);
                        set_block!(wx, 10, wz, tip);
                    }
                    AquaticExhibit::Floating(v) => {
                        set_block!(wx, 14, wz, v);
                    }
                }
            }

            // 5. General Compact Square Grid (remaining blocks + paired multi-height terrestrial plants)
            enum GridExhibit {
                Single(Voxel),
                StandingPair(Voxel, Voxel),
                HangingPair(Voxel, Voxel, Voxel),
                ElevatedCarpet(Voxel),
                WallVine,
            }
            let mut grid_exhibits: Vec<GridExhibit> = Vec::new();

            let standing_pairs = [
                (Voxel::VegeCattailBody, Voxel::VegeCattailTip),
                (Voxel::VegeJungleFernBody, Voxel::VegeJungleFernTip),
                (Voxel::VegeSeaOatsBody, Voxel::VegeSeaOatsTip),
                (Voxel::VegeSilvergrassBody, Voxel::VegeSilvergrassTip),
                (Voxel::WildSugarCaneBody, Voxel::WildSugarCaneTip),
                (Voxel::WildRiceBody, Voxel::WildRiceTip),
            ];
            for (body, tip) in standing_pairs {
                placed.insert(body);
                placed.insert(tip);
                grid_exhibits.push(GridExhibit::StandingPair(body, tip));
            }

            let hanging_pairs = [
                (
                    Voxel::Moss,
                    Voxel::VegeHangingCaveVinesBody,
                    Voxel::VegeHangingCaveVinesTip,
                ),
                (
                    Voxel::Moss,
                    Voxel::VegeMossHangingBody,
                    Voxel::VegeMossHangingTip,
                ),
                (
                    Voxel::ArcticMoss,
                    Voxel::VegeArcticMossHangingBody,
                    Voxel::VegeArcticMossHangingTip,
                ),
            ];
            for (support, body, tip) in hanging_pairs {
                placed.insert(body);
                placed.insert(tip);
                grid_exhibits.push(GridExhibit::HangingPair(support, body, tip));
            }

            for carpet in [Voxel::MossCarpet, Voxel::ArcticMossCarpet] {
                if placed.insert(carpet) {
                    grid_exhibits.push(GridExhibit::ElevatedCarpet(carpet));
                }
            }
            if placed.insert(Voxel::VegeVines) {
                grid_exhibits.push(GridExhibit::WallVine);
            }

            // Candle and CandleLit are the same block in unlit/lit state
            placed.insert(Voxel::CandleLit);

            for v in all_world_blocks {
                if placed.insert(v) {
                    grid_exhibits.push(GridExhibit::Single(v));
                }
            }

            let grid_cols = (grid_exhibits.len() as f32).sqrt().ceil() as i32;
            let grid_z0 = trench_z1 + 4;
            for (i, ex) in grid_exhibits.into_iter().enumerate() {
                let col = (i as i32) % grid_cols;
                let row = (i as i32) / grid_cols;
                let wx = 4 + col * 2;
                let wz = grid_z0 + row * 2;
                match ex {
                    GridExhibit::Single(v) => set_block!(wx, 14, wz, v),
                    GridExhibit::StandingPair(body, tip) => {
                        set_block!(wx, 14, wz, body);
                        set_block!(wx, 15, wz, tip);
                    }
                    GridExhibit::HangingPair(support, body, tip) => {
                        set_block!(wx, 18, wz, support);
                        set_block!(wx, 17, wz, body);
                        set_block!(wx, 16, wz, body);
                        set_block!(wx, 15, wz, tip);
                    }
                    GridExhibit::ElevatedCarpet(carpet) => {
                        set_block!(wx, 14, wz, Voxel::Limestone);
                        set_block!(wx, 15, wz, carpet);
                    }
                    GridExhibit::WallVine => {
                        set_block!(wx, 14, wz, Voxel::Limestone);
                        set_block!(wx, 15, wz, Voxel::Limestone);
                        set_block_orient(wx, 14, wz - 1, Voxel::VegeVines, 3);
                        set_block_orient(wx, 15, wz - 1, Voxel::VegeVines, 3);
                    }
                }
            }

    BlockLabLayout::from_overrides(map)
}
