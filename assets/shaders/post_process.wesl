import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct PostProcessSettings {
    light_ndc_position: vec2<f32>,
    light_screen_uv: vec2<f32>,
    ray_tint: vec3<f32>,
    aspect_ratio: f32,
    exposure: f32,
    decay: f32,
    density: f32,
    weight: f32,
    light_visible: f32,
    threshold: f32,
    max_radius: f32,
    wet_lens_strength: f32,
    underwater_params: vec4<f32>,
    screen_fx_params: vec4<f32>,
    screen_fx_tint: vec4<f32>,
    waterline_params: vec4<f32>,
};

fn hash21_fx(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q = q + dot(q, q + 45.32);
    return fract(q.x * q.y);
}

// Crisp pixel-quantized rain / wet-lens droplet & streak refraction layer.
// Returns xy = UV refraction offset, z = specular droplet glint intensity.
fn wet_lens_layer(uv: vec2<f32>, grid: vec2<f32>, t: f32, seed: f32) -> vec3<f32> {
    let cell_uv = uv * grid;
    let id = floor(cell_uv);
    let local = fract(cell_uv) - vec2<f32>(0.5);

    let h = hash21_fx(id + seed);
    let h2 = hash21_fx(id * 1.7 + seed + 19.3);
    // Keep roughly half the cells dry so the pattern stays organic and sparse
    if (h < 0.36) {
        return vec3<f32>(0.0);
    }

    // Irregular stick-pause-slide vertical cycle per cell
    let speed = 0.24 + h2 * 0.38;
    let phase = fract(t * speed + h * 7.13);
    let slide = phase * phase * 0.68 + sin(phase * 6.28318) * 0.04;
    let drop_y = -0.34 + slide;
    let drop_x = (h2 - 0.5) * 0.56 + sin(phase * 9.0 + h * 15.0) * 0.05;

    // Quantize local cell offset for authentic pixel-art drop silhouette
    let qlocal = floor(local * 10.0) / 10.0;
    let d_vec = qlocal - vec2<f32>(drop_x, drop_y);
    let dist = length(d_vec * vec2<f32>(1.35, 1.0));
    let radius = 0.13 + h * 0.05;
    let fade = smoothstep(0.0, 0.12, phase) * smoothstep(1.0, 0.72, phase);

    let drop_mask = smoothstep(radius, radius * 0.35, dist) * fade;

    // Thin vertical wet streak trailing above the sliding droplet
    let above_y = qlocal.y - drop_y;
    let trail_w = smoothstep(radius * 0.42, 0.0, abs(qlocal.x - drop_x));
    let trail_l = smoothstep(-0.48, -0.02, above_y) * step(above_y, 0.0);
    let trail_mask = trail_w * trail_l * fade * 0.42;

    let offset = d_vec * (drop_mask * 0.028 + trail_mask * 0.010);
    let glint = smoothstep(0.55, 0.95, drop_mask) * step(d_vec.y, 0.0) * 0.22;
    return vec3<f32>(offset.x, offset.y, glint + trail_mask * 0.07);
}

// Interleaved Gradient Noise (IGN) by Jorge Jimenez
// Produces high-frequency triangular dither per pixel to turn radial banding into cinematic grain
fn interleaved_gradient_noise(pixel_pos: vec2<f32>) -> f32 {
    let magic = vec3<f32>(0.06711056, 0.00583715, 52.9829189);
    return fract(magic.z * fract(dot(pixel_pos, magic.xy)));
}

// ==============================================================================
// 1. Pass 1: Downscaled Volumetric Light Scattering (God Rays & Lens Flare)
// ==============================================================================

@group(0) @binding(0) var scatter_input_texture: texture_2d<f32>;
@group(0) @binding(1) var scatter_input_sampler: sampler;
@group(0) @binding(2) var<uniform> scatter_settings: PostProcessSettings;

