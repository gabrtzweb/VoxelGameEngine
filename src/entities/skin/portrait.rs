use bevy::{
    asset::RenderAssetUsages,
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use image::RgbaImage;
use std::collections::HashMap;

use super::super::rig::model::{BoneDef, EntityModelDef, cube_quads_px, euler_xyz_deg};

const PORTRAIT_SIZE: usize = 64;

/// Software-renders an isometric 3/4 portrait of a mob's actual 3D model and texture
/// into a crisp `64x64` Nearest-filtered transparent RGBA Bevy `Image`.
pub fn render_model_portrait(def: &EntityModelDef, tex: &RgbaImage) -> Image {
    let bone_map: HashMap<&str, &BoneDef> =
        def.bones.iter().map(|b| (b.name.as_str(), b)).collect();

    // Collect world-space quads (model pixel units, Y-up, -Z forward)
    let mut quads: Vec<([Vec3; 4], [[f32; 2]; 4], Vec3)> = Vec::new();
    for bone in &def.bones {
        if bone.cubes.is_empty() {
            continue;
        }
        let mut chain: Vec<&BoneDef> = Vec::new();
        let mut cur = Some(bone.name.as_str());
        while let Some(name) = cur {
            if let Some(&b) = bone_map.get(name) {
                chain.push(b);
                cur = b.parent.as_deref();
            } else {
                break;
            }
        }
        let bpiv = Vec3::from_array(bone.pivot);
        for cube in &bone.cubes {
            for (_dir, mut verts, rect, mut nrm) in cube_quads_px(cube, bpiv) {
                for v in &mut verts {
                    *v += bpiv;
                }
                for b in &chain {
                    let piv = Vec3::from_array(b.pivot);
                    let sc = Vec3::from_array(b.scale);
                    let br = b.rotation;
                    let has_rot = br[0].abs() > 1e-4 || br[1].abs() > 1e-4 || br[2].abs() > 1e-4;
                    let has_scale = (sc.x - 1.0).abs() > 1e-4
                        || (sc.y - 1.0).abs() > 1e-4
                        || (sc.z - 1.0).abs() > 1e-4;
                    if has_rot || has_scale {
                        let q = if has_rot {
                            euler_xyz_deg(br)
                        } else {
                            Quat::IDENTITY
                        };
                        for v in &mut verts {
                            *v = piv + q * ((*v - piv) * sc);
                        }
                        if has_rot {
                            nrm = q * nrm;
                        }
                    }
                }
                let uvs = [
                    [rect[0], rect[3]],
                    [rect[2], rect[3]],
                    [rect[2], rect[1]],
                    [rect[0], rect[1]],
                ];
                quads.push((verts, uvs, nrm.normalize_or_zero()));
            }
        }
    }

    let mut rgba = vec![0u8; PORTRAIT_SIZE * PORTRAIT_SIZE * 4];
    if !quads.is_empty() {
        let yaw = (-38.0f32).to_radians();
        let pitch = (22.0f32).to_radians();
        let (sy, cy) = (-yaw).sin_cos();
        let (sx, cx) = pitch.sin_cos();

        let project = |p: Vec3| -> Vec3 {
            let x1 = p.x * cy + p.z * sy;
            let z1 = -p.x * sy + p.z * cy;
            let y2 = p.y * cx - z1 * sx;
            let z2 = p.y * sx + z1 * cx;
            Vec3::new(x1, y2, -z2)
        };

        let mut min_x = f32::INFINITY;
        let mut max_x = f32::NEG_INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_y = f32::NEG_INFINITY;
        for (verts, _, _) in &quads {
            for &v in verts {
                let p = project(v);
                min_x = min_x.min(p.x);
                max_x = max_x.max(p.x);
                min_y = min_y.min(p.y);
                max_y = max_y.max(p.y);
            }
        }

        let span = (max_x - min_x).max(max_y - min_y).max(1e-3);
        let scale = (PORTRAIT_SIZE as f32 * 0.84) / span;
        let mid_x = (min_x + max_x) * 0.5;
        let mid_y = (min_y + max_y) * 0.5;
        let half = PORTRAIT_SIZE as f32 * 0.5;

        let mut zbuf = vec![f32::NEG_INFINITY; PORTRAIT_SIZE * PORTRAIT_SIZE];
        let (tw, th) = tex.dimensions();
        let su = tw as f32 / def.tex_width.max(1.0);
        let sv = th as f32 / def.tex_height.max(1.0);
        let light_dir = Vec3::new(0.45, 0.72, -0.52).normalize();

        let raster_tri = |p0: Vec3,
                          p1: Vec3,
                          p2: Vec3,
                          uv0: [f32; 2],
                          uv1: [f32; 2],
                          uv2: [f32; 2],
                          shade: f32,
                          zbuf: &mut [f32],
                          rgba: &mut [u8]| {
            let x0 = (p0.x - mid_x) * scale + half;
            let y0 = half - (p0.y - mid_y) * scale;
            let x1 = (p1.x - mid_x) * scale + half;
            let y1 = half - (p1.y - mid_y) * scale;
            let x2 = (p2.x - mid_x) * scale + half;
            let y2 = half - (p2.y - mid_y) * scale;

            let denom = (y1 - y2) * (x0 - x2) + (x2 - x1) * (y0 - y2);
            if denom.abs() < 1e-6 {
                return;
            }
            let inv_d = 1.0 / denom;
            let bx0 = x0.min(x1).min(x2).floor().max(0.0) as usize;
            let bx1 = x0
                .max(x1)
                .max(x2)
                .ceil()
                .min((PORTRAIT_SIZE - 1) as f32) as usize;
            let by0 = y0.min(y1).min(y2).floor().max(0.0) as usize;
            let by1 = y0
                .max(y1)
                .max(y2)
                .ceil()
                .min((PORTRAIT_SIZE - 1) as f32) as usize;

            let tw_i = tw as i32;
            let th_i = th as i32;
            for py in by0..=by1 {
                for px in bx0..=bx1 {
                    let fx = px as f32 + 0.5;
                    let fy = py as f32 + 0.5;
                    let w0 = ((y1 - y2) * (fx - x2) + (x2 - x1) * (fy - y2)) * inv_d;
                    let w1 = ((y2 - y0) * (fx - x2) + (x0 - x2) * (fy - y2)) * inv_d;
                    let w2 = 1.0 - w0 - w1;
                    if w0 < -1e-4 || w1 < -1e-4 || w2 < -1e-4 {
                        continue;
                    }
                    let z = w0 * p0.z + w1 * p1.z + w2 * p2.z;
                    let idx = py * PORTRAIT_SIZE + px;
                    if z <= zbuf[idx] {
                        continue;
                    }
                    let u = w0 * uv0[0] + w1 * uv1[0] + w2 * uv2[0];
                    let v = w0 * uv0[1] + w1 * uv1[1] + w2 * uv2[1];
                    let iu = (u.floor() as i32).rem_euclid(tw_i) as u32;
                    let iv = (v.floor() as i32).rem_euclid(th_i) as u32;
                    let pix = tex.get_pixel(iu, iv);
                    if pix[3] < 128 {
                        continue;
                    }
                    zbuf[idx] = z;
                    let oi = idx * 4;
                    rgba[oi] = (pix[0] as f32 * shade).min(255.0) as u8;
                    rgba[oi + 1] = (pix[1] as f32 * shade).min(255.0) as u8;
                    rgba[oi + 2] = (pix[2] as f32 * shade).min(255.0) as u8;
                    rgba[oi + 3] = 255;
                }
            }
        };

        for (verts, uvs, nrm) in quads {
            let p = [
                project(verts[0]),
                project(verts[1]),
                project(verts[2]),
                project(verts[3]),
            ];
            let n_cam = project(nrm);
            let mut nd = nrm.dot(light_dir);
            if n_cam.z < 0.0 {
                nd = -nd;
            }
            let shade = 0.62 + 0.38 * nd.max(0.0);
            let uvs_s = [
                [uvs[0][0] * su, uvs[0][1] * sv],
                [uvs[1][0] * su, uvs[1][1] * sv],
                [uvs[2][0] * su, uvs[2][1] * sv],
                [uvs[3][0] * su, uvs[3][1] * sv],
            ];
            raster_tri(
                p[0], p[1], p[2], uvs_s[0], uvs_s[1], uvs_s[2], shade, &mut zbuf, &mut rgba,
            );
            raster_tri(
                p[0], p[2], p[3], uvs_s[0], uvs_s[2], uvs_s[3], shade, &mut zbuf, &mut rgba,
            );
        }
    }

    let mut img = Image::new(
        Extent3d {
            width: PORTRAIT_SIZE as u32,
            height: PORTRAIT_SIZE as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        mipmap_filter: ImageFilterMode::Nearest,
        ..default()
    });
    img
}
