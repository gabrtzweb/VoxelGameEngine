use crate::world::{BlockShape, Voxel};

/// Rotates a relative `(dx, dz)` voxel offset clockwise around +Y by `rot_steps * 90°`.
/// Right-handed Y-up: looking down from +Y, `+X (1,0) -> +Z (0,1) -> -X (-1,0) -> -Z (0,-1)`.
#[inline]
pub fn rotate_offset_cw(dx: i16, dz: i16, rot_steps: u8) -> (i16, i16) {
    match rot_steps & 3 {
        0 => (dx, dz),
        1 => (-dz, dx),
        2 => (-dx, -dz),
        _ => (dz, -dx),
    }
}

/// Rotates a voxel's `(shape, orientation)` clockwise around +Y by `rot_steps * 90°`.
pub fn rotate_shape_orient_cw(voxel: Voxel, shape: BlockShape, orient: u8, rot_steps: u8) -> u8 {
    let steps = rot_steps & 3;
    if steps == 0 {
        return orient;
    }
    let mut o = orient;
    for _ in 0..steps {
        o = rotate_once_cw(voxel, shape, o);
    }
    o
}

#[inline]
fn rotate_once_cw(voxel: Voxel, shape: BlockShape, orient: u8) -> u8 {
    if voxel.is_branch() {
        // Branch orientations (src/meshing/shapes/fixtures/flora_crops.rs):
        // 0=+Z, 1=-Z, 2=+X, 3=-X, 4=+Y, 5=-Y
        return match orient % 6 {
            0 => 3, // +Z -> -X
            3 => 1, // -X -> -Z
            1 => 2, // -Z -> +X
            2 => 0, // +X -> +Z
            other => other,
        };
    }

    match shape {
        BlockShape::Full | BlockShape::Chain => match orient % 3 {
            0 => 0, // Y
            1 => 2, // X -> Z
            _ => 1, // Z -> X
        },
        BlockShape::Slab | BlockShape::WallDecal | BlockShape::CrossBillboard => match orient % 6 {
            0 => 0,
            1 => 1,
            2 => 5, // -Z -> +X
            5 => 3, // +X -> +Z
            3 => 4, // +Z -> -X
            _ => 2, // -X -> -Z
        },
        BlockShape::Stair => {
            let inv = if orient >= 4 { 4 } else { 0 };
            let next = match orient % 4 {
                0 => 2, // +X -> +Z
                2 => 1, // +Z -> -X
                1 => 3, // -X -> -Z
                _ => 0, // -Z -> +X
            };
            inv + next
        }
        BlockShape::Column => match orient % 7 {
            0 => 0,
            1 => 2, // (-X,-Z) -> (+X,-Z)
            2 => 4, // (+X,-Z) -> (+X,+Z)
            4 => 3, // (+X,+Z) -> (-X,+Z)
            3 => 1, // (-X,+Z) -> (-X,-Z)
            5 => 6, // EW -> NS
            _ => 5, // NS -> EW
        },
        BlockShape::Torch | BlockShape::CoralFan => match orient % 5 {
            0 => 0,
            1 => 4, // -Z -> +X
            4 => 2, // +X -> +Z
            2 => 3, // +Z -> -X
            _ => 1, // -X -> -Z
        },
        BlockShape::Pebble
        | BlockShape::PebbleCluster
        | BlockShape::Rubble
        | BlockShape::StickPile
        | BlockShape::CocoaPod
        | BlockShape::Globe
        | BlockShape::CeramicPot
        | BlockShape::Bucket
        | BlockShape::Book
        | BlockShape::BookOpen
        | BlockShape::Explosive
        | BlockShape::CobwebArch
        | BlockShape::Gravestone => (orient & !3) | (((orient & 3) + 1) & 3),
        _ => orient,
    }
}

/// Mirrors a relative `(dx, dz)` voxel offset across the X axis (`dx -> -dx`).
#[inline]
pub fn mirror_offset_x(dx: i16, dz: i16) -> (i16, i16) {
    (-dx, dz)
}

