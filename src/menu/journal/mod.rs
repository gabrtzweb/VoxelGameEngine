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

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JournalStatsScope {
    #[default]
    ThisWorld,
    CharacterTotal,
}

#[derive(Component, Clone, Copy)]
pub(super) struct JournalStatsScopeBtn(pub(super) JournalStatsScope);

#[derive(Component)]
pub(super) struct JournalStatValue {
    pub(super) world_val: String,
    pub(super) character_val: String,
}

#[derive(Resource, Default, Clone)]
pub struct JournalProgress {
    pub active_character_id: Option<u64>,
    pub world_stats: crate::player::CharacterLifetimeStats,
    pub character_stats: crate::player::CharacterLifetimeStats,
    pub last_world_day: u32,
    pub dirty_save: bool,
    pub(super) was_grounded: bool,
    pub(super) last_player_pos: Option<Vec3>,
    pub discovered_biomes: HashSet<BiomeType>,
    pub discovered_voxels: HashSet<Voxel>,
    pub discovered_mobs: HashSet<String>,
}

impl JournalProgress {
    pub(super) fn record_voxel(&mut self, voxel: Voxel) -> bool {
        if voxel != Voxel::Air && self.discovered_voxels.insert(voxel) {
            self.dirty_save = true;
            true
        } else {
            false
        }
    }

    pub fn record_mob(&mut self, mob_id: &str) -> bool {
        if !self.discovered_mobs.contains(mob_id) {
            self.discovered_mobs.insert(mob_id.to_string());
            self.dirty_save = true;
            true
        } else {
            false
        }
    }

    pub fn record_block_placed(&mut self) {
        self.world_stats.blocks_placed += 1;
        self.character_stats.blocks_placed += 1;
    }

    pub fn record_block_broken(&mut self) {
        self.world_stats.blocks_broken += 1;
        self.character_stats.blocks_broken += 1;
    }

    pub fn record_ore_mined(&mut self) {
        self.world_stats.ores_mined += 1;
        self.character_stats.ores_mined += 1;
    }

    pub fn record_timber_chopped(&mut self) {
        self.world_stats.timber_chopped += 1;
        self.character_stats.timber_chopped += 1;
    }

    pub fn record_crop_harvested(&mut self) {
        self.world_stats.crops_harvested += 1;
        self.character_stats.crops_harvested += 1;
    }

    pub fn record_item_dropped(&mut self) {
        self.world_stats.items_dropped += 1;
        self.character_stats.items_dropped += 1;
    }

    pub fn record_jump(&mut self) {
        self.world_stats.jumps_performed += 1;
        self.character_stats.jumps_performed += 1;
    }

    pub fn record_death(&mut self) {
        self.world_stats.deaths += 1;
        self.character_stats.deaths += 1;
        self.dirty_save = true;
    }

    pub fn record_damage_taken(&mut self, amount: f32) {
        self.world_stats.damage_taken += amount;
        self.character_stats.damage_taken += amount;
    }

    pub fn add_time(&mut self, secs: f32) {
        self.world_stats.time_played_secs += secs;
        self.character_stats.time_played_secs += secs;
    }

    pub fn add_distance(&mut self, delta: f32, in_water: bool) {
        if in_water {
            self.world_stats.distance_swum += delta;
            self.character_stats.distance_swum += delta;
        } else {
            self.world_stats.distance_traveled += delta;
            self.character_stats.distance_traveled += delta;
        }
    }

    pub fn update_altitude(&mut self, y_int: i32) {
        self.world_stats.max_altitude = Some(
            self.world_stats
                .max_altitude
                .map_or(y_int, |m| m.max(y_int)),
        );
        self.world_stats.min_altitude = Some(
            self.world_stats
                .min_altitude
                .map_or(y_int, |m| m.min(y_int)),
        );
        self.character_stats.max_altitude = Some(
            self.character_stats
                .max_altitude
                .map_or(y_int, |m| m.max(y_int)),
        );
        self.character_stats.min_altitude = Some(
            self.character_stats
                .min_altitude
                .map_or(y_int, |m| m.min(y_int)),
        );
    }

