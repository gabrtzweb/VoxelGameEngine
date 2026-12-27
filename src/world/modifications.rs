use bevy::{platform::collections::HashMap, prelude::*};

use super::{
    block::{BlockShape, Voxel},
    chunk::Chunk,
    storage::VoxelWorld,
};

#[derive(Clone, Debug, Default)]
pub struct LodRegionMods {
    /// Non-empty, non-prefab-marker player-placed blocks inside the LOD region, sorted by `(x, z, y)`.
    pub placed_blocks: Vec<(IVec3, Voxel)>,
    /// World `(wx, wz)` -> list of `wy`s broken/replaced with air.
    pub broken_blocks: HashMap<(i32, i32), Vec<i32>>,
    /// All world `(wx, wz)` columns touched by player edits in this region.
    pub modified_columns: bevy::platform::collections::HashSet<(i32, i32)>,
}

#[derive(Resource, Default)]
pub struct WorldModificationStore {
    chunks: HashMap<IVec3, HashMap<UVec3, Voxel>>,
    shapes: HashMap<IVec3, HashMap<UVec3, (BlockShape, u8)>>,
    extra_slabs: HashMap<IVec3, HashMap<UVec3, Option<(Voxel, u8)>>>,
    fluid_levels: HashMap<IVec3, HashMap<UVec3, u8>>,
    column_revisions: HashMap<IVec2, u64>,
    next_revision: u64,
}

impl WorldModificationStore {
    pub fn record(&mut self, world_voxel: IVec3, voxel: Voxel) {
        let (chunk_coordinate, local_coordinate) = VoxelWorld::world_voxel_to_chunk(world_voxel);

        self.chunks
            .entry(chunk_coordinate)
            .or_default()
            .insert(local_coordinate, voxel);
        self.next_revision = self.next_revision.wrapping_add(1).max(1);
        self.column_revisions.insert(
            IVec2::new(chunk_coordinate.x, chunk_coordinate.z),
            self.next_revision,
        );

        if voxel.is_empty() {
            if let Some(shape_map) = self.shapes.get_mut(&chunk_coordinate) {
                shape_map.remove(&local_coordinate);
            }
            if let Some(extra_map) = self.extra_slabs.get_mut(&chunk_coordinate) {
                extra_map.remove(&local_coordinate);
            }
            if let Some(fluid_map) = self.fluid_levels.get_mut(&chunk_coordinate) {
                fluid_map.remove(&local_coordinate);
            }
        }
    }

    pub fn record_shape(&mut self, world_voxel: IVec3, shape: BlockShape, orientation: u8) {
        let (chunk_coordinate, local_coordinate) = VoxelWorld::world_voxel_to_chunk(world_voxel);

        if shape == BlockShape::Full && orientation == 0 {
            if let Some(shape_map) = self.shapes.get_mut(&chunk_coordinate) {
                shape_map.remove(&local_coordinate);
            }
        } else {
            self.shapes
                .entry(chunk_coordinate)
                .or_default()
                .insert(local_coordinate, (shape, orientation));
        }
    }

    pub fn record_extra_slab(&mut self, world_voxel: IVec3, extra_slab: Option<(Voxel, u8)>) {
        let (chunk_coordinate, local_coordinate) = VoxelWorld::world_voxel_to_chunk(world_voxel);

        self.extra_slabs
            .entry(chunk_coordinate)
            .or_default()
            .insert(local_coordinate, extra_slab);
    }

    pub fn record_fluid_level(&mut self, world_voxel: IVec3, level: u8) {
        let (chunk_coordinate, local_coordinate) = VoxelWorld::world_voxel_to_chunk(world_voxel);

        if level == 0 {
            if let Some(fluid_map) = self.fluid_levels.get_mut(&chunk_coordinate) {
                fluid_map.remove(&local_coordinate);
            }
        } else {
            self.fluid_levels
                .entry(chunk_coordinate)
                .or_default()
                .insert(local_coordinate, level);
        }
    }

    pub fn has_modifications(&self, chunk_coordinate: IVec3) -> bool {
        self.chunks.contains_key(&chunk_coordinate)
            || self.shapes.contains_key(&chunk_coordinate)
            || self.extra_slabs.contains_key(&chunk_coordinate)
            || self.fluid_levels.contains_key(&chunk_coordinate)
    }

