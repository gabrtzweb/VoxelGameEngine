use super::*;
use bevy::{
    input::mouse::AccumulatedMouseScroll, picking::hover::Hovered, prelude::*, ui::Pressed,
    window::PrimaryWindow,
};

use crate::{
    core::AppFont,
    gameplay::BlockIcons,
    player::hotbar::Hotbar,
    player::inventory::{PLAYER_INVENTORY_SLOTS, PlayerInventory},
    world::Voxel,
};

use super::super::HeldInventoryItem;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn handle_creative_toggle_interaction(
    mouse: Res<ButtonInput<MouseButton>>,
    mut tab_state: ResMut<InventoryTab>,
    game_mode: Option<Res<crate::player::GameMode>>,
    mut commands: Commands,
    query: Query<Entity, With<InventoryMenuRoot>>,
    (asset_server, kit, app_font, loc, local_config, appearance, selected_subrace): (
        Res<AssetServer>,
        Res<crate::menu::theme::DarkFantasyUiKit>,
        Option<Res<AppFont>>,
        Option<Res<crate::core::Localization>>,
        Option<Res<crate::core::LocalConfig>>,
        Option<Res<crate::player::CharacterAppearance>>,
        Option<Res<crate::player::SelectedSubrace>>,
    ),
    hotbar: Res<Hotbar>,
    player_inv: Res<PlayerInventory>,
    icons: Res<BlockIcons>,
    active_cat: Res<ActiveCreativeCategory>,
    scroll_state: Res<InventoryScrollState>,
    mut search_query: ResMut<CreativeSearchQuery>,
    toggle_query: Query<(&Hovered, Has<Pressed>), With<InventoryToggleTabButton>>,
) {
    let is_creative = game_mode.is_none_or(|m| *m == crate::player::GameMode::Creative);
    if !is_creative {
        return;
    }
    let dimming_alpha = local_config
        .as_ref()
        .map_or(0.75, |s| s.background_dimming.alpha());
    for (hovered, _is_pressed) in &toggle_query {
        if mouse.just_pressed(MouseButton::Left) && hovered.get() {
            *tab_state = match *tab_state {
                InventoryTab::Creative => InventoryTab::Player,
                InventoryTab::Player => InventoryTab::Creative,
            };
            commands.trigger(crate::audio::UiSound::TabSwitch);
            search_query.is_focused = false;
            search_query.cursor = 0;
            search_query.selection = None;
            for entity in &query {
                commands.entity(entity).despawn();
            }
            build_inventory_ui(
                &mut commands,
                &asset_server,
                &kit,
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
                dimming_alpha,
                appearance.as_deref(),
                selected_subrace.as_deref(),
            );
            break;
        }
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn handle_category_tab_interaction(
    mouse: Res<ButtonInput<MouseButton>>,
    mut active_cat: ResMut<ActiveCreativeCategory>,
    mut scroll_state: ResMut<InventoryScrollState>,
    mut commands: Commands,
    query: Query<Entity, With<InventoryMenuRoot>>,
    (asset_server, kit, app_font, loc, local_config, appearance, selected_subrace): (
        Res<AssetServer>,
        Res<crate::menu::theme::DarkFantasyUiKit>,
        Option<Res<AppFont>>,
        Option<Res<crate::core::Localization>>,
        Option<Res<crate::core::LocalConfig>>,
        Option<Res<crate::player::CharacterAppearance>>,
        Option<Res<crate::player::SelectedSubrace>>,
    ),
    hotbar: Res<Hotbar>,
    player_inv: Res<PlayerInventory>,
    icons: Res<BlockIcons>,
    tab_state: Res<InventoryTab>,
    search_query: Res<CreativeSearchQuery>,
    cat_query: Query<(&Hovered, &CategoryTabButton)>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }

    let dimming_alpha = local_config
        .as_ref()
        .map_or(0.75, |s| s.background_dimming.alpha());
    for (hovered, cat_btn) in &cat_query {
        if hovered.get() && active_cat.0 != cat_btn.category {
            active_cat.0 = cat_btn.category;
            scroll_state.scroll_row = 0;
            commands.trigger(crate::audio::UiSound::TabSwitch);
            for entity in &query {
                commands.entity(entity).despawn();
            }
            build_inventory_ui(
                &mut commands,
                &asset_server,
                &kit,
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
                dimming_alpha,
                appearance.as_deref(),
                selected_subrace.as_deref(),
            );
            break;
        }
    }
}

pub(super) fn handle_inventory_action_buttons(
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
                    let mut items: Vec<(Voxel, u16, Option<u16>)> = (0..limit)
                        .filter_map(|i| {
                            player_inv.slots[i].map(|v| {
                                (v, player_inv.counts[i].max(1), player_inv.durabilities[i])
                            })
                        })
                        .collect();
                    items.sort_by(|(a, _, _), (b, _, _)| {
                        let na = loc.as_ref().map_or_else(
                            || a.label().to_lowercase(),
                            |l| l.t_block(*a).to_lowercase(),
                        );
                        let nb = loc.as_ref().map_or_else(
                            || b.label().to_lowercase(),
                            |l| l.t_block(*b).to_lowercase(),
                        );
                        na.cmp(&nb)
                    });
                    player_inv.slots = [None; PLAYER_INVENTORY_SLOTS];
                    player_inv.counts = [0; PLAYER_INVENTORY_SLOTS];
                    player_inv.durabilities = [None; PLAYER_INVENTORY_SLOTS];
                    for (v, cnt, dur) in items {
                        player_inv.add_item_stack_with_durability(v, cnt, dur);
                    }
                }
                InventoryAction::Lock => {}
                InventoryAction::TransferUp | InventoryAction::TransferDown => {}
            }
        }
    }
}

