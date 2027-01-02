pub mod portrait;
pub mod procedural;

pub use procedural::export_all_entity_uv_pngs;
use procedural::wang_hash;

use std::collections::HashMap;
use std::path::Path;

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use image::RgbaImage;

use super::rig::model::{
    CompiledEntityModel, build_bone_mesh, compute_model_bounds, load_enemy_model_def,
    load_entity_model_def,
};
use super::species::{AnimalKind, EnemyFamily, EnemySubrace, MobKind};

pub const ENEMY_ATLAS_SIZE: u32 = 128;
pub const ANIMAL_ATLAS_SIZE: u32 = 64;

#[derive(Clone, Copy, Debug)]
pub struct MobSkinRamp {
    pub highlight: [u8; 3],
    pub mid: [u8; 3],
    pub shadow: [u8; 3],
    pub speckled_rock: bool,
    pub roughness: f32,
}

impl MobSkinRamp {
    fn from_mid(mid: [u8; 3]) -> Self {
        let hi = [
            (mid[0] as u16 + 18).min(255) as u8,
            (mid[1] as u16 + 18).min(255) as u8,
            (mid[2] as u16 + 16).min(255) as u8,
        ];
        let sh = [
            ((mid[0] as u16 * 78) / 100) as u8,
            ((mid[1] as u16 * 76) / 100) as u8,
            ((mid[2] as u16 * 80) / 100) as u8,
        ];
        Self {
            highlight: hi,
            mid,
            shadow: sh,
            speckled_rock: false,
            roughness: 0.86,
        }
    }

    fn with_speckled(mut self) -> Self {
        self.speckled_rock = true;
        self.roughness = 0.94;
        self
    }

    fn with_roughness(mut self, r: f32) -> Self {
        self.roughness = r;
        self
    }
}

/// Returns the 3 curated skin tones for each of the 9 enemy subraces (27 total).
pub fn enemy_skin_ramp(subrace: EnemySubrace, variant: u8) -> MobSkinRamp {
    let idx = (variant % 3) as usize;
    match subrace {
        // ORCS
        EnemySubrace::PlainsOrc => [
            MobSkinRamp::from_mid([148, 150, 102]),
            MobSkinRamp::from_mid([112, 126, 86]),
            MobSkinRamp::from_mid([72, 92, 68]),
        ][idx],
        EnemySubrace::AshOrc => [
            MobSkinRamp::from_mid([146, 82, 64]),
            MobSkinRamp::from_mid([154, 72, 58]),
            MobSkinRamp::from_mid([108, 56, 48]),
        ][idx],
        EnemySubrace::SteppeOrc => [
            MobSkinRamp::from_mid([164, 114, 68]),
            MobSkinRamp::from_mid([132, 96, 66]),
            MobSkinRamp::from_mid([106, 94, 84]),
        ][idx],
        // GOBLINS
        EnemySubrace::ForestGoblin => [
            MobSkinRamp::from_mid([184, 206, 116]),
            MobSkinRamp::from_mid([178, 182, 96]),
            MobSkinRamp::from_mid([128, 148, 80]),
        ][idx],
        EnemySubrace::CaveGoblin => [
            MobSkinRamp::from_mid([176, 182, 152]),
            MobSkinRamp::from_mid([206, 196, 150]),
            MobSkinRamp::from_mid([186, 184, 174]),
        ][idx],
        EnemySubrace::SwampGoblin => [
            MobSkinRamp::from_mid([110, 162, 156]),
            MobSkinRamp::from_mid([82, 134, 128]),
            MobSkinRamp::from_mid([50, 96, 108]),
        ][idx],
        // TROLLS
        EnemySubrace::IceTroll => [
            MobSkinRamp::from_mid([174, 210, 228]).with_roughness(0.55),
            MobSkinRamp::from_mid([136, 154, 170]).with_roughness(0.62),
            MobSkinRamp::from_mid([104, 122, 146]).with_roughness(0.68),
        ][idx],
        EnemySubrace::RockTroll => [
            MobSkinRamp::from_mid([150, 152, 154]).with_speckled(),
            MobSkinRamp::from_mid([130, 118, 108]).with_roughness(0.94),
            MobSkinRamp::from_mid([114, 118, 120]).with_roughness(0.94),
        ][idx],
        EnemySubrace::DeepTroll => [
            MobSkinRamp::from_mid([82, 82, 90]).with_roughness(0.88),
            MobSkinRamp::from_mid([74, 54, 92]).with_roughness(0.82),
            MobSkinRamp::from_mid([44, 48, 62]).with_roughness(0.86),
        ][idx],
        // SKELETONS
        EnemySubrace::SkeletonSoldier
        | EnemySubrace::SkeletonStalker
        | EnemySubrace::SkeletonBrute => [
            MobSkinRamp::from_mid([208, 198, 174]).with_roughness(0.84),
            MobSkinRamp::from_mid([176, 180, 148]).with_roughness(0.88),
            MobSkinRamp::from_mid([92, 84, 82]).with_roughness(0.90),
        ][idx],
        // SLIMES
        EnemySubrace::SlimeGreen => [MobSkinRamp::from_mid([78, 139, 49]).with_roughness(0.22); 3][idx],
        EnemySubrace::SlimeBlue => [MobSkinRamp::from_mid([61, 113, 143]).with_roughness(0.22); 3][idx],
        EnemySubrace::SlimeRed => [MobSkinRamp::from_mid([143, 61, 71]).with_roughness(0.22); 3][idx],
        // UNDEAD & SPECTRAL
        EnemySubrace::Ghoul => [
            MobSkinRamp::from_mid([144, 148, 134]).with_roughness(0.88),
            MobSkinRamp::from_mid([108, 128, 108]).with_roughness(0.86),
            MobSkinRamp::from_mid([118, 94, 92]).with_roughness(0.88),
        ][idx],
        EnemySubrace::Wraith => [
            MobSkinRamp::from_mid([42, 44, 50]).with_roughness(0.90),
            MobSkinRamp::from_mid([36, 48, 64]).with_roughness(0.82),
            MobSkinRamp::from_mid([46, 34, 58]).with_roughness(0.84),
        ][idx],
        EnemySubrace::Banshee => [
            MobSkinRamp::from_mid([188, 206, 220]).with_roughness(0.45),
            MobSkinRamp::from_mid([166, 204, 178]).with_roughness(0.45),
            MobSkinRamp::from_mid([204, 172, 178]).with_roughness(0.45),
        ][idx],
    }
}

