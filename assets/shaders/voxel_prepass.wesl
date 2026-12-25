import bevy_pbr::{
    render::{
        mesh_functions,
        view_transformations::position_world_to_clip,
    },
    prepass::io::{Vertex, VertexOutput, FragmentOutput},
};
import bevy_render::globals::Globals;

// Prepass view layout (group 0) binds Globals at binding 1 (not binding 11 as in forward pass)
@group(0) @binding(1) var<uniform> prepass_globals: Globals;
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var voxel_texture_array: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var voxel_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var<uniform> voxel_params: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var<uniform> anim_params: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(110) var<uniform> player_push_pos: vec4<f32>;

@vertex
fn vertex(vertex_no_morph: Vertex) -> VertexOutput {
    var out: VertexOutput;

    let world_from_local = mesh_functions::get_world_from_local(vertex_no_morph.instance_index);

@if(NORMAL_PREPASS_OR_DEFERRED_PREPASS) {
    @if(VERTEX_NORMALS) {
        out.world_normal = mesh_functions::mesh_normal_local_to_world(
            vertex_no_morph.normal,
            vertex_no_morph.instance_index
        );
    }
}

    out.world_position = mesh_functions::mesh_position_local_to_world(
        world_from_local,
        vec4<f32>(vertex_no_morph.position, 1.0)
    );

    let waving_enabled = voxel_params.y > 0.5;
    if (waving_enabled) {
        let time = max(prepass_globals.time, 0.0);
        let anim_type = round(vertex_no_morph.color.a);
        let wind_intensity = anim_params.y;
        let wind_angle = anim_params.z;
        let wind_dir = vec2<f32>(cos(wind_angle), sin(wind_angle));
        let pos = out.world_position.xyz;

        if (anim_type > 4.5 && anim_type < 5.5) {
            // Type 5: Terrestrial Flora & Flowers (Base-anchored wind sway)
            // UV.y is ~1.0 at root, ~0.0 at tip. Smoothly anchor root to 0 displacement:
            let height = smoothstep(0.1, 0.9, 1.0 - vertex_no_morph.uv.y);
            let h2 = height * height;

            // Travelling wind gusts + high-frequency flutter:
            let gust = sin(time * 2.2 + pos.x * 0.28 + pos.z * 0.22) * 0.5 + 0.5;
            let flutter = sin(time * 5.0 + pos.x * 1.5 + pos.z * 1.7) * 0.035;
            let sway = (gust * 0.09 + 0.03 + flutter) * h2 * wind_intensity;

            // Cross-wind gentle oscillation:
            let cross_sway = sin(time * 1.7 + pos.x * 0.6) * 0.025 * h2 * wind_intensity;

            out.world_position.x += wind_dir.x * sway - wind_dir.y * cross_sway;
            out.world_position.z += wind_dir.y * sway + wind_dir.x * cross_sway;
            out.world_position.y -= (abs(sway) * 0.15) * height;

            // Gentle player parting / push matching forward pass
            if (player_push_pos.w > 0.5) {
                let d_xz = pos.xz - player_push_pos.xz;
                let dist = length(d_xz);
                let dy = abs(pos.y - (player_push_pos.y + 0.65));
                if (dist < 1.30 && dist > 0.001 && dy < 1.35) {
                    let push = smoothstep(1.30, 0.12, dist) * 0.42 * height;
                    let push_dir = d_xz / dist;
                    out.world_position.x += push_dir.x * push;
                    out.world_position.z += push_dir.y * push;
                    out.world_position.y -= push * 0.28;
                }
            }

        } else if (anim_type > 3.5 && anim_type < 4.5) {
            // Type 4: Aquatic Flora (Kelp, Seagrass)
            // Harmonically undulating wave mimicking viscous water currents:
            let height = smoothstep(0.1, 0.9, 1.0 - vertex_no_morph.uv.y);
            let current = sin(time * 1.4 + pos.y * 1.2 + pos.x * 0.35) * 0.055 * height;
            let cross = cos(time * 0.95 + pos.z * 0.55) * 0.030 * height;

            out.world_position.x += current * 0.85 + cross * 0.15;
            out.world_position.z += cross * 0.85 + current * 0.15;
            out.world_position.y -= abs(current) * 0.18 * height;

        } else if (anim_type > 2.5 && anim_type < 3.5) {
            // Type 3: Tree Leaves (ambient canopy rustle)
            // Subtle, continuous spatial wave so voxel edges remain tightly cohesive:
            let leaf_wave = sin(time * 2.5 + pos.x * 0.75 + pos.y * 0.60 + pos.z * 0.75) * 0.020 * wind_intensity;
            let leaf_flutter = cos(time * 4.4 + pos.x * 2.2 - pos.z * 1.9) * 0.009 * wind_intensity;

            out.world_position.x += (wind_dir.x * leaf_wave + leaf_flutter);
            out.world_position.z += (wind_dir.y * leaf_wave - leaf_flutter);
            out.world_position.y += sin(time * 1.9 + pos.x + pos.z) * 0.010 * wind_intensity;
        } else if (anim_type > 7.5 && anim_type < 8.5) {
            // Type 8: Floating aquatic pads synchronized with forward pass & water wave
            let wave_time = time * 5.5;
            let p = pos.xz * 13.0;
            var wave = sin(wave_time * 0.72 - p.y * 0.135 + p.x * 0.065);
            wave += sin(wave_time * 0.48 - p.y * 0.095 + p.x * 0.052);
            out.world_position.y += (wave * 0.1) * 0.125 - 0.05;
        } else if (vertex_no_morph.color.a > 8.85 && vertex_no_morph.color.a < 12.5) {
            // Type 9+: Freely hanging chains & lanterns synchronized with forward pass
            let pend_dist = max(vertex_no_morph.color.a - 9.0, 0.0) * 4.0;
            let phase = floor(pos.x) * 1.37 + floor(pos.z) * 2.11;
            let swing = sin(time * 1.45 + phase) * 0.028 + sin(time * 2.35 + phase * 1.7) * 0.010;
            let cross_swing = cos(time * 1.15 + phase * 0.8) * 0.012;
            let amp = pend_dist * clamp(wind_intensity, 0.45, 1.5);
            out.world_position.x += (wind_dir.x * swing - wind_dir.y * cross_swing) * amp;
            out.world_position.z += (wind_dir.y * swing + wind_dir.x * cross_swing) * amp;
            out.world_position.y += (abs(swing) * 0.05) * amp;
        }
    }

    out.position = position_world_to_clip(out.world_position.xyz);

@if(VERTEX_UVS_A)
    out.uv = vertex_no_morph.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex_no_morph.uv_b;
@if(VERTEX_COLORS)
    out.color = vertex_no_morph.color;

    return out;
}

