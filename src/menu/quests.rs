use bevy::{picking::hover::Hovered, prelude::*, ui_widgets::Button};

use crate::{
    core::{AppFont, Localization, text_shadow_default},
    gameplay::BlockIcons,
    world::Voxel,
};

use super::{
    MenuState,
    menu_bar::MENU_BAR_HEIGHT,
    theme::{
        DarkFantasyUiKit, FantasyButtonStyle, FantasyButtonText, UiIcon, palette,
        spawn_fantasy_ribbon_bg, spawn_left_docked_stone_sidebar_bg, spawn_ui_icon,
    },
};

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SelectedQuestIndex(pub usize);

#[derive(Resource, Debug, Clone, Copy)]
pub struct QuestGroupsState {
    pub active_expanded: bool,
    pub completed_expanded: bool,
}

impl Default for QuestGroupsState {
    fn default() -> Self {
        Self {
            active_expanded: true,
            completed_expanded: false,
        }
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum QuestGroupKind {
    Active,
    Completed,
}

#[derive(Component, Clone, Copy)]
struct QuestGroupToggleBtn(QuestGroupKind);

#[derive(Component, Clone, Copy)]
struct QuestGroupArrow(QuestGroupKind);

#[derive(Component, Clone, Copy)]
struct QuestGroupBody(QuestGroupKind);

#[derive(Component)]
struct QuestsMenuRoot;

#[derive(Component, Clone, Copy)]
struct QuestNavButton(usize);

#[derive(Component, Clone, Copy)]
struct QuestDetailPane(usize);

struct QuestPlaceholderDef {
    chapter_key: &'static str,
    chapter_fallback: &'static str,
    title_key: &'static str,
    title_fallback: &'static str,
    desc_key: &'static str,
    desc_fallback: &'static str,
    objectives: [(&'static str, &'static str); 3],
    xp_reward: u32,
    item_rewards: &'static [(Voxel, u32)],
    card_path: &'static str,
}

const SAMPLE_QUESTS: [QuestPlaceholderDef; 3] = [
    QuestPlaceholderDef {
        chapter_key: "menu.quests.q1.chapter",
        chapter_fallback: "Chapter I",
        title_key: "menu.quests.q1.title",
        title_fallback: "First Camp",
        desc_key: "menu.quests.q1.desc",
        desc_fallback: "Night closes in fast across the frontier. Gather sturdy timber, light a warm campfire to ward off the cold, and secure your first shelter before the shadows stir.",
        objectives: [
            ("menu.quests.q1.obj1", "Gather oak logs and rough stone"),
            ("menu.quests.q1.obj2", "Build and ignite a campfire"),
            ("menu.quests.q1.obj3", "Rest beside the flame until dawn"),
        ],
        xp_reward: 120,
        item_rewards: &[(Voxel::ToolCopperPickaxe, 1), (Voxel::FoodBeefCooked, 3)],
        card_path: "textures/interfaces/quests/quest_card_q1.png",
    },
    QuestPlaceholderDef {
        chapter_key: "menu.quests.q2.chapter",
        chapter_fallback: "Chapter II",
        title_key: "menu.quests.q2.title",
        title_fallback: "Survey the Frontier",
        desc_key: "menu.quests.q2.desc",
        desc_fallback: "Beyond the ridge lie forgotten ruins, winding rivers, and untamed wilds. Chart the surrounding lands and watch for signs of hostile raiding parties.",
        objectives: [
            ("menu.quests.q2.obj1", "Discover 3 distinct biomes"),
            (
                "menu.quests.q2.obj2",
                "Locate an ancient watchtower or ruin",
            ),
            (
                "menu.quests.q2.obj3",
                "Observe wildlife to update your Bestiary",
            ),
        ],
        xp_reward: 200,
        item_rewards: &[(Voxel::EquipCloakLeaf, 1), (Voxel::LootCoinSilver, 5)],
        card_path: "textures/interfaces/quests/quest_card_q2.png",
    },
    QuestPlaceholderDef {
        chapter_key: "menu.quests.q3.chapter",
        chapter_fallback: "Chapter III",
        title_key: "menu.quests.q3.title",
        title_fallback: "Seeds of the Land",
        desc_key: "menu.quests.q3.desc",
        desc_fallback: "A lasting refuge needs more than walls. Forage wild grains, till fertile soil near fresh water, and cultivate your first harvest to sustain long journeys.",
        objectives: [
            (
                "menu.quests.q3.obj1",
                "Collect wild wheat or vegetable seeds",
            ),
            ("menu.quests.q3.obj2", "Till farmland beside a water source"),
            ("menu.quests.q3.obj3", "Harvest your first mature crop"),
        ],
        xp_reward: 150,
        item_rewards: &[
            (Voxel::ToolCopperHoe, 1),
            (Voxel::CraftBoneMeal, 8),
            (Voxel::FoodDrinkAppleJuice, 2),
        ],
        card_path: "textures/interfaces/quests/quest_card_q3.png",
    },
];

pub struct QuestsMenuPlugin;

impl Plugin for QuestsMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SelectedQuestIndex>()
            .init_resource::<QuestGroupsState>()
            .add_systems(OnEnter(MenuState::Quests), spawn_quests_menu)
            .add_systems(OnExit(MenuState::Quests), despawn_quests_menu)
            .add_systems(
                Update,
                (handle_quest_clicks, update_quest_view).run_if(in_state(MenuState::Quests)),
            );
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_quests_menu(
    mut commands: Commands,
    kit: Res<DarkFantasyUiKit>,
    selected: Res<SelectedQuestIndex>,
    groups: Res<QuestGroupsState>,
    asset_server: Res<AssetServer>,
    block_icons: Option<Res<BlockIcons>>,
    loc: Option<Res<Localization>>,
    app_font: Option<Res<AppFont>>,
    local_config: Option<Res<crate::core::LocalConfig>>,
) {
    let kit = &*kit;
    let t = |key: &str, fallback: &str| -> String {
        loc.as_ref()
            .map_or_else(|| fallback.to_string(), |l| l.t(key).to_string())
    };
    let font_handle = app_font.as_ref().map(|f| f.source());
    let heading_handle = app_font.as_ref().map(|f| f.heading());
    let make_font = |size: f32| {
        let mut tf = TextFont {
            font_size: FontSize::Px(size),
            ..default()
        };
        if let Some(ref font) = font_handle {
            tf.font = font.clone();
        }
        tf
    };
    let make_heading_font = |size: f32| {
        let mut tf = TextFont {
            font_size: FontSize::Px(size),
            ..default()
        };
        if let Some(ref font) = heading_handle {
            tf.font = font.clone();
        }
        tf
    };

    let dimming_alpha = local_config.map_or(0.65, |s| s.background_dimming.alpha());
    let xp_icon: Handle<Image> =
        asset_server.load("textures/interfaces/icons/ui/ui_menu_level.png");
    let active_idx = selected.0.min(SAMPLE_QUESTS.len() - 1);

    commands
        .spawn((
            QuestsMenuRoot,
            crate::menu::MenuBackdrop,
            Node {
                position_type: PositionType::Absolute,
                left: px(0.0),
                top: px(MENU_BAR_HEIGHT),
                right: px(0.0),
                bottom: px(0.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Stretch,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, dimming_alpha)),
            ZIndex(300),
        ))
        .with_children(|root| {
            // Left Fixed Aged Parchment Sidebar: vertically centered Active & Completed Quest lists
            root.spawn((
                Node {
                    position_type: PositionType::Relative,
                    width: px(palette::DRAWER_COL1_WIDTH),
                    min_width: px(palette::DRAWER_COL1_WIDTH),
                    flex_shrink: 0.0,
                    height: percent(100.0),
                    padding: UiRect::new(px(22.0), px(22.0), px(24.0), px(24.0)),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::NONE),
                ZIndex(10),
            ))
            .with_children(|sidebar| {
                spawn_left_docked_stone_sidebar_bg(sidebar, kit);

                sidebar
                    .spawn((
                        Node {
                            width: percent(100.0),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Column,
                            row_gap: px(10.0),
                            ..default()
                        },
                        ZIndex(2),
                    ))
                    .with_children(|list| {
                        list.spawn((
                            Node {
                                width: percent(100.0),
                                padding: UiRect::bottom(px(8.0)),
                                border: UiRect::bottom(px(1.0)),
                                ..default()
                            },
                            BorderColor::all(palette::STONE_DIVIDER),
                        ))
                        .with_children(|hdr| {
                            hdr.spawn((
                                Text::new(
                                    t("menu.quests.main_header", "MAIN QUEST").to_uppercase(),
                                ),
                                make_heading_font(18.0),
                                TextColor(palette::TEXT_SILVER_BRIGHT),
                                text_shadow_default(),
                            ));
                        });

                        // Collapsible "Active" group header
                        list.spawn((
                            Button,
                            Hovered::default(),
                            QuestGroupToggleBtn(QuestGroupKind::Active),
                            Node {
                                width: percent(100.0),
                                height: px(30.0),
                                padding: UiRect::horizontal(px(4.0)),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                        ))
                        .with_children(|grp| {
                            grp.spawn((
                                bevy::picking::Pickable::IGNORE,
                                Text::new(t("menu.quests.status_active", "Active")),
                                make_font(13.0),
                                TextColor(palette::STONE_TEXT_MUTED),
                                text_shadow_default(),
                            ));
                            grp.spawn((
                                QuestGroupArrow(QuestGroupKind::Active),
                                bevy::picking::Pickable::IGNORE,
                                ImageNode {
                                    image: if groups.active_expanded {
                                        UiIcon::ChevronDown.load(&asset_server)
                                    } else {
                                        UiIcon::ChevronRight.load(&asset_server)
                                    },
                                    color: palette::STONE_TEXT_MUTED,
                                    ..default()
                                },
                                Node {
                                    width: px(14.0),
                                    height: px(14.0),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                            ));
                        });

                        // Active quests list (borderless Dark Fantasy hover ribbons with sepia ink idle)
                        list.spawn((
                            QuestGroupBody(QuestGroupKind::Active),
                            Node {
                                width: percent(100.0),
                                display: if groups.active_expanded {
                                    Display::Flex
                                } else {
                                    Display::None
                                },
                                flex_direction: FlexDirection::Column,
                                row_gap: px(4.0),
                                ..default()
                            },
                        ))
                        .with_children(|body| {
                            for (idx, q) in SAMPLE_QUESTS.iter().enumerate() {
                                let is_active = idx == active_idx;
                                body.spawn((
                                    Button,
                                    Hovered::default(),
                                    QuestNavButton(idx),
                                    FantasyButtonStyle {
                                        idle_tex: None,
                                        hover_tex: kit.hover_frame.clone(),
                                        active: is_active,
                                        idle_text: palette::TEXT_PRIMARY,
                                        hover_text: palette::TEXT_SILVER_BRIGHT,
                                        pressed_text: palette::TEXT_ACCENT,
                                    },
                                    Node {
                                        position_type: PositionType::Relative,
                                        width: percent(100.0),
                                        height: px(44.0),
                                        padding: UiRect::horizontal(px(16.0)),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::SpaceBetween,
                                        ..default()
                                    },
                                    BackgroundColor(Color::NONE),
                                ))
                                .with_children(|btn| {
                                    spawn_fantasy_ribbon_bg(
                                        btn,
                                        kit.hover_frame.clone(),
                                        BorderRect::axes(24.0, 12.0),
                                        Color::WHITE,
                                        is_active,
                                    );

                                    btn.spawn((
                                        bevy::picking::Pickable::IGNORE,
                                        FantasyButtonText,
                                        Text::new(t(q.title_key, q.title_fallback).to_uppercase()),
                                        make_font(13.5),
                                        TextColor(if is_active {
                                            palette::TEXT_SILVER_BRIGHT
                                        } else {
                                            palette::TEXT_PRIMARY
                                        }),
                                        text_shadow_default(),
                                        ZIndex(2),
                                    ));
                                });
                            }
                        });

                        // Collapsible "Completed (0)" group header
                        list.spawn((
                            Button,
                            Hovered::default(),
                            QuestGroupToggleBtn(QuestGroupKind::Completed),
                            Node {
                                width: percent(100.0),
                                height: px(30.0),
                                margin: UiRect::top(px(12.0)),
                                padding: UiRect::horizontal(px(4.0)),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                        ))
                        .with_children(|grp| {
                            grp.spawn((
                                bevy::picking::Pickable::IGNORE,
                                Text::new(format!(
                                    "{} (0)",
                                    t("menu.quests.completed_header", "Completed")
                                )),
                                make_font(13.0),
                                TextColor(palette::STONE_TEXT_MUTED),
                                text_shadow_default(),
                            ));
                            grp.spawn((
                                QuestGroupArrow(QuestGroupKind::Completed),
                                bevy::picking::Pickable::IGNORE,
                                ImageNode {
                                    image: if groups.completed_expanded {
                                        UiIcon::ChevronDown.load(&asset_server)
                                    } else {
                                        UiIcon::ChevronRight.load(&asset_server)
                                    },
                                    color: palette::STONE_TEXT_MUTED,
                                    ..default()
                                },
                                Node {
                                    width: px(14.0),
                                    height: px(14.0),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                            ));
                        });

                        list.spawn((
                            QuestGroupBody(QuestGroupKind::Completed),
                            Node {
                                width: percent(100.0),
                                padding: UiRect::new(px(14.0), px(8.0), px(4.0), px(4.0)),
                                display: if groups.completed_expanded {
                                    Display::Flex
                                } else {
                                    Display::None
                                },
                                flex_direction: FlexDirection::Column,
                                ..default()
                            },
                        ))
                        .with_children(|body| {
                            body.spawn((
                                Text::new(t(
                                    "menu.quests.completed_empty",
                                    "No completed quests yet.",
                                )),
                                make_font(12.5),
                                TextColor(palette::STONE_TEXT_MUTED),
                                text_shadow_default(),
                            ));
                        });
                    });
            });

            // Right Content Area: Centered Narrative/Objectives/Rewards + Parchment Card
            root.spawn((
                Node {
                    flex_grow: 1.0,
                    height: percent(100.0),
                    padding: UiRect::horizontal(px(64.0)),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::NONE),
                ZIndex(1),
            ))
            .with_children(|canvas| {
                for (idx, q) in SAMPLE_QUESTS.iter().enumerate() {
                    let is_active = idx == active_idx;
                    canvas
                        .spawn((
                            QuestDetailPane(idx),
                            Node {
                                width: percent(100.0),
                                max_width: px(1080.0),
                                display: if is_active {
                                    Display::Flex
                                } else {
                                    Display::None
                                },
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                column_gap: px(48.0),
                                ..default()
                            },
                        ))
                        .with_children(|pane| {
                            // Center Story, Objectives & Rewards Column (aligned cleanly to top)
                            pane.spawn(Node {
                                flex_grow: 1.0,
                                max_width: px(600.0),
                                display: Display::Flex,
                                flex_direction: FlexDirection::Column,
                                row_gap: px(18.0),
                                ..default()
                            })
                            .with_children(|col| {
                                col.spawn(Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(4.0),
                                    ..default()
                                })
                                .with_children(|hdr| {
                                    hdr.spawn((
                                        Text::new(
                                            t(q.chapter_key, q.chapter_fallback).to_uppercase(),
                                        ),
                                        make_font(13.0),
                                        TextColor(palette::TEXT_ACCENT),
                                        text_shadow_default(),
                                    ));
                                    hdr.spawn((
                                        Text::new(t(q.title_key, q.title_fallback).to_uppercase()),
                                        make_heading_font(34.0),
                                        TextColor(palette::TEXT_SILVER_BRIGHT),
                                        text_shadow_default(),
                                    ));
                                });

                                // Narrative with crisp pixel sparkle bullet
                                col.spawn(Node {
                                    width: percent(100.0),
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::FlexStart,
                                    column_gap: px(12.0),
                                    ..default()
                                })
                                .with_children(|narr| {
                                    narr.spawn((
                                        bevy::picking::Pickable::IGNORE,
                                        ImageNode {
                                            image: UiIcon::Sparkle.load(&asset_server),
                                            color: palette::TEXT_ACCENT,
                                            ..default()
                                        },
                                        Node {
                                            width: px(14.0),
                                            height: px(14.0),
                                            margin: UiRect::top(px(3.0)),
                                            flex_shrink: 0.0,
                                            ..default()
                                        },
                                    ));
                                    narr.spawn((
                                        Node {
                                            flex_grow: 1.0,
                                            ..default()
                                        },
                                        Text::new(t(q.desc_key, q.desc_fallback)),
                                        make_font(15.0),
                                        TextColor(palette::TEXT_PRIMARY),
                                        text_shadow_default(),
                                    ));
                                });

                                col.spawn((
                                    Node {
                                        width: percent(100.0),
                                        height: px(1.0),
                                        margin: UiRect::vertical(px(2.0)),
                                        ..default()
                                    },
                                    BackgroundColor(palette::PANEL_BORDER_SUBTLE),
                                ));

                                // Objectives
                                col.spawn(Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(8.0),
                                    ..default()
                                })
                                .with_children(|objs| {
                                    objs.spawn((
                                        Text::new(
                                            t("menu.quests.objectives_header", "OBJECTIVES")
                                                .to_uppercase(),
                                        ),
                                        make_font(12.0),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                    for (obj_key, obj_fallback) in q.objectives {
                                        objs.spawn(Node {
                                            display: Display::Flex,
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            column_gap: px(10.0),
                                            ..default()
                                        })
                                        .with_children(
                                            |row| {
                                                spawn_ui_icon(
                                                    row,
                                                    &asset_server,
                                                    UiIcon::Bullet,
                                                    12.0,
                                                    palette::TEXT_MUTED,
                                                );
                                                row.spawn((
                                                    Text::new(t(obj_key, obj_fallback)),
                                                    make_font(13.5),
                                                    TextColor(palette::TEXT_PRIMARY),
                                                    text_shadow_default(),
                                                ));
                                            },
                                        );
                                    }
                                });

                                // Rewards (XP + real BlockIcons item chips)
                                col.spawn(Node {
                                    display: Display::Flex,
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(10.0),
                                    margin: UiRect::top(px(4.0)),
                                    ..default()
                                })
                                .with_children(|rew| {
                                    rew.spawn((
                                        Text::new(
                                            t("menu.quests.rewards_header", "REWARDS")
                                                .to_uppercase(),
                                        ),
                                        make_font(12.0),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                    rew.spawn(Node {
                                        width: percent(100.0),
                                        display: Display::Flex,
                                        flex_direction: FlexDirection::Row,
                                        flex_wrap: FlexWrap::Wrap,
                                        column_gap: px(10.0),
                                        row_gap: px(10.0),
                                        ..default()
                                    })
                                    .with_children(|chips| {
                                        chips
                                            .spawn((
                                                Node {
                                                    padding: UiRect::axes(px(12.0), px(8.0)),
                                                    border: UiRect::all(px(1.0)),
                                                    display: Display::Flex,
                                                    flex_direction: FlexDirection::Row,
                                                    align_items: AlignItems::Center,
                                                    column_gap: px(8.0),
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgba(
                                                    0.04, 0.036, 0.05, 0.65,
                                                )),
                                                BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                            ))
                                            .with_children(|chip| {
                                                chip.spawn((
                                                    ImageNode {
                                                        image: xp_icon.clone(),
                                                        ..default()
                                                    },
                                                    Node {
                                                        width: px(20.0),
                                                        height: px(20.0),
                                                        ..default()
                                                    },
                                                ));
                                                chip.spawn((
                                                    Text::new(format!("+{} XP", q.xp_reward)),
                                                    make_font(13.0),
                                                    TextColor(Color::srgb(0.92, 0.76, 0.34)),
                                                    text_shadow_default(),
                                                ));
                                            });

                                        for &(voxel, count) in q.item_rewards {
                                            let item_name = loc.as_deref().map_or_else(
                                                || voxel.label().to_string(),
                                                |l| l.t_block(voxel).to_string(),
                                            );
                                            let label = if count > 1 {
                                                format!("{count}x {item_name}")
                                            } else {
                                                item_name
                                            };
                                            chips
                                                .spawn((
                                                    Node {
                                                        padding: UiRect::axes(px(12.0), px(7.0)),
                                                        border: UiRect::all(px(1.0)),
                                                        display: Display::Flex,
                                                        flex_direction: FlexDirection::Row,
                                                        align_items: AlignItems::Center,
                                                        column_gap: px(8.0),
                                                        ..default()
                                                    },
                                                    BackgroundColor(Color::srgba(
                                                        0.04, 0.036, 0.05, 0.65,
                                                    )),
                                                    BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                                                ))
                                                .with_children(|chip| {
                                                    if let Some(icons) = block_icons.as_deref() {
                                                        let icon_h = icons.get(voxel);
                                                        chip.spawn((
                                                            ImageNode {
                                                                image: icon_h,
                                                                ..default()
                                                            },
                                                            Node {
                                                                width: px(22.0),
                                                                height: px(22.0),
                                                                ..default()
                                                            },
                                                        ));
                                                    }
                                                    chip.spawn((
                                                        Text::new(label),
                                                        make_font(13.0),
                                                        TextColor(palette::TEXT_PRIMARY),
                                                        text_shadow_default(),
                                                    ));
                                                });
                                        }
                                    });
                                });
                            });

                            // Right Weathered Parchment Voxel Illustration Card
                            pane.spawn((
                                ImageNode {
                                    image: asset_server.load(q.card_path),
                                    image_mode: NodeImageMode::Stretch,
                                    ..default()
                                },
                                Node {
                                    width: px(360.0),
                                    max_height: px(520.0),
                                    margin: UiRect::top(px(12.0)),
                                    flex_shrink: 0.0,
                                    aspect_ratio: Some(360.0 / 520.0),
                                    ..default()
                                },
                            ));
                        });
                }
            });
        });
}

fn despawn_quests_menu(mut commands: Commands, query: Query<Entity, With<QuestsMenuRoot>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

fn handle_quest_clicks(
    quest_q: Query<(&Hovered, &QuestNavButton), With<Button>>,
    group_q: Query<(&Hovered, &QuestGroupToggleBtn), With<Button>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut selected: ResMut<SelectedQuestIndex>,
    mut groups: ResMut<QuestGroupsState>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    for (hovered, btn) in &quest_q {
        if hovered.get() {
            selected.0 = btn.0;
        }
    }
    for (hovered, grp) in &group_q {
        if hovered.get() {
            match grp.0 {
                QuestGroupKind::Active => groups.active_expanded = !groups.active_expanded,
                QuestGroupKind::Completed => {
                    groups.completed_expanded = !groups.completed_expanded;
                }
            }
        }
    }
}

#[allow(clippy::type_complexity)]
fn update_quest_view(
    selected: Res<SelectedQuestIndex>,
    groups: Res<QuestGroupsState>,
    asset_server: Option<Res<AssetServer>>,
    mut nav_query: Query<(&QuestNavButton, &mut FantasyButtonStyle)>,
    mut pane_query: Query<(&QuestDetailPane, &mut Node), Without<QuestGroupBody>>,
    mut body_query: Query<(&QuestGroupBody, &mut Node), Without<QuestDetailPane>>,
    mut arrow_query: Query<(&QuestGroupArrow, &mut ImageNode)>,
) {
    if selected.is_changed() {
        for (btn, mut fantasy) in &mut nav_query {
            let next = btn.0 == selected.0;
            if fantasy.active != next {
                fantasy.active = next;
            }
        }
        for (pane, mut node) in &mut pane_query {
            let next = if pane.0 == selected.0 {
                Display::Flex
            } else {
                Display::None
            };
            if node.display != next {
                node.display = next;
            }
        }
    }

    if groups.is_changed() {
        for (body, mut node) in &mut body_query {
            let expanded = match body.0 {
                QuestGroupKind::Active => groups.active_expanded,
                QuestGroupKind::Completed => groups.completed_expanded,
            };
            let next = if expanded {
                Display::Flex
            } else {
                Display::None
            };
            if node.display != next {
                node.display = next;
            }
        }
        if let Some(ref asv) = asset_server {
            for (arrow, mut img) in &mut arrow_query {
                let expanded = match arrow.0 {
                    QuestGroupKind::Active => groups.active_expanded,
                    QuestGroupKind::Completed => groups.completed_expanded,
                };
                let icon = if expanded {
                    UiIcon::ChevronDown
                } else {
                    UiIcon::ChevronRight
                };
                let next_handle = icon.load(asv);
                if img.image != next_handle {
                    img.image = next_handle;
                }
            }
        }
    }
}
