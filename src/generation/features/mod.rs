//! Procedural surface & subterranean world features (trees, mushrooms, boulders,
//! bushes, fallen logs, sea stacks, canopy extras, and LOD proxies).

pub mod boulders_bushes;
pub mod canopy_extras;
pub mod lod;
pub mod mushrooms;
pub mod trees;

pub use boulders_bushes::populate_chunk_boulders_and_bushes;
pub use lod::{LodTreeDesc, sample_lod_trees_in_region};
pub use trees::populate_chunk_trees;

use bevy::prelude::IVec3;

use crate::{
    generation::biome::BiomeType,
    generation::generator::TerrainColumn,
    world::{BlockShape, CHUNK_SIZE, Voxel},
};
/// Identifies trunk and structural wood blocks.
#[inline]
pub fn is_trunk(voxel: Voxel) -> bool {
    voxel.is_wood_block()
}

/// Identifies leaf voxels.
#[inline]
pub fn is_leaves(voxel: Voxel) -> bool {
    voxel.is_leaves()
}

/// Fast, deterministic hash function for 2D cellular grid sampling.
#[inline]
pub fn hash_tree_cell(cell_x: i32, cell_z: i32, seed: u32) -> u32 {
    let mut h = seed
        .wrapping_add((cell_x as u32).wrapping_mul(0x85ebca6b))
        .wrapping_add((cell_z as u32).wrapping_mul(0xc2b2ae35));
    h ^= h >> 16;
    h = h.wrapping_mul(0x85ebca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2ae35);
    h ^= h >> 16;
    h
}

#[inline(always)]
pub(super) fn hash_f32(h: u32) -> f32 {
    (h & 0x00FF_FFFF) as f32 / 16_777_216.0
}

#[inline(always)]
pub(super) fn chunk_idx(x: usize, y: usize, z: usize) -> usize {
    x + z * CHUNK_SIZE + y * CHUNK_SIZE * CHUNK_SIZE
}

#[derive(Clone, Copy)]
pub(super) enum TreeArchetype {
    Oak,
    Birch,
    Maple(Voxel),
    Cherry,
    Pine,
    Acacia,
    Palm,
    Mahogany,
    Willow,
    Mangrove,
    Yew,
    Charred,
    GiantMushroom(Voxel),
}

