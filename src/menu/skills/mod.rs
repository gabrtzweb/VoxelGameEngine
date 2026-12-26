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

pub(super) const SIDEBAR_COLLAPSED_WIDTH: f32 = 58.0;
pub(super) const SIDEBAR_EXPANDED_WIDTH: f32 = super::theme::palette::DRAWER_COL1_WIDTH;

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

#[derive(Component)]
pub(super) struct SkillsMenuRoot;

#[derive(Component)]
pub(super) struct SkillsSidebarPanel;

#[derive(Component)]
pub(super) struct SkillsSidebarClip;

#[derive(Component)]
pub(super) struct SkillsSidebarCollapsedStrip;

#[derive(Component)]
pub(super) struct SkillsSidebarToggleBtn;

#[derive(Component)]
pub(super) struct SkillsSidebarToggleLabel;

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

#[derive(Component, Clone, Copy)]
pub(super) struct SkillTabButton(pub(super) SkillTreeTab);

#[derive(Component)]
pub(super) struct SkillTabLabel;

#[derive(Component)]
pub(super) struct SkillTabUnderline;

#[derive(Component, Clone, Copy)]
pub(super) struct SkillTreeSection(pub(super) SkillTreeTab);

pub struct SkillsMenuPlugin;

impl Plugin for SkillsMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SkillTreeTab>()
            .init_resource::<SkillsSidebarState>()
            .add_systems(OnEnter(MenuState::Skills), spawn_skills_menu)
            .add_systems(OnExit(MenuState::Skills), despawn_skills_menu)
            .add_systems(
                Update,
                (
                    handle_skill_tab_clicks,
                    update_skill_tab_view,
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
