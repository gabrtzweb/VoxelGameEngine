use super::*;
use bevy::{math::Rot2, prelude::*, ui::UiTransform, window::PrimaryWindow};

use crate::{
    core::Localization,
    environment::EnvironmentState,
    player::{Player, PlayerCamera},
    world::{VOXEL_SIZE, Voxel},
};

use super::super::{
    cache::MapCache,
    color::{apply_relief_shading, unexplored_color},
};

pub(super) fn daylight_tint(time_of_day: f32) -> [f32; 3] {
    // 0.00 = dawn (06:00), 0.25 = noon (12:00), 0.50 = dusk (18:00), 0.75 = midnight (00:00)
    let sun = (time_of_day * std::f32::consts::TAU).sin().clamp(-1.0, 1.0);
    if sun >= 0.2 {
        let t = ((sun - 0.2) / 0.8).clamp(0.0, 1.0);
        [0.92 + 0.08 * t, 0.88 + 0.12 * t, 0.84 + 0.16 * t]
    } else if sun >= -0.2 {
        let t = ((sun + 0.2) / 0.4).clamp(0.0, 1.0);
        [0.54 + 0.38 * t, 0.44 + 0.44 * t, 0.48 + 0.36 * t]
    } else {
        let t = ((sun + 1.0) / 0.8).clamp(0.0, 1.0);
        [0.24 + 0.30 * t, 0.28 + 0.16 * t, 0.44 + 0.04 * t]
    }
}