/// Determines tree spawn probability and archetype for a given biome/column.
pub(super) fn select_tree_for_column(
    col: TerrainColumn,
    ground: Voxel,
    h: u32,
) -> Option<(f32, TreeArchetype)> {
    // Gravel Beach: sparse coastal palms only in temperate/warm zones
    if col.biome == BiomeType::GravelBeach {
        if col.climate.temperature > -0.25 {
            let on_dirty_gravel = matches!(ground, Voxel::GravelDirty);
            let chance = if on_dirty_gravel { 0.14 } else { 0.06 };
            return Some((chance, TreeArchetype::Palm));
        }
        return None;
    }

    // Mudflats: sparse swamp trees (Mangrove in warm zones + Willow), matching beach palms density
    if col.biome == BiomeType::Mudflats {
        let arch = if col.climate.temperature > 0.05 && ((h >> 8) & 1) == 0 {
            TreeArchetype::Mangrove
        } else {
            TreeArchetype::Willow
        };
        return Some((0.18, arch));
    }

    // Coastal sandy beaches & coral islands: distributed Palms
    if (col.is_beach
        && !matches!(
            col.biome,
            BiomeType::Desert
                | BiomeType::Badlands
                | BiomeType::WillowMarsh
                | BiomeType::MangroveSwamp
        ))
        || matches!(col.biome, BiomeType::SandyBeach | BiomeType::CoralReefs)
    {
        if col.climate.temperature > -0.25 {
            return Some((0.18, TreeArchetype::Palm));
        }
        return None;
    }

    match col.biome {
        BiomeType::VerdantWoods => {
            if (h >> 18).is_multiple_of(20) {
                let cap = if (h >> 12).is_multiple_of(2) {
                    Voxel::MushroomAmanitaCap
                } else {
                    Voxel::MushroomPorciniCap
                };
                return Some((0.64, TreeArchetype::GiantMushroom(cap)));
            }
            let arch = match (h >> 8) % 5 {
                0 | 1 => TreeArchetype::Oak,
                2 => TreeArchetype::Birch,
                3 => TreeArchetype::Pine,
                _ => TreeArchetype::Maple(match (h >> 12) % 3 {
                    0 => Voxel::MapleLeavesOrange,
                    1 => Voxel::MapleLeavesRed,
                    _ => Voxel::MapleLeavesYellow,
                }),
            };
            Some((0.64, arch))
        }
        BiomeType::AutumnForest => {
            if (h >> 18).is_multiple_of(18) {
                let cap = match (h >> 12) % 3 {
                    0 | 2 => Voxel::MushroomAmanitaCap,
                    _ => Voxel::MushroomPorciniCap,
                };
                return Some((0.68, TreeArchetype::GiantMushroom(cap)));
            }
            let arch = match (h >> 8) % 5 {
                0 => TreeArchetype::Birch,
                1 => TreeArchetype::Oak,
                _ => TreeArchetype::Maple(match (h >> 12) % 3 {
                    0 => Voxel::MapleLeavesOrange,
                    1 => Voxel::MapleLeavesRed,
                    _ => Voxel::MapleLeavesYellow,
                }),
            };
            Some((0.68, arch))
        }
        // Misty Woods: Dense, dark Mirkwood-style Yew forest (no dead/charred trees)
        BiomeType::MistyWoods => {
            if (h >> 18).is_multiple_of(22) {
                let cap = if (h >> 12).is_multiple_of(3) {
                    Voxel::MushroomAmanitaCap
                } else {
                    Voxel::MushroomPorciniCap
                };
                return Some((0.86, TreeArchetype::GiantMushroom(cap)));
            }
            Some((0.86, TreeArchetype::Yew))
        }
        BiomeType::Grasslands | BiomeType::FlowerMeadow => {
            let arch = match (h >> 8) % 4 {
                0 | 1 => TreeArchetype::Birch,
                2 => TreeArchetype::Oak,
                _ => TreeArchetype::Maple(Voxel::MapleLeavesYellow),
            };
            let chance = if col.biome == BiomeType::FlowerMeadow {
                0.24
            } else {
                0.18
            };
            Some((chance, arch))
        }
        BiomeType::SakuraGrove => Some((0.68, TreeArchetype::Cherry)),
        BiomeType::Taiga | BiomeType::Glacier => {
            if col.biome == BiomeType::Taiga && (h >> 18).is_multiple_of(20) {
                let cap = match (h >> 12) % 3 {
                    0 | 2 => Voxel::MushroomAmanitaCap,
                    _ => Voxel::MushroomPorciniCap,
                };
                return Some((0.72, TreeArchetype::GiantMushroom(cap)));
            }
            let chance = if col.biome == BiomeType::Glacier {
                0.38
            } else {
                0.72
            };
            Some((chance, TreeArchetype::Pine))
        }
        BiomeType::Tundra | BiomeType::AlpinePeaks | BiomeType::HighlandPlateau => {
            Some((0.28, TreeArchetype::Pine))
        }
        BiomeType::Savanna => Some((0.34, TreeArchetype::Acacia)),
        // Desert: very rare lone palms in dunes; clustered palms strictly around oasis shorelines
        BiomeType::Desert => {
            if col.is_lake {
                Some((0.36, TreeArchetype::Palm))
            } else {
                Some((0.008, TreeArchetype::Palm))
            }
        }
        BiomeType::Rainforest | BiomeType::BambooGrove => {
            if (h >> 18).is_multiple_of(16) {
                let cap = if (h >> 12).is_multiple_of(3) {
                    Voxel::MushroomAmanitaCap
                } else {
                    Voxel::MushroomPorciniCap
                };
                return Some((0.82, TreeArchetype::GiantMushroom(cap)));
            }
            let arch = if (h >> 8).is_multiple_of(5) {
                TreeArchetype::Palm
            } else {
                TreeArchetype::Mahogany
            };
            let chance = if col.biome == BiomeType::BambooGrove {
                0.48
            } else {
                0.82
            };
            Some((chance, arch))
        }
        BiomeType::MangroveSwamp => {
            if (h >> 18).is_multiple_of(14) && col.water_level.is_none() {
                let cap = if (h >> 12).is_multiple_of(2) {
                    Voxel::MushroomPorciniCap
                } else {
                    Voxel::MushroomAmanitaCap
                };
                return Some((0.66, TreeArchetype::GiantMushroom(cap)));
            }
            Some((0.68, TreeArchetype::Mangrove))
        }
        BiomeType::WillowMarsh | BiomeType::Mudflats => {
            if (h >> 18).is_multiple_of(12) && col.water_level.is_none() {
                let cap = if (h >> 12).is_multiple_of(3) {
                    Voxel::MushroomAmanitaCap
                } else {
                    Voxel::MushroomPorciniCap
                };
                return Some((0.60, TreeArchetype::GiantMushroom(cap)));
            }
            let arch = if col.biome == BiomeType::WillowMarsh || ((h >> 8) & 1) == 0 {
                TreeArchetype::Willow
            } else {
                TreeArchetype::Mangrove
            };
            Some((0.58, arch))
        }
        BiomeType::VolcanicWastes => {
            if ground.is_grass_soil() || ground.is_fertile_soil() {
                let arch = if (h >> 8).is_multiple_of(3) {
                    TreeArchetype::Palm
                } else {
                    TreeArchetype::Mahogany
                };
                Some((0.20, arch))
            } else {
                Some((0.10, TreeArchetype::Charred))
            }
        }
        _ => None,
    }
}

