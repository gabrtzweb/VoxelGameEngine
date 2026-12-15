use super::*;
use std::path::Path;

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::super::species::{AnimalKind, EnemyFamily, EnemySubrace, MobKind};

/// Exports all mob UV atlases (`<id>_0..2.png`) and a player UV reference template to `assets/textures/entities/`.
/// Returns how many files were written. If `overwrite` is false, existing edited PNGs are preserved.
pub fn export_all_entity_uv_pngs(overwrite: bool) -> usize {
    let dir = Path::new("assets/textures/entities");
    let _ = std::fs::create_dir_all(dir);
    let mut written = 0usize;

    for &kind in &MobKind::ALL {
        if kind.is_npc() {
            continue;
        }
        for variant in 0..3u8 {
            let file_path = dir.join(format!("{}_{}.png", kind.id(), variant));
            if !overwrite && file_path.exists() {
                continue;
            }
            let (img, _) = match kind {
                MobKind::Enemy(subrace) => {
                    let ramp = enemy_skin_ramp(subrace, variant);
                    generate_enemy_atlas(subrace, ramp)
                }
                MobKind::Animal(animal) => generate_animal_atlas(animal, variant),
                MobKind::Npc(_) => unreachable!(),
            };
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

/// Generates a clean 64x64 pixel-art UV atlas + 16x16 face portrait for passive & wild animals.
pub(super) fn generate_animal_atlas(animal: AnimalKind, variant: u8) -> (Image, Image) {
    let v = (variant % 3) as usize;
    let (coat_hi, coat_mid, coat_sh, spot_col, muzzle_col, accent_col, leg_col) = match animal {
        AnimalKind::Cow => {
            let bases = [
                ([82, 64, 52], [62, 46, 36], [42, 30, 24], [240, 236, 228]),
                ([52, 52, 56], [36, 36, 40], [22, 22, 26], [242, 242, 238]),
                ([162, 112, 74], [134, 90, 56], [96, 62, 38], [236, 224, 202]),
            ];
            let b = bases[v];
            (
                b.0,
                b.1,
                b.2,
                b.3,
                [218, 178, 170],
                [210, 202, 182],
                [46, 38, 32],
            )
        }
        AnimalKind::Pig => {
            let bases = [
                (
                    [246, 184, 178],
                    [234, 160, 154],
                    [204, 128, 124],
                    [222, 146, 142],
                ),
                (
                    [234, 174, 164],
                    [216, 148, 140],
                    [184, 118, 112],
                    [148, 102, 92],
                ),
                (
                    [190, 142, 122],
                    [162, 116, 98],
                    [128, 88, 74],
                    [112, 76, 64],
                ),
            ];
            let b = bases[v];
            (
                b.0,
                b.1,
                b.2,
                b.3,
                [244, 154, 154],
                [178, 116, 114],
                [168, 114, 110],
            )
        }
        AnimalKind::Sheep => {
            let bases = [
                (
                    [248, 246, 240],
                    [234, 230, 222],
                    [208, 204, 194],
                    [242, 238, 232],
                ),
                (
                    [238, 226, 204],
                    [218, 206, 182],
                    [190, 178, 154],
                    [228, 216, 194],
                ),
                (
                    [148, 148, 152],
                    [124, 124, 130],
                    [96, 96, 102],
                    [136, 136, 140],
                ),
            ];
            let b = bases[v];
            (
                b.0,
                b.1,
                b.2,
                b.3,
                [206, 180, 156],
                [186, 160, 138],
                [172, 146, 124],
            )
        }
        AnimalKind::Chicken => {
            let bases = [
                (
                    [250, 248, 244],
                    [236, 232, 226],
                    [208, 204, 198],
                    [244, 240, 234],
                ),
                ([202, 138, 82], [174, 114, 62], [136, 84, 46], [148, 94, 50]),
                ([112, 104, 98], [88, 82, 78], [64, 58, 54], [160, 122, 86]),
            ];
            let b = bases[v];
            (
                b.0,
                b.1,
                b.2,
                b.3,
                [240, 188, 60],
                [218, 48, 44],
                [228, 174, 54],
            )
        }
        AnimalKind::Rabbit => {
            let bases = [
                (
                    [184, 148, 112],
                    [156, 122, 88],
                    [122, 92, 64],
                    [236, 226, 212],
                ),
                (
                    [246, 246, 244],
                    [228, 228, 226],
                    [202, 204, 206],
                    [250, 250, 250],
                ),
                (
                    [158, 156, 152],
                    [132, 130, 126],
                    [102, 100, 96],
                    [220, 216, 210],
                ),
            ];
            let b = bases[v];
            (
                b.0,
                b.1,
                b.2,
                b.3,
                [238, 192, 190],
                [246, 244, 240],
                [168, 142, 118],
            )
        }
        AnimalKind::Deer => {
            let bases = [
                (
                    [184, 134, 86],
                    [154, 108, 66],
                    [118, 80, 48],
                    [232, 216, 186],
                ),
                (
                    [162, 122, 88],
                    [134, 98, 68],
                    [102, 72, 48],
                    [222, 204, 176],
                ),
                (
                    [192, 162, 128],
                    [164, 134, 104],
                    [128, 102, 76],
                    [236, 226, 208],
                ),
            ];
            let b = bases[v];
            (
                b.0,
                b.1,
                b.2,
                b.3,
                [92, 68, 50],
                [206, 192, 164],
                [80, 58, 44],
            )
        }
        AnimalKind::Wolf => {
            let bases = [
                (
                    [174, 174, 178],
                    [144, 144, 150],
                    [108, 110, 116],
                    [220, 220, 224],
                ),
                (
                    [218, 220, 226],
                    [192, 196, 204],
                    [156, 160, 170],
                    [240, 242, 246],
                ),
                ([104, 100, 98], [78, 74, 72], [52, 50, 50], [148, 140, 134]),
            ];
            let b = bases[v];
            (
                b.0,
                b.1,
                b.2,
                b.3,
                [202, 200, 198],
                [72, 70, 70],
                [96, 94, 96],
            )
        }
        AnimalKind::Bear => {
            let bases = [
                ([122, 86, 60], [96, 66, 44], [66, 44, 28], [158, 126, 98]), // grizzly brown
                ([68, 66, 68], [48, 46, 50], [30, 28, 32], [116, 102, 88]),  // black bear
                (
                    [242, 244, 248],
                    [222, 226, 232],
                    [186, 192, 202],
                    [248, 250, 252],
                ), // polar bear
            ];
            let b = bases[v];
            (
                b.0,
                b.1,
                b.2,
                b.3,
                [168, 142, 118],
                [52, 42, 34],
                [44, 36, 30],
            )
        }
        AnimalKind::Fox => {
            let bases = [
                (
                    [226, 118, 48],
                    [198, 94, 34],
                    [148, 64, 22],
                    [242, 236, 224],
                ), // red fox
                (
                    [238, 240, 244],
                    [216, 220, 228],
                    [178, 184, 196],
                    [248, 248, 250],
                ), // arctic fox
                ([168, 124, 86], [138, 98, 66], [98, 68, 46], [234, 224, 208]), // woodland cross fox
            ];
            let b = bases[v];
            (
                b.0,
                b.1,
                b.2,
                b.3,
                [238, 230, 218],
                [244, 242, 238],
                [44, 38, 36],
            )
        }
        AnimalKind::Boar => {
            let bases = [
                ([114, 86, 68], [88, 64, 48], [58, 40, 30], [72, 54, 42]),
                ([92, 84, 78], [68, 62, 58], [44, 38, 36], [56, 50, 48]),
                ([134, 96, 66], [106, 74, 48], [72, 48, 32], [86, 62, 42]),
            ];
            let b = bases[v];
            (
                b.0,
                b.1,
                b.2,
                b.3,
                [142, 108, 96],
                [236, 228, 206],
                [42, 34, 30],
            )
        }
        AnimalKind::Goat => {
            let bases = [
                (
                    [240, 236, 228],
                    [220, 214, 204],
                    [184, 178, 168],
                    [172, 162, 148],
                ), // white goat
                (
                    [178, 152, 124],
                    [148, 124, 98],
                    [112, 92, 72],
                    [224, 214, 198],
                ), // tan goat
                (
                    [132, 126, 122],
                    [104, 98, 94],
                    [74, 68, 66],
                    [218, 214, 208],
                ), // grey goat
            ];
            let b = bases[v];
            (
                b.0,
                b.1,
                b.2,
                b.3,
                [196, 176, 156],
                [114, 100, 84],
                [58, 50, 44],
            )
        }
        AnimalKind::Cod => {
            let bases = [
                (
                    [174, 156, 124],
                    [144, 128, 98],
                    [104, 92, 70],
                    [208, 198, 176],
                ),
                (
                    [162, 152, 132],
                    [134, 124, 106],
                    [96, 88, 74],
                    [198, 192, 178],
                ),
                (
                    [184, 162, 120],
                    [154, 134, 96],
                    [112, 96, 68],
                    [214, 204, 180],
                ),
            ];
            let b = bases[v];
            (b.0, b.1, b.2, b.3, b.1, [126, 114, 90], b.2)
        }
        AnimalKind::Salmon => {
            let bases = [
                ([186, 84, 72], [156, 64, 56], [112, 44, 40], [106, 146, 126]),
                ([198, 96, 78], [166, 74, 60], [120, 50, 42], [96, 138, 122]),
                ([168, 76, 72], [138, 58, 56], [98, 40, 40], [116, 152, 134]),
            ];
            let b = bases[v];
            (b.0, b.1, b.2, b.3, [96, 136, 118], [136, 168, 148], b.2)
        }
        AnimalKind::TropicalFish => {
            let bases = [
                (
                    [246, 146, 48],
                    [228, 112, 28],
                    [176, 76, 18],
                    [248, 246, 242],
                ), // clownfish orange/white
                (
                    [72, 194, 242],
                    [44, 154, 214],
                    [28, 106, 168],
                    [244, 218, 62],
                ), // blue tang + yellow
                (
                    [244, 212, 58],
                    [224, 182, 34],
                    [174, 134, 20],
                    [238, 92, 146],
                ), // golden butterflyfish
            ];
            let b = bases[v];
            (b.0, b.1, b.2, b.3, b.0, b.3, b.2)
        }
        AnimalKind::Pufferfish => {
            let bases = [
                (
                    [238, 204, 96],
                    [214, 176, 68],
                    [168, 134, 46],
                    [246, 238, 208],
                ),
                (
                    [226, 188, 86],
                    [198, 160, 62],
                    [152, 120, 42],
                    [242, 232, 198],
                ),
                (
                    [244, 214, 114],
                    [220, 186, 82],
                    [174, 142, 56],
                    [250, 244, 218],
                ),
            ];
            let b = bases[v];
            (b.0, b.1, b.2, b.3, [242, 228, 184], [154, 122, 56], b.2)
        }
        AnimalKind::Songbird => {
            let bases = [
                (
                    [76, 148, 228],
                    [48, 112, 194],
                    [30, 74, 138],
                    [238, 240, 244],
                ), // bluebird
                ([226, 66, 58], [192, 44, 38], [136, 26, 24], [52, 42, 42]), // red cardinal
                ([242, 206, 64], [218, 176, 42], [164, 128, 24], [54, 52, 48]), // golden finch
            ];
            let b = bases[v];
            (b.0, b.1, b.2, b.3, [238, 186, 66], b.3, [92, 74, 56])
        }
        AnimalKind::Owl => {
            let bases = [
                ([156, 126, 98], [126, 98, 74], [88, 66, 48], [228, 216, 198]), // woodland tawny owl
                (
                    [246, 244, 240],
                    [226, 224, 218],
                    [186, 184, 178],
                    [132, 128, 124],
                ), // snowy barn owl
                (
                    [142, 144, 148],
                    [114, 116, 122],
                    [78, 80, 86],
                    [212, 210, 206],
                ), // great grey owl
            ];
            let b = bases[v];
            (
                b.0,
                b.1,
                b.2,
                b.3,
                [218, 176, 68],
                [238, 198, 52],
                [96, 82, 64],
            )
        }
    };

    let mut c = PixelCanvas::new(ANIMAL_ATLAS_SIZE, coat_mid);

    // Clean head/fur (0..32, 0..16)
    c.fill_organic_rect(0, 0, 16, 16, coat_hi, coat_mid, coat_sh, false);
    c.fill_organic_rect(16, 0, 16, 16, coat_hi, coat_mid, coat_sh, false);

    // Face eyes at (0..16, 0..16)
    if animal == AnimalKind::Sheep {
        c.fill_organic_rect(
            2,
            3,
            12,
            11,
            [218, 192, 168],
            muzzle_col,
            [172, 146, 122],
            false,
        );
    }
    let eye_iris = if animal == AnimalKind::Wolf {
        [232, 188, 54]
    } else {
        [28, 24, 24]
    };
    c.fill_rect(2, 5, 3, 3, [244, 244, 244]);
    c.fill_rect(3, 6, 2, 2, eye_iris);
    c.fill_rect(11, 5, 3, 3, [244, 244, 244]);
    c.fill_rect(11, 6, 2, 2, eye_iris);
    // Cute nose/beak hint on the 16x16 portrait itself so Target HUD looks instantly recognizable
    match animal {
        AnimalKind::Chicken | AnimalKind::Songbird | AnimalKind::Owl => {
            c.fill_rect(6, 9, 4, 3, muzzle_col);
            if animal == AnimalKind::Chicken {
                c.fill_rect(7, 1, 2, 2, accent_col);
            }
        }
        AnimalKind::Pig => {
            c.fill_rect(5, 9, 6, 4, muzzle_col);
            c.fill_rect(6, 10, 1, 2, [84, 52, 52]);
            c.fill_rect(9, 10, 1, 2, [84, 52, 52]);
        }
        AnimalKind::Cow => {
            c.fill_rect(4, 10, 8, 4, muzzle_col);
            c.set(5, 11, [64, 42, 42]);
            c.set(10, 11, [64, 42, 42]);
        }
        AnimalKind::Wolf
        | AnimalKind::Deer
        | AnimalKind::Rabbit
        | AnimalKind::Bear
        | AnimalKind::Fox
        | AnimalKind::Goat => {
            c.fill_rect(6, 10, 4, 2, [42, 36, 36]);
        }
        AnimalKind::Boar => {
            c.fill_rect(5, 9, 6, 4, muzzle_col);
            c.fill_rect(4, 10, 1, 2, accent_col);
            c.fill_rect(11, 10, 1, 2, accent_col);
        }
        AnimalKind::Cod
        | AnimalKind::Salmon
        | AnimalKind::TropicalFish
        | AnimalKind::Pufferfish => {
            c.fill_rect(6, 10, 4, 2, coat_sh);
        }
        AnimalKind::Sheep => {}
    }

    // Body coat (32..64, 0..32)
    c.fill_organic_rect(32, 0, 32, 32, coat_hi, coat_mid, coat_sh, false);
    if animal == AnimalKind::Cow {
        c.fill_organic_rect(
            36,
            4,
            10,
            8,
            spot_col,
            nudge_rgb(spot_col, -8),
            nudge_rgb(spot_col, -20),
            false,
        );
        c.fill_organic_rect(
            50,
            14,
            10,
            10,
            spot_col,
            nudge_rgb(spot_col, -8),
            nudge_rgb(spot_col, -20),
            false,
        );
        c.fill_organic_rect(
            34,
            20,
            8,
            8,
            spot_col,
            nudge_rgb(spot_col, -8),
            nudge_rgb(spot_col, -20),
            false,
        );
    } else if animal == AnimalKind::Deer {
        c.fill_rect(38, 8, 2, 2, spot_col);
        c.fill_rect(44, 6, 2, 2, spot_col);
        c.fill_rect(50, 10, 2, 2, spot_col);
        c.fill_rect(42, 14, 2, 2, spot_col);
    } else if matches!(
        animal,
        AnimalKind::Wolf | AnimalKind::Fox | AnimalKind::Pufferfish | AnimalKind::Cod
    ) {
        c.fill_organic_rect(
            32,
            22,
            32,
            10,
            spot_col,
            nudge_rgb(spot_col, -10),
            nudge_rgb(spot_col, -24),
            false,
        );
    } else if animal == AnimalKind::TropicalFish {
        // Bold vertical tropical stripes
        c.fill_rect(38, 0, 5, 32, spot_col);
        c.fill_rect(50, 0, 5, 32, spot_col);
    } else if animal == AnimalKind::Salmon {
        // Silver-green back stripe
        c.fill_organic_rect(
            32,
            0,
            32,
            10,
            spot_col,
            nudge_rgb(spot_col, -12),
            nudge_rgb(spot_col, -24),
            false,
        );
    }

    // Legs (0..16, 32..64)
    c.fill_organic_rect(0, 32, 16, 24, coat_hi, coat_mid, coat_sh, false);
    c.fill_organic_rect(0, 54, 16, 10, leg_col, leg_col, [32, 28, 26], false);

    // Muzzle / Beak (16..32, 32..48)
    c.fill_organic_rect(
        16,
        32,
        16,
        16,
        nudge_rgb(muzzle_col, 8),
        muzzle_col,
        nudge_rgb(muzzle_col, -24),
        false,
    );
    if animal == AnimalKind::Pig || animal == AnimalKind::Cow {
        c.fill_rect(19, 38, 2, 3, [64, 42, 42]);
        c.fill_rect(27, 38, 2, 3, [64, 42, 42]);
    } else if animal == AnimalKind::Wolf || animal == AnimalKind::Deer {
        c.fill_rect(22, 36, 4, 3, [34, 30, 30]);
    }

    // Accent (32..48, 32..48): horns, antlers, comb, tail
    c.fill_organic_rect(
        32,
        32,
        16,
        16,
        nudge_rgb(accent_col, 10),
        accent_col,
        nudge_rgb(accent_col, -26),
        false,
    );

    let portrait = c.extract_face_portrait();
    (c.into_nearest_image(), portrait)
}
