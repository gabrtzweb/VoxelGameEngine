pub mod item_paths;
pub mod render;

pub use item_paths::voxel_item_texture_path;
use render::*;
pub use render::{
    render_flat_block_icon, render_flat_frame, render_isometric_block_icon_multi,
    render_isometric_carpet_frame, render_isometric_carpet_icon_multi, render_isometric_frame,
    render_isometric_nest_icon_multi, render_isometric_slab_frame,
    render_isometric_slab_icon_multi,
};

use crate::world::{BlockShape, Voxel};
use bevy::prelude::*;
use std::collections::HashMap;

pub const ICON_SIZE: u32 = 48;
#[derive(Resource, Clone, Default)]
pub struct BlockIcons {
    icons: HashMap<Voxel, Handle<Image>>,
    fallback: Handle<Image>,
}
impl BlockIcons {
    pub fn get(&self, voxel: Voxel) -> Handle<Image> {
        self.icons
            .get(&voxel)
            .cloned()
            .unwrap_or_else(|| self.fallback.clone())
    }
}
#[derive(Resource)]
pub struct AnimatedBlockIcons {
    pub entries: Vec<AnimatedIconEntry>,
    pub timer: Timer,
}
impl Default for AnimatedBlockIcons {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            timer: Timer::from_seconds(0.125, TimerMode::Repeating),
        }
    }
}
pub struct AnimatedIconEntry {
    pub handle: Handle<Image>,
    pub frames: Vec<Vec<u8>>,
    pub current_frame: usize,
}
pub fn update_animated_block_icons(
    time: Res<Time>,
    mut animated_icons: ResMut<AnimatedBlockIcons>,
    mut images: ResMut<Assets<Image>>,
) {
    if time.delta_secs() <= 0.0 {
        return;
    }
    animated_icons.timer.tick(time.delta());
    if !animated_icons.timer.just_finished() {
        return;
    }
    for entry in &mut animated_icons.entries {
        if entry.frames.len() <= 1 {
            continue;
        }
        entry.current_frame = (entry.current_frame + 1) % entry.frames.len();
        if let Some(mut image) = images.get_mut(&entry.handle) {
            image.data = Some(entry.frames[entry.current_frame].clone());
        }
    }
}
pub struct BlockIconPlugin;
impl Plugin for BlockIconPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BlockIcons>()
            .init_resource::<AnimatedBlockIcons>()
            .add_systems(Startup, setup_block_icons)
            .add_systems(Update, update_animated_block_icons);
    }
}
pub fn setup_block_icons(
    mut images: ResMut<Assets<Image>>,
    mut block_icons: ResMut<BlockIcons>,
    mut animated_icons: ResMut<AnimatedBlockIcons>,
) {
    let mut png_cache: HashMap<String, Option<image::RgbaImage>> = HashMap::new();
    let null_raw = load_raw_16x16_by_name(
        "null_block",
        "null_block",
        [255, 0, 255, 255],
        &mut png_cache,
    );
    let null_icon = render_isometric_block_icon_multi(
        &null_raw,
        &null_raw,
        &null_raw,
        [1.0, 1.0, 1.0, 1.0],
        [1.0, 1.0, 1.0, 1.0],
    );
    let fallback_image = images.add(null_icon);
    for &voxel in &Voxel::ALL {
        if voxel.is_empty() || voxel == Voxel::Occupied || voxel == Voxel::WaterOccupied {
            continue;
        }
        // Dedicated 2D item icon texture override (e.g. for torches and handheld items)
        if let Some(item_path) = voxel_item_texture_path(voxel)
            && let Some(mut rgba) = open_cached_rgba(&mut png_cache, item_path).cloned()
        {
            let tint = voxel.tint_color();
            if tint != [1.0, 1.0, 1.0, 1.0] {
                for px in rgba.pixels_mut() {
                    if px[3] > 0 {
                        px[0] = (px[0] as f32 * tint[0]).round().clamp(0.0, 255.0) as u8;
                        px[1] = (px[1] as f32 * tint[1]).round().clamp(0.0, 255.0) as u8;
                        px[2] = (px[2] as f32 * tint[2]).round().clamp(0.0, 255.0) as u8;
                    }
                }
            }
            let (src_w, src_h) = rgba.dimensions();
            if src_h > src_w && src_h % src_w == 0 {
                let frame_count = (src_h / src_w) as usize;
                let mut icon_frames = Vec::with_capacity(frame_count);
                for f in 0..frame_count {
                    let frame_y_offset = (f as u32) * src_w;
                    let frame_rgba = extract_sub_image(&rgba, 0, frame_y_offset, src_w, src_w);
                    let frame_canvas = create_item_icon_frame(&frame_rgba);
                    icon_frames.push(frame_canvas);
                }
                let first_img = create_animated_icon_image_from_canvas(&icon_frames[0]);
                let handle = images.add(first_img);
                block_icons.icons.insert(voxel, handle.clone());
                animated_icons.entries.push(AnimatedIconEntry {
                    handle,
                    frames: icon_frames,
                    current_frame: 0,
                });
                continue;
            } else {
                let icon_image = create_item_icon_image(&rgba);
                let handle = images.add(icon_image);
                block_icons.icons.insert(voxel, handle);
                continue;
            }
        }
        let mut raw_side = if let Some(side_name) = voxel.side_texture_name() {
            load_raw_16x16_by_name(
                side_name,
                voxel.backup_texture_name(),
                voxel.fallback_color(),
                &mut png_cache,
            )
        } else {
            load_voxel_raw_16x16(voxel, &mut png_cache)
        };
        let has_grass_side_overlay = matches!(
            voxel.overlay_texture_name(),
            Some("soil_grass_side_overlay" | "rock_grass_side_overlay")
        );
        if let Some(overlay_name) = voxel.overlay_texture_name() {
            let overlay_path = format!("assets/textures/blocks/{overlay_name}.png");
            if let Some(rgba) = open_cached_rgba(&mut png_cache, &overlay_path) {
                let tint = if matches!(
                    overlay_name,
                    "soil_grass_side_overlay" | "rock_grass_side_overlay"
                ) {
                    voxel.tint_color()
                } else {
                    [1.0, 1.0, 1.0, 1.0]
                };
                let raw = rgba.as_raw();
                for idx in (0..raw_side.len().min(raw.len())).step_by(4) {
                    let ov_a = (raw[idx + 3] as f32) / 255.0;
                    if ov_a > 0.001 {
                        let ov_r = raw[idx] as f32 * tint[0];
                        let ov_g = raw[idx + 1] as f32 * tint[1];
                        let ov_b = raw[idx + 2] as f32 * tint[2];
                        let base_r = raw_side[idx] as f32;
                        let base_g = raw_side[idx + 1] as f32;
                        let base_b = raw_side[idx + 2] as f32;
                        raw_side[idx] = (base_r * (1.0 - ov_a) + ov_r * ov_a)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                        raw_side[idx + 1] = (base_g * (1.0 - ov_a) + ov_g * ov_a)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                        raw_side[idx + 2] = (base_b * (1.0 - ov_a) + ov_b * ov_a)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                    }
                }
            }
        }
        // Flat pads, wall decals, and crossmesh billboards:
        // rendered directly as crisp, flat 2D icons instead of distorted isometric cubes.
        if voxel.is_cross_billboard()
            || voxel.is_flat_pad_const()
            || voxel.is_wall_decal_const()
            || voxel.is_coral_fan()
            || matches!(voxel, Voxel::CobwebFloor | Voxel::CobwebArch)
            || voxel == Voxel::WildCactus
        {
            let side_tint = voxel.tint_color();
            let all_frames = load_voxel_all_frames_16x16(voxel, &mut png_cache);
            if let Some(frames_16x16) = all_frames.filter(|f| f.len() > 1) {
                let mut icon_frames = Vec::with_capacity(frames_16x16.len());
                for f_data in &frames_16x16 {
                    let canvas = render_flat_frame(f_data, side_tint);
                    icon_frames.push(canvas);
                }
                let first_img = create_animated_icon_image_from_canvas(&icon_frames[0]);
                let handle = images.add(first_img);
                block_icons.icons.insert(voxel, handle.clone());
                animated_icons.entries.push(AnimatedIconEntry {
                    handle,
                    frames: icon_frames,
                    current_frame: 0,
                });
            } else {
                let icon_image = render_flat_block_icon(&raw_side, side_tint);
                let handle = images.add(icon_image);
                block_icons.icons.insert(voxel, handle);
            }
            continue;
        }
        let raw_top = if let Some(top_name) = voxel.top_texture_name() {
            let mut top_bytes = load_raw_16x16_by_name(
                top_name,
                voxel.backup_texture_name(),
                voxel.fallback_color(),
                &mut png_cache,
            );
            if let Some(overlay_name) = voxel
                .overlay_texture_name()
                .filter(|&o| !matches!(o, "soil_grass_side_overlay" | "rock_grass_side_overlay"))
            {
                let overlay_path = format!("assets/textures/blocks/{overlay_name}.png");
                if let Some(rgba) = open_cached_rgba(&mut png_cache, &overlay_path) {
                    let raw = rgba.as_raw();
                    for idx in (0..top_bytes.len().min(raw.len())).step_by(4) {
                        let ov_a = (raw[idx + 3] as f32) / 255.0;
                        if ov_a > 0.001 {
                            let ov_r = raw[idx] as f32;
                            let ov_g = raw[idx + 1] as f32;
                            let ov_b = raw[idx + 2] as f32;
                            let base_r = top_bytes[idx] as f32;
                            let base_g = top_bytes[idx + 1] as f32;
                            let base_b = top_bytes[idx + 2] as f32;
                            top_bytes[idx] = (base_r * (1.0 - ov_a) + ov_r * ov_a)
                                .round()
                                .clamp(0.0, 255.0)
                                as u8;
                            top_bytes[idx + 1] = (base_g * (1.0 - ov_a) + ov_g * ov_a)
                                .round()
                                .clamp(0.0, 255.0)
                                as u8;
                            top_bytes[idx + 2] = (base_b * (1.0 - ov_a) + ov_b * ov_a)
                                .round()
                                .clamp(0.0, 255.0)
                                as u8;
                        }
                    }
                }
            }
            top_bytes
        } else if voxel.side_texture_name().is_some() {
            load_voxel_raw_16x16(voxel, &mut png_cache)
        } else {
            raw_side.clone()
        };
        let side_tint = if has_grass_side_overlay {
            [1.0, 1.0, 1.0, 1.0]
        } else {
            voxel.tint_color()
        };
        let top_tint = voxel.tint_color();
        let raw_front = if let Some(front_name) = voxel.front_texture_name() {
            load_raw_16x16_by_name(
                front_name,
                voxel.backup_texture_name(),
                voxel.fallback_color(),
                &mut png_cache,
            )
        } else {
            raw_side.clone()
        };
        let all_frames = load_voxel_all_frames_16x16(voxel, &mut png_cache);
        if let Some(frames_16x16) = all_frames.filter(|f| f.len() > 1) {
            let mut icon_frames = Vec::with_capacity(frames_16x16.len());
            for f_data in &frames_16x16 {
                let canvas = render_isometric_frame(f_data, f_data, f_data, side_tint, top_tint);
                icon_frames.push(canvas);
            }
            let first_img = create_animated_icon_image_from_canvas(&icon_frames[0]);
            let handle = images.add(first_img);
            block_icons.icons.insert(voxel, handle.clone());
            animated_icons.entries.push(AnimatedIconEntry {
                handle,
                frames: icon_frames,
                current_frame: 0,
            });
        } else {
            let icon_image = if voxel.default_shape() == BlockShape::Slab {
                render_isometric_slab_icon_multi(
                    &raw_side, &raw_top, &raw_front, side_tint, top_tint,
                )
            } else if voxel.default_shape() == BlockShape::Nest {
                render_isometric_nest_icon_multi(
                    &raw_side, &raw_top, &raw_front, side_tint, top_tint,
                )
            } else if voxel.default_shape() == BlockShape::Carpet {
                render_isometric_carpet_icon_multi(
                    &raw_side, &raw_top, &raw_front, side_tint, top_tint,
                )
            } else {
                render_isometric_block_icon_multi(
                    &raw_side, &raw_top, &raw_front, side_tint, top_tint,
                )
            };
            let handle = images.add(icon_image);
            block_icons.icons.insert(voxel, handle);
        }
    }
    block_icons.fallback = fallback_image;
    info!(
        "Generated {} 3D isometric block icons on-the-fly",
        block_icons.icons.len()
    );
}
