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
        self.column_revisions
            .insert(IVec2::new(chunk_coordinate.x, chunk_coordinate.z), self.next_revision);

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
}
