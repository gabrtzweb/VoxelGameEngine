use bevy::{
    input::mouse::AccumulatedMouseScroll, picking::hover::Hovered, prelude::*, ui::Pressed,
    ui_widgets::Button, window::PrimaryWindow,
};

use crate::{
    core::{AppFont, FontSource, text_shadow_default},
    gameplay::BlockIcons,
    player::hotbar::{HOTBAR_SLOT_COUNT, Hotbar},
    player::inventory::{
        PLAYER_INVENTORY_COLS, PLAYER_INVENTORY_ROWS, PLAYER_INVENTORY_SLOTS, PlayerInventory,
    },
    world::Voxel,
};

use super::{HeldInventoryItem, MenuState};

pub const GUI_SCALE: f32 = 4.0;

pub const WINDOW_WIDTH: f32 = 480.0 * GUI_SCALE; // 1920 px
pub const WINDOW_HEIGHT: f32 = 270.0 * GUI_SCALE; // 1080 px

pub const CATALOG_COLS: usize = 9;
pub const CATALOG_VISIBLE_ROWS: usize = 9;
pub const CATALOG_VISIBLE_SLOTS: usize = CATALOG_COLS * CATALOG_VISIBLE_ROWS; // 81 slots

pub const INVENTORY_SLOT_X_COORDS: [f32; 9] = [
    156.0, 175.0, 194.0, 213.0, 232.0, 251.0, 270.0, 289.0, 308.0,
];
pub const INVENTORY_ROW_Y_COORDS: [f32; 4] = [150.0, 168.0, 186.0, 204.0];
pub const HOTBAR_ROW_Y: f32 = 228.0;

pub const CATALOG_ROW_Y_COORDS: [f32; 9] =
    [60.0, 78.0, 96.0, 114.0, 132.0, 150.0, 168.0, 186.0, 204.0];

pub const CREATIVE_TAB_X: f32 = 128.0;
pub const CREATIVE_TAB_Y_COORDS: [f32; 9] =
    [65.0, 84.0, 103.0, 122.0, 141.0, 160.0, 179.0, 198.0, 217.0];

pub const AVAILABLE_BLOCKS: [Voxel; Voxel::ALL.len()] = Voxel::ALL;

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
            Self::All => Voxel::LoamGrass,
            Self::Rocks => Voxel::Dolomite,
            Self::Trees => Voxel::OakLog,
            Self::Soils => Voxel::LoamDirt,
            Self::Ores => Voxel::CrystalAmethystCluster,
            Self::Vegetation => Voxel::FungiAmanita,
            Self::Organics => Voxel::FleshBlock,
            Self::Decorations => Voxel::BrickRed,
            Self::Lighting => Voxel::EmitTorchFire,
        }
    }

    /// Classifies a voxel primarily by its texture-name prefix (`rock_`, `soil_`, `tree_`,
    /// `aqua_`, `vege_`, `fungi_`, `bio_`, `organic_`, `nest_`, `deco_`, `emit_`, `util_`,
    /// `liquid_`, `frost_`), with a few id-based overrides for blocks whose texture is
    /// borrowed from their host rock (ores/gems) or that have no texture (speleothems).
    pub fn matches(self, voxel: Voxel) -> bool {
        let id = voxel.id();
        let tex = voxel.texture_name().unwrap_or("");

        // Ores & gems embedded in rocks reuse the host rock texture, so detect them by id.
        let is_ore = id.starts_with("ore_") || id.starts_with("gem_") || id.starts_with("crystal_");
        // Animal burrows reuse soil textures but belong with fauna.
        let is_burrow = id.ends_with("_burrow");
        // Paths are terrain even though their texture lives under deco_.
        let is_path = id.starts_with("path_");
        let is_moss = id.starts_with("moss_");
        // Marine flora (kelp, seagrass, algae...) — vege_ textures that are not coral fans.
        let is_marine_flora =
            tex.starts_with("vege_") && !id.contains("coral") && id != "bone_worms";

        // Rock outcrop variants (grass/snow on rock matrices) belong in both Soils and Rocks.
        let is_rock_outcrop = matches!(
            voxel,
            Voxel::AndesiteGrass
                | Voxel::AndesiteSnow
                | Voxel::ArgilliteGrass
                | Voxel::ArgilliteSnow
                | Voxel::BasaltGrass
                | Voxel::BasaltSnow
                | Voxel::ChalkGrass
                | Voxel::ChalkSnow
                | Voxel::DolomiteGrass
                | Voxel::DolomiteSnow
                | Voxel::GraniteGrass
                | Voxel::GraniteSnow
                | Voxel::LimestoneGrass
                | Voxel::LimestoneSnow
        );

        match self {
            Self::All => true,
            Self::Rocks => {
                !is_ore
                    && (tex.starts_with("rock_")
                        || tex.starts_with("cave_")
                        || is_rock_outcrop
                        || id.starts_with("pebble_")
                        || id.starts_with("dripstone_")
                        || id.starts_with("speleothem_")
                        || id.starts_with("fossil_"))
            }
            Self::Trees => tex.starts_with("tree_") || id == "stick_pile" || id == "item_stick",
            Self::Soils => {
                (tex.starts_with("soil_") && !is_burrow)
                    || is_path
                    || is_rock_outcrop
                    || id.starts_with("drop_clay_")
                    || id.starts_with("drop_sand_")
                    || id.starts_with("drop_mud_clump_")
            }
            Self::Ores => {
                is_ore
                    || id.starts_with("drop_raw_")
                    || id.starts_with("drop_gem_")
                    || id.starts_with("drop_crystal_")
            }
            Self::Vegetation => {
                tex.starts_with("fungi_")
                    || is_moss
                    || is_marine_flora
                    || tex.starts_with("aqua_")
                    || tex.starts_with("vege_")
                    || tex.starts_with("flower_")
                    || id.starts_with("wild_")
                    || id.starts_with("item_")
                    || id.contains("melon")
                    || id.contains("pumpkin")
                    || id == "stick_pile"
                    || id == "drop_kelp"
                    || id == "drop_bull_kelp"
                    || id == "drop_rice_panicle"
                    || id == "drop_moss_clump"
                    || id.starts_with("food_")
                    || id.starts_with("drink_")
            }
            Self::Organics => {
                tex.starts_with("bio_")
                    || tex.starts_with("organic_")
                    || tex.starts_with("nest_")
                    || is_burrow
                    || id.starts_with("drop_slime")
                    || id.starts_with("drop_jelly")
                    || id.starts_with("drop_honey")
                    || id == "drop_bone"
                    || id == "drop_feather"
                    || id == "drop_leather"
                    || id == "drop_nautilus_shell"
                    || id == "drop_tallow"
                    || id.starts_with("drop_rabbit_")
            }
            Self::Decorations => tex.starts_with("deco_") && !is_path,
            Self::Lighting => {
                tex.starts_with("emit_")
                    || tex.starts_with("util_")
                    || tex.starts_with("liquid_")
                    || tex.starts_with("frost_")
                    || id.starts_with("tool_")
                    || id.starts_with("craft_")
                    || id.starts_with("equip_")
                    || id == "deco_candle_lit"
            }
        }
    }
}

/// Normalizes a string for case-insensitive, accent-insensitive search & alphabetical sorting.
fn normalize_search_key(s: &str) -> String {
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

fn primary_category_rank(v: Voxel) -> u8 {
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
fn sub_family_rank(v: Voxel) -> u8 {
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
        if id.starts_with("speleothem_") || id.starts_with("dripstone_") || id.starts_with("fossil_") {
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
        if id.ends_with("_dirt") || id.ends_with("_coarse") || id.ends_with("_rooted") || id.ends_with("_tilled") || id.ends_with("_cracked") || id.ends_with("_hardpan") || id.ends_with("_icy") {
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
        if id.ends_with("_wood") || id.ends_with("_bark") {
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
                || v == Voxel::VegeCaveVinesPlant
                || v == Voxel::KelpPlant
                || v == Voxel::BullKelpPlant
                || v.is_crop_stage()
                || v.is_unlit_variant()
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

pub fn total_filtered_rows(filtered_count: usize) -> usize {
    filtered_count
        .div_ceil(CATALOG_COLS)
        .max(CATALOG_VISIBLE_ROWS)
}

pub fn max_filtered_scroll(filtered_count: usize) -> usize {
    total_filtered_rows(filtered_count).saturating_sub(CATALOG_VISIBLE_ROWS)
}

/// The active inventory view mode.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InventoryTab {
    #[default]
    Creative,
    Player,
}

#[derive(Resource, Default)]
pub struct InventoryScrollState {
    pub scroll_row: usize,
    #[allow(dead_code)]
    pub is_dragging_thumb: bool,
}

#[derive(Resource, Default, Debug, Clone)]
pub struct CreativeSearchQuery {
    pub query: String,
    pub is_focused: bool,
    pub cursor: usize,
    pub selection: Option<(usize, usize)>,
}

#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActiveCreativeCategory(pub CreativeCategory);

#[derive(Component)]
pub struct CreativeSearchBar;

#[derive(Component)]
pub struct CreativeSearchText;

#[derive(Component)]
pub struct InventoryMenuEntity;

#[derive(Component)]
pub struct InventoryMenuRoot;

#[derive(Component)]
pub struct InventoryCard;

#[derive(Component)]
pub struct InventoryToggleTabButton;

#[derive(Component)]
pub struct CategoryTabButton {
    pub category: CreativeCategory,
}

#[derive(Component)]
pub struct CategoryTabSelectionDock;

#[derive(Component)]
pub struct InventoryCatalogSlot {
    #[allow(dead_code)]
    pub slot_index: usize,
    pub voxel: Option<Voxel>,
}

#[derive(Component)]
pub struct InventoryCatalogSlotIcon {
    #[allow(dead_code)]
    pub slot_index: usize,
}

#[derive(Component)]
pub struct PlayerStorageSlot {
    pub slot_index: usize,
}

#[derive(Component)]
pub struct PlayerStorageSlotIcon {
    pub slot_index: usize,
}

#[derive(Component)]
pub struct PlayerStorageSlotCount {
    pub slot_index: usize,
}

#[derive(Component)]
pub struct InventoryOffhandSlot;

#[derive(Component)]
pub struct InventoryUtilitySlot;

#[derive(Component)]
pub struct InventoryOffhandIcon;

#[derive(Component)]
pub struct InventoryOffhandPlaceholder;

#[derive(Component)]
pub struct InventoryOffhandCount;

#[derive(Component)]
pub struct InventoryUtilityIcon;

#[derive(Component)]
pub struct InventoryUtilityPlaceholder;

#[derive(Component)]
struct InventoryEquipSlotTooltip {
    loc_key: &'static str,
    fallback: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AccessorySlotKind {
    Necklace,
    Ring,
}

impl AccessorySlotKind {
    fn accepts(self, v: Voxel) -> bool {
        match self {
            Self::Necklace => v.is_necklace(),
            Self::Ring => v.is_ring(),
        }
    }
}

#[derive(Component)]
struct InventoryAccessorySlot(AccessorySlotKind);

#[derive(Component)]
struct InventoryAccessoryIcon(AccessorySlotKind);

#[derive(Component)]
struct InventoryAccessoryPlaceholder(AccessorySlotKind);

#[derive(Component)]
pub struct InventoryHotbarSlot {
    pub index: usize,
}

#[derive(Component)]
pub struct InventoryHotbarSlotIcon {
    pub index: usize,
}

#[derive(Component)]
pub struct InventoryHotbarSlotCount {
    pub index: usize,
}

#[derive(Component)]
pub struct SlotHoverHighlight;

#[derive(Component)]
pub struct InventoryScrollTrack;

#[derive(Component)]
pub struct InventoryScrollThumb;

#[derive(Component)]
pub struct InventoryTooltipBox;

#[derive(Component)]
pub struct InventoryTooltipText;

#[derive(Component)]
pub struct ActionBtnHover;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum InventoryAction {
    Sort,
    Lock,
    TransferUp,
    TransferDown,
}

#[derive(Resource, Default)]
struct PocketCraftingState {
    selected_idx: usize,
}

#[derive(Component)]
struct PocketRecipeButton(usize);

#[derive(Component)]
struct PocketPreviewNameText;

#[derive(Component)]
struct PocketPreviewIcon;

#[derive(Component)]
struct PocketPreviewIngredientsText;

#[derive(Component)]
struct InvCharPreviewBox;

#[derive(Component)]
struct InvCharPreviewCamera;

#[derive(Component)]
struct InvCharPreviewRoot;

#[derive(Component)]
struct InvCharPreviewHead;

#[derive(Component)]
struct InvCharPreviewTorso;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum InvCharPreviewLimbKind {
    Torso,
    Head,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
}

#[derive(Resource)]
struct InventoryCharPreviewAssets {
    image: Handle<Image>,
    last_subrace: Option<crate::player::CharacterSubrace>,
    last_mesh_sig: Option<(
        crate::player::HairStyle,
        crate::player::BeardStyle,
        crate::player::CharacterGender,
    )>,
    yaw: f32,
    head_yaw: f32,
    head_pitch: f32,
}

#[derive(Component)]
struct InvCharNameLabel;

#[derive(Component)]
struct InvCharSubraceLabel;

#[derive(Component)]
struct InvStatHealthText;

#[derive(Component)]
struct InvStatStaminaText;

#[derive(Component)]
struct InvStatDefenseText;

#[derive(Component)]
struct InvStatSpeedText;

struct PocketRecipeStub {
    voxel: Voxel,
    ingredients: &'static [(u8, Voxel)],
}

impl PocketRecipeStub {
    fn localized_name(&self, loc: Option<&crate::core::Localization>) -> String {
        loc.map_or_else(
            || self.voxel.label().to_uppercase(),
            |l| l.t_block(self.voxel).to_uppercase(),
        )
    }

    fn localized_ingredients(&self, loc: Option<&crate::core::Localization>) -> String {
        self.ingredients
            .iter()
            .map(|(qty, v)| {
                let name = loc.map_or_else(
                    || v.label().to_string(),
                    |l| l.t_block(*v).to_string(),
                );
                format!("{qty}x {name}")
            })
            .collect::<Vec<_>>()
            .join("  •  ")
    }
}

const POCKET_RECIPES: [PocketRecipeStub; 9] = [
    PocketRecipeStub {
        voxel: Voxel::Campfire,
        ingredients: &[(4, Voxel::OakLog), (2, Voxel::ItemFlintShard)],
    },
    PocketRecipeStub {
        voxel: Voxel::EmitTorchFire,
        ingredients: &[(1, Voxel::ItemStick), (1, Voxel::ItemPlantFiber)],
    },
    PocketRecipeStub {
        voxel: Voxel::ToolFireStarter,
        ingredients: &[(2, Voxel::ItemFlintShard), (1, Voxel::ItemPlantString)],
    },
    PocketRecipeStub {
        voxel: Voxel::ToolFlintPickaxe,
        ingredients: &[(3, Voxel::ItemFlintShard), (2, Voxel::ItemStick)],
    },
    PocketRecipeStub {
        voxel: Voxel::ToolFlintAxe,
        ingredients: &[(3, Voxel::ItemFlintShard), (2, Voxel::ItemStick)],
    },
    PocketRecipeStub {
        voxel: Voxel::ToolFlintShovel,
        ingredients: &[(1, Voxel::ItemFlintShard), (2, Voxel::ItemStick)],
    },
    PocketRecipeStub {
        voxel: Voxel::ToolFlintHoe,
        ingredients: &[(2, Voxel::ItemFlintShard), (2, Voxel::ItemStick)],
    },
    PocketRecipeStub {
        voxel: Voxel::ToolFlintKnife,
        ingredients: &[(1, Voxel::ItemFlintShard), (1, Voxel::ItemStick)],
    },
    PocketRecipeStub {
        voxel: Voxel::ToolFlintHammer,
        ingredients: &[(4, Voxel::ItemFlintShard), (2, Voxel::ItemStick)],
    },
];

pub struct InventoryMenuPlugin;

impl Plugin for InventoryMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InventoryScrollState>()
            .init_resource::<InventoryTab>()
            .init_resource::<CreativeSearchQuery>()
            .init_resource::<ActiveCreativeCategory>()
            .init_resource::<PocketCraftingState>()
            .add_systems(Startup, setup_inventory_character_preview)
            .add_systems(OnEnter(MenuState::Inventory), spawn_inventory_menu)
            .add_systems(OnExit(MenuState::Inventory), despawn_inventory_menu)
            .add_systems(
                Update,
                (
                    handle_creative_toggle_interaction,
                    handle_category_tab_interaction,
                    handle_creative_search_input,
                    handle_inventory_scroll,
                    handle_inventory_action_buttons,
                    handle_inventory_slot_interaction,
                    handle_pocket_crafting_selection,
                    sync_inventory_character_panel,
                    update_inventory_tooltip,
                    sync_inventory_hotbar_icons,
                )
                    .chain()
                    .run_if(in_state(MenuState::Inventory)),
            );
    }
}

fn setup_inventory_character_preview(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    use bevy::camera::{ClearColorConfig, RenderTarget, visibility::RenderLayers};
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
    use crate::player::{CharacterSubrace, model::PIXEL_SCALE};

    let size = Extent3d {
        width: 256,
        height: 400,
        depth_or_array_layers: 1,
    };
    let mut image = Image {
        data: Some(vec![0u8; (size.width * size.height * 4) as usize]),
        ..default()
    };
    image.texture_descriptor.size = size;
    image.texture_descriptor.dimension = TextureDimension::D2;
    image.texture_descriptor.format = TextureFormat::Bgra8UnormSrgb;
    image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    let image_handle = images.add(image);

    let preview_layer = RenderLayers::layer(7);

    // Isolated 3D camera framed generously for tall Elves (~2.02m) and short Dwarves (~1.42m)
    commands.spawn((
        InvCharPreviewCamera,
        Camera3d::default(),
        Camera {
            order: -2,
            is_active: false,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
        RenderTarget::Image(image_handle.clone().into()),
        Transform::from_xyz(0.0, 1.12, 3.30).looking_at(Vec3::new(0.0, 0.96, 0.0), Vec3::Y),
        preview_layer.clone(),
    ));

    // Soft ground contact shadow disc beneath the character's feet
    let shadow_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.0, 0.0, 0.0, 0.56),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Circle::new(0.56))),
        MeshMaterial3d(shadow_mat),
        Transform::from_xyz(0.0, 0.005, 0.0)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(1.0, 0.78, 1.0)),
        preview_layer.clone(),
    ));

    // Clean studio lighting on layer 7 so the preview hero is always crisp and well-lit
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.97, 0.92),
            illuminance: 14_000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(2.5, 4.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
        preview_layer.clone(),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb(0.68, 0.80, 1.0),
            intensity: 45_000.0,
            range: 12.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-2.2, 1.8, 2.2),
        preview_layer.clone(),
    ));

    let subrace = CharacterSubrace::default();
    let rig_race = subrace.rig_race();

    let skin_mat = materials.add(StandardMaterial {
        base_color: subrace.skin_color(),
        perceptual_roughness: 0.85,
        reflectance: 0.2,
        cull_mode: None,
        ..default()
    });
    let torso_mat = materials.add(StandardMaterial {
        base_color: subrace.torso_color(),
        perceptual_roughness: 0.85,
        reflectance: 0.2,
        cull_mode: None,
        ..default()
    });
    let arms_mat = materials.add(StandardMaterial {
        base_color: subrace.arms_color(),
        perceptual_roughness: 0.85,
        reflectance: 0.2,
        cull_mode: None,
        ..default()
    });
    let legs_mat = materials.add(StandardMaterial {
        base_color: subrace.legs_color(),
        perceptual_roughness: 0.85,
        reflectance: 0.2,
        cull_mode: None,
        ..default()
    });

    let root = commands
        .spawn((
            InvCharPreviewRoot,
            Transform::from_rotation(Quat::from_rotation_y(0.32)),
            Visibility::Visible,
            preview_layer.clone(),
        ))
        .id();

    let torso = commands
        .spawn((
            InvCharPreviewTorso,
            InvCharPreviewLimbKind::Torso,
            Mesh3d(meshes.add(crate::player::model::build_torso_mesh(
                rig_race,
                crate::player::CharacterGender::default(),
            ))),
            MeshMaterial3d(torso_mat.clone()),
            Transform::from_translation(Vec3::new(0.0, 12.0 * PIXEL_SCALE, 0.0)),
            preview_layer.clone(),
        ))
        .id();

    let head = commands
        .spawn((
            InvCharPreviewHead,
            InvCharPreviewLimbKind::Head,
            Mesh3d(meshes.add(crate::player::model::build_head_mesh(
                rig_race,
                crate::player::HairStyle::default(),
                crate::player::BeardStyle::default(),
            ))),
            MeshMaterial3d(skin_mat.clone()),
            Transform::from_translation(Vec3::new(0.0, 12.0 * PIXEL_SCALE, 0.0)),
            preview_layer.clone(),
        ))
        .id();

    let left_arm = commands
        .spawn((
            InvCharPreviewLimbKind::LeftArm,
            Mesh3d(meshes.add(crate::player::model::build_left_arm_mesh())),
            MeshMaterial3d(arms_mat.clone()),
            Transform::from_translation(Vec3::new(6.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 0.0))
                .with_rotation(Quat::from_rotation_z(0.07)),
            preview_layer.clone(),
        ))
        .id();

    let right_arm = commands
        .spawn((
            InvCharPreviewLimbKind::RightArm,
            Mesh3d(meshes.add(crate::player::model::build_right_arm_mesh())),
            MeshMaterial3d(arms_mat.clone()),
            Transform::from_translation(Vec3::new(-6.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 0.0))
                .with_rotation(Quat::from_rotation_z(-0.07)),
            preview_layer.clone(),
        ))
        .id();

    let left_leg = commands
        .spawn((
            InvCharPreviewLimbKind::LeftLeg,
            Mesh3d(meshes.add(crate::player::model::build_left_leg_mesh())),
            MeshMaterial3d(legs_mat.clone()),
            Transform::from_translation(Vec3::new(2.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 0.0)),
            preview_layer.clone(),
        ))
        .id();

    let right_leg = commands
        .spawn((
            InvCharPreviewLimbKind::RightLeg,
            Mesh3d(meshes.add(crate::player::model::build_right_leg_mesh())),
            MeshMaterial3d(legs_mat.clone()),
            Transform::from_translation(Vec3::new(-2.0 * PIXEL_SCALE, 12.0 * PIXEL_SCALE, 0.0)),
            preview_layer,
        ))
        .id();

    commands
        .entity(torso)
        .add_children(&[head, left_arm, right_arm]);
    commands
        .entity(root)
        .add_children(&[torso, left_leg, right_leg]);

    commands.insert_resource(InventoryCharPreviewAssets {
        image: image_handle,
        last_subrace: None,
        last_mesh_sig: None,
        yaw: 0.22,
        head_yaw: 0.0,
        head_pitch: 0.0,
    });
}

