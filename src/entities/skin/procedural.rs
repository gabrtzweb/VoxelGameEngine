use super::*;
use std::path::Path;

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::super::species::{EnemyFamily, EnemySubrace, MobKind};

/// Exports procedural enemy UV atlases (`<id>_0..2.png`) and a player UV reference template to `assets/textures/entities/`.
/// Returns how many files were written. If `overwrite` is false, existing edited PNGs are preserved.
pub fn export_all_entity_uv_pngs(overwrite: bool) -> usize {
    let dir = Path::new("assets/textures/entities");
    let _ = std::fs::create_dir_all(dir);
    let mut written = 0usize;

    for &kind in &MobKind::ALL {
        let MobKind::Enemy(subrace) = kind else {
            continue;
        };
        for variant in 0..3u8 {
            let file_path = dir.join(format!("{}_{}.png", kind.id(), variant));
            if !overwrite && file_path.exists() {
                continue;
            }
            let ramp = enemy_skin_ramp(subrace, variant);
            let (img, _) = generate_enemy_atlas(subrace, ramp);
            let w = img.texture_descriptor.size.width;
            let h = img.texture_descriptor.size.height;
            if let Some(data) = img.data
                && let Some(buf) = image::RgbaImage::from_raw(w, h, data)
                && buf.save(&file_path).is_ok()
            {
                written += 1;
            }
        }
    }

    // Also export a default player 128x128 UV skin reference so the user can inspect the player's UV layout
    let player_ref_path = dir.join("player_uv_reference.png");
    if overwrite || !player_ref_path.exists() {
        let player_img = crate::player::appearance::compose_character_skin_image(
            &crate::player::appearance::CharacterAppearance::default(),
            crate::player::CharacterSubrace::default(),
        );
        let w = player_img.texture_descriptor.size.width;
        let h = player_img.texture_descriptor.size.height;
        if let Some(data) = player_img.data
            && let Some(buf) = image::RgbaImage::from_raw(w, h, data)
            && buf.save(&player_ref_path).is_ok()
        {
            written += 1;
        }
    }

    written
}

/// Well-mixed 2D integer hash (no diagonal striping or linear patterns).
#[inline]
pub(super) fn wang_hash(x: u32, y: u32) -> u32 {
    let mut h = x.wrapping_mul(0x27d4_eb2d) ^ y.wrapping_mul(0x1656_67b1);
    h = (h ^ (h >> 15)).wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    h ^ (h >> 16)
}

#[inline]
pub(super) fn lerp_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t).round() as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t).round() as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t).round() as u8,
    ]
}

#[inline]
pub(super) fn nudge_rgb(c: [u8; 3], delta: i16) -> [u8; 3] {
    [
        (c[0] as i16 + delta).clamp(0, 255) as u8,
        (c[1] as i16 + delta).clamp(0, 255) as u8,
        (c[2] as i16 + delta).clamp(0, 255) as u8,
    ]
}

pub(super) struct PixelCanvas {
    size: u32,
    data: Vec<u8>,
}

impl PixelCanvas {
    pub(super) fn new(size: u32, fill: [u8; 3]) -> Self {
        let mut data = vec![0u8; (size * size * 4) as usize];
        for px in data.as_chunks_mut::<4>().0 {
            px[0] = fill[0];
            px[1] = fill[1];
            px[2] = fill[2];
            px[3] = 255;
        }
        Self { size, data }
    }

    #[inline]
    pub(super) fn get(&self, x: u32, y: u32) -> [u8; 3] {
        let i = ((y * self.size + x) * 4) as usize;
        [self.data[i], self.data[i + 1], self.data[i + 2]]
    }

    #[inline]
    pub(super) fn set(&mut self, x: u32, y: u32, rgb: [u8; 3]) {
        if x >= self.size || y >= self.size {
            return;
        }
        let i = ((y * self.size + x) * 4) as usize;
        self.data[i] = rgb[0];
        self.data[i + 1] = rgb[1];
        self.data[i + 2] = rgb[2];
        self.data[i + 3] = 255;
    }

