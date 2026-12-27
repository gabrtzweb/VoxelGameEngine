use bevy::prelude::*;

/// Unified Dark Fantasy UI theme palette: Obsidian Charcoal, Cold Silver, and Crimson.
pub mod palette {
    use bevy::prelude::Color;

    pub const PANEL_BG: Color = Color::srgba(0.055, 0.048, 0.062, 0.94);
    pub const PANEL_HEADER_BG: Color = Color::srgba(0.082, 0.066, 0.086, 0.98);
    pub const PANEL_INNER_BG: Color = Color::srgba(0.038, 0.034, 0.044, 0.95);
    pub const PANEL_BORDER: Color = Color::srgba(0.62, 0.65, 0.70, 0.92);
    pub const PANEL_BORDER_SUBTLE: Color = Color::srgba(0.30, 0.32, 0.36, 0.88);

    pub const BAR_BG: Color = Color::srgba(0.045, 0.040, 0.052, 0.94);
    pub const BAR_BORDER: Color = Color::srgba(0.46, 0.49, 0.54, 0.90);

    pub const DRAWER_COL1_BG: Color = Color::srgba(0.040, 0.036, 0.048, 0.95);
    pub const DRAWER_COL2_BG: Color = Color::srgba(0.055, 0.048, 0.062, 0.94);
    pub const DRAWER_COL3_BG: Color = Color::srgba(0.070, 0.060, 0.076, 0.93);
    pub const DRAWER_DIVIDER: Color = Color::srgba(0.36, 0.38, 0.43, 0.85);
    pub const NAV_ITEM_HOVER_BG: Color = Color::srgba(0.28, 0.06, 0.09, 0.62);
    pub const NAV_ITEM_ACTIVE_BG: Color = Color::srgba(0.38, 0.08, 0.11, 0.88);
    pub const ACCENT_LINE: Color = Color::srgb(0.84, 0.20, 0.25);

    pub const DRAWER_COL1_WIDTH: f32 = 310.0;
    pub const DRAWER_COL2_WIDTH: f32 = 310.0;
    pub const DRAWER_COL3_WIDTH: f32 = 480.0;

    pub const SLOT_BG: Color = Color::srgba(0.072, 0.064, 0.082, 0.92);
    pub const SLOT_EMPTY_BG: Color = Color::srgba(0.050, 0.044, 0.056, 0.88);
    pub const SLOT_BORDER: Color = Color::srgba(0.42, 0.44, 0.49, 0.92);
    pub const SLOT_HOVER_BG: Color = Color::srgba(0.26, 0.07, 0.10, 0.92);
    pub const SLOT_HOVER_BORDER: Color = Color::srgba(0.86, 0.88, 0.92, 1.0);
    pub const SLOT_SELECTED_BG: Color = Color::srgba(0.22, 0.06, 0.08, 0.96);
    pub const SLOT_SELECTED_BORDER: Color = Color::srgba(0.86, 0.22, 0.27, 1.0);

    pub const BTN_NORMAL_BG: Color = Color::srgba(0.082, 0.072, 0.092, 0.95);
    pub const BTN_NORMAL_BORDER: Color = Color::srgba(0.46, 0.49, 0.54, 0.92);
    pub const BTN_HOVER_BG: Color = Color::srgba(0.26, 0.07, 0.10, 0.96);
    pub const BTN_HOVER_BORDER: Color = Color::srgba(0.86, 0.88, 0.92, 1.0);
    pub const BTN_PRESSED_BG: Color = Color::srgba(0.16, 0.04, 0.06, 1.0);
    pub const BTN_ACTIVE_BG: Color = Color::srgba(0.32, 0.08, 0.12, 0.98);
    pub const BTN_ACTIVE_BORDER: Color = Color::srgba(0.88, 0.24, 0.29, 1.0);

    pub const TAB_IDLE_BG: Color = Color::srgba(0.072, 0.064, 0.080, 0.92);
    pub const TAB_IDLE_BORDER: Color = Color::srgba(0.36, 0.38, 0.43, 0.90);
    pub const TAB_ACTIVE_BG: Color = Color::srgba(0.28, 0.07, 0.10, 0.98);
    pub const TAB_ACTIVE_BORDER: Color = Color::srgba(0.86, 0.22, 0.27, 1.0);

    pub const SCROLLER_TRACK_BG: Color = Color::srgba(0.040, 0.036, 0.046, 0.95);
    pub const SCROLLER_THUMB_BG: Color = Color::srgba(0.42, 0.44, 0.49, 0.96);
    pub const SCROLLER_THUMB_BORDER: Color = Color::srgba(0.74, 0.77, 0.82, 1.0);

    pub const HEALTH_BG: Color = Color::srgba(0.06, 0.04, 0.05, 0.95);
    pub const HEALTH_FILL: Color = Color::srgba(0.76, 0.16, 0.21, 1.0);

    pub const TEXT_PRIMARY: Color = Color::srgb(0.91, 0.90, 0.89);
    pub const TEXT_ACCENT: Color = Color::srgb(0.90, 0.27, 0.32);
    pub const TEXT_MUTED: Color = Color::srgb(0.58, 0.59, 0.63);

    pub const TEXT_SILVER_BRIGHT: Color = Color::srgb(0.95, 0.96, 0.98);
    pub const TEXT_NAV_IDLE: Color = Color::srgb(0.88, 0.89, 0.92);
    pub const CRIMSON_BG: Color = Color::srgba(0.30, 0.06, 0.09, 0.88);
    pub const CRIMSON_BG_HOVER: Color = Color::srgba(0.44, 0.09, 0.13, 0.96);
    pub const CRIMSON_BORDER: Color = Color::srgba(0.82, 0.22, 0.27, 0.96);
    pub const SILVER_BORDER_BRIGHT: Color = Color::srgba(0.88, 0.90, 0.94, 1.0);