/// Shared GPU meshes and materials reused by all mobs and hit particles.
#[derive(Clone)]
pub struct MobSharedAssets {
    pub hp_bg_mesh: Handle<Mesh>,
    pub hp_fill_mesh: Handle<Mesh>,
    pub hp_bg_mat: Handle<StandardMaterial>,
    pub hp_enemy_fill_mat: Handle<StandardMaterial>,
    pub hp_animal_fill_mat: Handle<StandardMaterial>,
    pub hit_flash_mat: Handle<StandardMaterial>,
    pub blood_mesh: Handle<Mesh>,
    pub spark_mesh: Handle<Mesh>,
    pub blood_red_mat: Handle<StandardMaterial>,
    pub blood_dark_mat: Handle<StandardMaterial>,
    pub blood_ice_mat: Handle<StandardMaterial>,
    pub blood_deep_mat: Handle<StandardMaterial>,
    pub blood_rock_mat: Handle<StandardMaterial>,
    pub spark_mat: Handle<StandardMaterial>,
}

/// Caches generated `StandardMaterial`s, live-rendered portraits, and compiled 3D rig GPU meshes.
#[derive(Resource, Default)]
pub struct MobMaterialCache {
    materials: HashMap<(MobKind, u8, bool), Handle<StandardMaterial>>,
    portraits: HashMap<(MobKind, u8, bool), Handle<Image>>,
    pub(crate) enemy_models: HashMap<&'static str, CompiledEntityModel>,
    pub(crate) animal_models: HashMap<(AnimalKind, bool), CompiledEntityModel>,
    pub(crate) npc_limb_meshes: Option<[Handle<Mesh>; 4]>,
    pub(crate) npc_head_meshes: HashMap<
        (
            crate::player::CharacterRace,
            crate::player::HairStyle,
            crate::player::BeardStyle,
        ),
        Handle<Mesh>,
    >,
    pub(crate) npc_torso_meshes:
        HashMap<(crate::player::CharacterRace, crate::player::CharacterGender), Handle<Mesh>>,
    pub shared: Option<MobSharedAssets>,
}

