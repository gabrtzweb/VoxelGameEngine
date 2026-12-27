use super::*;
use std::collections::HashSet;

use bevy::{
    input::mouse::AccumulatedMouseScroll,
    picking::{Pickable, hover::Hovered},
    prelude::*,
    ui_widgets::Button,
};

use crate::{
    core::{AppFont, Localization, text_shadow_default},
    environment::{EnvironmentState, weather::WeatherManager},
    generation::BiomeType,
    world::WorldSession,
};

use super::super::{MenuState, theme::palette};

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn handle_journal_hub_interactions(
    mouse: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    asset_server: Option<Res<AssetServer>>,
    loc: Option<Res<Localization>>,
    mut search: ResMut<JournalSearchQuery>,
    mut journal_view: ResMut<JournalView>,
    mut active_tab: ResMut<JournalTab>,
    cards_q: Query<(&Hovered, &JournalHubCard, &Children), With<Button>>,
    mut card_bg_q: Query<&mut ImageNode, (With<JournalHubCardBg>, Without<JournalHubCardFrame>)>,
    mut card_frame_q: Query<&mut ImageNode, (With<JournalHubCardFrame>, Without<JournalHubCardBg>)>,
    mut card_title_q: Query<&mut TextColor, With<JournalHubCardTitle>>,
    (back_q, mut stats_btn_q): (
        Query<&Hovered, (With<JournalBackButton>, With<Button>)>,
        Query<(&Hovered, &mut BorderColor), (With<JournalStatsSidebarBtn>, With<Button>)>,
    ),
    (mut hub_cont_q, mut detail_cont_q, mut subhdr_q, mut detail_title_q, mut subtab_rows_q): (
        Query<
            &mut Node,
            (
                With<JournalHubContainer>,
                Without<JournalDetailContainer>,
                Without<JournalDetailSubHeader>,
                Without<JournalSubTabRow>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<JournalDetailContainer>,
                Without<JournalHubContainer>,
                Without<JournalDetailSubHeader>,
                Without<JournalSubTabRow>,
            ),
        >,
        Query<
            &mut Node,
            (
                With<JournalDetailSubHeader>,
                Without<JournalHubContainer>,
                Without<JournalDetailContainer>,
                Without<JournalSubTabRow>,
            ),
        >,
        Query<&mut Text, With<JournalDetailTitle>>,
        Query<
            (&JournalSubTabRow, &mut Node),
            (
                Without<JournalHubContainer>,
                Without<JournalDetailContainer>,
                Without<JournalDetailSubHeader>,
            ),
        >,
    ),
) {
    let clicked = mouse.just_pressed(MouseButton::Left);
    let frames = asset_server.as_ref().map(|a| {
        (
            a.load("textures/interfaces/journal/card_frame_idle.png"),
            a.load("textures/interfaces/journal/card_frame_hover.png"),
        )
    });

    // Hover feedback & click navigation on the 4 clickable floating Hub cards
    for (hovered, card, children) in &cards_q {
        let is_lit = hovered.get();
        let target_bg = if is_lit {
            Color::WHITE
        } else {
            Color::srgba(0.84, 0.84, 0.88, 1.0)
        };
        let target_title = if is_lit {
            palette::TEXT_SILVER_BRIGHT
        } else {
            palette::TEXT_PRIMARY
        };
        let target_frame = frames
            .as_ref()
            .map(|(idle, hover)| if is_lit { hover } else { idle });

        for child in children.iter() {
            if let Ok(mut img) = card_bg_q.get_mut(child)
                && img.color != target_bg
            {
                img.color = target_bg;
            }
            if let Some(tf) = target_frame
                && let Ok(mut img) = card_frame_q.get_mut(child)
                && img.image != *tf
            {
                img.image = tf.clone();
            }
            if let Ok(mut tc) = card_title_q.get_mut(child)
                && tc.0 != target_title
            {
                tc.0 = target_title;
            }
        }

        if clicked && is_lit && *journal_view == JournalView::Hub {
            *journal_view = JournalView::Detail(card.0);
            *active_tab = card.0.tabs()[0];
            search.query.clear();
            search.is_focused = false;
        }
    }

    // Left sidebar clickable Statistics banner card
    let stats_active = *journal_view == JournalView::Detail(JournalHubCategory::Statistics);
    for (hovered, mut border) in &mut stats_btn_q {
        let next_border = BorderColor::all(if stats_active {
            palette::CRIMSON_BORDER
        } else if hovered.get() {
            palette::SILVER_BORDER_BRIGHT
        } else {
            palette::PANEL_BORDER_SUBTLE
        });
        if *border != next_border {
            *border = next_border;
        }
        if clicked && hovered.get() {
            if stats_active {
                *journal_view = JournalView::Hub;
            } else {
                *journal_view = JournalView::Detail(JournalHubCategory::Statistics);
                *active_tab = JournalTab::Statistics;
            }
            search.query.clear();
            search.is_focused = false;
        }
    }

    // Back button or Backspace returns from Detail to the 6-card Hub
    let back_clicked = clicked && back_q.iter().any(|h| h.get());
    let back_key = !search.is_focused && keyboard.just_pressed(KeyCode::Backspace);
    if matches!(*journal_view, JournalView::Detail(_)) && (back_clicked || back_key) {
        *journal_view = JournalView::Hub;
        search.query.clear();
        search.is_focused = false;
    }

    if !journal_view.is_changed() {
        return;
    }

    match *journal_view {
        JournalView::Hub => {
            for mut n in &mut hub_cont_q {
                n.display = Display::Flex;
            }
            for mut n in &mut detail_cont_q {
                n.display = Display::None;
            }
            for mut n in &mut subhdr_q {
                n.display = Display::None;
            }
        }
        JournalView::Detail(cat) => {
            for mut n in &mut hub_cont_q {
                n.display = Display::None;
            }
            for mut n in &mut detail_cont_q {
                n.display = Display::Flex;
            }
            for mut n in &mut subhdr_q {
                n.display = Display::Flex;
            }
            let (title_key, fallback) = cat.title_key();
            let title_str = loc
                .as_ref()
                .map_or_else(|| fallback.to_string(), |l| l.t(title_key).to_string())
                .to_uppercase();
            for mut t in &mut detail_title_q {
                if t.0 != title_str {
                    t.0 = title_str.clone();
                }
            }
            for (row, mut n) in &mut subtab_rows_q {
                n.display = if row.0 == cat && cat.tabs().len() > 1 {
                    Display::Flex
                } else {
                    Display::None
                };
            }
        }
    }
}

