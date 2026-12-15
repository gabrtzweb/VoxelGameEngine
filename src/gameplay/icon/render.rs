use super::*;
use crate::world::Voxel;
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::{collections::HashMap, path::Path};

pub(super) fn open_cached_rgba<'a>(
    cache: &'a mut HashMap<String, Option<image::RgbaImage>>,
    path: &str,
) -> Option<&'a image::RgbaImage> {
    if !cache.contains_key(path) {
        let decoded = if Path::new(path).exists() {
            image::open(path).ok().map(|img| img.into_rgba8())
        } else {
            None
        };
        cache.insert(path.to_string(), decoded);
    }
    cache.get(path).and_then(|o| o.as_ref())
}
pub(super) fn load_voxel_raw_16x16(
    voxel: Voxel,
    cache: &mut HashMap<String, Option<image::RgbaImage>>,
) -> Vec<u8> {
    let backup = voxel.backup_texture_name();
    if let Some(name) = voxel.texture_name() {
        load_raw_16x16_by_name(name, backup, voxel.fallback_color(), cache)
    } else {
        load_raw_16x16_by_name(backup, "null_block", voxel.fallback_color(), cache)
    }
}
pub(super) fn load_raw_16x16_by_name(
    name: &str,
    backup_name: &str,
    fallback_color: [u8; 4],
    cache: &mut HashMap<String, Option<image::RgbaImage>>,
) -> Vec<u8> {
    let candidate_paths = [
        format!("assets/textures/blocks/{name}.png"),
        format!("assets/textures/blocks/{name}0.png"),
        format!("assets/textures/blocks/{name}_0.png"),
        format!("assets/textures/blocks/{name}_1.png"),
        format!("assets/textures/blocks/{name}1.png"),
        format!("assets/textures/blocks/block_{name}.png"),
        format!("assets/textures/blocks/{backup_name}.png"),
        "assets/textures/blocks/null_block.png".to_string(),
    ];
    for path in &candidate_paths {
        if let Some(rgba) = open_cached_rgba(cache, path) {
            let (w, h) = rgba.dimensions();
            if w >= 16 && h >= 16 {
                let mut frame = Vec::with_capacity(16 * 16 * 4);
                for y in 0..16 {
                    for x in 0..16 {
                        let p = rgba.get_pixel(x, y);
                        frame.extend_from_slice(&p.0);
                    }
                }
                return frame;
            }
        }
    }
    solid_raw_16x16(fallback_color)
}
pub(super) fn solid_raw_16x16(color: [u8; 4]) -> Vec<u8> {
    let mut frame = Vec::with_capacity(16 * 16 * 4);
    for _ in 0..256 {
        frame.extend_from_slice(&color);
    }
    frame
}
/// Renders an authentic 2:1 pixel-art isometric slab (half-height block) with distinct Top and Side textures and tints.
pub fn render_isometric_slab_icon_multi(
    side_16x16: &[u8],
    top_16x16: &[u8],
    front_16x16: &[u8],
    side_tint: [f32; 4],
    top_tint: [f32; 4],
) -> Image {
    let canvas =
        render_isometric_slab_frame(side_16x16, top_16x16, front_16x16, side_tint, top_tint);
    create_icon_image_from_canvas(&canvas)
}
pub fn render_isometric_slab_frame(
    side_16x16: &[u8],
    top_16x16: &[u8],
    front_16x16: &[u8],
    side_tint: [f32; 4],
    top_tint: [f32; 4],
) -> Vec<u8> {
    let mut canvas = vec![0u8; (ICON_SIZE * ICON_SIZE * 4) as usize];
    const SUB_OFFSETS: [(f32, f32); 4] =
        [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)];
    for y in 0..ICON_SIZE {
        for x in 0..ICON_SIZE {
            let mut acc_r = 0.0f32;
            let mut acc_g = 0.0f32;
            let mut acc_b = 0.0f32;
            let mut acc_a = 0.0f32;
            let mut hits = 0usize;
            for &(dx, dy) in &SUB_OFFSETS {
                let xf = x as f32 + 0.5 + dx;
                let yf = y as f32 + 0.5 + dy;
                // 1. Check Top Face (Rhombus with slab native bounds: peak at (24.0, 14.0), bottom center at (24.0, 34.0))
                let u_top = ((xf - 24.0) + 2.0 * (yf - 14.0)) / 40.0;
                let v_top = (-(xf - 24.0) + 2.0 * (yf - 14.0)) / 40.0;
                if (0.0..1.0).contains(&u_top) && (0.0..1.0).contains(&v_top) {
                    let tx = (u_top * 16.0).floor().clamp(0.0, 15.0) as usize;
                    let ty = (v_top * 16.0).floor().clamp(0.0, 15.0) as usize;
                    let src_idx = (ty * 16 + tx) * 4;
                    if src_idx + 3 < top_16x16.len() {
                        let a = (top_16x16[src_idx + 3] as f32 / 255.0) * top_tint[3];
                        if a > 0.01 {
                            acc_r += (top_16x16[src_idx] as f32 / 255.0) * top_tint[0] * 1.00;
                            acc_g += (top_16x16[src_idx + 1] as f32 / 255.0) * top_tint[1] * 1.00;
                            acc_b += (top_16x16[src_idx + 2] as f32 / 255.0) * top_tint[2] * 1.00;
                            acc_a += a;
                            hits += 1;
                        }
                    }
                    continue;
                }
                // 2. Check Left Face (x in 4.0..24.0, y in y_top..y_top+10.0)
                if (4.0..24.0).contains(&xf) {
                    let u_left = (xf - 4.0) / 20.0;
                    let y_top = 24.0 + (xf - 4.0) * 0.5;
                    let v_rel = (yf - y_top) / 10.0;
                    if (0.0..1.0).contains(&u_left) && (0.0..1.0).contains(&v_rel) {
                        let tx = (u_left * 16.0).floor().clamp(0.0, 15.0) as usize;
                        let ty = ((0.5 + 0.5 * v_rel) * 16.0).floor().clamp(8.0, 15.0) as usize;
                        let src_idx = (ty * 16 + tx) * 4;
                        if src_idx + 3 < side_16x16.len() {
                            let a = (side_16x16[src_idx + 3] as f32 / 255.0) * side_tint[3];
                            if a > 0.01 {
                                acc_r += (side_16x16[src_idx] as f32 / 255.0) * side_tint[0] * 0.88;
                                acc_g +=
                                    (side_16x16[src_idx + 1] as f32 / 255.0) * side_tint[1] * 0.88;
                                acc_b +=
                                    (side_16x16[src_idx + 2] as f32 / 255.0) * side_tint[2] * 0.88;
                                acc_a += a;
                                hits += 1;
                            }
                        }
                        continue;
                    }
                }
                // 3. Check Right Face (x in 24.0..44.0, y in y_top..y_top+10.0)
                if (24.0..44.0).contains(&xf) {
                    let u_right = (xf - 24.0) / 20.0;
                    let y_top = 34.0 - (xf - 24.0) * 0.5;
                    let v_rel = (yf - y_top) / 10.0;
                    if (0.0..1.0).contains(&u_right) && (0.0..1.0).contains(&v_rel) {
                        let tx = (u_right * 16.0).floor().clamp(0.0, 15.0) as usize;
                        let ty = ((0.5 + 0.5 * v_rel) * 16.0).floor().clamp(8.0, 15.0) as usize;
                        let src_idx = (ty * 16 + tx) * 4;
                        if src_idx + 3 < front_16x16.len() {
                            let a = (front_16x16[src_idx + 3] as f32 / 255.0) * side_tint[3];
                            if a > 0.01 {
                                acc_r +=
                                    (front_16x16[src_idx] as f32 / 255.0) * side_tint[0] * 0.75;
                                acc_g +=
                                    (front_16x16[src_idx + 1] as f32 / 255.0) * side_tint[1] * 0.75;
                                acc_b +=
                                    (front_16x16[src_idx + 2] as f32 / 255.0) * side_tint[2] * 0.75;
                                acc_a += a;
                                hits += 1;
                            }
                        }
                        continue;
                    }
                }
            }
            if hits > 0 {
                let hits_f = hits as f32;
                let avg_r = (acc_r / hits_f).clamp(0.0, 1.0) * 255.0;
                let avg_g = (acc_g / hits_f).clamp(0.0, 1.0) * 255.0;
                let avg_b = (acc_b / hits_f).clamp(0.0, 1.0) * 255.0;
                let avg_a = if hits >= 2 {
                    255.0
                } else {
                    (acc_a / 4.0).clamp(0.0, 1.0) * 255.0
                };
                let out_idx = ((y * ICON_SIZE + x) * 4) as usize;
                canvas[out_idx] = avg_r as u8;
                canvas[out_idx + 1] = avg_g as u8;
                canvas[out_idx + 2] = avg_b as u8;
                canvas[out_idx + 3] = avg_a as u8;
            }
        }
    }
    apply_silhouette_outline(&mut canvas);
    canvas
}
/// Renders a quarter-height (half-slab, 4px tall) 2:1 pixel-art isometric nest.
pub fn render_isometric_nest_icon_multi(
    side_16x16: &[u8],
    top_16x16: &[u8],
    front_16x16: &[u8],
    side_tint: [f32; 4],
    top_tint: [f32; 4],
) -> Image {
    let canvas = render_isometric_thin_frame(
        side_16x16,
        top_16x16,
        front_16x16,
        side_tint,
        top_tint,
        11.5,
        6.0,
        4.0,
    );
    create_icon_image_from_canvas(&canvas)
}

