use super::data::VOXEL_DATA;
use super::shape::{BlockShape, NaturalRotationMode};
use super::voxel::Voxel;
use bevy::prelude::*;

impl Voxel {
    #[inline(always)]
    pub fn id(self) -> &'static str {
        VOXEL_DATA[self as usize].0
    }

    #[inline(always)]
    pub fn label(self) -> &'static str {
        VOXEL_DATA[self as usize].1
    }

    pub fn from_id(id: &str) -> Option<Self> {
        VOXEL_DATA
            .iter()
            .position(|&(i, _, _)| i == id)
            .and_then(|idx| Self::from_u16(idx as u16))
    }

    #[inline(always)]
    pub fn texture_name(self) -> Option<&'static str> {
        let t = VOXEL_DATA[self as usize].2;
        if t.is_empty() { None } else { Some(t) }
    }

    #[inline(always)]
    pub fn backup_texture_name(self) -> &'static str {
        if self.is_fluid() {
            "null_liquid"
        } else if self.is_cross_billboard() {
            "null_crossmesh"
        } else {
            "null_block"
        }
    }

    pub fn side_texture_name(self) -> Option<&'static str> {
        match self {
            Self::LiquidAcid => Some("liquid_acid_flow"),
            Self::LiquidBlood => Some("liquid_blood_flow"),
            Self::LiquidCoreMagma => Some("liquid_core_magma_flow"),
            Self::LiquidLava => Some("liquid_lava_flow"),
            Self::LiquidMilk => Some("liquid_milk_flow"),
            Self::LiquidMolten => Some("liquid_molten_flow"),
            Self::LiquidOoze => Some("liquid_ooze_flow"),
            Self::LiquidSludge => Some("liquid_sludge_flow"),
            Self::LiquidSpringWater => Some("liquid_spring_water_flow"),
            Self::LiquidTar => Some("liquid_tar_flow"),
            Self::LiquidWater => Some("liquid_water_flow"),

            Self::LoamTilled => Some("soil_loam_tilled_side"),
            Self::PeatTilled => Some("soil_peat_tilled_side"),
            Self::SiltTilled => Some("soil_silt_tilled_side"),


            Self::AcaciaLog => Some("tree_acacia_bark"),
            Self::BirchLog => Some("tree_birch_bark"),
            Self::CherryLog => Some("tree_cherry_bark"),
            Self::MahoganyLog => Some("tree_mahogany_bark"),
            Self::MangroveLog => Some("tree_mangrove_bark"),
            Self::MapleLog => Some("tree_maple_bark"),
            Self::OakLog => Some("tree_oak_bark"),
            Self::PalmLog => Some("tree_palm_bark"),
            Self::PineLog => Some("tree_pine_bark"),
            Self::WillowLog => Some("tree_willow_bark"),
            Self::YewLog => Some("tree_yew_bark"),
            Self::BambooStalk => Some("tree_bamboo_stalk"),
            Self::MelonBlock | Self::WildMelon => Some("crops_melon_side"),
            Self::PumpkinBlock | Self::WildPumpkin => Some("crops_pumpkin_side"),
            Self::TreeCharredLog => Some("tree_charred_bark"),
            Self::TreeCharredLogLit => Some("tree_charred_bark_lit"),
            Self::GeothermalVent => Some("aqua_geothermal_vent_side"),
            Self::Barrel => Some("util_barrel_side"),
            Self::Bookshelf | Self::BookshelfEmpty => Some("util_bookshelf_side"),
            Self::Crate => Some("util_crate_side"),
            Self::EmitLampWarm => Some("emit_lamp_warm_side_on"),
            Self::EmitLampBlue => Some("emit_lamp_blue_side_on"),
            Self::EmitLampGreen => Some("emit_lamp_green_side_on"),
            Self::EmitLampRed => Some("emit_lamp_red_side_on"),
            Self::EmitLampWarmOff => Some("emit_lamp_warm_side"),
            Self::EmitLampBlueOff => Some("emit_lamp_blue_side"),
            Self::EmitLampGreenOff => Some("emit_lamp_green_side"),
            Self::EmitLampRedOff => Some("emit_lamp_red_side"),
            Self::SpiderEgg => Some("nest_spider_egg_side"),
            Self::SilkCocoon => Some("nest_silk_cocoon_side"),
            Self::BoneBlock => Some("bio_bone_side"),
            _ => None,
        }
    }

    pub fn top_texture_name(self) -> Option<&'static str> {
        match self {
            Self::SeagrassSand => Some("soil_seagrass_sand"),

            Self::MelonBlock | Self::WildMelon => Some("crops_melon_top"),
            Self::PumpkinBlock | Self::WildPumpkin => Some("crops_pumpkin_top"),
            Self::LoamTilled => Some("soil_loam_tilled_top"),
            Self::PeatTilled => Some("soil_peat_tilled_top"),
            Self::SiltTilled => Some("soil_silt_tilled_top"),

            Self::AcaciaLog => Some("tree_acacia_log"),
            Self::BambooStalk => Some("tree_bamboo_stalk_top"),
            Self::BirchLog => Some("tree_birch_log"),
            Self::CherryLog => Some("tree_cherry_log"),
            Self::MahoganyLog => Some("tree_mahogany_log"),
            Self::MangroveLog => Some("tree_mangrove_log"),
            Self::MangroveRoots => Some("tree_mangrove_roots_top"),
            Self::MapleLog => Some("tree_maple_log"),
            Self::OakLog => Some("tree_oak_log"),
            Self::PalmLog => Some("tree_palm_log"),
            Self::PineLog => Some("tree_pine_log"),
            Self::WillowLog => Some("tree_willow_log"),
            Self::YewLog => Some("tree_yew_log"),

            Self::GeothermalVent => Some("aqua_geothermal_vent_top"),
            Self::TreeCharredLog => Some("tree_charred_log"),
            Self::TreeCharredLogLit => Some("tree_charred_log_lit"),
            Self::BeeNest => Some("nest_bee_nest_top"),
            Self::BirdNest => Some("nest_bird_nest_top"),
            Self::HayNest => Some("nest_hay_nest_top"),
            Self::SilkCocoon => Some("nest_silk_cocoon_top"),
            Self::SpiderEgg => Some("nest_spider_egg_top"),
            Self::Bookshelf | Self::BookshelfEmpty => Some("util_bookshelf_top"),
            Self::Crate => Some("util_crate_top"),
            Self::EmitLampWarm => Some("emit_lamp_warm_top_on"),
            Self::EmitLampBlue => Some("emit_lamp_blue_top_on"),
            Self::EmitLampGreen => Some("emit_lamp_green_top_on"),
            Self::EmitLampRed => Some("emit_lamp_red_top_on"),
            Self::EmitLampWarmOff => Some("emit_lamp_warm_top"),
            Self::EmitLampBlueOff => Some("emit_lamp_blue_top"),
            Self::EmitLampGreenOff => Some("emit_lamp_green_top"),
            Self::EmitLampRedOff => Some("emit_lamp_red_top"),
            Self::Campfire => Some("deco_campfire_lit"),
            Self::CampfireUnlit => Some("deco_campfire"),
            Self::FlowerPot => Some("soil_loam_dirt"),
            Self::Globe => Some("deco_globe_ball_a"),
            Self::VegeCactus => Some("vege_cactus_top"),
            Self::BoneBlock => Some("bio_bone_top"),
            _ => None,
        }
    }

    pub fn bottom_texture_name(self) -> Option<&'static str> {
        match self {
            Self::AcaciaLog => Some("tree_acacia_log"),
            Self::BambooStalk => Some("tree_bamboo_stalk_top"),
            Self::BirchLog => Some("tree_birch_log"),
            Self::CherryLog => Some("tree_cherry_log"),
            Self::MahoganyLog => Some("tree_mahogany_log"),
            Self::MangroveLog => Some("tree_mangrove_log"),
            Self::MangroveRoots => Some("tree_mangrove_roots_top"),
            Self::MapleLog => Some("tree_maple_log"),
            Self::OakLog => Some("tree_oak_log"),
            Self::PalmLog => Some("tree_palm_log"),
            Self::PineLog => Some("tree_pine_log"),
            Self::WillowLog => Some("tree_willow_log"),
            Self::YewLog => Some("tree_yew_log"),

            Self::GeothermalVent => Some("aqua_geothermal_vent_bot"),
            Self::VegeCactus => Some("vege_cactus_bottom"),
            Self::TreeCharredLog => Some("tree_charred_log"),
            Self::TreeCharredLogLit => Some("tree_charred_log_lit"),
            Self::MelonBlock | Self::WildMelon => Some("crops_melon_bottom"),
            Self::PumpkinBlock | Self::WildPumpkin => Some("crops_pumpkin_bottom"),
            Self::BeeNest => Some("nest_bee_nest_top"),
            Self::BirdNest => Some("nest_bird_nest_bot"),
            Self::HayNest => Some("nest_hay_nest_bot"),
            Self::SilkCocoon => Some("nest_silk_cocoon_bot"),
            Self::SpiderEgg => Some("nest_spider_egg_bot"),
            Self::Barrel => Some("util_barrel_bot"),
            Self::Bookshelf | Self::BookshelfEmpty => Some("util_bookshelf_top"),
            Self::Crate => Some("util_crate_bot"),
            Self::EmitLampWarm => Some("emit_lamp_warm_bot_on"),
            Self::EmitLampBlue => Some("emit_lamp_blue_bot_on"),
            Self::EmitLampGreen => Some("emit_lamp_green_bot_on"),
            Self::EmitLampRed => Some("emit_lamp_red_bot_on"),
            Self::EmitLampWarmOff => Some("emit_lamp_warm_bot"),
            Self::EmitLampBlueOff => Some("emit_lamp_blue_bot"),
            Self::EmitLampGreenOff => Some("emit_lamp_green_bot"),
            Self::EmitLampRedOff => Some("emit_lamp_red_bot"),
            Self::Campfire => Some("deco_campfire_fire"),
            Self::CampfireUnlit => Some("deco_campfire"),
            Self::Globe => Some("deco_globe_ball_b"),
            Self::Candle | Self::CandleLit => Some("element_fire"),
            Self::BoneBlock => Some("bio_bone_top"),

            Self::SeagrassSand => Some("soil_sand_common"),
            Self::LoamTilled => Some("soil_loam_dirt"),
            Self::PeatTilled => Some("soil_peat_dirt"),
            Self::SiltTilled => Some("soil_silt_dirt"),

            _ => None,
        }
    }

    pub fn front_texture_name(self) -> Option<&'static str> {
        match self {
            Self::BeeNest => Some("nest_bee_nest_front"),
            Self::Bookshelf => Some("util_bookshelf_front"),
            Self::BookshelfEmpty => Some("util_bookshelf_front_empty"),
            _ => None,
        }
    }

    pub fn overlay_texture_name(&self) -> Option<&'static str> {
        match *self {
            Self::SeagrassSand => Some("soil_seagrass_side_overlay"),

            Self::MossyCobbledAndesite
            | Self::MossyCobbledArgillite
            | Self::MossyCobbledBasalt
            | Self::MossyCobbledFlintstone
            | Self::MossyCobbledGabbro
            | Self::MossyCobbledGranite
            | Self::MossyCobbledLimestone
            | Self::MossyCobbledMarble => Some("mossy_cobbled_overlay"),

            _ => None,
        }
    }

    pub fn default_shape(self) -> BlockShape {
        if self.is_cross_billboard_const() {
            BlockShape::CrossBillboard
        } else if self.is_flat_pad_const() {
            BlockShape::FlatPad
        } else if self.is_wall_decal_const() {
            BlockShape::WallDecal
        } else if self == Self::VegeCactus {
            BlockShape::Cactus
        } else if self.is_torch_const() {
            BlockShape::Torch
        } else if self.is_pebble_const() {
            BlockShape::Pebble
        } else if self.is_rubble_const() {
            BlockShape::Rubble
        } else if self == Self::StickPile {
            BlockShape::StickPile
        } else if self.is_cocoa_pod() {
            BlockShape::CocoaPod
        } else if self.is_hanging_coconut() {
            BlockShape::HangingFruit
        } else if self.is_campfire() {
            BlockShape::Campfire
        } else if self == Self::FlowerPot {
            BlockShape::FlowerPot
        } else if self == Self::Globe {
            BlockShape::Globe
        } else if matches!(self, Self::Candle | Self::CandleLit) {
            BlockShape::Candle
        } else if self.is_mushroom_const() {
            BlockShape::Mushroom
        } else if self.is_carpet() {
            BlockShape::Carpet
        } else if self.is_speleothem_const() {
            BlockShape::Speleothem
        } else if matches!(self, Self::BirdNest | Self::HayNest) {
            BlockShape::Nest
        } else if matches!(self, Self::BambooStalk | Self::BambooLeaves) {
            BlockShape::Bamboo
        } else if matches!(self, Self::SpiderEgg | Self::SilkCocoon) {
            BlockShape::Cocoon
        } else {
            BlockShape::Full
        }
    }

    pub fn is_shape_locked(self) -> bool {
        self.has_custom_mesh()
            || self.is_speleothem_const()
            || self.is_flat_pad_const()
            || self.is_wall_decal_const()
            || self.is_carpet()
            || self == Self::VegeCactus
            || matches!(
                self,
                Self::BirdNest
                    | Self::HayNest
                    | Self::BeeNest
                    | Self::SpiderEgg
                    | Self::SilkCocoon
                    | Self::FlowerPot
                    | Self::Globe
                    | Self::Candle
                    | Self::CandleLit
            )
    }

    #[inline]
    pub const fn is_grass_soil(self) -> bool {
        matches!(self, Self::Grass | Self::TundraGrass)
    }

    #[inline]
    pub const fn has_surface_turf(self) -> bool {
        self.is_grass_soil() || matches!(self, Self::SeagrassSand)
    }

    /// Returns the underlying internal base material (dirt or rock) for surface turf outcrop blocks.
    #[inline]
    pub const fn underlying_block(self) -> Self {
        match self {
            Self::SeagrassSand => Self::SandCommon,
            Self::LoamTilled => Self::LoamDirt,
            Self::PeatTilled => Self::PeatDirt,
            Self::SiltTilled => Self::SiltDirt,
            _ => self,
        }
    }

    #[inline(always)]
    pub fn is_tinted_flora(self) -> bool {
        matches!(
            self,
            Self::VegeWildgrass
                | Self::VegeTallWildgrassBottom
                | Self::VegeTallWildgrassTop
                | Self::VegeFern
                | Self::VegeBracken
                | Self::VegeTallFernBottom
                | Self::VegeTallFernTop
                | Self::VegeTallJungleFernBottom
                | Self::VegeTallJungleFernTop
                | Self::VegeBush
                | Self::VegeVines
                | Self::FlowerClover
        )
    }

    pub fn is_tinted(self) -> bool {
        self.is_tinted_flora()
            || matches!(
                self,
                Self::VegeLeafLitter
                    | Self::OakLeaves
                    | Self::BirchLeaves
                    | Self::AcaciaLeaves
                    | Self::MahoganyLeaves
                    | Self::MangroveLeaves
                    | Self::PalmLeaves
                    | Self::WillowLeaves
                    | Self::PineLeaves
                    | Self::YewLeaves
                    | Self::WaterOccupied
                    | Self::LiquidWater
                    | Self::Grass
            )
    }

    #[inline]
    pub fn is_axis_aligned(self) -> bool {
        matches!(
            self,
            Self::AcaciaLog
                | Self::BirchLog
                | Self::CherryLog
                | Self::MahoganyLog
                | Self::MangroveLog
                | Self::MapleLog
                | Self::OakLog
                | Self::PalmLog
                | Self::PineLog
                | Self::WillowLog
                | Self::YewLog
                | Self::AcaciaWood
                | Self::BirchWood
                | Self::CherryWood
                | Self::MahoganyWood
                | Self::MangroveWood
                | Self::MapleWood
                | Self::OakWood
                | Self::PalmWood
                | Self::PineWood
                | Self::WillowWood
                | Self::YewWood
                | Self::BoneBlock
                | Self::TreeCharredLog
                | Self::TreeCharredBark
                | Self::TreeCharredLogLit
                | Self::TreeCharredBarkLit
                | Self::GeothermalVent
        )
    }

    #[inline]
    pub const fn is_wood_block(self) -> bool {
        const TREES_START: u16 = Voxel::AcaciaLeaves as u16;
        const TREES_END: u16 = Voxel::YewWood as u16;
        let id = self as u16;
        (matches!(id, TREES_START..=TREES_END) && !self.is_leaves_const())
            || matches!(
                self,
                Self::TreeCharredLog
                    | Self::TreeCharredBark
                    | Self::TreeCharredPlanks
                    | Self::TreeCharredLogLit
                    | Self::TreeCharredBarkLit
                    | Self::TreeCharredPlanksLit
            )
    }

    #[inline]
    pub fn transition_priority(self) -> u8 {
        if self.is_empty()
            || self.is_fluid()
            || self.is_transparent()
            || self.is_leaves()
            || self.is_painted()
            || self.is_light()
            || self.has_custom_mesh()
            || self.is_crystal_solid_block()
            || self.is_crystal_cluster()
        {
            return 0;
        }
        // Priority 10: Snow Turf & Snow Block (Snow spills over Grass, Paths, Dirt, Sand, Stone, Wood)
        if self == Self::SnowBlock {
            return 10;
        }
        // Priority 9: Grass Turf & Mulch (Grass spills over Paths, Dirt, Sand, Stone, Wood)
        if self.has_surface_turf() {
            return 9;
        }
        // Priority 8: Decorative Paths (spills over all Soils, Gravels, Sands, Clay, Rocks, Wood)
        if matches!(
            self,
            Self::PathDirty | Self::PathSandy | Self::PathSnowy | Self::PathStony
        ) {
            return 8;
        }
        // Priority 7: Dirts / Soils / Mud / Moss (spills over Gravel, Sand, Clay, Rocks, Wood)
        if matches!(
            self,
            Self::CalicheCoarse
                | Self::CalicheDirt
                | Self::LateriteCoarse
                | Self::LateriteDirt
                | Self::LoamCoarse
                | Self::LoamDirt
                | Self::Mud
                | Self::Mulch
                | Self::LoamTilled
                | Self::MossForest
                | Self::PeatCoarse
                | Self::PeatDirt
                | Self::PeatTilled
                | Self::PermafrostCoarse
                | Self::PermafrostDirt
                | Self::SiltCoarse
                | Self::SiltDirt
                | Self::SiltTilled
        ) {
            return 7;
        }
        // Priority 6: Gravels (Gravel spills over all Sands, Clay, Rocks, Wood)
        if matches!(
            self,
            Self::GravelDirty | Self::GravelSandy | Self::GravelSnowy
        ) {
            return 6;
        }
        // Priority 5: SandCommon (SandCommon spills over other sands, Clay, Rocks, Wood)
        if self == Self::SandCommon {
            return 5;
        }
        // Priority 4: Other sands (spills over Clay, Rocks, Wood)
        if matches!(
            self,
            Self::SandDune | Self::SandRed | Self::SandWhite
        ) {
            return 4;
        }
        // Priority 3: Clays & Terracottas (spills over Rocks, Wood)
        if matches!(
            self,
            Self::ClayBlue | Self::ClayRed | Self::Terracotta
        ) {
            return 3;
        }
        // Priority 2: Rocks / Stone
        if matches!(
            self,
            Self::Andesite
                | Self::Geyserite
                | Self::RedGeyserite
                | Self::WhiteGeyserite
                | Self::Argillite
                | Self::Basalt
                | Self::CobbledAndesite
                | Self::CobbledArgillite
                | Self::CobbledBasalt
                | Self::CobbledFlintstone
                | Self::CobbledGabbro
                | Self::CobbledGranite
                | Self::CobbledLimestone
                | Self::CobbledMagma
                | Self::CobbledMantle
                | Self::CobbledMarble
                | Self::Gabbro
                | Self::Granite
                | Self::Limestone
                | Self::Magma
                | Self::Mantle
                | Self::Marble
                | Self::MossyCobbledAndesite
                | Self::MossyCobbledArgillite
                | Self::MossyCobbledBasalt
                | Self::MossyCobbledFlintstone
                | Self::MossyCobbledGabbro
                | Self::MossyCobbledGranite
                | Self::MossyCobbledLimestone
                | Self::MossyCobbledMarble
                | Self::Obsidian
                | Self::CaveCalcite
                | Self::CaveKarst
                | Self::Flintstone
        ) {
            return 2;
        }
        // Priority 1: Wood (Logs, Planks, Woods - Sand, Grass, Snow, Stone all spill over Wood)
        if self.is_wood_block() {
            return 1;
        }
        0
    }

    #[inline]
    pub fn is_pillar_block(self) -> bool {
        self.is_axis_aligned()
    }

    pub fn natural_rotation_mode(self) -> NaturalRotationMode {
        if self.is_empty()
            || self.is_fluid()
            || self.is_transparent()
            || self.is_leaves()
            || self.is_painted()
            || self.is_light()
            || self.is_axis_aligned()
            || self.has_custom_mesh()
        {
            return NaturalRotationMode::None;
        }

        let id = self as u16;

        const TREES_START: u16 = Voxel::AcaciaLeaves as u16;
        const TREES_END: u16 = Voxel::YewWood as u16;
        if matches!(id, TREES_START..=TREES_END) {
            return NaturalRotationMode::None;
        }

        const ARCH_START: u16 = Voxel::AndesiteBricks as u16;
        const ARCH_END: u16 = Voxel::Wool as u16;
        if matches!(id, ARCH_START..=ARCH_END) {
            return NaturalRotationMode::None;
        }

        if self.is_grass_soil() {
            return NaturalRotationMode::Isotropic;
        }

        // Soils with mulch/tilled/seagrass overlays on side (keep vertical side upright, mirror U only)
        if matches!(
            self,
            Self::SeagrassSand
                | Self::LoamTilled
                | Self::PeatTilled
                | Self::SiltTilled
        ) {
            return NaturalRotationMode::SoilSide;
        }

        const SOILS_START: u16 = Voxel::CalicheCoarse as u16;
        const SOILS_END: u16 = Voxel::SnowBlock as u16;
        const ROCKS_START: u16 = Voxel::Andesite as u16;
        const ROCKS_END: u16 = Voxel::MarblePebble as u16;
        const ORES_START: u16 = Voxel::GemDiamondRough as u16;
        const ORES_END: u16 = Voxel::OreUraniumRaw as u16;
        const CAVERNS_START: u16 = Voxel::CaveCalcite as u16;
        const CAVERNS_END: u16 = Voxel::SpeleothemKarst as u16;

        if matches!(
            id,
            SOILS_START..=SOILS_END
                | ROCKS_START..=ROCKS_END
                | ORES_START..=ORES_END
                | CAVERNS_START..=CAVERNS_END
        ) {
            return NaturalRotationMode::Isotropic;
        }

        NaturalRotationMode::None
    }

    #[allow(clippy::approx_constant)]
    pub const PAINT_PALETTE: [[f32; 4]; 16] = [
        [0.220, 0.224, 0.235, 1.0], // 0: Black (#38393C)
        [0.275, 0.447, 0.722, 1.0], // 1: Blue (#4672B8)
        [0.510, 0.357, 0.247, 1.0], // 2: Brown (#825B3F)
        [0.196, 0.278, 0.478, 1.0], // 3: Dark Blue (#32477A)
        [0.365, 0.384, 0.404, 1.0], // 4: Dark Grey (#5D6267)
        [0.310, 0.518, 0.267, 1.0], // 5: Green (#4F8444)
        [0.686, 0.706, 0.722, 1.0], // 6: Light Grey (#AFB4B8)
        [0.933, 0.725, 0.776, 1.0], // 7: Light Pink (#EEB9C6)
        [0.502, 0.737, 0.318, 1.0], // 8: Lime (#80BC51)
        [0.863, 0.506, 0.224, 1.0], // 9: Orange (#DC8139)
        [0.855, 0.467, 0.584, 1.0], // 10: Pink (#DA7795)
        [0.525, 0.341, 0.635, 1.0], // 11: Purple (#8657A2)
        [0.753, 0.267, 0.247, 1.0], // 12: Red (#C0443F)
        [0.259, 0.635, 0.624, 1.0], // 13: Turquoise (#42A29F)
        [0.957, 0.953, 0.937, 1.0], // 14: White (#F4F3EF)
        [0.910, 0.757, 0.275, 1.0], // 15: Yellow (#E8C146)
    ];

    #[inline]
    pub const fn is_painted(self) -> bool {
        self.paint_color().is_some()
    }

    pub const fn paint_color(self) -> Option<[f32; 4]> {
        None
    }
    pub fn tint_color(self) -> [f32; 4] {
        if let Some(paint) = self.paint_color() {
            return paint;
        }
        match self {
            Self::LiquidWater | Self::WaterOccupied => [0.35, 0.65, 0.92, 1.0],
            Self::OakLeaves => [0.60, 1.15, 0.35, 1.0],
            Self::BirchLeaves => [0.85, 1.25, 0.40, 1.0],
            Self::PineLeaves => [0.40, 0.90, 0.55, 1.0],
            Self::AcaciaLeaves => [0.72, 0.92, 0.28, 1.0],
            Self::MahoganyLeaves => [0.45, 1.00, 0.40, 1.0],
            Self::MangroveLeaves => [0.40, 0.95, 0.42, 1.0],
            Self::WillowLeaves => [0.52, 0.88, 0.48, 1.0],
            Self::YewLeaves => [0.22, 0.48, 0.28, 1.0],
            Self::Grass => [0.55, 0.94, 0.42, 1.0],
            Self::VegeLeafLitter => [0.74, 0.56, 0.30, 1.0],
            s if s.is_tinted_flora() => [0.55, 0.94, 0.42, 1.0],
            _ => [1.0, 1.0, 1.0, 1.0],
        }
    }

    pub fn tint_color_at(self, world_voxel: IVec3) -> [f32; 4] {
        if let Some(paint) = self.paint_color() {
            return paint;
        }
        if !self.is_tinted() {
            return [1.0, 1.0, 1.0, 1.0];
        }
        crate::generation::sample_blended_biome_color(
            self,
            world_voxel.x as f32,
            world_voxel.z as f32,
            1337,
        )
    }

    pub fn fallback_color(self) -> [u8; 4] {
        if let Some(paint) = self.paint_color() {
            return [
                (paint[0] * 255.0).round().clamp(0.0, 255.0) as u8,
                (paint[1] * 255.0).round().clamp(0.0, 255.0) as u8,
                (paint[2] * 255.0).round().clamp(0.0, 255.0) as u8,
                255,
            ];
        }
        match self {
            Self::Air | Self::Occupied | Self::WaterOccupied => [0, 0, 0, 0],
            Self::LiquidWater | Self::LiquidSpringWater => [60, 140, 220, 255],
            Self::LiquidLava | Self::LiquidCoreMagma | Self::LiquidMolten | Self::Magma => {
                [230, 100, 20, 255]
            }
            Self::LiquidAcid => [120, 230, 40, 255],
            Self::LiquidBlood => [180, 20, 20, 255],
            Self::LiquidMilk => [246, 242, 232, 255],
            Self::LiquidOoze => [130, 50, 160, 255],
            Self::LiquidSludge => [70, 80, 50, 255],
            Self::LiquidTar => [25, 25, 30, 255],
            // Snow & Cryology variants
            Self::SnowBlock | Self::PathSnowy | Self::GravelSnowy => [245, 248, 252, 255],
            Self::FrostBlueIce => [120, 180, 240, 255],
            Self::FrostIce | Self::FrostIcePacked => [180, 215, 245, 255],

            // Sand variants
            Self::SandCommon => [222, 202, 148, 255],
            Self::SeagrassSand => [85, 138, 82, 255],
            Self::SandDune => [228, 188, 120, 255],
            Self::SandRed => [194, 102, 62, 255],
            Self::SandWhite => [242, 238, 222, 255],
            Self::GravelSandy | Self::PathSandy => [204, 184, 138, 255],

            // Clay & Terracotta variants
            Self::ClayBlue => [90, 114, 114, 255],
            Self::ClayRed => [102, 58, 48, 255],
            Self::Terracotta => [162, 92, 68, 255],
            // Geothermal Geyserite sinters
            Self::Geyserite => [202, 182, 116, 255],
            Self::RedGeyserite => [136, 62, 56, 255],
            Self::WhiteGeyserite => [232, 228, 216, 255],

            // Mulch & Mud
            Self::Mulch => [72, 54, 38, 255],
            Self::Mud => [74, 58, 44, 255],

            // Dirt and soil variants
            Self::LoamDirt | Self::LoamCoarse => [110, 80, 55, 255],
            Self::LoamTilled => [95, 68, 45, 255],
            Self::PeatDirt | Self::PeatCoarse => [70, 52, 40, 255],
            Self::PeatTilled => [60, 45, 35, 255],
            Self::SiltDirt | Self::SiltCoarse => [135, 110, 80, 255],
            Self::SiltTilled => [115, 95, 70, 255],
            Self::PermafrostDirt | Self::PermafrostCoarse => [150, 152, 151, 255],

            // Gravels
            Self::GravelDirty | Self::PathDirty => [120, 100, 80, 255],
            Self::PathStony => [145, 140, 135, 255],

            // Moss & Tundra Grass
            Self::MossForest | Self::MossCarpet => [60, 120, 45, 255],
            Self::TundraGrass => [135, 73, 32, 255],
            Self::VegeArcticMoss | Self::VegeArcticGrass => [118, 128, 68, 255],

            // Rock families (Raw, Cobbled, Bricks, Rubble, Pebbles, and Mossy)
            Self::Andesite
            | Self::CobbledAndesite
            | Self::AndesiteBricks
            | Self::AndesiteRubble
            | Self::AndesitePebble => [135, 138, 142, 255],
            Self::MossyCobbledAndesite => [118, 135, 110, 255],
            Self::Argillite
            | Self::CobbledArgillite
            | Self::ArgilliteBricks
            | Self::ArgilliteRubble
            | Self::ArgillitePebble => [125, 78, 68, 255],
            Self::MossyCobbledArgillite => [110, 85, 70, 255],
            Self::Basalt
            | Self::CobbledBasalt
            | Self::BasaltBricks
            | Self::BasaltRubble
            | Self::BasaltPebble => [
                50, 48, 52, 255,
            ],
            Self::MossyCobbledBasalt => [48, 58, 48, 255],
            Self::Gabbro
            | Self::CobbledGabbro
            | Self::GabbroBricks
            | Self::GabbroRubble
            | Self::GabbroPebble => [
                45, 52, 50, 255,
            ],
            Self::MossyCobbledGabbro => [55, 68, 52, 255],
            Self::Granite
            | Self::CobbledGranite
            | Self::GraniteBricks
            | Self::GraniteRubble
            | Self::GranitePebble => [
                175, 138, 130, 255,
            ],
            Self::MossyCobbledGranite => [145, 135, 110, 255],
            Self::Limestone
            | Self::CobbledLimestone
            | Self::LimestoneBricks
            | Self::LimestoneRubble
            | Self::LimestonePebble => [205, 195, 165, 255],
            Self::MossyCobbledLimestone => [170, 175, 135, 255],
            Self::Marble
            | Self::CobbledMarble
            | Self::MarbleBricks
            | Self::MarbleRubble
            | Self::MarblePebble => [
                225, 228, 232, 255,
            ],
            Self::MossyCobbledMarble => [165, 182, 158, 255],
            Self::Mantle | Self::CobbledMantle => [22, 18, 28, 255],
            Self::Obsidian | Self::ObsidianSpike => [28, 22, 36, 255],

            // Cave speleothems & karst
            Self::CaveCalcite | Self::SpeleothemCalcite => {
                [210, 215, 220, 255]
            }
            Self::CaveKarst | Self::SpeleothemKarst => {
                [130, 125, 120, 255]
            }
            Self::SpeleothemBlueIce => [140, 190, 245, 255],

            // Grass fallback
            Self::Grass => [110, 160, 65, 255],

            // Wood logs and planks
            Self::AcaciaLog | Self::AcaciaWood => [105, 95, 90, 255],
            Self::AcaciaPlanks => [175, 90, 45, 255],
            Self::BambooStalk => [125, 165, 55, 255],
            Self::BambooPlanks => [190, 175, 105, 255],
            Self::BirchLog | Self::BirchWood => [215, 215, 210, 255],
            Self::BirchPlanks => [200, 185, 140, 255],
            Self::CherryLog | Self::CherryWood => [70, 50, 50, 255],
            Self::CherryPlanks => [215, 160, 170, 255],
            Self::MahoganyLog | Self::MahoganyWood => [95, 55, 45, 255],
            Self::MahoganyPlanks => [140, 75, 60, 255],
            Self::MangroveLog | Self::MangroveWood | Self::MangroveRoots => [80, 50, 40, 255],
            Self::MangrovePlanks => [125, 60, 50, 255],
            Self::MapleLog | Self::MapleWood => [110, 70, 50, 255],
            Self::MaplePlanks => [165, 105, 75, 255],
            Self::OakLog | Self::OakWood => [105, 80, 50, 255],
            Self::OakPlanks => [160, 130, 85, 255],
            Self::PalmLog | Self::PalmWood => [100, 80, 55, 255],
            Self::PalmPlanks => [175, 140, 95, 255],
            Self::PineLog | Self::PineWood => [65, 45, 30, 255],
            Self::PinePlanks => [115, 85, 55, 255],
            Self::WillowLog | Self::WillowWood => [75, 70, 55, 255],
            Self::WillowPlanks => [120, 110, 75, 255],
            Self::YewLog | Self::YewWood => [52, 40, 32, 255],
            Self::YewPlanks => [110, 78, 52, 255],
            Self::TreeCharredLog
            | Self::TreeCharredBark
            | Self::TreeCharredLogLit
            | Self::TreeCharredBarkLit => [35, 35, 35, 255],
            Self::TreeCharredPlanks | Self::TreeCharredPlanksLit => [55, 55, 55, 255],

            // Raw Ores & Minerals
            Self::OreCoalRaw => [35, 35, 38, 255],
            Self::OreCopperRaw => [185, 105, 70, 255],
            Self::OreIronRaw => [165, 135, 115, 255],
            Self::OreGoldRaw => [230, 185, 40, 255],
            Self::OreSilverRaw => [200, 210, 220, 255],
            Self::OreSulfurRaw => [220, 215, 60, 255],
            Self::OreUraniumRaw => [90, 210, 50, 255],
            Self::GemDiamondRough => [90, 220, 225, 255],
            Self::GemEmeraldRough => [40, 190, 80, 255],
            Self::GemJadeRough => [70, 160, 110, 255],
            Self::GemRubyRough => [200, 30, 50, 255],
            Self::GemSapphireRough => [40, 70, 200, 255],
            Self::GemTopazRough => [220, 140, 40, 255],

            // Crystal Geodes
            Self::CrystalAmethystBlock
            | Self::CrystalAmethystCluster
            | Self::CrystalAmethystGlinted => [160, 80, 210, 255],
            Self::CrystalAquamarineBlock
            | Self::CrystalAquamarineCluster
            | Self::CrystalAquamarineGlinted => [110, 205, 215, 255],
            Self::CrystalCitrineBlock
            | Self::CrystalCitrineCluster
            | Self::CrystalCitrineGlinted => [225, 175, 35, 255],

            // Fossils
            Self::FossilAmber => [215, 145, 30, 255],
            Self::FossilBitumen => [40, 38, 42, 255],
            Self::FossilBones | Self::FossilMatrix => [215, 205, 185, 255],

            // Pebbles & Flintstone
            Self::FlintstonePebble
            | Self::Flintstone
            | Self::CobbledFlintstone
            | Self::FlintstoneRubble => [120, 118, 115, 255],
            Self::MossyCobbledFlintstone => [95, 120, 88, 255],
            Self::StickPile | Self::ItemStick => [88, 68, 52, 255],
            Self::ItemFlintShard => [78, 82, 88, 255],
            Self::ItemPlantFiber => [102, 148, 66, 255],
            Self::ItemPlantString => [176, 162, 118, 255],
            Self::ToolFireStarter
            | Self::ToolFlintAxe
            | Self::ToolFlintHammer
            | Self::ToolFlintHoe
            | Self::ToolFlintKnife
            | Self::ToolFlintPickaxe
            | Self::ToolFlintShears
            | Self::ToolFlintShovel => [128, 122, 112, 255],
            Self::CropCocoaStage0
            | Self::CropCocoaStage1
            | Self::CropCocoaStage2
            | Self::ItemCocoaBeans => [120, 72, 42, 255],
            Self::CropCoconutStage0
            | Self::CropCoconutStage1
            | Self::CropCoconutStage2
            | Self::ItemCoconut => [102, 72, 46, 255],

            // Containers & Storage
            Self::Barrel | Self::Crate | Self::Bookshelf | Self::BookshelfEmpty => {
                [135, 95, 55, 255]
            }

            // Leaves
            Self::AcaciaLeavesDead
            | Self::BirchLeavesDead
            | Self::CherryLeavesDead
            | Self::MahoganyLeavesDead
            | Self::MangroveLeavesDead
            | Self::MapleLeavesDead
            | Self::OakLeavesDead
            | Self::PalmLeavesDead
            | Self::PineLeavesDead
            | Self::WillowLeavesDead
            | Self::YewLeavesDead => [125, 95, 65, 255],
            Self::MapleLeavesOrange => [215, 105, 30, 255],
            Self::MapleLeavesRed => [195, 45, 35, 255],
            Self::MapleLeavesYellow => [220, 185, 40, 255],
            Self::CherryLeaves => [235, 165, 185, 255],
            Self::AcaciaLeaves
            | Self::BambooLeaves
            | Self::BirchLeaves
            | Self::MahoganyLeaves
            | Self::MangroveLeaves
            | Self::OakLeaves
            | Self::PalmLeaves
            | Self::PineLeaves
            | Self::WillowLeaves
            | Self::YewLeaves => [75, 140, 45, 255],

            // Corals & Marine Flora
            Self::Coralstone | Self::Reefstone => [165, 130, 120, 255],
            Self::HornCoral
            | Self::HornCoralFan
            | Self::StaghornCoral
            | Self::StaghornCoralFan => [215, 130, 160, 255],
            Self::BubbleCoral | Self::BubbleCoralFan | Self::SunCoral | Self::SunCoralFan => {
                [225, 190, 55, 255]
            }
            Self::FireCoral | Self::FireCoralFan | Self::RedAlgae | Self::Delesseria => {
                [185, 45, 55, 255]
            }
            Self::SpikeCoral
            | Self::SpikeCoralFan
            | Self::TubeCoral
            | Self::TubeCoralFan => [195, 115, 155, 255],
            Self::BullKelp
            | Self::BullKelpPlant
            | Self::Kelp
            | Self::KelpPlant
            | Self::Seagrass
            | Self::TallSeagrassBottom
            | Self::TallSeagrassTop
            | Self::Seaweed
            | Self::Sargassum
            | Self::BoneWorms => [76, 126, 44, 255],

            // Organic, Biological & Nests
            Self::BeeNest => [225, 160, 45, 255],
            Self::Ceramic => [212, 200, 186, 255],
            Self::SlimeGreen => [115, 175, 85, 255],
            Self::SlimeRed => [205, 110, 115, 255],
            Self::SlimeBlue => [110, 165, 215, 255],
            Self::AntHill | Self::AntHillOpen => [155, 105, 70, 255],
            Self::BirdNest | Self::HayNest => [180, 150, 85, 255],
            Self::SpiderEgg => [210, 205, 190, 255],
            Self::SilkCocoon => [230, 225, 215, 255],
            Self::Cobweb => [225, 230, 235, 200],
            Self::PoopBlock => [85, 55, 30, 255],

            // Clay Bricks (2 Clay-Derived Variants)
            Self::CobbledMagma => [140, 50, 25, 255],
            Self::BrickRed => [108, 60, 48, 255],
            Self::BrickBlue => [86, 108, 108, 255],

            // Plaster

            // Fabric & Wool

            // Shingles

            // Lighting & Fire
            Self::ElementFire => [245, 125, 25, 255],
            Self::EmitLampWarm | Self::EmitTorchWarm | Self::EmitTorchFire | Self::Campfire => {
                [255, 205, 80, 255]
            }
            Self::CampfireUnlit => [95, 70, 50, 255],
            Self::EmitLampBlue | Self::EmitTorchBlue => [75, 145, 255, 255],
            Self::EmitLampGreen | Self::EmitTorchGreen => [75, 235, 75, 255],
            Self::EmitLampRed | Self::EmitTorchRed => [245, 60, 60, 255],
            Self::EmitLampWarmOff
            | Self::EmitLampBlueOff
            | Self::EmitLampGreenOff
            | Self::EmitLampRedOff => [58, 62, 68, 255],
            Self::GeothermalVent => [85, 70, 65, 255],

            // Fungi & Mushrooms
            Self::FungiAmanita | Self::FungiAmanitaCap => [200, 40, 40, 255],
            Self::FungiPorcini | Self::FungiPorciniCap => [140, 95, 60, 255],
            Self::FungiStem | Self::FungiInside => [225, 220, 205, 255],

            // Wild Vegetation & Grasses
            Self::VegeWildgrass
            | Self::VegeTallWildgrassBottom
            | Self::VegeTallWildgrassTop
            | Self::VegeBluffGrass
            | Self::VegeMossgrass
            | Self::VegeFern
            | Self::VegeBracken
            | Self::VegeTallFernBottom
            | Self::VegeTallFernTop
            | Self::VegeTallJungleFernBottom
            | Self::VegeTallJungleFernTop
            | Self::VegeBush
            | Self::FlowerClover => [95, 170, 55, 255],
            Self::VegeDrygrass
            | Self::VegeSeaOatsBottom
            | Self::VegeSeaOatsTop
            | Self::VegeDeadBush => [185, 165, 110, 255],
            Self::VegeLeafLitter => [156, 118, 66, 255],
            Self::VegeBarrelCactus
            | Self::VegePricklyPearCactus
            | Self::VegeCactus
            | Self::FlowerCactusFlower => [90, 145, 60, 255],
            Self::VegeRedShrub => [175, 60, 45, 255],
            Self::VegeLilyPad => [55, 130, 45, 255],
            Self::VegeCattailBottom | Self::VegeCattailTop => [120, 85, 50, 255],
            Self::VegeVines | Self::VegeHangingMoss | Self::VegeHangingRoots | Self::VegeLichen => {
                [80, 135, 55, 255]
            }
            Self::VegeCaveGrowths
            | Self::VegeGrainyCaveGrowths
            | Self::VegeCaveHyssop
            | Self::VegeCaveVines
            | Self::VegeCaveVinesPlant => [90, 160, 140, 255],

            // Flowers
            Self::FlowerAllium | Self::FlowerLavender => [165, 110, 215, 255],
            Self::FlowerBlueHydrangeaBottom
            | Self::FlowerBlueHydrangeaTop
            | Self::FlowerBlueOrchid
            | Self::FlowerCornflower
            | Self::FlowerIris => [65, 125, 225, 255],
            Self::FlowerDandelion => [235, 205, 50, 255],
            Self::FlowerFoxgloveBottom
            | Self::FlowerFoxgloveTop
            | Self::FlowerLilacBottom
            | Self::FlowerLilacTop
            | Self::FlowerPeonyBottom
            | Self::FlowerPeonyTop => [210, 115, 185, 255],
            Self::FlowerGardeniaBottom
            | Self::FlowerGardeniaTop
            | Self::FlowerLilyOfTheValley
            | Self::FlowerOxeyeDaisy => [240, 245, 250, 255],
            Self::FlowerGlobeMallow | Self::FlowerMarigold | Self::FlowerOrangeTulip => {
                [230, 125, 40, 255]
            }
            Self::FlowerHibiscus
            | Self::FlowerPoppy
            | Self::FlowerRoseBushBottom
            | Self::FlowerRoseBushTop => [220, 45, 50, 255],
            Self::FlowerOrchid | Self::FlowerPinkTulip => [235, 135, 175, 255],
            Self::FlowerSnapdragonBottom | Self::FlowerSnapdragonTop => [225, 165, 60, 255],
            Self::MelonBlock | Self::WildMelon => [100, 145, 45, 255],
            Self::PumpkinBlock | Self::WildPumpkin => [215, 115, 25, 255],
            _ => [95, 145, 50, 255],
        }
    }

    pub fn light_color(self) -> Color {
        match self {
            Self::EmitLampWarm | Self::EmitTorchWarm | Self::Campfire => {
                Color::srgb(1.0, 0.82, 0.42)
            }
            Self::EmitTorchFire => Color::srgb(1.0, 0.65, 0.25),
            Self::EmitLampRed | Self::EmitTorchRed => Color::srgb(1.0, 0.25, 0.25),
            Self::EmitLampGreen | Self::EmitTorchGreen => Color::srgb(0.25, 1.0, 0.25),
            Self::EmitLampBlue | Self::EmitTorchBlue => Color::srgb(0.25, 0.50, 1.0),
            Self::LiquidLava | Self::LiquidCoreMagma | Self::LiquidMolten | Self::Magma => {
                Color::srgb(1.0, 0.45, 0.15)
            }
            Self::GeothermalVent => Color::srgb(1.0, 0.55, 0.20),
            Self::CrystalCitrineGlinted => Color::srgb(1.0, 0.85, 0.30),
            _ => Color::WHITE,
        }
    }
}
