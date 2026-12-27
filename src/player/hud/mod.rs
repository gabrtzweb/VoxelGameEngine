pub mod spawn;
pub mod update;
pub mod vitals;

use spawn::*;
use update::*;
use vitals::*;

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::{
    asset::RenderAssetUsages,
    picking::Pickable,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::GameMode;

pub(super) const RING_TEX_SIZE: u32 = 64;
pub(super) const BASE_RING_DISPLAY_SIZE: f32 = 62.0;
pub(super) const BASE_RING_ICON_SIZE: f32 = 28.0;
pub(super) const BASE_PORTRAIT_SIZE: f32 = 148.0;
pub(super) const BASE_PORTRAIT_INNER: f32 = 120.0;
pub(super) const BASE_STATUS_SQ_SIZE: f32 = 34.0;
pub(super) const BASE_HEALTH_WIDTH: f32 = 340.0;
pub(super) const BASE_HEALTH_HEIGHT: f32 = 24.0;
pub(super) const BASE_MANA_WIDTH: f32 = 280.0;
pub(super) const BASE_MANA_HEIGHT: f32 = 20.0;
pub(super) const BASE_STAMINA_WIDTH: f32 = 360.0;
pub(super) const BASE_STAMINA_HEIGHT: f32 = 20.0;
pub(super) const BASE_CLIMATE_BADGE_SIZE: f32 = 44.0;
pub(super) const BASE_CLIMATE_ICON_SIZE: f32 = 25.0;
pub(super) const BASE_HUD_LEFT: f32 = 24.0;
pub(super) const BASE_HUD_RIGHT: f32 = 24.0;
pub(super) const BASE_HUD_BOTTOM: f32 = 18.0;

#[derive(Resource, Debug, Clone)]
pub struct PlayerExperience {
    pub level: u32,
    pub xp: u32,
    pub xp_to_next: u32,
    pub skill_points: u32,
    pub total_xp: u64,
    pub skill_ranks: std::collections::BTreeMap<String, u8>,
    pub bonuses: crate::player::skills::ActiveSkillBonuses,
}

impl Default for PlayerExperience {
    fn default() -> Self {
        Self {
            level: 1,
            xp: 0,
            xp_to_next: Self::xp_required_for_level(1),
            skill_points: 0,
            total_xp: 0,
            skill_ranks: std::collections::BTreeMap::new(),
            bonuses: crate::player::skills::ActiveSkillBonuses::default(),
        }
    }
}

impl PlayerExperience {
    pub const fn xp_required_for_level(level: u32) -> u32 {
        100 + level.saturating_sub(1) * 50
    }

    /// Grants XP scaled by `multiplier`, advancing levels and awarding +1 Skill Point per level.
    /// Returns the number of levels gained.
    pub fn grant_xp(&mut self, raw_amount: u32, multiplier: f32) -> u32 {
        if raw_amount == 0 {
            return 0;
        }
        let gained = ((raw_amount as f32) * multiplier.max(0.1)).round().max(1.0) as u32;
        self.xp = self.xp.saturating_add(gained);
        self.total_xp = self.total_xp.saturating_add(gained as u64);

        let mut levels_gained = 0u32;
        while self.xp >= self.xp_to_next.max(1) {
            self.xp -= self.xp_to_next.max(1);
            self.level = self.level.saturating_add(1);
            self.skill_points = self.skill_points.saturating_add(1);
            self.xp_to_next = Self::xp_required_for_level(self.level);
            levels_gained += 1;
        }
        levels_gained
    }

    pub fn progress_fraction(&self) -> f32 {
        (self.xp as f32 / self.xp_to_next.max(1) as f32).clamp(0.0, 1.0)
    }

    pub fn skill_rank(&self, id: &str) -> u8 {
        self.skill_ranks
            .get(id)
            .copied()
            .unwrap_or(0)
            .min(crate::player::skills::MAX_SKILL_RANK)
    }

    pub fn total_spent_skill_points(&self) -> u32 {
        self.skill_ranks
            .values()
            .map(|&r| r.min(crate::player::skills::MAX_SKILL_RANK) as u32)
            .sum()
    }

    pub fn recompute_bonuses(&mut self) {
        self.bonuses = crate::player::skills::compute_skill_bonuses(&self.skill_ranks);
    }

    pub fn try_unlock_skill(&mut self, id: &str) -> bool {
        if self.skill_points == 0
            || !matches!(
                crate::player::skills::skill_availability(id),
                crate::player::skills::SkillAvailability::Available
            )
        {
            return false;
        }
        let cur = self.skill_rank(id);
        if cur >= crate::player::skills::MAX_SKILL_RANK {
            return false;
        }
        self.skill_ranks.insert(id.to_string(), cur + 1);
        self.skill_points -= 1;
        self.recompute_bonuses();
        true
    }

    pub fn reset_all_skills(&mut self) -> u32 {
        let refunded = self.total_spent_skill_points();
        if refunded == 0 {
            return 0;
        }
        self.skill_ranks.clear();
        self.skill_points = self.skill_points.saturating_add(refunded);
        self.recompute_bonuses();
        refunded
    }

    pub fn load_from_saved(&mut self, data: &crate::player::CharacterProgressionData) {
        self.level = data.level.max(1);
        self.xp_to_next = Self::xp_required_for_level(self.level);
        self.xp = data.xp.min(self.xp_to_next.saturating_sub(1));
        self.skill_points = data.skill_points;
        self.total_xp = data.total_xp;
        self.skill_ranks = data.skill_ranks.clone();
        self.recompute_bonuses();
    }

    pub fn write_to_saved(&self, data: &mut crate::player::CharacterProgressionData) {
        data.level = self.level.max(1);
        data.xp = self.xp;
        data.skill_points = self.skill_points;
        data.total_xp = self.total_xp;
        data.skill_ranks = self.skill_ranks.clone();
    }
}

#[derive(Event, Debug, Clone, Copy)]
pub struct GrantXpEvent {
    pub amount: u32,
}

#[derive(Resource)]
pub(super) struct PortraitPreviewState {
    skin_tex: Handle<Image>,
    frames_remaining: u8,
    render_timer: f32,
    glance_timer: f32,
    glance_target_yaw: f32,
    glance_yaw: f32,
    rng_state: u64,
}

#[derive(Component)]
pub(super) struct PortraitCamera;

#[derive(Component)]
pub(super) struct PortraitKeyLight;

#[derive(Component)]
pub(super) struct PortraitRimLight;

#[derive(Component)]
pub(super) struct PortraitRigRoot;

#[derive(Component)]
pub(super) struct PortraitHeadMesh;

#[derive(Component)]
pub(super) struct PortraitTorsoMesh;

#[derive(Component)]
pub(super) struct PortraitLeftArmMesh;

#[derive(Component)]
pub(super) struct PortraitRightArmMesh;

#[derive(Component)]
pub(super) struct PortraitOverlayParticle {
    active: bool,
    uv: Vec2,
    vel: Vec2,
    age: f32,
    lifetime: f32,
    base_alpha: f32,
    tint: [f32; 3],
}

impl Default for PortraitOverlayParticle {
    fn default() -> Self {
        Self {
            active: false,
            uv: Vec2::ZERO,
            vel: Vec2::ZERO,
            age: 0.0,
            lifetime: 1.0,
            base_alpha: 1.0,
            tint: [1.0, 1.0, 1.0],
        }
    }
}

#[derive(Resource, Debug, Clone)]
pub struct PlayerVitals {
    pub health: f32,
    pub max_health: f32,
    pub mana: f32,
    pub max_mana: f32,
    pub stamina: f32,
    pub max_stamina: f32,
    pub stamina_regen_delay: f32,
    pub stamina_exhausted: bool,
    pub is_sprinting: bool,
    pub hunger: f32,
    pub thirst: f32,
    pub temperature: f32,
    pub oxygen: f32,
    pub max_oxygen: f32,
    pub rested_timer: f32,
    pub near_campfire: bool,
    drown_tick_timer: f32,
    hazard_tick_timer: f32,
    fall_peak_y: Option<f32>,
    was_grounded: bool,
    initialized: bool,
    last_subrace: Option<super::CharacterSubrace>,
}

impl Default for PlayerVitals {
    fn default() -> Self {
        Self {
            health: 100.0,
            max_health: 100.0,
            mana: 100.0,
            max_mana: 100.0,
            stamina: 100.0,
            max_stamina: 100.0,
            stamina_regen_delay: 0.0,
            stamina_exhausted: false,
            is_sprinting: false,
            hunger: 100.0,
            thirst: 100.0,
            temperature: 50.0,
            oxygen: 100.0,
            max_oxygen: 100.0,
            rested_timer: 0.0,
            near_campfire: false,
            drown_tick_timer: 0.0,
            hazard_tick_timer: 0.0,
            fall_peak_y: None,
            was_grounded: true,
            initialized: false,
            last_subrace: None,
        }
    }
}

#[derive(Resource)]
pub(super) struct VitalRingTextures {
    hunger: Handle<Image>,
    thirst: Handle<Image>,
    oxygen: Handle<Image>,
    last_hunger_pct: i32,
    last_thirst_pct: i32,
    last_oxy_pct: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ClimateBadgeKind {
    Cold,
    Neutral,
    Heat,
}

#[derive(Resource, Default)]
pub struct GameModeToastState {
    timer: f32,
    last_mode: Option<GameMode>,
    pending_custom_message: Option<String>,
}

impl GameModeToastState {
    pub fn show_message(&mut self, msg: impl Into<String>) {
        self.pending_custom_message = Some(msg.into());
    }
}

pub(super) const TOAST_HOLD_SECS: f32 = 1.6;
pub(super) const TOAST_FADE_SECS: f32 = 0.6;
pub(super) const TOAST_TOTAL_SECS: f32 = TOAST_HOLD_SECS + TOAST_FADE_SECS;

#[derive(Component)]
pub(super) struct SurvivalHudRoot;

#[derive(Component)]
pub(super) struct SurvivalStatusRightRoot;

#[derive(Component)]
pub(super) struct HudPortraitBox;

#[derive(Component)]
pub(super) struct HudPortraitViewport;

#[derive(Component)]
pub(super) struct HudStatusSquare;

#[derive(Component)]
pub(super) struct HudRingColumn;

#[derive(Component)]
pub(super) struct HudRingBox;

#[derive(Component)]
pub(super) struct HudRingIcon;

#[derive(Component)]
pub(super) struct HudHealthTrack;

#[derive(Component)]
pub(super) struct HudManaTrack;

#[derive(Component)]
pub(super) struct HudStaminaTrack;

#[derive(Component)]
pub(super) struct HealthBarFill;

#[derive(Component)]
pub(super) struct HealthBarText;

#[derive(Component)]
pub(super) struct ManaBarFill;

#[derive(Component)]
pub(super) struct ManaBarText;

#[derive(Component)]
pub(super) struct StaminaBarFill;

#[derive(Component)]
pub(super) struct StaminaBarText;

#[derive(Component)]
pub(super) struct OxygenRingContainer;

#[derive(Component)]
pub(super) struct HudClimateRow;

#[derive(Component)]
pub(super) struct HudClimateBadge(ClimateBadgeKind);

#[derive(Component)]
pub(super) struct HudClimateIcon(ClimateBadgeKind);

#[derive(Component)]
pub(super) struct HudRestedBadge;

#[derive(Component)]
pub(super) struct HudRestedText;

#[derive(Component)]
pub(super) struct HudFoodBuffSlot(usize);

#[derive(Component)]
pub(super) struct HudFoodBuffIcon(usize);

#[derive(Component)]
pub(super) struct HudFoodBuffTimer(usize);

#[derive(Component)]
pub(super) struct GameModeToastRoot;

#[derive(Component)]
pub(super) struct GameModeToastPill;

#[derive(Component)]
pub(super) struct GameModeToastText;

#[derive(Component)]
pub(super) struct MiningProgressRoot;

#[derive(Component)]
pub(super) struct MiningProgressFill;

pub struct SurvivalHudPlugin;

impl Plugin for SurvivalHudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerVitals>()
            .init_resource::<PlayerExperience>()
            .init_resource::<GameModeToastState>()
            .add_observer(on_grant_xp)
            .add_systems(Startup, spawn_survival_hud_and_toast)
            .add_systems(
                Update,
                (
                    sync_hud_portrait_3d
                        .after(crate::environment::screen_visuals::ScreenVisualsSet),
                    update_portrait_overlay_particles
                        .after(crate::environment::screen_visuals::ScreenVisualsSet),
                    sync_vitals_with_subrace_and_movement,
                    update_player_temperature.run_if(
                        |s: Option<Res<crate::world::WorldSession>>| s.is_some_and(|s| s.is_active),
                    ),
                    sync_survival_hud_scale,
                    update_survival_hud_ui,
                    sync_survival_buffs_hud.run_if(|s: Option<Res<crate::world::WorldSession>>| {
                        s.is_some_and(|s| s.is_active)
                    }),
                    update_mining_progress_bar.run_if(
                        |s: Option<Res<crate::world::WorldSession>>| s.is_some_and(|s| s.is_active),
                    ),
                    update_game_mode_toast,
                ),
            );
    }
}