    pub fn sync_world_day(&mut self, day_count: u32) {
        self.world_stats.days_survived = day_count as u64;
        if day_count > self.last_world_day {
            let delta = (day_count - self.last_world_day) as u64;
            self.character_stats.days_survived =
                self.character_stats.days_survived.saturating_add(delta);
            self.last_world_day = day_count;
            self.dirty_save = true;
        }
    }

    pub fn reset_world_session(&mut self) {
        self.world_stats = crate::player::CharacterLifetimeStats::default();
        self.last_world_day = 0;
        self.was_grounded = false;
        self.last_player_pos = None;
    }

    pub fn load_for_character(
        &mut self,
        char_id: u64,
        data: &crate::player::CharacterProgressionData,
    ) {
        self.active_character_id = Some(char_id);
        self.reset_world_session();
        self.character_stats = data.stats.clone();
        self.discovered_biomes.clear();
        for key in &data.discovered_biomes {
            if let Some(&biome) = BiomeType::ALL
                .iter()
                .find(|b| b.translation_key() == key.as_str())
            {
                self.discovered_biomes.insert(biome);
            }
        }
        self.discovered_voxels.clear();
        for id in &data.discovered_voxels {
            if let Some(v) = Voxel::from_id(id)
                && v != Voxel::Air
            {
                self.discovered_voxels.insert(v);
            }
        }
        self.discovered_mobs = data.discovered_mobs.iter().cloned().collect();
        self.dirty_save = false;
    }

    pub fn write_to_saved(&self, data: &mut crate::player::CharacterProgressionData) {
        data.stats = self.character_stats.clone();
        let mut biomes: Vec<String> = self
            .discovered_biomes
            .iter()
            .map(|b| b.translation_key().to_string())
            .collect();
        biomes.sort();
        data.discovered_biomes = biomes;

        let mut voxels: Vec<String> = self
            .discovered_voxels
            .iter()
            .map(|v| v.id().to_string())
            .collect();
        voxels.sort();
        data.discovered_voxels = voxels;

        let mut mobs: Vec<String> = self.discovered_mobs.iter().cloned().collect();
        mobs.sort();
        data.discovered_mobs = mobs;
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
    BestiaryAll,
    BestiaryWildlife,
    BestiaryPeoples,
    BestiaryCreatures,
    LocationsAll,
    LocationsBiomes,
    LocationsRegions,
    LocationsStructures,
    BlocksAll,
    BlocksRocks,
    BlocksSoils,
    BlocksNature,
    BlocksFlora,
    BlocksDecorations,
    ItemsAll,
    ItemsEquipment,
    ItemsTools,
    ItemsFood,
    ItemsAgriculture,
    ItemsMisc,
    Statistics,
}

impl JournalTab {
    pub(super) fn hub_category(self) -> JournalHubCategory {
        match self {
            Self::BestiaryAll
            | Self::BestiaryWildlife
            | Self::BestiaryPeoples
            | Self::BestiaryCreatures => JournalHubCategory::Bestiary,
            Self::LocationsAll
            | Self::LocationsBiomes
            | Self::LocationsRegions
            | Self::LocationsStructures => JournalHubCategory::Locations,
            Self::BlocksAll
            | Self::BlocksRocks
            | Self::BlocksSoils
            | Self::BlocksNature
            | Self::BlocksFlora
            | Self::BlocksDecorations => JournalHubCategory::Blocks,
            Self::ItemsAll
            | Self::ItemsEquipment
            | Self::ItemsTools
            | Self::ItemsFood
            | Self::ItemsAgriculture
            | Self::ItemsMisc => JournalHubCategory::Items,
            Self::Statistics => JournalHubCategory::Statistics,
        }
    }

    pub(super) fn is_all(self) -> bool {
        matches!(
            self,
            Self::BestiaryAll | Self::LocationsAll | Self::BlocksAll | Self::ItemsAll
        )
    }

    pub(super) fn matches_group(self, group_tab: JournalTab) -> bool {
        self == group_tab || (self.is_all() && self.hub_category() == group_tab.hub_category())
    }