pub(super) fn handle_journal_nav_clicks(
    journal_view: Res<JournalView>,
    query: Query<(&Hovered, &JournalNavButton), With<Button>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut active_tab: ResMut<JournalTab>,
) {
    if !matches!(*journal_view, JournalView::Detail(_)) || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    for (hovered, nav_btn) in &query {
        if hovered.get() {
            *active_tab = nav_btn.0;
        }
    }
}

pub(super) fn handle_journal_stats_scope_toggle(
    active_tab: Res<JournalTab>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut scope: ResMut<JournalStatsScope>,
    mut btns_q: Query<
        (
            &Hovered,
            &JournalStatsScopeBtn,
            &mut BackgroundColor,
            &mut BorderColor,
            &Children,
        ),
        With<Button>,
    >,
    mut text_color_q: Query<&mut TextColor>,
    mut stat_val_q: Query<(&JournalStatValue, &mut Text)>,
) {
    if *active_tab != JournalTab::Statistics {
        return;
    }
    if mouse.just_pressed(MouseButton::Left) {
        for (hovered, btn, _, _, _) in &btns_q {
            if hovered.get() && *scope != btn.0 {
                *scope = btn.0;
            }
        }
    }
    if !scope.is_changed() {
        return;
    }
    for (_, btn, mut bg, mut border, children) in &mut btns_q {
        let is_active = btn.0 == *scope;
        *bg = BackgroundColor(if is_active {
            palette::SLOT_SELECTED_BG
        } else {
            Color::NONE
        });
        *border = BorderColor::all(if is_active {
            palette::CRIMSON_BORDER
        } else {
            Color::NONE
        });
        for child in children.iter() {
            if let Ok(mut tc) = text_color_q.get_mut(child) {
                tc.0 = if is_active {
                    palette::TEXT_SILVER_BRIGHT
                } else {
                    palette::TEXT_MUTED
                };
            }
        }
    }
    for (val, mut text) in &mut stat_val_q {
        let target = match *scope {
            JournalStatsScope::ThisWorld => &val.world_val,
            JournalStatsScope::CharacterTotal => &val.character_val,
        };
        if text.0 != *target {
            text.0 = target.clone();
        }
    }
}

