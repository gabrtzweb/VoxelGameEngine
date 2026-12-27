use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    input::mouse::AccumulatedMouseScroll,
    picking::hover::Hovered,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    tasks::{AsyncComputeTaskPool, Task, futures::check_ready},
    text::FontSize,
    ui_widgets::Button,
};

use crate::{
    core::{
        AppFont, Localization,
        screenshot::{list_screenshots, open_screenshots_folder, screenshots_dir},
        text_shadow_default,
    },
    menu::{MenuReturnTarget, MenuState, menu_bar::MENU_BAR_HEIGHT, theme::palette},
};

#[derive(Component)]
struct ScreenshotsMenuRoot;

#[derive(Component)]
struct ScreenshotsScrollContainer;

#[derive(Component)]
struct ScreenshotsLightboxRoot;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum ScreenshotsAction {
    Back,
    OpenFolder,
    Refresh,
    SelectAllToggle,
    DeleteSelected,
    ToggleSelect(usize),
    DeleteSingle(usize),
    OpenPreview(usize),
    ClosePreview,
    PrevPreview,
    NextPreview,
    DeletePreview,
}

#[derive(Resource, Default)]
struct ScreenshotsGalleryState {
    files: Vec<PathBuf>,
    thumbnails: Vec<Handle<Image>>,
    thumb_cache: HashMap<PathBuf, Handle<Image>>,
    pending_thumbs: Vec<(PathBuf, Task<Option<Image>>)>,
    selected_indices: HashSet<usize>,
    preview_idx: Option<usize>,
    full_preview_handle: Option<Handle<Image>>,
    pending_full_preview: Option<(usize, Task<Option<Image>>)>,
    needs_rebuild: bool,
}

#[derive(Component)]
struct LightboxPreviewImage;

pub struct ScreenshotsMenuPlugin;

impl Plugin for ScreenshotsMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ScreenshotsGalleryState>()
            .add_systems(OnEnter(MenuState::Screenshots), enter_screenshots_menu)
            .add_systems(OnExit(MenuState::Screenshots), exit_screenshots_menu)
            .add_systems(
                Update,
                (
                    poll_pending_thumbnails,
                    rebuild_screenshots_ui_if_needed,
                    handle_screenshots_actions,
                    handle_screenshots_scroll_and_keys,
                )
                    .run_if(in_state(MenuState::Screenshots)),
            );
    }
}

