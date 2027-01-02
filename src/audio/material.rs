use std::sync::LazyLock;

use crate::world::{Voxel, chunk::MAX_VOXEL_TYPES};
use bevy::prelude::*;

/// Categorized acoustic identity for blocks and footsteps.
///
/// Audio files live under `assets/sounds/materials/<folder>/` as
/// `{break,place,hit,step,run}_{01..NN}.ogg`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Reflect)]
pub enum SoundMaterial {
    Stone,
    DeepRock,
    Basalt,
    Masonry,
    Ceramic,
    Grass,
    Dirt,
    Sand,
    Mud,
    Snow,
    Wood,
    WoodLight,
    WoodHeavy,
    Ore,
    Crystal,
    Metal,
    Ice,
    Glass,
    Fabric,
    Brittle,
    SmallProp,
    Leaves,
    Water,
}

macro_rules! sound_list {
    ($folder:literal, $prefix:literal, [$($n:literal),+ $(,)?]) => {
        &[$(concat!("sounds/materials/", $folder, "/", $prefix, "_", $n, ".ogg")),+]
    };
}

static VOXEL_SOUND_TABLE: LazyLock<[SoundMaterial; MAX_VOXEL_TYPES]> = LazyLock::new(|| {
    let mut table = [SoundMaterial::Stone; MAX_VOXEL_TYPES];
    for (i, slot) in table.iter_mut().enumerate() {
        if let Some(voxel) = Voxel::from_u16(i as u16) {
            *slot = classify_voxel_id(voxel.id());
        }
    }
    table
});