pub(super) struct ChunkWriter<'a> {
    pub(super) voxels: &'a mut [Voxel],
    pub(super) chunk_shapes: &'a mut Vec<(usize, BlockShape, u8)>,
    pub(super) origin: IVec3,
    pub(super) wrote_any: bool,
}

impl<'a> ChunkWriter<'a> {
    #[inline(always)]
    pub(super) fn set_log_shaped(
        &mut self,
        wx: i32,
        wy: i32,
        wz: i32,
        log: Voxel,
        shape: BlockShape,
        orient: u8,
    ) {
        let lx = wx - self.origin.x;
        let ly = wy - self.origin.y;
        let lz = wz - self.origin.z;
        if !(0..CHUNK_SIZE as i32).contains(&lx)
            || !(0..CHUNK_SIZE as i32).contains(&ly)
            || !(0..CHUNK_SIZE as i32).contains(&lz)
        {
            return;
        }
        let idx = chunk_idx(lx as usize, ly as usize, lz as usize);
        let cur = self.voxels[idx];
        if cur.is_empty()
            || cur.is_fluid()
            || cur.is_leaves()
            || cur.is_flora_billboard()
            || cur.is_crop_billboard()
        {
            self.voxels[idx] = log;
            if shape != BlockShape::Full || orient != 0 {
                self.chunk_shapes.push((idx, shape, orient));
            }
            self.wrote_any = true;
        }
    }

    #[inline(always)]
    pub(super) fn set_log(&mut self, wx: i32, wy: i32, wz: i32, log: Voxel) {
        self.set_log_shaped(wx, wy, wz, log, BlockShape::Full, 0);
    }

    #[inline(always)]
    pub(super) fn set_leaf_shaped(
        &mut self,
        wx: i32,
        wy: i32,
        wz: i32,
        leaf: Voxel,
        _shape: BlockShape,
        _orient: u8,
    ) {
        let lx = wx - self.origin.x;
        let ly = wy - self.origin.y;
        let lz = wz - self.origin.z;
        if !(0..CHUNK_SIZE as i32).contains(&lx)
            || !(0..CHUNK_SIZE as i32).contains(&ly)
            || !(0..CHUNK_SIZE as i32).contains(&lz)
        {
            return;
        }
        let idx = chunk_idx(lx as usize, ly as usize, lz as usize);
        if self.voxels[idx].is_empty() {
            self.voxels[idx] = leaf;
            self.wrote_any = true;
        }
    }

    #[inline(always)]
    pub(super) fn set_leaf(&mut self, wx: i32, wy: i32, wz: i32, leaf: Voxel) {
        self.set_leaf_shaped(wx, wy, wz, leaf, BlockShape::Full, 0);
    }

    #[inline(always)]
    pub(super) fn set_shaped(
        &mut self,
        wx: i32,
        wy: i32,
        wz: i32,
        voxel: Voxel,
        shape: BlockShape,
        orient: u8,
    ) {
        let lx = wx - self.origin.x;
        let ly = wy - self.origin.y;
        let lz = wz - self.origin.z;
        if !(0..CHUNK_SIZE as i32).contains(&lx)
            || !(0..CHUNK_SIZE as i32).contains(&ly)
            || !(0..CHUNK_SIZE as i32).contains(&lz)
        {
            return;
        }
        let idx = chunk_idx(lx as usize, ly as usize, lz as usize);
        if self.voxels[idx].is_empty() {
            self.voxels[idx] = voxel;
            self.chunk_shapes.push((idx, shape, orient));
            self.wrote_any = true;
        }
    }