    pub(super) fn fill_rect(&mut self, x0: u32, y0: u32, w: u32, h: u32, rgb: [u8; 3]) {
        for y in y0..(y0 + h).min(self.size) {
            for x in x0..(x0 + w).min(self.size) {
                self.set(x, y, rgb);
            }
        }
    }

    /// Clean, organic pixel-art shading matching the player skin style:
    /// smooth vertical lighting gradient + very subtle organic micro-variation (no stripes/dithering).
    pub(super) fn fill_organic_rect(
        &mut self,
        x0: u32,
        y0: u32,
        w: u32,
        h: u32,
        hi: [u8; 3],
        mid: [u8; 3],
        sh: [u8; 3],
        speckled: bool,
    ) {
        let hf = (h.saturating_sub(1)).max(1) as f32;
        for dy in 0..h {
            // Smooth top-lit gradient: top ~0.82 -> middle 0.50 -> bottom ~0.22
            let v_frac = dy as f32 / hf;
            let base_t = 0.80 - v_frac * 0.54;
            let row_col = if base_t >= 0.5 {
                lerp_rgb(mid, hi, (base_t - 0.5) * 2.0)
            } else {
                lerp_rgb(sh, mid, base_t * 2.0)
            };

            for dx in 0..w {
                let hval = wang_hash(x0 + dx, y0 + dy);
                // Very subtle +/- 3 brightness grain for organic feel without visible spots
                let grain = ((hval % 7) as i16) - 3;
                let mut col = nudge_rgb(row_col, grain);

                // Gentle ambient occlusion on the very bottom row
                if dy + 1 == h {
                    col = lerp_rgb(col, sh, 0.35);
                }

                // Authentic granite flecking strictly for Rock Troll tone 0
                if speckled {
                    let r = hval % 37;
                    if r == 0 {
                        col = [208, 210, 214];
                    } else if r == 1 {
                        col = [88, 90, 94];
                    }
                }
                self.set(x0 + dx, y0 + dy, col);
            }
        }
    }

    /// Crops a `16x16` face portrait from `(0, 0)` for the Target HUD icon.
    pub(super) fn extract_face_portrait(&self) -> Image {
        let mut portrait = PixelCanvas::new(16, [0, 0, 0]);
        for y in 0..16 {
            for x in 0..16 {
                portrait.set(x, y, self.get(x, y));
            }
        }
        portrait.into_nearest_image()
    }