    pub(super) fn loc_key(self) -> &'static str {
        match self {
            Self::BestiaryAll | Self::LocationsAll | Self::BlocksAll | Self::ItemsAll => {
                "journal.subtab.all"
            }
            Self::BestiaryWildlife => "journal.subtab.wildlife",
            Self::BestiaryPeoples => "journal.subtab.peoples",
            Self::BestiaryCreatures => "journal.subtab.creatures",
            Self::LocationsBiomes => "journal.subtab.biomes",
            Self::LocationsRegions => "journal.subtab.regions",
            Self::LocationsStructures => "journal.subtab.structures",
            Self::BlocksRocks => "journal.subtab.rocks",
            Self::BlocksSoils => "journal.subtab.soils",
            Self::BlocksNature => "journal.subtab.nature",
            Self::BlocksFlora => "journal.subtab.flora",
            Self::BlocksDecorations => "journal.subtab.decorations",
            Self::ItemsEquipment => "journal.subtab.equipment",
            Self::ItemsTools => "journal.subtab.tools",
            Self::ItemsFood => "journal.subtab.food",
            Self::ItemsAgriculture => "journal.subtab.agriculture",
            Self::ItemsMisc => "journal.subtab.misc",
            Self::Statistics => "journal.tab.statistics",
        }
    }

    pub(super) fn fallback_label(self) -> &'static str {
        match self {
            Self::BestiaryAll | Self::LocationsAll | Self::BlocksAll | Self::ItemsAll => "All",
            Self::BestiaryWildlife => "Wildlife",
            Self::BestiaryPeoples => "Peoples",
            Self::BestiaryCreatures => "Creatures",
            Self::LocationsBiomes => "Biomes",
            Self::LocationsRegions => "Regions",
            Self::LocationsStructures => "Structures",
            Self::BlocksRocks => "Rocks",
            Self::BlocksSoils => "Soils",
            Self::BlocksNature => "Nature",
            Self::BlocksFlora => "Flora",
            Self::BlocksDecorations => "Decorations & Utility",
            Self::ItemsEquipment => "Equipment",
            Self::ItemsTools => "Tools & Weapons",
            Self::ItemsFood => "Food & Drinks",
            Self::ItemsAgriculture => "Agriculture",
            Self::ItemsMisc => "Misc & Materials",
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
            Self::Bestiary => &[
                JournalTab::BestiaryAll,
                JournalTab::BestiaryWildlife,
                JournalTab::BestiaryPeoples,
                JournalTab::BestiaryCreatures,
            ],
            Self::Locations => &[
                JournalTab::LocationsAll,
                JournalTab::LocationsBiomes,
                JournalTab::LocationsRegions,
                JournalTab::LocationsStructures,
            ],
            Self::Blocks => &[
                JournalTab::BlocksAll,
                JournalTab::BlocksRocks,
                JournalTab::BlocksSoils,
                JournalTab::BlocksNature,
                JournalTab::BlocksFlora,
                JournalTab::BlocksDecorations,
            ],
            Self::Items => &[
                JournalTab::ItemsAll,
                JournalTab::ItemsEquipment,
                JournalTab::ItemsTools,
                JournalTab::ItemsFood,
                JournalTab::ItemsAgriculture,
                JournalTab::ItemsMisc,
            ],
            Self::Statistics => &[JournalTab::Statistics],
        }
    }

    pub(super) fn leaf_tabs(self) -> &'static [JournalTab] {
        match self {
            Self::Bestiary => &[
                JournalTab::BestiaryWildlife,
                JournalTab::BestiaryPeoples,
                JournalTab::BestiaryCreatures,
            ],
            Self::Locations => &[
                JournalTab::LocationsBiomes,
                JournalTab::LocationsRegions,
                JournalTab::LocationsStructures,
            ],
            Self::Blocks => &[
                JournalTab::BlocksRocks,
                JournalTab::BlocksSoils,
                JournalTab::BlocksNature,
                JournalTab::BlocksFlora,
                JournalTab::BlocksDecorations,
            ],
            Self::Items => &[
                JournalTab::ItemsEquipment,
                JournalTab::ItemsTools,
                JournalTab::ItemsFood,
                JournalTab::ItemsAgriculture,
                JournalTab::ItemsMisc,
            ],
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
pub(super) struct JournalSection(pub(super) JournalHubCategory);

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
    pub cursor: usize,
}

#[derive(Component)]
pub(super) struct JournalSearchBox(pub(super) JournalHubCategory);