    /// Places a solid or shaped rock voxel into empty air or water (used for underwater
    /// Coralstone clusters and coastal Reefstone boulders & sea-stack spires).
    #[inline(always)]
    pub(super) fn set_rock_shaped(
        &mut self,
        wx: i32,
        wy: i32,
        wz: i32,
        voxel: Voxel,
        shape: BlockShape,
        orient: u8,
    ) {
        let lx = wx - self.origin.x;
        let ly = wy - self.origin.y;
        let lz = wz - self.origin.z;
        if !(0..CHUNK_SIZE as i32).contains(&lx)
            || !(0..CHUNK_SIZE as i32).contains(&ly)
            || !(0..CHUNK_SIZE as i32).contains(&lz)
        {
            return;
        }
        let idx = chunk_idx(lx as usize, ly as usize, lz as usize);
        let cur = self.voxels[idx];
        if cur.is_empty() || cur.is_water() {
            self.voxels[idx] = voxel;
            if shape != BlockShape::Full || orient != 0 {
                self.chunk_shapes.push((idx, shape, orient));
            }
            self.wrote_any = true;
        }
    }

    #[inline(always)]
    pub(super) fn set_rock(&mut self, wx: i32, wy: i32, wz: i32, voxel: Voxel) {
        self.set_rock_shaped(wx, wy, wz, voxel, BlockShape::Full, 0);
    }

    /// Replaces existing solid soil/grass/dirt in-chunk (used for underground trunk anchoring
    /// and regional Rooted Dirt patches beneath and around tree roots).
    #[inline(always)]
    pub(super) fn replace_ground(&mut self, wx: i32, wy: i32, wz: i32, replacement: Voxel) {
        let lx = wx - self.origin.x;
        let ly = wy - self.origin.y;
        let lz = wz - self.origin.z;
        if !(0..CHUNK_SIZE as i32).contains(&lx)
            || !(0..CHUNK_SIZE as i32).contains(&ly)
            || !(0..CHUNK_SIZE as i32).contains(&lz)
        {
            return;
        }
        let idx = chunk_idx(lx as usize, ly as usize, lz as usize);
        let cur = self.voxels[idx];
        if cur.is_solid_opaque() && !cur.is_wood_block() {
            self.voxels[idx] = replacement;
            self.wrote_any = true;
        }
    }
}

/// Resolves the regional `(rooted, coarse, mulch)` soil tuple matching the local surface soil family.
/// Returns `None` on pure beach sands or bare stone so beaches stay clean.
pub(super) fn soil_collar_variants_for(ground: Voxel) -> Option<(Voxel, Voxel, Voxel)> {
    match ground {
        Voxel::PeatDirt | Voxel::PeatCoarse => {
            Some((Voxel::PeatDirt, Voxel::PeatCoarse, Voxel::Mulch))
        }
        Voxel::SiltDirt | Voxel::SiltCoarse => {
            Some((Voxel::SiltDirt, Voxel::SiltCoarse, Voxel::Mulch))
        }
        Voxel::CalicheDirt | Voxel::CalicheCoarse => {
            Some((Voxel::CalicheDirt, Voxel::CalicheCoarse, Voxel::Mulch))
        }
        Voxel::LateriteDirt | Voxel::LateriteCoarse => {
            Some((Voxel::LateriteDirt, Voxel::LateriteCoarse, Voxel::Mulch))
        }
        Voxel::PermafrostDirt | Voxel::PermafrostCoarse => {
            Some((Voxel::PermafrostDirt, Voxel::PermafrostCoarse, Voxel::Mulch))
        }
        _ if ground.is_fertile_soil() => Some((Voxel::LoamDirt, Voxel::LoamCoarse, Voxel::Mulch)),
        _ => None,
    }
}

