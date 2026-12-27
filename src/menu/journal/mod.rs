pub mod interactions;
pub(super) mod tooltips;
pub mod ui;
use interactions::*;
use std::collections::HashSet;
use ui::*;

use bevy::{picking::hover::Hovered, prelude::*, ui_widgets::Button};

use crate::{
    gameplay::{
        feedback::{BlockBreakEvent, BlockPlaceEvent},
        item_drops::SpawnItemDropEvent,
    },
    generation::BiomeType,
    player::{Player, PlayerEnvironmentStatus, PlayerInventory, PlayerMotion, hotbar::Hotbar},
    world::{Voxel, WorldSession},
};

use super::{MenuState, inventory::CreativeCategory, theme::palette};

#[derive(Resource, Default)]
pub struct JournalProgress {
    pub time_played_secs: f32,
    pub blocks_placed: u64,
    pub blocks_broken: u64,
    pub ores_mined: u64,
    pub timber_chopped: u64,
    pub crops_harvested: u64,
    pub items_dropped: u64,
    pub distance_traveled: f32,
    pub distance_swum: f32,
    pub jumps_performed: u64,
    pub deaths: u64,
    pub damage_taken: f32,
    pub max_altitude: Option<i32>,
    pub min_altitude: Option<i32>,
    pub(super) was_grounded: bool,
    pub(super) last_player_pos: Option<Vec3>,
    pub discovered_biomes: HashSet<BiomeType>,
    pub discovered_voxels: HashSet<Voxel>,
    pub discovered_mobs: HashSet<String>,
}

impl JournalProgress {
    pub(super) fn record_voxel(&mut self, voxel: Voxel) -> bool {
        voxel != Voxel::Air && self.discovered_voxels.insert(voxel)
    }

    pub fn record_mob(&mut self, mob_id: &str) -> bool {
        if !self.discovered_mobs.contains(mob_id) {
            self.discovered_mobs.insert(mob_id.to_string());
            true
        } else {
            false
        }
    }
}

fn harvest_or_mine_xp(voxel: Voxel) -> u32 {
    if matches!(
        voxel,
        Voxel::CropWheatStage3
            | Voxel::CropCarrotsStage3
            | Voxel::CropPotatoesStage3
            | Voxel::CropBeetrootsStage3
            | Voxel::CropOnionsStage3
            | Voxel::CropCabbagesStage3
            | Voxel::CropTomatoesStage3
            | Voxel::CropRicePaniclesStage3
            | Voxel::CropCocoaStage2
            | Voxel::CropCoconutStage3
            | Voxel::CropHangingAppleStage3
            | Voxel::CropHangingLemonStage3
            | Voxel::CropHangingOrangeStage3
            | Voxel::CropHangingPearStage3
            | Voxel::MelonBlock
            | Voxel::PumpkinBlock
    ) {
        12
    } else if (voxel.is_crop_billboard() && !voxel.is_crop_stage())
        || matches!(voxel, Voxel::WildCactus | Voxel::WildBambooStalk)
    {
        8
    } else if CreativeCategory::Ores.matches(voxel)
        || voxel.is_crystal_cluster()
        || voxel.is_crystal_solid_block()
    {
        15
    } else {
        0
    }
}

#[derive(Resource, Default)]
pub struct BiomeDiscoveryBannerState {
    pub active: Option<(BiomeType, f32)>,
    pub pending: Option<BiomeType>,
}

#[derive(Component)]
pub(super) struct BiomeDiscoveryBannerRoot;

#[derive(Component, Clone, Copy)]
pub(super) struct BiomeDiscoveryBannerDivider;

#[derive(Component)]
pub(super) struct BiomeDiscoveryBannerEyebrow;

#[derive(Component)]
pub(super) struct BiomeDiscoveryBannerTitle;

#[derive(Component)]
pub(super) struct BiomeDiscoveryBannerCount;

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JournalTab {
    #[default]
    Biomes,
    Bestiary,
    Flora,
    Agriculture,
    Blocks,
    Decorations,
    Items,
    Statistics,
}

