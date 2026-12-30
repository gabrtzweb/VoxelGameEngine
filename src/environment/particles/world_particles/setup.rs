use super::*;
use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
    render::{
        mesh::{Indices, PrimitiveTopology},
        render_resource::{Extent3d, TextureDimension, TextureFormat},
    },
};

/// Builds a crisp nearest-neighbor texture atlas from all 27 world particle PNGs and spawns
/// the single batched mesh entity used to render bubbles, dust, fireflies, pollen, splashes, and smoke.
pub fn setup_world_particles(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut atlas_bytes = vec![0u8; ATLAS_W * ATLAS_H * 4];
    let mut uv_rects = [[0.0f32; 4]; TOTAL_WORLD_SPRITES];
    let cols = ATLAS_W / ATLAS_CELL;

    for (idx, path) in WORLD_PARTICLE_FILES.iter().enumerate() {
        let col = idx % cols;
        let row = idx / cols;
        let ox = col * ATLAS_CELL;
        let oy = row * ATLAS_CELL;

        let (w, h) = if let Ok(img) = image::open(path) {
            let rgba = img.to_rgba8();
            let (iw, ih) = rgba.dimensions();
            let cw = (iw as usize).min(ATLAS_CELL);
            let ch = (ih as usize).min(ATLAS_CELL);
            let is_ember = (SPRITE_EMBER_START..SPRITE_EMBER_START + 3).contains(&idx);
            for py in 0..ch {
                for px in 0..cw {
                    let mut src = rgba.get_pixel(px as u32, py as u32).0;
                    if is_ember {
                        // Convert ember sprites to luminance so vertex colors tint them cleanly
                        // for Campfire, Lava, and all 4 Elemental Fire colors.
                        let lum = src[0].max(src[1]).max(src[2]);
                        src[0] = lum;
                        src[1] = lum;
                        src[2] = lum;
                    }
                    let dst_idx = ((oy + py) * ATLAS_W + (ox + px)) * 4;
                    atlas_bytes[dst_idx..dst_idx + 4].copy_from_slice(&src);
                }
            }
            (cw, ch)
        } else {
            (8, 8)
        };

        uv_rects[idx] = [
            ox as f32 / ATLAS_W as f32,
            oy as f32 / ATLAS_H as f32,
            (ox + w) as f32 / ATLAS_W as f32,
            (oy + h) as f32 / ATLAS_H as f32,
        ];
    }

    // Slice 3 butterfly vertical flipbook strips (9x27 -> 3 frames of 9x9 each) into cells 45..54
    for (v_idx, path) in BUTTERFLY_STRIP_FILES.iter().enumerate() {
        let opened = image::open(path).ok().map(|i| i.to_rgba8());
        for frame in 0..3 {
            let idx = SPRITE_BUTTERFLY_START + v_idx * 3 + frame;
            let col = idx % cols;
            let row = idx / cols;
            let ox = col * ATLAS_CELL;
            let oy = row * ATLAS_CELL;
            let (w, h) = if let Some(ref rgba) = opened {
                let (iw, ih) = rgba.dimensions();
                let fh = (ih / 3).max(1) as usize;
                let cw = (iw as usize).min(ATLAS_CELL);
                let ch = fh.min(ATLAS_CELL);
                let src_y0 = frame * fh;
                for py in 0..ch {
                    for px in 0..cw {
                        let src = rgba.get_pixel(px as u32, (src_y0 + py) as u32).0;
                        let dst_idx = ((oy + py) * ATLAS_W + (ox + px)) * 4;
                        atlas_bytes[dst_idx..dst_idx + 4].copy_from_slice(&src);
                    }
                }
                (cw, ch)
            } else {
                (9, 9)
            };
            uv_rects[idx] = [
                ox as f32 / ATLAS_W as f32,
                oy as f32 / ATLAS_H as f32,
                (ox + w) as f32 / ATLAS_W as f32,
                (oy + h) as f32 / ATLAS_H as f32,
            ];
        }
    }

    // Pack 4 Bone Meal sparkle & botanical mote sprites into cells 60..64
    for (i, path) in BONEMEAL_PARTICLE_FILES.iter().enumerate() {
        let idx = SPRITE_BONEMEAL_START + i;
        let col = idx % cols;
        let row = idx / cols;
        let ox = col * ATLAS_CELL;
        let oy = row * ATLAS_CELL;
        let (w, h) = if let Ok(img) = image::open(path) {
            let rgba = img.to_rgba8();
            let (iw, ih) = rgba.dimensions();
            let cw = (iw as usize).min(ATLAS_CELL);
            let ch = (ih as usize).min(ATLAS_CELL);
            let is_ember = (SPRITE_EMBER_START..SPRITE_EMBER_START + 3).contains(&idx);
            for py in 0..ch {
                for px in 0..cw {
                    let mut src = rgba.get_pixel(px as u32, py as u32).0;
                    if is_ember {
                        // Convert ember sprites to luminance so vertex colors tint them cleanly
                        // for Campfire, Lava, and all 4 Elemental Fire colors.
                        let lum = src[0].max(src[1]).max(src[2]);
                        src[0] = lum;
                        src[1] = lum;
                        src[2] = lum;
                    }
                    let dst_idx = ((oy + py) * ATLAS_W + (ox + px)) * 4;
                    atlas_bytes[dst_idx..dst_idx + 4].copy_from_slice(&src);
                }
            }
            (cw, ch)
        } else {
            (8, 8)
        };
        uv_rects[idx] = [
            ox as f32 / ATLAS_W as f32,
            oy as f32 / ATLAS_H as f32,
            (ox + w) as f32 / ATLAS_W as f32,
            (oy + h) as f32 / ATLAS_H as f32,
        ];
    }

    // Pack 3 Cottongrass drifting wisp sprites (4x4) into cells 64..67
    for (i, path) in COTTON_PARTICLE_FILES.iter().enumerate() {
        let idx = SPRITE_COTTON_START + i;
        let col = idx % cols;
        let row = idx / cols;
        let ox = col * ATLAS_CELL;
        let oy = row * ATLAS_CELL;
        let (w, h) = if let Ok(img) = image::open(path) {
            let rgba = img.to_rgba8();
            let (iw, ih) = rgba.dimensions();
            let cw = (iw as usize).min(ATLAS_CELL);
            let ch = (ih as usize).min(ATLAS_CELL);
            for py in 0..ch {
                for px in 0..cw {
                    let src = rgba.get_pixel(px as u32, py as u32).0;
                    let dst_idx = ((oy + py) * ATLAS_W + (ox + px)) * 4;
                    atlas_bytes[dst_idx..dst_idx + 4].copy_from_slice(&src);
                }
            }
            (cw, ch)
        } else {
            (4, 4)
        };
        uv_rects[idx] = [
            ox as f32 / ATLAS_W as f32,
            oy as f32 / ATLAS_H as f32,
            (ox + w) as f32 / ATLAS_W as f32,
            (oy + h) as f32 / ATLAS_H as f32,
        ];
    }

    let mut atlas_image = Image::new(
        Extent3d {
            width: ATLAS_W as u32,
            height: ATLAS_H as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        atlas_bytes,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    atlas_image.sampler = ImageSampler::nearest();
    let atlas_handle = images.add(atlas_image);

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0, 0.0, 0.0]; 3]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 3]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; 3]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0, 0.0, 0.0, 0.0]; 3]);
    mesh.insert_indices(Indices::U32(vec![0, 0, 0]));

    let mesh_handle = meshes.add(mesh);

    let material_handle = materials.add(StandardMaterial {
        base_color_texture: Some(atlas_handle),
        base_color: Color::WHITE,
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        double_sided: true,
        ..default()
    });

    commands.spawn((
        WorldParticleBatchMesh,
        Mesh3d(mesh_handle.clone()),
        MeshMaterial3d(material_handle),
        NotShadowCaster,
        NotShadowReceiver,
        bevy::camera::visibility::NoFrustumCulling,
        Transform::default(),
        Visibility::Hidden,
    ));

    commands.insert_resource(WorldParticlePool {
        particles: vec![WorldParticle::default(); MAX_WORLD_PARTICLES],
        cursor: 0,
        uv_rects,
        mesh_handle,
        last_cam_pos: Vec3::ZERO,
        has_last_cam: false,
        rng: 0xA24B_AED4_963E_E407,
    });
}