impl MobMaterialCache {
    pub fn ensure_shared(
        &mut self,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> MobSharedAssets {
        if let Some(ref s) = self.shared {
            return s.clone();
        }
        let bar_w = 0.62;
        let bar_h = 0.055;
        let s = MobSharedAssets {
            hp_bg_mesh: meshes.add(Cuboid::new(bar_w, bar_h, 0.012)),
            hp_fill_mesh: meshes.add(Cuboid::new(bar_w - 0.04, bar_h - 0.018, 0.016)),
            hp_bg_mat: materials.add(StandardMaterial {
                base_color: Color::srgba(0.06, 0.07, 0.09, 0.80),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            }),
            hp_enemy_fill_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.86, 0.26, 0.24),
                unlit: true,
                ..default()
            }),
            hp_animal_fill_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.42, 0.78, 0.44),
                unlit: true,
                ..default()
            }),
            hit_flash_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.95, 0.24, 0.22),
                emissive: LinearRgba::new(0.85, 0.12, 0.10, 1.0),
                perceptual_roughness: 0.7,
                ..default()
            }),
            blood_mesh: meshes.add(Cuboid::new(0.075, 0.075, 0.075)),
            spark_mesh: meshes.add(Cuboid::new(0.06, 0.06, 0.06)),
            blood_red_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.84, 0.12, 0.12),
                perceptual_roughness: 0.75,
                ..default()
            }),
            blood_dark_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.48, 0.06, 0.06),
                perceptual_roughness: 0.80,
                ..default()
            }),
            blood_ice_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.45, 0.86, 0.98),
                perceptual_roughness: 0.65,
                ..default()
            }),
            blood_deep_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.68, 0.24, 0.78),
                perceptual_roughness: 0.75,
                ..default()
            }),
            blood_rock_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.56, 0.54, 0.52),
                perceptual_roughness: 0.90,
                ..default()
            }),
            spark_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.94, 0.76),
                emissive: LinearRgba::new(0.9, 0.8, 0.5, 1.0),
                unlit: true,
                ..default()
            }),
        };
        self.shared = Some(s.clone());
        s
    }

    pub fn ensure_enemy_model(
        &mut self,
        subrace: EnemySubrace,
        meshes: &mut Assets<Mesh>,
    ) -> Option<&CompiledEntityModel> {
        let model_key = subrace.model_name();
        if let std::collections::hash_map::Entry::Vacant(e) = self.enemy_models.entry(model_key) {
            let def = load_enemy_model_def(subrace)?;
            let (bounds_min, bounds_max, body_bounds_min, body_bounds_max) =
                compute_model_bounds(&def);
            let bone_meshes = def
                .bones
                .iter()
                .map(|b| build_bone_mesh(b, def.tex_width, def.tex_height).map(|m| meshes.add(m)))
                .collect();
            e.insert(CompiledEntityModel {
                def,
                bone_meshes,
                bounds_min,
                bounds_max,
                body_bounds_min,
                body_bounds_max,
            });
        }
        self.enemy_models.get(model_key)
    }

    pub fn ensure_animal_model(
        &mut self,
        animal: AnimalKind,
        is_baby: bool,
        meshes: &mut Assets<Mesh>,
    ) -> Option<&CompiledEntityModel> {
        let effective_baby = is_baby && animal.has_baby();
        let key = (animal, effective_baby);
        if let std::collections::hash_map::Entry::Vacant(e) = self.animal_models.entry(key) {
            let def = load_entity_model_def(animal, effective_baby)?;
            let (bounds_min, bounds_max, body_bounds_min, body_bounds_max) =
                compute_model_bounds(&def);
            let bone_meshes = def
                .bones
                .iter()
                .map(|b| build_bone_mesh(b, def.tex_width, def.tex_height).map(|m| meshes.add(m)))
                .collect();
            e.insert(CompiledEntityModel {
                def,
                bone_meshes,
                bounds_min,
                bounds_max,
                body_bounds_min,
                body_bounds_max,
            });
        }
        self.animal_models.get(&key)
    }

    pub fn get_or_create(
        &mut self,
        kind: MobKind,
        variant: u8,
        is_baby: bool,
        meshes: &mut Assets<Mesh>,
        images: &mut Assets<Image>,
        materials: &mut Assets<StandardMaterial>,
        _asset_server: &AssetServer,
    ) -> Handle<StandardMaterial> {
        let eff_baby = match kind {
            MobKind::Animal(a) => is_baby && a.has_baby(),
            _ => false,
        };
        let eff_var = match kind {
            MobKind::Animal(a) => variant % a.variant_count().max(1),
            _ => variant % 3,
        };
        let key = (kind, eff_var, eff_baby);
        if let Some(h) = self.materials.get(&key) {
            return h.clone();
        }

        // NPCs use randomized dynamic character skins (reusing the Player Character Creator compositor)
        if let MobKind::Npc(subrace) = kind {
            let appearance = random_npc_appearance(subrace, eff_var);
            let atlas_img =
                crate::player::appearance::compose_character_skin_image(&appearance, subrace);
            let portrait = extract_subrect_portrait(&atlas_img, 16, 16, 16, 16);
            let texture_handle = images.add(atlas_img);
            self.portraits.insert(key, images.add(portrait));
            let mat = materials.add(StandardMaterial {
                base_color_texture: Some(texture_handle),
                perceptual_roughness: 0.84,
                metallic: 0.0,
                reflectance: 0.12,
                ..default()
            });
            self.materials.insert(key, mat.clone());
            return mat;
        }

        if let MobKind::Animal(animal) = kind {
            // Ensure 3D model definition is loaded so we can render its live 3D portrait.
            self.ensure_animal_model(animal, eff_baby, meshes);
            let path = resolve_animal_texture_path(animal, eff_var, eff_baby);
            if let Some(rgba) = path.as_deref().and_then(|p| image::open(p).ok().map(|i| i.into_rgba8()))
            {
                let portrait_img = if let Some(compiled) = self.animal_models.get(&(animal, eff_baby))
                {
                    portrait::render_model_portrait(&compiled.def, &rgba)
                } else {
                    extract_rgba_portrait(&rgba)
                };
                let (w, h) = rgba.dimensions();
                let atlas_img = make_nearest_image(w, h, rgba.into_raw());
                let texture_handle = images.add(atlas_img);
                self.portraits.insert(key, images.add(portrait_img));
                let mat = materials.add(StandardMaterial {
                    base_color_texture: Some(texture_handle),
                    alpha_mode: AlphaMode::Mask(0.5),
                    cull_mode: None,
                    double_sided: true,
                    perceptual_roughness: if animal.is_aquatic() { 0.72 } else { 0.88 },
                    metallic: 0.0,
                    reflectance: 0.14,
                    ..default()
                });
                self.materials.insert(key, mat.clone());
                return mat;
            } else {
                warn!("Missing entity texture for {} (baby={eff_baby}, v={eff_var})", animal.asset_stem());
                let fallback = make_nearest_image(1, 1, vec![255, 0, 255, 255]);
                let tex_h = images.add(fallback.clone());
                self.portraits.insert(key, images.add(fallback));
                let mat = materials.add(StandardMaterial {
                    base_color_texture: Some(tex_h),
                    ..default()
                });
                self.materials.insert(key, mat.clone());
                return mat;
            }
        }

        // Enemies use custom-UV JSON hierarchical rigs + hand-shaded pixel-art UV PNGs.
        let MobKind::Enemy(subrace) = kind else {
            unreachable!()
        };
        let family = subrace.family();
        let model_key = subrace.model_name();
        self.ensure_enemy_model(subrace, meshes);
        let id = subrace.id();
        let variant_disk = format!("assets/textures/entities/enemy_{id}{eff_var}.png");
        let base_disk = format!("assets/textures/entities/enemy_{id}.png");
        let disk_path = if eff_var > 0 && Path::new(&variant_disk).exists() {
            Some(variant_disk)
        } else if Path::new(&base_disk).exists() {
            Some(base_disk)
        } else {
            None
        };

        let (atlas_img, face_portrait, roughness) = if let Some(path) = disk_path
            && let Ok(rgba) = image::open(&path).map(|i| i.into_rgba8())
        {
            let portrait_img = if let Some(compiled) = self.enemy_models.get(model_key) {
                portrait::render_model_portrait(&compiled.def, &rgba)
            } else {
                extract_rgba_portrait(&rgba)
            };
            let (w, h) = rgba.dimensions();
            (
                make_nearest_image(w, h, rgba.into_raw()),
                portrait_img,
                enemy_skin_ramp(subrace, eff_var).roughness,
            )
        } else {
            warn!("Missing enemy texture for {} (v={eff_var})", id);
            let fallback = make_nearest_image(1, 1, vec![255, 0, 255, 255]);
            (fallback.clone(), fallback, 0.85)
        };

        let texture_handle = images.add(atlas_img);
        self.portraits.insert(key, images.add(face_portrait));

        let mat = match family {
            EnemyFamily::Banshee => materials.add(StandardMaterial {
                base_color_texture: Some(texture_handle),
                alpha_mode: AlphaMode::Blend,
                cull_mode: Some(bevy::render::render_resource::Face::Back),
                double_sided: false,
                emissive: LinearRgba::new(0.06, 0.10, 0.14, 1.0),
                perceptual_roughness: roughness,
                metallic: 0.0,
                reflectance: 0.18,
                ..default()
            }),
            EnemyFamily::Slime => materials.add(StandardMaterial {
                base_color_texture: Some(texture_handle),
                alpha_mode: AlphaMode::Mask(0.5),
                cull_mode: None,
                double_sided: true,
                perceptual_roughness: roughness,
                metallic: 0.0,
                reflectance: 0.65,
                ..default()
            }),
            _ => materials.add(StandardMaterial {
                base_color_texture: Some(texture_handle),
                alpha_mode: AlphaMode::Mask(0.5),
                cull_mode: None,
                double_sided: true,
                perceptual_roughness: roughness,
                metallic: 0.0,
                reflectance: 0.12,
                ..default()
            }),
        };
        self.materials.insert(key, mat.clone());
        mat
    }

    pub fn get_portrait(&self, kind: MobKind, variant: u8, is_baby: bool) -> Option<Handle<Image>> {
        let eff_baby = match kind {
            MobKind::Animal(a) => is_baby && a.has_baby(),
            _ => false,
        };
        let eff_var = match kind {
            MobKind::Animal(a) => variant % a.variant_count().max(1),
            _ => variant % 3,
        };
        self.portraits
            .get(&(kind, eff_var, eff_baby))
            .or_else(|| self.portraits.get(&(kind, 0, eff_baby)))
            .or_else(|| self.portraits.get(&(kind, 0, false)))
            .cloned()
    }
}