    pub const BANNER_OBS_BG: Color =
        Color::srgba(9.0 / 255.0, 8.0 / 255.0, 11.0 / 255.0, 250.0 / 255.0);

    // Subtle weathered stone sidebar palette (high contrast over #5e5e5e-#636363 stone)
    pub const STONE_TEXT_MUTED: Color = Color::srgb(0.86, 0.87, 0.90);
    pub const STONE_DIVIDER: Color = Color::srgba(0.14, 0.14, 0.16, 0.85);
    pub const STONE_CARD_BG: Color = Color::srgba(0.06, 0.058, 0.070, 0.90);
}

/// Pure-code button styling component supporting Obsidian/Silver/Crimson states.
#[derive(Component, Clone, Copy, Debug)]
pub struct ThemedButton {
    pub normal_bg: Color,
    pub normal_border: Color,
    pub hover_bg: Color,
    pub hover_border: Color,
    pub pressed_bg: Color,
}

impl Default for ThemedButton {
    fn default() -> Self {
        Self {
            normal_bg: palette::BTN_NORMAL_BG,
            normal_border: palette::BTN_NORMAL_BORDER,
            hover_bg: palette::BTN_HOVER_BG,
            hover_border: palette::BTN_HOVER_BORDER,
            pressed_bg: palette::BTN_PRESSED_BG,
        }
    }
}

impl ThemedButton {
    pub const fn subtle() -> Self {
        Self {
            normal_bg: palette::SLOT_BG,
            normal_border: palette::SLOT_BORDER,
            hover_bg: palette::BTN_HOVER_BG,
            hover_border: palette::BTN_HOVER_BORDER,
            pressed_bg: palette::BTN_PRESSED_BG,
        }
    }

    pub const fn crimson() -> Self {
        Self {
            normal_bg: palette::CRIMSON_BG,
            normal_border: palette::CRIMSON_BORDER,
            hover_bg: palette::CRIMSON_BG_HOVER,
            hover_border: palette::SILVER_BORDER_BRIGHT,
            pressed_bg: palette::BTN_PRESSED_BG,
        }
    }

    pub fn colors(self, hovered: bool, pressed: bool) -> (Color, Color) {
        if pressed {
            (self.pressed_bg, self.hover_border)
        } else if hovered {
            (self.hover_bg, self.hover_border)
        } else {
            (self.normal_bg, self.normal_border)
        }
    }
}

/// Shared modular Hi-Bit pixel art texture handles for the Dark Fantasy UI kit.
#[derive(Resource, Clone)]
pub struct DarkFantasyUiKit {
    pub banner_edge_left: Handle<Image>,
    pub banner_edge_right: Handle<Image>,
    pub banner_center_tile: Handle<Image>,
    pub stone_menubar_tile: Handle<Image>,
    pub stone_sidebar_tile: Handle<Image>,
    pub stone_sidebar_edge_right: Handle<Image>,
    pub tab_underline_left: Handle<Image>,
    pub tab_underline_line: Handle<Image>,
    pub tab_underline_center: Handle<Image>,
    pub tab_underline_right: Handle<Image>,
    pub icon_check: Handle<Image>,
    pub panel_9slice: Handle<Image>,
    pub card_9slice: Handle<Image>,
    pub divider_h_left: Handle<Image>,
    pub divider_h_line: Handle<Image>,
    pub divider_h_center: Handle<Image>,
    pub divider_h_right: Handle<Image>,
    pub divider_v_top: Handle<Image>,
    pub divider_v_line: Handle<Image>,
    pub divider_v_center: Handle<Image>,
    pub divider_v_bottom: Handle<Image>,
    pub hover_frame: Handle<Image>,
    pub button_idle: Handle<Image>,
    pub button_accent: Handle<Image>,
    pub button_square_idle: Handle<Image>,
    pub button_square_hover: Handle<Image>,
    pub button_square_accent: Handle<Image>,
    pub ui_chevron_left: Handle<Image>,
    pub ui_chevron_right: Handle<Image>,
    pub ui_close: Handle<Image>,
}

impl DarkFantasyUiKit {
    pub fn load(asset_server: &AssetServer) -> Self {
        Self {
            banner_edge_left: asset_server
                .load("textures/interfaces/containers/banner_edge_left.png"),
            banner_edge_right: asset_server
                .load("textures/interfaces/containers/banner_edge_right.png"),
            banner_center_tile: asset_server
                .load("textures/interfaces/containers/banner_center_tile.png"),
            stone_menubar_tile: asset_server
                .load("textures/interfaces/containers/stone_menubar_tile.png"),
            stone_sidebar_tile: asset_server
                .load("textures/interfaces/containers/stone_sidebar_tile.png"),
            stone_sidebar_edge_right: asset_server
                .load("textures/interfaces/containers/stone_sidebar_edge_right.png"),
            tab_underline_left: asset_server
                .load("textures/interfaces/containers/tab_underline_left.png"),
            tab_underline_line: asset_server
                .load("textures/interfaces/containers/tab_underline_line.png"),
            tab_underline_center: asset_server
                .load("textures/interfaces/containers/tab_underline_center.png"),
            tab_underline_right: asset_server
                .load("textures/interfaces/containers/tab_underline_right.png"),
            icon_check: asset_server.load("textures/interfaces/icons/icon_check.png"),
            panel_9slice: asset_server.load("textures/interfaces/containers/panel_9slice.png"),
            card_9slice: asset_server.load("textures/interfaces/containers/card_9slice.png"),
            divider_h_left: asset_server.load("textures/interfaces/containers/divider_h_left.png"),
            divider_h_line: asset_server.load("textures/interfaces/containers/divider_h_line.png"),
            divider_h_center: asset_server
                .load("textures/interfaces/containers/divider_h_center.png"),
            divider_h_right: asset_server
                .load("textures/interfaces/containers/divider_h_right.png"),
            divider_v_top: asset_server.load("textures/interfaces/containers/divider_v_top.png"),
            divider_v_line: asset_server.load("textures/interfaces/containers/divider_v_line.png"),
            divider_v_center: asset_server
                .load("textures/interfaces/containers/divider_v_center.png"),
            divider_v_bottom: asset_server
                .load("textures/interfaces/containers/divider_v_bottom.png"),
            hover_frame: asset_server.load("textures/interfaces/containers/menu_hover_frame.png"),
            button_idle: asset_server.load("textures/interfaces/containers/button_idle_frame.png"),
            button_accent: asset_server
                .load("textures/interfaces/containers/button_accent_idle.png"),
            button_square_idle: asset_server
                .load("textures/interfaces/containers/button_square_idle.png"),
            button_square_hover: asset_server
                .load("textures/interfaces/containers/button_square_hover.png"),
            button_square_accent: asset_server
                .load("textures/interfaces/containers/button_square_accent.png"),
            ui_chevron_left: UiIcon::ChevronLeft.load(asset_server),
            ui_chevron_right: UiIcon::ChevronRight.load(asset_server),
            ui_close: UiIcon::Close.load(asset_server),
        }
    }
}

