pub mod interactions;
pub mod ui;
use bevy::prelude::*;
use interactions::*;
use ui::*;

use crate::player::CharacterSubrace;

use super::MenuState;

#[derive(Debug, Clone, Copy)]
pub struct SkillDef {
    pub id: &'static str,
    pub tier: &'static str,
    pub name_key: &'static str,
    pub desc_key: &'static str,
}

impl SkillDef {
    pub const fn new(
        id: &'static str,
        tier: &'static str,
        name_key: &'static str,
        desc_key: &'static str,
    ) -> Self {
        Self {
            id,
            tier,
            name_key,
            desc_key,
        }
    }

    pub fn icon_path(self) -> String {
        format!("textures/interfaces/icons/skills/skill_{}.png", self.id)
    }
}

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SkillTreeTab {
    #[default]
    Combat,
    Gathering,
    Crafting,
    Exploration,
    Racial,
}

impl SkillTreeTab {
    pub(super) const ALL: [Self; 5] = [
        Self::Combat,
        Self::Gathering,
        Self::Crafting,
        Self::Exploration,
        Self::Racial,
    ];

    pub(super) fn loc_key(self) -> &'static str {
        match self {
            Self::Combat => "skills.tab.combat",
            Self::Gathering => "skills.tab.gathering",
            Self::Crafting => "skills.tab.crafting",
            Self::Exploration => "skills.tab.exploration",
            Self::Racial => "skills.tab.racial",
        }
    }

    pub(super) fn fallback_label(self) -> &'static str {
        match self {
            Self::Combat => "COMBAT",
            Self::Gathering => "GATHERING",
            Self::Crafting => "CRAFTING",
            Self::Exploration => "EXPLORATION",
            Self::Racial => "RACIAL",
        }
    }

    pub(super) fn branch_color(self) -> Color {
        match self {
            Self::Racial => Color::srgb(0.86, 0.24, 0.30),
            Self::Combat => Color::srgb(0.86, 0.36, 0.24),
            Self::Gathering => Color::srgb(0.32, 0.74, 0.46),
            Self::Crafting => Color::srgb(0.88, 0.66, 0.28),
            Self::Exploration => Color::srgb(0.34, 0.66, 0.90),
        }
    }

    pub(super) fn branch_angle_rad(self) -> f32 {
        match self {
            Self::Racial => -90.0_f32.to_radians(),
            Self::Gathering => -18.0_f32.to_radians(),
            Self::Exploration => 54.0_f32.to_radians(),
            Self::Crafting => 126.0_f32.to_radians(),
            Self::Combat => -162.0_f32.to_radians(),
        }
    }

    pub fn skills_for(self, subrace: CharacterSubrace) -> [SkillDef; 6] {
        match self {
            Self::Combat => [
                SkillDef::new(
                    "steady_grip",
                    "I",
                    "skill.steady_grip.name",
                    "skill.steady_grip.desc",
                ),
                SkillDef::new(
                    "iron_guard",
                    "I",
                    "skill.iron_guard.name",
                    "skill.iron_guard.desc",
                ),
                SkillDef::new(
                    "precision_strike",
                    "II",
                    "skill.precision_strike.name",
                    "skill.precision_strike.desc",
                ),
                SkillDef::new(
                    "second_wind",
                    "II",
                    "skill.second_wind.name",
                    "skill.second_wind.desc",
                ),
                SkillDef::new(
                    "warlord_resolve",
                    "III",
                    "skill.warlord_resolve.name",
                    "skill.warlord_resolve.desc",
                ),
                SkillDef::new(
                    "executioner",
                    "III",
                    "skill.executioner.name",
                    "skill.executioner.desc",
                ),
            ],
            Self::Gathering => [
                SkillDef::new(
                    "keen_pick",
                    "I",
                    "skill.keen_pick.name",
                    "skill.keen_pick.desc",
                ),
                SkillDef::new(
                    "woodsman",
                    "I",
                    "skill.woodsman.name",
                    "skill.woodsman.desc",
                ),
                SkillDef::new(
                    "green_thumb",
                    "II",
                    "skill.green_thumb.name",
                    "skill.green_thumb.desc",
                ),
                SkillDef::new(
                    "prospector",
                    "II",
                    "skill.prospector.name",
                    "skill.prospector.desc",
                ),
                SkillDef::new(
                    "master_harvester",
                    "III",
                    "skill.master_harvester.name",
                    "skill.master_harvester.desc",
                ),
                SkillDef::new(
                    "deep_delver",
                    "III",
                    "skill.deep_delver.name",
                    "skill.deep_delver.desc",
                ),
            ],
            Self::Crafting => [
                SkillDef::new(
                    "neat_joinery",
                    "I",
                    "skill.neat_joinery.name",
                    "skill.neat_joinery.desc",
                ),
                SkillDef::new(
                    "stonecutter",
                    "I",
                    "skill.stonecutter.name",
                    "skill.stonecutter.desc",
                ),
                SkillDef::new("smelter", "II", "skill.smelter.name", "skill.smelter.desc"),
                SkillDef::new("artisan", "II", "skill.artisan.name", "skill.artisan.desc"),
                SkillDef::new(
                    "masterwork",
                    "III",
                    "skill.masterwork.name",
                    "skill.masterwork.desc",
                ),
                SkillDef::new(
                    "alchemist",
                    "III",
                    "skill.alchemist.name",
                    "skill.alchemist.desc",
                ),
            ],
            Self::Exploration => [
                SkillDef::new(
                    "lightfooted",
                    "I",
                    "skill.lightfooted.name",
                    "skill.lightfooted.desc",
                ),
                SkillDef::new(
                    "pathfinder",
                    "I",
                    "skill.pathfinder.name",
                    "skill.pathfinder.desc",
                ),
                SkillDef::new("climber", "II", "skill.climber.name", "skill.climber.desc"),
                SkillDef::new(
                    "weatherproof",
                    "II",
                    "skill.weatherproof.name",
                    "skill.weatherproof.desc",
                ),
                SkillDef::new(
                    "wayfarer",
                    "III",
                    "skill.wayfarer.name",
                    "skill.wayfarer.desc",
                ),
                SkillDef::new(
                    "cartographer",
                    "III",
                    "skill.cartographer.name",
                    "skill.cartographer.desc",
                ),
            ],
            Self::Racial => match subrace {
                CharacterSubrace::Nordling => [
                    SkillDef::new(
                        "versatility",
                        "I",
                        "skill.versatility.name",
                        "skill.versatility.desc",
                    ),
                    SkillDef::new("resolve", "I", "skill.resolve.name", "skill.resolve.desc"),
                    SkillDef::new("pioneer", "II", "skill.pioneer.name", "skill.pioneer.desc"),
                    SkillDef::new(
                        "winter_blood",
                        "III",
                        "skill.winter_blood.name",
                        "skill.winter_blood.desc",
                    ),
                    SkillDef::new(
                        "bearhide",
                        "III",
                        "skill.bearhide.name",
                        "skill.bearhide.desc",
                    ),
                    SkillDef::new(
                        "highland_stamina",
                        "III",
                        "skill.highland_stamina.name",
                        "skill.highland_stamina.desc",
                    ),
                ],
                CharacterSubrace::Sunlander => [
                    SkillDef::new(
                        "versatility",
                        "I",
                        "skill.versatility.name",
                        "skill.versatility.desc",
                    ),
                    SkillDef::new("resolve", "I", "skill.resolve.name", "skill.resolve.desc"),
                    SkillDef::new("pioneer", "II", "skill.pioneer.name", "skill.pioneer.desc"),
                    SkillDef::new(
                        "quick_mind",
                        "III",
                        "skill.quick_mind.name",
                        "skill.quick_mind.desc",
                    ),
                    SkillDef::new(
                        "dune_stride",
                        "III",
                        "skill.dune_stride.name",
                        "skill.dune_stride.desc",
                    ),
                    SkillDef::new("sunborn", "III", "skill.sunborn.name", "skill.sunborn.desc"),
                ],
                CharacterSubrace::CoastalHuman => [
                    SkillDef::new(
                        "versatility",
                        "I",
                        "skill.versatility.name",
                        "skill.versatility.desc",
                    ),
                    SkillDef::new("resolve", "I", "skill.resolve.name", "skill.resolve.desc"),
                    SkillDef::new("pioneer", "II", "skill.pioneer.name", "skill.pioneer.desc"),
                    SkillDef::new(
                        "tide_runner",
                        "III",
                        "skill.tide_runner.name",
                        "skill.tide_runner.desc",
                    ),
                    SkillDef::new(
                        "deep_breath",
                        "III",
                        "skill.deep_breath.name",
                        "skill.deep_breath.desc",
                    ),
                    SkillDef::new(
                        "mariner_fortune",
                        "III",
                        "skill.mariner_fortune.name",
                        "skill.mariner_fortune.desc",
                    ),
                ],
                CharacterSubrace::WoodElf => [
                    SkillDef::new(
                        "graceful_leap",
                        "I",
                        "skill.graceful_leap.name",
                        "skill.graceful_leap.desc",
                    ),
                    SkillDef::new(
                        "silent_tread",
                        "I",
                        "skill.silent_tread.name",
                        "skill.silent_tread.desc",
                    ),
                    SkillDef::new(
                        "eagle_eye",
                        "II",
                        "skill.eagle_eye.name",
                        "skill.eagle_eye.desc",
                    ),
                    SkillDef::new(
                        "canopy_sprint",
                        "III",
                        "skill.canopy_sprint.name",
                        "skill.canopy_sprint.desc",
                    ),
                    SkillDef::new(
                        "forest_veil",
                        "III",
                        "skill.forest_veil.name",
                        "skill.forest_veil.desc",
                    ),
                    SkillDef::new(
                        "ancestral_bow",
                        "III",
                        "skill.ancestral_bow.name",
                        "skill.ancestral_bow.desc",
                    ),
                ],
                CharacterSubrace::DarkElf => [
                    SkillDef::new(
                        "graceful_leap",
                        "I",
                        "skill.graceful_leap.name",
                        "skill.graceful_leap.desc",
                    ),
                    SkillDef::new(
                        "silent_tread",
                        "I",
                        "skill.silent_tread.name",
                        "skill.silent_tread.desc",
                    ),
                    SkillDef::new(
                        "eagle_eye",
                        "II",
                        "skill.eagle_eye.name",
                        "skill.eagle_eye.desc",
                    ),
                    SkillDef::new(
                        "abyssal_sight",
                        "III",
                        "skill.abyssal_sight.name",
                        "skill.abyssal_sight.desc",
                    ),
                    SkillDef::new(
                        "shadow_ambush",
                        "III",
                        "skill.shadow_ambush.name",
                        "skill.shadow_ambush.desc",
                    ),
                    SkillDef::new(
                        "crystal_affinity",
                        "III",
                        "skill.crystal_affinity.name",
                        "skill.crystal_affinity.desc",
                    ),
                ],
                CharacterSubrace::HighElf => [
                    SkillDef::new(
                        "graceful_leap",
                        "I",
                        "skill.graceful_leap.name",
                        "skill.graceful_leap.desc",
                    ),
                    SkillDef::new(
                        "silent_tread",
                        "I",
                        "skill.silent_tread.name",
                        "skill.silent_tread.desc",
                    ),
                    SkillDef::new(
                        "eagle_eye",
                        "II",
                        "skill.eagle_eye.name",
                        "skill.eagle_eye.desc",
                    ),
                    SkillDef::new(
                        "arcane_resonance",
                        "III",
                        "skill.arcane_resonance.name",
                        "skill.arcane_resonance.desc",
                    ),
                    SkillDef::new(
                        "starlight_aim",
                        "III",
                        "skill.starlight_aim.name",
                        "skill.starlight_aim.desc",
                    ),
                    SkillDef::new(
                        "aether_ward",
                        "III",
                        "skill.aether_ward.name",
                        "skill.aether_ward.desc",
                    ),
                ],
                CharacterSubrace::MountainDwarf => [
                    SkillDef::new(
                        "stoneborn",
                        "I",
                        "skill.stoneborn.name",
                        "skill.stoneborn.desc",
                    ),
                    SkillDef::new(
                        "stout_frame",
                        "I",
                        "skill.stout_frame.name",
                        "skill.stout_frame.desc",
                    ),
                    SkillDef::new(
                        "forge_master",
                        "II",
                        "skill.forge_master.name",
                        "skill.forge_master.desc",
                    ),
                    SkillDef::new(
                        "granite_bulwark",
                        "III",
                        "skill.granite_bulwark.name",
                        "skill.granite_bulwark.desc",
                    ),
                    SkillDef::new(
                        "seismic_blow",
                        "III",
                        "skill.seismic_blow.name",
                        "skill.seismic_blow.desc",
                    ),
                    SkillDef::new(
                        "peak_endurance",
                        "III",
                        "skill.peak_endurance.name",
                        "skill.peak_endurance.desc",
                    ),
                ],
                CharacterSubrace::DeepDwarf => [
                    SkillDef::new(
                        "stoneborn",
                        "I",
                        "skill.stoneborn.name",
                        "skill.stoneborn.desc",
                    ),
                    SkillDef::new(
                        "stout_frame",
                        "I",
                        "skill.stout_frame.name",
                        "skill.stout_frame.desc",
                    ),
                    SkillDef::new(
                        "forge_master",
                        "II",
                        "skill.forge_master.name",
                        "skill.forge_master.desc",
                    ),
                    SkillDef::new(
                        "ore_sense",
                        "III",
                        "skill.ore_sense.name",
                        "skill.ore_sense.desc",
                    ),
                    SkillDef::new(
                        "magma_ward",
                        "III",
                        "skill.magma_ward.name",
                        "skill.magma_ward.desc",
                    ),
                    SkillDef::new(
                        "relentless_pick",
                        "III",
                        "skill.relentless_pick.name",
                        "skill.relentless_pick.desc",
                    ),
                ],
                CharacterSubrace::HillDwarf => [
                    SkillDef::new(
                        "stoneborn",
                        "I",
                        "skill.stoneborn.name",
                        "skill.stoneborn.desc",
                    ),
                    SkillDef::new(
                        "stout_frame",
                        "I",
                        "skill.stout_frame.name",
                        "skill.stout_frame.desc",
                    ),
                    SkillDef::new(
                        "forge_master",
                        "II",
                        "skill.forge_master.name",
                        "skill.forge_master.desc",
                    ),
                    SkillDef::new(
                        "golden_hammer",
                        "III",
                        "skill.golden_hammer.name",
                        "skill.golden_hammer.desc",
                    ),
                    SkillDef::new(
                        "hearty_brew",
                        "III",
                        "skill.hearty_brew.name",
                        "skill.hearty_brew.desc",
                    ),
                    SkillDef::new(
                        "rich_vein",
                        "III",
                        "skill.rich_vein.name",
                        "skill.rich_vein.desc",
                    ),
                ],
            },
        }
    }
}

