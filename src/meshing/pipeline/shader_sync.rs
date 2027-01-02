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
    (streaming, env_status): (
        Option<Res<crate::world::streaming::ChunkStreamingSettings>>,
        Option<Res<crate::player::PlayerEnvironmentStatus>>,
    ),
    player_query: Query<&Transform, With<crate::player::Player>>,
    chunk_material: Option<Res<ChunkMaterial>>,
    mut opaque_materials: ResMut<Assets<OpaqueChunkMaterial>>,
    mut transparent_materials: ResMut<Assets<TransparentChunkMaterial>>,
    mut last_sent: Local<Option<(Vec4, f32, f32)>>,
    mut smoothed_wetness: Local<f32>,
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

    let player_push_pos = player_query.iter().next().map_or(Vec4::ZERO, |tf| {
        Vec4::new(tf.translation.x, tf.translation.y, tf.translation.z, 1.0)
    });

    let sp = sky_palette.as_deref().copied().unwrap_or_default();
    let clear_sun_factor = sp.sun_factor * (1.0 - sp.rain_factor * 0.78);
    let sss_enabled = local_config.as_ref().is_none_or(|c| c.foliage_sss);
    let cloud_shadows_enabled = local_config.as_ref().is_none_or(|c| c.cloud_shadows);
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

    if (env_dirty || push_dirty)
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
    let painterly_water_flag = if local_config.as_ref().is_some_and(|c| c.painterly_enabled) {
        1.0
    } else {
        0.0
    };
    let transparent_border_fog_range = Vec4::new(
        border_start,
        border_end,
        border_start * border_start,
        painterly_water_flag,
    );
    let transparent_dirty = transparent_materials
        .get(&chunk_material.transparent)
        .is_some_and(|m| {
            let e = &m.extension;
            (e.sky_up_color - sky_up_v).abs().max_element() > 0.004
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
                || (e.border_fog_range.w - painterly_water_flag).abs() > 0.1
        });

    if transparent_dirty
        && let Some(mut tmat) = transparent_materials.get_mut(&chunk_material.transparent)
    {
        tmat.extension.sky_up_color = sky_up_v;
        tmat.extension.sky_middle_color = sky_mid_v;
        tmat.extension.sky_sunset_color = sky_sun_v;
        tmat.extension.sun_dir_and_factor = water_sun_dir_and_factor;
        tmat.extension.border_fog_color = border_fog_color;
        tmat.extension.border_fog_range = transparent_border_fog_range;
    }
}