fn handle_pocket_crafting_selection(
    mouse: Res<ButtonInput<MouseButton>>,
    mut state: ResMut<PocketCraftingState>,
    icons: Option<Res<BlockIcons>>,
    loc: Option<Res<crate::core::Localization>>,
    mut recipe_btns: Query<(&Hovered, &PocketRecipeButton, &mut BackgroundColor, &mut BorderColor)>,
    mut name_q: Query<&mut Text, (With<PocketPreviewNameText>, Without<PocketPreviewIngredientsText>)>,
    mut ing_q: Query<&mut Text, (With<PocketPreviewIngredientsText>, Without<PocketPreviewNameText>)>,
    mut icon_q: Query<&mut ImageNode, With<PocketPreviewIcon>>,
) {
    let clicked = mouse.just_pressed(MouseButton::Left);
    let mut newly_selected = None;

    for (hovered, btn, mut bg, mut border) in &mut recipe_btns {
        if clicked && hovered.get() {
            state.selected_idx = btn.0;
            newly_selected = Some(btn.0);
        }
        let is_sel = btn.0 == state.selected_idx;
        if is_sel {
            bg.0 = crate::menu::theme::palette::BTN_HOVER_BG;
            *border = BorderColor::all(crate::menu::theme::palette::ACCENT_LINE);
        } else if hovered.get() {
            bg.0 = crate::menu::theme::palette::SLOT_HOVER_BG;
            *border = BorderColor::all(crate::menu::theme::palette::SLOT_HOVER_BORDER);
        } else {
            bg.0 = crate::menu::theme::palette::SLOT_BG;
            *border = BorderColor::all(crate::menu::theme::palette::SLOT_BORDER);
        }
    }

    if let Some(idx) = newly_selected
        && let Some(recipe) = POCKET_RECIPES.get(idx)
    {
        let r_name = recipe.localized_name(loc.as_deref());
        let r_ing = recipe.localized_ingredients(loc.as_deref());
        for mut txt in &mut name_q {
            txt.0 = r_name.clone();
        }
        for mut txt in &mut ing_q {
            txt.0 = r_ing.clone();
        }
        if let Some(ref ic) = icons {
            let handle = ic.get(recipe.voxel);
            for mut img in &mut icon_q {
                img.image = handle.clone();
            }
        }
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn sync_inventory_character_panel(
    time: Res<Time<Real>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut motion_evr: MessageReader<bevy::input::mouse::MouseMotion>,
    (selected_subrace, appearance, char_mat, vitals, loc, ui_scale): (
        Option<Res<crate::player::SelectedSubrace>>,
        Option<Res<crate::player::CharacterAppearance>>,
        Option<Res<crate::player::PlayerCharacterMaterial>>,
        Option<Res<crate::player::PlayerVitals>>,
        Option<Res<crate::core::Localization>>,
        Option<Res<UiScale>>,
    ),
    mut preview_assets: Option<ResMut<InventoryCharPreviewAssets>>,
    mut meshes: ResMut<Assets<Mesh>>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    (
        mut preview_cam_q,
        mut preview_root_q,
        mut preview_limbs_q,
        mut preview_head_q,
        mut preview_torso_q,
        mut preview_img_q,
    ): (
        Query<&mut Camera, With<InvCharPreviewCamera>>,
        Query<&mut Transform, (With<InvCharPreviewRoot>, Without<InvCharPreviewLimbKind>)>,
        Query<
            (
                &InvCharPreviewLimbKind,
                &mut Transform,
                &mut MeshMaterial3d<StandardMaterial>,
            ),
            Without<InvCharPreviewRoot>,
        >,
        Query<&mut Mesh3d, (With<InvCharPreviewHead>, Without<InvCharPreviewTorso>)>,
        Query<&mut Mesh3d, (With<InvCharPreviewTorso>, Without<InvCharPreviewHead>)>,
        Query<(&Hovered, &mut ImageNode, &UiGlobalTransform), With<InvCharPreviewBox>>,
    ),
    (mut name_q, mut sub_q, mut hp_q, mut stam_q, mut def_q, mut spd_q): (
        Query<
            &mut Text,
            (
                With<InvCharNameLabel>,
                Without<InvCharSubraceLabel>,
                Without<InvStatHealthText>,
                Without<InvStatStaminaText>,
                Without<InvStatDefenseText>,
                Without<InvStatSpeedText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<InvCharSubraceLabel>,
                Without<InvCharNameLabel>,
                Without<InvStatHealthText>,
                Without<InvStatStaminaText>,
                Without<InvStatDefenseText>,
                Without<InvStatSpeedText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<InvStatHealthText>,
                Without<InvCharNameLabel>,
                Without<InvCharSubraceLabel>,
                Without<InvStatStaminaText>,
                Without<InvStatDefenseText>,
                Without<InvStatSpeedText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<InvStatStaminaText>,
                Without<InvCharNameLabel>,
                Without<InvCharSubraceLabel>,
                Without<InvStatHealthText>,
                Without<InvStatDefenseText>,
                Without<InvStatSpeedText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<InvStatDefenseText>,
                Without<InvCharNameLabel>,
                Without<InvCharSubraceLabel>,
                Without<InvStatHealthText>,
                Without<InvStatStaminaText>,
                Without<InvStatSpeedText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<InvStatSpeedText>,
                Without<InvCharNameLabel>,
                Without<InvCharSubraceLabel>,
                Without<InvStatHealthText>,
                Without<InvStatStaminaText>,
                Without<InvStatDefenseText>,
            ),
        >,
    ),
) {
    use crate::player::model::PIXEL_SCALE;

    let subrace = selected_subrace.map_or(crate::player::CharacterSubrace::default(), |s| s.0);
    let rig_race = subrace.rig_race();
    let mut props = rig_race.proportions();
    if let Some(ref app) = appearance {
        let (tx, ax, sh) = app.body_build.width_multipliers();
        let gm = app.gender.shoulder_multiplier();
        props.torso_scale.x *= tx * gm;
        props.arm_scale.x *= ax * gm;
        props.arm_scale.z *= ax;
        props.shoulder_spread *= sh * gm;
    }
    let attrs = subrace.attributes();

    // Activate isolated 3D preview camera while Inventory is open
    for mut cam in &mut preview_cam_q {
        if !cam.is_active {
            cam.is_active = true;
        }
    }

    // Drag left mouse on the character box to rotate the live 3D hero!
    let mut drag_dx = 0.0f32;
    for ev in motion_evr.read() {
        drag_dx += ev.delta.x;
    }

    let cursor_pos = window_q.single().ok().and_then(|w| w.cursor_position());
    let scale = ui_scale.map_or(1.0, |s| s.0);
    let dt = time.delta_secs().min(0.1);

    let mut box_hovered = false;
    let mut box_center_px: Option<Vec2> = None;

    if let Some(ref mut pa) = preview_assets {
        for (hovered, mut img, ui_gt) in &mut preview_img_q {
            if hovered.get() {
                box_hovered = true;
            }
            if img.image != pa.image {
                img.image = pa.image.clone();
            }
            box_center_px = Some(ui_gt.translation * scale);
        }

        if box_hovered && mouse.pressed(MouseButton::Left) {
            pa.yaw += drag_dx * 0.012;
        }

        // Minecraft-style mouse-tracking head look (smoothly tracks cursor)
        let (target_head_yaw, target_head_pitch) =
            if let (Some(cursor), Some(center)) = (cursor_pos, box_center_px) {
                let head_screen = Vec2::new(center.x, center.y - 42.0 * scale);
                let dx = cursor.x - head_screen.x;
                let dy = cursor.y - head_screen.y;
                let world_yaw = (dx * 0.0024).clamp(-0.75, 0.75);
                let mut rel_yaw = (world_yaw - pa.yaw) % std::f32::consts::TAU;
                if rel_yaw > std::f32::consts::PI {
                    rel_yaw -= std::f32::consts::TAU;
                } else if rel_yaw < -std::f32::consts::PI {
                    rel_yaw += std::f32::consts::TAU;
                }
                let hy = rel_yaw.clamp(-0.78, 0.78);
                let hp = (dy * 0.0022).clamp(-0.36, 0.40);
                (hy, hp)
            } else {
                (0.0, 0.0)
            };

        let lerp_t = (dt * 12.0).min(1.0);
        pa.head_yaw += (target_head_yaw - pa.head_yaw) * lerp_t;
        pa.head_pitch += (target_head_pitch - pa.head_pitch) * lerp_t;

        let breathe = (time.elapsed_secs() * 2.2).sin() * 0.018;
        let gentle_yaw = (time.elapsed_secs() * 1.1).sin() * 0.03;

        // Apply true race root scale & rotation
        for mut tf in &mut preview_root_q {
            tf.scale = props.root_scale;
            tf.rotation = Quat::from_rotation_y(pa.yaw + gentle_yaw);
        }

        // Apply true race proportions to every limb (matches src/player/model.rs 100%)
        let hip_y = 12.0 * PIXEL_SCALE * props.leg_scale.y;
        let shoulder_x = 6.0 * PIXEL_SCALE * props.shoulder_spread;
        let hip_x = 2.0 * PIXEL_SCALE * props.hip_spread;

        for (limb, mut tf, mut mat3d) in &mut preview_limbs_q {
            if let Some(ref cm) = char_mat
                && mat3d.0 != cm.material
            {
                mat3d.0 = cm.material.clone();
            }
            match limb {
                InvCharPreviewLimbKind::Torso => {
                    tf.scale = props.torso_scale;
                    tf.translation = Vec3::new(0.0, hip_y, 0.0);
                    tf.rotation = Quat::from_rotation_x(breathe * 0.5);
                }
                InvCharPreviewLimbKind::Head => {
                    tf.scale = props.head_scale / props.torso_scale;
                    tf.translation = Vec3::new(0.0, 12.0 * PIXEL_SCALE, 0.0);
                    tf.rotation = Quat::from_rotation_y(pa.head_yaw)
                        * Quat::from_rotation_x(pa.head_pitch - breathe * 0.3);
                }
                InvCharPreviewLimbKind::LeftArm => {
                    tf.scale = props.arm_scale / props.torso_scale;
                    tf.translation =
                        Vec3::new(shoulder_x / props.torso_scale.x, 12.0 * PIXEL_SCALE, 0.0);
                    tf.rotation = Quat::from_rotation_x(breathe) * Quat::from_rotation_z(0.07);
                }
                InvCharPreviewLimbKind::RightArm => {
                    tf.scale = props.arm_scale / props.torso_scale;
                    tf.translation =
                        Vec3::new(-shoulder_x / props.torso_scale.x, 12.0 * PIXEL_SCALE, 0.0);
                    tf.rotation = Quat::from_rotation_x(-breathe) * Quat::from_rotation_z(-0.07);
                }
                InvCharPreviewLimbKind::LeftLeg => {
                    tf.scale = props.leg_scale;
                    tf.translation = Vec3::new(hip_x, hip_y, 0.0);
                    tf.rotation = Quat::IDENTITY;
                }
                InvCharPreviewLimbKind::RightLeg => {
                    tf.scale = props.leg_scale;
                    tf.translation = Vec3::new(-hip_x, hip_y, 0.0);
                    tf.rotation = Quat::IDENTITY;
                }
            }
        }

        let mesh_sig = appearance.as_ref().map_or(
            (
                crate::player::HairStyle::default(),
                crate::player::BeardStyle::default(),
                crate::player::CharacterGender::default(),
            ),
            |a| (a.hair_style, a.beard_style, a.gender),
        );
        if pa.last_subrace != Some(subrace) || pa.last_mesh_sig != Some(mesh_sig) {
            pa.last_subrace = Some(subrace);
            pa.last_mesh_sig = Some(mesh_sig);
            let head_h = meshes.add(crate::player::model::build_head_mesh(
                rig_race,
                mesh_sig.0,
                mesh_sig.1,
            ));
            let torso_h = meshes.add(crate::player::model::build_torso_mesh(rig_race, mesh_sig.2));
            for mut m3d in &mut preview_head_q {
                m3d.0 = head_h.clone();
            }
            for mut m3d in &mut preview_torso_q {
                m3d.0 = torso_h.clone();
            }
        }
    }

    if let Some(ref app) = appearance {
        let hero_name = if app.name.trim().is_empty() {
            "ADVENTURER".to_string()
        } else {
            app.name.trim().to_uppercase()
        };
        for mut txt in &mut name_q {
            if txt.0 != hero_name {
                txt.0 = hero_name.clone();
            }
        }
    }

    let sub_name = format!(" - {}", subrace.display_name(loc.as_deref()));
    for mut txt in &mut sub_q {
        if txt.0 != sub_name {
            txt.0 = sub_name.clone();
        }
    }

    let (hp_cur, hp_max, st_cur, st_max) = vitals.as_ref().map_or(
        (
            attrs.max_health as f32,
            attrs.max_health as f32,
            attrs.max_stamina as f32,
            attrs.max_stamina as f32,
        ),
        |v| (v.health, v.max_health, v.stamina, v.max_stamina),
    );

    let hp_str = format!("{}/{}", hp_cur.round() as i32, hp_max.round() as i32);
    for mut txt in &mut hp_q {
        if txt.0 != hp_str {
            txt.0 = hp_str.clone();
        }
    }

    let stam_str = format!("{}/{}", st_cur.round() as i32, st_max.round() as i32);
    for mut txt in &mut stam_q {
        if txt.0 != stam_str {
            txt.0 = stam_str.clone();
        }
    }

    let def_str = format!("{}", attrs.defense);
    for mut txt in &mut def_q {
        if txt.0 != def_str {
            txt.0 = def_str.clone();
        }
    }

    let spd_str = format!("{}%", (attrs.move_speed_multiplier * 100.0).round() as i32);
    for mut txt in &mut spd_q {
        if txt.0 != spd_str {
            txt.0 = spd_str.clone();
        }
    }
}

fn spawn_inventory_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    hotbar: Res<Hotbar>,
    player_inv: Res<PlayerInventory>,
    icons: Res<BlockIcons>,
    mut tab_state: ResMut<InventoryTab>,
    mut last_was_creative: Local<Option<bool>>,
    game_mode: Option<Res<crate::player::GameMode>>,
    active_cat: Res<ActiveCreativeCategory>,
    scroll_state: Res<InventoryScrollState>,
    search_query: Res<CreativeSearchQuery>,
    app_font: Option<Res<AppFont>>,
    loc: Option<Res<crate::core::Localization>>,
    game_settings: Option<Res<crate::menu::GameSettings>>,
) {
    let is_creative = game_mode.is_none_or(|m| *m == crate::player::GameMode::Creative);
    if !is_creative {
        *tab_state = InventoryTab::Player;
        *last_was_creative = Some(false);
    } else if *last_was_creative != Some(true) {
        // First time opening Inventory in Creative mode (or just switched from Survival): open Creative catalog
        *tab_state = InventoryTab::Creative;
        *last_was_creative = Some(true);
    }
    // Otherwise in Creative mode, preserve whichever tab (Creative or Player) the user last left open!
    let (gui_scale, dimming_alpha) = game_settings
        .as_ref()
        .map_or((4, 0.75), |s| (s.gui_scale, s.background_dimming.alpha()));
    build_inventory_ui(
        &mut commands,
        &asset_server,
        &hotbar,
        &player_inv,
        &icons,
        *tab_state,
        is_creative,
        active_cat.0,
        &scroll_state,
        &search_query,
        app_font.as_ref().map(|f| f.source()),
        loc.as_deref(),
        gui_scale,
        dimming_alpha,
    );
}

fn despawn_inventory_menu(
    mut commands: Commands,
    query: Query<Entity, With<InventoryMenuRoot>>,
    mut preview_cam_q: Query<&mut Camera, With<InvCharPreviewCamera>>,
    mut held_item: ResMut<HeldInventoryItem>,
    mut player_inv: ResMut<PlayerInventory>,
    mut hotbar: ResMut<Hotbar>,
    selected_voxel: Option<ResMut<crate::gameplay::SelectedVoxel>>,
) {
    for mut cam in &mut preview_cam_q {
        cam.is_active = false;
    }
    if let Some(held) = held_item.voxel.take() {
        let count = held_item.count.max(1);
        held_item.count = 0;
        let rem = player_inv.add_item_stack(held, count);
        if rem > 0 {
            let rem2 = hotbar.try_stack_existing(held, rem);
            if rem2 > 0 {
                hotbar.add_to_empty(held, rem2);
            }
        }
    }
    if let Some(mut sel) = selected_voxel {
        sel.0 = hotbar.slots[hotbar.active_slot];
    }
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

#[allow(clippy::too_many_arguments)]
fn build_inventory_ui(
    commands: &mut Commands,
    _asset_server: &AssetServer,
    hotbar: &Hotbar,
    player_inv: &PlayerInventory,
    icons: &BlockIcons,
    current_tab: InventoryTab,
    is_creative: bool,
    active_cat: CreativeCategory,
    scroll_state: &InventoryScrollState,
    search_query: &CreativeSearchQuery,
    font_source: Option<FontSource>,
    loc: Option<&crate::core::Localization>,
    gui_scale: u32,
    dimming_alpha: f32,
) {
    let scale_factor = (gui_scale as f32 / 4.0).clamp(0.5, 1.0);
    let make_font = |size: f32| -> TextFont {
        let mut tf = TextFont {
            font_size: FontSize::Px(size),
            ..default()
        };
        if let Some(ref fs) = font_source {
            tf.font = fs.clone();
        }
        tf
    };

    use crate::menu::theme::palette;

    let title_font = make_font(4.0 * GUI_SCALE);
    let num_font = make_font(3.0 * GUI_SCALE);

    commands
        .spawn((
            InventoryMenuEntity,
            InventoryMenuRoot,
            crate::menu::MenuBackdrop,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(0.0),
                right: px(0.0),
                bottom: px(0.0),
                display: Display::Flex,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, dimming_alpha)),
            ZIndex(300),
        ))
        .with_children(|backdrop| {
            // Main Central Coordinate Frame (480 x 270 px scaled to 1920 x 1080 px, modulated by gui_scale)
            backdrop
                .spawn((
                    InventoryMenuEntity,
                    InventoryCard,
                    UiTransform {
                        scale: Vec2::splat(scale_factor),
                        ..UiTransform::IDENTITY
                    },
                    Node {
                        width: px(WINDOW_WIDTH),
                        height: px(WINDOW_HEIGHT),
                        ..default()
                    },
                ))
                .with_children(|card| {
                    match current_tab {
                        InventoryTab::Player => {
                            // ============================================================
                            // 1. HYTALE-INSPIRED PLAYER INVENTORY & POCKET CRAFTING
                            //    Center (148..332): Top = Pocket Crafting | Bottom = 9x4 Bag + Hotbar
                            //    Left   (24..142):  Live 3D Character Render, 4+4 Silhouette Slots,
                            //                       2 Bottom Slots (Off-Hand + Utility), Upgraded Stats
                            // ============================================================
                            const RIGHT_SHIFT_X: f32 = 0.0;
                            let player_name = std::env::var("USERNAME")
                                .or_else(|_| std::env::var("USER"))
                                .unwrap_or_else(|_| "ADVENTURER".to_string())
                                .to_uppercase();

                            // ---- LEFT PANEL: Character Sheet, Live 3D Render, 4+4+2 Equipment & Stats (24..142, 28..252) ----
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(24.0 * GUI_SCALE),
                                    top: px(28.0 * GUI_SCALE),
                                    width: px(118.0 * GUI_SCALE),
                                    height: px(224.0 * GUI_SCALE),
                                    border: UiRect::all(px(2.0)),
                                    border_radius: BorderRadius::all(px(6.0)),
                                    ..default()
                                },
                                BackgroundColor(palette::PANEL_BG),
                                BorderColor::all(palette::PANEL_BORDER),
                            ));

                            // Character Header Bar (Player Name - Subrace on a single aligned row, matching Pocket Crafting header height)
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(26.0 * GUI_SCALE),
                                    top: px(30.0 * GUI_SCALE),
                                    width: px(114.0 * GUI_SCALE),
                                    height: px(12.0 * GUI_SCALE),
                                    padding: UiRect::horizontal(px(4.0 * GUI_SCALE)),
                                    border: UiRect::bottom(px(1.5)),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.03, 0.04, 0.06, 0.65)),
                                BorderColor::all(palette::DRAWER_DIVIDER),
                            ))
                            .with_children(|hdr| {
                                hdr.spawn((
                                    InventoryMenuEntity,
                                    InvCharNameLabel,
                                    Text::new(player_name),
                                    make_font(3.0 * GUI_SCALE),
                                    TextColor(palette::TEXT_ACCENT),
                                    text_shadow_default(),
                                ));
                                hdr.spawn((
                                    InventoryMenuEntity,
                                    InvCharSubraceLabel,
                                    Text::new(" - Northern Human"),
                                    make_font(2.5 * GUI_SCALE),
                                    TextColor(palette::TEXT_MUTED),
                                ));
                            });

                            // Taller Live 3D Character Render Showcase (50..116, 46..152) — comfortably fits tall Elves & short Dwarves!
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(50.0 * GUI_SCALE),
                                    top: px(46.0 * GUI_SCALE),
                                    width: px(66.0 * GUI_SCALE),
                                    height: px(106.0 * GUI_SCALE),
                                    border: UiRect::all(px(1.5)),
                                    border_radius: BorderRadius::all(px(4.0)),
                                    display: Display::Flex,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.035, 0.042, 0.060, 0.92)),
                                BorderColor::all(palette::SLOT_BORDER),
                            ))
                            .with_children(|showcase| {
                                showcase.spawn((
                                    InventoryMenuEntity,
                                    Button,
                                    Hovered::default(),
                                    InvCharPreviewBox,
                                    ImageNode::default(),
                                    Node {
                                        width: percent(100.0),
                                        height: percent(100.0),
                                        ..default()
                                    },
                                ));
                            });

                            // Left 4 Armor Slots (x = 30) + Right 4 Accessory Slots (x = 120) — symmetric 4+4!
                            let side_equip_slots = [
                                (30.0, 50.0, "textures/interfaces/slots/slot_helmet.png", "inventory.slot.helmet", "Helmet"),
                                (30.0, 74.0, "textures/interfaces/slots/slot_chestplate.png", "inventory.slot.chestplate", "Chestplate"),
                                (30.0, 98.0, "textures/interfaces/slots/slot_leggings.png", "inventory.slot.leggings", "Leggings"),
                                (30.0, 122.0, "textures/interfaces/slots/slot_boots.png", "inventory.slot.boots", "Boots"),
                                (120.0, 50.0, "textures/interfaces/slots/slot_cloak.png", "inventory.slot.cloak", "Cloak"),
                                (120.0, 74.0, "textures/interfaces/slots/slot_necklace.png", "inventory.slot.necklace", "Necklace"),
                                (120.0, 98.0, "textures/interfaces/slots/slot_ring.png", "inventory.slot.ring", "Ring"),
                                (120.0, 122.0, "textures/interfaces/slots/slot_trinket.png", "inventory.slot.trinket", "Trinket"),
                            ];

                            for (ax, ay, icon_path, loc_key, fallback) in side_equip_slots {
                                let acc_kind = match loc_key {
                                    "inventory.slot.necklace" => Some(AccessorySlotKind::Necklace),
                                    "inventory.slot.ring" => Some(AccessorySlotKind::Ring),
                                    _ => None,
                                };
                                let equipped_voxel = match acc_kind {
                                    Some(AccessorySlotKind::Necklace) => player_inv.necklace_slot,
                                    Some(AccessorySlotKind::Ring) => player_inv.ring_slot,
                                    None => None,
                                };
                                let mut slot_cmd = card.spawn((
                                    InventoryMenuEntity,
                                    Button,
                                    Hovered::default(),
                                    InventoryEquipSlotTooltip { loc_key, fallback },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(ax * GUI_SCALE),
                                        top: px(ay * GUI_SCALE),
                                        width: px(16.0 * GUI_SCALE),
                                        height: px(16.0 * GUI_SCALE),
                                        display: Display::Flex,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        border: UiRect::all(px(1.5)),
                                        border_radius: BorderRadius::all(px(3.0)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::SLOT_EMPTY_BG),
                                    BorderColor::all(palette::SLOT_BORDER),
                                ));
                                if let Some(kind) = acc_kind {
                                    slot_cmd.insert(InventoryAccessorySlot(kind));
                                }
                                slot_cmd.with_children(|slot| {
                                    let mut ph = slot.spawn((
                                        InventoryMenuEntity,
                                        ImageNode {
                                            image: _asset_server.load(icon_path),
                                            ..default()
                                        },
                                        Node {
                                            width: px(12.0 * GUI_SCALE),
                                            height: px(12.0 * GUI_SCALE),
                                            ..default()
                                        },
                                        if equipped_voxel.is_some() {
                                            Visibility::Hidden
                                        } else {
                                            Visibility::Visible
                                        },
                                    ));
                                    if let Some(kind) = acc_kind {
                                        ph.insert(InventoryAccessoryPlaceholder(kind));
                                        let acc_img = equipped_voxel
                                            .map(|v| icons.get(v))
                                            .unwrap_or_else(|| icons.get(Voxel::Dolomite));
                                        let acc_vis = if equipped_voxel.is_some() {
                                            Visibility::Visible
                                        } else {
                                            Visibility::Hidden
                                        };
                                        slot.spawn((
                                            InventoryMenuEntity,
                                            InventoryAccessoryIcon(kind),
                                            ImageNode {
                                                image: acc_img,
                                                ..default()
                                            },
                                            Node {
                                                position_type: PositionType::Absolute,
                                                width: px(14.0 * GUI_SCALE),
                                                height: px(14.0 * GUI_SCALE),
                                                ..default()
                                            },
                                            acc_vis,
                                        ));
                                        slot.spawn((
                                            InventoryMenuEntity,
                                            SlotHoverHighlight,
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(0.0),
                                                top: px(0.0),
                                                width: px(16.0 * GUI_SCALE),
                                                height: px(16.0 * GUI_SCALE),
                                                border: UiRect::all(px(2.0)),
                                                border_radius: BorderRadius::all(px(3.0)),
                                                ..default()
                                            },
                                            BackgroundColor(palette::SLOT_HOVER_BG),
                                            BorderColor::all(palette::SLOT_HOVER_BORDER),
                                            ZIndex(1),
                                            Visibility::Hidden,
                                        ));
                                    }
                                });
                            }

                            // Bottom 2 Equipment Slots centered under the taller 3D Hero: Off-Hand (64, 156) & Utility (86, 156)
                            let offhand_voxel = player_inv.offhand_slot;
                            let offhand_img = offhand_voxel
                                .map(|v| icons.get(v))
                                .unwrap_or_else(|| icons.get(Voxel::Dolomite));
                            let offhand_vis = if offhand_voxel.is_some() {
                                Visibility::Visible
                            } else {
                                Visibility::Hidden
                            };
                            let offhand_placeholder_vis = if offhand_voxel.is_some() {
                                Visibility::Hidden
                            } else {
                                Visibility::Visible
                            };

                            card.spawn((
                                InventoryMenuEntity,
                                Button,
                                Hovered::default(),
                                InventoryOffhandSlot,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(64.0 * GUI_SCALE),
                                    top: px(156.0 * GUI_SCALE),
                                    width: px(16.0 * GUI_SCALE),
                                    height: px(16.0 * GUI_SCALE),
                                    display: Display::Flex,
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border: UiRect::all(px(1.5)),
                                    border_radius: BorderRadius::all(px(3.0)),
                                    ..default()
                                },
                                BackgroundColor(palette::SLOT_BG),
                                BorderColor::all(palette::SLOT_BORDER),
                            ))
                            .with_children(|slot| {
                                slot.spawn((
                                    InventoryMenuEntity,
                                    InventoryOffhandPlaceholder,
                                    ImageNode {
                                        image: _asset_server
                                            .load("textures/interfaces/slots/slot_offhand.png"),
                                        ..default()
                                    },
                                    Node {
                                        width: px(12.0 * GUI_SCALE),
                                        height: px(12.0 * GUI_SCALE),
                                        ..default()
                                    },
                                    ZIndex(2),
                                    offhand_placeholder_vis,
                                ));
                                slot.spawn((
                                    InventoryMenuEntity,
                                    InventoryOffhandIcon,
                                    ImageNode {
                                        image: offhand_img,
                                        ..default()
                                    },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: px(16.0 * GUI_SCALE),
                                        height: px(16.0 * GUI_SCALE),
                                        ..default()
                                    },
                                    ZIndex(5),
                                    offhand_vis,
                                ));

                                let off_cnt = if offhand_voxel.is_some() {
                                    player_inv.offhand_count
                                } else {
                                    0
                                };
                                slot.spawn((
                                    InventoryMenuEntity,
                                    InventoryOffhandCount,
                                    Text::new(if off_cnt > 1 {
                                        format!("{}", off_cnt)
                                    } else {
                                        String::new()
                                    }),
                                    num_font.clone(),
                                    TextColor(Color::srgba(1.0, 1.0, 1.0, 0.96)),
                                    text_shadow_default(),
                                    Node {
                                        position_type: PositionType::Absolute,
                                        bottom: px(1.0 * GUI_SCALE),
                                        right: px(2.0 * GUI_SCALE),
                                        ..default()
                                    },
                                    ZIndex(15),
                                ));

                                slot.spawn((
                                    InventoryMenuEntity,
                                    SlotHoverHighlight,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(0.0),
                                        top: px(0.0),
                                        width: px(16.0 * GUI_SCALE),
                                        height: px(16.0 * GUI_SCALE),
                                        border: UiRect::all(px(2.0)),
                                        border_radius: BorderRadius::all(px(3.0)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::SLOT_HOVER_BG),
                                    BorderColor::all(palette::SLOT_HOVER_BORDER),
                                    ZIndex(1),
                                    Visibility::Hidden,
                                ));
                            });

                            let util_voxel = player_inv.utility_slot;
                            let util_img = util_voxel
                                .map(|v| icons.get(v))
                                .unwrap_or_else(|| icons.get(Voxel::Dolomite));
                            let util_vis = if util_voxel.is_some() {
                                Visibility::Visible
                            } else {
                                Visibility::Hidden
                            };
                            let util_placeholder_vis = if util_voxel.is_some() {
                                Visibility::Hidden
                            } else {
                                Visibility::Visible
                            };

                            card.spawn((
                                InventoryMenuEntity,
                                Button,
                                Hovered::default(),
                                InventoryUtilitySlot,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(86.0 * GUI_SCALE),
                                    top: px(156.0 * GUI_SCALE),
                                    width: px(16.0 * GUI_SCALE),
                                    height: px(16.0 * GUI_SCALE),
                                    display: Display::Flex,
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border: UiRect::all(px(1.5)),
                                    border_radius: BorderRadius::all(px(3.0)),
                                    ..default()
                                },
                                BackgroundColor(palette::SLOT_BG),
                                BorderColor::all(palette::SLOT_BORDER),
                            ))
                            .with_children(|slot| {
                                slot.spawn((
                                    InventoryMenuEntity,
                                    InventoryUtilityPlaceholder,
                                    ImageNode {
                                        image: _asset_server
                                            .load("textures/interfaces/slots/slot_utility.png"),
                                        ..default()
                                    },
                                    Node {
                                        width: px(12.0 * GUI_SCALE),
                                        height: px(12.0 * GUI_SCALE),
                                        ..default()
                                    },
                                    ZIndex(2),
                                    util_placeholder_vis,
                                ));
                                slot.spawn((
                                    InventoryMenuEntity,
                                    InventoryUtilityIcon,
                                    ImageNode {
                                        image: util_img,
                                        ..default()
                                    },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: px(16.0 * GUI_SCALE),
                                        height: px(16.0 * GUI_SCALE),
                                        ..default()
                                    },
                                    ZIndex(5),
                                    util_vis,
                                ));

                                slot.spawn((
                                    InventoryMenuEntity,
                                    SlotHoverHighlight,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(0.0),
                                        top: px(0.0),
                                        width: px(16.0 * GUI_SCALE),
                                        height: px(16.0 * GUI_SCALE),
                                        border: UiRect::all(px(2.0)),
                                        border_radius: BorderRadius::all(px(3.0)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::SLOT_HOVER_BG),
                                    BorderColor::all(palette::SLOT_HOVER_BORDER),
                                    ZIndex(1),
                                    Visibility::Hidden,
                                ));
                            });

                            // ---- Compact Localized STATS Card with Pixel-Art Icons (29..137, 176..246) ----
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(29.0 * GUI_SCALE),
                                    top: px(176.0 * GUI_SCALE),
                                    width: px(108.0 * GUI_SCALE),
                                    height: px(70.0 * GUI_SCALE),
                                    padding: UiRect::all(px(3.5 * GUI_SCALE)),
                                    border: UiRect::all(px(1.5)),
                                    border_radius: BorderRadius::all(px(4.0)),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    justify_content: JustifyContent::SpaceBetween,
                                    row_gap: px(2.5 * GUI_SCALE),
                                    ..default()
                                },
                                BackgroundColor(palette::PANEL_INNER_BG),
                                BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                            ))
                            .with_children(|stats| {
                                stats.spawn((
                                    InventoryMenuEntity,
                                    Text::new(
                                        loc.map_or("STATS", |l| l.t("inventory.stats.title"))
                                            .to_uppercase(),
                                    ),
                                    make_font(2.7 * GUI_SCALE),
                                    TextColor(palette::TEXT_ACCENT),
                                    text_shadow_default(),
                                ));

                                // Helper closure for a crisp recessed stat pill with pixel-art icon
                                let spawn_stat_pill =
                                    |row: &mut ChildSpawnerCommands,
                                     icon_path: &'static str,
                                     label: &str,
                                     label_color: Color,
                                     initial_val: &'static str,
                                     marker_kind: u8| {
                                        row.spawn((
                                            InventoryMenuEntity,
                                            Node {
                                                flex_grow: 1.0,
                                                flex_basis: px(0.0),
                                                padding: UiRect::axes(
                                                    px(3.0 * GUI_SCALE),
                                                    px(2.5 * GUI_SCALE),
                                                ),
                                                border: UiRect::all(px(1.0)),
                                                border_radius: BorderRadius::all(px(3.0)),
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Row,
                                                align_items: AlignItems::Center,
                                                column_gap: px(3.0 * GUI_SCALE),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.04, 0.05, 0.075, 0.85)),
                                            BorderColor::all(palette::SLOT_BORDER),
                                        ))
                                        .with_children(|pill| {
                                            pill.spawn((
                                                InventoryMenuEntity,
                                                ImageNode {
                                                    image: _asset_server.load(icon_path),
                                                    ..default()
                                                },
                                                Node {
                                                    width: px(9.0 * GUI_SCALE),
                                                    height: px(9.0 * GUI_SCALE),
                                                    flex_shrink: 0.0,
                                                    ..default()
                                                },
                                            ));
                                            pill.spawn(Node {
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Column,
                                                row_gap: px(0.5 * GUI_SCALE),
                                                ..default()
                                            })
                                            .with_children(|col| {
                                                col.spawn((
                                                    InventoryMenuEntity,
                                                    Text::new(label),
                                                    make_font(2.3 * GUI_SCALE),
                                                    TextColor(label_color),
                                                ));
                                                let val_font = make_font(3.1 * GUI_SCALE);
                                                match marker_kind {
                                                    0 => {
                                                        col.spawn((
                                                            InventoryMenuEntity,
                                                            InvStatHealthText,
                                                            Text::new(initial_val),
                                                            val_font,
                                                            TextColor(palette::TEXT_PRIMARY),
                                                            text_shadow_default(),
                                                        ));
                                                    }
                                                    1 => {
                                                        col.spawn((
                                                            InventoryMenuEntity,
                                                            InvStatStaminaText,
                                                            Text::new(initial_val),
                                                            val_font,
                                                            TextColor(palette::TEXT_PRIMARY),
                                                            text_shadow_default(),
                                                        ));
                                                    }
                                                    2 => {
                                                        col.spawn((
                                                            InventoryMenuEntity,
                                                            InvStatDefenseText,
                                                            Text::new(initial_val),
                                                            val_font,
                                                            TextColor(palette::TEXT_PRIMARY),
                                                            text_shadow_default(),
                                                        ));
                                                    }
                                                    _ => {
                                                        col.spawn((
                                                            InventoryMenuEntity,
                                                            InvStatSpeedText,
                                                            Text::new(initial_val),
                                                            val_font,
                                                            TextColor(palette::TEXT_PRIMARY),
                                                            text_shadow_default(),
                                                        ));
                                                    }
                                                }
                                            });
                                        });
                                    };

                                // Row 1: Health & Stamina
                                stats
                                    .spawn(Node {
                                        width: percent(100.0),
                                        flex_grow: 1.0,
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        column_gap: px(3.5 * GUI_SCALE),
                                        ..default()
                                    })
                                    .with_children(|r1| {
                                        spawn_stat_pill(
                                            r1,
                                            "textures/interfaces/slots/stat_health.png",
                                            loc.map_or("Health", |l| l.t("inventory.stats.health")),
                                            Color::srgb(0.95, 0.42, 0.52),
                                            "100/100",
                                            0,
                                        );
                                        spawn_stat_pill(
                                            r1,
                                            "textures/interfaces/slots/stat_stamina.png",
                                            loc.map_or("Stamina", |l| l.t("inventory.stats.stamina")),
                                            Color::srgb(0.98, 0.80, 0.30),
                                            "100/100",
                                            1,
                                        );
                                    });

                                // Row 2: Defense & Speed
                                stats
                                    .spawn(Node {
                                        width: percent(100.0),
                                        flex_grow: 1.0,
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        column_gap: px(3.0 * GUI_SCALE),
                                        ..default()
                                    })
                                    .with_children(|r2| {
                                        spawn_stat_pill(
                                            r2,
                                            "textures/interfaces/slots/stat_defense.png",
                                            loc.map_or("Defense", |l| l.t("inventory.stats.defense")),
                                            Color::srgb(0.55, 0.78, 0.98),
                                            "5",
                                            2,
                                        );
                                        spawn_stat_pill(
                                            r2,
                                            "textures/interfaces/slots/stat_speed.png",
                                            loc.map_or("Speed", |l| l.t("inventory.stats.speed")),
                                            Color::srgb(0.45, 0.92, 0.62),
                                            "100%",
                                            3,
                                        );
                                    });
                            });

                            // ---- TOP-RIGHT PANEL: POCKET CRAFTING (Hytale-style, 208..392, 28..124) ----
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px((148.0 + RIGHT_SHIFT_X) * GUI_SCALE),
                                    top: px(28.0 * GUI_SCALE),
                                    width: px(184.0 * GUI_SCALE),
                                    height: px(96.0 * GUI_SCALE),
                                    border: UiRect::all(px(2.0)),
                                    border_radius: BorderRadius::all(px(6.0)),
                                    ..default()
                                },
                                BackgroundColor(palette::PANEL_BG),
                                BorderColor::all(palette::PANEL_BORDER),
                            ));

                            // Pocket Crafting Header
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px((150.0 + RIGHT_SHIFT_X) * GUI_SCALE),
                                    top: px(30.0 * GUI_SCALE),
                                    width: px(180.0 * GUI_SCALE),
                                    height: px(12.0 * GUI_SCALE),
                                    padding: UiRect::horizontal(px(6.0 * GUI_SCALE)),
                                    border: UiRect::bottom(px(1.5)),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::SpaceBetween,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.03, 0.04, 0.06, 0.65)),
                                BorderColor::all(palette::DRAWER_DIVIDER),
                            ))
                            .with_children(|hdr| {
                                hdr.spawn((
                                    InventoryMenuEntity,
                                    Text::new(
                                        loc.map_or("POCKET CRAFTING", |l| {
                                            l.t("inventory.pocket.title")
                                        })
                                        .to_uppercase(),
                                    ),
                                    make_font(3.2 * GUI_SCALE),
                                    TextColor(palette::TEXT_PRIMARY),
                                    text_shadow_default(),
                                ));
                                hdr.spawn((
                                    InventoryMenuEntity,
                                    Text::new(
                                        loc.map_or("PREVIEW", |l| l.t("inventory.pocket.preview"))
                                            .to_uppercase(),
                                    ),
                                    make_font(2.4 * GUI_SCALE),
                                    TextColor(palette::TEXT_MUTED),
                                ));
                            });

                            // Left 3x3 Pocket Recipe Grid (x = 215..269, y = 48..102)
                            for (idx, recipe) in POCKET_RECIPES.iter().enumerate() {
                                let r = idx / 3;
                                let c = idx % 3;
                                let rx = (155.0 + RIGHT_SHIFT_X) + (c as f32) * 19.0;
                                let ry = 48.0 + (r as f32) * 19.0;
                                let is_sel = idx == 0;
                                card.spawn((
                                    InventoryMenuEntity,
                                    Button,
                                    Hovered::default(),
                                    PocketRecipeButton(idx),
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(rx * GUI_SCALE),
                                        top: px(ry * GUI_SCALE),
                                        width: px(17.0 * GUI_SCALE),
                                        height: px(17.0 * GUI_SCALE),
                                        display: Display::Flex,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(px(1.5)),
                                        border_radius: BorderRadius::all(px(3.0)),
                                        ..default()
                                    },
                                    BackgroundColor(if is_sel {
                                        palette::BTN_HOVER_BG
                                    } else {
                                        palette::SLOT_BG
                                    }),
                                    BorderColor::all(if is_sel {
                                        palette::ACCENT_LINE
                                    } else {
                                        palette::SLOT_BORDER
                                    }),
                                ))
                                .with_children(|slot| {
                                    slot.spawn((
                                        InventoryMenuEntity,
                                        ImageNode {
                                            image: icons.get(recipe.voxel),
                                            ..default()
                                        },
                                        Node {
                                            width: px(14.0 * GUI_SCALE),
                                            height: px(14.0 * GUI_SCALE),
                                            ..default()
                                        },
                                    ));
                                });
                            }

                            // Right Selected Recipe Preview Pane (x = 276..386, y = 46..118)
                            let first_recipe = &POCKET_RECIPES[0];
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px((216.0 + RIGHT_SHIFT_X) * GUI_SCALE),
                                    top: px(46.0 * GUI_SCALE),
                                    width: px(110.0 * GUI_SCALE),
                                    height: px(72.0 * GUI_SCALE),
                                    padding: UiRect::all(px(5.0 * GUI_SCALE)),
                                    border: UiRect::all(px(1.5)),
                                    border_radius: BorderRadius::all(px(4.0)),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(palette::PANEL_INNER_BG),
                                BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                            ))
                            .with_children(|prev| {
                                prev.spawn((
                                    InventoryMenuEntity,
                                    PocketPreviewNameText,
                                    Text::new(first_recipe.localized_name(loc)),
                                    make_font(3.0 * GUI_SCALE),
                                    TextColor(palette::TEXT_ACCENT),
                                    text_shadow_default(),
                                ));

                                prev.spawn((
                                    InventoryMenuEntity,
                                    PocketPreviewIcon,
                                    ImageNode {
                                        image: icons.get(first_recipe.voxel),
                                        ..default()
                                    },
                                    Node {
                                        width: px(22.0 * GUI_SCALE),
                                        height: px(22.0 * GUI_SCALE),
                                        ..default()
                                    },
                                ));

                                prev.spawn((
                                    InventoryMenuEntity,
                                    PocketPreviewIngredientsText,
                                    Text::new(first_recipe.localized_ingredients(loc)),
                                    make_font(2.1 * GUI_SCALE),
                                    TextColor(palette::TEXT_MUTED),
                                ));

                                // Craft / X10 / ALL Placeholder Buttons (Hytale layout)
                                let craft_lbl = loc
                                    .map_or("CRAFT", |l| l.t("inventory.pocket.craft"))
                                    .to_uppercase();
                                let all_lbl = loc
                                    .map_or("ALL", |l| l.t("inventory.pocket.all"))
                                    .to_uppercase();
                                prev.spawn(Node {
                                    width: percent(100.0),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    column_gap: px(3.0 * GUI_SCALE),
                                    ..default()
                                })
                                .with_children(|btns| {
                                    for (label, grow) in [
                                        (craft_lbl.as_str(), 2.2),
                                        ("X10", 1.0),
                                        (all_lbl.as_str(), 1.0),
                                    ] {
                                        btns.spawn((
                                            InventoryMenuEntity,
                                            Node {
                                                flex_grow: grow,
                                                height: px(11.0 * GUI_SCALE),
                                                border: UiRect::all(px(1.0)),
                                                border_radius: BorderRadius::all(px(3.0)),
                                                display: Display::Flex,
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.14, 0.16, 0.21, 0.72)),
                                            BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                        ))
                                        .with_children(|b| {
                                            b.spawn((
                                                InventoryMenuEntity,
                                                Text::new(label),
                                                make_font(2.3 * GUI_SCALE),
                                                TextColor(Color::srgba(0.68, 0.72, 0.80, 0.75)),
                                            ));
                                        });
                                    }
                                });
                            });

                            // ---- BOTTOM-RIGHT PANEL: INVENTORY STORAGE & HOTBAR (208..392, 130..252) ----
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px((148.0 + RIGHT_SHIFT_X) * GUI_SCALE),
                                    top: px(130.0 * GUI_SCALE),
                                    width: px(184.0 * GUI_SCALE),
                                    height: px(122.0 * GUI_SCALE),
                                    border: UiRect::all(px(2.0)),
                                    border_radius: BorderRadius::all(px(6.0)),
                                    ..default()
                                },
                                BackgroundColor(palette::PANEL_BG),
                                BorderColor::all(palette::PANEL_BORDER),
                            ));

                            // Creative Catalog Toggle Button (Creative mode only, docked on top-right edge)
                            if is_creative {
                                card.spawn((
                                    InventoryMenuEntity,
                                    Button,
                                    Hovered::default(),
                                    InventoryToggleTabButton,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px((336.0 + RIGHT_SHIFT_X) * GUI_SCALE),
                                        top: px(28.0 * GUI_SCALE),
                                        width: px(16.0 * GUI_SCALE),
                                        height: px(16.0 * GUI_SCALE),
                                        display: Display::Flex,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        border: UiRect::all(px(2.0)),
                                        border_radius: BorderRadius::all(px(4.0)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::TAB_IDLE_BG),
                                    BorderColor::all(palette::TAB_IDLE_BORDER),
                                ))
                                .with_children(|btn| {
                                    btn.spawn((
                                        InventoryMenuEntity,
                                        Text::new("+"),
                                        title_font.clone(),
                                        TextColor(palette::TEXT_ACCENT),
                                        text_shadow_default(),
                                    ));
                                });
                            }

                            // Inventory Header Plate
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px((156.0 + RIGHT_SHIFT_X) * GUI_SCALE),
                                    top: px(136.0 * GUI_SCALE),
                                    width: px(64.0 * GUI_SCALE),
                                    height: px(8.0 * GUI_SCALE),
                                    display: Display::Flex,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::FlexStart,
                                    ..default()
                                },
                            ))
                            .with_children(|header| {
                                header.spawn((
                                    InventoryMenuEntity,
                                    Text::new(
                                        loc.map_or("INVENTORY", |l| l.t("inventory.title"))
                                            .to_uppercase(),
                                    ),
                                    make_font(3.3 * GUI_SCALE),
                                    TextColor(palette::TEXT_PRIMARY),
                                    text_shadow_default(),
                                ));
                            });

                            // Action Buttons (Sort A-Z, Lock Slots, Deposit to Container [dimmed], Take from Container [dimmed])
                            let actions = [
                                (
                                    280.0 + RIGHT_SHIFT_X,
                                    136.0,
                                    InventoryAction::Sort,
                                    "textures/interfaces/slots/btn_sort_az.png",
                                    true,
                                ),
                                (
                                    292.0 + RIGHT_SHIFT_X,
                                    136.0,
                                    InventoryAction::Lock,
                                    "textures/interfaces/slots/btn_lock.png",
                                    true,
                                ),
                                (
                                    304.0 + RIGHT_SHIFT_X,
                                    136.0,
                                    InventoryAction::TransferUp,
                                    "textures/interfaces/slots/btn_transfer_up.png",
                                    false,
                                ),
                                (
                                    316.0 + RIGHT_SHIFT_X,
                                    136.0,
                                    InventoryAction::TransferDown,
                                    "textures/interfaces/slots/btn_transfer_down.png",
                                    false,
                                ),
                            ];

                            for (btn_x, btn_y, action, icon_path, enabled) in actions {
                                let bg_color = if enabled {
                                    palette::BTN_NORMAL_BG
                                } else {
                                    Color::srgba(0.06, 0.07, 0.095, 0.42)
                                };
                                let border_color = if enabled {
                                    palette::BTN_NORMAL_BORDER
                                } else {
                                    Color::srgba(0.18, 0.20, 0.26, 0.35)
                                };
                                let icon_tint = if enabled {
                                    Color::WHITE
                                } else {
                                    Color::srgba(0.65, 0.70, 0.78, 0.28)
                                };

                                card.spawn((
                                    InventoryMenuEntity,
                                    Button,
                                    Hovered::default(),
                                    action,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(btn_x * GUI_SCALE),
                                        top: px(btn_y * GUI_SCALE),
                                        width: px(9.0 * GUI_SCALE),
                                        height: px(9.0 * GUI_SCALE),
                                        display: Display::Flex,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        border: UiRect::all(px(1.5)),
                                        border_radius: BorderRadius::all(px(2.0)),
                                        ..default()
                                    },
                                    BackgroundColor(bg_color),
                                    BorderColor::all(border_color),
                                ))
                                .with_children(|btn| {
                                    btn.spawn((
                                        InventoryMenuEntity,
                                        ImageNode {
                                            image: _asset_server.load(icon_path),
                                            color: icon_tint,
                                            ..default()
                                        },
                                        Node {
                                            width: px(6.5 * GUI_SCALE),
                                            height: px(6.5 * GUI_SCALE),
                                            ..default()
                                        },
                                        ZIndex(2),
                                    ));
                                    if enabled {
                                        btn.spawn((
                                            InventoryMenuEntity,
                                            ActionBtnHover,
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(0.0),
                                                top: px(0.0),
                                                width: px(9.0 * GUI_SCALE),
                                                height: px(9.0 * GUI_SCALE),
                                                border: UiRect::all(px(1.5)),
                                                border_radius: BorderRadius::all(px(2.0)),
                                                ..default()
                                            },
                                            BackgroundColor(palette::SLOT_HOVER_BG),
                                            BorderColor::all(palette::SLOT_HOVER_BORDER),
                                            ZIndex(1),
                                            Visibility::Hidden,
                                        ));
                                    }
                                });
                            }

                            // 36 Main Storage Slots (4 rows of 9; shifted to Right Column)
                            for (row, &slot_y) in INVENTORY_ROW_Y_COORDS
                                .iter()
                                .enumerate()
                                .take(PLAYER_INVENTORY_ROWS)
                            {
                                for (col, &base_slot_x) in INVENTORY_SLOT_X_COORDS
                                    .iter()
                                    .enumerate()
                                    .take(PLAYER_INVENTORY_COLS)
                                {
                                    let slot_x = base_slot_x + RIGHT_SHIFT_X;
                                    let slot_idx = row * PLAYER_INVENTORY_COLS + col;
                                    let is_unlocked = player_inv.is_slot_unlocked(slot_idx);

                                    let voxel = if is_unlocked {
                                        player_inv.slots.get(slot_idx).copied().flatten()
                                    } else {
                                        None
                                    };
                                    let icon_handle = voxel
                                        .map(|v| icons.get(v))
                                        .unwrap_or_else(|| icons.get(Voxel::Dolomite));
                                    let icon_vis = if voxel.is_some() {
                                        Visibility::Visible
                                    } else {
                                        Visibility::Hidden
                                    };

                                    let slot_bg = if is_unlocked {
                                        palette::SLOT_BG
                                    } else {
                                        Color::srgba(0.035, 0.04, 0.055, 0.78)
                                    };
                                    let slot_border = if is_unlocked {
                                        palette::SLOT_BORDER
                                    } else {
                                        Color::srgba(0.16, 0.18, 0.24, 0.55)
                                    };

                                    card.spawn((
                                        InventoryMenuEntity,
                                        Button,
                                        Hovered::default(),
                                        PlayerStorageSlot {
                                            slot_index: slot_idx,
                                        },
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: px(slot_x * GUI_SCALE),
                                            top: px(slot_y * GUI_SCALE),
                                            width: px(16.0 * GUI_SCALE),
                                            height: px(16.0 * GUI_SCALE),
                                            display: Display::Flex,
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            border: UiRect::all(px(1.5)),
                                            border_radius: BorderRadius::all(px(3.0)),
                                            ..default()
                                        },
                                        BackgroundColor(slot_bg),
                                        BorderColor::all(slot_border),
                                    ))
                                    .with_children(|slot| {
                                        if !is_unlocked {
                                            slot.spawn((
                                                InventoryMenuEntity,
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    left: px(0.0),
                                                    right: px(0.0),
                                                    top: px(0.0),
                                                    bottom: px(0.0),
                                                    display: Display::Flex,
                                                    justify_content: JustifyContent::Center,
                                                    align_items: AlignItems::Center,
                                                    ..default()
                                                },
                                                ZIndex(6),
                                            ))
                                            .with_children(|lock_overlay| {
                                                lock_overlay.spawn((
                                                    InventoryMenuEntity,
                                                    Text::new("X"),
                                                    make_font(3.2 * GUI_SCALE),
                                                    TextColor(Color::srgba(0.38, 0.42, 0.52, 0.50)),
                                                ));
                                            });
                                        }

                                        slot.spawn((
                                            InventoryMenuEntity,
                                            PlayerStorageSlotIcon {
                                                slot_index: slot_idx,
                                            },
                                            ImageNode {
                                                image: icon_handle,
                                                ..default()
                                            },
                                            Node {
                                                width: px(16.0 * GUI_SCALE),
                                                height: px(16.0 * GUI_SCALE),
                                                ..default()
                                            },
                                            ZIndex(5),
                                            icon_vis,
                                        ));

                                        let cnt = if voxel.is_some() {
                                            player_inv.counts[slot_idx]
                                        } else {
                                            0
                                        };
                                        slot.spawn((
                                            InventoryMenuEntity,
                                            PlayerStorageSlotCount {
                                                slot_index: slot_idx,
                                            },
                                            Text::new(if cnt > 1 {
                                                format!("{}", cnt)
                                            } else {
                                                String::new()
                                            }),
                                            num_font.clone(),
                                            TextColor(Color::srgba(1.0, 1.0, 1.0, 0.96)),
                                            text_shadow_default(),
                                            Node {
                                                position_type: PositionType::Absolute,
                                                bottom: px(1.0 * GUI_SCALE),
                                                right: px(2.0 * GUI_SCALE),
                                                ..default()
                                            },
                                            ZIndex(15),
                                        ));

                                        slot.spawn((
                                            InventoryMenuEntity,
                                            SlotHoverHighlight,
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(0.0),
                                                top: px(0.0),
                                                width: px(16.0 * GUI_SCALE),
                                                height: px(16.0 * GUI_SCALE),
                                                border: UiRect::all(px(2.0)),
                                                border_radius: BorderRadius::all(px(3.0)),
                                                ..default()
                                            },
                                            BackgroundColor(palette::SLOT_HOVER_BG),
                                            BorderColor::all(palette::SLOT_HOVER_BORDER),
                                            ZIndex(1),
                                            Visibility::Hidden,
                                        ));
                                    });
                                }
                            }

                            // Mirrored 9 Hotbar Slots at bottom row (shifted to Right Column)
                            for (c, &base_slot_x) in INVENTORY_SLOT_X_COORDS
                                .iter()
                                .enumerate()
                                .take(HOTBAR_SLOT_COUNT)
                            {
                                let slot_x = base_slot_x + RIGHT_SHIFT_X;
                                let slot_voxel = hotbar.slots[c];
                                let icon_handle = slot_voxel
                                    .map(|v| icons.get(v))
                                    .unwrap_or_else(|| icons.get(Voxel::Dolomite));
                                let icon_vis = if slot_voxel.is_some() {
                                    Visibility::Visible
                                } else {
                                    Visibility::Hidden
                                };

                                card.spawn((
                                    InventoryMenuEntity,
                                    Button,
                                    Hovered::default(),
                                    InventoryHotbarSlot { index: c },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(slot_x * GUI_SCALE),
                                        top: px(HOTBAR_ROW_Y * GUI_SCALE),
                                        width: px(16.0 * GUI_SCALE),
                                        height: px(16.0 * GUI_SCALE),
                                        display: Display::Flex,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(px(1.5)),
                                        border_radius: BorderRadius::all(px(3.0)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::SLOT_BG),
                                    BorderColor::all(palette::SLOT_BORDER),
                                ))
                                .with_children(|slot| {
                                    slot.spawn((
                                        InventoryMenuEntity,
                                        InventoryHotbarSlotIcon { index: c },
                                        ImageNode {
                                            image: icon_handle,
                                            ..default()
                                        },
                                        Node {
                                            width: px(16.0 * GUI_SCALE),
                                            height: px(16.0 * GUI_SCALE),
                                            ..default()
                                        },
                                        ZIndex(5),
                                        icon_vis,
                                    ));

                                    slot.spawn((
                                        InventoryMenuEntity,
                                        SlotHoverHighlight,
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: px(0.0),
                                            top: px(0.0),
                                            width: px(16.0 * GUI_SCALE),
                                            height: px(16.0 * GUI_SCALE),
                                            border: UiRect::all(px(2.0)),
                                            border_radius: BorderRadius::all(px(3.0)),
                                            ..default()
                                        },
                                        BackgroundColor(palette::SLOT_HOVER_BG),
                                        BorderColor::all(palette::SLOT_HOVER_BORDER),
                                        ZIndex(1),
                                        Visibility::Hidden,
                                    ));

                                    slot.spawn((
                                        InventoryMenuEntity,
                                        Text::new(format!("{}", c + 1)),
                                        num_font.clone(),
                                        TextColor(Color::srgba(0.85, 0.88, 0.92, 0.80)),
                                        text_shadow_default(),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            top: px(1.0 * GUI_SCALE),
                                            left: px(2.0 * GUI_SCALE),
                                            ..default()
                                        },
                                        ZIndex(15),
                                    ));

                                    let h_cnt = if slot_voxel.is_some() {
                                        hotbar.counts[c]
                                    } else {
                                        0
                                    };
                                    slot.spawn((
                                        InventoryMenuEntity,
                                        InventoryHotbarSlotCount { index: c },
                                        Text::new(if h_cnt > 1 {
                                            format!("{}", h_cnt)
                                        } else {
                                            String::new()
                                        }),
                                        num_font.clone(),
                                        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.96)),
                                        text_shadow_default(),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            bottom: px(1.0 * GUI_SCALE),
                                            right: px(2.0 * GUI_SCALE),
                                            ..default()
                                        },
                                        ZIndex(16),
                                    ));
                                });
                            }
                        }
                        InventoryTab::Creative => {
                            // ==========================================
                            // 2. INVENTORY_CREATIVE_OPEN
                            // ==========================================

                            // Main Creative Catalog Panel (148..332, symmetric 8px padding around 9-col grid)
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(148.0 * GUI_SCALE),
                                    top: px(36.0 * GUI_SCALE),
                                    width: px(184.0 * GUI_SCALE),
                                    height: px(216.0 * GUI_SCALE),
                                    border: UiRect::all(px(2.0)),
                                    border_radius: BorderRadius::all(px(6.0)),
                                    ..default()
                                },
                                BackgroundColor(palette::PANEL_BG),
                                BorderColor::all(palette::PANEL_BORDER),
                            ));

                            // Creative Toggle Button (128, 40), 16x16 px (click to collapse)
                            card.spawn((
                                InventoryMenuEntity,
                                Button,
                                Hovered::default(),
                                InventoryToggleTabButton,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(128.0 * GUI_SCALE),
                                    top: px(40.0 * GUI_SCALE),
                                    width: px(16.0 * GUI_SCALE),
                                    height: px(16.0 * GUI_SCALE),
                                    display: Display::Flex,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    border: UiRect::all(px(2.0)),
                                    border_radius: BorderRadius::all(px(4.0)),
                                    ..default()
                                },
                                BackgroundColor(palette::TAB_ACTIVE_BG),
                                BorderColor::all(palette::TAB_ACTIVE_BORDER),
                            ))
                            .with_children(|btn| {
                                btn.spawn((
                                    InventoryMenuEntity,
                                    Text::new("x"),
                                    title_font.clone(),
                                    TextColor(palette::TEXT_ACCENT),
                                    text_shadow_default(),
                                ));
                            });

                            // Active Tab Selection Dock: docked over active category tab
                            let active_idx = CreativeCategory::ALL
                                .iter()
                                .position(|&c| c == active_cat)
                                .unwrap_or(0);
                            let active_tab_y = CREATIVE_TAB_Y_COORDS[active_idx];

                            card.spawn((
                                InventoryMenuEntity,
                                CategoryTabSelectionDock,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px((CREATIVE_TAB_X - 2.0) * GUI_SCALE),
                                    top: px((active_tab_y - 2.0) * GUI_SCALE),
                                    width: px(20.0 * GUI_SCALE),
                                    height: px(20.0 * GUI_SCALE),
                                    border: UiRect::all(px(2.5)),
                                    border_radius: BorderRadius::all(px(4.0)),
                                    ..default()
                                },
                                BackgroundColor(palette::TAB_ACTIVE_BG),
                                BorderColor::all(palette::TAB_ACTIVE_BORDER),
                                ZIndex(15),
                            ));

                            // 9 Category Tabs: (128, ty), 16x16 px with 12x12 block icons
                            for (idx, &cat) in CreativeCategory::ALL.iter().enumerate() {
                                let tab_y = CREATIVE_TAB_Y_COORDS[idx];
                                let tab_icon = icons.get(cat.icon_voxel());

                                card.spawn((
                                    InventoryMenuEntity,
                                    Button,
                                    Hovered::default(),
                                    CategoryTabButton { category: cat },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(CREATIVE_TAB_X * GUI_SCALE),
                                        top: px(tab_y * GUI_SCALE),
                                        width: px(16.0 * GUI_SCALE),
                                        height: px(16.0 * GUI_SCALE),
                                        display: Display::Flex,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(px(1.5)),
                                        border_radius: BorderRadius::all(px(3.0)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::TAB_IDLE_BG),
                                    BorderColor::all(palette::TAB_IDLE_BORDER),
                                    ZIndex(20),
                                ))
                                .with_children(|tab| {
                                    tab.spawn((
                                        InventoryMenuEntity,
                                        ImageNode {
                                            image: tab_icon,
                                            ..default()
                                        },
                                        Node {
                                            width: px(12.0 * GUI_SCALE),
                                            height: px(12.0 * GUI_SCALE),
                                            ..default()
                                        },
                                        ZIndex(21),
                                    ));
                                });
                            }

                            // Category Title Header Plate: (156, 44), 64x8 px
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(156.0 * GUI_SCALE),
                                    top: px(44.0 * GUI_SCALE),
                                    width: px(64.0 * GUI_SCALE),
                                    height: px(8.0 * GUI_SCALE),
                                    display: Display::Flex,
                                    align_items: AlignItems::Center,
                                    padding: UiRect::left(px(2.0 * GUI_SCALE)),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                            ))
                            .with_children(|header| {
                                header.spawn((
                                    InventoryMenuEntity,
                                    Text::new(loc.map_or(active_cat.title(), |l| {
                                        l.t(active_cat.translation_key())
                                    })),
                                    make_font(3.8 * GUI_SCALE),
                                    TextLayout::no_wrap(),
                                    TextColor(palette::TEXT_PRIMARY),
                                    text_shadow_default(),
                                ));
                            });

                            // Live Search Box: (260, 44), 64x8 px
                            card.spawn((
                                InventoryMenuEntity,
                                Button,
                                Hovered::default(),
                                CreativeSearchBar,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(260.0 * GUI_SCALE),
                                    top: px(44.0 * GUI_SCALE),
                                    width: px(64.0 * GUI_SCALE),
                                    height: px(8.0 * GUI_SCALE),
                                    display: Display::Flex,
                                    align_items: AlignItems::Center,
                                    padding: UiRect::left(px(2.0 * GUI_SCALE)),
                                    overflow: Overflow::clip(),
                                    border: UiRect::all(px(1.5)),
                                    border_radius: BorderRadius::all(px(3.0)),
                                    ..default()
                                },
                                BackgroundColor(palette::SLOT_EMPTY_BG),
                                BorderColor::all(palette::SLOT_BORDER),
                            ))
                            .with_children(|sb| {
                                let search_font = make_font(3.8 * GUI_SCALE);
                                let is_empty = search_query.query.is_empty();
                                let placeholder =
                                    loc.map_or("Search...", |l| l.t("creative.search_placeholder"));
                                let display_text = if !search_query.is_focused {
                                    if is_empty {
                                        placeholder.to_string()
                                    } else {
                                        search_query.query.clone()
                                    }
                                } else if is_empty {
                                    "|".to_string()
                                } else {
                                    let cur = search_query.cursor.min(search_query.query.len());
                                    format!(
                                        "{}|{}",
                                        &search_query.query[..cur],
                                        &search_query.query[cur..]
                                    )
                                };

                                sb.spawn((
                                    InventoryMenuEntity,
                                    CreativeSearchText,
                                    Text::new(display_text),
                                    search_font,
                                    TextLayout::no_wrap(),
                                    TextColor(if !search_query.is_focused && is_empty {
                                        Color::srgba(0.65, 0.68, 0.75, 0.60)
                                    } else {
                                        palette::TEXT_PRIMARY
                                    }),
                                    text_shadow_default(),
                                ));
                            });

                            // 81 Creative Catalog Slots: 9 rows of 9 (16x16 px)
                            let filtered =
                                filtered_creative_blocks(active_cat, &search_query.query, loc);
                            let start_row = scroll_state.scroll_row;

                            for (row, &slot_y) in CATALOG_ROW_Y_COORDS
                                .iter()
                                .enumerate()
                                .take(CATALOG_VISIBLE_ROWS)
                            {
                                for (col, &slot_x) in INVENTORY_SLOT_X_COORDS
                                    .iter()
                                    .enumerate()
                                    .take(CATALOG_COLS)
                                {
                                    let slot_idx = row * CATALOG_COLS + col;
                                    let block_idx = (start_row + row) * CATALOG_COLS + col;
                                    let voxel = filtered.get(block_idx).copied();

                                    let icon_handle = voxel
                                        .map(|v| icons.get(v))
                                        .unwrap_or_else(|| icons.get(Voxel::Dolomite));
                                    let icon_vis = if voxel.is_some() {
                                        Visibility::Visible
                                    } else {
                                        Visibility::Hidden
                                    };

                                    card.spawn((
                                        InventoryMenuEntity,
                                        Button,
                                        Hovered::default(),
                                        InventoryCatalogSlot {
                                            slot_index: slot_idx,
                                            voxel,
                                        },
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: px(slot_x * GUI_SCALE),
                                            top: px(slot_y * GUI_SCALE),
                                            width: px(16.0 * GUI_SCALE),
                                            height: px(16.0 * GUI_SCALE),
                                            display: Display::Flex,
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            border: UiRect::all(px(1.5)),
                                            border_radius: BorderRadius::all(px(3.0)),
                                            ..default()
                                        },
                                        BackgroundColor(palette::SLOT_BG),
                                        BorderColor::all(palette::SLOT_BORDER),
                                    ))
                                    .with_children(|slot| {
                                        slot.spawn((
                                            InventoryMenuEntity,
                                            InventoryCatalogSlotIcon {
                                                slot_index: slot_idx,
                                            },
                                            ImageNode {
                                                image: icon_handle,
                                                ..default()
                                            },
                                            Node {
                                                width: px(16.0 * GUI_SCALE),
                                                height: px(16.0 * GUI_SCALE),
                                                ..default()
                                            },
                                            ZIndex(5),
                                            icon_vis,
                                        ));

                                        slot.spawn((
                                            InventoryMenuEntity,
                                            SlotHoverHighlight,
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(0.0),
                                                top: px(0.0),
                                                width: px(16.0 * GUI_SCALE),
                                                height: px(16.0 * GUI_SCALE),
                                                border: UiRect::all(px(2.0)),
                                                border_radius: BorderRadius::all(px(3.0)),
                                                ..default()
                                            },
                                            BackgroundColor(palette::SLOT_HOVER_BG),
                                            BorderColor::all(palette::SLOT_HOVER_BORDER),
                                            ZIndex(1),
                                            Visibility::Hidden,
                                        ));
                                    });
                                }
                            }

                            // Detached Floating Scrollbar Panel on Right Edge (336..352, mirroring detached left category tabs!)
                            card.spawn((
                                InventoryMenuEntity,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(336.0 * GUI_SCALE),
                                    top: px(61.0 * GUI_SCALE),
                                    width: px(16.0 * GUI_SCALE),
                                    height: px(176.0 * GUI_SCALE),
                                    border: UiRect::all(px(2.0)),
                                    border_radius: BorderRadius::all(px(5.0)),
                                    ..default()
                                },
                                BackgroundColor(palette::PANEL_BG),
                                BorderColor::all(palette::PANEL_BORDER),
                            ));

                            // Scrollbar Track & Thumb centered inside the detached right panel: (340, 67), 8x164 px
                            let track_height = 164.0 * GUI_SCALE;
                            let thumb_height = 16.0 * GUI_SCALE;
                            let max_travel = track_height - thumb_height;
                            let max_scroll = max_filtered_scroll(filtered.len());
                            let thumb_top = if max_scroll > 0 {
                                (start_row as f32 / max_scroll as f32) * max_travel
                            } else {
                                0.0
                            };

                            card.spawn((
                                InventoryMenuEntity,
                                Button,
                                Hovered::default(),
                                InventoryScrollTrack,
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(340.0 * GUI_SCALE),
                                    top: px(67.0 * GUI_SCALE),
                                    width: px(8.0 * GUI_SCALE),
                                    height: px(track_height),
                                    border: UiRect::all(px(1.5)),
                                    border_radius: BorderRadius::all(px(3.0)),
                                    ..default()
                                },
                                BackgroundColor(palette::SCROLLER_TRACK_BG),
                                BorderColor::all(palette::SLOT_BORDER),
                            ))
                            .with_children(|track| {
                                track.spawn((
                                    InventoryMenuEntity,
                                    Button,
                                    Hovered::default(),
                                    InventoryScrollThumb,
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(-2.0 * GUI_SCALE),
                                        top: px(thumb_top),
                                        width: px(12.0 * GUI_SCALE),
                                        height: px(thumb_height),
                                        border: UiRect::all(px(1.5)),
                                        border_radius: BorderRadius::all(px(3.0)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::SCROLLER_THUMB_BG),
                                    BorderColor::all(palette::SCROLLER_THUMB_BORDER),
                                    ZIndex(10),
                                ));
                            });

                            // Bottom Hotbar Row (mirrored hotbar accessible in creative): 9 slots at (156..308, 228), 16x16 px
                            for (c, &slot_x) in INVENTORY_SLOT_X_COORDS
                                .iter()
                                .enumerate()
                                .take(HOTBAR_SLOT_COUNT)
                            {
                                let slot_voxel = hotbar.slots[c];
                                let icon_handle = slot_voxel
                                    .map(|v| icons.get(v))
                                    .unwrap_or_else(|| icons.get(Voxel::Dolomite));
                                let icon_vis = if slot_voxel.is_some() {
                                    Visibility::Visible
                                } else {
                                    Visibility::Hidden
                                };

                                card.spawn((
                                    InventoryMenuEntity,
                                    Button,
                                    Hovered::default(),
                                    InventoryHotbarSlot { index: c },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: px(slot_x * GUI_SCALE),
                                        top: px(HOTBAR_ROW_Y * GUI_SCALE),
                                        width: px(16.0 * GUI_SCALE),
                                        height: px(16.0 * GUI_SCALE),
                                        display: Display::Flex,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(px(1.5)),
                                        border_radius: BorderRadius::all(px(3.0)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::SLOT_BG),
                                    BorderColor::all(palette::SLOT_BORDER),
                                ))
                                .with_children(|slot| {
                                    slot.spawn((
                                        InventoryMenuEntity,
                                        InventoryHotbarSlotIcon { index: c },
                                        ImageNode {
                                            image: icon_handle,
                                            ..default()
                                        },
                                        Node {
                                            width: px(16.0 * GUI_SCALE),
                                            height: px(16.0 * GUI_SCALE),
                                            ..default()
                                        },
                                        ZIndex(5),
                                        icon_vis,
                                    ));

                                    slot.spawn((
                                        InventoryMenuEntity,
                                        SlotHoverHighlight,
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: px(0.0),
                                            top: px(0.0),
                                            width: px(16.0 * GUI_SCALE),
                                            height: px(16.0 * GUI_SCALE),
                                            border: UiRect::all(px(2.0)),
                                            border_radius: BorderRadius::all(px(3.0)),
                                            ..default()
                                        },
                                        BackgroundColor(palette::SLOT_HOVER_BG),
                                        BorderColor::all(palette::SLOT_HOVER_BORDER),
                                        ZIndex(1),
                                        Visibility::Hidden,
                                    ));

                                    slot.spawn((
                                        InventoryMenuEntity,
                                        Text::new(format!("{}", c + 1)),
                                        num_font.clone(),
                                        TextColor(Color::srgba(0.85, 0.88, 0.92, 0.80)),
                                        text_shadow_default(),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            top: px(1.0 * GUI_SCALE),
                                            left: px(2.0 * GUI_SCALE),
                                            ..default()
                                        },
                                        ZIndex(15),
                                    ));

                                    let h_cnt = if slot_voxel.is_some() {
                                        hotbar.counts[c]
                                    } else {
                                        0
                                    };
                                    slot.spawn((
                                        InventoryMenuEntity,
                                        InventoryHotbarSlotCount { index: c },
                                        Text::new(if h_cnt > 1 {
                                            format!("{}", h_cnt)
                                        } else {
                                            String::new()
                                        }),
                                        num_font.clone(),
                                        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.96)),
                                        text_shadow_default(),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            bottom: px(1.0 * GUI_SCALE),
                                            right: px(2.0 * GUI_SCALE),
                                            ..default()
                                        },
                                        ZIndex(16),
                                    ));
                                });
                            }
                        }
                    }
                });

            // Floating hover tooltip for items
            let tip_font = make_font(14.0);
            backdrop
                .spawn((
                    InventoryMenuEntity,
                    InventoryTooltipBox,
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(0.0),
                        top: px(0.0),
                        padding: UiRect::axes(px(8.0), px(4.0)),
                        border: UiRect::all(px(1.5)),
                        border_radius: BorderRadius::all(px(3.0)),
                        display: Display::Flex,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.07, 0.12, 0.96)),
                    BorderColor::all(Color::srgba(0.38, 0.42, 0.58, 0.90)),
                    ZIndex(850),
                    Visibility::Hidden,
                ))
                .with_children(|tip| {
                    tip.spawn((
                        InventoryMenuEntity,
                        InventoryTooltipText,
                        Text::new(""),
                        tip_font,
                        TextColor(Color::srgb(1.0, 1.0, 1.0)),
                        text_shadow_default(),
                    ));
                });
        });
}