    pub fn apply_to_chunk(&self, chunk_coordinate: IVec3, chunk: &mut Chunk) {
        if let Some(modifications) = self.chunks.get(&chunk_coordinate) {
            for (&local_coordinate, &voxel) in modifications {
                chunk.set(
                    local_coordinate.x as usize,
                    local_coordinate.y as usize,
                    local_coordinate.z as usize,
                    voxel,
                );
            }
        }

        if let Some(shape_mods) = self.shapes.get(&chunk_coordinate) {
            for (&local_coordinate, &(shape, orientation)) in shape_mods {
                chunk.set_shape(
                    local_coordinate.x as usize,
                    local_coordinate.y as usize,
                    local_coordinate.z as usize,
                    shape,
                    orientation,
                );
            }
        }

        if let Some(extra_mods) = self.extra_slabs.get(&chunk_coordinate) {
            for (&local_coordinate, &extra_slab) in extra_mods {
                chunk.set_extra_slab(
                    local_coordinate.x as usize,
                    local_coordinate.y as usize,
                    local_coordinate.z as usize,
                    extra_slab,
                );
            }
        }

        if let Some(fluid_mods) = self.fluid_levels.get(&chunk_coordinate) {
            for (&local_coordinate, &level) in fluid_mods {
                chunk.set_fluid_level(
                    local_coordinate.x as usize,
                    local_coordinate.y as usize,
                    local_coordinate.z as usize,
                    level,
                );
            }
        }
    }

    pub fn clear(&mut self) {
        self.chunks.clear();
        self.shapes.clear();
        self.extra_slabs.clear();
        self.fluid_levels.clear();
        self.column_revisions.clear();
        self.next_revision = 0;
    }

    /// Returns a monotonic revision token for all columns inside `[chunk_origin..+extent]`.
    /// Returns `0` when no player edits exist in the region.
    pub fn region_revision(&self, chunk_origin: IVec2, chunk_extent: i32) -> u64 {
        let mut rev = 0u64;
        let mut any = false;
        for dx in 0..chunk_extent {
            for dz in 0..chunk_extent {
                if let Some(&r) = self
                    .column_revisions
                    .get(&IVec2::new(chunk_origin.x + dx, chunk_origin.y + dz))
                {
                    rev = rev.wrapping_add(r);
                    any = true;
                }
            }
        }
        if any { rev.max(1) } else { 0 }
    }

    /// Snapshots player-placed and broken blocks inside an LOD region for background meshing.
    pub fn snapshot_lod_region(
        &self,
        chunk_origin: IVec2,
        chunk_extent: i32,
    ) -> Option<LodRegionMods> {
        if self.region_revision(chunk_origin, chunk_extent) == 0 {
            return None;
        }
        let max_cx = chunk_origin.x + chunk_extent;
        let max_cz = chunk_origin.y + chunk_extent;
        let cs = super::chunk::CHUNK_SIZE as i32;
        let mut mods = LodRegionMods::default();
        for (&cc, map) in &self.chunks {
            if !(chunk_origin.x..max_cx).contains(&cc.x)
                || !(chunk_origin.y..max_cz).contains(&cc.z)
            {
                continue;
            }
            let base = cc * cs;
            for (&lc, &voxel) in map {
                let wx = base.x + lc.x as i32;
                let wy = base.y + lc.y as i32;
                let wz = base.z + lc.z as i32;
                mods.modified_columns.insert((wx, wz));
                if voxel.is_empty() {
                    mods.broken_blocks.entry((wx, wz)).or_default().push(wy);
                } else if !voxel.is_prefab_marker() {
                    mods.placed_blocks.push((IVec3::new(wx, wy, wz), voxel));
                }
            }
        }
        if mods.modified_columns.is_empty() {
            return None;
        }
        mods.placed_blocks.sort_by_key(|(p, _)| (p.x, p.z, p.y));
        Some(mods)
    }

    pub fn modified_chunks(&self) -> Vec<IVec3> {
        let mut coords: Vec<IVec3> = self
            .chunks
            .keys()
            .chain(self.shapes.keys())
            .chain(self.extra_slabs.keys())
            .chain(self.fluid_levels.keys())
            .copied()
            .collect();
        coords.sort_by_key(|c| (c.x, c.y, c.z));
        coords.dedup();
        coords
    }