impl JournalTab {
    pub(super) fn loc_key(self) -> &'static str {
        match self {
            Self::Biomes => "journal.tab.biomes",
            Self::Bestiary => "journal.tab.bestiary",
            Self::Flora => "journal.tab.flora",
            Self::Agriculture => "journal.tab.agriculture",
            Self::Blocks => "journal.tab.blocks",
            Self::Decorations => "journal.tab.decorations",
            Self::Items => "journal.tab.items",
            Self::Statistics => "journal.tab.statistics",
        }
    }

    pub(super) fn fallback_label(self) -> &'static str {
        match self {
            Self::Biomes => "Biomes & Regions",
            Self::Bestiary => "Bestiary & Races",
            Self::Flora => "Flora & Nature",
            Self::Agriculture => "Food & Agriculture",
            Self::Blocks => "Blocks & Minerals",
            Self::Decorations => "Decorations & Utility",
            Self::Items => "Items & Equipment",
            Self::Statistics => "Statistics",
        }
    }
}

pub(super) const BIOME_CATEGORY_ORDER: [&str; 9] = [
    "journal.biome_cat.oceans",
    "journal.biome_cat.coasts",
    "journal.biome_cat.temperate",
    "journal.biome_cat.wetlands",
    "journal.biome_cat.tropical",
    "journal.biome_cat.arid",
    "journal.biome_cat.mountains",
    "journal.biome_cat.cold",
    "journal.biome_cat.volcanic",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalHubCategory {
    Bestiary,
    Locations,
    Blocks,
    Items,
    Statistics,
}

impl JournalHubCategory {
    pub(super) fn tabs(self) -> &'static [JournalTab] {
        match self {
            Self::Bestiary => &[JournalTab::Bestiary],
            Self::Locations => &[JournalTab::Biomes],
            Self::Blocks => &[JournalTab::Blocks, JournalTab::Flora, JournalTab::Decorations],
            Self::Items => &[JournalTab::Items, JournalTab::Agriculture],
            Self::Statistics => &[JournalTab::Statistics],
        }
    }

    pub(super) fn title_key(self) -> (&'static str, &'static str) {
        match self {
            Self::Bestiary => ("journal.hub.bestiary", "BESTIARY"),
            Self::Locations => ("journal.hub.locations", "LOCATIONS"),
            Self::Blocks => ("journal.hub.blocks", "BLOCKS"),
            Self::Items => ("journal.hub.items", "ITEMS"),
            Self::Statistics => ("journal.hub.statistics", "STATISTICS"),
        }
    }
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JournalView {
    #[default]
    Hub,
    Detail(JournalHubCategory),
}

#[derive(Component)]
pub(super) struct JournalMenuRoot;

#[derive(Component)]
pub(super) struct JournalHubContainer;

#[derive(Component)]
pub(super) struct JournalDetailContainer;

#[derive(Component)]
pub(super) struct JournalDetailSubHeader;

#[derive(Component, Clone, Copy)]
pub(super) struct JournalHubCard(pub(super) JournalHubCategory);

#[derive(Component)]
pub(super) struct JournalHubCardBg;

#[derive(Component)]
pub(super) struct JournalHubCardFrame;

#[derive(Component)]
pub(super) struct JournalHubCardTitle;

#[derive(Component)]
pub(super) struct JournalBackButton;

#[derive(Component)]
pub(super) struct JournalDetailTitle;

#[derive(Component)]
pub(super) struct JournalStatsSidebarBtn;

#[derive(Component)]
pub(super) struct JournalAlmanacBg;

#[derive(Component, Clone, Copy)]
pub(super) struct JournalSubTabRow(pub(super) JournalHubCategory);

#[derive(Component)]
pub(super) struct JournalSubTabLabel;

#[derive(Component)]
pub(super) struct JournalSubTabUnderline;

#[derive(Component, Clone, Copy)]
pub(super) struct JournalNavButton(pub(super) JournalTab);

#[derive(Component, Clone, Copy)]
pub(super) struct JournalSection(pub(super) JournalTab);

#[derive(Component)]
pub(super) struct JournalSeasonText;

#[derive(Component)]
pub(super) struct JournalDayText;

#[derive(Component)]
pub(super) struct JournalTimeText;

#[derive(Component)]
pub(super) struct JournalTimeIcon;

#[derive(Component)]
pub(super) struct JournalWeatherText;

#[derive(Component)]
pub(super) struct JournalWeatherIcon;

#[derive(Component)]
pub(super) struct JournalScrollArea;

#[derive(Component)]
pub(super) struct JournalScrollbarTrack;

#[derive(Component)]
pub(super) struct JournalScrollbarThumb;

#[derive(Component, Clone, Debug)]
pub(super) struct JournalCardTooltip {
    pub(super) text: String,
    pub(super) base_border: Color,
}

#[derive(Component)]
pub(super) struct JournalTooltipBox;

#[derive(Component)]
pub(super) struct JournalTooltipText;

#[derive(Resource, Default)]
pub struct JournalSearchQuery {
    pub query: String,
    pub is_focused: bool,
}

#[derive(Component)]
pub(super) struct JournalSearchBox(pub(super) JournalTab);

#[derive(Component)]
pub(super) struct JournalSearchText(pub(super) JournalTab);

#[derive(Component)]
pub(super) struct JournalCategoryContainer(pub(super) JournalTab);

#[derive(Component)]
pub(super) struct JournalSearchableCard {
    pub(super) tab: JournalTab,
    pub(super) norm_name: String,
    pub(super) cat_entity: Entity,
}

pub(super) fn normalize_journal_search(s: &str) -> String {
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

pub(super) fn spawn_journal_search_bar(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    tab: JournalTab,
    placeholder: &str,
    make_font: &impl Fn(f32) -> TextFont,
) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            JournalSearchBox(tab),
            Node {
                width: px(320.0),
                height: px(34.0),
                padding: UiRect::axes(px(12.0), px(0.0)),
                border: UiRect::all(px(1.5)),
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(8.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.06, 0.09, 0.85)),
            BorderColor::all(palette::PANEL_BORDER_SUBTLE),
        ))
        .with_children(|box_node| {
            crate::menu::theme::spawn_ui_icon(
                box_node,
                asset_server,
                crate::menu::theme::UiIcon::Search,
                14.0,
                palette::TEXT_MUTED,
            );
            box_node.spawn((
                JournalSearchText(tab),
                Text::new(placeholder.to_string()),
                make_font(12.5),
                TextColor(Color::srgba(0.60, 0.64, 0.72, 0.60)),
            ));
        });
}