fn classify_voxel_id(id: &str) -> SoundMaterial {
    // Liquids & frost ice
    if id.starts_with("liquid_frost_") {
        return SoundMaterial::Ice;
    }
    if id == "water_occupied" || id.starts_with("liquid_") {
        return SoundMaterial::Water;
    }

    // Soils & ground cover
    if id == "soil_snow" || id == "deco_path_snowy" {
        return SoundMaterial::Snow;
    }
    if matches!(
        id,
        "soil_grass"
            | "soil_tundra_grass"
            | "soil_mycelium"
            | "soil_mulch"
            | "soil_loam_tilled"
            | "soil_peat_tilled"
            | "soil_silt_tilled"
    ) || id.starts_with("soil_moss")
        || id.starts_with("soil_arctic_moss")
    {
        return SoundMaterial::Grass;
    }
    if id.starts_with("soil_sand") || id == "soil_seagrass" || id == "deco_path_sandy" {
        return SoundMaterial::Sand;
    }
    if matches!(id, "soil_mud" | "soil_packed_mud") || id.starts_with("soil_peat") {
        return SoundMaterial::Mud;
    }
    if id == "soil_terracotta" {
        return SoundMaterial::Ceramic;
    }
    if id.starts_with("soil_") || id == "deco_path_dirty" {
        return SoundMaterial::Dirt;
    }

    // Rocks, pebbles, rubble, spikes
    if id.starts_with("rock_")
        || id.starts_with("pebble_")
        || id.starts_with("rubble_")
        || id.starts_with("spike_")
    {
        if id.contains("basalt")
            || id.contains("marble")
            || id.contains("limestone")
            || id.contains("karst")
            || id.contains("geyserite")
        {
            return SoundMaterial::Basalt;
        }
        if id.contains("gabbro")
            || id.contains("argillite")
            || id.contains("mantle")
            || id.contains("magma")
            || id.contains("obsidian")
        {
            return SoundMaterial::DeepRock;
        }
        return SoundMaterial::Stone;
    }

    // Crystals & ores
    if id.starts_with("crystal_") || id.starts_with("ore_gem_") || id == "organic_fossil_amber" {
        return SoundMaterial::Crystal;
    }
    if id.starts_with("ore_") {
        return SoundMaterial::Ore;
    }

    // Trees & wood variants
    if id.starts_with("tree_") {
        if id.contains("_leaves") || id.ends_with("_sapling") || id == "tree_banyan_root" {
            return SoundMaterial::Leaves;
        }
        if id.starts_with("tree_birch_")
            || id.starts_with("tree_cherry_")
            || id.starts_with("tree_palm_")
            || id.starts_with("tree_willow_")
            || id.starts_with("tree_driftwood_")
        {
            if id.starts_with("tree_palm_skirt_") || id.starts_with("tree_willow_strands_") {
                return SoundMaterial::Leaves;
            }
            return SoundMaterial::WoodLight;
        }
        if id.starts_with("tree_mahogany_")
            || id.starts_with("tree_mangrove_")
            || id.starts_with("tree_pine_")
            || id.starts_with("tree_yew_")
            || id.starts_with("tree_rootswood_")
            || id.starts_with("tree_roots_")
            || id.starts_with("tree_charred_")
            || id.starts_with("tree_cypress_")
            || id.starts_with("tree_banyan_")
        {
            return SoundMaterial::WoodHeavy;
        }
        return SoundMaterial::Wood;
    }

    // Decorative & utility blocks
    if id.starts_with("deco_") {
        if id.ends_with("_bricks") || id.starts_with("deco_plaster") || id == "deco_shingles" {
            return SoundMaterial::Masonry;
        }
        if id.starts_with("deco_ceramic") || id == "deco_flower_pot" || id == "deco_bucket_ceramic"
        {
            return SoundMaterial::Ceramic;
        }
        if id == "deco_bucket_iron" {
            return SoundMaterial::Metal;
        }
        if id.starts_with("deco_lamp") || id == "deco_globe" || id.starts_with("deco_glass") {
            return SoundMaterial::Glass;
        }
        if id.starts_with("deco_wool")
            || id.starts_with("deco_fabric")
            || id == "deco_thatch"
            || id == "deco_wicker"
        {
            return SoundMaterial::Fabric;
        }
        if id.starts_with("deco_torch")
            || id.starts_with("deco_candle")
            || id.starts_with("deco_book")
            || id == "deco_throwable_explosives"
        {
            return SoundMaterial::SmallProp;
        }
        if id == "deco_bucket_wood" || id.starts_with("deco_campfire") {
            return SoundMaterial::Wood;
        }
        return SoundMaterial::Stone;
    }
    if id.starts_with("util_") {
        if id == "util_tnt" {
            return SoundMaterial::SmallProp;
        }
        if matches!(id, "util_hay_bale" | "util_rice_bale" | "util_straw_bale") {
            return SoundMaterial::Fabric;
        }
        return SoundMaterial::Wood;
    }

    // Aquatic blocks
    if id.starts_with("aqua_") {
        if id == "aqua_coralstone" || id == "aqua_reefstone" || id == "aqua_barnacle_mass" {
            return SoundMaterial::Basalt;
        }
        if id.starts_with("aqua_geothermal_") {
            return SoundMaterial::DeepRock;
        }
        if id.starts_with("aqua_coral_")
            || matches!(
                id,
                "aqua_barnacles" | "aqua_sea_urchin" | "aqua_sea_shells" | "aqua_giant_clam"
            )
        {
            return SoundMaterial::Brittle;
        }
        return SoundMaterial::Leaves;
    }

    // Vegetation, flowers, crops, wild plants
    if id.starts_with("flower_") {
        return SoundMaterial::Leaves;
    }
    if id.starts_with("vege_cactus") || id == "wild_cactus" {
        return SoundMaterial::Fabric;
    }
    if id.starts_with("wild_bamboo_") {
        return SoundMaterial::WoodLight;
    }
    if id.starts_with("vege_") || id.starts_with("crops_") || id.starts_with("wild_") {
        return SoundMaterial::Leaves;
    }

    // Mushrooms & nests
    if id.starts_with("mushroom_") {
        return SoundMaterial::Fabric;
    }
    if id.starts_with("nest_") {
        if id.starts_with("nest_ant_") || id.starts_with("nest_termite_") {
            return SoundMaterial::Mud;
        }
        return SoundMaterial::Fabric;
    }

    // Organic & fossils
    if id.starts_with("organic_") {
        if id == "organic_pearl" {
            return SoundMaterial::Crystal;
        }
        if matches!(id, "organic_bone" | "organic_fossil_bones") {
            return SoundMaterial::Brittle;
        }
        if id == "organic_fossil_bitumen" {
            return SoundMaterial::DeepRock;
        }
        if id == "organic_fossil_matrix" {
            return SoundMaterial::Stone;
        }
        if id.starts_with("organic_cobweb") || id.starts_with("organic_fur") {
            return SoundMaterial::Fabric;
        }
        return SoundMaterial::Mud;
    }

    // Elements
    if id.starts_with("element_") {
        return SoundMaterial::SmallProp;
    }

    SoundMaterial::Stone
}