/// Resolves the prefixed PNG file for a wildlife species, variant, and age.
fn resolve_animal_texture_path(animal: AnimalKind, variant: u8, is_baby: bool) -> Option<String> {
    let stem = animal.asset_stem();
    let candidates: Vec<String> = if is_baby {
        if variant > 0 {
            vec![
                format!("assets/textures/entities/{stem}_baby{variant}.png"),
                format!("assets/textures/entities/{stem}_baby.png"),
                format!("assets/textures/entities/{stem}{variant}.png"),
                format!("assets/textures/entities/{stem}.png"),
            ]
        } else {
            vec![
                format!("assets/textures/entities/{stem}_baby.png"),
                format!("assets/textures/entities/{stem}.png"),
            ]
        }
    } else if variant > 0 {
        vec![
            format!("assets/textures/entities/{stem}{variant}.png"),
            format!("assets/textures/entities/{stem}.png"),
        ]
    } else {
        vec![format!("assets/textures/entities/{stem}.png")]
    };
    candidates.into_iter().find(|p| Path::new(p).exists())
}

/// Preloads all mob models, textures, and live 3D portraits once at Startup.
pub fn preload_mob_assets_startup(
    mut mat_cache: ResMut<MobMaterialCache>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
) {
    mat_cache.ensure_shared(&mut meshes, &mut materials);
    for &kind in &MobKind::ALL {
        match kind {
            MobKind::Npc(_) => {
                mat_cache.get_or_create(
                    kind,
                    0,
                    false,
                    &mut meshes,
                    &mut images,
                    &mut materials,
                    &asset_server,
                );
            }
            MobKind::Enemy(_) => {
                for variant in 0..3u8 {
                    mat_cache.get_or_create(
                        kind,
                        variant,
                        false,
                        &mut meshes,
                        &mut images,
                        &mut materials,
                        &asset_server,
                    );
                }
            }
            MobKind::Animal(animal) => {
                let vars = animal.variant_count().max(1);
                for variant in 0..vars {
                    mat_cache.get_or_create(
                        kind,
                        variant,
                        false,
                        &mut meshes,
                        &mut images,
                        &mut materials,
                        &asset_server,
                    );
                    if animal.has_baby() {
                        mat_cache.get_or_create(
                            kind,
                            variant,
                            true,
                            &mut meshes,
                            &mut images,
                            &mut materials,
                            &asset_server,
                        );
                    }
                }
            }
        }
    }
}

