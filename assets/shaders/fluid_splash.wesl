import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::view,
};

struct FluidSplashUniform {
    sun_dir_and_day: vec4<f32>,
    time_and_unused: vec4<f32>,
    sky_tint: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> splash_u: FluidSplashUniform;

fn splash_hash(p: vec2<f32>) -> f32 {
    let p3 = fract(vec3<f32>(p.xyx) * 0.1031);
    let p4 = p3 + dot(p3, p3.yzx + 33.33);
    return fract((p4.x + p4.y) * p4.z);
}

fn splash_noise1(x: f32) -> f32 {
    let i = floor(x);
    let f = fract(x);
    let u = f * f * (3.0 - 2.0 * f);
    let a = splash_hash(vec2<f32>(i, 1.7));
    let b = splash_hash(vec2<f32>(i + 1.0, 1.7));
    return mix(a, b, u);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // Decode UV offset-packed metadata (constant per quad, completely immune to interpolation):
    // uv.x: u in [0,1] + 2.0 if ring + 4.0 if emissive + seed_bucket * 8.0
    // uv.y: v in [0,1] + floor(progress * 100.0) * 2.0
    let seed_bucket = floor(in.uv.x * 0.125);
    let rem_x = in.uv.x - seed_bucket * 8.0;
    let is_emissive = rem_x >= 4.0;
    let ux_no_em = select(rem_x, rem_x - 4.0, is_emissive);
    let is_ring = ux_no_em >= 2.0;
    let u = clamp(select(ux_no_em, ux_no_em - 2.0, is_ring), 0.0, 1.0);

    let seed = seed_bucket * 7.31 + 1.17;
    let prog_bucket = floor(in.uv.y * 0.5);
    let progress = clamp(prog_bucket * 0.01, 0.0, 1.0);
    let v = clamp(in.uv.y - prog_bucket * 2.0, 0.0, 1.0);

    let day_light = splash_u.sun_dir_and_day.w;
    let sun_dir = normalize(splash_u.sun_dir_and_day.xyz);
    let t = splash_u.time_and_unused.x;
    let sky_rgb = splash_u.sky_tint.rgb;
    let base_tint = in.color.rgb;
    let fade_alpha = in.color.a;
    let light_scale = select(day_light, 1.0, is_emissive);

    if (is_ring) {
        // --- Expanding Organic Broken Pixel-Art Surface Ring (matches Kelvin V-wakes) ---
        let p = (vec2<f32>(u, v) - vec2<f32>(0.5)) * 2.0;
        let qp = floor(p * 18.0) / 18.0;
        let r = length(qp);
        if (r > 1.0) {
            discard;
        }
        let ang = atan2(qp.y, qp.x);
        let ang_seg = floor(((ang + 3.14159265) / 6.2831853) * 24.0);
        let ang_n = splash_noise1(ang_seg * 0.78 + seed + t * 0.9);
        let ang_fine = splash_hash(vec2<f32>(ang_seg + seed_bucket * 3.0, floor(r * 10.0) + floor(progress * 6.0)));

        let outer_r = mix(0.28, 0.94, pow(progress, 0.68));
        let ring_w = mix(0.16, 0.068, progress);
        let primary = smoothstep(ring_w, ring_w * 0.22, abs(r - outer_r))
            * smoothstep(0.32, 0.66, ang_n * 0.70 + ang_fine * 0.45);

        let inner_r = outer_r * 0.56;
        let secondary = smoothstep(0.08, 0.018, abs(r - inner_r))
            * (1.0 - smoothstep(0.32, 0.80, progress))
            * smoothstep(0.50, 0.80, ang_n) * 0.48;

        let mask = clamp(max(primary, secondary), 0.0, 1.0);
        if (mask <= 0.08) {
            discard;
        }
        let water_foam = mix(base_tint * 0.85 + sky_rgb * 0.28, vec3<f32>(0.88, 0.94, 0.98), 0.46);
        let foam_col = select(
            water_foam,
            mix(vec3<f32>(1.85, 0.72, 0.14), vec3<f32>(2.35, 1.75, 0.45), mask),
            is_emissive
        );
        let alpha = mask * fade_alpha * mix(0.62, 0.0, smoothstep(0.56, 1.0, progress));
        if (alpha <= 0.03) {
            discard;
        }
        return vec4<f32>(foam_col * light_scale, alpha);
    }

    // --- 3D Flared Organic Misty Pixel-Art Splash Crown ---
    let qu = floor(u * 48.0) / 48.0;
    let qv = floor(v * 20.0) / 20.0;
    let tau = 6.2831853;
    let theta = qu * tau;

    let env = sin(clamp(progress, 0.0, 1.0) * 3.14159265);
    let rise = pow(env, 0.62);

    // Per-splash randomized lobe count (4..7) & asymmetric phases so splashes never look identical
    let lobe_a = 4.0 + floor(splash_hash(vec2<f32>(seed_bucket, 2.3)) * 4.0);
    let lobe_b = lobe_a + 3.0 + floor(splash_hash(vec2<f32>(seed_bucket, 5.7)) * 3.0);
    let phase_a = seed * 0.63;
    let phase_b = seed * 1.19 + 0.8;
    let lobes = 0.50
        + 0.24 * sin(theta * lobe_a + phase_a)
        + 0.15 * cos(theta * lobe_b - phase_b + progress * 1.8)
        + 0.22 * (splash_noise1(qu * 16.0 + seed) - 0.5);
    let crest_h = clamp(rise * lobes * 0.86, 0.03, 0.94);

    // Break curtain edges with multi-scale pixel noise so it dissolves into organic spray instead of a solid cup
    let base_cut = smoothstep(0.46, 0.96, progress) * 0.48;
    let body_noise = splash_hash(vec2<f32>(floor(u * 48.0) + seed_bucket * 5.0, floor(v * 20.0) + floor(progress * 7.0)));
    let macro_gap = splash_noise1(qu * 12.0 + seed * 1.7 + progress * 1.3);
    var in_curtain = qv <= crest_h && qv >= base_cut;
    if (in_curtain) {
        let top_frag = smoothstep(crest_h - 0.24, crest_h, qv);
        let hole_thresh = 0.16 + top_frag * 0.52 + smoothstep(0.35, 0.95, progress) * 0.36;
        if ((body_noise * 0.68 + macro_gap * 0.32) < hole_thresh) {
            in_curtain = false;
        }
    }

    // Detached arcing pixel droplets flying upward from random peaks
    var in_droplet = false;
    if (!in_curtain && progress > 0.08 && progress < 0.94) {
        let drop_u = floor(u * 32.0);
        let dh = splash_hash(vec2<f32>(drop_u + seed_bucket * 11.0, 17.3));
        if (dh > 0.48) {
            let dp = clamp((progress - 0.08) / 0.86, 0.0, 1.0);
            let arc = (1.0 - pow(dp * 2.0 - 1.0, 2.0)) * (0.14 + dh * 0.34);
            let drop_y = floor((crest_h + arc * 0.88 + 0.02) * 20.0) / 20.0;
            let drop_sz = select(0.048, 0.072, dh > 0.80);
            if (abs(qv - drop_y) <= drop_sz && dp < 0.90) {
                in_droplet = true;
            }
        }
    }

    if (!in_curtain && !in_droplet) {
        discard;
    }

    // Natural crest foam & spray tinting harmonized with underlying water + sky reflection
    let edge_dist = crest_h - qv;
    let is_crest = in_droplet || edge_dist < (0.13 + 0.07 * sin(theta * lobe_b + phase_b));
    let foam_mix = select(smoothstep(0.28, 0.0, edge_dist) * 0.48, 0.88, is_crest);

    let view_dir = normalize(in.world_position.xyz - view.world_position);
    let n = normalize(in.world_normal);
    let fres = pow(1.0 - abs(dot(n, -view_dir)), 2.5);
    let r_dot_s = max(dot(reflect(view_dir, n), sun_dir), 0.0);
    let sun_glint = pow(r_dot_s, 28.0) * 0.38 * day_light;

    let sky_blended_body = mix(base_tint * (0.82 + 0.24 * (1.0 - qv)), sky_rgb * 0.72, clamp(0.26 + fres * 0.22, 0.0, 0.50))
        + vec3<f32>(sun_glint);
    let natural_foam = mix(base_tint * 0.85 + sky_rgb * 0.35, vec3<f32>(0.88, 0.94, 0.97), 0.56);
    var col = mix(sky_blended_body, natural_foam, foam_mix) * light_scale;
    if (is_emissive) {
        col = mix(base_tint * 1.25, vec3<f32>(2.45, 1.75, 0.45), foam_mix);
    }

    // Translucent misty water body (0.24..0.46) with broken frothy crest (0.64..0.84)
    let vertical_fade = smoothstep(0.0, 0.14, qv) * 0.35 + 0.65;
    let water_body_a = mix(0.24, 0.46, clamp(0.35 + fres * 0.65, 0.0, 1.0));
    let water_crest_a = mix(0.64, 0.84, body_noise);
    let raw_alpha = select(
        mix(water_body_a, water_crest_a, foam_mix),
        mix(0.80, 0.95, foam_mix),
        is_emissive
    );
    let alpha = clamp(raw_alpha * vertical_fade * fade_alpha, 0.0, 0.95);
    if (alpha <= 0.04) {
        discard;
    }

    return vec4<f32>(col, alpha);
}
