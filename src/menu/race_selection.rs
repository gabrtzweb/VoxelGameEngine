use bevy::{
    input::keyboard::{Key, KeyboardInput},
    input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel},
    picking::{Pickable, hover::Hovered},
    prelude::*,
    ui::Pressed,
    ui_widgets::Button,
};

use crate::{
    audio::UiSound,
    core::{AppFont, Localization, text_shadow_default},
    player::{
        BodyBuild, CharacterAppearance, CharacterGender, CharacterRace, CharacterReady,
        CharacterRoster, CharacterSubrace, SelectedRace, SelectedSubrace, skin_ramps_for_origin,
    },
};

use super::{MenuState, main_menu::MainMenuPhase, theme::palette};

#[derive(Component)]
pub struct RaceSelectionRoot;

#[derive(Component)]
struct RaceColumnsContainer;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct CoreRaceCardButton(pub CharacterRace);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct SubraceCardButton(pub CharacterSubrace);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
struct SkinToneSwatchButton(u8);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
struct BodyBuildButton(BodyBuild);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
struct GenderButton(CharacterGender);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum HairBeardCycleButton {
    HairPrev,
    HairNext,
    BeardPrev,
    BeardNext,
}

/// Controls whether the Character Creator is creating a brand-new hero or editing an existing saved one.
/// When editing (`EditExisting`), Race and Origin are locked while Name, Skin Tone, and all visual options stay editable.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CharacterCreatorMode {
    #[default]
    CreateNew,
    EditExisting(usize),
}

impl CharacterCreatorMode {
    pub fn is_editing(self) -> bool {
        matches!(self, Self::EditExisting(_))
    }
}

/// Camera & turntable state shared with `src/menu/diorama.rs` and `src/player/model.rs`.
#[derive(Resource, Default)]
pub struct CharacterCreatorCameraState {
    /// Continuous zoom factor: `0.0` = Full Body, `1.0` = Face Close-Up (controlled by scroll wheel).
    pub zoom_t: f32,
    pub preview_yaw_offset: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum CreatorDrawer {
    Body,
    Hair,
    Outfit,
}

#[derive(Resource, Default)]
struct ActiveCreatorDrawer(Option<CreatorDrawer>);

#[derive(Resource, Default)]
struct CreatorNameInputState {
    focused: bool,
    just_unfocused: bool,
}

#[derive(Resource, Default)]
struct CreatorConfirmModalState(bool);

#[derive(Component)]
struct CreatorConfirmModalRoot;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum CreatorConfirmModalAction {
    Cancel,
    Create,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
struct CreatorDrawerButton(CreatorDrawer);

#[derive(Component)]
struct CreatorNameInputBox;

#[derive(Component)]
struct CreatorNameInputText;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
struct EyeColorSwatchButton(u8);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
struct OutfitPrimarySwatchButton(u8);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
struct OutfitSecondarySwatchButton(u8);

#[derive(Component)]
struct CreatorRandomizeButton;

#[derive(Component)]
struct CenterRotateZone;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
struct HairColorSwatchButton(u8);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum RaceMenuAction {
    Back,
    Confirm,
}

#[derive(Component)]
struct CoreRaceCardLabel;

#[derive(Component)]
struct SubraceCardLabel;

pub struct RaceSelectionMenuPlugin;

impl Plugin for RaceSelectionMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CharacterCreatorMode>()
            .init_resource::<CharacterCreatorCameraState>()
            .init_resource::<ActiveCreatorDrawer>()
            .init_resource::<CreatorNameInputState>()
            .init_resource::<CreatorConfirmModalState>()
            .add_systems(OnEnter(MenuState::RaceSelection), spawn_race_selection_menu)
            .add_systems(
                OnExit(MenuState::RaceSelection),
                despawn_race_selection_menu,
            )
            .add_systems(
                Update,
                (
                    handle_creator_name_typing,
                    handle_center_turntable_drag,
                    handle_race_selection_buttons,
                    sync_creator_confirm_modal,
                    rebuild_race_selection_columns,
                    update_core_race_card_hover,
                    update_subrace_card_hover,
                )
                    .chain()
                    .run_if(in_state(MenuState::RaceSelection)),
            );
    }
}

