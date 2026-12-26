use super::*;
use bevy::{input::mouse::AccumulatedMouseScroll, prelude::*, ui::widget::TextShadow};

use crate::core::{AppFont, text_shadow_default};
use crate::gameplay::BlockIcons;
use crate::player::InspectorInteraction;
use crate::player::inventory::PlayerInventory;
use crate::world::Voxel;

pub(super) fn setup_hotbar_ui(
    mut commands: Commands,
    icons: Res<BlockIcons>,
    asset_server: Res<AssetServer>,
    app_font: Option<Res<AppFont>>,
    control_settings: Option<Res<crate::core::ControlSettings>>,
) {
    let slot_normal_tex: Handle<Image> =
        asset_server.load("textures/interfaces/containers/slot_frame.png");
    let slot_selected_tex: Handle<Image> =
        asset_server.load("textures/interfaces/containers/slot_selected.png");
    let level_diamond_tex: Handle<Image> =
        asset_server.load("textures/interfaces/containers/level_diamond.png");
    let xp_frame_tex: Handle<Image> =
        asset_server.load("textures/interfaces/containers/xp_bar_frame_9slice.png");
    commands.insert_resource(HotbarSlotTextures {
        normal: slot_normal_tex.clone(),
        selected: slot_selected_tex.clone(),
    });

    let initial_hotbar = Hotbar::default();
    let font_handle = app_font.as_ref().map(|f| f.source());

    let mut tooltip_font = TextFont {
        font_size: FontSize::Px(18.0),
        ..default()
    };
    let mut count_font = TextFont {
        font_size: FontSize::Px(14.0),
        ..default()
    };
    let mut badge_font = TextFont {
        font_size: FontSize::Px(12.0),
        ..default()
    };
    let mut level_font = TextFont {
        font_size: FontSize::Px(17.0),
        ..default()
    };
    let mut xp_font = TextFont {
        font_size: FontSize::Px(14.0),
        ..default()
    };
    if let Some(ref font) = font_handle {
        tooltip_font.font = font.clone();
        count_font.font = font.clone();
        badge_font.font = font.clone();
        level_font.font = font.clone();
        xp_font.font = font.clone();
    }

    commands
        .spawn((
            HotbarRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                right: px(0.0),
                bottom: px(HOTBAR_BOTTOM_MARGIN),
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(6.0),
                ..default()
            },
            ZIndex(150),
        ))
        .with_children(|root| {
            // Held item name tooltip centered above the XP bar & hotbar
            root.spawn(Node {
                height: px(22.0),
                display: Display::Flex,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|wrapper| {
                wrapper.spawn((
                    HotbarTooltipText,
                    Text::new(""),
                    TextLayout::justify(Justify::Center),
                    tooltip_font,
                    TextColor(Color::srgba(1.0, 1.0, 1.0, 0.0)),
                    text_shadow_default(),
                    Visibility::Hidden,
                ));
            });

            // Bottom Cluster: [Left Spacer] + [Primary 9 Slots with Overlapping Diamond & XP Bar] + [Off-Hand]
            root.spawn(Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::FlexEnd,
                ..default()
            })
            .with_children(|row| {
                // Invisible left spacer matching the separated Off-Hand slot so slots 1-9 stay dead-center
                row.spawn(Node {
                    width: px(HOTBAR_SLOT_SIZE + HOTBAR_OFFHAND_GAP),
                    height: px(1.0),
                    ..default()
                });

                // Center Primary Column: XP bar tucks cleanly BEHIND the corner Level Diamond straddling Slot 1
                row.spawn(Node {
                    position_type: PositionType::Relative,
                    width: px(HOTBAR_PRIMARY_WIDTH),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Stretch,
                    row_gap: px(8.0),
                    ..default()
                })
                .with_children(|primary_wrap| {
                    // XP Numeric Counter + Segmented Bar (with left V-notch hugging Level Diamond)
                    primary_wrap
                        .spawn(Node {
                            width: percent(100.0),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::FlexStart,
                            row_gap: px(2.0),
                            ..default()
                        })
                        .with_children(|xp_col| {
                            xp_col.spawn((
                                HotbarXpText,
                                Text::new("0 / 100"),
                                xp_font,
                                TextColor(Color::srgba(0.90, 0.91, 0.94, 0.96)),
                                text_shadow_default(),
                                Node {
                                    margin: UiRect::left(px(20.0)),
                                    ..default()
                                },
                                ZIndex(12),
                            ));

                            xp_col
                                .spawn(Node {
                                    position_type: PositionType::Relative,
                                    width: percent(100.0),
                                    height: px(15.0),
                                    ..default()
                                })
                                .with_children(|xp_row| {
                                    // Overlapping Level Diamond centered on XP bar axis, spaced cleanly away from Slot 1
                                    xp_row
                                        .spawn((
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(-30.0),
                                                top: px(-15.0),
                                                width: px(45.0),
                                                height: px(45.0),
                                                display: Display::Flex,
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            ZIndex(20),
                                        ))
                                        .with_children(|diamond| {
                                            diamond.spawn((
                                                ImageNode::new(level_diamond_tex),
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    left: px(0.0),
                                                    top: px(0.0),
                                                    width: px(45.0),
                                                    height: px(45.0),
                                                    ..default()
                                                },
                                                ZIndex(20),
                                            ));
                                            diamond.spawn((
                                                HotbarLevelText,
                                                Text::new("1"),
                                                level_font,
                                                TextColor(Color::srgb(0.95, 0.95, 0.97)),
                                                text_shadow_default(),
                                                ZIndex(22),
                                            ));
                                        });

                                    xp_row
                                        .spawn((
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(7.0),
                                                right: px(0.0),
                                                top: px(0.0),
                                                height: px(15.0),
                                                ..default()
                                            },
                                            ZIndex(5),
                                        ))
                                        .with_children(|bar| {
                                            // Recessed interior XP bar slot (tucked behind solid left collar & right spearhead wall)
                                            bar.spawn((
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    left: px(7.0),
                                                    right: px(8.0),
                                                    top: px(3.0),
                                                    bottom: px(3.0),
                                                    overflow: Overflow::clip(),
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgba(
                                                    0.05, 0.04, 0.07, 0.94,
                                                )),
                                                ZIndex(1),
                                            ))
                                            .with_children(|track| {
                                                track
                                                    .spawn((
                                                        HotbarXpFill,
                                                        Node {
                                                            position_type: PositionType::Relative,
                                                            width: percent(0.0),
                                                            height: percent(100.0),
                                                            ..default()
                                                        },
                                                        BackgroundColor(Color::srgb(
                                                            0.86, 0.68, 0.22,
                                                        )),
                                                    ))
                                                    .with_children(|fill| {
                                                        fill.spawn((
                                                            Node {
                                                                position_type:
                                                                    PositionType::Absolute,
                                                                left: px(0.0),
                                                                right: px(0.0),
                                                                top: px(0.0),
                                                                height: px(2.0),
                                                                ..default()
                                                            },
                                                            BackgroundColor(Color::srgba(
                                                                1.0, 1.0, 1.0, 0.24,
                                                            )),
                                                        ));
                                                    });
                                            });

                                            // 9 subtle vertical segment notches across XP bar
                                            bar.spawn(Node {
                                                position_type: PositionType::Absolute,
                                                left: px(10.0),
                                                right: px(10.0),
                                                top: px(3.0),
                                                bottom: px(3.0),
                                                display: Display::Flex,
                                                flex_direction: FlexDirection::Row,
                                                justify_content: JustifyContent::SpaceEvenly,
                                                ..default()
                                            })
                                            .with_children(|ticks| {
                                                for _ in 0..9 {
                                                    ticks.spawn((
                                                        Node {
                                                            width: px(1.0),
                                                            height: percent(100.0),
                                                            ..default()
                                                        },
                                                        BackgroundColor(Color::srgba(
                                                            0.04, 0.03, 0.05, 0.78,
                                                        )),
                                                        ZIndex(3),
                                                    ));
                                                }
                                            });

                                            // Dark Fantasy 9-sliced XP frame overlay with V-notch hugging the diamond
                                            bar.spawn((
                                                ImageNode {
                                                    image: xp_frame_tex,
                                                    image_mode: NodeImageMode::Sliced(
                                                        TextureSlicer {
                                                            border: BorderRect::axes(16.0, 4.0),
                                                            center_scale_mode:
                                                                SliceScaleMode::Stretch,
                                                            sides_scale_mode:
                                                                SliceScaleMode::Stretch,
                                                            max_corner_scale: 1.0,
                                                        },
                                                    ),
                                                    ..default()
                                                },
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    left: px(0.0),
                                                    right: px(0.0),
                                                    top: px(0.0),
                                                    bottom: px(0.0),
                                                    ..default()
                                                },
                                                ZIndex(5),
                                            ));
                                        });
                                });
                        });

                    // 9 Primary Hotbar Slots
                    primary_wrap
                        .spawn((
                            Node {
                                display: Display::Flex,
                                flex_direction: FlexDirection::Row,
                                column_gap: px(HOTBAR_SLOT_GAP),
                                ..default()
                            },
                            ZIndex(10),
                        ))
                        .with_children(|primary| {
                            for index in 0..HOTBAR_SLOT_COUNT {
                                let initial_voxel = initial_hotbar.slots[index];
                                let icon_handle = initial_voxel
                                    .map(|v| icons.get(v))
                                    .unwrap_or_else(|| icons.get(Voxel::Limestone));
                                let icon_visibility = if initial_voxel.is_some() {
                                    Visibility::Inherited
                                } else {
                                    Visibility::Hidden
                                };
                                let init_count = initial_hotbar.counts[index];
                                let count_str = if init_count > 1 {
                                    format!("{}", init_count)
                                } else {
                                    String::new()
                                };
                                let key_str = control_settings.as_ref().map_or_else(
                                    || format!("{}", index + 1),
                                    |c| {
                                        short_binding_label(
                                            c.get_binding(HOTBAR_INPUT_ACTIONS[index]),
                                        )
                                    },
                                );
                                let is_selected = index == initial_hotbar.active_slot;
                                let frame_tex = if is_selected {
                                    slot_selected_tex.clone()
                                } else {
                                    slot_normal_tex.clone()
                                };
                                let (badge_bg, badge_border) = if is_selected {
                                    (KEY_BADGE_BG_SELECTED, KEY_BADGE_BORDER_SELECTED)
                                } else {
                                    (KEY_BADGE_BG_NORMAL, KEY_BADGE_BORDER_NORMAL)
                                };

                                primary
                                    .spawn((
                                        HotbarSlotUi { index },
                                        Node {
                                            position_type: PositionType::Relative,
                                            width: px(HOTBAR_SLOT_SIZE),
                                            height: px(HOTBAR_SLOT_SIZE),
                                            display: Display::Flex,
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                    ))
                                    .with_children(|slot| {
                                        slot.spawn((
                                            HotbarSlotFrame { index },
                                            ImageNode::new(frame_tex),
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(0.0),
                                                top: px(0.0),
                                                width: px(HOTBAR_SLOT_SIZE),
                                                height: px(HOTBAR_SLOT_SIZE),
                                                ..default()
                                            },
                                            ZIndex(1),
                                        ));

                                        slot.spawn((
                                            HotbarSlotIcon { index },
                                            ImageNode {
                                                image: icon_handle,
                                                ..default()
                                            },
                                            Node {
                                                width: px(HOTBAR_ICON_SIZE),
                                                height: px(HOTBAR_ICON_SIZE),
                                                ..default()
                                            },
                                            icon_visibility,
                                            ZIndex(5),
                                        ));

                                        let dur_pair = initial_voxel.and_then(|v| {
                                            v.effective_durability(
                                                initial_hotbar.durabilities[index],
                                            )
                                        });
                                        let (dur_vis, dur_pct, dur_col) = match dur_pair {
                                            Some((cur, max)) if cur < max => {
                                                let r = (cur as f32 / max.max(1) as f32)
                                                    .clamp(0.0, 1.0);
                                                (
                                                    Visibility::Inherited,
                                                    r * 100.0,
                                                    crate::player::inventory::durability_bar_color(
                                                        r,
                                                    ),
                                                )
                                            }
                                            _ => (
                                                Visibility::Hidden,
                                                100.0,
                                                crate::player::inventory::durability_bar_color(1.0),
                                            ),
                                        };
                                        slot.spawn((
                                            HotbarSlotDurabilityTrack { index },
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: px(9.0),
                                                right: px(9.0),
                                                bottom: px(10.0),
                                                height: px(4.0),
                                                padding: UiRect::all(px(0.5)),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.04, 0.04, 0.06, 0.90)),
                                            dur_vis,
                                            ZIndex(8),
                                        ))
                                        .with_child((
                                            HotbarSlotDurabilityFill { index },
                                            Node {
                                                width: percent(dur_pct),
                                                height: percent(100.0),
                                                ..default()
                                            },
                                            BackgroundColor(dur_col),
                                        ));

                                        slot.spawn((
                                            HotbarSlotCount { index },
                                            Text::new(count_str),
                                            count_font.clone(),
                                            TextColor(Color::srgba(1.0, 1.0, 1.0, 0.96)),
                                            text_shadow_default(),
                                            Node {
                                                position_type: PositionType::Absolute,
                                                bottom: px(6.0),
                                                right: px(7.0),
                                                ..default()
                                            },
                                            ZIndex(11),
                                        ));

                                        slot.spawn((
                                            HotbarSlotKeyBadge { index },
                                            Node {
                                                position_type: PositionType::Absolute,
                                                bottom: px(-10.0),
                                                min_width: px(KEY_BADGE_MIN_WIDTH),
                                                height: px(KEY_BADGE_HEIGHT),
                                                padding: UiRect::axes(px(4.0), px(0.0)),
                                                border: UiRect::all(px(1.0)),
                                                border_radius: BorderRadius::all(px(2.0)),
                                                display: Display::Flex,
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            BackgroundColor(badge_bg),
                                            BorderColor::all(badge_border),
                                            ZIndex(15),
                                        ))
                                        .with_child((
                                            HotbarSlotKeyLabel { index },
                                            Text::new(key_str),
                                            badge_font.clone(),
                                            TextColor(KEY_BADGE_TEXT),
                                        ));
                                    });
                            }
                        });
                });

                // Separated Off-Hand Slot with dynamic SwapHands keybind badge
                let offhand_key_str = control_settings.as_ref().map_or_else(
                    || "E".to_string(),
                    |c| short_binding_label(c.get_binding(crate::core::InputAction::SwapHands)),
                );
                row.spawn(Node {
                    position_type: PositionType::Relative,
                    margin: UiRect::left(px(HOTBAR_OFFHAND_GAP)),
                    width: px(HOTBAR_SLOT_SIZE),
                    height: px(HOTBAR_SLOT_SIZE),
                    display: Display::Flex,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|slot| {
                    slot.spawn((
                        ImageNode::new(slot_normal_tex),
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0.0),
                            top: px(0.0),
                            width: px(HOTBAR_SLOT_SIZE),
                            height: px(HOTBAR_SLOT_SIZE),
                            ..default()
                        },
                        ZIndex(1),
                    ));
                    slot.spawn((
                        HotbarOffhandIcon,
                        ImageNode::default(),
                        Node {
                            width: px(HOTBAR_ICON_SIZE),
                            height: px(HOTBAR_ICON_SIZE),
                            ..default()
                        },
                        Visibility::Hidden,
                        ZIndex(5),
                    ));
                    slot.spawn((
                        HotbarOffhandDurabilityTrack,
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(9.0),
                            right: px(9.0),
                            bottom: px(10.0),
                            height: px(4.0),
                            padding: UiRect::all(px(0.5)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.04, 0.04, 0.06, 0.90)),
                        Visibility::Hidden,
                        ZIndex(8),
                    ))
                    .with_child((
                        HotbarOffhandDurabilityFill,
                        Node {
                            width: percent(100.0),
                            height: percent(100.0),
                            ..default()
                        },
                        BackgroundColor(crate::player::inventory::durability_bar_color(1.0)),
                    ));
                    slot.spawn((
                        HotbarOffhandCount,
                        Text::new(""),
                        count_font.clone(),
                        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.96)),
                        text_shadow_default(),
                        Node {
                            position_type: PositionType::Absolute,
                            bottom: px(6.0),
                            right: px(7.0),
                            ..default()
                        },
                        ZIndex(11),
                    ));
                    slot.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            bottom: px(-10.0),
                            min_width: px(KEY_BADGE_MIN_WIDTH),
                            height: px(KEY_BADGE_HEIGHT),
                            padding: UiRect::axes(px(4.0), px(0.0)),
                            border: UiRect::all(px(1.0)),
                            border_radius: BorderRadius::all(px(2.0)),
                            display: Display::Flex,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(KEY_BADGE_BG_NORMAL),
                        BorderColor::all(KEY_BADGE_BORDER_NORMAL),
                        ZIndex(15),
                    ))
                    .with_child((
                        HotbarOffhandKeyLabel,
                        Text::new(offhand_key_str),
                        badge_font,
                        TextColor(KEY_BADGE_TEXT),
                    ));
                });
            });
        });
}

