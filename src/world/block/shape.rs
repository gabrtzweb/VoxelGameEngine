use bevy::prelude::*;

#[repr(u8)]
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Reflect, serde::Serialize, serde::Deserialize,
)]
pub enum BlockShape {
    #[default]
    Full = 0,
    Slab = 1,
    Stair = 2,
    Column = 3,
    Torch = 4,
    Basket = 5,
    Pebble = 6,
    PebbleCluster = 7,
    CrossBillboard = 8,
    Bamboo = 9,
    Cocoon = 10,
    FlatPad = 11,
    WallDecal = 12,
    Cactus = 13,
    Rubble = 14,
    Speleothem = 15,
    StickPile = 16,
    CocoaPod = 17,
    HangingFruit = 18,
    Campfire = 19,
    Carpet = 20,
    Nest = 21,
    FlowerPot = 22,
    Globe = 23,
    Candle = 24,
    Mushroom = 25,
    CoralFan = 26,
    CeramicPot = 27,
    Bucket = 28,
    RecessedBox = 29,
    Book = 30,
    Explosive = 31,
    CobwebArch = 32,
    BookOpen = 33,
    Chain = 34,
    Lantern = 35,
    Gravestone = 36,
    FlowerPotLarge = 37,
    Shelf = 38,
    Barnacles = 39,
    SeaUrchin = 40,
    SeaPickle = 41,
    FanWorm = 42,
    Spire = 43,
    PalmSkirt = 44,
    Poop = 45,
    JungleBrake = 46,
    ElephantEar = 47,
    Clover = 48,
    GiantClam = 49,
    Aloe = 50,
    FlowerStar = 51,
    FlowerSplayed = 52,
    FlowerRosette = 53,
    FlowerBasal = 54,
    FlowerEpiphyte = 55,
    BanyanRoot = 56,
    ConnectedSheet = 57,
    FlowerBed = 58,
    OreCluster = 59,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Reflect)]
pub enum NaturalRotationMode {
    #[default]
    None = 0,
    Isotropic = 1,
    SoilSide = 2,
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Reflect)]
pub enum PillarAxis {
    #[default]
    Y = 0,
    X = 1,
    Z = 2,
}

impl PillarAxis {
    #[inline]
    pub fn from_normal(normal: IVec3) -> Self {
        if normal.x != 0 {
            Self::X
        } else if normal.z != 0 {
            Self::Z
        } else {
            Self::Y
        }
    }
}

impl BlockShape {
    /// All 60 registered block shapes in the engine.
    pub const fn all() -> [BlockShape; 60] {
        [
            BlockShape::Full,
            BlockShape::Slab,
            BlockShape::Stair,
            BlockShape::Column,
            BlockShape::Torch,
            BlockShape::Basket,
            BlockShape::Pebble,
            BlockShape::PebbleCluster,
            BlockShape::CrossBillboard,
            BlockShape::Bamboo,
            BlockShape::Cocoon,
            BlockShape::FlatPad,
            BlockShape::WallDecal,
            BlockShape::Cactus,
            BlockShape::Rubble,
            BlockShape::Speleothem,
            BlockShape::StickPile,
            BlockShape::CocoaPod,
            BlockShape::HangingFruit,
            BlockShape::Campfire,
            BlockShape::Carpet,
            BlockShape::Nest,
            BlockShape::FlowerPot,
            BlockShape::Globe,
            BlockShape::Candle,
            BlockShape::Mushroom,
            BlockShape::CoralFan,
            BlockShape::CeramicPot,
            BlockShape::Bucket,
            BlockShape::RecessedBox,
            BlockShape::Book,
            BlockShape::Explosive,
            BlockShape::CobwebArch,
            BlockShape::BookOpen,
            BlockShape::Chain,
            BlockShape::Lantern,
            BlockShape::Gravestone,
            BlockShape::FlowerPotLarge,
            BlockShape::Shelf,
            BlockShape::Barnacles,
            BlockShape::SeaUrchin,
            BlockShape::SeaPickle,
            BlockShape::FanWorm,
            BlockShape::Spire,
            BlockShape::PalmSkirt,
            BlockShape::Poop,
            BlockShape::JungleBrake,
            BlockShape::ElephantEar,
            BlockShape::Clover,
            BlockShape::GiantClam,
            BlockShape::Aloe,
            BlockShape::FlowerStar,
            BlockShape::FlowerSplayed,
            BlockShape::FlowerRosette,
            BlockShape::FlowerBasal,
            BlockShape::FlowerEpiphyte,
            BlockShape::BanyanRoot,
            BlockShape::ConnectedSheet,
            BlockShape::FlowerBed,
            BlockShape::OreCluster,
        ]
    }