impl FromWorld for DarkFantasyUiKit {
    fn from_world(world: &mut World) -> Self {
        Self::load(world.resource::<AssetServer>())
    }
}

/// Builds a `TextFont` using the shared `FontSource` when loaded.
#[inline]
pub fn ui_text_font(font_handle: Option<&crate::core::FontSource>, size: f32) -> TextFont {
    let mut tf = TextFont {
        font_size: FontSize::Px(size),
        ..default()
    };
    if let Some(f) = font_handle {
        tf.font = f.clone();
    }
    tf
}

/// Unified Dark Fantasy textured button state driven globally by `update_fantasy_buttons`.
#[derive(Component, Clone)]
pub struct FantasyButtonStyle {
    pub idle_tex: Option<Handle<Image>>,
    pub hover_tex: Handle<Image>,
    pub active: bool,
    pub idle_text: Color,
    pub hover_text: Color,
    pub pressed_text: Color,
}

#[derive(Component)]
pub struct FantasyButtonBg;

#[derive(Component)]
pub struct FantasyButtonText;

pub fn update_fantasy_buttons(
    btns_q: Query<
        (
            &bevy::picking::hover::Hovered,
            Has<bevy::ui::Pressed>,
            &FantasyButtonStyle,
            &Children,
        ),
        With<bevy::ui_widgets::Button>,
    >,
    mut bgs_q: Query<(&mut ImageNode, &mut Visibility), With<FantasyButtonBg>>,
    mut texts_q: Query<&mut TextColor, With<FantasyButtonText>>,
) {
    for (hovered, is_pressed, style, children) in &btns_q {
        let is_lit = hovered.get() || is_pressed || style.active;
        let target_tex = if is_lit {
            Some(&style.hover_tex)
        } else {
            style.idle_tex.as_ref()
        };
        let target_text = if is_pressed {
            style.pressed_text
        } else if is_lit {
            style.hover_text
        } else {
            style.idle_text
        };

        for child in children.iter() {
            if let Ok((mut img, mut vis)) = bgs_q.get_mut(child) {
                if let Some(tex) = target_tex {
                    if *vis != Visibility::Inherited {
                        *vis = Visibility::Inherited;
                    }
                    if img.image != *tex {
                        img.image = tex.clone();
                    }
                } else if *vis != Visibility::Hidden {
                    *vis = Visibility::Hidden;
                }
            }
            if let Ok(mut tc) = texts_q.get_mut(child)
                && tc.0 != target_text
            {
                tc.0 = target_text;
            }
        }
    }
}

