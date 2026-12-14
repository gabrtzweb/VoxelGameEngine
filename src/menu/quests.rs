use bevy::{picking::hover::Hovered, prelude::*, ui_widgets::Button};

use crate::core::{AppFont, Localization, text_shadow_default};

use super::{
    GameSettings, MenuState,
    menu_bar::MENU_BAR_HEIGHT,
    theme::{
        DarkFantasyUiKit, FantasyButtonStyle, FantasyButtonText, palette, spawn_fantasy_ribbon_bg,
        spawn_left_docked_banner_overhang_bg,
    },
};

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SelectedQuestIndex(pub usize);

#[derive(Component)]
struct QuestsMenuRoot;

#[derive(Component, Clone, Copy)]
struct QuestNavButton(usize);

const SAMPLE_QUESTS: [&str; 3] = [
    "menu.quests.q1.title",
    "menu.quests.q2.title",
    "menu.quests.q3.title",
];

pub struct QuestsMenuPlugin;

impl Plugin for QuestsMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SelectedQuestIndex>()
            .add_systems(OnEnter(MenuState::Quests), spawn_quests_menu)
            .add_systems(OnExit(MenuState::Quests), despawn_quests_menu)
            .add_systems(
                Update,
                (handle_quest_clicks, update_quest_view).run_if(in_state(MenuState::Quests)),
            );
    }
}

fn spawn_quests_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    selected: Res<SelectedQuestIndex>,
    loc: Option<Res<Localization>>,
    app_font: Option<Res<AppFont>>,
    game_settings: Option<Res<GameSettings>>,
) {
    let kit = DarkFantasyUiKit::load(&asset_server);
    let t = |key: &'static str| -> String {
        loc.as_ref()
            .map_or_else(|| key.to_string(), |l| l.t(key).to_string())
    };
    let font_handle = app_font.as_ref().map(|f| f.source());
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

    let dimming_alpha = game_settings.map_or(0.65, |s| s.background_dimming.alpha());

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
            // Left Column: Active Quests List (Dark Fantasy banner + overhanging right ragged edge)
            root.spawn((
                Node {
                    position_type: PositionType::Relative,
                    width: px(palette::DRAWER_COL1_WIDTH),
                    min_width: px(palette::DRAWER_COL1_WIDTH),
                    flex_shrink: 0.0,
                    height: percent(100.0),
                    padding: UiRect::vertical(px(24.0)),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4.0),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                ZIndex(10),
            ))
            .with_children(|list| {
                spawn_left_docked_banner_overhang_bg(list, &kit);

                list.spawn((
                    Node {
                        padding: UiRect::new(px(24.0), px(20.0), px(0.0), px(12.0)),
                        ..default()
                    },
                    ZIndex(2),
                ))
                .with_children(|hdr| {
                    hdr.spawn((
                        Text::new(t("menu.quests.active_header")),
                        make_font(12.0),
                        TextColor(palette::TEXT_MUTED),
                    ));
                });

                for (idx, title_key) in SAMPLE_QUESTS.iter().enumerate() {
                    let is_active = idx == selected.0;
                    list.spawn((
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
                            width: px(palette::DRAWER_COL1_WIDTH - 28.0),
                            height: px(46.0),
                            margin: UiRect::horizontal(px(14.0)),
                            padding: UiRect::horizontal(px(16.0)),
                            display: Display::Flex,
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        },
                        ZIndex(2),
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
                            Text::new(t(title_key)),
                            make_font(15.0),
                            TextColor(if is_active {
                                palette::TEXT_SILVER_BRIGHT
                            } else {
                                palette::TEXT_PRIMARY
                            }),
                            text_shadow_default(),
                            ZIndex(2),
                        ));

                        btn.spawn((
                            bevy::picking::Pickable::IGNORE,
                            Text::new(">"),
                            make_font(14.0),
                            TextColor(palette::TEXT_MUTED),
                            ZIndex(2),
                        ));
                    });
                }
            });

            // Right Main Panel: reserved empty backdrop for future quest details
            root.spawn((
                Node {
                    flex_grow: 1.0,
                    height: percent(100.0),
                    padding: UiRect::all(px(32.0)),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                BackgroundColor(palette::DRAWER_COL2_BG),
                ZIndex(1),
            ));
        });
}

fn despawn_quests_menu(mut commands: Commands, query: Query<Entity, With<QuestsMenuRoot>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

fn handle_quest_clicks(
    query: Query<(&Hovered, &QuestNavButton), With<Button>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut selected: ResMut<SelectedQuestIndex>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    for (hovered, btn) in &query {
        if hovered.get() {
            selected.0 = btn.0;
        }
    }
}

fn update_quest_view(
    selected: Res<SelectedQuestIndex>,
    mut nav_query: Query<(&QuestNavButton, &mut FantasyButtonStyle)>,
) {
    for (btn, mut fantasy) in &mut nav_query {
        let next = btn.0 == selected.0;
        if fantasy.active != next {
            fantasy.active = next;
        }
    }
}