/// Anchors the tree trunk 1-2 blocks deep into the ground, places regional Dirt
/// underneath the trunk in the subsoil, and blends subtle Coarse/Mulch patches around the base.
pub(super) fn stamp_anchored_root_collar(
    w: &mut ChunkWriter,
    rx: i32,
    ground_y: i32,
    rz: i32,
    bark: Voxel,
    ground: Voxel,
    h: u32,
) {
    // Sink the trunk core 1..2 blocks into the ground so trees feel deeply planted
    let depth = 1 + ((h >> 3) & 1) as i32;
    for d in 0..depth {
        w.replace_ground(rx, ground_y - d, rz, bark);
    }

    // Keep subsoil Dirt beneath the trunk, and lightly blend Coarse & Mulch patches on the surface
    if let Some((dirt, coarse, mulch)) = soil_collar_variants_for(ground) {
        w.replace_ground(rx, ground_y - depth, rz, dirt);
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            w.replace_ground(rx + dx, ground_y - 1, rz + dz, dirt);
        }
        for dz in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dz == 0 {
                    continue;
                }
                let d2 = dx * dx + dz * dz;
                let rh = hash_tree_cell(rx + dx * 5, rz + dz * 7, h ^ 0x7007);
                let prob = if d2 == 1 { 0.34 } else { 0.16 };
                if hash_f32(rh) < prob {
                    let surface_soil = match (rh >> 8) % 10 {
                        0..=4 => coarse,
                        5..=8 => mulch,
                        _ => dirt,
                    };
                    w.replace_ground(rx + dx, ground_y, rz + dz, surface_soil);
                }
            }
        }
    }
}

/// Returns `(upright_stair_orient, inverted_stair_orient)` for a slender facing-stair bend
/// shifting by `(dx, dz)` on the same Y level (upright on old col, inverted facing it on new col).
#[inline]
pub(super) fn curve_stair_orientations(dx: i32, dz: i32) -> (u8, u8) {
    match (dx, dz) {
        (1, 0) => (0, 5),  // Upright +X on old col, Inverted -X on new col
        (-1, 0) => (1, 4), // Upright -X on old col, Inverted +X on new col
        (0, 1) => (2, 7),  // Upright +Z on old col, Inverted -Z on new col
        _ => (3, 6),       // Upright -Z on old col, Inverted +Z on new col
    }
}

pub(super) fn bark_for_log(log: Voxel) -> Voxel {
    match log {
        Voxel::BirchLog => Voxel::BirchWood,
        Voxel::PineLog => Voxel::PineWood,
        Voxel::MapleLog => Voxel::MapleWood,
        Voxel::CherryLog => Voxel::CherryWood,
        Voxel::AcaciaLog => Voxel::AcaciaWood,
        Voxel::PalmLog => Voxel::PalmWood,
        Voxel::MahoganyLog => Voxel::MahoganyWood,
        Voxel::MangroveLog => Voxel::MangroveWood,
        Voxel::WillowLog => Voxel::WillowWood,
        Voxel::YewLog => Voxel::YewWood,
        Voxel::CharredLog => Voxel::CharredWood,
        Voxel::RootswoodLog => Voxel::RootswoodWood,
        _ => Voxel::OakWood,
    }
}

pub(super) fn branch_for_log(log: Voxel) -> Voxel {
    match log {
        Voxel::BirchLog => Voxel::BirchBranch,
        Voxel::PineLog => Voxel::PineBranch,
        Voxel::MapleLog => Voxel::MapleBranch,
        Voxel::CherryLog => Voxel::CherryBranch,
        Voxel::AcaciaLog => Voxel::AcaciaBranch,
        Voxel::PalmLog => Voxel::PalmBranch,
        Voxel::MahoganyLog => Voxel::MahoganyBranch,
        Voxel::MangroveLog => Voxel::MangroveBranch,
        Voxel::WillowLog => Voxel::WillowBranch,
        Voxel::YewLog => Voxel::YewBranch,
        Voxel::CharredLog => Voxel::CharredBranch,
        Voxel::RootswoodLog => Voxel::RootswoodBranch,
        _ => Voxel::OakBranch,
    }
}

pub(super) fn archetype_bark(archetype: TreeArchetype) -> Voxel {
    match archetype {
        TreeArchetype::Oak => Voxel::OakWood,
        TreeArchetype::Birch => Voxel::BirchWood,
        TreeArchetype::Maple(_) => Voxel::MapleWood,
        TreeArchetype::Cherry => Voxel::CherryWood,
        TreeArchetype::Pine => Voxel::PineWood,
        TreeArchetype::Acacia => Voxel::AcaciaWood,
        TreeArchetype::Palm => Voxel::PalmWood,
        TreeArchetype::Mahogany => Voxel::MahoganyWood,
        TreeArchetype::Willow => Voxel::WillowWood,
        TreeArchetype::Mangrove => Voxel::MangroveWood,
        TreeArchetype::Yew => Voxel::YewWood,
        TreeArchetype::Charred => Voxel::CharredWood,
        TreeArchetype::GiantMushroom(_) => Voxel::MushroomStem,
    }
}