pub(super) const SIDEBAR_COLLAPSED_WIDTH: f32 = 56.0;
pub(super) const SIDEBAR_EXPANDED_WIDTH: f32 = super::theme::palette::DRAWER_COL1_WIDTH;
pub(super) const SIDEBAR_HIDDEN_OFFSET: f32 = SIDEBAR_EXPANDED_WIDTH + 14.0;

pub(super) const CANVAS_DEFAULT_PAN: Vec2 = Vec2::new(28.0, 28.0);
pub(super) const CANVAS_DEFAULT_ZOOM: f32 = 0.86;
pub(super) const CANVAS_MIN_ZOOM: f32 = 0.55;
pub(super) const CANVAS_MAX_ZOOM: f32 = 1.65;

const RACIAL_EDGES: &[(Option<usize>, usize)] = &[
    (None, 0),
    (None, 1),
    (Some(0), 2),
    (Some(1), 2),
    (Some(2), 3),
    (Some(2), 4),
    (Some(2), 5),
];

const STANDARD_EDGES: &[(Option<usize>, usize)] = &[
    (None, 0),
    (None, 1),
    (Some(0), 2),
    (Some(1), 3),
    (Some(2), 4),
    (Some(3), 5),
    (Some(0), 1),
    (Some(2), 3),
];