    /// The 4 geometric shapes selectable via the player radial wheel.
    pub const fn shapable() -> [BlockShape; 4] {
        [
            BlockShape::Full,
            BlockShape::Slab,
            BlockShape::Stair,
            BlockShape::Column,
        ]
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Full => "Full Block",
            Self::Slab => "Slab",
            Self::Stair => "Stairs",
            Self::Column => "Column",
            Self::Torch => "Torch",
            Self::Basket => "Basket",
            Self::Pebble => "Pebble",
            Self::PebbleCluster => "Pebble Cluster",
            Self::CrossBillboard => "Cross-Billboard",
            Self::Bamboo => "Bamboo",
            Self::Cocoon => "Cocoon",
            Self::FlatPad => "Flat Pad",
            Self::WallDecal => "Wall Decal",
            Self::Cactus => "Cactus",
            Self::Rubble => "Rubble",
            Self::Speleothem => "Speleothem",
            Self::StickPile => "Stick Pile",
            Self::CocoaPod => "Cocoa Pod",
            Self::HangingFruit => "Hanging Fruit",
            Self::Campfire => "Campfire",
            Self::Carpet => "Carpet",
            Self::Nest => "Nest",
            Self::FlowerPot => "Flower Pot",
            Self::FlowerPotLarge => "Large Flower Pot",
            Self::Globe => "Globe",
            Self::Candle => "Candle",
            Self::Mushroom => "Mushroom",
            Self::CoralFan => "Coral Fan",
            Self::CeramicPot => "Ceramic Pot",
            Self::Bucket => "Bucket",
            Self::RecessedBox => "Recessed Box",
            Self::Book => "Book",
            Self::Explosive => "Explosive",
            Self::CobwebArch => "Cobweb Arch",
            Self::BookOpen => "Open Book",
            Self::Chain => "Chain",
            Self::Lantern => "Lantern",
            Self::Gravestone => "Gravestone",
            Self::Shelf => "Shelf",
            Self::FlowerBed => "Flower Bed",
            Self::Barnacles => "Barnacles",
            Self::SeaUrchin => "Sea Urchin",
            Self::SeaPickle => "Sea Pickle",
            Self::FanWorm => "Fan Worm",
            Self::Spire => "Spire",
            Self::PalmSkirt => "Palm Skirt",
            Self::Poop => "Poop",
            Self::JungleBrake => "Jungle Brake",
            Self::ElephantEar => "Elephant Ear",
            Self::Clover => "Clover",
            Self::GiantClam => "Giant Clam",
            Self::Aloe => "Aloe",
            Self::FlowerStar => "Star Flower",
            Self::FlowerSplayed => "Splayed Flower",
            Self::FlowerRosette => "Rosette Flower",
            Self::FlowerBasal => "Basal Flower",
            Self::FlowerEpiphyte => "Epiphyte Flower",
            Self::BanyanRoot => "Banyan Root",
            Self::ConnectedSheet => "Connected Sheet",
            Self::OreCluster => "Ore Cluster",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            Self::Full => "FULL",
            Self::Slab => "SLAB",
            Self::Stair => "STAIR",
            Self::Column => "COLUMN",
            Self::Torch => "TORCH",
            Self::Basket => "BASKET",
            Self::Pebble => "PEBBLE",
            Self::PebbleCluster => "PEBBLE_CLUSTER",
            Self::CrossBillboard => "CROSS",
            Self::Bamboo => "BAMBOO",
            Self::Cocoon => "COCOON",
            Self::FlatPad => "FLAT",
            Self::WallDecal => "DECAL",
            Self::Cactus => "CACTUS",
            Self::Rubble => "RUBBLE",
            Self::Speleothem => "SPELEO",
            Self::StickPile => "STICK_PILE",
            Self::CocoaPod => "COCOA_POD",
            Self::HangingFruit => "HANGING_FRUIT",
            Self::Campfire => "CAMPFIRE",
            Self::Carpet => "CARPET",
            Self::Nest => "NEST",
            Self::FlowerPot => "FLOWER_POT",
            Self::FlowerPotLarge => "LARGE_POT",
            Self::Globe => "GLOBE",
            Self::Candle => "CANDLE",
            Self::Mushroom => "MUSHROOM",
            Self::CoralFan => "CORAL_FAN",
            Self::CeramicPot => "CERAMIC_POT",
            Self::Bucket => "BUCKET",
            Self::RecessedBox => "RECESSED_BOX",
            Self::Book => "BOOK",
            Self::Explosive => "EXPLOSIVE",
            Self::CobwebArch => "COBWEB_ARCH",
            Self::BookOpen => "BOOK_OPEN",
            Self::Chain => "CHAIN",
            Self::Lantern => "LANTERN",
            Self::Gravestone => "GRAVE",
            Self::Shelf => "SHELF",
            Self::Barnacles => "BARNACLES",
            Self::SeaUrchin => "SEA_URCHIN",
            Self::SeaPickle => "SEA_PICKLE",
            Self::FanWorm => "FAN_WORM",
            Self::Spire => "SPIRE",
            Self::PalmSkirt => "PALM_SKIRT",
            Self::Poop => "POOP",
            Self::JungleBrake => "JUNGLE_BRAKE",
            Self::ElephantEar => "ELEPHANT_EAR",
            Self::Clover => "CLOVER",
            Self::GiantClam => "GIANT_CLAM",
            Self::Aloe => "ALOE",
            Self::FlowerStar => "FLOWER_STAR",
            Self::FlowerSplayed => "FLOWER_SPLAYED",
            Self::FlowerRosette => "FLOWER_ROSETTE",
            Self::FlowerBasal => "FLOWER_BASAL",
            Self::FlowerEpiphyte => "FLOWER_EPIPHYTE",
            Self::BanyanRoot => "BANYAN_ROOT",
            Self::ConnectedSheet => "SHEET",
            Self::FlowerBed => "FLOWER_BED",
            Self::OreCluster => "ORE_CLUSTER",
        }
    }

    pub const fn orientation_count(self) -> u8 {
        match self {
            Self::Full | Self::Chain => 3,
            Self::Basket
            | Self::Bamboo
            | Self::Cocoon
            | Self::FlatPad
            | Self::Cactus
            | Self::Speleothem
            | Self::HangingFruit
            | Self::Campfire
            | Self::Carpet
            | Self::Nest
            | Self::Mushroom
            | Self::RecessedBox
            | Self::Spire
            | Self::JungleBrake
            | Self::FlowerStar
            | Self::FlowerSplayed
            | Self::FlowerRosette
            | Self::FlowerBasal
            | Self::BanyanRoot => 1,
            Self::Slab | Self::WallDecal | Self::CrossBillboard => 6,
            Self::OreCluster => 24,
            Self::Stair => 8,
            Self::Column => 7,
            Self::Torch | Self::CoralFan => 5,
            Self::Shelf => 8,
            Self::Barnacles | Self::SeaUrchin => 96,
            Self::SeaPickle | Self::Candle => 16,
            Self::ConnectedSheet => 128,
            Self::FlowerBed => 128,
            Self::Pebble
            | Self::PebbleCluster
            | Self::Rubble
            | Self::StickPile
            | Self::CocoaPod
            | Self::Globe
            | Self::CeramicPot
            | Self::Bucket
            | Self::Book
            | Self::BookOpen
            | Self::Explosive
            | Self::Gravestone
            | Self::FanWorm
            | Self::PalmSkirt
            | Self::Poop
            | Self::ElephantEar
            | Self::Aloe
            | Self::FlowerEpiphyte => 4,
            Self::Clover => 32,
            Self::GiantClam => 16,
            Self::FlowerPot => 14,
            Self::FlowerPotLarge => 12,
            Self::CobwebArch | Self::Lantern => 2,
        }
    }

    pub fn orientation_name(self, orientation: u8) -> &'static str {
        match self {
            Self::Full | Self::Chain => match orientation % 3 {
                0 => "Vertical (Y)",
                1 => "Horizontal (X)",
                2 => "Horizontal (Z)",
                _ => "Standard",
            },
            Self::Lantern => match orientation % 2 {
                0 => "Standing",
                _ => "Hanging",
            },
            Self::Basket
            | Self::Bamboo
            | Self::Cocoon
            | Self::FlatPad
            | Self::Cactus
            | Self::Speleothem
            | Self::HangingFruit
            | Self::Campfire => "Standard",
            Self::WallDecal | Self::CrossBillboard => match orientation % 6 {
                0 => "Floor (Standing)",
                1 => "Ceiling (Hanging)",
                2 => "North Wall (-Z)",
                3 => "South Wall (+Z)",
                4 => "West Wall (-X)",
                _ => "East Wall (+X)",
            },
            Self::OreCluster => match (orientation & 7) % 6 {
                0 => "Floor (Standing)",
                1 => "Ceiling (Hanging)",
                2 => "North Wall (-Z)",
                3 => "South Wall (+Z)",
                4 => "West Wall (-X)",
                _ => "East Wall (+X)",
            },
            Self::Slab => match orientation % 6 {
                0 => "Bottom (Floor)",
                1 => "Top (Ceiling)",
                2 => "North Wall (-Z)",
                3 => "South Wall (+Z)",
                4 => "West Wall (-X)",
                5 => "East Wall (+X)",
                _ => "Unknown",
            },
            Self::Stair => match orientation % 8 {
                0 => "Upright (+X)",
                1 => "Upright (-X)",
                2 => "Upright (+Z)",
                3 => "Upright (-Z)",
                4 => "Inverted (+X)",
                5 => "Inverted (-X)",
                6 => "Inverted (+Z)",
                7 => "Inverted (-Z)",
                _ => "Unknown",
            },
            Self::Column => match orientation % 7 {
                0 => "Centered Vertical",
                1 => "Corner (Min X, Min Z)",
                2 => "Corner (Max X, Min Z)",
                3 => "Corner (Min X, Max Z)",
                4 => "Corner (Max X, Max Z)",
                5 => "Centered Horizontal (East-West)",
                6 => "Centered Horizontal (North-South)",
                _ => "Unknown",
            },
            Self::Torch | Self::CoralFan => match orientation % 5 {
                0 => "Floor (Standing)",
                1 => "Wall North (-Z)",
                2 => "Wall South (+Z)",
                3 => "Wall West (-X)",
                4 => "Wall East (+X)",
                _ => "Unknown",
            },
            Self::Pebble
            | Self::PebbleCluster
            | Self::Rubble
            | Self::StickPile
            | Self::CocoaPod
            | Self::Globe
            | Self::CeramicPot
            | Self::Bucket
            | Self::Book
            | Self::BookOpen
            | Self::Explosive
            | Self::CobwebArch
            | Self::Gravestone
            | Self::Shelf
            | Self::FanWorm
            | Self::PalmSkirt
            | Self::Poop
            | Self::ElephantEar
            | Self::Aloe
            | Self::FlowerEpiphyte => match orientation % 4 {
                0 => "North (0°)",
                1 => "East (90°)",
                2 => "South (180°)",
                3 => "West (270°)",
                _ => "Unknown",
            },
            Self::Barnacles | Self::SeaUrchin => match orientation & 7 {
                0 => "Floor (Standing)",
                1 => "Ceiling (Hanging)",
                2 => "North Wall (-Z)",
                3 => "South Wall (+Z)",
                4 => "West Wall (-X)",
                _ => "East Wall (+X)",
            },
            Self::SeaPickle | Self::Candle => match ((orientation >> 2) & 3) + 1 {
                1 => "1x",
                2 => "2x",
                3 => "3x",
                _ => "4x",
            },
            Self::Clover => match ((orientation >> 2) & 3) + 1 {
                1 => "1x",
                2 => "2x",
                3 => "3x",
                _ => "4x",
            },
            Self::GiantClam => {
                if (orientation & 0x04) != 0 {
                    if (orientation & 0x08) != 0 {
                        "Open (Pearl)"
                    } else {
                        "Open"
                    }
                } else {
                    "Closed"
                }
            }
            Self::FlowerPot | Self::FlowerPotLarge => {
                if orientation == 0 {
                    "Empty"
                } else {
                    "Potted"
                }
            }
            Self::Carpet
            | Self::Nest
            | Self::Mushroom
            | Self::RecessedBox
            | Self::Spire
            | Self::JungleBrake
            | Self::FlowerStar
            | Self::FlowerSplayed
            | Self::FlowerRosette
            | Self::FlowerBasal => "Floor",
            Self::BanyanRoot => "Hanging",
            Self::ConnectedSheet => {
                if (orientation & 0x40) != 0 {
                    "Multi-Face (Active)"
                } else {
                    "Multi-Face"
                }
            }
            Self::FlowerBed => {
                if (orientation & 0x80) != 0 {
                    "Wall"
                } else {
                    "Floor"
                }
            }
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Full => Self::Slab,
            Self::Slab => Self::Stair,
            Self::Stair => Self::Column,
            Self::Column => Self::Full,
            Self::CrossBillboard => Self::Full,
            other => other,
        }
    }

    /// Deterministic XZ offset shared by the entire vertical bamboo column.
    pub fn bamboo_column_offset(x: i32, z: i32) -> (f32, f32) {
        let mut bh = (x as u32).wrapping_mul(0x9E37_79B1);
        bh ^= (z as u32).wrapping_mul(0x85EB_CA6B);
        bh ^= bh >> 15;
        let offset_x = ((((bh & 0xFF) as f32) / 255.0) * 2.0 - 1.0) * (3.0 / 16.0);
        let offset_z = (((((bh >> 8) & 0xFF) as f32) / 255.0) * 2.0 - 1.0) * (3.0 / 16.0);
        (offset_x, offset_z)
    }

    pub fn local_boxes(self, orientation: u8) -> ([Vec3; 2], Option<[Vec3; 2]>) {
        match self {
            Self::Full | Self::Basket => ([Vec3::ZERO, Vec3::ONE], None),
            Self::CrossBillboard => {
                let bbox = match orientation % 6 {
                    0 => [Vec3::new(0.125, 0.0, 0.125), Vec3::new(0.875, 0.8, 0.875)],
                    1 => [Vec3::new(0.125, 0.2, 0.125), Vec3::new(0.875, 1.0, 0.875)],
                    2 => [Vec3::new(0.125, 0.125, 0.0), Vec3::new(0.875, 0.875, 0.8)],
                    3 => [Vec3::new(0.125, 0.125, 0.2), Vec3::new(0.875, 0.875, 1.0)],
                    4 => [Vec3::new(0.0, 0.125, 0.125), Vec3::new(0.8, 0.875, 0.875)],
                    _ => [Vec3::new(0.2, 0.125, 0.125), Vec3::new(1.0, 0.875, 0.875)],
                };
                (bbox, None)
            }
            Self::Slab => {
                let bbox = match orientation % 6 {
                    0 => [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.5, 1.0)],
                    1 => [Vec3::new(0.0, 0.5, 0.0), Vec3::new(1.0, 1.0, 1.0)],
                    2 => [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 0.5)],
                    3 => [Vec3::new(0.0, 0.0, 0.5), Vec3::new(1.0, 1.0, 1.0)],
                    4 => [Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.5, 1.0, 1.0)],
                    _ => [Vec3::new(0.5, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)],
                };
                (bbox, None)
            }
            Self::Column => {
                let bbox = match orientation % 7 {
                    0 => [Vec3::new(0.25, 0.0, 0.25), Vec3::new(0.75, 1.0, 0.75)],
                    1 => [Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.5, 1.0, 0.5)],
                    2 => [Vec3::new(0.5, 0.0, 0.0), Vec3::new(1.0, 1.0, 0.5)],
                    3 => [Vec3::new(0.0, 0.0, 0.5), Vec3::new(0.5, 1.0, 1.0)],
                    4 => [Vec3::new(0.5, 0.0, 0.5), Vec3::new(1.0, 1.0, 1.0)],
                    5 => [Vec3::new(0.0, 0.25, 0.25), Vec3::new(1.0, 0.75, 0.75)],
                    _ => [Vec3::new(0.25, 0.25, 0.0), Vec3::new(0.75, 0.75, 1.0)],
                };
                (bbox, None)
            }
            Self::Stair => {
                let is_inverted = orientation >= 4;
                let step_dir = orientation % 4;

                let base = if !is_inverted {
                    [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.5, 1.0)]
                } else {
                    [Vec3::new(0.0, 0.5, 0.0), Vec3::new(1.0, 1.0, 1.0)]
                };

                let step = match (is_inverted, step_dir) {
                    (false, 0) => [Vec3::new(0.5, 0.5, 0.0), Vec3::new(1.0, 1.0, 1.0)],
                    (false, 1) => [Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.5, 1.0, 1.0)],
                    (false, 2) => [Vec3::new(0.0, 0.5, 0.5), Vec3::new(1.0, 1.0, 1.0)],
                    (false, 3) => [Vec3::new(0.0, 0.5, 0.0), Vec3::new(1.0, 1.0, 0.5)],

                    (true, 0) => [Vec3::new(0.5, 0.0, 0.0), Vec3::new(1.0, 0.5, 1.0)],
                    (true, 1) => [Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.5, 0.5, 1.0)],
                    (true, 2) => [Vec3::new(0.0, 0.0, 0.5), Vec3::new(1.0, 0.5, 1.0)],
                    (true, 3) => [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.5, 0.5)],
                    _ => unreachable!(),
                };

                (base, Some(step))
            }
            Self::Torch => {
                let bbox = match orientation % 5 {
                    0 => [Vec3::new(0.40, 0.0, 0.40), Vec3::new(0.60, 0.65, 0.60)],
                    1 => [Vec3::new(0.40, 0.12, 0.0), Vec3::new(0.60, 0.78, 0.45)],
                    2 => [Vec3::new(0.40, 0.12, 0.55), Vec3::new(0.60, 0.78, 1.0)],
                    3 => [Vec3::new(0.0, 0.12, 0.40), Vec3::new(0.45, 0.78, 0.60)],
                    _ => [Vec3::new(0.55, 0.12, 0.40), Vec3::new(1.0, 0.78, 0.60)],
                };
                (bbox, None)
            }
            Self::Pebble => {
                let count_idx = (orientation >> 2) & 0x03;
                let b = if count_idx == 0 {
                    rotate_aabb_y(
                        Vec3::new(7.0 / 16.0, 0.0, 5.0 / 16.0),
                        Vec3::new(11.0 / 16.0, 2.0 / 16.0, 10.0 / 16.0),
                        orientation & 0x03,
                    )
                } else {
                    [
                        Vec3::new(2.0 / 16.0, 0.0, 2.0 / 16.0),
                        Vec3::new(14.0 / 16.0, 2.5 / 16.0, 14.0 / 16.0),
                    ]
                };
                (b, None)
            }
            Self::PebbleCluster => {
                let b1 = rotate_aabb_y(
                    Vec3::new(7.0 / 16.0, 0.0, 8.0 / 16.0),
                    Vec3::new(12.0 / 16.0, 2.0 / 16.0, 13.0 / 16.0),
                    orientation,
                );
                let b2 = rotate_aabb_y(
                    Vec3::new(4.0 / 16.0, 0.0, 3.0 / 16.0),
                    Vec3::new(12.0 / 16.0, 1.0 / 16.0, 10.0 / 16.0),
                    orientation,
                );
                (b1, Some(b2))
            }
            Self::Bamboo => {
                let min = Vec3::new(6.5 / 16.0, 0.0, 6.5 / 16.0);
                let max = Vec3::new(9.5 / 16.0, 1.0, 9.5 / 16.0);
                ([min, max], None)
            }
            Self::Cocoon => {
                let min = Vec3::new(2.0 / 16.0, 0.0, 2.0 / 16.0);
                let max = Vec3::new(14.0 / 16.0, 14.0 / 16.0, 14.0 / 16.0);
                ([min, max], None)
            }
            Self::FlatPad => (
                [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0 / 16.0, 1.0)],
                None,
            ),
            Self::Rubble => {
                let b = rotate_aabb_y(
                    Vec3::new(1.0 / 16.0, 0.0, 1.0 / 16.0),
                    Vec3::new(15.0 / 16.0, 6.0 / 16.0, 15.0 / 16.0),
                    orientation,
                );
                (b, None)
            }
            Self::StickPile => {
                let b = rotate_aabb_y(
                    Vec3::new(2.0 / 16.0, 0.0, 2.0 / 16.0),
                    Vec3::new(14.0 / 16.0, 5.0 / 16.0, 14.0 / 16.0),
                    orientation,
                );
                (b, None)
            }
            Self::CocoaPod => {
                let b = rotate_aabb_y(
                    Vec3::new(4.0 / 16.0, 3.0 / 16.0, 1.0 / 16.0),
                    Vec3::new(12.0 / 16.0, 13.0 / 16.0, 9.0 / 16.0),
                    orientation,
                );
                (b, None)
            }
            Self::HangingFruit => (
                [
                    Vec3::new(5.0 / 16.0, 5.0 / 16.0, 5.0 / 16.0),
                    Vec3::new(11.0 / 16.0, 1.0, 11.0 / 16.0),
                ],
                None,
            ),
            Self::Campfire => (
                [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 7.0 / 16.0, 1.0)],
                None,
            ),
            Self::Carpet => (
                [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0 / 16.0, 1.0)],
                None,
            ),
            Self::Nest => ([Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.25, 1.0)], None),
            Self::FlowerPot => {
                let bbox = if orientation > 0 {
                    [
                        Vec3::new(4.5 / 16.0, 0.0, 4.5 / 16.0),
                        Vec3::new(11.5 / 16.0, 13.5 / 16.0, 11.5 / 16.0),
                    ]
                } else {
                    [
                        Vec3::new(5.0 / 16.0, 0.0, 5.0 / 16.0),
                        Vec3::new(11.0 / 16.0, 6.0 / 16.0, 11.0 / 16.0),
                    ]
                };
                (bbox, None)
            }
            Self::FlowerPotLarge => {
                let bbox = if orientation > 0 {
                    [
                        Vec3::new(1.0 / 16.0, 0.0, 1.0 / 16.0),
                        Vec3::new(15.0 / 16.0, 1.0, 15.0 / 16.0),
                    ]
                } else {
                    [
                        Vec3::new(1.0 / 16.0, 0.0, 1.0 / 16.0),
                        Vec3::new(15.0 / 16.0, 6.0 / 16.0, 15.0 / 16.0),
                    ]
                };
                (bbox, None)
            }
            Self::Globe => (
                [
                    Vec3::new(3.0 / 16.0, 0.0, 3.0 / 16.0),
                    Vec3::new(13.0 / 16.0, 14.0 / 16.0, 13.0 / 16.0),
                ],
                None,
            ),
            Self::Candle => {
                let count = ((orientation >> 2) & 3) + 1;
                let bbox = if count == 1 {
                    [
                        Vec3::new(7.0 / 16.0, 0.0, 7.0 / 16.0),
                        Vec3::new(9.0 / 16.0, 7.0 / 16.0, 9.0 / 16.0),
                    ]
                } else {
                    [
                        Vec3::new(5.0 / 16.0, 0.0, 5.0 / 16.0),
                        Vec3::new(11.0 / 16.0, 7.0 / 16.0, 11.0 / 16.0),
                    ]
                };
                (bbox, None)
            }
            Self::Shelf => {
                let stage = (orientation >> 2) & 1;
                let (min, max) = if stage == 0 {
                    (
                        Vec3::new(1.0 / 16.0, 6.0 / 16.0, 0.0),
                        Vec3::new(15.0 / 16.0, 11.0 / 16.0, 8.0 / 16.0),
                    )
                } else {
                    (
                        Vec3::new(0.0, 5.0 / 16.0, 0.0),
                        Vec3::new(1.0, 14.0 / 16.0, 11.0 / 16.0),
                    )
                };
                (rotate_aabb_y(min, max, orientation & 3), None)
            }
            Self::Barnacles => {
                let t = 1.0 / 16.0;
                let bbox = match orientation & 7 {
                    0 => [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, t, 1.0)],
                    1 => [Vec3::new(0.0, 1.0 - t, 0.0), Vec3::new(1.0, 1.0, 1.0)],
                    2 => [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, t)],
                    3 => [Vec3::new(0.0, 0.0, 1.0 - t), Vec3::new(1.0, 1.0, 1.0)],
                    4 => [Vec3::new(0.0, 0.0, 0.0), Vec3::new(t, 1.0, 1.0)],
                    _ => [Vec3::new(1.0 - t, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)],
                };
                (bbox, None)
            }
            Self::SeaUrchin => {
                let t = 6.0 / 16.0;
                let bbox = match orientation & 7 {
                    0 => [Vec3::new(0.1, 0.0, 0.1), Vec3::new(0.9, t, 0.9)],
                    1 => [Vec3::new(0.1, 1.0 - t, 0.1), Vec3::new(0.9, 1.0, 0.9)],
                    2 => [Vec3::new(0.1, 0.1, 0.0), Vec3::new(0.9, 0.9, t)],
                    3 => [Vec3::new(0.1, 0.1, 1.0 - t), Vec3::new(0.9, 0.9, 1.0)],
                    4 => [Vec3::new(0.0, 0.1, 0.1), Vec3::new(t, 0.9, 0.9)],
                    _ => [Vec3::new(1.0 - t, 0.1, 0.1), Vec3::new(1.0, 0.9, 0.9)],
                };
                (bbox, None)
            }
            Self::SeaPickle => {
                let count = ((orientation >> 2) & 3) + 1;
                let bbox = if count == 1 {
                    [
                        Vec3::new(6.0 / 16.0, 0.0, 6.0 / 16.0),
                        Vec3::new(10.0 / 16.0, 6.0 / 16.0, 10.0 / 16.0),
                    ]
                } else {
                    [
                        Vec3::new(2.0 / 16.0, 0.0, 2.0 / 16.0),
                        Vec3::new(14.0 / 16.0, 7.0 / 16.0, 14.0 / 16.0),
                    ]
                };
                (bbox, None)
            }
            Self::FanWorm => (
                [
                    Vec3::new(4.0 / 16.0, 0.0, 4.0 / 16.0),
                    Vec3::new(12.0 / 16.0, 14.0 / 16.0, 12.0 / 16.0),
                ],
                None,
            ),
            Self::Spire => (
                [
                    Vec3::new(4.0 / 16.0, 0.0, 4.0 / 16.0),
                    Vec3::new(12.0 / 16.0, 1.0, 12.0 / 16.0),
                ],
                None,
            ),
            Self::PalmSkirt => {
                let t = 3.0 / 16.0;
                let bbox = match orientation % 4 {
                    0 => [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, t)],
                    1 => [Vec3::new(1.0 - t, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)],
                    2 => [Vec3::new(0.0, 0.0, 1.0 - t), Vec3::new(1.0, 1.0, 1.0)],
                    _ => [Vec3::new(0.0, 0.0, 0.0), Vec3::new(t, 1.0, 1.0)],
                };
                (bbox, None)
            }
            Self::Poop => (
                rotate_aabb_y(
                    Vec3::new(3.5 / 16.0, 0.0, 3.5 / 16.0),
                    Vec3::new(13.5 / 16.0, 8.2 / 16.0, 12.5 / 16.0),
                    orientation,
                ),
                None,
            ),
            Self::JungleBrake | Self::ElephantEar => (
                [
                    Vec3::new(2.0 / 16.0, 0.0, 2.0 / 16.0),
                    Vec3::new(14.0 / 16.0, 1.0, 14.0 / 16.0),
                ],
                None,
            ),
            Self::Aloe => ([Vec3::new(0.1, 0.0, 0.1), Vec3::new(0.9, 0.85, 0.9)], None),
            Self::FlowerStar => (
                [Vec3::new(0.18, 0.0, 0.18), Vec3::new(0.82, 0.85, 0.82)],
                None,
            ),
            Self::FlowerSplayed => (
                [Vec3::new(0.15, 0.0, 0.15), Vec3::new(0.85, 0.72, 0.85)],
                None,
            ),
            Self::FlowerRosette => (
                [Vec3::new(0.18, 0.0, 0.18), Vec3::new(0.82, 0.45, 0.82)],
                None,
            ),
            Self::FlowerBasal => (
                [Vec3::new(0.15, 0.0, 0.15), Vec3::new(0.85, 0.85, 0.85)],
                None,
            ),
            Self::FlowerEpiphyte => ([Vec3::new(0.1, 0.0, 0.1), Vec3::new(0.9, 0.9, 0.9)], None),
            Self::BanyanRoot => (
                [Vec3::new(0.18, 0.0, 0.18), Vec3::new(0.82, 1.0, 0.82)],
                None,
            ),
            Self::Clover => (
                [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 3.0 / 16.0, 1.0)],
                None,
            ),
            Self::GiantClam => {
                let top_y = if (orientation & 0x04) != 0 {
                    9.0 / 16.0
                } else {
                    5.0 / 16.0
                };
                (
                    rotate_aabb_y(
                        Vec3::new(1.0 / 16.0, 0.0, 2.0 / 16.0),
                        Vec3::new(15.0 / 16.0, top_y, 14.0 / 16.0),
                        orientation,
                    ),
                    None,
                )
            }
            Self::Mushroom => (
                [
                    Vec3::new(2.0 / 16.0, 0.0, 2.0 / 16.0),
                    Vec3::new(14.0 / 16.0, 8.0 / 16.0, 14.0 / 16.0),
                ],
                None,
            ),
            Self::CoralFan => {
                let bbox = match orientation % 5 {
                    0 => [Vec3::new(0.1, 0.0, 0.1), Vec3::new(0.9, 0.35, 0.9)],
                    1 => [Vec3::new(0.1, 0.25, 0.0), Vec3::new(0.9, 0.75, 0.6)],
                    2 => [Vec3::new(0.1, 0.25, 0.4), Vec3::new(0.9, 0.75, 1.0)],
                    3 => [Vec3::new(0.0, 0.25, 0.1), Vec3::new(0.6, 0.75, 0.9)],
                    _ => [Vec3::new(0.4, 0.25, 0.1), Vec3::new(1.0, 0.75, 0.9)],
                };
                (bbox, None)
            }
            Self::CeramicPot => (
                [
                    Vec3::new(1.0 / 16.0, 0.0, 1.0 / 16.0),
                    Vec3::new(15.0 / 16.0, 1.0, 15.0 / 16.0),
                ],
                None,
            ),
            Self::Bucket => (
                [
                    Vec3::new(4.0 / 16.0, 0.0, 4.0 / 16.0),
                    Vec3::new(12.0 / 16.0, 8.0 / 16.0, 12.0 / 16.0),
                ],
                None,
            ),
            Self::RecessedBox => ([Vec3::ZERO, Vec3::ONE], None),
            Self::Book => (
                rotate_aabb_y(
                    Vec3::new(4.0 / 16.0, 0.0, 3.0 / 16.0),
                    Vec3::new(12.0 / 16.0, 3.0 / 16.0, 13.0 / 16.0),
                    orientation,
                ),
                None,
            ),
            Self::BookOpen => (
                rotate_aabb_y(
                    Vec3::new(0.0, 0.0, 3.0 / 16.0),
                    Vec3::new(1.0, 2.0 / 16.0, 14.0 / 16.0),
                    orientation,
                ),
                None,
            ),
            Self::Explosive => (
                [
                    Vec3::new(5.0 / 16.0, 0.0, 5.0 / 16.0),
                    Vec3::new(11.0 / 16.0, 14.0 / 16.0, 11.0 / 16.0),
                ],
                None,
            ),
            Self::CobwebArch => (
                rotate_aabb_y(
                    Vec3::new(0.0, 0.25, 0.35),
                    Vec3::new(1.0, 1.0, 0.65),
                    orientation,
                ),
                None,
            ),
            Self::Chain => {
                let bbox = match orientation % 3 {
                    0 => [
                        Vec3::new(6.5 / 16.0, 0.0, 6.5 / 16.0),
                        Vec3::new(9.5 / 16.0, 1.0, 9.5 / 16.0),
                    ],
                    1 => [
                        Vec3::new(0.0, 6.5 / 16.0, 6.5 / 16.0),
                        Vec3::new(1.0, 9.5 / 16.0, 9.5 / 16.0),
                    ],
                    _ => [
                        Vec3::new(6.5 / 16.0, 6.5 / 16.0, 0.0),
                        Vec3::new(9.5 / 16.0, 9.5 / 16.0, 1.0),
                    ],
                };
                (bbox, None)
            }
            Self::Lantern => {
                let bbox = if orientation.is_multiple_of(2) {
                    [
                        Vec3::new(4.5 / 16.0, 0.0, 4.5 / 16.0),
                        Vec3::new(11.5 / 16.0, 10.0 / 16.0, 11.5 / 16.0),
                    ]
                } else {
                    [
                        Vec3::new(4.5 / 16.0, 1.0 / 16.0, 4.5 / 16.0),
                        Vec3::new(11.5 / 16.0, 11.0 / 16.0, 11.5 / 16.0),
                    ]
                };
                (bbox, None)
            }
            Self::Gravestone => (
                rotate_aabb_y(
                    Vec3::new(1.0 / 16.0, 0.0, 4.0 / 16.0),
                    Vec3::new(15.0 / 16.0, 1.0, 12.0 / 16.0),
                    orientation,
                ),
                None,
            ),
            Self::Speleothem => (
                [
                    Vec3::new(5.0 / 16.0, 0.0, 5.0 / 16.0),
                    Vec3::new(11.0 / 16.0, 1.0, 11.0 / 16.0),
                ],
                None,
            ),
            Self::Cactus => (
                [
                    Vec3::new(1.0 / 16.0, 0.0, 1.0 / 16.0),
                    Vec3::new(15.0 / 16.0, 1.0, 15.0 / 16.0),
                ],
                None,
            ),
            Self::WallDecal => {
                let t = 1.0 / 16.0;
                let bbox = match orientation % 6 {
                    0 => [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, t, 1.0)],
                    1 => [Vec3::new(0.0, 1.0 - t, 0.0), Vec3::new(1.0, 1.0, 1.0)],
                    2 => [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, t)],
                    3 => [Vec3::new(0.0, 0.0, 1.0 - t), Vec3::new(1.0, 1.0, 1.0)],
                    4 => [Vec3::new(0.0, 0.0, 0.0), Vec3::new(t, 1.0, 1.0)],
                    _ => [Vec3::new(1.0 - t, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)],
                };
                (bbox, None)
            }
            Self::ConnectedSheet => {
                let mask = orientation & 0x3F;
                let t = 1.5 / 16.0;
                // Bit order: 0x01=N(-Z), 0x02=E(+X), 0x04=S(+Z), 0x08=W(-X), 0x10=Up(+Y), 0x20=Down(-Y)
                let bbox = if mask == 0 || mask == 0x20 {
                    [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, t, 1.0)]
                } else if mask == 0x10 {
                    [Vec3::new(0.0, 1.0 - t, 0.0), Vec3::new(1.0, 1.0, 1.0)]
                } else if mask == 0x01 {
                    [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, t)]
                } else if mask == 0x04 {
                    [Vec3::new(0.0, 0.0, 1.0 - t), Vec3::new(1.0, 1.0, 1.0)]
                } else if mask == 0x08 {
                    [Vec3::new(0.0, 0.0, 0.0), Vec3::new(t, 1.0, 1.0)]
                } else if mask == 0x02 {
                    [Vec3::new(1.0 - t, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)]
                } else {
                    let mut mn = Vec3::ONE;
                    let mut mx = Vec3::ZERO;
                    if (mask & 0x01) != 0 {
                        mn = mn.min(Vec3::ZERO);
                        mx = mx.max(Vec3::new(1.0, 1.0, t));
                    }
                    if (mask & 0x02) != 0 {
                        mn = mn.min(Vec3::new(1.0 - t, 0.0, 0.0));
                        mx = mx.max(Vec3::ONE);
                    }
                    if (mask & 0x04) != 0 {
                        mn = mn.min(Vec3::new(0.0, 0.0, 1.0 - t));
                        mx = mx.max(Vec3::ONE);
                    }
                    if (mask & 0x08) != 0 {
                        mn = mn.min(Vec3::ZERO);
                        mx = mx.max(Vec3::new(t, 1.0, 1.0));
                    }
                    if (mask & 0x10) != 0 {
                        mn = mn.min(Vec3::new(0.0, 1.0 - t, 0.0));
                        mx = mx.max(Vec3::ONE);
                    }
                    if (mask & 0x20) != 0 {
                        mn = mn.min(Vec3::ZERO);
                        mx = mx.max(Vec3::new(1.0, t, 1.0));
                    }
                    [mn, mx]
                };
                (bbox, None)
            }
            Self::FlowerBed => {
                let bbox = if (orientation & 0x80) != 0 {
                    let t = 2.0 / 16.0;
                    match orientation & 7 {
                        2 => [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, t)],
                        3 => [Vec3::new(0.0, 0.0, 1.0 - t), Vec3::new(1.0, 1.0, 1.0)],
                        4 => [Vec3::new(0.0, 0.0, 0.0), Vec3::new(t, 1.0, 1.0)],
                        _ => [Vec3::new(1.0 - t, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0)],
                    }
                } else {
                    [Vec3::ZERO, Vec3::new(1.0, 3.5 / 16.0, 1.0)]
                };
                (bbox, None)
            }
            Self::OreCluster => {
                let face = (orientation & 7) % 6;
                let cat = (orientation >> 3) & 3;
                let (inset, reach) = match cat {
                    1 => (2.0 / 16.0, 5.0 / 16.0),   // Chemical slabs (walkable)
                    2 => (2.5 / 16.0, 7.8 / 16.0),   // Gem cluster (walkable)
                    _ => (2.0 / 16.0, 8.0 / 16.0),   // Metal outcrop (walkable)
                };
                let bbox = match face {
                    0 => [
                        Vec3::new(inset, 0.0, inset),
                        Vec3::new(1.0 - inset, reach, 1.0 - inset),
                    ],
                    1 => [
                        Vec3::new(inset, 1.0 - reach, inset),
                        Vec3::new(1.0 - inset, 1.0, 1.0 - inset),
                    ],
                    2 => [
                        Vec3::new(inset, inset, 0.0),
                        Vec3::new(1.0 - inset, 1.0 - inset, reach),
                    ],
                    3 => [
                        Vec3::new(inset, inset, 1.0 - reach),
                        Vec3::new(1.0 - inset, 1.0 - inset, 1.0),
                    ],
                    4 => [
                        Vec3::new(0.0, inset, inset),
                        Vec3::new(reach, 1.0 - inset, 1.0 - inset),
                    ],
                    _ => [
                        Vec3::new(1.0 - reach, inset, inset),
                        Vec3::new(1.0, 1.0 - inset, 1.0 - inset),
                    ],
                };
                (bbox, None)
            }
        }
    }
}

fn rotate_aabb_y(min: Vec3, max: Vec3, orientation: u8) -> [Vec3; 2] {
    match orientation % 4 {
        0 => [min, max],
        1 => [
            Vec3::new(1.0 - max.z, min.y, min.x),
            Vec3::new(1.0 - min.z, max.y, max.x),
        ],
        2 => [
            Vec3::new(1.0 - max.x, min.y, 1.0 - max.z),
            Vec3::new(1.0 - min.x, max.y, 1.0 - min.z),
        ],
        _ => [
            Vec3::new(min.z, min.y, 1.0 - max.x),
            Vec3::new(max.z, max.y, 1.0 - min.x),
        ],
    }
}
