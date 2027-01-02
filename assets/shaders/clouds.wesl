import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::view,
};

struct CloudUniform {
    base_color: vec4<f32>,
    sun_color: vec4<f32>,
    sun_dir_and_factor: vec4<f32>,
    sunset_and_weather: vec4<f32>,
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> cloud: CloudUniform;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let dir = normalize(in.world_position.xyz - view.world_position);
    let sun_dir = normalize(cloud.sun_dir_and_factor.xyz);
    let sun_factor = cloud.sun_dir_and_factor.w;
    let sunset_strength = cloud.sunset_and_weather.x;
    let storm_dark = cloud.sunset_and_weather.y;
    let underwater_fade = cloud.sunset_and_weather.z;

    let clear_sun = sun_factor * (1.0 - storm_dark * 0.82);

    // Base face color already carries mesh-level face shade + radial horizon fade.
    let v_col = in.color.rgb;
    let base_rgb = cloud.base_color.rgb * v_col;
    let n = normalize(in.world_normal);
    let cam_above = smoothstep(-2.0, 6.0, view.world_position.y - in.world_position.y);
    var base_a = cloud.base_color.a * in.color.a;
    if (abs(n.y) < 0.5) {
        // Below clouds: soft upward fade to 0 at top edge (original Gradient Clouds look).
        // Above clouds: inverted soft fade (solid along top cap edge, softly dissolving downward).
        let side_fade = mix(1.0 - in.uv.y, 0.25 + 0.75 * in.uv.y, cam_above);
        base_a *= side_fade;
    } else if (n.y > 0.5) {
        // Top cap (+Y): completely invisible from below, smoothly solid blanket from above.
        base_a *= cam_above * 0.94;
    }
    if (base_a <= 0.002) {
        discard;
    }

    // Directional sunlit vs cool twilight-shadow side lighting across 3D cloud volumes
    let n_dot_s = clamp(dot(n, sun_dir) * 0.5 + 0.5, 0.0, 1.0);
    let cool_shadow = mix(vec3<f32>(0.68, 0.76, 0.96), vec3<f32>(0.58, 0.52, 0.76), sunset_strength);
    let warm_lit = mix(vec3<f32>(1.06, 1.04, 1.00), cloud.sun_color.rgb * 1.28, clamp(sunset_strength * 0.85, 0.0, 1.0));
    let side_tint = mix(cool_shadow, warm_lit, smoothstep(0.18, 0.88, n_dot_s));
    var col = base_rgb * mix(vec3<f32>(1.0), side_tint, 0.55 * clear_sun);

    // Forward-scattered Mie silver-lining / golden-hour rim glow when looking toward the sun
    let v_dot_s = max(dot(dir, sun_dir), 0.0);
    let v2 = v_dot_s * v_dot_s;
    let v4 = v2 * v2;
    let rim_broad = v4 * v_dot_s * 0.42;
    let rim_tight = (v4 * v4) * (v4 * v4) * v2 * 0.68;
    let rim_strength = (rim_broad + rim_tight) * clear_sun * mix(0.65, 1.28, sunset_strength);
    let rim_tint = mix(vec3<f32>(1.0, 0.95, 0.84), cloud.sun_color.rgb * 1.45, clamp(sunset_strength * 0.80, 0.0, 1.0));
    col += rim_tint * rim_strength;

    // Gentle sunlit golden underglow along bottom cloud faces during dawn/dusk
    let underside = clamp(-n.y, 0.0, 1.0);
    if (underside > 0.25 && sunset_strength > 0.02) {
        let under_glow = sunset_strength * clear_sun * (0.20 + 0.36 * v2) * underside;
        col += cloud.sun_color.rgb * vec3<f32>(1.18, 0.78, 0.48) * under_glow;
    }

    // Mute sunlit effects deeply when viewed from underwater
    col = mix(col, base_rgb, clamp(1.0 - underwater_fade, 0.0, 1.0));

    return vec4<f32>(col, base_a);
}