    pub(super) fn into_nearest_image(self) -> Image {
        let mut img = Image::new(
            Extent3d {
                width: self.size,
                height: self.size,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            self.data,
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
}

/// Generates a clean 128x128 pixel-art UV atlas + 16x16 face portrait for Orcs, Goblins, and Trolls.
pub(super) fn generate_enemy_atlas(subrace: EnemySubrace, ramp: MobSkinRamp) -> (Image, Image) {
    let mut c = PixelCanvas::new(ENEMY_ATLAS_SIZE, ramp.mid);

    // 1. Base skin across head & arms
    c.fill_organic_rect(
        0,
        0,
        16,
        16,
        ramp.highlight,
        ramp.mid,
        ramp.shadow,
        ramp.speckled_rock,
    );
    c.fill_organic_rect(
        16,
        0,
        16,
        16,
        ramp.highlight,
        ramp.mid,
        ramp.shadow,
        ramp.speckled_rock,
    );
    c.fill_organic_rect(
        64,
        0,
        32,
        32,
        ramp.highlight,
        ramp.mid,
        ramp.shadow,
        ramp.speckled_rock,
    );

    // 2. Expressive 16x16 face at (0..16, 0..16)
    let (eye_col, brow_col, mouth_col, wrap_hi, wrap_mid, wrap_sh, accent_col) =
        match subrace.family() {
            EnemyFamily::Orc => (
                [236, 178, 44],
                nudge_rgb(ramp.shadow, -24),
                [52, 26, 26],
                [116, 78, 52],
                [86, 56, 38],
                [54, 34, 24],
                [236, 226, 198],
            ),
            EnemyFamily::Goblin => (
                [238, 66, 44],
                nudge_rgb(ramp.shadow, -18),
                [58, 32, 32],
                [92, 82, 58],
                [68, 60, 44],
                [44, 38, 28],
                [218, 206, 174],
            ),
            EnemyFamily::Troll => (
                match subrace {
                    EnemySubrace::IceTroll => [120, 236, 255],
                    EnemySubrace::DeepTroll => [216, 86, 245],
                    _ => [242, 202, 72],
                },
                nudge_rgb(ramp.shadow, -18),
                [36, 24, 28],
                [78, 66, 54],
                [58, 48, 40],
                [38, 30, 26],
                match subrace {
                    EnemySubrace::IceTroll => [214, 244, 255],
                    EnemySubrace::RockTroll => [124, 128, 122],
                    _ => [138, 92, 168],
                },
            ),
            _ => (
                [214, 232, 245],
                nudge_rgb(ramp.shadow, -18),
                [36, 24, 28],
                [78, 66, 54],
                [58, 48, 40],
                [38, 30, 26],
                [188, 198, 212],
            ),
        };

    // Forehead brow shadow + fierce eyes with specular highlight
    c.fill_rect(2, 4, 5, 2, brow_col);
    c.fill_rect(9, 4, 5, 2, brow_col);
    c.fill_rect(3, 6, 3, 2, [24, 20, 20]);
    c.fill_rect(10, 6, 3, 2, [24, 20, 20]);
    c.fill_rect(4, 6, 2, 2, eye_col);
    c.fill_rect(10, 6, 2, 2, eye_col);
    // Subtle cheek/nose contour
    c.fill_rect(7, 7, 2, 3, ramp.shadow);
    // Mouth + tusks
    c.fill_rect(4, 12, 8, 2, mouth_col);
    c.set(5, 12, accent_col);
    c.set(10, 12, accent_col);

    // 3. Torso (32..64, 0..32): clean skin + pectoral contour + leather belt & chest strap
    c.fill_organic_rect(
        32,
        0,
        32,
        32,
        ramp.highlight,
        ramp.mid,
        ramp.shadow,
        ramp.speckled_rock,
    );
    // Subtle muscular chest line
    c.fill_rect(36, 12, 10, 1, ramp.shadow);
    c.fill_rect(50, 12, 10, 1, ramp.shadow);
    // Diagonal leather strap (clean, solid shaded band)
    for i in 0..22 {
        c.fill_rect(34 + i, i, 4, 3, wrap_mid);
        c.set(34 + i, i, wrap_hi);
        c.set(37 + i, i + 2, wrap_sh);
    }
    // Leather belt + buckle
    c.fill_organic_rect(32, 22, 32, 6, wrap_hi, wrap_mid, wrap_sh, false);
    c.fill_rect(45, 23, 6, 4, [176, 158, 110]);
    c.fill_rect(46, 24, 4, 2, [120, 104, 68]);

    // 4. Arms (64..96, 0..32): leather bracer near wrist
    c.fill_organic_rect(64, 20, 32, 6, wrap_hi, wrap_mid, wrap_sh, false);

    // 5. Legs (96..128, 0..32): loincloth/trousers + skin + dark boots
    c.fill_organic_rect(96, 0, 32, 16, wrap_hi, wrap_mid, wrap_sh, false);
    c.fill_organic_rect(
        96,
        16,
        32,
        8,
        ramp.highlight,
        ramp.mid,
        ramp.shadow,
        ramp.speckled_rock,
    );
    c.fill_organic_rect(
        96,
        24,
        32,
        8,
        [64, 52, 42],
        [48, 38, 30],
        [32, 24, 20],
        false,
    );

    // 6. Accent swatch (0..32, 32..64): tusks, horns, crystals
    c.fill_organic_rect(
        0,
        32,
        32,
        32,
        accent_col,
        nudge_rgb(accent_col, -16),
        nudge_rgb(accent_col, -42),
        false,
    );

    let portrait = c.extract_face_portrait();
    (c.into_nearest_image(), portrait)
}