#[inline]
pub(super) fn spawn_bubble_at(pool: &mut WorldParticlePool, pos: IVec3, speed_mult: f32) {
    let variant = SPRITE_BUBBLE_START + (pool.next_u32() as usize % 3);
    let spawn_pos = Vec3::new(
        pos.x as f32 + 0.18 + pool.next_f32() * 0.64,
        pos.y as f32 + 1.03,
        pos.z as f32 + 0.18 + pool.next_f32() * 0.64,
    );
    let vy = (1.5 + pool.next_f32() * 0.85) * speed_mult;
    let wobble_phase = pool.next_f32() * TAU;
    let wobble_freq = 2.6 + pool.next_f32() * 1.6;
    let size = 0.22 + pool.next_f32() * 0.13;
    let max_age = 8.0 + pool.next_f32() * 4.0;

    pool.spawn(WorldParticle {
        kind: WorldParticleKind::Bubble,
        position: spawn_pos,
        velocity: Vec3::new(0.0, vy, 0.0),
        size,
        grow_rate: 0.0,
        rotation: 0.0,
        spin: 0.0,
        color: [1.0, 1.0, 1.0],
        base_alpha: 0.92,
        phase: wobble_phase,
        freq: wobble_freq,
        base_sprite_idx: variant,
        age: 0.0,
        max_age,
        alive: true,
    });
}