#[derive(Resource, Default)]
pub(super) struct JournalScrollDrag {
    pub(super) dragging: bool,
}

pub struct JournalMenuPlugin;

impl Plugin for JournalMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<JournalTab>()
            .init_resource::<JournalView>()
            .init_resource::<JournalProgress>()
            .init_resource::<JournalScrollDrag>()
            .init_resource::<JournalSearchQuery>()
            .init_resource::<BiomeDiscoveryBannerState>()
            .add_observer(on_journal_block_break)
            .add_observer(on_journal_block_place)
            .add_observer(on_journal_item_drop)
            .add_systems(OnEnter(MenuState::Journal), spawn_journal_menu)
            .add_systems(OnExit(MenuState::Journal), despawn_journal_menu)
            .add_systems(
                Update,
                (track_journal_progress, update_biome_discovery_banner),
            )
            .add_systems(
                Update,
                (
                    handle_journal_hub_interactions,
                    handle_journal_nav_clicks,
                    update_journal_tab_view,
                    handle_journal_search_input,
                    apply_journal_search_filter,
                    handle_journal_scroll_and_scrollbar,
                    update_journal_tooltip,
                    update_journal_almanac,
                )
                    .run_if(in_state(MenuState::Journal)),
            );
    }
}

pub(super) fn on_journal_block_break(
    trigger: On<BlockBreakEvent>,
    mut commands: Commands,
    mut progress: ResMut<JournalProgress>,
) {
    let voxel = trigger.event().voxel;
    if voxel == Voxel::Air {
        return;
    }
    progress.blocks_broken += 1;
    let newly_discovered = progress.record_voxel(voxel);
    if CreativeCategory::Ores.matches(voxel) {
        progress.ores_mined += 1;
    }
    if CreativeCategory::Trees.matches(voxel) {
        progress.timber_chopped += 1;
    }
    if CreativeCategory::Vegetation.matches(voxel) {
        progress.crops_harvested += 1;
    }
    let xp = harvest_or_mine_xp(voxel) + if newly_discovered { 5 } else { 0 };
    if xp > 0 {
        commands.trigger(crate::player::GrantXpEvent { amount: xp });
    }
}

