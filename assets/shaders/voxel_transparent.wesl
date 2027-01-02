import bevy_pbr::{
    render::{
        mesh_functions,
        forward_io::{Vertex, VertexOutput, FragmentOutput},
        view_transformations::{depth_ndc_to_view_z, position_world_to_view, position_world_to_clip},
        pbr_types,
        pbr_fragment::pbr_input_from_standard_material,
        pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
        mesh_view_bindings::{globals, view, view_transmission_texture, view_transmission_sampler},
    },
    prepass::utils as prepass_utils,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var voxel_texture_array: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var voxel_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var<uniform> sky_up_color: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var<uniform> sky_middle_color: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var<uniform> sky_sunset_color: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var<uniform> sun_dir_and_factor: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var<uniform> border_fog_color: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(107) var<uniform> border_fog_range: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var<uniform> water_ripples: array<vec4<f32>, 8>;

// Lightweight voxel-stylized drifting cloud layer for water, ice, and glass reflections.
fn sample_reflected_clouds(refl_dir: vec3<f32>, time: f32) -> vec4<f32> {
    if (refl_dir.y <= 0.03) {
        return vec4<f32>(0.0);
    }
    let proj = refl_dir.xz * (155.0 / max(refl_dir.y, 0.08));
    let drift = proj * 0.011 + vec2<f32>(time * 0.0085, time * 0.0032);
    // Softly quantize onto a subtle voxel cloud grid so reflections match the blocky sky clouds
    let snapped = floor(drift * 2.2) / 2.2;
    let c_uv = mix(snapped, drift, 0.35);
    let n1 = simplex_noise2(c_uv);
    let n2 = simplex_noise2(c_uv * 2.3 + vec2<f32>(11.4, -7.2)) * 0.35;
    let density = smoothstep(0.24, 0.56, n1 + n2);
    let horiz_fade = smoothstep(0.03, 0.22, refl_dir.y);
    let alpha = density * horiz_fade * 0.72;
    if (alpha <= 0.005) {
        return vec4<f32>(0.0);
    }
    let sun_dir = normalize(sun_dir_and_factor.xyz);
    let sun_factor = sun_dir_and_factor.w;
    let sunset_str = sky_sunset_color.a;
    let rain_factor = sky_up_color.a;
    let v_dot_s = max(dot(normalize(refl_dir), sun_dir), 0.0);
    let day_cloud = mix(vec3<f32>(0.04, 0.06, 0.12), vec3<f32>(0.96, 0.98, 1.02), clamp(sun_factor * 1.15, 0.0, 1.0));
    let sunset_tint = sky_sunset_color.rgb * 0.85 + vec3<f32>(0.22, 0.14, 0.08);
    var col = mix(day_cloud, sunset_tint, clamp(sunset_str * 0.72 + v_dot_s * v_dot_s * sunset_str * 0.38, 0.0, 1.0));
    let storm_col = vec3<f32>(0.18, 0.22, 0.29);
    col = mix(col, storm_col, rain_factor * 0.70);
    return vec4<f32>(col, alpha);
}

// Lightweight procedural sky reflection matching SkyDome (zenith, horizon, sunset ribbon, clouds, sun glare)
fn sample_water_sky_reflection(refl_dir: vec3<f32>) -> vec3<f32> {
    let dir = normalize(refl_dir);
    let v_dot_u = max(dir.y, 0.0);
    let sun_dir = normalize(sun_dir_and_factor.xyz);
    let sun_factor = sun_dir_and_factor.w;
    let rain_factor = sky_up_color.a;
    let sunset_strength = sky_sunset_color.a;
    let v_dot_s = max(dot(dir, sun_dir), 0.0);
    let v_dot_s2 = v_dot_s * v_dot_s;
    let v_dot_s4 = v_dot_s2 * v_dot_s2;

    let horiz_t = pow(max((1.0 - v_dot_u) * (1.0 - v_dot_u), 0.0001), 1.05);
    let mid_boost = sky_middle_color.rgb * (1.0 + v_dot_s4 * 0.28 * sun_factor);
    var sky_col = mix(sky_up_color.rgb, mid_boost, horiz_t);

    if (sunset_strength > 0.001) {
        let band = 1.0 - abs(dir.y);
        let band2 = band * band;
        let sunset_mix = clamp(band2 * band2 * (0.55 + 0.45 * v_dot_s2) * sunset_strength * (1.0 - rain_factor * 0.75), 0.0, 1.0);
        sky_col = mix(sky_col, sky_sunset_color.rgb * (1.0 + v_dot_s2 * 0.30), sunset_mix);
    }

    // Blend drifting sunlit voxel clouds into reflections
    let cloud_refl = sample_reflected_clouds(dir, max(globals.time, 0.0));
    if (cloud_refl.a > 0.005) {
        sky_col = mix(sky_col, cloud_refl.rgb, cloud_refl.a);
    }

    // Crisp sun specular sparkle reflected off wave ripples
    let sun_spec = pow(v_dot_s, 96.0) * 2.4 * sun_factor * (1.0 - rain_factor * 0.85);
    sky_col += mix(vec3<f32>(1.0, 0.92, 0.74), sky_sunset_color.rgb, sunset_strength * 0.6) * sun_spec;
    return sky_col;
}

fn ssr_dither(pixel_pos: vec2<f32>) -> f32 {
    let magic = vec3<f32>(0.06711056, 0.00583715, 52.9829189);
    return fract(magic.z * fract(dot(pixel_pos, magic.xy)));
}

// Screen-Space Water Reflections (jittered raymarch against opaque depth prepass)
// Returns vec4(reflected_rgb, blend_weight [0..1]); falls back seamlessly to Sky Dome on miss/screen-edge.
fn trace_water_ssr(world_pos: vec3<f32>, refl_dir: vec3<f32>, screen_pos: vec2<f32>) -> vec4<f32> {
    if (sky_middle_color.a < 0.5) {
        return vec4<f32>(0.0);
    }
@if(DEPTH_PREPASS) {
    let jitter = ssr_dither(screen_pos);
    var dist: f32 = 0.45 + jitter * 0.45;
    var step_len: f32 = 0.55;
    var prev_pos = world_pos;

    for (var i: i32 = 0; i < 20; i = i + 1) {
        let sample_pos = world_pos + refl_dir * dist;
        let clip = position_world_to_clip(sample_pos);
        if (clip.w <= 0.001) {
            break;
        }
        let ndc = clip.xyz / clip.w;
        let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
        if (uv.x < 0.002 || uv.x > 0.998 || uv.y < 0.002 || uv.y > 0.998) {
            break;
        }

        let frag_coord = vec4<f32>(uv * view.viewport.zw + view.viewport.xy, 0.0, 0.0);
        let scene_ndc = prepass_utils::prepass_depth(frag_coord, 0u);
        if (scene_ndc > 0.00001) {
            let scene_view_z = depth_ndc_to_view_z(scene_ndc);
            let ray_view_z = position_world_to_view(sample_pos).z;
            let depth_diff = scene_view_z - ray_view_z;
            let thickness = max(step_len * 2.4, 1.1);
            if (depth_diff > 0.02 && depth_diff < thickness) {
                // Midpoint refinement for crisp terrain/tree reflections
                let mid_pos = (prev_pos + sample_pos) * 0.5;
                let mid_clip = position_world_to_clip(mid_pos);
                var hit_uv = uv;
                if (mid_clip.w > 0.001) {
                    let mid_ndc = mid_clip.xyz / mid_clip.w;
                    let mid_uv = vec2<f32>(mid_ndc.x * 0.5 + 0.5, 0.5 - mid_ndc.y * 0.5);
                    if (mid_uv.x > 0.002 && mid_uv.x < 0.998 && mid_uv.y > 0.002 && mid_uv.y < 0.998) {
                        let mid_fc = vec4<f32>(mid_uv * view.viewport.zw + view.viewport.xy, 0.0, 0.0);
                        let mid_scene_ndc = prepass_utils::prepass_depth(mid_fc, 0u);
                        if (mid_scene_ndc > 0.00001) {
                            let mid_diff = depth_ndc_to_view_z(mid_scene_ndc) - position_world_to_view(mid_pos).z;
                            if (mid_diff > 0.0) {
                                hit_uv = mid_uv;
                            }
                        }
                    }
                }

                let edge_fade = smoothstep(0.0, 0.08, hit_uv.x)
                    * smoothstep(1.0, 0.92, hit_uv.x)
                    * smoothstep(0.0, 0.08, hit_uv.y)
                    * smoothstep(1.0, 0.88, hit_uv.y);
                let dist_fade = 1.0 - smoothstep(48.0, 125.0, dist);
                let ssr_rgb = textureSampleLevel(view_transmission_texture, view_transmission_sampler, hit_uv, 0.0).rgb;
                return vec4<f32>(ssr_rgb, edge_fade * dist_fade);
            }
        }

        prev_pos = sample_pos;
        dist += step_len;
        step_len *= 1.24;
    }
}
    return vec4<f32>(0.0);
}

// ==============================================================================
// 1. Procedural Simplex 2D Noise (Triangular Lattice - Zero Checkerboard/Grid)
// ==============================================================================

fn mod289_2(x: vec2<f32>) -> vec2<f32> {
    return x - floor(x * (1.0 / 289.0)) * 289.0;
}

fn mod289_3(x: vec3<f32>) -> vec3<f32> {
    return x - floor(x * (1.0 / 289.0)) * 289.0;
}

fn permute3(x: vec3<f32>) -> vec3<f32> {
    return mod289_3(((x * 34.0) + 1.0) * x);
}

// Stefan Gustavson's Simplex 2D Noise: Evaluated on an equilateral triangular lattice
fn water_hash(p: vec2<f32>) -> f32 {
    let p3 = fract(vec3<f32>(p.xyx) * 0.1031);
    let p4 = p3 + dot(p3, p3.yzx + 33.33);
    return fract((p4.x + p4.y) * p4.z);
}

// Crisp 16x16 voxel-snapped non-repetitive pixel-art raindrop ripples for all liquid surfaces (visible from above & below)
fn compute_fluid_rain_ripple(world_xz: vec2<f32>, time: f32, rain_active: f32) -> f32 {
    if (rain_active <= 0.05) {
        return 0.0;
    }
    let texel_coord = floor(world_xz * 16.0);
    let cell_size = 8.0;
    let cell = floor(texel_coord / cell_size);
    let local_tx = texel_coord - cell * cell_size;
    let h1 = water_hash(cell);
    let raw_t = time * 1.35 + h1;
    let cycle_id = floor(raw_t);
    let cycle = fract(raw_t);
    let seed = cell + vec2<f32>(cycle_id * 13.7, cycle_id * 29.3);
    let h2 = water_hash(seed + vec2<f32>(19.7, 43.1));
    let frame = floor(cycle * 5.0);
    if (h2 < 0.38 && frame < 3.5) {
        let center_tx = vec2<f32>(
            floor(2.0 + water_hash(seed + vec2<f32>(3.1, 7.4)) * 4.0),
            floor(2.0 + water_hash(seed + vec2<f32>(11.2, 5.8)) * 4.0)
        );
        let delta_tx = local_tx - center_tx;
        let cheb_dist = max(abs(delta_tx.x), abs(delta_tx.y));
        let manh_dist = abs(delta_tx.x) + abs(delta_tx.y);
        let ring_r = frame;
        let on_ring = (abs(cheb_dist - ring_r) < 0.25) && (manh_dist <= ring_r * 2.0 - select(0.0, 1.0, ring_r >= 2.0));
        if (on_ring) {
            return (1.0 - frame / 4.0) * rain_active;
        }
    }
    return 0.0;
}

// Crisp 16x16 voxel-snapped falling raindrop streaks for glass panes during active rain.
// Returns vec2(droplet_highlight, vertical_refract_wobble).
fn compute_glass_rain_streaks(world_pos: vec3<f32>, normal: vec3<f32>, time: f32, rain_active: f32) -> vec2<f32> {
    if (rain_active <= 0.05) {
        return vec2<f32>(0.0);
    }
    if (normal.y > 0.85) {
        let rip = compute_fluid_rain_ripple(world_pos.xz, time, rain_active);
        return vec2<f32>(rip, rip * 0.6);
    }
    if (abs(normal.y) > 0.5) {
        return vec2<f32>(0.0);
    }
    let horiz = select(world_pos.x, world_pos.z, abs(normal.x) > 0.5);
    let col = floor(horiz * 16.0);
    let row = floor(world_pos.y * 16.0);
    let h_col = water_hash(vec2<f32>(col, floor(select(world_pos.z, world_pos.x, abs(normal.x) > 0.5) * 4.0) + 13.1));
    // Sparse organic columns so streaks feel like real rain on glass, not static noise
    if (h_col > 0.34) {
        return vec2<f32>(0.0);
    }
    let speed = 1.6 + fract(h_col * 17.3) * 1.4;
    let period = 18.0 + floor(fract(h_col * 7.9) * 10.0);
    let phase = fract(h_col * 31.7) * period;
    // Droplet travels downward in voxel texel rows
    let head_y = period - ((time * speed * 6.0 + phase) % period);
    let dist_above = ((row - head_y) % period + period) % period;
    if (dist_above < 1.0) {
        return vec2<f32>(rain_active * 1.0, rain_active * 1.0);
    } else if (dist_above < 4.0) {
        let tail = (1.0 - dist_above / 4.0) * rain_active;
        return vec2<f32>(tail * 0.42, tail * 0.65);
    }
    return vec2<f32>(0.0);
}

fn simplex_noise2(v: vec2<f32>) -> f32 {
    let C = vec4<f32>(
        0.211324865405187,  // (3.0 - sqrt(3.0)) / 6.0
        0.366025403784439,  // 0.5 * (sqrt(3.0) - 1.0)
        -0.577350269189626, // -1.0 + 2.0 * C.x
        0.024390243902439   // 1.0 / 41.0
    );

    var i = floor(v + dot(v, C.yy));
    let x0 = v - i + dot(i, C.xx);

    var i1: vec2<f32>;
    if (x0.x > x0.y) {
        i1 = vec2<f32>(1.0, 0.0);
    } else {
        i1 = vec2<f32>(0.0, 1.0);
    }

    let x1 = x0.xy + C.xx - i1;
    let x2 = x0.xy + C.zz;

    i = mod289_2(i);
    let p = permute3(
        permute3(i.y + vec3<f32>(0.0, i1.y, 1.0))
        + i.x + vec3<f32>(0.0, i1.x, 1.0)
    );

    var m = max(0.5 - vec3<f32>(dot(x0, x0), dot(x1, x1), dot(x2, x2)), vec3<f32>(0.0));
    m = m * m;
    m = m * m;

    let x = 2.0 * fract(p * C.www) - 1.0;
    let h = abs(x) - 0.5;
    let ox = floor(x + 0.5);
    let a0 = x - ox;

    m = m * (1.79284291400159 - 0.85373472095314 * (a0 * a0 + h * h));

    let g = vec3<f32>(
        a0.x * x0.x + h.x * x0.y,
        a0.y * x1.x + h.y * x1.y,
        a0.z * x2.x + h.z * x2.y
    );

    return 130.0 * dot(m, g); // [-1.0 .. 1.0]
}

// Rotation matrices with irrational angles to break any spatial grid alignment
const ROT_FOAM_1: mat2x2<f32> = mat2x2<f32>(0.832, -0.555, 0.555, 0.832); // ~33.7 degrees
const ROT_FOAM_2: mat2x2<f32> = mat2x2<f32>(0.573, 0.819, -0.819, 0.573);  // ~55.0 degrees

// Multi-octave organic foam noise with domain rotation and fluid drift
fn organic_foam_noise(pos: vec2<f32>, time: f32) -> f32 {
    let p = pos * 1.6;
    let drift1 = vec2<f32>(time * 0.16, time * 0.10);
    let drift2 = vec2<f32>(-time * 0.12, time * 0.18);

    let n1 = simplex_noise2(ROT_FOAM_1 * p + drift1);
    let n2 = simplex_noise2(ROT_FOAM_2 * (p * 2.2) + drift2) * 0.5;
    let n3 = simplex_noise2((ROT_FOAM_1 * ROT_FOAM_2) * (p * 4.6) - drift1 * 1.4) * 0.25;

    return clamp((n1 + n2 + n3) * 0.35 + 0.5, 0.0, 1.0);
}

// Multi-layer domain-rotated organic caustics web projected onto shallow submerged terrain
fn calculate_caustics(pos_xz: vec2<f32>, time: f32) -> f32 {
    let p1 = (ROT_FOAM_1 * pos_xz) * 0.22 + vec2<f32>(time * 0.14, time * 0.09);
    let p2 = (ROT_FOAM_2 * pos_xz) * 0.31 - vec2<f32>(time * 0.11, -time * 0.15);
    let warp = simplex_noise2(pos_xz * 0.12 + vec2<f32>(time * 0.05, -time * 0.04)) * 0.45;

    let n1 = simplex_noise2(p1 + vec2<f32>(warp, -warp));
    let n2 = simplex_noise2(p2 - vec2<f32>(warp * 0.6, warp * 0.8));
    let c1 = 1.0 - abs(n1);
    let c2 = 1.0 - abs(n2);
    return pow(c1 * c2, 2.4) * 1.35;
}

// ==============================================================================
// 2. Procedural Wave Math (Shared between Vertex & Fragment)
// ==============================================================================

struct WaveData {
    height: f32,
    gradient: vec2<f32>, // (dh/dx, dh/dz) for surface normal perturbation
};

// Coordinated directional swells travelling in a shared wind quadrant
fn calculate_wave_height(pos_xz: vec2<f32>, time: f32) -> f32 {
    var h: f32 = 0.0;

    // Octave 1: Primary ocean roller (~30 deg)
    let dir1 = vec2<f32>(0.866, 0.500);
    h += 0.052 * sin(dot(dir1, pos_xz) * 0.60 + time * 1.35);

    // Octave 2: Secondary swell (~45 deg)
    let dir2 = vec2<f32>(0.707, 0.707);
    h += 0.028 * sin(dot(dir2, pos_xz) * 1.20 + time * 1.75);

    // Octave 3: Wind chop (~15 deg)
    let dir3 = vec2<f32>(0.966, 0.259);
    h += 0.015 * sin(dot(dir3, pos_xz) * 2.40 + time * 2.50);

    // Octave 4: Capillary ripples (~60 deg)
    let dir4 = vec2<f32>(0.500, 0.866);
    h += 0.007 * sin(dot(dir4, pos_xz) * 4.80 + time * 3.30);

    return h;
}

fn calculate_wave_data(pos_xz: vec2<f32>, time: f32) -> WaveData {
    var h: f32 = 0.0;
    var grad: vec2<f32> = vec2<f32>(0.0, 0.0);

    // Octave 1
    let dir1 = vec2<f32>(0.866, 0.500);
    let freq1 = 0.60;
    let amp1 = 0.052;
    let phase1 = dot(dir1, pos_xz) * freq1 + time * 1.35;
    let s1 = sin(phase1);
    let c1 = cos(phase1);
    h += amp1 * s1;
    grad += (amp1 * freq1 * c1) * dir1;

    // Octave 2
    let dir2 = vec2<f32>(0.707, 0.707);
    let freq2 = 1.20;
    let amp2 = 0.028;
    let phase2 = dot(dir2, pos_xz) * freq2 + time * 1.75;
    let s2 = sin(phase2);
    let c2 = cos(phase2);
    h += amp2 * s2;
    grad += (amp2 * freq2 * c2) * dir2;

    // Octave 3
    let dir3 = vec2<f32>(0.966, 0.259);
    let freq3 = 2.40;
    let amp3 = 0.015;
    let phase3 = dot(dir3, pos_xz) * freq3 + time * 2.50;
    let s3 = sin(phase3);
    let c3 = cos(phase3);
    h += amp3 * s3;
    grad += (amp3 * freq3 * c3) * dir3;

    // Octave 4
    let dir4 = vec2<f32>(0.500, 0.866);
    let freq4 = 4.80;
    let amp4 = 0.007;
    let phase4 = dot(dir4, pos_xz) * freq4 + time * 3.30;
    let s4 = sin(phase4);
    let c4 = cos(phase4);
    h += amp4 * s4;
    grad += (amp4 * freq4 * c4) * dir4;

    return WaveData(h, grad);
}

// Organic multi-directional pixel-snapped water ripple normal (eliminates parallel corrugated-plastic stripes
// while keeping ripples cohesive with the 16x16 voxel art style).
fn calculate_crisp_water_normal(pos_xz: vec2<f32>, time: f32, cam_dist: f32, normal_sign: f32) -> vec3<f32> {
    let px_xz = floor(pos_xz * 16.0) / 16.0;
    let eval_xz = mix(px_xz, pos_xz, smoothstep(26.0, 52.0, cam_dist));
    var grad = vec2<f32>(0.0, 0.0);

    let d1 = vec2<f32>(0.84, 0.54);
    grad += (0.011 * 1.05 * cos(dot(d1, eval_xz) * 1.05 + time * 1.25)) * d1;

    let d2 = vec2<f32>(-0.62, 0.78);
    grad += (0.0088 * 1.45 * cos(dot(d2, eval_xz) * 1.45 + time * 1.50)) * d2;

    let d3 = vec2<f32>(0.29, -0.96);
    grad += (0.0055 * 2.05 * cos(dot(d3, eval_xz) * 2.05 + time * 1.85)) * d3;

    let d4 = vec2<f32>(-0.92, -0.39);
    grad += (0.0035 * 2.80 * cos(dot(d4, eval_xz) * 2.80 + time * 2.15)) * d4;

    // 2 rotated animated simplex wavelet octaves (middle-ground slope: lively without looking choppy or plastic)
    let eps = 0.09;
    let p1 = ROT_FOAM_1 * eval_xz * 0.85 + vec2<f32>(time * 0.20, -time * 0.14);
    let n1_c = simplex_noise2(p1);
    let n1_x = simplex_noise2(p1 + vec2<f32>(eps, 0.0));
    let n1_y = simplex_noise2(p1 + vec2<f32>(0.0, eps));
    grad += vec2<f32>(n1_x - n1_c, n1_y - n1_c) * (0.024 / eps);

    let p2 = ROT_FOAM_2 * eval_xz * 1.75 + vec2<f32>(-time * 0.24, time * 0.18);
    let n2_c = simplex_noise2(p2);
    let n2_x = simplex_noise2(p2 + vec2<f32>(eps, 0.0));
    let n2_y = simplex_noise2(p2 + vec2<f32>(0.0, eps));
    grad += vec2<f32>(n2_x - n2_c, n2_y - n2_c) * (0.011 / eps);

    let dist_atten = mix(1.0, 0.30, smoothstep(12.0, 80.0, cam_dist));
    grad *= dist_atten;

    return normalize(vec3<f32>(-grad.x, normal_sign, -grad.y));
}

// Toned-down, viscous fluid wave math for generic liquids (Acid, Lava, Tar, Sludge, etc.)
fn calculate_fluid_wave_height(pos_xz: vec2<f32>, time: f32) -> f32 {
    var h: f32 = 0.0;
    let t = time * 0.7;

    // Primary gentle swell
    let dir1 = vec2<f32>(0.866, 0.500);
    h += 0.016 * sin(dot(dir1, pos_xz) * 0.75 + t * 0.9);

    // Secondary cross swell
    let dir2 = vec2<f32>(-0.600, 0.800);
    h += 0.009 * sin(dot(dir2, pos_xz) * 1.30 + t * 1.2);

    // Soft surface heave
    let dir3 = vec2<f32>(0.350, -0.937);
    h += 0.005 * sin(dot(dir3, pos_xz) * 2.10 + t * 1.5);

    return h;
}

fn calculate_fluid_wave_data(pos_xz: vec2<f32>, time: f32) -> WaveData {
    var h: f32 = 0.0;
    var grad: vec2<f32> = vec2<f32>(0.0, 0.0);
    let t = time * 0.7;

    let dir1 = vec2<f32>(0.866, 0.500);
    let freq1 = 0.75;
    let amp1 = 0.016;
    let phase1 = dot(dir1, pos_xz) * freq1 + t * 0.9;
    h += amp1 * sin(phase1);
    grad += (amp1 * freq1 * cos(phase1)) * dir1;

    let dir2 = vec2<f32>(-0.600, 0.800);
    let freq2 = 1.30;
    let amp2 = 0.009;
    let phase2 = dot(dir2, pos_xz) * freq2 + t * 1.2;
    h += amp2 * sin(phase2);
    grad += (amp2 * freq2 * cos(phase2)) * dir2;

    let dir3 = vec2<f32>(0.350, -0.937);
    let freq3 = 2.10;
    let amp3 = 0.005;
    let phase3 = dot(dir3, pos_xz) * freq3 + t * 1.5;
    h += amp3 * sin(phase3);
    grad += (amp3 * freq3 * cos(phase3)) * dir3;

    return WaveData(h, grad);
}

// ==============================================================================
// 3. Vertex Shader: Water Surface Displacement
// ==============================================================================

// Block-aligned travelling swell: a pure function of WORLD xz + time, so neighbouring quads and
// chunks always agree on the surface height.
fn surface_wave_offset(world_xz: vec2<f32>, time: f32) -> f32 {
    let wave_time = time * 5.5;
    let p = world_xz * 13.0;
    var wave = sin(wave_time * 0.72 - p.y * 0.135 + p.x * 0.065);
    wave += sin(wave_time * 0.48 - p.y * 0.095 + p.x * 0.052);
    wave *= 0.1;
    return wave * 0.125 - 0.05;
}


@vertex
fn vertex(vertex_no_morph: Vertex) -> VertexOutput {
    var out: VertexOutput;

    let mesh_world_from_local = mesh_functions::get_world_from_local(vertex_no_morph.instance_index);
    let world_from_local = mesh_world_from_local;

@if(VERTEX_NORMALS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(
        vertex_no_morph.normal,
        vertex_no_morph.instance_index
    );
@else
    out.world_normal = vec3<f32>(0.0, 1.0, 0.0);

@if(VERTEX_POSITIONS) {
    out.world_position = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(vertex_no_morph.position, 1.0)
    );

    let time = max(globals.time, 0.0);
    let surface_type = round(vertex_no_morph.color.a);

    // Surface wave: applied only to vertices that are not on a block floor line (fract(y) > 0.06).
    // Because fluid quads are meshed 1x1 every corner samples the same field, so waves are seamless
    // across blocks and chunk borders.
    // Surface wave: applied only to fluid vertices (surface_type 1..4), never slimes (5) or glass (6..7).
    if (surface_type > 0.5 && surface_type < 4.5) {
        if (fract(out.world_position.y + 0.005) > 0.06) {
            var wave_scale = 1.0;
            if (surface_type > 1.5) {
                wave_scale = 0.4; // viscous non-water fluids ripple less
            }
            out.world_position.y += surface_wave_offset(out.world_position.xz, time) * wave_scale;
        }
    }

    // Clip position projected from the world coordinates
    out.position = position_world_to_clip(out.world_position.xyz);
}

@if(VERTEX_UVS_A)
    out.uv = vertex_no_morph.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex_no_morph.uv_b;
@if(VERTEX_COLORS)
    out.color = vertex_no_morph.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_no_morph.instance_index;

    return out;
}

// ==============================================================================
// 4. Fragment Shader: PBR Lighting, Volumetric Depth & Organic Seafoam
// ==============================================================================

fn deep_color_blend(deep_water: vec3<f32>, depth_dist: f32) -> vec3<f32> {
    // Exponential Beer-Lambert depth absorption for deep ocean
    let absorption = exp(-depth_dist * 0.08);
    return deep_water * mix(0.55, 1.0, absorption);
}

@fragment
fn fragment(
    vertex_output: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var pbr_vertex = vertex_output;
    pbr_vertex.color = vec4<f32>(1.0);
    var pbr_input: pbr_types::PbrInput = pbr_input_from_standard_material(pbr_vertex, is_front);
    let time = max(globals.time, 0.0);
    let surface_type = round(vertex_output.color.a);

    let orig_normal = normalize(vertex_output.world_normal);
    let is_horizontal = abs(orig_normal.y) > 0.5;

    var wave_normal: vec3<f32>;

    if (surface_type < 0.5) {
        // --- 0. Solid Transparent (Ice) ---
        // Rigid, unperturbed surface normal - completely static, no waves or waterfalls!
        wave_normal = orig_normal;
        pbr_input.material.perceptual_roughness = 0.08;
        pbr_input.material.reflectance = vec3<f32>(0.50);
    } else if (surface_type > 5.5) {
        // --- 6 / 7. Connected Glass (Clear, Stained, Tinted) ---
        wave_normal = orig_normal;
        pbr_input.material.perceptual_roughness = 0.06;
        pbr_input.material.reflectance = vec3<f32>(0.60);
    } else if (surface_type > 4.5) {
        // --- 5. Viscous Translucent Gel (Slimes) ---
        // Thick, matte-gelatinous surface without glass reflections or hollow backfaces
        if (!is_front) {
            discard;
        }
        wave_normal = orig_normal;
        pbr_input.material.perceptual_roughness = 0.78;
        pbr_input.material.reflectance = vec3<f32>(0.04);
    } else if (surface_type > 1.5) {
        // --- 2. Generic Fluid (Acid, Lava, Molten, Tar, Blood, Sludge, Ooze, Null) ---
        // Toned-down, gentle fluid undulation without aggressive ocean chop
        let fluid_wave = calculate_fluid_wave_data(vertex_output.world_position.xz, time);
        if (is_horizontal) {
            let normal_sign = sign(orig_normal.y);
            wave_normal = normalize(vec3<f32>(-fluid_wave.gradient.x, normal_sign, -fluid_wave.gradient.y));
        } else {
            // Gentle, slow vertical creeping flow on side faces
            let flow = 0.02 * cos(vertex_output.world_position.y * 3.0 - time * 2.0 + (vertex_output.world_position.x + vertex_output.world_position.z) * 1.2);
            wave_normal = normalize(orig_normal + vec3<f32>(0.0, flow, 0.0));
        }
        pbr_input.material.perceptual_roughness = 0.18;
        pbr_input.material.reflectance = vec3<f32>(0.65);
    } else {
        // --- 1. Water (Liquid_Water, WaterOccupied) ---
        // Full ocean wave gradients and rapid cascading waterfalls
        let wave = calculate_wave_data(vertex_output.world_position.xz, time);
        if (is_horizontal) {
            let normal_sign = sign(orig_normal.y);
            wave_normal = normalize(vec3<f32>(-wave.gradient.x, normal_sign, -wave.gradient.y));
        } else {
            let flow = 0.11 * cos(vertex_output.world_position.y * 5.0 - time * 6.0 + (vertex_output.world_position.x + vertex_output.world_position.z) * 2.0);
            wave_normal = normalize(orig_normal + vec3<f32>(0.0, flow, 0.0));
        }
        pbr_input.material.perceptual_roughness = 0.04;
        pbr_input.material.reflectance = vec3<f32>(0.90);
    }

    if (!is_front) {
        wave_normal = -wave_normal;
    }

    pbr_input.world_normal = wave_normal;
    pbr_input.N = wave_normal;

    // 2. Original Animated Pixel Art Texture (Core Base Color)
    let uv = fract(vertex_output.uv);
    let base_layer = vertex_output.uv_b.x;
    let frame_count = vertex_output.uv_b.y;

    var layer = i32(round(base_layer));
    var next_layer = layer;
    var frame_blend = 0.0;
    let is_emissive = frame_count < -0.5;
    let actual_frame_count = abs(frame_count);
    if (actual_frame_count > 1.5) {
        let count = max(1, i32(round(actual_frame_count)));
        var fps = 2.0;
        var blend_scale = 1.0;
        if (!is_horizontal && surface_type > 0.5 && surface_type < 1.5) {
            // Crisp downward waterfall stepping (1.5 blocks/sec across 8 frames)
            fps = 12.0;
            blend_scale = 0.0;
        } else if (!is_horizontal && surface_type > 1.5 && surface_type < 4.5) {
            // Flowing vertical viscous fluids (lava, acid, spring water, etc.)
            fps = 6.0;
            blend_scale = 0.35;
        }
        let t = max(time, 0.0) * fps;
        let frame_cur = (i32(floor(t)) % count + count) % count;
        let frame_next = (frame_cur + 1) % count;
        frame_blend = fract(t) * blend_scale;
        layer = layer + frame_cur;
        next_layer = i32(round(base_layer)) + frame_next;
    }

    var tex_color = textureSample(voxel_texture_array, voxel_sampler, uv, layer);
    if (frame_blend > 0.001) {
        let tex_next = textureSample(voxel_texture_array, voxel_sampler, uv, next_layer);
        tex_color = mix(tex_color, tex_next, frame_blend);
    }

    // Biome / Vertex Tint
    var biome_tint = vertex_output.color.rgb;
    var base_pixel_color: vec3<f32>;
    if (length(biome_tint) < 0.001) {
        base_pixel_color = tex_color.rgb;
    } else if (surface_type < 0.5 && (biome_tint.r < 0.99 || biome_tint.g < 0.99 || biome_tint.b < 0.99)) {
        let tex_srgb = pow(max(tex_color.rgb, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));
        let highlight = clamp((tex_srgb - vec3<f32>(0.78)) / 0.22, vec3<f32>(0.0), vec3<f32>(1.0));
        let painted_srgb = tex_srgb * biome_tint + highlight * 0.08 * max(vec3<f32>(1.0) - biome_tint, vec3<f32>(0.0));
        base_pixel_color = pow(clamp(painted_srgb, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(2.2));
    } else {
        base_pixel_color = tex_color.rgb * biome_tint;
    }

    var final_color = base_pixel_color;
    var final_alpha = tex_color.a;
    var water_fresnel_refl: f32 = 0.0;
    var water_sky_refl_col = vec3<f32>(0.0);
    var glass_direct_composite: bool = false;
    var skip_pbr_lighting: bool = false;

    let is_painterly_water = (border_fog_range.w > 0.5) && (surface_type > 0.5 && surface_type < 1.5);

    if (surface_type > 0.5 && surface_type < 1.5) {
        // --- 1. Water: Visible Pixel-Art Texture, Progressive Depth Darkening & Foam ---
        var depth_dist: f32 = 16.0;
        var y_pos_dif: f32 = -16.0;
@if(DEPTH_PREPASS) {
        let floor_ndc = prepass_utils::prepass_depth(vertex_output.position, 0u);
        if (floor_ndc <= 0.00001) {
            depth_dist = 1.2;
            y_pos_dif = -1.0;
        } else {
            let floor_view_z = depth_ndc_to_view_z(floor_ndc);
            let water_view_z = position_world_to_view(vertex_output.world_position.xyz).z;
            depth_dist = clamp(max(0.0, water_view_z - floor_view_z), 0.0, 32.0);

            let cam_pos = view.world_position;
            let to_frag = vertex_output.world_position.xyz - cam_pos;
            if (abs(water_view_z) > 0.0001) {
                let ratio = max(floor_view_z / water_view_z, 1.0);
                let floor_y = cam_pos.y + to_frag.y * ratio;
                y_pos_dif = floor_y - vertex_output.world_position.y;
            }
        }
}

        let depth_factor = 1.0 - exp(-depth_dist * 0.45);
        let cam_pos = view.world_position;
        let to_frag = vertex_output.world_position.xyz - cam_pos;
        let view_dir = normalize(to_frag);
        let water_rain_glint = select(
            0.0,
            compute_fluid_rain_ripple(vertex_output.world_position.xz, time, sky_up_color.w),
            orig_normal.y > 0.95
        );

        if (is_painterly_water && is_front) {
            // --- Painterly Gouache Water (active ONLY when Painterly mode is On) ---
            // Soften wave normal so harsh grey-plastic specular streaks disappear
            let soft_n = normalize(mix(orig_normal, wave_normal, 0.25));
            pbr_input.world_normal = soft_n;
            pbr_input.N = soft_n;

            let p_xz = vertex_output.world_position.xz;
            let drift = vec2<f32>(time * 0.14, time * 0.08);
            let warp = vec2<f32>(
                simplex_noise2(ROT_FOAM_1 * p_xz * 0.24 + drift * 0.5),
                simplex_noise2(ROT_FOAM_2 * p_xz * 0.24 - drift * 0.4)
            ) * 0.65;

            // Elongated drifting gouache brushstroke layers
            let bm_raw = simplex_noise2((ROT_FOAM_1 * p_xz) * vec2<f32>(0.32, 0.72) + drift + warp * 0.5) * 0.5 + 0.5;
            let bd_raw = simplex_noise2((ROT_FOAM_2 * p_xz) * vec2<f32>(0.75, 1.55) - drift * 0.8 + warp) * 0.5 + 0.5;
            let brush_fine = simplex_noise2((ROT_FOAM_1 * ROT_FOAM_2) * (p_xz * vec2<f32>(1.4, 2.8)) + drift * 1.15) * 0.5 + 0.5;

            // Softly group values into distinct painted gouache bands
            let brush_macro = smoothstep(0.22, 0.78, bm_raw);
            let brush_mid = smoothstep(0.25, 0.75, bd_raw * 0.72 + brush_fine * 0.28);
            let brush_hi = smoothstep(0.64, 0.88, brush_mid * 0.70 + brush_macro * 0.30);

            // Watercolor teal/cerulean/deep-indigo palette modulated by biome tint
            let has_biome_tint = length(biome_tint) > 0.001;
            let tint_ref = select(vec3<f32>(1.0), biome_tint, has_biome_tint);
            let tint_norm = tint_ref / max(max(max(tint_ref.r, tint_ref.g), tint_ref.b), 0.15);
            let biome_hue_mix = mix(vec3<f32>(1.0), tint_norm, 0.42);

            let shallow_col = vec3<f32>(0.12, 0.54, 0.60) * biome_hue_mix;
            let deep_col = vec3<f32>(0.025, 0.17, 0.30) * biome_hue_mix;
            let stroke_dark = vec3<f32>(0.015, 0.11, 0.22) * biome_hue_mix;
            let stroke_light = vec3<f32>(0.34, 0.74, 0.78) * biome_hue_mix;

            let p_depth = 1.0 - exp(-depth_dist * 0.38);
            var water_base = mix(shallow_col, deep_col, smoothstep(0.05, 0.92, p_depth));
            water_base = mix(water_base, stroke_dark, (1.0 - brush_macro) * 0.34);
            water_base = mix(water_base, stroke_light, brush_hi * (0.30 + (1.0 - p_depth) * 0.18));

            // Keep gentle dappled watercolor caustics in shallows
            if (depth_dist < 4.5 && sun_dir_and_factor.w > 0.05) {
                let shallow_fade = smoothstep(4.5, 0.45, depth_dist) * smoothstep(0.08, 0.50, depth_dist);
                let caustic_val = smoothstep(0.25, 0.85, calculate_caustics(p_xz, time));
                water_base += vec3<f32>(0.24, 0.56, 0.58) * (0.14 * caustic_val * shallow_fade * sun_dir_and_factor.w);
            }

            // Soften water under overcast/night lighting using sun elevation
            let day_scale = clamp(0.26 + max(sun_dir_and_factor.w, 0.0) * 0.82, 0.24, 1.08);
            water_base *= day_scale;

            // Stylized crisp white shoreline rim + concentric painted ripple rings around shores/rocks
            var foam: f32 = 0.0;
            if (orig_normal.y > 0.99) {
                let top_surface_mask = clamp((fract(vertex_output.world_position.y) - 0.65) * 8.0, 0.0, 1.0);
                let shore_warp = (simplex_noise2(p_xz * 1.15 + drift * 0.45) - 0.5) * 0.10;
                let shore_d = max(-y_pos_dif + shore_warp, 0.0);

                // Crisp painted shore contact rim
                let shore_rim = smoothstep(0.20, 0.07, shore_d) * 0.88;
                // Delicate animated concentric ripple rings expanding outward from shores and rocks
                let ring_wave = sin(shore_d * 20.0 - time * 1.9);
                let ring_line = smoothstep(0.76, 0.96, ring_wave);
                let ring_band = smoothstep(0.14, 0.24, shore_d) * (1.0 - smoothstep(0.68, 0.96, shore_d));
                let ripple_rings = ring_line * ring_band * 0.68;

                foam = clamp(max(shore_rim, ripple_rings) * top_surface_mask, 0.0, 0.92);
            } else if (!is_horizontal) {
                let horiz_coord = vertex_output.world_position.x + vertex_output.world_position.z;
                let vert_coord = vertex_output.world_position.y + time * 2.4;
                let stream_noise = organic_foam_noise(vec2<f32>(horiz_coord * 2.0, vert_coord * 1.25), time);
                let streak = smoothstep(0.52, 0.72, stream_noise) * 0.48;
                let plunge = select(0.0, smoothstep(-0.35, 0.05, y_pos_dif) * 0.65, y_pos_dif > -0.35 && y_pos_dif < 0.15);
                foam = clamp(streak + plunge, 0.0, 0.78);
            }

            let foam_color = vec3<f32>(0.93, 0.98, 1.0) * clamp(0.45 + max(sun_dir_and_factor.w, 0.0) * 0.60, 0.40, 1.05);
            water_base = mix(water_base, foam_color, foam);

            var water_alpha = mix(0.58, 0.92, smoothstep(0.02, 0.85, p_depth));
            water_alpha = mix(water_alpha, 0.96, foam);

            if (water_rain_glint > 0.001) {
                water_base = mix(water_base, vec3<f32>(0.88, 0.95, 1.0), water_rain_glint * 0.32);
                water_alpha = max(water_alpha, water_rain_glint * 0.48);
            }

            let fresnel = clamp(1.0 + dot(soft_n, view_dir), 0.0, 1.0);
            let fresnel4 = fresnel * fresnel * fresnel * fresnel;
            let refl_dir = reflect(view_dir, soft_n);
            water_sky_refl_col = sample_water_sky_reflection(refl_dir);
            let ssr = trace_water_ssr(vertex_output.world_position.xyz, refl_dir, vertex_output.position.xy);
            if (ssr.a > 0.001) {
                water_sky_refl_col = mix(water_sky_refl_col, ssr.rgb, ssr.a * 0.80);
            }
            // Gently compress reflection contrast so reflections feel like soft watercolor glazes
            let refl_luma = dot(water_sky_refl_col, vec3<f32>(0.2126, 0.7152, 0.0722));
            water_sky_refl_col = mix(vec3<f32>(refl_luma), water_sky_refl_col, 0.85);
            water_sky_refl_col = water_sky_refl_col / (vec3<f32>(1.0) + max(water_sky_refl_col - vec3<f32>(0.85), vec3<f32>(0.0)) * 0.45);
            water_fresnel_refl = clamp(0.05 + fresnel4 * 0.24, 0.0, 0.28) * (1.0 - foam * 0.90);

            final_color = water_base;
            final_alpha = clamp(water_alpha, 0.0, 0.96);
            pbr_input.material.perceptual_roughness = mix(0.62, 0.82, foam);
            pbr_input.material.reflectance = vec3<f32>(0.14);
        } else {
            // --- Normal-Mode Crisp Translucent Water (100% untouched underwater underside) ---
            let luma = dot(base_pixel_color, vec3<f32>(0.299, 0.587, 0.114));
            let texture_detail = mix(vec3<f32>(luma), base_pixel_color, 1.55) * 1.24;

            if (is_front) {
                let cam_dist = length(to_frag);
                let crisp_normal = select(
                    wave_normal,
                    calculate_crisp_water_normal(vertex_output.world_position.xz, time, cam_dist, sign(orig_normal.y)),
                    is_horizontal
                );
                pbr_input.world_normal = crisp_normal;
                pbr_input.N = crisp_normal;

                // True Beer-Lambert depth absorption + clear 16x16 texture visibility (respects biome_tint)
                let shallow_t = 1.0 - exp(-depth_dist * 0.34);
                let shore_contact = smoothstep(0.0, 0.16, depth_dist);
                let water_alpha_base = select(
                    mix(0.46, 0.66, smoothstep(0.0, 4.0, depth_dist)),
                    mix(0.38, 0.94, shallow_t) * mix(0.55, 1.0, shore_contact),
                    is_horizontal
                );

                let has_biome_tint = length(biome_tint) > 0.001;
                let tint_ref = select(vec3<f32>(1.0), biome_tint, has_biome_tint);
                let tint_norm = tint_ref / max(max(max(tint_ref.r, tint_ref.g), tint_ref.b), 0.15);
                let biome_hue = mix(vec3<f32>(1.0), tint_norm, 0.38);

                let beer_absorb = exp(-depth_dist * vec3<f32>(0.42, 0.16, 0.085));
                let mid_col = vec3<f32>(0.08, 0.38, 0.54) * biome_hue;
                let deep_col = vec3<f32>(0.022, 0.11, 0.22) * biome_hue;
                let depth_body = mix(mid_col, deep_col, smoothstep(0.25, 0.95, shallow_t));
                let shallow_tex = texture_detail
                    * mix(vec3<f32>(0.45, 0.85, 0.90), vec3<f32>(0.90, 0.98, 1.0), beer_absorb)
                    * select(0.78, 1.0, is_horizontal);
                var water_base = mix(shallow_tex, depth_body * (0.20 + texture_detail * 1.38), smoothstep(0.18, 0.92, shallow_t));

                // Subtle sunlit wave-crest subsurface scatter (attenuated on vertical waterfall faces so backlighting never washes them white)
                let sun_strength = sun_dir_and_factor.w;
                if (sun_strength > 0.05) {
                    let sun_dir_n = normalize(sun_dir_and_factor.xyz);
                    let back_s = pow(max(dot(view_dir, sun_dir_n), 0.0), 3.0);
                    let crest_s = clamp(1.0 - crisp_normal.y, 0.0, 0.35) * 2.5;
                    let vert_sss_atten = select(0.22, 1.0, is_horizontal);
                    let sss_glow = vec3<f32>(0.05, 0.34, 0.36) * biome_hue
                        * (0.14 + back_s * 0.45 + crest_s * 0.35)
                        * sun_strength
                        * (1.0 - shallow_t * 0.45)
                        * vert_sss_atten;
                    water_base += sss_glow;
                }

                // Crisper shallow seabed caustics shimmer
                if (depth_dist < 5.0 && sun_strength > 0.05) {
                    let shallow_fade = smoothstep(5.0, 0.45, depth_dist) * smoothstep(0.08, 0.50, depth_dist);
                    let caustic_val = calculate_caustics(vertex_output.world_position.xz, time);
                    let caustic_tint = vec3<f32>(0.68, 0.95, 1.04) * (0.13 * caustic_val * shallow_fade * sun_strength);
                    water_base += caustic_tint;
                }

                // Physical Schlick Fresnel for water (IOR 1.333 -> F0 = 0.02, kills milky plastic film!)
                let n_dot_v = max(dot(crisp_normal, -view_dir), 0.0);
                let one_minus = 1.0 - n_dot_v;
                let fresnel5 = one_minus * one_minus * one_minus * one_minus * one_minus;
                let phys_fresnel = 0.02 + 0.98 * fresnel5;
                var water_alpha = select(
                    water_alpha_base,
                    mix(water_alpha_base, 0.95, phys_fresnel * 0.62),
                    is_horizontal
                );

                // Varied animated 16x16 pixel-art shoreline & waterfall foam harmonized with time of day
                var foam: f32 = 0.0;
                if (orig_normal.y > 0.99) {
                    let top_surface_mask = clamp((fract(vertex_output.world_position.y) - 0.68) * 10.0, 0.0, 1.0);
                    let shore_d = max(-y_pos_dif, 0.0);
                    let foam_xz = floor(vertex_output.world_position.xz * 16.0) / 16.0;
                    // Slow macro variation so some bank stretches have rich foam clusters and others break up cleanly
                    let macro_n = simplex_noise2(ROT_FOAM_1 * foam_xz * 0.55 + vec2<f32>(time * 0.05, -time * 0.04)) * 0.5 + 0.5;
                    let foam_noise = organic_foam_noise(foam_xz * 1.15, time * 0.85);
                    let fine_noise = organic_foam_noise(foam_xz * 2.4 + vec2<f32>(5.3, 1.7), -time * 0.55);
                    // Animated lapping wave breathing in and out from the bank
                    let lap_wave = sin(shore_d * 11.5 - time * 1.85 + macro_n * 5.0) * 0.5 + 0.5;
                    // Layer 1: Irregular broken pixel-art contact clusters (no constant floor, so gaps open naturally!)
                    let contact_reach = 0.08 + macro_n * 0.24 + lap_wave * 0.08;
                    let contact_falloff = clamp(1.0 - shore_d / max(contact_reach, 0.05), 0.0, 1.0);
                    let cluster_signal = contact_falloff * (foam_noise * 0.78 + fine_noise * 0.42);
                    let contact_core = smoothstep(0.38, 0.50, cluster_signal) * 0.82;
                    let contact_rim = smoothstep(0.24, 0.36, cluster_signal) * 0.38;
                    // Layer 2: Delicate detached pixel flecks riding the outer lapping ripple (0.14..0.52m)
                    let outer_band = smoothstep(0.08, 0.18, shore_d) * (1.0 - smoothstep(0.36, 0.56, shore_d));
                    let outer_flecks = smoothstep(0.58, 0.70, lap_wave * fine_noise * 1.35 * outer_band) * 0.48;
                    foam = clamp(max(max(contact_core, contact_rim), outer_flecks) * top_surface_mask, 0.0, 0.85);
                } else if (!is_horizontal) {
                    let horiz_coord = floor((vertex_output.world_position.x + vertex_output.world_position.z) * 16.0) / 16.0;
                    let vert_coord = floor((vertex_output.world_position.y + time * 2.4) * 16.0) / 16.0;
                    let stream_noise = organic_foam_noise(vec2<f32>(horiz_coord * 2.2, vert_coord * 1.35), time);
                    let streak = smoothstep(0.58, 0.70, stream_noise) * 0.24;
                    foam = streak;
                }
                let day_foam = mix(vec3<f32>(0.42, 0.50, 0.66), vec3<f32>(0.94, 0.97, 1.0), clamp(sun_strength, 0.0, 1.0));
                let foam_core_color = mix(day_foam, sky_sunset_color.rgb * 0.78 + vec3<f32>(0.24), clamp(sky_sunset_color.a * 0.55, 0.0, 0.55));
                let foam_aqua_tint = foam_core_color * vec3<f32>(0.76, 0.94, 0.96);
                let foam_color = mix(foam_aqua_tint, foam_core_color, smoothstep(0.32, 0.72, foam));
                water_base = mix(water_base, foam_color, foam);
                water_alpha = mix(water_alpha, 0.92, foam);

                if (water_rain_glint > 0.001) {
                    water_base = mix(water_base, vec3<f32>(0.84, 0.92, 0.98), water_rain_glint * 0.28);
                    water_alpha = max(water_alpha, water_rain_glint * 0.40);
                }

                // Interactive pixel-art swimming / wake ripples stamped into `water_ripples`
                if (orig_normal.y > 0.95) {
                    let r_px = floor(vertex_output.world_position.xz * 16.0) / 16.0;
                    var wake_ring: f32 = 0.0;
                    for (var ri: i32 = 0; ri < 8; ri = ri + 1) {
                        let slot = water_ripples[ri];
                        if (slot.w > 0.001) {
                            let age = time - slot.w;
                            if (age > 0.0 && age < 2.2 && abs(vertex_output.world_position.y - slot.y) < 0.75) {
                                let d = length(r_px - slot.xz);
                                let rad1 = 0.22 + age * 1.45;
                                let rad2 = max(rad1 - 0.34, 0.0);
                                let fade = 1.0 - age / 2.2;
                                let fade2 = fade * fade;
                                let ring1 = smoothstep(0.11, 0.02, abs(d - rad1));
                                let ring2 = smoothstep(0.09, 0.02, abs(d - rad2)) * 0.55;
                                wake_ring = max(wake_ring, (ring1 + ring2) * fade2);
                            }
                        }
                    }
                    if (wake_ring > 0.01) {
                        water_base = mix(water_base, vec3<f32>(0.86, 0.96, 1.0), clamp(wake_ring * 0.65, 0.0, 0.68));
                        water_alpha = max(water_alpha, wake_ring * 0.55);
                    }
                }

                let refl_dir = reflect(view_dir, crisp_normal);
                water_sky_refl_col = sample_water_sky_reflection(refl_dir);
                // Crisp pinpoint diamond sun glints on organic wavelets (replaces wide waxy smear)
                if (sun_strength > 0.05 && sky_up_color.a < 0.85) {
                    let r_dot_s = max(dot(normalize(refl_dir), normalize(sun_dir_and_factor.xyz)), 0.0);
                    let sparkle = pow(r_dot_s, 220.0) * 2.4 * sun_strength * (1.0 - sky_up_color.a * 0.85);
                    let glint_tint = mix(vec3<f32>(1.0, 0.94, 0.78), sky_sunset_color.rgb, clamp(sky_sunset_color.a * 0.65, 0.0, 0.65));
                    water_sky_refl_col += glint_tint * sparkle;
                }
                let ssr = trace_water_ssr(vertex_output.world_position.xyz, refl_dir, vertex_output.position.xy);
                if (ssr.a > 0.001) {
                    water_sky_refl_col = mix(water_sky_refl_col, ssr.rgb, ssr.a * 0.90);
                }
                water_fresnel_refl = select(
                    clamp(phys_fresnel * 0.24, 0.01, 0.16),
                    clamp(phys_fresnel * 0.80, 0.02, 0.70),
                    is_horizontal
                ) * (1.0 - foam * 0.88);

                final_color = water_base;
                final_alpha = clamp(water_alpha, 0.0, 0.96);
                pbr_input.material.perceptual_roughness = select(
                    mix(0.28, 0.56, foam),
                    mix(0.14, 0.48, foam),
                    is_horizontal
                );
                pbr_input.material.reflectance = select(vec3<f32>(0.22), vec3<f32>(0.35), is_horizontal);
            } else {
                // Discard vertical waterfall backfaces so 1-block columns never double-stack milky white
                if (!is_horizontal) {
                    discard;
                }
                // Looking up at water surface from underwater (100% preserved)
                var water_alpha = 0.42;
                var water_base = base_pixel_color * 1.35;
                pbr_input.N = -wave_normal;
                pbr_input.world_normal = -wave_normal;
                if (water_rain_glint > 0.001) {
                    water_base = mix(water_base, vec3<f32>(0.86, 0.94, 1.00), water_rain_glint * 0.42);
                    water_alpha = max(water_alpha, 0.56);
                }
                final_color = water_base;
                final_alpha = clamp(water_alpha, 0.0, 0.98);
                pbr_input.material.perceptual_roughness = 0.05;
                pbr_input.material.reflectance = vec3<f32>(0.85);
            }
        }
    } else if (surface_type > 5.5) {
        // --- 6 / 7 / 8 / 9. Connected Glass (Clear, Stained, Tinted, White, Black) ---
        // Rendered with AlphaMode::Blend + centroid-sorted `glass`/`glass_colored` meshes and
        // multi-step transmission copies so panes refract cleanly through one another.
        let is_tinted_glass = surface_type > 6.5 && surface_type < 7.5;
        let is_white_glass = surface_type > 7.5 && surface_type < 8.5;
        let is_black_glass = surface_type > 8.5;
        if (tex_color.a >= 0.85) {
            // Opaque frame rim & silver bevel receive crisp PBR lighting + 3D Voxel GI.
            final_color = base_pixel_color;
            final_alpha = 1.0;
        } else {
            let g_world = vertex_output.world_position.xyz;
            let g_to_frag = g_world - view.world_position;
            let cam_dist = length(g_to_frag);
            let g_view_dir = normalize(g_to_frag);
            let n_dot_v = max(dot(wave_normal, -g_view_dir), 0.0);
            let om = 1.0 - n_dot_v;
            let fres = om * om * om * om;
            let refl_dir = reflect(g_view_dir, wave_normal);
            var glass_refl = sample_water_sky_reflection(refl_dir);
            let sun_strength = sun_dir_and_factor.w;
            if (sun_strength > 0.05 && sky_up_color.a < 0.85) {
                let r_dot_s = max(dot(normalize(refl_dir), normalize(sun_dir_and_factor.xyz)), 0.0);
                glass_refl += vec3<f32>(1.0, 0.96, 0.88) * (pow(r_dot_s, 140.0) * 1.4 * sun_strength);
            }
            let rain_glass = compute_glass_rain_streaks(g_world, orig_normal, time, sky_up_color.w);
            let is_clear_glass = tex_color.a < 0.25 && !is_tinted_glass && !is_white_glass && !is_black_glass;
            let refl_weight = select(
                clamp(0.05 + fres * 0.26, 0.0, 0.32),
                clamp(0.02 + fres * 0.18, 0.02, 0.22),
                is_clear_glass
            );

            if (sky_middle_color.a >= 0.5) {
                let screen_uv = (vertex_output.position.xy - view.viewport.xy) / view.viewport.zw;
                let coarse_cell = floor(g_world * 6.0);
                let fine_cell = floor(g_world * 16.0);
                let h_x = (water_hash(coarse_cell.xz + coarse_cell.y * 1.7) * 2.0 - 1.0) * 0.72
                    + (water_hash(fine_cell.xz + fine_cell.y * 3.1) * 2.0 - 1.0) * 0.28;
                let h_y = (water_hash(coarse_cell.zy + coarse_cell.x * 2.3 + vec2<f32>(7.1, 3.7)) * 2.0 - 1.0) * 0.72
                    + (water_hash(fine_cell.zy + fine_cell.x * 1.9 + vec2<f32>(11.3, 5.9)) * 2.0 - 1.0) * 0.28;
                let refract_fade = 1.0 - smoothstep(18.0, 48.0, cam_dist);
                let refract_scale = select(0.0052, 0.0068, tex_color.a < 0.25 && !is_tinted_glass && !is_white_glass && !is_black_glass);
                let refract_off = vec2<f32>(h_x, h_y) * (refract_scale * refract_fade)
                    + vec2<f32>(0.0, rain_glass.y * 0.011);
                let cand_uv = clamp(screen_uv + refract_off, vec2<f32>(0.002), vec2<f32>(0.998));
                var valid_uv = cand_uv;
                var behind_is_sky: bool = false;
@if(DEPTH_PREPASS) {
                let frag_view_z = position_world_to_view(g_world).z;
                let cand_fc = vec4<f32>(cand_uv * view.viewport.zw + view.viewport.xy, 0.0, 0.0);
                let cand_ndc = prepass_utils::prepass_depth(cand_fc, 0u);
                if (cand_ndc <= 0.00001) {
                    behind_is_sky = true;
                } else {
                    let cand_view_z = depth_ndc_to_view_z(cand_ndc);
                    // Prevent foreground silhouettes from bleeding into refracted glass
                    if (cand_view_z > frag_view_z + 0.05) {
                        valid_uv = screen_uv;
                    }
                }
}
                let raw_scene = textureSampleLevel(view_transmission_texture, view_transmission_sampler, valid_uv, 0.0).rgb;
                var scene_rgb = raw_scene;
                if (behind_is_sky) {
                    let c_behind = sample_reflected_clouds(g_view_dir, time);
                    if (c_behind.a > 0.005) {
                        scene_rgb = mix(scene_rgb, c_behind.rgb, c_behind.a * 0.65);
                    }
                }
                let glass_light = vec3<f32>(clamp(0.14 + sun_strength * 0.88, 0.14, 1.04));
                var transmitted: vec3<f32>;
                var out_glass_alpha: f32;
                if (is_tinted_glass) {
                    // Heavy smoked obsidian light-blocking (~90% absorption).
                    transmitted = scene_rgb * 0.03 + base_pixel_color * glass_light * 0.05;
                    glass_refl *= 0.32;
                    out_glass_alpha = 0.91;
                } else if (is_white_glass) {
                    transmitted = mix(scene_rgb, vec3<f32>(0.96, 0.98, 1.0) * glass_light, 0.20) + base_pixel_color * glass_light * 0.03;
                    out_glass_alpha = 0.56;
                } else if (is_black_glass) {
                    transmitted = scene_rgb * 0.22 + base_pixel_color * glass_light * 0.08;
                    glass_refl *= 0.60;
                    out_glass_alpha = 0.72;
                } else if (tex_color.a >= 0.25) {
                    let max_c = max(max(base_pixel_color.r, base_pixel_color.g), max(base_pixel_color.b, 0.01));
                    let hue = base_pixel_color / max_c;
                    transmitted = mix(scene_rgb, scene_rgb * hue, 0.76) * 0.84 + base_pixel_color * glass_light * 0.20;
                    out_glass_alpha = 0.68;
                } else {
                    transmitted = mix(scene_rgb, base_pixel_color * glass_light, tex_color.a * 0.18);
                    out_glass_alpha = clamp(0.76 + fres * 0.14 + rain_glass.x * 0.12, 0.76, 0.94);
                }
                final_color = mix(transmitted, glass_refl, refl_weight)
                    + vec3<f32>(0.86, 0.94, 1.0) * glass_light * (rain_glass.x * 0.30);
                final_alpha = out_glass_alpha;
                glass_direct_composite = true;
                skip_pbr_lighting = true;
            } else {
                let fallback_alpha = select(
                    select(
                        select(
                            clamp(tex_color.a + fres * 0.18 + rain_glass.x * 0.16, tex_color.a, 0.88),
                            0.62,
                            is_black_glass
                        ),
                        0.32,
                        is_white_glass
                    ),
                    0.90,
                    is_tinted_glass
                );
                final_color = mix(base_pixel_color, glass_refl, refl_weight) + vec3<f32>(0.86, 0.94, 1.0) * (rain_glass.x * 0.30);
                final_alpha = fallback_alpha;
                water_sky_refl_col = glass_refl;
                water_fresnel_refl = refl_weight * 0.5;
            }
        }
    } else if (surface_type > 4.5) {
        // --- 5. Viscous Translucent Gel (Slimes) ---
        // High viscous opacity (93%) so it looks like dense slime rather than glass
        final_color = base_pixel_color * 1.10;
        final_alpha = 0.93;
    } else if (surface_type > 1.5) {
        // --- 2. Generic Fluid (Lava, CoreMagma, Molten, Acid, Tar, Blood, Sludge, Ooze) ---
        let fluid_rain_glint = select(
            0.0,
            compute_fluid_rain_ripple(vertex_output.world_position.xz, time, sky_up_color.w),
            orig_normal.y > 0.95
        );
        if (!is_front) {
            // Looking up from inside non-water liquids: flip normal downward & ensure clear texture visibility
            // even in dark/non-emissive liquids (Blood, Ooze, Sludge, Tar) and less transparent Acid
            pbr_input.N = -orig_normal;
            pbr_input.world_normal = -orig_normal;
            final_color = base_pixel_color * 1.30;
            final_alpha = 0.84;
            if (fluid_rain_glint > 0.001) {
                final_color = mix(final_color, final_color * 1.55 + vec3<f32>(0.18), fluid_rain_glint * 0.35);
            }
        } else {
            final_color = base_pixel_color;
            if (fluid_rain_glint > 0.001) {
                final_color = mix(final_color, final_color * 1.45 + vec3<f32>(0.20), fluid_rain_glint * 0.30);
            }
            final_alpha = max(tex_color.a, 0.92);
        }
    } else {
        // --- 0. Solid Transparent (FrostIce): Thick Frosted Glacial Refraction + Visible Traced Reflections ---
        if (!is_front) {
            discard;
        }
        let i_world = vertex_output.world_position.xyz;
        let i_to_frag = i_world - view.world_position;
        let cam_dist = length(i_to_frag);
        let i_view_dir = normalize(i_to_frag);
        let ice_cell = floor(i_world * 8.0);
        let facet_dx = (water_hash(ice_cell.xz + ice_cell.y * 2.1) * 2.0 - 1.0) * 0.055;
        let facet_dz = (water_hash(ice_cell.zy + ice_cell.x * 1.7 + vec2<f32>(5.3, 9.1)) * 2.0 - 1.0) * 0.055;
        let ice_normal = normalize(wave_normal + vec3<f32>(facet_dx, 0.0, facet_dz));
        let n_dot_v = max(dot(ice_normal, -i_view_dir), 0.0);
        let om = 1.0 - n_dot_v;
        let fres4 = om * om * om * om;
        let refl_dir = reflect(i_view_dir, ice_normal);

        var ice_refl = sample_water_sky_reflection(refl_dir);
        let sun_strength = sun_dir_and_factor.w;
        if (sun_strength > 0.05 && sky_up_color.a < 0.85) {
            let r_dot_s = max(dot(normalize(refl_dir), normalize(sun_dir_and_factor.xyz)), 0.0);
            ice_refl += vec3<f32>(0.92, 0.97, 1.0) * (pow(r_dot_s, 120.0) * 1.9 * sun_strength);
        }
        let ssr = trace_water_ssr(i_world, refl_dir, vertex_output.position.xy);
        if (ssr.a > 0.001) {
            ice_refl = mix(ice_refl, ssr.rgb, ssr.a * 0.92);
        }
        let ice_refl_w = clamp(0.18 + fres4 * 0.54, 0.18, 0.72);

        if (sky_middle_color.a >= 0.5) {
            let screen_uv = (vertex_output.position.xy - view.viewport.xy) / view.viewport.zw;
            let coarse_cell = floor(i_world * 3.5);
            let mid_cell = floor(i_world * 8.0);
            let hx = (water_hash(coarse_cell.xz + coarse_cell.y * 1.9) * 2.0 - 1.0) * 0.68
                + (water_hash(mid_cell.xz + mid_cell.y * 3.3) * 2.0 - 1.0) * 0.32;
            let hy = (water_hash(coarse_cell.zy + coarse_cell.x * 2.5 + vec2<f32>(3.7, 11.3)) * 2.0 - 1.0) * 0.68
                + (water_hash(mid_cell.zy + mid_cell.x * 2.1 + vec2<f32>(13.1, 6.7)) * 2.0 - 1.0) * 0.32;
            let refract_fade = 1.0 - smoothstep(22.0, 56.0, cam_dist);
            let refract_off = vec2<f32>(hx, hy) * (0.014 * refract_fade);
            let cand_uv = clamp(screen_uv + refract_off, vec2<f32>(0.002), vec2<f32>(0.998));
            var valid_uv = cand_uv;
            var ice_thick: f32 = 2.5;
@if(DEPTH_PREPASS) {
            let frag_view_z = position_world_to_view(i_world).z;
            let bg_fc = vec4<f32>(screen_uv * view.viewport.zw + view.viewport.xy, 0.0, 0.0);
            let bg_ndc = prepass_utils::prepass_depth(bg_fc, 0u);
            if (bg_ndc > 0.00001) {
                let bg_view_z = depth_ndc_to_view_z(bg_ndc);
                ice_thick = clamp(frag_view_z - bg_view_z, 0.4, 8.0);
            }
            let cand_fc = vec4<f32>(cand_uv * view.viewport.zw + view.viewport.xy, 0.0, 0.0);
            let cand_ndc = prepass_utils::prepass_depth(cand_fc, 0u);
            if (cand_ndc > 0.00001 && depth_ndc_to_view_z(cand_ndc) > frag_view_z + 0.05) {
                valid_uv = screen_uv;
            }
}
            let refracted_scene = textureSampleLevel(view_transmission_texture, view_transmission_sampler, valid_uv, 0.0).rgb;
            let frost_t = clamp(0.42 + (1.0 - exp(-ice_thick * 0.62)) * 0.48, 0.42, 0.90);
            let depth_t = 1.0 - exp(-ice_thick * 0.45);
            let day_scale = clamp(0.28 + max(sun_strength, 0.0) * 0.80, 0.28, 1.08);
            let shallow_ice = vec3<f32>(0.56, 0.84, 0.96);
            let deep_ice = vec3<f32>(0.22, 0.52, 0.76);
            let vein_px = floor(i_world * 16.0);
            let vein_streak = smoothstep(0.76, 0.92, water_hash(vec2<f32>(vein_px.x + vein_px.y * 0.7, vein_px.z - vein_px.y * 0.5))) * 0.16;
            var glacial_frost_col = mix(shallow_ice, deep_ice, depth_t) * mix(vec3<f32>(0.72), base_pixel_color * 1.18, 0.58) * day_scale;
            glacial_frost_col += vec3<f32>(0.78, 0.93, 1.0) * vein_streak * day_scale;
            let ice_body = mix(refracted_scene * vec3<f32>(0.84, 0.94, 1.0), glacial_frost_col, frost_t);
            final_color = mix(ice_body, ice_refl, ice_refl_w);
            final_alpha = clamp(0.76 + frost_t * 0.22, 0.76, 0.98);
            skip_pbr_lighting = true;
        } else {
            final_color = mix(base_pixel_color, ice_refl, ice_refl_w * 0.65);
            final_alpha = max(tex_color.a, 0.74);
            water_sky_refl_col = ice_refl;
            water_fresnel_refl = ice_refl_w * 0.5;
        }
    }

    pbr_input.material.base_color = vec4<f32>(final_color, final_alpha);

    // 5. Final Lighting Evaluation
    var out: FragmentOutput;
    if (skip_pbr_lighting) {
        // Refracted glass & frosted ice already composite the lit transmission buffer; skip double PBR darkening.
        out.color = vec4<f32>(final_color, final_alpha);
    } else if (is_emissive) {
        // Emissive light-emitting fluids (Lava, Core Magma, Molten) boosted into HDR bloom range (> 1.0)
        var lava_col = final_color * 2.2;

        // Procedural 16x16 pixelated hardened crusts floating slowly and rarely on LiquidLava only
        if (surface_type > 3.5 && surface_type < 4.5 && is_front && orig_normal.y > 0.95) {
            let px_pos = floor(vertex_output.world_position.xz * 16.0) / 16.0;
            let drift = vec2<f32>(time * 0.028, time * 0.016);
            let p_macro = ROT_FOAM_1 * (px_pos * 0.22) + drift;
            let n_island = simplex_noise2(p_macro) * 0.68
                + simplex_noise2(ROT_FOAM_2 * (px_pos * 0.52) + drift * 1.15) * 0.32;
            // Very slow emerge/sink lifecycle so crusts drift gently and occasionally melt back down
            let lifecycle = sin(time * 0.065 + simplex_noise2(px_pos * 0.08 + drift * 0.20) * 6.28) * 0.14;
            let crust_val = n_island + lifecycle;

            if (crust_val > 0.66) {
                // Fine pixelated magma-rock fissures inside the hardened crust (rock_magma palette)
                let crack_n = simplex_noise2(ROT_FOAM_2 * (px_pos * 1.55) + drift * 0.95);
                let grain_n = water_hash(floor(vertex_output.world_position.xz * 16.0));
                if (crust_val < 0.73) {
                    // Glowing crimson-red cooling rim around each crust island
                    lava_col = vec3<f32>(0.88, 0.10, 0.025) * (0.85 + grain_n * 0.30);
                } else if (crack_n > 0.42) {
                    // Hot magma fissures peeking through the cooled crust
                    lava_col = vec3<f32>(0.95, 0.22, 0.04) * (0.90 + grain_n * 0.25);
                } else {
                    // Dark volcanic basalt/magma crust (non-blooming dark charcoal)
                    let rock_shade = 0.022 + grain_n * 0.026;
                    lava_col = vec3<f32>(rock_shade * 1.35, rock_shade * 0.62, rock_shade * 0.58);
                }
            }
        }

        out.color = vec4<f32>(lava_col, final_alpha);
    } else {
        out.color = apply_pbr_lighting(pbr_input);
        if (water_fresnel_refl > 0.001) {
            out.color = vec4<f32>(mix(out.color.rgb, water_sky_refl_col, water_fresnel_refl), out.color.a);
        }
        // Ensure fluid undersides remain visibly textured when looking up (including water at dusk/night)
        if (!is_front) {
            if (surface_type > 1.5 && surface_type < 4.5) {
                out.color = vec4<f32>(max(out.color.rgb, final_color * 0.65), out.color.a);
            } else if (surface_type > 0.5 && surface_type < 1.5) {
                out.color = vec4<f32>(max(out.color.rgb, final_color * 0.30), out.color.a);
            }
        }
    }
    if (!skip_pbr_lighting) {
        out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    }
    out.color.a = final_alpha;

    // Raised Specular Highlight Ceiling for fluids / water (allows vibrant sun glints & HDR Bloom)
    if (surface_type > 0.5 && surface_type < 4.5) {
        let fluid_luma = dot(out.color.rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
        let max_fluid_luma: f32 = 3.20;
        if (fluid_luma > max_fluid_luma) {
            out.color = vec4<f32>(out.color.rgb * (max_fluid_luma / fluid_luma), out.color.a);
        }
    }

    // Volumetric Height Fog + Mie Sun-Inscattering (skipped on refracted glass which reads already-fogged scene)
    if (!glass_direct_composite && border_fog_color.a > 0.001) {
        let to_v = vertex_output.world_position.xyz - view.world_position;
        let v_dist = length(to_v);
        if (v_dist > 16.0) {
            let v_dir = to_v / v_dist;
            let sun_dir = normalize(sun_dir_and_factor.xyz);
            let sun_str = sun_dir_and_factor.w;
            let height_d = exp(-max(vertex_output.world_position.y - 12.0, 0.0) * 0.032);
            let sunset_boost = 1.0 + smoothstep(0.45, 0.04, sun_dir.y) * sun_str * 0.85;
            let vfog = (1.0 - exp(-v_dist * 0.0038 * height_d * sunset_boost))
                * smoothstep(16.0, 52.0, v_dist) * 0.52 * border_fog_color.a;
            let v_dot_s = max(dot(v_dir, sun_dir), 0.0);
            let mie_t = pow(v_dot_s, 4.0) * sun_str * 0.55;
            let haze_col = mix(border_fog_color.rgb, sky_sunset_color.rgb * 1.15, clamp(mie_t * sky_sunset_color.a, 0.0, 0.75));
            out.color = vec4<f32>(mix(out.color.rgb, haze_col, vfog), out.color.a);
        }
    }

    // Independent Chunk Border Fog: fast squared-distance reject skips sqrt/smoothstep on ~85% of pixels
    if (!glass_direct_composite && border_fog_color.a > 0.001) {
        let dxz = vertex_output.world_position.xz - view.world_position.xz;
        let d2 = dot(dxz, dxz);
        if (d2 > border_fog_range.z) {
            let bf = smoothstep(border_fog_range.x, border_fog_range.y, sqrt(d2));
            let bf_curve = bf * bf * border_fog_color.a;
            out.color = vec4<f32>(mix(out.color.rgb, border_fog_color.rgb, bf_curve), out.color.a);
        }
    }

    return out;
}
