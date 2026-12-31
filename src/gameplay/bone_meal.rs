use bevy::prelude::*;

use crate::{
    core::FastRng,
    generation::{BiomeType, TerrainGenerator},
    world::{BlockShape, Voxel, VoxelWorld, WorldModificationStore},
};

use super::crops;

const MAX_BAMBOO_HEIGHT: i32 = 12;
const MAX_CACTUS_HEIGHT: i32 = 6;
const MAX_SUGAR_CANE_HEIGHT: i32 = 5;
const MAX_HANGING_DEPTH: i32 = 12;
const MAX_ALGAE_HEIGHT: i32 = 12;

const CORAL_PAIRS: [(Voxel, Voxel); 9] = [
    (Voxel::CoralSun, Voxel::CoralSunFan),
    (Voxel::CoralBubble, Voxel::CoralBubbleFan),
    (Voxel::CoralFire, Voxel::CoralFireFan),
    (Voxel::CoralBrain, Voxel::CoralBrainFan),
    (Voxel::CoralHorn, Voxel::CoralHornFan),
    (Voxel::CoralIvory, Voxel::CoralIvoryFan),
    (Voxel::CoralStaghorn, Voxel::CoralStaghornFan),
    (Voxel::CoralTube, Voxel::CoralTubeFan),
    (Voxel::CoralThorn, Voxel::CoralThornFan),
];

const WALL_DIRS: [(IVec3, u8); 4] = [
    (IVec3::Z, 1),
    (IVec3::NEG_Z, 2),
    (IVec3::X, 3),
    (IVec3::NEG_X, 4),
];

/// Visual & acoustic category for Bone Meal feedback (particles + SFX).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoneMealEffectCategory {
    Flora,
    BigGrowth,
    Aquatic,
}

/// Result of applying Bone Meal to a target voxel.
#[derive(Clone, Debug)]
pub struct BoneMealResult {
    pub edited: Vec<IVec3>,
    pub category: BoneMealEffectCategory,
    pub center: Vec3,
}

struct BoneMealEditor<'a> {
    world: &'a mut VoxelWorld,
    mods: &'a mut WorldModificationStore,
    edited: Vec<IVec3>,
}

impl<'a> BoneMealEditor<'a> {
    fn new(world: &'a mut VoxelWorld, mods: &'a mut WorldModificationStore) -> Self {
        Self {
            world,
            mods,
            edited: Vec::new(),
        }
    }

    #[inline]
    fn vox(&self, pos: IVec3) -> Option<Voxel> {
        self.world.get_voxel(pos)
    }

    #[inline]
    fn is_solid(&self, pos: IVec3) -> bool {
        self.vox(pos).is_some_and(Voxel::is_solid_opaque)
    }

    #[inline]
    fn is_water(&self, pos: IVec3) -> bool {
        self.vox(pos).is_some_and(Voxel::is_water)
    }

    fn set(&mut self, pos: IVec3, voxel: Voxel, shape: BlockShape, orient: u8) {
        self.world.set_voxel(pos, voxel);
        self.world.set_fluid_level(pos, 0);
        self.world.set_shape(pos, shape, orient);
        self.world.set_extra_slab(pos, None);
        self.mods.record(pos, voxel);
        self.mods.record_fluid_level(pos, 0);
        self.mods.record_shape(pos, shape, orient);
        self.mods.record_extra_slab(pos, None);
        self.edited.push(pos);
    }

    fn set_pair(&mut self, pos: IVec3, bottom: Voxel, top: Voxel) {
        let shape = bottom.default_shape();
        self.set(pos, bottom, shape, 0);
        self.set(pos + IVec3::Y, top, shape, 0);
    }

    fn column_span(&self, pos: IVec3, pred: impl Fn(Voxel) -> bool) -> (IVec3, IVec3) {
        let mut top = pos;
        while self.vox(top + IVec3::Y).is_some_and(&pred) {
            top += IVec3::Y;
        }
        let mut base = pos;
        while self.vox(base - IVec3::Y).is_some_and(&pred) {
            base -= IVec3::Y;
        }
        (base, top)
    }

    fn finish(self, category: BoneMealEffectCategory, center: Vec3) -> BoneMealResult {
        BoneMealResult {
            edited: self.edited,
            category,
            center,
        }
    }
}

/// Applies Bone Meal to `hit_voxel` (clicked on `face_normal`), returning modified coordinates.
pub fn apply_bone_meal(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    generator: Option<&TerrainGenerator>,
    hit_voxel: IVec3,
    face_normal: IVec3,
    rng_seed: u64,
) -> Vec<IVec3> {
    apply_bone_meal_detailed(
        world,
        modifications,
        generator,
        hit_voxel,
        face_normal,
        rng_seed,
    )
    .edited
}