pub(super) fn handle_creative_search_input(
    mut key_events: MessageReader<bevy::input::keyboard::KeyboardInput>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut search_query: ResMut<CreativeSearchQuery>,
    mut scroll_state: ResMut<InventoryScrollState>,
    search_bar_query: Query<&Hovered, With<CreativeSearchBar>>,
    mut text_query: Query<(&mut Text, &mut TextColor), With<CreativeSearchText>>,
    tab_state: Res<InventoryTab>,
    loc: Option<Res<crate::core::Localization>>,
) {
    if *tab_state != InventoryTab::Creative {
        key_events.clear();
        return;
    }

    let mut focus_changed = false;
    let mut query_changed = false;

    if mouse.just_pressed(MouseButton::Left) {
        let is_over_search = search_bar_query.iter().any(|h| h.get());
        if is_over_search {
            if !search_query.is_focused {
                search_query.is_focused = true;
                search_query.cursor = search_query.query.chars().count();
                focus_changed = true;
            }
        } else if search_query.is_focused {
            search_query.is_focused = false;
            focus_changed = true;
        }
    }

    let mut cursor_moved = false;
    if search_query.is_focused {
        let mut cursor = search_query.cursor;
        for ev in key_events.read() {
            match crate::menu::text_input::apply_keyboard_input_with_cursor(
                ev,
                &mut search_query.query,
                &mut cursor,
                20,
                false,
            ) {
                crate::menu::text_input::TextInputOutcome::Modified => {
                    scroll_state.scroll_row = 0;
                    query_changed = true;
                }
                crate::menu::text_input::TextInputOutcome::CursorMoved => {
                    cursor_moved = true;
                }
                crate::menu::text_input::TextInputOutcome::Submitted
                | crate::menu::text_input::TextInputOutcome::Cancelled => {
                    search_query.is_focused = false;
                    focus_changed = true;
                }
                crate::menu::text_input::TextInputOutcome::Unchanged => {}
            }
        }
        search_query.cursor = cursor;
    } else {
        key_events.clear();
    }

    if focus_changed || query_changed || cursor_moved {
        let placeholder = loc
            .as_deref()
            .map_or("Search...", |l| l.t("creative.search_placeholder"));
        let (display_text, is_placeholder) = crate::menu::text_input::format_text_input_display(
            &search_query.query,
            search_query.cursor,
            search_query.is_focused,
            placeholder,
        );
        let next_col = if is_placeholder {
            Color::srgba(0.65, 0.68, 0.75, 0.60)
        } else {
            crate::menu::theme::palette::TEXT_PRIMARY
        };
        for (mut text, mut color) in &mut text_query {
            if text.0 != display_text {
                text.0 = display_text.clone();
            }
            if color.0 != next_col {
                color.0 = next_col;
            }
        }
    }

    if query_changed {
        scroll_state.scroll_row = 0;
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn handle_inventory_scroll(
    (mouse, mouse_scroll, tab_state, active_cat, search_query): (
        Res<ButtonInput<MouseButton>>,
        Res<AccumulatedMouseScroll>,
        Res<InventoryTab>,
        Res<ActiveCreativeCategory>,
        Res<CreativeSearchQuery>,
    ),
    (mut scroll_state, mut cached_blocks, icons, ui_scale, loc): (
        ResMut<InventoryScrollState>,
        ResMut<CachedCreativeBlocks>,
        Res<BlockIcons>,
        Option<Res<bevy::ui::UiScale>>,
        Option<Res<crate::core::Localization>>,
    ),
    window_query: Query<&Window, With<PrimaryWindow>>,
    card_query: Query<(&GlobalTransform, &ComputedNode), With<InventoryCard>>,
    track_interaction_query: Query<Has<Pressed>, With<InventoryScrollTrack>>,
    thumb_interaction_query: Query<Has<Pressed>, With<InventoryScrollThumb>>,
    mut thumb_node_query: Query<&mut Node, With<InventoryScrollThumb>>,
    mut catalog_slot_query: Query<&mut InventoryCatalogSlot>,
    mut catalog_icon_query: Query<(&InventoryCatalogSlotIcon, &mut ImageNode, &mut Visibility)>,
    mut last_sync: Local<(u64, Option<f32>)>,
) {
    if *tab_state != InventoryTab::Creative {
        return;
    }

    let scale = ui_scale.as_ref().map_or(1.0, |s| s.0);
    let (filtered, filter_ver) =
        cached_blocks.get_or_update(active_cat.0, &search_query.query, loc.as_deref());
    let max_scroll = max_filtered_scroll(filtered.len());
    let mut row_changed = last_sync.0 != filter_ver;
    last_sync.0 = filter_ver;
    if scroll_state.scroll_row > max_scroll {
        scroll_state.scroll_row = max_scroll;
        row_changed = true;
    }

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

            if last_sync.1 != Some(thumb_top_logical) {
                last_sync.1 = Some(thumb_top_logical);
                for mut thumb_node in &mut thumb_node_query {
                    thumb_node.top = px(thumb_top_logical);
                }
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

        if last_sync.1 != Some(thumb_top_logical) {
            last_sync.1 = Some(thumb_top_logical);
            for mut thumb_node in &mut thumb_node_query {
                thumb_node.top = px(thumb_top_logical);
            }
        }
    }

    // 3. Update catalog slot icons and voxel data directly
    if row_changed {
        let cur_row = scroll_state.scroll_row;
        for mut slot in &mut catalog_slot_query {
            let block_idx = cur_row * CATALOG_COLS + slot.slot_index;
            let next_v = filtered.get(block_idx).copied();
            if slot.voxel != next_v {
                slot.voxel = next_v;
            }
        }

        for (icon, mut img, mut vis) in &mut catalog_icon_query {
            let block_idx = cur_row * CATALOG_COLS + icon.slot_index;
            if let Some(&v) = filtered.get(block_idx) {
                if *vis != Visibility::Visible {
                    *vis = Visibility::Visible;
                }
                let h = icons.get(v);
                if img.image != h {
                    img.image = h;
                }
            } else if *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct SlotInteractionQueries<'w, 's> {
    pub(super) storage_slot_query: Query<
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
    pub(super) hotbar_slot_query: Query<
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
    pub(super) catalog_slot_query: Query<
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
    pub(super) offhand_query: Query<
        'w,
        's,
        (&'static Hovered, &'static Children),
        (With<InventoryOffhandSlot>, Without<InventoryUtilitySlot>),
    >,
    pub(super) utility_query: Query<
        'w,
        's,
        (&'static Hovered, &'static Children),
        (
            With<InventoryUtilitySlot>,
            Without<InventoryOffhandSlot>,
            Without<InventoryAccessorySlot>,
        ),
    >,
    pub(super) accessory_query: Query<
        'w,
        's,
        (
            &'static Hovered,
            &'static InventoryAccessorySlot,
            &'static Children,
        ),
        (
            Without<InventoryOffhandSlot>,
            Without<InventoryUtilitySlot>,
            Without<ArmorSlotButton>,
        ),
    >,
    pub(super) armor_query: Query<
        'w,
        's,
        (
            &'static Hovered,
            &'static ArmorSlotButton,
            &'static Children,
        ),
        (
            Without<InventoryOffhandSlot>,
            Without<InventoryUtilitySlot>,
            Without<InventoryAccessorySlot>,
        ),
    >,
    pub(super) hover_overlay_query:
        Query<'w, 's, &'static mut Visibility, With<SlotHoverHighlight>>,
}

fn try_quick_equip(
    item: Voxel,
    durability: Option<u16>,
    inv: &mut PlayerInventory,
) -> Option<crate::world::ArmorAudioMaterial> {
    if let Some(ak) = item.armor_slot() {
        if inv.armor_slot_ref(ak).is_none() {
            let (sv, sd) = inv.armor_slot_pair_mut(ak);
            *sv = Some(item);
            *sd = durability;
            return item.armor_audio_material();
        }
        return None;
    }
    if item.is_ring() && inv.ring_slot.is_none() {
        inv.ring_slot = Some(item);
        inv.ring_count = 1;
        inv.ring_durability = durability;
        return item.armor_audio_material();
    }
    if item.is_necklace() && inv.necklace_slot.is_none() {
        inv.necklace_slot = Some(item);
        inv.necklace_count = 1;
        inv.necklace_durability = durability;
        return item.armor_audio_material();
    }
    if item.is_gloves() && inv.gloves_slot.is_none() {
        inv.gloves_slot = Some(item);
        inv.gloves_count = 1;
        inv.gloves_durability = durability;
        return item.armor_audio_material();
    }
    if item.is_cloak() && inv.cloak_slot.is_none() {
        inv.cloak_slot = Some(item);
        inv.cloak_count = 1;
        inv.cloak_durability = durability;
        return item.armor_audio_material();
    }
    if matches!(item, Voxel::EquipQuiver | Voxel::EquipQuiverEmpty) && inv.utility_slot.is_none() {
        inv.utility_slot = Some(item);
        inv.utility_count = 1;
        inv.utility_durability = durability;
        return item.armor_audio_material();
    }
    None
}

fn try_quick_unequip(
    item: Voxel,
    durability: Option<u16>,
    inv: &mut PlayerInventory,
    hotbar: &mut Hotbar,
) -> bool {
    let rem = inv.add_item_stack_with_durability(item, 1, durability);
    if rem == 0 {
        return true;
    }
    let rem2 = if durability.is_some() {
        rem
    } else {
        hotbar.try_stack_existing(item, rem)
    };
    let rem3 = hotbar.add_to_empty_with_durability(item, rem2, durability);
    rem3 == 0
}

pub(super) fn interact_stack_slot(
    held: &mut HeldInventoryItem,
    slot_v: &mut Option<Voxel>,
    slot_c: &mut u16,
    slot_d: &mut Option<u16>,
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
                held.durability = *slot_d;
                if remain == 0 {
                    *slot_v = None;
                    *slot_c = 0;
                    *slot_d = None;
                } else {
                    *slot_c = remain;
                }
            }
        } else if let Some(hv) = held.voxel {
            let max_s = hv.max_stack_size();
            if slot_v.is_none() {
                *slot_v = Some(hv);
                *slot_c = 1;
                *slot_d = held.durability;
                held.count = held.count.saturating_sub(1);
                if held.count == 0 {
                    held.voxel = None;
                    held.durability = None;
                }
            } else if *slot_v == Some(hv)
                && *slot_c < max_s
                && held.durability.is_none()
                && slot_d.is_none()
            {
                *slot_c += 1;
                held.count = held.count.saturating_sub(1);
                if held.count == 0 {
                    held.voxel = None;
                    held.durability = None;
                }
            } else {
                std::mem::swap(&mut held.voxel, slot_v);
                std::mem::swap(&mut held.count, slot_c);
                std::mem::swap(&mut held.durability, slot_d);
            }
        }
    } else if let Some(hv) = held.voxel
        && *slot_v == Some(hv)
        && *slot_c < hv.max_stack_size()
        && held.durability.is_none()
        && slot_d.is_none()
    {
        let space = hv.max_stack_size() - *slot_c;
        let add = held.count.max(1).min(space);
        *slot_c += add;
        held.count = held.count.saturating_sub(add);
        if held.count == 0 {
            held.voxel = None;
            held.durability = None;
        }
    } else {
        std::mem::swap(&mut held.voxel, slot_v);
        std::mem::swap(&mut held.count, slot_c);
        std::mem::swap(&mut held.durability, slot_d);
        if held.voxel.is_some() && held.count == 0 {
            held.count = 1;
        }
        if slot_v.is_some() && *slot_c == 0 {
            *slot_c = 1;
        }
    }
}

pub(super) fn handle_inventory_slot_interaction(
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
    camera_query: Query<
        &Transform,
        (
            With<Camera3d>,
            With<crate::player::PlayerCamera>,
            Without<crate::player::Player>,
        ),
    >,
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
        mut armor_query,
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
                std::mem::swap(
                    &mut hotbar.durabilities[h_idx],
                    &mut player_inv.durabilities[slot_idx],
                );
            } else if is_shift
                && (left_click || (left_held && !dragged_slots.contains(&(0, slot_idx))))
            {
                any_interacted = true;
                dragged_slots.insert((0, slot_idx));
                if let Some(item) = player_inv.slots[slot_idx] {
                    let count = player_inv.counts[slot_idx].max(1);
                    let dur = player_inv.durabilities[slot_idx];
                    if let Some(mat) = try_quick_equip(item, dur, &mut player_inv) {
                        if count <= 1 {
                            player_inv.slots[slot_idx] = None;
                            player_inv.counts[slot_idx] = 0;
                            player_inv.durabilities[slot_idx] = None;
                        } else {
                            player_inv.counts[slot_idx] = count - 1;
                        }
                        commands.trigger(crate::audio::GameplaySfxEvent::ArmorEquip(mat));
                    } else {
                        let rem = if dur.is_some() {
                            count
                        } else {
                            hotbar.try_stack_existing(item, count)
                        };
                        let rem2 = hotbar.add_to_empty_with_durability(item, rem, dur);
                        if rem2 == 0 {
                            player_inv.slots[slot_idx] = None;
                            player_inv.counts[slot_idx] = 0;
                            player_inv.durabilities[slot_idx] = None;
                        } else {
                            player_inv.counts[slot_idx] = rem2;
                        }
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
                    &mut inv.durabilities[slot_idx],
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
                    &mut inv.durabilities[slot_idx],
                    false,
                );
            } else if right_click {
                any_interacted = true;
                let inv = &mut *player_inv;
                interact_stack_slot(
                    &mut held_item,
                    &mut inv.slots[slot_idx],
                    &mut inv.counts[slot_idx],
                    &mut inv.durabilities[slot_idx],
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
                    let dur = hotbar.durabilities[h_idx];
                    if let Some(mat) = try_quick_equip(item, dur, &mut player_inv) {
                        if count <= 1 {
                            hotbar.slots[h_idx] = None;
                            hotbar.counts[h_idx] = 0;
                            hotbar.durabilities[h_idx] = None;
                        } else {
                            hotbar.counts[h_idx] = count - 1;
                        }
                        commands.trigger(crate::audio::GameplaySfxEvent::ArmorEquip(mat));
                    } else {
                        let rem = player_inv.add_item_stack_with_durability(item, count, dur);
                        if rem == 0 {
                            hotbar.slots[h_idx] = None;
                            hotbar.counts[h_idx] = 0;
                            hotbar.durabilities[h_idx] = None;
                        } else {
                            hotbar.counts[h_idx] = rem;
                        }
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
                hotbar.durabilities[h_idx] = None;
            } else if left_click {
                any_interacted = true;
                dragged_slots.insert((1, h_idx));
                let hb = &mut *hotbar;
                interact_stack_slot(
                    &mut held_item,
                    &mut hb.slots[h_idx],
                    &mut hb.counts[h_idx],
                    &mut hb.durabilities[h_idx],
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
                    &mut hb.durabilities[h_idx],
                    false,
                );
            } else if right_click {
                any_interacted = true;
                let hb = &mut *hotbar;
                interact_stack_slot(
                    &mut held_item,
                    &mut hb.slots[h_idx],
                    &mut hb.counts[h_idx],
                    &mut hb.durabilities[h_idx],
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
                &mut inv.offhand_durability,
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

        if is_hovered && left_click {
            if is_shift && let Some(cur) = player_inv.utility_slot {
                any_interacted = true;
                let dur = player_inv.utility_durability;
                if try_quick_unequip(cur, dur, &mut player_inv, &mut hotbar) {
                    player_inv.utility_slot = None;
                    player_inv.utility_count = 0;
                    player_inv.utility_durability = None;
                    if let Some(mat) = cur.armor_audio_material() {
                        commands.trigger(crate::audio::GameplaySfxEvent::ArmorEquip(mat));
                    }
                }
            } else if (held_item.voxel.is_none() && player_inv.utility_slot.is_some())
                || matches!(
                    held_item.voxel,
                    Some(Voxel::EquipQuiver | Voxel::EquipQuiverEmpty)
                )
            {
                any_interacted = true;
                let sfx_mat = held_item
                    .voxel
                    .and_then(|v| v.armor_audio_material())
                    .or_else(|| {
                        player_inv
                            .utility_slot
                            .and_then(|v| v.armor_audio_material())
                    });
                let inv = &mut *player_inv;
                interact_stack_slot(
                    &mut held_item,
                    &mut inv.utility_slot,
                    &mut inv.utility_count,
                    &mut inv.utility_durability,
                    false,
                );
                if let Some(mat) = sfx_mat {
                    commands.trigger(crate::audio::GameplaySfxEvent::ArmorEquip(mat));
                }
            }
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
            AccessorySlotKind::Cloak => player_inv.cloak_slot,
            AccessorySlotKind::Necklace => player_inv.necklace_slot,
            AccessorySlotKind::Ring => player_inv.ring_slot,
            AccessorySlotKind::Gloves => player_inv.gloves_slot,
        };
        if is_hovered && left_click {
            if is_shift && let Some(cur) = current {
                any_interacted = true;
                let dur = match kind {
                    AccessorySlotKind::Cloak => player_inv.cloak_durability,
                    AccessorySlotKind::Necklace => player_inv.necklace_durability,
                    AccessorySlotKind::Ring => player_inv.ring_durability,
                    AccessorySlotKind::Gloves => player_inv.gloves_durability,
                };
                if try_quick_unequip(cur, dur, &mut player_inv, &mut hotbar) {
                    let inv = &mut *player_inv;
                    match kind {
                        AccessorySlotKind::Cloak => {
                            inv.cloak_slot = None;
                            inv.cloak_count = 0;
                            inv.cloak_durability = None;
                        }
                        AccessorySlotKind::Necklace => {
                            inv.necklace_slot = None;
                            inv.necklace_count = 0;
                            inv.necklace_durability = None;
                        }
                        AccessorySlotKind::Ring => {
                            inv.ring_slot = None;
                            inv.ring_count = 0;
                            inv.ring_durability = None;
                        }
                        AccessorySlotKind::Gloves => {
                            inv.gloves_slot = None;
                            inv.gloves_count = 0;
                            inv.gloves_durability = None;
                        }
                    }
                    if let Some(mat) = cur.armor_audio_material() {
                        commands.trigger(crate::audio::GameplaySfxEvent::ArmorEquip(mat));
                    }
                }
            } else {
                let valid = (held_item.voxel.is_none() && current.is_some())
                    || held_item.voxel.is_some_and(|v| kind.accepts(v));
                if valid {
                    any_interacted = true;
                    let sfx_mat = held_item
                        .voxel
                        .and_then(|v| v.armor_audio_material())
                        .or_else(|| current.and_then(|v| v.armor_audio_material()));
                    let inv = &mut *player_inv;
                    match kind {
                        AccessorySlotKind::Cloak => interact_stack_slot(
                            &mut held_item,
                            &mut inv.cloak_slot,
                            &mut inv.cloak_count,
                            &mut inv.cloak_durability,
                            false,
                        ),
                        AccessorySlotKind::Necklace => interact_stack_slot(
                            &mut held_item,
                            &mut inv.necklace_slot,
                            &mut inv.necklace_count,
                            &mut inv.necklace_durability,
                            false,
                        ),
                        AccessorySlotKind::Ring => interact_stack_slot(
                            &mut held_item,
                            &mut inv.ring_slot,
                            &mut inv.ring_count,
                            &mut inv.ring_durability,
                            false,
                        ),
                        AccessorySlotKind::Gloves => interact_stack_slot(
                            &mut held_item,
                            &mut inv.gloves_slot,
                            &mut inv.gloves_count,
                            &mut inv.gloves_durability,
                            false,
                        ),
                    }
                    if let Some(mat) = sfx_mat {
                        commands.trigger(crate::audio::GameplaySfxEvent::ArmorEquip(mat));
                    }
                } else if held_item.voxel.is_some() {
                    any_interacted = true;
                    commands.trigger(crate::audio::UiSound::Error);
                }
            }
        }
    }

    // 4c. Armor Slots (Helmet, Chestplate, Leggings, Boots)
    for (hovered, armor_slot, children) in &mut armor_query {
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
        let kind = armor_slot.0;
        let current = player_inv.armor_slot_ref(kind);
        if is_hovered && left_click {
            if is_shift && let Some(cur) = current {
                any_interacted = true;
                let dur = player_inv.armor_durability_ref(kind);
                if try_quick_unequip(cur, dur, &mut player_inv, &mut hotbar) {
                    let (sv, sd) = player_inv.armor_slot_pair_mut(kind);
                    *sv = None;
                    *sd = None;
                    if let Some(mat) = cur.armor_audio_material() {
                        commands.trigger(crate::audio::GameplaySfxEvent::ArmorEquip(mat));
                    }
                }
            } else {
                let valid = (held_item.voxel.is_none() && current.is_some())
                    || held_item
                        .voxel
                        .is_some_and(|v| v.armor_slot() == Some(kind));
                if valid {
                    any_interacted = true;
                    let sfx_mat = held_item
                        .voxel
                        .and_then(|v| v.armor_audio_material())
                        .or_else(|| current.and_then(|v| v.armor_audio_material()));
                    let inv = &mut *player_inv;
                    let (slot_ref, dur_ref) = inv.armor_slot_pair_mut(kind);
                    let mut slot_count = u16::from(slot_ref.is_some());
                    interact_stack_slot(&mut held_item, slot_ref, &mut slot_count, dur_ref, false);
                    if let Some(mat) = sfx_mat {
                        commands.trigger(crate::audio::GameplaySfxEvent::ArmorEquip(mat));
                    }
                } else if held_item.voxel.is_some() {
                    any_interacted = true;
                    commands.trigger(crate::audio::UiSound::Error);
                }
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
                    hotbar.durabilities[h_idx] = None;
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
                        hotbar.durabilities[empty_idx] = None;
                    } else {
                        let active = hotbar.active_slot;
                        hotbar.slots[active] = Some(voxel);
                        hotbar.counts[active] = stack;
                        hotbar.durabilities[active] = None;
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
                    held_item.durability = None;
                } else {
                    // Empty catalog slot: clicking with held item discards it
                    held_item.voxel = None;
                    held_item.count = 0;
                    held_item.durability = None;
                }
            } else if left_released {
                // Releasing mouse over an empty catalog slot discards held item
                if slot.voxel.is_none() && held_item.voxel.is_some() {
                    any_interacted = true;
                    held_item.voxel = None;
                    held_item.count = 0;
                    held_item.durability = None;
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
        let inv = computed.inverse_scale_factor();
        let center = transform.translation().truncate() * inv;
        let half = computed.size() * inv * 0.5;
        let card_rect = Rect::from_corners(center - half, center + half);
        if !card_rect.contains(cursor_pos)
            && let Some(discarded) = held_item.voxel.take()
        {
            let drop_count = held_item.count.max(1);
            let drop_dur = held_item.durability.take();
            held_item.count = 0;
            let spawn_pos = player_query
                .iter()
                .next()
                .map_or(Vec3::new(0.0, 20.0, 0.0), |t| {
                    t.translation + Vec3::Y * 1.38
                });
            let forward_dir = camera_query
                .iter()
                .next()
                .map(|c| {
                    let fwd = c.forward().as_vec3();
                    Vec3::new(fwd.x, 0.0, fwd.z).normalize_or(Vec3::NEG_Z)
                })
                .unwrap_or(Vec3::NEG_Z);
            commands.trigger(crate::audio::GameplaySfxEvent::ItemDrop);
            for i in 0..drop_count {
                let spread = ((i % 5) as f32 - 2.0) * 0.08;
                let side = Vec3::new(-forward_dir.z, 0.0, forward_dir.x);
                commands.trigger(crate::gameplay::SpawnItemDropEvent {
                    position: spawn_pos + forward_dir * 0.45 + side * spread,
                    velocity: forward_dir * 4.5 + Vec3::Y * 1.8 + side * (spread * 2.0),
                    voxel: discarded,
                    pickup_delay: 1.5,
                    durability: drop_dur,
                });
            }
        }
    }
}
