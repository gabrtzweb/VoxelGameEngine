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

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct EquipmentStats {
    pub defense: u16,
    pub cold_resist: f32,
    pub heat_resist: f32,
    pub max_health: f32,
    pub max_stamina: f32,
    pub max_mana: f32,
    pub mana_regen: f32,
    pub melee_damage: f32,
}

impl EquipmentStats {
    pub const ZERO: Self = Self {
        defense: 0,
        cold_resist: 0.0,
        heat_resist: 0.0,
        max_health: 0.0,
        max_stamina: 0.0,
        max_mana: 0.0,
        mana_regen: 0.0,
        melee_damage: 0.0,
    };

    #[inline(always)]
    pub const fn def(defense: u16) -> Self {
        Self {
            defense,
            ..Self::ZERO
        }
    }

    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    pub const fn new(
        defense: u16,
        cold_resist: f32,
        heat_resist: f32,
        max_health: f32,
        max_stamina: f32,
        max_mana: f32,
        mana_regen: f32,
        melee_damage: f32,
    ) -> Self {
        Self {
            defense,
            cold_resist,
            heat_resist,
            max_health,
            max_stamina,
            max_mana,
            mana_regen,
            melee_damage,
        }
    }

    #[inline(always)]
    pub const fn is_empty(&self) -> bool {
        self.defense == 0
            && self.cold_resist == 0.0
            && self.heat_resist == 0.0
            && self.max_health == 0.0
            && self.max_stamina == 0.0
            && self.max_mana == 0.0
            && self.mana_regen == 0.0
            && self.melee_damage == 0.0
    }