fn make_text_font(font_handle: Option<&FontSource>, size: f32) -> TextFont {
    let mut tf = TextFont {
        font_size: FontSize::Px(size),
        ..default()
    };
    if let Some(font) = font_handle {
        tf.font = font.clone();
    }
    tf
}

fn spawn_race_selection_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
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
                    is_editing,
                    &asset_server,
                    loc.as_deref(),
                    font_handle.as_ref(),
                    input_atlas.as_deref(),
                );
            });

            // Floating Bottom Footer: Back (bottom-left) & Confirm (bottom-right), center 100% open!
            let kit = crate::menu::theme::DarkFantasyUiKit::load(&asset_server);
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
fn spawn_three_columns(
    cols: &mut ChildSpawnerCommands,
    current_subrace: CharacterSubrace,
    appearance: &CharacterAppearance,
    active_drawer: Option<CreatorDrawer>,
    name_focused: bool,
    is_editing: bool,
    asset_server: &AssetServer,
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

    let kit = crate::menu::theme::DarkFantasyUiKit::load(asset_server);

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
                crate::menu::theme::spawn_nine_slice_panel(panel_outer, &kit);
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
                    let name_lbl = loc.map_or("CHARACTER NAME", |l| l.t("menu.char_creator.name"));
                let name_ph = loc.map_or("Enter name...", |l| {
                    l.t("menu.char_creator.name_placeholder")
                });
                left_panel.spawn((
                    Pickable::IGNORE,
                    Text::new(name_lbl.to_uppercase()),
                    make_text_font(font_handle, 11.0),
                    TextColor(palette::TEXT_MUTED),
                ));
                let display_name = if name_focused {
                    format!("{}|", appearance.name)
                } else if appearance.name.is_empty() {
                    name_ph.to_string()
                } else {
                    appearance.name.clone()
                };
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
                            TextColor(if appearance.name.is_empty() && !name_focused {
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

        // Compact 3-button horizontal row for Human / Elf / Dwarf (BG3-style!)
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
        let skin_lbl = loc.map_or("SKIN TONE", |l| l.t("menu.char_creator.skin_tone"));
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
                        loc.map_or("Body & Gender", |l| l.t("menu.char_creator.drawer.body")),
                    ),
                    (
                        CreatorDrawer::Hair,
                        loc.map_or("Hair & Face", |l| l.t("menu.char_creator.drawer.hair")),
                    ),
                    (
                        CreatorDrawer::Outfit,
                        loc.map_or("Outfit Colors", |l| l.t("menu.char_creator.drawer.outfit")),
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
                let rand_lbl = loc.map_or("Randomize", |l| l.t("menu.char_creator.randomize"));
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
                    crate::menu::theme::spawn_nine_slice_panel(sub_outer, &kit);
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
                        let build_lbl =
                            loc.map_or("BODY BUILD", |l| l.t("menu.char_creator.body_build"));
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
                                let lbl =
                                    loc.map_or(build.fallback_label(), |l| l.t(build.loc_key()));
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
                                .with_children(|btn| {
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
                                });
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
                                let lbl =
                                    loc.map_or(gender.fallback_label(), |l| l.t(gender.loc_key()));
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
                                .with_children(|btn| {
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
                                });
                            }
                        });
                    }
                    CreatorDrawer::Hair => {
                        let hair_lbl =
                            loc.map_or("HAIR STYLE", |l| l.t("menu.char_creator.hair_style"));
                        let beard_lbl =
                            loc.map_or("BEARD", |l| l.t("menu.char_creator.beard_style"));
                        let cur_hair = loc.map_or(appearance.hair_style.fallback_label(), |l| {
                            l.t(appearance.hair_style.loc_key())
                        });
                        let cur_beard = loc.map_or(appearance.beard_style.fallback_label(), |l| {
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
                                .with_children(|b| {
                                    b.spawn((
                                        Pickable::IGNORE,
                                        Text::new("<"),
                                        make_text_font(font_handle, 13.0),
                                        TextColor(palette::TEXT_ACCENT),
                                    ));
                                });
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
                                .with_children(|b| {
                                    b.spawn((
                                        Pickable::IGNORE,
                                        Text::new(">"),
                                        make_text_font(font_handle, 13.0),
                                        TextColor(palette::TEXT_ACCENT),
                                    ));
                                });
                            });
                        }

                        // Hair Color (2 rows of 5 large swatches!)
                        let hc_lbl =
                            loc.map_or("HAIR COLOR", |l| l.t("menu.char_creator.hair_color"));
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
                                            border: UiRect::all(px(if is_sel { 2.5 } else { 1.0 })),
                                            border_radius: BorderRadius::all(px(5.0)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgb_u8(rgb[0], rgb[1], rgb[2])),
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
                                            border: UiRect::all(px(if is_sel { 2.5 } else { 1.0 })),
                                            border_radius: BorderRadius::all(px(5.0)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgb_u8(rgb[0], rgb[1], rgb[2])),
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
                                            border: UiRect::all(px(if is_sel { 2.5 } else { 1.0 })),
                                            border_radius: BorderRadius::all(px(5.0)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgb_u8(rgb[0], rgb[1], rgb[2])),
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
                                    let is_sel = appearance.outfit_secondary as usize == idx;
                                    row.spawn((
                                        Button,
                                        Hovered::default(),
                                        OutfitSecondarySwatchButton(idx as u8),
                                        Node {
                                            flex_grow: 1.0,
                                            height: px(30.0),
                                            border: UiRect::all(px(if is_sel { 2.5 } else { 1.0 })),
                                            border_radius: BorderRadius::all(px(5.0)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgb_u8(rgb[0], rgb[1], rgb[2])),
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
        crate::menu::theme::spawn_nine_slice_panel(right_outer, &kit);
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
            &kit,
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
fn rebuild_race_selection_columns(
    mut commands: Commands,
    creator_mode: Res<CharacterCreatorMode>,
    selected_subrace: Res<SelectedSubrace>,
    appearance: Res<CharacterAppearance>,
    active_drawer: Res<ActiveCreatorDrawer>,
    name_input: Res<CreatorNameInputState>,
    asset_server: Res<AssetServer>,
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
        let name_ph = loc
            .as_deref()
            .map_or("Enter name...", |l| l.t("menu.char_creator.name_placeholder"));
        let display_name = if name_input.focused {
            format!("{}|", appearance.name)
        } else if appearance.name.is_empty() {
            name_ph.to_string()
        } else {
            appearance.name.clone()
        };
        let next_color = if appearance.name.is_empty() && !name_input.focused {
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
                creator_mode.is_editing(),
                &asset_server,
                loc.as_deref(),
                font_handle.as_ref(),
                input_atlas.as_deref(),
            );
        });
    }
}