    /// Encodes all modified chunks, shapes, extra slabs, and fluid levels into a compact binary delta.
    pub fn export_binary(&self) -> Vec<u8> {
        let mut palette: Vec<Voxel> = Vec::new();
        let mut pal_map: HashMap<Voxel, u16> = HashMap::new();
        let mut intern = |v: Voxel| -> u16 {
            if let Some(&idx) = pal_map.get(&v) {
                idx
            } else {
                let idx = palette.len() as u16;
                palette.push(v);
                pal_map.insert(v, idx);
                idx
            }
        };

        let mut chunk_entries: Vec<(IVec3, Vec<(u8, u8, u8, u16)>)> = Vec::new();
        for (&cc, map) in &self.chunks {
            let mut list = Vec::with_capacity(map.len());
            for (&lc, &v) in map {
                list.push((lc.x as u8, lc.y as u8, lc.z as u8, intern(v)));
            }
            chunk_entries.push((cc, list));
        }

        let mut extra_entries: Vec<(IVec3, Vec<(u8, u8, u8, u8, u16, u8)>)> = Vec::new();
        for (&cc, map) in &self.extra_slabs {
            let mut list = Vec::with_capacity(map.len());
            for (&lc, &extra) in map {
                match extra {
                    Some((v, orient)) => {
                        list.push((lc.x as u8, lc.y as u8, lc.z as u8, 1, intern(v), orient));
                    }
                    None => {
                        list.push((lc.x as u8, lc.y as u8, lc.z as u8, 0, 0, 0));
                    }
                }
            }
            extra_entries.push((cc, list));
        }

        let mut buf: Vec<u8> = Vec::with_capacity(1024);
        buf.extend_from_slice(b"VGECHUNK");
        buf.extend_from_slice(&1u32.to_le_bytes());

        // Palette
        buf.extend_from_slice(&(palette.len() as u32).to_le_bytes());
        for v in palette {
            let s = v.id().as_bytes();
            buf.extend_from_slice(&(s.len() as u16).to_le_bytes());
            buf.extend_from_slice(s);
        }

        // Chunks table
        buf.extend_from_slice(&(chunk_entries.len() as u32).to_le_bytes());
        for (cc, list) in chunk_entries {
            buf.extend_from_slice(&cc.x.to_le_bytes());
            buf.extend_from_slice(&cc.y.to_le_bytes());
            buf.extend_from_slice(&cc.z.to_le_bytes());
            buf.extend_from_slice(&(list.len() as u16).to_le_bytes());
            for (lx, ly, lz, pid) in list {
                buf.push(lx);
                buf.push(ly);
                buf.push(lz);
                buf.extend_from_slice(&pid.to_le_bytes());
            }
        }

        // Shapes table
        buf.extend_from_slice(&(self.shapes.len() as u32).to_le_bytes());
        for (&cc, map) in &self.shapes {
            buf.extend_from_slice(&cc.x.to_le_bytes());
            buf.extend_from_slice(&cc.y.to_le_bytes());
            buf.extend_from_slice(&cc.z.to_le_bytes());
            buf.extend_from_slice(&(map.len() as u16).to_le_bytes());
            for (&lc, &(shape, orient)) in map {
                buf.push(lc.x as u8);
                buf.push(lc.y as u8);
                buf.push(lc.z as u8);
                buf.push(shape as u8);
                buf.push(orient);
            }
        }

        // Extra slabs table
        buf.extend_from_slice(&(extra_entries.len() as u32).to_le_bytes());
        for (cc, list) in extra_entries {
            buf.extend_from_slice(&cc.x.to_le_bytes());
            buf.extend_from_slice(&cc.y.to_le_bytes());
            buf.extend_from_slice(&cc.z.to_le_bytes());
            buf.extend_from_slice(&(list.len() as u16).to_le_bytes());
            for (lx, ly, lz, has_some, pid, orient) in list {
                buf.push(lx);
                buf.push(ly);
                buf.push(lz);
                buf.push(has_some);
                buf.extend_from_slice(&pid.to_le_bytes());
                buf.push(orient);
            }
        }

        // Fluid levels table
        buf.extend_from_slice(&(self.fluid_levels.len() as u32).to_le_bytes());
        for (&cc, map) in &self.fluid_levels {
            buf.extend_from_slice(&cc.x.to_le_bytes());
            buf.extend_from_slice(&cc.y.to_le_bytes());
            buf.extend_from_slice(&cc.z.to_le_bytes());
            buf.extend_from_slice(&(map.len() as u16).to_le_bytes());
            for (&lc, &level) in map {
                buf.push(lc.x as u8);
                buf.push(lc.y as u8);
                buf.push(lc.z as u8);
                buf.push(level);
            }
        }

        buf
    }