pub(super) fn create_ring_image(fraction: f32, arc_rgb: [u8; 3]) -> Image {
    let mut data = vec![0u8; (RING_TEX_SIZE * RING_TEX_SIZE * 4) as usize];
    write_ring_pixels(&mut data, fraction, arc_rgb);
    Image::new(
        Extent3d {
            width: RING_TEX_SIZE,
            height: RING_TEX_SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
}

pub(super) fn write_ring_pixels(data: &mut [u8], fraction: f32, arc_rgb: [u8; 3]) {
    let size = RING_TEX_SIZE as f32;
    let center = (size - 1.0) * 0.5;
    let inner_r = 21.5;
    let outer_r = 29.0;
    let border_r = 30.8;
    let clamped = fraction.clamp(0.0, 1.0);
    let target_angle = clamped * TAU;

    for y in 0..RING_TEX_SIZE {
        for x in 0..RING_TEX_SIZE {
            let dx = x as f32 - center;
            let dy = y as f32 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            let idx = ((y * RING_TEX_SIZE + x) * 4) as usize;

            if dist > border_r + 1.0 {
                data[idx] = 0;
                data[idx + 1] = 0;
                data[idx + 2] = 0;
                data[idx + 3] = 0;
                continue;
            }

            // Clockwise angle starting from 12 o'clock (top: dx=0, dy<0)
            let mut angle = dy.atan2(dx) + FRAC_PI_2;
            if angle < 0.0 {
                angle += TAU;
            }

            let (r, g, b, a) = if dist < inner_r {
                (12u8, 15u8, 22u8, 185u8)
            } else if dist <= outer_r {
                let in_arc = clamped >= 0.999 || (clamped > 0.001 && angle <= target_angle);
                if in_arc {
                    (arc_rgb[0], arc_rgb[1], arc_rgb[2], 245u8)
                } else {
                    (32u8, 36u8, 48u8, 210u8)
                }
            } else {
                let edge = (1.0 - (dist - outer_r) / (border_r - outer_r)).clamp(0.0, 1.0);
                (8u8, 10u8, 14u8, (edge * 210.0) as u8)
            };

            data[idx] = r;
            data[idx + 1] = g;
            data[idx + 2] = b;
            data[idx + 3] = a;
        }
    }
}

pub(super) fn spawn_ring_node(
    parent: &mut ChildSpawnerCommands,
    ring_handle: Handle<Image>,
    icon_handle: Handle<Image>,
) {
    parent
        .spawn((
            HudRingBox,
            Pickable::IGNORE,
            Node {
                width: px(BASE_RING_DISPLAY_SIZE),
                height: px(BASE_RING_DISPLAY_SIZE),
                display: Display::Flex,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|slot| {
            slot.spawn((
                HudRingBox,
                Pickable::IGNORE,
                ImageNode {
                    image: ring_handle,
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    width: px(BASE_RING_DISPLAY_SIZE),
                    height: px(BASE_RING_DISPLAY_SIZE),
                    ..default()
                },
            ));
            slot.spawn((
                HudRingIcon,
                Pickable::IGNORE,
                ImageNode {
                    image: icon_handle,
                    ..default()
                },
                Node {
                    width: px(BASE_RING_ICON_SIZE),
                    height: px(BASE_RING_ICON_SIZE),
                    ..default()
                },
                ZIndex(2),
            ));
        });
}

#[allow(clippy::too_many_arguments)]
fn on_grant_xp(
    trigger: On<GrantXpEvent>,
    mut commands: Commands,
    time: Res<Time>,
    world_session: Option<Res<crate::world::WorldSession>>,
    game_mode: Option<Res<GameMode>>,
    selected_subrace: Option<Res<super::SelectedSubrace>>,
    mut xp: ResMut<PlayerExperience>,
    mut toast: Option<ResMut<GameModeToastState>>,
    loc: Option<Res<crate::core::Localization>>,
    mut last_orb_sfx: Local<f64>,
) {
    if !world_session.as_ref().is_some_and(|s| s.is_active)
        || game_mode.is_some_and(|m| *m == GameMode::Spectator)
        || trigger.event().amount == 0
    {
        return;
    }

    let mult = selected_subrace.map_or(1.0, |s| s.0.attributes().xp_gain_multiplier)
        * xp.bonuses.xp_gain_mult;
    let levels_gained = xp.grant_xp(trigger.event().amount, mult);

    if levels_gained > 0 {
        commands.trigger(crate::audio::GameplaySfxEvent::LevelUp);
        if let Some(ref mut ts) = toast {
            let msg = if levels_gained == 1 {
                loc.as_deref()
                    .map_or("Level Up! Level {level} (+1 Skill Point)", |l| {
                        l.t("hud.level_up")
                    })
                    .replace("{level}", &xp.level.to_string())
            } else {
                loc.as_deref()
                    .map_or("Level Up! Level {level} (+{points} Skill Points)", |l| {
                        l.t("hud.level_up_multi")
                    })
                    .replace("{level}", &xp.level.to_string())
                    .replace("{points}", &levels_gained.to_string())
            };
            ts.show_message(msg);
        }
    } else {
        let now = time.elapsed_secs_f64();
        if now - *last_orb_sfx >= 0.15 {
            *last_orb_sfx = now;
            commands.trigger(crate::audio::GameplaySfxEvent::XpOrb);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PlayerExperience;

    #[test]
    fn xp_curve_scales_linearly_per_level() {
        assert_eq!(PlayerExperience::xp_required_for_level(1), 100);
        assert_eq!(PlayerExperience::xp_required_for_level(2), 150);
        assert_eq!(PlayerExperience::xp_required_for_level(3), 200);
        assert_eq!(PlayerExperience::xp_required_for_level(4), 250);
    }

    #[test]
    fn grant_xp_applies_multiplier() {
        let mut xp = PlayerExperience::default();
        let gained = xp.grant_xp(20, 1.05);
        assert_eq!(gained, 0);
        assert_eq!(xp.level, 1);
        assert_eq!(xp.skill_points, 0);
        assert_eq!(xp.xp, 21);
        assert_eq!(xp.total_xp, 21);
    }

    #[test]
    fn grant_xp_handles_multi_level_overflow() {
        let mut xp = PlayerExperience::default();
        // Lv.1 -> 2 costs 100, Lv.2 -> 3 costs 150, remainder should be 30 / 200
        let gained = xp.grant_xp(280, 1.0);
        assert_eq!(gained, 2);
        assert_eq!(xp.level, 3);
        assert_eq!(xp.skill_points, 2);
        assert_eq!(xp.xp, 30);
        assert_eq!(xp.xp_to_next, 200);
        assert_eq!(xp.total_xp, 280);
    }
}