pub(super) fn on_journal_block_place(
    trigger: On<BlockPlaceEvent>,
    mut commands: Commands,
    mut progress: ResMut<JournalProgress>,
) {
    let voxel = trigger.event().voxel;
    if voxel == Voxel::Air {
        return;
    }
    progress.blocks_placed += 1;
    if progress.record_voxel(voxel) {
        commands.trigger(crate::player::GrantXpEvent { amount: 5 });
    }
}

pub(super) fn on_journal_item_drop(
    trigger: On<SpawnItemDropEvent>,
    mut progress: ResMut<JournalProgress>,
) {
    let voxel = trigger.event().voxel;
    if voxel == Voxel::Air || voxel.is_fluid() {
        return;
    }
    progress.items_dropped += 1;
    progress.record_voxel(voxel);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn track_journal_progress(
    mut commands: Commands,
    time: Res<Time>,
    world_session: Option<Res<WorldSession>>,
    generator: Option<Res<crate::generation::TerrainGenerator>>,
    menu_state: Option<Res<State<MenuState>>>,
    player_q: Query<(&Transform, &PlayerMotion), With<Player>>,
    env_status: Option<Res<PlayerEnvironmentStatus>>,
    hotbar: Option<Res<Hotbar>>,
    inventory: Option<Res<PlayerInventory>>,
    mut progress: ResMut<JournalProgress>,
    mut banner: ResMut<BiomeDiscoveryBannerState>,
) {
    if !world_session.as_ref().is_some_and(|s| s.is_active) {
        progress.last_player_pos = None;
        banner.active = None;
        banner.pending = None;
        return;
    }
    if menu_state
        .as_ref()
        .is_some_and(|s| *s.get() != MenuState::None)
    {
        return;
    }

    progress.time_played_secs += time.delta_secs();

    let in_water = env_status.as_ref().is_some_and(|e| e.submersion > 0.25);

    if let Ok((tf, motion)) = player_q.single() {
        let pos = tf.translation;
        let y_int = pos.y.round() as i32;
        progress.max_altitude = Some(progress.max_altitude.map_or(y_int, |m| m.max(y_int)));
        progress.min_altitude = Some(progress.min_altitude.map_or(y_int, |m| m.min(y_int)));

        if progress.was_grounded && !motion.grounded && !motion.flying && motion.velocity.y > 2.0 {
            progress.jumps_performed += 1;
        }
        progress.was_grounded = motion.grounded;

        if let Some(prev) = progress.last_player_pos {
            let delta = Vec2::new(pos.x - prev.x, pos.z - prev.z).length();
            if delta > 0.001 && delta < 10.0 {
                if in_water {
                    progress.distance_swum += delta;
                } else {
                    progress.distance_traveled += delta;
                }
            }
        }
        progress.last_player_pos = Some(pos);
    }

    if !generator.as_deref().is_some_and(|g| g.block_lab_mode)
        && let Some(env) = env_status
        && progress.discovered_biomes.insert(env.current_biome)
    {
        if banner.active.is_some() {
            banner.pending = Some(env.current_biome);
        } else {
            banner.active = Some((env.current_biome, 0.0));
        }
        commands.trigger(crate::player::GrantXpEvent { amount: 35 });
    }

    let mut newly_discovered_count = 0u32;
    if let Some(hb) = hotbar
        && (hb.is_changed() || progress.discovered_voxels.is_empty())
    {
        for voxel in hb.slots.into_iter().flatten() {
            if progress.record_voxel(voxel) {
                newly_discovered_count += 1;
            }
        }
    }

    if let Some(inv) = inventory
        && inv.is_changed()
    {
        for voxel in inv.slots.into_iter().flatten() {
            if progress.record_voxel(voxel) {
                newly_discovered_count += 1;
            }
        }
        if let Some(v) = inv.offhand_slot
            && progress.record_voxel(v)
        {
            newly_discovered_count += 1;
        }
        if let Some(v) = inv.utility_slot
            && progress.record_voxel(v)
        {
            newly_discovered_count += 1;
        }
    }

    if newly_discovered_count > 0 && progress.time_played_secs > 1.0 {
        commands.trigger(crate::player::GrantXpEvent {
            amount: newly_discovered_count * 5,
        });
    }
}

pub(super) fn format_duration(secs: f32) -> String {
    let total = secs as u64;
    let hours = total / 3600;
    let mins = (total % 3600) / 60;
    let rem_secs = total % 60;
    if hours > 0 {
        format!("{hours:02}h {mins:02}m")
    } else if mins > 0 {
        format!("{mins}m {rem_secs:02}s")
    } else {
        format!("{rem_secs}s")
    }
}

pub(super) fn voxel_matches_journal_tab(tab: JournalTab, voxel: Voxel) -> bool {
    voxel_journal_subcategory(tab, voxel).is_some()
}

pub(super) fn classify_journal_voxel(voxel: Voxel) -> Option<(JournalTab, &'static str)> {
    let id = voxel.id();
    let tex = voxel.texture_name().unwrap_or("");

    // 1. Food & Agriculture (seeds, drinks, foods/ingredients, wild crops)
    if id.ends_with("_seeds") {
        return Some((JournalTab::Agriculture, "journal.agri_cat.seeds"));
    }
    if id.starts_with("drink_") {
        return Some((JournalTab::Agriculture, "journal.agri_cat.drinks"));
    }
    if id.starts_with("food_")
        || matches!(
            voxel,
            Voxel::DropWheat
                | Voxel::CraftRice
                | Voxel::FoodCarrot
                | Voxel::FoodPotato
                | Voxel::FoodBeetroot
                | Voxel::FoodOnion
                | Voxel::FoodCabbage
                | Voxel::FoodTomato
                | Voxel::FoodMelonSlice
                | Voxel::FoodPumpkinSlice
                | Voxel::CraftSugar
                | Voxel::CraftCocoaBeans
                | Voxel::DropCoconut
        )
    {
        return Some((JournalTab::Agriculture, "journal.agri_cat.foods"));
    }
    if id.starts_with("wild_")
        || matches!(
            voxel,
            Voxel::MelonBlock | Voxel::PumpkinBlock | Voxel::DropSugarCane | Voxel::DropRicePanicle
        )
    {
        return Some((JournalTab::Agriculture, "journal.agri_cat.crops"));
    }

    // 2. Items & Equipment (pure items: tools, buckets, jewelry, gear, craft materials, world drops)
    if id.starts_with("tool_") {
        return Some((JournalTab::Items, "journal.items_cat.tools"));
    }
    if voxel.is_ring() {
        return Some((JournalTab::Items, "journal.items_cat.jewelry"));
    }
    if id.starts_with("equip_") {
        return Some((JournalTab::Items, "journal.items_cat.accessories"));
    }
    if id.starts_with("craft_") || matches!(voxel, Voxel::CraftPlantString | Voxel::CraftBoneMeal) {
        return Some((JournalTab::Items, "journal.items_cat.crafting"));
    }
    if id.starts_with("drop_") || matches!(voxel, Voxel::DropPlantFiber | Voxel::DropStick) {
        return Some((JournalTab::Items, "journal.items_cat.drops"));
    }

    // 3. Decorations & Utility (lighting, fire, containers, crafted building blocks)
    if tex.starts_with("emit_")
        || matches!(
            voxel,
            Voxel::Campfire
                | Voxel::CampfireUnlit
                | Voxel::Candle
                | Voxel::CandleLit
                | Voxel::CandleHolder
                | Voxel::CandleHolderLit
                | Voxel::ElementFire
                | Voxel::ElementBlueFire
                | Voxel::ElementGreenFire
                | Voxel::ElementPurpleFire
        )
    {
        return Some((JournalTab::Decorations, "journal.deco_cat.lighting"));
    }
    if tex.starts_with("util_") {
        return Some((JournalTab::Decorations, "journal.deco_cat.storage"));
    }
    if tex.starts_with("deco_") && !id.starts_with("path_") {
        return Some((JournalTab::Decorations, "journal.deco_cat.building"));
    }

    // 4. Blocks & Minerals (ice & liquids, ores/gems/crystals, timber, soils, rocks)
    if tex.starts_with("frost_") || tex.starts_with("liquid_") {
        return Some((JournalTab::Blocks, "journal.blocks_cat.liquids"));
    }
    if id.starts_with("ore_") || id.starts_with("gem_") || id.starts_with("crystal_") {
        return Some((JournalTab::Blocks, "journal.blocks_cat.ores"));
    }
    if tex.starts_with("tree_") || id == "stick_pile" {
        return Some((JournalTab::Blocks, "journal.blocks_cat.timber"));
    }
    if (tex.starts_with("soil_") && !id.ends_with("_burrow")) || id.starts_with("path_") {
        return Some((JournalTab::Blocks, "journal.blocks_cat.soils"));
    }
    if tex.starts_with("rock_")
        || tex.starts_with("cave_")
        || id.starts_with("pebble_")
        || id.starts_with("dripstone_")
        || id.starts_with("speleothem_")
        || id.starts_with("spike_")
        || id.starts_with("fossil_")
    {
        return Some((JournalTab::Blocks, "journal.blocks_cat.rocks"));
    }

    // 5. Flora & Nature (organics, mushrooms, aquatic flora, wild vegetation & flowers)
    if tex.starts_with("bio_")
        || tex.starts_with("organic_")
        || tex.starts_with("nest_")
        || id.ends_with("_burrow")
    {
        return Some((JournalTab::Flora, "journal.flora_cat.organics"));
    }
    if tex.starts_with("fungi_") || id.contains("fungi") || id.contains("mushroom") {
        return Some((JournalTab::Flora, "journal.flora_cat.mushrooms"));
    }
    if tex.starts_with("aqua_")
        || id.contains("coral")
        || id.contains("kelp")
        || id.contains("seagrass")
        || id.contains("algae")
    {
        return Some((JournalTab::Flora, "journal.flora_cat.aquatic"));
    }
    if tex.starts_with("vege_") || tex.starts_with("flower_") || id.starts_with("moss_") {
        return Some((JournalTab::Flora, "journal.flora_cat.plants"));
    }

    None
}

pub(super) fn voxel_journal_subcategory(tab: JournalTab, voxel: Voxel) -> Option<&'static str> {
    classify_journal_voxel(voxel).and_then(|(t, sub)| (t == tab).then_some(sub))
}