/// Returns `(node_offsets, edges, branch_label_pos)` relative to the origin medallion `(0, 0)`.
pub(super) fn constellation_node_offsets(
    tab: SkillTreeTab,
) -> ([Vec2; 6], &'static [(Option<usize>, usize)], Vec2) {
    let ang = tab.branch_angle_rad();
    let u = Vec2::new(ang.cos(), ang.sin());
    let v = Vec2::new(-ang.sin(), ang.cos());
    let pt = |r: f32, p: f32| u * r + v * p;

    if tab == SkillTreeTab::Racial {
        (
            [
                pt(145.0, -44.0),
                pt(145.0, 44.0),
                pt(248.0, 0.0),
                pt(354.0, -88.0),
                pt(376.0, 0.0),
                pt(354.0, 88.0),
            ],
            RACIAL_EDGES,
            pt(442.0, 0.0),
        )
    } else {
        (
            [
                pt(145.0, -40.0),
                pt(145.0, 40.0),
                pt(256.0, -58.0),
                pt(256.0, 58.0),
                pt(366.0, -46.0),
                pt(366.0, 46.0),
            ],
            STANDARD_EDGES,
            pt(436.0, 0.0),
        )
    }
}

#[derive(Resource, Debug)]
pub(super) struct SkillsSidebarState {
    pub(super) pinned_open: bool,
    pub(super) hover_expanded: bool,
    pub(super) suppress_hover_until_leave: bool,
    pub(super) collapse_grace: f32,
    pub(super) anim_t: f32,
}