#[allow(clippy::too_many_arguments)]
fn handle_creative_toggle_interaction(
    mouse: Res<ButtonInput<MouseButton>>,
    mut tab_state: ResMut<InventoryTab>,
    game_mode: Option<Res<crate::player::GameMode>>,
    mut commands: Commands,
    query: Query<Entity, With<InventoryMenuRoot>>,
    asset_server: Res<AssetServer>,
    hotbar: Res<Hotbar>,
    player_inv: Res<PlayerInventory>,
    icons: Res<BlockIcons>,
    active_cat: Res<ActiveCreativeCategory>,
    scroll_state: Res<InventoryScrollState>,
    mut search_query: ResMut<CreativeSearchQuery>,
    app_font: Option<Res<AppFont>>,
    loc: Option<Res<crate::core::Localization>>,
    game_settings: Option<Res<crate::menu::GameSettings>>,
    toggle_query: Query<(&Hovered, Has<Pressed>), With<InventoryToggleTabButton>>,
) {
    let is_creative = game_mode.is_none_or(|m| *m == crate::player::GameMode::Creative);
    if !is_creative {
        return;
    }
    let (gui_scale, dimming_alpha) = game_settings
        .as_ref()
        .map_or((4, 0.75), |s| (s.gui_scale, s.background_dimming.alpha()));
    for (hovered, _is_pressed) in &toggle_query {
        if mouse.just_pressed(MouseButton::Left) && hovered.get() {
            *tab_state = match *tab_state {
                InventoryTab::Creative => InventoryTab::Player,
                InventoryTab::Player => InventoryTab::Creative,
            };
            search_query.is_focused = false;
            search_query.cursor = 0;
            search_query.selection = None;
            for entity in &query {
                commands.entity(entity).despawn();
            }
            build_inventory_ui(
                &mut commands,
                &asset_server,
                &hotbar,
                &player_inv,
                &icons,
                *tab_state,
                is_creative,
                active_cat.0,
                &scroll_state,
                &search_query,
                app_font.as_ref().map(|f| f.source()),
                loc.as_deref(),
                gui_scale,
                dimming_alpha,
            );
            break;
        }
    }
}

