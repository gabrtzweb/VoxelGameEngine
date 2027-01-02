use bevy::prelude::*;

use super::*;

pub fn sync_voxel_shader_settings(
    time: Res<Time>,
    local_config: Option<Res<crate::core::LocalConfig>>,
    (wind_state, weather, sky_palette): (
        Option<Res<crate::environment::WindState>>,
        Option<Res<crate::environment::WeatherManager>>,
        Option<Res<crate::environment::sky::SkyPaletteState>>,
    ),
    (streaming, env_status, world): (
        Option<Res<crate::world::streaming::ChunkStreamingSettings>>,
        Option<Res<crate::player::PlayerEnvironmentStatus>>,
        Option<Res<crate::world::VoxelWorld>>,
    ),
    player_query: Query<(&Transform, Option<&crate::player::PlayerMotion>), With<crate::player::Player>>,
    chunk_material: Option<Res<ChunkMaterial>>,
    mut opaque_materials: ResMut<Assets<OpaqueChunkMaterial>>,
    mut transparent_materials: ResMut<Assets<TransparentChunkMaterial>>,
    mut last_sent: Local<Option<(Vec4, f32, f32)>>,
    mut smoothed_wetness: Local<f32>,
    mut wake_state: Local<([Vec4; 16], usize, Vec3, f32, bool)>,
    mut footprint_state: Local<([Vec4; 12], usize, Vec3, bool, bool)>,
) {
    let Some(chunk_material) = chunk_material else {
        return;
    };

    let target_params = if let Some(ref cfg) = local_config {
        Vec4::new(
            cfg.coated_textures.strength(),
            if cfg.waving_foliage { 1.0 } else { 0.0 },
            if cfg.pixelated_shadows { 1.0 } else { 0.0 },
            0.0,
        )
    } else {
        Vec4::new(0.28, 1.0, 1.0, 0.0)
    };

    let rain_puddles_enabled = local_config.as_ref().is_none_or(|c| c.rain_puddles);
    let (active_rain, target_wetness) = if rain_puddles_enabled {
        weather.as_ref().map_or((0.0, 0.0), |w| {
            let rain = (w.rain_intensity + w.thunder_intensity * 0.45).clamp(0.0, 1.0);
            let is_non_rain_precip = w.snow_intensity > 0.25 || w.dust_intensity > 0.25;
            let post_rain = if is_non_rain_precip {
                0.0
            } else {
                (w.after_weather_timer / 45.0).clamp(0.0, 1.0) * 0.85
            };
            (rain, rain.max(post_rain))
        })
    } else {
        (0.0, 0.0)
    };

    let dt = time.delta_secs().min(0.1);
    let wet_rate = if target_wetness > *smoothed_wetness {
        0.22
    } else {
        0.08
    };
    *smoothed_wetness += (target_wetness - *smoothed_wetness) * (dt * wet_rate).min(1.0);
    if !rain_puddles_enabled {
        *smoothed_wetness = 0.0;
    }

    let weather_wind_boost = weather.as_ref().map_or(1.0, |w| {
        1.0 + w.rain_intensity * 0.42
            + w.thunder_intensity * 0.55
            + w.snow_intensity * 0.28
            + w.dust_intensity * 0.65
    });
    let (wind_intensity, wind_angle) = if let Some(ref wind) = wind_state {
        (
            ((wind.current_speed / 4.0) * weather_wind_boost).clamp(0.4, 3.2),
            wind.current_heading,
        )
    } else {
        (1.0 * weather_wind_boost, 0.44)
    };

    let player_sample = player_query.iter().next();
    let player_push_pos = player_sample.map_or(Vec4::ZERO, |(tf, _)| {
        Vec4::new(tf.translation.x, tf.translation.y, tf.translation.z, 1.0)
    });

    // Interactive Fluid Wakes ring buffer (16 slots: xz = wake node, y = surface_y, w = spawn_time).
    // Strictly only stamps when the player is actively moving horizontally through any liquid.
    let elapsed = time.elapsed_secs();
    let mut wakes_dirty = false;
    if let Some((tf, _)) = player_sample {
        let in_fluid = env_status
            .as_ref()
            .is_some_and(|s| s.submersion > 0.04);
        if in_fluid {
            let (ref mut slots, ref mut next_idx, ref mut last_pos, ref mut last_time, ref mut init) =
                *wake_state;
            let horiz_dx = tf.translation.x - last_pos.x;
            let horiz_dz = tf.translation.z - last_pos.z;
            let horiz_dist_sq = horiz_dx * horiz_dx + horiz_dz * horiz_dz;
            if !*init {
                *last_pos = tf.translation;
                *last_time = elapsed;
                *init = true;
            } else if horiz_dist_sq > 0.0784 && (elapsed - *last_time) > 0.045 {
                let surface_y = world
                    .as_ref()
                    .and_then(|w| {
                        let base_x = tf.translation.x.floor() as i32;
                        let base_z = tf.translation.z.floor() as i32;
                        let base_y = tf.translation.y.floor() as i32;
                        (0..=3).find_map(|dy| {
                            let p = IVec3::new(base_x, base_y + dy, base_z);
                            let v = w.get_voxel(p)?;
                            let above = w.get_voxel(p + IVec3::Y);
                            (v.is_fluid() && !above.is_some_and(crate::world::Voxel::is_fluid))
                                .then(|| {
                                    let offset = if v.is_water() {
                                        crate::world::water_surface_height_offset(w, p)
                                    } else {
                                        0.125
                                    };
                                    (p.y as f32 + 1.0) - offset
                                })
                        })
                    })
                    .unwrap_or(tf.translation.y + 0.6);
                slots[*next_idx] = Vec4::new(tf.translation.x, surface_y, tf.translation.z, elapsed);
                *next_idx = (*next_idx + 1) % slots.len();
                *last_pos = tf.translation;
                *last_time = elapsed;
                wakes_dirty = true;
            }
        } else {
            wake_state.4 = false;
        }
    }

    // Footprints ring buffer (12 slots: xz = foot pos, y = block top y, w = spawn_time)
    let mut footprints_dirty = false;
    if let (Some((tf, Some(motion))), Some(w)) = (player_sample, world.as_ref())
        && motion.grounded
        && !motion.flying
    {
        let (ref mut slots, ref mut next_idx, ref mut last_pos, ref mut is_left, ref mut init) =
            *footprint_state;
        let horiz_delta = Vec2::new(tf.translation.x - last_pos.x, tf.translation.z - last_pos.z);
        if horiz_delta.length_squared() > 0.52 || !*init {
            let foot_vox = IVec3::new(
                tf.translation.x.floor() as i32,
                (tf.translation.y - 0.15).floor() as i32,
                tf.translation.z.floor() as i32,
            );
            let is_soft = w.get_voxel(foot_vox).is_some_and(|v| {
                matches!(
                    v,
                    crate::world::Voxel::Snow
                        | crate::world::Voxel::SandCommon
                        | crate::world::Voxel::SandDune
                        | crate::world::Voxel::SandRed
                        | crate::world::Voxel::SandWhite
                        | crate::world::Voxel::Mud
                        | crate::world::Voxel::LoamDirt
                        | crate::world::Voxel::PathSandy
                        | crate::world::Voxel::PathSnowy
                )
            });
            if is_soft && *init {
                let forward = horiz_delta.normalize_or(Vec2::X);
                let right = Vec2::new(-forward.y, forward.x);
                let lat = if *is_left { -0.14 } else { 0.14 };
                *is_left = !*is_left;
                let fx = tf.translation.x + right.x * lat;
                let fz = tf.translation.z + right.y * lat;
                let fy = (foot_vox.y + 1) as f32;
                slots[*next_idx] = Vec4::new(fx, fy, fz, elapsed);
                *next_idx = (*next_idx + 1) % slots.len();
                footprints_dirty = true;
            }
            *last_pos = tf.translation;
            *init = true;
        }
    }

    let sp = sky_palette.as_deref().copied().unwrap_or_default();
    let clear_sun_factor = sp.sun_factor * (1.0 - sp.rain_factor * 0.78);
    let sss_enabled = local_config.as_ref().is_none_or(|c| c.foliage_sss);
    let cloud_shadows_enabled = local_config.as_ref().is_none_or(|c| c.cloud_shadows);
    let need_transmission = local_config
        .as_ref()
        .is_none_or(|c| c.transmission_enabled || c.water_reflections_ssr);
    let water_ssr_enabled = local_config
        .as_ref()
        .is_none_or(|c| c.water_reflections_ssr);

    let opaque_sun_dir_and_factor = Vec4::new(
        sp.sun_dir.x,
        sp.sun_dir.y,
        sp.sun_dir.z,
        if sss_enabled { clear_sun_factor } else { 0.0 },
    );
    let water_sun_dir_and_factor =
        Vec4::new(sp.sun_dir.x, sp.sun_dir.y, sp.sun_dir.z, clear_sun_factor);
    let cloud_shadow_strength = if cloud_shadows_enabled {
        0.22 * clear_sun_factor * (sp.sun_dir.y.max(0.0) / 0.25).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let sun_color_and_cloud = Vec4::new(
        sp.sun_color.red,
        sp.sun_color.green,
        sp.sun_color.blue,
        cloud_shadow_strength,
    );

    let needs_static_update = match *last_sent {
        None => true,
        Some((p, wi, wa)) => {
            (p - target_params).abs().max_element() > 0.005
                || (wi - wind_intensity).abs() > 0.005
                || (wa - wind_angle).abs() > 0.005
        }
    };

    let border_fog_enabled = local_config.as_ref().is_none_or(|cfg| cfg.fog_enabled);
    let in_fluid = env_status
        .as_ref()
        .is_some_and(|s| s.camera_fluid.is_some());
    let underground_factor = env_status.as_ref().map_or(0.0, |s| s.underground_factor);
    let border_fog_weight = if border_fog_enabled && !in_fluid {
        (1.0 - underground_factor * 2.0).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let sky_horizon = crate::environment::atmosphere::lerp_linear_rgba(
        sp.middle_color,
        sp.sunset_color,
        (sp.sunset_strength * 0.42 * (1.0 - sp.rain_factor * 0.7)).clamp(0.0, 1.0),
    );
    let border_fog_color = Vec4::new(
        sky_horizon.red,
        sky_horizon.green,
        sky_horizon.blue,
        border_fog_weight,
    );
    let total_chunks = streaming.as_ref().map_or(24, |s| {
        (s.render_distance + s.lod_render_distance.max(0)).max(1)
    });
    let render_radius =
        total_chunks as f32 * crate::world::CHUNK_SIZE as f32 * crate::world::VOXEL_SIZE;
    let border_start = render_radius * 0.72;
    let border_end = render_radius * 0.98;
    let hybrid_pbr_strength = local_config
        .as_ref()
        .map_or(1.0, |cfg| cfg.hybrid_pbr.strength());
    let border_fog_range = Vec4::new(
        border_start,
        border_end,
        border_start * border_start,
        hybrid_pbr_strength,
    );

    let env_dirty = needs_static_update
        || opaque_materials
            .get(&chunk_material.opaque)
            .is_some_and(|m| {
                let e = &m.extension;
                (e.params.w - *smoothed_wetness).abs() > 0.004
                    || (e.anim_params.w - active_rain).abs() > 0.004
                    || (e.sun_dir_and_factor - opaque_sun_dir_and_factor)
                        .abs()
                        .max_element()
                        > 0.004
                    || (e.sun_color_and_cloud - sun_color_and_cloud)
                        .abs()
                        .max_element()
                        > 0.004
                    || (e.border_fog_color - border_fog_color).abs().max_element() > 0.004
                    || (e.border_fog_range.truncate() - border_fog_range.truncate())
                        .abs()
                        .max_element()
                        > 0.5
                    || (e.border_fog_range.w - border_fog_range.w).abs() > 0.01
            });

    let push_dirty = opaque_materials
        .get(&chunk_material.opaque)
        .is_some_and(|m| {
            (m.extension.player_push_pos - player_push_pos)
                .abs()
                .max_element()
                > 0.12
        });

    if (env_dirty || push_dirty || footprints_dirty)
        && let Some(mut mat) = opaque_materials.get_mut(&chunk_material.opaque)
    {
        if needs_static_update {
            mat.extension.params = target_params;
            mat.extension.anim_params = Vec4::new(0.0, wind_intensity, wind_angle, active_rain);
            *last_sent = Some((target_params, wind_intensity, wind_angle));
        }
        mat.extension.params.w = *smoothed_wetness;
        mat.extension.anim_params.w = active_rain;
        mat.extension.sun_dir_and_factor = opaque_sun_dir_and_factor;
        mat.extension.sun_color_and_cloud = sun_color_and_cloud;
        mat.extension.player_push_pos = player_push_pos;
        mat.extension.border_fog_color = border_fog_color;
        mat.extension.border_fog_range = border_fog_range;
        if footprints_dirty {
            mat.extension.footprints = footprint_state.0;
        }
    }

    // Update distant LOD opaque material ONLY on environmental/settings changes (never on player_push_pos)
    if env_dirty && let Some(mut lod_mat) = opaque_materials.get_mut(&chunk_material.lod_opaque) {
        if needs_static_update {
            lod_mat.extension.params = target_params;
            lod_mat.extension.anim_params = Vec4::new(0.0, wind_intensity, wind_angle, active_rain);
        }
        lod_mat.extension.params.w = *smoothed_wetness;
        lod_mat.extension.anim_params.w = active_rain;
        lod_mat.extension.sun_dir_and_factor = opaque_sun_dir_and_factor;
        lod_mat.extension.sun_color_and_cloud = sun_color_and_cloud;
        lod_mat.extension.border_fog_color = border_fog_color;
        lod_mat.extension.border_fog_range = border_fog_range;
    }

    let sky_up_v = Vec4::new(
        sp.up_color.red,
        sp.up_color.green,
        sp.up_color.blue,
        sp.rain_factor,
    );
    let sky_mid_v = Vec4::new(
        sp.middle_color.red,
        sp.middle_color.green,
        sp.middle_color.blue,
        if water_ssr_enabled { 1.0 } else { 0.0 },
    );
    let sky_sun_v = Vec4::new(
        sp.sunset_color.red,
        sp.sunset_color.green,
        sp.sunset_color.blue,
        sp.sunset_strength,
    );
    let transparent_border_fog_range = Vec4::new(
        border_start,
        border_end,
        border_start * border_start,
        0.0,
    );
    let target_trans_flag = if need_transmission { 0.01 } else { 0.0 };
    let target_glass_flag = if need_transmission { 0.5 } else { 0.0 };

    let transparent_dirty = wakes_dirty
        || transparent_materials
            .get(&chunk_material.transparent)
            .is_some_and(|m| {
                let e = &m.extension;
                (m.base.specular_transmission - target_trans_flag).abs() > 0.001
                    || (e.sky_up_color - sky_up_v).abs().max_element() > 0.004
                    || (e.sky_middle_color - sky_mid_v).abs().max_element() > 0.004
                    || (e.sky_sunset_color - sky_sun_v).abs().max_element() > 0.004
                    || (e.sun_dir_and_factor - water_sun_dir_and_factor)
                        .abs()
                        .max_element()
                        > 0.004
                    || (e.border_fog_color - border_fog_color).abs().max_element() > 0.004
                    || (e.border_fog_range.xyz() - transparent_border_fog_range.xyz())
                        .abs()
                        .max_element()
                        > 0.5
            });

    if transparent_dirty {
        if let Some(mut tmat) = transparent_materials.get_mut(&chunk_material.transparent) {
            tmat.base.specular_transmission = target_trans_flag;
            tmat.extension.sky_up_color = sky_up_v;
            tmat.extension.sky_middle_color = sky_mid_v;
            tmat.extension.sky_sunset_color = sky_sun_v;
            tmat.extension.sun_dir_and_factor = water_sun_dir_and_factor;
            tmat.extension.border_fog_color = border_fog_color;
            tmat.extension.border_fog_range = transparent_border_fog_range;
            if wakes_dirty {
                tmat.extension.water_wakes = wake_state.0;
            }
        }
        if let Some(mut gmat) = transparent_materials.get_mut(&chunk_material.glass) {
            gmat.base.specular_transmission = target_glass_flag;
            gmat.base.alpha_mode = AlphaMode::Blend;
            gmat.extension.sky_up_color = sky_up_v;
            gmat.extension.sky_middle_color = sky_mid_v;
            gmat.extension.sky_sunset_color = sky_sun_v;
            gmat.extension.sun_dir_and_factor = water_sun_dir_and_factor;
            gmat.extension.border_fog_color = border_fog_color;
            gmat.extension.border_fog_range = transparent_border_fog_range;
        }
    }
}
