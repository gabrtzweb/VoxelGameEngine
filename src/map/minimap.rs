use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    math::Rot2,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    text::FontSize,
    ui::UiTransform,
};

use crate::{
    menu::{MenuState, theme::palette},
    player::{Player, PlayerCamera},
    world::{VOXEL_SIZE, Voxel},
};

use super::{
    cache::{MapCache, MapChunk},
    color::{apply_relief_shading, unexplored_color},
};

pub const MINIMAP_SIZE: u32 = 192;
pub const MINIMAP_FRAME_SIZE: f32 = 216.0;
pub const MARKER_SIZE: u32 = 24;
const CARDINAL_BADGE_SIZE: f32 = 18.0;

#[derive(Component)]
pub struct MinimapRoot;

#[derive(Component)]
pub struct MinimapCoordsText;

#[derive(Component)]
pub struct MinimapBiomeText;

#[derive(Component)]
pub struct MinimapWeatherText;

#[derive(Component)]
pub struct MinimapTimeText;

#[derive(Component)]
pub struct MinimapTimeIcon;

#[derive(Component)]
pub struct MinimapWeatherIcon;

#[derive(Component)]
pub struct MinimapBiomeIcon;

#[derive(Component)]
pub struct MinimapDisplayImage;

#[derive(Component)]
pub struct MinimapPlayerMarker;

#[derive(Resource)]
pub struct MinimapState {
    pub terrain_image: Handle<Image>,
    pub last_player_block: IVec2,
    pub last_cache_version: u64,
    pub last_marker_yaw: f32,
    pub last_update_time: f32,
}

pub struct MinimapPlugin;

impl Plugin for MinimapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_minimap).add_systems(
            Update,
            (
                (sync_minimap_terrain, sync_minimap_marker, update_minimap_ui)
                    .run_if(in_state(crate::menu::MenuState::None)),
                manage_minimap_visibility,
            ),
        );
    }
}