pub(super) fn journal_subcategories_for(
    tab: JournalTab,
) -> &'static [(&'static str, &'static str)] {
    match tab {
        JournalTab::Flora => &[
            ("journal.flora_cat.plants", "Wild Flora & Flowers"),
            ("journal.flora_cat.mushrooms", "Fungi & Mushrooms"),
            ("journal.flora_cat.aquatic", "Aquatic Flora & Corals"),
            ("journal.flora_cat.organics", "Organics & Nests"),
        ],
        JournalTab::Agriculture => &[
            ("journal.agri_cat.crops", "Crops & Wild Plants"),
            ("journal.agri_cat.seeds", "Seeds"),
            ("journal.agri_cat.foods", "Food & Ingredients"),
            ("journal.agri_cat.drinks", "Drinks"),
        ],
        JournalTab::Blocks => &[
            ("journal.blocks_cat.rocks", "Rocks & Stone"),
            ("journal.blocks_cat.soils", "Soils & Sands"),
            ("journal.blocks_cat.ores", "Ores, Gems & Crystals"),
            ("journal.blocks_cat.timber", "Logs & Timber"),
            ("journal.blocks_cat.liquids", "Ice & Liquids"),
        ],
        JournalTab::Decorations => &[
            ("journal.deco_cat.lighting", "Lighting & Fire"),
            ("journal.deco_cat.storage", "Storage & Utility"),
            ("journal.deco_cat.building", "Building & Decorations"),
        ],
        JournalTab::Items => &[
            ("journal.items_cat.tools", "Tools & Buckets"),
            ("journal.items_cat.jewelry", "Rings & Necklaces"),
            ("journal.items_cat.accessories", "Accessories & Gear"),
            ("journal.items_cat.crafting", "Crafting Materials"),
            ("journal.items_cat.drops", "World & Creature Drops"),
        ],
        _ => &[],
    }
}

