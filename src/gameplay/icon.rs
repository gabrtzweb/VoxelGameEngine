use crate::world::{BlockShape, Voxel};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::{collections::HashMap, path::Path};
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
    let null_raw = load_raw_16x16_by_name("null_block", "null_block", [255, 0, 255, 255]);
    let null_icon = render_isometric_block_icon_multi(
        &null_raw,
        &null_raw,
        &null_raw,
        [1.0, 1.0, 1.0, 1.0],
        [1.0, 1.0, 1.0, 1.0],
    );
    let mut fallback_image = Some(images.add(null_icon));
    for &voxel in &Voxel::ALL {
        if voxel.is_empty() || voxel == Voxel::Occupied || voxel == Voxel::WaterOccupied {
            continue;
        }
        // Dedicated 2D item icon texture override (e.g. for torches and handheld items)
        if let Some(item_path) = voxel_item_texture_path(voxel)
            && Path::new(item_path).exists()
            && let Ok(img) = image::open(item_path)
        {
            let rgba = img.into_rgba8();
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
                let first_img = create_icon_image_from_canvas(&icon_frames[0]);
                let handle = images.add(first_img);
                if fallback_image.is_none() {
                    fallback_image = Some(handle.clone());
                }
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
                if fallback_image.is_none() {
                    fallback_image = Some(handle.clone());
                }
                block_icons.icons.insert(voxel, handle);
                continue;
            }
        }
        let mut raw_side = if let Some(side_name) = voxel.side_texture_name() {
            load_raw_16x16_by_name(
                side_name,
                voxel.backup_texture_name(),
                voxel.fallback_color(),
            )
        } else {
            load_voxel_raw_16x16(voxel)
        };
        let is_grass = voxel.is_grass_soil();
        if let Some(overlay_name) = voxel.overlay_texture_name() {
            let overlay_path = format!("assets/textures/blocks/{overlay_name}.png");
            if Path::new(&overlay_path).exists()
                && let Ok(img) = image::open(&overlay_path)
            {
                let rgba = img.into_rgba8();
                let tint = if matches!(
                    overlay_name,
                    "soil_grass_side_overlay" | "rock_grass_side_overlay"
                ) {
                    voxel.tint_color()
                } else {
                    [1.0, 1.0, 1.0, 1.0]
                };
                let raw = rgba.into_raw();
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
            || voxel == Voxel::VegeCactus
        {
            let side_tint = voxel.tint_color();
            let all_frames = load_voxel_all_frames_16x16(voxel);
            if let Some(frames_16x16) = all_frames.filter(|f| f.len() > 1) {
                let mut icon_frames = Vec::with_capacity(frames_16x16.len());
                for f_data in &frames_16x16 {
                    let canvas = render_flat_frame(f_data, side_tint);
                    icon_frames.push(canvas);
                }
                let first_img = create_icon_image_from_canvas(&icon_frames[0]);
                let handle = images.add(first_img);
                if fallback_image.is_none() {
                    fallback_image = Some(handle.clone());
                }
                block_icons.icons.insert(voxel, handle.clone());
                animated_icons.entries.push(AnimatedIconEntry {
                    handle,
                    frames: icon_frames,
                    current_frame: 0,
                });
            } else {
                let icon_image = render_flat_block_icon(&raw_side, side_tint);
                let handle = images.add(icon_image);
                if fallback_image.is_none() {
                    fallback_image = Some(handle.clone());
                }
                block_icons.icons.insert(voxel, handle);
            }
            continue;
        }
        let raw_top = if let Some(top_name) = voxel.top_texture_name() {
            let mut top_bytes = load_raw_16x16_by_name(
                top_name,
                voxel.backup_texture_name(),
                voxel.fallback_color(),
            );
            if let Some(overlay_name) = voxel
                .overlay_texture_name()
                .filter(|&o| !matches!(o, "soil_grass_side_overlay" | "rock_grass_side_overlay"))
            {
                let overlay_path = format!("assets/textures/blocks/{overlay_name}.png");
                if Path::new(&overlay_path).exists()
                    && let Ok(img) = image::open(&overlay_path)
                {
                    let rgba = img.into_rgba8();
                    let raw = rgba.into_raw();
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
            load_voxel_raw_16x16(voxel)
        } else {
            raw_side.clone()
        };
        let side_tint = if is_grass {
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
            )
        } else {
            raw_side.clone()
        };
        let all_frames = load_voxel_all_frames_16x16(voxel);
        if let Some(frames_16x16) = all_frames.filter(|f| f.len() > 1) {
            let mut icon_frames = Vec::with_capacity(frames_16x16.len());
            for f_data in &frames_16x16 {
                let canvas = render_isometric_frame(f_data, f_data, f_data, side_tint, top_tint);
                icon_frames.push(canvas);
            }
            let first_img = create_icon_image_from_canvas(&icon_frames[0]);
            let handle = images.add(first_img);
            if fallback_image.is_none() {
                fallback_image = Some(handle.clone());
            }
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
            if fallback_image.is_none() {
                fallback_image = Some(handle.clone());
            }
            block_icons.icons.insert(voxel, handle);
        }
    }
    if let Some(fb) = fallback_image {
        block_icons.fallback = fb;
    }
    info!(
        "Generated {} 3D isometric block icons on-the-fly",
        block_icons.icons.len()
    );
}
fn load_voxel_raw_16x16(voxel: Voxel) -> Vec<u8> {
    let backup = voxel.backup_texture_name();
    if let Some(name) = voxel.texture_name() {
        load_raw_16x16_by_name(name, backup, voxel.fallback_color())
    } else {
        load_raw_16x16_by_name(backup, "null_block", voxel.fallback_color())
    }
}
fn load_raw_16x16_by_name(name: &str, backup_name: &str, fallback_color: [u8; 4]) -> Vec<u8> {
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
        if Path::new(path).exists()
            && let Ok(img) = image::open(path)
        {
            let rgba = img.into_rgba8();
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
fn solid_raw_16x16(color: [u8; 4]) -> Vec<u8> {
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
        side_16x16, top_16x16, front_16x16, side_tint, top_tint, 11.5, 6.0, 4.0,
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
        side_16x16, top_16x16, front_16x16, side_tint, top_tint, 13.0, 3.0, 2.0,
    )
}

#[allow(clippy::too_many_arguments)]
fn render_isometric_thin_frame(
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
fn apply_icon_tint(tex_byte: u8, tint_c: f32) -> f32 {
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
fn create_icon_image_from_canvas(canvas: &[u8]) -> Image {
    let mut image = Image::new_fill(
        Extent3d {
            width: ICON_SIZE,
            height: ICON_SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        canvas,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    image
}
fn apply_silhouette_outline(canvas: &mut [u8]) {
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
pub fn voxel_item_texture_path(voxel: Voxel) -> Option<&'static str> {
    match voxel {
        Voxel::EmitTorchBlue => Some("assets/textures/items/item_emit_blue_torch.png"),
        Voxel::EmitTorchGreen => Some("assets/textures/items/item_emit_green_torch.png"),
        Voxel::EmitTorchRed => Some("assets/textures/items/item_emit_red_torch.png"),
        Voxel::EmitTorchWarm => Some("assets/textures/items/item_emit_warm_torch.png"),
        Voxel::EmitTorchFire => Some("assets/textures/items/item_emit_torch.png"),
        Voxel::BambooStalk => Some("assets/textures/items/item_tree_bamboo_stalk.png"),
        Voxel::BambooLeaves => Some("assets/textures/items/item_tree_bamboo_leaves.png"),
        Voxel::PebbleChert => Some("assets/textures/items/item_pebble_chert.png"),
        Voxel::PebbleChertCluster => Some("assets/textures/items/item_pebble_chert_cluster.png"),
        Voxel::PebbleFlint => Some("assets/textures/items/item_pebble_flint.png"),
        Voxel::PebbleFlintCluster => Some("assets/textures/items/item_pebble_flint_cluster.png"),
        Voxel::PebbleQuartz => Some("assets/textures/items/item_pebble_quartz.png"),
        Voxel::PebbleQuartzCluster => Some("assets/textures/items/item_pebble_quartz_cluster.png"),
        Voxel::AndesiteRubble => Some("assets/textures/items/item_rubble_andesite.png"),
        Voxel::ArgilliteRubble => Some("assets/textures/items/item_rubble_argillite.png"),
        Voxel::BasaltRubble => Some("assets/textures/items/item_rubble_basalt.png"),
        Voxel::ChalkRubble => Some("assets/textures/items/item_rubble_chalk.png"),
        Voxel::DolomiteRubble => Some("assets/textures/items/item_rubble_dolomite.png"),
        Voxel::GabbroRubble => Some("assets/textures/items/item_rubble_gabbro.png"),
        Voxel::GraniteRubble => Some("assets/textures/items/item_rubble_granite.png"),
        Voxel::LimestoneRubble => Some("assets/textures/items/item_rubble_limestone.png"),
        Voxel::MarbleRubble => Some("assets/textures/items/item_rubble_marble.png"),
        Voxel::SandstoneRubble => Some("assets/textures/items/item_rubble_sandstone.png"),
        Voxel::SandstoneDuneRubble => Some("assets/textures/items/item_rubble_sandstone_dune.png"),
        Voxel::SandstoneRedRubble => Some("assets/textures/items/item_rubble_sandstone_red.png"),
        Voxel::SandstonePinkRubble => Some("assets/textures/items/item_rubble_sandstone_pink.png"),
        Voxel::SandstoneBlackRubble => Some("assets/textures/items/item_rubble_sandstone_black.png"),
        Voxel::SandstoneWhiteRubble => {
            Some("assets/textures/items/item_rubble_sandstone_white.png")
        }
        Voxel::SlateRubble => Some("assets/textures/items/item_rubble_slate.png"),
        Voxel::Kelp => Some("assets/textures/blocks/vege_kelp_plant.png"),
        Voxel::SpeleothemBlueIce => Some("assets/textures/blocks/speleothem_blue_ice_up_tip.png"),
        Voxel::SpeleothemCalcite => Some("assets/textures/blocks/speleothem_calcite_up_tip.png"),
        Voxel::SpeleothemKarst => Some("assets/textures/blocks/speleothem_karst_up_tip.png"),
        Voxel::SpeleothemSaltStraw => {
            Some("assets/textures/blocks/speleothem_pink_salt_straw_up_top.png")
        }
        Voxel::ObsidianSpike => Some("assets/textures/blocks/speleothem_obsidian_spike_up_top.png"),
        // Agricultural Seeds & Items (Phase 12)
        Voxel::ItemWheatSeeds => Some("assets/textures/items/seed_wheat.png"),
        Voxel::ItemBarleySeeds => Some("assets/textures/items/seed_barley.png"),
        Voxel::ItemBeetrootSeeds => Some("assets/textures/items/seed_beetroot.png"),
        Voxel::ItemCabbageSeeds => Some("assets/textures/items/seed_cabbage.png"),
        Voxel::ItemPepperSeeds => Some("assets/textures/items/seed_pepper.png"),
        Voxel::ItemTomatoSeeds => Some("assets/textures/items/seed_tomato.png"),
        Voxel::ItemCoffeeSeeds => Some("assets/textures/items/seed_coffee.png"),
        Voxel::ItemMelonSeeds => Some("assets/textures/items/seed_melon.png"),
        Voxel::ItemPumpkinSeeds => Some("assets/textures/items/seed_pumpkin.png"),
        Voxel::ItemWheat => Some("assets/textures/items/food_wheat.png"),
        Voxel::ItemBarley => Some("assets/textures/items/food_barley.png"),
        Voxel::ItemRice => Some("assets/textures/items/food_rice.png"),
        Voxel::ItemCorn => Some("assets/textures/items/food_corn.png"),
        Voxel::ItemCarrot => Some("assets/textures/items/food_carrot.png"),
        Voxel::ItemPotato => Some("assets/textures/items/food_potato.png"),
        Voxel::ItemBeetroot => Some("assets/textures/items/food_beetroot.png"),
        Voxel::ItemOnion => Some("assets/textures/items/food_onion.png"),
        Voxel::ItemGarlicBulb => Some("assets/textures/items/food_garlic_bulb.png"),
        Voxel::ItemCabbage => Some("assets/textures/items/food_cabbage.png"),
        Voxel::ItemLettuce => Some("assets/textures/items/food_lettuce.png"),
        Voxel::ItemPepper => Some("assets/textures/items/food_pepper.png"),
        Voxel::ItemTomato => Some("assets/textures/items/food_tomato.png"),
        Voxel::ItemCoffeeBerries => Some("assets/textures/items/food_coffee_berries.png"),
        Voxel::ItemCoffeeBeans => Some("assets/textures/items/food_coffee_beans.png"),
        Voxel::ItemMelonSlice => Some("assets/textures/items/food_melon_slice.png"),
        Voxel::ItemPumpkinSlice => Some("assets/textures/items/food_pumpkin_slice.png"),
        Voxel::ItemSugarCane => Some("assets/textures/items/drop_sugar_cane.png"),
        Voxel::ItemSugar => Some("assets/textures/items/food_sugar.png"),
        Voxel::ItemBoneMeal => Some("assets/textures/items/craft_bone_meal.png"),
        Voxel::StickPile => Some("assets/textures/items/item_stick_pile.png"),
        Voxel::ItemStick => Some("assets/textures/items/drop_stick.png"),
        Voxel::ItemCocoaBeans
        | Voxel::CropCocoaStage0
        | Voxel::CropCocoaStage1
        | Voxel::CropCocoaStage2 => Some("assets/textures/items/food_cocoa_beans.png"),
        Voxel::ItemCoconut
        | Voxel::CropCoconutStage0
        | Voxel::CropCoconutStage1
        | Voxel::CropCoconutStage2 => Some("assets/textures/items/food_coconut.png"),
        Voxel::VegeLeafLitter => Some("assets/textures/items/item_leaf_litter.png"),
        Voxel::Campfire | Voxel::CampfireUnlit => {
            Some("assets/textures/items/item_deco_campfire.png")
        }
        Voxel::ItemFlintShard => Some("assets/textures/items/craft_flint_shard.png"),
        Voxel::ItemPlantFiber => Some("assets/textures/items/drop_plant_fiber.png"),
        Voxel::ItemPlantString => Some("assets/textures/items/craft_plant_string.png"),
        Voxel::ToolFireStarter => Some("assets/textures/items/tool_fire_starter.png"),
        Voxel::ToolFlintAxe => Some("assets/textures/items/tool_flint_axe.png"),
        Voxel::ToolFlintHammer => Some("assets/textures/items/tool_flint_hammer.png"),
        Voxel::ToolFlintHoe => Some("assets/textures/items/tool_flint_hoe.png"),
        Voxel::ToolFlintKnife => Some("assets/textures/items/tool_flint_knife.png"),
        Voxel::ToolFlintPickaxe => Some("assets/textures/items/tool_flint_pickaxe.png"),
        Voxel::ToolFlintShears => Some("assets/textures/items/tool_flint_shears.png"),
        Voxel::ToolFlintShovel => Some("assets/textures/items/tool_flint_shovel.png"),
        Voxel::FlowerPot => Some("assets/textures/items/item_flower_pot.png"),
        Voxel::Globe => Some("assets/textures/items/item_globe.png"),
        Voxel::Candle | Voxel::CandleLit => Some("assets/textures/items/item_candle.png"),
        Voxel::ToolFlintSpear => Some("assets/textures/items/tool_flint_spear.png"),
        Voxel::ToolCeramicBucketEmpty => Some("assets/textures/items/tool_ceramic_bucket_empty.png"),
        Voxel::ToolCeramicBucketWater => Some("assets/textures/items/tool_ceramic_bucket_water.png"),
        Voxel::ToolCeramicBucketSpringWater => Some("assets/textures/items/tool_ceramic_bucket_spring_water.png"),
        Voxel::ToolCeramicBucketMilk => Some("assets/textures/items/tool_ceramic_bucket_milk.png"),
        Voxel::ToolCeramicBucketBlood => Some("assets/textures/items/tool_ceramic_bucket_blood.png"),
        Voxel::ToolIronBucketEmpty => Some("assets/textures/items/tool_iron_bucket_empty.png"),
        Voxel::ToolIronBucketWater => Some("assets/textures/items/tool_iron_bucket_water.png"),
        Voxel::ToolIronBucketSpringWater => Some("assets/textures/items/tool_iron_bucket_spring_water.png"),
        Voxel::ToolIronBucketMilk => Some("assets/textures/items/tool_iron_bucket_milk.png"),
        Voxel::ToolIronBucketLava => Some("assets/textures/items/tool_iron_bucket_lava.png"),
        Voxel::ToolIronBucketCoreMagma => Some("assets/textures/items/tool_iron_bucket_core_magma.png"),
        Voxel::ToolIronBucketMolten => Some("assets/textures/items/tool_iron_bucket_molten.png"),
        Voxel::ToolIronBucketAcid => Some("assets/textures/items/tool_iron_bucket_acid.png"),
        Voxel::ToolIronBucketBlood => Some("assets/textures/items/tool_iron_bucket_blood.png"),
        Voxel::ToolIronBucketOoze => Some("assets/textures/items/tool_iron_bucket_ooze.png"),
        Voxel::ToolIronBucketSludge => Some("assets/textures/items/tool_iron_bucket_sludge.png"),
        Voxel::ToolIronBucketTar => Some("assets/textures/items/tool_iron_bucket_tar.png"),
        Voxel::CraftBook => Some("assets/textures/items/craft_book.png"),
        Voxel::CraftString => Some("assets/textures/items/craft_string.png"),
        Voxel::CraftStraw => Some("assets/textures/items/craft_straw.png"),
        Voxel::CraftRope => Some("assets/textures/items/craft_rope.png"),
        Voxel::CraftPaper => Some("assets/textures/items/craft_paper.png"),
        Voxel::CraftCeramic => Some("assets/textures/items/craft_ceramic.png"),
        Voxel::CraftClayBrickBlue => Some("assets/textures/items/craft_clay_brick_blue.png"),
        Voxel::CraftClayBrickRed => Some("assets/textures/items/craft_clay_brick_red.png"),
        Voxel::CraftClayBrickWhite => Some("assets/textures/items/craft_clay_brick_white.png"),
        Voxel::CraftClayBrickYellow => Some("assets/textures/items/craft_clay_brick_yellow.png"),
        Voxel::DropClayClumpBlue => Some("assets/textures/items/drop_clay_clump_blue.png"),
        Voxel::DropClayClumpRed => Some("assets/textures/items/drop_clay_clump_red.png"),
        Voxel::DropClayClumpWhite => Some("assets/textures/items/drop_clay_clump_white.png"),
        Voxel::DropClayClumpYellow => Some("assets/textures/items/drop_clay_clump_yellow.png"),
        Voxel::DropSandCommon => Some("assets/textures/items/drop_sand_common.png"),
        Voxel::DropSandDune => Some("assets/textures/items/drop_sand_dune.png"),
        Voxel::DropSandRed => Some("assets/textures/items/drop_sand_red.png"),
        Voxel::DropSandWhite => Some("assets/textures/items/drop_sand_white.png"),
        Voxel::DropSandPink => Some("assets/textures/items/drop_sand_pink.png"),
        Voxel::DropSandBlack => Some("assets/textures/items/drop_sand_black.png"),
        Voxel::DropKelp => Some("assets/textures/items/drop_kelp.png"),
        Voxel::DropBullKelp => Some("assets/textures/items/drop_bull_kelp.png"),
        Voxel::DropSlimeClump => Some("assets/textures/items/drop_slime_clump.png"),
        Voxel::DropJellyClump => Some("assets/textures/items/drop_jelly_clump.png"),
        Voxel::DropHoneyClump => Some("assets/textures/items/drop_honey_clump.png"),
        Voxel::DropBone => Some("assets/textures/items/drop_bone.png"),
        Voxel::DropFeather => Some("assets/textures/items/drop_feather.png"),
        Voxel::DropLeather => Some("assets/textures/items/drop_leather.png"),
        Voxel::DropRabbitHide => Some("assets/textures/items/drop_rabbit_hide.png"),
        Voxel::DropRabbitFoot => Some("assets/textures/items/drop_rabbit_foot.png"),
        Voxel::DropRicePanicle => Some("assets/textures/items/drop_rice_panicle.png"),
        Voxel::DropNautilusShell => Some("assets/textures/items/drop_nautilus_shell.png"),
        Voxel::DropMossClump => Some("assets/textures/items/drop_moss_clump.png"),
        Voxel::DropTallow => Some("assets/textures/items/drop_tallow.png"),
        Voxel::DropHoneycomb => Some("assets/textures/items/drop_honeycomb.png"),
        Voxel::EquipQuiver => Some("assets/textures/items/equip_quiver.png"),
        Voxel::CraftCharcoal => Some("assets/textures/items/craft_charcoal.png"),
        Voxel::CraftCopperIngot => Some("assets/textures/items/craft_copper_ingot.png"),
        Voxel::CraftIronIngot => Some("assets/textures/items/craft_iron_ingot.png"),
        Voxel::CraftSilverIngot => Some("assets/textures/items/craft_silver_ingot.png"),
        Voxel::CraftGoldIngot => Some("assets/textures/items/craft_gold_ingot.png"),
        Voxel::CraftSulfurPowder => Some("assets/textures/items/craft_sulfur_powder.png"),
        Voxel::CraftUraniumRod => Some("assets/textures/items/craft_uranium_rod.png"),
        Voxel::DropRawCoal => Some("assets/textures/items/drop_raw_coal.png"),
        Voxel::DropRawCopper => Some("assets/textures/items/drop_raw_copper.png"),
        Voxel::DropRawIron => Some("assets/textures/items/drop_raw_iron.png"),
        Voxel::DropRawSilver => Some("assets/textures/items/drop_raw_silver.png"),
        Voxel::DropRawGold => Some("assets/textures/items/drop_raw_gold.png"),
        Voxel::DropRawSulfur => Some("assets/textures/items/drop_raw_sulfur.png"),
        Voxel::DropRawUranium => Some("assets/textures/items/drop_raw_uranium.png"),
        Voxel::DropGemDiamond => Some("assets/textures/items/drop_gem_diamond.png"),
        Voxel::DropGemEmerald => Some("assets/textures/items/drop_gem_emerald.png"),
        Voxel::DropGemJade => Some("assets/textures/items/drop_gem_jade.png"),
        Voxel::DropGemRuby => Some("assets/textures/items/drop_gem_ruby.png"),
        Voxel::DropGemSapphire => Some("assets/textures/items/drop_gem_sapphire.png"),
        Voxel::DropGemTopaz => Some("assets/textures/items/drop_gem_topaz.png"),
        Voxel::DropCrystalAmethystShard => Some("assets/textures/items/drop_crystal_amethyst_shard.png"),
        Voxel::DropCrystalAquamarineShard => Some("assets/textures/items/drop_crystal_aquamarine_shard.png"),
        Voxel::DropCrystalCitrineShard => Some("assets/textures/items/drop_crystal_citrine_shard.png"),
        Voxel::DropCrystalFluoriteShard => Some("assets/textures/items/drop_crystal_fluorite_shard.png"),
        Voxel::DropCrystalPinkSaltShard => Some("assets/textures/items/drop_crystal_pink_salt_shard.png"),
        Voxel::DropCrystalSeleniteShard => Some("assets/textures/items/drop_crystal_selenite_shard.png"),
        Voxel::DropMudClumpLoam => Some("assets/textures/items/drop_mud_clump_loam.png"),
        Voxel::DropMudClumpPeat => Some("assets/textures/items/drop_mud_clump_peat.png"),
        Voxel::DropMudClumpSilt => Some("assets/textures/items/drop_mud_clump_silt.png"),
        Voxel::EquipRingCopper => Some("assets/textures/items/equip_ring_copper.png"),
        Voxel::EquipRingIron => Some("assets/textures/items/equip_ring_iron.png"),
        Voxel::EquipRingSilver => Some("assets/textures/items/equip_ring_silver.png"),
        Voxel::EquipRingGold => Some("assets/textures/items/equip_ring_gold.png"),
        Voxel::EquipRingSapphire => Some("assets/textures/items/equip_ring_sapphire.png"),
        Voxel::EquipRingCitrine => Some("assets/textures/items/equip_ring_citrine.png"),
        Voxel::EquipRingJade => Some("assets/textures/items/equip_ring_jade.png"),
        Voxel::EquipRingDiamond => Some("assets/textures/items/equip_ring_diamond.png"),
        Voxel::EquipRingAmethyst => Some("assets/textures/items/equip_ring_amethyst.png"),
        Voxel::EquipRingFluorite => Some("assets/textures/items/equip_ring_fluorite.png"),
        Voxel::EquipRingAquamarine => Some("assets/textures/items/equip_ring_aquamarine.png"),
        Voxel::EquipRingSelenite => Some("assets/textures/items/equip_ring_selenite.png"),
        Voxel::EquipRingPinkSalt => Some("assets/textures/items/equip_ring_pink_salt.png"),
        Voxel::EquipRingEmerald => Some("assets/textures/items/equip_ring_emerald.png"),
        Voxel::EquipRingRuby => Some("assets/textures/items/equip_ring_ruby.png"),
        Voxel::EquipRingTopaz => Some("assets/textures/items/equip_ring_topaz.png"),
        Voxel::EquipNecklaceCopper => Some("assets/textures/items/equip_necklace_copper.png"),
        Voxel::EquipNecklaceIron => Some("assets/textures/items/equip_necklace_iron.png"),
        Voxel::EquipNecklaceSilver => Some("assets/textures/items/equip_necklace_silver.png"),
        Voxel::EquipNecklaceGold => Some("assets/textures/items/equip_necklace_gold.png"),
        Voxel::EquipNecklaceSapphire => Some("assets/textures/items/equip_necklace_sapphire.png"),
        Voxel::EquipNecklaceCitrine => Some("assets/textures/items/equip_necklace_citrine.png"),
        Voxel::EquipNecklaceJade => Some("assets/textures/items/equip_necklace_jade.png"),
        Voxel::EquipNecklaceDiamond => Some("assets/textures/items/equip_necklace_diamond.png"),
        Voxel::EquipNecklaceAmethyst => Some("assets/textures/items/equip_necklace_amethyst.png"),
        Voxel::EquipNecklaceFluorite => Some("assets/textures/items/equip_necklace_fluorite.png"),
        Voxel::EquipNecklaceAquamarine => Some("assets/textures/items/equip_necklace_aquamarine.png"),
        Voxel::EquipNecklaceSelenite => Some("assets/textures/items/equip_necklace_selenite.png"),
        Voxel::EquipNecklacePinkSalt => Some("assets/textures/items/equip_necklace_pink_salt.png"),
        Voxel::EquipNecklaceEmerald => Some("assets/textures/items/equip_necklace_emerald.png"),
        Voxel::EquipNecklaceRuby => Some("assets/textures/items/equip_necklace_ruby.png"),
        Voxel::EquipNecklaceTopaz => Some("assets/textures/items/equip_necklace_topaz.png"),
        Voxel::CraftBowl => Some("assets/textures/items/craft_bowl.png"),
        Voxel::CraftGlassBottle => Some("assets/textures/items/craft_glass_bottle.png"),
        Voxel::DrinkAppleCider => Some("assets/textures/items/drink_apple_cider.png"),
        Voxel::DrinkBerryJuice => Some("assets/textures/items/drink_berry_juice.png"),
        Voxel::DrinkCoconutWater => Some("assets/textures/items/drink_coconut_water.png"),
        Voxel::DrinkCoffee => Some("assets/textures/items/drink_coffee.png"),
        Voxel::DrinkHerbalTea => Some("assets/textures/items/drink_herbal_tea.png"),
        Voxel::DrinkHoneyBottle => Some("assets/textures/items/drink_honey_bottle.png"),
        Voxel::DrinkHotCocoa => Some("assets/textures/items/drink_hot_cocoa.png"),
        Voxel::DrinkMelonJuice => Some("assets/textures/items/drink_melon_juice.png"),
        Voxel::DrinkMilkBottle => Some("assets/textures/items/drink_milk_bottle.png"),
        Voxel::DrinkWaterBottle => Some("assets/textures/items/drink_water_bottle.png"),
        Voxel::FoodApple => Some("assets/textures/items/food_apple.png"),
        Voxel::FoodApplePie => Some("assets/textures/items/food_apple_pie.png"),
        Voxel::FoodApplePieSlice => Some("assets/textures/items/food_apple_pie_slice.png"),
        Voxel::FoodBacon => Some("assets/textures/items/food_bacon.png"),
        Voxel::FoodBaconAndEggs => Some("assets/textures/items/food_bacon_and_eggs.png"),
        Voxel::FoodBaconCooked => Some("assets/textures/items/food_bacon_cooked.png"),
        Voxel::FoodBakedPotato => Some("assets/textures/items/food_baked_potato.png"),
        Voxel::FoodBeef => Some("assets/textures/items/food_beef.png"),
        Voxel::FoodBeefCooked => Some("assets/textures/items/food_beef_cooked.png"),
        Voxel::FoodBeetrootSoup => Some("assets/textures/items/food_beetroot_soup.png"),
        Voxel::FoodBlueBerries => Some("assets/textures/items/food_blue_berries.png"),
        Voxel::FoodBread => Some("assets/textures/items/food_bread.png"),
        Voxel::FoodCake => Some("assets/textures/items/food_cake.png"),
        Voxel::FoodCakeSlice => Some("assets/textures/items/food_cake_slice.png"),
        Voxel::FoodChicken => Some("assets/textures/items/food_chicken.png"),
        Voxel::FoodChickenCooked => Some("assets/textures/items/food_chicken_cooked.png"),
        Voxel::FoodChickenCuts => Some("assets/textures/items/food_chicken_cuts.png"),
        Voxel::FoodChickenCutsCooked => Some("assets/textures/items/food_chicken_cuts_cooked.png"),
        Voxel::FoodCod => Some("assets/textures/items/food_cod.png"),
        Voxel::FoodCodCooked => Some("assets/textures/items/food_cod_cooked.png"),
        Voxel::FoodCookedRice => Some("assets/textures/items/food_cooked_rice.png"),
        Voxel::FoodCookie => Some("assets/textures/items/food_cookie.png"),
        Voxel::FoodEgg => Some("assets/textures/items/food_egg.png"),
        Voxel::FoodFriedEgg => Some("assets/textures/items/food_fried_egg.png"),
        Voxel::FoodFriedRice => Some("assets/textures/items/food_fried_rice.png"),
        Voxel::FoodFruitSalad => Some("assets/textures/items/food_fruit_salad.png"),
        Voxel::FoodGarlicBread => Some("assets/textures/items/food_garlic_bread.png"),
        Voxel::FoodHam => Some("assets/textures/items/food_ham.png"),
        Voxel::FoodHamSmoked => Some("assets/textures/items/food_ham_smoked.png"),
        Voxel::FoodMixedSalad => Some("assets/textures/items/food_mixed_salad.png"),
        Voxel::FoodMushroomStew => Some("assets/textures/items/food_mushroom_stew.png"),
        Voxel::FoodMutton => Some("assets/textures/items/food_mutton.png"),
        Voxel::FoodMuttonChops => Some("assets/textures/items/food_mutton_chops.png"),
        Voxel::FoodMuttonChopsCooked => Some("assets/textures/items/food_mutton_chops_cooked.png"),
        Voxel::FoodMuttonCooked => Some("assets/textures/items/food_mutton_cooked.png"),
        Voxel::FoodPancake => Some("assets/textures/items/food_pancake.png"),
        Voxel::FoodPorkchop => Some("assets/textures/items/food_porkchop.png"),
        Voxel::FoodPorkchopCooked => Some("assets/textures/items/food_porkchop_cooked.png"),
        Voxel::FoodPufferfish => Some("assets/textures/items/food_pufferfish.png"),
        Voxel::FoodRabbit => Some("assets/textures/items/food_rabbit.png"),
        Voxel::FoodRabbitCooked => Some("assets/textures/items/food_rabbit_cooked.png"),
        Voxel::FoodRoastedCorn => Some("assets/textures/items/food_roasted_corn.png"),
        Voxel::FoodRottenFlesh => Some("assets/textures/items/food_rotten_flesh.png"),
        Voxel::FoodSalmon => Some("assets/textures/items/food_salmon.png"),
        Voxel::FoodSalmonCooked => Some("assets/textures/items/food_salmon_cooked.png"),
        Voxel::FoodSalmonRoll => Some("assets/textures/items/food_salmon_roll.png"),
        Voxel::FoodSalmonSlice => Some("assets/textures/items/food_salmon_slice.png"),
        Voxel::FoodStuffedPumpkin => Some("assets/textures/items/food_stuffed_pumpkin.png"),
        Voxel::FoodSweetBerries => Some("assets/textures/items/food_sweet_berries.png"),
        Voxel::FoodSweetBerryCheesecake => Some("assets/textures/items/food_sweet_berry_cheesecake.png"),
        Voxel::FoodSweetBerryCheesecakeSlice => Some("assets/textures/items/food_sweet_berry_cheesecake_slice.png"),
        Voxel::FoodTropicalFish => Some("assets/textures/items/food_tropical_fish.png"),
        Voxel::FoodVegetableSoup => Some("assets/textures/items/food_vegetable_soup.png"),
        Voxel::FoodWheatDough => Some("assets/textures/items/food_wheat_dough.png"),
        _ => None,
    }
}
fn create_item_icon_image(rgba: &image::RgbaImage) -> Image {
    let canvas = create_item_icon_frame(rgba);
    create_icon_image_from_canvas(&canvas)
}
fn create_item_icon_frame(rgba: &image::RgbaImage) -> Vec<u8> {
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
fn extract_sub_image(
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
fn load_voxel_all_frames_16x16(voxel: Voxel) -> Option<Vec<Vec<u8>>> {
    // 1. Check if voxel has a multi-frame animated overlay (e.g. Onyx and Opal glimmer)
    if let Some(ov_name) = voxel.overlay_texture_name() {
        let ov_path = format!("assets/textures/blocks/{ov_name}.png");
        if Path::new(&ov_path).exists()
            && let Ok(ov_img) = image::open(&ov_path)
        {
            let ov_rgba = ov_img.into_rgba8();
            let (ov_w, ov_h) = ov_rgba.dimensions();
            if ov_w == 16 && ov_h > 16 && ov_h % 16 == 0 {
                let frame_count = (ov_h / 16) as usize;
                let base_side = if let Some(side_name) = voxel.side_texture_name() {
                    load_raw_16x16_by_name(
                        side_name,
                        voxel.backup_texture_name(),
                        voxel.fallback_color(),
                    )
                } else {
                    load_voxel_raw_16x16(voxel)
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
    let path = candidate_paths
        .into_iter()
        .find(|p| Path::new(p).exists())?;
    let img = image::open(&path).ok()?;
    let rgba = img.into_rgba8();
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