/// Applies Bone Meal to `hit_voxel` (clicked on `face_normal`), returning modified coordinates,
/// feedback category, and world-space effect center.
pub fn apply_bone_meal_detailed(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    generator: Option<&TerrainGenerator>,
    hit_voxel: IVec3,
    face_normal: IVec3,
    rng_seed: u64,
) -> BoneMealResult {
    let mut rng = mix_seed(hit_voxel, rng_seed);
    let default_center = hit_voxel.as_vec3() + Vec3::splat(0.5);
    let Some(hit_vox) = world.get_voxel(hit_voxel) else {
        return BoneMealResult {
            edited: Vec::new(),
            category: BoneMealEffectCategory::Flora,
            center: default_center,
        };
    };

    // 1. Agricultural crops & hanging tree fruits
    if crops::advance_crop(world, modifications, hit_voxel) {
        let mut edited = vec![hit_voxel, hit_voxel + IVec3::Y];
        if matches!(
            hit_vox,
            Voxel::CropMelonStemStage2 | Voxel::CropPumpkinStemStage2
        ) {
            edited.extend([
                hit_voxel + IVec3::X,
                hit_voxel + IVec3::NEG_X,
                hit_voxel + IVec3::Z,
                hit_voxel + IVec3::NEG_Z,
            ]);
        }
        return BoneMealResult {
            edited,
            category: BoneMealEffectCategory::Flora,
            center: default_center,
        };
    }

    // 2. Tree saplings & bamboo sapling
    if crops::is_sapling(hit_vox) {
        return BoneMealResult {
            edited: crops::grow_sapling(world, modifications, hit_voxel, rng),
            category: BoneMealEffectCategory::BigGrowth,
            center: default_center + Vec3::Y * 0.8,
        };
    }

    let mut ed = BoneMealEditor::new(world, modifications);

    // 3. Floor mushrooms -> Giant Mushroom prefab (does NOT auto-grow naturally)
    if let Some(family) = mushroom_to_prefab_family(hit_vox) {
        grow_giant_mushroom_from_small(&mut ed, hit_voxel, family, rng);
        return ed.finish(
            BoneMealEffectCategory::BigGrowth,
            default_center + Vec3::Y * 0.6,
        );
    }

    // 3b. Shelf Mushrooms & Shelf Corals (stage 0 -> stage 1)
    if hit_vox.is_shelf_const() {
        let (s, orient) = ed.world.get_shape(hit_voxel);
        if s == BlockShape::Shelf && (orient & 0x04) == 0 {
            let next_o = orient | 0x04;
            ed.world.set_shape(hit_voxel, BlockShape::Shelf, next_o);
            ed.mods.record_shape(hit_voxel, BlockShape::Shelf, next_o);
            ed.edited.push(hit_voxel);
            let cat = if hit_vox.is_shelf_coral_const() {
                BoneMealEffectCategory::Aquatic
            } else {
                BoneMealEffectCategory::Flora
            };
            return ed.finish(cat, default_center);
        }
    }

    // 3c. ConnectedSheet blocks (Algae tuft, Lichen sprouted, Ivy flowering, Moss Clump spread)
    if hit_vox.is_connected_sheet_const() {
        let (s, orient) = ed.world.get_shape(hit_voxel);
        if s == BlockShape::ConnectedSheet && hit_vox != Voxel::AquaPondweedMat {
            let can_activate = match hit_vox {
                Voxel::AquaAlgae | Voxel::VegeMossClump | Voxel::VegeArcticMossClump => {
                    (orient & 0x20) != 0 && (orient & 0x40) == 0
                }
                Voxel::VegeLichen | Voxel::VegeIvy => (orient & 0x40) == 0,
                _ => false,
            };
            if can_activate {
                let next_o = orient | 0x40;
                ed.world
                    .set_shape(hit_voxel, BlockShape::ConnectedSheet, next_o);
                ed.mods
                    .record_shape(hit_voxel, BlockShape::ConnectedSheet, next_o);
                ed.edited.push(hit_voxel);
                let cat = if hit_vox == Voxel::AquaAlgae {
                    BoneMealEffectCategory::Aquatic
                } else {
                    BoneMealEffectCategory::Flora
                };
                return ed.finish(cat, default_center);
            }
            // Spread onto adjacent solid faces
            let (buf, len) = shuffled_offsets(&mut rng, true, true);
            let mut spread = 0usize;
            for &off in &buf[..len] {
                if spread >= 3 {
                    break;
                }
                let p = hit_voxel + off;
                let cur = ed.vox(p);
                let valid_space = if hit_vox == Voxel::AquaAlgae {
                    matches!(cur, Some(Voxel::Air)) || cur.is_some_and(Voxel::is_water)
                } else {
                    cur == Some(Voxel::Air)
                };
                if !valid_space {
                    continue;
                }
                let mut fmask = 0u8;
                const DIRS: [(IVec3, u8); 6] = [
                    (IVec3::NEG_Z, 0x01),
                    (IVec3::X, 0x02),
                    (IVec3::Z, 0x04),
                    (IVec3::NEG_X, 0x08),
                    (IVec3::Y, 0x10),
                    (IVec3::NEG_Y, 0x20),
                ];
                for &(dir, bit) in &DIRS {
                    if hit_vox == Voxel::VegeIvy && bit == 0x10 {
                        continue;
                    }
                    if ed.is_solid(p + dir) {
                        fmask |= bit;
                    }
                }
                if fmask != 0 {
                    ed.set(p, hit_vox, BlockShape::ConnectedSheet, fmask);
                    spread += 1;
                }
            }
            let cat = if hit_vox == Voxel::AquaAlgae {
                BoneMealEffectCategory::Aquatic
            } else {
                BoneMealEffectCategory::Flora
            };
            return ed.finish(cat, default_center);
        }
    }

    // 4. Vertical column flora (bamboo, cactus, sugar cane)
    if matches!(
        hit_vox,
        Voxel::WildBambooStalk
            | Voxel::WildCactus
            | Voxel::WildSugarCaneBody
            | Voxel::WildSugarCaneTip
    ) {
        grow_vertical_column(&mut ed, hit_voxel, hit_vox, &mut rng);
        let center = ed
            .edited
            .last()
            .map_or(default_center, |p| p.as_vec3() + Vec3::splat(0.5));
        return ed.finish(BoneMealEffectCategory::Flora, center);
    }

    // 5. Downward hanging flora & wall vines
    if hanging_pair(hit_vox).is_some()
        || matches!(
            hit_vox,
            Voxel::VegeVines | Voxel::VegeMossVines | Voxel::VegeArcticMossVines
        )
    {
        grow_hanging_downward(&mut ed, hit_voxel, hit_vox, &mut rng);
        let center = ed
            .edited
            .last()
            .map_or(default_center, |p| p.as_vec3() + Vec3::splat(0.5));
        return ed.finish(BoneMealEffectCategory::Flora, center);
    }

    // 6. Upward aquatic algae & short -> tall seagrass (falls through to spreading at cap)
    if algae_pair(hit_vox).is_some() || hit_vox == Voxel::Seagrass {
        grow_aquatic_upward(&mut ed, hit_voxel, hit_vox);
        if !ed.edited.is_empty() {
            let center = ed
                .edited
                .last()
                .map_or(default_center, |p| p.as_vec3() + Vec3::splat(0.5));
            return ed.finish(BoneMealEffectCategory::Aquatic, center);
        }
    }

    // 7. Spread existing flora, corals, coral fans (floor or wall), or floating pads
    if is_spreadable_flora(hit_vox) {
        spread_flora_around(&mut ed, hit_voxel, hit_vox, &mut rng);
        let category = if is_floating_surface_pad(hit_vox) || is_submerged_spread_flora(hit_vox) {
            BoneMealEffectCategory::Aquatic
        } else {
            BoneMealEffectCategory::Flora
        };
        return ed.finish(category, default_center);
    }

    // 8. Bare terrain / underwater seabed / underwater coral wall population
    if hit_vox.is_solid_opaque() {
        if face_normal == IVec3::Y {
            let underwater = ed.is_water(hit_voxel + IVec3::Y);
            bonemeal_terrain(&mut ed, generator, hit_voxel, &mut rng);
            let category = if underwater {
                BoneMealEffectCategory::Aquatic
            } else {
                BoneMealEffectCategory::Flora
            };
            return ed.finish(category, default_center + Vec3::Y * 0.65);
        }
        if face_normal.y == 0 && ed.is_water(hit_voxel + face_normal) {
            bonemeal_underwater_wall(
                &mut ed,
                generator,
                hit_voxel,
                face_normal,
                hit_vox,
                &mut rng,
            );
            return ed.finish(
                BoneMealEffectCategory::Aquatic,
                (hit_voxel + face_normal).as_vec3() + Vec3::splat(0.5),
            );
        }
    }

    ed.finish(BoneMealEffectCategory::Flora, default_center)
}