    /// Replaces the modification store with a binary delta created by `export_binary`.
    pub fn import_binary(&mut self, bytes: &[u8]) -> Result<(), String> {
        let mut cursor = 0usize;
        let read_bytes = |c: &mut usize, n: usize| -> Result<&[u8], String> {
            let end = c.checked_add(n).ok_or("binary overflow")?;
            if end > bytes.len() {
                return Err("unexpected EOF in chunks.bin".to_string());
            }
            let slice = &bytes[*c..end];
            *c = end;
            Ok(slice)
        };
        let read_u8 = |c: &mut usize| -> Result<u8, String> { Ok(read_bytes(c, 1)?[0]) };
        let read_u16 = |c: &mut usize| -> Result<u16, String> {
            let s = read_bytes(c, 2)?;
            Ok(u16::from_le_bytes([s[0], s[1]]))
        };
        let read_u32 = |c: &mut usize| -> Result<u32, String> {
            let s = read_bytes(c, 4)?;
            Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        };
        let read_i32 = |c: &mut usize| -> Result<i32, String> {
            let s = read_bytes(c, 4)?;
            Ok(i32::from_le_bytes([s[0], s[1], s[2], s[3]]))
        };

        let magic = read_bytes(&mut cursor, 8)?;
        if magic != b"VGECHUNK" {
            return Err("invalid chunks.bin magic".to_string());
        }
        let version = read_u32(&mut cursor)?;
        if version != 1 {
            return Err(format!("unsupported chunks.bin version {version}"));
        }

        let pal_count = read_u32(&mut cursor)? as usize;
        let mut palette = Vec::with_capacity(pal_count);
        for _ in 0..pal_count {
            let len = read_u16(&mut cursor)? as usize;
            let raw = read_bytes(&mut cursor, len)?;
            let id = std::str::from_utf8(raw).map_err(|e| e.to_string())?;
            palette.push(Voxel::from_id(id).unwrap_or(Voxel::Air));
        }

        self.clear();
        let all_shapes = BlockShape::all();

        let num_chunks = read_u32(&mut cursor)? as usize;
        for _ in 0..num_chunks {
            let cc = IVec3::new(
                read_i32(&mut cursor)?,
                read_i32(&mut cursor)?,
                read_i32(&mut cursor)?,
            );
            let count = read_u16(&mut cursor)? as usize;
            let map = self.chunks.entry(cc).or_default();
            for _ in 0..count {
                let lx = read_u8(&mut cursor)? as u32;
                let ly = read_u8(&mut cursor)? as u32;
                let lz = read_u8(&mut cursor)? as u32;
                let pid = read_u16(&mut cursor)? as usize;
                let v = palette.get(pid).copied().unwrap_or(Voxel::Air);
                map.insert(UVec3::new(lx, ly, lz), v);
            }
            self.next_revision = self.next_revision.wrapping_add(1).max(1);
            self.column_revisions
                .insert(IVec2::new(cc.x, cc.z), self.next_revision);
        }

        let num_shapes = read_u32(&mut cursor)? as usize;
        for _ in 0..num_shapes {
            let cc = IVec3::new(
                read_i32(&mut cursor)?,
                read_i32(&mut cursor)?,
                read_i32(&mut cursor)?,
            );
            let count = read_u16(&mut cursor)? as usize;
            let map = self.shapes.entry(cc).or_default();
            for _ in 0..count {
                let lx = read_u8(&mut cursor)? as u32;
                let ly = read_u8(&mut cursor)? as u32;
                let lz = read_u8(&mut cursor)? as u32;
                let sh_u8 = read_u8(&mut cursor)? as usize;
                let orient = read_u8(&mut cursor)?;
                let shape = all_shapes.get(sh_u8).copied().unwrap_or(BlockShape::Full);
                map.insert(UVec3::new(lx, ly, lz), (shape, orient));
            }
        }

        let num_extras = read_u32(&mut cursor)? as usize;
        for _ in 0..num_extras {
            let cc = IVec3::new(
                read_i32(&mut cursor)?,
                read_i32(&mut cursor)?,
                read_i32(&mut cursor)?,
            );
            let count = read_u16(&mut cursor)? as usize;
            let map = self.extra_slabs.entry(cc).or_default();
            for _ in 0..count {
                let lx = read_u8(&mut cursor)? as u32;
                let ly = read_u8(&mut cursor)? as u32;
                let lz = read_u8(&mut cursor)? as u32;
                let has_some = read_u8(&mut cursor)?;
                let pid = read_u16(&mut cursor)? as usize;
                let orient = read_u8(&mut cursor)?;
                let extra = if has_some != 0 {
                    Some((palette.get(pid).copied().unwrap_or(Voxel::Air), orient))
                } else {
                    None
                };
                map.insert(UVec3::new(lx, ly, lz), extra);
            }
        }

        let num_fluids = read_u32(&mut cursor)? as usize;
        for _ in 0..num_fluids {
            let cc = IVec3::new(
                read_i32(&mut cursor)?,
                read_i32(&mut cursor)?,
                read_i32(&mut cursor)?,
            );
            let count = read_u16(&mut cursor)? as usize;
            let map = self.fluid_levels.entry(cc).or_default();
            for _ in 0..count {
                let lx = read_u8(&mut cursor)? as u32;
                let ly = read_u8(&mut cursor)? as u32;
                let lz = read_u8(&mut cursor)? as u32;
                let level = read_u8(&mut cursor)?;
                map.insert(UVec3::new(lx, ly, lz), level);
            }
        }

        Ok(())
    }
}