#[derive(Component)]
pub(super) struct JournalSearchText(pub(super) JournalHubCategory);

#[derive(Component, Clone, Copy)]
pub(super) struct JournalCategoryContainer {
    pub(super) hub: JournalHubCategory,
    pub(super) subtab: JournalTab,
}

#[derive(Component)]
pub(super) struct JournalSearchableCard {
    pub(super) hub: JournalHubCategory,
    pub(super) subtab: JournalTab,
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
    hub: JournalHubCategory,
    placeholder: &str,
    make_font: &impl Fn(f32) -> TextFont,
) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            JournalSearchBox(hub),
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
                JournalSearchText(hub),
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
            .init_resource::<JournalStatsScope>()
            .init_resource::<JournalProgress>()
            .init_resource::<JournalScrollDrag>()
            .init_resource::<JournalSearchQuery>()
            .init_resource::<BiomeDiscoveryBannerState>()
            .add_observer(on_journal_block_break)
            .add_observer(on_journal_block_place)
            .add_observer(on_journal_item_drop)
            .add_systems(OnEnter(MenuState::Journal), spawn_journal_menu)
            .add_systems(OnExit(MenuState::Journal), despawn_journal_menu)
            .add_systems(Update, sync_character_progression_with_roster)
            .add_systems(
                Update,
                (track_journal_progress, update_biome_discovery_banner)
                    .chain()
                    .run_if(|s: Option<Res<WorldSession>>| s.is_some_and(|s| s.is_active)),
            )
            .add_systems(
                Update,
                (
                    handle_journal_hub_interactions,
                    handle_journal_nav_clicks,
                    handle_journal_stats_scope_toggle,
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

pub(super) fn sync_character_progression_with_roster(
    time: Res<Time>,
    world_session: Option<Res<WorldSession>>,
    roster: Option<ResMut<crate::player::CharacterRoster>>,
    xp: Option<ResMut<crate::player::PlayerExperience>>,
    mut progress: ResMut<JournalProgress>,
    mut banner: ResMut<BiomeDiscoveryBannerState>,
    mut save_timer: Local<f32>,
) {
    let (Some(mut roster), Some(mut xp)) = (roster, xp) else {
        return;
    };

    match roster.active() {
        Some(active) if progress.active_character_id != Some(active.id) => {
            xp.load_from_saved(&active.progression);
            progress.load_for_character(active.id, &active.progression);
            banner.active = None;
            banner.pending = None;
            *save_timer = 0.0;
            return;
        }
        None if progress.active_character_id.is_some() => {
            *xp = crate::player::PlayerExperience::default();
            *progress = JournalProgress::default();
            banner.active = None;
            banner.pending = None;
            *save_timer = 0.0;
            return;
        }
        _ => {}
    }

    if !world_session.as_ref().is_some_and(|s| s.is_active) {
        return;
    }

    *save_timer += time.delta_secs();
    let should_save = xp.is_changed() || progress.dirty_save || *save_timer >= 5.0;
    if should_save && let Some(active) = roster.active_mut() {
        xp.write_to_saved(&mut active.progression);
        progress.write_to_saved(&mut active.progression);
        progress.dirty_save = false;
        *save_timer = 0.0;
        roster.save_to_disk();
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
    progress.record_block_broken();
    let newly_discovered = progress.record_voxel(voxel);
    if CreativeCategory::Ores.matches(voxel) {
        progress.record_ore_mined();
    }
    if CreativeCategory::Trees.matches(voxel) {
        progress.record_timber_chopped();
    }
    if CreativeCategory::Vegetation.matches(voxel) {
        progress.record_crop_harvested();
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
    progress.record_block_placed();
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
    progress.record_item_dropped();
    progress.record_voxel(voxel);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn track_journal_progress(
    mut commands: Commands,
    time: Res<Time>,
    world_session: Option<Res<WorldSession>>,
    generator: Option<Res<crate::generation::TerrainGenerator>>,
    env_state: Option<Res<crate::environment::EnvironmentState>>,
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

    progress.add_time(time.delta_secs());
    if let Some(env) = env_state {
        progress.sync_world_day(env.day_count);
    }

    let in_water = env_status.as_ref().is_some_and(|e| e.submersion > 0.25);

    if let Ok((tf, motion)) = player_q.single() {
        let pos = tf.translation;
        let y_int = pos.y.round() as i32;
        progress.update_altitude(y_int);

        if progress.was_grounded && !motion.grounded && !motion.flying && motion.velocity.y > 2.0 {
            progress.record_jump();
        }
        progress.was_grounded = motion.grounded;

        if let Some(prev) = progress.last_player_pos {
            let delta = Vec2::new(pos.x - prev.x, pos.z - prev.z).length();
            if delta > 0.001 && delta < 10.0 {
                progress.add_distance(delta, in_water);
            }
        }
        progress.last_player_pos = Some(pos);
    }

    if !generator.as_deref().is_some_and(|g| g.block_lab_mode)
        && let Some(env) = env_status
        && progress.discovered_biomes.insert(env.current_biome)
    {
        progress.dirty_save = true;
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

    if newly_discovered_count > 0 && progress.world_stats.time_played_secs > 1.0 {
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
    classify_journal_voxel(voxel).is_some_and(|(leaf, _)| tab.matches_group(leaf))
}

pub(super) fn classify_journal_voxel(voxel: Voxel) -> Option<(JournalTab, &'static str)> {
    let id = voxel.id();
    let tex = voxel.texture_name().unwrap_or("");

    // 1. Items -> Equipment, Tools & Weapons, Food & Drinks, Agriculture, Misc & Materials
    if voxel.is_ring()
        || id.starts_with("equip_necklace_")
        || id.starts_with("equip_quiver")
        || id.starts_with("equip_amulet")
    {
        return Some((JournalTab::ItemsEquipment, "journal.items_cat.jewelry"));
    }
    if id.starts_with("equip_") {
        return Some((JournalTab::ItemsEquipment, "journal.items_cat.armor"));
    }
    if id.starts_with("tool_") {
        return Some((JournalTab::ItemsTools, "journal.items_cat.tools"));
    }
    if id.starts_with("drink_") {
        return Some((JournalTab::ItemsFood, "journal.agri_cat.drinks"));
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
        return Some((JournalTab::ItemsFood, "journal.agri_cat.foods"));
    }
    if id.ends_with("_seeds") {
        return Some((JournalTab::ItemsAgriculture, "journal.agri_cat.seeds"));
    }
    if matches!(
        voxel,
        Voxel::CraftBoneMeal
            | Voxel::DropSugarCane
            | Voxel::DropRicePanicle
            | Voxel::DropGrassClump
            | Voxel::DropTundraGrassClump
    ) {
        return Some((JournalTab::ItemsAgriculture, "journal.agri_cat.farming"));
    }
    if id.starts_with("craft_") || voxel == Voxel::CraftPlantString {
        return Some((JournalTab::ItemsMisc, "journal.items_cat.crafting"));
    }
    if id.starts_with("drop_")
        || id.starts_with("loot_")
        || id == "item_book"
        || voxel == Voxel::DropPlantFiber
        || voxel == Voxel::DropStick
    {
        return Some((JournalTab::ItemsMisc, "journal.items_cat.drops"));
    }

    // 2. Blocks -> Decorations & Utility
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
        return Some((JournalTab::BlocksDecorations, "journal.deco_cat.lighting"));
    }
    if tex.starts_with("util_") {
        return Some((JournalTab::BlocksDecorations, "journal.deco_cat.storage"));
    }
    if tex.starts_with("deco_") && !id.starts_with("path_") && !id.starts_with("deco_path_") {
        return Some((JournalTab::BlocksDecorations, "journal.deco_cat.building"));
    }

    // 3. Blocks -> Soils
    if (tex.starts_with("soil_") && !id.ends_with("_burrow"))
        || id.starts_with("path_")
        || id.starts_with("deco_path_")
    {
        return Some((JournalTab::BlocksSoils, "journal.blocks_cat.soils"));
    }

    // 4. Blocks -> Rocks
    if tex.starts_with("rock_")
        || tex.starts_with("cave_")
        || id.starts_with("pebble_")
        || id.starts_with("rubble_")
        || id.starts_with("dripstone_")
        || id.starts_with("speleothem_")
        || id.starts_with("spike_")
        || id.starts_with("fossil_")
    {
        return Some((JournalTab::BlocksRocks, "journal.blocks_cat.rocks"));
    }

    // 5. Blocks -> Nature (Timber, Ores/Gems/Crystals, Ice/Liquids, Organics/Nests)
    if tex.starts_with("frost_") || tex.starts_with("liquid_") {
        return Some((JournalTab::BlocksNature, "journal.blocks_cat.liquids"));
    }
    if id.starts_with("ore_") || id.starts_with("gem_") || id.starts_with("crystal_") {
        return Some((JournalTab::BlocksNature, "journal.blocks_cat.ores"));
    }
    if tex.starts_with("tree_") || id == "stick_pile" {
        return Some((JournalTab::BlocksNature, "journal.blocks_cat.timber"));
    }
    if tex.starts_with("bio_")
        || tex.starts_with("organic_")
        || tex.starts_with("nest_")
        || id.ends_with("_burrow")
    {
        return Some((JournalTab::BlocksNature, "journal.flora_cat.organics"));
    }

    // 6. Blocks -> Flora (Wild flora, Wild crops, Fungi/Mushrooms, Aquatic flora)
    if id.starts_with("wild_") || matches!(voxel, Voxel::MelonBlock | Voxel::PumpkinBlock) {
        return Some((JournalTab::BlocksFlora, "journal.agri_cat.crops"));
    }
    if tex.starts_with("fungi_") || id.contains("fungi") || id.contains("mushroom") {
        return Some((JournalTab::BlocksFlora, "journal.flora_cat.mushrooms"));
    }
    if tex.starts_with("aqua_")
        || id.contains("coral")
        || id.contains("kelp")
        || id.contains("seagrass")
        || id.contains("algae")
    {
        return Some((JournalTab::BlocksFlora, "journal.flora_cat.aquatic"));
    }
    if tex.starts_with("vege_") || tex.starts_with("flower_") || id.starts_with("moss_") {
        return Some((JournalTab::BlocksFlora, "journal.flora_cat.plants"));
    }

    None
}

pub(super) fn voxel_journal_subcategory(tab: JournalTab, voxel: Voxel) -> Option<&'static str> {
    classify_journal_voxel(voxel).and_then(|(t, sub)| tab.matches_group(t).then_some(sub))
}

pub(super) fn journal_subcategories_for(
    tab: JournalTab,
) -> &'static [(&'static str, &'static str)] {
    match tab {
        JournalTab::BlocksRocks => &[("journal.blocks_cat.rocks", "Rocks & Stone")],
        JournalTab::BlocksSoils => &[("journal.blocks_cat.soils", "Soils & Sands")],
        JournalTab::BlocksNature => &[
            ("journal.blocks_cat.timber", "Logs & Timber"),
            ("journal.blocks_cat.ores", "Ores, Gems & Crystals"),
            ("journal.blocks_cat.liquids", "Ice & Liquids"),
            ("journal.flora_cat.organics", "Organics & Nests"),
        ],
        JournalTab::BlocksFlora => &[
            ("journal.flora_cat.plants", "Wild Flora & Grasses"),
            ("journal.agri_cat.crops", "Wild Crops"),
            ("journal.flora_cat.mushrooms", "Fungi & Mushrooms"),
            ("journal.flora_cat.aquatic", "Aquatic Flora & Corals"),
        ],
        JournalTab::BlocksDecorations => &[
            ("journal.deco_cat.lighting", "Lighting & Fire"),
            ("journal.deco_cat.storage", "Storage & Utility"),
            ("journal.deco_cat.building", "Building & Decorations"),
        ],
        JournalTab::ItemsEquipment => &[
            ("journal.items_cat.armor", "Armor & Cloaks"),
            ("journal.items_cat.jewelry", "Rings & Necklaces"),
        ],
        JournalTab::ItemsTools => &[("journal.items_cat.tools", "Tools & Weapons")],
        JournalTab::ItemsFood => &[
            ("journal.agri_cat.foods", "Food & Ingredients"),
            ("journal.agri_cat.drinks", "Drinks"),
        ],
        JournalTab::ItemsAgriculture => &[
            ("journal.agri_cat.seeds", "Seeds"),
            ("journal.agri_cat.farming", "Farming Supplies"),
        ],
        JournalTab::ItemsMisc => &[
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