@if(PREPASS_FRAGMENT)
@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    let is_mask_face = in.color.a < -0.5;
    if (!is_mask_face) {
        let uv = clamp(fract(in.uv), vec2<f32>(0.0005), vec2<f32>(0.9995));
        let base_layer = i32(round(in.uv_b.x)) % 2048;
        var layer = base_layer;

        let raw_abs_uvb_y = abs(in.uv_b.y);
        let abs_no_uw = select(raw_abs_uvb_y, raw_abs_uvb_y - 4096.0, raw_abs_uvb_y >= 4000.0);
        let mask_idx = floor(abs_no_uw / 16.0 + 0.01);
        let actual_frame_count = floor(abs_no_uw - mask_idx * 16.0 + 0.1);
        if (actual_frame_count > 1.5) {
            let fps = 8.0;
            let count = max(1, i32(round(actual_frame_count)));
            let t = max(prepass_globals.time, 0.0) * fps;
            let frame_cur = (i32(floor(t)) % count + count) % count;
            layer = layer + frame_cur;
        }

        let tex_color = textureSample(voxel_texture_array, voxel_sampler, uv, layer);
        if (tex_color.a < 0.5) {
            discard;
        }
    }

    var out: FragmentOutput;
@if(NORMAL_PREPASS)
    out.normal = vec4<f32>(in.world_normal * 0.5 + vec3<f32>(0.5), 1.0);
    return out;
}
@else
@fragment
fn fragment(in: VertexOutput) {
    let is_mask_face = in.color.a < -0.5;
    if (!is_mask_face) {
        let uv = clamp(fract(in.uv), vec2<f32>(0.0005), vec2<f32>(0.9995));
        let base_layer = i32(round(in.uv_b.x)) % 2048;
        var layer = base_layer;

        let raw_abs_uvb_y = abs(in.uv_b.y);
        let abs_no_uw = select(raw_abs_uvb_y, raw_abs_uvb_y - 4096.0, raw_abs_uvb_y >= 4000.0);
        let mask_idx = floor(abs_no_uw / 16.0 + 0.01);
        let actual_frame_count = floor(abs_no_uw - mask_idx * 16.0 + 0.1);
        if (actual_frame_count > 1.5) {
            let fps = 8.0;
            let count = max(1, i32(round(actual_frame_count)));
            let t = max(prepass_globals.time, 0.0) * fps;
            let frame_cur = (i32(floor(t)) % count + count) % count;
            layer = layer + frame_cur;
        }

        let tex_color = textureSample(voxel_texture_array, voxel_sampler, uv, layer);
        if (tex_color.a < 0.5) {
            discard;
        }
    }
}