/// Mirrors a relative `(dx, dz)` voxel offset across the Z axis (`dz -> -dz`).
#[inline]
pub fn mirror_offset_z(dx: i16, dz: i16) -> (i16, i16) {
    (dx, -dz)
}

/// Mirrors a voxel's `(shape, orientation)` across the X axis (`+X <-> -X`).
pub fn mirror_shape_orient_x(voxel: Voxel, shape: BlockShape, orient: u8) -> u8 {
    if voxel.is_branch() {
        return match orient % 6 {
            2 => 3,
            3 => 2,
            other => other,
        };
    }

    match shape {
        BlockShape::Slab | BlockShape::WallDecal | BlockShape::CrossBillboard => match orient % 6 {
            4 => 5,
            5 => 4,
            other => other,
        },
        BlockShape::Stair => {
            let inv = if orient >= 4 { 4 } else { 0 };
            let next = match orient % 4 {
                0 => 1,
                1 => 0,
                other => other,
            };
            inv + next
        }
        BlockShape::Column => match orient % 7 {
            1 => 2,
            2 => 1,
            3 => 4,
            4 => 3,
            other => other,
        },
        BlockShape::Torch | BlockShape::CoralFan => match orient % 5 {
            3 => 4,
            4 => 3,
            other => other,
        },
        BlockShape::Pebble
        | BlockShape::PebbleCluster
        | BlockShape::Rubble
        | BlockShape::StickPile
        | BlockShape::CocoaPod
        | BlockShape::Globe
        | BlockShape::CeramicPot
        | BlockShape::Bucket
        | BlockShape::Book
        | BlockShape::BookOpen
        | BlockShape::Explosive
        | BlockShape::CobwebArch
        | BlockShape::Gravestone => {
            let hi = orient & !3;
            let lo = match orient & 3 {
                1 => 3,
                3 => 1,
                other => other,
            };
            hi | lo
        }
        _ => orient,
    }
}

/// Mirrors a voxel's `(shape, orientation)` across the Z axis (`+Z <-> -Z`).
pub fn mirror_shape_orient_z(voxel: Voxel, shape: BlockShape, orient: u8) -> u8 {
    if voxel.is_branch() {
        return match orient % 6 {
            0 => 1,
            1 => 0,
            other => other,
        };
    }

    match shape {
        BlockShape::Slab | BlockShape::WallDecal | BlockShape::CrossBillboard => match orient % 6 {
            2 => 3,
            3 => 2,
            other => other,
        },
        BlockShape::Stair => {
            let inv = if orient >= 4 { 4 } else { 0 };
            let next = match orient % 4 {
                2 => 3,
                3 => 2,
                other => other,
            };
            inv + next
        }
        BlockShape::Column => match orient % 7 {
            1 => 3,
            3 => 1,
            2 => 4,
            4 => 2,
            other => other,
        },
        BlockShape::Torch | BlockShape::CoralFan => match orient % 5 {
            1 => 2,
            2 => 1,
            other => other,
        },
        BlockShape::Pebble
        | BlockShape::PebbleCluster
        | BlockShape::Rubble
        | BlockShape::StickPile
        | BlockShape::CocoaPod
        | BlockShape::Globe
        | BlockShape::CeramicPot
        | BlockShape::Bucket
        | BlockShape::Book
        | BlockShape::BookOpen
        | BlockShape::Explosive
        | BlockShape::CobwebArch
        | BlockShape::Gravestone => {
            let hi = orient & !3;
            let lo = match orient & 3 {
                0 => 2,
                2 => 0,
                other => other,
            };
            hi | lo
        }
        _ => orient,
    }
}

/// Optional biome/material palette remapping applied while stamping generic prefabs.
#[derive(Debug, Clone, Copy, Default)]
pub struct PaletteSwap {
    pub rock_base: Option<Voxel>,
    pub wood_log: Option<Voxel>,
    pub wood_bark: Option<Voxel>,
    pub wood_planks: Option<Voxel>,
    pub wood_branch: Option<Voxel>,
    pub wood_leaves: Option<Voxel>,
    pub maple_leaves: Option<Voxel>,
}