/// Copies pre-rendered live 3D mob portraits into `BlockIcons` for every summoning miniature item.
pub fn sync_mob_spawner_icons(
    mat_cache: Res<MobMaterialCache>,
    mut block_icons: ResMut<crate::gameplay::BlockIcons>,
) {
    for &kind in &MobKind::ALL {
        if let Some(voxel) = crate::world::Voxel::from_mob_kind(kind)
            && let Some(portrait) = mat_cache.get_portrait(kind, 0, false)
        {
            block_icons.set_icon(voxel, portrait);
        }
    }
}

fn make_nearest_image(width: u32, height: u32, data: Vec<u8>) -> Image {
    let mut img = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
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

fn extract_rgba_portrait(rgba: &RgbaImage) -> Image {
    let (w, h) = rgba.dimensions();
    let mut portrait_data = vec![0u8; 16 * 16 * 4];
    for py in 0..16u32.min(h) {
        for px in 0..16u32.min(w) {
            let p = rgba.get_pixel(px, py);
            let di = ((py * 16 + px) * 4) as usize;
            portrait_data[di..di + 4].copy_from_slice(&p.0);
        }
    }
    make_nearest_image(16, 16, portrait_data)
}

/// Generates a varied, lore-appropriate random appearance for an NPC of `subrace`.
pub fn random_npc_appearance(
    subrace: crate::player::CharacterSubrace,
    seed: u8,
) -> crate::player::appearance::CharacterAppearance {
    use crate::player::appearance::{
        BeardStyle, BodyBuild, CharacterAppearance, CharacterGender, HairStyle,
    };
    let mut app = CharacterAppearance::default();
    app.apply_origin_defaults(subrace);
    let h = wang_hash(seed as u32 + 17, (subrace as u32) * 31 + 7);
    app.skin_tone = seed % 3;
    app.gender = if (h & 1) == 0 {
        CharacterGender::Masculine
    } else {
        CharacterGender::Feminine
    };
    app.body_build = BodyBuild::ALL[((h >> 1) % 3) as usize];
    app.hair_style = HairStyle::ALL[((h >> 3) % (HairStyle::ALL.len() as u32)) as usize];
    app.beard_style = if app.gender == CharacterGender::Feminine {
        BeardStyle::None
    } else if subrace.parent_race() == crate::player::CharacterRace::Dwarf {
        BeardStyle::ALL[1 + ((h >> 6) % (BeardStyle::ALL.len() as u32 - 1)) as usize]
    } else if (h >> 6).is_multiple_of(3) {
        BeardStyle::ALL[1]
    } else {
        BeardStyle::None
    };
    app.hair_color = ((h >> 9) % 10) as u8;
    app.eye_color = ((h >> 13) % 10) as u8;
    app.outfit_primary = ((h >> 17) % 10) as u8;
    app.outfit_secondary = ((h >> 21) % 10) as u8;
    app
}

pub(super) fn extract_subrect_portrait(img: &Image, x0: u32, y0: u32, rw: u32, rh: u32) -> Image {
    let w = img.texture_descriptor.size.width;
    let h = img.texture_descriptor.size.height;
    let mut out = vec![0u8; (rw * rh * 4) as usize];
    if let Some(ref src) = img.data {
        for py in 0..rh {
            for px in 0..rw {
                let sx = (x0 + px).min(w.saturating_sub(1));
                let sy = (y0 + py).min(h.saturating_sub(1));
                let si = ((sy * w + sx) * 4) as usize;
                let di = ((py * rw + px) * 4) as usize;
                if si + 4 <= src.len() {
                    out[di..di + 4].copy_from_slice(&src[si..si + 4]);
                }
            }
        }
    }
    make_nearest_image(rw, rh, out)
}