    #[inline(always)]
    pub fn add_assign(&mut self, other: Self) {
        self.defense = self.defense.saturating_add(other.defense);
        self.cold_resist += other.cold_resist;
        self.heat_resist += other.heat_resist;
        self.max_health += other.max_health;
        self.max_stamina += other.max_stamina;
        self.max_mana += other.max_mana;
        self.mana_regen += other.mana_regen;
        self.melee_damage += other.melee_damage;
    }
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
        && !v.is_connected_sheet_const()
        && !v.is_stick_pile()
        && !v.is_coral_fan_const()
        && !v.is_fan_worm_const()
        && !v.is_palm_skirt_const()
        && !v.is_willow_strands_const()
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
                | Voxel::AquaBarnacles
                | Voxel::AquaSeaUrchin
                | Voxel::AquaSeaPickle
                | Voxel::VegeSedgeGrassBody
                | Voxel::VegeSedgeGrassTip
                | Voxel::PoopPile
        )
        && !is_occupied
        && !v.is_inventory_only_item()
        && !v.is_flower_bed_const())
        || v.is_crystal_cluster_const()
        || v.is_ore_cluster_const()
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
        && !v.is_ore_cluster_const()
        && !v.is_stick_pile()
        && !v.is_cocoa_pod()
        && !v.is_hanging_fruit()
        && !v.is_campfire()
        && !v.is_carpet()
        && !v.is_flat_pad_const()
        && !v.is_wall_decal_const()
        && !v.is_connected_sheet_const()
        && !v.is_mushroom_const()
        && !v.is_bamboo_const()
        && !v.is_coral_fan_const()
        && !v.is_shelf_const()
        && !v.is_fan_worm_const()
        && !v.is_spire_const()
        && !v.is_palm_skirt_const()
        && !v.is_willow_strands_const()
        && !v.is_flower_bed_const()
        && !v.is_inventory_only_item()
        && !matches!(
            v,
            Voxel::WildCactus
                | Voxel::AquaBarnacles
                | Voxel::AquaSeaUrchin
                | Voxel::AquaSeaPickle
                | Voxel::VegeSedgeGrassBody
                | Voxel::VegeSedgeGrassTip
                | Voxel::AquaGiantClam
                | Voxel::PoopPile
                | Voxel::DriftwoodBranch
                | Voxel::FlowerPot
                | Voxel::FlowerPotLarge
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
                | Self::ElementFire
                | Self::ElementBlueFire
                | Self::ElementGreenFire
                | Self::ElementPurpleFire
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
                | Self::AquaSeaPickle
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
            Self::CandleLit | Self::CandleHolderLit | Self::AquaSeaPickle => 12,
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
                | Self::CypressLeaves
                | Self::CypressLeavesDead
                | Self::BanyanLeaves
                | Self::BanyanLeavesDead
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
                | Self::AquaDwarfLilyPad
                | Self::AquaSeaShells
                | Self::AquaDeadAlgae
                | Self::VegeLeafLitter
        )
    }

    #[inline(always)]
    pub const fn is_wall_decal_const(self) -> bool {
        matches!(
            self,
            Self::VegeVines | Self::VegeMossVines | Self::VegeArcticMossVines
        )
    }

    #[inline(always)]
    pub const fn is_connected_sheet_const(self) -> bool {
        matches!(
            self,
            Self::AquaAlgae
                | Self::VegeMossClump
                | Self::VegeArcticMossClump
                | Self::VegeLichen
                | Self::VegeIvy
                | Self::AquaPondweedMat
        )
    }

    #[inline(always)]
    pub const fn is_floor_flower_bed_const(self) -> bool {
        matches!(
            self,
            Self::FlowerPinkPetals | Self::FlowerWildflowers | Self::FlowerForgetMeNot
        )
    }

    #[inline(always)]
    pub const fn is_wall_flower_bed_const(self) -> bool {
        matches!(self, Self::FlowerWallRose | Self::FlowerWallWisteria)
    }

    #[inline(always)]
    pub const fn is_flower_bed_const(self) -> bool {
        self.is_floor_flower_bed_const() || self.is_wall_flower_bed_const()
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
                | Self::CrystalAmethystGlintedSolid
                | Self::CrystalAquamarineSolid
                | Self::CrystalAquamarineGlintedSolid
                | Self::CrystalCitrineSolid
                | Self::CrystalCitrineGlintedSolid
                | Self::CrystalQuartzSolid
                | Self::CrystalQuartzGlintedSolid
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
    pub const fn is_ore_cluster_const(self) -> bool {
        matches!(
            self,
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
                | Self::OreZincCluster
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
            || (id >= Self::CraftAlchemyPaper as u16 && id <= Self::CraftFabricYellow as u16)
            || matches!(
                self,
                Self::DropPearl
                    | Self::DropSandCommonPile
                    | Self::DropSandDunePile
                    | Self::DropSandRedPile
                    | Self::DropSandWhitePile
            )
            || self.is_mob_spawner()
    }

    #[inline(always)]
    pub const fn is_tool(self) -> bool {
        let id = self as u16;
        (id >= Self::ToolBucketCeramicBlood as u16 && id <= Self::ToolWoodenSword as u16)
            || (id >= Self::ToolPaintBrushBlack as u16 && id <= Self::ToolWandQuartz as u16)
            || id == Self::ToolSilverSword as u16
    }

    #[inline(always)]
    pub const fn armor_slot(self) -> Option<ArmorSlotKind> {
        match self {
            Self::EquipCopperHelmet
            | Self::EquipIronHelmet
            | Self::EquipLeatherHelmet
            | Self::EquipSilverHelmet => Some(ArmorSlotKind::Helmet),
            Self::EquipCopperChestplate
            | Self::EquipIronChestplate
            | Self::EquipLeatherChestplate
            | Self::EquipSilverChestplate => Some(ArmorSlotKind::Chestplate),
            Self::EquipCopperLeggings
            | Self::EquipIronLeggings
            | Self::EquipLeatherLeggings
            | Self::EquipSilverLeggings => Some(ArmorSlotKind::Leggings),
            Self::EquipCopperBoots
            | Self::EquipIronBoots
            | Self::EquipLeatherBoots
            | Self::EquipSilverBoots => Some(ArmorSlotKind::Boots),
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn equipment_stats(self) -> EquipmentStats {
        match self {
            // Leather Armor — light defense, strong cold insulation & stamina mobility
            Self::EquipLeatherHelmet => EquipmentStats::new(1, 0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
            Self::EquipLeatherChestplate => {
                EquipmentStats::new(2, 0.10, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0)
            }
            Self::EquipLeatherLeggings => {
                EquipmentStats::new(2, 0.07, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0)
            }
            Self::EquipLeatherBoots => EquipmentStats::new(1, 0.04, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0),
            Self::EquipLeatherGloves => EquipmentStats::new(1, 0.02, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
            // Copper Armor — entry metal set (total 12 defense)
            Self::EquipCopperHelmet => EquipmentStats::def(2),
            Self::EquipCopperChestplate => EquipmentStats::def(4),
            Self::EquipCopperLeggings => EquipmentStats::def(3),
            Self::EquipCopperBoots => EquipmentStats::def(2),
            Self::EquipCopperGloves => EquipmentStats::def(1),
            // Iron Armor — heavy sturdy metal set (total 19 defense)
            Self::EquipIronHelmet => EquipmentStats::def(3),
            Self::EquipIronChestplate => EquipmentStats::def(6),
            Self::EquipIronLeggings => EquipmentStats::def(5),
            Self::EquipIronBoots => EquipmentStats::def(3),
            Self::EquipIronGloves => EquipmentStats::def(2),
            // Silver Armor — balanced high defense + arcane mana affinity (total 17 def, +35 mana, +1.5/s regen)
            Self::EquipSilverHelmet => EquipmentStats::new(3, 0.0, 0.0, 0.0, 0.0, 8.0, 0.3, 0.0),
            Self::EquipSilverChestplate => {
                EquipmentStats::new(5, 0.0, 0.0, 0.0, 0.0, 12.0, 0.5, 0.0)
            }
            Self::EquipSilverLeggings => EquipmentStats::new(4, 0.0, 0.0, 0.0, 0.0, 7.0, 0.3, 0.0),
            Self::EquipSilverBoots => EquipmentStats::new(3, 0.0, 0.0, 0.0, 0.0, 4.0, 0.2, 0.0),
            Self::EquipSilverGloves => EquipmentStats::new(2, 0.0, 0.0, 0.0, 0.0, 4.0, 0.2, 0.0),
            // Cloaks
            Self::EquipCloakWoven
            | Self::EquipCloakWovenBlack
            | Self::EquipCloakWovenBlue
            | Self::EquipCloakWovenGreen
            | Self::EquipCloakWovenOrange
            | Self::EquipCloakWovenPink
            | Self::EquipCloakWovenPurple
            | Self::EquipCloakWovenRed
            | Self::EquipCloakWovenYellow => {
                EquipmentStats::new(1, 0.10, 0.06, 0.0, 0.0, 0.0, 0.0, 0.0)
            }
            Self::EquipCloakFur => EquipmentStats::new(2, 0.32, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0),
            Self::EquipCloakLeaf => EquipmentStats::new(1, 0.04, 0.12, 0.0, 15.0, 0.0, 0.0, 0.0),
            // Necklaces
            Self::EquipNecklaceCopper => EquipmentStats::new(0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 0.0),
            Self::EquipNecklaceZinc => EquipmentStats::new(0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0),
            Self::EquipNecklaceIron => EquipmentStats::new(1, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 0.0),
            Self::EquipNecklaceSilver => EquipmentStats::new(0, 0.0, 0.0, 0.0, 0.0, 12.0, 0.4, 0.0),
            Self::EquipNecklaceGold => EquipmentStats::new(0, 0.0, 0.0, 8.0, 0.0, 8.0, 0.2, 0.0),
            Self::EquipNecklaceTungsten => {
                EquipmentStats::new(2, 0.0, 0.0, 8.0, 0.0, 0.0, 0.0, 0.0)
            }
            Self::EquipNecklaceRuby => EquipmentStats::new(0, 0.0, 0.08, 12.0, 0.0, 0.0, 0.0, 1.5),
            Self::EquipNecklaceSapphire => {
                EquipmentStats::new(0, 0.08, 0.0, 0.0, 0.0, 20.0, 0.6, 0.0)
            }
            Self::EquipNecklaceEmerald => {
                EquipmentStats::new(0, 0.0, 0.0, 10.0, 15.0, 0.0, 0.0, 0.0)
            }
            Self::EquipNecklaceTopaz => {
                EquipmentStats::new(0, 0.0, 0.06, 0.0, 15.0, 10.0, 0.2, 0.0)
            }
            Self::EquipNecklaceJade => {
                EquipmentStats::new(0, 0.05, 0.05, 10.0, 10.0, 0.0, 0.0, 0.0)
            }
            Self::EquipNecklaceDiamond => {
                EquipmentStats::new(2, 0.0, 0.0, 15.0, 0.0, 15.0, 0.4, 1.0)
            }
            // Rings
            Self::EquipRingCopper => EquipmentStats::new(0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5),
            Self::EquipRingZinc => EquipmentStats::new(0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0),
            Self::EquipRingIron => EquipmentStats::new(1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.5),
            Self::EquipRingSilver => EquipmentStats::new(0, 0.0, 0.0, 0.0, 0.0, 8.0, 0.3, 0.0),
            Self::EquipRingGold => EquipmentStats::new(0, 0.0, 0.0, 5.0, 0.0, 5.0, 0.2, 0.0),
            Self::EquipRingTungsten => EquipmentStats::new(1, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0),
            Self::EquipRingRuby => EquipmentStats::new(0, 0.0, 0.05, 6.0, 0.0, 0.0, 0.0, 2.0),
            Self::EquipRingSapphire => EquipmentStats::new(0, 0.05, 0.0, 0.0, 0.0, 14.0, 0.5, 0.0),
            Self::EquipRingEmerald => EquipmentStats::new(0, 0.0, 0.0, 6.0, 10.0, 0.0, 0.0, 0.0),
            Self::EquipRingTopaz => EquipmentStats::new(0, 0.0, 0.05, 0.0, 12.0, 0.0, 0.0, 0.5),
            Self::EquipRingJade => EquipmentStats::new(0, 0.04, 0.04, 6.0, 6.0, 0.0, 0.0, 0.0),
            Self::EquipRingDiamond => EquipmentStats::new(1, 0.0, 0.0, 8.0, 0.0, 10.0, 0.3, 1.5),
            _ => EquipmentStats::ZERO,
        }
    }

    #[inline(always)]
    pub const fn armor_defense(self) -> u16 {
        self.equipment_stats().defense
    }

    #[inline(always)]
    pub const fn melee_stats(self) -> Option<(f32, f32)> {
        match self {
            Self::ToolWoodenSword => Some((9.0, 3.4)),
            // Copper Tier
            Self::ToolCopperSword => Some((14.0, 3.5)),
            Self::ToolCopperSpear => Some((14.5, 4.4)),
            Self::ToolCopperTrident => Some((15.0, 4.2)),
            Self::ToolCopperMace => Some((15.5, 3.3)),
            Self::ToolCopperAxe => Some((13.5, 3.4)),
            Self::ToolCopperHammer => Some((12.5, 3.3)),
            Self::ToolCopperKnife => Some((11.0, 3.0)),
            Self::ToolCopperPickaxe
            | Self::ToolCopperShovel
            | Self::ToolCopperHoe
            | Self::ToolCopperChisel
            | Self::ToolCopperSaw
            | Self::ToolCopperWrench => Some((8.5, 3.3)),
            // Iron Tier
            Self::ToolIronSword => Some((19.0, 3.6)),
            Self::ToolIronSpear => Some((19.5, 4.5)),
            Self::ToolIronTrident => Some((20.0, 4.3)),
            Self::ToolIronMace => Some((21.0, 3.4)),
            Self::ToolIronAxe => Some((18.0, 3.5)),
            Self::ToolIronHammer => Some((16.5, 3.4)),
            Self::ToolIronKnife => Some((14.5, 3.1)),
            Self::ToolIronPickaxe
            | Self::ToolIronShovel
            | Self::ToolIronHoe
            | Self::ToolIronChisel
            | Self::ToolIronSaw
            | Self::ToolIronWrench => Some((11.0, 3.3)),
            // Silver Tier
            Self::ToolSilverSword => Some((22.0, 3.7)),
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn tool_mining_speed_display(self) -> Option<f32> {
        match self {
            Self::ToolCopperPickaxe | Self::ToolCopperAxe => Some(3.2),
            Self::ToolIronPickaxe | Self::ToolIronAxe => Some(4.4),
            Self::ToolCopperShovel => Some(2.2),
            Self::ToolIronShovel => Some(3.2),
            Self::ToolCopperHoe => Some(3.0),
            Self::ToolIronHoe => Some(4.2),
            Self::ToolCopperShears => Some(3.6),
            Self::ToolIronShears => Some(4.8),
            Self::ToolCopperKnife => Some(2.8),
            Self::ToolIronKnife => Some(3.8),
            Self::ToolCopperHammer | Self::ToolCopperSaw => Some(2.6),
            Self::ToolIronHammer | Self::ToolIronSaw => Some(3.6),
            Self::ToolCopperChisel => Some(2.4),
            Self::ToolIronChisel => Some(3.4),
            _ => None,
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
            | Self::EquipNecklaceZinc
            | Self::EquipSilverHelmet
            | Self::EquipSilverChestplate
            | Self::EquipSilverLeggings
            | Self::EquipSilverBoots
            | Self::EquipSilverGloves => Some(ArmorAudioMaterial::Chain),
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
            Self::EquipQuiver
            | Self::EquipQuiverEmpty
            | Self::EquipLeatherHelmet
            | Self::EquipLeatherChestplate
            | Self::EquipLeatherLeggings
            | Self::EquipLeatherBoots
            | Self::EquipLeatherGloves
            | Self::EquipCloakWoven
            | Self::EquipCloakWovenBlack
            | Self::EquipCloakWovenBlue
            | Self::EquipCloakWovenGreen
            | Self::EquipCloakWovenOrange
            | Self::EquipCloakWovenPink
            | Self::EquipCloakWovenPurple
            | Self::EquipCloakWovenRed
            | Self::EquipCloakWovenYellow
            | Self::EquipCloakFur
            | Self::EquipCloakLeaf => Some(ArmorAudioMaterial::Leather),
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
            || self.is_cloak()
            || self.armor_slot().is_some()
        {
            1
        } else {
            64
        }
    }

    #[inline(always)]
    pub const fn max_durability(self) -> Option<u16> {
        match self {
            // Wooden tools/weapons
            Self::ToolWoodenSword
            | Self::ToolWoodenBow
            | Self::ToolWoodenFishingRod
            | Self::ToolWoodenFireStarter => Some(60),
            // Copper tools/weapons
            Self::ToolCopperAxe
            | Self::ToolCopperChisel
            | Self::ToolCopperHammer
            | Self::ToolCopperHoe
            | Self::ToolCopperKnife
            | Self::ToolCopperMace
            | Self::ToolCopperPickaxe
            | Self::ToolCopperSaw
            | Self::ToolCopperShears
            | Self::ToolCopperShovel
            | Self::ToolCopperSpear
            | Self::ToolCopperSword
            | Self::ToolCopperTrident
            | Self::ToolCopperWrench => Some(160),
            // Iron tools/weapons
            Self::ToolIronAxe
            | Self::ToolIronChisel
            | Self::ToolIronHammer
            | Self::ToolIronHoe
            | Self::ToolIronKnife
            | Self::ToolIronMace
            | Self::ToolIronPickaxe
            | Self::ToolIronSaw
            | Self::ToolIronShears
            | Self::ToolIronShovel
            | Self::ToolIronSpear
            | Self::ToolIronSword
            | Self::ToolIronTrident
            | Self::ToolIronWrench => Some(320),
            // Silver weapon
            Self::ToolSilverSword => Some(260),
            // Wands & staves
            Self::ToolWandNovice | Self::ToolStaffNovice => Some(120),
            Self::ToolWandAmethyst
            | Self::ToolWandAquamarine
            | Self::ToolWandCitrine
            | Self::ToolWandQuartz
            | Self::ToolStaffAmethyst
            | Self::ToolStaffAquamarine
            | Self::ToolStaffCitrine
            | Self::ToolStaffQuartz => Some(260),
            // Leather Armor
            Self::EquipLeatherHelmet => Some(75),
            Self::EquipLeatherChestplate => Some(110),
            Self::EquipLeatherLeggings => Some(95),
            Self::EquipLeatherBoots => Some(80),
            Self::EquipLeatherGloves => Some(65),
            // Copper Armor
            Self::EquipCopperHelmet => Some(140),
            Self::EquipCopperChestplate => Some(200),
            Self::EquipCopperLeggings => Some(175),
            Self::EquipCopperBoots => Some(150),
            Self::EquipCopperGloves => Some(120),
            // Silver Armor
            Self::EquipSilverHelmet => Some(210),
            Self::EquipSilverChestplate => Some(290),
            Self::EquipSilverLeggings => Some(260),
            Self::EquipSilverBoots => Some(225),
            Self::EquipSilverGloves => Some(185),
            // Iron Armor
            Self::EquipIronHelmet => Some(260),
            Self::EquipIronChestplate => Some(360),
            Self::EquipIronLeggings => Some(320),
            Self::EquipIronBoots => Some(280),
            Self::EquipIronGloves => Some(230),
            // Cloaks
            Self::EquipCloakWoven
            | Self::EquipCloakWovenBlack
            | Self::EquipCloakWovenBlue
            | Self::EquipCloakWovenGreen
            | Self::EquipCloakWovenOrange
            | Self::EquipCloakWovenPink
            | Self::EquipCloakWovenPurple
            | Self::EquipCloakWovenRed
            | Self::EquipCloakWovenYellow => Some(120),
            Self::EquipCloakLeaf => Some(140),
            Self::EquipCloakFur => Some(180),
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn effective_durability(self, stored: Option<u16>) -> Option<(u16, u16)> {
        match self.max_durability() {
            Some(max) => {
                let cur = match stored {
                    Some(v) if v < max => v,
                    _ => max,
                };
                Some((cur, max))
            }
            None => None,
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
            || self.is_connected_sheet_const()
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
        let is_crop_or_leaf =
            self.is_crop_billboard() || self.is_leaves_const() || id.starts_with("wild_");
        let is_organic = id.starts_with("organic_") || id.starts_with("nest_");

        match held {
            Some(Self::ToolCopperPickaxe) if is_rock_like => 3.2,
            Some(Self::ToolIronPickaxe) if is_rock_like => 4.4,
            Some(Self::ToolCopperAxe) if is_wood_like => 3.2,
            Some(Self::ToolIronAxe) if is_wood_like => 4.4,
            Some(Self::ToolCopperShovel) if is_soil_like => 2.2,
            Some(Self::ToolIronShovel) if is_soil_like => 3.2,
            Some(Self::ToolCopperHoe) if is_crop_or_leaf => 3.0,
            Some(Self::ToolIronHoe) if is_crop_or_leaf => 4.2,
            Some(Self::ToolCopperShears)
                if self.is_shearable_vegetation() || self.is_leaves_const() =>
            {
                3.6
            }
            Some(Self::ToolIronShears)
                if self.is_shearable_vegetation() || self.is_leaves_const() =>
            {
                4.8
            }
            Some(Self::ToolCopperKnife) if is_organic || self.is_shearable_vegetation() => 2.8,
            Some(Self::ToolIronKnife) if is_organic || self.is_shearable_vegetation() => 3.8,
            Some(Self::ToolCopperHammer) if is_rock_like || id.starts_with("deco_") => 2.6,
            Some(Self::ToolIronHammer) if is_rock_like || id.starts_with("deco_") => 3.6,
            Some(Self::ToolCopperChisel) if is_rock_like || id.starts_with("deco_") => 2.4,
            Some(Self::ToolIronChisel) if is_rock_like || id.starts_with("deco_") => 3.4,
            Some(Self::ToolCopperSaw) if is_wood_like => 2.6,
            Some(Self::ToolIronSaw) if is_wood_like => 3.6,
            _ => {
                if is_rock_like {
                    0.45
                } else {
                    1.0
                }
            }
        }
    }

    #[inline(always)]
    pub const fn is_flora_billboard(self) -> bool {
        let id = self as u16;
        ((id >= Self::VegeArcticMossHangingBody as u16 && id <= Self::VegeWildgrass as u16)
            || matches!(
                self,
                Self::VegeHangingVinesTip
                    | Self::VegeHangingVinesBody
                    | Self::VegeSedgeGrassBody
                    | Self::VegeSedgeGrassTip
                    | Self::VegeJungleBrake
                    | Self::VegeElephantEarBottom
                    | Self::VegeElephantEarTop
                    | Self::VegeClover
                    | Self::VegeBeachGrass
                    | Self::VegeCottongrass
                    | Self::VegeAloe
                    | Self::VegeArcticMossSetaeBody
                    | Self::VegeArcticMossSetaeTip
                    | Self::VegeDesertBloom
                    | Self::WillowStrandsTip
                    | Self::WillowStrandsBody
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
            ))
            && !self.is_flat_pad_const()
            && !self.is_wall_decal_const()
            && !self.is_connected_sheet_const()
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
                    | Self::DriftwoodBranch
                    | Self::CypressBranch
                    | Self::BanyanBranch
                    | Self::BanyanRoot
                    | Self::WillowStrandsTip
                    | Self::WillowStrandsBody
                    | Self::VegeSedgeGrassBody
                    | Self::VegeSedgeGrassTip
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
                    | Self::CypressSapling
                    | Self::BanyanSapling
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
                | Self::CoralIvory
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
                | Self::CoralIvoryFan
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
                | Self::AquaSeaWhipBody
                | Self::AquaSeaWhipTip
                | Self::AquaPondweed
                | Self::AquaPondweedPlant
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
                | Self::DecoGlass
                | Self::DecoGlassTinted
                | Self::DecoGlassBlue
                | Self::DecoGlassGreen
                | Self::DecoGlassOrange
                | Self::DecoGlassPink
                | Self::DecoGlassPurple
                | Self::DecoGlassRed
                | Self::DecoGlassYellow
                | Self::DecoGlassWhite
                | Self::DecoGlassBlack
                | Self::PrefabVoid
        )
    }

    #[inline(always)]
    pub const fn is_connected_glass_const(self) -> bool {
        matches!(
            self,
            Self::DecoGlass
                | Self::DecoGlassTinted
                | Self::DecoGlassBlue
                | Self::DecoGlassGreen
                | Self::DecoGlassOrange
                | Self::DecoGlassPink
                | Self::DecoGlassPurple
                | Self::DecoGlassRed
                | Self::DecoGlassYellow
                | Self::DecoGlassWhite
                | Self::DecoGlassBlack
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
                | Self::AquaSeaPickle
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
    pub fn is_connected_glass(self) -> bool {
        self.is_connected_glass_const()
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
    pub fn is_ore_cluster(self) -> bool {
        self.is_ore_cluster_const()
    }

    #[inline(always)]
    pub fn has_custom_mesh(self) -> bool {
        (VOXEL_PROPS[self as usize].flags & (FLAG_TORCH | FLAG_CROSS_BILLBOARD)) != 0
            || self.is_leaves_const()
            || self.is_pebble_const()
            || self.is_rubble_const()
            || self.is_speleothem_const()
            || self.is_ore_cluster_const()
            || self.is_bamboo()
            || self.is_stick_pile()
            || self.is_cocoa_pod()
            || self.is_hanging_fruit()
            || self.is_campfire()
            || self.is_mushroom_const()
            || self.is_coral_fan_const()
            || self.is_flat_pad_const()
            || self.is_connected_sheet_const()
            || self.is_flower_bed_const()
            || self.is_shelf_const()
            || self.is_fan_worm_const()
            || self.is_spire_const()
            || self.is_palm_skirt_const()
            || matches!(
                self,
                Self::FlowerPot
                    | Self::AquaBarnacles
                    | Self::AquaSeaUrchin
                    | Self::AquaSeaPickle
                    | Self::AquaGiantClam
                    | Self::PoopPile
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
                | Self::VegeArcticMossVines
                | Self::VegeVines
                | Self::VegeHangingVinesBody
                | Self::VegeHangingVinesTip
                | Self::WillowStrandsBody
                | Self::WillowStrandsTip
                | Self::PalmSkirtBody
                | Self::PalmSkirtTip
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
            || self.is_fan_worm_const()
            || self.is_spire_const()
            || self.is_floor_flower_bed_const()
            || matches!(
                self,
                Self::AquaSeaShells
                    | Self::AquaDeadAlgae
                    | Self::AquaSeaPickle
                    | Self::AquaGiantClam
                    | Self::PoopPile
                    | Self::VegeClover
            )
            || self == Self::WildBambooSapling
            || self == Self::CobwebFloor
            || (self.is_flora_billboard()
                && !self.is_hanging_flora()
                && !matches!(self, Self::VegeRootlet | Self::FlowerMothOrchid))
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
                    | Self::SoilDriedMud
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
        if matches!(
            self,
            Self::WildCactus
                | Self::VegeCactusBarrel
                | Self::VegeCactusPrickly
                | Self::FlowerCactusFlower
        ) {
            return ground.is_sandy_soil()
                || ground == Self::WildCactus
                || (self == Self::FlowerCactusFlower
                    && (matches!(ground, Self::VegeCactusBarrel | Self::VegeCactusPrickly)
                        || ground.is_fertile_soil()));
        }
        if self == Self::FlowerMothOrchid {
            return true;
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