impl PaletteSwap {
    pub const fn none() -> Self {
        Self {
            rock_base: None,
            wood_log: None,
            wood_bark: None,
            wood_planks: None,
            wood_branch: None,
            wood_leaves: None,
            maple_leaves: None,
        }
    }

    pub fn for_maple(leaves: Voxel) -> Self {
        Self {
            maple_leaves: Some(leaves),
            ..Self::none()
        }
    }

    pub fn for_wood(log: Voxel, bark: Voxel, branch: Voxel, leaves: Voxel) -> Self {
        Self {
            wood_log: Some(log),
            wood_bark: Some(bark),
            wood_branch: Some(branch),
            wood_leaves: Some(leaves),
            ..Self::none()
        }
    }

    pub fn for_rock(host_stone: Voxel) -> Self {
        Self {
            rock_base: Some(host_stone),
            ..Self::none()
        }
    }

    /// Adapts generic Oak/Andesite structures (such as `supply_cache_01`) to match the biome.
    pub fn for_biome_structure(biome: crate::generation::BiomeType, host_stone: Voxel) -> Self {
        let (log, bark, planks, branch, leaves) = wood_family_for_biome(biome);
        Self {
            rock_base: Some(host_stone),
            wood_log: Some(log),
            wood_bark: Some(bark),
            wood_planks: Some(planks),
            wood_branch: Some(branch),
            wood_leaves: Some(leaves),
            maple_leaves: None,
        }
    }

    pub fn apply(&self, voxel: Voxel) -> Voxel {
        if let Some(maple_lf) = self.maple_leaves
            && matches!(
                voxel,
                Voxel::MapleLeavesOrange | Voxel::MapleLeavesRed | Voxel::MapleLeavesYellow
            )
        {
            return maple_lf;
        }

        if let Some(rock) = self.rock_base {
            let (cobble, pebble, rubble, spike) = rock_family_for(rock);
            match voxel {
                Voxel::Andesite => return rock,
                Voxel::CobbledAndesite => return cobble,
                Voxel::AndesitePebble => return pebble,
                Voxel::AndesiteRubble => return rubble,
                Voxel::AndesiteSpike => return spike,
                _ => {}
            }
        }

        if let Some(log) = self.wood_log
            && voxel == Voxel::OakLog
        {
            return log;
        }
        if let Some(bark) = self.wood_bark
            && voxel == Voxel::OakWood
        {
            return bark;
        }
        if let Some(planks) = self.wood_planks
            && voxel == Voxel::OakPlanks
        {
            return planks;
        }
        if let Some(branch) = self.wood_branch
            && voxel == Voxel::OakBranch
        {
            return branch;
        }
        if let Some(leaves) = self.wood_leaves
            && voxel == Voxel::OakLeaves
        {
            return leaves;
        }

        voxel
    }
}

fn rock_family_for(rock: Voxel) -> (Voxel, Voxel, Voxel, Voxel) {
    match rock {
        Voxel::Argillite => (
            Voxel::CobbledArgillite,
            Voxel::ArgillitePebble,
            Voxel::ArgilliteRubble,
            Voxel::ArgilliteSpike,
        ),
        Voxel::Basalt => (
            Voxel::CobbledBasalt,
            Voxel::BasaltPebble,
            Voxel::BasaltRubble,
            Voxel::BasaltSpike,
        ),
        Voxel::Gabbro => (
            Voxel::CobbledGabbro,
            Voxel::GabbroPebble,
            Voxel::GabbroRubble,
            Voxel::GabbroSpike,
        ),
        Voxel::Granite => (
            Voxel::CobbledGranite,
            Voxel::GranitePebble,
            Voxel::GraniteRubble,
            Voxel::GraniteSpike,
        ),
        Voxel::Karst => (
            Voxel::CobbledKarst,
            Voxel::KarstPebble,
            Voxel::KarstRubble,
            Voxel::KarstSpike,
        ),
        Voxel::Limestone => (
            Voxel::CobbledLimestone,
            Voxel::LimestonePebble,
            Voxel::LimestoneRubble,
            Voxel::LimestoneSpike,
        ),
        Voxel::Marble => (
            Voxel::CobbledMarble,
            Voxel::MarblePebble,
            Voxel::MarbleRubble,
            Voxel::MarbleSpike,
        ),
        _ => (
            Voxel::CobbledAndesite,
            Voxel::AndesitePebble,
            Voxel::AndesiteRubble,
            Voxel::AndesiteSpike,
        ),
    }
}