pub(super) fn sync_world_map_terrain(
    map_cache: Res<MapCache>,
    layers: Res<WorldMapLayers>,
    env_state: Option<Res<EnvironmentState>>,
    terrain_generator: Option<Res<crate::generation::TerrainGenerator>>,
    local_config: Option<Res<crate::core::LocalConfig>>,
    preloaded_map: Res<PreloadedWorldMap>,
    mut map_state: ResMut<WorldMapState>,
    mut images: ResMut<Assets<Image>>,
    viewport_query: Query<&ComputedNode, With<WorldMapViewport>>,
) {
    let tex_aspect = (WORLD_MAP_WIDTH as f32) / (WORLD_MAP_HEIGHT as f32);
    let vp_aspect = viewport_query
        .single()
        .ok()
        .map(|c| c.size())
        .filter(|s| s.x > 1.0 && s.y > 1.0)
        .map_or(tex_aspect, |s| s.x / s.y);

    let time_of_day = env_state.as_ref().map_or(0.5, |e| e.time_of_day);
    let time_bucket = if layers.follow_day_night {
        (time_of_day * 120.0) as i32
    } else {
        -1
    };

    let preload_enabled = local_config
        .as_deref()
        .is_some_and(|s| s.preload_full_world_map);
    let center_dist = (map_state.center - map_state.last_drawn_center).length();
    let zoom_diff = (map_state.zoom - map_state.last_drawn_zoom).abs();
    let aspect_diff = (vp_aspect - map_state.last_drawn_aspect).abs();
    let cache_changed = map_cache.version != map_state.last_cache_version;
    let preloaded_changed = preloaded_map.version != map_state.last_preloaded_version
        || preload_enabled != map_state.last_preload_enabled;
    let layers_changed = *layers != map_state.last_drawn_layers;
    let time_changed = time_bucket != map_state.last_drawn_time_bucket;

    if center_dist < 0.25
        && zoom_diff < 0.005
        && aspect_diff < 0.005
        && !cache_changed
        && !preloaded_changed
        && !layers_changed
        && !time_changed
    {
        return;
    }

    map_state.last_drawn_center = map_state.center;
    map_state.last_drawn_zoom = map_state.zoom;
    map_state.last_drawn_aspect = vp_aspect;
    map_state.last_cache_version = map_cache.version;
    map_state.last_preloaded_version = preloaded_map.version;
    map_state.last_preload_enabled = preload_enabled;
    map_state.last_drawn_layers = *layers;
    map_state.last_drawn_time_bucket = time_bucket;

    let Some(mut image) = images.get_mut(&map_state.terrain_image) else {
        return;
    };
    let Some(ref mut data) = image.data else {
        return;
    };

    let half_w = (WORLD_MAP_WIDTH as f32) / 2.0;
    let half_h = (WORLD_MAP_HEIGHT as f32) / 2.0;
    let zoom = if map_state.zoom.is_finite() && map_state.zoom > 0.02 {
        map_state.zoom
    } else {
        1.0
    };
    let aspect_scale_x = (vp_aspect / tex_aspect).clamp(0.25, 4.0);
    let zoom_x = zoom / aspect_scale_x;
    let center = if map_state.center.is_finite() {
        map_state.center
    } else {
        Vec2::ZERO
    };
    let tint = if layers.follow_day_night {
        daylight_tint(time_of_day)
    } else {
        [1.0, 1.0, 1.0]
    };
    let is_block_lab = terrain_generator
        .as_deref()
        .is_some_and(|g| g.block_lab_mode);
    let lab_bounds = if is_block_lab {
        None
    } else {
        terrain_generator
            .as_deref()
            .map(|g| g.active_half_extents())
    };
    let preload_spec: Option<(u64, f32, f32)> = if preload_enabled {
        terrain_generator.as_deref().map(|g| {
            let (ww, wh) = g.active_world_dimensions();
            let fp = g.active_fingerprint();
            (fp, ww, wh)
        })
    } else {
        None
    };
    let use_atlas_overlay = layers.overlay_mode == MapOverlayMode::Biomes;
    // Compute a fast 8x8-cell biome overlay grid for the authored world map.
    const PROC_W: usize = (WORLD_MAP_WIDTH as usize) / 8;
    const PROC_H: usize = (WORLD_MAP_HEIGHT as usize) / 8;
    let proc_overlay: Option<Vec<[u8; 3]>> = if use_atlas_overlay {
        terrain_generator.as_deref().map(|gen_ref| {
            build_procedural_overlay_grid(
                gen_ref, center, zoom_x, zoom, half_w, half_h, PROC_W, PROC_H,
            )
        })
    } else {
        None
    };

    for py in 0..WORLD_MAP_HEIGHT {
        let raw_z = center.y + (py as f32 - half_h) / zoom;
        let wz = if raw_z.is_finite() {
            raw_z.clamp(-2_000_000.0, 2_000_000.0).floor() as i32
        } else {
            0
        };
        let row_offset = (py as usize) * (WORLD_MAP_WIDTH as usize) * 4;

        let col_z = wz >> 4;
        let lz = (wz & 15) as usize;

        let north_wz = wz.saturating_sub(1);
        let north_col_z = north_wz >> 4;
        let north_lz = (north_wz & 15) as usize;

        let mut last_col_x = i32::MIN;
        let mut current_chunk: Option<&crate::map::cache::MapChunk> = None;
        let mut north_chunk: Option<&crate::map::cache::MapChunk> = None;

        for px in 0..WORLD_MAP_WIDTH {
            let raw_x = center.x + (px as f32 - half_w) / zoom_x;
            let wx = if raw_x.is_finite() {
                raw_x.clamp(-2_000_000.0, 2_000_000.0).floor() as i32
            } else {
                0
            };
            let idx = row_offset + (px as usize) * 4;

            // Distinct void & crisp island border for Display World
            if is_block_lab {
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
                    let v = super::super::color::display_void_color(wx, wz);
                    data[idx] = v[0];
                    data[idx + 1] = v[1];
                    data[idx + 2] = v[2];
                    data[idx + 3] = 255;
                    continue;
                }
                if wx <= min_x + 1 || wx >= max_x - 1 || wz <= min_z + 1 || wz >= max_z - 1 {
                    data[idx] = 96;
                    data[idx + 1] = 108;
                    data[idx + 2] = 130;
                    data[idx + 3] = 255;
                    continue;
                }
                let col_x = wx >> 4;
                let lx = (wx & 15) as usize;
                if col_x != last_col_x {
                    last_col_x = col_x;
                    current_chunk = map_cache.get_chunk(IVec2::new(col_x, col_z));
                    north_chunk = if north_col_z == col_z {
                        current_chunk
                    } else {
                        map_cache.get_chunk(IVec2::new(col_x, north_col_z))
                    };
                }
                let mut c = if let Some(chunk) = current_chunk {
                    let pixel = chunk.get(lx, lz);
                    if pixel.voxel != Voxel::Air {
                        let base_c = if pixel.voxel == Voxel::NullBlockPrototypeBlack {
                            [44, 46, 54, 255]
                        } else {
                            pixel.color
                        };
                        let north_h = north_chunk.map(|nc| nc.get(lx, north_lz).height);
                        apply_relief_shading(base_c, pixel.height, north_h)
                    } else if let Some((h, v)) = sample_display_world_top_surface(wx, wz) {
                        let base_c = if v == Voxel::NullBlockPrototypeBlack {
                            [44, 46, 54, 255]
                        } else {
                            super::super::color::voxel_map_color_at(v, 0, wx, wz)
                        };
                        let nh = sample_display_world_top_surface(wx, wz - 1).map(|t| t.0);
                        apply_relief_shading(base_c, h, nh)
                    } else {
                        [44, 46, 54, 255]
                    }
                } else if let Some((h, v)) = sample_display_world_top_surface(wx, wz) {
                    let base_c = if v == Voxel::NullBlockPrototypeBlack {
                        [44, 46, 54, 255]
                    } else {
                        super::super::color::voxel_map_color_at(v, 0, wx, wz)
                    };
                    let nh = sample_display_world_top_surface(wx, wz - 1).map(|t| t.0);
                    apply_relief_shading(base_c, h, nh)
                } else {
                    [44, 46, 54, 255]
                };
                if layers.show_chunk_grid && (lx == 0 || lz == 0) {
                    c[0] = c[0].saturating_add(12);
                    c[1] = c[1].saturating_add(12);
                    c[2] = c[2].saturating_add(16);
                }
                data[idx] = c[0];
                data[idx + 1] = c[1];
                data[idx + 2] = c[2];
                data[idx + 3] = 255;
                continue;
            }

            // Fog of War outside bounded Laboratory world borders
            if let Some((bw, bh)) = lab_bounds {
                let half_bw = bw as i32;
                let half_bh = bh as i32;
                let dist_x = half_bw - wx.abs();
                let dist_z = half_bh - wz.abs();
                let edge_dist = dist_x.min(dist_z);
                if edge_dist <= 0 {
                    // Uncharted outer fog of war
                    let fog = unexplored_color(wx, wz);
                    data[idx] = (fog[0] as f32 * 0.55) as u8;
                    data[idx + 1] = (fog[1] as f32 * 0.58) as u8;
                    data[idx + 2] = (fog[2] as f32 * 0.65) as u8;
                    data[idx + 3] = 255;
                    continue;
                }
            }

            let col_x = wx >> 4;
            let lx = (wx & 15) as usize;

            if col_x != last_col_x {
                last_col_x = col_x;
                current_chunk = map_cache.get_chunk(IVec2::new(col_x, col_z));
                north_chunk = if north_col_z == col_z {
                    current_chunk
                } else {
                    map_cache.get_chunk(IVec2::new(col_x, north_col_z))
                };
            }

            let overlay_rgb = if let Some(ref grid) = proc_overlay {
                let gx = ((px as usize) / 8).min(PROC_W - 1);
                let gy = ((py as usize) / 8).min(PROC_H - 1);
                Some(grid[gy * PROC_W + gx])
            } else {
                None
            };

            let mut color = if let Some(rgb) = overlay_rgb {
                let mut c = if let Some(chunk) = current_chunk {
                    let pixel = chunk.get(lx, lz);
                    if pixel.voxel != Voxel::Air {
                        let north_h = north_chunk.map(|nc| nc.get(lx, north_lz).height);
                        let shaded = apply_relief_shading(pixel.color, pixel.height, north_h);
                        [
                            ((rgb[0] as f32 * 0.80) + (shaded[0] as f32 * 0.20)) as u8,
                            ((rgb[1] as f32 * 0.80) + (shaded[1] as f32 * 0.20)) as u8,
                            ((rgb[2] as f32 * 0.80) + (shaded[2] as f32 * 0.20)) as u8,
                            255,
                        ]
                    } else {
                        [
                            (rgb[0] as f32 * 0.86) as u8,
                            (rgb[1] as f32 * 0.86) as u8,
                            (rgb[2] as f32 * 0.86) as u8,
                            255,
                        ]
                    }
                } else {
                    [
                        (rgb[0] as f32 * 0.86) as u8,
                        (rgb[1] as f32 * 0.86) as u8,
                        (rgb[2] as f32 * 0.86) as u8,
                        255,
                    ]
                };

                if layers.show_chunk_grid && (lx == 0 || lz == 0) {
                    c[0] = c[0].saturating_add(10);
                    c[1] = c[1].saturating_add(10);
                    c[2] = c[2].saturating_add(14);
                }
                c
            } else if let Some(chunk) = current_chunk {
                let pixel = chunk.get(lx, lz);
                if pixel.voxel != Voxel::Air {
                    let north_h = north_chunk.map(|nc| nc.get(lx, north_lz).height);
                    let mut c = apply_relief_shading(pixel.color, pixel.height, north_h);

                    // Subtle topographic elevation contour lines on 8-block height band transitions
                    if layers.show_elevation
                        && pixel.water_depth == 0
                        && north_h.is_some_and(|nh| (pixel.height >> 3) != (nh >> 3))
                    {
                        c[0] = (c[0] as f32 * 0.88) as u8;
                        c[1] = (c[1] as f32 * 0.88) as u8;
                        c[2] = (c[2] as f32 * 0.88) as u8;
                    }

                    // Day/Night dynamic lighting tint
                    if layers.follow_day_night {
                        c[0] = (c[0] as f32 * tint[0]).clamp(0.0, 255.0) as u8;
                        c[1] = (c[1] as f32 * tint[1]).clamp(0.0, 255.0) as u8;
                        c[2] = (c[2] as f32 * tint[2]).clamp(0.0, 255.0) as u8;
                    }

                    // Subtle 16x16 Chunk Grid overlay
                    if layers.show_chunk_grid && (lx == 0 || lz == 0) {
                        c[0] = c[0].saturating_add(10);
                        c[1] = c[1].saturating_add(10);
                        c[2] = c[2].saturating_add(14);
                    }

                    c
                } else if let Some((fp, ww, wh)) = preload_spec
                    && let Some(mut c) =
                        preloaded_map.sample(wx, wz, fp, ww, wh, layers.show_elevation)
                {
                    if layers.follow_day_night {
                        c[0] = (c[0] as f32 * tint[0]).clamp(0.0, 255.0) as u8;
                        c[1] = (c[1] as f32 * tint[1]).clamp(0.0, 255.0) as u8;
                        c[2] = (c[2] as f32 * tint[2]).clamp(0.0, 255.0) as u8;
                    }
                    if layers.show_chunk_grid && (lx == 0 || lz == 0) {
                        c[0] = c[0].saturating_add(10);
                        c[1] = c[1].saturating_add(10);
                        c[2] = c[2].saturating_add(14);
                    }
                    c
                } else {
                    unexplored_color(wx, wz)
                }
            } else if let Some((fp, ww, wh)) = preload_spec
                && let Some(mut c) = preloaded_map.sample(wx, wz, fp, ww, wh, layers.show_elevation)
            {
                if layers.follow_day_night {
                    c[0] = (c[0] as f32 * tint[0]).clamp(0.0, 255.0) as u8;
                    c[1] = (c[1] as f32 * tint[1]).clamp(0.0, 255.0) as u8;
                    c[2] = (c[2] as f32 * tint[2]).clamp(0.0, 255.0) as u8;
                }
                if layers.show_chunk_grid && (lx == 0 || lz == 0) {
                    c[0] = c[0].saturating_add(10);
                    c[1] = c[1].saturating_add(10);
                    c[2] = c[2].saturating_add(14);
                }
                c
            } else {
                unexplored_color(wx, wz)
            };

            // Soft cartographic mist vignette right inside the bounded world border
            if let Some((bw, bh)) = lab_bounds {
                let edge_dist = (bw as i32 - wx.abs()).min(bh as i32 - wz.abs());
                if edge_dist < 48 {
                    let t = (edge_dist as f32 / 48.0).clamp(0.0, 1.0);
                    let fog = unexplored_color(wx, wz);
                    let fr = fog[0] as f32 * 0.55;
                    let fg = fog[1] as f32 * 0.58;
                    let fb = fog[2] as f32 * 0.65;
                    color[0] = (fr + (color[0] as f32 - fr) * t) as u8;
                    color[1] = (fg + (color[1] as f32 - fg) * t) as u8;
                    color[2] = (fb + (color[2] as f32 - fb) * t) as u8;
                }
            }

            data[idx] = color[0];
            data[idx + 1] = color[1];
            data[idx + 2] = color[2];
            data[idx + 3] = color[3];
        }
    }
}

