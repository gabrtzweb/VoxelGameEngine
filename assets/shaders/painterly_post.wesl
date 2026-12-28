import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct PainterlyParams {
    /// x = enabled_strength [0.0 or 1.0], y = fov_scale (tan(fov/2)), z = camera_near, w = menu_blur_active [0|1]
    params: vec4<f32>,
    /// x = radius_scale, y = edge_crispness, z = sky_depth_cutoff, w = reserved
    tuning: vec4<f32>,
    /// xyz = camera forward unit vector, w = 0.0
    cam_forward: vec4<f32>,
    /// xyz = camera right vector scaled by tan(fov/2) * aspect_ratio, w = 0.0
    cam_right: vec4<f32>,
    /// xyz = camera up vector scaled by tan(fov/2), w = 0.0
    cam_up: vec4<f32>,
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

fn sky_hash21(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn sky_noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(sky_hash21(i + vec2<f32>(0.0, 0.0)), sky_hash21(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(sky_hash21(i + vec2<f32>(0.0, 1.0)), sky_hash21(i + vec2<f32>(1.0, 1.0)), u.x),
        u.y
    );
}

// Subtle cold-press watercolor paper & fine linen cross-weave tooth (centered ~0.0)
fn paper_tooth(frag_xy: vec2<f32>, res_scale: f32) -> f32 {
    let p = frag_xy / max(res_scale, 0.5);
    let cold_press = sky_noise2(p * 0.28) * 0.55
        + sky_noise2(p * 0.62 + vec2<f32>(17.3, 9.1)) * 0.25;
    let weave_h = sky_noise2(vec2<f32>(p.x * 0.16, p.y * 0.78) + vec2<f32>(4.2, 23.7));
    let weave_v = sky_noise2(vec2<f32>(p.x * 0.78, p.y * 0.16) + vec2<f32>(31.4, 5.9));
    let linen = (weave_h + weave_v) * 0.5;
    return (cold_press + linen * 0.20) - 0.5;
}

// ==============================================================================
// Pass 1: Domain-Tagged Depth-Gated Structure Tensor (Half Resolution)
// Encodes domain in alpha: +1.0 = world geometry/water, -1.0 = sky/clouds/celestials.
// Keeps sky and world gradients completely isolated so silhouettes never bleed.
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

fn sample_domain_luma(
    px: vec2<i32>,
    dims: vec2<f32>,
    dims_max: vec2<i32>,
    camera_near: f32,
    sky_cutoff: f32,
    is_sky: bool,
    center_dist: f32,
    center_luma: f32,
) -> f32 {
    let d = load_tensor_depth(px, dims_max, camera_near);
    let tap_is_sky = d > sky_cutoff;
    if (tap_is_sky != is_sky) {
        return center_luma;
    }
    if (!is_sky) {
        let thresh = max(0.85, center_dist * 0.16);
        if (abs(d - center_dist) > thresh) {
            return center_luma;
        }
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
    let is_sky = center_dist > sky_cutoff;

    let c_uv = (vec2<f32>(p) + 0.5) / dims;
    let center_luma = luma_rec709(
        perceptual_color(textureSampleLevel(tensor_color_texture, tensor_color_sampler, c_uv, 0.0).rgb)
    );

    let tl = sample_domain_luma(p + vec2<i32>(-1, -1), dims, dims_max, camera_near, sky_cutoff, is_sky, center_dist, center_luma);
    let tc = sample_domain_luma(p + vec2<i32>( 0, -1), dims, dims_max, camera_near, sky_cutoff, is_sky, center_dist, center_luma);
    let tr = sample_domain_luma(p + vec2<i32>( 1, -1), dims, dims_max, camera_near, sky_cutoff, is_sky, center_dist, center_luma);
    let ml = sample_domain_luma(p + vec2<i32>(-1,  0), dims, dims_max, camera_near, sky_cutoff, is_sky, center_dist, center_luma);
    let mr = sample_domain_luma(p + vec2<i32>( 1,  0), dims, dims_max, camera_near, sky_cutoff, is_sky, center_dist, center_luma);
    let bl = sample_domain_luma(p + vec2<i32>(-1,  1), dims, dims_max, camera_near, sky_cutoff, is_sky, center_dist, center_luma);
    let bc = sample_domain_luma(p + vec2<i32>( 0,  1), dims, dims_max, camera_near, sky_cutoff, is_sky, center_dist, center_luma);
    let br = sample_domain_luma(p + vec2<i32>( 1,  1), dims, dims_max, camera_near, sky_cutoff, is_sky, center_dist, center_luma);

    let gx = (tr + 2.0 * mr + br - tl - 2.0 * ml - bl) * 0.25;
    let gy = (bl + 2.0 * bc + br - tl - 2.0 * tc - tr) * 0.25;

    return vec4<f32>(gx * gx, gx * gy, gy * gy, select(1.0, -1.0, is_sky));
}

// ==============================================================================
// Pass 2a & 2b: Separable 9-tap Gaussian Tensor Smoothing (Half Resolution)
// Stride 1.5 half-res texels (~36x36 full-res smoothing footprint) for flowing,
// organic brush orientations across large close-up texels and clouds.
// Strictly isolates world (+1) and sky (-1) domains.
// ==============================================================================

@group(0) @binding(0) var blur_tensor_texture: texture_2d<f32>;
@group(0) @binding(1) var blur_tensor_sampler: sampler;

fn blur_tensor_1d(uv: vec2<f32>, axis: vec2<f32>) -> vec4<f32> {
    let dims_u = textureDimensions(blur_tensor_texture);
    let step_uv = axis * (1.5 / vec2<f32>(dims_u));

    let center = textureSampleLevel(blur_tensor_texture, blur_tensor_sampler, uv, 0.0);
    let is_sky = center.w < 0.0;

    let weights = array<f32, 9>(0.04, 0.08, 0.13, 0.17, 0.19, 0.17, 0.13, 0.08, 0.04);
    var acc = vec3<f32>(0.0);
    var w_sum = 0.0;

    for (var i: i32 = -4; i <= 4; i = i + 1) {
        let s_uv = clamp(uv + step_uv * f32(i), vec2<f32>(0.001), vec2<f32>(0.999));
        let t = textureSampleLevel(blur_tensor_texture, blur_tensor_sampler, s_uv, 0.0);
        let t_is_sky = t.w < 0.0;
        if (t_is_sky == is_sky && abs(t.w) > 0.1) {
            let w = weights[i + 4];
            acc += t.xyz * w;
            w_sum += w;
        }
    }

    let domain_tag = select(1.0, -1.0, is_sky);
    if (w_sum < 0.0001) {
        return vec4<f32>(0.0, 0.0, 0.0, domain_tag);
    }

    return vec4<f32>(acc / w_sum, domain_tag);
}

@fragment
fn fragment_tensor_blur_h(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    return blur_tensor_1d(in.uv, vec2<f32>(1.0, 0.0));
}

@fragment
fn fragment_tensor_blur_v(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    return blur_tensor_1d(in.uv, vec2<f32>(0.0, 1.0));
}

// ==============================================================================
// Pass 3: Full-Scene Depth-Aware Anisotropic Generalized Kuwahara Filter
// - World branch: texel-aware radius scales smoothly up close AND on Zoom (C),
//   with water naturally included and zero sky-to-tree bleeding.
// - Sky branch: paints voxel clouds/horizon/sun/moon into lush Ghibli gouache
//   without bleeding trees into sky or erasing crisp twinkling night stars.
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
    let res_scale = clamp(dims.y / 1080.0, 0.55, 2.0);

    let center_dist = load_depth_m(center_px, dims_max, camera_near);
    let is_sky = center_dist > sky_cutoff;
    let apparent_dist = max(center_dist * fov_scale, 0.25);

    // Read smoothed structure tensor & extract contour tangent with strict atan2(0,0) guard
    let st = textureSampleLevel(tensor_texture, tensor_sampler, in.uv, 0.0);
    let tensor_valid = abs(st.w) > 0.25 && ((st.w < 0.0) == is_sky);
    let e = st.x;
    let f = st.y;
    let g = st.z;

    let disc = sqrt(max((e - g) * (e - g) + 4.0 * f * f, 0.0));
    let lambda1 = 0.5 * (e + g + disc);
    let lambda2 = 0.5 * (e + g - disc);
    let aniso = select(
        0.0,
        clamp((lambda1 - lambda2) / (lambda1 + lambda2 + 0.00025), 0.0, 1.0),
        tensor_valid
    );

    let tensor_mag = abs(e - g) + abs(2.0 * f);
    let grad_angle = select(0.0, 0.5 * atan2(2.0 * f, e - g), tensor_valid && tensor_mag > 0.000001);
    let tangent = vec2<f32>(-sin(grad_angle), cos(grad_angle));
    let normal_dir = vec2<f32>(cos(grad_angle), sin(grad_angle));

    var radius: f32;
    var axis_a: f32;
    var axis_b: f32;
    var num_rings: i32;
    var kernel_px = center_px;

    if (is_sky) {
        // Reconstruct 3D sky ray direction so cloud-edge brushwork is locked to world sky
        // (zero swimming when turning the camera).
        let ndc = vec2<f32>(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0);
        let ray_dir = normalize(
            p_settings.cam_forward.xyz
            + p_settings.cam_right.xyz * ndc.x
            + p_settings.cam_up.xyz * ndc.y
        );
        let sky_p = ray_dir.xz / (max(ray_dir.y, 0.0) + 0.36);

        // Organic 2-octave brush-edge warp breaks rigid 90-degree voxel cloud corners
        let warp_x = (sky_noise2(sky_p * 8.5) - 0.5) * 0.70
            + (sky_noise2(sky_p * 19.0 + vec2<f32>(11.3, 4.7)) - 0.5) * 0.30;
        let warp_y = (sky_noise2(sky_p * 8.5 + vec2<f32>(7.1, 13.7)) - 0.5) * 0.70
            + (sky_noise2(sky_p * 19.0 + vec2<f32>(2.9, 17.4)) - 0.5) * 0.30;
        let warp_amp = 9.5 * res_scale * (1.0 - menu_blur_active) / max(fov_scale, 0.45);
        let warped_px = clamp(
            center_px + vec2<i32>(round(vec2<f32>(warp_x, warp_y) * warp_amp)),
            vec2<i32>(0),
            dims_max
        );
        if (load_depth_m(warped_px, dims_max, camera_near) > sky_cutoff) {
            kernel_px = warped_px;
        }

        // Stronger gouache cloud brush softens chunky voxel clouds into expressive painted puffs
        radius = clamp(13.5 * res_scale / max(fov_scale, 0.38), 11.0 * res_scale, 24.0 * res_scale) * radius_scale;
        axis_a = min(radius * (1.0 + 0.60 * aniso), 28.0 * res_scale);
        axis_b = max(3.5 * res_scale, radius / (1.0 + 0.35 * aniso));
        num_rings = 6;
    } else {
        // Texel-aware world brush radius: directly matches the screen-space width of one
        // 16x16 voxel texel (1/16m) so close-up blocks and zoomed-in mid-range trees never
        // trap the kernel inside a single flat square texel.
        let texel_px = (0.03125 * dims.y) / apparent_dist;
        radius = clamp(2.35 * texel_px + 1.0 * res_scale, 1.85 * res_scale, 16.5 * res_scale) * radius_scale;
        axis_a = min(radius * (1.0 + 0.62 * aniso), 22.0 * res_scale);
        axis_b = max(1.05, radius / (1.0 + 0.50 * aniso));
        num_rings = select(4, 6, radius > 7.5 * res_scale);
    }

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

    // Physical-depth bilateral gate keeps tree/ground/mountain silhouettes razor-clean
    let depth_thresh = max(0.48, center_dist * 0.15);
    let depth_hi = depth_thresh * 1.45;
    let depth_lo = depth_thresh * 0.45;
    let inv_rings = 1.0 / f32(num_rings);

    for (var ri: i32 = 1; ri <= num_rings; ri = ri + 1) {
        let rn = f32(ri) * inv_rings;
        let rw = 1.0 - rn * 0.44;
        for (var k: i32 = 0; k < 8; k = k + 1) {
            let px_off = tangent * (cos_lut[k] * rn * axis_a)
                + normal_dir * (sin_lut[k] * rn * axis_b);
            let s_px = clamp(kernel_px + vec2<i32>(round(px_off)), vec2<i32>(0), dims_max);
            let s_dist = load_depth_m(s_px, dims_max, camera_near);
            let tap_is_sky = s_dist > sky_cutoff;

            // Strict bidirectional domain isolation: sky never bleeds into trees AND trees never bleed into sky.
            if (tap_is_sky != is_sky) {
                continue;
            }

            var depth_w = 1.0;
            if (!is_sky) {
                depth_w = smoothstep(depth_hi, depth_lo, abs(s_dist - center_dist));
                if (depth_w < 0.01) {
                    continue;
                }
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
    let var_floor = mix(0.00085, 0.005, menu_blur_active);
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

    if (is_sky) {
        let sky_crisp = 0.16 * (1.0 - menu_blur_active);
        let sky_delta = clamp(
            kuw_hdr - soft_hdr,
            -kuw_hdr * 0.28,
            kuw_hdr * 0.28 + vec3<f32>(0.06)
        );
        var painted_sky = max(kuw_hdr + sky_delta * sky_crisp, vec3<f32>(0.0));

        // Gentle creamy warmth on bright sunlit cloud tops, soft periwinkle in cool cloud undersides
        let sky_luma = luma_rec709(painted_sky);
        let lit_cloud_t = smoothstep(0.45, 1.15, sky_luma) * (1.0 - smoothstep(1.8, 3.0, sky_luma));
        let cool_cloud_t = smoothstep(0.18, 0.48, sky_luma) * (1.0 - smoothstep(0.55, 0.90, sky_luma));
        let sky_tint = mix(vec3<f32>(1.0), vec3<f32>(1.05, 1.02, 0.93), lit_cloud_t * 0.55)
            * mix(vec3<f32>(1.0), vec3<f32>(0.93, 0.96, 1.08), cool_cloud_t * 0.35);
        painted_sky = max(painted_sky * sky_tint, vec3<f32>(0.0));

        // Preserve crisp twinkling night stars (uses unwarped center_hdr so stars never shift!)
        let c_luma = luma_rec709(center_hdr.rgb);
        let avg_luma = luma_rec709(soft_hdr);
        let star_preserve = smoothstep(0.08, 0.32, c_luma - avg_luma * 1.9)
            * (1.0 - smoothstep(0.12, 0.35, avg_luma));

        // Enhancement #1: Subtle cold-press paper / linen tooth on sky & clouds (skips night stars & menu blur)
        let sky_mid_w = smoothstep(0.03, 0.20, sky_luma) * (1.0 - smoothstep(0.95, 2.2, sky_luma));
        let sky_tooth = paper_tooth(in.position.xy, res_scale);
        let sky_tooth_amt = 0.064 * sky_mid_w * (1.0 - menu_blur_active) * (1.0 - star_preserve);
        painted_sky = max(painted_sky * (1.0 + sky_tooth * sky_tooth_amt), vec3<f32>(0.0));

        let sky_blend = mix(0.94, 0.0, star_preserve) * strength;
        return vec4<f32>(mix(center_hdr.rgb, painted_sky, sky_blend), center_hdr.a);
    }

    let dist_far = smoothstep(32.0, 120.0, apparent_dist);

    // Firm gouache edge crispness (attenuated when menu DoF blur is active)
    let crisp_amt = edge_crispness * (1.0 - menu_blur_active) * (1.0 - 0.30 * dist_far);
    let edge_delta = clamp(
        kuw_hdr - soft_hdr,
        -kuw_hdr * 0.35,
        kuw_hdr * 0.35 + vec3<f32>(0.08)
    );
    var painted_hdr = max(kuw_hdr + edge_delta * crisp_amt, vec3<f32>(0.0));

    // Enhancement #2: Subtle foreground depth-discontinuity ink edges (cool indigo/umber, never pure black)
    let edge_step = max(1, i32(round(res_scale)));
    let max_cap = center_dist * 3.0;
    let d_l = min(load_depth_m(center_px + vec2<i32>(-edge_step, 0), dims_max, camera_near), max_cap);
    let d_r = min(load_depth_m(center_px + vec2<i32>( edge_step, 0), dims_max, camera_near), max_cap);
    let d_u = min(load_depth_m(center_px + vec2<i32>(0, -edge_step), dims_max, camera_near), max_cap);
    let d_d = min(load_depth_m(center_px + vec2<i32>(0,  edge_step), dims_max, camera_near), max_cap);
    let fg_jump = max(
        max(max(d_l - center_dist, d_r - center_dist), max(d_u - center_dist, d_d - center_dist)),
        0.0
    );
    let rel_jump = fg_jump / max(center_dist * 0.12 + 0.30, 0.30);
    let ink_dist_fade = 1.0 - smoothstep(26.0, 75.0, apparent_dist);
    let ink_mask = smoothstep(0.85, 2.20, rel_jump) * ink_dist_fade * (1.0 - menu_blur_active);
    let ink_col = painted_hdr * vec3<f32>(0.34, 0.36, 0.44) + vec3<f32>(0.008, 0.010, 0.018);
    painted_hdr = mix(painted_hdr, ink_col, ink_mask * 0.48);

    // Enhancement #3: Painterly Ghibli / Old Masters Color Grading
    // (a) Split-toning (cool indigo/teal shadows, warm golden highlights, aerial coolness)
    let p_luma = luma_rec709(painted_hdr);
    let shadow_t = 1.0 - smoothstep(0.02, 0.32, p_luma);
    let high_t = smoothstep(0.14, 0.68, p_luma) * (1.0 - smoothstep(1.25, 2.8, p_luma));
    let aerial_cool = smoothstep(48.0, 145.0, apparent_dist) * shadow_t;
    let tint = mix(vec3<f32>(1.0), vec3<f32>(0.87, 0.94, 1.13), shadow_t * 0.52)
        * mix(vec3<f32>(1.0), vec3<f32>(1.06, 1.015, 0.91), high_t * 0.48)
        * mix(vec3<f32>(1.0), vec3<f32>(0.91, 0.96, 1.09), aerial_cool * 0.38);
    painted_hdr = max(
        painted_hdr * tint + vec3<f32>(0.0015, 0.0025, 0.0055) * shadow_t,
        vec3<f32>(0.0)
    );

    // (b) HDR-safe soft tonal S-curve (separates values while preserving bloom highlights > 1.0)
    let l_in = max(luma_rec709(painted_hdr), 0.0001);
    let t_core = l_in / (1.0 + l_in);
    let s_core = mix(t_core, t_core * t_core * (3.0 - 2.0 * t_core), 0.16);
    let l_out = s_core / max(1.0 - s_core, 0.001);
    painted_hdr = max(painted_hdr * clamp(l_out / l_in, 0.86, 1.14), vec3<f32>(0.0));

    // (c) Selective vibrance (lifts muted pigments without over-saturating bright greens/reds)
    let v_luma = luma_rec709(painted_hdr);
    let max_c = max(max(painted_hdr.r, painted_hdr.g), painted_hdr.b);
    let min_c = min(min(painted_hdr.r, painted_hdr.g), painted_hdr.b);
    let approx_sat = (max_c - min_c) / max(max_c, 0.001);
    let vib = 1.0 + 0.16 * (1.0 - clamp(approx_sat, 0.0, 1.0)) + 0.04;
    painted_hdr = max(mix(vec3<f32>(v_luma), painted_hdr, vib), vec3<f32>(0.0));

    // Enhancement #1: Subtle cold-press paper / linen tooth (strongest in midtones, off in menu blur)
    let mid_w = smoothstep(0.03, 0.20, v_luma) * (1.0 - smoothstep(0.95, 2.2, v_luma));
    let w_tooth = paper_tooth(in.position.xy, res_scale);
    painted_hdr = max(
        painted_hdr * (1.0 + w_tooth * 0.064 * mid_w * (1.0 - menu_blur_active)),
        vec3<f32>(0.0)
    );

    // Apparent-distance blend: rich close & mid-range, clean and legible far away
    let dist_blend = mix(0.95, 0.62, smoothstep(50.0, 150.0, apparent_dist)) * strength;
    return vec4<f32>(mix(center_hdr.rgb, painted_hdr, dist_blend), center_hdr.a);
}