fn decode_image_bytes(path: &std::path::Path, max_dims: Option<(u32, u32)>) -> Option<Image> {
    let img = image::open(path).ok()?;
    let rgba = if let Some((mw, mh)) = max_dims {
        img.thumbnail(mw, mh).to_rgba8()
    } else {
        img.to_rgba8()
    };
    let (w, h) = rgba.dimensions();
    let mut bevy_img = Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba.into_raw(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    bevy_img.sampler = ImageSampler::linear();
    Some(bevy_img)
}

fn spawn_full_preview_task(state: &mut ScreenshotsGalleryState, idx: usize) {
    state.preview_idx = Some(idx);
    state.pending_full_preview = state.files.get(idx).cloned().map(|p| {
        let task = AsyncComputeTaskPool::get()
            .spawn(async move { decode_image_bytes(&p, Some((1920, 1080))) });
        (idx, task)
    });
}

fn reload_gallery_entries(state: &mut ScreenshotsGalleryState, images: &mut Assets<Image>) {
    if let Some(h) = state.full_preview_handle.take() {
        images.remove(&h);
    }
    state.pending_full_preview = None;
    state.selected_indices.clear();
    state.pending_thumbs.clear();
    state.files = list_screenshots();

    // Evict cached thumbnails for deleted files so cache stays tidy
    let live_set: HashSet<&PathBuf> = state.files.iter().collect();
    state.thumb_cache.retain(|path, handle| {
        if live_set.contains(path) {
            true
        } else {
            images.remove(handle);
            false
        }
    });

    // Reuse cached thumbnails instantly; decode missing ones asynchronously off the main thread!
    let pool = AsyncComputeTaskPool::get();
    state.thumbnails = state
        .files
        .iter()
        .map(|p| {
            if let Some(cached) = state.thumb_cache.get(p) {
                cached.clone()
            } else {
                let p_clone = p.clone();
                let task =
                    pool.spawn(async move { decode_image_bytes(&p_clone, Some((320, 180))) });
                state.pending_thumbs.push((p.clone(), task));
                Handle::default()
            }
        })
        .collect();

    if let Some(sel) = state.preview_idx {
        if sel >= state.files.len() {
            state.preview_idx = None;
        } else {
            spawn_full_preview_task(state, sel);
        }
    }
    state.needs_rebuild = true;
}

fn poll_pending_thumbnails(
    mut state: ResMut<ScreenshotsGalleryState>,
    mut images: ResMut<Assets<Image>>,
    mut thumb_imgs: Query<(&ScreenshotsAction, &mut ImageNode), Without<LightboxPreviewImage>>,
    mut lightbox_imgs: Query<&mut ImageNode, With<LightboxPreviewImage>>,
) {
    if let Some((target_idx, ref mut task)) = state.pending_full_preview
        && let Some(img_opt) = check_ready(task)
    {
        state.pending_full_preview = None;
        if state.preview_idx == Some(target_idx)
            && let Some(img) = img_opt
        {
            let handle = images.add(img);
            state.full_preview_handle = Some(handle.clone());
            for mut img_node in &mut lightbox_imgs {
                img_node.image = handle.clone();
            }
        }
    }

    if state.pending_thumbs.is_empty() {
        return;
    }
    let mut completed = Vec::new();
    let mut idx = 0;
    while idx < state.pending_thumbs.len() {
        if let Some(img_opt) = check_ready(&mut state.pending_thumbs[idx].1) {
            let (path, _) = state.pending_thumbs.swap_remove(idx);
            completed.push((path, img_opt));
        } else {
            idx += 1;
        }
    }
    if !completed.is_empty() {
        let mut any_missing_widget = false;
        for (path, img_opt) in completed {
            if let Some(img) = img_opt {
                let handle = images.add(img);
                state.thumb_cache.insert(path.clone(), handle.clone());
                if let Some(pos) = state.files.iter().position(|f| f == &path) {
                    if pos < state.thumbnails.len() {
                        state.thumbnails[pos] = handle.clone();
                    }
                    let mut updated_widget = false;
                    for (action, mut img_node) in &mut thumb_imgs {
                        if *action == ScreenshotsAction::OpenPreview(pos) {
                            img_node.image = handle.clone();
                            updated_widget = true;
                        }
                    }
                    if !updated_widget {
                        any_missing_widget = true;
                    }
                }
            }
        }
        if any_missing_widget {
            state.needs_rebuild = true;
        }
    }
}

fn enter_screenshots_menu(
    mut state: ResMut<ScreenshotsGalleryState>,
    mut images: ResMut<Assets<Image>>,
) {
    state.preview_idx = None;
    reload_gallery_entries(&mut state, &mut images);
}

fn exit_screenshots_menu(
    mut commands: Commands,
    mut state: ResMut<ScreenshotsGalleryState>,
    mut images: ResMut<Assets<Image>>,
    roots: Query<Entity, With<ScreenshotsMenuRoot>>,
) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    // Keep `thumb_cache` warm across opens so re-opening Screenshots is instant!
    state.thumbnails.clear();
    state.pending_thumbs.clear();
    state.pending_full_preview = None;
    if let Some(h) = state.full_preview_handle.take() {
        images.remove(&h);
    }
    state.files.clear();
    state.selected_indices.clear();
    state.preview_idx = None;
    state.needs_rebuild = false;
}

