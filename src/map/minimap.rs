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
    generation::TerrainGenerator,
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
pub struct MinimapDateText;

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
                sync_minimap_terrain,
                sync_minimap_marker,
                update_minimap_ui,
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
    //    Left column: icon+text readout (Season/Day, Time, Weather, Biome)
    //    Right column: spiked 216x216 minimap + clean Coordinates footer underneath
    commands
        .spawn((
            MinimapRoot,
            Node {
                position_type: PositionType::Absolute,
                top: px(18.0),
                right: px(18.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::FlexStart,
                column_gap: px(14.0),
                ..default()
            },
            ZIndex(150),
        ))
        .with_children(|root| {
            // Left Readout Column (Season/Day + Time, Weather, Biome with pixel-art icons)
            root.spawn(Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: px(6.0),
                margin: UiRect::top(px(6.0)),
                ..default()
            })
            .with_children(|info| {
                let info_color = Color::srgb(0.95, 0.96, 0.98);
                info.spawn((
                    MinimapDateText,
                    Text::new("Spring - Day 1"),
                    TextFont {
                        font: font_handle.clone(),
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.90, 0.32, 0.36)),
                    crate::core::text_shadow_default(),
                ));

                // Time row
                info.spawn(Node {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(6.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        MinimapTimeText,
                        Text::new("06:00"),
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
                            asset_server.load("textures/interfaces/icons/time_morning.png"),
                        ),
                        Node {
                            width: px(18.0),
                            height: px(18.0),
                            ..default()
                        },
                    ));
                });

                // Weather row
                info.spawn(Node {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(6.0),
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
                            asset_server.load("textures/interfaces/icons/weather_clear.png"),
                        ),
                        Node {
                            width: px(18.0),
                            height: px(18.0),
                            ..default()
                        },
                    ));
                });

                // Biome row
                info.spawn(Node {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: px(6.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        MinimapBiomeText,
                        Text::new("Grasslands"),
                        TextFont {
                            font: font_handle.clone(),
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

            // Right Minimap Column: [216x216 Spiked Frame] + [Coordinates Footer]
            root.spawn(Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(10.0),
                ..default()
            })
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
                        font: font_handle,
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.95, 0.96, 0.98)),
                    crate::core::text_shadow_default(),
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
    time: Res<Time>,
    mut minimap_state: ResMut<MinimapState>,
    mut images: ResMut<Assets<Image>>,
) {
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

            let color = if let Some(chunk) = cached_chunk {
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
                Without<MinimapDateText>,
                Without<MinimapTimeText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<MinimapBiomeText>,
                Without<MinimapCoordsText>,
                Without<MinimapWeatherText>,
                Without<MinimapDateText>,
                Without<MinimapTimeText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<MinimapWeatherText>,
                Without<MinimapCoordsText>,
                Without<MinimapBiomeText>,
                Without<MinimapDateText>,
                Without<MinimapTimeText>,
            ),
        >,
        Query<
            &mut Text,
            (
                With<MinimapDateText>,
                Without<MinimapCoordsText>,
                Without<MinimapBiomeText>,
                Without<MinimapWeatherText>,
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
                Without<MinimapDateText>,
            ),
        >,
    ),
    icons: (
        Query<
            &mut ImageNode,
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
        Option<Res<TerrainGenerator>>,
        Option<Res<crate::environment::EnvironmentState>>,
        Option<Res<crate::environment::weather::WeatherManager>>,
        Option<Res<crate::core::Localization>>,
        Res<AssetServer>,
    ),
    mut last_icons: Local<(
        Option<&'static str>,
        Option<&'static str>,
        Option<&'static str>,
    )>,
) {
    let Ok(player_transform) = player_query.single() else {
        return;
    };

    let (
        mut coords_query,
        mut biome_query,
        mut weather_query,
        mut date_query,
        mut time_query,
    ) = texts;
    let (mut biome_icon_q, mut weather_icon_q, mut time_icon_q) = icons;
    let (terrain_generator, environment, weather, loc, asset_server) = resources;

    let p = player_transform.translation;
    let vx = (p.x / VOXEL_SIZE).floor() as i32;
    let vy = (p.y / VOXEL_SIZE + 0.05).floor() as i32;
    let vz = (p.z / VOXEL_SIZE).floor() as i32;

    let coords_str = format!("XYZ: {vx}, {vy}, {vz}");
    for mut text in &mut coords_query {
        if **text != coords_str {
            **text = coords_str.clone();
        }
    }

    let biome = if let Some(ref generator) = terrain_generator {
        generator.sample_column(vx, vz).biome
    } else {
        crate::generation::BiomeType::Grasslands
    };
    let biome_str = if let Some(ref l) = loc {
        l.t(biome.translation_key()).to_string()
    } else {
        biome.name().to_string()
    };
    for mut text in &mut biome_query {
        if **text != biome_str {
            **text = biome_str.clone();
        }
    }
    let biome_icon_path = biome.icon_asset_path();
    if last_icons.0 != Some(biome_icon_path) {
        last_icons.0 = Some(biome_icon_path);
        let h = asset_server.load(biome_icon_path);
        for mut img in &mut biome_icon_q {
            img.image = h.clone();
        }
    }

    let (weather_name, weather_key, weather_icon_path) = if let Some(ref w) = weather {
        let (key, icon_p) = match w.target {
            crate::environment::weather::WeatherType::Clear => (
                "weather.clear_sky",
                "textures/interfaces/icons/weather_clear.png",
            ),
            crate::environment::weather::WeatherType::Rain => (
                "weather.rain",
                "textures/interfaces/icons/weather_raining.png",
            ),
            crate::environment::weather::WeatherType::HeavyRain => (
                "weather.heavy_rain",
                "textures/interfaces/icons/weather_heavy_rain.png",
            ),
            crate::environment::weather::WeatherType::Thunderstorm => (
                "weather.thunderstorm",
                "textures/interfaces/icons/weather_thunder.png",
            ),
            crate::environment::weather::WeatherType::Snow => (
                "weather.snow",
                "textures/interfaces/icons/weather_snow.png",
            ),
            crate::environment::weather::WeatherType::Blizzard => (
                "weather.blizzard",
                "textures/interfaces/icons/weather_blizzard.png",
            ),
            crate::environment::weather::WeatherType::DustStorm => (
                "weather.dust_storm",
                "textures/interfaces/icons/weather_dust_storm.png",
            ),
        };
        (w.target.name(), key, icon_p)
    } else {
        (
            "Clear Sky",
            "weather.clear_sky",
            "textures/interfaces/icons/weather_clear.png",
        )
    };
    let weather_str = if let Some(ref l) = loc {
        l.t(weather_key).to_string()
    } else {
        weather_name.to_string()
    };
    for mut text in &mut weather_query {
        if **text != weather_str {
            **text = weather_str.clone();
        }
    }
    if last_icons.1 != Some(weather_icon_path) {
        last_icons.1 = Some(weather_icon_path);
        let h = asset_server.load(weather_icon_path);
        for mut img in &mut weather_icon_q {
            img.image = h.clone();
        }
    }

    let (day, h, time_str, season_key, season_name) = if let Some(ref env) = environment {
        let hours = (env.time_of_day * 24.0 + 6.0).rem_euclid(24.0);
        let h = hours.floor() as u32;
        let m = ((hours - hours.floor()) * 60.0).floor() as u32;
        let key = match env.season() {
            crate::environment::time::Season::Spring => "season.spring",
            crate::environment::time::Season::Summer => "season.summer",
            crate::environment::time::Season::Autumn => "season.autumn",
            crate::environment::time::Season::Winter => "season.winter",
        };
        (
            env.day_of_season(),
            h,
            format!("{h:02}:{m:02}"),
            key,
            env.season().name().to_string(),
        )
    } else {
        (1, 6, "06:00".to_string(), "season.spring", "Spring".to_string())
    };

    let season_display = loc
        .as_ref()
        .map_or_else(|| season_name.clone(), |l| l.t(season_key).to_string());
    let day_word = if loc
        .as_ref()
        .is_some_and(|l| l.active_locale.code().starts_with("pt"))
    {
        "Dia"
    } else {
        "Day"
    };
    let date_str = format!("{season_display} - {day_word} {day}");
    for mut text in &mut date_query {
        if **text != date_str {
            **text = date_str.clone();
        }
    }
    for mut text in &mut time_query {
        if **text != time_str {
            **text = time_str.clone();
        }
    }
    let time_icon_path = match h {
        5..=10 => "textures/interfaces/icons/time_morning.png",
        11..=16 => "textures/interfaces/icons/time_noon.png",
        17..=20 => "textures/interfaces/icons/time_evening.png",
        _ => "textures/interfaces/icons/time_night.png",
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
