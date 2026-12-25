use super::{data::VOXEL_DATA, voxel::Voxel};
use crate::world::chunk::MAX_VOXEL_TYPES;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArmorSlotKind {
    Helmet,
    Chestplate,
    Leggings,
    Boots,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ArmorAudioMaterial {
    Leather,
    Chain,
    Copper,
    Iron,
    Gold,
    Diamond,
    Tungsten,
}

pub const FLAG_EMPTY: u16 = 1 << 0;
pub const FLAG_WATER: u16 = 1 << 1;
pub const FLAG_FLUID: u16 = 1 << 2;
pub const FLAG_COLLIDABLE: u16 = 1 << 3;
pub const FLAG_TORCH: u16 = 1 << 4;
pub const FLAG_TRANSPARENT: u16 = 1 << 6;
pub const FLAG_LEAVES: u16 = 1 << 7;
pub const FLAG_SOLID_OPAQUE: u16 = 1 << 8;
pub const FLAG_LIGHT: u16 = 1 << 9;
pub const FLAG_POINT_LIGHT: u16 = 1 << 10;
pub const FLAG_CROSS_BILLBOARD: u16 = 1 << 11;

#[derive(Clone, Copy)]
struct VoxelProps {
    flags: u16,
    max_fluid_spread: u8,
}

const fn compute_voxel_props(v: Voxel) -> VoxelProps {
    let mut flags = 0u16;
    let id = v as u16;

    if id == 0 {
        flags |= FLAG_EMPTY;
    }

    if matches!(
        v,
        Voxel::WaterOccupied | Voxel::LiquidWater | Voxel::LiquidSpringWater
    ) {
        flags |= FLAG_WATER;
    }

    if matches!(
        v,
        Voxel::WaterOccupied
            | Voxel::LiquidAcid
            | Voxel::LiquidBlood
            | Voxel::LiquidCoreMagma
            | Voxel::LiquidLava
            | Voxel::LiquidMilk
            | Voxel::LiquidMolten
            | Voxel::LiquidOoze
            | Voxel::LiquidSludge
            | Voxel::LiquidSpringWater
            | Voxel::LiquidTar
            | Voxel::LiquidWater
    ) {
        flags |= FLAG_FLUID;
    }

    if v.is_torch_const() {
        flags |= FLAG_TORCH;
    }

    if v.is_cross_billboard_const() {
        flags |= FLAG_CROSS_BILLBOARD;
    }

    if v.is_transparent_const() {
        flags |= FLAG_TRANSPARENT;
    }

    if v.is_leaves_const() {
        flags |= FLAG_LEAVES;
    }

    let is_empty = (flags & FLAG_EMPTY) != 0;
    let is_fluid = (flags & FLAG_FLUID) != 0;
    let is_torch = (flags & FLAG_TORCH) != 0;
    let is_occupied = matches!(id, 1 | 2);

    let is_collidable = (!is_empty
        && !is_fluid
        && !is_torch
        && (flags & FLAG_CROSS_BILLBOARD) == 0
        && !v.is_mushroom_const()
        && !v.is_flat_pad_const()
        && !v.is_carpet()
        && !v.is_wall_decal_const()
        && !v.is_stick_pile()
        && !v.is_coral_fan_const()
        && !matches!(
            v,
            Voxel::DecoBook
            | Voxel::DecoBookOpen
                | Voxel::DecoExplosive
                | Voxel::CobwebArch
                | Voxel::CobwebFloor
                | Voxel::CobwebHanging
                | Voxel::CobwebHangingBody
                | Voxel::PrefabVoid
        )
        && !is_occupied
        && !v.is_inventory_only_item())
        || v.is_crystal_cluster_const()
        || v.is_rubble_const()
        || v.is_cocoa_pod()
        || v.is_hanging_fruit()
        || matches!(
            v,
            Voxel::LilyPad
                | Voxel::VictoriaAmazonica
                | Voxel::WildSugarCaneBody
                | Voxel::WildSugarCaneTip
        );
    if is_collidable {
        flags |= FLAG_COLLIDABLE;
    }

    let is_solid_opaque = !is_empty
        && !is_fluid
        && (flags & FLAG_LEAVES) == 0
        && (flags & FLAG_TRANSPARENT) == 0
        && !is_torch
        && (flags & FLAG_CROSS_BILLBOARD) == 0
        && !v.is_pebble_const()
        && !v.is_rubble_const()
        && !v.is_speleothem_const()
        && !v.is_stick_pile()
        && !v.is_cocoa_pod()
        && !v.is_hanging_fruit()
        && !v.is_campfire()
        && !v.is_carpet()
        && !v.is_flat_pad_const()
        && !v.is_wall_decal_const()
        && !v.is_mushroom_const()
        && !v.is_bamboo_const()
        && !v.is_coral_fan_const()
        && !v.is_inventory_only_item()
        && !matches!(
            v,
            Voxel::WildCactus
                | Voxel::FlowerPot
                | Voxel::CeramicPot
                | Voxel::DecoBook
                | Voxel::DecoBookOpen
                | Voxel::DecoBucketCeramic
                | Voxel::DecoBucketIron
                | Voxel::DecoBucketWood
                | Voxel::DecoExplosive
                | Voxel::CobwebArch
                | Voxel::CobwebFloor
                | Voxel::CobwebHanging
                | Voxel::CobwebHangingBody
                | Voxel::Globe
                | Voxel::Candle
                | Voxel::CandleLit
                | Voxel::CandleHolder
                | Voxel::CandleHolderLit
                | Voxel::DecoIronChain
                | Voxel::DecoIronLantern
                | Voxel::DecoGravestone
                | Voxel::MangroveRoots
                | Voxel::Bookshelf
                | Voxel::BookshelfEmpty
                | Voxel::BirdNest
                | Voxel::HayNest
                | Voxel::Barrel
                | Voxel::Tnt
                | Voxel::CrateEmpty
                | Voxel::CrateBeetroot
                | Voxel::CrateCabbage
                | Voxel::CrateCarrot
                | Voxel::CrateOnion
                | Voxel::CratePotato
                | Voxel::CrateTomato
        )
        && !is_occupied;

    if is_solid_opaque {
        flags |= FLAG_SOLID_OPAQUE;
    }

    if v.is_point_light_const() {
        flags |= FLAG_POINT_LIGHT;
    }

    if v.is_light_const() {
        flags |= FLAG_LIGHT;
    }

    let max_fluid_spread = match v {
        Voxel::WaterOccupied | Voxel::LiquidWater | Voxel::LiquidSpringWater => 8,
        Voxel::LiquidAcid => 5,
        Voxel::LiquidMilk => 6,
        Voxel::LiquidBlood => 4,
        Voxel::LiquidCoreMagma
        | Voxel::LiquidLava
        | Voxel::LiquidMolten
        | Voxel::LiquidOoze
        | Voxel::LiquidSludge => 3,
        Voxel::LiquidTar => 2,
        _ => 0,
    };

    VoxelProps {
        flags,
        max_fluid_spread,
    }
}

const fn init_voxel_properties() -> [VoxelProps; MAX_VOXEL_TYPES] {
    let mut table = [VoxelProps {
        flags: 0,
        max_fluid_spread: 0,
    }; MAX_VOXEL_TYPES];

    const MAX_ID: usize = Voxel::ALL[Voxel::ALL.len() - 1] as usize;
    let mut idx = 0;
    while idx <= MAX_ID {
        if let Some(v) = Voxel::from_u16(idx as u16) {
            table[idx] = compute_voxel_props(v);
        }
        idx += 1;
    }

    table
}

static VOXEL_PROPS: [VoxelProps; MAX_VOXEL_TYPES] = init_voxel_properties();

impl Voxel {
    #[inline(always)]
    pub const fn is_torch_const(self) -> bool {
        matches!(
            self,
            Self::TorchBlue
                | Self::TorchCold
                | Self::TorchFire
                | Self::TorchGreen
                | Self::TorchRed
                | Self::TorchWarm
        )
    }

    #[inline(always)]
    pub const fn is_pebble_const(self) -> bool {
        matches!(
            self,
            Self::AndesitePebble
                | Self::ArgillitePebble
                | Self::BasaltPebble
                | Self::GabbroPebble
                | Self::GranitePebble
                | Self::KarstPebble
                | Self::LimestonePebble
                | Self::MarblePebble
        )
    }

    #[inline(always)]
    pub const fn is_speleothem_const(self) -> bool {
        matches!(
            self,
            Self::AndesiteSpike
                | Self::ArgilliteSpike
                | Self::BasaltSpike
                | Self::GabbroSpike
                | Self::GraniteSpike
                | Self::KarstSpike
                | Self::LimestoneSpike
                | Self::MarbleSpike
        )
    }

    #[inline(always)]
    pub const fn is_rubble_const(self) -> bool {
        matches!(
            self,
            Self::AndesiteRubble
                | Self::ArgilliteRubble
                | Self::BasaltRubble
                | Self::GabbroRubble
                | Self::GraniteRubble
                | Self::KarstRubble
                | Self::LimestoneRubble
                | Self::MarbleRubble
        )
    }

    #[inline(always)]
    pub const fn is_bamboo_const(self) -> bool {
        matches!(self, Self::WildBambooStalk)
    }

    #[inline(always)]
    pub const fn is_point_light_const(self) -> bool {
        matches!(
            self,
            Self::GeothermalVent
                | Self::LampWarm
                | Self::LampCold
                | Self::LampBlue
                | Self::LampGreen
                | Self::LampRed
                | Self::TorchBlue
                | Self::TorchCold
                | Self::TorchFire
                | Self::TorchGreen
                | Self::TorchRed
                | Self::TorchWarm
                | Self::Campfire
                | Self::CandleLit
                | Self::CandleHolderLit
                | Self::DecoIronLantern
        )
    }

    #[inline(always)]
    pub const fn emission_level(self) -> u8 {
        match self {
            Self::ElementFire
            | Self::ElementBlueFire
            | Self::ElementGreenFire
            | Self::ElementPurpleFire => 15,
            Self::LampWarm
            | Self::LampCold
            | Self::LampBlue
            | Self::LampGreen
            | Self::LampRed
            | Self::Campfire
            | Self::LiquidLava
            | Self::LiquidCoreMagma
            | Self::LiquidMolten
            | Self::DecoIronLantern => 15,
            Self::TorchBlue
            | Self::TorchCold
            | Self::TorchFire
            | Self::TorchGreen
            | Self::TorchRed
            | Self::TorchWarm => 14,
            Self::CandleLit | Self::CandleHolderLit => 12,
            Self::GeothermalVent => 12,
            _ => 0,
        }
    }

    #[inline(always)]
    pub const fn is_leaves_const(self) -> bool {
        matches!(
            self,
            Self::AcaciaLeaves
                | Self::AcaciaLeavesDead
                | Self::BirchLeaves
                | Self::BirchLeavesDead
                | Self::CherryLeaves
                | Self::CherryLeavesDead
                | Self::MahoganyLeaves
                | Self::MahoganyLeavesDead
                | Self::MangroveLeaves
                | Self::MangroveLeavesDead
                | Self::MapleLeavesOrange
                | Self::MapleLeavesRed
                | Self::MapleLeavesYellow
                | Self::MapleLeavesDead
                | Self::OakLeaves
                | Self::OakLeavesDead
                | Self::PalmLeaves
                | Self::PalmLeavesDead
                | Self::PineLeaves
                | Self::PineLeavesDead
                | Self::WillowLeaves
                | Self::WillowLeavesDead
                | Self::YewLeaves
                | Self::YewLeavesDead
        )
    }

    #[inline(always)]
    pub const fn is_tundra_grass(self) -> bool {
        matches!(self, Self::TundraGrass)
    }

    #[inline(always)]
    pub const fn has_grass_turf(self) -> bool {
        matches!(self, Self::Grass | Self::TundraGrass)
    }

    #[inline(always)]
    pub const fn is_flat_pad_const(self) -> bool {
        matches!(
            self,
            Self::Duckweed
                | Self::LilyPad
                | Self::VictoriaAmazonica
                | Self::WaterLiliesPink
                | Self::WaterLiliesWhite
                | Self::WaterLiliesYellow
                | Self::AquaConferva
                | Self::VegeLeafLitter
        )
    }

    #[inline(always)]
    pub const fn is_wall_decal_const(self) -> bool {
        matches!(self, Self::VegeVines | Self::VegeMossVines)
    }

    #[inline(always)]
    pub const fn is_petal_carpet(self) -> bool {
        false
    }

    #[inline(always)]
    pub const fn is_crystal_solid_block_const(self) -> bool {
        matches!(
            self,
            Self::CrystalAmethystSolid
                | Self::CrystalAquamarineSolid
                | Self::CrystalCitrineSolid
                | Self::CrystalQuartzSolid
        )
    }

    #[inline(always)]
    pub const fn is_fluid_opaque_const(self) -> bool {
        matches!(
            self,
            Self::LiquidLava
                | Self::LiquidCoreMagma
                | Self::LiquidMolten
                | Self::LiquidTar
                | Self::LiquidSludge
                | Self::LiquidBlood
                | Self::LiquidMilk
                | Self::LiquidOoze
        )
    }

    #[inline(always)]
    pub const fn is_fluid_transparent_const(self) -> bool {
        matches!(
            self,
            Self::LiquidWater | Self::WaterOccupied | Self::LiquidSpringWater | Self::LiquidAcid
        )
    }

    #[inline(always)]
    pub const fn is_crystal_cluster_const(self) -> bool {
        matches!(
            self,
            Self::CrystalAmethystCluster
                | Self::CrystalAmethystGlinted
                | Self::CrystalAquamarineCluster
                | Self::CrystalAquamarineGlinted
                | Self::CrystalCitrineCluster
                | Self::CrystalCitrineGlinted
                | Self::CrystalQuartzCluster
                | Self::CrystalQuartzGlinted
        )
    }

    #[inline(always)]
    pub const fn is_crop_billboard(self) -> bool {
        let id = self as u16;
        (id >= Self::CropCocoaStage0 as u16 && id <= Self::CropWheatStage3 as u16)
            || (id >= Self::WildSugarCaneBody as u16 && id <= Self::WildWheat as u16)
    }

    #[inline(always)]
    pub const fn is_crop_stage(self) -> bool {
        let id = self as u16;
        id >= Self::CropCocoaStage0 as u16 && id <= Self::CropWheatStage3 as u16
    }

    #[inline(always)]
    pub const fn is_inventory_only_item(self) -> bool {
        let id = self as u16;
        (id >= Self::CraftArrow as u16 && id <= Self::ToolWoodenSword as u16)
            || (id >= Self::FoodApple as u16 && id <= Self::FoodDrinkPearJuice as u16)
            || (id >= Self::CraftAlchemyPaper as u16 && id <= Self::ToolWandQuartz as u16)
    }

    #[inline(always)]
    pub const fn is_tool(self) -> bool {
        let id = self as u16;
        (id >= Self::ToolBucketCeramicBlood as u16 && id <= Self::ToolWoodenSword as u16)
            || (id >= Self::ToolPaintBrushBlack as u16 && id <= Self::ToolWandQuartz as u16)
    }

    #[inline(always)]
    pub const fn armor_slot(self) -> Option<ArmorSlotKind> {
        match self {
            Self::EquipCopperHelmet | Self::EquipIronHelmet => Some(ArmorSlotKind::Helmet),
            Self::EquipCopperChestplate | Self::EquipIronChestplate => {
                Some(ArmorSlotKind::Chestplate)
            }
            Self::EquipCopperLeggings | Self::EquipIronLeggings => Some(ArmorSlotKind::Leggings),
            Self::EquipCopperBoots | Self::EquipIronBoots => Some(ArmorSlotKind::Boots),
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn armor_defense(self) -> u16 {
        match self {
            Self::EquipCopperHelmet => 2,
            Self::EquipCopperChestplate => 4,
            Self::EquipCopperLeggings => 3,
            Self::EquipCopperBoots => 2,
            Self::EquipCopperGloves => 1,
            Self::EquipIronHelmet => 3,
            Self::EquipIronChestplate => 6,
            Self::EquipIronLeggings => 5,
            Self::EquipIronBoots => 3,
            Self::EquipIronGloves => 2,
            _ => 0,
        }
    }

    #[inline(always)]
    pub const fn armor_audio_material(self) -> Option<ArmorAudioMaterial> {
        match self {
            Self::EquipCopperHelmet
            | Self::EquipCopperChestplate
            | Self::EquipCopperLeggings
            | Self::EquipCopperBoots
            | Self::EquipCopperGloves
            | Self::EquipRingCopper
            | Self::EquipNecklaceCopper => Some(ArmorAudioMaterial::Copper),
            Self::EquipIronHelmet
            | Self::EquipIronChestplate
            | Self::EquipIronLeggings
            | Self::EquipIronBoots
            | Self::EquipIronGloves
            | Self::EquipRingIron
            | Self::EquipNecklaceIron => Some(ArmorAudioMaterial::Iron),
            Self::EquipRingGold | Self::EquipNecklaceGold => Some(ArmorAudioMaterial::Gold),
            Self::EquipRingTungsten | Self::EquipNecklaceTungsten => {
                Some(ArmorAudioMaterial::Tungsten)
            }
            Self::EquipRingSilver
            | Self::EquipRingZinc
            | Self::EquipNecklaceSilver
            | Self::EquipNecklaceZinc => Some(ArmorAudioMaterial::Chain),
            Self::EquipRingDiamond
            | Self::EquipRingEmerald
            | Self::EquipRingJade
            | Self::EquipRingRuby
            | Self::EquipRingSapphire
            | Self::EquipRingTopaz
            | Self::EquipNecklaceDiamond
            | Self::EquipNecklaceEmerald
            | Self::EquipNecklaceJade
            | Self::EquipNecklaceRuby
            | Self::EquipNecklaceSapphire
            | Self::EquipNecklaceTopaz => Some(ArmorAudioMaterial::Diamond),
            Self::EquipQuiver | Self::EquipQuiverEmpty => Some(ArmorAudioMaterial::Leather),
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn max_stack_size(self) -> u16 {
        if self.is_tool()
            || matches!(self, Self::EquipQuiver | Self::EquipQuiverEmpty)
            || self.is_ring()
            || self.is_necklace()
            || self.is_gloves()
            || self.armor_slot().is_some()
        {
            1
        } else {
            64
        }
    }

    pub fn is_shearable_vegetation(self) -> bool {
        let id = self.id();
        (id.starts_with("vege_") && self != Voxel::VegeLeafLitter) || self.is_carpet()
    }

    pub fn base_break_time_secs(self) -> f32 {
        if matches!(self, Self::Mantle | Self::CobbledMantle) {
            return f32::INFINITY;
        }
        let id = self.id();
        if self.is_torch()
            || self.is_flora_billboard()
            || self.is_crop_billboard()
            || self.is_carpet()
            || self == Self::ElementFire
            || self == Self::ElementBlueFire
            || self == Self::ElementGreenFire
            || self == Self::ElementPurpleFire
            || self == Self::VegeLeafLitter
            || self == Self::StickPile
            || self.is_mushroom_const()
            || self.is_pebble_const()
        {
            return 0.15;
        }
        if self.is_leaves_const() || matches!(self, Self::Snow | Self::PathSnowy) {
            return 0.45;
        }
        if id.starts_with("soil_") || id.starts_with("deco_path_") {
            return 1.05;
        }
        if id.starts_with("tree_") || id.starts_with("util_") || self.is_campfire() {
            return 1.65;
        }
        if id.starts_with("ore_") || id.starts_with("crystal_") || self == Self::Obsidian {
            return 3.40;
        }
        if id.starts_with("rock_") || id.starts_with("deco_") || id.starts_with("liquid_frost_") {
            return 2.40;
        }
        1.0
    }

    pub fn tool_speed_multiplier(self, held: Option<Voxel>) -> f32 {
        let id = self.id();
        let is_rock_like = id.starts_with("rock_")
            || id.starts_with("ore_")
            || id.starts_with("crystal_")
            || id.starts_with("liquid_frost_");
        let is_wood_like = id.starts_with("tree_") || id.starts_with("util_") || self.is_campfire();
        let is_soil_like = id.starts_with("soil_") || id.starts_with("deco_path_");
        let is_crop_or_leaf = self.is_crop_billboard() || self.is_leaves_const() || id.starts_with("wild_");
        let is_organic = id.starts_with("organic_") || id.starts_with("nest_");

        match held {
            Some(Self::ToolCopperPickaxe | Self::ToolIronPickaxe) if is_rock_like => 3.4,
            Some(Self::ToolCopperAxe | Self::ToolIronAxe) if is_wood_like => 3.4,
            Some(Self::ToolCopperShovel | Self::ToolIronShovel) if is_soil_like => 2.2,
            Some(Self::ToolCopperHoe | Self::ToolIronHoe) if is_crop_or_leaf => 3.4,
            Some(Self::ToolCopperShears | Self::ToolIronShears)
                if self.is_shearable_vegetation() || self.is_leaves_const() =>
            {
                4.0
            }
            Some(Self::ToolCopperKnife | Self::ToolIronKnife)
                if is_organic || self.is_shearable_vegetation() =>
            {
                3.0
            }
            Some(Self::ToolCopperHammer | Self::ToolIronHammer)
                if is_rock_like || id.starts_with("deco_") =>
            {
                2.6
            }
            _ => if is_rock_like { 0.45 } else { 1.0 },
        }
    }

    #[inline(always)]
    pub const fn is_flora_billboard(self) -> bool {
        let id = self as u16;
        ((id >= Self::VegeArcticMossHangingBody as u16 && id <= Self::VegeWildgrass as u16)
            || matches!(self, Self::VegeHangingVinesTip | Self::VegeHangingVinesBody))
            && !self.is_flat_pad_const()
            && !self.is_wall_decal_const()
    }

    #[inline(always)]
    pub const fn is_mushroom_const(self) -> bool {
        matches!(
            self,
            Self::MushroomAmanita
                | Self::MushroomField
                | Self::MushroomIndigo
                | Self::MushroomPorcini
        )
    }

    #[inline(always)]
    pub const fn is_cross_billboard_const(self) -> bool {
        self.is_flora_billboard()
            || self.is_crop_billboard()
            || self.is_crystal_cluster_const()
            || self.is_marine_flora_const()
            || self.is_coral_plant_const()
            || matches!(
                self,
                Self::ElementFire
                    | Self::ElementBlueFire
                    | Self::ElementGreenFire
                    | Self::ElementPurpleFire
                    | Self::Cobweb
                    | Self::CobwebHanging
                    | Self::CobwebHangingBody
                    | Self::WildBambooSapling
                    | Self::AcaciaBranch
                    | Self::BirchBranch
                    | Self::CherryBranch
                    | Self::MahoganyBranch
                    | Self::MangroveBranch
                    | Self::MapleBranch
                    | Self::OakBranch
                    | Self::PalmBranch
                    | Self::PineBranch
                    | Self::WillowBranch
                    | Self::YewBranch
                    | Self::CharredBranch
                    | Self::RootswoodBranch
                    | Self::AcaciaSapling
                    | Self::BirchSapling
                    | Self::CherrySapling
                    | Self::MahoganySapling
                    | Self::MangroveSapling
                    | Self::MapleSapling
                    | Self::OakSapling
                    | Self::PalmSapling
                    | Self::PineSapling
                    | Self::WillowSapling
                    | Self::YewSapling
            )
    }

    #[inline(always)]
    pub const fn is_coral_plant_const(self) -> bool {
        matches!(
            self,
            Self::CoralBrain
                | Self::CoralBubble
                | Self::CoralFire
                | Self::CoralHorn
                | Self::CoralStaghorn
                | Self::CoralSun
                | Self::CoralThorn
                | Self::CoralTube
        )
    }

    #[inline(always)]
    pub const fn is_coral_fan_const(self) -> bool {
        matches!(
            self,
            Self::CoralBrainFan
                | Self::CoralBubbleFan
                | Self::CoralFireFan
                | Self::CoralHornFan
                | Self::CoralStaghornFan
                | Self::CoralSunFan
                | Self::CoralThornFan
                | Self::CoralTubeFan
        )
    }

    #[inline(always)]
    pub const fn is_marine_flora_const(self) -> bool {
        matches!(
            self,
            Self::AlgaeBullwhip
                | Self::AlgaeBullwhipPlant
                | Self::AlgaeDelesseria
                | Self::AlgaeDelesseriaPlant
                | Self::AlgaeKelp
                | Self::AlgaeKelpPlant
                | Self::AlgaeSargassum
                | Self::AlgaeSargassumPlant
                | Self::Seagrass
                | Self::SeagrassBody
                | Self::SeagrassTip
                | Self::Seaweed
        )
    }

    #[inline(always)]
    pub const fn is_slime_const(self) -> bool {
        matches!(self, Self::SlimeBlue | Self::SlimeGreen | Self::SlimeRed)
    }

    #[inline(always)]
    pub const fn is_transparent_const(self) -> bool {
        matches!(
            self,
            Self::WaterOccupied
                | Self::LiquidSpringWater
                | Self::LiquidWater
                | Self::FrostIce
                | Self::PrefabVoid
        )
    }

    #[inline(always)]
    pub const fn is_light_const(self) -> bool {
        matches!(
            self,
            Self::ElementFire
                | Self::ElementBlueFire
                | Self::ElementGreenFire
                | Self::ElementPurpleFire
                | Self::LiquidLava
                | Self::LiquidCoreMagma
                | Self::LiquidMolten
                | Self::LampWarm
                | Self::LampCold
                | Self::LampBlue
                | Self::LampGreen
                | Self::LampRed
                | Self::TorchBlue
                | Self::TorchCold
                | Self::TorchFire
                | Self::TorchGreen
                | Self::TorchRed
                | Self::TorchWarm
                | Self::Campfire
                | Self::CandleLit
                | Self::CandleHolderLit
                | Self::DecoIronLantern
        )
    }
}

impl Voxel {
    #[inline(always)]
    pub fn is_empty(self) -> bool {
        (VOXEL_PROPS[self as usize].flags & FLAG_EMPTY) != 0
    }

    #[inline(always)]
    pub fn is_water(self) -> bool {
        (VOXEL_PROPS[self as usize].flags & FLAG_WATER) != 0
    }

    #[inline(always)]
    pub fn is_fluid(self) -> bool {
        (VOXEL_PROPS[self as usize].flags & FLAG_FLUID) != 0
    }

    #[inline(always)]
    pub fn is_fluid_opaque(self) -> bool {
        self.is_fluid_opaque_const()
    }

    #[inline(always)]
    pub fn is_fluid_transparent(self) -> bool {
        self.is_fluid_transparent_const()
    }

    #[inline(always)]
    pub fn max_fluid_spread(self) -> u8 {
        VOXEL_PROPS[self as usize].max_fluid_spread
    }

    #[inline(always)]
    pub fn is_collidable(self) -> bool {
        (VOXEL_PROPS[self as usize].flags & FLAG_COLLIDABLE) != 0
    }

    #[inline(always)]
    pub fn is_torch(self) -> bool {
        (VOXEL_PROPS[self as usize].flags & FLAG_TORCH) != 0
    }

    #[inline(always)]
    pub fn is_cross_billboard(self) -> bool {
        (VOXEL_PROPS[self as usize].flags & FLAG_CROSS_BILLBOARD) != 0
    }

    #[inline(always)]
    pub fn is_pebble(self) -> bool {
        self.is_pebble_const()
    }

    #[inline(always)]
    pub fn is_bamboo(self) -> bool {
        self.is_bamboo_const()
    }

    #[inline(always)]
    pub fn is_rubble(self) -> bool {
        self.is_rubble_const()
    }

    #[inline(always)]
    pub fn is_speleothem(self) -> bool {
        self.is_speleothem_const()
    }

    #[inline(always)]
    pub fn is_crystal_solid_block(self) -> bool {
        self.is_crystal_solid_block_const()
    }

    #[inline(always)]
    pub fn is_crystal_cluster(self) -> bool {
        self.is_crystal_cluster_const()
    }

    #[inline(always)]
    pub fn has_custom_mesh(self) -> bool {
        (VOXEL_PROPS[self as usize].flags & (FLAG_TORCH | FLAG_CROSS_BILLBOARD)) != 0
            || self.is_leaves_const()
            || self.is_pebble_const()
            || self.is_rubble_const()
            || self.is_speleothem_const()
            || self.is_bamboo()
            || self.is_stick_pile()
            || self.is_cocoa_pod()
            || self.is_hanging_fruit()
            || self.is_campfire()
            || self.is_mushroom_const()
            || self.is_coral_fan_const()
            || matches!(
                self,
                Self::FlowerPot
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
                    | Self::DecoIronChain
                    | Self::DecoIronLantern
                    | Self::DecoGravestone
                    | Self::Bookshelf
                    | Self::BookshelfEmpty
                    | Self::BirdNest
                    | Self::HayNest
                    | Self::Barrel
                    | Self::Tnt
                    | Self::CrateEmpty
                    | Self::CrateBeetroot
                    | Self::CrateCabbage
                    | Self::CrateCarrot
                    | Self::CrateOnion
                    | Self::CratePotato
                    | Self::CrateTomato
            )
    }

    #[inline(always)]
    pub fn is_mushroom(self) -> bool {
        self.is_mushroom_const()
    }

    #[inline(always)]
    pub fn is_coral_plant(self) -> bool {
        self.is_coral_plant_const()
    }

    #[inline(always)]
    pub fn is_coral_fan(self) -> bool {
        self.is_coral_fan_const()
    }

    #[inline(always)]
    pub fn is_marine_flora(self) -> bool {
        self.is_marine_flora_const()
    }

    #[inline(always)]
    pub fn is_hanging_flora(self) -> bool {
        matches!(
            self,
            Self::VegeArcticMossHangingBody
                | Self::VegeArcticMossHangingTip
                | Self::VegeHangingCaveVinesBody
                | Self::VegeHangingCaveVinesTip
                | Self::VegeHangingRootsBody
                | Self::VegeHangingRootsTip
                | Self::VegeMossHangingBody
                | Self::VegeMossHangingTip
                | Self::VegeMossVines
                | Self::VegeVines
                | Self::VegeHangingVinesBody
                | Self::VegeHangingVinesTip
                | Self::CobwebHanging
                | Self::CobwebHangingBody
                | Self::CobwebArch
        )
    }

    #[inline(always)]
    pub fn requires_floor_support(self) -> bool {
        self.is_pebble()
            || self.is_rubble()
            || self.is_stick_pile()
            || self.is_mushroom()
            || self.is_marine_flora()
            || self.is_crop_billboard()
            || self.is_leaf_litter()
            || self.is_carpet()
            || self == Self::WildBambooSapling
            || self == Self::CobwebFloor
            || (self.is_flora_billboard() && !self.is_hanging_flora() && self != Self::VegeRootlet)
    }

    #[inline(always)]
    pub fn is_sandy_soil(self) -> bool {
        matches!(
            self,
            Self::SandCommon
                | Self::SeagrassSand
                | Self::SandDune
                | Self::SandRed
                | Self::SandWhite
                | Self::GravelSandy
                | Self::PathSandy
                | Self::CalicheCoarse
                | Self::CalicheDirt
        )
    }

    #[inline(always)]
    pub fn is_fertile_soil(self) -> bool {
        self.is_grass_soil()
            || matches!(
                self,
                Self::LoamDirt
                    | Self::LoamCoarse
                    | Self::LoamTilled
                    | Self::Mud
                    | Self::PackedMud
                    | Self::Mulch
                    | Self::PeatDirt
                    | Self::PeatCoarse
                    | Self::PeatTilled
                    | Self::SiltDirt
                    | Self::SiltCoarse
                    | Self::SiltTilled
                    | Self::LateriteDirt
                    | Self::LateriteCoarse
                    | Self::CalicheDirt
                    | Self::CalicheCoarse
                    | Self::PermafrostDirt
                    | Self::PermafrostCoarse
                    | Self::PathDirty
                    | Self::GravelDirty
                    | Self::GravelRocky
                    | Self::Ash
                    | Self::Mycelium
                    | Self::ClayBluish
                    | Self::ClayReddish
                    | Self::Moss
                    | Self::ArcticMoss
            )
    }

    pub fn can_be_placed_on_ground(self, ground: Voxel) -> bool {
        if matches!(self, Self::WildCactus | Self::VegeCactusBarrel | Self::VegeCactusPrickly) {
            return ground.is_sandy_soil() || ground == Self::WildCactus;
        }
        let is_ground_flora = self.is_flora_billboard() && !self.is_hanging_flora();
        if is_ground_flora {
            return ground.is_sandy_soil() || ground.is_fertile_soil();
        }
        true
    }

    #[inline(always)]
    pub fn is_transparent(self) -> bool {
        (VOXEL_PROPS[self as usize].flags & FLAG_TRANSPARENT) != 0
    }

    #[inline(always)]
    pub fn is_leaves(self) -> bool {
        (VOXEL_PROPS[self as usize].flags & FLAG_LEAVES) != 0
    }

    #[inline(always)]
    pub fn is_solid_opaque(self) -> bool {
        (VOXEL_PROPS[self as usize].flags & FLAG_SOLID_OPAQUE) != 0
    }

    #[inline(always)]
    pub fn is_light(self) -> bool {
        (VOXEL_PROPS[self as usize].flags & FLAG_LIGHT) != 0
    }

    #[inline(always)]
    pub fn is_point_light_fixture(self) -> bool {
        (VOXEL_PROPS[self as usize].flags & FLAG_POINT_LIGHT) != 0
    }

    #[inline(always)]
    pub fn is_unbreakable(self) -> bool {
        matches!(self, Self::Mantle | Self::CobbledMantle)
    }

    #[inline(always)]
    pub fn id_str(self) -> &'static str {
        let idx = self as usize;
        if idx < VOXEL_DATA.len() {
            VOXEL_DATA[idx].0
        } else {
            ""
        }
    }

    #[inline(always)]
    pub fn label_str(self) -> &'static str {
        let idx = self as usize;
        if idx < VOXEL_DATA.len() {
            VOXEL_DATA[idx].1
        } else {
            ""
        }
    }
}