pub(super) fn update_world_map_ui(
    player_query: Query<&Transform, With<Player>>,
    camera_query: Query<&Transform, (With<Camera3d>, With<PlayerCamera>)>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    map_state: Res<WorldMapState>,
    layers: Res<WorldMapLayers>,
    waypoints: Res<WorldWaypoints>,
    asset_server: Res<AssetServer>,
    viewport_query: Query<(&ComputedNode, &UiGlobalTransform), With<WorldMapViewport>>,
    loc: Option<Res<Localization>>,
    terrain_generator: Option<Res<crate::generation::TerrainGenerator>>,
    mut marker_query: Query<
        (&mut Node, &mut UiTransform, &mut Visibility),
        (
            With<WorldMapPlayerMarker>,
            Without<WorldMapWaypointPin>,
            Without<WorldMapPlacementGhost>,
        ),
    >,
    mut wp_pins_query: Query<
        (&WorldMapWaypointPin, &mut Node, &mut Visibility),
        (
            Without<WorldMapPlayerMarker>,
            Without<WorldMapPlacementGhost>,
        ),
    >,
    mut ghost_query: Query<
        (&mut Node, &mut ImageNode, &mut Visibility),
        (
            With<WorldMapPlacementGhost>,
            Without<WorldMapPlayerMarker>,
            Without<WorldMapWaypointPin>,
        ),
    >,
    mut player_text_query: Query<&mut Text, (With<WorldMapInfoText>, Without<WorldMapCursorText>)>,
    mut cursor_text_query: Query<&mut Text, (With<WorldMapCursorText>, Without<WorldMapInfoText>)>,
    mut last_map_hud: Local<(
        Option<(IVec3, crate::core::Locale)>,
        Option<(i32, i32, u32, crate::core::Locale)>,
        Option<(u32, crate::core::Locale)>,
    )>,
) {
    let Ok(player_transform) = player_query.single() else {
        return;
    };
    let locale_key = loc
        .as_ref()
        .map_or(crate::core::Locale::EnUs, |l| l.active_locale);

    let p = player_transform.translation;
    let px_block = (p.x / VOXEL_SIZE).floor() as i32;
    let py_block = (p.y / VOXEL_SIZE + 0.05).floor() as i32;
    let pz_block = (p.z / VOXEL_SIZE).floor() as i32;
    let p_block = IVec3::new(px_block, py_block, pz_block);

    if last_map_hud.0 != Some((p_block, locale_key)) {
        last_map_hud.0 = Some((p_block, locale_key));
        let info_str = if let Some(ref l) = loc {
            l.t_fmt(
                "map.player_pos",
                &[
                    &px_block.to_string(),
                    &py_block.to_string(),
                    &pz_block.to_string(),
                ],
            )
        } else {
            format!("Player: X: {} Y: {} Z: {}", px_block, py_block, pz_block)
        };
        for mut text in &mut player_text_query {
            if **text != info_str {
                **text = info_str.clone();
            }
        }
    }

    let half_w = (WORLD_MAP_WIDTH as f32) / 2.0;
    let half_h = (WORLD_MAP_HEIGHT as f32) / 2.0;
    let tex_aspect = (WORLD_MAP_WIDTH as f32) / (WORLD_MAP_HEIGHT as f32);
    let safe_zoom = if map_state.zoom.is_finite() && map_state.zoom > 0.02 {
        map_state.zoom
    } else {
        1.0
    };
    let center = if map_state.center.is_finite() {
        map_state.center
    } else {
        Vec2::ZERO
    };

    let (vp_w, vp_h) = if let Ok((vp_node, _)) = viewport_query.single() {
        let logical = vp_node.size() * vp_node.inverse_scale_factor();
        if logical.x > 1.0 && logical.y > 1.0 {
            (logical.x, logical.y)
        } else {
            (WORLD_MAP_VIEWPORT_WIDTH, WORLD_MAP_VIEWPORT_HEIGHT)
        }
    } else {
        (WORLD_MAP_VIEWPORT_WIDTH, WORLD_MAP_VIEWPORT_HEIGHT)
    };

    let vp_aspect = vp_w / vp_h;
    let aspect_scale_x = (vp_aspect / tex_aspect).clamp(0.25, 4.0);
    let zoom_x = safe_zoom / aspect_scale_x;

    // 1. Player Marker
    let player_map_x = half_w + (p.x / VOXEL_SIZE - center.x) * zoom_x;
    let player_map_y = half_h + (p.z / VOXEL_SIZE - center.y) * safe_zoom;
    let u_pct = ((player_map_x / (WORLD_MAP_WIDTH as f32)) * 100.0).clamp(-20.0, 120.0);
    let v_pct = ((player_map_y / (WORLD_MAP_HEIGHT as f32)) * 100.0).clamp(-20.0, 120.0);

    let marker_visible = layers.show_player_marker
        && player_map_x >= 0.0
        && player_map_x <= WORLD_MAP_WIDTH as f32
        && player_map_y >= 0.0
        && player_map_y <= WORLD_MAP_HEIGHT as f32;

    let yaw = if let Ok(camera_transform) = camera_query.single() {
        let (y, _, _) = camera_transform.rotation.to_euler(EulerRot::YXZ);
        if y.is_finite() { y } else { 0.0 }
    } else {
        0.0
    };

    for (mut node, mut ui_transform, mut vis) in &mut marker_query {
        let next_left = percent(u_pct);
        let next_top = percent(v_pct);
        if node.left != next_left {
            node.left = next_left;
        }
        if node.top != next_top {
            node.top = next_top;
        }
        let next_rot = Rot2::radians(-yaw);
        if ui_transform.rotation != next_rot {
            ui_transform.translation = Val2::ZERO;
            ui_transform.scale = Vec2::ONE;
            ui_transform.rotation = next_rot;
        }
        let next_vis = if marker_visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *vis != next_vis {
            *vis = next_vis;
        }
    }

    // 2. Waypoint Pins (percentage-locked at every zoom)
    for (pin, mut node, mut vis) in &mut wp_pins_query {
        let map_x = half_w + (pin.world_x as f32 - center.x) * zoom_x;
        let map_y = half_h + (pin.world_z as f32 - center.y) * safe_zoom;
        let visible = layers.show_waypoints
            && map_x >= 0.0
            && map_x <= WORLD_MAP_WIDTH as f32
            && map_y >= 0.0
            && map_y <= WORLD_MAP_HEIGHT as f32;
        if visible {
            let nl = percent((map_x / (WORLD_MAP_WIDTH as f32)) * 100.0);
            let nt = percent((map_y / (WORLD_MAP_HEIGHT as f32)) * 100.0);
            if node.left != nl {
                node.left = nl;
            }
            if node.top != nt {
                node.top = nt;
            }
            if *vis != Visibility::Visible {
                *vis = Visibility::Visible;
            }
        } else if *vis != Visibility::Hidden {
            *vis = Visibility::Hidden;
        }
    }

    // 3. Cursor Coordinates & Waypoint Placement Ghost (UI-scale corrected)
    let mut ghost_shown = false;
    if let (Some(window), Ok((vp_node, vp_transform))) = (window, viewport_query.single()) {
        let inv_scale = vp_node.inverse_scale_factor();
        let vp_size = vp_node.size() * inv_scale;
        if vp_size.x > 0.0 && vp_size.y > 0.0 {
            let vp_pos = vp_transform.translation * inv_scale - vp_size / 2.0;
            if let Some(cursor) = window.cursor_position() {
                let ui_cursor = cursor * window.scale_factor() * inv_scale;
                let in_vp_x = ui_cursor.x - vp_pos.x;
                let in_vp_y = ui_cursor.y - vp_pos.y;

                if in_vp_x >= 0.0 && in_vp_x <= vp_size.x && in_vp_y >= 0.0 && in_vp_y <= vp_size.y
                {
                    if waypoints.placing_mode {
                        let icon = asset_server.load(waypoints.selected_kind.icon_path());
                        for (mut g_node, mut g_img, mut g_vis) in &mut ghost_query {
                            let nl = px(in_vp_x);
                            let nt = px(in_vp_y);
                            if g_node.left != nl {
                                g_node.left = nl;
                            }
                            if g_node.top != nt {
                                g_node.top = nt;
                            }
                            if g_img.image != icon {
                                g_img.image = icon.clone();
                            }
                            if *g_vis != Visibility::Visible {
                                *g_vis = Visibility::Visible;
                            }
                        }
                        ghost_shown = true;
                    }

                    let scale_x = vp_size.x / (WORLD_MAP_WIDTH as f32);
                    let scale_y = vp_size.y / (WORLD_MAP_HEIGHT as f32);
                    let tex_x = in_vp_x / scale_x;
                    let tex_y = in_vp_y / scale_y;

                    let raw_cx = center.x + (tex_x - half_w) / zoom_x;
                    let raw_cz = center.y + (tex_y - half_h) / safe_zoom;
                    let cursor_world_x = if raw_cx.is_finite() {
                        raw_cx.clamp(-2_000_000.0, 2_000_000.0).floor() as i32
                    } else {
                        0
                    };
                    let cursor_world_z = if raw_cz.is_finite() {
                        raw_cz.clamp(-2_000_000.0, 2_000_000.0).floor() as i32
                    } else {
                        0
                    };

                    let zoom_q = (safe_zoom * 100.0).round() as u32;
                    if last_map_hud.1 != Some((cursor_world_x, cursor_world_z, zoom_q, locale_key))
                    {
                        last_map_hud.1 = Some((cursor_world_x, cursor_world_z, zoom_q, locale_key));
                        last_map_hud.2 = None;
                        let region_suffix = terrain_generator
                            .as_deref()
                            .map(|g| {
                                let tr = |key: &str, fallback: &str| -> String {
                                    loc.as_ref().map_or_else(
                                        || fallback.to_string(),
                                        |l| l.t(key).to_string(),
                                    )
                                };
                                if g.block_lab_mode {
                                    "\nDisplay World".to_string()
                                } else {
                                    let biome =
                                        g.active_sample_biome(cursor_world_x, cursor_world_z);
                                    if let Some((cont, region)) =
                                        g.active_region_label(cursor_world_x, cursor_world_z)
                                    {
                                        format!(
                                            "\n{cont}  •  {region}\n{}",
                                            tr(biome.translation_key(), biome.name())
                                        )
                                    } else {
                                        format!("\n{}", tr(biome.translation_key(), biome.name()))
                                    }
                                }
                            })
                            .unwrap_or_default();

                        let cursor_str = if let Some(ref l) = loc {
                            format!(
                                "{}{}",
                                l.t_fmt(
                                    "map.cursor_pos",
                                    &[
                                        &cursor_world_x.to_string(),
                                        &cursor_world_z.to_string(),
                                        &format!("{:.2}", safe_zoom),
                                    ],
                                ),
                                region_suffix
                            )
                        } else {
                            format!(
                                "Cursor: X: {} Z: {} | Zoom: {:.2}x{}",
                                cursor_world_x, cursor_world_z, safe_zoom, region_suffix
                            )
                        };
                        for mut text in &mut cursor_text_query {
                            if **text != cursor_str {
                                **text = cursor_str.clone();
                            }
                        }
                    }
                    if !ghost_shown {
                        for (_, _, mut g_vis) in &mut ghost_query {
                            if *g_vis != Visibility::Hidden {
                                *g_vis = Visibility::Hidden;
                            }
                        }
                    }
                    return;
                }
            }
        }
    }

    if !ghost_shown {
        for (_, _, mut g_vis) in &mut ghost_query {
            if *g_vis != Visibility::Hidden {
                *g_vis = Visibility::Hidden;
            }
        }
    }

    let zoom_q = (safe_zoom * 100.0).round() as u32;
    if last_map_hud.2 != Some((zoom_q, locale_key)) {
        last_map_hud.2 = Some((zoom_q, locale_key));
        last_map_hud.1 = None;
        let zoom_str = if let Some(ref l) = loc {
            l.t_fmt("map.zoom", &[&format!("{:.2}", safe_zoom)])
        } else {
            format!("Zoom: {:.2}x", safe_zoom)
        };
        for mut text in &mut cursor_text_query {
            if **text != zoom_str {
                **text = zoom_str.clone();
            }
        }
    }
}

/// Builds a coarse Biome Atlas Overlay grid (`gw x gh`, 8x8 screen px per cell)
/// for the authored Laboratory world map.
pub(super) fn build_procedural_overlay_grid(
    generator: &crate::generation::TerrainGenerator,
    center: Vec2,
    zoom_x: f32,
    zoom_y: f32,
    half_w: f32,
    half_h: f32,
    gw: usize,
    gh: usize,
) -> Vec<[u8; 3]> {
    let total = gw * gh;
    if generator.block_lab_mode {
        return vec![[242u8, 238, 222]; total];
    }
    let mut rgb_out = vec![[34u8, 86, 146]; total];

    for gy in 0..gh {
        let py = (gy * 8 + 4) as f32;
        let wz = (center.y + (py - half_h) / zoom_y)
            .clamp(-2_000_000.0, 2_000_000.0)
            .floor() as i32;
        for gx in 0..gw {
            let px = (gx * 8 + 4) as f32;
            let wx = (center.x + (px - half_w) / zoom_x)
                .clamp(-2_000_000.0, 2_000_000.0)
                .floor() as i32;
            rgb_out[gy * gw + gx] = generator.active_sample_biome(wx, wz).legend_rgb();
        }
    }
    rgb_out
}