pub(super) fn sync_hotbar_ui(
    hotbar: Res<Hotbar>,
    player_inventory: Option<Res<PlayerInventory>>,
    control_settings: Option<Res<crate::core::ControlSettings>>,
    icons: Res<BlockIcons>,
    slot_textures: Option<Res<HotbarSlotTextures>>,
    mut keybinds_synced: Local<bool>,
    mut frame_query: Query<
        (&HotbarSlotFrame, &mut ImageNode),
        (Without<HotbarSlotIcon>, Without<HotbarOffhandIcon>),
    >,
    mut badge_bg_query: Query<
        (&HotbarSlotKeyBadge, &mut BackgroundColor, &mut BorderColor),
        (
            Without<HotbarSlotDurabilityFill>,
            Without<HotbarOffhandDurabilityFill>,
        ),
    >,
    mut icon_query: Query<
        (&HotbarSlotIcon, &mut ImageNode, &mut Visibility),
        (Without<HotbarOffhandIcon>, Without<HotbarSlotFrame>),
    >,
    mut count_query: Query<
        (&HotbarSlotCount, &mut Text),
        (
            Without<HotbarOffhandCount>,
            Without<HotbarSlotKeyLabel>,
            Without<HotbarOffhandKeyLabel>,
        ),
    >,
    mut offhand_count_query: Query<
        &mut Text,
        (
            With<HotbarOffhandCount>,
            Without<HotbarSlotCount>,
            Without<HotbarSlotKeyLabel>,
            Without<HotbarOffhandKeyLabel>,
        ),
    >,
    mut slot_key_query: Query<
        (&HotbarSlotKeyLabel, &mut Text),
        (
            Without<HotbarSlotCount>,
            Without<HotbarOffhandCount>,
            Without<HotbarOffhandKeyLabel>,
        ),
    >,
    mut offhand_key_query: Query<
        &mut Text,
        (
            With<HotbarOffhandKeyLabel>,
            Without<HotbarSlotCount>,
            Without<HotbarOffhandCount>,
            Without<HotbarSlotKeyLabel>,
        ),
    >,
    mut offhand_query: Query<
        (&mut ImageNode, &mut Visibility),
        (
            With<HotbarOffhandIcon>,
            Without<HotbarSlotIcon>,
            Without<HotbarSlotFrame>,
        ),
    >,
    (mut slot_dur_track_q, mut slot_dur_fill_q, mut off_dur_track_q, mut off_dur_fill_q): (
        Query<
            (&HotbarSlotDurabilityTrack, &mut Visibility),
            (
                Without<HotbarSlotIcon>,
                Without<HotbarOffhandIcon>,
                Without<HotbarOffhandDurabilityTrack>,
            ),
        >,
        Query<
            (&HotbarSlotDurabilityFill, &mut Node, &mut BackgroundColor),
            (
                Without<HotbarOffhandDurabilityFill>,
                Without<HotbarSlotKeyBadge>,
            ),
        >,
        Query<
            &mut Visibility,
            (
                With<HotbarOffhandDurabilityTrack>,
                Without<HotbarSlotIcon>,
                Without<HotbarOffhandIcon>,
                Without<HotbarSlotDurabilityTrack>,
            ),
        >,
        Query<
            (&mut Node, &mut BackgroundColor),
            (
                With<HotbarOffhandDurabilityFill>,
                Without<HotbarSlotDurabilityFill>,
                Without<HotbarSlotKeyBadge>,
            ),
        >,
    ),
) {
    let active_idx = hotbar.active_slot % HOTBAR_SLOT_COUNT;

    if let Some(ref texs) = slot_textures {
        for (frame, mut img_node) in &mut frame_query {
            let target = if frame.index == active_idx {
                &texs.selected
            } else {
                &texs.normal
            };
            if img_node.image != *target {
                img_node.image = target.clone();
            }
        }
    }

    for (badge, mut bg, mut border_color) in &mut badge_bg_query {
        let is_selected = badge.index == active_idx;
        let (target_bg, target_border) = if is_selected {
            (KEY_BADGE_BG_SELECTED, KEY_BADGE_BORDER_SELECTED)
        } else {
            (KEY_BADGE_BG_NORMAL, KEY_BADGE_BORDER_NORMAL)
        };
        if bg.0 != target_bg {
            bg.0 = target_bg;
        }
        let target_bc = BorderColor::all(target_border);
        if *border_color != target_bc {
            *border_color = target_bc;
        }
    }

    if hotbar.is_changed() {
        for (icon, mut img_node, mut visibility) in &mut icon_query {
            match hotbar.slots[icon.index] {
                Some(voxel) => {
                    img_node.image = icons.get(voxel);
                    *visibility = Visibility::Inherited;
                }
                None => {
                    *visibility = Visibility::Hidden;
                }
            }
        }
        for (cnt_ui, mut txt) in &mut count_query {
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
        for (trk, mut vis) in &mut slot_dur_track_q {
            let show = hotbar.slots[trk.index]
                .and_then(|v| v.effective_durability(hotbar.durabilities[trk.index]))
                .is_some_and(|(cur, max)| cur < max);
            *vis = if show {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        }
        for (fill, mut node, mut bg) in &mut slot_dur_fill_q {
            if let Some((cur, max)) = hotbar.slots[fill.index]
                .and_then(|v| v.effective_durability(hotbar.durabilities[fill.index]))
                && cur < max
            {
                let ratio = (cur as f32 / max.max(1) as f32).clamp(0.0, 1.0);
                node.width = percent(ratio * 100.0);
                bg.0 = crate::player::inventory::durability_bar_color(ratio);
            }
        }
    }

    // Sync offhand slot from player inventory if changed
    if let Some(ref inv) = player_inventory
        && inv.is_changed()
    {
        if let Ok((mut offhand_img, mut offhand_vis)) = offhand_query.single_mut() {
            if let Some(voxel) = inv.offhand_slot {
                offhand_img.image = icons.get(voxel);
                *offhand_vis = Visibility::Inherited;
            } else {
                *offhand_vis = Visibility::Hidden;
            }
        }
        if let Ok(mut off_txt) = offhand_count_query.single_mut() {
            let cnt = if inv.offhand_slot.is_some() {
                inv.offhand_count
            } else {
                0
            };
            let next = if cnt > 1 {
                format!("{}", cnt)
            } else {
                String::new()
            };
            if off_txt.0 != next {
                off_txt.0 = next;
            }
        }
        let off_dur = inv
            .offhand_slot
            .and_then(|v| v.effective_durability(inv.offhand_durability));
        for mut vis in &mut off_dur_track_q {
            *vis = if off_dur.is_some_and(|(cur, max)| cur < max) {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        }
        if let Some((cur, max)) = off_dur
            && cur < max
        {
            let ratio = (cur as f32 / max.max(1) as f32).clamp(0.0, 1.0);
            let col = crate::player::inventory::durability_bar_color(ratio);
            for (mut node, mut bg) in &mut off_dur_fill_q {
                node.width = percent(ratio * 100.0);
                bg.0 = col;
            }
        }
    }

    // Keep hotbar and off-hand keybind badges synchronized with ControlSettings
    if let Some(ref controls) = control_settings
        && (!*keybinds_synced || controls.is_changed())
    {
        *keybinds_synced = true;
        let offhand_label =
            short_binding_label(controls.get_binding(crate::core::InputAction::SwapHands));
        for mut txt in &mut offhand_key_query {
            if txt.0 != offhand_label {
                txt.0 = offhand_label.clone();
            }
        }
        for (key_ui, mut txt) in &mut slot_key_query {
            let slot_label =
                short_binding_label(controls.get_binding(HOTBAR_INPUT_ACTIONS[key_ui.index]));
            if txt.0 != slot_label {
                txt.0 = slot_label;
            }
        }
    }
}

pub(super) fn sync_hotbar_xp_ui(
    xp_state: Option<Res<super::super::PlayerExperience>>,
    mut level_q: Query<&mut Text, (With<HotbarLevelText>, Without<HotbarXpText>)>,
    mut xp_text_q: Query<&mut Text, (With<HotbarXpText>, Without<HotbarLevelText>)>,
    mut xp_fill_q: Query<&mut Node, With<HotbarXpFill>>,
) {
    let Some(xp) = xp_state else {
        return;
    };
    if !xp.is_changed() {
        return;
    }

    let lvl_str = format!("{}", xp.level.max(1));
    for mut t in &mut level_q {
        if t.0 != lvl_str {
            t.0 = lvl_str.clone();
        }
    }

    let xp_str = format!("{} / {}", xp.xp, xp.xp_to_next.max(1));
    for mut t in &mut xp_text_q {
        if t.0 != xp_str {
            t.0 = xp_str.clone();
        }
    }

    let pct = ((xp.xp as f32 / xp.xp_to_next.max(1) as f32) * 100.0).clamp(0.0, 100.0);
    for mut node in &mut xp_fill_q {
        node.width = percent(pct);
    }
}

pub(super) fn update_hotbar_tooltip(
    time: Res<Time>,
    hotbar: Res<Hotbar>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    control_settings: Option<Res<crate::core::ControlSettings>>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
    mut tooltip_state: ResMut<HotbarTooltipState>,
    mut tooltip_query: Query<
        (
            &mut Text,
            &mut TextColor,
            Option<&mut TextShadow>,
            &mut Visibility,
        ),
        With<HotbarTooltipText>,
    >,
    menu_state: Option<Res<State<crate::menu::MenuState>>>,
    inspector: Option<Res<InspectorInteraction>>,
    loc: Option<Res<crate::core::Localization>>,
) {
    let Ok((mut text, mut color, mut shadow, mut vis)) = tooltip_query.single_mut() else {
        return;
    };

    let in_menu = menu_state.is_some_and(|s| *s.get() != crate::menu::MenuState::None)
        || inspector.is_some_and(|i| i.active);

    let active_slot = hotbar.active_slot;
    let current_voxel = hotbar.slots[active_slot];

    if !tooltip_state.initialized {
        tooltip_state.initialized = true;
        tooltip_state.last_slot = active_slot;
        tooltip_state.last_voxel = current_voxel;
        *vis = Visibility::Hidden;
        color.0 = Color::srgba(1.0, 1.0, 1.0, 0.0);
        return;
    }

    let digit_keys = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ];

    let explicit_key_press = HOTBAR_INPUT_ACTIONS
        .get(active_slot)
        .is_some_and(|&action| {
            control_settings.as_ref().map_or_else(
                || {
                    digit_keys
                        .get(active_slot)
                        .is_some_and(|k| keyboard.just_pressed(*k))
                },
                |c| c.is_action_just_pressed(action, &keyboard, &mouse),
            )
        });
    let zoom_pressed = control_settings.as_ref().map_or_else(
        || keyboard.pressed(KeyCode::KeyZ),
        |c| c.is_action_pressed(crate::core::InputAction::Zoom, &keyboard, &mouse),
    );
    let explicit_scroll = !zoom_pressed && mouse_scroll.delta.y.abs() > 0.05;
    let slot_changed = active_slot != tooltip_state.last_slot;
    let voxel_changed = current_voxel != tooltip_state.last_voxel;

    if (!in_menu && (explicit_key_press || explicit_scroll)) || slot_changed || voxel_changed {
        tooltip_state.last_slot = active_slot;
        tooltip_state.last_voxel = current_voxel;

        if let Some(voxel) = current_voxel {
            let label = if let Some(ref l) = loc {
                l.t_block(voxel)
            } else {
                voxel.label()
            };
            tooltip_state.text = label.to_string();
            tooltip_state.timer = TOOLTIP_TOTAL_SECS;
            text.0 = tooltip_state.text.clone();
        } else {
            tooltip_state.timer = 0.0;
            text.0.clear();
        }
    }

    if tooltip_state.timer > 0.0 {
        tooltip_state.timer = (tooltip_state.timer - time.delta_secs()).max(0.0);
    }

    if in_menu || tooltip_state.timer <= 0.0 {
        if *vis != Visibility::Hidden {
            *vis = Visibility::Hidden;
        }
        let zero = Color::srgba(1.0, 1.0, 1.0, 0.0);
        if color.0 != zero {
            color.0 = zero;
        }
        if let Some(ref mut s) = shadow {
            let shadow_zero = Color::srgba(0.0, 0.0, 0.0, 0.0);
            if s.color != shadow_zero {
                s.color = shadow_zero;
            }
        }
    } else {
        let alpha = if tooltip_state.timer > TOOLTIP_FADE_SECS {
            1.0
        } else {
            (tooltip_state.timer / TOOLTIP_FADE_SECS).clamp(0.0, 1.0)
        };

        let next_col = Color::srgba(1.0, 1.0, 1.0, alpha);
        if color.0 != next_col {
            color.0 = next_col;
        }
        if let Some(ref mut s) = shadow {
            let next_shadow = Color::srgba(0.0, 0.0, 0.0, 0.85 * alpha);
            if s.color != next_shadow {
                s.color = next_shadow;
            }
        }
        if *vis != Visibility::Inherited {
            *vis = Visibility::Inherited;
        }
    }
}

pub(super) fn manage_hotbar_visibility(
    menu_state: Option<Res<State<crate::menu::MenuState>>>,
    game_mode: Option<Res<super::super::GameMode>>,
    free_cam: Option<Res<super::super::FreeCamState>>,
    mut root_query: Query<(&mut Visibility, &mut Node), With<HotbarRoot>>,
) {
    let Some(menu_state) = menu_state else {
        return;
    };

    let hide = *menu_state.get() != crate::menu::MenuState::None
        || game_mode.is_some_and(|gm| *gm == super::super::GameMode::Spectator)
        || free_cam.is_some_and(|fc| fc.0);
    let target_vis = if hide {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
    let target_display = if hide { Display::None } else { Display::Flex };

    for (mut vis, mut node) in &mut root_query {
        if *vis != target_vis {
            *vis = target_vis;
        }
        if node.display != target_display {
            node.display = target_display;
        }
    }
}