#[inline]
pub(super) fn spawn_steam_at(pool: &mut WorldParticlePool, pos: IVec3) {
    let variant = SPRITE_STEAM_START + (pool.next_u32() as usize % 3);
    let spawn_pos = Vec3::new(
        pos.x as f32 + 0.16 + pool.next_f32() * 0.68,
        pos.y as f32 + 1.06,
        pos.z as f32 + 0.16 + pool.next_f32() * 0.68,
    );
    let vx = (pool.next_f32() - 0.5) * 0.18;
    let vz = (pool.next_f32() - 0.5) * 0.18;
    let vy = 0.72 + pool.next_f32() * 0.45;
    let size = 0.36 + pool.next_f32() * 0.22;
    let max_age = 2.6 + pool.next_f32() * 1.8;
    let rot = pool.next_f32() * TAU;
    let spin = (pool.next_f32() - 0.5) * 0.7;
    let phase = pool.next_f32() * TAU;
    let freq = 1.6 + pool.next_f32() * 0.9;

    pool.spawn(WorldParticle {
        kind: WorldParticleKind::CampfireSmoke,
        position: spawn_pos,
        velocity: Vec3::new(vx, vy, vz),
        size,
        grow_rate: 0.18,
        rotation: rot,
        spin,
        color: [0.88, 0.93, 0.96],
        base_alpha: 0.58,
        phase,
        freq,
        base_sprite_idx: variant,
        age: 0.0,
        max_age,
        alive: true,
    });
}

#[inline]
pub(crate) fn smooth_in_out_alpha(age: f32, max_age: f32, fade_in: f32, fade_out: f32) -> f32 {
    if age < fade_in && fade_in > 0.0 {
        let t = (age / fade_in).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    } else if age > max_age - fade_out && fade_out > 0.0 {
        let t = ((max_age - age) / fade_out).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    } else {
        1.0
    }
}
