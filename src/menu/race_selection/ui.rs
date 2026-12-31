use super::*;
use bevy::{
    picking::{Pickable, hover::Hovered},
    prelude::*,
    ui_widgets::Button,
};

use crate::{
    core::{AppFont, Localization, text_shadow_default},
    player::{
        BodyBuild, CharacterAppearance, CharacterGender, CharacterRace, CharacterSubrace,
        SelectedSubrace, skin_ramps_for_origin,
    },
};

use super::super::theme::palette;

pub(super) fn spawn_race_selection_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    kit: Res<crate::menu::theme::DarkFantasyUiKit>,
    loc: Option<Res<Localization>>,
    app_font: Option<Res<AppFont>>,
    input_atlas: Option<Res<crate::core::InputPromptAtlas>>,
    creator_mode: Res<CharacterCreatorMode>,
    selected_subrace: Option<Res<SelectedSubrace>>,
    appearance: Option<Res<CharacterAppearance>>,
    mut active_drawer: ResMut<ActiveCreatorDrawer>,
    mut name_input: ResMut<CreatorNameInputState>,
    mut confirm_modal: ResMut<CreatorConfirmModalState>,
    mut creator_cam: ResMut<CharacterCreatorCameraState>,
) {
    active_drawer.0 = None;
    name_input.focused = false;
    confirm_modal.0 = false;
    creator_cam.zoom_t = 0.0;
    creator_cam.preview_yaw_offset = 0.0;

    let is_editing = creator_mode.is_editing();
    let font_handle = app_font.as_ref().map(|f| f.source());
    let current_subrace = selected_subrace.map_or(CharacterSubrace::default(), |s| s.0);
    let current_app = appearance.map_or_else(CharacterAppearance::default, |a| a.clone());

    let title_str = if is_editing {
        loc.as_ref()
            .map_or("EDIT CHARACTER", |l| l.t("menu.char_creator.edit_title"))
    } else {
        loc.as_ref()
            .map_or("CHOOSE YOUR RACE", |l| l.t("menu.race_selection.title"))
    };
    let subtitle_str = if is_editing {
        loc.as_ref().map_or(
            "Customize your character's appearance (race and origin are locked)",
            |l| l.t("menu.char_creator.edit_subtitle"),
        )
    } else {
        loc.as_ref().map_or(
            "Select your lineage and origin to shape your attributes and traits",
            |l| l.t("menu.race_selection.subtitle"),
        )
    };
    let back_str = loc
        .as_ref()
        .map_or("Back", |l| l.t("menu.race_selection.back"));
    let confirm_str = loc
        .as_ref()
        .map_or("Confirm", |l| l.t("menu.race_selection.confirm"));

    commands
        .spawn((
            RaceSelectionRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(0.0),
                right: px(0.0),
                bottom: px(0.0),
                width: percent(100.0),
                height: percent(100.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Stretch,
                padding: UiRect::axes(px(28.0), px(22.0)),
                row_gap: px(14.0),
                ..default()
            },
            ZIndex(300),
        ))
        .with_children(|root| {
            // Top Floating Title Header (unobtrusive so the 3D hero & campfire shine in the center!)
            root.spawn((
                Pickable::IGNORE,
                Node {
                    width: percent(100.0),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(2.0),
                    ..default()
                },
            ))
            .with_children(|header| {
                header.spawn((
                    Pickable::IGNORE,
                    Text::new(title_str),
                    make_text_font(font_handle.as_ref(), 26.0),
                    TextColor(palette::TEXT_ACCENT),
                    text_shadow_default(),
                ));
                header.spawn((
                    Pickable::IGNORE,
                    Text::new(subtitle_str),
                    make_text_font(font_handle.as_ref(), 13.0),
                    TextColor(palette::TEXT_MUTED),
                    text_shadow_default(),
                ));
            });

            // Split Left / Open Center / Right Body
            root.spawn((
                RaceColumnsContainer,
                Node {
                    flex_grow: 1.0,
                    min_height: px(0.0),
                    width: percent(100.0),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Stretch,
                    ..default()
                },
            ))
            .with_children(|cols| {
                spawn_three_columns(
                    cols,
                    current_subrace,
                    &current_app,
                    active_drawer.0,
                    name_input.focused,
                    name_input.cursor,
                    is_editing,
                    &asset_server,
                    &kit,
                    loc.as_deref(),
                    font_handle.as_ref(),
                    input_atlas.as_deref(),
                );
            });

            // Floating Bottom Footer: Back (bottom-left) & Confirm (bottom-right), center 100% open!
            root.spawn(Node {
                width: percent(100.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|bottom| {
                let actions = [
                    (RaceMenuAction::Back, back_str, false),
                    (RaceMenuAction::Confirm, confirm_str, true),
                ];

                for (action, label, is_primary) in actions {
                    let idle_tex = if is_primary {
                        kit.button_accent.clone()
                    } else {
                        kit.button_idle.clone()
                    };
                    bottom
                        .spawn((
                            Button,
                            Hovered::default(),
                            action,
                            crate::menu::theme::FantasyButtonStyle {
                                idle_tex: Some(idle_tex.clone()),
                                hover_tex: kit.hover_frame.clone(),
                                active: false,
                                idle_text: palette::TEXT_SILVER_BRIGHT,
                                hover_text: Color::WHITE,
                                pressed_text: palette::TEXT_ACCENT,
                            },
                            Node {
                                position_type: PositionType::Relative,
                                width: px(220.0),
                                height: px(46.0),
                                display: Display::Flex,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                        ))
                        .with_children(|btn| {
                            crate::menu::theme::spawn_fantasy_ribbon_bg(
                                btn,
                                idle_tex,
                                BorderRect::axes(24.0, 12.0),
                                Color::WHITE,
                                true,
                            );
                            btn.spawn((
                                Pickable::IGNORE,
                                crate::menu::theme::FantasyButtonText,
                                Text::new(label),
                                make_text_font(font_handle.as_ref(), 18.0),
                                TextColor(palette::TEXT_SILVER_BRIGHT),
                                text_shadow_default(),
                                ZIndex(2),
                            ));
                        });
                }
            });
        });
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_three_columns(
    cols: &mut ChildSpawnerCommands,
    current_subrace: CharacterSubrace,
    appearance: &CharacterAppearance,
    active_drawer: Option<CreatorDrawer>,
    name_focused: bool,
    name_cursor: usize,
    is_editing: bool,
    asset_server: &AssetServer,
    kit: &crate::menu::theme::DarkFantasyUiKit,
    loc: Option<&Localization>,
    font_handle: Option<&FontSource>,
    input_atlas: Option<&crate::core::InputPromptAtlas>,
) {
    let active_race = current_subrace.parent_race();

    let locked_badge = loc.map_or("LOCKED", |l| l.t("menu.char_creator.locked_badge"));
    let select_race_lbl = if is_editing {
        format!(
            "{}  ({})",
            loc.map_or("CORE RACE", |l| l.t("menu.race_selection.select_race"))
                .to_uppercase(),
            locked_badge.to_uppercase()
        )
    } else {
        loc.map_or("CORE RACE", |l| l.t("menu.race_selection.select_race"))
            .to_uppercase()
    };
    let select_subrace_lbl = if is_editing {
        format!(
            "{}  ({})",
            loc.map_or("ORIGIN", |l| l.t("menu.race_selection.select_subrace"))
                .to_uppercase(),
            locked_badge.to_uppercase()
        )
    } else {
        loc.map_or("ORIGIN", |l| l.t("menu.race_selection.select_subrace"))
            .to_uppercase()
    };
    let attrs_lbl = loc.map_or("ATTRIBUTES", |l| l.t("menu.race_selection.attributes"));
    let traits_lbl = loc.map_or("RACIAL TRAITS", |l| l.t("menu.race_selection.traits"));

    // LEFT CLUSTER: Main Left Panel (370px, symmetric with Right Panel) + Optional Attached Cascading Sub-Drawer (275px)
    cols.spawn(Node {
        max_height: percent(100.0),
        flex_shrink: 0.0,
        display: Display::Flex,
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Stretch,
        ..default()
    })
    .with_children(|left_cluster| {
        // MAIN LEFT PANEL (370px)
        left_cluster
            .spawn(Node {
                position_type: PositionType::Relative,
                width: px(370.0),
                min_width: px(340.0),
                max_height: percent(100.0),
                flex_shrink: 0.0,
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .with_children(|panel_outer| {
                crate::menu::theme::spawn_nine_slice_panel(panel_outer, kit);
                panel_outer
                    .spawn((
                        Node {
                            width: percent(100.0),
                            flex_grow: 1.0,
                            min_height: px(0.0),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Column,
                            row_gap: px(9.0),
                            padding: UiRect::all(px(20.0)),
                            overflow: Overflow::scroll_y(),
                            ..default()
                        },
                        ZIndex(2),
                    ))
                    .with_children(|left_panel| {
                        if is_editing {
                            // Clean static identity header in Edit Mode (Name, Race & Origin are permanent — no editable fields or disabled buttons!)
                            let sub_icon = asset_server.load(current_subrace.icon_asset_path());
                            let race_name = active_race.display_name(loc);
                            let origin_name = current_subrace.display_name(loc);
                            let hero_name = if appearance.name.trim().is_empty() {
                                "Adventurer"
                            } else {
                                appearance.name.trim()
                            };
                            left_panel
                                .spawn((
                                    Pickable::IGNORE,
                                    Node {
                                        width: percent(100.0),
                                        padding: UiRect::all(px(12.0)),
                                        border: UiRect::all(px(1.5)),
                                        border_radius: BorderRadius::all(px(6.0)),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        column_gap: px(12.0),
                                        ..default()
                                    },
                                    BackgroundColor(palette::PANEL_INNER_BG),
                                    BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                ))
                                .with_children(|hdr| {
                                    hdr.spawn((
                                        Pickable::IGNORE,
                                        ImageNode {
                                            image: sub_icon,
                                            image_mode: NodeImageMode::Stretch,
                                            ..default()
                                        },
                                        Node {
                                            width: px(44.0),
                                            height: px(44.0),
                                            flex_shrink: 0.0,
                                            ..default()
                                        },
                                    ));
                                    hdr.spawn(Node {
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(3.0),
                                        ..default()
                                    })
                                    .with_children(|col| {
                                        col.spawn((
                                            Pickable::IGNORE,
                                            Text::new(hero_name),
                                            make_text_font(font_handle, 18.0),
                                            TextColor(palette::TEXT_ACCENT),
                                            text_shadow_default(),
                                        ));
                                        col.spawn((
                                            Pickable::IGNORE,
                                            Text::new(format!("{}  ·  {}", race_name, origin_name)),
                                            make_text_font(font_handle, 12.5),
                                            TextColor(palette::TEXT_MUTED),
                                        ));
                                    });
                                });
                        } else {
                            // Character Name Input Box (only during new character creation)
                            let name_lbl =
                                loc.map_or("CHARACTER NAME", |l| l.t("menu.char_creator.name"));
                            let name_ph = loc.map_or("Enter name...", |l| {
                                l.t("menu.char_creator.name_placeholder")
                            });
                            left_panel.spawn((
                                Pickable::IGNORE,
                                Text::new(name_lbl.to_uppercase()),
                                make_text_font(font_handle, 11.0),
                                TextColor(palette::TEXT_MUTED),
                            ));
                            let (display_name, is_placeholder) =
                                crate::menu::text_input::format_text_input_display(
                                    &appearance.name,
                                    name_cursor,
                                    name_focused,
                                    name_ph,
                                );
                            left_panel
                                .spawn((
                                    Button,
                                    Hovered::default(),
                                    CreatorNameInputBox,
                                    Node {
                                        width: percent(100.0),
                                        height: px(32.0),
                                        padding: UiRect::horizontal(px(12.0)),
                                        border: UiRect::all(px(1.5)),
                                        border_radius: BorderRadius::all(px(6.0)),
                                        display: Display::Flex,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(palette::PANEL_INNER_BG),
                                    BorderColor::all(if name_focused {
                                        palette::ACCENT_LINE
                                    } else {
                                        palette::PANEL_BORDER_SUBTLE
                                    }),
                                ))
                                .with_children(|box_node| {
                                    box_node.spawn((
                                        Pickable::IGNORE,
                                        CreatorNameInputText,
                                        Text::new(display_name),
                                        make_text_font(font_handle, 14.0),
                                        TextColor(if is_placeholder {
                                            palette::TEXT_MUTED
                                        } else {
                                            palette::TEXT_PRIMARY
                                        }),
                                    ));
                                });
                            left_panel.spawn((
                                Pickable::IGNORE,
                                Text::new(select_race_lbl.to_uppercase()),
                                make_text_font(font_handle, 12.0),
                                TextColor(palette::TEXT_MUTED),
                            ));

                            // Compact 3-button horizontal row for Human / Elf / Dwarf
                            left_panel
                                .spawn(Node {
                                    width: percent(100.0),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    column_gap: px(8.0),
                                    ..default()
                                })
                                .with_children(|race_row| {
                                    for race in CharacterRace::PLAYABLE {
                                        let is_selected = race == active_race;
                                        let icon = asset_server.load(race.icon_asset_path());
                                        let name = race.display_name(loc);

                                        let (bg, border) = if is_selected {
                                            (palette::BTN_HOVER_BG, palette::ACCENT_LINE)
                                        } else {
                                            (palette::PANEL_INNER_BG, palette::PANEL_BORDER_SUBTLE)
                                        };

                                        race_row
                                            .spawn((
                                                Button,
                                                Hovered::default(),
                                                CoreRaceCardButton(race),
                                                Node {
                                                    flex_grow: 1.0,
                                                    padding: UiRect::axes(px(8.0), px(10.0)),
                                                    border: UiRect::all(px(1.5)),
                                                    border_radius: BorderRadius::all(px(6.0)),
                                                    display: Display::Flex,
                                                    flex_direction: FlexDirection::Column,
                                                    align_items: AlignItems::Center,
                                                    justify_content: JustifyContent::Center,
                                                    row_gap: px(6.0),
                                                    ..default()
                                                },
                                                BackgroundColor(bg),
                                                BorderColor::all(border),
                                            ))
                                            .with_children(|card| {
                                                card.spawn((
                                                    Pickable::IGNORE,
                                                    ImageNode {
                                                        image: icon,
                                                        image_mode: NodeImageMode::Stretch,
                                                        ..default()
                                                    },
                                                    Node {
                                                        width: px(42.0),
                                                        height: px(42.0),
                                                        flex_shrink: 0.0,
                                                        ..default()
                                                    },
                                                ));

                                                card.spawn((
                                                    Pickable::IGNORE,
                                                    CoreRaceCardLabel,
                                                    Text::new(name),
                                                    make_text_font(font_handle, 14.0),
                                                    TextColor(if is_selected {
                                                        palette::TEXT_ACCENT
                                                    } else {
                                                        palette::TEXT_PRIMARY
                                                    }),
                                                    text_shadow_default(),
                                                ));
                                            });
                                    }
                                });

                            let race_name = active_race.display_name(loc);
                            let race_desc = loc.map_or("", |l| l.t(active_race.desc_key()));

                            // Core race lore card
                            left_panel
                                .spawn((
                                    Pickable::IGNORE,
                                    Node {
                                        width: percent(100.0),
                                        padding: UiRect::all(px(12.0)),
                                        border: UiRect::all(px(1.0)),
                                        border_radius: BorderRadius::all(px(6.0)),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Column,
                                        row_gap: px(5.0),
                                        ..default()
                                    },
                                    BackgroundColor(palette::PANEL_INNER_BG),
                                    BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                ))
                                .with_children(|lore| {
                                    lore.spawn((
                                        Pickable::IGNORE,
                                        Text::new(race_name.to_uppercase()),
                                        make_text_font(font_handle, 13.0),
                                        TextColor(palette::TEXT_ACCENT),
                                    ));
                                    lore.spawn((
                                        Pickable::IGNORE,
                                        Text::new(race_desc),
                                        make_text_font(font_handle, 12.0),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                });

                            left_panel.spawn((
                                Pickable::IGNORE,
                                Text::new(select_subrace_lbl.to_uppercase()),
                                make_text_font(font_handle, 12.0),
                                TextColor(palette::TEXT_MUTED),
                                Node {
                                    margin: UiRect::top(px(4.0)),
                                    ..default()
                                },
                            ));

                            // Stacked vertical Origin cards (clean icon + full Origin name on each row!)
                            for subrace in active_race.subraces() {
                                let is_selected = subrace == current_subrace;
                                let icon = asset_server.load(subrace.icon_asset_path());
                                let name = subrace.display_name(loc);

                                let (bg, border) = if is_selected {
                                    (palette::BTN_HOVER_BG, palette::ACCENT_LINE)
                                } else {
                                    (palette::PANEL_INNER_BG, palette::PANEL_BORDER_SUBTLE)
                                };

                                left_panel
                                    .spawn((
                                        Button,
                                        Hovered::default(),
                                        SubraceCardButton(subrace),
                                        Node {
                                            width: percent(100.0),
                                            padding: UiRect::axes(px(12.0), px(7.0)),
                                            border: UiRect::all(px(1.5)),
                                            border_radius: BorderRadius::all(px(6.0)),
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            column_gap: px(10.0),
                                            ..default()
                                        },
                                        BackgroundColor(bg),
                                        BorderColor::all(border),
                                    ))
                                    .with_children(|card| {
                                        card.spawn((
                                            Pickable::IGNORE,
                                            ImageNode {
                                                image: icon,
                                                color: Color::WHITE,
                                                image_mode: NodeImageMode::Stretch,
                                                ..default()
                                            },
                                            Node {
                                                width: px(28.0),
                                                height: px(28.0),
                                                flex_shrink: 0.0,
                                                ..default()
                                            },
                                        ));

                                        card.spawn((
                                            Pickable::IGNORE,
                                            SubraceCardLabel,
                                            Text::new(name),
                                            make_text_font(font_handle, 13.5),
                                            TextColor(if is_selected {
                                                palette::TEXT_ACCENT
                                            } else {
                                                palette::TEXT_PRIMARY
                                            }),
                                            text_shadow_default(),
                                        ));
                                    });
                            }
                        }

                        // Quick Skin Tone swatches right below Origin on Tab 1
                        let skin_lbl =
                            loc.map_or("SKIN TONE", |l| l.t("menu.char_creator.skin_tone"));
                        left_panel.spawn((
                            Pickable::IGNORE,
                            Text::new(skin_lbl.to_uppercase()),
                            make_text_font(font_handle, 11.5),
                            TextColor(palette::TEXT_MUTED),
                            Node {
                                margin: UiRect::top(px(4.0)),
                                ..default()
                            },
                        ));
                        let ramps = skin_ramps_for_origin(current_subrace);
                        left_panel
                            .spawn(Node {
                                width: percent(100.0),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Row,
                                column_gap: px(10.0),
                                ..default()
                            })
                            .with_children(|row| {
                                for (idx, ramp) in ramps.iter().enumerate() {
                                    let is_sel = appearance.skin_tone as usize == idx;
                                    row.spawn((
                                        Button,
                                        Hovered::default(),
                                        SkinToneSwatchButton(idx as u8),
                                        Node {
                                            flex_grow: 1.0,
                                            height: px(30.0),
                                            border: UiRect::all(px(if is_sel { 2.5 } else { 1.5 })),
                                            border_radius: BorderRadius::all(px(6.0)),
                                            ..default()
                                        },
                                        BackgroundColor(ramp.swatch_color()),
                                        BorderColor::all(if is_sel {
                                            palette::ACCENT_LINE
                                        } else {
                                            palette::PANEL_BORDER
                                        }),
                                    ));
                                }
                            });
                        // Settings-style Cascading Sub-Drawer Buttons (Body & Gender >, Hair & Face >, Outfit Colors >)
                        let drawer_items = [
                            (
                                CreatorDrawer::Body,
                                loc.map_or("Body & Gender", |l| {
                                    l.t("menu.char_creator.drawer.body")
                                }),
                            ),
                            (
                                CreatorDrawer::Hair,
                                loc.map_or("Hair & Face", |l| l.t("menu.char_creator.drawer.hair")),
                            ),
                            (
                                CreatorDrawer::Outfit,
                                loc.map_or("Outfit Colors", |l| {
                                    l.t("menu.char_creator.drawer.outfit")
                                }),
                            ),
                        ];

                        left_panel
                            .spawn(Node {
                                width: percent(100.0),
                                margin: UiRect::top(px(4.0)),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                row_gap: px(5.0),
                                ..default()
                            })
                            .with_children(|list| {
                                for (drawer, lbl) in drawer_items {
                                    let is_open = active_drawer == Some(drawer);
                                    list.spawn((
                                        Button,
                                        Hovered::default(),
                                        CreatorDrawerButton(drawer),
                                        Node {
                                            width: percent(100.0),
                                            height: px(32.0),
                                            padding: UiRect::horizontal(px(12.0)),
                                            border: UiRect::all(px(1.5)),
                                            border_radius: BorderRadius::all(px(5.0)),
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            justify_content: JustifyContent::SpaceBetween,
                                            ..default()
                                        },
                                        BackgroundColor(if is_open {
                                            palette::BTN_HOVER_BG
                                        } else {
                                            palette::PANEL_INNER_BG
                                        }),
                                        BorderColor::all(if is_open {
                                            palette::ACCENT_LINE
                                        } else {
                                            palette::PANEL_BORDER_SUBTLE
                                        }),
                                    ))
                                    .with_children(|row| {
                                        row.spawn((
                                            Pickable::IGNORE,
                                            Text::new(lbl),
                                            make_text_font(font_handle, 13.0),
                                            TextColor(if is_open {
                                                palette::TEXT_ACCENT
                                            } else {
                                                palette::TEXT_PRIMARY
                                            }),
                                            text_shadow_default(),
                                        ));
                                        row.spawn((
                                            Pickable::IGNORE,
                                            Text::new(if is_open { "<" } else { ">" }),
                                            make_text_font(font_handle, 13.0),
                                            TextColor(if is_open {
                                                palette::TEXT_ACCENT
                                            } else {
                                                palette::TEXT_MUTED
                                            }),
                                        ));
                                    });
                                }
                            });

                        // Randomize Button right at the bottom of the Main Left Panel
                        let rand_lbl =
                            loc.map_or("Randomize", |l| l.t("menu.char_creator.randomize"));
                        left_panel
                            .spawn((
                                Button,
                                Hovered::default(),
                                CreatorRandomizeButton,
                                crate::menu::theme::FantasyButtonStyle {
                                    idle_tex: Some(kit.button_accent.clone()),
                                    hover_tex: kit.hover_frame.clone(),
                                    active: false,
                                    idle_text: palette::TEXT_SILVER_BRIGHT,
                                    hover_text: Color::WHITE,
                                    pressed_text: palette::TEXT_ACCENT,
                                },
                                Node {
                                    position_type: PositionType::Relative,
                                    width: percent(100.0),
                                    height: px(36.0),
                                    margin: UiRect::top(px(4.0)),
                                    display: Display::Flex,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                            ))
                            .with_children(|btn| {
                                crate::menu::theme::spawn_fantasy_ribbon_bg(
                                    btn,
                                    kit.button_accent.clone(),
                                    BorderRect::axes(24.0, 12.0),
                                    Color::WHITE,
                                    true,
                                );
                                btn.spawn((
                                    Pickable::IGNORE,
                                    crate::menu::theme::FantasyButtonText,
                                    Text::new(rand_lbl.to_uppercase()),
                                    make_text_font(font_handle, 14.0),
                                    TextColor(palette::TEXT_SILVER_BRIGHT),
                                    text_shadow_default(),
                                    ZIndex(2),
                                ));
                            });
                    });
            });

        // ATTACHED CASCADING SUB-DRAWER
        if let Some(drawer) = active_drawer {
            left_cluster
                .spawn(Node {
                    position_type: PositionType::Relative,
                    width: px(275.0),
                    max_height: percent(100.0),
                    margin: UiRect::left(px(8.0)),
                    flex_shrink: 0.0,
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|sub_outer| {
                    crate::menu::theme::spawn_nine_slice_panel(sub_outer, kit);
                    sub_outer
                        .spawn((
                            Node {
                                width: percent(100.0),
                                flex_grow: 1.0,
                                min_height: px(0.0),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                row_gap: px(10.0),
                                padding: UiRect::all(px(18.0)),
                                overflow: Overflow::scroll_y(),
                                ..default()
                            },
                            ZIndex(2),
                        ))
                        .with_children(|sub| match drawer {
                            CreatorDrawer::Body => {
                                let build_lbl = loc
                                    .map_or("BODY BUILD", |l| l.t("menu.char_creator.body_build"));
                                sub.spawn((
                                    Pickable::IGNORE,
                                    Text::new(build_lbl.to_uppercase()),
                                    make_text_font(font_handle, 11.5),
                                    TextColor(palette::TEXT_MUTED),
                                ));
                                sub.spawn(Node {
                                    width: percent(100.0),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(6.0),
                                    ..default()
                                })
                                .with_children(|col| {
                                    for build in BodyBuild::ALL {
                                        let is_sel = appearance.body_build == build;
                                        let lbl = loc.map_or(build.fallback_label(), |l| {
                                            l.t(build.loc_key())
                                        });
                                        col.spawn((
                                            Button,
                                            Hovered::default(),
                                            BodyBuildButton(build),
                                            Node {
                                                width: percent(100.0),
                                                padding: UiRect::axes(px(10.0), px(8.0)),
                                                border: UiRect::all(px(1.5)),
                                                border_radius: BorderRadius::all(px(5.0)),
                                                display: Display::Flex,
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                ..default()
                                            },
                                            BackgroundColor(if is_sel {
                                                palette::BTN_HOVER_BG
                                            } else {
                                                palette::PANEL_INNER_BG
                                            }),
                                            BorderColor::all(if is_sel {
                                                palette::ACCENT_LINE
                                            } else {
                                                palette::PANEL_BORDER_SUBTLE
                                            }),
                                        ))
                                        .with_children(
                                            |btn| {
                                                btn.spawn((
                                                    Pickable::IGNORE,
                                                    Text::new(lbl),
                                                    make_text_font(font_handle, 13.0),
                                                    TextColor(if is_sel {
                                                        palette::TEXT_ACCENT
                                                    } else {
                                                        palette::TEXT_PRIMARY
                                                    }),
                                                ));
                                            },
                                        );
                                    }
                                });

                                let gender_lbl =
                                    loc.map_or("GENDER", |l| l.t("menu.char_creator.gender"));
                                sub.spawn((
                                    Pickable::IGNORE,
                                    Text::new(gender_lbl.to_uppercase()),
                                    make_text_font(font_handle, 11.5),
                                    TextColor(palette::TEXT_MUTED),
                                    Node {
                                        margin: UiRect::top(px(6.0)),
                                        ..default()
                                    },
                                ));
                                sub.spawn(Node {
                                    width: percent(100.0),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(6.0),
                                    ..default()
                                })
                                .with_children(|col| {
                                    for gender in CharacterGender::ALL {
                                        let is_sel = appearance.gender == gender;
                                        let lbl = loc.map_or(gender.fallback_label(), |l| {
                                            l.t(gender.loc_key())
                                        });
                                        col.spawn((
                                            Button,
                                            Hovered::default(),
                                            GenderButton(gender),
                                            Node {
                                                width: percent(100.0),
                                                padding: UiRect::axes(px(10.0), px(8.0)),
                                                border: UiRect::all(px(1.5)),
                                                border_radius: BorderRadius::all(px(5.0)),
                                                display: Display::Flex,
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                ..default()
                                            },
                                            BackgroundColor(if is_sel {
                                                palette::BTN_HOVER_BG
                                            } else {
                                                palette::PANEL_INNER_BG
                                            }),
                                            BorderColor::all(if is_sel {
                                                palette::ACCENT_LINE
                                            } else {
                                                palette::PANEL_BORDER_SUBTLE
                                            }),
                                        ))
                                        .with_children(
                                            |btn| {
                                                btn.spawn((
                                                    Pickable::IGNORE,
                                                    Text::new(lbl),
                                                    make_text_font(font_handle, 13.0),
                                                    TextColor(if is_sel {
                                                        palette::TEXT_ACCENT
                                                    } else {
                                                        palette::TEXT_PRIMARY
                                                    }),
                                                ));
                                            },
                                        );
                                    }
                                });
                                sub.spawn((
                                    Text::new(
                                        loc.map_or("VOICE", |l| l.t("menu.char_creator.voice")),
                                    ),
                                    make_text_font(font_handle, 12.0),
                                    TextColor(palette::TEXT_ACCENT),
                                    Node {
                                        margin: UiRect::top(px(8.0)),
                                        ..default()
                                    },
                                ));
                                sub.spawn(Node {
                                    width: percent(100.0),
                                    display: Display::Grid,
                                    grid_template_columns: RepeatedGridTrack::flex(2, 1.0),
                                    row_gap: px(5.0),
                                    column_gap: px(5.0),
                                    ..default()
                                })
                                .with_children(|grid| {
                                    for voice in crate::player::VoiceProfile::ALL {
                                        let is_sel = appearance.voice == voice;
                                        grid.spawn((
                                            Button,
                                            Hovered::default(),
                                            VoiceButton(voice),
                                            Node {
                                                width: percent(100.0),
                                                padding: UiRect::axes(px(6.0), px(6.0)),
                                                border: UiRect::all(px(1.5)),
                                                border_radius: BorderRadius::all(px(5.0)),
                                                display: Display::Flex,
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                ..default()
                                            },
                                            BackgroundColor(if is_sel {
                                                palette::BTN_HOVER_BG
                                            } else {
                                                palette::PANEL_INNER_BG
                                            }),
                                            BorderColor::all(if is_sel {
                                                palette::ACCENT_LINE
                                            } else {
                                                palette::PANEL_BORDER_SUBTLE
                                            }),
                                        ))
                                        .with_children(
                                            |btn| {
                                                btn.spawn((
                                                    Pickable::IGNORE,
                                                    Text::new(voice.fallback_label()),
                                                    make_text_font(font_handle, 11.0),
                                                    TextColor(if is_sel {
                                                        palette::TEXT_ACCENT
                                                    } else {
                                                        palette::TEXT_PRIMARY
                                                    }),
                                                ));
                                            },
                                        );
                                    }
                                });
                            }
                            CreatorDrawer::Hair => {
                                let hair_lbl = loc
                                    .map_or("HAIR STYLE", |l| l.t("menu.char_creator.hair_style"));
                                let beard_lbl =
                                    loc.map_or("BEARD", |l| l.t("menu.char_creator.beard_style"));
                                let cur_hair = loc
                                    .map_or(appearance.hair_style.fallback_label(), |l| {
                                        l.t(appearance.hair_style.loc_key())
                                    });
                                let cur_beard = loc
                                    .map_or(appearance.beard_style.fallback_label(), |l| {
                                        l.t(appearance.beard_style.loc_key())
                                    });

                                for (title, val, prev_b, next_b) in [
                                    (
                                        hair_lbl,
                                        cur_hair,
                                        HairBeardCycleButton::HairPrev,
                                        HairBeardCycleButton::HairNext,
                                    ),
                                    (
                                        beard_lbl,
                                        cur_beard,
                                        HairBeardCycleButton::BeardPrev,
                                        HairBeardCycleButton::BeardNext,
                                    ),
                                ] {
                                    sub.spawn((
                                        Pickable::IGNORE,
                                        Text::new(title.to_uppercase()),
                                        make_text_font(font_handle, 11.5),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                    sub.spawn((
                                        Node {
                                            width: percent(100.0),
                                            height: px(30.0),
                                            border: UiRect::all(px(1.5)),
                                            border_radius: BorderRadius::all(px(5.0)),
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            justify_content: JustifyContent::SpaceBetween,
                                            ..default()
                                        },
                                        BackgroundColor(palette::PANEL_INNER_BG),
                                        BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                    ))
                                    .with_children(|bar| {
                                        bar.spawn((
                                            Button,
                                            Hovered::default(),
                                            prev_b,
                                            Node {
                                                width: px(28.0),
                                                height: percent(100.0),
                                                display: Display::Flex,
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.14, 0.16, 0.21, 0.65)),
                                        ))
                                        .with_children(
                                            |b| {
                                                crate::menu::theme::spawn_ui_icon(
                                                    b,
                                                    asset_server,
                                                    crate::menu::theme::UiIcon::ChevronLeft,
                                                    13.0,
                                                    palette::TEXT_ACCENT,
                                                );
                                            },
                                        );
                                        bar.spawn((
                                            Pickable::IGNORE,
                                            Text::new(val),
                                            make_text_font(font_handle, 12.5),
                                            TextColor(palette::TEXT_PRIMARY),
                                        ));
                                        bar.spawn((
                                            Button,
                                            Hovered::default(),
                                            next_b,
                                            Node {
                                                width: px(28.0),
                                                height: percent(100.0),
                                                display: Display::Flex,
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.14, 0.16, 0.21, 0.65)),
                                        ))
                                        .with_children(
                                            |b| {
                                                crate::menu::theme::spawn_ui_icon(
                                                    b,
                                                    asset_server,
                                                    crate::menu::theme::UiIcon::ChevronRight,
                                                    13.0,
                                                    palette::TEXT_ACCENT,
                                                );
                                            },
                                        );
                                    });
                                }

                                // Hair Color (2 rows of 5 large swatches!)
                                let hc_lbl = loc
                                    .map_or("HAIR COLOR", |l| l.t("menu.char_creator.hair_color"));
                                sub.spawn((
                                    Pickable::IGNORE,
                                    Text::new(hc_lbl.to_uppercase()),
                                    make_text_font(font_handle, 11.5),
                                    TextColor(palette::TEXT_MUTED),
                                    Node {
                                        margin: UiRect::top(px(4.0)),
                                        ..default()
                                    },
                                ));
                                for row_idx in 0..2 {
                                    sub.spawn(Node {
                                        width: percent(100.0),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        column_gap: px(6.0),
                                        ..default()
                                    })
                                    .with_children(|row| {
                                        for c in 0..5 {
                                            let idx = row_idx * 5 + c;
                                            let rgb = crate::player::appearance::HAIR_COLORS[idx];
                                            let is_sel = appearance.hair_color as usize == idx;
                                            row.spawn((
                                                Button,
                                                Hovered::default(),
                                                HairColorSwatchButton(idx as u8),
                                                Node {
                                                    flex_grow: 1.0,
                                                    height: px(28.0),
                                                    border: UiRect::all(px(if is_sel {
                                                        2.5
                                                    } else {
                                                        1.0
                                                    })),
                                                    border_radius: BorderRadius::all(px(5.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgb_u8(
                                                    rgb[0], rgb[1], rgb[2],
                                                )),
                                                BorderColor::all(if is_sel {
                                                    palette::ACCENT_LINE
                                                } else {
                                                    palette::PANEL_BORDER
                                                }),
                                            ));
                                        }
                                    });
                                }

                                // Eye Color (2 rows of 5 large swatches!)
                                let ec_lbl =
                                    loc.map_or("EYE COLOR", |l| l.t("menu.char_creator.eye_color"));
                                sub.spawn((
                                    Pickable::IGNORE,
                                    Text::new(ec_lbl.to_uppercase()),
                                    make_text_font(font_handle, 11.5),
                                    TextColor(palette::TEXT_MUTED),
                                    Node {
                                        margin: UiRect::top(px(4.0)),
                                        ..default()
                                    },
                                ));
                                for row_idx in 0..2 {
                                    sub.spawn(Node {
                                        width: percent(100.0),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        column_gap: px(6.0),
                                        ..default()
                                    })
                                    .with_children(|row| {
                                        for c in 0..5 {
                                            let idx = row_idx * 5 + c;
                                            let rgb = crate::player::appearance::EYE_COLORS[idx];
                                            let is_sel = appearance.eye_color as usize == idx;
                                            row.spawn((
                                                Button,
                                                Hovered::default(),
                                                EyeColorSwatchButton(idx as u8),
                                                Node {
                                                    flex_grow: 1.0,
                                                    height: px(28.0),
                                                    border: UiRect::all(px(if is_sel {
                                                        2.5
                                                    } else {
                                                        1.0
                                                    })),
                                                    border_radius: BorderRadius::all(px(5.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgb_u8(
                                                    rgb[0], rgb[1], rgb[2],
                                                )),
                                                BorderColor::all(if is_sel {
                                                    palette::ACCENT_LINE
                                                } else {
                                                    palette::PANEL_BORDER
                                                }),
                                            ));
                                        }
                                    });
                                }
                            }
                            CreatorDrawer::Outfit => {
                                let pri_lbl = loc.map_or("TUNIC COLOR", |l| {
                                    l.t("menu.char_creator.outfit_primary")
                                });
                                sub.spawn((
                                    Pickable::IGNORE,
                                    Text::new(pri_lbl.to_uppercase()),
                                    make_text_font(font_handle, 11.5),
                                    TextColor(palette::TEXT_MUTED),
                                ));
                                for row_idx in 0..2 {
                                    sub.spawn(Node {
                                        width: percent(100.0),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        column_gap: px(6.0),
                                        ..default()
                                    })
                                    .with_children(|row| {
                                        for c in 0..5 {
                                            let idx = row_idx * 5 + c;
                                            let rgb = crate::player::appearance::OUTFIT_COLORS[idx];
                                            let is_sel = appearance.outfit_primary as usize == idx;
                                            row.spawn((
                                                Button,
                                                Hovered::default(),
                                                OutfitPrimarySwatchButton(idx as u8),
                                                Node {
                                                    flex_grow: 1.0,
                                                    height: px(30.0),
                                                    border: UiRect::all(px(if is_sel {
                                                        2.5
                                                    } else {
                                                        1.0
                                                    })),
                                                    border_radius: BorderRadius::all(px(5.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgb_u8(
                                                    rgb[0], rgb[1], rgb[2],
                                                )),
                                                BorderColor::all(if is_sel {
                                                    palette::ACCENT_LINE
                                                } else {
                                                    palette::PANEL_BORDER
                                                }),
                                            ));
                                        }
                                    });
                                }

                                let sec_lbl = loc.map_or("TRIM & TROUSERS", |l| {
                                    l.t("menu.char_creator.outfit_secondary")
                                });
                                sub.spawn((
                                    Pickable::IGNORE,
                                    Text::new(sec_lbl.to_uppercase()),
                                    make_text_font(font_handle, 11.5),
                                    TextColor(palette::TEXT_MUTED),
                                    Node {
                                        margin: UiRect::top(px(8.0)),
                                        ..default()
                                    },
                                ));
                                for row_idx in 0..2 {
                                    sub.spawn(Node {
                                        width: percent(100.0),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        column_gap: px(6.0),
                                        ..default()
                                    })
                                    .with_children(|row| {
                                        for c in 0..5 {
                                            let idx = row_idx * 5 + c;
                                            let rgb = crate::player::appearance::OUTFIT_COLORS[idx];
                                            let is_sel =
                                                appearance.outfit_secondary as usize == idx;
                                            row.spawn((
                                                Button,
                                                Hovered::default(),
                                                OutfitSecondarySwatchButton(idx as u8),
                                                Node {
                                                    flex_grow: 1.0,
                                                    height: px(30.0),
                                                    border: UiRect::all(px(if is_sel {
                                                        2.5
                                                    } else {
                                                        1.0
                                                    })),
                                                    border_radius: BorderRadius::all(px(5.0)),
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgb_u8(
                                                    rgb[0], rgb[1], rgb[2],
                                                )),
                                                BorderColor::all(if is_sel {
                                                    palette::ACCENT_LINE
                                                } else {
                                                    palette::PANEL_BORDER
                                                }),
                                            ));
                                        }
                                    });
                                }
                            }
                        });
                });
        }
    });

    // CENTER OPEN VIEWPORT: 360° Turntable Drag + Scroll-Wheel Zoom (mouse tilemap icons + readable hint)
    let drag_hint = loc.map_or("Drag to rotate 360°  •  Scroll to zoom", |l| {
        l.t("menu.char_creator.drag_hint")
    });
    let mut hint_parts = drag_hint.split('•');
    let rotate_hint = hint_parts.next().unwrap_or("Drag to rotate 360°").trim();
    let zoom_hint = hint_parts.next().unwrap_or("Scroll to zoom").trim();

    cols.spawn((
        Button,
        Hovered::default(),
        CenterRotateZone,
        Node {
            flex_grow: 1.0,
            height: percent(100.0),
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::FlexEnd,
            align_items: AlignItems::Center,
            padding: UiRect::bottom(px(8.0)),
            ..default()
        },
        BackgroundColor(Color::NONE),
    ))
    .with_children(|center| {
        center
            .spawn((
                Pickable::IGNORE,
                Node {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(18.0),
                    padding: UiRect::axes(px(14.0), px(6.0)),
                    ..default()
                },
            ))
            .with_children(|row| {
                row.spawn((
                    Pickable::IGNORE,
                    Node {
                        display: Display::Flex,
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(6.0),
                        ..default()
                    },
                ))
                .with_children(|g| {
                    if let Some(atlas) = input_atlas {
                        crate::core::spawn_input_prompt(
                            g,
                            atlas,
                            crate::core::DynamicInputPrompt::Mouse(MouseButton::Left),
                            None,
                            24.0,
                        );
                    }
                    g.spawn((
                        Pickable::IGNORE,
                        Text::new(rotate_hint),
                        make_text_font(font_handle, 17.0),
                        TextColor(palette::TEXT_SILVER_BRIGHT),
                        text_shadow_default(),
                    ));
                });

                row.spawn((
                    Pickable::IGNORE,
                    Node {
                        display: Display::Flex,
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(6.0),
                        ..default()
                    },
                ))
                .with_children(|g| {
                    if let Some(atlas) = input_atlas {
                        crate::core::spawn_input_prompt(
                            g,
                            atlas,
                            crate::core::DynamicInputPrompt::Mouse(MouseButton::Middle),
                            None,
                            24.0,
                        );
                    }
                    g.spawn((
                        Pickable::IGNORE,
                        Text::new(zoom_hint),
                        make_text_font(font_handle, 17.0),
                        TextColor(palette::TEXT_SILVER_BRIGHT),
                        text_shadow_default(),
                    ));
                });
            });
    });

    // RIGHT PANEL: Exact 370px symmetric width with Main Left Panel!
    cols.spawn(Node {
        position_type: PositionType::Relative,
        width: px(370.0),
        min_width: px(340.0),
        max_height: percent(100.0),
        flex_shrink: 0.0,
        display: Display::Flex,
        flex_direction: FlexDirection::Column,
        ..default()
    })
    .with_children(|right_outer| {
        crate::menu::theme::spawn_nine_slice_panel(right_outer, kit);
        right_outer
            .spawn((
                Node {
                    width: percent(100.0),
                    flex_grow: 1.0,
                    min_height: px(0.0),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(12.0),
                    padding: UiRect::all(px(20.0)),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ZIndex(2),
            ))
            .with_children(|col3| {
                let sub_icon = asset_server.load(current_subrace.icon_asset_path());
                let sub_name = current_subrace.display_name(loc);
                let parent_name = active_race.display_name(loc);
                let sub_desc = loc.map_or("", |l| l.t(current_subrace.desc_key()));
                let attrs = current_subrace.attributes();

                // Identity header
                col3.spawn(Node {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(14.0),
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn((
                        Pickable::IGNORE,
                        ImageNode {
                            image: sub_icon,
                            image_mode: NodeImageMode::Stretch,
                            ..default()
                        },
                        Node {
                            width: px(48.0),
                            height: px(48.0),
                            flex_shrink: 0.0,
                            ..default()
                        },
                    ));

                    hdr.spawn(Node {
                        display: Display::Flex,
                        flex_direction: FlexDirection::Column,
                        row_gap: px(2.0),
                        ..default()
                    })
                    .with_children(|title_col| {
                        title_col.spawn((
                            Pickable::IGNORE,
                            Text::new(sub_name),
                            make_text_font(font_handle, 20.0),
                            TextColor(palette::TEXT_ACCENT),
                            text_shadow_default(),
                        ));
                        title_col.spawn((
                            Pickable::IGNORE,
                            Text::new(parent_name.to_uppercase()),
                            make_text_font(font_handle, 12.0),
                            TextColor(palette::TEXT_MUTED),
                        ));
                    });
                });

                crate::menu::theme::spawn_divider_h(
                    col3,
                    kit,
                    percent(100.0),
                    UiRect::vertical(px(2.0)),
                    Color::WHITE,
                );

                // Subrace description
                col3.spawn((
                    Pickable::IGNORE,
                    Text::new(sub_desc),
                    make_text_font(font_handle, 13.0),
                    TextColor(palette::TEXT_PRIMARY),
                ));

                // Attributes Grid (2 columns)
                col3.spawn(Node {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6.0),
                    ..default()
                })
                .with_children(|attr_sec| {
                    attr_sec.spawn((
                        Pickable::IGNORE,
                        Text::new(attrs_lbl.to_uppercase()),
                        make_text_font(font_handle, 12.0),
                        TextColor(palette::TEXT_MUTED),
                    ));

                    let stat_entries = [
                        (
                            loc.map_or("Health", |l| l.t("attr.health")),
                            format!("{}", attrs.max_health),
                            attrs.max_health > 100,
                            attrs.max_health < 100,
                        ),
                        (
                            loc.map_or("Stamina", |l| l.t("attr.stamina")),
                            format!("{}", attrs.max_stamina),
                            attrs.max_stamina > 105,
                            attrs.max_stamina < 105,
                        ),
                        (
                            loc.map_or("Defense", |l| l.t("attr.defense")),
                            format!("{}", attrs.defense),
                            attrs.defense > 5,
                            attrs.defense < 5,
                        ),
                        (
                            loc.map_or("Move Speed", |l| l.t("attr.move_speed")),
                            format!("{}%", (attrs.move_speed_multiplier * 100.0).round() as i32),
                            attrs.move_speed_multiplier > 1.001,
                            attrs.move_speed_multiplier < 0.999,
                        ),
                        (
                            loc.map_or("Jump Height", |l| l.t("attr.jump_height")),
                            format!("{:.2}b", attrs.jump_height_blocks),
                            attrs.jump_height_blocks > 1.35,
                            attrs.jump_height_blocks < 1.20,
                        ),
                        (
                            loc.map_or("Step Noise", |l| l.t("attr.footstep_noise")),
                            format!(
                                "{}%",
                                (attrs.footstep_noise_multiplier * 100.0).round() as i32
                            ),
                            attrs.footstep_noise_multiplier < 0.99,
                            attrs.footstep_noise_multiplier > 1.01,
                        ),
                        (
                            loc.map_or("Swim Speed", |l| l.t("attr.swim_speed")),
                            format!("{}%", (attrs.swim_speed_multiplier * 100.0).round() as i32),
                            attrs.swim_speed_multiplier > 1.001,
                            attrs.swim_speed_multiplier < 0.999,
                        ),
                        (
                            loc.map_or("Mining Speed", |l| l.t("attr.mining_speed")),
                            format!(
                                "{}%",
                                (attrs.mining_speed_multiplier * 100.0).round() as i32
                            ),
                            attrs.mining_speed_multiplier > 1.001,
                            attrs.mining_speed_multiplier < 0.999,
                        ),
                        (
                            loc.map_or("Mining Reach", |l| l.t("attr.reach_bonus")),
                            format!("+{:.2}b", attrs.reach_bonus_blocks),
                            attrs.reach_bonus_blocks > 0.01,
                            false,
                        ),
                        (
                            loc.map_or("Cave Vision", |l| l.t("attr.cave_vision")),
                            format!("+{}%", (attrs.cave_vision_bonus * 100.0).round() as i32),
                            attrs.cave_vision_bonus > 0.01,
                            false,
                        ),
                        (
                            loc.map_or("Fall Resistance", |l| l.t("attr.fall_resistance")),
                            format!("+{}%", (attrs.fall_damage_reduction * 100.0).round() as i32),
                            attrs.fall_damage_reduction > 0.01,
                            false,
                        ),
                        (
                            loc.map_or("Knockback Res.", |l| l.t("attr.knockback_res")),
                            format!("+{}%", (attrs.knockback_resistance * 100.0).round() as i32),
                            attrs.knockback_resistance > 0.01,
                            false,
                        ),
                        (
                            loc.map_or("Cold Resistance", |l| l.t("attr.cold_res")),
                            format!("+{}%", (attrs.cold_resistance * 100.0).round() as i32),
                            attrs.cold_resistance > 0.01,
                            false,
                        ),
                        (
                            loc.map_or("Heat Resistance", |l| l.t("attr.heat_res")),
                            format!("+{}%", (attrs.heat_resistance * 100.0).round() as i32),
                            attrs.heat_resistance > 0.01,
                            false,
                        ),
                        (
                            loc.map_or("XP Gain", |l| l.t("attr.xp_gain")),
                            format!(
                                "+{}%",
                                ((attrs.xp_gain_multiplier - 1.0) * 100.0).round() as i32
                            ),
                            attrs.xp_gain_multiplier > 1.001,
                            false,
                        ),
                        (
                            loc.map_or("Inventory Slots", |l| l.t("attr.inventory_slots")),
                            format!("{} / 36", attrs.carry_slots),
                            attrs.carry_slots > 27,
                            false,
                        ),
                    ];

                    attr_sec
                        .spawn(Node {
                            display: Display::Grid,
                            grid_template_columns: vec![GridTrack::fr(1.0), GridTrack::fr(1.0)],
                            column_gap: px(8.0),
                            row_gap: px(6.0),
                            width: percent(100.0),
                            ..default()
                        })
                        .with_children(|grid| {
                            for (label, value, is_bonus, is_penalty) in stat_entries {
                                let val_color = if is_bonus {
                                    palette::TEXT_ACCENT
                                } else if is_penalty {
                                    Color::srgb(0.88, 0.56, 0.50)
                                } else {
                                    palette::TEXT_PRIMARY
                                };

                                grid.spawn((
                                    Pickable::IGNORE,
                                    Node {
                                        width: percent(100.0),
                                        height: px(28.0),
                                        padding: UiRect::horizontal(px(10.0)),
                                        border_radius: BorderRadius::all(px(4.0)),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        justify_content: JustifyContent::SpaceBetween,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(palette::PANEL_INNER_BG),
                                ))
                                .with_children(|row| {
                                    row.spawn((
                                        Pickable::IGNORE,
                                        Text::new(label),
                                        make_text_font(font_handle, 12.0),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                    row.spawn((
                                        Pickable::IGNORE,
                                        Text::new(value),
                                        make_text_font(font_handle, 13.0),
                                        TextColor(val_color),
                                    ));
                                });
                            }
                        });
                });

                // Racial Traits
                col3.spawn(Node {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6.0),
                    ..default()
                })
                .with_children(|trait_sec| {
                    trait_sec.spawn((
                        Pickable::IGNORE,
                        Text::new(traits_lbl.to_uppercase()),
                        make_text_font(font_handle, 12.0),
                        TextColor(palette::TEXT_MUTED),
                    ));

                    for (name_key, desc_key) in current_subrace.trait_keys() {
                        let t_name = loc.map_or(name_key, |l| l.t(name_key));
                        let t_desc = loc.map_or(desc_key, |l| l.t(desc_key));

                        trait_sec
                            .spawn((
                                Pickable::IGNORE,
                                Node {
                                    width: percent(100.0),
                                    padding: UiRect::axes(px(12.0), px(9.0)),
                                    border: UiRect::all(px(1.0)),
                                    border_radius: BorderRadius::all(px(5.0)),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(3.0),
                                    ..default()
                                },
                                BackgroundColor(palette::PANEL_INNER_BG),
                                BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                            ))
                            .with_children(|card| {
                                card.spawn((
                                    Pickable::IGNORE,
                                    Text::new(t_name),
                                    make_text_font(font_handle, 13.0),
                                    TextColor(palette::TEXT_ACCENT),
                                ));
                                card.spawn((
                                    Pickable::IGNORE,
                                    Text::new(t_desc),
                                    make_text_font(font_handle, 12.0),
                                    TextColor(palette::TEXT_MUTED),
                                ));
                            });
                    }
                });
            });
    });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn rebuild_race_selection_columns(
    mut commands: Commands,
    creator_mode: Res<CharacterCreatorMode>,
    selected_subrace: Res<SelectedSubrace>,
    appearance: Res<CharacterAppearance>,
    active_drawer: Res<ActiveCreatorDrawer>,
    name_input: Res<CreatorNameInputState>,
    asset_server: Res<AssetServer>,
    kit: Res<crate::menu::theme::DarkFantasyUiKit>,
    loc: Option<Res<Localization>>,
    app_font: Option<Res<AppFont>>,
    input_atlas: Option<Res<crate::core::InputPromptAtlas>>,
    container_query: Query<(Entity, Option<&Children>), With<RaceColumnsContainer>>,
    added_container_q: Query<Entity, Added<RaceColumnsContainer>>,
    mut name_box_q: Query<&mut BorderColor, With<CreatorNameInputBox>>,
    mut name_text_q: Query<(&mut Text, &mut TextColor), With<CreatorNameInputText>>,
    mut last_structural: Local<
        Option<(
            CharacterSubrace,
            crate::player::CharacterGender,
            crate::player::VoiceProfile,
            u8,
            u8,
            u8,
            (u8, u8),
            crate::player::HairStyle,
            crate::player::BeardStyle,
            crate::player::BodyBuild,
            Option<CreatorDrawer>,
            bool,
        )>,
    >,
) {
    let structural = (
        selected_subrace.0,
        appearance.gender,
        appearance.voice,
        appearance.skin_tone,
        appearance.eye_color,
        appearance.hair_color,
        (appearance.outfit_primary, appearance.outfit_secondary),
        appearance.hair_style,
        appearance.beard_style,
        appearance.body_build,
        active_drawer.0,
        creator_mode.is_editing(),
    );

    // OnEnter already spawned `RaceColumnsContainer` with the latest state; record snapshot and skip 1st-frame teardown.
    if !added_container_q.is_empty() {
        *last_structural = Some(structural);
        return;
    }

    if !selected_subrace.is_changed()
        && !appearance.is_changed()
        && !active_drawer.is_changed()
        && !name_input.is_changed()
        && !creator_mode.is_changed()
    {
        return;
    }

    // Fast path: only name or focus changed — update the name input widget in-place without rebuilding all 3 columns.
    if last_structural.as_ref() == Some(&structural) {
        let next_border = BorderColor::all(if name_input.focused {
            palette::ACCENT_LINE
        } else {
            palette::PANEL_BORDER_SUBTLE
        });
        for mut b in &mut name_box_q {
            if *b != next_border {
                *b = next_border;
            }
        }
        let name_ph = loc.as_deref().map_or("Enter name...", |l| {
            l.t("menu.char_creator.name_placeholder")
        });
        let (display_name, is_placeholder) = crate::menu::text_input::format_text_input_display(
            &appearance.name,
            name_input.cursor,
            name_input.focused,
            name_ph,
        );
        let next_color = if is_placeholder {
            palette::TEXT_MUTED
        } else {
            palette::TEXT_PRIMARY
        };
        for (mut txt, mut col) in &mut name_text_q {
            if txt.0 != display_name {
                txt.0 = display_name.clone();
            }
            if col.0 != next_color {
                col.0 = next_color;
            }
        }
        return;
    }

    *last_structural = Some(structural);

    let font_handle = app_font.as_ref().map(|f| f.source());
    for (container, children) in &container_query {
        if let Some(children) = children {
            for child in children.iter() {
                commands.entity(child).despawn();
            }
        }
        commands.entity(container).with_children(|cols| {
            spawn_three_columns(
                cols,
                selected_subrace.0,
                &appearance,
                active_drawer.0,
                name_input.focused,
                name_input.cursor,
                creator_mode.is_editing(),
                &asset_server,
                &kit,
                loc.as_deref(),
                font_handle.as_ref(),
                input_atlas.as_deref(),
            );
        });
    }
}

pub(super) fn sync_creator_confirm_modal(
    mut commands: Commands,
    confirm_modal: Res<CreatorConfirmModalState>,
    existing_q: Query<Entity, With<CreatorConfirmModalRoot>>,
    loc: Option<Res<Localization>>,
    app_font: Option<Res<AppFont>>,
    kit: Res<crate::menu::theme::DarkFantasyUiKit>,
) {
    if !confirm_modal.is_changed() {
        return;
    }

    for e in &existing_q {
        commands.entity(e).despawn();
    }

    if !confirm_modal.0 {
        return;
    }

    let font_handle = app_font.as_ref().map(|f| f.source());
    let title = loc.as_ref().map_or("Finalize Character?", |l| {
        l.t("menu.char_creator.confirm_title")
    });
    let body = loc.as_ref().map_or(
        "Are you sure? Name, Race, and Origin cannot be changed after creation.",
        |l| l.t("menu.char_creator.confirm_body"),
    );
    let cancel_lbl = loc
        .as_ref()
        .map_or("Cancel", |l| l.t("menu.char_creator.confirm_cancel"));
    let create_lbl = loc
        .as_ref()
        .map_or("Create", |l| l.t("menu.char_creator.confirm_create"));

    commands
        .spawn((
            CreatorConfirmModalRoot,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(0.0),
                right: px(0.0),
                bottom: px(0.0),
                display: Display::Flex,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.015, 0.025, 0.78)),
            GlobalZIndex(450),
        ))
        .with_children(|overlay| {
            overlay
                .spawn(Node {
                    position_type: PositionType::Relative,
                    width: px(440.0),
                    padding: UiRect::all(px(28.0)),
                    ..default()
                })
                .with_children(|card_outer| {
                    crate::menu::theme::spawn_nine_slice_panel(card_outer, &kit);
                    card_outer
                        .spawn((
                            Node {
                                width: percent(100.0),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: px(14.0),
                                ..default()
                            },
                            ZIndex(2),
                        ))
                        .with_children(|card| {
                            card.spawn((
                                Pickable::IGNORE,
                                Text::new(title),
                                make_text_font(font_handle.as_ref(), 22.0),
                                TextColor(palette::TEXT_SILVER_BRIGHT),
                                text_shadow_default(),
                            ));
                            crate::menu::theme::spawn_divider_h(
                                card,
                                &kit,
                                percent(100.0),
                                UiRect::vertical(px(2.0)),
                                Color::WHITE,
                            );
                            card.spawn((
                                Pickable::IGNORE,
                                Text::new(body),
                                TextLayout::justify(Justify::Center),
                                make_text_font(font_handle.as_ref(), 14.0),
                                TextColor(palette::TEXT_PRIMARY),
                            ));
                            card.spawn(Node {
                                width: percent(100.0),
                                margin: UiRect::top(px(6.0)),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Row,
                                column_gap: px(12.0),
                                ..default()
                            })
                            .with_children(|row| {
                                row.spawn((
                                    Button,
                                    Hovered::default(),
                                    CreatorConfirmModalAction::Cancel,
                                    crate::menu::theme::FantasyButtonStyle {
                                        idle_tex: Some(kit.button_idle.clone()),
                                        hover_tex: kit.hover_frame.clone(),
                                        active: false,
                                        idle_text: palette::TEXT_SILVER_BRIGHT,
                                        hover_text: Color::WHITE,
                                        pressed_text: palette::TEXT_ACCENT,
                                    },
                                    Node {
                                        position_type: PositionType::Relative,
                                        flex_grow: 1.0,
                                        height: px(42.0),
                                        display: Display::Flex,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        ..default()
                                    },
                                ))
                                .with_children(|b| {
                                    crate::menu::theme::spawn_fantasy_ribbon_bg(
                                        b,
                                        kit.button_idle.clone(),
                                        BorderRect::axes(24.0, 12.0),
                                        Color::WHITE,
                                        true,
                                    );
                                    b.spawn((
                                        Pickable::IGNORE,
                                        crate::menu::theme::FantasyButtonText,
                                        Text::new(cancel_lbl),
                                        make_text_font(font_handle.as_ref(), 15.5),
                                        TextColor(palette::TEXT_SILVER_BRIGHT),
                                        text_shadow_default(),
                                        ZIndex(2),
                                    ));
                                });

                                row.spawn((
                                    Button,
                                    Hovered::default(),
                                    CreatorConfirmModalAction::Create,
                                    crate::menu::theme::FantasyButtonStyle {
                                        idle_tex: Some(kit.button_accent.clone()),
                                        hover_tex: kit.hover_frame.clone(),
                                        active: false,
                                        idle_text: palette::TEXT_SILVER_BRIGHT,
                                        hover_text: Color::WHITE,
                                        pressed_text: palette::TEXT_ACCENT,
                                    },
                                    Node {
                                        position_type: PositionType::Relative,
                                        flex_grow: 1.0,
                                        height: px(42.0),
                                        display: Display::Flex,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        ..default()
                                    },
                                ))
                                .with_children(|b| {
                                    crate::menu::theme::spawn_fantasy_ribbon_bg(
                                        b,
                                        kit.button_accent.clone(),
                                        BorderRect::axes(24.0, 12.0),
                                        Color::WHITE,
                                        true,
                                    );
                                    b.spawn((
                                        Pickable::IGNORE,
                                        crate::menu::theme::FantasyButtonText,
                                        Text::new(create_lbl),
                                        make_text_font(font_handle.as_ref(), 15.5),
                                        TextColor(palette::TEXT_SILVER_BRIGHT),
                                        text_shadow_default(),
                                        ZIndex(2),
                                    ));
                                });
                            });
                        });
                });
        });
}
