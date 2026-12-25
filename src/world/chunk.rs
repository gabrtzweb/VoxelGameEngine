pub const VOXEL_SIZE: f32 = 1.0;
pub const CHUNK_SIZE: usize = 16;
pub const CHUNK_VOLUME: usize = CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE;
pub const MAX_VOXEL_TYPES: usize = 1024;

use bevy::platform::collections::HashMap;

pub use super::block::{BlockShape, Voxel};

/// Homogeneity classification of a chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChunkHomogeneity {
    /// 100% Air (no voxels present).
    Empty,
    /// 100% filled with a single solid opaque voxel material.
    Solid(Voxel),
    /// Contains mixed materials, partial air, or fluids.
    Mixed,
}

/// Two-tiered paletted and compressed chunk voxel storage.
#[derive(Clone, Debug, PartialEq)]
pub enum ChunkStorage {
    /// 100% single voxel material (e.g. 100% Air, 100% Stone). 0 heap bytes allocated.
    Uniform(Voxel),
    /// Up to 16 distinct block types packed as 4-bit nibbles (2 voxels per byte = 2,048 heap bytes).
    Paletted {
        palette: [Voxel; 16],
        palette_len: u8,
        indices: Box<[u8; CHUNK_VOLUME / 2]>,
    },
    /// Flat uncompressed buffer (8,192 heap bytes, 4,096 voxels × 2 bytes) for complex chunks with > 16 distinct materials.
    Dense(Box<[Voxel; CHUNK_VOLUME]>),
}

impl ChunkStorage {
    /// Branchless fast-path voxel extraction.
    #[inline(always)]
    pub fn get(&self, index: usize) -> Voxel {
        match self {
            Self::Uniform(v) => *v,
            Self::Paletted {
                palette, indices, ..
            } => {
                let packed = indices[index >> 1];
                let shift = (index & 1) * 4;
                let pal_idx = (packed >> shift) & 0x0F;
                palette[pal_idx as usize]
            }
            Self::Dense(voxels) => voxels[index],
        }
    }

    /// Updates a single voxel, promoting/demoting storage tiers if necessary.
    pub fn set(&mut self, index: usize, new_voxel: Voxel) {
        match self {
            Self::Uniform(old_voxel) => {
                let old = *old_voxel;
                if old == new_voxel {
                    return;
                }
                let mut palette = [Voxel::Air; 16];
                palette[0] = old;
                palette[1] = new_voxel;
                let mut indices = Box::new([0u8; CHUNK_VOLUME / 2]);
                let shift = (index & 1) * 4;
                indices[index >> 1] = 1 << shift;
                *self = Self::Paletted {
                    palette,
                    palette_len: 2,
                    indices,
                };
            }
            Self::Paletted {
                palette,
                palette_len,
                indices,
            } => {
                let mut existing_pal_idx = None;
                for (i, v) in palette[..*palette_len as usize].iter().enumerate() {
                    if *v == new_voxel {
                        existing_pal_idx = Some(i as u8);
                        break;
                    }
                }

                if let Some(pal_idx) = existing_pal_idx {
                    let byte = &mut indices[index >> 1];
                    let shift = (index & 1) * 4;
                    let mask = 0x0F << shift;
                    *byte = (*byte & !mask) | ((pal_idx & 0x0F) << shift);
                } else if (*palette_len as usize) < 16 {
                    let pal_idx = *palette_len;
                    palette[pal_idx as usize] = new_voxel;
                    *palette_len += 1;

                    let byte = &mut indices[index >> 1];
                    let shift = (index & 1) * 4;
                    let mask = 0x0F << shift;
                    *byte = (*byte & !mask) | ((pal_idx & 0x0F) << shift);
                } else {
                    // Check if any existing palette entry now has 0 references before promoting to Dense
                    let mut counts = [0u16; 16];
                    for &packed in indices.iter() {
                        counts[(packed & 0x0F) as usize] += 1;
                        counts[((packed >> 4) & 0x0F) as usize] += 1;
                    }
                    let old_byte = indices[index >> 1];
                    let old_shift = (index & 1) * 4;
                    let old_idx = ((old_byte >> old_shift) & 0x0F) as usize;
                    counts[old_idx] = counts[old_idx].saturating_sub(1);

                    if let Some((free_slot, _)) = counts.iter().enumerate().find(|&(_, &c)| c == 0)
                    {
                        palette[free_slot] = new_voxel;
                        let byte = &mut indices[index >> 1];
                        let mask = 0x0F << old_shift;
                        *byte = (*byte & !mask) | (((free_slot as u8) & 0x0F) << old_shift);
                    } else {
                        // Overflow > 16 distinct active materials: promote to Dense
                        let mut dense = Box::new([Voxel::Air; CHUNK_VOLUME]);
                        for i in 0..CHUNK_VOLUME {
                            let packed = indices[i >> 1];
                            let shift = (i & 1) * 4;
                            let pal_idx = (packed >> shift) & 0x0F;
                            dense[i] = palette[pal_idx as usize];
                        }
                        dense[index] = new_voxel;
                        *self = Self::Dense(dense);
                    }
                }
            }
            Self::Dense(voxels) => {
                voxels[index] = new_voxel;
            }
        }
    }

