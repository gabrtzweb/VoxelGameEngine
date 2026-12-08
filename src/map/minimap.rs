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
pub const MINIMAP_FRAME_SIZE: f32 = 208.0;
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

    // 2. Load directional player marker texture
    let marker_handle: Handle<Image> =
        asset_server.load("textures/interfaces/atlases/decorations/marker_red.png");

    commands.insert_resource(MinimapState {
        terrain_image: terrain_handle.clone(),
        last_player_block: IVec2::new(i32::MAX, i32::MAX),
        last_cache_version: u64::MAX,
        last_marker_yaw: f32::MAX,
        last_update_time: 0.0,
    });

    // 3. Spawn pure-code Dark Iron Minimap HUD in top-right corner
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
        .with_children(|root| {
            // Outer Dark Iron forged frame
            root.spawn((
                Node {
                    position_type: PositionType::Relative,
                    width: px(MINIMAP_FRAME_SIZE),
                    height: px(MINIMAP_FRAME_SIZE),
                    border: UiRect::all(px(2.0)),
                    border_radius: BorderRadius::all(px(6.0)),
                    display: Display::Flex,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(palette::PANEL_BG),
                BorderColor::all(palette::PANEL_BORDER),
            ))
            .with_children(|frame| {
                // Inner recessed viewport container with clipped rounded corners
                frame
                    .spawn((
                        Node {
                            position_type: PositionType::Relative,
                            width: px(MINIMAP_SIZE as f32 + 2.0),
                            height: px(MINIMAP_SIZE as f32 + 2.0),
                            border: UiRect::all(px(1.0)),
                            border_radius: BorderRadius::all(px(3.0)),
                            overflow: Overflow::clip(),
                            display: Display::Flex,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(palette::PANEL_INNER_BG),
                        BorderColor::all(palette::PANEL_BORDER_SUBTLE),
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

            // Information Readout Footer (Transparent, no background card)
            root.spawn(Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(2.0),
                ..default()
            })
            .with_children(|pill| {
                let info_color = Color::srgb(0.96, 0.96, 0.98);
                pill.spawn((
                    MinimapCoordsText,
                    Text::new("Coordinates: XYZ: 0, 0, 0"),
                    TextFont {
                        font: font_handle.clone(),
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(info_color),
                    crate::core::text_shadow_default(),
                ));
                pill.spawn((
                    MinimapDateText,
                    Text::new("Day: 1, 06:00, spring"),
                    TextFont {
                        font: font_handle.clone(),
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(info_color),
                    crate::core::text_shadow_default(),
                ));
                pill.spawn((
                    MinimapBiomeText,
                    Text::new("Biome: Steppe"),
                    TextFont {
                        font: font_handle.clone(),
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(info_color),
                    crate::core::text_shadow_default(),
                ));
                pill.spawn((
                    MinimapWeatherText,
                    Text::new("Weather: Clear Sky"),
                    TextFont {
                        font: font_handle.clone(),
                        font_size: FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(info_color),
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
            ZIndex(30),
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

fn update_minimap_ui(
    player_query: Query<&Transform, With<Player>>,
    mut coords_query: Query<
        &mut Text,
        (
            With<MinimapCoordsText>,
            Without<MinimapBiomeText>,
            Without<MinimapWeatherText>,
            Without<MinimapDateText>,
        ),
    >,
    mut biome_query: Query<
        &mut Text,
        (
            With<MinimapBiomeText>,
            Without<MinimapCoordsText>,
            Without<MinimapWeatherText>,
            Without<MinimapDateText>,
        ),
    >,
    mut weather_query: Query<
        &mut Text,
        (
            With<MinimapWeatherText>,
            Without<MinimapCoordsText>,
            Without<MinimapBiomeText>,
            Without<MinimapDateText>,
        ),
    >,
    mut date_query: Query<
        &mut Text,
        (
            With<MinimapDateText>,
            Without<MinimapCoordsText>,
            Without<MinimapBiomeText>,
            Without<MinimapWeatherText>,
        ),
    >,
    terrain_generator: Option<Res<TerrainGenerator>>,
    environment: Option<Res<crate::environment::EnvironmentState>>,
    weather: Option<Res<crate::environment::weather::WeatherManager>>,
    loc: Option<Res<crate::core::Localization>>,
) {
    let Ok(player_transform) = player_query.single() else {
        return;
    };

    let p = player_transform.translation;
    let vx = (p.x / VOXEL_SIZE).floor() as i32;
    let vy = (p.y / VOXEL_SIZE + 0.05).floor() as i32;
    let vz = (p.z / VOXEL_SIZE).floor() as i32;

    let coords_str = if let Some(ref l) = loc {
        l.t_fmt(
            "hud.coordinates",
            &[&vx.to_string(), &vy.to_string(), &vz.to_string()],
        )
    } else {
        format!("Coordinates: XYZ: {}, {}, {}", vx, vy, vz)
    };
    for mut text in &mut coords_query {
        if **text != coords_str {
            **text = coords_str.clone();
        }
    }

    let (biome_name, biome_key) = if let Some(ref generator) = terrain_generator {
        let b = generator.sample_column(vx, vz).biome;
        (b.name(), b.translation_key())
    } else {
        ("Temperate Plains", "biome.temperate_plains")
    };

    let biome_str = if let Some(ref l) = loc {
        let biome_display = l.t(biome_key);
        l.t_fmt("hud.biome", &[biome_display])
    } else {
        format!("Biome: {}", biome_name)
    };
    for mut text in &mut biome_query {
        if **text != biome_str {
            **text = biome_str.clone();
        }
    }

    let (weather_name, weather_key) = if let Some(ref w) = weather {
        let key = match w.target {
            crate::environment::weather::WeatherType::Clear => "weather.clear_sky",
            crate::environment::weather::WeatherType::Rain => "weather.rain",
            crate::environment::weather::WeatherType::HeavyRain => "weather.heavy_rain",
            crate::environment::weather::WeatherType::Thunderstorm => "weather.thunderstorm",
            crate::environment::weather::WeatherType::Snow => "weather.snow",
            crate::environment::weather::WeatherType::Blizzard => "weather.blizzard",
            crate::environment::weather::WeatherType::DustStorm => "weather.dust_storm",
        };
        (w.target.name(), key)
    } else {
        ("Clear Sky", "weather.clear_sky")
    };

    let weather_str = if let Some(ref l) = loc {
        let weather_display = l.t(weather_key);
        l.t_fmt("hud.weather", &[weather_display])
    } else {
        format!("Weather: {}", weather_name)
    };
    for mut text in &mut weather_query {
        if **text != weather_str {
            **text = weather_str.clone();
        }
    }

    let (day, time_str, season_key, season_name) = if let Some(ref env) = environment {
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
            format!("{h:02}:{m:02}"),
            key,
            env.season().name().to_lowercase(),
        )
    } else {
        (
            1,
            "06:00".to_string(),
            "season.spring",
            "spring".to_string(),
        )
    };

    let date_str = if let Some(ref l) = loc {
        let season_display = l.t(season_key);
        l.t_fmt("hud.date", &[&day.to_string(), &time_str, season_display])
    } else {
        format!("Day: {day}, {time_str}, {season_name}")
    };
    for mut text in &mut date_query {
        if **text != date_str {
            **text = date_str.clone();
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