fn rebuild_screenshots_ui_if_needed(
    mut commands: Commands,
    mut state: ResMut<ScreenshotsGalleryState>,
    roots: Query<Entity, With<ScreenshotsMenuRoot>>,
    return_target: Res<MenuReturnTarget>,
    kit: Res<crate::menu::theme::DarkFantasyUiKit>,
    app_font: Option<Res<AppFont>>,
    loc: Option<Res<Localization>>,
) {
    if !state.needs_rebuild {
        return;
    }
    state.needs_rebuild = false;

    for entity in &roots {
        commands.entity(entity).despawn();
    }

    let font = app_font.as_ref().map(|f| f.source()).unwrap_or_default();
    let make_font = |sz: f32| TextFont {
        font: font.clone(),
        font_size: FontSize::Px(sz),
        ..default()
    };
    let t = |key: &str, fallback: &str| -> String {
        loc.as_deref()
            .map_or_else(|| fallback.to_string(), |l| l.t(key).to_string())
    };

    let from_main_menu = return_target.0 == MenuState::MainMenu;
    let top_offset = if from_main_menu { 0.0 } else { MENU_BAR_HEIGHT };
    let dir_display = screenshots_dir().display().to_string();
    let count = state.files.len();
    let selected_count = state.selected_indices.len();
    let all_selected = count > 0 && selected_count == count;

    // ZIndex(40) keeps the entire gallery cleanly BELOW the custom cursor (GlobalZIndex(10000))!
    commands
        .spawn((
            ScreenshotsMenuRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(top_offset),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                bottom: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(28.0)),
                row_gap: Val::Px(14.0),
                ..default()
            },
            BackgroundColor(if from_main_menu {
                Color::srgba(0.02, 0.015, 0.022, 0.88)
            } else {
                Color::srgba(0.03, 0.025, 0.035, 0.94)
            }),
            ZIndex(40),
        ))
        .with_children(|root| {
            // Header bar
            root.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::bottom(Val::Px(4.0)),
                ..default()
            })
            .with_children(|hdr| {
                hdr.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.0),
                    ..default()
                })
                .with_children(|title_col| {
                    title_col.spawn((
                        Text::new(format!(
                            "{} ({})",
                            t("menu.screenshots.title", "Screenshots"),
                            count
                        )),
                        make_font(28.0),
                        TextColor(palette::TEXT_SILVER_BRIGHT),
                        text_shadow_default(),
                    ));
                    title_col.spawn((
                        Text::new(dir_display),
                        make_font(12.0),
                        TextColor(palette::TEXT_MUTED),
                    ));
                });

                hdr.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(10.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|btns| {
                    let spawn_ribbon_btn =
                        |col: &mut ChildSpawnerCommands,
                         action: ScreenshotsAction,
                         label: String,
                         is_danger: bool| {
                            let idle_tex = if is_danger {
                                kit.button_accent.clone()
                            } else {
                                kit.button_idle.clone()
                            };
                            col.spawn((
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
                                    height: Val::Px(40.0),
                                    padding: UiRect::axes(Val::Px(20.0), Val::Px(6.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                            ))
                            .with_children(|b| {
                                crate::menu::theme::spawn_fantasy_ribbon_bg(
                                    b,
                                    idle_tex,
                                    BorderRect::axes(24.0, 12.0),
                                    Color::WHITE,
                                    true,
                                );
                                b.spawn((
                                    bevy::picking::Pickable::IGNORE,
                                    crate::menu::theme::FantasyButtonText,
                                    Text::new(label),
                                    make_font(15.0),
                                    TextColor(palette::TEXT_SILVER_BRIGHT),
                                    text_shadow_default(),
                                    ZIndex(2),
                                ));
                            });
                        };

                    if count > 0 {
                        let sel_all_lbl = if all_selected {
                            t("menu.screenshots.clear_selection", "Clear Selection")
                        } else {
                            t("menu.screenshots.select_all", "Select All")
                        };
                        spawn_ribbon_btn(
                            btns,
                            ScreenshotsAction::SelectAllToggle,
                            sel_all_lbl,
                            false,
                        );
                    }

                    if selected_count > 0 {
                        spawn_ribbon_btn(
                            btns,
                            ScreenshotsAction::DeleteSelected,
                            format!(
                                "{} ({})",
                                t("menu.screenshots.delete_selected", "Delete Selected"),
                                selected_count
                            ),
                            true,
                        );
                    }

                    for (action, label) in [
                        (
                            ScreenshotsAction::OpenFolder,
                            t("menu.screenshots.open_folder", "Open Folder"),
                        ),
                        (
                            ScreenshotsAction::Refresh,
                            t("menu.screenshots.refresh", "Refresh"),
                        ),
                        (ScreenshotsAction::Back, t("common.back", "Back")),
                    ] {
                        spawn_ribbon_btn(btns, action, label, false);
                    }
                });
            });

            crate::menu::theme::spawn_divider_h(
                root,
                &kit,
                Val::Percent(100.0),
                UiRect::bottom(Val::Px(4.0)),
                Color::WHITE,
            );

            // Main scrollable grid or empty state
            if state.files.is_empty() {
                root.spawn(Node {
                    flex_grow: 1.0,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|empty| {
                    empty.spawn((
                        Text::new(t("menu.screenshots.empty", "No screenshots taken yet.")),
                        make_font(18.0),
                        TextColor(palette::TEXT_PRIMARY),
                    ));
                    empty.spawn((
                        Text::new(t(
                            "menu.screenshots.empty_hint",
                            "Press F9 during gameplay or in any menu to capture a screenshot.",
                        )),
                        make_font(14.0),
                        TextColor(palette::TEXT_MUTED),
                    ));
                });
            } else {
                root.spawn((
                    ScreenshotsScrollContainer,
                    Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        overflow: Overflow::scroll_y(),
                        flex_direction: FlexDirection::Row,
                        flex_wrap: FlexWrap::Wrap,
                        align_content: AlignContent::FlexStart,
                        column_gap: Val::Px(18.0),
                        row_gap: Val::Px(18.0),
                        padding: UiRect::all(Val::Px(6.0)),
                        ..default()
                    },
                ))
                .with_children(|grid| {
                    for (idx, path) in state.files.iter().enumerate() {
                        let thumb = state.thumbnails.get(idx).cloned().unwrap_or_default();
                        let fname = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("screenshot.png")
                            .to_string();
                        let is_selected = state.selected_indices.contains(&idx);

                        grid.spawn(Node {
                            position_type: PositionType::Relative,
                            width: Val::Px(304.0),
                            flex_direction: FlexDirection::Column,
                            padding: UiRect::all(Val::Px(14.0)),
                            row_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|card| {
                            crate::menu::theme::spawn_nine_slice_panel_tinted(
                                card,
                                &kit,
                                if is_selected {
                                    Color::srgba(1.0, 0.72, 0.72, 1.0)
                                } else {
                                    Color::WHITE
                                },
                            );

                            // Thumbnail click target (opens full preview) + overlay select & quick-delete buttons
                            card.spawn((
                                Node {
                                    width: Val::Px(276.0),
                                    height: Val::Px(155.0),
                                    ..default()
                                },
                                ZIndex(2),
                            ))
                            .with_children(|thumb_wrap| {
                                thumb_wrap.spawn((
                                    Button,
                                    Hovered::default(),
                                    ScreenshotsAction::OpenPreview(idx),
                                    ImageNode::new(thumb),
                                    Node {
                                        width: Val::Percent(100.0),
                                        height: Val::Percent(100.0),
                                        ..default()
                                    },
                                ));

                                // Top-left Select checkbox (chamfered square)
                                let cb_idle = if is_selected {
                                    kit.button_square_accent.clone()
                                } else {
                                    kit.button_square_idle.clone()
                                };
                                thumb_wrap
                                    .spawn((
                                        Button,
                                        Hovered::default(),
                                        ScreenshotsAction::ToggleSelect(idx),
                                        crate::menu::theme::FantasyButtonStyle {
                                            idle_tex: Some(cb_idle.clone()),
                                            hover_tex: kit.button_square_hover.clone(),
                                            active: is_selected,
                                            idle_text: palette::TEXT_SILVER_BRIGHT,
                                            hover_text: Color::WHITE,
                                            pressed_text: palette::TEXT_ACCENT,
                                        },
                                        Node {
                                            position_type: PositionType::Absolute,
                                            top: Val::Px(6.0),
                                            left: Val::Px(6.0),
                                            width: Val::Px(28.0),
                                            height: Val::Px(28.0),
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                    ))
                                    .with_children(|cb| {
                                        crate::menu::theme::spawn_fantasy_ribbon_bg(
                                            cb,
                                            cb_idle,
                                            BorderRect::all(12.0),
                                            Color::WHITE,
                                            true,
                                        );
                                        if is_selected {
                                            cb.spawn((
                                                bevy::picking::Pickable::IGNORE,
                                                ImageNode::new(kit.icon_check.clone()),
                                                Node {
                                                    width: Val::Px(16.0),
                                                    height: Val::Px(16.0),
                                                    ..default()
                                                },
                                                ZIndex(2),
                                            ));
                                        }
                                    });

                                // Top-right individual quick-delete button (chamfered bronze-accent square, crimson on hover)
                                thumb_wrap
                                    .spawn((
                                        Button,
                                        Hovered::default(),
                                        ScreenshotsAction::DeleteSingle(idx),
                                        crate::menu::theme::FantasyButtonStyle {
                                            idle_tex: Some(kit.button_square_accent.clone()),
                                            hover_tex: kit.button_square_hover.clone(),
                                            active: false,
                                            idle_text: palette::TEXT_SILVER_BRIGHT,
                                            hover_text: Color::WHITE,
                                            pressed_text: palette::TEXT_ACCENT,
                                        },
                                        Node {
                                            position_type: PositionType::Absolute,
                                            top: Val::Px(6.0),
                                            right: Val::Px(6.0),
                                            width: Val::Px(28.0),
                                            height: Val::Px(28.0),
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                    ))
                                    .with_children(|del| {
                                        crate::menu::theme::spawn_fantasy_ribbon_bg(
                                            del,
                                            kit.button_square_accent.clone(),
                                            BorderRect::all(12.0),
                                            Color::WHITE,
                                            true,
                                        );
                                        del.spawn((
                                            bevy::picking::Pickable::IGNORE,
                                            ImageNode {
                                                image: kit.ui_close.clone(),
                                                color: palette::TEXT_SILVER_BRIGHT,
                                                ..default()
                                            },
                                            Node {
                                                width: px(12.0),
                                                height: px(12.0),
                                                flex_shrink: 0.0,
                                                ..default()
                                            },
                                            ZIndex(2),
                                        ));
                                    });
                            });

                            card.spawn((
                                Text::new(fname),
                                make_font(12.0),
                                TextColor(palette::TEXT_MUTED),
                                ZIndex(2),
                            ));
                        });
                    }
                });
            }

            // Large clean Lightbox preview overlay (cleanly below cursor)
            if let Some(sel) = state.preview_idx
                && let Some(path) = state.files.get(sel)
            {
                let full_img = state
                    .full_preview_handle
                    .clone()
                    .or_else(|| state.thumbnails.get(sel).cloned())
                    .unwrap_or_default();
                let fname = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("screenshot.png")
                    .to_string();

                root.spawn((
                    ScreenshotsLightboxRoot,
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(0.0),
                        left: Val::Px(0.0),
                        right: Val::Px(0.0),
                        bottom: Val::Px(0.0),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        padding: UiRect::all(Val::Px(16.0)),
                        row_gap: Val::Px(12.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.02, 0.015, 0.025, 0.96)),
                    ZIndex(60),
                ))
                .with_children(|lb| {
                    lb.spawn((
                        Text::new(format!("{}  ({}/{})", fname, sel + 1, count)),
                        make_font(17.0),
                        TextColor(palette::TEXT_SILVER_BRIGHT),
                        text_shadow_default(),
                    ));
                    lb.spawn((
                        LightboxPreviewImage,
                        ImageNode::new(full_img),
                        Node {
                            width: Val::Percent(92.0),
                            max_height: Val::Percent(82.0),
                            aspect_ratio: Some(16.0 / 9.0),
                            border: UiRect::all(Val::Px(1.5)),
                            ..default()
                        },
                        BorderColor::all(palette::PANEL_BORDER),
                    ));
                    lb.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(12.0),
                        ..default()
                    })
                    .with_children(|bar| {
                        for (action, label, is_danger) in [
                            (
                                ScreenshotsAction::PrevPreview,
                                t("menu.screenshots.prev", "< Prev"),
                                false,
                            ),
                            (
                                ScreenshotsAction::NextPreview,
                                t("menu.screenshots.next", "Next >"),
                                false,
                            ),
                            (
                                ScreenshotsAction::DeletePreview,
                                t("menu.screenshots.delete", "Delete"),
                                true,
                            ),
                            (
                                ScreenshotsAction::ClosePreview,
                                t("common.close", "Close"),
                                false,
                            ),
                        ] {
                            let idle_tex = if is_danger {
                                kit.button_accent.clone()
                            } else {
                                kit.button_idle.clone()
                            };
                            bar.spawn((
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
                                    height: Val::Px(40.0),
                                    padding: UiRect::axes(Val::Px(22.0), Val::Px(6.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                            ))
                            .with_children(|b| {
                                crate::menu::theme::spawn_fantasy_ribbon_bg(
                                    b,
                                    idle_tex,
                                    BorderRect::axes(24.0, 12.0),
                                    Color::WHITE,
                                    true,
                                );
                                b.spawn((
                                    bevy::picking::Pickable::IGNORE,
                                    crate::menu::theme::FantasyButtonText,
                                    Text::new(label),
                                    make_font(15.0),
                                    TextColor(palette::TEXT_SILVER_BRIGHT),
                                    text_shadow_default(),
                                    ZIndex(2),
                                ));
                            });
                        }
                    });
                });
            }
        });
}