    /// Constructs the most compact storage representation for a slice of 4,096 voxels.
    pub fn from_voxels_slice(voxels: &[Voxel]) -> Self {
        assert_eq!(voxels.len(), CHUNK_VOLUME);

        let mut palette = [Voxel::Air; 16];
        let mut palette_len: u8 = 0;
        let mut voxel_to_pal = [0xFFu8; MAX_VOXEL_TYPES];

        for &v in voxels {
            let idx = v as usize;
            if voxel_to_pal[idx] == 0xFF {
                if (palette_len as usize) < 16 {
                    voxel_to_pal[idx] = palette_len;
                    palette[palette_len as usize] = v;
                    palette_len += 1;
                } else {
                    let mut dense = Box::new([Voxel::Air; CHUNK_VOLUME]);
                    dense.copy_from_slice(voxels);
                    return Self::Dense(dense);
                }
            }
        }

        if palette_len <= 1 {
            return Self::Uniform(voxels[0]);
        }

        let mut indices = Box::new([0u8; CHUNK_VOLUME / 2]);
        for (i, &v) in voxels.iter().enumerate() {
            let pal_idx = voxel_to_pal[v as usize];
            let shift = (i & 1) * 4;
            indices[i >> 1] |= (pal_idx & 0x0F) << shift;
        }

        Self::Paletted {
            palette,
            palette_len,
            indices,
        }
    }

    /// Fast palette/uniform check returning `(has_point_light_fixture, has_other_emissive)`.
    pub fn may_have_emissive(&self) -> (bool, bool) {
        match self {
            Self::Uniform(v) => (
                v.is_point_light_fixture(),
                v.is_light() && !v.is_point_light_fixture(),
            ),
            Self::Paletted {
                palette,
                palette_len,
                ..
            } => {
                let mut fixture = false;
                let mut other = false;
                for &v in &palette[..(*palette_len as usize).min(16)] {
                    if v.is_point_light_fixture() {
                        fixture = true;
                    } else if v.is_light() {
                        other = true;
                    }
                    if fixture && other {
                        break;
                    }
                }
                (fixture, other)
            }
            Self::Dense(_) => (true, true),
        }
    }
}

#[derive(Clone)]
pub struct Chunk {
    storage: ChunkStorage,
    non_air_count: usize,
    solid_opaque_count: usize,
    homogeneity: ChunkHomogeneity,
    shapes: HashMap<usize, (BlockShape, u8)>,
    /// Lazy 4,096-bit bitmask allocated only when `shapes` is non-empty,
    /// keeping `std::mem::size_of::<Chunk>()` tiny while giving O(1) shape lookups.
    shape_mask: Option<Box<[u64; 64]>>,
    extra_slabs: HashMap<usize, (Voxel, u8)>,
    fluid_levels: HashMap<usize, u8>,
    is_subterranean: bool,
}

impl Chunk {
    pub fn new() -> Self {
        Self::filled(Voxel::Air)
    }