/// Renders a thin 2:1 pixel-art isometric carpet (1px-thick flat carpet).
pub fn render_isometric_carpet_icon_multi(
    side_16x16: &[u8],
    top_16x16: &[u8],
    front_16x16: &[u8],
    side_tint: [f32; 4],
    top_tint: [f32; 4],
) -> Image {
    let canvas =
        render_isometric_carpet_frame(side_16x16, top_16x16, front_16x16, side_tint, top_tint);
    create_icon_image_from_canvas(&canvas)
}

pub fn render_isometric_carpet_frame(
    side_16x16: &[u8],
    top_16x16: &[u8],
    front_16x16: &[u8],
    side_tint: [f32; 4],
    top_tint: [f32; 4],
) -> Vec<u8> {
    render_isometric_thin_frame(
        side_16x16,
        top_16x16,
        front_16x16,
        side_tint,
        top_tint,
        13.0,
        3.0,
        2.0,
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_isometric_thin_frame(
    side_16x16: &[u8],
    top_16x16: &[u8],
    front_16x16: &[u8],
    side_tint: [f32; 4],
    top_tint: [f32; 4],
    peak_y: f32,
    side_h: f32,
    side_tex_rows: f32,
) -> Vec<u8> {
    let mut canvas = vec![0u8; (ICON_SIZE * ICON_SIZE * 4) as usize];
    const SUB_OFFSETS: [(f32, f32); 4] =
        [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)];
    let ty_start = 16.0 - side_tex_rows;
    for y in 0..ICON_SIZE {
        for x in 0..ICON_SIZE {
            let mut acc_r = 0.0f32;
            let mut acc_g = 0.0f32;
            let mut acc_b = 0.0f32;
            let mut acc_a = 0.0f32;
            let mut hits = 0usize;
            for &(dx, dy) in &SUB_OFFSETS {
                let xf = x as f32 + 0.5 + dx;
                let yf = y as f32 + 0.5 + dy;
                // 1. Top Face rhombus
                let u_top = ((xf - 24.0) + 2.0 * (yf - peak_y)) / 40.0;
                let v_top = (-(xf - 24.0) + 2.0 * (yf - peak_y)) / 40.0;
                if (0.0..1.0).contains(&u_top) && (0.0..1.0).contains(&v_top) {
                    let tx = (u_top * 16.0).floor().clamp(0.0, 15.0) as usize;
                    let ty = (v_top * 16.0).floor().clamp(0.0, 15.0) as usize;
                    let src_idx = (ty * 16 + tx) * 4;
                    if src_idx + 3 < top_16x16.len() {
                        let a = (top_16x16[src_idx + 3] as f32 / 255.0) * top_tint[3];
                        if a > 0.01 {
                            acc_r += (top_16x16[src_idx] as f32 / 255.0) * top_tint[0];
                            acc_g += (top_16x16[src_idx + 1] as f32 / 255.0) * top_tint[1];
                            acc_b += (top_16x16[src_idx + 2] as f32 / 255.0) * top_tint[2];
                            acc_a += a;
                            hits += 1;
                        }
                    }
                    continue;
                }
                // 2. Thin Left Rim
                if (4.0..24.0).contains(&xf) {
                    let u_left = (xf - 4.0) / 20.0;
                    let y_top = (peak_y + 10.0) + (xf - 4.0) * 0.5;
                    let v_rel = (yf - y_top) / side_h;
                    if (0.0..1.0).contains(&u_left) && (0.0..1.0).contains(&v_rel) {
                        let tx = (u_left * 16.0).floor().clamp(0.0, 15.0) as usize;
                        let ty = (ty_start + v_rel * side_tex_rows)
                            .floor()
                            .clamp(ty_start, 15.0) as usize;
                        let src_idx = (ty * 16 + tx) * 4;
                        if src_idx + 3 < side_16x16.len() {
                            let a = (side_16x16[src_idx + 3] as f32 / 255.0) * side_tint[3];
                            if a > 0.01 {
                                acc_r += (side_16x16[src_idx] as f32 / 255.0) * side_tint[0] * 0.86;
                                acc_g +=
                                    (side_16x16[src_idx + 1] as f32 / 255.0) * side_tint[1] * 0.86;
                                acc_b +=
                                    (side_16x16[src_idx + 2] as f32 / 255.0) * side_tint[2] * 0.86;
                                acc_a += a;
                                hits += 1;
                            }
                        }
                        continue;
                    }
                }
                // 3. Thin Right Rim
                if (24.0..44.0).contains(&xf) {
                    let u_right = (xf - 24.0) / 20.0;
                    let y_top = (peak_y + 20.0) - (xf - 24.0) * 0.5;
                    let v_rel = (yf - y_top) / side_h;
                    if (0.0..1.0).contains(&u_right) && (0.0..1.0).contains(&v_rel) {
                        let tx = (u_right * 16.0).floor().clamp(0.0, 15.0) as usize;
                        let ty = (ty_start + v_rel * side_tex_rows)
                            .floor()
                            .clamp(ty_start, 15.0) as usize;
                        let src_idx = (ty * 16 + tx) * 4;
                        if src_idx + 3 < front_16x16.len() {
                            let a = (front_16x16[src_idx + 3] as f32 / 255.0) * side_tint[3];
                            if a > 0.01 {
                                acc_r +=
                                    (front_16x16[src_idx] as f32 / 255.0) * side_tint[0] * 0.72;
                                acc_g +=
                                    (front_16x16[src_idx + 1] as f32 / 255.0) * side_tint[1] * 0.72;
                                acc_b +=
                                    (front_16x16[src_idx + 2] as f32 / 255.0) * side_tint[2] * 0.72;
                                acc_a += a;
                                hits += 1;
                            }
                        }
                        continue;
                    }
                }
            }
            if hits > 0 {
                let hits_f = hits as f32;
                let avg_r = (acc_r / hits_f).clamp(0.0, 1.0) * 255.0;
                let avg_g = (acc_g / hits_f).clamp(0.0, 1.0) * 255.0;
                let avg_b = (acc_b / hits_f).clamp(0.0, 1.0) * 255.0;
                let avg_a = if hits >= 2 {
                    255.0
                } else {
                    (acc_a / 4.0).clamp(0.0, 1.0) * 255.0
                };
                let out_idx = ((y * ICON_SIZE + x) * 4) as usize;
                canvas[out_idx] = avg_r as u8;
                canvas[out_idx + 1] = avg_g as u8;
                canvas[out_idx + 2] = avg_b as u8;
                canvas[out_idx + 3] = avg_a as u8;
            }
        }
    }
    apply_silhouette_outline(&mut canvas);
    canvas
}

/// Renders an authentic 2:1 pixel-art isometric cube with distinct Top and Side textures and tints.
pub fn render_isometric_block_icon_multi(
    side_16x16: &[u8],
    top_16x16: &[u8],
    front_16x16: &[u8],
    side_tint: [f32; 4],
    top_tint: [f32; 4],
) -> Image {
    let canvas = render_isometric_frame(side_16x16, top_16x16, front_16x16, side_tint, top_tint);
    create_icon_image_from_canvas(&canvas)
}
#[inline]
pub(super) fn apply_icon_tint(tex_byte: u8, tint_c: f32) -> f32 {
    let val = tex_byte as f32 / 255.0;
    if (tint_c - 1.0).abs() < 0.001 {
        return val;
    }
    let highlight = ((val - 0.78) / 0.22).clamp(0.0, 1.0);
    val * tint_c + highlight * 0.08 * (1.0 - tint_c).max(0.0)
}

pub fn render_isometric_frame(
    side_16x16: &[u8],
    top_16x16: &[u8],
    front_16x16: &[u8],
    side_tint: [f32; 4],
    top_tint: [f32; 4],
) -> Vec<u8> {
    let mut canvas = vec![0u8; (ICON_SIZE * ICON_SIZE * 4) as usize];
    const SUB_OFFSETS: [(f32, f32); 4] =
        [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)];
    for y in 0..ICON_SIZE {
        for x in 0..ICON_SIZE {
            let mut acc_r = 0.0f32;
            let mut acc_g = 0.0f32;
            let mut acc_b = 0.0f32;
            let mut acc_a = 0.0f32;
            let mut hits = 0usize;
            for &(dx, dy) in &SUB_OFFSETS {
                let xf = x as f32 + 0.5 + dx;
                let yf = y as f32 + 0.5 + dy;
                // 1. Check Top Face (Rhombus with native 48x48 bounds: T=(24.0, 4.0), R=(44.0, 14.0), L=(4.0, 14.0), C=(24.0, 24.0))
                let u_top = ((xf - 24.0) + 2.0 * (yf - 4.0)) / 40.0;
                let v_top = (-(xf - 24.0) + 2.0 * (yf - 4.0)) / 40.0;
                if (0.0..1.0).contains(&u_top) && (0.0..1.0).contains(&v_top) {
                    let tx = (u_top * 16.0).floor().clamp(0.0, 15.0) as usize;
                    let ty = (v_top * 16.0).floor().clamp(0.0, 15.0) as usize;
                    let src_idx = (ty * 16 + tx) * 4;
                    if src_idx + 3 < top_16x16.len() {
                        let a = (top_16x16[src_idx + 3] as f32 / 255.0) * top_tint[3];
                        if a > 0.01 {
                            acc_r += apply_icon_tint(top_16x16[src_idx], top_tint[0]) * 1.00;
                            acc_g += apply_icon_tint(top_16x16[src_idx + 1], top_tint[1]) * 1.00;
                            acc_b += apply_icon_tint(top_16x16[src_idx + 2], top_tint[2]) * 1.00;
                            acc_a += a;
                            hits += 1;
                        }
                    }
                    continue;
                }
                // 2. Check Left Face (Parallelogram with native 48x48 bounds: x in 4.0..24.0, y in y_top..y_top+20.0)
                if (4.0..24.0).contains(&xf) {
                    let u_left = (xf - 4.0) / 20.0;
                    let y_top = 14.0 + (xf - 4.0) * 0.5;
                    let v_left = (yf - y_top) / 20.0;
                    if (0.0..1.0).contains(&u_left) && (0.0..1.0).contains(&v_left) {
                        let tx = (u_left * 16.0).floor().clamp(0.0, 15.0) as usize;
                        let ty = (v_left * 16.0).floor().clamp(0.0, 15.0) as usize;
                        let src_idx = (ty * 16 + tx) * 4;
                        if src_idx + 3 < side_16x16.len() {
                            let a = (side_16x16[src_idx + 3] as f32 / 255.0) * side_tint[3];
                            if a > 0.01 {
                                acc_r += apply_icon_tint(side_16x16[src_idx], side_tint[0]) * 0.90;
                                acc_g +=
                                    apply_icon_tint(side_16x16[src_idx + 1], side_tint[1]) * 0.90;
                                acc_b +=
                                    apply_icon_tint(side_16x16[src_idx + 2], side_tint[2]) * 0.90;
                                acc_a += a;
                                hits += 1;
                            }
                        }
                        continue;
                    }
                }
                // 3. Check Right Face (Parallelogram with native 48x48 bounds: x in 24.0..44.0, y in y_top..y_top+20.0)
                if (24.0..44.0).contains(&xf) {
                    let u_right = (xf - 24.0) / 20.0;
                    let y_top = 24.0 - (xf - 24.0) * 0.5;
                    let v_right = (yf - y_top) / 20.0;
                    if (0.0..1.0).contains(&u_right) && (0.0..1.0).contains(&v_right) {
                        let tx = (u_right * 16.0).floor().clamp(0.0, 15.0) as usize;
                        let ty = (v_right * 16.0).floor().clamp(0.0, 15.0) as usize;
                        let src_idx = (ty * 16 + tx) * 4;
                        if src_idx + 3 < front_16x16.len() {
                            let a = (front_16x16[src_idx + 3] as f32 / 255.0) * side_tint[3];
                            if a > 0.01 {
                                acc_r += apply_icon_tint(front_16x16[src_idx], side_tint[0]) * 0.80;
                                acc_g +=
                                    apply_icon_tint(front_16x16[src_idx + 1], side_tint[1]) * 0.80;
                                acc_b +=
                                    apply_icon_tint(front_16x16[src_idx + 2], side_tint[2]) * 0.80;
                                acc_a += a;
                                hits += 1;
                            }
                        }
                        continue;
                    }
                }
            }
            if hits > 0 {
                let hits_f = hits as f32;
                let avg_r = (acc_r / hits_f).clamp(0.0, 1.0) * 255.0;
                let avg_g = (acc_g / hits_f).clamp(0.0, 1.0) * 255.0;
                let avg_b = (acc_b / hits_f).clamp(0.0, 1.0) * 255.0;
                let avg_a = if hits >= 2 {
                    255.0
                } else {
                    (acc_a / 4.0).clamp(0.0, 1.0) * 255.0
                };
                let out_idx = ((y * ICON_SIZE + x) * 4) as usize;
                canvas[out_idx] = avg_r as u8;
                canvas[out_idx + 1] = avg_g as u8;
                canvas[out_idx + 2] = avg_b as u8;
                canvas[out_idx + 3] = avg_a as u8;
            }
        }
    }
    apply_silhouette_outline(&mut canvas);
    canvas
}
/// Renders crossmesh billboards (clusters, mushrooms, coral fans, cobwebs) as clean flat 2D icons.
pub fn render_flat_block_icon(raw_16x16: &[u8], tint: [f32; 4]) -> Image {
    let canvas = render_flat_frame(raw_16x16, tint);
    create_icon_image_from_canvas(&canvas)
}
pub fn render_flat_frame(raw_16x16: &[u8], tint: [f32; 4]) -> Vec<u8> {
    let mut canvas = vec![0u8; (ICON_SIZE * ICON_SIZE * 4) as usize];
    for y in 0..ICON_SIZE {
        let ty = ((y as f32 / ICON_SIZE as f32) * 16.0)
            .floor()
            .clamp(0.0, 15.0) as usize;
        for x in 0..ICON_SIZE {
            let tx = ((x as f32 / ICON_SIZE as f32) * 16.0)
                .floor()
                .clamp(0.0, 15.0) as usize;
            let src_idx = (ty * 16 + tx) * 4;
            if src_idx + 3 < raw_16x16.len() {
                let r = raw_16x16[src_idx] as f32 / 255.0;
                let g = raw_16x16[src_idx + 1] as f32 / 255.0;
                let b = raw_16x16[src_idx + 2] as f32 / 255.0;
                let a = raw_16x16[src_idx + 3] as f32 / 255.0;
                let out_idx = ((y * ICON_SIZE + x) * 4) as usize;
                canvas[out_idx] = ((r * tint[0]).clamp(0.0, 1.0) * 255.0) as u8;
                canvas[out_idx + 1] = ((g * tint[1]).clamp(0.0, 1.0) * 255.0) as u8;
                canvas[out_idx + 2] = ((b * tint[2]).clamp(0.0, 1.0) * 255.0) as u8;
                canvas[out_idx + 3] = ((a * tint[3]).clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
    }
    apply_silhouette_outline(&mut canvas);
    canvas
}
pub(super) fn create_icon_image_from_canvas_with_usage(
    canvas: &[u8],
    usage: RenderAssetUsages,
) -> Image {
    let mut image = Image::new_fill(
        Extent3d {
            width: ICON_SIZE,
            height: ICON_SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        canvas,
        TextureFormat::Rgba8UnormSrgb,
        usage,
    );
    image.sampler = ImageSampler::nearest();
    image
}
pub(super) fn create_icon_image_from_canvas(canvas: &[u8]) -> Image {
    create_icon_image_from_canvas_with_usage(canvas, RenderAssetUsages::RENDER_WORLD)
}
pub(super) fn create_animated_icon_image_from_canvas(canvas: &[u8]) -> Image {
    create_icon_image_from_canvas_with_usage(
        canvas,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
}
pub(super) fn apply_silhouette_outline(canvas: &mut [u8]) {
    let original = canvas.to_vec();
    for y in 0..ICON_SIZE {
        for x in 0..ICON_SIZE {
            let idx = ((y * ICON_SIZE + x) * 4) as usize;
            if original[idx + 3] > 0 {
                continue;
            }
            let mut has_opaque_neighbor = false;
            for dy in [-1i32, 0, 1] {
                for dx in [-1i32, 0, 1] {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx < 0 || nx >= ICON_SIZE as i32 || ny < 0 || ny >= ICON_SIZE as i32 {
                        continue;
                    }
                    let n_idx = ((ny as u32 * ICON_SIZE + nx as u32) * 4) as usize;
                    if original[n_idx + 3] > 50 {
                        has_opaque_neighbor = true;
                        break;
                    }
                }
                if has_opaque_neighbor {
                    break;
                }
            }
            if has_opaque_neighbor {
                canvas[idx] = 16;
                canvas[idx + 1] = 16;
                canvas[idx + 2] = 20;
                canvas[idx + 3] = 220;
            }
        }
    }
}

pub(super) fn create_item_icon_image(rgba: &image::RgbaImage) -> Image {
    let canvas = create_item_icon_frame(rgba);
    create_icon_image_from_canvas(&canvas)
}
pub(super) fn create_item_icon_frame(rgba: &image::RgbaImage) -> Vec<u8> {
    let (src_w, src_h) = rgba.dimensions();
    let mut canvas = vec![0u8; (ICON_SIZE * ICON_SIZE * 4) as usize];
    for y in 0..ICON_SIZE {
        let sy = ((y as f32 / ICON_SIZE as f32) * src_h as f32).floor() as u32;
        let sy = sy.min(src_h - 1);
        for x in 0..ICON_SIZE {
            let sx = ((x as f32 / ICON_SIZE as f32) * src_w as f32).floor() as u32;
            let sx = sx.min(src_w - 1);
            let pixel = rgba.get_pixel(sx, sy);
            let out_idx = ((y * ICON_SIZE + x) * 4) as usize;
            canvas[out_idx] = pixel[0];
            canvas[out_idx + 1] = pixel[1];
            canvas[out_idx + 2] = pixel[2];
            canvas[out_idx + 3] = pixel[3];
        }
    }
    canvas
}
pub(super) fn extract_sub_image(
    rgba: &image::RgbaImage,
    sx: u32,
    sy: u32,
    w: u32,
    h: u32,
) -> image::RgbaImage {
    let mut sub = image::RgbaImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            sub.put_pixel(x, y, *rgba.get_pixel(sx + x, sy + y));
        }
    }
    sub
}
pub(super) fn load_voxel_all_frames_16x16(
    voxel: Voxel,
    cache: &mut HashMap<String, Option<image::RgbaImage>>,
) -> Option<Vec<Vec<u8>>> {
    // 1. Check if voxel has a multi-frame animated overlay (e.g. Onyx and Opal glimmer)
    if let Some(ov_name) = voxel.overlay_texture_name() {
        let ov_path = format!("assets/textures/blocks/{ov_name}.png");
        if let Some(ov_rgba) = open_cached_rgba(cache, &ov_path).cloned() {
            let (ov_w, ov_h) = ov_rgba.dimensions();
            if ov_w == 16 && ov_h > 16 && ov_h % 16 == 0 {
                let frame_count = (ov_h / 16) as usize;
                let base_side = if let Some(side_name) = voxel.side_texture_name() {
                    load_raw_16x16_by_name(
                        side_name,
                        voxel.backup_texture_name(),
                        voxel.fallback_color(),
                        cache,
                    )
                } else {
                    load_voxel_raw_16x16(voxel, cache)
                };
                let mut frames = Vec::with_capacity(frame_count);
                for f in 0..frame_count {
                    let mut frame = base_side.clone();
                    let y_start = (f * 16) as u32;
                    for y in 0..16 {
                        for x in 0..16 {
                            let p = ov_rgba.get_pixel(x, y_start + y);
                            let ov_a = (p[3] as f32) / 255.0;
                            if ov_a > 0.001 {
                                let idx = ((y * 16 + x) * 4) as usize;
                                let base_r = frame[idx] as f32;
                                let base_g = frame[idx + 1] as f32;
                                let base_b = frame[idx + 2] as f32;
                                frame[idx] = (base_r * (1.0 - ov_a) + p[0] as f32 * ov_a)
                                    .round()
                                    .clamp(0.0, 255.0)
                                    as u8;
                                frame[idx + 1] = (base_g * (1.0 - ov_a) + p[1] as f32 * ov_a)
                                    .round()
                                    .clamp(0.0, 255.0)
                                    as u8;
                                frame[idx + 2] = (base_b * (1.0 - ov_a) + p[2] as f32 * ov_a)
                                    .round()
                                    .clamp(0.0, 255.0)
                                    as u8;
                            }
                        }
                    }
                    frames.push(frame);
                }
                return Some(frames);
            }
        }
    }
    // 2. Base texture multi-frame animations (all fluids using _still or base strip)
    let name = voxel.texture_name()?;
    let backup = voxel.backup_texture_name();
    let candidate_paths = [
        format!("assets/textures/blocks/{name}_still.png"),
        format!("assets/textures/blocks/{name}.png"),
        format!("assets/textures/blocks/{backup}.png"),
    ];
    let mut found_rgba: Option<&image::RgbaImage> = None;
    for p in &candidate_paths {
        if open_cached_rgba(cache, p).is_some() {
            found_rgba = cache.get(p).and_then(|o| o.as_ref());
            break;
        }
    }
    let rgba = found_rgba?;
    let (w, h) = rgba.dimensions();
    if w == 16 && h > 16 && h % 16 == 0 {
        let count = (h / 16) as usize;
        let mut frames = Vec::with_capacity(count);
        for f in 0..count {
            let mut frame = Vec::with_capacity(16 * 16 * 4);
            let y_start = (f * 16) as u32;
            for y in 0..16 {
                for x in 0..16 {
                    let p = rgba.get_pixel(x, y_start + y);
                    frame.extend_from_slice(&p.0);
                }
            }
            frames.push(frame);
        }
        Some(frames)
    } else {
        None
    }
}