fn handle_screenshots_actions(
    mouse: Res<ButtonInput<MouseButton>>,
    mut state: ResMut<ScreenshotsGalleryState>,
    mut images: ResMut<Assets<Image>>,
    return_target: Res<MenuReturnTarget>,
    mut next_state: ResMut<NextState<MenuState>>,
    query: Query<(&Hovered, &ScreenshotsAction), With<Button>>,
) {
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }

    // Prioritize top overlay buttons (ToggleSelect / DeleteSingle) over the thumbnail OpenPreview underneath
    let mut picked: Option<ScreenshotsAction> = None;
    for (hovered, action) in &query {
        if !hovered.get() {
            continue;
        }
        let is_high_prio = matches!(
            action,
            ScreenshotsAction::ToggleSelect(_)
                | ScreenshotsAction::DeleteSingle(_)
                | ScreenshotsAction::ClosePreview
                | ScreenshotsAction::PrevPreview
                | ScreenshotsAction::NextPreview
                | ScreenshotsAction::DeletePreview
        );
        if is_high_prio {
            picked = Some(*action);
            break;
        }
        if picked.is_none() {
            picked = Some(*action);
        }
    }

    let Some(action) = picked else {
        return;
    };

    match action {
        ScreenshotsAction::Back => {
            next_state.set(return_target.0);
        }
        ScreenshotsAction::OpenFolder => {
            open_screenshots_folder();
        }
        ScreenshotsAction::Refresh => {
            reload_gallery_entries(&mut state, &mut images);
        }
        ScreenshotsAction::SelectAllToggle => {
            if state.selected_indices.len() == state.files.len() {
                state.selected_indices.clear();
            } else {
                state.selected_indices = (0..state.files.len()).collect();
            }
            state.needs_rebuild = true;
        }
        ScreenshotsAction::DeleteSelected => {
            let to_delete: Vec<PathBuf> = state
                .selected_indices
                .iter()
                .filter_map(|&idx| state.files.get(idx).cloned())
                .collect();
            for p in to_delete {
                let _ = std::fs::remove_file(p);
            }
            state.preview_idx = None;
            reload_gallery_entries(&mut state, &mut images);
        }
        ScreenshotsAction::ToggleSelect(idx) => {
            if !state.selected_indices.remove(&idx) {
                state.selected_indices.insert(idx);
            }
            state.needs_rebuild = true;
        }
        ScreenshotsAction::DeleteSingle(idx) => {
            if let Some(path) = state.files.get(idx).cloned() {
                let _ = std::fs::remove_file(path);
                state.preview_idx = None;
                reload_gallery_entries(&mut state, &mut images);
            }
        }
        ScreenshotsAction::OpenPreview(idx) => {
            if idx < state.files.len() {
                if let Some(h) = state.full_preview_handle.take() {
                    images.remove(&h);
                }
                spawn_full_preview_task(&mut state, idx);
                state.needs_rebuild = true;
            }
        }
        ScreenshotsAction::ClosePreview => {
            if let Some(h) = state.full_preview_handle.take() {
                images.remove(&h);
            }
            state.pending_full_preview = None;
            state.preview_idx = None;
            state.needs_rebuild = true;
        }
        ScreenshotsAction::PrevPreview => {
            if let Some(sel) = state.preview_idx
                && !state.files.is_empty()
            {
                let next_idx = if sel == 0 {
                    state.files.len() - 1
                } else {
                    sel - 1
                };
                if let Some(h) = state.full_preview_handle.take() {
                    images.remove(&h);
                }
                spawn_full_preview_task(&mut state, next_idx);
                state.needs_rebuild = true;
            }
        }
        ScreenshotsAction::NextPreview => {
            if let Some(sel) = state.preview_idx
                && !state.files.is_empty()
            {
                let next_idx = (sel + 1) % state.files.len();
                if let Some(h) = state.full_preview_handle.take() {
                    images.remove(&h);
                }
                spawn_full_preview_task(&mut state, next_idx);
                state.needs_rebuild = true;
            }
        }
        ScreenshotsAction::DeletePreview => {
            if let Some(sel) = state.preview_idx
                && let Some(path) = state.files.get(sel).cloned()
            {
                let _ = std::fs::remove_file(&path);
                state.preview_idx = None;
                reload_gallery_entries(&mut state, &mut images);
            }
        }
    }
}

