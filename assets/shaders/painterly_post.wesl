import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct PainterlyParams {
    /// x = enabled_strength [0.0 or 1.0], y = fov_scale (tan(fov/2)), z = camera_near, w = menu_blur_active [0|1]
    params: vec4<f32>,
    /// x = radius_scale, y = edge_crispness, z = sky_depth_cutoff, w = reserved
    tuning: vec4<f32>,
};

// ==============================================================================
// Shared Helpers (Depth, Perceptual HDR Compression)
// ==============================================================================

fn linear_depth_m(raw_depth: f32, camera_near: f32) -> f32 {
    if (raw_depth <= 0.00001) {
        return 10000.0;
    }
    return camera_near / raw_depth;
}

// Perceptual gamma-compressed HDR space keeps Kuwahara variance balanced between
// dark shadows and bright highlights so shadows never swallow bright detail.
fn perceptual_color(c: vec3<f32>) -> vec3<f32> {
    let pos = max(c, vec3<f32>(0.0));
    let m = max(max(pos.r, pos.g), pos.b);
    return sqrt(pos / (1.0 + m));
}

fn luma_rec709(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

// ==============================================================================
// Pass 1: Depth-Gated Structure Tensor (Half Resolution)
// Computes local Sobel gradient tensors without letting sky bleed into edges.
// ==============================================================================

@group(0) @binding(0) var tensor_color_texture: texture_2d<f32>;
@group(0) @binding(1) var tensor_color_sampler: sampler;
@if(MULTISAMPLED)
@group(0) @binding(2) var tensor_depth_texture: texture_depth_multisampled_2d;
@else
@group(0) @binding(2) var tensor_depth_texture: texture_depth_2d;
@group(0) @binding(3) var<uniform> tensor_params: PainterlyParams;

fn load_tensor_depth(px: vec2<i32>, dims_max: vec2<i32>, camera_near: f32) -> f32 {
    let c = clamp(px, vec2<i32>(0), dims_max);
    return linear_depth_m(textureLoad(tensor_depth_texture, c, 0), camera_near);
}

fn sample_gated_luma(
    px: vec2<i32>,
    dims: vec2<f32>,
    dims_max: vec2<i32>,
    camera_near: f32,
    sky_cutoff: f32,
    center_dist: f32,
    center_luma: f32,
) -> f32 {
    let d = load_tensor_depth(px, dims_max, camera_near);
    if (d > sky_cutoff) {
        return center_luma;
    }
    let thresh = max(0.85, center_dist * 0.16);
    if (abs(d - center_dist) > thresh) {
        return center_luma;
    }
    let uv = (vec2<f32>(clamp(px, vec2<i32>(0), dims_max)) + 0.5) / dims;
    let c = perceptual_color(textureSampleLevel(tensor_color_texture, tensor_color_sampler, uv, 0.0).rgb);
    return luma_rec709(c);
}

@fragment
fn fragment_structure_tensor(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let camera_near = tensor_params.params.z;
    let sky_cutoff = tensor_params.tuning.z;

    let dims_u = textureDimensions(tensor_color_texture);
    let dims = vec2<f32>(dims_u);
    let dims_max = vec2<i32>(dims_u) - vec2<i32>(1);
    let p = clamp(vec2<i32>(floor(in.uv * dims)), vec2<i32>(0), dims_max);

    let center_dist = load_tensor_depth(p, dims_max, camera_near);
    if (center_dist > sky_cutoff) {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    let c_uv = (vec2<f32>(p) + 0.5) / dims;
    let center_luma = luma_rec709(
        perceptual_color(textureSampleLevel(tensor_color_texture, tensor_color_sampler, c_uv, 0.0).rgb)
    );

    let tl = sample_gated_luma(p + vec2<i32>(-1, -1), dims, dims_max, camera_near, sky_cutoff, center_dist, center_luma);
    let tc = sample_gated_luma(p + vec2<i32>( 0, -1), dims, dims_max, camera_near, sky_cutoff, center_dist, center_luma);
    let tr = sample_gated_luma(p + vec2<i32>( 1, -1), dims, dims_max, camera_near, sky_cutoff, center_dist, center_luma);
    let ml = sample_gated_luma(p + vec2<i32>(-1,  0), dims, dims_max, camera_near, sky_cutoff, center_dist, center_luma);
    let mr = sample_gated_luma(p + vec2<i32>( 1,  0), dims, dims_max, camera_near, sky_cutoff, center_dist, center_luma);
    let bl = sample_gated_luma(p + vec2<i32>(-1,  1), dims, dims_max, camera_near, sky_cutoff, center_dist, center_luma);
    let bc = sample_gated_luma(p + vec2<i32>( 0,  1), dims, dims_max, camera_near, sky_cutoff, center_dist, center_luma);
    let br = sample_gated_luma(p + vec2<i32>( 1,  1), dims, dims_max, camera_near, sky_cutoff, center_dist, center_luma);

    let gx = (tr + 2.0 * mr + br - tl - 2.0 * ml - bl) * 0.25;
    let gy = (bl + 2.0 * bc + br - tl - 2.0 * tc - tr) * 0.25;

    return vec4<f32>(gx * gx, gx * gy, gy * gy, 1.0);
}

// ==============================================================================
// Pass 2: 5x5 Gaussian Structure Tensor Smoothing (Half Resolution)
// Smooths gradient orientations across ~10x10 full-res pixels for flowing curved
// brushstrokes, skipping sky pixels so silhouettes never warp.
// ==============================================================================

@group(0) @binding(0) var blur_tensor_texture: texture_2d<f32>;
@group(0) @binding(1) var blur_tensor_sampler: sampler;

@fragment
fn fragment_tensor_blur(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let dims_u = textureDimensions(blur_tensor_texture);
    let inv_dims = 1.0 / vec2<f32>(dims_u);

    let k = array<f32, 5>(1.0, 4.0, 6.0, 4.0, 1.0);
    var acc = vec3<f32>(0.0);
    var w_sum = 0.0;

    for (var y: i32 = -2; y <= 2; y = y + 1) {
        let wy = k[y + 2];
        for (var x: i32 = -2; x <= 2; x = x + 1) {
            let uv = clamp(
                in.uv + vec2<f32>(f32(x), f32(y)) * inv_dims,
                vec2<f32>(0.001),
                vec2<f32>(0.999)
            );
            let t = textureSampleLevel(blur_tensor_texture, blur_tensor_sampler, uv, 0.0);
            if (t.w > 0.1) {
                let w = wy * k[x + 2] * t.w;
                acc += t.xyz * w;
                w_sum += w;
            }
        }
    }

    if (w_sum < 0.001) {
        return vec4<f32>(0.0, 0.0, 0.0, 0.0);
    }

    return vec4<f32>(acc / w_sum, 1.0);
}

// ==============================================================================
// Pass 3: Depth-Aware Anisotropic 8-Sector Generalized Kuwahara Filter
// Strictly protects sky/clouds/aurora/rainbow, handles Zoom FOV via apparent
// distance, guards atan2 against flat-texel NaNs, and stays deterministic under
// Pause / Inventory DepthOfField.
// ==============================================================================

@group(0) @binding(0) var main_texture: texture_2d<f32>;
@group(0) @binding(1) var main_sampler: sampler;
@if(MULTISAMPLED)
@group(0) @binding(2) var depth_texture: texture_depth_multisampled_2d;
@else
@group(0) @binding(2) var depth_texture: texture_depth_2d;
@group(0) @binding(3) var tensor_texture: texture_2d<f32>;
@group(0) @binding(4) var tensor_sampler: sampler;
@group(0) @binding(5) var<uniform> p_settings: PainterlyParams;

fn load_depth_m(px: vec2<i32>, dims_max: vec2<i32>, camera_near: f32) -> f32 {
    let c = clamp(px, vec2<i32>(0), dims_max);
    return linear_depth_m(textureLoad(depth_texture, c, 0), camera_near);
}

@fragment
fn fragment_painterly(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let strength = p_settings.params.x;
    let fov_scale = p_settings.params.y;
    let camera_near = p_settings.params.z;
    let menu_blur_active = p_settings.params.w;
    let radius_scale = p_settings.tuning.x;
    let edge_crispness = p_settings.tuning.y;
    let sky_cutoff = p_settings.tuning.z;

    let center_hdr = textureSampleLevel(main_texture, main_sampler, in.uv, 0.0);
    if (strength <= 0.001) {
        return center_hdr;
    }

    let dims_u = textureDimensions(main_texture);
    let dims = vec2<f32>(dims_u);
    let inv_dims = 1.0 / dims;
    let dims_max = vec2<i32>(dims_u) - vec2<i32>(1);
    let center_px = clamp(vec2<i32>(floor(in.position.xy)), vec2<i32>(0), dims_max);

    let center_dist = load_depth_m(center_px, dims_max, camera_near);
    // Strict sky protection (uses physical depth): sky, clouds, rainbow, aurora stay 100% crisp.
    if (center_dist > sky_cutoff) {
        return center_hdr;
    }

    // Apparent distance scales with tan(fov/2) so zooming in (Key C) keeps brushstrokes identical
    // to walking closer instead of letting the effect vanish on zoomed-in distant scenery.
    let apparent_dist = center_dist * fov_scale;

    // Read smoothed structure tensor & extract contour tangent with strict atan2(0,0) guard
    // (DX12 returns NaN for atan2(0.0, 0.0) on flat 16x16 texel interiors!).
    let st = textureSampleLevel(tensor_texture, tensor_sampler, in.uv, 0.0);
    let e = st.x;
    let f = st.y;
    let g = st.z;

    let disc = sqrt(max((e - g) * (e - g) + 4.0 * f * f, 0.0));
    let lambda1 = 0.5 * (e + g + disc);
    let lambda2 = 0.5 * (e + g - disc);
    let aniso = select(
        0.0,
        clamp((lambda1 - lambda2) / (lambda1 + lambda2 + 0.00025), 0.0, 1.0),
        st.w > 0.1
    );

    let tensor_mag = abs(e - g) + abs(2.0 * f);
    let grad_angle = select(0.0, 0.5 * atan2(2.0 * f, e - g), tensor_mag > 0.000001);
    let tangent = vec2<f32>(-sin(grad_angle), cos(grad_angle));
    let normal_dir = vec2<f32>(cos(grad_angle), sin(grad_angle));

    // Refined apparent-distance brush radius:
    // Near (<= 5m): 6.2px (creamy gouache rounding of hard 16x16 corners)
    // Mid (~28m): 3.8px (expressive flowing brushstrokes)
    // Far (>= 110m): 1.75px (crisp detail brush; zooming in drops apparent_dist automatically!)
    let res_scale = clamp(dims.y / 1080.0, 0.55, 2.0);
    let dist_near = smoothstep(5.0, 32.0, apparent_dist);
    let dist_far = smoothstep(28.0, 110.0, apparent_dist);
    let r_base = mix(mix(6.2, 3.8, dist_near), 1.75, dist_far);
    let radius = r_base * res_scale * radius_scale;

    // Elliptical brushstroke footprint aligned along smoothed contour tangent
    let axis_a = radius * (1.0 + 0.65 * aniso);
    let axis_b = max(1.05, radius / (1.0 + 0.55 * aniso));

    // 8-sector overlapping polar-ring accumulators in perceptual gamma-compressed HDR space
    var mean_p: array<vec3<f32>, 8>;
    var sq_p: array<vec3<f32>, 8>;
    var mean_hdr: array<vec3<f32>, 8>;
    var w_sum: array<f32, 8>;

    let center_p = perceptual_color(center_hdr.rgb);
    let center_sq = center_p * center_p;
    for (var s: i32 = 0; s < 8; s = s + 1) {
        mean_p[s] = center_p * 0.35;
        sq_p[s] = center_sq * 0.35;
        mean_hdr[s] = center_hdr.rgb * 0.35;
        w_sum[s] = 0.35;
    }

    var total_hdr = center_hdr.rgb * 0.35;
    var total_w = 0.35;

    let cos_lut = array<f32, 8>(
        1.0, 0.70710678, 0.0, -0.70710678,
        -1.0, -0.70710678, 0.0, 0.70710678
    );
    let sin_lut = array<f32, 8>(
        0.0, 0.70710678, 1.0, 0.70710678,
        0.0, -0.70710678, -1.0, -0.70710678
    );
    // 4-ring polar kernel (32 taps constant) for smooth, gap-free coverage up close
    let ring_r = array<f32, 4>(0.28, 0.52, 0.76, 1.00);
    let ring_w = array<f32, 4>(1.00, 0.90, 0.74, 0.56);

    // Physical-depth bilateral gate keeps tree/ground/mountain silhouettes razor-clean
    let depth_thresh = max(0.45, center_dist * 0.14);
    let depth_hi = depth_thresh * 1.45;
    let depth_lo = depth_thresh * 0.45;

    for (var ri: i32 = 0; ri < 4; ri = ri + 1) {
        let rn = ring_r[ri];
        let rw = ring_w[ri];
        for (var k: i32 = 0; k < 8; k = k + 1) {
            let px_off = tangent * (cos_lut[k] * rn * axis_a)
                + normal_dir * (sin_lut[k] * rn * axis_b);
            let s_px = clamp(center_px + vec2<i32>(round(px_off)), vec2<i32>(0), dims_max);
            let s_dist = load_depth_m(s_px, dims_max, camera_near);

            // Hard sky reject: sky color can NEVER bleed into foreground foliage or terrain edges.
            if (s_dist > sky_cutoff) {
                continue;
            }

            let depth_w = smoothstep(depth_hi, depth_lo, abs(s_dist - center_dist));
            if (depth_w < 0.01) {
                continue;
            }

            let s_uv = (vec2<f32>(s_px) + 0.5) * inv_dims;
            let c_hdr = textureSampleLevel(main_texture, main_sampler, s_uv, 0.0).rgb;
            let c_p = perceptual_color(c_hdr);
            let c_sq = c_p * c_p;

            let base_w = rw * depth_w;
            let w_center = base_w * 0.72;
            let w_side = base_w * 0.14;
            let k_prev = (k + 7) & 7;
            let k_next = (k + 1) & 7;

            mean_p[k] += c_p * w_center;
            sq_p[k] += c_sq * w_center;
            mean_hdr[k] += c_hdr * w_center;
            w_sum[k] += w_center;

            mean_p[k_prev] += c_p * w_side;
            sq_p[k_prev] += c_sq * w_side;
            mean_hdr[k_prev] += c_hdr * w_side;
            w_sum[k_prev] += w_side;

            mean_p[k_next] += c_p * w_side;
            sq_p[k_next] += c_sq * w_side;
            mean_hdr[k_next] += c_hdr * w_side;
            w_sum[k_next] += w_side;

            total_hdr += c_hdr * base_w;
            total_w += base_w;
        }
    }

    // Smooth generalized Kuwahara combination (bounded, zero NaN, zero temporal flicker)
    let var_floor = mix(0.0009, 0.005, menu_blur_active);
    let q_exp = mix(4.2, 2.2, menu_blur_active);

    var kuw_num = vec3<f32>(0.0);
    var kuw_den = 0.0;
    for (var s: i32 = 0; s < 8; s = s + 1) {
        let inv_ws = 1.0 / w_sum[s];
        let mp = mean_p[s] * inv_ws;
        let v = max(sq_p[s] * inv_ws - mp * mp, vec3<f32>(0.0));
        let sigma2 = v.r + v.g + v.b;
        let wk = 1.0 / pow(1.0 + sigma2 / var_floor, q_exp);
        kuw_num += (mean_hdr[s] * inv_ws) * wk;
        kuw_den += wk;
    }

    let kuw_hdr = kuw_num / max(kuw_den, 0.0001);
    let soft_hdr = total_hdr / max(total_w, 0.0001);

    // Firm gouache edge crispness (attenuated when menu DoF blur is active)
    let crisp_amt = edge_crispness * (1.0 - menu_blur_active) * (1.0 - 0.35 * dist_far);
    let edge_delta = clamp(
        kuw_hdr - soft_hdr,
        -kuw_hdr * 0.35,
        kuw_hdr * 0.35 + vec3<f32>(0.08)
    );
    var painted_hdr = max(kuw_hdr + edge_delta * crisp_amt, vec3<f32>(0.0));

    // Subtle gouache/Ghibli warm-sun / cool-shadow harmony & mild chroma lift
    let p_luma = luma_rec709(painted_hdr);
    let shadow_t = 1.0 - smoothstep(0.04, 0.30, p_luma);
    let high_t = smoothstep(0.18, 0.72, p_luma) * (1.0 - smoothstep(1.1, 2.5, p_luma));
    let tint = mix(vec3<f32>(1.0), vec3<f32>(0.90, 0.95, 1.10), shadow_t * 0.42)
        * mix(vec3<f32>(1.0), vec3<f32>(1.05, 1.01, 0.93), high_t * 0.38);
    painted_hdr = max(painted_hdr * tint, vec3<f32>(0.0));
    let t_luma = luma_rec709(painted_hdr);
    painted_hdr = max(mix(vec3<f32>(t_luma), painted_hdr, 1.06), vec3<f32>(0.0));

    // Apparent-distance blend: rich close & mid-range, clean and legible far away
    let dist_blend = mix(0.94, 0.58, smoothstep(45.0, 140.0, apparent_dist)) * strength;
    return vec4<f32>(mix(center_hdr.rgb, painted_hdr, dist_blend), center_hdr.a);
}
