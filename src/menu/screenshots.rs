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
        AppFont, FontSource, Localization,
        screenshot::{list_screenshots, open_screenshots_folder, screenshots_dir},
        text_shadow_default,
    },
    menu::{MenuReturnTarget, MenuState, ThemedButton, menu_bar::MENU_BAR_HEIGHT, theme::palette},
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
    needs_rebuild: bool,
}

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

fn load_image_as_bevy_handle(
    path: &std::path::Path,
    images: &mut Assets<Image>,
    max_dims: Option<(u32, u32)>,
) -> Option<Handle<Image>> {
    decode_image_bytes(path, max_dims).map(|img| images.add(img))
}

fn reload_gallery_entries(state: &mut ScreenshotsGalleryState, images: &mut Assets<Image>) {
    if let Some(h) = state.full_preview_handle.take() {
        images.remove(&h);
    }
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
                let task = pool.spawn(async move {
                    decode_image_bytes(&p_clone, Some((320, 180)))
                });
                state.pending_thumbs.push((p.clone(), task));
                Handle::default()
            }
        })
        .collect();

    if let Some(sel) = state.preview_idx {
        if sel >= state.files.len() {
            state.preview_idx = None;
        } else {
            state.full_preview_handle =
                load_image_as_bevy_handle(&state.files[sel], images, Some((1920, 1080)));
        }
    }
    state.needs_rebuild = true;
}

