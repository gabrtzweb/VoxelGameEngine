use super::*;

use bevy::prelude::*;

use crate::{core::Localization, menu::MenuState};

use super::super::{GameMode, InspectorInteraction};

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update_survival_hud_ui(
    time: Res<Time>,
    (game_mode, free_cam): (Res<GameMode>, Option<Res<super::super::FreeCamState>>),
    vitals: Res<PlayerVitals>,
    menu_state: Option<Res<State<MenuState>>>,
    inspector: Option<Res<InspectorInteraction>>,
    mut rings: ResMut<VitalRingTextures>,
    mut images: ResMut<Assets<Image>>,
    mut root_q: Query<&mut Visibility, Or<(With<SurvivalHudRoot>, With<SurvivalStatusRightRoot>)>>,
    (mut hp_fill_q, mut mana_fill_q, mut stam_fill_q, mut oxy_cont_q): (
        Query<
            &mut Node,
            (
                With<HealthBarFill>,
                Without<ManaBarFill>,
                Without<StaminaBarFill>,
                Without<OxygenRingContainer>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<ManaBarFill>,
                Without<HealthBarFill>,
                Without<StaminaBarFill>,
                Without<OxygenRingContainer>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<StaminaBarFill>,
                Without<HealthBarFill>,
                Without<ManaBarFill>,
                Without<OxygenRingContainer>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<OxygenRingContainer>,
                Without<HealthBarFill>,
                Without<ManaBarFill>,
                Without<StaminaBarFill>,
            ),
        >,
    ),
    (mut hp_text_q, mut mana_text_q, mut stam_text_q): (
        Query<
            &mut Text,
            (
                With<HealthBarText>,
                Without<ManaBarText>,
                Without<StaminaBarText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<ManaBarText>,
                Without<HealthBarText>,
                Without<StaminaBarText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<StaminaBarText>,
                Without<HealthBarText>,
                Without<ManaBarText>,
            ),
        >,
    ),
    mut climate_badge_q: Query<(&HudClimateBadge, &mut BackgroundColor, &mut BorderColor)>,
    mut climate_icon_q: Query<(&HudClimateIcon, &mut ImageNode)>,
    mut last_hud: Local<(
        Option<(u32, u32)>,
        Option<(u32, u32)>,
        Option<(u32, u32)>,
        Option<ClimateBadgeKind>,
        u16,
        u16,
        u16,
    )>,
) {
    let show = matches!(*game_mode, GameMode::Survival | GameMode::Creative)
        && !free_cam.is_some_and(|fc| fc.0)
        && menu_state.is_none_or(|s| *s.get() == MenuState::None)
        && !inspector.is_some_and(|i| i.active);

    for mut vis in &mut root_q {
        let next = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *vis != next {
            *vis = next;
        }
    }

    if !show {
        return;
    }

    let hp_pct = ((vitals.health / vitals.max_health.max(1.0)) * 100.0).clamp(0.0, 100.0);
    let mana_pct = ((vitals.mana / vitals.max_mana.max(1.0)) * 100.0).clamp(0.0, 100.0);
    let stam_pct = ((vitals.stamina / vitals.max_stamina.max(1.0)) * 100.0).clamp(0.0, 100.0);
    let oxy_pct = ((vitals.oxygen / vitals.max_oxygen.max(1.0)) * 100.0).clamp(0.0, 100.0);

    let hp_q = (hp_pct * 10.0).round() as u16;
    if last_hud.4 != hp_q {
        last_hud.4 = hp_q;
        let next = percent(hp_pct);
        for mut n in &mut hp_fill_q {
            if n.width != next {
                n.width = next;
            }
        }
    }
    let mana_q = (mana_pct * 10.0).round() as u16;
    if last_hud.5 != mana_q {
        last_hud.5 = mana_q;
        let next = percent(mana_pct);
        for mut n in &mut mana_fill_q {
            if n.width != next {
                n.width = next;
            }
        }
    }
    let stam_q = (stam_pct * 10.0).round() as u16;
    if last_hud.6 != stam_q {
        last_hud.6 = stam_q;
        let next = percent(stam_pct);
        for mut n in &mut stam_fill_q {
            if n.width != next {
                n.width = next;
            }
        }
    }
    let oxy_display = if oxy_pct < 99.5 {
        Display::Flex
    } else {
        Display::None
    };
    for mut n in &mut oxy_cont_q {
        if n.display != oxy_display {
            n.display = oxy_display;
        }
    }

    // Update circular progress ring textures only when integer percentage changes
    let hunger_i = vitals.hunger.round().clamp(0.0, 100.0) as i32;
    if hunger_i != rings.last_hunger_pct {
        rings.last_hunger_pct = hunger_i;
        let rgb = if hunger_i < 25 {
            [224, 82, 54]
        } else {
            [232, 168, 52]
        };
        if let Some(mut img) = images.get_mut(&rings.hunger)
            && let Some(ref mut data) = img.data
        {
            write_ring_pixels(data, hunger_i as f32 / 100.0, rgb);
        }
    }

    let thirst_i = vitals.thirst.round().clamp(0.0, 100.0) as i32;
    if thirst_i != rings.last_thirst_pct {
        rings.last_thirst_pct = thirst_i;
        let rgb = if thirst_i < 25 {
            [214, 92, 68]
        } else {
            [64, 182, 242]
        };
        if let Some(mut img) = images.get_mut(&rings.thirst)
            && let Some(ref mut data) = img.data
        {
            write_ring_pixels(data, thirst_i as f32 / 100.0, rgb);
        }
    }

    // Update 3 circular Climate State badges below Stamina (active highlight + pulse on Cold/Heat)
    let active_climate = if vitals.temperature < 30.0 {
        ClimateBadgeKind::Cold
    } else if vitals.temperature > 70.0 {
        ClimateBadgeKind::Heat
    } else {
        ClimateBadgeKind::Neutral
    };
    if last_hud.3 != Some(active_climate) || active_climate != ClimateBadgeKind::Neutral {
        last_hud.3 = Some(active_climate);
        let elapsed = time.elapsed_secs();
        let cold_sev = ((30.0 - vitals.temperature) / 30.0).clamp(0.0, 1.0);
        let heat_sev = ((vitals.temperature - 70.0) / 30.0).clamp(0.0, 1.0);
        let cold_pulse = 0.5 + 0.5 * (elapsed * (3.2 + cold_sev * 3.8)).sin();
        let heat_pulse = 0.5 + 0.5 * (elapsed * (3.2 + heat_sev * 3.8)).sin();

        let inactive_bg = Color::srgba(0.05, 0.06, 0.09, 0.55);
        let inactive_border = BorderColor::all(Color::srgba(0.22, 0.25, 0.32, 0.50));
        for (badge, mut bg, mut border) in &mut climate_badge_q {
            if badge.0 != active_climate {
                if bg.0 != inactive_bg {
                    bg.0 = inactive_bg;
                }
                if *border != inactive_border {
                    *border = inactive_border;
                }
                continue;
            }
            match badge.0 {
                ClimateBadgeKind::Cold => {
                    bg.0 = Color::srgba(
                        0.07 + 0.10 * cold_pulse,
                        0.18 + 0.18 * cold_pulse,
                        0.28 + 0.22 * cold_pulse,
                        0.86 + 0.12 * cold_pulse,
                    );
                    *border = BorderColor::all(Color::srgba(
                        0.34 + 0.38 * cold_pulse,
                        0.78 + 0.20 * cold_pulse,
                        0.99,
                        0.76 + 0.24 * cold_pulse,
                    ));
                }
                ClimateBadgeKind::Neutral => {
                    bg.0 = Color::srgba(0.09, 0.22, 0.16, 0.90);
                    *border = BorderColor::all(Color::srgba(0.36, 0.84, 0.54, 0.95));
                }
                ClimateBadgeKind::Heat => {
                    bg.0 = Color::srgba(
                        0.28 + 0.24 * heat_pulse,
                        0.10 + 0.10 * heat_pulse,
                        0.05 + 0.04 * heat_pulse,
                        0.86 + 0.12 * heat_pulse,
                    );
                    *border = BorderColor::all(Color::srgba(
                        0.99,
                        0.42 + 0.34 * heat_pulse,
                        0.16 + 0.14 * heat_pulse,
                        0.76 + 0.24 * heat_pulse,
                    ));
                }
            }
        }

        let inactive_icon = Color::srgba(1.0, 1.0, 1.0, 0.28);
        for (icon, mut img) in &mut climate_icon_q {
            let next_col = if icon.0 != active_climate {
                inactive_icon
            } else {
                match icon.0 {
                    ClimateBadgeKind::Cold => {
                        Color::srgba(0.92, 0.98, 1.0, 0.82 + 0.18 * cold_pulse)
                    }
                    ClimateBadgeKind::Neutral => Color::WHITE,
                    ClimateBadgeKind::Heat => {
                        Color::srgba(1.0, 0.95, 0.90, 0.82 + 0.18 * heat_pulse)
                    }
                }
            };
            if img.color != next_col {
                img.color = next_col;
            }
        }
    }

    let oxy_i = oxy_pct.round().clamp(0.0, 100.0) as i32;
    if oxy_i != rings.last_oxy_pct {
        rings.last_oxy_pct = oxy_i;
        let rgb = if oxy_i < 25 {
            [238, 86, 66]
        } else {
            [82, 214, 250]
        };
        if let Some(mut img) = images.get_mut(&rings.oxygen)
            && let Some(ref mut data) = img.data
        {
            write_ring_pixels(data, oxy_i as f32 / 100.0, rgb);
        }
    }

    let hp_pair = (
        vitals.health.round() as u32,
        vitals.max_health.round() as u32,
    );
    if last_hud.0 != Some(hp_pair) {
        last_hud.0 = Some(hp_pair);
        let hp_str = format!("{} / {}", hp_pair.0, hp_pair.1);
        for mut t in &mut hp_text_q {
            if t.0 != hp_str {
                t.0 = hp_str.clone();
            }
        }
    }

    let mana_pair = (vitals.mana.round() as u32, vitals.max_mana.round() as u32);
    if last_hud.1 != Some(mana_pair) {
        last_hud.1 = Some(mana_pair);
        let mana_str = format!("{} / {}", mana_pair.0, mana_pair.1);
        for mut t in &mut mana_text_q {
            if t.0 != mana_str {
                t.0 = mana_str.clone();
            }
        }
    }

    let stam_pair = (
        vitals.stamina.round() as u32,
        vitals.max_stamina.round() as u32,
    );
    if last_hud.2 != Some(stam_pair) {
        last_hud.2 = Some(stam_pair);
        let stam_str = format!("{} / {}", stam_pair.0, stam_pair.1);
        for mut t in &mut stam_text_q {
            if t.0 != stam_str {
                t.0 = stam_str.clone();
            }
        }
    }
}