impl Default for SkillsSidebarState {
    fn default() -> Self {
        Self {
            pinned_open: false,
            hover_expanded: false,
            suppress_hover_until_leave: false,
            collapse_grace: 0.0,
            anim_t: 0.0,
        }
    }
}

#[derive(Resource, Debug)]
pub(super) struct SkillsCanvasState {
    pub(super) pan: Vec2,
    pub(super) zoom: f32,
    pub(super) dragging: bool,
    pub(super) last_cursor: Option<Vec2>,
    pub(super) hovered_skill: Option<(SkillTreeTab, usize)>,
    pub(super) last_displayed_skill: Option<(SkillTreeTab, usize)>,
}

impl Default for SkillsCanvasState {
    fn default() -> Self {
        Self {
            pan: CANVAS_DEFAULT_PAN,
            zoom: CANVAS_DEFAULT_ZOOM,
            dragging: false,
            last_cursor: None,
            hovered_skill: None,
            last_displayed_skill: None,
        }
    }
}

#[derive(Component)]
pub(super) struct SkillsMenuRoot;

#[derive(Component)]
pub(super) struct SkillsSidebarDrawer;

#[derive(Component)]
pub(super) struct SkillsSidebarCollapsedStrip;

#[derive(Component)]
pub(super) struct SkillsSidebarStripArrow;