#[inline]
fn mix_seed(p: IVec3, seed: u64) -> u64 {
    let mut s = seed ^ 0xB04E_3EA1_55AA_1234;
    s ^= (p.x as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    s ^= (p.y as i64 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    s ^= (p.z as i64 as u64).wrapping_mul(0x94D0_49BB_1331_11EB);
    s = s.wrapping_mul(0x517C_C1B7_2722_0A95) ^ (s >> 29);
    if s == 0 { 0xCAFE_BABE_1234_5678 } else { s }
}

#[inline]
fn next_u32(rng: &mut u64) -> u32 {
    FastRng::step_u32(rng)
}

#[inline]
fn next_range_i32(rng: &mut u64, lo: i32, hi_inclusive: i32) -> i32 {
    lo + (next_u32(rng) % (hi_inclusive - lo + 1).max(1) as u32) as i32
}

/// Zero-allocation stack shuffle of candidate offsets within radius sqrt(5).
fn shuffled_offsets(rng: &mut u64, include_dy: bool, include_zero: bool) -> ([IVec3; 63], usize) {
    let mut buf = [IVec3::ZERO; 63];
    let mut len = 0usize;
    if include_zero {
        buf[0] = IVec3::ZERO;
        len = 1;
    }
    let ys: &[i32] = if include_dy { &[0, 1, -1] } else { &[0] };
    let start = len;
    for &dy in ys {
        for dz in -2..=2 {
            for dx in -2..=2 {
                if (dx != 0 || dy != 0 || dz != 0) && dx * dx + dz * dz <= 5 {
                    buf[len] = IVec3::new(dx, dy, dz);
                    len += 1;
                }
            }
        }
    }
    for i in (start + 1..len).rev() {
        let j = start + (next_u32(rng) as usize) % (i - start + 1);
        buf.swap(i, j);
    }
    (buf, len)
}

fn pick_weighted<T: Copy>(roll: u32, entries: &[(u32, T)]) -> T {
    let mut acc = 0u32;
    for &(weight, value) in entries {
        acc += weight;
        if roll < acc {
            return value;
        }
    }
    entries.last().expect("weighted table must be non-empty").1
}

fn mushroom_to_prefab_family(voxel: Voxel) -> Option<&'static str> {
    match voxel {
        Voxel::MushroomAmanita => Some("amanita"),
        Voxel::MushroomField => Some("field"),
        Voxel::MushroomIndigo => Some("indigo"),
        Voxel::MushroomPorcini => Some("porcini"),
        _ => None,
    }
}

fn grow_giant_mushroom_from_small(ed: &mut BoneMealEditor<'_>, pos: IVec3, family: &str, rng: u64) {
    let registry = crate::generation::prefabs::get_prefab_registry();
    let all_variants = registry.variants("mushroom", family);
    if all_variants.is_empty() {
        return;
    }
    let giants: Vec<_> = all_variants
        .iter()
        .filter(|p| p.blocks.len() > 20)
        .collect();
    let prefab = if !giants.is_empty() {
        giants[(rng as usize) % giants.len()].as_ref()
    } else {
        all_variants[(rng as usize) % all_variants.len()].as_ref()
    };

    let can_overwrite = |v: Voxel| {
        v == Voxel::Air
            || v.is_leaves()
            || v.is_flora_billboard()
            || v.is_mushroom()
            || v.is_water()
            || v == Voxel::VegeLeafLitter
    };

    let max_dy = prefab.blocks.iter().map(|b| b.dy as i32).max().unwrap_or(4);
    for dy in 1..=max_dy.min(6) {
        if ed
            .vox(pos + IVec3::Y * dy)
            .is_some_and(|v| !can_overwrite(v))
        {
            return;
        }
    }

    let rot_steps = ((rng >> 24) & 3) as u8;
    ed.edited.reserve(prefab.blocks.len() + 1);
    ed.set(pos, Voxel::Air, BlockShape::Full, 0);

    for b in &prefab.blocks {
        if b.voxel.is_prefab_marker() || b.voxel == Voxel::Air {
            continue;
        }
        let (rdx, rdz) = crate::generation::prefabs::rotate_offset_cw(b.dx, b.dz, rot_steps);
        let wp = IVec3::new(pos.x + rdx as i32, pos.y + b.dy as i32, pos.z + rdz as i32);
        if ed.vox(wp).is_some_and(can_overwrite) {
            let orient = crate::generation::prefabs::rotate_shape_orient_cw(
                b.voxel, b.shape, b.orient, rot_steps,
            );
            ed.set(wp, b.voxel, b.shape, orient);
        }
    }
}

fn grow_vertical_column(
    ed: &mut BoneMealEditor<'_>,
    hit_pos: IVec3,
    hit_vox: Voxel,
    rng: &mut u64,
) {
    let is_sugar_cane = matches!(hit_vox, Voxel::WildSugarCaneBody | Voxel::WildSugarCaneTip);
    let (max_h, shape) = match hit_vox {
        Voxel::WildBambooStalk => (MAX_BAMBOO_HEIGHT, BlockShape::Bamboo),
        Voxel::WildCactus => (MAX_CACTUS_HEIGHT, BlockShape::Cactus),
        Voxel::WildSugarCaneBody | Voxel::WildSugarCaneTip => {
            (MAX_SUGAR_CANE_HEIGHT, BlockShape::CrossBillboard)
        }
        _ => return,
    };

    let (base, top) = ed.column_span(hit_pos, |v| {
        if is_sugar_cane {
            matches!(v, Voxel::WildSugarCaneBody | Voxel::WildSugarCaneTip)
        } else {
            v == hit_vox
        }
    });
    let current_h = top.y - base.y + 1;
    if current_h >= max_h {
        return;
    }

    let step = if hit_vox == Voxel::WildBambooStalk {
        next_range_i32(rng, 1, 2)
    } else {
        1
    };
    for dy in 1..=step.min(max_h - current_h) {
        let next = top + IVec3::Y * dy;
        if ed.vox(next) != Some(Voxel::Air) {
            break;
        }
        if is_sugar_cane {
            ed.set_pair(
                next - IVec3::Y,
                Voxel::WildSugarCaneBody,
                Voxel::WildSugarCaneTip,
            );
        } else {
            ed.set(next, hit_vox, shape, 0);
        }
    }
}

fn hanging_pair(voxel: Voxel) -> Option<(Voxel, Voxel)> {
    match voxel {
        Voxel::VegeArcticMossHangingTip | Voxel::VegeArcticMossHangingBody => Some((
            Voxel::VegeArcticMossHangingTip,
            Voxel::VegeArcticMossHangingBody,
        )),
        Voxel::VegeHangingCaveVinesTip | Voxel::VegeHangingCaveVinesBody => Some((
            Voxel::VegeHangingCaveVinesTip,
            Voxel::VegeHangingCaveVinesBody,
        )),
        Voxel::VegeHangingRootsTip | Voxel::VegeHangingRootsBody => {
            Some((Voxel::VegeHangingRootsTip, Voxel::VegeHangingRootsBody))
        }
        Voxel::VegeMossHangingTip | Voxel::VegeMossHangingBody => {
            Some((Voxel::VegeMossHangingTip, Voxel::VegeMossHangingBody))
        }
        Voxel::VegeHangingVinesTip | Voxel::VegeHangingVinesBody => {
            Some((Voxel::VegeHangingVinesTip, Voxel::VegeHangingVinesBody))
        }
        Voxel::WillowStrandsTip | Voxel::WillowStrandsBody => {
            Some((Voxel::WillowStrandsTip, Voxel::WillowStrandsBody))
        }
        Voxel::PalmSkirtTip | Voxel::PalmSkirtBody => {
            Some((Voxel::PalmSkirtTip, Voxel::PalmSkirtBody))
        }
        _ => None,
    }
}

fn grow_hanging_downward(
    ed: &mut BoneMealEditor<'_>,
    hit_pos: IVec3,
    hit_vox: Voxel,
    rng: &mut u64,
) {
    if let Some((tip_v, body_v)) = hanging_pair(hit_vox) {
        let (bottom, top) = ed.column_span(hit_pos, |v| v == tip_v || v == body_v);
        let depth = top.y - bottom.y + 1;
        if depth >= MAX_HANGING_DEPTH {
            return;
        }
        for dy in 1..=next_range_i32(rng, 1, 2).min(MAX_HANGING_DEPTH - depth) {
            let next = bottom - IVec3::Y * dy;
            if ed.vox(next) != Some(Voxel::Air) {
                break;
            }
            ed.set(next + IVec3::Y, body_v, BlockShape::CrossBillboard, 0);
            ed.set(next, tip_v, BlockShape::CrossBillboard, 0);
        }
        return;
    }

    if matches!(
        hit_vox,
        Voxel::VegeVines | Voxel::VegeMossVines | Voxel::VegeArcticMossVines
    ) {
        let (_, orient) = ed.world.get_shape(hit_pos);
        let (bottom, top) = ed.column_span(hit_pos, |v| v == hit_vox);
        let next = bottom - IVec3::Y;
        if top.y - bottom.y + 1 < MAX_HANGING_DEPTH && ed.vox(next) == Some(Voxel::Air) {
            ed.set(next, hit_vox, BlockShape::WallDecal, orient);
        }
    }
}

fn algae_pair(voxel: Voxel) -> Option<(Voxel, Voxel)> {
    match voxel {
        Voxel::AlgaeKelp | Voxel::AlgaeKelpPlant => Some((Voxel::AlgaeKelp, Voxel::AlgaeKelpPlant)),
        Voxel::AlgaeBullwhip | Voxel::AlgaeBullwhipPlant => {
            Some((Voxel::AlgaeBullwhip, Voxel::AlgaeBullwhipPlant))
        }
        Voxel::AlgaeDelesseria | Voxel::AlgaeDelesseriaPlant => {
            Some((Voxel::AlgaeDelesseria, Voxel::AlgaeDelesseriaPlant))
        }
        Voxel::AlgaeSargassum | Voxel::AlgaeSargassumPlant => {
            Some((Voxel::AlgaeSargassum, Voxel::AlgaeSargassumPlant))
        }
        Voxel::AquaPondweed | Voxel::AquaPondweedPlant => {
            Some((Voxel::AquaPondweed, Voxel::AquaPondweedPlant))
        }
        _ => None,
    }
}

fn grow_aquatic_upward(ed: &mut BoneMealEditor<'_>, hit_pos: IVec3, hit_vox: Voxel) {
    if hit_vox == Voxel::Seagrass {
        if ed.is_water(hit_pos + IVec3::Y) {
            ed.set_pair(hit_pos, Voxel::SeagrassBody, Voxel::SeagrassTip);
        }
        return;
    }
    let Some((tip_v, plant_v)) = algae_pair(hit_vox) else {
        return;
    };
    let (base, top) = ed.column_span(hit_pos, |v| v == tip_v || v == plant_v);
    if top.y - base.y + 1 < MAX_ALGAE_HEIGHT {
        if ed.is_water(top + IVec3::Y) {
            ed.set_pair(top, plant_v, tip_v);
        } else if tip_v == Voxel::AquaPondweed && ed.vox(top + IVec3::Y) == Some(Voxel::Air) {
            ed.set(top, Voxel::AquaPondweedPlant, BlockShape::CrossBillboard, 0);
            ed.set(
                top + IVec3::Y,
                Voxel::AquaPondweedMat,
                BlockShape::ConnectedSheet,
                0x20,
            );
        }
    }
}

#[inline]
fn is_floating_surface_pad(voxel: Voxel) -> bool {
    matches!(
        voxel,
        Voxel::LilyPad
            | Voxel::Duckweed
            | Voxel::VictoriaAmazonica
            | Voxel::WaterLiliesPink
            | Voxel::WaterLiliesWhite
            | Voxel::WaterLiliesYellow
            | Voxel::AquaConferva
            | Voxel::AquaDwarfLilyPad
            | Voxel::AquaPondweedMat
    )
}

#[inline]
fn is_submerged_spread_flora(voxel: Voxel) -> bool {
    voxel.is_coral_plant()
        || voxel.is_coral_fan()
        || algae_pair(voxel).is_some()
        || matches!(
            voxel,
            Voxel::Seagrass
                | Voxel::SeagrassBody
                | Voxel::SeagrassTip
                | Voxel::Seaweed
                | Voxel::AquaSeaWhipBody
                | Voxel::AquaSeaWhipTip
        )
}

#[inline]
fn is_spreadable_flora(voxel: Voxel) -> bool {
    is_floating_surface_pad(voxel)
        || is_submerged_spread_flora(voxel)
        || voxel.is_double_tall_bottom()
        || voxel.is_double_tall_top()
        || voxel == Voxel::VegeLeafLitter
        || voxel == Voxel::VegeRootlet
        || voxel.is_flower_bed_const()
        || (voxel.is_flora_billboard() && !voxel.is_hanging_flora())
}

fn find_wall_coral_fan_orient(
    ed: &BoneMealEditor<'_>,
    water_pos: IVec3,
    preferred: Option<IVec3>,
    rng: &mut u64,
) -> Option<u8> {
    if let Some(pref) = preferred
        && let Some((_, orient)) = WALL_DIRS.iter().find(|&&(d, _)| d == pref)
        && ed.is_solid(water_pos - pref)
    {
        return Some(*orient);
    }
    let mut candidates = [0u8; 4];
    let mut count = 0usize;
    for &(dir, orient) in &WALL_DIRS {
        if ed.is_solid(water_pos - dir) {
            candidates[count] = orient;
            count += 1;
        }
    }
    (count > 0).then(|| candidates[(next_u32(rng) as usize) % count])
}

fn spread_coral_fan(
    ed: &mut BoneMealEditor<'_>,
    hit_pos: IVec3,
    fan_vox: Voxel,
    offsets: &[IVec3],
    rng: &mut u64,
) {
    let hit_orient = ed.world.get_shape(hit_pos).1 % 5;
    let preferred_wall = WALL_DIRS
        .iter()
        .find(|&&(_, o)| o == hit_orient)
        .map(|&(d, _)| d);
    let target_count = next_range_i32(rng, 2, 4) as usize;

    if let Some(pref_dir) = preferred_wall {
        // Pass 1a: same reef wall face so fans face consistently outward
        for &off in offsets {
            let p = hit_pos + off;
            if ed.is_water(p) && ed.is_solid(p - pref_dir) {
                ed.set(p, fan_vox, BlockShape::CoralFan, hit_orient);
                if ed.edited.len() >= target_count {
                    return;
                }
            }
        }
        // Pass 1b: adjacent reef corner walls
        for &off in offsets {
            let p = hit_pos + off;
            if !ed.edited.contains(&p)
                && ed.is_water(p)
                && let Some(orient) = find_wall_coral_fan_orient(ed, p, Some(pref_dir), rng)
            {
                ed.set(p, fan_vox, BlockShape::CoralFan, orient);
                if ed.edited.len() >= target_count {
                    return;
                }
            }
        }
        // Pass 2: floor fallback if wall slots are scarce
        for &off in offsets {
            let p = hit_pos + off;
            if !ed.edited.contains(&p) && ed.is_water(p) && ed.is_solid(p - IVec3::Y) {
                ed.set(p, fan_vox, BlockShape::CoralFan, 0);
                if ed.edited.len() >= target_count {
                    return;
                }
            }
        }
        return;
    }

    for &off in offsets {
        let p = hit_pos + off;
        if !ed.is_water(p) {
            continue;
        }
        let wall_orient = find_wall_coral_fan_orient(ed, p, None, rng);
        let floor_ok = ed.is_solid(p - IVec3::Y);
        let chosen = if floor_ok && (wall_orient.is_none() || (next_u32(rng) % 100) < 75) {
            Some(0)
        } else {
            wall_orient
        };
        if let Some(orient) = chosen {
            ed.set(p, fan_vox, BlockShape::CoralFan, orient);
            if ed.edited.len() >= target_count {
                return;
            }
        }
    }
}

fn spread_flora_around(ed: &mut BoneMealEditor<'_>, hit_pos: IVec3, hit_vox: Voxel, rng: &mut u64) {
    let include_dy = !is_floating_surface_pad(hit_vox);
    let (buf, len) = shuffled_offsets(rng, include_dy, false);
    let offsets = &buf[..len];

    if hit_vox == Voxel::VegeClover {
        let (_, cur_o) = ed.world.get_shape(hit_pos);
        let seg = ((cur_o >> 2) & 3).min(2) + 1;
        let grown = (cur_o & 3) | (seg << 2) | 0x10;
        ed.set(hit_pos, Voxel::VegeClover, BlockShape::Clover, grown);
        let cap = next_range_i32(rng, 2, 4) as usize + 1;
        for &off in offsets {
            let p = hit_pos + off;
            if ed.vox(p) == Some(Voxel::Air) && ed.is_solid(p - IVec3::Y) {
                let mut o = (next_u32(rng) & 3) as u8;
                if next_u32(rng).is_multiple_of(4) {
                    o |= 0x10;
                }
                ed.set(p, Voxel::VegeClover, BlockShape::Clover, o);
                if ed.edited.len() >= cap {
                    break;
                }
            }
        }
        return;
    }

    if hit_vox.is_floor_flower_bed_const() {
        let (_, cur_o) = ed.world.get_shape(hit_pos);
        let seg = (cur_o >> 2) & 3;
        if seg < 3 {
            let grown = (cur_o & 3) | ((seg + 1) << 2);
            ed.set(hit_pos, hit_vox, BlockShape::FlowerBed, grown);
        } else {
            let cap = next_range_i32(rng, 2, 4) as usize;
            for &off in offsets {
                let p = hit_pos + off;
                if ed.vox(p) == Some(Voxel::Air)
                    && ed.vox(p - IVec3::Y).is_some_and(Voxel::is_fertile_soil)
                {
                    let o = (next_u32(rng) & 3) as u8;
                    ed.set(p, hit_vox, BlockShape::FlowerBed, o);
                    if ed.edited.len() >= cap {
                        break;
                    }
                }
            }
        }
        return;
    }

    if hit_vox.is_wall_flower_bed_const() {
        let (_, cur_o) = ed.world.get_shape(hit_pos);
        let count_idx = (cur_o >> 3) & 3;
        if count_idx < 3 {
            let grown = 0x80 | (cur_o & 0x07) | ((count_idx + 1) << 3) | (cur_o & 0x60);
            ed.set(hit_pos, hit_vox, BlockShape::FlowerBed, grown);
        }
        return;
    }

    // Floating surface pads
    if is_floating_surface_pad(hit_vox) {
        let cap = next_range_i32(rng, 2, 4) as usize;
        for &off in offsets {
            let p = hit_pos + off;
            if ed.vox(p) == Some(Voxel::Air) && ed.is_water(p - IVec3::Y) {
                let (shape, orient) = if hit_vox == Voxel::AquaPondweedMat {
                    (BlockShape::ConnectedSheet, 0x20)
                } else if matches!(hit_vox, Voxel::AquaDwarfLilyPad | Voxel::AquaConferva) {
                    (BlockShape::FlatPad, (next_u32(rng) & 3) as u8)
                } else {
                    (BlockShape::FlatPad, 0)
                };
                ed.set(p, hit_vox, shape, orient);
                if ed.edited.len() >= cap {
                    break;
                }
            }
        }
        return;
    }

    // Underwater flora, corals & coral fans
    if is_submerged_spread_flora(hit_vox) {
        if matches!(hit_vox, Voxel::AquaSeaWhipBody | Voxel::AquaSeaWhipTip) {
            let cap = next_range_i32(rng, 1, 2) as usize * 2;
            for &off in offsets {
                let p = hit_pos + off;
                if ed.is_water(p) && ed.is_water(p + IVec3::Y) && ed.is_solid(p - IVec3::Y) {
                    ed.set_pair(p, Voxel::AquaSeaWhipBody, Voxel::AquaSeaWhipTip);
                    if ed.edited.len() >= cap {
                        break;
                    }
                }
            }
            return;
        }
        let single_vox = algae_pair(hit_vox)
            .map(|(tip, _)| tip)
            .or_else(|| {
                matches!(hit_vox, Voxel::SeagrassBody | Voxel::SeagrassTip)
                    .then_some(Voxel::Seagrass)
            })
            .unwrap_or(hit_vox);
        if single_vox.is_coral_fan() {
            spread_coral_fan(ed, hit_pos, single_vox, offsets, rng);
            return;
        }
        let cap = next_range_i32(rng, 2, 4) as usize;
        for &off in offsets {
            let p = hit_pos + off;
            if ed.is_water(p) && ed.is_solid(p - IVec3::Y) {
                ed.set(p, single_vox, BlockShape::CrossBillboard, 0);
                if ed.edited.len() >= cap {
                    break;
                }
            }
        }
        return;
    }

    // Double-tall terrestrial flora
    if let Some((bot_v, top_v)) = hit_vox
        .double_tall_top_partner()
        .map(|top| (hit_vox, top))
        .or_else(|| {
            hit_vox
                .double_tall_bottom_partner()
                .map(|bot| (bot, hit_vox))
        })
    {
        let cap = next_range_i32(rng, 1, 2) as usize * 2;
        for &off in offsets {
            let p = hit_pos + off;
            if ed.vox(p) == Some(Voxel::Air)
                && ed.vox(p + IVec3::Y) == Some(Voxel::Air)
                && ed
                    .vox(p - IVec3::Y)
                    .is_some_and(|g| bot_v.can_be_placed_on_ground(g))
            {
                ed.set_pair(p, bot_v, top_v);
                if bot_v == Voxel::VegeElephantEarBottom {
                    let orient = (next_u32(rng) & 3) as u8;
                    ed.set(p, bot_v, BlockShape::ElephantEar, orient);
                    ed.set(p + IVec3::Y, top_v, BlockShape::ElephantEar, orient);
                }
                if ed.edited.len() >= cap {
                    break;
                }
            }
        }
        return;
    }

    // Leaf litter, rootlets, or single-block terrestrial flora
    let (shape, cap, fixed_orient) = if hit_vox == Voxel::VegeLeafLitter {
        (
            BlockShape::FlatPad,
            next_range_i32(rng, 2, 4) as usize,
            None,
        )
    } else if hit_vox == Voxel::VegeRootlet {
        (
            BlockShape::CrossBillboard,
            next_range_i32(rng, 2, 4) as usize,
            Some(ed.world.get_shape(hit_pos).1),
        )
    } else {
        (
            hit_vox.default_shape(),
            next_range_i32(rng, 2, 5) as usize,
            Some(0),
        )
    };

    for &off in offsets {
        let p = hit_pos + off;
        if ed.vox(p) != Some(Voxel::Air) {
            continue;
        }
        let supported = if hit_vox == Voxel::VegeLeafLitter {
            ed.is_solid(p - IVec3::Y)
        } else if hit_vox == Voxel::VegeRootlet {
            if fixed_orient == Some(1) {
                ed.is_solid(p + IVec3::Y)
            } else {
                ed.vox(p - IVec3::Y)
                    .is_some_and(|g| g.is_fertile_soil() || g.is_sandy_soil())
            }
        } else {
            ed.vox(p - IVec3::Y)
                .is_some_and(|g| hit_vox.can_be_placed_on_ground(g))
        };
        if supported {
            let orient = fixed_orient.unwrap_or_else(|| (next_u32(rng) & 3) as u8);
            ed.set(p, hit_vox, shape, orient);
            if ed.edited.len() >= cap {
                break;
            }
        }
    }
}

fn bonemeal_underwater_wall(
    ed: &mut BoneMealEditor<'_>,
    generator: Option<&TerrainGenerator>,
    wall_pos: IVec3,
    face_normal: IVec3,
    wall_vox: Voxel,
    rng: &mut u64,
) {
    let center = wall_pos + face_normal;
    if !ed.is_water(center) {
        return;
    }
    let biome = generator.map_or(BiomeType::CoralReefs, |g| {
        g.active_sample_biome(center.x, center.z)
    });
    let allow = matches!(
        biome,
        BiomeType::CoralReefs | BiomeType::WarmOcean | BiomeType::ColdOcean | BiomeType::SandyBeach
    ) || wall_vox == Voxel::Coralstone;
    if !allow {
        return;
    }

    let (_, fan) = CORAL_PAIRS[(next_u32(rng) as usize) % CORAL_PAIRS.len()];
    let cap = next_range_i32(rng, 2, 4) as usize;
    let (buf, len) = shuffled_offsets(rng, true, true);
    for &off in &buf[..len] {
        if ed.edited.len() >= cap {
            break;
        }
        let p = center + off;
        if ed.is_water(p)
            && let Some(orient) = find_wall_coral_fan_orient(ed, p, Some(face_normal), rng)
        {
            ed.set(p, fan, BlockShape::CoralFan, orient);
        }
    }
}

fn bonemeal_terrain(
    ed: &mut BoneMealEditor<'_>,
    generator: Option<&TerrainGenerator>,
    center_ground: IVec3,
    rng: &mut u64,
) {
    let Some(above_center) = ed.vox(center_ground + IVec3::Y) else {
        return;
    };
    let underwater = above_center.is_water();
    if !underwater && above_center != Voxel::Air {
        return;
    }

    let biome = generator.map_or(BiomeType::Grasslands, |g| {
        g.active_sample_biome(center_ground.x, center_ground.z)
    });
    let max_spawns = if underwater {
        next_range_i32(rng, 4, 7) as usize
    } else {
        next_range_i32(rng, 4, 8) as usize
    };
    let mut spawned = 0usize;
    let (reef_coral, reef_fan) = CORAL_PAIRS[(next_u32(rng) as usize) % CORAL_PAIRS.len()];
    let is_freshwater = matches!(
        biome,
        BiomeType::WillowMarsh
            | BiomeType::MangroveSwamp
            | BiomeType::Mudflats
            | BiomeType::Rainforest
            | BiomeType::VerdantWoods
            | BiomeType::Grasslands
            | BiomeType::FlowerMeadow
            | BiomeType::SakuraGrove
            | BiomeType::AutumnForest
            | BiomeType::BambooGrove
            | BiomeType::Desert
    );

    let (buf, len) = shuffled_offsets(rng, true, true);
    for &off in &buf[..len] {
        if spawned >= max_spawns {
            break;
        }
        let gpos = center_ground + off;
        let Some(g_vox) = ed.vox(gpos) else {
            continue;
        };
        if !g_vox.is_solid_opaque() {
            continue;
        }
        let ppos = gpos + IVec3::Y;

        if underwater {
            if !ed.is_water(ppos) {
                continue;
            }
            let two_deep = ed.is_water(ppos + IVec3::Y);
            let roll = next_u32(rng) % 100;

            if is_freshwater
                && !two_deep
                && ed.vox(ppos + IVec3::Y) == Some(Voxel::Air)
                && roll < 22
            {
                const PADS: [Voxel; 6] = [
                    Voxel::LilyPad,
                    Voxel::Duckweed,
                    Voxel::WaterLiliesPink,
                    Voxel::AquaDwarfLilyPad,
                    Voxel::AquaConferva,
                    Voxel::AquaPondweedMat,
                ];
                let pad = PADS[(next_u32(rng) as usize) % PADS.len()];
                let (shape, orient) = if pad == Voxel::AquaPondweedMat {
                    (BlockShape::ConnectedSheet, 0x20)
                } else if matches!(pad, Voxel::AquaDwarfLilyPad | Voxel::AquaConferva) {
                    (BlockShape::FlatPad, (next_u32(rng) & 3) as u8)
                } else {
                    (BlockShape::FlatPad, 0)
                };
                ed.set(ppos + IVec3::Y, pad, shape, orient);
            } else if (matches!(biome, BiomeType::CoralReefs | BiomeType::WarmOcean)
                || g_vox == Voxel::Coralstone)
                && roll < 42
            {
                if two_deep && (24..34).contains(&roll) {
                    ed.set_pair(ppos, Voxel::AquaSeaWhipBody, Voxel::AquaSeaWhipTip);
                } else {
                    let (v, shape) = if roll < 24 {
                        (reef_fan, BlockShape::CoralFan)
                    } else {
                        (reef_coral, BlockShape::CrossBillboard)
                    };
                    ed.set(ppos, v, shape, 0);
                }
            } else if !is_freshwater && two_deep && roll >= 78 {
                let (plant, tip) =
                    if matches!(biome, BiomeType::ColdOcean) || roll.is_multiple_of(2) {
                        (Voxel::AlgaeBullwhipPlant, Voxel::AlgaeBullwhip)
                    } else {
                        (Voxel::AlgaeKelpPlant, Voxel::AlgaeKelp)
                    };
                ed.set_pair(ppos, plant, tip);
            } else if !is_freshwater && roll < 25 {
                const ALGAE: [Voxel; 3] = [
                    Voxel::AlgaeDelesseria,
                    Voxel::AlgaeSargassum,
                    Voxel::Seaweed,
                ];
                ed.set(
                    ppos,
                    ALGAE[(next_u32(rng) as usize) % 3],
                    BlockShape::CrossBillboard,
                    0,
                );
            } else if two_deep && roll < 52 {
                ed.set_pair(ppos, Voxel::SeagrassBody, Voxel::SeagrassTip);
            } else {
                ed.set(ppos, Voxel::Seagrass, BlockShape::CrossBillboard, 0);
            }
            spawned += 1;
        } else if ed.vox(ppos) == Some(Voxel::Air) {
            let two_high = ed.vox(ppos + IVec3::Y) == Some(Voxel::Air);
            let Some((bot_v, top_opt)) = pick_dry_flora(biome, g_vox, two_high, rng) else {
                continue;
            };
            if !bot_v.can_be_placed_on_ground(g_vox) {
                continue;
            }
            let shape = bot_v.default_shape();
            let orient = if bot_v == Voxel::VegeElephantEarBottom {
                (next_u32(rng) & 3) as u8
            } else if bot_v == Voxel::VegeClover {
                let mut o = (next_u32(rng) & 3) as u8;
                if next_u32(rng).is_multiple_of(3) {
                    o |= 0x10;
                }
                if next_u32(rng).is_multiple_of(4) {
                    o |= 1 << 2;
                }
                o
            } else {
                0
            };
            ed.set(ppos, bot_v, shape, orient);
            if let Some(top_v) = top_opt {
                let top_orient = if bot_v == Voxel::VegeElephantEarBottom {
                    orient
                } else {
                    0
                };
                ed.set(ppos + IVec3::Y, top_v, top_v.default_shape(), top_orient);
            }
            spawned += 1;
        }
    }
}

fn pick_dry_flora(
    biome: BiomeType,
    ground: Voxel,
    two_high: bool,
    rng: &mut u64,
) -> Option<(Voxel, Option<Voxel>)> {
    let r = next_u32(rng) % 100;

    if ground == Voxel::Mycelium {
        return Some((
            pick_weighted(
                r,
                &[
                    (52, Voxel::VegeMyceliumSprouts),
                    (13, Voxel::MushroomField),
                    (12, Voxel::MushroomIndigo),
                    (12, Voxel::MushroomPorcini),
                    (11, Voxel::MushroomAmanita),
                ],
            ),
            None,
        ));
    }

    if ground == Voxel::TundraGrass
        || matches!(
            biome,
            BiomeType::Tundra | BiomeType::Taiga | BiomeType::AlpinePeaks | BiomeType::Glacier
        )
    {
        return ground.is_fertile_soil().then(|| {
            (
                pick_weighted(
                    r,
                    &[
                        (34, Voxel::VegeTundraWildgrass),
                        (23, Voxel::VegeArcticMossgrass),
                        (14, Voxel::VegeTundraBush),
                        (10, Voxel::VegeCottongrass),
                        (10, Voxel::VegeBracken),
                        (5, Voxel::MushroomAmanita),
                        (4, Voxel::MushroomPorcini),
                    ],
                ),
                None,
            )
        });
    }

    if matches!(ground, Voxel::Moss | Voxel::ArcticMoss) {
        if two_high && r >= 82 {
            return if ground == Voxel::ArcticMoss {
                Some((
                    Voxel::VegeArcticMossSetaeBody,
                    Some(Voxel::VegeArcticMossSetaeTip),
                ))
            } else {
                Some((Voxel::VegeMossSetaeBody, Some(Voxel::VegeMossSetaeTip)))
            };
        }
        return Some((
            pick_weighted(
                r,
                &[
                    (
                        46,
                        if ground == Voxel::ArcticMoss {
                            Voxel::VegeArcticMossgrass
                        } else {
                            Voxel::VegeMossgrass
                        },
                    ),
                    (24, Voxel::VegeFern),
                    (8, Voxel::MushroomPorcini),
                    (7, Voxel::MushroomAmanita),
                    (7, Voxel::MushroomIndigo),
                    (8, Voxel::MushroomField),
                ],
            ),
            None,
        ));
    }

    if ground.is_sandy_soil() {
        if matches!(
            biome,
            BiomeType::SandyBeach | BiomeType::GravelBeach | BiomeType::CoralReefs
        ) {
            return Some(if two_high && r >= 72 {
                (Voxel::VegeSeaOatsBody, Some(Voxel::VegeSeaOatsTip))
            } else {
                (
                    pick_weighted(
                        r,
                        &[
                            (35, Voxel::VegeBeachGrass),
                            (35, Voxel::VegeDrygrass),
                            (30, Voxel::VegeSandyShrub),
                        ],
                    ),
                    None,
                )
            });
        }
        return Some((
            pick_weighted(
                r,
                &[
                    (31, Voxel::VegeDrygrass),
                    (19, Voxel::VegeDeadBush),
                    (14, Voxel::VegeSandyShrub),
                    (7, Voxel::VegeCactusBarrel),
                    (7, Voxel::VegeCactusPrickly),
                    (8, Voxel::FlowerCactusFlower),
                    (7, Voxel::VegeAloe),
                    (7, Voxel::VegeDesertBloom),
                ],
            ),
            None,
        ));
    }

    if !ground.is_fertile_soil() {
        return None;
    }

    let (tall_pair, tall_at, table): (Option<(Voxel, Voxel)>, u32, &[(u32, Voxel)]) = match biome {
        BiomeType::FlowerMeadow => {
            if two_high && r >= 74 {
                let pair = match (next_u32(rng)) % 6 {
                    0 => (Voxel::FlowerLilacBody, Voxel::FlowerLilacTip),
                    1 => (Voxel::FlowerPeonyBody, Voxel::FlowerPeonyTip),
                    2 => (Voxel::FlowerRoseBushBody, Voxel::FlowerRoseBushTip),
                    3 => (Voxel::FlowerFireweedBody, Voxel::FlowerFireweedTip),
                    4 => (Voxel::FlowerHydrangeaBody, Voxel::FlowerHydrangeaTip),
                    _ => (Voxel::FlowerMartagonLilyBody, Voxel::FlowerMartagonLilyTip),
                };
                return Some((pair.0, Some(pair.1)));
            }
            return Some((
                pick_weighted(
                    r,
                    &[
                        (12, Voxel::VegeWildgrass),
                        (8, Voxel::VegeClover),
                        (10, Voxel::FlowerDandelion),
                        (10, Voxel::FlowerPoppy),
                        (9, Voxel::FlowerCornflower),
                        (8, Voxel::FlowerOxeyeDaisy),
                        (8, Voxel::FlowerLupine),
                        (8, Voxel::FlowerHeather),
                        (7, Voxel::FlowerAllium),
                        (6, Voxel::FlowerAzureBluet),
                        (7, Voxel::FlowerBluebell),
                        (7, Voxel::FlowerLilyOfTheValley),
                    ],
                ),
                None,
            ));
        }
        BiomeType::Rainforest => (
            Some(if r >= 94 {
                (Voxel::FlowerHeliconiaBody, Voxel::FlowerHeliconiaTip)
            } else if r >= 89 {
                (Voxel::FlowerBegoniaBody, Voxel::FlowerBegoniaTip)
            } else if r >= 84 {
                (Voxel::VegeElephantEarBottom, Voxel::VegeElephantEarTop)
            } else {
                (Voxel::VegeJungleFernBody, Voxel::VegeJungleFernTip)
            }),
            80,
            &[
                (24, Voxel::VegeFern),
                (16, Voxel::VegeJungleBrake),
                (18, Voxel::VegeWildgrass),
                (12, Voxel::VegeMossgrass),
                (12, Voxel::VegeBush),
                (8, Voxel::FlowerBlueOrchid),
                (4, Voxel::MushroomAmanita),
                (6, Voxel::MushroomField),
            ],
        ),
        BiomeType::MistyWoods => (
            None,
            100,
            &[
                (26, Voxel::VegeFern),
                (20, Voxel::VegeBracken),
                (16, Voxel::VegeMossgrass),
                (8, Voxel::VegeClover),
                (8, Voxel::FlowerBluebell),
                (7, Voxel::FlowerLilyOfTheValley),
                (9, Voxel::MushroomPorcini),
                (6, Voxel::MushroomIndigo),
            ],
        ),
        BiomeType::WillowMarsh | BiomeType::MangroveSwamp | BiomeType::Mudflats => (
            Some(if r >= 88 {
                (Voxel::VegeSedgeGrassBody, Voxel::VegeSedgeGrassTip)
            } else {
                (Voxel::VegeCattailBody, Voxel::VegeCattailTip)
            }),
            76,
            &[
                (30, Voxel::VegeMossgrass),
                (20, Voxel::VegeFern),
                (14, Voxel::VegeCottongrass),
                (12, Voxel::VegeCattailBush),
                (8, Voxel::FlowerBlueOrchid),
                (7, Voxel::FlowerBluebell),
                (9, Voxel::MushroomPorcini),
            ],
        ),
        BiomeType::Savanna | BiomeType::VolcanicWastes => (
            None,
            100,
            &[
                (48, Voxel::VegeDrygrass),
                (22, Voxel::VegeWildgrass),
                (14, Voxel::VegeSandyShrub),
                (8, Voxel::VegeAloe),
                (8, Voxel::FlowerPoppy),
            ],
        ),
        BiomeType::BambooGrove => (
            Some(if r >= 92 {
                (Voxel::FlowerGardeniaBody, Voxel::FlowerGardeniaTip)
            } else {
                (Voxel::FlowerSnapdragonBody, Voxel::FlowerSnapdragonTip)
            }),
            86,
            &[
                (42, Voxel::VegeFern),
                (28, Voxel::VegeWildgrass),
                (16, Voxel::VegeBush),
                (8, Voxel::FlowerBluebell),
                (6, Voxel::MushroomPorcini),
            ],
        ),
        BiomeType::VerdantWoods | BiomeType::AutumnForest | BiomeType::SakuraGrove => (
            Some(if r >= 93 {
                (Voxel::FlowerGoldenrodBody, Voxel::FlowerGoldenrodTip)
            } else {
                (Voxel::VegeSilvergrassBody, Voxel::VegeSilvergrassTip)
            }),
            86,
            &[
                (28, Voxel::VegeWildgrass),
                (18, Voxel::VegeFern),
                (10, Voxel::VegeClover),
                (10, Voxel::VegeBush),
                (10, Voxel::VegeBracken),
                (6, Voxel::FlowerDandelion),
                (5, Voxel::FlowerCornflower),
                (5, Voxel::FlowerHeather),
                (4, Voxel::MushroomPorcini),
                (4, Voxel::MushroomAmanita),
            ],
        ),
        _ => (
            Some(if r >= 94 {
                (Voxel::FlowerRoseBushBody, Voxel::FlowerRoseBushTip)
            } else {
                (Voxel::VegeSilvergrassBody, Voxel::VegeSilvergrassTip)
            }),
            84,
            &[
                (30, Voxel::VegeWildgrass),
                (18, Voxel::VegeFern),
                (10, Voxel::VegeClover),
                (10, Voxel::VegeBush),
                (8, Voxel::VegeBracken),
                (5, Voxel::FlowerDandelion),
                (5, Voxel::FlowerPoppy),
                (5, Voxel::FlowerOxeyeDaisy),
                (4, Voxel::FlowerAzureBluet),
                (3, Voxel::MushroomField),
                (2, Voxel::MushroomPorcini),
            ],
        ),
    };

    if two_high
        && r >= tall_at
        && let Some((b, t)) = tall_pair
    {
        return Some((b, Some(t)));
    }
    Some((pick_weighted(r, table), None))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bonemeal_mushrooms_and_vertical_flora() {
        let mut world = VoxelWorld::default();
        let mut mods = WorldModificationStore::default();
        world.insert_chunk(IVec3::ZERO, crate::world::Chunk::filled(Voxel::Air));
        for x in 0..16 {
            for z in 0..16 {
                world.set_voxel(IVec3::new(x, 2, z), Voxel::Grass);
            }
        }

        // Floor mushroom -> giant mushroom
        let mpos = IVec3::new(8, 3, 8);
        world.set_voxel(mpos, Voxel::MushroomAmanita);
        let edited = apply_bone_meal(&mut world, &mut mods, None, mpos, IVec3::Y, 12345);
        assert!(
            edited.len() > 10,
            "expected giant mushroom, edited={}",
            edited.len()
        );
        assert_eq!(world.get_voxel(mpos), Some(Voxel::MushroomStem));

        // Bamboo & Sugar Cane upward growth
        let bpos = IVec3::new(2, 3, 2);
        world.set_voxel(bpos, Voxel::WildBambooStalk);
        assert!(!apply_bone_meal(&mut world, &mut mods, None, bpos, IVec3::Y, 99).is_empty());
        assert_eq!(
            world.get_voxel(bpos + IVec3::Y),
            Some(Voxel::WildBambooStalk)
        );

        let spos = IVec3::new(4, 3, 4);
        world.set_voxel(spos, Voxel::WildSugarCaneTip);
        assert!(!apply_bone_meal(&mut world, &mut mods, None, spos, IVec3::Y, 77).is_empty());
        assert_eq!(world.get_voxel(spos), Some(Voxel::WildSugarCaneBody));
        assert_eq!(
            world.get_voxel(spos + IVec3::Y),
            Some(Voxel::WildSugarCaneTip)
        );

        // Downward hanging moss growth
        world.set_voxel(IVec3::new(12, 12, 12), Voxel::OakLeaves);
        let hpos = IVec3::new(12, 11, 12);
        world.set_voxel(hpos, Voxel::VegeMossHangingTip);
        assert!(!apply_bone_meal(&mut world, &mut mods, None, hpos, IVec3::Z, 55).is_empty());
        assert_eq!(world.get_voxel(hpos), Some(Voxel::VegeMossHangingBody));
        assert_eq!(
            world.get_voxel(hpos - IVec3::Y),
            Some(Voxel::VegeMossHangingTip)
        );

        // Bare Grass terrain spawns nearby flora
        assert!(
            !apply_bone_meal(
                &mut world,
                &mut mods,
                None,
                IVec3::new(3, 2, 12),
                IVec3::Y,
                333
            )
            .is_empty(),
            "bare grass bonemeal must spawn flora"
        );
    }

    #[test]
    fn bonemeal_aquatic_algae_and_seabed() {
        let mut world = VoxelWorld::default();
        let mut mods = WorldModificationStore::default();
        world.insert_chunk(IVec3::ZERO, crate::world::Chunk::filled(Voxel::Air));

        for x in 0..16 {
            for z in 0..16 {
                world.set_voxel(IVec3::new(x, 2, z), Voxel::SandCommon);
                for y in 3..=7 {
                    world.set_voxel(IVec3::new(x, y, z), Voxel::LiquidWater);
                }
            }
        }

        // Underwater kelp grows upward
        let kpos = IVec3::new(5, 3, 5);
        world.set_voxel(kpos, Voxel::AlgaeKelp);
        assert!(!apply_bone_meal(&mut world, &mut mods, None, kpos, IVec3::Y, 42).is_empty());
        assert_eq!(world.get_voxel(kpos), Some(Voxel::AlgaeKelpPlant));
        assert_eq!(world.get_voxel(kpos + IVec3::Y), Some(Voxel::AlgaeKelp));

        // Floating lily pad spreads over water
        let lpos = IVec3::new(5, 8, 5);
        world.set_voxel(lpos, Voxel::LilyPad);
        assert!(
            !apply_bone_meal(&mut world, &mut mods, None, lpos, IVec3::Y, 84).is_empty(),
            "lily pad should spread over water"
        );

        // Bare underwater seabed generates aquatic plants
        assert!(
            !apply_bone_meal(
                &mut world,
                &mut mods,
                None,
                IVec3::new(11, 2, 11),
                IVec3::Y,
                121
            )
            .is_empty(),
            "underwater sand should sprout seagrass/algae"
        );

        // Wall-mounted coral fan spreads consistently along the same reef face (orient=1)
        for wx in 7..=9 {
            for y in 3..=6 {
                world.set_voxel(IVec3::new(wx, y, 3), Voxel::Coralstone);
            }
        }
        let fan_pos = IVec3::new(8, 5, 4);
        world.set_voxel(fan_pos, Voxel::CoralBrainFan);
        world.set_shape(fan_pos, BlockShape::CoralFan, 1);
        let fan_edit = apply_bone_meal(&mut world, &mut mods, None, fan_pos, IVec3::Z, 777);
        assert!(!fan_edit.is_empty(), "wall coral fan should spread");
        assert!(
            fan_edit.iter().all(|&p| {
                let (s, o) = world.get_shape(p);
                s == BlockShape::CoralFan && o == 1
            }),
            "spread wall coral fans along z=3 wall should face +Z (orient=1)"
        );
    }
}