pub fn wood_family_for_biome(
    biome: crate::generation::BiomeType,
) -> (Voxel, Voxel, Voxel, Voxel, Voxel) {
    use crate::generation::BiomeType;
    match biome {
        BiomeType::Taiga | BiomeType::Tundra | BiomeType::Glacier | BiomeType::AlpinePeaks => (
            Voxel::PineLog,
            Voxel::PineWood,
            Voxel::PinePlanks,
            Voxel::PineBranch,
            Voxel::PineLeaves,
        ),
        BiomeType::Savanna | BiomeType::Badlands => (
            Voxel::AcaciaLog,
            Voxel::AcaciaWood,
            Voxel::AcaciaPlanks,
            Voxel::AcaciaBranch,
            Voxel::AcaciaLeaves,
        ),
        BiomeType::Desert | BiomeType::SandyBeach | BiomeType::GravelBeach => (
            Voxel::PalmLog,
            Voxel::PalmWood,
            Voxel::PalmPlanks,
            Voxel::PalmBranch,
            Voxel::PalmLeaves,
        ),
        BiomeType::Rainforest | BiomeType::BambooGrove => (
            Voxel::MahoganyLog,
            Voxel::MahoganyWood,
            Voxel::MahoganyPlanks,
            Voxel::MahoganyBranch,
            Voxel::MahoganyLeaves,
        ),
        BiomeType::MangroveSwamp => (
            Voxel::MangroveLog,
            Voxel::MangroveWood,
            Voxel::MangrovePlanks,
            Voxel::MangroveBranch,
            Voxel::MangroveLeaves,
        ),
        BiomeType::WillowMarsh | BiomeType::Mudflats => (
            Voxel::WillowLog,
            Voxel::WillowWood,
            Voxel::WillowPlanks,
            Voxel::WillowBranch,
            Voxel::WillowLeaves,
        ),
        BiomeType::AutumnForest => (
            Voxel::MapleLog,
            Voxel::MapleWood,
            Voxel::MaplePlanks,
            Voxel::MapleBranch,
            Voxel::MapleLeavesOrange,
        ),
        BiomeType::SakuraGrove => (
            Voxel::CherryLog,
            Voxel::CherryWood,
            Voxel::CherryPlanks,
            Voxel::CherryBranch,
            Voxel::CherryLeaves,
        ),
        BiomeType::MistyWoods => (
            Voxel::YewLog,
            Voxel::YewWood,
            Voxel::YewPlanks,
            Voxel::YewBranch,
            Voxel::YewLeaves,
        ),
        BiomeType::FlowerMeadow => (
            Voxel::BirchLog,
            Voxel::BirchWood,
            Voxel::BirchPlanks,
            Voxel::BirchBranch,
            Voxel::BirchLeaves,
        ),
        BiomeType::VolcanicWastes | BiomeType::GeothermalBasin => (
            Voxel::CharredLog,
            Voxel::CharredWood,
            Voxel::CharredPlanks,
            Voxel::CharredBranch,
            Voxel::MapleLeavesDead,
        ),
        _ => (
            Voxel::OakLog,
            Voxel::OakWood,
            Voxel::OakPlanks,
            Voxel::OakBranch,
            Voxel::OakLeaves,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_four_rotations_are_identity() {
        for o in 0..6u8 {
            assert_eq!(
                rotate_shape_orient_cw(Voxel::OakBranch, BlockShape::CrossBillboard, o, 4),
                o
            );
        }
        for shape in [
            BlockShape::Full,
            BlockShape::Slab,
            BlockShape::Stair,
            BlockShape::Column,
            BlockShape::Torch,
            BlockShape::CoralFan,
            BlockShape::WallDecal,
            BlockShape::CrossBillboard,
            BlockShape::Pebble,
            BlockShape::Rubble,
            BlockShape::StickPile,
            BlockShape::Book,
            BlockShape::CobwebArch,
            BlockShape::Chain,
            BlockShape::Lantern,
            BlockShape::Gravestone,
        ] {
            for o in 0..shape.orientation_count() {
                assert_eq!(
                    rotate_shape_orient_cw(Voxel::Andesite, shape, o, 4),
                    o,
                    "shape {shape:?} orient {o} did not return to itself after 4x90°"
                );
            }
        }
        assert_eq!(rotate_offset_cw(3, -5, 4), (3, -5));
        assert_eq!(rotate_offset_cw(1, 0, 1), (0, 1));
        assert_eq!(rotate_offset_cw(0, 1, 1), (-1, 0));
        // Branch 0 (+Z) rotates to 3 (-X)
        assert_eq!(
            rotate_shape_orient_cw(Voxel::OakBranch, BlockShape::CrossBillboard, 0, 1),
            3
        );
    }

    #[test]
    fn test_double_mirror_is_identity() {
        for o in 0..6u8 {
            let mx = mirror_shape_orient_x(Voxel::OakBranch, BlockShape::CrossBillboard, o);
            assert_eq!(
                mirror_shape_orient_x(Voxel::OakBranch, BlockShape::CrossBillboard, mx),
                o
            );
            let mz = mirror_shape_orient_z(Voxel::OakBranch, BlockShape::CrossBillboard, o);
            assert_eq!(
                mirror_shape_orient_z(Voxel::OakBranch, BlockShape::CrossBillboard, mz),
                o
            );
        }
        assert_eq!(
            mirror_shape_orient_x(Voxel::OakBranch, BlockShape::CrossBillboard, 2),
            3
        );
        assert_eq!(
            mirror_shape_orient_z(Voxel::OakBranch, BlockShape::CrossBillboard, 0),
            1
        );

        for shape in [
            BlockShape::Full,
            BlockShape::Slab,
            BlockShape::Stair,
            BlockShape::Column,
            BlockShape::Torch,
            BlockShape::CoralFan,
            BlockShape::WallDecal,
            BlockShape::CrossBillboard,
            BlockShape::Pebble,
            BlockShape::PebbleCluster,
            BlockShape::Rubble,
            BlockShape::StickPile,
            BlockShape::CocoaPod,
            BlockShape::Globe,
            BlockShape::CeramicPot,
            BlockShape::Bucket,
            BlockShape::Book,
            BlockShape::BookOpen,
            BlockShape::Explosive,
            BlockShape::CobwebArch,
            BlockShape::Chain,
            BlockShape::Lantern,
            BlockShape::Gravestone,
        ] {
            for o in 0..shape.orientation_count() {
                let mx = mirror_shape_orient_x(Voxel::Andesite, shape, o);
                assert_eq!(
                    mirror_shape_orient_x(Voxel::Andesite, shape, mx),
                    o,
                    "shape {shape:?} orient {o} failed double mirror X"
                );
                let mz = mirror_shape_orient_z(Voxel::Andesite, shape, o);
                assert_eq!(
                    mirror_shape_orient_z(Voxel::Andesite, shape, mz),
                    o,
                    "shape {shape:?} orient {o} failed double mirror Z"
                );
            }
        }
        assert_eq!(mirror_offset_x(3, -5), (-3, -5));
        assert_eq!(mirror_offset_z(3, -5), (3, 5));
    }
}