pub(super) fn format_buff_timer(secs: f32) -> String {
    let total = secs.max(0.0).ceil() as u32;
    let mins = total / 60;
    let rem = total % 60;
    format!("{mins}:{rem:02}")
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn sync_survival_buffs_hud(
    vitals: Res<PlayerVitals>,
    food_buffs: Option<Res<crate::gameplay::ActiveConsumableBuffs>>,
    icons: Option<Res<crate::gameplay::BlockIcons>>,
    loc: Option<Res<Localization>>,
    mut rested_badge_q: Query<&mut Node, With<HudRestedBadge>>,
    mut rested_text_q: Query<&mut Text, (With<HudRestedText>, Without<HudFoodBuffTimer>)>,
    mut slot_q: Query<(&HudFoodBuffSlot, &mut Node, &mut BorderColor), Without<HudRestedBadge>>,
    mut icon_q: Query<(&HudFoodBuffIcon, &mut ImageNode)>,
    mut timer_q: Query<(&HudFoodBuffTimer, &mut Text), Without<HudRestedText>>,
    mut last_rested: Local<Option<(u32, crate::core::Locale)>>,
    mut last_slot_secs: Local<[Option<u32>; 8]>,
) {
    let rested_active = vitals.rested_timer > 0.5;
    for mut node in &mut rested_badge_q {
        let next = if rested_active {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != next {
            node.display = next;
        }
    }
    if rested_active {
        let locale_key = loc
            .as_ref()
            .map_or(crate::core::Locale::EnUs, |l| l.active_locale);
        let rested_secs = vitals.rested_timer.max(0.0).ceil() as u32;
        if *last_rested != Some((rested_secs, locale_key)) {
            *last_rested = Some((rested_secs, locale_key));
            let label = loc.as_deref().map_or("Rested", |l| l.t("hud.buff.rested"));
            let rested_str = format!("{label} {}", format_buff_timer(vitals.rested_timer));
            for mut text in &mut rested_text_q {
                if text.0 != rested_str {
                    text.0 = rested_str.clone();
                }
            }
        }
    } else {
        *last_rested = None;
    }

    let active_slots = food_buffs
        .as_ref()
        .map(|b| b.slots.as_slice())
        .unwrap_or(&[]);

    for (slot_tag, mut node, mut border) in &mut slot_q {
        if let Some(active) = active_slots.get(slot_tag.0) {
            if node.display != Display::Flex {
                node.display = Display::Flex;
            }
            let border_color = match active.buff {
                crate::gameplay::ConsumableBuff::Poisoned => Color::srgba(0.90, 0.30, 0.28, 0.85),
                crate::gameplay::ConsumableBuff::MaxMana(_)
                | crate::gameplay::ConsumableBuff::ManaRegen(_) => {
                    Color::srgba(0.36, 0.66, 0.98, 0.85)
                }
                _ => Color::srgba(0.90, 0.74, 0.36, 0.72),
            };
            let next_border = BorderColor::all(border_color);
            if *border != next_border {
                *border = next_border;
            }
        } else if node.display != Display::None {
            node.display = Display::None;
        }
    }

    if let Some(ref icons) = icons {
        for (icon_tag, mut img) in &mut icon_q {
            if let Some(active) = active_slots.get(icon_tag.0) {
                let handle = icons.get(active.voxel);
                if img.image != handle {
                    img.image = handle;
                }
            }
        }
    }

    for (timer_tag, mut text) in &mut timer_q {
        if let Some(active) = active_slots.get(timer_tag.0) {
            let secs = active.remaining_secs.max(0.0).ceil() as u32;
            let cached = last_slot_secs.get_mut(timer_tag.0);
            if cached.as_ref().is_none_or(|c| **c != Some(secs)) {
                if let Some(c) = cached {
                    *c = Some(secs);
                }
                let s = format_buff_timer(active.remaining_secs);
                if text.0 != s {
                    text.0 = s;
                }
            }
        } else if let Some(c) = last_slot_secs.get_mut(timer_tag.0) {
            *c = None;
        }
    }
}

pub(super) fn update_mining_progress_bar(
    breaking: Option<Res<crate::gameplay::BlockBreakingState>>,
    mut root_q: Query<&mut Visibility, With<MiningProgressRoot>>,
    mut fill_q: Query<&mut Node, With<MiningProgressFill>>,
) {
    let progress = breaking
        .as_ref()
        .filter(|b| b.target.is_some())
        .map_or(0.0, |b| b.progress.clamp(0.0, 1.0));
    let show = progress > 0.01;

    for mut vis in &mut root_q {
        let next = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *vis != next {
            *vis = next;
        }
    }

    if show {
        for mut n in &mut fill_q {
            n.width = percent(progress * 100.0);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn update_game_mode_toast(
    time: Res<Time>,
    game_mode: Res<GameMode>,
    loc: Option<Res<Localization>>,
    menu_state: Option<Res<State<MenuState>>>,
    world_session: Option<Res<crate::world::WorldSession>>,
    diorama: Option<Res<crate::menu::diorama::MenuDioramaState>>,
    mut state: ResMut<GameModeToastState>,
    mut root_q: Query<&mut Visibility, With<GameModeToastRoot>>,
    mut pill_q: Query<(&mut BackgroundColor, &mut BorderColor), With<GameModeToastPill>>,
    mut text_q: Query<(&mut Text, &mut TextColor), With<GameModeToastText>>,
) {
    let is_playing = (world_session.as_ref().is_some_and(|s| s.is_active)
        || diorama.as_ref().is_some_and(|d| d.editing))
        && menu_state
            .as_ref()
            .is_some_and(|s| *s.get() == MenuState::None);

    if let Some(custom) = state.pending_custom_message.take() {
        state.timer = TOAST_TOTAL_SECS;
        for (mut txt, _) in &mut text_q {
            txt.0 = custom.clone();
        }
    } else if !is_playing {
        // Silently track initial/menu game-mode transitions so entering a world never triggers a toast
        state.last_mode = Some(*game_mode);
        state.timer = 0.0;
        for mut vis in &mut root_q {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
        }
        return;
    } else if state.last_mode.is_none() {
        state.last_mode = Some(*game_mode);
        return;
    } else if state.last_mode != Some(*game_mode) {
        state.last_mode = Some(*game_mode);
        state.timer = TOAST_TOTAL_SECS;

        let prefix = loc
            .as_ref()
            .map_or("Game Mode", |l| l.t("hud.gamemode.prefix"));
        let mode_name = loc
            .as_ref()
            .map_or(game_mode.label(), |l| l.t(game_mode.loc_key()));
        let msg = format!("{prefix}: {mode_name}");
        for (mut txt, _) in &mut text_q {
            txt.0 = msg.clone();
        }
    }

    if state.timer <= 0.0 {
        for mut vis in &mut root_q {
            if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
        }
        return;
    }

    state.timer = (state.timer - time.delta_secs()).max(0.0);
    let alpha = if state.timer > TOAST_FADE_SECS {
        1.0
    } else {
        (state.timer / TOAST_FADE_SECS).clamp(0.0, 1.0)
    };

    for mut vis in &mut root_q {
        *vis = Visibility::Visible;
    }
    for (mut bg, mut border) in &mut pill_q {
        bg.0 = Color::srgba(0.045, 0.04, 0.065, 0.90 * alpha);
        *border = BorderColor {
            left: Color::srgba(0.78, 0.18, 0.24, 0.95 * alpha),
            right: Color::srgba(0.78, 0.18, 0.24, 0.95 * alpha),
            top: Color::srgba(0.54, 0.56, 0.64, 0.80 * alpha),
            bottom: Color::srgba(0.54, 0.56, 0.64, 0.80 * alpha),
        };
    }
    for (_, mut col) in &mut text_q {
        col.0 = Color::srgba(0.95, 0.96, 0.98, alpha);
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn sync_survival_hud_scale(
    mut applied: Local<bool>,
    (mut root_q, mut right_root_q, mut portrait_q, mut portrait_inner_q, mut status_sq_q): (
        Query<
            &mut Node,
            (
                With<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<SurvivalStatusRightRoot>,
                Without<SurvivalHudRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<HudPortraitBox>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<HudPortraitViewport>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<HudStatusSquare>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
    ),
    (mut ring_col_q, mut ring_box_q, mut ring_icon_q): (
        Query<
            &mut Node,
            (
                With<HudRingColumn>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<HudRingBox>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<HudRingIcon>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
    ),
    (mut hp_track_q, mut mana_track_q, mut stam_track_q): (
        Query<
            &mut Node,
            (
                With<HudHealthTrack>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<HudManaTrack>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<HudStaminaTrack>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
    ),
    (mut climate_row_q, mut climate_badge_q, mut climate_icon_q): (
        Query<
            &mut Node,
            (
                With<HudClimateRow>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateBadge>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<HudClimateBadge>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateIcon>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<HudClimateIcon>,
                Without<SurvivalHudRoot>,
                Without<SurvivalStatusRightRoot>,
                Without<HudPortraitBox>,
                Without<HudPortraitViewport>,
                Without<HudStatusSquare>,
                Without<HudRingColumn>,
                Without<HudRingBox>,
                Without<HudRingIcon>,
                Without<HudHealthTrack>,
                Without<HudManaTrack>,
                Without<HudStaminaTrack>,
                Without<HudClimateRow>,
                Without<HudClimateBadge>,
            ),
        >,
    ),
    (mut hp_font_q, mut mana_font_q, mut stam_font_q): (
        Query<
            &mut TextFont,
            (
                With<HealthBarText>,
                Without<ManaBarText>,
                Without<StaminaBarText>,
            ),
        >,
        Query<
            &mut TextFont,
            (
                With<ManaBarText>,
                Without<HealthBarText>,
                Without<StaminaBarText>,
            ),
        >,
        Query<
            &mut TextFont,
            (
                With<StaminaBarText>,
                Without<HealthBarText>,
                Without<ManaBarText>,
            ),
        >,
    ),
) {
    if *applied || root_q.is_empty() {
        return;
    }
    *applied = true;

    let factor = 0.75;

    for mut n in &mut root_q {
        n.left = px(BASE_HUD_LEFT * factor);
        n.bottom = px(BASE_HUD_BOTTOM * factor);
    }
    for mut n in &mut right_root_q {
        n.right = px(BASE_HUD_RIGHT * factor);
        n.bottom = px(BASE_HUD_BOTTOM * factor);
        n.row_gap = px(8.0 * factor);
    }
    for mut n in &mut portrait_q {
        n.width = px(BASE_PORTRAIT_SIZE * factor);
        n.height = px(BASE_PORTRAIT_SIZE * factor);
    }
    for mut n in &mut portrait_inner_q {
        n.width = px(BASE_PORTRAIT_INNER * factor);
        n.height = px(BASE_PORTRAIT_INNER * factor);
    }
    for mut n in &mut status_sq_q {
        n.width = px(BASE_STATUS_SQ_SIZE * factor);
        n.height = px(BASE_STATUS_SQ_SIZE * factor);
    }
    for mut n in &mut ring_col_q {
        n.column_gap = px(8.0 * factor);
    }
    for mut n in &mut ring_box_q {
        n.width = px(BASE_RING_DISPLAY_SIZE * factor);
        n.height = px(BASE_RING_DISPLAY_SIZE * factor);
    }
    for mut n in &mut ring_icon_q {
        n.width = px(BASE_RING_ICON_SIZE * factor);
        n.height = px(BASE_RING_ICON_SIZE * factor);
    }
    for mut n in &mut hp_track_q {
        n.width = px(BASE_HEALTH_WIDTH * factor);
        n.height = px(BASE_HEALTH_HEIGHT * factor);
    }
    for mut n in &mut mana_track_q {
        n.width = px(BASE_MANA_WIDTH * factor);
        n.height = px(BASE_MANA_HEIGHT * factor);
    }
    for mut n in &mut stam_track_q {
        n.width = px(BASE_STAMINA_WIDTH * factor);
        n.height = px(BASE_STAMINA_HEIGHT * factor);
    }
    for mut n in &mut climate_row_q {
        n.column_gap = px(8.0 * factor);
    }
    let badge_size = BASE_CLIMATE_BADGE_SIZE * factor;
    for mut n in &mut climate_badge_q {
        n.width = px(badge_size);
        n.height = px(badge_size);
        n.border_radius = BorderRadius::all(px(badge_size * 0.5));
    }
    for mut n in &mut climate_icon_q {
        n.width = px(BASE_CLIMATE_ICON_SIZE * factor);
        n.height = px(BASE_CLIMATE_ICON_SIZE * factor);
    }
    for mut tf in &mut hp_font_q {
        tf.font_size = FontSize::Px((18.0 * factor).max(12.0));
    }
    for mut tf in &mut mana_font_q {
        tf.font_size = FontSize::Px((15.5 * factor).max(11.0));
    }
    for mut tf in &mut stam_font_q {
        tf.font_size = FontSize::Px((15.5 * factor).max(11.0));
    }
}
