use super::*;
use crate::{
    generation::{biome::BiomeType, generator::TerrainColumn},
    world::{BlockShape, Voxel},
};

#[allow(clippy::too_many_arguments)]
pub(super) fn populate_marine_column(
    voxels: &mut [Voxel],
    chunk_shapes: &mut Vec<(usize, BlockShape, u8)>,
    chunk_min_y: i32,
    lx: usize,
    lz: usize,
    wx: i32,
    wz: i32,
    surface_y: i32,
    water_level: i32,
    depth: i32,
    ground: Voxel,
    col: TerrainColumn,
    seed: u32,
) {
    if col.biome == BiomeType::GeothermalBasin && !col.is_river {
        return;
    }

    let h = hash2d(wx, wz, seed ^ 0xA0AA_71C5);
    let r = hash_f32(h);
    let orient = ((wx.wrapping_mul(31) ^ wz.wrapping_mul(17)) & 3).unsigned_abs() as u8;

    // Floating Lily Pads on shallow calm swamp / lake / oasis water
    let is_swamp = matches!(
        col.biome,
        BiomeType::WillowMarsh | BiomeType::MangroveSwamp
    );
    if (col.is_lake
        || is_swamp
        || matches!(col.biome, BiomeType::Mudflats | BiomeType::Desert))
        && depth <= 6
    {
        let lily_patch = patch_noise(wx, wz, 14.0, seed ^ 0x1117_FAD0);
        let (patch_thresh, spawn_prob) = if is_swamp && depth <= 4 {
            (0.32, 0.24)
        } else {
            (0.62, 0.06)
        };
        if lily_patch > patch_thresh && r < spawn_prob {
            set_air_only_in_chunk(
                voxels,
                chunk_shapes,
                chunk_min_y,
                lx,
                water_level + 1,
                lz,
                Voxel::VegeLilyPad,
                BlockShape::FlatPad,
                0,
            );
        }
    }

    if depth < 2 {
        return;
    }

    let floor_y = surface_y + 1;

    // Underwater Hydrothermal Vents (`GeothermalVent`) + Volcanic `Magma` pockets on deep seabeds
    if !col.is_river && !col.is_lake && depth >= 6 && floor_y + 2 < water_level {
        let vent_patch = patch_noise(wx, wz, 22.0, seed ^ 0x6E07_3A11);
        let h_vent = hash2d(wx, wz, seed ^ 0x6E07_9944);
        let r_vent = hash_f32(h_vent);
        let should_spawn_vent = match col.biome {
            BiomeType::ColdOcean | BiomeType::VolcanicWastes => vent_patch > 0.58 && r_vent < 0.032,
            BiomeType::WarmOcean if depth >= 8 => vent_patch > 0.68 && r_vent < 0.012,
            _ => false,
        };
        if should_spawn_vent {
            let above_height: i32 = if depth >= 8 && ((h_vent >> 8) & 1) == 0 {
                2
            } else {
                1
            };
            let underground_depth: i32 = 2 + ((h_vent >> 9) & 1) as i32;

            for y in (floor_y - underground_depth)..(floor_y + above_height) {
                set_voxel_in_chunk(
                    voxels,
                    chunk_shapes,
                    chunk_min_y,
                    lx,
                    y,
                    lz,
                    Voxel::GeothermalVent,
                    BlockShape::Full,
                    0,
                );
            }

            let magma_top_y = floor_y - underground_depth - 1;
            for y in (magma_top_y - 1)..=magma_top_y {
                set_voxel_in_chunk(
                    voxels,
                    chunk_shapes,
                    chunk_min_y,
                    lx,
                    y,
                    lz,
                    Voxel::Magma,
                    BlockShape::Full,
                    0,
                );
            }

            // Surround chimney with 1-2 submerged Magma / Basalt pockets inside chunk bounds
            for (i, (dx, dz)) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)].iter().enumerate() {
                let nlx = lx as i32 + dx;
                let nlz = lz as i32 + dz;
                if !(0..CHUNK_SIZE as i32).contains(&nlx) || !(0..CHUNK_SIZE as i32).contains(&nlz)
                {
                    continue;
                }
                if (h_vent >> (12 + i * 2)).is_multiple_of(3) {
                    let accent = if ((h_vent >> (10 + i)) & 1) == 0 {
                        Voxel::Magma
                    } else {
                        Voxel::Basalt
                    };
                    set_voxel_in_chunk(
                        voxels,
                        chunk_shapes,
                        chunk_min_y,
                        nlx as usize,
                        floor_y - 1,
                        nlz as usize,
                        accent,
                        BlockShape::Full,
                        0,
                    );
                }
            }
            return;
        }
    }

    // Underwater Rubble scattered across ocean floors, riverbeds, and lakebeds
    let h_rub = hash2d(wx, wz, seed ^ 0x50B3_70B1);
    if hash_f32(h_rub) < 0.018 {
        let rubble = matching_rubble_for(ground, col.biome, h_rub);
        set_voxel_in_chunk(
            voxels,
            chunk_shapes,
            chunk_min_y,
            lx,
            floor_y,
            lz,
            rubble,
            BlockShape::Rubble,
            orient,
        );
        return;
    }

    // Strictly exclude marine corals, kelp, and red algae from freshwater lakes, rivers, estuaries, and wetlands
    let is_freshwater = col.is_river
        || col.is_lake
        || matches!(
            col.biome,
            BiomeType::Mudflats
                | BiomeType::WillowMarsh
                | BiomeType::MangroveSwamp
                | BiomeType::Desert
        );

    // Vibrant Coral Reefs: dense, multi-block branching colonies with 6-face wall/top coral fans (ocean only)
    let is_coral_zone = !is_freshwater
        && (matches!(col.biome, BiomeType::CoralReefs | BiomeType::WarmOcean)
            || col.climate.temperature > -0.15);
    if is_coral_zone && depth <= 22 {
        let reef_patch = patch_noise(wx, wz, 20.0, seed ^ 0xC07A_1FEF);
        let reef_cluster = patch_noise(wx, wz, 7.0, seed ^ 0xC07A_8841);
        let (threshold, chance) = if col.biome == BiomeType::CoralReefs {
            (0.30, 0.34)
        } else if col.biome == BiomeType::WarmOcean {
            (0.44, 0.24)
        } else {
            (0.54, 0.18)
        };
        // Organic Coralstone seabed patches underneath and around coral reef clusters
        if reef_patch > threshold - 0.04 && reef_cluster > 0.30 {
            let cs_patch = patch_noise(wx, wz, 5.5, seed ^ 0xC057_09E1);
            if cs_patch > 0.44 {
                let ly = surface_y - chunk_min_y;
                if (0..CHUNK_SIZE as i32).contains(&ly) {
                    let idx = chunk_idx(lx, ly as usize, lz);
                    if voxels[idx].is_solid_opaque() {
                        voxels[idx] = Voxel::Coralstone;
                    }
                }
            }
        }
        if reef_patch > threshold && reef_cluster > 0.36 && r < chance {
            // Ensure seabed directly beneath coral colonies frequently transitions to Coralstone
            if !(h >> 3).is_multiple_of(4) {
                let ly = surface_y - chunk_min_y;
                if (0..CHUNK_SIZE as i32).contains(&ly) {
                    let idx = chunk_idx(lx, ly as usize, lz);
                    if voxels[idx].is_solid_opaque() {
                        voxels[idx] = Voxel::Coralstone;
                    }
                }
            }
            // Pick a coherent colony species per small 5x5 cell so nearby corals form lush reefs
            let colony_h = hash2d(wx.div_euclid(5), wz.div_euclid(5), seed ^ 0xC07A_5512);
            let variant = if (h >> 6).is_multiple_of(5) {
                (h >> 8) % 10
            } else {
                (colony_h >> 4) % 10
            };
            let (coral_block, coral_fan) = match variant {
                0 => (Voxel::SunCoral, Voxel::SunCoralFan),
                1 => (Voxel::BubbleCoral, Voxel::BubbleCoralFan),
                2 => (Voxel::FireCoral, Voxel::FireCoralFan),
                3 => (Voxel::SpikeCoral, Voxel::SpikeCoralFan),
                4 => (Voxel::HornCoral, Voxel::HornCoralFan),
                5 => (Voxel::StaghornCoral, Voxel::StaghornCoralFan),
                6 => (Voxel::BubbleCoral, Voxel::BubbleCoralFan),
                7 => (Voxel::StaghornCoral, Voxel::StaghornCoralFan),
                8 => (Voxel::SunCoral, Voxel::SunCoralFan),
                _ => (Voxel::TubeCoral, Voxel::TubeCoralFan),
            };

            let chunk_origin_x = wx - lx as i32;
            let chunk_origin_z = wz - lz as i32;
            let try_place_coral = |voxels: &mut [Voxel],
                                   chunk_shapes: &mut Vec<(usize, BlockShape, u8)>,
                                   tx: i32,
                                   ty: i32,
                                   tz: i32,
                                   vox: Voxel,
                                   shape: BlockShape,
                                   orient: u8| {
                let nlx = tx - chunk_origin_x;
                let nlz = tz - chunk_origin_z;
                if !(0..CHUNK_SIZE as i32).contains(&nlx) || !(0..CHUNK_SIZE as i32).contains(&nlz)
                {
                    return;
                }
                if ty >= water_level {
                    return;
                }
                set_voxel_in_chunk(
                    voxels,
                    chunk_shapes,
                    chunk_min_y,
                    nlx as usize,
                    ty,
                    nlz as usize,
                    vox,
                    shape,
                    orient,
                );
            };

            let decorate_coral_block = |voxels: &mut [Voxel],
                                        chunk_shapes: &mut Vec<(usize, BlockShape, u8)>,
                                        bx: i32,
                                        by: i32,
                                        bz: i32,
                                        dh: u32| {
                // Top fan (orientation 0: floor +Y)
                if !(dh >> 2).is_multiple_of(3) {
                    try_place_coral(
                        voxels,
                        chunk_shapes,
                        bx,
                        by + 1,
                        bz,
                        coral_fan,
                        BlockShape::CrossBillboard,
                        0,
                    );
                }
                // Lateral wall coral fans (orientations 2..=5, identical to cave crystal clusters!)
                // 2: +Z (North wall), 3: -Z (South wall), 4: +X (West wall), 5: -X (East wall)
                let sides: [(i32, i32, u8); 4] = [(0, 1, 2), (0, -1, 3), (1, 0, 4), (-1, 0, 5)];
                for (si, &(sdx, sdz, sorient)) in sides.iter().enumerate() {
                    if ((dh >> (6 + si * 3)) % 5) < 2 {
                        try_place_coral(
                            voxels,
                            chunk_shapes,
                            bx + sdx,
                            by,
                            bz + sdz,
                            coral_fan,
                            BlockShape::CrossBillboard,
                            sorient,
                        );
                    }
                }
            };

            let structure_roll = (h >> 16) % 10;
            if structure_roll < 6 && depth >= 4 {
                // Multi-block 3D Coral Structure (Spire, Branching Tree, or Reef Mound)
                let arch = (h >> 20) % 3;
                match arch {
                    0 => {
                        // Tall Coral Spire / Pillar (2..=4 blocks stacked vertically)
                        let spire_h = (2 + ((h >> 12) as i32 % 3)).min(depth - 1);
                        for dy in 0..spire_h {
                            try_place_coral(
                                voxels,
                                chunk_shapes,
                                wx,
                                floor_y + dy,
                                wz,
                                coral_block,
                                BlockShape::Full,
                                0,
                            );
                        }
                        for dy in 0..spire_h {
                            decorate_coral_block(
                                voxels,
                                chunk_shapes,
                                wx,
                                floor_y + dy,
                                wz,
                                h.wrapping_add(dy as u32 * 97),
                            );
                        }
                    }
                    1 => {
                        // Branching Coral Tree (vertical stem + 2..=3 outward/upward arms)
                        let stem_h = (2 + ((h >> 12) as i32 % 2)).min(depth - 2);
                        for dy in 0..stem_h {
                            try_place_coral(
                                voxels,
                                chunk_shapes,
                                wx,
                                floor_y + dy,
                                wz,
                                coral_block,
                                BlockShape::Full,
                                0,
                            );
                        }
                        let arm_dirs = [(1, 0), (-1, 0), (0, 1), (0, -1)];
                        for (ai, &(adx, adz)) in arm_dirs.iter().enumerate() {
                            if !(h >> (10 + ai * 2)).is_multiple_of(3) {
                                let arm_y = floor_y + stem_h - 1;
                                try_place_coral(
                                    voxels,
                                    chunk_shapes,
                                    wx + adx,
                                    arm_y,
                                    wz + adz,
                                    coral_block,
                                    BlockShape::Full,
                                    0,
                                );
                                // Tip rises +1 block like staghorn/branching coral
                                let tip_y = arm_y + 1;
                                try_place_coral(
                                    voxels,
                                    chunk_shapes,
                                    wx + adx,
                                    tip_y,
                                    wz + adz,
                                    coral_block,
                                    BlockShape::Full,
                                    0,
                                );
                                decorate_coral_block(
                                    voxels,
                                    chunk_shapes,
                                    wx + adx,
                                    tip_y,
                                    wz + adz,
                                    h.wrapping_add(ai as u32 * 131),
                                );
                            }
                        }
                        decorate_coral_block(
                            voxels,
                            chunk_shapes,
                            wx,
                            floor_y + stem_h - 1,
                            wz,
                            h ^ 0x3311,
                        );
                    }
                    _ => {
                        // Compact Coral Reef Mound (2..=3 wide base + stacked center peak)
                        try_place_coral(
                            voxels,
                            chunk_shapes,
                            wx,
                            floor_y,
                            wz,
                            coral_block,
                            BlockShape::Full,
                            0,
                        );
                        try_place_coral(
                            voxels,
                            chunk_shapes,
                            wx,
                            floor_y + 1,
                            wz,
                            coral_block,
                            BlockShape::Full,
                            0,
                        );
                        for (ai, &(adx, adz)) in
                            [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().enumerate()
                        {
                            if (h >> (10 + ai * 2)).is_multiple_of(2) {
                                try_place_coral(
                                    voxels,
                                    chunk_shapes,
                                    wx + adx,
                                    floor_y,
                                    wz + adz,
                                    coral_block,
                                    BlockShape::Full,
                                    0,
                                );
                                decorate_coral_block(
                                    voxels,
                                    chunk_shapes,
                                    wx + adx,
                                    floor_y,
                                    wz + adz,
                                    h.wrapping_add(ai as u32 * 53),
                                );
                            }
                        }
                        decorate_coral_block(voxels, chunk_shapes, wx, floor_y + 1, wz, h ^ 0x7722);
                    }
                }
            } else {
                // Standalone floor coral fan around the colony
                set_voxel_in_chunk(
                    voxels,
                    chunk_shapes,
                    chunk_min_y,
                    lx,
                    floor_y,
                    lz,
                    coral_fan,
                    BlockShape::CrossBillboard,
                    0,
                );
            }
            return;
        }
    }

    // Kelp & Bull Kelp underwater forests in any deep coastal water or ocean (depth >= 4, ocean only)
    if depth >= 4 && !is_freshwater {
        let kelp_patch = patch_noise(wx, wz, 18.0, seed ^ 0x0E1F_4422);
        let (kelp_thresh, kelp_chance) = if col.biome == BiomeType::ColdOcean {
            (0.26, 0.28)
        } else if col.biome == BiomeType::WarmOcean {
            (0.68, 0.04)
        } else {
            (0.50, 0.11)
        };
        if kelp_patch > kelp_thresh && r < kelp_chance {
            let is_bull = col.biome == BiomeType::ColdOcean
                || col.climate.temperature < 0.1
                || ((h >> 12) & 1) == 0;
            let max_h = (depth - 2).clamp(2, 9);
            let stalk_h = 2 + ((h >> 16) as i32 % (max_h - 1).max(1));
            let (plant_vox, tip_vox) = if is_bull {
                (Voxel::BullKelpPlant, Voxel::BullKelp)
            } else {
                (Voxel::KelpPlant, Voxel::Kelp)
            };
            for dy in 0..stalk_h {
                let v = if dy + 1 == stalk_h {
                    tip_vox
                } else {
                    plant_vox
                };
                set_voxel_in_chunk(
                    voxels,
                    chunk_shapes,
                    chunk_min_y,
                    lx,
                    floor_y + dy,
                    lz,
                    v,
                    BlockShape::CrossBillboard,
                    0,
                );
            }
            return;
        }
    }

    // Lush Seagrass & Red Algae underwater meadows (extra dense on SeagrassMeadows & SeagrassSand!)
    let sg_patch = patch_noise(wx, wz, 14.0, seed ^ 0x5EA6_7A55);
    let (sg_thresh, sg_chance) =
        if col.biome == BiomeType::WarmOcean || ground == Voxel::SeagrassSand {
            (0.15, 0.45)
        } else {
            (0.35, 0.22)
        };
    if sg_patch > sg_thresh && r < sg_chance {
        let can_be_tall = water_level - floor_y >= 2
            && (col.biome == BiomeType::WarmOcean || ground == Voxel::SeagrassSand)
            && ((h >> 12) % 3 == 0);
        if can_be_tall {
            set_voxel_in_chunk(
                voxels,
                chunk_shapes,
                chunk_min_y,
                lx,
                floor_y,
                lz,
                Voxel::TallSeagrassBottom,
                BlockShape::CrossBillboard,
                0,
            );
            set_voxel_in_chunk(
                voxels,
                chunk_shapes,
                chunk_min_y,
                lx,
                floor_y + 1,
                lz,
                Voxel::TallSeagrassTop,
                BlockShape::CrossBillboard,
                0,
            );
        } else {
            let vox = if !is_freshwater
                && (h >> 10).is_multiple_of(8)
                && col.biome != BiomeType::WarmOcean
            {
                Voxel::RedAlgae
            } else {
                Voxel::Seagrass
            };
            set_voxel_in_chunk(
                voxels,
                chunk_shapes,
                chunk_min_y,
                lx,
                floor_y,
                lz,
                vox,
                BlockShape::CrossBillboard,
                0,
            );
        }
    }
}