fn poll_pending_thumbnails(
    mut state: ResMut<ScreenshotsGalleryState>,
    mut images: ResMut<Assets<Image>>,
) {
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
        for (path, img_opt) in completed {
            if let Some(img) = img_opt {
                let handle = images.add(img);
                state.thumb_cache.insert(path.clone(), handle.clone());
                if let Some(pos) = state.files.iter().position(|f| f == &path) {
                    if pos < state.thumbnails.len() {
                        state.thumbnails[pos] = handle;
                    }
                }
            }
        }
        state.needs_rebuild = true;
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
    _asset_server: Res<AssetServer>,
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

    let font = app_font
        .as_ref()
        .map(|f| FontSource::from(f.handle.clone()))
        .unwrap_or_default();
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

    // ZIndex(40) keeps the entire gallery cleanly BELOW the custom cursor (ZIndex(9999))!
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
                ..default()
            },
            BackgroundColor(if from_main_menu {
                Color::srgba(0.02, 0.03, 0.06, 0.45)
            } else {
                Color::srgba(0.045, 0.052, 0.070, 0.85)
            }),
            ZIndex(40),
        ))
        .with_children(|outer| {
            outer
                .spawn(Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(24.0)),
                    row_gap: Val::Px(14.0),
                    ..default()
                })
                .with_children(|root| {
                    // Header bar
                    root.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            padding: UiRect::bottom(Val::Px(10.0)),
                            border: UiRect::bottom(Val::Px(1.5)),
                            ..default()
                        },
                        BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                    ))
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
                                make_font(24.0),
                                TextColor(palette::ACCENT_LINE),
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
                            if count > 0 {
                                let sel_all_lbl = if all_selected {
                                    t("menu.screenshots.clear_selection", "Clear Selection")
                                } else {
                                    t("menu.screenshots.select_all", "Select All")
                                };
                                btns.spawn((
                                    Button,
                                    Hovered::default(),
                                    ScreenshotsAction::SelectAllToggle,
                                    ThemedButton::default(),
                                    Node {
                                        height: Val::Px(36.0),
                                        padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(4.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(palette::BTN_NORMAL_BG),
                                    BorderColor::all(palette::BTN_NORMAL_BORDER),
                                ))
                                .with_children(|b| {
                                    b.spawn((
                                        Text::new(sel_all_lbl),
                                        make_font(13.0),
                                        TextColor(palette::TEXT_PRIMARY),
                                    ));
                                });
                            }

                            if selected_count > 0 {
                                btns.spawn((
                                    Button,
                                    Hovered::default(),
                                    ScreenshotsAction::DeleteSelected,
                                    ThemedButton::default(),
                                    Node {
                                        height: Val::Px(36.0),
                                        padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(4.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.42, 0.14, 0.14, 0.95)),
                                    BorderColor::all(Color::srgba(0.75, 0.28, 0.28, 0.95)),
                                ))
                                .with_children(|b| {
                                    b.spawn((
                                        Text::new(format!(
                                            "{} ({})",
                                            t("menu.screenshots.delete_selected", "Delete Selected"),
                                            selected_count
                                        )),
                                        make_font(13.0),
                                        TextColor(palette::TEXT_PRIMARY),
                                    ));
                                });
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
                                btns.spawn((
                                    Button,
                                    Hovered::default(),
                                    action,
                                    ThemedButton::default(),
                                    Node {
                                        height: Val::Px(36.0),
                                        padding: UiRect::axes(Val::Px(16.0), Val::Px(6.0)),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(4.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(palette::BTN_NORMAL_BG),
                                    BorderColor::all(palette::BTN_NORMAL_BORDER),
                                ))
                                .with_children(|b| {
                                    b.spawn((
                                        Text::new(label),
                                        make_font(14.0),
                                        TextColor(palette::TEXT_PRIMARY),
                                    ));
                                });
                            }
                        });
                    });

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
                                column_gap: Val::Px(16.0),
                                row_gap: Val::Px(16.0),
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

                                grid.spawn((
                                    Node {
                                        width: Val::Px(286.0),
                                        flex_direction: FlexDirection::Column,
                                        padding: UiRect::all(Val::Px(8.0)),
                                        row_gap: Val::Px(6.0),
                                        border: UiRect::all(Val::Px(if is_selected { 2.0 } else { 1.5 })),
                                        border_radius: BorderRadius::all(Val::Px(5.0)),
                                        ..default()
                                    },
                                    BackgroundColor(if is_selected {
                                        palette::BTN_ACTIVE_BG
                                    } else {
                                        palette::PANEL_BG
                                    }),
                                    BorderColor::all(if is_selected {
                                        palette::BTN_ACTIVE_BORDER
                                    } else {
                                        palette::PANEL_BORDER_SUBTLE
                                    }),
                                ))
                                .with_children(|card| {
                                    // Thumbnail click target (opens full preview) + overlay select & quick-delete buttons
                                    card.spawn(Node {
                                        width: Val::Px(268.0),
                                        height: Val::Px(150.0),
                                        ..default()
                                    })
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

                                        // Top-left Select checkbox
                                        thumb_wrap
                                            .spawn((
                                                Button,
                                                Hovered::default(),
                                                ScreenshotsAction::ToggleSelect(idx),
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    top: Val::Px(6.0),
                                                    left: Val::Px(6.0),
                                                    width: Val::Px(24.0),
                                                    height: Val::Px(24.0),
                                                    border: UiRect::all(Val::Px(1.5)),
                                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                                    justify_content: JustifyContent::Center,
                                                    align_items: AlignItems::Center,
                                                    ..default()
                                                },
                                                BackgroundColor(if is_selected {
                                                    palette::BTN_ACTIVE_BORDER
                                                } else {
                                                    Color::srgba(0.05, 0.06, 0.08, 0.82)
                                                }),
                                                BorderColor::all(if is_selected {
                                                    palette::TEXT_PRIMARY
                                                } else {
                                                    palette::PANEL_BORDER
                                                }),
                                            ))
                                            .with_children(|cb| {
                                                if is_selected {
                                                    cb.spawn((
                                                        Text::new("✓"),
                                                        make_font(14.0),
                                                        TextColor(Color::srgb(0.04, 0.05, 0.07)),
                                                    ));
                                                }
                                            });

                                        // Top-right individual quick-delete button (no need to open preview)
                                        thumb_wrap
                                            .spawn((
                                                Button,
                                                Hovered::default(),
                                                ScreenshotsAction::DeleteSingle(idx),
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    top: Val::Px(6.0),
                                                    right: Val::Px(6.0),
                                                    width: Val::Px(24.0),
                                                    height: Val::Px(24.0),
                                                    border: UiRect::all(Val::Px(1.5)),
                                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                                    justify_content: JustifyContent::Center,
                                                    align_items: AlignItems::Center,
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgba(0.32, 0.09, 0.09, 0.86)),
                                                BorderColor::all(Color::srgba(0.70, 0.25, 0.25, 0.90)),
                                            ))
                                            .with_children(|del| {
                                                del.spawn((
                                                    Text::new("X"),
                                                    make_font(12.0),
                                                    TextColor(palette::TEXT_PRIMARY),
                                                ));
                                            });
                                    });

                                    card.spawn((
                                        Text::new(fname),
                                        make_font(12.0),
                                        TextColor(palette::TEXT_MUTED),
                                    ));
                                });
                            }
                        });
                    }

                    // Large clean Lightbox preview overlay (no ugly yellow border, cleanly below cursor)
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
                                row_gap: Val::Px(10.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.02, 0.025, 0.038, 0.96)),
                            ZIndex(60),
                        ))
                        .with_children(|lb| {
                            lb.spawn((
                                Text::new(format!("{}  ({}/{})", fname, sel + 1, count)),
                                make_font(15.0),
                                TextColor(palette::TEXT_PRIMARY),
                            ));
                            lb.spawn((
                                ImageNode::new(full_img),
                                Node {
                                    width: Val::Percent(92.0),
                                    max_height: Val::Percent(84.0),
                                    aspect_ratio: Some(16.0 / 9.0),
                                    border: UiRect::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BorderColor::all(palette::PANEL_BORDER_SUBTLE),
                            ));
                            lb.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(12.0),
                                ..default()
                            })
                            .with_children(|bar| {
                                for (action, label) in [
                                    (
                                        ScreenshotsAction::PrevPreview,
                                        t("menu.screenshots.prev", "< Prev"),
                                    ),
                                    (
                                        ScreenshotsAction::NextPreview,
                                        t("menu.screenshots.next", "Next >"),
                                    ),
                                    (
                                        ScreenshotsAction::DeletePreview,
                                        t("menu.screenshots.delete", "Delete"),
                                    ),
                                    (
                                        ScreenshotsAction::ClosePreview,
                                        t("common.close", "Close"),
                                    ),
                                ] {
                                    bar.spawn((
                                        Button,
                                        Hovered::default(),
                                        action,
                                        ThemedButton::default(),
                                        Node {
                                            height: Val::Px(36.0),
                                            padding: UiRect::axes(Val::Px(16.0), Val::Px(6.0)),
                                            border: UiRect::all(Val::Px(1.5)),
                                            border_radius: BorderRadius::all(Val::Px(4.0)),
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                        BackgroundColor(palette::BTN_NORMAL_BG),
                                        BorderColor::all(palette::BTN_NORMAL_BORDER),
                                    ))
                                    .with_children(|b| {
                                        b.spawn((
                                            Text::new(label),
                                            make_font(14.0),
                                            TextColor(palette::TEXT_PRIMARY),
                                        ));
                                    });
                                }
                            });
                        });
                    }
                });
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
                state.full_preview_handle =
                    load_image_as_bevy_handle(&state.files[idx], &mut images, Some((1920, 1080)));
                state.preview_idx = Some(idx);
                state.needs_rebuild = true;
            }
        }
        ScreenshotsAction::ClosePreview => {
            if let Some(h) = state.full_preview_handle.take() {
                images.remove(&h);
            }
            state.preview_idx = None;
            state.needs_rebuild = true;
        }
        ScreenshotsAction::PrevPreview => {
            if let Some(sel) = state.preview_idx
                && !state.files.is_empty()
            {
                let next_idx = if sel == 0 { state.files.len() - 1 } else { sel - 1 };
                if let Some(h) = state.full_preview_handle.take() {
                    images.remove(&h);
                }
                state.full_preview_handle = load_image_as_bevy_handle(
                    &state.files[next_idx],
                    &mut images,
                    Some((1920, 1080)),
                );
                state.preview_idx = Some(next_idx);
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
                state.full_preview_handle = load_image_as_bevy_handle(
                    &state.files[next_idx],
                    &mut images,
                    Some((1920, 1080)),
                );
                state.preview_idx = Some(next_idx);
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
            let next_idx = if sel == 0 { state.files.len() - 1 } else { sel - 1 };
            if let Some(h) = state.full_preview_handle.take() {
                images.remove(&h);
            }
            state.full_preview_handle =
                load_image_as_bevy_handle(&state.files[next_idx], &mut images, Some((1920, 1080)));
            state.preview_idx = Some(next_idx);
            state.needs_rebuild = true;
        } else if keyboard.just_pressed(KeyCode::ArrowRight) {
            let sel = state.preview_idx.unwrap_or(0);
            let next_idx = (sel + 1) % state.files.len();
            if let Some(h) = state.full_preview_handle.take() {
                images.remove(&h);
            }
            state.full_preview_handle =
                load_image_as_bevy_handle(&state.files[next_idx], &mut images, Some((1920, 1080)));
            state.preview_idx = Some(next_idx);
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