fn handle_category_tab_interaction(
    mouse: Res<ButtonInput<MouseButton>>,
    mut active_cat: ResMut<ActiveCreativeCategory>,
    mut scroll_state: ResMut<InventoryScrollState>,
    mut commands: Commands,
    query: Query<Entity, With<InventoryMenuRoot>>,
    asset_server: Res<AssetServer>,
    hotbar: Res<Hotbar>,
    player_inv: Res<PlayerInventory>,
    icons: Res<BlockIcons>,
    tab_state: Res<InventoryTab>,
    search_query: Res<CreativeSearchQuery>,
    app_font: Option<Res<AppFont>>,
    loc: Option<Res<crate::core::Localization>>,
    game_settings: Option<Res<crate::menu::GameSettings>>,
    cat_query: Query<(&Hovered, &CategoryTabButton)>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }

    let (gui_scale, dimming_alpha) = game_settings
        .as_ref()
        .map_or((4, 0.75), |s| (s.gui_scale, s.background_dimming.alpha()));
    for (hovered, cat_btn) in &cat_query {
        if hovered.get() && active_cat.0 != cat_btn.category {
            active_cat.0 = cat_btn.category;
            scroll_state.scroll_row = 0;
            for entity in &query {
                commands.entity(entity).despawn();
            }
            build_inventory_ui(
                &mut commands,
                &asset_server,
                &hotbar,
                &player_inv,
                &icons,
                *tab_state,
                true,
                active_cat.0,
                &scroll_state,
                &search_query,
                app_font.as_ref().map(|f| f.source()),
                loc.as_deref(),
                gui_scale,
                dimming_alpha,
            );
            break;
        }
    }
}

