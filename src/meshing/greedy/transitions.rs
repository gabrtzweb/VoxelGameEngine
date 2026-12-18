use super::*;
use crate::world::{Voxel, VoxelAccess};

/// Packs an RGB tint into 21 bits (7 bits per channel). Always non-zero for a valid tint
/// (bit 0 of red is forced when the color is pure black) so 0 can mean "untinted".
pub fn pack_tint7(t: [f32; 4]) -> u32 {
    let r = (t[0] * 127.0).round().clamp(0.0, 127.0) as u32;
    let g = (t[1] * 127.0).round().clamp(0.0, 127.0) as u32;
    let b = (t[2] * 127.0).round().clamp(0.0, 127.0) as u32;
    let packed = (r << 14) | (g << 7) | b;
    if packed == 0 { 1 << 14 } else { packed }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransitionCategory {
    Grass = 0,
    GenericSoil = 1,
    GenericRock = 2,
    Snow = 3,
    Moss = 4,
    ArcticMoss = 5,
    TundraGrass = 6,
}

impl TransitionCategory {
    pub const fn base_layer(self) -> usize {
        (self as usize) * 17
    }

    pub fn from_voxel(voxel: Voxel) -> Self {
        if matches!(voxel, Voxel::Snow | Voxel::PathSnowy) {
            Self::Snow
        } else if voxel == Voxel::ArcticMoss {
            Self::ArcticMoss
        } else if voxel == Voxel::Moss {
            Self::Moss
        } else if voxel == Voxel::TundraGrass {
            Self::TundraGrass
        } else if voxel.is_grass_soil() {
            Self::Grass
        } else if matches!(
            voxel,
            Voxel::SandCommon
                | Voxel::SandDune
                | Voxel::SandRed
                | Voxel::PathSandy
                | Voxel::PathDirty
                | Voxel::SandWhite
                | Voxel::GravelDirty
                | Voxel::GravelRocky
                | Voxel::GravelSandy
                | Voxel::Ash
                | Voxel::Mycelium
                | Voxel::ClayBluish
                | Voxel::ClayReddish
                | Voxel::Mud
                | Voxel::PackedMud
                | Voxel::Mulch
                | Voxel::CalicheDirt
                | Voxel::CalicheCoarse
                | Voxel::LateriteDirt
                | Voxel::LateriteCoarse
                | Voxel::LoamDirt
                | Voxel::LoamCoarse
                | Voxel::PeatDirt
                | Voxel::PeatCoarse
                | Voxel::SiltDirt
                | Voxel::SiltCoarse
                | Voxel::PermafrostDirt
                | Voxel::PermafrostCoarse
        ) {
            Self::GenericSoil
        } else {
            Self::GenericRock
        }
    }
}

/// Returns the (orthogonal [up, right, down, left], diagonal [up_right, up_left, down_right, down_left])
/// coordinate offsets in the 2D plane of the face for a given face direction.
pub fn face_in_plane_offsets(direction: FaceDirection) -> ([IVec3; 4], [IVec3; 4]) {
    match direction {
        FaceDirection::PositiveY => (
            [
                IVec3::new(0, 0, -1), // Up (North, -Z)
                IVec3::new(1, 0, 0),  // Right (East, +X)
                IVec3::new(0, 0, 1),  // Down (South, +Z)
                IVec3::new(-1, 0, 0), // Left (West, -X)
            ],
            [
                IVec3::new(1, 0, -1),  // Up-Right (NE)
                IVec3::new(-1, 0, -1), // Up-Left (NW)
                IVec3::new(1, 0, 1),   // Down-Right (SE)
                IVec3::new(-1, 0, 1),  // Down-Left (SW)
            ],
        ),
        FaceDirection::PositiveX => (
            [
                IVec3::new(0, 1, 0),  // Up (+Y)
                IVec3::new(0, 0, 1),  // Right (+Z)
                IVec3::new(0, -1, 0), // Down (-Y)
                IVec3::new(0, 0, -1), // Left (-Z)
            ],
            [
                IVec3::new(0, 1, 1),   // Up-Right (+Y, +Z)
                IVec3::new(0, 1, -1),  // Up-Left (+Y, -Z)
                IVec3::new(0, -1, 1),  // Down-Right (-Y, +Z)
                IVec3::new(0, -1, -1), // Down-Left (-Y, -Z)
            ],
        ),
        FaceDirection::NegativeX => (
            [
                IVec3::new(0, 1, 0),  // Up (+Y)
                IVec3::new(0, 0, -1), // Right (-Z)
                IVec3::new(0, -1, 0), // Down (-Y)
                IVec3::new(0, 0, 1),  // Left (+Z)
            ],
            [
                IVec3::new(0, 1, -1),  // Up-Right (+Y, -Z)
                IVec3::new(0, 1, 1),   // Up-Left (+Y, +Z)
                IVec3::new(0, -1, -1), // Down-Right (-Y, -Z)
                IVec3::new(0, -1, 1),  // Down-Left (-Y, +Z)
            ],
        ),
        FaceDirection::PositiveZ => (
            [
                IVec3::new(0, 1, 0),  // Up (+Y)
                IVec3::new(-1, 0, 0), // Right (-X)
                IVec3::new(0, -1, 0), // Down (-Y)
                IVec3::new(1, 0, 0),  // Left (+X)
            ],
            [
                IVec3::new(-1, 1, 0),  // Up-Right (+Y, -X)
                IVec3::new(1, 1, 0),   // Up-Left (+Y, +X)
                IVec3::new(-1, -1, 0), // Down-Right (-Y, -X)
                IVec3::new(1, -1, 0),  // Down-Left (-Y, +X)
            ],
        ),
        FaceDirection::NegativeZ => (
            [
                IVec3::new(0, 1, 0),  // Up (+Y)
                IVec3::new(1, 0, 0),  // Right (+X)
                IVec3::new(0, -1, 0), // Down (-Y)
                IVec3::new(-1, 0, 0), // Left (-X)
            ],
            [
                IVec3::new(1, 1, 0),   // Up-Right (+Y, +X)
                IVec3::new(-1, 1, 0),  // Up-Left (+Y, -X)
                IVec3::new(1, -1, 0),  // Down-Right (-Y, +X)
                IVec3::new(-1, -1, 0), // Down-Left (-Y, -X)
            ],
        ),
        FaceDirection::NegativeY => ([IVec3::ZERO; 4], [IVec3::ZERO; 4]),
    }
}

/// Computes an unambiguous priority rank for block transitions:
/// - Snow (9) > Grass Turf (8) > Dirts/Moss (7) > Gravel (6) > SandCommon (5) > Other Sands (4) > Clay (3) > Rocks (2) > Wood (1) > None (0)
/// - For Rocks: Mossy rocks > Cobbled rocks > Raw rocks > Sandstones, with voxel ID tie-breaker so adjacent rocks in caves transition organically.
/// - For Soils: MossForest has sub-priority over ordinary dirt.
#[inline]
pub fn transition_priority_rank(voxel: Voxel) -> u32 {
    let p = voxel.transition_priority() as u32;
    if p == 0 {
        return 0;
    }
    if p == 8 {
        // All grass turf blocks share identical priority so grass never spills onto grass
        return 8 << 24;
    }

    let sub_tier: u32 = if p == 2 {
        if matches!(
            voxel,
            Voxel::CobbledAndesite
                | Voxel::CobbledArgillite
                | Voxel::CobbledBasalt
                | Voxel::CobbledGabbro
                | Voxel::CobbledGranite
                | Voxel::CobbledKarst
                | Voxel::CobbledLimestone
                | Voxel::CobbledMagma
                | Voxel::CobbledMantle
                | Voxel::CobbledMarble
        ) {
            3
        } else {
            2
        }
    } else if p == 7 && matches!(voxel, Voxel::Moss | Voxel::ArcticMoss) {
        2
    } else {
        1
    };
    (p << 24) | (sub_tier << 16) | (voxel as u32)
}

/// Computes organic connected textures transition overlay layer, mask index (1..85), and packed tint.
/// Returns (overlay_layer, mask_index, packed_tint), or (0, 0, 0) if no transition applies.
pub fn compute_block_transition(
    world: &impl VoxelAccess,
    world_voxel: IVec3,
    raw_voxel: Voxel,
    direction: FaceDirection,
    textures: &VoxelTextureRegistry,
) -> (u16, u8, u32) {
    if !textures.connected_textures
        || direction == FaceDirection::NegativeY
        || raw_voxel.is_crystal_solid_block()
        || raw_voxel.is_crystal_cluster()
        || (raw_voxel.is_axis_aligned() && world.get_shape(world_voxel).1 != 0)
    {
        return (0, 0, 0);
    }

    // On vertical walls, outcrop blocks with surface turf (grass/snow) act as their underlying block
    // (internal dirt or rock) so grass and snow don't spill down vertical cliff faces.
    let voxel = if direction != FaceDirection::PositiveY && raw_voxel.has_surface_turf() {
        raw_voxel.underlying_block()
    } else {
        raw_voxel
    };

    let my_rank = transition_priority_rank(voxel);
    if my_rank == 0 || voxel.transition_priority() >= 10 {
        return (0, 0, 0);
    }

    let (ortho_offsets, diag_offsets) = face_in_plane_offsets(direction);

    let up_pos = world_voxel + ortho_offsets[0];
    let right_pos = world_voxel + ortho_offsets[1];
    let down_pos = world_voxel + ortho_offsets[2];
    let left_pos = world_voxel + ortho_offsets[3];

    let raw_up_vox = world.get_voxel(up_pos).unwrap_or(Voxel::Air);
    let raw_right_vox = world.get_voxel(right_pos).unwrap_or(Voxel::Air);
    let raw_down_vox = world.get_voxel(down_pos).unwrap_or(Voxel::Air);
    let raw_left_vox = world.get_voxel(left_pos).unwrap_or(Voxel::Air);

    // On vertical walls, neighbors also use their underlying base material if they have surface turf
    let (up_vox, right_vox, down_vox, left_vox) = if direction != FaceDirection::PositiveY {
        (
            if raw_up_vox.has_surface_turf() {
                raw_up_vox.underlying_block()
            } else {
                raw_up_vox
            },
            if raw_right_vox.has_surface_turf() {
                raw_right_vox.underlying_block()
            } else {
                raw_right_vox
            },
            if raw_down_vox.has_surface_turf() {
                raw_down_vox.underlying_block()
            } else {
                raw_down_vox
            },
            if raw_left_vox.has_surface_turf() {
                raw_left_vox.underlying_block()
            } else {
                raw_left_vox
            },
        )
    } else {
        (raw_up_vox, raw_right_vox, raw_down_vox, raw_left_vox)
    };

    let up_r = transition_priority_rank(up_vox);
    let right_r = transition_priority_rank(right_vox);
    let down_r = transition_priority_rank(down_vox);
    let left_r = transition_priority_rank(left_vox);

    let max_p = up_r.max(right_r).max(down_r).max(left_r);

    if max_p > my_rank {
        let mut bitmask = 0u8;
        let mut highest_neighbor = Voxel::Air;
        let mut highest_pos = world_voxel;

        if up_r == max_p {
            bitmask |= 1;
            highest_neighbor = up_vox;
            highest_pos = up_pos;
        }
        if right_r == max_p {
            bitmask |= 2;
            highest_neighbor = right_vox;
            highest_pos = right_pos;
        }
        if down_r == max_p {
            bitmask |= 4;
            highest_neighbor = down_vox;
            highest_pos = down_pos;
        }
        if left_r == max_p {
            bitmask |= 8;
            highest_neighbor = left_vox;
            highest_pos = left_pos;
        }

        // On vertical walls: if the bottom edge has a floor transition (e.g. Sand floor),
        // check whether the left or right neighbor is a different solid block.
        // If so, curve the floor transition up into the corner (Mask 4 for left, Mask 3 for right, Mask 5 for both).
        if direction != FaceDirection::PositiveY && (bitmask & 4) != 0 {
            if left_vox != voxel && left_vox.is_solid_opaque() {
                bitmask |= 8;
            }
            if right_vox != voxel && right_vox.is_solid_opaque() {
                bitmask |= 2;
            }
        }

        let mask_file_id = match bitmask {
            1 => 15,
            2 => 7,
            3 => 10,
            4 => 1,
            5 => 6,
            6 => 3,
            7 => 12,
            8 => 9,
            9 => 11,
            10 => 13,
            11 => 13,
            12 => 4,
            13 => 6,
            14 => 5,
            15 => 8,
            _ => 8,
        };

        // Grass never overlays onto grass
        if raw_voxel.is_grass_soil() && highest_neighbor.is_grass_soil() {
            return (0, 0, 0);
        }

        let category = TransitionCategory::from_voxel(highest_neighbor);
        let mask_index = (category.base_layer() + mask_file_id + 1) as u8;

        let (overlay_layer, packed_tint) = match category {
            TransitionCategory::Grass => (
                textures
                    .get_face_texture_info(highest_neighbor, highest_pos, direction)
                    .0,
                if matches!(highest_neighbor, Voxel::Grass) {
                    pack_tint7(highest_neighbor.tint_color_at(highest_pos))
                } else {
                    0
                },
            ),
            TransitionCategory::GenericSoil
            | TransitionCategory::GenericRock
            | TransitionCategory::Moss
            | TransitionCategory::ArcticMoss
            | TransitionCategory::TundraGrass => (
                textures
                    .get_face_texture_info(highest_neighbor, highest_pos, direction)
                    .0,
                0,
            ),
            TransitionCategory::Snow => (0, 0),
        };

        return (overlay_layer, mask_index, packed_tint);
    }

    let up_right_pos = world_voxel + diag_offsets[0];
    let up_left_pos = world_voxel + diag_offsets[1];
    let down_right_pos = world_voxel + diag_offsets[2];
    let down_left_pos = world_voxel + diag_offsets[3];

    let raw_up_right_vox = world.get_voxel(up_right_pos).unwrap_or(Voxel::Air);
    let raw_up_left_vox = world.get_voxel(up_left_pos).unwrap_or(Voxel::Air);
    let raw_down_right_vox = world.get_voxel(down_right_pos).unwrap_or(Voxel::Air);
    let raw_down_left_vox = world.get_voxel(down_left_pos).unwrap_or(Voxel::Air);

    let (up_right_vox, up_left_vox, down_right_vox, down_left_vox) =
        if direction != FaceDirection::PositiveY {
            (
                if raw_up_right_vox.has_surface_turf() {
                    raw_up_right_vox.underlying_block()
                } else {
                    raw_up_right_vox
                },
                if raw_up_left_vox.has_surface_turf() {
                    raw_up_left_vox.underlying_block()
                } else {
                    raw_up_left_vox
                },
                if raw_down_right_vox.has_surface_turf() {
                    raw_down_right_vox.underlying_block()
                } else {
                    raw_down_right_vox
                },
                if raw_down_left_vox.has_surface_turf() {
                    raw_down_left_vox.underlying_block()
                } else {
                    raw_down_left_vox
                },
            )
        } else {
            (
                raw_up_right_vox,
                raw_up_left_vox,
                raw_down_right_vox,
                raw_down_left_vox,
            )
        };

    let up_right_r = transition_priority_rank(up_right_vox);
    let up_left_r = transition_priority_rank(up_left_vox);
    let down_right_r = transition_priority_rank(down_right_vox);
    let down_left_r = transition_priority_rank(down_left_vox);

    let max_diag = up_right_r.max(up_left_r).max(down_right_r).max(down_left_r);

    if max_diag > my_rank {
        let (mask_file_id, highest_neighbor, highest_pos) = if up_right_r == max_diag {
            (14, up_right_vox, up_right_pos)
        } else if up_left_r == max_diag {
            (16, up_left_vox, up_left_pos)
        } else if down_right_r == max_diag {
            (0, down_right_vox, down_right_pos)
        } else {
            (2, down_left_vox, down_left_pos)
        };

        // Grass never overlays onto grass
        if raw_voxel.is_grass_soil() && highest_neighbor.is_grass_soil() {
            return (0, 0, 0);
        }

        let category = TransitionCategory::from_voxel(highest_neighbor);
        let mask_index = (category.base_layer() + mask_file_id + 1) as u8;

        let (overlay_layer, packed_tint) = match category {
            TransitionCategory::Grass => (
                textures
                    .get_face_texture_info(highest_neighbor, highest_pos, direction)
                    .0,
                if matches!(highest_neighbor, Voxel::Grass) {
                    pack_tint7(highest_neighbor.tint_color_at(highest_pos))
                } else {
                    0
                },
            ),
            TransitionCategory::GenericSoil
            | TransitionCategory::GenericRock
            | TransitionCategory::Moss
            | TransitionCategory::ArcticMoss
            | TransitionCategory::TundraGrass => (
                textures
                    .get_face_texture_info(highest_neighbor, highest_pos, direction)
                    .0,
                0,
            ),
            TransitionCategory::Snow => (0, 0),
        };

        return (overlay_layer, mask_index, packed_tint);
    }

    (0, 0, 0)
}