/// Expandable full-height Witcher 3 dark cloth banner with ragged left/right edges (zero stretch).
pub fn spawn_expandable_banner_bg(parent: &mut ChildSpawnerCommands, kit: &DarkFantasyUiKit) {
    parent
        .spawn((
            bevy::picking::Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(0.0),
                right: px(0.0),
                bottom: px(0.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Stretch,
                ..default()
            },
            ZIndex(0),
        ))
        .with_children(|row| {
            row.spawn((
                bevy::picking::Pickable::IGNORE,
                ImageNode {
                    image: kit.banner_edge_left.clone(),
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
                Node {
                    width: px(32.0),
                    min_width: px(32.0),
                    flex_shrink: 0.0,
                    height: percent(100.0),
                    ..default()
                },
            ));
            row.spawn((
                bevy::picking::Pickable::IGNORE,
                ImageNode {
                    image: kit.banner_center_tile.clone(),
                    image_mode: NodeImageMode::Tiled {
                        tile_x: true,
                        tile_y: true,
                        stretch_value: 1.0,
                    },
                    ..default()
                },
                Node {
                    flex_grow: 1.0,
                    height: percent(100.0),
                    ..default()
                },
            ));
            row.spawn((
                bevy::picking::Pickable::IGNORE,
                ImageNode {
                    image: kit.banner_edge_right.clone(),
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
                Node {
                    width: px(32.0),
                    min_width: px(32.0),
                    flex_shrink: 0.0,
                    height: percent(100.0),
                    ..default()
                },
            ));
        });
}

/// Left-docked full-height dark cloth banner flush to the screen left edge,
/// with optional ragged right edge.
pub fn spawn_left_docked_banner_bg(
    parent: &mut ChildSpawnerCommands,
    kit: &DarkFantasyUiKit,
    with_right_edge: bool,
) {
    parent
        .spawn((
            bevy::picking::Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(0.0),
                right: px(0.0),
                bottom: px(0.0),
                ..default()
            },
            ZIndex(0),
        ))
        .with_children(|wrap| {
            wrap.spawn((
                bevy::picking::Pickable::IGNORE,
                ImageNode {
                    image: kit.banner_center_tile.clone(),
                    image_mode: NodeImageMode::Tiled {
                        tile_x: true,
                        tile_y: true,
                        stretch_value: 1.0,
                    },
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    right: px(if with_right_edge { 30.0 } else { 0.0 }),
                    bottom: px(0.0),
                    ..default()
                },
                ZIndex(0),
            ));
            if with_right_edge {
                wrap.spawn((
                    bevy::picking::Pickable::IGNORE,
                    ImageNode {
                        image: kit.banner_edge_right.clone(),
                        image_mode: NodeImageMode::Stretch,
                        ..default()
                    },
                    Node {
                        position_type: PositionType::Absolute,
                        right: px(0.0),
                        top: px(0.0),
                        bottom: px(0.0),
                        width: px(32.0),
                        ..default()
                    },
                    ZIndex(1),
                ));
            }
        });
}

/// Left-docked banner whose ragged right edge overhangs 30px over the adjacent right panel.
pub fn spawn_left_docked_banner_overhang_bg(
    parent: &mut ChildSpawnerCommands,
    kit: &DarkFantasyUiKit,
) {
    parent
        .spawn((
            bevy::picking::Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(0.0),
                right: px(0.0),
                bottom: px(0.0),
                ..default()
            },
            ZIndex(0),
        ))
        .with_children(|wrap| {
            wrap.spawn((
                bevy::picking::Pickable::IGNORE,
                ImageNode {
                    image: kit.banner_center_tile.clone(),
                    image_mode: NodeImageMode::Tiled {
                        tile_x: true,
                        tile_y: true,
                        stretch_value: 1.0,
                    },
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    right: px(0.0),
                    bottom: px(0.0),
                    ..default()
                },
                ZIndex(0),
            ));
            wrap.spawn((
                bevy::picking::Pickable::IGNORE,
                ImageNode {
                    image: kit.banner_edge_right.clone(),
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    right: px(-30.0),
                    top: px(0.0),
                    bottom: px(0.0),
                    width: px(32.0),
                    ..default()
                },
                ZIndex(1),
            ));
        });
}

/// Right-docked banner whose ragged left edge overhangs 30px over the viewport on its left.
pub fn spawn_right_docked_banner_overhang_bg(
    parent: &mut ChildSpawnerCommands,
    kit: &DarkFantasyUiKit,
) {
    parent
        .spawn((
            bevy::picking::Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(0.0),
                right: px(0.0),
                bottom: px(0.0),
                ..default()
            },
            ZIndex(0),
        ))
        .with_children(|wrap| {
            wrap.spawn((
                bevy::picking::Pickable::IGNORE,
                ImageNode {
                    image: kit.banner_center_tile.clone(),
                    image_mode: NodeImageMode::Tiled {
                        tile_x: true,
                        tile_y: true,
                        stretch_value: 1.0,
                    },
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    right: px(0.0),
                    bottom: px(0.0),
                    ..default()
                },
                ZIndex(0),
            ));
            wrap.spawn((
                bevy::picking::Pickable::IGNORE,
                ImageNode {
                    image: kit.banner_edge_left.clone(),
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(-30.0),
                    top: px(0.0),
                    bottom: px(0.0),
                    width: px(32.0),
                    ..default()
                },
                ZIndex(1),
            ));
        });
}

/// Left-docked carved slate-stone sidebar with beveled right edge, chipped notches, and drop shadow.
pub fn spawn_left_docked_stone_sidebar_bg(
    parent: &mut ChildSpawnerCommands,
    kit: &DarkFantasyUiKit,
) {
    parent
        .spawn((
            bevy::picking::Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(0.0),
                right: px(0.0),
                bottom: px(0.0),
                ..default()
            },
            ZIndex(0),
        ))
        .with_children(|wrap| {
            wrap.spawn((
                bevy::picking::Pickable::IGNORE,
                ImageNode {
                    image: kit.stone_sidebar_tile.clone(),
                    image_mode: NodeImageMode::Tiled {
                        tile_x: true,
                        tile_y: true,
                        stretch_value: 1.0,
                    },
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    right: px(0.0),
                    bottom: px(0.0),
                    ..default()
                },
                ZIndex(0),
            ));
            // Subtle cast shadow beneath the Menu Top Bar
            wrap.spawn((
                bevy::picking::Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0.0),
                    top: px(0.0),
                    right: px(0.0),
                    height: px(4.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.35)),
                ZIndex(1),
            ));
            wrap.spawn((
                bevy::picking::Pickable::IGNORE,
                ImageNode {
                    image: kit.stone_sidebar_edge_right.clone(),
                    image_mode: NodeImageMode::Tiled {
                        tile_x: false,
                        tile_y: true,
                        stretch_value: 1.0,
                    },
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    right: px(-8.0),
                    top: px(0.0),
                    bottom: px(0.0),
                    width: px(20.0),
                    ..default()
                },
                ZIndex(2),
            ));
        });
}