    pub fn filled(voxel: Voxel) -> Self {
        let non_air_count = if voxel.is_empty() { 0 } else { CHUNK_VOLUME };
        let solid_opaque_count = if voxel.is_solid_opaque() {
            CHUNK_VOLUME
        } else {
            0
        };

        let homogeneity = if non_air_count == 0 {
            ChunkHomogeneity::Empty
        } else if solid_opaque_count == CHUNK_VOLUME {
            ChunkHomogeneity::Solid(voxel)
        } else {
            ChunkHomogeneity::Mixed
        };

        let def_shape = voxel.default_shape();
        let (shapes, shape_mask) = if !voxel.is_empty() && def_shape != BlockShape::Full {
            let mut m = HashMap::with_capacity(CHUNK_VOLUME);
            for i in 0..CHUNK_VOLUME {
                m.insert(i, (def_shape, 0));
            }
            (m, Some(Box::new([u64::MAX; 64])))
        } else {
            (HashMap::default(), None)
        };

        Self {
            storage: ChunkStorage::Uniform(voxel),
            non_air_count,
            solid_opaque_count,
            homogeneity,
            shapes,
            shape_mask,
            extra_slabs: HashMap::default(),
            fluid_levels: HashMap::default(),
            is_subterranean: false,
        }
    }

    /// Constructs a chunk directly from a packed 16-entry palette and 4-bit nibble buffer.
    pub fn from_paletted(
        mut palette: [Voxel; 16],
        palette_len: usize,
        mut indices: Box<[u8; CHUNK_VOLUME / 2]>,
    ) -> Self {
        let len = palette_len.min(16);
        let mut non_air_count = 0usize;
        let mut solid_opaque_count = 0usize;
        let mut shapes = HashMap::default();
        let mut shape_mask: Option<Box<[u64; 64]>> = None;

        for b in &mut palette[len..] {
            *b = Voxel::Air;
        }
        let non_air_flag: [bool; 16] = std::array::from_fn(|i| i < len && !palette[i].is_empty());
        let solid_flag: [bool; 16] =
            std::array::from_fn(|i| i < len && palette[i].is_solid_opaque());
        let def_shapes: [BlockShape; 16] = std::array::from_fn(|i| {
            if i < len {
                palette[i].default_shape()
            } else {
                BlockShape::Full
            }
        });

        for i in 0..CHUNK_VOLUME {
            let packed = indices[i >> 1];
            let shift = (i & 1) * 4;
            let mut pal_idx = ((packed >> shift) & 0x0F) as usize;
            if pal_idx >= len {
                pal_idx = 0;
                let mask = 0x0F << shift;
                indices[i >> 1] &= !mask;
            }
            if non_air_flag[pal_idx] {
                non_air_count += 1;
                if solid_flag[pal_idx] {
                    solid_opaque_count += 1;
                }
            }
            let ds = def_shapes[pal_idx];
            if ds != BlockShape::Full {
                shapes.insert(i, (ds, 0));
                let mask = shape_mask.get_or_insert_with(|| Box::new([0u64; 64]));
                mask[i >> 6] |= 1u64 << (i & 63);
            }
        }

        let homogeneity = if non_air_count == 0 {
            ChunkHomogeneity::Empty
        } else if solid_opaque_count == CHUNK_VOLUME {
            ChunkHomogeneity::Solid(palette[0])
        } else {
            ChunkHomogeneity::Mixed
        };

        let storage = if len <= 1 {
            ChunkStorage::Uniform(palette[0])
        } else {
            ChunkStorage::Paletted {
                palette,
                palette_len: len as u8,
                indices,
            }
        };

        Self {
            storage,
            non_air_count,
            solid_opaque_count,
            homogeneity,
            shapes,
            shape_mask,
            extra_slabs: HashMap::default(),
            fluid_levels: HashMap::default(),
            is_subterranean: false,
        }
    }