fn handle_inventory_action_buttons(
    mut player_inv: ResMut<PlayerInventory>,
    loc: Option<Res<crate::core::Localization>>,
    action_query: Query<(&Hovered, &InventoryAction, &Children)>,
    mut hover_query: Query<&mut Visibility, With<ActionBtnHover>>,
    mouse: Res<ButtonInput<MouseButton>>,
) {
    let left_click = mouse.just_pressed(MouseButton::Left);

    for (hovered, action, children) in &action_query {
        let is_hovered = hovered.get();
        let enabled = matches!(action, InventoryAction::Sort | InventoryAction::Lock);
        for child in children.iter() {
            if let Ok(mut vis) = hover_query.get_mut(child) {
                let target = if is_hovered && enabled {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                if *vis != target {
                    *vis = target;
                }
            }
        }

        if is_hovered && left_click && enabled {
            match action {
                InventoryAction::Sort => {
                    let limit = player_inv.unlocked_slots.min(PLAYER_INVENTORY_SLOTS);
                    let mut items: Vec<(Voxel, u16)> = (0..limit)
                        .filter_map(|i| {
                            player_inv.slots[i].map(|v| (v, player_inv.counts[i].max(1)))
                        })
                        .collect();
                    items.sort_by(|(a, _), (b, _)| {
                        let na = loc
                            .as_ref()
                            .map_or_else(|| a.label().to_lowercase(), |l| l.t_block(*a).to_lowercase());
                        let nb = loc
                            .as_ref()
                            .map_or_else(|| b.label().to_lowercase(), |l| l.t_block(*b).to_lowercase());
                        na.cmp(&nb)
                    });
                    player_inv.slots = [None; PLAYER_INVENTORY_SLOTS];
                    player_inv.counts = [0; PLAYER_INVENTORY_SLOTS];
                    for (v, cnt) in items {
                        player_inv.add_item_stack(v, cnt);
                    }
                }
                InventoryAction::Lock => {}
                InventoryAction::TransferUp | InventoryAction::TransferDown => {}
            }
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct RebuildUiParams<'w, 's> {
    commands: Commands<'w, 's>,
    query: Query<'w, 's, Entity, With<InventoryMenuRoot>>,
    asset_server: Res<'w, AssetServer>,
    hotbar: Res<'w, Hotbar>,
    player_inv: Res<'w, PlayerInventory>,
    icons: Res<'w, BlockIcons>,
    app_font: Option<Res<'w, AppFont>>,
    loc: Option<Res<'w, crate::core::Localization>>,
    game_settings: Option<Res<'w, crate::menu::GameSettings>>,
}

fn handle_creative_search_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut search_query: ResMut<CreativeSearchQuery>,
    mut scroll_state: ResMut<InventoryScrollState>,
    search_bar_query: Query<&Hovered, With<CreativeSearchBar>>,
    mut text_query: Query<&mut Text, With<CreativeSearchText>>,
    tab_state: Res<InventoryTab>,
    active_cat: Res<ActiveCreativeCategory>,
    mut ui: RebuildUiParams,
) {
    if *tab_state != InventoryTab::Creative {
        return;
    }

    let mut focus_changed = false;
    let mut query_changed = false;

    if mouse.just_pressed(MouseButton::Left) {
        let is_over_search = search_bar_query.iter().any(|h| h.get());
        if is_over_search {
            if !search_query.is_focused {
                search_query.is_focused = true;
                search_query.cursor = search_query.query.len();
                focus_changed = true;
            }
        } else if search_query.is_focused {
            search_query.is_focused = false;
            focus_changed = true;
        }
    }

    if search_query.is_focused {
        for key in keyboard.get_just_pressed() {
            let ch = match key {
                KeyCode::KeyA => Some('a'),
                KeyCode::KeyB => Some('b'),
                KeyCode::KeyC => Some('c'),
                KeyCode::KeyD => Some('d'),
                KeyCode::KeyE => Some('e'),
                KeyCode::KeyF => Some('f'),
                KeyCode::KeyG => Some('g'),
                KeyCode::KeyH => Some('h'),
                KeyCode::KeyI => Some('i'),
                KeyCode::KeyJ => Some('j'),
                KeyCode::KeyK => Some('k'),
                KeyCode::KeyL => Some('l'),
                KeyCode::KeyM => Some('m'),
                KeyCode::KeyN => Some('n'),
                KeyCode::KeyO => Some('o'),
                KeyCode::KeyP => Some('p'),
                KeyCode::KeyQ => Some('q'),
                KeyCode::KeyR => Some('r'),
                KeyCode::KeyS => Some('s'),
                KeyCode::KeyT => Some('t'),
                KeyCode::KeyU => Some('u'),
                KeyCode::KeyV => Some('v'),
                KeyCode::KeyW => Some('w'),
                KeyCode::KeyX => Some('x'),
                KeyCode::KeyY => Some('y'),
                KeyCode::KeyZ => Some('z'),
                KeyCode::Space => Some(' '),
                KeyCode::Backspace => {
                    if !search_query.query.is_empty() {
                        search_query.query.pop();
                        search_query.cursor = search_query.query.len();
                        scroll_state.scroll_row = 0;
                        query_changed = true;
                    }
                    None
                }
                KeyCode::Escape | KeyCode::Enter => {
                    search_query.is_focused = false;
                    focus_changed = true;
                    None
                }
                _ => None,
            };

            if let Some(c) = ch
                && search_query.query.len() < 20
            {
                search_query.query.push(c);
                search_query.cursor = search_query.query.len();
                scroll_state.scroll_row = 0;
                query_changed = true;
            }
        }
    }

    if focus_changed || query_changed {
        for mut text in &mut text_query {
            let placeholder = ui
                .loc
                .as_ref()
                .map_or("Search...", |l| l.t("creative.search_placeholder"));
            let display_text = if !search_query.is_focused && search_query.query.is_empty() {
                placeholder.to_string()
            } else if search_query.is_focused && search_query.query.is_empty() {
                "|".to_string()
            } else {
                search_query.query.clone()
            };
            text.0 = display_text;
        }
    }

    if query_changed {
        // Rebuild catalog grid slots
        for entity in &ui.query {
            ui.commands.entity(entity).despawn();
        }
        let gui_scale = ui.game_settings.as_ref().map_or(4, |s| s.gui_scale);
        let dimming_alpha = ui
            .game_settings
            .as_ref()
            .map_or(0.75, |s| s.background_dimming.alpha());
        build_inventory_ui(
            &mut ui.commands,
            &ui.asset_server,
            &ui.hotbar,
            &ui.player_inv,
            &ui.icons,
            *tab_state,
            true,
            active_cat.0,
            &scroll_state,
            &search_query,
            ui.app_font.as_ref().map(|f| f.source()),
            ui.loc.as_deref(),
            gui_scale,
            dimming_alpha,
        );
    }
}

fn handle_inventory_scroll(
    mouse: Res<ButtonInput<MouseButton>>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
    tab_state: Res<InventoryTab>,
    active_cat: Res<ActiveCreativeCategory>,
    search_query: Res<CreativeSearchQuery>,
    mut scroll_state: ResMut<InventoryScrollState>,
    icons: Res<BlockIcons>,
    window_query: Query<&Window, With<PrimaryWindow>>,
    card_query: Query<(&GlobalTransform, &ComputedNode), With<InventoryCard>>,
    track_interaction_query: Query<Has<Pressed>, With<InventoryScrollTrack>>,
    thumb_interaction_query: Query<Has<Pressed>, With<InventoryScrollThumb>>,
    mut thumb_node_query: Query<&mut Node, With<InventoryScrollThumb>>,
    mut catalog_slot_query: Query<&mut InventoryCatalogSlot>,
    mut catalog_icon_query: Query<(&InventoryCatalogSlotIcon, &mut ImageNode, &mut Visibility)>,
    ui_scale: Option<Res<bevy::ui::UiScale>>,
    loc: Option<Res<crate::core::Localization>>,
) {
    if *tab_state != InventoryTab::Creative {
        return;
    }

    let scale = ui_scale.as_ref().map_or(1.0, |s| s.0);
    let filtered =
        filtered_creative_blocks(active_cat.0, &search_query.query, loc.as_deref());
    let max_scroll = max_filtered_scroll(filtered.len());
    let mut row_changed = false;

    let track_height_logical = 164.0 * GUI_SCALE;
    let thumb_height_logical = 16.0 * GUI_SCALE;
    let max_travel_logical = (track_height_logical - thumb_height_logical).max(1.0);

    // 1. Mouse wheel scrolling
    let scroll_y = mouse_scroll.delta.y;
    if scroll_y > 0.05 && scroll_state.scroll_row > 0 {
        scroll_state.scroll_row = scroll_state.scroll_row.saturating_sub(1);
        row_changed = true;
    } else if scroll_y < -0.05 && scroll_state.scroll_row < max_scroll {
        scroll_state.scroll_row = (scroll_state.scroll_row + 1).min(max_scroll);
        row_changed = true;
    }

    // 2. Track & thumb mouse hit detection
    let left_pressed = mouse.pressed(MouseButton::Left);
    let left_just_pressed = mouse.just_pressed(MouseButton::Left);
    let cursor_pos = window_query.iter().next().and_then(|w| w.cursor_position());

    let (top_left, card_w, card_h) = if let Some((card_tf, card_node)) = card_query.iter().next() {
        let size = card_node.size();
        let card_scale = card_tf.to_scale_rotation_translation().0.x;
        let actual_size = size * card_scale;
        if actual_size.x > 10.0 && actual_size.y > 10.0 {
            let center = card_tf.translation().truncate();
            (center - actual_size * 0.5, actual_size.x, actual_size.y)
        } else if let Some(w) = window_query.iter().next() {
            let w_size = Vec2::new(WINDOW_WIDTH * scale, WINDOW_HEIGHT * scale);
            (
                Vec2::new((w.width() - w_size.x) * 0.5, (w.height() - w_size.y) * 0.5),
                w_size.x,
                w_size.y,
            )
        } else {
            (Vec2::ZERO, WINDOW_WIDTH, WINDOW_HEIGHT)
        }
    } else if let Some(w) = window_query.iter().next() {
        let w_size = Vec2::new(WINDOW_WIDTH * scale, WINDOW_HEIGHT * scale);
        (
            Vec2::new((w.width() - w_size.x) * 0.5, (w.height() - w_size.y) * 0.5),
            w_size.x,
            w_size.y,
        )
    } else {
        (Vec2::ZERO, WINDOW_WIDTH, WINDOW_HEIGHT)
    };

    let eff_scale_x = card_w / 480.0;
    let eff_scale_y = card_h / 270.0;
    let track_screen_x = top_left.x + 339.0 * eff_scale_x;
    let track_screen_y = top_left.y + 67.0 * eff_scale_y;
    let track_screen_w = 8.0 * eff_scale_x;
    let track_screen_h = 164.0 * eff_scale_y;
    let thumb_screen_h = 16.0 * eff_scale_y;
    let max_travel_screen = (track_screen_h - thumb_screen_h).max(1.0);

    let track_hit_rect = Rect::from_corners(
        Vec2::new(
            track_screen_x - 12.0 * scale.max(0.1),
            track_screen_y - 6.0 * scale.max(0.1),
        ),
        Vec2::new(
            track_screen_x + track_screen_w.max(1.0) + 12.0 * scale.max(0.1),
            track_screen_y + track_screen_h.max(1.0) + 6.0 * scale.max(0.1),
        ),
    );

    let is_inside_track = cursor_pos.is_some_and(|pos| track_hit_rect.contains(pos));
    let track_pressed =
        track_interaction_query.iter().any(|p| p) || thumb_interaction_query.iter().any(|p| p);

    if left_just_pressed && (is_inside_track || track_pressed) {
        scroll_state.is_dragging_thumb = true;
    }

    if !left_pressed {
        scroll_state.is_dragging_thumb = false;
    }

    if scroll_state.is_dragging_thumb && left_pressed {
        if let Some(pos) = cursor_pos {
            let cursor_rel_y = pos.y - track_screen_y;
            let clamped_y = (cursor_rel_y - thumb_screen_h * 0.5).clamp(0.0, max_travel_screen);
            let fraction = clamped_y / max_travel_screen;
            let thumb_top_logical = fraction * max_travel_logical;

            for mut thumb_node in &mut thumb_node_query {
                thumb_node.top = px(thumb_top_logical);
            }

            let target_row = ((fraction * max_scroll as f32).round() as usize).min(max_scroll);
            if target_row != scroll_state.scroll_row {
                scroll_state.scroll_row = target_row;
                row_changed = true;
            }
        }
    } else {
        // Sync thumb position whenever not actively dragging
        let cur_row = scroll_state.scroll_row;
        let thumb_top_logical = if max_scroll > 0 {
            (cur_row as f32 / max_scroll as f32) * max_travel_logical
        } else {
            0.0
        };

        for mut thumb_node in &mut thumb_node_query {
            thumb_node.top = px(thumb_top_logical);
        }
    }

    // 3. Update catalog slot icons and voxel data directly
    if row_changed {
        let cur_row = scroll_state.scroll_row;
        for mut slot in &mut catalog_slot_query {
            let block_idx = cur_row * CATALOG_COLS + slot.slot_index;
            slot.voxel = filtered.get(block_idx).copied();
        }

        for (icon, mut img, mut vis) in &mut catalog_icon_query {
            let block_idx = cur_row * CATALOG_COLS + icon.slot_index;
            if let Some(&v) = filtered.get(block_idx) {
                *vis = Visibility::Visible;
                img.image = icons.get(v);
            } else {
                *vis = Visibility::Hidden;
            }
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct SlotInteractionQueries<'w, 's> {
    storage_slot_query: Query<
        'w,
        's,
        (
            &'static Hovered,
            &'static PlayerStorageSlot,
            &'static Children,
        ),
        (
            With<PlayerStorageSlot>,
            Without<InventoryHotbarSlot>,
            Without<InventoryCatalogSlot>,
        ),
    >,
    hotbar_slot_query: Query<
        'w,
        's,
        (
            &'static Hovered,
            &'static InventoryHotbarSlot,
            &'static Children,
        ),
        (
            With<InventoryHotbarSlot>,
            Without<PlayerStorageSlot>,
            Without<InventoryCatalogSlot>,
        ),
    >,
    catalog_slot_query: Query<
        'w,
        's,
        (
            &'static Hovered,
            &'static InventoryCatalogSlot,
            &'static Children,
        ),
        (
            With<InventoryCatalogSlot>,
            Without<PlayerStorageSlot>,
            Without<InventoryHotbarSlot>,
        ),
    >,
    offhand_query: Query<
        'w,
        's,
        (&'static Hovered, &'static Children),
        (With<InventoryOffhandSlot>, Without<InventoryUtilitySlot>),
    >,
    utility_query: Query<
        'w,
        's,
        (&'static Hovered, &'static Children),
        (
            With<InventoryUtilitySlot>,
            Without<InventoryOffhandSlot>,
            Without<InventoryAccessorySlot>,
        ),
    >,
    accessory_query: Query<
        'w,
        's,
        (&'static Hovered, &'static InventoryAccessorySlot, &'static Children),
        (Without<InventoryOffhandSlot>, Without<InventoryUtilitySlot>),
    >,
    hover_overlay_query: Query<'w, 's, &'static mut Visibility, With<SlotHoverHighlight>>,
}

fn interact_stack_slot(
    held: &mut HeldInventoryItem,
    slot_v: &mut Option<Voxel>,
    slot_c: &mut u16,
    right_click: bool,
) {
    if right_click {
        if held.voxel.is_none() {
            if let Some(v) = *slot_v {
                let total = (*slot_c).max(1);
                let take = total.div_ceil(2);
                let remain = total - take;
                held.voxel = Some(v);
                held.count = take;
                if remain == 0 {
                    *slot_v = None;
                    *slot_c = 0;
                } else {
                    *slot_c = remain;
                }
            }
        } else if let Some(hv) = held.voxel {
            let max_s = hv.max_stack_size();
            if slot_v.is_none() {
                *slot_v = Some(hv);
                *slot_c = 1;
                held.count = held.count.saturating_sub(1);
                if held.count == 0 {
                    held.voxel = None;
                }
            } else if *slot_v == Some(hv) && *slot_c < max_s {
                *slot_c += 1;
                held.count = held.count.saturating_sub(1);
                if held.count == 0 {
                    held.voxel = None;
                }
            } else {
                std::mem::swap(&mut held.voxel, slot_v);
                std::mem::swap(&mut held.count, slot_c);
            }
        }
    } else if let Some(hv) = held.voxel
        && *slot_v == Some(hv)
        && *slot_c < hv.max_stack_size()
    {
        let space = hv.max_stack_size() - *slot_c;
        let add = held.count.max(1).min(space);
        *slot_c += add;
        held.count = held.count.saturating_sub(add);
        if held.count == 0 {
            held.voxel = None;
        }
    } else {
        std::mem::swap(&mut held.voxel, slot_v);
        std::mem::swap(&mut held.count, slot_c);
        if held.voxel.is_some() && held.count == 0 {
            held.count = 1;
        }
        if slot_v.is_some() && *slot_c == 0 {
            *slot_c = 1;
        }
    }
}

fn handle_inventory_slot_interaction(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut held_item: ResMut<HeldInventoryItem>,
    mut hotbar: ResMut<Hotbar>,
    mut player_inv: ResMut<PlayerInventory>,
    selected_voxel: Option<ResMut<crate::gameplay::SelectedVoxel>>,
    tab_state: Res<InventoryTab>,
    scroll_state: Res<InventoryScrollState>,
    window_query: Query<&Window, With<PrimaryWindow>>,
    card_query: Query<(&GlobalTransform, &ComputedNode), With<InventoryCard>>,
    player_query: Query<&Transform, With<crate::player::Player>>,
    mut dragged_slots: Local<std::collections::HashSet<(u8, usize)>>,
    slots: SlotInteractionQueries,
) {
    let is_shift = keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight);
    let left_click = mouse.just_pressed(MouseButton::Left);
    let left_held = mouse.pressed(MouseButton::Left);
    let left_released = mouse.just_released(MouseButton::Left);
    let right_click = mouse.just_pressed(MouseButton::Right);

    if !left_held && !left_released {
        dragged_slots.clear();
    }

    let digit_pressed: Option<usize> = [
        (KeyCode::Digit1, 0),
        (KeyCode::Digit2, 1),
        (KeyCode::Digit3, 2),
        (KeyCode::Digit4, 3),
        (KeyCode::Digit5, 4),
        (KeyCode::Digit6, 5),
        (KeyCode::Digit7, 6),
        (KeyCode::Digit8, 7),
        (KeyCode::Digit9, 8),
    ]
    .into_iter()
    .find_map(|(k, idx)| {
        if keyboard.just_pressed(k) {
            Some(idx)
        } else {
            None
        }
    });

    let mut any_interacted = false;

    let SlotInteractionQueries {
        mut storage_slot_query,
        mut hotbar_slot_query,
        mut catalog_slot_query,
        mut offhand_query,
        mut utility_query,
        mut accessory_query,
        mut hover_overlay_query,
    } = slots;

    // 1. Main Player Storage Slots
    for (hovered, slot, children) in &mut storage_slot_query {
        let slot_idx = slot.slot_index;
        let is_unlocked = player_inv.is_slot_unlocked(slot_idx);
        let is_hovered = is_unlocked && hovered.get();
        for child in children.iter() {
            if let Ok(mut vis) = hover_overlay_query.get_mut(child) {
                let target = if is_hovered {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                if *vis != target {
                    *vis = target;
                }
            }
        }

        if is_hovered {
            // Number key quick swap with hotbar
            if let Some(h_idx) = digit_pressed {
                any_interacted = true;
                std::mem::swap(&mut hotbar.slots[h_idx], &mut player_inv.slots[slot_idx]);
                std::mem::swap(&mut hotbar.counts[h_idx], &mut player_inv.counts[slot_idx]);
            } else if is_shift
                && (left_click || (left_held && !dragged_slots.contains(&(0, slot_idx))))
            {
                any_interacted = true;
                dragged_slots.insert((0, slot_idx));
                if let Some(item) = player_inv.slots[slot_idx] {
                    let count = player_inv.counts[slot_idx].max(1);
                    let rem = hotbar.try_stack_existing(item, count);
                    let rem2 = hotbar.add_to_empty(item, rem);
                    if rem2 == 0 {
                        player_inv.slots[slot_idx] = None;
                        player_inv.counts[slot_idx] = 0;
                    } else {
                        player_inv.counts[slot_idx] = rem2;
                    }
                }
            } else if left_click {
                any_interacted = true;
                dragged_slots.insert((0, slot_idx));
                let inv = &mut *player_inv;
                interact_stack_slot(
                    &mut held_item,
                    &mut inv.slots[slot_idx],
                    &mut inv.counts[slot_idx],
                    false,
                );
            } else if left_released
                && held_item.voxel.is_some()
                && !dragged_slots.contains(&(0, slot_idx))
            {
                any_interacted = true;
                let inv = &mut *player_inv;
                interact_stack_slot(
                    &mut held_item,
                    &mut inv.slots[slot_idx],
                    &mut inv.counts[slot_idx],
                    false,
                );
            } else if right_click {
                any_interacted = true;
                let inv = &mut *player_inv;
                interact_stack_slot(
                    &mut held_item,
                    &mut inv.slots[slot_idx],
                    &mut inv.counts[slot_idx],
                    true,
                );
            }
        }
    }

    // 2. Mirrored Hotbar Slots
    for (hovered, slot, children) in &mut hotbar_slot_query {
        let is_hovered = hovered.get();
        for child in children.iter() {
            if let Ok(mut vis) = hover_overlay_query.get_mut(child) {
                let target = if is_hovered {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                if *vis != target {
                    *vis = target;
                }
            }
        }

        if is_hovered {
            let h_idx = slot.index;
            if is_shift
                && *tab_state == InventoryTab::Player
                && (left_click || (left_held && !dragged_slots.contains(&(1, h_idx))))
            {
                any_interacted = true;
                dragged_slots.insert((1, h_idx));
                if let Some(item) = hotbar.slots[h_idx] {
                    let count = hotbar.counts[h_idx].max(1);
                    let rem = player_inv.add_item_stack(item, count);
                    if rem == 0 {
                        hotbar.slots[h_idx] = None;
                        hotbar.counts[h_idx] = 0;
                    } else {
                        hotbar.counts[h_idx] = rem;
                    }
                }
            } else if is_shift
                && *tab_state == InventoryTab::Creative
                && (left_click || (left_held && !dragged_slots.contains(&(1, h_idx))))
            {
                // In Creative tab, Shift+Click or Shift+Drag discards/deletes hotbar item
                any_interacted = true;
                dragged_slots.insert((1, h_idx));
                hotbar.slots[h_idx] = None;
                hotbar.counts[h_idx] = 0;
            } else if left_click {
                any_interacted = true;
                dragged_slots.insert((1, h_idx));
                let hb = &mut *hotbar;
                interact_stack_slot(
                    &mut held_item,
                    &mut hb.slots[h_idx],
                    &mut hb.counts[h_idx],
                    false,
                );
            } else if left_released
                && held_item.voxel.is_some()
                && !dragged_slots.contains(&(1, h_idx))
            {
                any_interacted = true;
                let hb = &mut *hotbar;
                interact_stack_slot(
                    &mut held_item,
                    &mut hb.slots[h_idx],
                    &mut hb.counts[h_idx],
                    false,
                );
            } else if right_click {
                any_interacted = true;
                let hb = &mut *hotbar;
                interact_stack_slot(
                    &mut held_item,
                    &mut hb.slots[h_idx],
                    &mut hb.counts[h_idx],
                    true,
                );
            }
        }
    }

    // 3. Off-hand Slot
    for (hovered, children) in &mut offhand_query {
        let is_hovered = hovered.get();
        for child in children.iter() {
            if let Ok(mut vis) = hover_overlay_query.get_mut(child) {
                let target = if is_hovered {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                if *vis != target {
                    *vis = target;
                }
            }
        }

        if is_hovered && (left_click || right_click) {
            any_interacted = true;
            let inv = &mut *player_inv;
            interact_stack_slot(
                &mut held_item,
                &mut inv.offhand_slot,
                &mut inv.offhand_count,
                right_click,
            );
        }
    }

    // 4. Quick Utility Slot (reserved for future utility gear: backpacks, quivers, shields)
    for (hovered, children) in &mut utility_query {
        let is_hovered = hovered.get();
        for child in children.iter() {
            if let Ok(mut vis) = hover_overlay_query.get_mut(child) {
                let target = if is_hovered {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                if *vis != target {
                    *vis = target;
                }
            }
        }

        if is_hovered
            && left_click
            && ((held_item.voxel.is_none() && player_inv.utility_slot.is_some())
                || held_item.voxel == Some(Voxel::EquipQuiver))
        {
            any_interacted = true;
            let inv = &mut *player_inv;
            interact_stack_slot(
                &mut held_item,
                &mut inv.utility_slot,
                &mut inv.utility_count,
                false,
            );
        }
    }

    // 4b. Accessory Slots (Ring & Necklace)
    for (hovered, acc_slot, children) in &mut accessory_query {
        let is_hovered = hovered.get();
        for child in children.iter() {
            if let Ok(mut vis) = hover_overlay_query.get_mut(child) {
                let target = if is_hovered {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                if *vis != target {
                    *vis = target;
                }
            }
        }
        let kind = acc_slot.0;
        let current = match kind {
            AccessorySlotKind::Necklace => player_inv.necklace_slot,
            AccessorySlotKind::Ring => player_inv.ring_slot,
        };
        if is_hovered
            && left_click
            && ((held_item.voxel.is_none() && current.is_some())
                || held_item.voxel.is_some_and(|v| kind.accepts(v)))
        {
            any_interacted = true;
            let inv = &mut *player_inv;
            match kind {
                AccessorySlotKind::Necklace => interact_stack_slot(
                    &mut held_item,
                    &mut inv.necklace_slot,
                    &mut inv.necklace_count,
                    false,
                ),
                AccessorySlotKind::Ring => interact_stack_slot(
                    &mut held_item,
                    &mut inv.ring_slot,
                    &mut inv.ring_count,
                    false,
                ),
            }
        }
    }

    // 5. Creative Catalog Slots
    for (hovered, slot, children) in &mut catalog_slot_query {
        let is_hovered = hovered.get();
        for child in children.iter() {
            if let Ok(mut vis) = hover_overlay_query.get_mut(child) {
                let target = if is_hovered {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                if *vis != target {
                    *vis = target;
                }
            }
        }

        if is_hovered {
            let c_idx = slot.slot_index;
            if let Some(h_idx) = digit_pressed {
                any_interacted = true;
                if let Some(voxel) = slot.voxel {
                    hotbar.slots[h_idx] = Some(voxel);
                    hotbar.counts[h_idx] = voxel.max_stack_size();
                }
            } else if is_shift
                && (left_click || (left_held && !dragged_slots.contains(&(2, c_idx))))
            {
                any_interacted = true;
                dragged_slots.insert((2, c_idx));
                if let Some(voxel) = slot.voxel {
                    let stack = voxel.max_stack_size();
                    if let Some(empty_idx) = hotbar.slots.iter().position(|s| s.is_none()) {
                        hotbar.slots[empty_idx] = Some(voxel);
                        hotbar.counts[empty_idx] = stack;
                    } else {
                        let active = hotbar.active_slot;
                        hotbar.slots[active] = Some(voxel);
                        hotbar.counts[active] = stack;
                    }
                }
            } else if left_click || right_click {
                any_interacted = true;
                if let Some(voxel) = slot.voxel {
                    held_item.voxel = Some(voxel);
                    held_item.count = if right_click {
                        1
                    } else {
                        voxel.max_stack_size()
                    };
                } else {
                    // Empty catalog slot: clicking with held item discards it
                    held_item.voxel = None;
                    held_item.count = 0;
                }
            } else if left_released {
                // Releasing mouse over an empty catalog slot discards held item
                if slot.voxel.is_none() && held_item.voxel.is_some() {
                    any_interacted = true;
                    held_item.voxel = None;
                    held_item.count = 0;
                }
            }
        }
    }

    // 6. Sync active held voxel with active hotbar slot
    if let Some(mut sel) = selected_voxel {
        sel.0 = hotbar.slots[hotbar.active_slot];
    }

    // 7. Deselect held item if clicking or releasing outside the card (and no slot was clicked)
    let outside_trigger = !any_interacted && (left_click || right_click || left_released);
    if outside_trigger
        && !scroll_state.is_dragging_thumb
        && let (Some(window), Some((transform, computed))) =
            (window_query.iter().next(), card_query.iter().next())
        && let Some(cursor_pos) = window.cursor_position()
    {
        let center = transform.translation().truncate();
        let half = computed.size() * 0.5;
        let card_rect = Rect::from_corners(center - half, center + half);
        if !card_rect.contains(cursor_pos)
            && let Some(discarded) = held_item.voxel.take() {
                let drop_count = held_item.count.max(1);
                held_item.count = 0;
                let spawn_pos = player_query
                    .iter()
                    .next()
                    .map_or(Vec3::new(0.0, 20.0, 0.0), |t| {
                        t.translation + Vec3::Y * 1.38
                    });
                for _ in 0..drop_count {
                    commands.trigger(crate::gameplay::SpawnItemDropEvent {
                        position: spawn_pos + Vec3::NEG_Z * 0.45,
                        velocity: Vec3::new(0.0, 1.8, -4.5),
                        voxel: discarded,
                        pickup_delay: 1.5,
                    });
                }
            }
    }
}

#[allow(clippy::type_complexity)]
fn sync_inventory_hotbar_icons(
    hotbar: Res<Hotbar>,
    player_inv: Res<PlayerInventory>,
    icons: Res<BlockIcons>,
    mut hotbar_icons: Query<(&InventoryHotbarSlotIcon, &mut ImageNode, &mut Visibility)>,
    mut hotbar_counts: Query<
        (&InventoryHotbarSlotCount, &mut Text),
        (
            Without<PlayerStorageSlotCount>,
            Without<InventoryOffhandCount>,
        ),
    >,
    mut storage_icons: Query<
        (&PlayerStorageSlotIcon, &mut ImageNode, &mut Visibility),
        Without<InventoryHotbarSlotIcon>,
    >,
    mut storage_counts: Query<
        (&PlayerStorageSlotCount, &mut Text),
        (
            Without<InventoryHotbarSlotCount>,
            Without<InventoryOffhandCount>,
        ),
    >,
    mut offhand_counts: Query<
        &mut Text,
        (
            With<InventoryOffhandCount>,
            Without<InventoryHotbarSlotCount>,
            Without<PlayerStorageSlotCount>,
        ),
    >,
    mut offhand_icons: Query<
        (&mut ImageNode, &mut Visibility),
        (
            With<InventoryOffhandIcon>,
            Without<InventoryHotbarSlotIcon>,
            Without<PlayerStorageSlotIcon>,
        ),
    >,
    mut utility_icons: Query<
        (&mut ImageNode, &mut Visibility),
        (
            With<InventoryUtilityIcon>,
            Without<InventoryHotbarSlotIcon>,
            Without<PlayerStorageSlotIcon>,
            Without<InventoryOffhandIcon>,
            Without<InventoryOffhandPlaceholder>,
            Without<InventoryUtilityPlaceholder>,
        ),
    >,
    (mut offhand_placeholders, mut utility_placeholders, mut accessory_icons, mut accessory_placeholders): (
        Query<
            &mut Visibility,
            (
                With<InventoryOffhandPlaceholder>,
                Without<InventoryHotbarSlotIcon>,
                Without<PlayerStorageSlotIcon>,
                Without<InventoryOffhandIcon>,
                Without<InventoryUtilityIcon>,
                Without<InventoryUtilityPlaceholder>,
                Without<InventoryAccessoryIcon>,
                Without<InventoryAccessoryPlaceholder>,
            ),
        >,
        Query<
            &mut Visibility,
            (
                With<InventoryUtilityPlaceholder>,
                Without<InventoryHotbarSlotIcon>,
                Without<PlayerStorageSlotIcon>,
                Without<InventoryOffhandIcon>,
                Without<InventoryUtilityIcon>,
                Without<InventoryOffhandPlaceholder>,
                Without<InventoryAccessoryIcon>,
                Without<InventoryAccessoryPlaceholder>,
            ),
        >,
        Query<
            (&InventoryAccessoryIcon, &mut ImageNode, &mut Visibility),
            (
                Without<InventoryHotbarSlotIcon>,
                Without<PlayerStorageSlotIcon>,
                Without<InventoryOffhandIcon>,
                Without<InventoryUtilityIcon>,
                Without<InventoryOffhandPlaceholder>,
                Without<InventoryUtilityPlaceholder>,
                Without<InventoryAccessoryPlaceholder>,
            ),
        >,
        Query<
            (&InventoryAccessoryPlaceholder, &mut Visibility),
            (
                Without<InventoryHotbarSlotIcon>,
                Without<PlayerStorageSlotIcon>,
                Without<InventoryOffhandIcon>,
                Without<InventoryUtilityIcon>,
                Without<InventoryOffhandPlaceholder>,
                Without<InventoryUtilityPlaceholder>,
                Without<InventoryAccessoryIcon>,
            ),
        >,
    ),
) {
    if hotbar.is_changed() {
        for (icon, mut img, mut vis) in &mut hotbar_icons {
            if let Some(voxel) = hotbar.slots[icon.index] {
                img.image = icons.get(voxel);
                *vis = Visibility::Visible;
            } else {
                *vis = Visibility::Hidden;
            }
        }
        for (cnt_ui, mut txt) in &mut hotbar_counts {
            let count = if hotbar.slots[cnt_ui.index].is_some() {
                hotbar.counts[cnt_ui.index]
            } else {
                0
            };
            let next = if count > 1 {
                format!("{}", count)
            } else {
                String::new()
            };
            if txt.0 != next {
                txt.0 = next;
            }
        }
    }

    if player_inv.is_changed() {
        for (icon, mut img, mut vis) in &mut storage_icons {
            if let Some(voxel) = player_inv.slots.get(icon.slot_index).copied().flatten() {
                img.image = icons.get(voxel);
                *vis = Visibility::Visible;
            } else {
                *vis = Visibility::Hidden;
            }
        }
        for (cnt_ui, mut txt) in &mut storage_counts {
            let count = if player_inv
                .slots
                .get(cnt_ui.slot_index)
                .copied()
                .flatten()
                .is_some()
            {
                player_inv.counts[cnt_ui.slot_index]
            } else {
                0
            };
            let next = if count > 1 {
                format!("{}", count)
            } else {
                String::new()
            };
            if txt.0 != next {
                txt.0 = next;
            }
        }

        for (mut img, mut vis) in &mut offhand_icons {
            if let Some(voxel) = player_inv.offhand_slot {
                img.image = icons.get(voxel);
                *vis = Visibility::Visible;
            } else {
                *vis = Visibility::Hidden;
            }
        }
        for mut ph_vis in &mut offhand_placeholders {
            *ph_vis = if player_inv.offhand_slot.is_some() {
                Visibility::Hidden
            } else {
                Visibility::Visible
            };
        }
        for mut txt in &mut offhand_counts {
            let cnt = if player_inv.offhand_slot.is_some() {
                player_inv.offhand_count
            } else {
                0
            };
            let next = if cnt > 1 {
                format!("{}", cnt)
            } else {
                String::new()
            };
            if txt.0 != next {
                txt.0 = next;
            }
        }

        for (mut img, mut vis) in &mut utility_icons {
            if let Some(voxel) = player_inv.utility_slot {
                img.image = icons.get(voxel);
                *vis = Visibility::Visible;
            } else {
                *vis = Visibility::Hidden;
            }
        }
        for mut ph_vis in &mut utility_placeholders {
            *ph_vis = if player_inv.utility_slot.is_some() {
                Visibility::Hidden
            } else {
                Visibility::Visible
            };
        }
        for (acc_icon, mut img, mut vis) in &mut accessory_icons {
            let slot_voxel = match acc_icon.0 {
                AccessorySlotKind::Necklace => player_inv.necklace_slot,
                AccessorySlotKind::Ring => player_inv.ring_slot,
            };
            if let Some(voxel) = slot_voxel {
                img.image = icons.get(voxel);
                *vis = Visibility::Visible;
            } else {
                *vis = Visibility::Hidden;
            }
        }
        for (acc_ph, mut vis) in &mut accessory_placeholders {
            let occupied = match acc_ph.0 {
                AccessorySlotKind::Necklace => player_inv.necklace_slot.is_some(),
                AccessorySlotKind::Ring => player_inv.ring_slot.is_some(),
            };
            *vis = if occupied {
                Visibility::Hidden
            } else {
                Visibility::Visible
            };
        }
    }
}

fn update_inventory_tooltip(
    window_query: Query<&Window, With<PrimaryWindow>>,
    hotbar: Res<Hotbar>,
    player_inv: Res<PlayerInventory>,
    storage_query: Query<(&Hovered, &PlayerStorageSlot)>,
    hotbar_query: Query<(&Hovered, &InventoryHotbarSlot)>,
    catalog_query: Query<(&Hovered, &InventoryCatalogSlot)>,
    (offhand_query, utility_query, equip_slot_query): (
        Query<&Hovered, With<InventoryOffhandSlot>>,
        Query<&Hovered, With<InventoryUtilitySlot>>,
        Query<(&Hovered, &InventoryEquipSlotTooltip)>,
    ),
    action_btn_query: Query<(&Hovered, &InventoryAction)>,
    cat_tab_query: Query<(&Hovered, &CategoryTabButton)>,
    toggle_tab_query: Query<&Hovered, With<InventoryToggleTabButton>>,
    tab_state: Res<InventoryTab>,
    ui_scale: Option<Res<bevy::ui::UiScale>>,
    loc: Option<Res<crate::core::Localization>>,
    mut tooltip_box: Query<(&mut Node, &mut Visibility), With<InventoryTooltipBox>>,
    mut tooltip_text: Query<&mut Text, With<InventoryTooltipText>>,
) {
    let Ok((mut box_node, mut box_vis)) = tooltip_box.single_mut() else {
        return;
    };
    let Ok(mut text) = tooltip_text.single_mut() else {
        return;
    };
    let Ok(window) = window_query.single() else {
        return;
    };

    let mut hovered_text: Option<String> = None;

    let get_label = |v: Voxel| {
        if let Some(ref l) = loc {
            l.t_block(v).to_string()
        } else {
            v.label().to_string()
        }
    };

    for (hovered, slot) in &storage_query {
        if hovered.get() {
            if let Some(voxel) = player_inv.slots.get(slot.slot_index).copied().flatten() {
                hovered_text = Some(get_label(voxel));
            }
            break;
        }
    }

    if hovered_text.is_none() {
        for (hovered, slot) in &hotbar_query {
            if hovered.get() {
                if let Some(voxel) = hotbar.slots.get(slot.index).copied().flatten() {
                    hovered_text = Some(get_label(voxel));
                }
                break;
            }
        }
    }

    if hovered_text.is_none() {
        for (hovered, slot) in &catalog_query {
            if hovered.get() {
                if let Some(voxel) = slot.voxel {
                    hovered_text = Some(get_label(voxel));
                }
                break;
            }
        }
    }

    if hovered_text.is_none() {
        for hovered in &offhand_query {
            if hovered.get() {
                hovered_text = Some(if let Some(voxel) = player_inv.offhand_slot {
                    get_label(voxel)
                } else {
                    loc.as_ref()
                        .map_or("Off-Hand", |l| l.t("inventory.slot.offhand"))
                        .to_string()
                });
                break;
            }
        }
    }

    if hovered_text.is_none() {
        for hovered in &utility_query {
            if hovered.get() {
                hovered_text = Some(if let Some(voxel) = player_inv.utility_slot {
                    get_label(voxel)
                } else {
                    loc.as_ref()
                        .map_or("Utility", |l| l.t("inventory.slot.utility"))
                        .to_string()
                });
                break;
            }
        }
    }

    if hovered_text.is_none() {
        for (hovered, slot_tip) in &equip_slot_query {
            if hovered.get() {
                let equipped = match slot_tip.loc_key {
                    "inventory.slot.necklace" => player_inv.necklace_slot,
                    "inventory.slot.ring" => player_inv.ring_slot,
                    _ => None,
                };
                hovered_text = Some(if let Some(voxel) = equipped {
                    get_label(voxel)
                } else {
                    loc.as_ref()
                        .map_or(slot_tip.fallback, |l| l.t(slot_tip.loc_key))
                        .to_string()
                });
                break;
            }
        }
    }

    if hovered_text.is_none() {
        for (hovered, cat_btn) in &cat_tab_query {
            if hovered.get() {
                hovered_text = Some(if let Some(ref l) = loc {
                    l.t(cat_btn.category.translation_key()).to_string()
                } else {
                    cat_btn.category.title().to_string()
                });
                break;
            }
        }
    }

    if hovered_text.is_none() {
        for hovered in &toggle_tab_query {
            if hovered.get() {
                let key = if *tab_state == InventoryTab::Player {
                    "inventory.tab.creative"
                } else {
                    "inventory.tab.player"
                };
                let fallback = if *tab_state == InventoryTab::Player {
                    "Creative Inventory"
                } else {
                    "Survival Inventory"
                };
                hovered_text = Some(loc.as_ref().map_or(fallback, |l| l.t(key)).to_string());
                break;
            }
        }
    }

    if hovered_text.is_none() {
        for (hovered, action) in &action_btn_query {
            if hovered.get() {
                hovered_text = Some(match action {
                    InventoryAction::Sort => loc
                        .as_ref()
                        .map_or("Sort Alphabetically (A-Z)", |l| l.t("inventory.action.sort"))
                        .to_string(),
                    InventoryAction::Lock => loc
                        .as_ref()
                        .map_or("Lock Slots", |l| l.t("inventory.action.lock"))
                        .to_string(),
                    InventoryAction::TransferUp => loc
                        .as_ref()
                        .map_or("Deposit All to Container (Unavailable)", |l| {
                            l.t("inventory.action.transfer_up")
                        })
                        .to_string(),
                    InventoryAction::TransferDown => loc
                        .as_ref()
                        .map_or("Take All from Container (Unavailable)", |l| {
                            l.t("inventory.action.transfer_down")
                        })
                        .to_string(),
                });
                break;
            }
        }
    }

    if let (Some(label), Some(cursor_pos)) = (hovered_text, window.cursor_position()) {
        let scale = ui_scale.map_or(1.0, |s| s.0);
        text.0 = label;
        box_node.left = px((cursor_pos.x / scale) + 16.0);
        box_node.top = px((cursor_pos.y / scale) - 12.0);
        *box_vis = Visibility::Visible;
    } else {
        *box_vis = Visibility::Hidden;
    }
}
