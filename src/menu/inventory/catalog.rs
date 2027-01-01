use super::*;
use bevy::prelude::*;

use crate::world::Voxel;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CreativeCategory {
    #[default]
    All,
    Rocks,
    Trees,
    Soils,
    Ores,
    Vegetation,
    Organics,
    Decorations,
    Lighting,
}

impl CreativeCategory {
    pub const ALL: [CreativeCategory; 9] = [
        CreativeCategory::All,
        CreativeCategory::Rocks,
        CreativeCategory::Trees,
        CreativeCategory::Soils,
        CreativeCategory::Ores,
        CreativeCategory::Vegetation,
        CreativeCategory::Organics,
        CreativeCategory::Decorations,
        CreativeCategory::Lighting,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::All => "All Blocks",
            Self::Rocks => "Rocks & Geology",
            Self::Trees => "Trees & Timber",
            Self::Soils => "Soils & Terrain",
            Self::Ores => "Ores, Gems & Crystals",
            Self::Vegetation => "Vegetation & Oceans",
            Self::Organics => "Organics & Fauna",
            Self::Decorations => "Decorations",
            Self::Lighting => "Lighting & Utility",
        }
    }

    pub fn translation_key(self) -> &'static str {
        match self {
            Self::All => "creative.category.all",
            Self::Rocks => "creative.category.rocks",
            Self::Trees => "creative.category.trees",
            Self::Soils => "creative.category.soils",
            Self::Ores => "creative.category.ores",
            Self::Vegetation => "creative.category.vegetation",
            Self::Organics => "creative.category.organics",
            Self::Decorations => "creative.category.decorations",
            Self::Lighting => "creative.category.lighting",
        }
    }

    pub fn icon_voxel(self) -> Voxel {
        match self {
            Self::All => Voxel::Grass,
            Self::Rocks => Voxel::Limestone,
            Self::Trees => Voxel::OakLog,
            Self::Soils => Voxel::LoamDirt,
            Self::Ores => Voxel::CrystalAmethystCluster,
            Self::Vegetation => Voxel::MushroomAmanita,
            Self::Organics => Voxel::BoneBlock,
            Self::Decorations => Voxel::ClayBricksReddish,
            Self::Lighting => Voxel::TorchFire,
        }
    }

    /// Classifies a voxel primarily by its texture-name prefix (`rock_`, `soil_`, `tree_`,
    /// `aqua_`, `vege_`, `fungi_`, `bio_`, `organic_`, `nest_`, `deco_`, `emit_`, `util_`,
    /// `liquid_`, `frost_`), with a few id-based overrides for blocks whose texture is
    /// borrowed from their host rock (ores/gems) or that have no texture (speleothems).
    pub fn matches(self, voxel: Voxel) -> bool {
        let id = voxel.id();
        let tex = voxel.texture_name().unwrap_or("");

        let is_ore = id.starts_with("ore_") || id.starts_with("crystal_");
        let is_path = id.starts_with("deco_path_");
        let is_moss = matches!(
            voxel,
            Voxel::Moss | Voxel::MossCarpet | Voxel::ArcticMoss | Voxel::ArcticMossCarpet
        );
        let is_marine_flora = tex.starts_with("aqua_");

        match self {
            Self::All => true,
            Self::Rocks => {
                !is_ore
                    && (tex.starts_with("rock_")
                        || id.starts_with("pebble_")
                        || id.starts_with("rubble_")
                        || id.starts_with("spike_")
                        || id.starts_with("organic_fossil_"))
            }
            Self::Trees => {
                tex.starts_with("tree_") || id == "tree_stick_pile" || id == "drop_stick"
            }
            Self::Soils => {
                tex.starts_with("soil_")
                    || is_path
                    || id.starts_with("drop_clay_")
                    || id.starts_with("drop_mud_")
                    || id.starts_with("drop_sand_")
            }
            Self::Ores => {
                is_ore
                    || id.starts_with("drop_raw_")
                    || id.starts_with("drop_chem_")
                    || id.starts_with("drop_gem_")
                    || id.starts_with("drop_crystal_")
            }
            Self::Vegetation => {
                tex.starts_with("mushroom_")
                    || tex.starts_with("flower_")
                    || is_moss
                    || is_marine_flora
                    || tex.starts_with("vege_")
                    || id.starts_with("wild_")
                    || id.starts_with("crops_")
                    || id.starts_with("drop_aqua_")
                    || id.starts_with("drop_seed_")
                    || id.starts_with("food_")
                    || id == "drop_moss_clump"
                    || id == "drop_arctic_moss_clump"
            }
            Self::Organics => {
                tex.starts_with("organic_")
                    || tex.starts_with("nest_")
                    || id.starts_with("drop_slime")
                    || id.starts_with("drop_honey")
                    || id == "drop_bone"
                    || id == "drop_feather"
                    || id == "drop_leather"
                    || id == "drop_rabbit_foot"
                    || id == "drop_egg"
                    || id == "drop_worm"
                    || id == "drop_fish_bones"
                    || id == "item_poop"
                    || id == "drop_pearl"
                    || id.starts_with("spawn_")
            }
            Self::Decorations => {
                id == "item_book"
                    || (tex.starts_with("deco_")
                        && !is_path
                        && !voxel.is_torch()
                        && !voxel.is_light()
                        && !voxel.is_campfire())
            }
            Self::Lighting => {
                voxel.is_torch()
                    || voxel.is_light()
                    || voxel.is_campfire()
                    || tex.starts_with("util_")
                    || tex.starts_with("liquid_")
                    || id.starts_with("tool_")
                    || id.starts_with("craft_")
                    || id.starts_with("equip_")
            }
        }
    }
}