/// Non-stretching modular 5-piece crimson tab underline placed beneath active menu bar tabs.
pub fn spawn_tab_underline<M: Component>(
    parent: &mut ChildSpawnerCommands,
    kit: &DarkFantasyUiKit,
    marker: M,
) {
    parent
        .spawn((
            marker,
            bevy::picking::Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                right: px(0.0),
                bottom: px(12.0),
                height: px(9.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                ..default()
            },
            Visibility::Hidden,
        ))
        .with_children(|row| {
            row.spawn((
                bevy::picking::Pickable::IGNORE,
                ImageNode {
                    image: kit.tab_underline_left.clone(),
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
                Node {
                    width: px(16.0),
                    height: px(9.0),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
            row.spawn((
                bevy::picking::Pickable::IGNORE,
                ImageNode {
                    image: kit.tab_underline_line.clone(),
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
                Node {
                    flex_grow: 1.0,
                    min_width: px(2.0),
                    height: px(9.0),
                    ..default()
                },
            ));
            row.spawn((
                bevy::picking::Pickable::IGNORE,
                ImageNode {
                    image: kit.tab_underline_center.clone(),
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
                Node {
                    width: px(9.0),
                    height: px(9.0),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
            row.spawn((
                bevy::picking::Pickable::IGNORE,
                ImageNode {
                    image: kit.tab_underline_line.clone(),
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
                Node {
                    flex_grow: 1.0,
                    min_width: px(2.0),
                    height: px(9.0),
                    ..default()
                },
            ));
            row.spawn((
                bevy::picking::Pickable::IGNORE,
                ImageNode {
                    image: kit.tab_underline_right.clone(),
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
                Node {
                    width: px(16.0),
                    height: px(9.0),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
        });
}

pub fn spawn_nine_slice_panel(parent: &mut ChildSpawnerCommands, kit: &DarkFantasyUiKit) {
    spawn_nine_slice_panel_tinted(parent, kit, Color::WHITE);
}

pub fn spawn_nine_slice_card(parent: &mut ChildSpawnerCommands, kit: &DarkFantasyUiKit) {
    parent.spawn((
        bevy::picking::Pickable::IGNORE,
        ImageNode {
            image: kit.card_9slice.clone(),
            image_mode: NodeImageMode::Sliced(TextureSlicer {
                border: BorderRect::all(12.0),
                center_scale_mode: SliceScaleMode::Stretch,
                sides_scale_mode: SliceScaleMode::Stretch,
                max_corner_scale: 1.0,
            }),
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            left: px(0.0),
            top: px(0.0),
            right: px(0.0),
            bottom: px(0.0),
            ..default()
        },
        ZIndex(0),
    ));
}

pub fn spawn_nine_slice_panel_tinted(
    parent: &mut ChildSpawnerCommands,
    kit: &DarkFantasyUiKit,
    tint: Color,
) {
    parent.spawn((
        bevy::picking::Pickable::IGNORE,
        ImageNode {
            image: kit.panel_9slice.clone(),
            image_mode: NodeImageMode::Sliced(TextureSlicer {
                border: BorderRect::all(32.0),
                center_scale_mode: SliceScaleMode::Stretch,
                sides_scale_mode: SliceScaleMode::Stretch,
                max_corner_scale: 1.0,
            }),
            color: tint,
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            left: px(0.0),
            top: px(0.0),
            right: px(0.0),
            bottom: px(0.0),
            ..default()
        },
        ZIndex(0),
    ));
}

pub fn spawn_fantasy_ribbon_bg(
    btn: &mut ChildSpawnerCommands,
    tex: Handle<Image>,
    border: BorderRect,
    tint: Color,
    visible: bool,
) {
    btn.spawn((
        bevy::picking::Pickable::IGNORE,
        FantasyButtonBg,
        ImageNode {
            image: tex,
            image_mode: NodeImageMode::Sliced(TextureSlicer {
                border,
                center_scale_mode: SliceScaleMode::Stretch,
                sides_scale_mode: SliceScaleMode::Stretch,
                max_corner_scale: 1.0,
            }),
            color: tint,
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            left: px(0.0),
            top: px(0.0),
            right: px(0.0),
            bottom: px(0.0),
            ..default()
        },
        if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        },
        ZIndex(1),
    ));
}

pub fn spawn_divider_h(
    parent: &mut ChildSpawnerCommands,
    kit: &DarkFantasyUiKit,
    width: Val,
    margin: UiRect,
    tint: Color,
) {
    spawn_divider_h_inner(parent, kit, width, margin, tint, &mut |_| {});
}

pub fn spawn_divider_h_tagged<M: Component + Copy>(
    parent: &mut ChildSpawnerCommands,
    kit: &DarkFantasyUiKit,
    width: Val,
    margin: UiRect,
    tint: Color,
    marker: M,
) {
    spawn_divider_h_inner(parent, kit, width, margin, tint, &mut |ec| {
        ec.insert(marker);
    });
}

fn spawn_divider_h_inner(
    parent: &mut ChildSpawnerCommands,
    kit: &DarkFantasyUiKit,
    width: Val,
    margin: UiRect,
    tint: Color,
    tag_fn: &mut dyn FnMut(&mut EntityCommands),
) {
    parent
        .spawn((
            bevy::picking::Pickable::IGNORE,
            Node {
                width,
                height: px(25.0),
                margin,
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                ..default()
            },
            ZIndex(2),
        ))
        .with_children(|row| {
            let mut spawn_seg = |tex: Handle<Image>, node: Node| {
                let mut ec = row.spawn((
                    bevy::picking::Pickable::IGNORE,
                    ImageNode {
                        image: tex,
                        image_mode: NodeImageMode::Stretch,
                        color: tint,
                        ..default()
                    },
                    node,
                ));
                tag_fn(&mut ec);
            };
            spawn_seg(
                kit.divider_h_left.clone(),
                Node {
                    width: px(24.0),
                    height: px(25.0),
                    flex_shrink: 0.0,
                    ..default()
                },
            );
            spawn_seg(
                kit.divider_h_line.clone(),
                Node {
                    flex_grow: 1.0,
                    min_width: px(4.0),
                    height: px(25.0),
                    ..default()
                },
            );
            spawn_seg(
                kit.divider_h_center.clone(),
                Node {
                    width: px(57.0),
                    height: px(25.0),
                    flex_shrink: 0.0,
                    ..default()
                },
            );
            spawn_seg(
                kit.divider_h_line.clone(),
                Node {
                    flex_grow: 1.0,
                    min_width: px(4.0),
                    height: px(25.0),
                    ..default()
                },
            );
            spawn_seg(
                kit.divider_h_right.clone(),
                Node {
                    width: px(24.0),
                    height: px(25.0),
                    flex_shrink: 0.0,
                    ..default()
                },
            );
        });
}

pub fn spawn_divider_v(
    parent: &mut ChildSpawnerCommands,
    kit: &DarkFantasyUiKit,
    height: Val,
    margin: UiRect,
    tint: Color,
) {
    parent
        .spawn((
            bevy::picking::Pickable::IGNORE,
            Node {
                width: px(11.0),
                height,
                margin,
                align_self: AlignSelf::Center,
                flex_shrink: 0.0,
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            ZIndex(2),
        ))
        .with_children(|col| {
            for (tex, node) in [
                (
                    kit.divider_v_top.clone(),
                    Node {
                        width: px(11.0),
                        height: px(20.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                ),
                (
                    kit.divider_v_line.clone(),
                    Node {
                        width: px(11.0),
                        flex_grow: 1.0,
                        min_height: px(4.0),
                        ..default()
                    },
                ),
                (
                    kit.divider_v_center.clone(),
                    Node {
                        width: px(11.0),
                        height: px(33.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                ),
                (
                    kit.divider_v_line.clone(),
                    Node {
                        width: px(11.0),
                        flex_grow: 1.0,
                        min_height: px(4.0),
                        ..default()
                    },
                ),
                (
                    kit.divider_v_bottom.clone(),
                    Node {
                        width: px(11.0),
                        height: px(20.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                ),
            ] {
                col.spawn((
                    bevy::picking::Pickable::IGNORE,
                    ImageNode {
                        image: tex,
                        image_mode: NodeImageMode::Stretch,
                        color: tint,
                        ..default()
                    },
                    node,
                ));
            }
        });
}

/// Spawns the left banner logo and version header.
/// `heading_font_handle` must be `AppFont::heading()` (matching `MainMenu`) to prevent layout shifts across screens.
pub fn spawn_banner_header(
    parent: &mut ChildSpawnerCommands,
    kit: &DarkFantasyUiKit,
    loc: Option<&crate::core::Localization>,
    heading_font_handle: Option<&crate::core::FontSource>,
) {
    let title_str = loc.map_or("VOXEL ENGINE", |l| l.t("menu.main.title"));
    let version_str = loc.map_or("Alpha 0.4.0", |l| l.t("menu.main.version"));

    parent
        .spawn(Node {
            width: percent(100.0),
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(6.0),
            ..default()
        })
        .with_children(|hdr| {
            hdr.spawn((
                bevy::picking::Pickable::IGNORE,
                Text::new(title_str),
                TextLayout::justify(Justify::Center),
                ui_text_font(heading_font_handle, 50.0),
                TextColor(palette::TEXT_SILVER_BRIGHT),
                TextShadow {
                    offset: Vec2::new(3.0, 3.0),
                    color: Color::srgba(0.0, 0.0, 0.0, 0.92),
                },
            ));
            hdr.spawn((
                bevy::picking::Pickable::IGNORE,
                Text::new(version_str),
                TextLayout::justify(Justify::Center),
                ui_text_font(heading_font_handle, 15.0),
                TextColor(palette::TEXT_ACCENT),
                crate::core::text_shadow_default(),
            ));
        });

    spawn_divider_h(
        parent,
        kit,
        px(296.0),
        UiRect::axes(px(0.0), px(14.0)),
        Color::WHITE,
    );
}

/// Curated pixel-art UI icons sourced from the HackerNoon Pixel Icon Library (Solid, CC BY 4.0).
/// Each asset is a 48x48 pure-white RGBA bitmap (2x integer upscale of the 24x24 source grid)
/// loaded with linear filtering so tinting and fractional `UiScale` scaling stay symmetrical.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UiIcon {
    ArrowLeft,
    ArrowRight,
    ChevronLeft,
    ChevronRight,
    ChevronDown,
    ChevronUp,
    Search,
    Plus,
    Minus,
    Close,
    Check,
    Edit,
    Trash,
    Pin,
    Globe,
    Reset,
    Lock,
    Unlock,
    Sparkle,
    Star,
    Play,
    VideoCamera,
    Translate,
    SoundOn,
    SoundMute,
    Shapes,
    SideNavExpand,
    SideNavCollapse,
    Exclaimation,
    EyeCross,
    Eye,
    FolderOpen,
    Paperclip,
    UserPlus,
    UserMinus,
    Wifi,
    UsersCrown,
    Users,
    Image,
    Expand,
    Camera,
    Discord,
    Steam,
    Github,
    Music,
    At,
    Bug,
    CalendarAlt,
}

impl UiIcon {
    pub const fn asset_path(self) -> &'static str {
        match self {
            Self::ArrowLeft => "textures/interfaces/icons/ui/ui_arrow_left.png",
            Self::ArrowRight => "textures/interfaces/icons/ui/ui_arrow_right.png",
            Self::ChevronLeft => "textures/interfaces/icons/ui/ui_chevron_left.png",
            Self::ChevronRight => "textures/interfaces/icons/ui/ui_chevron_right.png",
            Self::ChevronDown => "textures/interfaces/icons/ui/ui_chevron_down.png",
            Self::ChevronUp => "textures/interfaces/icons/ui/ui_chevron_up.png",
            Self::Search => "textures/interfaces/icons/ui/ui_search.png",
            Self::Plus => "textures/interfaces/icons/ui/ui_plus.png",
            Self::Minus => "textures/interfaces/icons/ui/ui_minus.png",
            Self::Close => "textures/interfaces/icons/ui/ui_close.png",
            Self::Check => "textures/interfaces/icons/ui/ui_check.png",
            Self::Edit => "textures/interfaces/icons/ui/ui_edit.png",
            Self::Trash => "textures/interfaces/icons/ui/ui_trash.png",
            Self::Pin => "textures/interfaces/icons/ui/ui_pin.png",
            Self::Globe => "textures/interfaces/icons/ui/ui_globe.png",
            Self::Reset => "textures/interfaces/icons/ui/ui_reset.png",
            Self::Lock => "textures/interfaces/icons/ui/ui_lock.png",
            Self::Unlock => "textures/interfaces/icons/ui/ui_unlock.png",
            Self::Sparkle => "textures/interfaces/icons/ui/ui_sparkle.png",
            Self::Star => "textures/interfaces/icons/ui/ui_star.png",
            Self::Play => "textures/interfaces/icons/ui/ui_play.png",
            Self::VideoCamera => "textures/interfaces/icons/ui/ui_video_camera.png",
            Self::Translate => "textures/interfaces/icons/ui/ui_translate.png",
            Self::SoundOn => "textures/interfaces/icons/ui/ui_sound_on.png",
            Self::SoundMute => "textures/interfaces/icons/ui/ui_sound_mute.png",
            Self::Shapes => "textures/interfaces/icons/ui/ui_shapes.png",
            Self::SideNavExpand => "textures/interfaces/icons/ui/ui_side_nav_expand.png",
            Self::SideNavCollapse => "textures/interfaces/icons/ui/ui_side_nav_collapse.png",
            Self::Exclaimation => "textures/interfaces/icons/ui/ui_exclaimation.png",
            Self::EyeCross => "textures/interfaces/icons/ui/ui_eye_cross.png",
            Self::Eye => "textures/interfaces/icons/ui/ui_eye.png",
            Self::FolderOpen => "textures/interfaces/icons/ui/ui_folder_open.png",
            Self::Paperclip => "textures/interfaces/icons/ui/ui_paperclip.png",
            Self::UserPlus => "textures/interfaces/icons/ui/ui_user_plus.png",
            Self::UserMinus => "textures/interfaces/icons/ui/ui_user_minus.png",
            Self::Wifi => "textures/interfaces/icons/ui/ui_wifi.png",
            Self::UsersCrown => "textures/interfaces/icons/ui/ui_users_crown.png",
            Self::Users => "textures/interfaces/icons/ui/ui_users.png",
            Self::Image => "textures/interfaces/icons/ui/ui_image.png",
            Self::Expand => "textures/interfaces/icons/ui/ui_expand.png",
            Self::Camera => "textures/interfaces/icons/ui/ui_camera.png",
            Self::Discord => "textures/interfaces/icons/ui/ui_discord.png",
            Self::Steam => "textures/interfaces/icons/ui/ui_steam.png",
            Self::Github => "textures/interfaces/icons/ui/ui_github.png",
            Self::Music => "textures/interfaces/icons/ui/ui_music.png",
            Self::At => "textures/interfaces/icons/ui/ui_at.png",
            Self::Bug => "textures/interfaces/icons/ui/ui_bug.png",
            Self::CalendarAlt => "textures/interfaces/icons/ui/ui_calendar_alt.png",
        }
    }

    pub fn load(self, asset_server: &AssetServer) -> Handle<Image> {
        asset_server
            .load_builder()
            .with_settings(|s: &mut bevy::image::ImageLoaderSettings| {
                s.sampler = bevy::image::ImageSampler::linear();
            })
            .load(self.asset_path())
    }
}

/// Spawns a crisp, tinted, non-pickable `UiIcon` image node.
pub fn spawn_ui_icon(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    icon: UiIcon,
    size_px: f32,
    color: Color,
) {
    spawn_ui_icon_z(parent, asset_server, icon, size_px, color, 0);
}

/// Spawns a crisp, tinted, non-pickable `UiIcon` image node with an explicit `ZIndex`.
pub fn spawn_ui_icon_z(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    icon: UiIcon,
    size_px: f32,
    color: Color,
    z_index: i32,
) {
    parent.spawn((
        bevy::picking::Pickable::IGNORE,
        ImageNode {
            image: icon.load(asset_server),
            color,
            ..default()
        },
        Node {
            width: px(size_px),
            height: px(size_px),
            flex_shrink: 0.0,
            ..default()
        },
        ZIndex(z_index),
    ));
}

/// Marker on the unified bottom-right navigation/zoom controls bar shared by Skills and World Map.
#[derive(Component)]
pub struct CanvasControlsBar;

/// Action triggered by buttons on `CanvasControlsBar`.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum CanvasControlAction {
    ZoomIn,
    ZoomOut,
    ResetView,
}

/// Interactive button on `CanvasControlsBar`.
#[derive(Component, Clone, Copy)]
pub struct CanvasControlBtn(pub CanvasControlAction);

/// Dynamic zoom percentage label on `CanvasControlsBar`.
#[derive(Component)]
pub struct CanvasZoomText;

/// Configuration for `spawn_canvas_controls_bar`.
pub struct CanvasControlsConfig {
    pub show_rmb_actions: bool,
    pub close_action: crate::core::InputAction,
    pub initial_zoom: f32,
}

/// Spawns the unified bottom-right canvas navigation bar combining Kenney input prompts
/// with interactive zoom (`-` / `%` / `+`) and reset controls.
#[allow(clippy::too_many_arguments)]
pub fn spawn_canvas_controls_bar(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    input_prompts: Option<&crate::core::InputPromptAtlas>,
    controls: Option<&crate::core::ControlSettings>,
    loc: Option<&crate::core::Localization>,
    make_font: &impl Fn(f32) -> TextFont,
    cfg: CanvasControlsConfig,
) {
    let t = |key: &str, fallback: &str| -> String {
        loc.map_or_else(
            || fallback.to_string(),
            |l| {
                let s = l.t(key);
                if s == key {
                    fallback.to_string()
                } else {
                    s.to_string()
                }
            },
        )
    };

    let pan_lbl = t("map.hint.pan", "Move");
    let actions_lbl = t("map.hint.actions", "Actions");
    let zoom_lbl = t("map.hint.zoom", "Zoom");
    let center_lbl = t("map.hint.center", "Center");
    let close_lbl = t("map.hint.close", "Close");

    parent
        .spawn((
            CanvasControlsBar,
            bevy::picking::hover::Hovered::default(),
            Node {
                position_type: PositionType::Absolute,
                right: px(24.0),
                bottom: px(18.0),
                padding: UiRect::axes(px(12.0), px(6.0)),
                border: UiRect::all(px(1.0)),
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(12.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.036, 0.052, 0.90)),
            BorderColor::all(palette::PANEL_BORDER_SUBTLE),
            ZIndex(40),
        ))
        .with_children(|bar| {
            // Left section: input prompt hints
            if let Some(atlas) = input_prompts {
                let mut items: Vec<(crate::core::DynamicInputPrompt, &str)> = Vec::with_capacity(5);
                items.push((
                    crate::core::DynamicInputPrompt::Mouse(MouseButton::Left),
                    &pan_lbl,
                ));
                if cfg.show_rmb_actions {
                    items.push((
                        crate::core::DynamicInputPrompt::Mouse(MouseButton::Right),
                        &actions_lbl,
                    ));
                }
                items.push((crate::core::DynamicInputPrompt::MouseScroll, &zoom_lbl));
                items.push((
                    crate::core::DynamicInputPrompt::Key(KeyCode::Space),
                    &center_lbl,
                ));
                items.push((
                    crate::core::DynamicInputPrompt::Action(cfg.close_action),
                    &close_lbl,
                ));

                for (prompt, label) in items {
                    bar.spawn((
                        bevy::picking::Pickable::IGNORE,
                        Node {
                            display: Display::Flex,
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: px(5.0),
                            ..default()
                        },
                    ))
                    .with_children(|grp| {
                        crate::core::spawn_input_prompt(grp, atlas, prompt, controls, 24.0);
                        grp.spawn((
                            bevy::picking::Pickable::IGNORE,
                            Text::new(label),
                            make_font(12.5),
                            TextColor(palette::TEXT_MUTED),
                            crate::core::text_shadow_default(),
                        ));
                    });
                }
            } else {
                let fallback = if cfg.show_rmb_actions {
                    "LMB: Move  |  RMB: Actions  |  Scroll: Zoom  |  Space: Center"
                } else {
                    "LMB: Move  |  Scroll: Zoom  |  Space: Center"
                };
                bar.spawn((
                    bevy::picking::Pickable::IGNORE,
                    Text::new(fallback),
                    make_font(12.5),
                    TextColor(palette::TEXT_MUTED),
                    crate::core::text_shadow_default(),
                ));
            }

            // Divider between prompt hints and interactive zoom/reset controls
            bar.spawn((
                bevy::picking::Pickable::IGNORE,
                Node {
                    width: px(1.0),
                    height: px(18.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(palette::PANEL_BORDER_SUBTLE),
            ));

            // Right section: interactive Zoom Out / % / Zoom In / Reset controls
            bar.spawn((Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(3.0),
                ..default()
            },))
                .with_children(|ctrls| {
                    ctrls
                        .spawn((
                            bevy::ui_widgets::Button,
                            bevy::picking::hover::Hovered::default(),
                            CanvasControlBtn(CanvasControlAction::ZoomOut),
                            Node {
                                width: px(26.0),
                                height: px(26.0),
                                display: Display::Flex,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                        ))
                        .with_children(|b| {
                            spawn_ui_icon(
                                b,
                                asset_server,
                                UiIcon::Minus,
                                14.0,
                                palette::TEXT_PRIMARY,
                            );
                        });

                    ctrls
                        .spawn(Node {
                            min_width: px(46.0),
                            display: Display::Flex,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        })
                        .with_children(|z| {
                            z.spawn((
                                bevy::picking::Pickable::IGNORE,
                                CanvasZoomText,
                                Text::new(format!(
                                    "{}%",
                                    (cfg.initial_zoom * 100.0).round() as i32
                                )),
                                make_font(12.0),
                                TextColor(palette::TEXT_PRIMARY),
                            ));
                        });

                    ctrls
                        .spawn((
                            bevy::ui_widgets::Button,
                            bevy::picking::hover::Hovered::default(),
                            CanvasControlBtn(CanvasControlAction::ZoomIn),
                            Node {
                                width: px(26.0),
                                height: px(26.0),
                                display: Display::Flex,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                        ))
                        .with_children(|b| {
                            spawn_ui_icon(
                                b,
                                asset_server,
                                UiIcon::Plus,
                                14.0,
                                palette::TEXT_PRIMARY,
                            );
                        });

                    ctrls
                        .spawn((
                            bevy::ui_widgets::Button,
                            bevy::picking::hover::Hovered::default(),
                            CanvasControlBtn(CanvasControlAction::ResetView),
                            Node {
                                width: px(26.0),
                                height: px(26.0),
                                display: Display::Flex,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                        ))
                        .with_children(|b| {
                            spawn_ui_icon(
                                b,
                                asset_server,
                                UiIcon::Reset,
                                14.0,
                                palette::TEXT_PRIMARY,
                            );
                        });
                });
        });
}