fn setup_minimap(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    asset_server: Res<AssetServer>,
    app_font: Option<Res<crate::core::AppFont>>,
) {
    let font_handle = app_font.as_ref().map(|f| f.source()).unwrap_or_default();
    // 1. Create dynamic 192x192 terrain map texture
    let terrain_pixels = [18u8, 19u8, 24u8, 255u8].repeat((MINIMAP_SIZE * MINIMAP_SIZE) as usize);
    let mut terrain_img = Image::new_fill(
        Extent3d {
            width: MINIMAP_SIZE,
            height: MINIMAP_SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &terrain_pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    terrain_img.sampler = ImageSampler::nearest();
    let terrain_handle = images.add(terrain_img);

    // 2. Load directional player marker & Dark Fantasy spiked minimap frame
    let marker_handle: Handle<Image> =
        asset_server.load("textures/interfaces/icons/decorations/marker_red.png");
    let frame_handle: Handle<Image> =
        asset_server.load("textures/interfaces/containers/minimap_frame.png");

    commands.insert_resource(MinimapState {
        terrain_image: terrain_handle.clone(),
        last_player_block: IVec2::new(i32::MAX, i32::MAX),
        last_cache_version: u64::MAX,
        last_marker_yaw: f32::MAX,
        last_update_time: 0.0,
    });

    // 3. Spawn Dark Fantasy Minimap HUD in top-right corner:
    //    Spiked 216x216 minimap + clean Coordinates footer underneath
    commands
        .spawn((
            MinimapRoot,
            Node {
                position_type: PositionType::Absolute,
                top: px(18.0),
                right: px(18.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(10.0),
                ..default()
            },
            ZIndex(150),
        ))
        .with_children(|map_col| {
            // Outer Dark Fantasy forged spiked frame container (216x216 wrapping 192x192 viewport)
            map_col
                .spawn(Node {
                    position_type: PositionType::Relative,
                    width: px(MINIMAP_FRAME_SIZE),
                    height: px(MINIMAP_FRAME_SIZE),
                    display: Display::Flex,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|frame| {
                    // Inner recessed viewport container (192x192 exact)
                    frame
                        .spawn((
                            Node {
                                position_type: PositionType::Relative,
                                width: px(MINIMAP_SIZE as f32),
                                height: px(MINIMAP_SIZE as f32),
                                overflow: Overflow::clip(),
                                display: Display::Flex,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(palette::PANEL_INNER_BG),
                        ))
                        .with_children(|viewport| {
                            // Minimap Terrain Viewport Image (192x192)
                            viewport.spawn((
                                MinimapDisplayImage,
                                ImageNode {
                                    image: terrain_handle,
                                    ..default()
                                },
                                Node {
                                    width: px(MINIMAP_SIZE as f32),
                                    height: px(MINIMAP_SIZE as f32),
                                    ..default()
                                },
                                ZIndex(5),
                            ));

                            // Center Directional Player Red Marker
                            let marker_offset = (MINIMAP_SIZE as f32 - MARKER_SIZE as f32) / 2.0;
                            viewport.spawn((
                                MinimapPlayerMarker,
                                ImageNode {
                                    image: marker_handle,
                                    ..default()
                                },
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: px(marker_offset),
                                    top: px(marker_offset),
                                    width: px(MARKER_SIZE as f32),
                                    height: px(MARKER_SIZE as f32),
                                    ..default()
                                },
                                UiTransform::IDENTITY,
                                ZIndex(25),
                            ));
                        });

                    // Dark Fantasy gothic spiked border overlay (transparent center [12..204])
                    frame.spawn((
                        ImageNode::new(frame_handle),
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(0.0),
                            top: px(0.0),
                            width: px(MINIMAP_FRAME_SIZE),
                            height: px(MINIMAP_FRAME_SIZE),
                            ..default()
                        },
                        ZIndex(30),
                    ));

                    // Cardinal direction badges straddling the frame border
                    spawn_cardinal_badge(
                        frame,
                        "N",
                        font_handle.clone(),
                        palette::ACCENT_LINE,
                        palette::TEXT_ACCENT,
                        Node {
                            position_type: PositionType::Absolute,
                            top: px(-10.0),
                            width: px(CARDINAL_BADGE_SIZE),
                            height: px(CARDINAL_BADGE_SIZE),
                            border: UiRect::all(px(1.0)),
                            border_radius: BorderRadius::all(px(3.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                    );
                    spawn_cardinal_badge(
                        frame,
                        "S",
                        font_handle.clone(),
                        palette::PANEL_BORDER,
                        palette::TEXT_PRIMARY,
                        Node {
                            position_type: PositionType::Absolute,
                            bottom: px(-10.0),
                            width: px(CARDINAL_BADGE_SIZE),
                            height: px(CARDINAL_BADGE_SIZE),
                            border: UiRect::all(px(1.0)),
                            border_radius: BorderRadius::all(px(3.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                    );
                    spawn_cardinal_badge(
                        frame,
                        "W",
                        font_handle.clone(),
                        palette::PANEL_BORDER,
                        palette::TEXT_PRIMARY,
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(-10.0),
                            width: px(CARDINAL_BADGE_SIZE),
                            height: px(CARDINAL_BADGE_SIZE),
                            border: UiRect::all(px(1.0)),
                            border_radius: BorderRadius::all(px(3.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                    );
                    spawn_cardinal_badge(
                        frame,
                        "E",
                        font_handle.clone(),
                        palette::PANEL_BORDER,
                        palette::TEXT_PRIMARY,
                        Node {
                            position_type: PositionType::Absolute,
                            right: px(-10.0),
                            width: px(CARDINAL_BADGE_SIZE),
                            height: px(CARDINAL_BADGE_SIZE),
                            border: UiRect::all(px(1.0)),
                            border_radius: BorderRadius::all(px(3.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                    );
                });

            // Coordinates-only Readout Footer centered beneath the minimap
            map_col.spawn((
                MinimapCoordsText,
                Text::new("XYZ: 0, 0, 0"),
                TextFont {
                    font: font_handle.clone(),
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.96, 0.98)),
                crate::core::text_shadow_default(),
            ));
        });

    // 4. Spawn Right-Docked Vertically Centered Environment Strip (Time+Day/Season, Weather, Biome)
    //    Right-aligned text with 18x18 icons on the right edge, matching the user's HUD mockup.
    commands
        .spawn((
            MinimapRoot,
            bevy::picking::Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                right: px(18.0),
                top: px(0.0),
                bottom: px(0.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::FlexEnd,
                row_gap: px(8.0),
                ..default()
            },
            ZIndex(150),
        ))
        .with_children(|info| {
            let info_color = Color::srgb(0.95, 0.96, 0.98);

            // 1. Time + Day + Season row
            info.spawn(Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexEnd,
                column_gap: px(8.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    MinimapTimeText,
                    Text::new("06:00 - Day 1, Spring"),
                    TextFont {
                        font: font_handle.clone(),
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(info_color),
                    crate::core::text_shadow_default(),
                ));
                row.spawn((
                    MinimapTimeIcon,
                    ImageNode::new(
                        asset_server.load("textures/interfaces/icons/cycles/time_morning.png"),
                    ),
                    Node {
                        width: px(18.0),
                        height: px(18.0),
                        ..default()
                    },
                ));
            });

            // 2. Weather row
            info.spawn(Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexEnd,
                column_gap: px(8.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    MinimapWeatherText,
                    Text::new("Clear Sky"),
                    TextFont {
                        font: font_handle.clone(),
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(info_color),
                    crate::core::text_shadow_default(),
                ));
                row.spawn((
                    MinimapWeatherIcon,
                    ImageNode::new(
                        asset_server.load("textures/interfaces/icons/cycles/weather_clear.png"),
                    ),
                    Node {
                        width: px(18.0),
                        height: px(18.0),
                        ..default()
                    },
                ));
            });

            // 3. Biome row
            info.spawn(Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexEnd,
                column_gap: px(8.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    MinimapBiomeText,
                    Text::new("Grasslands"),
                    TextFont {
                        font: font_handle,
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(info_color),
                    crate::core::text_shadow_default(),
                ));
                row.spawn((
                    MinimapBiomeIcon,
                    ImageNode::new(
                        asset_server.load("textures/interfaces/icons/biomes/biome_grasslands.png"),
                    ),
                    Node {
                        width: px(18.0),
                        height: px(18.0),
                        ..default()
                    },
                ));
            });
        });
}

fn spawn_cardinal_badge(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    font: bevy::text::FontSource,
    border_color: Color,
    text_color: Color,
    node: Node,
) {
    parent
        .spawn((
            node,
            BackgroundColor(palette::BAR_BG),
            BorderColor::all(border_color),
            ZIndex(35),
        ))
        .with_child((
            Text::new(label),
            TextFont {
                font,
                font_size: FontSize::Px(12.0),
                ..default()
            },
            TextColor(text_color),
            crate::core::text_shadow_default(),
        ));
}

fn sync_minimap_terrain(
    player_query: Query<&Transform, With<Player>>,
    map_cache: Res<MapCache>,
    terrain_generator: Option<Res<crate::generation::TerrainGenerator>>,
    time: Res<Time>,
    mut minimap_state: ResMut<MinimapState>,
    mut images: ResMut<Assets<Image>>,
) {
    let is_block_lab = terrain_generator
        .as_deref()
        .is_some_and(|g| g.block_lab_mode);
    let Ok(player_transform) = player_query.single() else {
        return;
    };

    let p_pos = player_transform.translation;
    let player_block = IVec2::new(
        (p_pos.x / VOXEL_SIZE).floor() as i32,
        (p_pos.z / VOXEL_SIZE).floor() as i32,
    );

    let cache_changed = map_cache.version != minimap_state.last_cache_version;
    let moved = player_block != minimap_state.last_player_block;

    if !moved && !cache_changed {
        return;
    }

    let now = time.elapsed_secs();
    // Throttle minimap texture generation to at most 20 Hz (every 0.05s) to avoid redundant GPU re-uploads
    if (now - minimap_state.last_update_time) < 0.05 {
        return;
    }

    minimap_state.last_player_block = player_block;
    minimap_state.last_cache_version = map_cache.version;
    minimap_state.last_update_time = now;

    let Some(mut image) = images.get_mut(&minimap_state.terrain_image) else {
        return;
    };
    let Some(ref mut data) = image.data else {
        return;
    };

    let half = (MINIMAP_SIZE / 2) as i32;

    for py in 0..MINIMAP_SIZE as i32 {
        let wz = player_block.y + (py - half);
        let chunk_z = wz >> 4;
        let lz = (wz & 15) as usize;

        let north_wz = wz - 1;
        let north_chunk_z = north_wz >> 4;
        let north_lz = (north_wz & 15) as usize;

        let row_offset = (py as usize) * (MINIMAP_SIZE as usize) * 4;

        let mut cached_chunk_x = i32::MIN;
        let mut cached_chunk: Option<&MapChunk> = None;
        let mut cached_north_chunk: Option<&MapChunk> = None;

        for px in 0..MINIMAP_SIZE as i32 {
            let wx = player_block.x + (px - half);
            let chunk_x = wx >> 4;
            let lx = (wx & 15) as usize;

            if chunk_x != cached_chunk_x {
                cached_chunk_x = chunk_x;
                cached_chunk = map_cache.get_chunk(IVec2::new(chunk_x, chunk_z));
                cached_north_chunk = if chunk_z == north_chunk_z {
                    cached_chunk
                } else {
                    map_cache.get_chunk(IVec2::new(chunk_x, north_chunk_z))
                };
            }

            let idx = row_offset + (px as usize) * 4;

            let color = if is_block_lab {
                use crate::generation::generator::chunk_fill::{
                    DISPLAY_WORLD_CHUNK_MAX_X, DISPLAY_WORLD_CHUNK_MAX_Z,
                    DISPLAY_WORLD_CHUNK_MIN_X, DISPLAY_WORLD_CHUNK_MIN_Z,
                    sample_display_world_top_surface,
                };
                let min_x = DISPLAY_WORLD_CHUNK_MIN_X * 16;
                let max_x = (DISPLAY_WORLD_CHUNK_MAX_X + 1) * 16 - 1;
                let min_z = DISPLAY_WORLD_CHUNK_MIN_Z * 16;
                let max_z = (DISPLAY_WORLD_CHUNK_MAX_Z + 1) * 16 - 1;
                if wx < min_x || wx > max_x || wz < min_z || wz > max_z {
                    super::color::display_void_color(wx, wz)
                } else if wx <= min_x + 1 || wx >= max_x - 1 || wz <= min_z + 1 || wz >= max_z - 1 {
                    [96, 108, 130, 255]
                } else if let Some(chunk) = cached_chunk
                    && chunk.get(lx, lz).voxel != Voxel::Air
                {
                    let pixel = chunk.get(lx, lz);
                    let base_c = if pixel.voxel == Voxel::NullBlockPrototypeBlack {
                        [44, 46, 54, 255]
                    } else {
                        pixel.color
                    };
                    let north_h = cached_north_chunk.map(|nc| nc.get(lx, north_lz).height);
                    apply_relief_shading(base_c, pixel.height, north_h)
                } else if let Some((h, v)) = sample_display_world_top_surface(wx, wz) {
                    let base_c = if v == Voxel::NullBlockPrototypeBlack {
                        [44, 46, 54, 255]
                    } else {
                        super::color::voxel_map_color_at(v, 0, wx, wz)
                    };
                    let nh = sample_display_world_top_surface(wx, wz - 1).map(|t| t.0);
                    apply_relief_shading(base_c, h, nh)
                } else {
                    [44, 46, 54, 255]
                }
            } else if let Some(chunk) = cached_chunk {
                let pixel = chunk.get(lx, lz);
                if pixel.voxel != Voxel::Air {
                    let north_h = cached_north_chunk.map(|nc| nc.get(lx, north_lz).height);
                    apply_relief_shading(pixel.color, pixel.height, north_h)
                } else {
                    unexplored_color(wx, wz)
                }
            } else {
                unexplored_color(wx, wz)
            };

            data[idx] = color[0];
            data[idx + 1] = color[1];
            data[idx + 2] = color[2];
            data[idx + 3] = color[3];
        }
    }
}

fn sync_minimap_marker(
    camera_query: Query<&Transform, (With<Camera3d>, With<PlayerCamera>)>,
    mut marker_query: Query<&mut UiTransform, With<MinimapPlayerMarker>>,
    mut minimap_state: ResMut<MinimapState>,
) {
    let Ok(camera_transform) = camera_query.single() else {
        return;
    };

    let (yaw, _, _) = camera_transform.rotation.to_euler(EulerRot::YXZ);

    if (yaw - minimap_state.last_marker_yaw).abs() < 0.015 {
        return;
    }

    minimap_state.last_marker_yaw = yaw;

    for mut ui_transform in &mut marker_query {
        ui_transform.rotation = Rot2::radians(-yaw);
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_minimap_ui(
    player_query: Query<&Transform, With<Player>>,
    texts: (
        Query<
            &mut Text,
            (
                With<MinimapCoordsText>,
                Without<MinimapBiomeText>,
                Without<MinimapWeatherText>,
                Without<MinimapTimeText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<MinimapBiomeText>,
                Without<MinimapCoordsText>,
                Without<MinimapWeatherText>,
                Without<MinimapTimeText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<MinimapWeatherText>,
                Without<MinimapCoordsText>,
                Without<MinimapBiomeText>,
                Without<MinimapTimeText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<MinimapTimeText>,
                Without<MinimapCoordsText>,
                Without<MinimapBiomeText>,
                Without<MinimapWeatherText>,
            ),
        >,
    ),
    icons: (
        Query<
            (&mut ImageNode, &mut Visibility),
            (
                With<MinimapBiomeIcon>,
                Without<MinimapWeatherIcon>,
                Without<MinimapTimeIcon>,
            ),
        >,
        Query<
            &mut ImageNode,
            (
                With<MinimapWeatherIcon>,
                Without<MinimapBiomeIcon>,
                Without<MinimapTimeIcon>,
            ),
        >,
        Query<
            &mut ImageNode,
            (
                With<MinimapTimeIcon>,
                Without<MinimapBiomeIcon>,
                Without<MinimapWeatherIcon>,
            ),
        >,
    ),
    resources: (
        Option<Res<crate::player::PlayerEnvironmentStatus>>,
        Option<Res<crate::environment::EnvironmentState>>,
        Option<Res<crate::environment::weather::WeatherManager>>,
        Option<Res<crate::core::Localization>>,
        Option<Res<crate::generation::TerrainGenerator>>,
        Res<AssetServer>,
    ),
    mut last_lab: Local<Option<bool>>,
    mut last_icons: Local<(
        Option<&'static str>,
        Option<&'static str>,
        Option<&'static str>,
    )>,
    mut last_texts: Local<(
        Option<IVec3>,
        Option<(crate::generation::BiomeType, crate::core::Locale)>,
        Option<(
            crate::environment::weather::WeatherType,
            crate::core::Locale,
        )>,
        Option<(
            u32,
            u32,
            u32,
            crate::environment::time::Season,
            crate::core::Locale,
        )>,
    )>,
) {
    let Ok(player_transform) = player_query.single() else {
        return;
    };

    let (mut coords_query, mut biome_query, mut weather_query, mut time_query) = texts;
    let (mut biome_icon_q, mut weather_icon_q, mut time_icon_q) = icons;
    let (env_status, environment, weather, loc, generator, asset_server) = resources;
    let locale_key = loc
        .as_ref()
        .map_or(crate::core::Locale::EnUs, |l| l.active_locale);

    let p = player_transform.translation;
    let vx = (p.x / VOXEL_SIZE).floor() as i32;
    let vy = (p.y / VOXEL_SIZE + 0.05).floor() as i32;
    let vz = (p.z / VOXEL_SIZE).floor() as i32;
    let voxel_pos = IVec3::new(vx, vy, vz);

    if last_texts.0 != Some(voxel_pos) {
        last_texts.0 = Some(voxel_pos);
        let coords_str = format!("XYZ: {vx}, {vy}, {vz}");
        for mut text in &mut coords_query {
            if **text != coords_str {
                **text = coords_str.clone();
            }
        }
    }

    let is_block_lab = generator.as_deref().is_some_and(|g| g.block_lab_mode);
    if is_block_lab {
        if *last_lab != Some(true) {
            *last_lab = Some(true);
            last_texts.1 = None;
            last_icons.0 = None;
            for mut text in &mut biome_query {
                if !text.is_empty() {
                    text.clear();
                }
            }
            for (_img, mut vis) in &mut biome_icon_q {
                *vis = Visibility::Hidden;
            }
        }
    } else {
        if *last_lab != Some(false) {
            *last_lab = Some(false);
            last_texts.1 = None;
            last_icons.0 = None;
            for (_img, mut vis) in &mut biome_icon_q {
                *vis = Visibility::Inherited;
            }
        }
        let biome = env_status.map_or(crate::generation::BiomeType::Grasslands, |s| {
            s.current_biome
        });
        if last_texts.1 != Some((biome, locale_key)) {
            last_texts.1 = Some((biome, locale_key));
            let biome_str = loc
                .as_deref()
                .map_or_else(|| biome.name(), |l| l.t(biome.translation_key()));
            for mut text in &mut biome_query {
                if **text != biome_str {
                    **text = biome_str.to_string();
                }
            }
        }
        let biome_icon_path = biome.icon_asset_path();
        if last_icons.0 != Some(biome_icon_path) {
            last_icons.0 = Some(biome_icon_path);
            let h = asset_server.load(biome_icon_path);
            for (mut img, _vis) in &mut biome_icon_q {
                img.image = h.clone();
            }
        }
    }

    let weather_type = weather
        .as_ref()
        .map_or(crate::environment::weather::WeatherType::Clear, |w| {
            w.target
        });
    let weather_icon_path = weather_type.icon_path();
    if last_texts.2 != Some((weather_type, locale_key)) {
        last_texts.2 = Some((weather_type, locale_key));
        let weather_str = loc
            .as_deref()
            .map_or(weather_type.name(), |l| l.t(weather_type.loc_key()));
        for mut text in &mut weather_query {
            if **text != weather_str {
                **text = weather_str.to_string();
            }
        }
    }
    if last_icons.1 != Some(weather_icon_path) {
        last_icons.1 = Some(weather_icon_path);
        let h = asset_server.load(weather_icon_path);
        for mut img in &mut weather_icon_q {
            img.image = h.clone();
        }
    }

    let (day, h, m, season) = if let Some(ref env) = environment {
        let (h, m) = crate::environment::time::clock_hour_minute(env.time_of_day);
        (env.day_of_season(), h, m, env.season())
    } else {
        (1, 6, 0, crate::environment::time::Season::Spring)
    };

    if last_texts.3 != Some((day, h, m, season, locale_key)) {
        last_texts.3 = Some((day, h, m, season, locale_key));
        let season_key = match season {
            crate::environment::time::Season::Spring => "season.spring",
            crate::environment::time::Season::Summer => "season.summer",
            crate::environment::time::Season::Autumn => "season.autumn",
            crate::environment::time::Season::Winter => "season.winter",
        };
        let season_display = loc
            .as_deref()
            .map_or_else(|| season.name(), |l| l.t(season_key));
        let day_word = loc.as_deref().map_or("Day", |l| l.t("journal.day"));
        let time_full_str = format!("{h:02}:{m:02} - {day_word} {day}, {season_display}");
        for mut text in &mut time_query {
            if **text != time_full_str {
                **text = time_full_str.clone();
            }
        }
    }
    let time_icon_path = match h {
        5..=10 => "textures/interfaces/icons/cycles/time_morning.png",
        11..=16 => "textures/interfaces/icons/cycles/time_noon.png",
        17..=20 => "textures/interfaces/icons/cycles/time_evening.png",
        _ => "textures/interfaces/icons/cycles/time_night.png",
    };
    if last_icons.2 != Some(time_icon_path) {
        last_icons.2 = Some(time_icon_path);
        let h_img = asset_server.load(time_icon_path);
        for mut img in &mut time_icon_q {
            img.image = h_img.clone();
        }
    }
}

fn manage_minimap_visibility(
    menu_state: Option<Res<State<MenuState>>>,
    mut root_query: Query<&mut Visibility, With<MinimapRoot>>,
) {
    let Some(menu_state) = menu_state else {
        return;
    };

    let hide = *menu_state.get() != MenuState::None;

    let target_vis = if hide {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };

    for mut vis in &mut root_query {
        if *vis != target_vis {
            *vis = target_vis;
        }
    }
}