fn despawn_race_selection_menu(
    mut commands: Commands,
    query: Query<Entity, With<RaceSelectionRoot>>,
    modal_q: Query<Entity, With<CreatorConfirmModalRoot>>,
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
    for entity in &query {
        commands.entity(entity).despawn();
    }
    for entity in &modal_q {
        commands.entity(entity).despawn();
    }
}

fn sync_creator_confirm_modal(
    mut commands: Commands,
    confirm_modal: Res<CreatorConfirmModalState>,
    existing_q: Query<Entity, With<CreatorConfirmModalRoot>>,
    loc: Option<Res<Localization>>,
    app_font: Option<Res<AppFont>>,
    asset_server: Res<AssetServer>,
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
    let kit = crate::menu::theme::DarkFantasyUiKit::load(&asset_server);
    let title = loc
        .as_ref()
        .map_or("Finalize Character?", |l| l.t("menu.char_creator.confirm_title"));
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

fn handle_creator_name_typing(
    mut key_evr: MessageReader<KeyboardInput>,
    mut name_input: ResMut<CreatorNameInputState>,
    mut appearance: ResMut<CharacterAppearance>,
) {
    name_input.just_unfocused = false;
    if !name_input.focused {
        key_evr.clear();
        return;
    }

    for ev in key_evr.read() {
        if !ev.state.is_pressed() {
            continue;
        }
        match &ev.logical_key {
            Key::Backspace => {
                appearance.name.pop();
            }
            Key::Enter | Key::Escape => {
                name_input.focused = false;
                name_input.just_unfocused = true;
            }
            Key::Space => {
                if appearance.name.chars().count() < 20 && !appearance.name.is_empty() {
                    appearance.name.push(' ');
                }
            }
            Key::Character(s) => {
                for ch in s.chars() {
                    if appearance.name.chars().count() < 20
                        && (ch.is_alphanumeric() || ch == '-' || ch == '\'' || ch == ' ')
                    {
                        appearance.name.push(ch);
                    }
                }
            }
            _ => {}
        }
    }
}

fn handle_center_turntable_drag(
    mouse: Res<ButtonInput<MouseButton>>,
    mut motion_evr: MessageReader<MouseMotion>,
    mut wheel_evr: MessageReader<MouseWheel>,
    center_q: Query<&Hovered, With<CenterRotateZone>>,
    mut creator_cam: ResMut<CharacterCreatorCameraState>,
    mut dragging: Local<bool>,
) {
    let mut dx = 0.0f32;
    for ev in motion_evr.read() {
        dx += ev.delta.x;
    }

    let center_hovered = center_q.iter().any(|h| h.get());
    if mouse.just_pressed(MouseButton::Left) && center_hovered {
        *dragging = true;
    }
    if !mouse.pressed(MouseButton::Left) {
        *dragging = false;
    }
    if *dragging && dx.abs() > 0.001 {
        creator_cam.preview_yaw_offset += dx * 0.011;
    }

    // Scroll wheel zooms smoothly between Full Body (0.0) and Face Close-Up (1.0)
    for ev in wheel_evr.read() {
        if center_hovered {
            let delta = match ev.unit {
                MouseScrollUnit::Line => ev.y * 0.16,
                MouseScrollUnit::Pixel => ev.y * 0.003,
            };
            creator_cam.zoom_t = (creator_cam.zoom_t + delta).clamp(0.0, 1.0);
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn handle_race_selection_buttons(
    (
        drawer_buttons,
        name_box_q,
        core_race_buttons,
        subrace_buttons,
        skin_buttons,
        build_buttons,
        gender_buttons,
        cycle_buttons,
    ): (
        Query<(&Hovered, &CreatorDrawerButton), With<Button>>,
        Query<&Hovered, With<CreatorNameInputBox>>,
        Query<(&Hovered, &CoreRaceCardButton), With<Button>>,
        Query<(&Hovered, &SubraceCardButton), With<Button>>,
        Query<(&Hovered, &SkinToneSwatchButton), With<Button>>,
        Query<(&Hovered, &BodyBuildButton), With<Button>>,
        Query<(&Hovered, &GenderButton), With<Button>>,
        Query<(&Hovered, &HairBeardCycleButton), With<Button>>,
    ),
    (
        hair_color_buttons,
        eye_color_buttons,
        outfit_pri_buttons,
        outfit_sec_buttons,
        randomize_buttons,
        action_buttons,
        modal_buttons,
    ): (
        Query<(&Hovered, &HairColorSwatchButton), With<Button>>,
        Query<(&Hovered, &EyeColorSwatchButton), With<Button>>,
        Query<(&Hovered, &OutfitPrimarySwatchButton), With<Button>>,
        Query<(&Hovered, &OutfitSecondarySwatchButton), With<Button>>,
        Query<&Hovered, With<CreatorRandomizeButton>>,
        Query<(&Hovered, &RaceMenuAction), With<Button>>,
        Query<(&Hovered, &CreatorConfirmModalAction), With<Button>>,
    ),
    (time, mouse, keyboard, creator_mode, mut active_drawer, mut name_input, mut confirm_modal): (
        Res<Time<Real>>,
        Res<ButtonInput<MouseButton>>,
        Res<ButtonInput<KeyCode>>,
        Res<CharacterCreatorMode>,
        ResMut<ActiveCreatorDrawer>,
        ResMut<CreatorNameInputState>,
        ResMut<CreatorConfirmModalState>,
    ),
    (mut roster, mut selected_race, mut selected_subrace, mut appearance, mut character_ready): (
        ResMut<CharacterRoster>,
        ResMut<SelectedRace>,
        ResMut<SelectedSubrace>,
        ResMut<CharacterAppearance>,
        ResMut<CharacterReady>,
    ),
    mut main_menu_phase: ResMut<MainMenuPhase>,
    mut next_state: ResMut<NextState<MenuState>>,
    mut commands: Commands,
) {
    let left_clicked = mouse.just_pressed(MouseButton::Left);
    let escape_pressed = keyboard.just_pressed(KeyCode::Escape);
    let enter_pressed =
        keyboard.just_pressed(KeyCode::Enter) || keyboard.just_pressed(KeyCode::NumpadEnter);

    let revert_to_active_roster =
        |roster: &CharacterRoster,
         selected_race: &mut SelectedRace,
         selected_subrace: &mut SelectedSubrace,
         appearance: &mut CharacterAppearance,
         character_ready: &mut CharacterReady| {
            if let Some(active) = roster.active() {
                selected_subrace.0 = active.origin;
                selected_race.0 = active.origin.rig_race();
                *appearance = active.appearance.clone();
                character_ready.0 = true;
            } else {
                character_ready.0 = false;
            }
        };

    let commit_character = |roster: &mut CharacterRoster,
                            mode: CharacterCreatorMode,
                            selected_race: &mut SelectedRace,
                            selected_subrace: &SelectedSubrace,
                            appearance: &mut CharacterAppearance,
                            character_ready: &mut CharacterReady| {
        if appearance.name.trim().is_empty() {
            appearance.name = "Adventurer".to_string();
        }
        selected_race.0 = selected_subrace.0.rig_race();
        match mode {
            CharacterCreatorMode::CreateNew => {
                roster.add_character(selected_subrace.0, appearance.clone());
            }
            CharacterCreatorMode::EditExisting(idx) => {
                roster.update_character(idx, appearance.clone());
            }
        }
        character_ready.0 = !roster.characters.is_empty();
    };

    // If the creation confirmation modal is open, handle ONLY modal inputs!
    if confirm_modal.0 {
        if escape_pressed {
            commands.trigger(UiSound::Click);
            confirm_modal.0 = false;
            return;
        }
        if enter_pressed {
            commands.trigger(UiSound::Click);
            confirm_modal.0 = false;
            commit_character(
                &mut roster,
                *creator_mode,
                &mut selected_race,
                &selected_subrace,
                &mut appearance,
                &mut character_ready,
            );
            *main_menu_phase = MainMenuPhase::ActionMenu;
            next_state.set(MenuState::MainMenu);
            return;
        }
        if left_clicked {
            for (hovered, m_action) in &modal_buttons {
                if hovered.get() {
                    commands.trigger(UiSound::Click);
                    confirm_modal.0 = false;
                    if *m_action == CreatorConfirmModalAction::Create {
                        commit_character(
                            &mut roster,
                            *creator_mode,
                            &mut selected_race,
                            &selected_subrace,
                            &mut appearance,
                            &mut character_ready,
                        );
                        *main_menu_phase = MainMenuPhase::ActionMenu;
                        next_state.set(MenuState::MainMenu);
                    }
                    return;
                }
            }
        }
        return;
    }

    let input_blocked_by_name = name_input.focused || name_input.just_unfocused;

    if !input_blocked_by_name && escape_pressed {
        commands.trigger(UiSound::Click);
        if active_drawer.0.is_some() {
            active_drawer.0 = None;
            return;
        }
        revert_to_active_roster(
            &roster,
            &mut selected_race,
            &mut selected_subrace,
            &mut appearance,
            &mut character_ready,
        );
        *main_menu_phase = MainMenuPhase::ActionMenu;
        next_state.set(MenuState::MainMenu);
        return;
    }

    if !input_blocked_by_name && enter_pressed {
        commands.trigger(UiSound::Click);
        if creator_mode.is_editing() {
            commit_character(
                &mut roster,
                *creator_mode,
                &mut selected_race,
                &selected_subrace,
                &mut appearance,
                &mut character_ready,
            );
            *main_menu_phase = MainMenuPhase::ActionMenu;
            next_state.set(MenuState::MainMenu);
        } else {
            confirm_modal.0 = true;
        }
        return;
    }

    if !left_clicked {
        return;
    }

    // Focus/unfocus Character Name input
    let clicked_name = name_box_q.iter().any(|h| h.get());
    if clicked_name {
        if !name_input.focused {
            commands.trigger(UiSound::Click);
            name_input.focused = true;
        }
        return;
    } else if name_input.focused {
        name_input.focused = false;
    }

    // Toggle Settings-style cascading appearance drawer
    for (hovered, drawer_btn) in &drawer_buttons {
        if hovered.get() {
            commands.trigger(UiSound::Click);
            if active_drawer.0 == Some(drawer_btn.0) {
                active_drawer.0 = None;
            } else {
                active_drawer.0 = Some(drawer_btn.0);
            }
            return;
        }
    }

    // Race & Origin are LOCKED when editing an existing saved character!
    if !creator_mode.is_editing() {
        for (hovered, core_btn) in &core_race_buttons {
            if hovered.get() {
                let default_sub = core_btn.0.default_subrace();
                if selected_subrace.0.parent_race() != core_btn.0 {
                    selected_subrace.0 = default_sub;
                    selected_race.0 = default_sub.rig_race();
                    appearance.apply_origin_defaults(default_sub);
                }
                return;
            }
        }

        for (hovered, sub_btn) in &subrace_buttons {
            if hovered.get() {
                if selected_subrace.0 != sub_btn.0 {
                    selected_subrace.0 = sub_btn.0;
                    selected_race.0 = sub_btn.0.rig_race();
                    appearance.apply_origin_defaults(sub_btn.0);
                }
                return;
            }
        }
    }

    for (hovered, skin_btn) in &skin_buttons {
        if hovered.get() {
            if appearance.skin_tone != skin_btn.0 {
                commands.trigger(UiSound::Click);
                appearance.skin_tone = skin_btn.0;
            }
            return;
        }
    }

    for (hovered, build_btn) in &build_buttons {
        if hovered.get() {
            if appearance.body_build != build_btn.0 {
                commands.trigger(UiSound::Click);
                appearance.body_build = build_btn.0;
            }
            return;
        }
    }

    for (hovered, gender_btn) in &gender_buttons {
        if hovered.get() {
            if appearance.gender != gender_btn.0 {
                commands.trigger(UiSound::Click);
                appearance.gender = gender_btn.0;
                if gender_btn.0 == CharacterGender::Feminine {
                    appearance.beard_style = crate::player::BeardStyle::None;
                }
            }
            return;
        }
    }

    for (hovered, cyc_btn) in &cycle_buttons {
        if hovered.get() {
            commands.trigger(UiSound::Click);
            match cyc_btn {
                HairBeardCycleButton::HairPrev => {
                    appearance.hair_style = appearance.hair_style.prev();
                }
                HairBeardCycleButton::HairNext => {
                    appearance.hair_style = appearance.hair_style.next();
                }
                HairBeardCycleButton::BeardPrev => {
                    appearance.beard_style = appearance.beard_style.prev();
                }
                HairBeardCycleButton::BeardNext => {
                    appearance.beard_style = appearance.beard_style.next();
                }
            }
            return;
        }
    }

    for (hovered, hc_btn) in &hair_color_buttons {
        if hovered.get() {
            if appearance.hair_color != hc_btn.0 {
                commands.trigger(UiSound::Click);
                appearance.hair_color = hc_btn.0;
            }
            return;
        }
    }

    for (hovered, ec_btn) in &eye_color_buttons {
        if hovered.get() {
            if appearance.eye_color != ec_btn.0 {
                commands.trigger(UiSound::Click);
                appearance.eye_color = ec_btn.0;
            }
            return;
        }
    }

    for (hovered, pri_btn) in &outfit_pri_buttons {
        if hovered.get() {
            if appearance.outfit_primary != pri_btn.0 {
                commands.trigger(UiSound::Click);
                appearance.outfit_primary = pri_btn.0;
            }
            return;
        }
    }

    for (hovered, sec_btn) in &outfit_sec_buttons {
        if hovered.get() {
            if appearance.outfit_secondary != sec_btn.0 {
                commands.trigger(UiSound::Click);
                appearance.outfit_secondary = sec_btn.0;
            }
            return;
        }
    }

    for hovered in &randomize_buttons {
        if hovered.get() {
            commands.trigger(UiSound::Click);
            let mut s = (time.elapsed_secs_f64() * 1_000_000.0) as u64
                ^ ((appearance.skin_tone as u64) << 3)
                ^ ((appearance.hair_color as u64) << 7)
                ^ 0x9E37_79B9_7F4A_7C15;
            let mut next_u = || -> usize {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                s as usize
            };
            let ramp_count = skin_ramps_for_origin(selected_subrace.0).len().max(1);
            appearance.skin_tone = (next_u() % ramp_count) as u8;
            appearance.body_build = BodyBuild::ALL[next_u() % BodyBuild::ALL.len()];
            appearance.gender = CharacterGender::ALL[next_u() % CharacterGender::ALL.len()];
            appearance.hair_style =
                crate::player::HairStyle::ALL[next_u() % crate::player::HairStyle::ALL.len()];
            appearance.beard_style = if appearance.gender == CharacterGender::Feminine {
                crate::player::BeardStyle::None
            } else {
                crate::player::BeardStyle::ALL[next_u() % crate::player::BeardStyle::ALL.len()]
            };
            appearance.hair_color =
                (next_u() % crate::player::appearance::HAIR_COLORS.len()) as u8;
            appearance.eye_color = (next_u() % crate::player::appearance::EYE_COLORS.len()) as u8;
            appearance.outfit_primary =
                (next_u() % crate::player::appearance::OUTFIT_COLORS.len()) as u8;
            appearance.outfit_secondary =
                (next_u() % crate::player::appearance::OUTFIT_COLORS.len()) as u8;
            return;
        }
    }

    for (hovered, action) in &action_buttons {
        if hovered.get() {
            match action {
                RaceMenuAction::Back => {
                    revert_to_active_roster(
                        &roster,
                        &mut selected_race,
                        &mut selected_subrace,
                        &mut appearance,
                        &mut character_ready,
                    );
                    *main_menu_phase = MainMenuPhase::ActionMenu;
                    next_state.set(MenuState::MainMenu);
                }
                RaceMenuAction::Confirm => {
                    if creator_mode.is_editing() {
                        commit_character(
                            &mut roster,
                            *creator_mode,
                            &mut selected_race,
                            &selected_subrace,
                            &mut appearance,
                            &mut character_ready,
                        );
                        *main_menu_phase = MainMenuPhase::ActionMenu;
                        next_state.set(MenuState::MainMenu);
                    } else {
                        confirm_modal.0 = true;
                    }
                }
            }
            return;
        }
    }
}

fn update_core_race_card_hover(
    creator_mode: Res<CharacterCreatorMode>,
    selected_subrace: Res<SelectedSubrace>,
    mut cards: Query<
        (
            &Hovered,
            Has<Pressed>,
            &CoreRaceCardButton,
            &mut BorderColor,
            &mut BackgroundColor,
            &Children,
        ),
        With<Button>,
    >,
    mut labels: Query<&mut TextColor, With<CoreRaceCardLabel>>,
) {
    if creator_mode.is_editing() {
        return;
    }
    let active_race = selected_subrace.0.parent_race();
    for (hovered, is_pressed, btn, mut border, mut bg, children) in &mut cards {
        let is_current = btn.0 == active_race;
        let is_active = hovered.get() || is_pressed;

        if is_active || is_current {
            *border = BorderColor::all(palette::ACCENT_LINE);
            *bg = BackgroundColor(palette::BTN_HOVER_BG);
        } else {
            *border = BorderColor::all(palette::PANEL_BORDER_SUBTLE);
            *bg = BackgroundColor(palette::PANEL_INNER_BG);
        }

        for child in children.iter() {
            if let Ok(mut text_color) = labels.get_mut(child) {
                text_color.0 = if is_active || is_current {
                    palette::TEXT_ACCENT
                } else {
                    palette::TEXT_PRIMARY
                };
            }
        }
    }
}

fn update_subrace_card_hover(
    creator_mode: Res<CharacterCreatorMode>,
    selected_subrace: Res<SelectedSubrace>,
    mut cards: Query<
        (
            &Hovered,
            Has<Pressed>,
            &SubraceCardButton,
            &mut BorderColor,
            &mut BackgroundColor,
            &Children,
        ),
        With<Button>,
    >,
    mut labels: Query<&mut TextColor, With<SubraceCardLabel>>,
) {
    if creator_mode.is_editing() {
        return;
    }
    for (hovered, is_pressed, btn, mut border, mut bg, children) in &mut cards {
        let is_current = btn.0 == selected_subrace.0;
        let is_active = hovered.get() || is_pressed;

        if is_active || is_current {
            *border = BorderColor::all(palette::ACCENT_LINE);
            *bg = BackgroundColor(palette::BTN_HOVER_BG);
        } else {
            *border = BorderColor::all(palette::PANEL_BORDER_SUBTLE);
            *bg = BackgroundColor(palette::PANEL_INNER_BG);
        }

        for child in children.iter() {
            if let Ok(mut text_color) = labels.get_mut(child) {
                text_color.0 = if is_active || is_current {
                    palette::TEXT_ACCENT
                } else {
                    palette::TEXT_PRIMARY
                };
            }
        }
    }
}