/// Normalizes a string for case-insensitive, accent-insensitive search & alphabetical sorting.
pub(super) fn normalize_search_key(s: &str) -> String {
    s.chars()
        .flat_map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => ['a', '\0'],
            'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => ['e', '\0'],
            'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => ['i', '\0'],
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => ['o', '\0'],
            'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => ['u', '\0'],
            'ç' | 'Ç' => ['c', '\0'],
            'ñ' | 'Ñ' => ['n', '\0'],
            other => [other.to_ascii_lowercase(), '\0'],
        })
        .filter(|&c| c != '\0')
        .collect()
}

pub(super) fn primary_category_rank(v: Voxel) -> u8 {
    if CreativeCategory::Rocks.matches(v) {
        0
    } else if CreativeCategory::Soils.matches(v) {
        1
    } else if CreativeCategory::Trees.matches(v) {
        2
    } else if CreativeCategory::Ores.matches(v) {
        3
    } else if CreativeCategory::Vegetation.matches(v) {
        4
    } else if CreativeCategory::Organics.matches(v) {
        5
    } else if CreativeCategory::Decorations.matches(v) {
        6
    } else if CreativeCategory::Lighting.matches(v) {
        7
    } else {
        8
    }
}

/// Groups equivalent block sub-families together within each category (e.g. Base Rocks ->
/// Cobbled Rocks -> Mossy Rocks -> Outcrops -> Boulders -> Pebbles -> Rubble -> Speleothems),
/// while sorting alphabetically by canonical English name inside each sub-family so slot order
/// stays 100% consistent and memorable regardless of active UI language!
pub(super) fn sub_family_rank(v: Voxel) -> u8 {
    let id = v.id();
    let tex = v.texture_name().unwrap_or("");

    // Rocks & Geology sub-families
    if CreativeCategory::Rocks.matches(v) {
        if id.ends_with("_rubble") {
            return 8;
        }
        if id.starts_with("pebble_") {
            return 7;
        }
        if id.ends_with("_boulder") {
            return 6;
        }
        if id.starts_with("speleothem_")
            || id.starts_with("dripstone_")
            || id.starts_with("spike_")
            || id.starts_with("fossil_")
        {
            return 9;
        }
        if id.starts_with("mossy_cobbled_") {
            return 5;
        }
        if id.starts_with("mossy_") {
            return 4;
        }
        if id.starts_with("cobbled_") {
            return 3;
        }
        if id.ends_with("_snow") {
            return 2;
        }
        if id.ends_with("_grass") {
            return 1;
        }
        return 0;
    }

    // Soils & Terrain sub-families
    if CreativeCategory::Soils.matches(v) {
        if id.ends_with("_tundra_grass") {
            return 1;
        }
        if id.ends_with("_grass") {
            return 0;
        }
        if id.ends_with("_dirt")
            || id.ends_with("_coarse")
            || id.ends_with("_rooted")
            || id.ends_with("_tilled")
            || id.ends_with("_cracked")
            || id.ends_with("_hardpan")
            || id.ends_with("_icy")
        {
            return 2;
        }
        if id.ends_with("_mud") || id.ends_with("_mulch") {
            return 3;
        }
        if id.ends_with("_snow") || id == "snow_block" {
            return 4;
        }
        if id.starts_with("sand_") || id == "seagrass_sand" {
            return 5;
        }
        if id.starts_with("gravel_") || id.starts_with("path_") {
            return 6;
        }
        if id.starts_with("clay_") {
            return 7;
        }
        if id.contains("terracotta") {
            return 8;
        }
        return 9;
    }

    // Trees & Wood sub-families
    if CreativeCategory::Trees.matches(v) {
        if id.ends_with("_log") || id == "bamboo_stalk" {
            return 0;
        }
        if id.ends_with("_wood") || id.ends_with("_bark") || id.ends_with("_stripped") {
            return 1;
        }
        if id.ends_with("_planks") {
            return 2;
        }
        if id.ends_with("_leaves") {
            return 3;
        }
        if id.ends_with("_leaves_dead") {
            return 4;
        }
        return 5;
    }

    // Ores, Gems & Crystals
    if CreativeCategory::Ores.matches(v) {
        if id.starts_with("ore_") {
            return 0;
        }
        if id.starts_with("gem_") {
            return 1;
        }
        return 2;
    }

    // Vegetation & Oceans
    if CreativeCategory::Vegetation.matches(v) {
        if id.starts_with("flower_") {
            return 0;
        }
        if id.starts_with("fungi_") {
            return 1;
        }
        if id.starts_with("vege_") {
            return 2;
        }
        if id.starts_with("wild_") || id.starts_with("crop_") {
            return 3;
        }
        if id.contains("coral") {
            return 4;
        }
        return 5;
    }

    // Decorations
    if CreativeCategory::Decorations.matches(v) {
        if id.ends_with("_bricks") || id == "bricks" {
            return 0;
        }
        if id.contains("plaster") {
            return 1;
        }
        if id.contains("shingles") {
            return 2;
        }
        if id.contains("fabric") {
            return 3;
        }
        if id.contains("wool") {
            return 4;
        }
        return 5;
    }

    // Lighting & Utility
    if CreativeCategory::Lighting.matches(v) {
        if tex.starts_with("emit_") || id == "campfire" {
            return 0;
        }
        if id.starts_with("tool_") {
            return 1;
        }
        if tex.starts_with("liquid_") {
            return 2;
        }
        if tex.starts_with("frost_") {
            return 3;
        }
        return 4;
    }

    0
}