#[derive(Component)]
pub(super) struct SkillsSidebarToggleBtn;

#[derive(Component)]
pub(super) struct SkillsSidebarToggleIcon;

#[derive(Component)]
pub(super) struct SkillsLevelText;

#[derive(Component)]
pub(super) struct SkillsCollapsedLevelText;

#[derive(Component)]
pub(super) struct SkillsXpText;

#[derive(Component)]
pub(super) struct SkillsXpFill;

#[derive(Component)]
pub(super) struct SkillsPointsText;

#[derive(Component)]
pub(super) struct SkillsCanvasViewport;

#[derive(Component)]
pub(super) struct SkillsCanvasWorld;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) struct SkillNodeButton {
    pub(super) branch: SkillTreeTab,
    pub(super) index: usize,
}

/// Returns whether the prerequisite chain leading into `(tab, idx)` is satisfied.
/// Horizontal sibling links `(0 -> 1)` and `(2 -> 3)` are ignored for parent gating,
/// and `ComingSoon` parents are transparently traversed so available downstream skills never softlock.
pub(super) fn is_skill_prerequisite_met(
    tab: SkillTreeTab,
    idx: usize,
    subrace: CharacterSubrace,
    xp: &crate::player::PlayerExperience,
) -> bool {
    let skills = tab.skills_for(subrace);
    let edges = if tab == SkillTreeTab::Racial {
        RACIAL_EDGES
    } else {
        STANDARD_EDGES
    };
    is_prereq_rec(idx, edges, &skills, xp, 0)
}