pub(super) fn format_distance(meters: f32) -> String {
    if meters >= 1000.0 {
        format!("{:.2} km", meters / 1000.0)
    } else {
        format!("{} m", meters.round() as u64)
    }
}

pub(super) fn season_loc_key(day_num: u32) -> &'static str {
    match (day_num.saturating_sub(1) / 30) % 4 {
        0 => "journal.season.spring",
        1 => "journal.season.summer",
        2 => "journal.season.autumn",
        _ => "journal.season.winter",
    }
}

pub(super) fn weather_loc_key(weather_debug: &str) -> &'static str {
    match weather_debug {
        "Rain" => "journal.weather.rain",
        "HeavyRain" => "journal.weather.heavy_rain",
        "Thunderstorm" => "journal.weather.thunderstorm",
        "Snow" => "journal.weather.snow",
        "Blizzard" => "journal.weather.blizzard",
        "DustStorm" => "journal.weather.dust_storm",
        _ => "journal.weather.clear",
    }
}

pub(super) fn despawn_journal_menu(
    mut commands: Commands,
    query: Query<Entity, With<JournalMenuRoot>>,
    mut search: ResMut<JournalSearchQuery>,
    mut journal_view: ResMut<JournalView>,
) {
    search.query.clear();
    search.is_focused = false;
    *journal_view = JournalView::Hub;
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journal_systems_have_no_ecs_query_conflicts() {
        let mut app = App::new();
        app.init_resource::<JournalTab>()
            .init_resource::<JournalView>()
            .init_resource::<JournalScrollDrag>()
            .init_resource::<JournalSearchQuery>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<bevy::input::mouse::AccumulatedMouseScroll>()
            .add_message::<bevy::input::keyboard::KeyboardInput>()
            .add_systems(
                Update,
                (
                    handle_journal_hub_interactions,
                    handle_journal_nav_clicks,
                    update_journal_tab_view,
                    handle_journal_search_input,
                    apply_journal_search_filter,
                    handle_journal_scroll_and_scrollbar,
                    update_journal_tooltip,
                ),
            );
        app.update();
    }

    #[test]
    fn journal_tooltip_formatters_cover_all_tabs() {
        // Voxels: blocks show Best Tool, foods show nutrition/consume time, weapons show stats
        let granite = tooltips::format_journal_voxel_tooltip(Voxel::Granite, true, None);
        assert!(granite.contains("Best Tool: Pickaxe"), "got: {granite}");

        let oak_log = tooltips::format_journal_voxel_tooltip(Voxel::OakLog, true, None);
        assert!(oak_log.contains("Best Tool: Axe"), "got: {oak_log}");

        let oak_leaves = tooltips::format_journal_voxel_tooltip(Voxel::OakLeaves, true, None);
        assert!(
            oak_leaves.contains("Best Tool: Shears"),
            "got: {oak_leaves}"
        );

        let coco = tooltips::format_journal_voxel_tooltip(Voxel::FoodCoconutOpen, true, None);
        assert!(coco.contains("Hunger"), "got: {coco}");
        assert!(coco.contains("Consume Time:"), "got: {coco}");

        let sword = tooltips::format_journal_voxel_tooltip(Voxel::ToolSilverSword, false, None);
        assert!(sword.contains("Damage:"), "got: {sword}");
        assert!(sword.contains("Durability:"), "got: {sword}");
        assert!(sword.contains("Not yet discovered"), "got: {sword}");

        // Biomes, Native Peoples, Wildlife/Hostile
        let biome = tooltips::format_journal_biome_tooltip(BiomeType::VerdantWoods, true, None);
        assert!(
            biome.contains("Surface:") && biome.contains("Stone:"),
            "got: {biome}"
        );

        let npc = tooltips::format_journal_subrace_tooltip(
            crate::player::CharacterSubrace::Nordling,
            true,
            None,
        );
        assert!(
            npc.contains("Health:") && npc.contains("Stamina:"),
            "got: {npc}"
        );

        let wolf = tooltips::format_journal_mob_tooltip(
            crate::entities::MobKind::Animal(crate::entities::AnimalKind::Wolf),
            true,
            None,
        );
        assert!(
            wolf.contains("Health:") && wolf.contains("Attack:"),
            "got: {wolf}"
        );
    }
}