pub(super) fn update_journal_tab_view(
    active_tab: Res<JournalTab>,
    nav_query: Query<(&JournalNavButton, &Hovered, &Children)>,
    mut labels_query: Query<&mut TextColor, With<JournalSubTabLabel>>,
    mut underlines_query: Query<&mut Visibility, With<JournalSubTabUnderline>>,
    mut sections_query: Query<(&JournalSection, &mut Node)>,
) {
    for (nav_btn, hovered, children) in &nav_query {
        let is_active = nav_btn.0 == *active_tab;
        for child in children.iter() {
            if let Ok(mut color) = labels_query.get_mut(child) {
                let next_color = if is_active {
                    palette::TEXT_ACCENT
                } else if hovered.get() {
                    palette::TEXT_PRIMARY
                } else {
                    palette::TEXT_MUTED
                };
                if color.0 != next_color {
                    color.0 = next_color;
                }
            }
            if let Ok(mut vis) = underlines_query.get_mut(child) {
                let next_vis = if is_active {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                if *vis != next_vis {
                    *vis = next_vis;
                }
            }
        }
    }

    if !active_tab.is_changed() {
        return;
    }

    let active_hub = active_tab.hub_category();
    for (sec, mut node) in &mut sections_query {
        let next = if sec.0 == active_hub {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != next {
            node.display = next;
        }
    }
}

pub(super) fn handle_journal_scroll_and_scrollbar(
    active_tab: Res<JournalTab>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    mut drag: ResMut<JournalScrollDrag>,
    mut scroll_q: Query<(&mut ScrollPosition, &ComputedNode), With<JournalScrollArea>>,
    mut track_q: Query<
        (&Hovered, &ComputedNode, &UiGlobalTransform, &mut Visibility),
        (With<JournalScrollbarTrack>, Without<JournalScrollbarThumb>),
    >,
    mut thumb_q: Query<
        (&Hovered, &mut Node, &mut BackgroundColor),
        (With<JournalScrollbarThumb>, Without<JournalScrollbarTrack>),
    >,
) {
    let Ok((mut scroll_pos, scroll_node)) = scroll_q.single_mut() else {
        return;
    };

    if active_tab.is_changed() {
        scroll_pos.y = 0.0;
        drag.dragging = false;
    }

    let inv_scale = scroll_node.inverse_scale_factor();
    let viewport_h = scroll_node.size().y * inv_scale;
    let content_h = scroll_node.content_size().y * inv_scale;
    let max_scroll = (content_h - viewport_h).max(0.0);

    if max_scroll > 1.0 && mouse_scroll.delta.y.abs() > 0.001 {
        let step = match mouse_scroll.unit {
            bevy::input::mouse::MouseScrollUnit::Line => 48.0,
            bevy::input::mouse::MouseScrollUnit::Pixel => 1.0,
        };
        scroll_pos.y = (scroll_pos.y - mouse_scroll.delta.y * step).clamp(0.0, max_scroll);
    } else if max_scroll <= 1.0 {
        scroll_pos.y = 0.0;
    }

    if let Ok((track_hovered, track_node, track_tf, mut track_vis)) = track_q.single_mut() {
        if max_scroll <= 1.0 {
            *track_vis = Visibility::Hidden;
            drag.dragging = false;
            return;
        }
        *track_vis = Visibility::Visible;

        let track_inv = track_node.inverse_scale_factor();
        let pad_v = 12.0;
        let track_h = (track_node.size().y * track_inv - pad_v * 2.0).max(20.0);
        let thumb_h = ((viewport_h / content_h.max(1.0)) * track_h).clamp(32.0, track_h);
        let usable_h = (track_h - thumb_h).max(1.0);

        let thumb_hovered = thumb_q.single().is_ok_and(|(h, _, _)| h.get());

        if mouse.just_pressed(MouseButton::Left) && (track_hovered.get() || thumb_hovered) {
            drag.dragging = true;
        }
        if !mouse.pressed(MouseButton::Left) {
            drag.dragging = false;
        }

        if drag.dragging
            && let Ok(win) = windows.single()
            && let Some(cursor_pos) = win.cursor_position()
        {
            let track_center_y = track_tf.translation.y * track_inv;
            let track_top = track_center_y - (track_node.size().y * track_inv) * 0.5 + pad_v;
            let ratio = ((cursor_pos.y - track_top - thumb_h * 0.5) / usable_h).clamp(0.0, 1.0);
            scroll_pos.y = ratio * max_scroll;
        }

        scroll_pos.y = scroll_pos.y.clamp(0.0, max_scroll);
        let ratio = (scroll_pos.y / max_scroll).clamp(0.0, 1.0);
        let thumb_top = pad_v + ratio * usable_h;

        if let Ok((hovered, mut thumb_node, mut thumb_bg)) = thumb_q.single_mut() {
            thumb_node.height = px(thumb_h);
            thumb_node.top = px(thumb_top);
            thumb_bg.0 = if drag.dragging || hovered.get() {
                palette::TEXT_ACCENT
            } else {
                Color::srgba(0.55, 0.60, 0.70, 0.70)
            };
        }
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn update_journal_tooltip(
    journal_view: Res<JournalView>,
    active_tab: Res<JournalTab>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    ui_scale: Option<Res<UiScale>>,
    mut cards_q: Query<
        (
            &Hovered,
            &JournalSearchableCard,
            &JournalCardTooltip,
            &mut BorderColor,
        ),
        (Without<JournalTooltipBox>, Without<JournalSearchBox>),
    >,
    mut tip_box_q: Query<
        (&mut Node, &mut Visibility, &ComputedNode),
        (With<JournalTooltipBox>, Without<JournalSearchableCard>),
    >,
    mut tip_text_q: Query<
        &mut Text,
        (
            With<JournalTooltipText>,
            Without<JournalTooltipBox>,
            Without<JournalSearchableCard>,
        ),
    >,
) {
    if *journal_view == JournalView::Hub {
        if let Ok((_, mut box_vis, _)) = tip_box_q.single_mut()
            && *box_vis != Visibility::Hidden
        {
            *box_vis = Visibility::Hidden;
        }
        return;
    }

    let mut hovered_text: Option<String> = None;

    let active_hub = active_tab.hub_category();
    for (hovered, card, tip, mut border) in &mut cards_q {
        let is_active_hover =
            card.hub == active_hub && active_tab.matches_group(card.subtab) && hovered.get();
        let next_border = BorderColor::all(if is_active_hover {
            palette::ACCENT_LINE
        } else {
            tip.base_border
        });
        if *border != next_border {
            *border = next_border;
        }
        if is_active_hover && hovered_text.is_none() {
            hovered_text = Some(tip.text.clone());
        }
    }

    let Ok((mut box_node, mut box_vis, tip_computed)) = tip_box_q.single_mut() else {
        return;
    };
    let Ok(mut text) = tip_text_q.single_mut() else {
        return;
    };

    if let (Some(label), Ok(window)) = (hovered_text, windows.single())
        && let Some(cursor_pos) = window.cursor_position()
    {
        let scale = ui_scale.map_or(1.0, |s| s.0).max(0.01);
        let view_w = window.width() / scale;
        let view_h = window.height() / scale;
        let cursor_x = cursor_pos.x / scale;
        let local_y = cursor_pos.y / scale - crate::menu::menu_bar::MENU_BAR_HEIGHT;

        if text.0 != label {
            text.0 = label;
        }

        let tip_inv = tip_computed.inverse_scale_factor();
        let tip_w = (tip_computed.size().x * tip_inv).max(160.0);
        let tip_h = (tip_computed.size().y * tip_inv).max(36.0);

        let mut left = cursor_x + 16.0;
        if left + tip_w > view_w - 12.0 {
            left = (cursor_x - tip_w - 14.0).max(8.0);
        }
        let max_top = (view_h - crate::menu::menu_bar::MENU_BAR_HEIGHT - tip_h - 12.0).max(8.0);
        let top = (local_y - 12.0).clamp(8.0, max_top);

        let next_left = px(left);
        let next_top = px(top);
        if box_node.left != next_left {
            box_node.left = next_left;
        }
        if box_node.top != next_top {
            box_node.top = next_top;
        }
        if *box_vis != Visibility::Visible {
            *box_vis = Visibility::Visible;
        }
    } else if *box_vis != Visibility::Hidden {
        *box_vis = Visibility::Hidden;
    }
}

pub(super) fn handle_journal_search_input(
    active_tab: Res<JournalTab>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut key_events: MessageReader<bevy::input::keyboard::KeyboardInput>,
    mut search: ResMut<JournalSearchQuery>,
    loc: Option<Res<Localization>>,
    mut boxes_q: Query<(&Hovered, &JournalSearchBox, &mut BorderColor), With<Button>>,
    mut texts_q: Query<(&JournalSearchText, &mut Text, &mut TextColor)>,
) {
    if active_tab.is_changed() {
        search.query.clear();
        search.is_focused = false;
        search.cursor = 0;
    }

    let active_hub = active_tab.hub_category();
    if mouse.just_pressed(MouseButton::Left) {
        let mut clicked_box = false;
        for (hovered, box_tab, _) in &boxes_q {
            if box_tab.0 == active_hub && hovered.get() {
                clicked_box = true;
                break;
            }
        }
        if clicked_box && !search.is_focused {
            search.cursor = search.query.chars().count();
        }
        search.is_focused = clicked_box;
    }

    if search.is_focused {
        let mut cursor = search.cursor;
        for ev in key_events.read() {
            match crate::menu::text_input::apply_keyboard_input_with_cursor(
                ev,
                &mut search.query,
                &mut cursor,
                28,
                false,
            ) {
                crate::menu::text_input::TextInputOutcome::Submitted
                | crate::menu::text_input::TextInputOutcome::Cancelled => {
                    search.is_focused = false;
                }
                _ => {}
            }
        }
        search.cursor = cursor;
    } else {
        key_events.clear();
    }

    if search.is_changed() || active_tab.is_changed() {
        let placeholder = loc.as_deref().map_or("Search compendium...", |l| {
            l.t("journal.search.placeholder")
        });
        for (_, box_tab, mut border) in &mut boxes_q {
            let active_focus = search.is_focused && box_tab.0 == active_hub;
            *border = BorderColor::all(if active_focus {
                palette::ACCENT_LINE
            } else {
                palette::PANEL_BORDER_SUBTLE
            });
        }
        let (display_text, is_placeholder) = crate::menu::text_input::format_text_input_display(
            &search.query,
            search.cursor,
            search.is_focused,
            placeholder,
        );
        for (txt_tab, mut text, mut color) in &mut texts_q {
            if txt_tab.0 != active_hub {
                continue;
            }
            text.0 = display_text.clone();
            color.0 = if is_placeholder {
                Color::srgba(0.60, 0.64, 0.72, 0.60)
            } else {
                palette::TEXT_PRIMARY
            };
        }
    }
}

pub(super) fn apply_journal_search_filter(
    active_tab: Res<JournalTab>,
    search: Res<JournalSearchQuery>,
    mut cards_q: Query<(&JournalSearchableCard, &mut Node), Without<JournalCategoryContainer>>,
    mut cats_q: Query<
        (Entity, &JournalCategoryContainer, &mut Node),
        Without<JournalSearchableCard>,
    >,
) {
    if !search.is_changed() && !active_tab.is_changed() {
        return;
    }
    let active_hub = active_tab.hub_category();
    let q_norm = normalize_journal_search(search.query.trim());
    let mut visible_cats: HashSet<Entity> = HashSet::new();
    let mut cats_with_cards: HashSet<Entity> = HashSet::new();

    for (card, mut node) in &mut cards_q {
        if card.hub != active_hub {
            continue;
        }
        cats_with_cards.insert(card.cat_entity);
        let tab_match = active_tab.matches_group(card.subtab);
        let matches = tab_match && (q_norm.is_empty() || card.norm_name.contains(&q_norm));
        node.display = if matches {
            visible_cats.insert(card.cat_entity);
            Display::Flex
        } else {
            Display::None
        };
    }

    for (cat_entity, cat, mut node) in &mut cats_q {
        if cat.hub != active_hub {
            continue;
        }
        let tab_match = active_tab.matches_group(cat.subtab);
        let is_placeholder = !cats_with_cards.contains(&cat_entity);
        let show = tab_match
            && if is_placeholder {
                q_norm.is_empty()
            } else {
                q_norm.is_empty() || visible_cats.contains(&cat_entity)
            };
        node.display = if show { Display::Flex } else { Display::None };
    }
}

pub(super) fn almanac_bg_path(
    hour: u32,
    weather: crate::environment::weather::WeatherType,
) -> &'static str {
    use crate::environment::weather::WeatherType;
    if matches!(weather, WeatherType::Snow | WeatherType::Blizzard) {
        "textures/interfaces/journal/sidebar_almanac_snow.png"
    } else if (7..17).contains(&hour) {
        "textures/interfaces/journal/sidebar_almanac_day.png"
    } else if (5..7).contains(&hour) || (17..20).contains(&hour) {
        "textures/interfaces/journal/sidebar_almanac_dusk.png"
    } else {
        "textures/interfaces/journal/sidebar_almanac_night.png"
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update_journal_almanac(
    env_state: Option<Res<EnvironmentState>>,
    weather: Option<Res<WeatherManager>>,
    loc: Option<Res<Localization>>,
    asset_server: Res<AssetServer>,
    mut season_q: Query<
        &mut Text,
        (
            With<JournalSeasonText>,
            Without<JournalDayText>,
            Without<JournalTimeText>,
            Without<JournalWeatherText>,
        ),
    >,
    mut day_q: Query<
        &mut Text,
        (
            With<JournalDayText>,
            Without<JournalSeasonText>,
            Without<JournalTimeText>,
            Without<JournalWeatherText>,
        ),
    >,
    mut time_q: Query<
        &mut Text,
        (
            With<JournalTimeText>,
            Without<JournalSeasonText>,
            Without<JournalDayText>,
            Without<JournalWeatherText>,
        ),
    >,
    mut weather_q: Query<
        &mut Text,
        (
            With<JournalWeatherText>,
            Without<JournalSeasonText>,
            Without<JournalDayText>,
            Without<JournalTimeText>,
        ),
    >,
    mut time_icon_q: Query<
        &mut ImageNode,
        (
            With<JournalTimeIcon>,
            Without<JournalWeatherIcon>,
            Without<JournalAlmanacBg>,
        ),
    >,
    mut weather_icon_q: Query<
        &mut ImageNode,
        (
            With<JournalWeatherIcon>,
            Without<JournalTimeIcon>,
            Without<JournalAlmanacBg>,
        ),
    >,
    mut almanac_bg_q: Query<
        &mut ImageNode,
        (
            With<JournalAlmanacBg>,
            Without<JournalTimeIcon>,
            Without<JournalWeatherIcon>,
        ),
    >,
    mut last_env: Local<Option<(u32, u32, u32, crate::core::Locale)>>,
    mut last_weather: Local<
        Option<(
            crate::environment::weather::WeatherType,
            crate::core::Locale,
        )>,
    >,
    mut last_bg: Local<Option<&'static str>>,
) {
    let locale_key = loc
        .as_ref()
        .map_or(crate::core::Locale::EnUs, |l| l.active_locale);
    let mut cur_hour = 8u32;
    if let Some(ref env) = env_state {
        let day_num = env.day_count;
        let (hour, minute) = crate::environment::time::clock_hour_minute(env.time_of_day);
        cur_hour = hour;
        if *last_env != Some((day_num, hour, minute, locale_key)) {
            *last_env = Some((day_num, hour, minute, locale_key));
            let season_name = loc.as_ref().map_or("SPRING".to_string(), |l| {
                l.t(season_loc_key(day_num)).to_uppercase()
            });
            let day_lbl = loc.as_ref().map_or("Day", |l| l.t("journal.day"));
            let time_str = format!("{:02}:{:02}", hour, minute);
            let day_str = format!("{day_lbl} {day_num}");

            for mut t in &mut season_q {
                if t.0 != season_name {
                    t.0 = season_name.clone();
                }
            }
            for mut t in &mut day_q {
                if t.0 != day_str {
                    t.0 = day_str.clone();
                }
            }
            for mut t in &mut time_q {
                if t.0 != time_str {
                    t.0 = time_str.clone();
                }
            }
            let icon_handle = asset_server.load(crate::environment::time::time_icon_for_hour(hour));
            for mut img in &mut time_icon_q {
                if img.image != icon_handle {
                    img.image = icon_handle.clone();
                }
            }
        }
    }

    let cur_weather = weather
        .as_ref()
        .map_or(crate::environment::weather::WeatherType::Clear, |w| {
            w.current
        });
    if let Some(ref w) = weather
        && *last_weather != Some((w.current, locale_key))
    {
        *last_weather = Some((w.current, locale_key));
        let weather_debug = format!("{:?}", w.current);
        let weather_str = loc.as_ref().map_or_else(
            || weather_debug.clone(),
            |l| l.t(weather_loc_key(&weather_debug)).to_string(),
        );
        for mut t in &mut weather_q {
            if t.0 != weather_str {
                t.0 = weather_str.clone();
            }
        }
        let icon_handle = asset_server.load(w.current.icon_path());
        for mut img in &mut weather_icon_q {
            if img.image != icon_handle {
                img.image = icon_handle.clone();
            }
        }
    }

    let bg_path = almanac_bg_path(cur_hour, cur_weather);
    if *last_bg != Some(bg_path) {
        *last_bg = Some(bg_path);
        let bg_handle = asset_server.load(bg_path);
        for mut img in &mut almanac_bg_q {
            if img.image != bg_handle {
                img.image = bg_handle.clone();
            }
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update_biome_discovery_banner(
    mut commands: Commands,
    time: Res<Time>,
    kit: Res<crate::menu::theme::DarkFantasyUiKit>,
    menu_state: Option<Res<State<MenuState>>>,
    world_session: Option<Res<WorldSession>>,
    loc: Option<Res<Localization>>,
    app_font: Option<Res<AppFont>>,
    progress: Res<JournalProgress>,
    mut banner: ResMut<BiomeDiscoveryBannerState>,
    mut grace_timer: Local<f32>,
    mut needs_spawn_delay: Local<bool>,
    mut root_q: Query<
        &mut Node,
        (
            With<BiomeDiscoveryBannerRoot>,
            Without<BiomeDiscoveryBannerDivider>,
        ),
    >,
    mut div_q: Query<&mut ImageNode, With<BiomeDiscoveryBannerDivider>>,
    mut eyebrow_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<BiomeDiscoveryBannerEyebrow>,
            Without<BiomeDiscoveryBannerTitle>,
            Without<BiomeDiscoveryBannerCount>,
        ),
    >,
    mut title_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<BiomeDiscoveryBannerTitle>,
            Without<BiomeDiscoveryBannerEyebrow>,
            Without<BiomeDiscoveryBannerCount>,
        ),
    >,
    mut count_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<BiomeDiscoveryBannerCount>,
            Without<BiomeDiscoveryBannerEyebrow>,
            Without<BiomeDiscoveryBannerTitle>,
        ),
    >,
) {
    let session_active = world_session.as_ref().is_some_and(|s| s.is_active);
    let in_loading = menu_state
        .as_ref()
        .is_some_and(|s| *s.get() == MenuState::Loading);
    if !session_active || in_loading {
        *needs_spawn_delay = true;
        *grace_timer = 0.0;
    }

    let is_playing = session_active
        && menu_state
            .as_ref()
            .is_some_and(|s| *s.get() == MenuState::None);

    if root_q.is_empty() {
        *needs_spawn_delay = true;
        let font = app_font.map(|f| f.source());
        let mk = |sz: f32| {
            let mut tf = TextFont {
                font_size: FontSize::Px(sz),
                ..default()
            };
            if let Some(ref f) = font {
                tf.font = f.clone();
            }
            tf
        };
        commands
            .spawn((
                BiomeDiscoveryBannerRoot,
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    right: px(0.0),
                    top: px(0.0),
                    bottom: px(0.0),
                    display: Display::None,
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: px(4.0),
                    ..default()
                },
                ZIndex(210),
            ))
            .with_children(|p| {
                p.spawn((
                    BiomeDiscoveryBannerEyebrow,
                    Pickable::IGNORE,
                    Text::new(""),
                    mk(14.0),
                    TextColor(Color::srgba(0.90, 0.27, 0.32, 0.0)),
                    text_shadow_default(),
                ));
                p.spawn((
                    BiomeDiscoveryBannerTitle,
                    Pickable::IGNORE,
                    Text::new(""),
                    mk(38.0),
                    TextColor(Color::srgba(0.95, 0.96, 0.98, 0.0)),
                    text_shadow_default(),
                ));
                crate::menu::theme::spawn_divider_h_tagged(
                    p,
                    &kit,
                    px(340.0),
                    UiRect::vertical(px(2.0)),
                    Color::srgba(1.0, 1.0, 1.0, 0.0),
                    BiomeDiscoveryBannerDivider,
                );
                p.spawn((
                    BiomeDiscoveryBannerCount,
                    Pickable::IGNORE,
                    Text::new(""),
                    mk(15.0),
                    TextColor(Color::srgba(0.76, 0.78, 0.84, 0.0)),
                    text_shadow_default(),
                ));
            });
        return;
    }

    if !is_playing {
        for mut node in &mut root_q {
            node.display = Display::None;
        }
        return;
    }

    if *needs_spawn_delay {
        *needs_spawn_delay = false;
        *grace_timer = 3.5;
    }

    if *grace_timer > 0.0 {
        *grace_timer = (*grace_timer - time.delta_secs()).max(0.0);
        for mut node in &mut root_q {
            node.display = Display::None;
        }
        return;
    }

    const FADE_IN: f32 = 0.45;
    const HOLD_END: f32 = 3.25;
    const TOTAL_DUR: f32 = 4.10;

    if banner.active.is_none()
        && let Some(next_b) = banner.pending.take()
    {
        banner.active = Some((next_b, 0.0));
    }

    let Some((biome, mut elapsed)) = banner.active else {
        for mut node in &mut root_q {
            node.display = Display::None;
        }
        return;
    };

    elapsed += time.delta_secs();
    if elapsed >= TOTAL_DUR {
        banner.active = banner.pending.take().map(|b| (b, 0.0));
        for mut node in &mut root_q {
            node.display = Display::None;
        }
        return;
    }
    banner.active = Some((biome, elapsed));

    let alpha = if elapsed < FADE_IN {
        (elapsed / FADE_IN).clamp(0.0, 1.0)
    } else if elapsed <= HOLD_END {
        1.0
    } else {
        (1.0 - (elapsed - HOLD_END) / (TOTAL_DUR - HOLD_END)).clamp(0.0, 1.0)
    };

    let eyebrow_txt = loc
        .as_ref()
        .map_or("NEW BIOME DISCOVERED", |l| l.t("hud.biome_discovered"));
    let biome_name = loc.as_ref().map_or_else(
        || biome.name().to_string(),
        |l| l.t(biome.translation_key()).to_string(),
    );
    let count_txt = format!(
        "{} / {}",
        progress.discovered_biomes.len(),
        BiomeType::ALL.len()
    );

    for mut node in &mut root_q {
        node.display = Display::Flex;
    }
    for mut img in &mut div_q {
        img.color = Color::srgba(1.0, 1.0, 1.0, alpha);
    }
    for (mut txt, mut col) in &mut eyebrow_q {
        if txt.0 != eyebrow_txt {
            txt.0 = eyebrow_txt.to_string();
        }
        col.0 = Color::srgba(0.90, 0.27, 0.32, alpha);
    }
    for (mut txt, mut col) in &mut title_q {
        if txt.0 != biome_name {
            txt.0 = biome_name.clone();
        }
        col.0 = Color::srgba(0.95, 0.96, 0.98, alpha);
    }
    for (mut txt, mut col) in &mut count_q {
        if txt.0 != count_txt {
            txt.0 = count_txt.clone();
        }
        col.0 = Color::srgba(0.76, 0.78, 0.84, alpha);
    }
}