    /// Constructs a chunk directly from a raw 4096-voxel vector in a single linear pass.
    pub fn from_voxels(voxels: Vec<Voxel>) -> Self {
        assert_eq!(voxels.len(), CHUNK_VOLUME);
        let mut non_air_count = 0;
        let mut solid_opaque_count = 0;

        for &v in &voxels {
            if !v.is_empty() {
                non_air_count += 1;
                if v.is_solid_opaque() {
                    solid_opaque_count += 1;
                }
            }
        }

        let storage = ChunkStorage::from_voxels_slice(&voxels);

        let homogeneity = if non_air_count == 0 {
            ChunkHomogeneity::Empty
        } else if let ChunkStorage::Uniform(v) = storage {
            if v.is_solid_opaque() {
                ChunkHomogeneity::Solid(v)
            } else {
                ChunkHomogeneity::Mixed
            }
        } else {
            ChunkHomogeneity::Mixed
        };

        let mut shapes = HashMap::default();
        let mut shape_mask: Option<Box<[u64; 64]>> = None;
        for (i, &v) in voxels.iter().enumerate() {
            let def_shape = v.default_shape();
            if def_shape != BlockShape::Full {
                shapes.insert(i, (def_shape, 0));
                let mask = shape_mask.get_or_insert_with(|| Box::new([0u64; 64]));
                mask[i >> 6] |= 1u64 << (i & 63);
            }
        }

        Self {
            storage,
            non_air_count,
            solid_opaque_count,
            homogeneity,
            shapes,
            shape_mask,
            extra_slabs: HashMap::default(),
            fluid_levels: HashMap::default(),
            is_subterranean: false,
        }
    }

    #[inline]
    pub fn is_subterranean(&self) -> bool {
        self.is_subterranean
    }

    #[inline]
    pub fn may_have_emissive(&self) -> (bool, bool) {
        self.storage.may_have_emissive()
    }

    #[inline]
    pub fn set_subterranean(&mut self, subterranean: bool) {
        self.is_subterranean = subterranean;
    }

    #[inline]
    pub fn homogeneity(&self) -> ChunkHomogeneity {
        self.homogeneity
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.homogeneity == ChunkHomogeneity::Empty
    }

    #[inline]
    pub fn is_fully_solid_opaque(&self) -> bool {
        self.solid_opaque_count == CHUNK_VOLUME && !self.has_shapes() && !self.has_extra_slabs()
    }

    /// Fast test to determine if the chunk contains any voxels that sprout grass turf.
    #[inline]
    pub fn has_any_grass_turf(&self) -> bool {
        match &self.storage {
            ChunkStorage::Uniform(v) => v.has_grass_turf(),
            ChunkStorage::Paletted {
                palette,
                palette_len,
                ..
            } => palette[..(*palette_len as usize)]
                .iter()
                .any(|v| v.has_grass_turf()),
            ChunkStorage::Dense(voxels) => voxels.iter().any(|v| v.has_grass_turf()),
        }
    }

    #[inline(always)]
    pub fn get(&self, x: usize, y: usize, z: usize) -> Voxel {
        match self.homogeneity {
            ChunkHomogeneity::Empty => Voxel::Air,
            ChunkHomogeneity::Solid(voxel) => voxel,
            ChunkHomogeneity::Mixed => self.storage.get(Self::index(x, y, z)),
        }
    }