fn handle_screenshots_scroll_and_keys(
    keyboard: Res<ButtonInput<KeyCode>>,
    scroll: Res<AccumulatedMouseScroll>,
    mut state: ResMut<ScreenshotsGalleryState>,
    mut images: ResMut<Assets<Image>>,
    return_target: Res<MenuReturnTarget>,
    mut next_state: ResMut<NextState<MenuState>>,
    mut scroll_q: Query<&mut ScrollPosition, With<ScreenshotsScrollContainer>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        if state.preview_idx.is_some() {
            if let Some(h) = state.full_preview_handle.take() {
                images.remove(&h);
            }
            state.pending_full_preview = None;
            state.preview_idx = None;
            state.needs_rebuild = true;
        } else {
            next_state.set(return_target.0);
        }
        return;
    }

    if state.preview_idx.is_some() && !state.files.is_empty() {
        if keyboard.just_pressed(KeyCode::ArrowLeft) {
            let sel = state.preview_idx.unwrap_or(0);
            let next_idx = if sel == 0 {
                state.files.len() - 1
            } else {
                sel - 1
            };
            if let Some(h) = state.full_preview_handle.take() {
                images.remove(&h);
            }
            spawn_full_preview_task(&mut state, next_idx);
            state.needs_rebuild = true;
        } else if keyboard.just_pressed(KeyCode::ArrowRight) {
            let sel = state.preview_idx.unwrap_or(0);
            let next_idx = (sel + 1) % state.files.len();
            if let Some(h) = state.full_preview_handle.take() {
                images.remove(&h);
            }
            spawn_full_preview_task(&mut state, next_idx);
            state.needs_rebuild = true;
        }
        return;
    }

    if scroll.delta.y.abs() > 0.001
        && let Ok(mut sp) = scroll_q.single_mut()
    {
        sp.y = (sp.y - scroll.delta.y * 42.0).max(0.0);
    }
}