@fragment
fn fragment_scatter(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let light_uv = scatter_settings.light_screen_uv;
    let is_underwater = scatter_settings.underwater_params.x > 0.5;

    // Safety guard: skip work if celestial light is not active or exposure faded to zero
    if (scatter_settings.light_visible <= 0.0 || scatter_settings.exposure <= 0.0001) {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    // Vector from current pixel towards the celestial light source (Sun or Moon)
    var delta_uv = light_uv - in.uv;

    // High quality ray marching: 24 samples with Interleaved Gradient Noise jitter
    let NUM_SAMPLES: i32 = 24;
    delta_uv = delta_uv * (scatter_settings.density / f32(NUM_SAMPLES));

    // Interleaved Gradient Noise jitter: staggers the starting ray offset per pixel
    let jitter = interleaved_gradient_noise(in.position.xy);
    var sample_uv = in.uv + delta_uv * jitter;

    var illumination_decay: f32 = 1.0;
    var accumulated_rays: vec3<f32> = vec3<f32>(0.0);

    for (var i: i32 = 0; i < NUM_SAMPLES; i = i + 1) {
        sample_uv = sample_uv + delta_uv;

        // Clip to valid texture coordinate space
        if (sample_uv.x < 0.0 || sample_uv.x > 1.0 || sample_uv.y < 0.0 || sample_uv.y > 1.0) {
            break;
        }

        // Distance from current sample to celestial body center (aspect-ratio corrected)
        let sample_aspect_delta = vec2<f32>((sample_uv.x - light_uv.x) * scatter_settings.aspect_ratio, sample_uv.y - light_uv.y);
        let sample_dist = length(sample_aspect_delta);

        // Spatial Emitter Mask:
        // Above water: strictly restrict to the sun disc & tight lower rim so water glints never shoot a laser beam.
        // Underwater: allow full radial scattering from the sunlit water surface / Snell's window around the sun.
        let radial_mask = smoothstep(scatter_settings.max_radius, scatter_settings.max_radius * 0.50, sample_dist);
        let vertical_mask = select(
            1.0 - smoothstep(0.015, 0.055, max(0.0, sample_uv.y - light_uv.y)),
            1.0,
            is_underwater
        );
        let emitter_mask = radial_mask * vertical_mask;

        if (emitter_mask > 0.001) {
            // Subtle spectral dispersion across RGB taps using explicit lod=0.0 (safe inside divergent control flow)
            let sample_r = textureSampleLevel(scatter_input_texture, scatter_input_sampler, sample_uv + delta_uv * 0.0018, 0.0);
            let sample_g = textureSampleLevel(scatter_input_texture, scatter_input_sampler, sample_uv, 0.0);
            let sample_b = textureSampleLevel(scatter_input_texture, scatter_input_sampler, sample_uv - delta_uv * 0.0018, 0.0);
            let sample_rgb = vec3<f32>(sample_r.r, sample_g.g, sample_b.b);

            // Smooth quadratic knee thresholding: eliminates harsh cutoff flickering across threshold boundaries
            let luma = dot(sample_rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
            let knee: f32 = 0.35;
            let diff = luma - scatter_settings.threshold;
            var excess: f32 = 0.0;
            if (diff > knee) {
                excess = diff;
            } else if (diff > -knee) {
                let soft = diff + knee;
                excess = (soft * soft) / (4.0 * knee);
            }
            excess = min(excess, 2.2) * emitter_mask;

            let light_sample = sample_rgb * excess;
            accumulated_rays = accumulated_rays + light_sample * illumination_decay * scatter_settings.weight;
        }

        // Exponential decay per step
        illumination_decay = illumination_decay * scatter_settings.decay;
    }

    // Aspect-Ratio-Corrected distance for perfectly circular lens flare & corona halo
    let aspect_delta = vec2<f32>((in.uv.x - light_uv.x) * scatter_settings.aspect_ratio, in.uv.y - light_uv.y);
    let dist_to_light = length(aspect_delta);

    // Forward Mie scattering phase function approximation (Henyey-Greenstein)
    let cos_theta = clamp(1.0 - dist_to_light * 0.85, -1.0, 1.0);
    let g: f32 = 0.72;
    let mie_phase = (1.0 - g * g) / pow(max(0.01, 1.0 + g * g - 2.0 * g * cos_theta), 1.5);
    let phase_factor = clamp(mie_phase * 0.44, 0.65, 2.45);

    // Subtle Lens Flare & Celestial Corona Halo (5-tap cross average avoids 1-pixel edge flicker)
    let clamped_uv = clamp(light_uv, vec2<f32>(0.001), vec2<f32>(0.999));
    let tap_dx = vec2<f32>(0.012 / max(scatter_settings.aspect_ratio, 0.1), 0.0);
    let tap_dy = vec2<f32>(0.0, 0.012);
    let uv_min = vec2<f32>(0.001);
    let uv_max = vec2<f32>(0.999);
    let center_c = textureSampleLevel(scatter_input_texture, scatter_input_sampler, clamped_uv, 0.0).rgb;
    let center_l = textureSampleLevel(scatter_input_texture, scatter_input_sampler, clamp(clamped_uv - tap_dx, uv_min, uv_max), 0.0).rgb;
    let center_r = textureSampleLevel(scatter_input_texture, scatter_input_sampler, clamp(clamped_uv + tap_dx, uv_min, uv_max), 0.0).rgb;
    let center_u = textureSampleLevel(scatter_input_texture, scatter_input_sampler, clamp(clamped_uv - tap_dy, uv_min, uv_max), 0.0).rgb;
    let center_d = textureSampleLevel(scatter_input_texture, scatter_input_sampler, clamp(clamped_uv + tap_dy, uv_min, uv_max), 0.0).rgb;
    let center_avg = (center_c + center_l + center_r + center_u + center_d) * 0.2;
    let center_luma = dot(center_avg, vec3<f32>(0.2126, 0.7152, 0.0722));
    let flare_visibility = smoothstep(scatter_settings.threshold * 0.68, scatter_settings.threshold, center_luma);
    let flare_halo = exp(-dist_to_light * 3.4) * 0.24 * flare_visibility;

    // Atmospheric distance attenuation: smoothly dissolves rays across valleys & tree silhouettes
    let dist_attenuation = smoothstep(1.85, 0.0, dist_to_light);
    let soft_rays = accumulated_rays * dist_attenuation * phase_factor;

    // Dynamic tinting (warm golden for Sun, cool silver/blue for Moon; applied once to avoid over-saturation)
    let final_rays = (soft_rays + vec3<f32>(flare_halo)) * (scatter_settings.exposure * scatter_settings.ray_tint);

    return vec4<f32>(final_rays, 1.0);
}

// ==============================================================================
// 2. Pass 2: High-Resolution Native Additive Composite
// ==============================================================================

@group(0) @binding(0) var comp_main_texture: texture_2d<f32>;
@group(0) @binding(1) var comp_main_sampler: sampler;
@group(0) @binding(2) var comp_rays_texture: texture_2d<f32>;
@group(0) @binding(3) var comp_rays_sampler: sampler; // Bilinear filtering sampler for smooth upsample
@group(0) @binding(4) var<uniform> comp_settings: PostProcessSettings;

@fragment
fn fragment_composite(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let uw_factor = comp_settings.underwater_params.x;
    let t = comp_settings.underwater_params.y;
    let wet_lens = comp_settings.wet_lens_strength;
    let damage_flash = comp_settings.screen_fx_params.x;
    let ripple_strength = comp_settings.screen_fx_params.y;
    let frost_strength = comp_settings.screen_fx_params.z;
    let heat_strength = comp_settings.screen_fx_params.w;
    let fluid_coat_strength = comp_settings.screen_fx_tint.a;
    let wl_active = comp_settings.waterline_params.x > 0.01;
    let has_rays = comp_settings.light_visible > 0.0 && comp_settings.exposure > 0.0001;
    let has_screen_fx = wet_lens > 0.001
        || damage_flash > 0.001
        || ripple_strength > 0.001
        || frost_strength > 0.001
        || heat_strength > 0.001
        || fluid_coat_strength > 0.001;

    // Balanced gentle underwater refraction shimmer, concentric dive ripple, wet lens droplets, and subtle heat wave
    var sample_uv = in.uv;
    var wet_glint: f32 = 0.0;
    let wave_line = comp_settings.waterline_params.y
        + sin(floor(in.uv.x * 64.0) * 0.35 + t * 2.8) * 0.006;
    let below_waterline = wl_active && in.uv.y > wave_line;
    if (uw_factor > 0.001 || below_waterline) {
        let wobble_scale = select(uw_factor, 0.85, below_waterline);
        let wobble_x = sin(in.uv.y * 15.0 + t * 1.35) * 0.00088 + cos(in.uv.y * 8.0 - t * 0.95) * 0.00042;
        let wobble_y = cos(in.uv.x * 12.0 + t * 1.20) * 0.00072;
        sample_uv = sample_uv + vec2<f32>(wobble_x, wobble_y) * wobble_scale;
    }
    if (wet_lens > 0.001) {
        let wl_a = wet_lens_layer(in.uv, vec2<f32>(9.0 * comp_settings.aspect_ratio * 0.56, 6.0), t, 1.7);
        let wl_b = wet_lens_layer(in.uv + vec2<f32>(0.31, 0.17), vec2<f32>(15.0 * comp_settings.aspect_ratio * 0.56, 10.0), t * 0.85, 11.4);
        let wl = wl_a + wl_b * 0.72;
        sample_uv = sample_uv + wl.xy * wet_lens;
        wet_glint = clamp(wl.z * wet_lens, 0.0, 0.35);
    }
    if (ripple_strength > 0.001) {
        let centered = in.uv - vec2<f32>(0.5);
        let aspect_vec = vec2<f32>(centered.x * comp_settings.aspect_ratio, centered.y);
        let dist = length(aspect_vec);
        let ring_wave = sin(dist * 32.0 - t * 14.0) * exp(-dist * 2.2);
        // Quantize ripple offset lightly for crisp pixel-art cohesion
        let dir = select(vec2<f32>(0.0), centered / max(dist, 0.001), dist > 0.001);
        let quant = floor(ring_wave * 6.0) / 6.0;
        sample_uv = sample_uv + dir * quant * 0.011 * ripple_strength;
    }
    if (heat_strength > 0.001) {
        let lower_mask = smoothstep(0.25, 1.0, in.uv.y);
        let shimmer = sin(in.uv.y * 36.0 - t * 6.2 + in.uv.x * 9.0) * 0.0016;
        sample_uv.x = sample_uv.x + shimmer * heat_strength * lower_mask;
    }
    sample_uv = clamp(sample_uv, vec2<f32>(0.001), vec2<f32>(0.999));

    let main_color = textureSample(comp_main_texture, comp_main_sampler, sample_uv);

    if (uw_factor <= 0.001 && !wl_active && !has_rays && !has_screen_fx) {
        return main_color;
    }

    var final_rgb = main_color.rgb;
    if (has_rays) {
        // 4-tap tent bilinear upsample filter:
        // Completely dissolves any dither grain into soft, continuous volumetric shafts
        let tex_size = vec2<f32>(textureDimensions(comp_rays_texture));
        let inv_size = 1.0 / tex_size;
        let offset = inv_size * 0.5;

        let r0 = textureSampleLevel(comp_rays_texture, comp_rays_sampler, sample_uv + vec2<f32>(-offset.x, -offset.y), 0.0);
        let r1 = textureSampleLevel(comp_rays_texture, comp_rays_sampler, sample_uv + vec2<f32>(offset.x, -offset.y), 0.0);
        let r2 = textureSampleLevel(comp_rays_texture, comp_rays_sampler, sample_uv + vec2<f32>(-offset.x, offset.y), 0.0);
        let r3 = textureSampleLevel(comp_rays_texture, comp_rays_sampler, sample_uv + vec2<f32>(offset.x, offset.y), 0.0);
        let rays_color = (r0 + r1 + r2 + r3) * 0.25;
        final_rgb = final_rgb + rays_color.rgb;
    }

    let vig_dist = length((in.uv - vec2<f32>(0.5)) * vec2<f32>(1.15, 1.0));
    if (uw_factor > 0.001) {
        let depth_atten = comp_settings.underwater_params.w;

        // Subtle deep-water peripheral vignette (deepens slightly in abyssal trenches)
        let vig_strength = mix(0.28, 0.16, depth_atten);
        let vignette = 1.0 - smoothstep(0.42, 0.92, vig_dist) * vig_strength * uw_factor;
        final_rgb *= vignette;
    }

    if (has_screen_fx) {
        // Coherent pixel-art dither cell (3x3 screen pixels) so camera overlays match the voxel aesthetic
        let px_cell = floor(in.position.xy / 3.0);
        let dither = interleaved_gradient_noise(px_cell);
        let edge_raw = smoothstep(0.32, 0.96, vig_dist);

        if (wet_glint > 0.001) {
            final_rgb = mix(final_rgb, vec3<f32>(0.88, 0.95, 1.0), wet_glint);
        }

        if (fluid_coat_strength > 0.001) {
            let coat_edge = smoothstep(0.22, 0.92, vig_dist);
            let coat_band = floor((coat_edge * fluid_coat_strength + (dither - 0.5) * 0.16) * 5.0) / 5.0;
            let coat_alpha = clamp(coat_band, 0.0, 0.62);
            final_rgb = mix(final_rgb, comp_settings.screen_fx_tint.rgb, coat_alpha);
        }

        if (frost_strength > 0.001) {
            let crystal_mask = step(1.0 - edge_raw * frost_strength * 1.15, dither * 0.85 + 0.15);
            let frost_alpha = clamp(crystal_mask * edge_raw * frost_strength * 0.42, 0.0, 0.48);
            final_rgb = mix(final_rgb, vec3<f32>(0.72, 0.88, 1.0), frost_alpha);
        }

        if (heat_strength > 0.001) {
            let heat_edge = smoothstep(0.28, 0.95, max(vig_dist, in.uv.y * 0.85));
            let heat_band = floor((heat_edge * heat_strength + (dither - 0.5) * 0.14) * 5.0) / 5.0;
            let heat_alpha = clamp(heat_band * 0.34, 0.0, 0.36);
            final_rgb = mix(final_rgb, vec3<f32>(0.95, 0.36, 0.08), heat_alpha);
        }

        if (damage_flash > 0.001) {
            let blood_edge = smoothstep(0.26, 0.88, vig_dist);
            let blood_step = floor((blood_edge * damage_flash + (dither - 0.5) * 0.18) * 5.0) / 5.0;
            let blood_alpha = clamp(blood_step * 0.68, 0.0, 0.68);
            final_rgb = mix(final_rgb, vec3<f32>(0.62, 0.04, 0.06), blood_alpha);
        }
    }

    if (below_waterline) {
        final_rgb = mix(final_rgb, final_rgb * vec3<f32>(0.56, 0.86, 0.94), 0.38);
    }
    if (wl_active) {
        let band_d = abs(in.uv.y - wave_line);
        if (band_d < 0.012) {
            let meniscus = 1.0 - band_d / 0.012;
            final_rgb = mix(final_rgb, vec3<f32>(0.80, 0.95, 1.0), meniscus * meniscus * 0.55);
        }
    }

    return vec4<f32>(final_rgb, main_color.a);
}