    pub fn set(&mut self, x: usize, y: usize, z: usize, voxel: Voxel) {
        let old = self.get(x, y, z);
        if old == voxel {
            return;
        }

        let index = Self::index(x, y, z);

        if old.is_empty() {
            self.non_air_count += 1;
        } else if voxel.is_empty() {
            self.non_air_count -= 1;
        }

        let old_is_solid_opaque = old.is_solid_opaque();
        let new_is_solid_opaque = voxel.is_solid_opaque();
        if !old_is_solid_opaque && new_is_solid_opaque {
            self.solid_opaque_count += 1;
        } else if old_is_solid_opaque && !new_is_solid_opaque {
            self.solid_opaque_count -= 1;
        }

        self.storage.set(index, voxel);

        if voxel.is_empty() {
            self.shapes.remove(&index);
            if let Some(ref mut mask) = self.shape_mask {
                mask[index >> 6] &= !(1u64 << (index & 63));
            }
            self.extra_slabs.remove(&index);
            self.fluid_levels.remove(&index);
        } else {
            let def_shape = voxel.default_shape();
            if def_shape != BlockShape::Full {
                self.shapes.entry(index).or_insert((def_shape, 0));
                let mask = self.shape_mask.get_or_insert_with(|| Box::new([0u64; 64]));
                mask[index >> 6] |= 1u64 << (index & 63);
            } else if self.shapes.get(&index).is_some_and(|&(s, _)| {
                matches!(
                    s,
                    BlockShape::Torch
                        | BlockShape::Basket
                        | BlockShape::Pebble
                        | BlockShape::PebbleCluster
                        | BlockShape::Bamboo
                        | BlockShape::CrossBillboard
                        | BlockShape::Cocoon
                        | BlockShape::FlatPad
                        | BlockShape::WallDecal
                        | BlockShape::Cactus
                        | BlockShape::Rubble
                        | BlockShape::Speleothem
                        | BlockShape::StickPile
                        | BlockShape::CocoaPod
                        | BlockShape::HangingFruit
                        | BlockShape::Campfire
                        | BlockShape::Carpet
                        | BlockShape::Nest
                        | BlockShape::FlowerPot
                        | BlockShape::Globe
                        | BlockShape::Candle
                        | BlockShape::Mushroom
                        | BlockShape::CoralFan
                        | BlockShape::CeramicPot
                        | BlockShape::Bucket
                        | BlockShape::RecessedBox
                        | BlockShape::Book
                        | BlockShape::Explosive
                        | BlockShape::CobwebArch
                        | BlockShape::BookOpen
                        | BlockShape::Chain
                        | BlockShape::Lantern
                        | BlockShape::Gravestone
                )
            }) {
                self.shapes.remove(&index);
                if let Some(ref mut mask) = self.shape_mask {
                    mask[index >> 6] &= !(1u64 << (index & 63));
                }
            }
            if !voxel.is_fluid() {
                self.fluid_levels.remove(&index);
            }
        }

        self.homogeneity = if self.non_air_count == 0 {
            self.storage = ChunkStorage::Uniform(Voxel::Air);
            ChunkHomogeneity::Empty
        } else if self.solid_opaque_count == CHUNK_VOLUME && self.is_uniform(voxel) {
            self.storage = ChunkStorage::Uniform(voxel);
            ChunkHomogeneity::Solid(voxel)
        } else {
            ChunkHomogeneity::Mixed
        };
    }

    /// Returns true if all voxels in the chunk match `voxel`.
    #[inline]
    pub fn is_uniform(&self, voxel: Voxel) -> bool {
        match &self.storage {
            ChunkStorage::Uniform(v) => *v == voxel,
            ChunkStorage::Paletted {
                palette,
                palette_len,
                ..
            } => *palette_len == 1 && palette[0] == voxel,
            ChunkStorage::Dense(voxels) => voxels.iter().all(|&v| v == voxel),
        }
    }

    #[inline(always)]
    pub fn get_shape(&self, x: usize, y: usize, z: usize) -> (BlockShape, u8) {
        let Some(ref mask) = self.shape_mask else {
            return (BlockShape::Full, 0);
        };
        let index = Self::index(x, y, z);
        if (mask[index >> 6] & (1u64 << (index & 63))) == 0 {
            (BlockShape::Full, 0)
        } else {
            self.shapes
                .get(&index)
                .copied()
                .unwrap_or((BlockShape::Full, 0))
        }
    }

    pub fn set_shape(&mut self, x: usize, y: usize, z: usize, shape: BlockShape, orientation: u8) {
        let index = Self::index(x, y, z);
        if shape == BlockShape::Full && orientation == 0 {
            self.shapes.remove(&index);
            if let Some(ref mut mask) = self.shape_mask {
                mask[index >> 6] &= !(1u64 << (index & 63));
            }
        } else {
            self.shapes.insert(index, (shape, orientation));
            let mask = self.shape_mask.get_or_insert_with(|| Box::new([0u64; 64]));
            mask[index >> 6] |= 1u64 << (index & 63);
        }
    }

    #[inline]
    pub fn has_shapes(&self) -> bool {
        !self.shapes.is_empty()
    }

