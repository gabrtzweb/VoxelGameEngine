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
        if id == "organic_poop" {
            return Some(Self::PoopBlock);
        }
        if id == "drop_poop" {
            return Some(Self::DropPoop);
        }
        if id == "drop_soil_arctic_moss_clump" {
            return Some(Self::DropArcticMossClump);
        }
        if id == "drop_soil_moss_clump" {
            return Some(Self::DropMossClump);
        }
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
            Self::MossCarpet => Some("soil_moss_carpet_side"),
            Self::ArcticMossCarpet => Some("soil_arctic_moss_carpet_side"),
            Self::LoamTilled => Some("soil_loam_tilled_side"),
            Self::PeatTilled => Some("soil_peat_tilled_side"),
            Self::SiltTilled => Some("soil_silt_tilled_side"),
            Self::Basalt => Some("rock_basalt_side"),
            Self::GeothermalVent => Some("aqua_geothermal_vent_side"),
            Self::AcaciaLog => Some("tree_acacia_bark"),
            Self::BirchLog => Some("tree_birch_bark"),
            Self::CherryLog => Some("tree_cherry_bark"),
            Self::MahoganyLog => Some("tree_mahogany_bark"),
            Self::MangroveLog => Some("tree_mangrove_bark"),
            Self::MangroveRoots => Some("tree_mangrove_roots_side"),
            Self::MapleLog => Some("tree_maple_bark"),
            Self::OakLog => Some("tree_oak_bark"),
            Self::PalmLog => Some("tree_palm_bark"),
            Self::PineLog => Some("tree_pine_bark"),
            Self::WillowLog => Some("tree_willow_bark"),
            Self::YewLog => Some("tree_yew_bark"),
            Self::RootswoodLog => Some("tree_rootswood_bark"),
            Self::CharredLog => Some("tree_charred_bark"),
            Self::MushroomStem => Some("mushroom_stem"),
            Self::WildCactus => Some("wild_cactus_side"),
            Self::MelonBlock => Some("crops_watermelon_side"),
            Self::PumpkinBlock => Some("crops_pumpkin_side"),
            Self::BoneBlock => Some("organic_bone_side"),
            Self::FleshBlock => Some("organic_flesh_side"),
            Self::FurBlock => Some("organic_fur_side"),
            Self::BeeNest => Some("nest_bee_nest_side"),
            Self::BirdNest => Some("nest_bird_nest_side"),
            Self::HayNest => Some("nest_hay_nest_side"),
            Self::Campfire => Some("deco_campfire"),
            Self::CampfireUnlit => Some("deco_campfire"),
            Self::CeramicPot => Some("deco_ceramic_pot_side"),
            Self::LampWarm => Some("deco_lamp_warm_side_on"),
            Self::LampWarmOff => Some("deco_lamp_warm_side"),
            Self::LampCold => Some("deco_lamp_cold_side_on"),
            Self::LampColdOff => Some("deco_lamp_cold_side"),
            Self::LampBlue => Some("deco_lamp_blue_side_on"),
            Self::LampBlueOff => Some("deco_lamp_blue_side"),
            Self::LampGreen => Some("deco_lamp_green_side_on"),
            Self::LampGreenOff => Some("deco_lamp_green_side"),
            Self::LampRed => Some("deco_lamp_red_side_on"),
            Self::LampRedOff => Some("deco_lamp_red_side"),
            Self::Barrel => Some("util_barrel_side"),
            Self::Bookshelf => Some("util_bookshelf_side"),
            Self::BookshelfEmpty => Some("util_bookshelf_side"),
            Self::CrateEmpty => Some("util_crate_side_empty"),
            Self::CrateBeetroot => Some("util_crate_side_beetroot"),
            Self::CrateCabbage => Some("util_crate_side_cabbage"),
            Self::CrateCarrot => Some("util_crate_side_carrot"),
            Self::CrateOnion => Some("util_crate_side_onion"),
            Self::CratePotato => Some("util_crate_side_potato"),
            Self::CrateTomato => Some("util_crate_side_tomato"),
            Self::CrateApple => Some("util_crate_side_apple"),
            Self::CrateLemon => Some("util_crate_side_lemon"),
            Self::CrateOrange => Some("util_crate_side_orange"),
            Self::CratePear => Some("util_crate_side_pear"),
            Self::HayBale => Some("util_hay_bale_side"),
            Self::RiceBale => Some("util_rice_bale_side"),
            Self::StrawBale => Some("util_straw_bale_side"),
            Self::Tnt => Some("util_tnt_side"),
            Self::DriftwoodLog => Some("tree_driftwood_bark"),
            Self::CypressLog => Some("tree_cypress_bark"),
            Self::BanyanLog => Some("tree_banyan_bark"),
            Self::CypressKnee => Some("tree_cypress_knee_tip"),
            Self::FurCarpet => Some("organic_fur_carpet_side"),
            Self::WoolCarpet => Some("deco_wool_carpet_side"),
            Self::FabricCarpet => Some("deco_fabric_carpet_side"),
            Self::FabricCarpetBlack => Some("deco_fabric_black_carpet_side"),
            Self::FabricCarpetBlue => Some("deco_fabric_blue_carpet_side"),
            Self::FabricCarpetGreen => Some("deco_fabric_green_carpet_side"),
            Self::FabricCarpetOrange => Some("deco_fabric_orange_carpet_side"),
            Self::FabricCarpetPink => Some("deco_fabric_pink_carpet_side"),
            Self::FabricCarpetPurple => Some("deco_fabric_purple_carpet_side"),
            Self::FabricCarpetRed => Some("deco_fabric_red_carpet_side"),
            Self::FabricCarpetYellow => Some("deco_fabric_yellow_carpet_side"),
            Self::DecoThatch => Some("deco_thatch_side"),
            Self::NestSpider => Some("nest_spider_nest_side"),
            Self::CoralIvoryShelf => Some("aqua_coral_ivory_shelf_stage0"),
            Self::CoralBrainShelf => Some("aqua_coral_brain_shelf_stage0"),
            Self::CoralBubbleShelf => Some("aqua_coral_bubble_shelf_stage0"),
            Self::CoralFireShelf => Some("aqua_coral_fire_shelf_stage0"),
            Self::CoralHornShelf => Some("aqua_coral_horn_shelf_stage0"),
            Self::CoralStaghornShelf => Some("aqua_coral_staghorn_shelf_stage0"),
            Self::CoralSunShelf => Some("aqua_coral_sun_shelf_stage0"),
            Self::CoralThornShelf => Some("aqua_coral_thorn_shelf_stage0"),
            Self::CoralTubeShelf => Some("aqua_coral_tube_shelf_stage0"),
            Self::MushroomShelf => Some("mushroom_shelf_stage0"),
            Self::AquaFanWormBlue => Some("aqua_fan_worm_blue"),
            Self::AquaFanWormMagenta => Some("aqua_fan_worm_magenta"),
            Self::AquaFanWormOrange => Some("aqua_fan_worm_orange"),
            Self::PalmSkirtTip => Some("tree_palm_skirt_tip"),
            Self::PalmSkirtBody => Some("tree_palm_skirt_body"),
            Self::VegeSedgeGrassBody => Some("vege_sedge_grass_body"),
            _ => None,
        }
    }

    pub fn top_texture_name(self) -> Option<&'static str> {
        match self {
            Self::SeagrassSand => Some("soil_seagrass"),
            Self::Moss => Some("soil_moss"),
            Self::MossCarpet => Some("soil_moss"),
            Self::ArcticMoss => Some("soil_arctic_moss"),
            Self::ArcticMossCarpet => Some("soil_arctic_moss"),
            Self::LoamTilled => Some("soil_loam_tilled_top"),
            Self::PeatTilled => Some("soil_peat_tilled_top"),
            Self::SiltTilled => Some("soil_silt_tilled_top"),
            Self::Basalt => Some("rock_basalt_top"),
            Self::GeothermalVent => Some("aqua_geothermal_vent_top"),
            Self::AcaciaLog => Some("tree_acacia_log"),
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
            Self::RootswoodLog => Some("tree_rootswood_log"),
            Self::CharredLog => Some("tree_charred_log"),
            Self::MushroomStem => Some("mushroom_stem_top"),
            Self::VegeRootlet => Some("vege_rootlet_hanging"),
            Self::WildCactus => Some("wild_cactus_top"),
            Self::MelonBlock => Some("crops_watermelon_top"),
            Self::PumpkinBlock => Some("crops_pumpkin_top"),
            Self::BoneBlock => Some("organic_bone_top"),
            Self::FleshBlock => Some("organic_flesh_top"),
            Self::FurBlock => Some("organic_fur_top"),
            Self::BeeNest => Some("nest_bee_nest_top"),
            Self::BirdNest => Some("nest_bird_nest_top"),
            Self::HayNest => Some("nest_hay_nest_top"),
            Self::Campfire => Some("deco_campfire_lit"),
            Self::CampfireUnlit => Some("deco_campfire"),
            Self::CeramicPot => Some("deco_ceramic_pot_base"),
            Self::FlowerPot => Some("soil_loam_dirt"),
            Self::FlowerPotLarge => Some("soil_loam_dirt"),
            Self::Globe => Some("deco_globe_ball_a"),
            Self::LampWarm => Some("deco_lamp_warm_top_on"),
            Self::LampWarmOff => Some("deco_lamp_warm_top"),
            Self::LampCold => Some("deco_lamp_cold_top_on"),
            Self::LampColdOff => Some("deco_lamp_cold_top"),
            Self::LampBlue => Some("deco_lamp_blue_top_on"),
            Self::LampBlueOff => Some("deco_lamp_blue_top"),
            Self::LampGreen => Some("deco_lamp_green_top_on"),
            Self::LampGreenOff => Some("deco_lamp_green_top"),
            Self::LampRed => Some("deco_lamp_red_top_on"),
            Self::LampRedOff => Some("deco_lamp_red_top"),
            Self::Barrel => Some("util_barrel_top"),
            Self::Bookshelf => Some("util_bookshelf_top"),
            Self::BookshelfEmpty => Some("util_bookshelf_top"),
            Self::CrateEmpty => Some("util_crate_top_empty"),
            Self::CrateBeetroot => Some("util_crate_top_beetroot"),
            Self::CrateCabbage => Some("util_crate_top_cabbage"),
            Self::CrateCarrot => Some("util_crate_top_carrot"),
            Self::CrateOnion => Some("util_crate_top_onion"),
            Self::CratePotato => Some("util_crate_top_potato"),
            Self::CrateTomato => Some("util_crate_top_tomato"),
            Self::CrateApple => Some("util_crate_top_apple"),
            Self::CrateLemon => Some("util_crate_top_lemon"),
            Self::CrateOrange => Some("util_crate_top_orange"),
            Self::CratePear => Some("util_crate_top_pear"),
            Self::HayBale => Some("util_hay_bale_top"),
            Self::RiceBale => Some("util_rice_bale_top"),
            Self::StrawBale => Some("util_straw_bale_top"),
            Self::Tnt => Some("util_tnt_top"),
            Self::DriftwoodLog => Some("tree_driftwood_log"),
            Self::CypressLog => Some("tree_cypress_log"),
            Self::BanyanLog => Some("tree_banyan_log"),
            Self::FurCarpet => Some("organic_fur_top"),
            Self::WoolCarpet => Some("deco_wool"),
            Self::FabricCarpet => Some("deco_fabric"),
            Self::FabricCarpetBlack => Some("deco_fabric_black"),
            Self::FabricCarpetBlue => Some("deco_fabric_blue"),
            Self::FabricCarpetGreen => Some("deco_fabric_green"),
            Self::FabricCarpetOrange => Some("deco_fabric_orange"),
            Self::FabricCarpetPink => Some("deco_fabric_pink"),
            Self::FabricCarpetPurple => Some("deco_fabric_purple"),
            Self::FabricCarpetRed => Some("deco_fabric_red"),
            Self::FabricCarpetYellow => Some("deco_fabric_yellow"),
            Self::DecoThatch => Some("deco_thatch_top"),
            Self::NestSpider => Some("nest_spider_nest_top"),
            Self::CoralIvoryShelf => Some("aqua_coral_ivory_shelf_stage1"),
            Self::CoralBrainShelf => Some("aqua_coral_brain_shelf_stage1"),
            Self::CoralBubbleShelf => Some("aqua_coral_bubble_shelf_stage1"),
            Self::CoralFireShelf => Some("aqua_coral_fire_shelf_stage1"),
            Self::CoralHornShelf => Some("aqua_coral_horn_shelf_stage1"),
            Self::CoralStaghornShelf => Some("aqua_coral_staghorn_shelf_stage1"),
            Self::CoralSunShelf => Some("aqua_coral_sun_shelf_stage1"),
            Self::CoralThornShelf => Some("aqua_coral_thorn_shelf_stage1"),
            Self::CoralTubeShelf => Some("aqua_coral_tube_shelf_stage1"),
            Self::MushroomShelf => Some("mushroom_shelf_stage1"),
            Self::AquaFanWormBlue => Some("aqua_fan_worm_blue_plumes"),
            Self::AquaFanWormMagenta => Some("aqua_fan_worm_magenta_plumes"),
            Self::AquaFanWormOrange => Some("aqua_fan_worm_orange_plumes"),
            Self::PalmSkirtTip => Some("tree_palm_skirt_flat"),
            Self::PalmSkirtBody => Some("tree_palm_skirt_flat"),
            Self::VegeSedgeGrassBody => Some("vege_sedge_grass_body_overlay"),
            Self::VegeJungleBrake => Some("vege_jungle_brake_frond"),
            Self::VegeClover => Some("vege_clover_flower"),
            Self::VegeCottongrass => Some("vege_cottongrass_overlay"),
            Self::AquaGiantClam => Some("aqua_giant_clam_mantle"),
            Self::FlowerDandelion => Some("flower_dandelion_base"),
            Self::FlowerPoppy => Some("flower_poppy_petals"),
            Self::FlowerMothOrchid => Some("flower_moth_orchid_b"),
            _ => None,
        }
    }

    pub fn bottom_texture_name(self) -> Option<&'static str> {
        match self {
            Self::SeagrassSand => Some("soil_sand_common"),
            Self::Moss => Some("soil_moss_bot"),
            Self::MossCarpet => Some("soil_moss_bot"),
            Self::ArcticMoss => Some("soil_arctic_moss_bot"),
            Self::ArcticMossCarpet => Some("soil_arctic_moss_bot"),
            Self::LoamTilled => Some("soil_loam_dirt"),
            Self::PeatTilled => Some("soil_peat_dirt"),
            Self::SiltTilled => Some("soil_silt_dirt"),
            Self::Basalt => Some("rock_basalt_top"),
            Self::GeothermalVent => Some("aqua_geothermal_vent_bot"),
            Self::AcaciaLog => Some("tree_acacia_log"),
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
            Self::RootswoodLog => Some("tree_rootswood_log"),
            Self::CharredLog => Some("tree_charred_log"),
            Self::MushroomStem => Some("mushroom_stem_top"),
            Self::CypressLog => Some("tree_cypress_log"),
            Self::BanyanLog => Some("tree_banyan_log"),
            Self::CypressKnee => Some("tree_cypress_knee_body"),
            Self::FurCarpet => Some("organic_fur_bot"),
            Self::WoolCarpet => Some("deco_wool"),
            Self::FabricCarpet => Some("deco_fabric"),
            Self::FabricCarpetBlack => Some("deco_fabric_black"),
            Self::FabricCarpetBlue => Some("deco_fabric_blue"),
            Self::FabricCarpetGreen => Some("deco_fabric_green"),
            Self::FabricCarpetOrange => Some("deco_fabric_orange"),
            Self::FabricCarpetPink => Some("deco_fabric_pink"),
            Self::FabricCarpetPurple => Some("deco_fabric_purple"),
            Self::FabricCarpetRed => Some("deco_fabric_red"),
            Self::FabricCarpetYellow => Some("deco_fabric_yellow"),
            Self::WildCactus => Some("wild_cactus_bot"),
            Self::FlowerMothOrchid => Some("flower_moth_orchid_flat"),
            Self::MelonBlock => Some("crops_watermelon_bot"),
            Self::PumpkinBlock => Some("crops_pumpkin_bot"),
            Self::BoneBlock => Some("organic_bone_top"),
            Self::FleshBlock => Some("organic_flesh_top"),
            Self::FurBlock => Some("organic_fur_bot"),
            Self::BeeNest => Some("nest_bee_nest_top"),
            Self::BirdNest => Some("nest_bird_nest_bot"),
            Self::HayNest => Some("nest_hay_nest_bot"),
            Self::Campfire => Some("deco_campfire_fire"),
            Self::CampfireUnlit => Some("deco_campfire_fire"),
            Self::Candle => Some("deco_torch_fire"),
            Self::CandleLit => Some("deco_torch_fire"),
            Self::CandleHolder => Some("deco_torch_fire"),
            Self::CandleHolderLit => Some("deco_torch_fire"),
            Self::CeramicPot => Some("deco_ceramic_pot_base"),
            Self::Globe => Some("deco_globe_ball_b"),
            Self::LampWarm => Some("deco_lamp_warm_bot_on"),
            Self::LampWarmOff => Some("deco_lamp_warm_bot"),
            Self::LampCold => Some("deco_lamp_cold_bot_on"),
            Self::LampColdOff => Some("deco_lamp_cold_bot"),
            Self::LampBlue => Some("deco_lamp_blue_bot_on"),
            Self::LampBlueOff => Some("deco_lamp_blue_bot"),
            Self::LampGreen => Some("deco_lamp_green_bot_on"),
            Self::LampGreenOff => Some("deco_lamp_green_bot"),
            Self::LampRed => Some("deco_lamp_red_bot_on"),
            Self::LampRedOff => Some("deco_lamp_red_bot"),
            Self::Barrel => Some("util_barrel_bot"),
            Self::Bookshelf => Some("util_bookshelf_top"),
            Self::BookshelfEmpty => Some("util_bookshelf_top"),
            Self::CrateEmpty => Some("util_crate_bot"),
            Self::CrateBeetroot => Some("util_crate_bot"),
            Self::CrateCabbage => Some("util_crate_bot"),
            Self::CrateCarrot => Some("util_crate_bot"),
            Self::CrateOnion => Some("util_crate_bot"),
            Self::CratePotato => Some("util_crate_bot"),
            Self::CrateTomato
            | Self::CrateApple
            | Self::CrateLemon
            | Self::CrateOrange
            | Self::CratePear => Some("util_crate_bot"),
            Self::HayBale => Some("util_hay_bale_bot"),
            Self::RiceBale => Some("util_rice_bale_bot"),
            Self::StrawBale => Some("util_straw_bale_bot"),
            Self::Tnt => Some("util_tnt_bot"),
            Self::DecoThatch => Some("deco_thatch_top"),
            Self::NestSpider => Some("nest_spider_nest_bot"),
            Self::NestAntSpire => Some("nest_ant_spire_body"),
            Self::NestTermiteSpire => Some("nest_termite_spire_body"),
            Self::VegeClover => Some("vege_clover_stem"),
            Self::FlowerPinkPetals
            | Self::FlowerWildflowers
            | Self::FlowerForgetMeNot
            | Self::FlowerWallRose
            | Self::FlowerWallWisteria => Some("flower_petal_stem"),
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
            _ => None,
        }
    }

    pub fn default_shape(self) -> BlockShape {
        match self {
            Self::MossCarpet => BlockShape::Carpet,
            Self::ArcticMossCarpet => BlockShape::Carpet,
            Self::AndesitePebble => BlockShape::Pebble,
            Self::AndesiteRubble => BlockShape::Rubble,
            Self::AndesiteSpike => BlockShape::Speleothem,
            Self::ArgillitePebble => BlockShape::Pebble,
            Self::ArgilliteRubble => BlockShape::Rubble,
            Self::ArgilliteSpike => BlockShape::Speleothem,
            Self::BasaltPebble => BlockShape::Pebble,
            Self::BasaltRubble => BlockShape::Rubble,
            Self::BasaltSpike => BlockShape::Speleothem,
            Self::GabbroPebble => BlockShape::Pebble,
            Self::GabbroRubble => BlockShape::Rubble,
            Self::GabbroSpike => BlockShape::Speleothem,
            Self::GranitePebble => BlockShape::Pebble,
            Self::GraniteRubble => BlockShape::Rubble,
            Self::GraniteSpike => BlockShape::Speleothem,
            Self::KarstPebble => BlockShape::Pebble,
            Self::KarstRubble => BlockShape::Rubble,
            Self::KarstSpike => BlockShape::Speleothem,
            Self::LimestonePebble => BlockShape::Pebble,
            Self::LimestoneRubble => BlockShape::Rubble,
            Self::LimestoneSpike => BlockShape::Speleothem,
            Self::MarblePebble => BlockShape::Pebble,
            Self::MarbleRubble => BlockShape::Rubble,
            Self::MarbleSpike => BlockShape::Speleothem,
            Self::CrystalAmethystCluster => BlockShape::CrossBillboard,
            Self::CrystalAmethystGlinted => BlockShape::CrossBillboard,
            Self::CrystalAquamarineCluster => BlockShape::CrossBillboard,
            Self::CrystalAquamarineGlinted => BlockShape::CrossBillboard,
            Self::CrystalCitrineCluster => BlockShape::CrossBillboard,
            Self::CrystalCitrineGlinted => BlockShape::CrossBillboard,
            Self::CrystalQuartzCluster => BlockShape::CrossBillboard,
            Self::CrystalQuartzGlinted => BlockShape::CrossBillboard,
            Self::OreCoalCluster
            | Self::OreSulfurCluster
            | Self::OreUraniumCluster
            | Self::OreDiamondCluster
            | Self::OreEmeraldCluster
            | Self::OreJadeCluster
            | Self::OreRubyCluster
            | Self::OreSapphireCluster
            | Self::OreTopazCluster
            | Self::OreCopperCluster
            | Self::OreGoldCluster
            | Self::OreIronCluster
            | Self::OreSilverCluster
            | Self::OreTungstenCluster
            | Self::OreZincCluster => BlockShape::OreCluster,
            Self::AlgaeBullwhip => BlockShape::CrossBillboard,
            Self::AlgaeBullwhipPlant => BlockShape::CrossBillboard,
            Self::AlgaeDelesseria => BlockShape::CrossBillboard,
            Self::AlgaeDelesseriaPlant => BlockShape::CrossBillboard,
            Self::AlgaeKelp => BlockShape::CrossBillboard,
            Self::AlgaeKelpPlant => BlockShape::CrossBillboard,
            Self::AlgaeSargassum => BlockShape::CrossBillboard,
            Self::AlgaeSargassumPlant => BlockShape::CrossBillboard,
            Self::CoralBrain => BlockShape::CrossBillboard,
            Self::CoralBrainFan => BlockShape::CoralFan,
            Self::CoralBubble => BlockShape::CrossBillboard,
            Self::CoralBubbleFan => BlockShape::CoralFan,
            Self::CoralFire => BlockShape::CrossBillboard,
            Self::CoralFireFan => BlockShape::CoralFan,
            Self::CoralHorn => BlockShape::CrossBillboard,
            Self::CoralHornFan => BlockShape::CoralFan,
            Self::CoralStaghorn => BlockShape::CrossBillboard,
            Self::CoralStaghornFan => BlockShape::CoralFan,
            Self::CoralSun => BlockShape::CrossBillboard,
            Self::CoralSunFan => BlockShape::CoralFan,
            Self::CoralThorn => BlockShape::CrossBillboard,
            Self::CoralThornFan => BlockShape::CoralFan,
            Self::CoralTube => BlockShape::CrossBillboard,
            Self::CoralTubeFan => BlockShape::CoralFan,
            Self::Duckweed => BlockShape::FlatPad,
            Self::AquaSeaShells | Self::AquaDeadAlgae => BlockShape::FlatPad,
            Self::LilyPad => BlockShape::FlatPad,
            Self::VictoriaAmazonica => BlockShape::FlatPad,
            Self::WaterLiliesPink => BlockShape::FlatPad,
            Self::WaterLiliesWhite => BlockShape::FlatPad,
            Self::WaterLiliesYellow => BlockShape::FlatPad,
            Self::AquaConferva => BlockShape::FlatPad,
            Self::Seagrass => BlockShape::CrossBillboard,
            Self::SeagrassBody => BlockShape::CrossBillboard,
            Self::SeagrassTip => BlockShape::CrossBillboard,
            Self::Seaweed => BlockShape::CrossBillboard,
            Self::AcaciaBranch => BlockShape::CrossBillboard,
            Self::AcaciaSapling => BlockShape::CrossBillboard,
            Self::BirchBranch => BlockShape::CrossBillboard,
            Self::BirchSapling => BlockShape::CrossBillboard,
            Self::CherryBranch => BlockShape::CrossBillboard,
            Self::CherrySapling => BlockShape::CrossBillboard,
            Self::MahoganyBranch => BlockShape::CrossBillboard,
            Self::MahoganySapling => BlockShape::CrossBillboard,
            Self::MangroveBranch => BlockShape::CrossBillboard,
            Self::MangroveSapling => BlockShape::CrossBillboard,
            Self::MapleBranch => BlockShape::CrossBillboard,
            Self::MapleSapling => BlockShape::CrossBillboard,
            Self::OakBranch => BlockShape::CrossBillboard,
            Self::OakSapling => BlockShape::CrossBillboard,
            Self::PalmBranch => BlockShape::CrossBillboard,
            Self::PalmSapling => BlockShape::CrossBillboard,
            Self::PineBranch => BlockShape::CrossBillboard,
            Self::PineSapling => BlockShape::CrossBillboard,
            Self::WillowBranch => BlockShape::CrossBillboard,
            Self::WillowSapling => BlockShape::CrossBillboard,
            Self::YewBranch => BlockShape::CrossBillboard,
            Self::YewSapling => BlockShape::CrossBillboard,
            Self::RootswoodBranch => BlockShape::CrossBillboard,
            Self::CharredBranch => BlockShape::CrossBillboard,
            Self::StickPile => BlockShape::StickPile,
            Self::MushroomAmanita => BlockShape::Mushroom,
            Self::MushroomField => BlockShape::Mushroom,
            Self::MushroomIndigo => BlockShape::Mushroom,
            Self::MushroomPorcini => BlockShape::Mushroom,
            Self::VegeArcticMossHangingBody => BlockShape::CrossBillboard,
            Self::VegeArcticMossHangingTip => BlockShape::CrossBillboard,
            Self::VegeArcticMossgrass => BlockShape::CrossBillboard,
            Self::VegeBracken => BlockShape::CrossBillboard,
            Self::VegeBush => BlockShape::CrossBillboard,
            Self::VegeCactusBarrel => BlockShape::CrossBillboard,
            Self::VegeCactusPrickly => BlockShape::CrossBillboard,
            Self::VegeCattailBody => BlockShape::CrossBillboard,
            Self::VegeCattailBush => BlockShape::CrossBillboard,
            Self::VegeCattailTip => BlockShape::CrossBillboard,
            Self::VegeDeadBush => BlockShape::CrossBillboard,
            Self::VegeDrygrass => BlockShape::CrossBillboard,
            Self::VegeFern => BlockShape::CrossBillboard,
            Self::VegeHangingCaveVinesBody => BlockShape::CrossBillboard,
            Self::VegeHangingCaveVinesTip => BlockShape::CrossBillboard,
            Self::VegeHangingRootsBody => BlockShape::CrossBillboard,
            Self::VegeHangingRootsTip => BlockShape::CrossBillboard,
            Self::VegeJungleFernBody => BlockShape::CrossBillboard,
            Self::VegeJungleFernTip => BlockShape::CrossBillboard,
            Self::VegeLeafLitter => BlockShape::FlatPad,
            Self::VegeMossHangingBody => BlockShape::CrossBillboard,
            Self::VegeMossHangingTip => BlockShape::CrossBillboard,
            Self::VegeMossSetaeBody | Self::VegeArcticMossSetaeBody => BlockShape::CrossBillboard,
            Self::VegeMossSetaeTip | Self::VegeArcticMossSetaeTip => BlockShape::CrossBillboard,
            Self::VegeMossVines | Self::VegeArcticMossVines => BlockShape::WallDecal,
            Self::VegeDesertBloom => BlockShape::CrossBillboard,
            Self::VegeMossgrass => BlockShape::CrossBillboard,
            Self::VegeMyceliumSprouts => BlockShape::CrossBillboard,
            Self::VegeRootlet => BlockShape::CrossBillboard,
            Self::VegeSandyShrub => BlockShape::CrossBillboard,
            Self::VegeSeaOatsBody => BlockShape::CrossBillboard,
            Self::VegeSeaOatsTip => BlockShape::CrossBillboard,
            Self::VegeSilvergrassBody => BlockShape::CrossBillboard,
            Self::VegeSilvergrassTip => BlockShape::CrossBillboard,
            Self::VegeTundraBush => BlockShape::CrossBillboard,
            Self::VegeTundraWildgrass => BlockShape::CrossBillboard,
            Self::VegeVines => BlockShape::WallDecal,
            Self::VegeHangingVinesTip | Self::VegeHangingVinesBody => BlockShape::CrossBillboard,
            Self::DecoIronChain => BlockShape::Chain,
            Self::DecoIronLantern => BlockShape::Lantern,
            Self::DecoGravestone => BlockShape::Gravestone,
            Self::VegeWildgrass => BlockShape::CrossBillboard,
            Self::WildBambooSapling => BlockShape::CrossBillboard,
            Self::WildBambooStalk => BlockShape::Bamboo,
            Self::WildCactus => BlockShape::Cactus,
            Self::WildSugarCaneBody => BlockShape::CrossBillboard,
            Self::WildSugarCaneTip => BlockShape::CrossBillboard,
            Self::WildBeetroots => BlockShape::CrossBillboard,
            Self::WildBeetrootsBase => BlockShape::CrossBillboard,
            Self::WildCabbages => BlockShape::CrossBillboard,
            Self::WildCabbageBase => BlockShape::CrossBillboard,
            Self::WildCabbageLeaf => BlockShape::CrossBillboard,
            Self::WildCarrots => BlockShape::CrossBillboard,
            Self::WildOnions => BlockShape::CrossBillboard,
            Self::WildOnionBase => BlockShape::CrossBillboard,
            Self::WildOnionLeaf => BlockShape::CrossBillboard,
            Self::WildPotatoes => BlockShape::CrossBillboard,
            Self::WildPotatoBase => BlockShape::CrossBillboard,
            Self::WildPotatoLeaf => BlockShape::CrossBillboard,
            Self::WildRiceBody => BlockShape::CrossBillboard,
            Self::WildRiceTip => BlockShape::CrossBillboard,
            Self::WildTomatoes => BlockShape::CrossBillboard,
            Self::WildWheat => BlockShape::CrossBillboard,
            Self::CropCocoaStage0 => BlockShape::CocoaPod,
            Self::CropCocoaStage1 => BlockShape::CocoaPod,
            Self::CropCocoaStage2 => BlockShape::CocoaPod,
            Self::CropCoconutStage1 => BlockShape::HangingFruit,
            Self::CropCoconutStage2 => BlockShape::HangingFruit,
            Self::CropCoconutStage3
            | Self::CropHangingAppleStage1
            | Self::CropHangingAppleStage2
            | Self::CropHangingAppleStage3
            | Self::CropHangingLemonStage1
            | Self::CropHangingLemonStage2
            | Self::CropHangingLemonStage3
            | Self::CropHangingOrangeStage1
            | Self::CropHangingOrangeStage2
            | Self::CropHangingOrangeStage3
            | Self::CropHangingPearStage1
            | Self::CropHangingPearStage2
            | Self::CropHangingPearStage3 => BlockShape::HangingFruit,
            Self::CropBeetroot => BlockShape::CrossBillboard,
            Self::CropBeetrootsBase => BlockShape::CrossBillboard,
            Self::CropBeetrootsStage0 => BlockShape::CrossBillboard,
            Self::CropBeetrootsStage1 => BlockShape::CrossBillboard,
            Self::CropBeetrootsStage2 => BlockShape::CrossBillboard,
            Self::CropBeetrootsStage3 => BlockShape::CrossBillboard,
            Self::CropBuddingTomatoesStage0 => BlockShape::CrossBillboard,
            Self::CropBuddingTomatoesStage1 => BlockShape::CrossBillboard,
            Self::CropBuddingTomatoesStage2 => BlockShape::CrossBillboard,
            Self::CropBuddingTomatoesStage3 => BlockShape::CrossBillboard,
            Self::CropCabbage => BlockShape::CrossBillboard,
            Self::CropCabbageBase => BlockShape::CrossBillboard,
            Self::CropCabbageBaseLeafs => BlockShape::CrossBillboard,
            Self::CropCabbagesStage0 => BlockShape::CrossBillboard,
            Self::CropCabbagesStage1 => BlockShape::CrossBillboard,
            Self::CropCabbagesStage2 => BlockShape::CrossBillboard,
            Self::CropCabbagesStage3 => BlockShape::CrossBillboard,
            Self::CropCarrot => BlockShape::CrossBillboard,
            Self::CropCarrotsStage0 => BlockShape::CrossBillboard,
            Self::CropCarrotsStage1 => BlockShape::CrossBillboard,
            Self::CropCarrotsStage2 => BlockShape::CrossBillboard,
            Self::CropCarrotsStage3 => BlockShape::CrossBillboard,
            Self::CropOnion => BlockShape::CrossBillboard,
            Self::CropOnionBase => BlockShape::CrossBillboard,
            Self::CropOnionsStage0 => BlockShape::CrossBillboard,
            Self::CropOnionsStage1 => BlockShape::CrossBillboard,
            Self::CropOnionsStage2 => BlockShape::CrossBillboard,
            Self::CropOnionsStage3 => BlockShape::CrossBillboard,
            Self::CropPotato => BlockShape::CrossBillboard,
            Self::CropPotatoesBase => BlockShape::CrossBillboard,
            Self::CropPotatoesStage0 => BlockShape::CrossBillboard,
            Self::CropPotatoesStage1 => BlockShape::CrossBillboard,
            Self::CropPotatoesStage2 => BlockShape::CrossBillboard,
            Self::CropPotatoesStage3 => BlockShape::CrossBillboard,
            Self::CropPumpkinStemAttached => BlockShape::CrossBillboard,
            Self::CropPumpkinStemStage0 => BlockShape::CrossBillboard,
            Self::CropPumpkinStemStage1 => BlockShape::CrossBillboard,
            Self::CropPumpkinStemStage2 => BlockShape::CrossBillboard,
            Self::CropRicePaniclesStage0 => BlockShape::CrossBillboard,
            Self::CropRicePaniclesStage1 => BlockShape::CrossBillboard,
            Self::CropRicePaniclesStage2 => BlockShape::CrossBillboard,
            Self::CropRicePaniclesStage3 => BlockShape::CrossBillboard,
            Self::CropRiceStage0 => BlockShape::CrossBillboard,
            Self::CropRiceStage1 => BlockShape::CrossBillboard,
            Self::CropRiceStage2 => BlockShape::CrossBillboard,
            Self::CropRiceStage3 => BlockShape::CrossBillboard,
            Self::CropRiceSupporting => BlockShape::CrossBillboard,
            Self::CropTomato => BlockShape::CrossBillboard,
            Self::CropTomatoBase => BlockShape::CrossBillboard,
            Self::CropTomatoesStage0 => BlockShape::CrossBillboard,
            Self::CropTomatoesStage1 => BlockShape::CrossBillboard,
            Self::CropTomatoesStage2 => BlockShape::CrossBillboard,
            Self::CropTomatoesStage3 => BlockShape::CrossBillboard,
            Self::CropMelonStemAttached => BlockShape::CrossBillboard,
            Self::CropMelonStemStage0 => BlockShape::CrossBillboard,
            Self::CropMelonStemStage1 => BlockShape::CrossBillboard,
            Self::CropMelonStemStage2 => BlockShape::CrossBillboard,
            Self::CropWheatStage0 => BlockShape::CrossBillboard,
            Self::CropWheatStage1 => BlockShape::CrossBillboard,
            Self::CropWheatStage2 => BlockShape::CrossBillboard,
            Self::CropWheatStage3 => BlockShape::CrossBillboard,
            Self::Cobweb => BlockShape::CrossBillboard,
            Self::CobwebArch => BlockShape::CobwebArch,
            Self::CobwebFloor => BlockShape::CoralFan,
            Self::CobwebHanging => BlockShape::CrossBillboard,
            Self::CobwebHangingBody => BlockShape::CrossBillboard,
            Self::BirdNest => BlockShape::Nest,
            Self::HayNest => BlockShape::Nest,
            Self::DecoBook => BlockShape::Book,
            Self::DecoBookOpen => BlockShape::BookOpen,
            Self::DecoBucketCeramic => BlockShape::Bucket,
            Self::DecoBucketIron => BlockShape::Bucket,
            Self::DecoBucketWood => BlockShape::Bucket,
            Self::DecoExplosive => BlockShape::Explosive,
            Self::Campfire => BlockShape::Campfire,
            Self::CampfireUnlit => BlockShape::Campfire,
            Self::Candle => BlockShape::Candle,
            Self::CandleLit => BlockShape::Candle,
            Self::CandleHolder => BlockShape::Candle,
            Self::CandleHolderLit => BlockShape::Candle,
            Self::CeramicPot => BlockShape::CeramicPot,
            Self::FlowerPot => BlockShape::FlowerPot,
            Self::FlowerPotLarge => BlockShape::FlowerPotLarge,
            Self::Globe => BlockShape::Globe,
            Self::TorchFire => BlockShape::Torch,
            Self::TorchWarm => BlockShape::Torch,
            Self::TorchCold => BlockShape::Torch,
            Self::TorchBlue => BlockShape::Torch,
            Self::TorchGreen => BlockShape::Torch,
            Self::TorchRed => BlockShape::Torch,
            Self::Barrel => BlockShape::RecessedBox,
            Self::Bookshelf => BlockShape::RecessedBox,
            Self::BookshelfEmpty => BlockShape::RecessedBox,
            Self::CrateEmpty => BlockShape::RecessedBox,
            Self::CrateBeetroot => BlockShape::RecessedBox,
            Self::CrateCabbage => BlockShape::RecessedBox,
            Self::CrateCarrot => BlockShape::RecessedBox,
            Self::CrateOnion => BlockShape::RecessedBox,
            Self::CratePotato => BlockShape::RecessedBox,
            Self::CrateTomato
            | Self::CrateApple
            | Self::CrateLemon
            | Self::CrateOrange
            | Self::CratePear => BlockShape::RecessedBox,
            Self::Tnt => BlockShape::RecessedBox,
            Self::ElementFire => BlockShape::CrossBillboard,
            Self::ElementBlueFire => BlockShape::CrossBillboard,
            Self::ElementGreenFire => BlockShape::CrossBillboard,
            Self::ElementPurpleFire => BlockShape::CrossBillboard,
            Self::CoralIvory => BlockShape::CrossBillboard,
            Self::CoralIvoryFan => BlockShape::CoralFan,
            Self::CoralIvoryShelf
            | Self::CoralBrainShelf
            | Self::CoralBubbleShelf
            | Self::CoralFireShelf
            | Self::CoralHornShelf
            | Self::CoralStaghornShelf
            | Self::CoralSunShelf
            | Self::CoralThornShelf
            | Self::CoralTubeShelf
            | Self::MushroomShelf => BlockShape::Shelf,
            Self::AquaBarnacles => BlockShape::Barnacles,
            Self::AquaSeaUrchin => BlockShape::SeaUrchin,
            Self::AquaSeaPickle => BlockShape::SeaPickle,
            Self::AquaFanWormBlue | Self::AquaFanWormMagenta | Self::AquaFanWormOrange => {
                BlockShape::FanWorm
            }
            Self::NestAntSpire | Self::NestTermiteSpire => BlockShape::Spire,
            Self::DriftwoodBranch => BlockShape::CrossBillboard,
            Self::CypressBranch
            | Self::BanyanBranch
            | Self::CypressSapling
            | Self::BanyanSapling => BlockShape::CrossBillboard,
            Self::CypressKnee => BlockShape::Spire,
            Self::BanyanRoot => BlockShape::BanyanRoot,
            Self::AquaAlgae
            | Self::VegeMossClump
            | Self::VegeArcticMossClump
            | Self::VegeLichen
            | Self::VegeIvy
            | Self::AquaPondweedMat => BlockShape::ConnectedSheet,
            Self::AquaPondweed | Self::AquaPondweedPlant => BlockShape::CrossBillboard,
            Self::FlowerPinkPetals
            | Self::FlowerWildflowers
            | Self::FlowerForgetMeNot
            | Self::FlowerWallRose
            | Self::FlowerWallWisteria => BlockShape::FlowerBed,
            Self::FurCarpet
            | Self::WoolCarpet
            | Self::FabricCarpet
            | Self::FabricCarpetBlack
            | Self::FabricCarpetBlue
            | Self::FabricCarpetGreen
            | Self::FabricCarpetOrange
            | Self::FabricCarpetPink
            | Self::FabricCarpetPurple
            | Self::FabricCarpetRed
            | Self::FabricCarpetYellow => BlockShape::Carpet,
            Self::PalmSkirtTip | Self::PalmSkirtBody => BlockShape::PalmSkirt,
            Self::WillowStrandsTip
            | Self::WillowStrandsBody
            | Self::VegeSedgeGrassBody
            | Self::VegeSedgeGrassTip
            | Self::VegeBeachGrass
            | Self::VegeCottongrass => BlockShape::CrossBillboard,
            Self::PoopPile => BlockShape::Poop,
            Self::AquaDwarfLilyPad => BlockShape::FlatPad,
            Self::VegeJungleBrake => BlockShape::JungleBrake,
            Self::VegeElephantEarBottom | Self::VegeElephantEarTop => BlockShape::ElephantEar,
            Self::VegeClover => BlockShape::Clover,
            Self::AquaGiantClam => BlockShape::GiantClam,
            Self::AquaSeaWhipBody
            | Self::AquaSeaWhipTip
            | Self::FlowerBlueOrchid
            | Self::FlowerBluebell
            | Self::FlowerCornflower
            | Self::FlowerHeather
            | Self::FlowerLilyOfTheValley
            | Self::FlowerLupine
            | Self::FlowerOxeyeDaisy
            | Self::FlowerBegoniaBody
            | Self::FlowerBegoniaTip
            | Self::FlowerFireweedBody
            | Self::FlowerFireweedTip
            | Self::FlowerGardeniaBody
            | Self::FlowerGardeniaTip
            | Self::FlowerGoldenrodBody
            | Self::FlowerGoldenrodTip
            | Self::FlowerHeliconiaBody
            | Self::FlowerHeliconiaTip
            | Self::FlowerHydrangeaBody
            | Self::FlowerHydrangeaTip
            | Self::FlowerLilacBody
            | Self::FlowerLilacTip
            | Self::FlowerMartagonLilyBody
            | Self::FlowerMartagonLilyTip
            | Self::FlowerPeonyBody
            | Self::FlowerPeonyTip
            | Self::FlowerRoseBushBody
            | Self::FlowerRoseBushTip
            | Self::FlowerSnapdragonBody
            | Self::FlowerSnapdragonTip => BlockShape::CrossBillboard,
            Self::VegeAloe => BlockShape::Aloe,
            Self::FlowerAllium => BlockShape::FlowerStar,
            Self::FlowerAzureBluet => BlockShape::FlowerSplayed,
            Self::FlowerCactusFlower => BlockShape::FlowerRosette,
            Self::FlowerDandelion | Self::FlowerPoppy => BlockShape::FlowerBasal,
            Self::FlowerMothOrchid => BlockShape::FlowerEpiphyte,
            _ => BlockShape::Full,
        }
    }

    pub fn is_shape_locked(self) -> bool {
        self.has_custom_mesh()
            || self.is_prefab_marker()
            || self.is_leaves_const()
            || self.is_speleothem_const()
            || self.is_flat_pad_const()
            || self.is_wall_decal_const()
            || self.is_carpet()
            || self.is_shelf_const()
            || self.is_fan_worm_const()
            || self.is_spire_const()
            || self.is_palm_skirt_const()
            || self.is_willow_strands_const()
            || matches!(
                self,
                Self::AquaBarnacles
                    | Self::AquaSeaUrchin
                    | Self::AquaSeaPickle
                    | Self::PoopPile
                    | Self::VegeJungleBrake
                    | Self::VegeElephantEarBottom
                    | Self::VegeElephantEarTop
                    | Self::VegeClover
                    | Self::AquaGiantClam
                    | Self::VegeAloe
                    | Self::FlowerAllium
                    | Self::FlowerAzureBluet
                    | Self::FlowerBlueOrchid
                    | Self::FlowerBluebell
                    | Self::FlowerCactusFlower
                    | Self::FlowerCornflower
                    | Self::FlowerDandelion
                    | Self::FlowerHeather
                    | Self::FlowerLilyOfTheValley
                    | Self::FlowerLupine
                    | Self::FlowerMothOrchid
                    | Self::FlowerOxeyeDaisy
                    | Self::FlowerPoppy
                    | Self::FlowerBegoniaBody
                    | Self::FlowerBegoniaTip
                    | Self::FlowerFireweedBody
                    | Self::FlowerFireweedTip
                    | Self::FlowerGardeniaBody
                    | Self::FlowerGardeniaTip
                    | Self::FlowerGoldenrodBody
                    | Self::FlowerGoldenrodTip
                    | Self::FlowerHeliconiaBody
                    | Self::FlowerHeliconiaTip
                    | Self::FlowerHydrangeaBody
                    | Self::FlowerHydrangeaTip
                    | Self::FlowerLilacBody
                    | Self::FlowerLilacTip
                    | Self::FlowerMartagonLilyBody
                    | Self::FlowerMartagonLilyTip
                    | Self::FlowerPeonyBody
                    | Self::FlowerPeonyTip
                    | Self::FlowerRoseBushBody
                    | Self::FlowerRoseBushTip
                    | Self::FlowerSnapdragonBody
                    | Self::FlowerSnapdragonTip
                    | Self::BanyanRoot
                    | Self::AquaAlgae
                    | Self::VegeMossClump
                    | Self::VegeArcticMossClump
                    | Self::VegeLichen
                    | Self::VegeIvy
                    | Self::AquaPondweedMat
                    | Self::FlowerPinkPetals
                    | Self::FlowerWildflowers
                    | Self::FlowerForgetMeNot
                    | Self::FlowerWallRose
                    | Self::FlowerWallWisteria
            )
            || self == Self::WildCactus
            || matches!(
                self,
                Self::BirdNest
                    | Self::HayNest
                    | Self::BeeNest
                    | Self::FlowerPot
                    | Self::FlowerPotLarge
                    | Self::CeramicPot
                    | Self::DecoBook
                    | Self::DecoBookOpen
                    | Self::DecoBucketCeramic
                    | Self::DecoBucketIron
                    | Self::DecoBucketWood
                    | Self::DecoExplosive
                    | Self::CobwebArch
                    | Self::CobwebFloor
                    | Self::CobwebHanging
                    | Self::CobwebHangingBody
                    | Self::Globe
                    | Self::Candle
                    | Self::CandleLit
                    | Self::CandleHolder
                    | Self::CandleHolderLit
                    | Self::Bookshelf
                    | Self::BookshelfEmpty
                    | Self::VegeHangingVinesTip
                    | Self::VegeHangingVinesBody
                    | Self::DecoIronChain
                    | Self::DecoIronLantern
                    | Self::DecoGravestone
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
                | Self::VegeFern
                | Self::VegeBracken
                | Self::VegeJungleFernBody
                | Self::VegeJungleFernTip
                | Self::VegeBush
                | Self::VegeSilvergrassBody
                | Self::VegeSilvergrassTip
                | Self::VegeVines
                | Self::VegeHangingVinesTip
                | Self::VegeHangingVinesBody
                | Self::WillowStrandsTip
                | Self::WillowStrandsBody
                | Self::VegeSedgeGrassBody
                | Self::VegeSedgeGrassTip
                | Self::VegeJungleBrake
                | Self::VegeElephantEarBottom
                | Self::VegeElephantEarTop
                | Self::VegeClover
                | Self::VegeCottongrass
        )
    }

    pub fn is_tinted(self) -> bool {
        self.is_tinted_flora()
            || matches!(
                self,
                Self::VegeLeafLitter
                    | Self::AquaDwarfLilyPad
                    | Self::OakLeaves
                    | Self::BirchLeaves
                    | Self::AcaciaLeaves
                    | Self::MahoganyLeaves
                    | Self::MangroveLeaves
                    | Self::PalmLeaves
                    | Self::WillowLeaves
                    | Self::PineLeaves
                    | Self::YewLeaves
                    | Self::BanyanLeaves
                    | Self::AquaAlgae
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
                | Self::CharredLog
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
                | Self::CharredWood
                | Self::RootswoodLog
                | Self::RootswoodWood
                | Self::DriftwoodLog
                | Self::DriftwoodWood
                | Self::AcaciaStripped
                | Self::BirchStripped
                | Self::CherryStripped
                | Self::MahoganyStripped
                | Self::MangroveStripped
                | Self::MapleStripped
                | Self::OakStripped
                | Self::PalmStripped
                | Self::PineStripped
                | Self::WillowStripped
                | Self::YewStripped
                | Self::RootswoodStripped
                | Self::CharredStripped
                | Self::DriftwoodStripped
                | Self::CypressStripped
                | Self::BanyanStripped
                | Self::CypressLog
                | Self::CypressWood
                | Self::BanyanLog
                | Self::BanyanWood
                | Self::DecoThatch
                | Self::BoneBlock
                | Self::FleshBlock
                | Self::GeothermalVent
                | Self::HayBale
                | Self::RiceBale
                | Self::StrawBale
                | Self::MushroomStem
        )
    }

    #[inline]
    pub const fn is_wood_block(self) -> bool {
        const TREES_START: u16 = Voxel::AcaciaLog as u16;
        const TREES_END: u16 = Voxel::CharredPlanks as u16;
        const NEW_WOOD_START: u16 = Voxel::AcaciaStripped as u16;
        const NEW_WOOD_END: u16 = Voxel::BanyanPlanks as u16;
        let id = self as u16;
        (matches!(id, TREES_START..=TREES_END | NEW_WOOD_START..=NEW_WOOD_END)
            && !self.is_leaves_const())
            || matches!(
                self,
                Self::DriftwoodLog | Self::DriftwoodWood | Self::DriftwoodBranch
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
        if self == Self::Snow {
            return 10;
        }
        if self.has_surface_turf() {
            return 9;
        }
        if matches!(self, Self::PathDirty | Self::PathSandy | Self::PathSnowy) {
            return 8;
        }
        if matches!(
            self,
            Self::Moss
                | Self::ArcticMoss
                | Self::Ash
                | Self::CalicheCoarse
                | Self::CalicheDirt
                | Self::LateriteCoarse
                | Self::LateriteDirt
                | Self::LoamCoarse
                | Self::LoamDirt
                | Self::LoamTilled
                | Self::Mud
                | Self::PackedMud
                | Self::SoilDriedMud
                | Self::Mulch
                | Self::Mycelium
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
        if matches!(
            self,
            Self::GravelDirty | Self::GravelRocky | Self::GravelSandy
        ) {
            return 6;
        }
        if self == Self::SandCommon {
            return 5;
        }
        if matches!(self, Self::SandDune | Self::SandRed | Self::SandWhite) {
            return 4;
        }
        if matches!(
            self,
            Self::ClayBluish | Self::ClayReddish | Self::Terracotta
        ) {
            return 3;
        }
        if matches!(
            self,
            Self::Andesite
                | Self::CobbledAndesite
                | Self::Argillite
                | Self::CobbledArgillite
                | Self::Basalt
                | Self::CobbledBasalt
                | Self::Gabbro
                | Self::CobbledGabbro
                | Self::Granite
                | Self::CobbledGranite
                | Self::Karst
                | Self::CobbledKarst
                | Self::Limestone
                | Self::CobbledLimestone
                | Self::Magma
                | Self::CobbledMagma
                | Self::Mantle
                | Self::CobbledMantle
                | Self::Marble
                | Self::CobbledMarble
                | Self::GeyseriteRed
                | Self::GeyseriteWhite
                | Self::GeyseriteYellow
                | Self::Obsidian
        ) {
            return 2;
        }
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
        if self.is_grass_soil() {
            return NaturalRotationMode::Isotropic;
        }
        if matches!(
            self,
            Self::SeagrassSand | Self::LoamTilled | Self::PeatTilled | Self::SiltTilled
        ) {
            return NaturalRotationMode::SoilSide;
        }
        let id = self as u16;
        if (id >= Self::CalicheCoarse as u16 && id <= Self::Terracotta as u16)
            || (id >= Self::Andesite as u16 && id <= Self::Obsidian as u16)
            || (id >= Self::OreCoal as u16 && id <= Self::OreZinc as u16)
            || self == Self::SoilDriedMud
        {
            return NaturalRotationMode::Isotropic;
        }
        NaturalRotationMode::None
    }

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
            Self::BanyanLeaves => [0.32, 0.86, 0.26, 1.0],
            Self::Grass | Self::DropGrassClump => [0.55, 0.94, 0.42, 1.0],
            Self::VegeLeafLitter => [0.74, 0.56, 0.30, 1.0],
            Self::AquaDwarfLilyPad => [0.49, 0.62, 0.32, 1.0],
            Self::AquaAlgae => [0.49, 0.70, 0.31, 1.0],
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
        )
    }

    pub fn fallback_color(self) -> [u8; 4] {
        match self {
            Self::Air | Self::Occupied | Self::WaterOccupied => [0, 0, 0, 0],
            Self::LiquidWater | Self::LiquidSpringWater => [60, 140, 220, 255],
            Self::LiquidLava
            | Self::LiquidCoreMagma
            | Self::LiquidMolten
            | Self::Magma
            | Self::CobbledMagma => [230, 100, 20, 255],
            Self::LiquidAcid => [120, 230, 40, 255],
            Self::LiquidBlood => [180, 20, 20, 255],
            Self::LiquidMilk => [246, 242, 232, 255],
            Self::LiquidOoze => [130, 50, 160, 255],
            Self::LiquidSludge => [70, 80, 50, 255],
            Self::LiquidTar => [25, 25, 30, 255],
            Self::Snow | Self::PathSnowy => [245, 248, 252, 255],
            Self::FrostBlackIce => [32, 42, 56, 255],
            Self::FrostBlueIce => [120, 180, 240, 255],
            Self::FrostIce | Self::FrostIcePacked => [180, 215, 245, 255],
            Self::DecoGlass => [215, 232, 242, 255],
            Self::DecoGlassTinted => [24, 27, 38, 255],
            Self::DecoGlassBlue => [70, 122, 192, 255],
            Self::DecoGlassGreen => [86, 162, 74, 255],
            Self::DecoGlassOrange => [216, 126, 48, 255],
            Self::DecoGlassPink => [210, 112, 158, 255],
            Self::DecoGlassPurple => [136, 86, 196, 255],
            Self::DecoGlassRed => [194, 66, 62, 255],
            Self::DecoGlassYellow => [224, 186, 64, 255],
            Self::DecoGlassWhite => [232, 238, 245, 255],
            Self::DecoGlassBlack => [46, 48, 56, 255],
            Self::Grass => [110, 160, 65, 255],
            Self::NullBlockPrototypeBlack => [22, 22, 26, 255],
            Self::NullBlockPrototypeBlue => [55, 110, 215, 255],
            Self::NullBlockPrototypeGreen => [65, 175, 75, 255],
            Self::NullBlockPrototypeOrange => [225, 130, 45, 255],
            Self::NullBlockPrototypePink => [225, 120, 175, 255],
            Self::NullBlockPrototypePurple => [150, 75, 200, 255],
            Self::NullBlockPrototypeRed => [205, 55, 55, 255],
            Self::NullBlockPrototypeWhite => [238, 238, 242, 255],
            Self::NullBlockPrototypeYellow => [230, 205, 65, 255],
            Self::TundraGrass => [135, 73, 32, 255],
            Self::Moss | Self::MossCarpet => [60, 120, 45, 255],
            Self::ArcticMoss | Self::ArcticMossCarpet => [118, 128, 68, 255],
            Self::SandCommon | Self::SeagrassSand => [222, 202, 148, 255],
            Self::SandDune => [228, 188, 120, 255],
            Self::SandRed => [194, 102, 62, 255],
            Self::SandWhite => [242, 238, 222, 255],
            Self::ClayBluish => [90, 114, 114, 255],
            Self::ClayReddish => [102, 58, 48, 255],
            Self::Ash => [145, 142, 138, 255],
            Self::GravelRocky => [118, 114, 110, 255],
            Self::Mycelium => [125, 108, 128, 255],
            Self::Terracotta => [162, 92, 68, 255],
            Self::Limestone | Self::CobbledLimestone | Self::LimestoneBricks => {
                [205, 195, 165, 255]
            }
            Self::Granite | Self::CobbledGranite | Self::GraniteBricks => [175, 138, 130, 255],
            Self::Andesite | Self::CobbledAndesite | Self::AndesiteBricks => [135, 138, 142, 255],
            Self::Argillite | Self::CobbledArgillite | Self::ArgilliteBricks => [125, 78, 68, 255],
            Self::Basalt | Self::CobbledBasalt | Self::BasaltBricks => [50, 48, 52, 255],
            Self::Gabbro | Self::CobbledGabbro | Self::GabbroBricks => [45, 52, 50, 255],
            Self::Karst | Self::CobbledKarst | Self::KarstBricks => [130, 125, 120, 255],
            Self::Marble | Self::CobbledMarble | Self::MarbleBricks => [225, 228, 232, 255],
            Self::Mantle | Self::CobbledMantle | Self::Obsidian => [24, 20, 32, 255],
            _ if self.is_leaves_const() => [75, 140, 45, 255],
            _ if self.is_wood_block() => [140, 105, 65, 255],
            Self::HoneyBlock => [235, 175, 42, 255],
            _ => [130, 120, 110, 255],
        }
    }

    pub fn light_color(self) -> Color {
        match self {
            Self::LampWarm | Self::TorchWarm | Self::Campfire => Color::srgb(1.0, 0.82, 0.42),
            Self::DecoIronLantern => Color::srgb(1.0, 0.78, 0.36),
            Self::LampCold | Self::TorchCold => Color::srgb(0.85, 0.94, 1.0),
            Self::TorchFire | Self::ElementFire | Self::CandleLit | Self::CandleHolderLit => {
                Color::srgb(1.0, 0.65, 0.25)
            }
            Self::ElementBlueFire => Color::srgb(0.25, 0.55, 1.0),
            Self::ElementGreenFire => Color::srgb(0.25, 1.0, 0.35),
            Self::ElementPurpleFire => Color::srgb(0.75, 0.30, 1.0),
            Self::LampRed | Self::TorchRed => Color::srgb(1.0, 0.25, 0.25),
            Self::LampGreen | Self::TorchGreen => Color::srgb(0.25, 1.0, 0.25),
            Self::LampBlue | Self::TorchBlue => Color::srgb(0.25, 0.50, 1.0),
            Self::LiquidLava | Self::LiquidCoreMagma | Self::LiquidMolten => {
                Color::srgb(1.0, 0.45, 0.15)
            }
            Self::GeothermalVent => Color::srgb(1.0, 0.55, 0.20),
            Self::AquaSeaPickle => Color::srgb(0.45, 0.95, 0.78),
            _ => Color::WHITE,
        }
    }
}