pub fn filtered_creative_blocks(
    category: CreativeCategory,
    query: &str,
    loc: Option<&crate::core::Localization>,
) -> Vec<Voxel> {
    let q_norm = normalize_search_key(query.trim());
    let mut entries: Vec<(Voxel, u8, u8, String)> = AVAILABLE_BLOCKS
        .iter()
        .copied()
        .filter_map(|v| {
            if v.is_empty()
                || v == Voxel::Occupied
                || v == Voxel::WaterOccupied
                || v.is_double_tall_top()
                || v == Voxel::VegeHangingCaveVinesBody
                || v == Voxel::VegeMossHangingBody
                || v == Voxel::VegeArcticMossHangingBody
                || v == Voxel::VegeHangingRootsBody
                || v == Voxel::VegeHangingVinesBody
                || v == Voxel::CobwebHangingBody
                || v == Voxel::AlgaeKelpPlant
                || v == Voxel::AlgaeBullwhipPlant
                || v == Voxel::AlgaeDelesseriaPlant
                || v == Voxel::AlgaeSargassumPlant
                || v == Voxel::AquaPondweedPlant
                || v == Voxel::AquaPondweedMat
                || v == Voxel::DropAquaAlgaeBullwhip
                || v == Voxel::DropAquaAlgaeDelesseria
                || v == Voxel::DropAquaAlgaeKelp
                || v == Voxel::DropAquaAlgaeSargassum
                || v == Voxel::DropMossClump
                || v == Voxel::DropArcticMossClump
                || v == Voxel::WildSugarCaneBody
                || v == Voxel::PalmSkirtBody
                || v == Voxel::WillowStrandsBody
                || v == Voxel::PoopPile
                || v == Voxel::EquipQuiverEmpty
                || matches!(
                    v,
                    Voxel::DecoBook
                        | Voxel::DecoBookOpen
                        | Voxel::DecoBucketCeramic
                        | Voxel::DecoBucketIron
                        | Voxel::DecoBucketWood
                        | Voxel::DecoExplosive
                        | Voxel::WildBeetrootsBase
                        | Voxel::WildCabbageBase
                        | Voxel::WildCabbageLeaf
                        | Voxel::WildOnionBase
                        | Voxel::WildOnionLeaf
                        | Voxel::WildPotatoBase
                        | Voxel::WildPotatoLeaf
                        | Voxel::CropBeetroot
                        | Voxel::CropBeetrootsBase
                        | Voxel::CropCabbage
                        | Voxel::CropCabbageBase
                        | Voxel::CropCabbageBaseLeafs
                        | Voxel::CropCarrot
                        | Voxel::CropOnion
                        | Voxel::CropOnionBase
                        | Voxel::CropPotato
                        | Voxel::CropPotatoesBase
                        | Voxel::CropTomato
                        | Voxel::CropTomatoBase
                        | Voxel::CropRiceSupporting
                )
                || v.is_crop_stage()
                || v.is_hanging_fruit()
                || v.is_secondary_light_variant()
            {
                return None;
            }
            if !q_norm.is_empty() {
                // Match strictly against the active localized display name (never internal IDs!)
                let display_name = loc.map_or_else(|| v.label(), |l| l.t_block(v));
                if !normalize_search_key(display_name).contains(&q_norm) {
                    return None;
                }
            } else if !category.matches(v) {
                return None;
            }
            // Canonical English alphabetical key inside each sub-family so layout is language-invariant!
            let en_sort_key = normalize_search_key(v.label());
            Some((v, primary_category_rank(v), sub_family_rank(v), en_sort_key))
        })
        .collect();

    if category == CreativeCategory::All && q_norm.is_empty() {
        entries.sort_by(|a, b| {
            a.1.cmp(&b.1)
                .then_with(|| a.2.cmp(&b.2))
                .then_with(|| a.3.cmp(&b.3))
        });
    } else {
        entries.sort_by(|a, b| a.2.cmp(&b.2).then_with(|| a.3.cmp(&b.3)));
    }

    entries.into_iter().map(|(v, _, _, _)| v).collect()
}