fn is_prereq_rec(
    idx: usize,
    edges: &[(Option<usize>, usize)],
    skills: &[SkillDef; 6],
    xp: &crate::player::PlayerExperience,
    depth: u8,
) -> bool {
    if depth > 8 {
        return true;
    }
    let mut has_parent_edge = false;
    for &(from_opt, to_idx) in edges {
        if to_idx != idx {
            continue;
        }
        // Skip horizontal sibling connectors on standard branches so both Tier I nodes start unlocked
        if matches!((from_opt, to_idx), (Some(0), 1) | (Some(2), 3))
            && edges.len() == STANDARD_EDGES.len()
        {
            continue;
        }
        has_parent_edge = true;
        match from_opt {
            None => return true,
            Some(parent_idx) => {
                let parent_id = skills[parent_idx.min(5)].id;
                match crate::player::skill_availability(parent_id) {
                    crate::player::SkillAvailability::Available => {
                        if xp.skill_rank(parent_id) >= 1 {
                            return true;
                        }
                    }
                    crate::player::SkillAvailability::ComingSoon { .. } => {
                        if is_prereq_rec(parent_idx, edges, skills, xp, depth + 1) {
                            return true;
                        }
                    }
                }
            }
        }
    }
    !has_parent_edge
}

#[derive(Component)]
pub(super) struct SkillNodeDiamondFrame;

#[derive(Component)]
pub(super) struct SkillNodeIcon;

#[derive(Component, Clone, Copy)]
pub(super) struct SkillNodeRankText {
    pub(super) branch: SkillTreeTab,
    pub(super) index: usize,
}

#[derive(Component, Clone, Copy)]
pub(super) struct SkillEdgeLine {
    pub(super) branch: SkillTreeTab,
    pub(super) from: Option<usize>,
    pub(super) to: usize,
}

#[derive(Component)]
pub(super) struct SkillTooltipBox;

#[derive(Component)]
pub(super) struct SkillTooltipIcon;

#[derive(Component)]
pub(super) struct SkillTooltipTitle;

#[derive(Component)]
pub(super) struct SkillTooltipMeta;

#[derive(Component)]
pub(super) struct SkillTooltipDesc;

#[derive(Component)]
pub(super) struct SkillTooltipFootIcon;

#[derive(Component)]
pub(super) struct SkillTooltipFootText;

#[derive(Component)]
pub(super) struct SkillsResetButton;

pub struct SkillsMenuPlugin;

impl Plugin for SkillsMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SkillTreeTab>()
            .init_resource::<SkillsSidebarState>()
            .init_resource::<SkillsCanvasState>()
            .add_systems(OnEnter(MenuState::Skills), spawn_skills_menu)
            .add_systems(OnExit(MenuState::Skills), despawn_skills_menu)
            .add_systems(
                Update,
                (
                    handle_skills_canvas_navigation,
                    handle_skill_node_selection_and_detail,
                    update_skills_sidebar_collapse,
                    sync_skills_experience_ui,
                )
                    .run_if(in_state(MenuState::Skills)),
            );
    }
}

pub(super) fn despawn_skills_menu(
    mut commands: Commands,
    query: Query<Entity, With<SkillsMenuRoot>>,
) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