    #[inline]
    pub fn shapes(&self) -> &HashMap<usize, (BlockShape, u8)> {
        &self.shapes
    }

    #[inline]
    pub fn get_extra_slab(&self, x: usize, y: usize, z: usize) -> Option<(Voxel, u8)> {
        if self.extra_slabs.is_empty() {
            None
        } else {
            self.extra_slabs.get(&Self::index(x, y, z)).copied()
        }
    }

    #[inline]
    pub fn get_fluid_level(&self, x: usize, y: usize, z: usize) -> u8 {
        if self.fluid_levels.is_empty() {
            0
        } else {
            self.fluid_levels
                .get(&Self::index(x, y, z))
                .copied()
                .unwrap_or(0)
        }
    }

    pub fn set_fluid_level(&mut self, x: usize, y: usize, z: usize, level: u8) {
        let index = Self::index(x, y, z);
        if level == 0 {
            self.fluid_levels.remove(&index);
        } else {
            self.fluid_levels.insert(index, level);
        }
    }

    pub fn set_extra_slab(&mut self, x: usize, y: usize, z: usize, slab: Option<(Voxel, u8)>) {
        let index = Self::index(x, y, z);
        if let Some(s) = slab {
            self.extra_slabs.insert(index, s);
        } else {
            self.extra_slabs.remove(&index);
        }
    }

    #[inline]
    pub fn has_extra_slabs(&self) -> bool {
        !self.extra_slabs.is_empty()
    }

    #[inline]
    #[allow(dead_code)]
    pub fn extra_slabs(&self) -> &HashMap<usize, (Voxel, u8)> {
        &self.extra_slabs
    }

    #[inline]
    #[allow(dead_code)]
    pub fn fluid_levels(&self) -> &HashMap<usize, u8> {
        &self.fluid_levels
    }

    #[inline]
    #[allow(dead_code)]
    pub fn storage(&self) -> &ChunkStorage {
        &self.storage
    }

    #[inline]
    #[allow(dead_code)]
    pub fn set_shape_raw(&mut self, index: usize, shape: BlockShape, orientation: u8) {
        if index >= CHUNK_VOLUME {
            return;
        }
        self.shapes.insert(index, (shape, orientation));
        let mask = self.shape_mask.get_or_insert_with(|| Box::new([0u64; 64]));
        mask[index >> 6] |= 1u64 << (index & 63);
    }

    #[inline]
    #[allow(dead_code)]
    pub fn set_extra_slab_raw(&mut self, index: usize, slab: (Voxel, u8)) {
        self.extra_slabs.insert(index, slab);
    }

    #[inline]
    #[allow(dead_code)]
    pub fn set_fluid_level_raw(&mut self, index: usize, level: u8) {
        self.fluid_levels.insert(index, level);
    }

    #[allow(dead_code)]
    pub fn to_voxels(&self) -> Vec<Voxel> {
        let mut voxels = Vec::with_capacity(CHUNK_VOLUME);
        match self.homogeneity {
            ChunkHomogeneity::Empty => voxels.resize(CHUNK_VOLUME, Voxel::Air),
            ChunkHomogeneity::Solid(v) => voxels.resize(CHUNK_VOLUME, v),
            ChunkHomogeneity::Mixed => {
                for i in 0..CHUNK_VOLUME {
                    voxels.push(self.storage.get(i));
                }
            }
        }
        voxels
    }

    #[inline]
    fn index(x: usize, y: usize, z: usize) -> usize {
        debug_assert!(x < CHUNK_SIZE);
        debug_assert!(y < CHUNK_SIZE);
        debug_assert!(z < CHUNK_SIZE);

        x + z * CHUNK_SIZE + y * CHUNK_SIZE * CHUNK_SIZE
    }

    #[inline]
    pub fn index_to_xyz(index: usize) -> (usize, usize, usize) {
        let x = index % CHUNK_SIZE;
        let z = (index / CHUNK_SIZE) % CHUNK_SIZE;
        let y = index / (CHUNK_SIZE * CHUNK_SIZE);
        (x, y, z)
    }
}

impl Default for Chunk {
    fn default() -> Self {
        Self::new()
    }
}