#[derive(Resource, Default)]
pub(super) struct CachedCreativeBlocks {
    pub(super) key: Option<(CreativeCategory, String, Option<crate::core::Locale>)>,
    pub(super) blocks: Vec<Voxel>,
    pub(super) version: u64,
}

impl CachedCreativeBlocks {
    pub(super) fn get_or_update(
        &mut self,
        category: CreativeCategory,
        query: &str,
        loc: Option<&crate::core::Localization>,
    ) -> (&[Voxel], u64) {
        let locale = loc.map(|l| l.active_locale);
        let matches = self
            .key
            .as_ref()
            .is_some_and(|(c, q, l)| *c == category && q == query && *l == locale);
        if !matches {
            self.blocks = filtered_creative_blocks(category, query, loc);
            self.key = Some((category, query.to_string(), locale));
            self.version = self.version.wrapping_add(1);
        }
        (&self.blocks, self.version)
    }
}

pub fn total_filtered_rows(filtered_count: usize) -> usize {
    filtered_count
        .div_ceil(CATALOG_COLS)
        .max(CATALOG_VISIBLE_ROWS)
}

pub fn max_filtered_scroll(filtered_count: usize) -> usize {
    total_filtered_rows(filtered_count).saturating_sub(CATALOG_VISIBLE_ROWS)
}