impl SoundMaterial {
    /// O(1) lookup mapping any voxel to its acoustic material group.
    #[inline]
    pub fn from_voxel(voxel: Voxel) -> Self {
        let idx = voxel as usize;
        if idx < MAX_VOXEL_TYPES {
            VOXEL_SOUND_TABLE[idx]
        } else {
            Self::Stone
        }
    }

    /// Base pitch multiplier used to differentiate shared `.ogg` sets (e.g. wood species, glass, ice).
    #[inline]
    pub fn pitch_multiplier(&self) -> f32 {
        match self {
            Self::WoodLight => 1.15,
            Self::WoodHeavy => 0.78,
            Self::Ice | Self::Glass => 1.08,
            _ => 1.0,
        }
    }

    pub fn break_sounds(&self) -> &'static [&'static str] {
        match self {
            Self::Stone => sound_list!("stone", "break", ["01", "02", "03", "04"]),
            Self::DeepRock => sound_list!("deep_rock", "break", ["01", "02", "03", "04"]),
            Self::Basalt => sound_list!("basalt", "break", ["01", "02", "03", "04", "05"]),
            Self::Masonry => sound_list!("masonry", "break", ["01", "02", "03"]),
            Self::Ceramic => sound_list!("ceramic", "break", ["01", "02", "03", "04", "05"]),
            Self::Grass => sound_list!("grass", "break", ["01", "02", "03", "04", "05"]),
            Self::Dirt => sound_list!("dirt", "break", ["01", "02", "03", "04", "05"]),
            Self::Sand => sound_list!("sand", "break", ["01", "02", "03", "04", "05"]),
            Self::Mud => sound_list!("mud", "step", ["01", "02", "03", "04", "05", "06"]),
            Self::Snow => sound_list!("snow", "break", ["01", "02", "03", "04"]),
            Self::Wood | Self::WoodLight | Self::WoodHeavy => {
                sound_list!("wood", "break", ["01", "02", "03", "04"])
            }
            Self::Ore => sound_list!("ore", "break", ["01", "02", "03", "04"]),
            Self::Crystal => sound_list!("crystal", "break", ["01", "02", "03", "04"]),
            Self::Metal => sound_list!("metal", "break", ["01", "02", "03", "04"]),
            Self::Ice => sound_list!("ice", "break", ["01", "02", "03", "04"]),
            Self::Glass => sound_list!("glass", "break", ["01", "02", "03", "04", "05"]),
            Self::Fabric => sound_list!("fabric", "break", ["01", "02", "03", "04", "05"]),
            Self::Brittle => sound_list!("brittle", "break", ["01", "02", "03", "04", "05"]),
            Self::SmallProp => sound_list!("small_prop", "break", ["01", "02", "03"]),
            Self::Leaves => {
                sound_list!("leaves", "step", ["01", "02", "03", "04", "05", "06", "07"])
            }
            Self::Water => sound_list!(
                "water",
                "step",
                [
                    "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11"
                ]
            ),
        }
    }

    pub fn place_sounds(&self) -> &'static [&'static str] {
        match self {
            Self::Stone => sound_list!("stone", "place", ["01", "02", "03", "04", "05"]),
            Self::DeepRock => sound_list!("deep_rock", "place", ["01", "02", "03", "04", "05"]),
            Self::Basalt => sound_list!("basalt", "place", ["01", "02", "03", "04", "05"]),
            Self::Masonry => sound_list!("masonry", "place", ["01", "02", "03", "04"]),
            Self::Ceramic => sound_list!("ceramic", "place", ["01", "02", "03", "04", "05"]),
            Self::Grass => sound_list!("grass", "place", ["01", "02", "03", "04", "05"]),
            Self::Dirt => sound_list!("dirt", "place", ["01", "02", "03", "04", "05"]),
            Self::Sand => sound_list!("sand", "place", ["01", "02", "03", "04", "05"]),
            Self::Mud => sound_list!("mud", "step", ["01", "02", "03", "04", "05", "06"]),
            Self::Snow => sound_list!("snow", "hit", ["01", "02", "03", "04"]),
            Self::Wood | Self::WoodLight | Self::WoodHeavy => {
                sound_list!("wood", "place", ["01", "02", "03", "04", "05"])
            }
            Self::Ore => sound_list!("ore", "place", ["01", "02", "03", "04"]),
            Self::Crystal => sound_list!("crystal", "place", ["01", "02", "03", "04"]),
            Self::Metal => sound_list!("metal", "place", ["01", "02", "03", "04"]),
            Self::Ice => sound_list!("ice", "place", ["01", "02", "03", "04"]),
            Self::Glass => sound_list!("glass", "place", ["01", "02", "03", "04", "05"]),
            Self::Fabric => sound_list!("fabric", "place", ["01", "02", "03", "04", "05"]),
            Self::Brittle => sound_list!("brittle", "place", ["01", "02", "03", "04", "05"]),
            Self::SmallProp => sound_list!("small_prop", "place", ["01", "02", "03"]),
            Self::Leaves => {
                sound_list!("leaves", "step", ["01", "02", "03", "04", "05", "06", "07"])
            }
            Self::Water => sound_list!(
                "water",
                "step",
                [
                    "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11"
                ]
            ),
        }
    }

    pub fn hit_sounds(&self) -> &'static [&'static str] {
        match self {
            Self::Stone => sound_list!("stone", "hit", ["01", "02", "03", "04", "05"]),
            Self::DeepRock => sound_list!("deep_rock", "hit", ["01", "02", "03", "04", "05"]),
            Self::Basalt => sound_list!("basalt", "hit", ["01", "02", "03", "04", "05"]),
            Self::Masonry => sound_list!("masonry", "hit", ["01", "02", "03", "04"]),
            Self::Ceramic => sound_list!("ceramic", "hit", ["01", "02", "03", "04", "05"]),
            Self::Grass => sound_list!("grass", "hit", ["01", "02", "03", "04", "05"]),
            Self::Dirt => sound_list!("dirt", "hit", ["01", "02", "03", "04", "05"]),
            Self::Sand => sound_list!("sand", "hit", ["01", "02", "03", "04", "05"]),
            Self::Mud => sound_list!("mud", "step", ["01", "02", "03", "04", "05", "06"]),
            Self::Snow => sound_list!("snow", "hit", ["01", "02", "03", "04"]),
            Self::Wood | Self::WoodLight | Self::WoodHeavy => {
                sound_list!("wood", "hit", ["01", "02", "03", "04"])
            }
            Self::Ore => sound_list!("ore", "hit", ["01", "02", "03", "04"]),
            Self::Crystal => sound_list!("crystal", "hit", ["01", "02", "03", "04"]),
            Self::Metal => sound_list!("metal", "hit", ["01", "02", "03", "04"]),
            Self::Ice => sound_list!("ice", "hit", ["01", "02", "03", "04"]),
            Self::Glass => sound_list!("glass", "hit", ["01", "02", "03", "04", "05"]),
            Self::Fabric => sound_list!("fabric", "hit", ["01", "02", "03", "04", "05"]),
            Self::Brittle => sound_list!("brittle", "hit", ["01", "02", "03", "04", "05"]),
            Self::SmallProp => sound_list!("small_prop", "place", ["01", "02", "03"]),
            Self::Leaves => {
                sound_list!("leaves", "step", ["01", "02", "03", "04", "05", "06", "07"])
            }
            Self::Water => sound_list!(
                "water",
                "step",
                [
                    "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11"
                ]
            ),
        }
    }

    pub fn walk_sounds(&self) -> &'static [&'static str] {
        match self {
            Self::Stone => sound_list!("stone", "step", ["01", "02", "03", "04", "05", "06"]),
            Self::DeepRock => {
                sound_list!("deep_rock", "step", ["01", "02", "03", "04", "05", "06"])
            }
            Self::Basalt => sound_list!("basalt", "step", ["01", "02", "03", "04", "05", "06"]),
            Self::Masonry => sound_list!("masonry", "step", ["01", "02", "03", "04", "05", "06"]),
            Self::Ceramic => sound_list!("ceramic", "step", ["01", "02", "03", "04", "05", "06"]),
            Self::Grass => sound_list!("grass", "step", ["01", "02", "03", "04", "05", "06"]),
            Self::Dirt => sound_list!("dirt", "step", ["01", "02", "03", "04", "05", "06"]),
            Self::Sand => sound_list!("sand", "step", ["01", "02", "03", "04", "05", "06"]),
            Self::Mud => sound_list!("mud", "step", ["01", "02", "03", "04", "05", "06"]),
            Self::Snow => sound_list!(
                "snow",
                "step",
                [
                    "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11"
                ]
            ),
            Self::Wood | Self::WoodLight | Self::WoodHeavy | Self::SmallProp => {
                sound_list!("wood", "step", ["01", "02", "03", "04", "05", "06"])
            }
            Self::Ore => sound_list!("ore", "step", ["01", "02", "03", "04", "05", "06"]),
            Self::Crystal => sound_list!("crystal", "step", ["01", "02", "03", "04", "05", "06"]),
            Self::Metal => sound_list!("metal", "step", ["01", "02", "03", "04", "05", "06"]),
            Self::Ice => sound_list!("ice", "step", ["01", "02", "03", "04"]),
            Self::Glass => sound_list!("glass", "step", ["01", "02", "03", "04", "05", "06"]),
            Self::Fabric => sound_list!("fabric", "step", ["01", "02", "03", "04", "05", "06"]),
            Self::Brittle => sound_list!("brittle", "step", ["01", "02", "03", "04", "05", "06"]),
            Self::Leaves => {
                sound_list!("leaves", "step", ["01", "02", "03", "04", "05", "06", "07"])
            }
            Self::Water => sound_list!(
                "water",
                "step",
                [
                    "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11"
                ]
            ),
        }
    }

    pub fn run_sounds(&self) -> &'static [&'static str] {
        match self {
            Self::Snow => sound_list!(
                "snow",
                "run",
                [
                    "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11"
                ]
            ),
            _ => self.walk_sounds(),
        }
    }

    pub fn land_sounds(&self) -> &'static [&'static str] {
        match self {
            Self::Snow => sound_list!(
                "snow",
                "run",
                [
                    "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11"
                ]
            ),
            _ => self.walk_sounds(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    const ALL_MATERIALS: [SoundMaterial; 23] = [
        SoundMaterial::Stone,
        SoundMaterial::DeepRock,
        SoundMaterial::Basalt,
        SoundMaterial::Masonry,
        SoundMaterial::Ceramic,
        SoundMaterial::Grass,
        SoundMaterial::Dirt,
        SoundMaterial::Sand,
        SoundMaterial::Mud,
        SoundMaterial::Snow,
        SoundMaterial::Wood,
        SoundMaterial::WoodLight,
        SoundMaterial::WoodHeavy,
        SoundMaterial::Ore,
        SoundMaterial::Crystal,
        SoundMaterial::Metal,
        SoundMaterial::Ice,
        SoundMaterial::Glass,
        SoundMaterial::Fabric,
        SoundMaterial::Brittle,
        SoundMaterial::SmallProp,
        SoundMaterial::Leaves,
        SoundMaterial::Water,
    ];

    #[test]
    fn representative_voxels_map_correctly() {
        let cases = [
            ("rock_andesite", SoundMaterial::Stone),
            ("rock_granite_cobbled", SoundMaterial::Stone),
            ("rock_obsidian", SoundMaterial::DeepRock),
            ("rock_gabbro", SoundMaterial::DeepRock),
            ("rock_basalt", SoundMaterial::Basalt),
            ("rock_marble", SoundMaterial::Basalt),
            ("deco_granite_bricks", SoundMaterial::Masonry),
            ("deco_plaster_frame", SoundMaterial::Masonry),
            ("soil_terracotta", SoundMaterial::Ceramic),
            ("deco_flower_pot", SoundMaterial::Ceramic),
            ("soil_grass", SoundMaterial::Grass),
            ("soil_moss_carpet", SoundMaterial::Grass),
            ("soil_loam_dirt", SoundMaterial::Dirt),
            ("soil_gravel_rocky", SoundMaterial::Dirt),
            ("soil_sand_common", SoundMaterial::Sand),
            ("soil_seagrass", SoundMaterial::Sand),
            ("soil_mud", SoundMaterial::Mud),
            ("soil_peat_dirt", SoundMaterial::Mud),
            ("soil_loam_tilled", SoundMaterial::Grass),
            ("soil_peat_tilled", SoundMaterial::Grass),
            ("soil_silt_tilled", SoundMaterial::Grass),
            ("soil_snow", SoundMaterial::Snow),
            ("deco_path_snowy", SoundMaterial::Snow),
            ("tree_oak_log", SoundMaterial::Wood),
            ("util_barrel", SoundMaterial::Wood),
            ("tree_birch_log", SoundMaterial::WoodLight),
            ("wild_bamboo_stalk", SoundMaterial::WoodLight),
            ("tree_pine_log", SoundMaterial::WoodHeavy),
            ("tree_mangrove_roots", SoundMaterial::WoodHeavy),
            ("tree_oak_leaves", SoundMaterial::Leaves),
            ("vege_fern", SoundMaterial::Leaves),
            ("ore_metal_iron_raw", SoundMaterial::Ore),
            ("ore_chem_coal_raw", SoundMaterial::Ore),
            ("crystal_solid_amethyst", SoundMaterial::Crystal),
            ("ore_gem_diamond_rough", SoundMaterial::Crystal),
            ("deco_bucket_iron", SoundMaterial::Metal),
            ("liquid_frost_ice", SoundMaterial::Ice),
            ("deco_lamp_warm", SoundMaterial::Glass),
            ("deco_wool", SoundMaterial::Fabric),
            ("util_hay_bale", SoundMaterial::Fabric),
            ("aqua_coral_brain", SoundMaterial::Brittle),
            ("organic_bone", SoundMaterial::Brittle),
            ("deco_torch_fire", SoundMaterial::SmallProp),
            ("util_tnt", SoundMaterial::SmallProp),
            ("liquid_water", SoundMaterial::Water),
            ("water_occupied", SoundMaterial::Water),
        ];

        for (id, expected) in cases {
            let voxel = Voxel::from_id(id).unwrap_or_else(|| panic!("unknown voxel id: {id}"));
            assert_eq!(
                SoundMaterial::from_voxel(voxel),
                expected,
                "voxel {id} mapped unexpectedly"
            );
        }
    }

    #[test]
    fn all_sound_paths_exist_on_disk() {
        let assets_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        for mat in ALL_MATERIALS {
            let lists = [
                ("break", mat.break_sounds()),
                ("place", mat.place_sounds()),
                ("hit", mat.hit_sounds()),
                ("walk", mat.walk_sounds()),
                ("run", mat.run_sounds()),
                ("land", mat.land_sounds()),
            ];
            for (kind, paths) in lists {
                assert!(!paths.is_empty(), "{mat:?} has empty {kind} sound list");
                for rel in paths {
                    let full = assets_dir.join(rel);
                    assert!(
                        full.is_file(),
                        "missing sound file for {mat:?} ({kind}): {}",
                        full.display()
                    );
                }
            }
        }
    }
}
