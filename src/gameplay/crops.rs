use bevy::prelude::*;

use crate::{
    menu::MenuState,
    player::Player,
    simulation::lighting::{VoxelLightRegistry, sync_voxel_light},
    world::{
        BlockShape, ChunkStreamingQueues, Voxel, VoxelWorld, WorldModificationStore,
        affected_chunks,
    },
};

pub use crate::gameplay::drops::evaluate_crop_break_drops;

/// Returns true if the given voxel is a tilled soil substrate suitable for planting.
#[inline(always)]
pub fn is_tilled_soil(voxel: Voxel) -> bool {
    matches!(
        voxel,
        Voxel::LoamTilled | Voxel::PeatTilled | Voxel::SiltTilled
    )
}

/// Converts a seed or agricultural planting item into its Stage 0 (or seedling) crop voxel.
pub fn seed_to_crop(seed: Voxel) -> Option<Voxel> {
    match seed {
        Voxel::DropSeedWheat | Voxel::DropWheat => Some(Voxel::CropWheatStage0),
        Voxel::CraftRice => Some(Voxel::CropRiceStage0),
        Voxel::FoodCarrot => Some(Voxel::CropCarrotsStage0),
        Voxel::FoodPotato => Some(Voxel::CropPotatoesStage0),
        Voxel::DropSeedBeetroot | Voxel::FoodBeetroot => Some(Voxel::CropBeetrootsStage0),
        Voxel::FoodOnion => Some(Voxel::CropOnionsStage0),
        Voxel::DropSeedCabbage | Voxel::FoodCabbage => Some(Voxel::CropCabbagesStage0),
        Voxel::DropSeedTomato | Voxel::FoodTomato => Some(Voxel::CropBuddingTomatoesStage0),
        Voxel::DropSeedMelon => Some(Voxel::CropMelonStemStage0),
        Voxel::DropSeedPumpkin => Some(Voxel::CropPumpkinStemStage0),
        _ => None,
    }
}

/// Attempts to advance a growing crop at `pos` to its next developmental stage.
/// Returns true if the crop advanced, or false if it is already mature/blocked.
pub fn advance_crop(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    pos: IVec3,
) -> bool {
    let Some(current_voxel) = world.get_voxel(pos) else {
        return false;
    };

    // If target is the upper block of a double-tall plant, redirect to the bottom base
    if current_voxel.is_double_tall_top() {
        let bottom_pos = pos - IVec3::Y;
        return advance_crop(world, modifications, bottom_pos);
    }

    match current_voxel {
        // Single-block cultivars (stages 0 -> 1 -> 2 -> 3)
        Voxel::CropCarrotsStage0 => set_block(world, modifications, pos, Voxel::CropCarrotsStage1),
        Voxel::CropCarrotsStage1 => set_block(world, modifications, pos, Voxel::CropCarrotsStage2),
        Voxel::CropCarrotsStage2 => set_block(world, modifications, pos, Voxel::CropCarrotsStage3),

        Voxel::CropPotatoesStage0 => {
            set_block(world, modifications, pos, Voxel::CropPotatoesStage1)
        }
        Voxel::CropPotatoesStage1 => {
            set_block(world, modifications, pos, Voxel::CropPotatoesStage2)
        }
        Voxel::CropPotatoesStage2 => {
            set_block(world, modifications, pos, Voxel::CropPotatoesStage3)
        }

        Voxel::CropBeetrootsStage0 => {
            set_block(world, modifications, pos, Voxel::CropBeetrootsStage1)
        }
        Voxel::CropBeetrootsStage1 => {
            set_block(world, modifications, pos, Voxel::CropBeetrootsStage2)
        }
        Voxel::CropBeetrootsStage2 => {
            set_block(world, modifications, pos, Voxel::CropBeetrootsStage3)
        }

        Voxel::CropOnionsStage0 => set_block(world, modifications, pos, Voxel::CropOnionsStage1),
        Voxel::CropOnionsStage1 => set_block(world, modifications, pos, Voxel::CropOnionsStage2),
        Voxel::CropOnionsStage2 => set_block(world, modifications, pos, Voxel::CropOnionsStage3),

        Voxel::CropCabbagesStage0 => {
            set_block(world, modifications, pos, Voxel::CropCabbagesStage1)
        }
        Voxel::CropCabbagesStage1 => {
            set_block(world, modifications, pos, Voxel::CropCabbagesStage2)
        }
        Voxel::CropCabbagesStage2 => {
            set_block(world, modifications, pos, Voxel::CropCabbagesStage3)
        }

        Voxel::CropWheatStage0 => set_block(world, modifications, pos, Voxel::CropWheatStage1),
        Voxel::CropWheatStage1 => set_block(world, modifications, pos, Voxel::CropWheatStage2),
        Voxel::CropWheatStage2 => set_block(world, modifications, pos, Voxel::CropWheatStage3),

        // Tomatoes: trellis budding 0..3 -> climbing vine top 0..3
        Voxel::CropBuddingTomatoesStage0 => {
            set_block(world, modifications, pos, Voxel::CropBuddingTomatoesStage1)
        }
        Voxel::CropBuddingTomatoesStage1 => {
            set_block(world, modifications, pos, Voxel::CropBuddingTomatoesStage2)
        }
        Voxel::CropBuddingTomatoesStage2 => {
            set_block(world, modifications, pos, Voxel::CropBuddingTomatoesStage3)
        }
        Voxel::CropBuddingTomatoesStage3 => {
            let top_pos = pos + IVec3::Y;
            let top_vox = world.get_voxel(top_pos);
            match top_vox {
                None | Some(Voxel::Air) => set_double_tall(
                    world,
                    modifications,
                    pos,
                    Voxel::CropBuddingTomatoesStage3,
                    top_pos,
                    Voxel::CropTomatoesStage0,
                ),
                Some(Voxel::CropTomatoesStage0) => {
                    set_block(world, modifications, top_pos, Voxel::CropTomatoesStage1)
                }
                Some(Voxel::CropTomatoesStage1) => {
                    set_block(world, modifications, top_pos, Voxel::CropTomatoesStage2)
                }
                Some(Voxel::CropTomatoesStage2) => {
                    set_block(world, modifications, top_pos, Voxel::CropTomatoesStage3)
                }
                _ => false,
            }
        }

        // Rice: lower shoot 0..3 -> supporting foliage + panicles top 0..3
        Voxel::CropRiceStage0 => set_block(world, modifications, pos, Voxel::CropRiceStage1),
        Voxel::CropRiceStage1 => set_block(world, modifications, pos, Voxel::CropRiceStage2),
        Voxel::CropRiceStage2 => set_block(world, modifications, pos, Voxel::CropRiceStage3),
        Voxel::CropRiceStage3 => {
            let top_pos = pos + IVec3::Y;
            if is_empty_for_plant(world, top_pos) {
                set_double_tall(
                    world,
                    modifications,
                    pos,
                    Voxel::CropRiceSupporting,
                    top_pos,
                    Voxel::CropRicePaniclesStage0,
                )
            } else {
                false
            }
        }
        Voxel::CropRiceSupporting => {
            let top_pos = pos + IVec3::Y;
            match world.get_voxel(top_pos) {
                Some(Voxel::CropRicePaniclesStage0) => {
                    set_block(world, modifications, top_pos, Voxel::CropRicePaniclesStage1)
                }
                Some(Voxel::CropRicePaniclesStage1) => {
                    set_block(world, modifications, top_pos, Voxel::CropRicePaniclesStage2)
                }
                Some(Voxel::CropRicePaniclesStage2) => {
                    set_block(world, modifications, top_pos, Voxel::CropRicePaniclesStage3)
                }
                _ => false,
            }
        }

        // Melon & Pumpkin Stems (stages 0 -> 1 -> 2 -> spawn fruit)
        Voxel::CropMelonStemStage0 => {
            set_block(world, modifications, pos, Voxel::CropMelonStemStage1)
        }
        Voxel::CropMelonStemStage1 => {
            set_block(world, modifications, pos, Voxel::CropMelonStemStage2)
        }
        Voxel::CropMelonStemStage2 => try_spawn_cucurbit_fruit(
            world,
            modifications,
            pos,
            Voxel::CropMelonStemAttached,
            Voxel::MelonBlock,
        ),

        Voxel::CropPumpkinStemStage0 => {
            set_block(world, modifications, pos, Voxel::CropPumpkinStemStage1)
        }
        Voxel::CropPumpkinStemStage1 => {
            set_block(world, modifications, pos, Voxel::CropPumpkinStemStage2)
        }
        Voxel::CropPumpkinStemStage2 => try_spawn_cucurbit_fruit(
            world,
            modifications,
            pos,
            Voxel::CropPumpkinStemAttached,
            Voxel::PumpkinBlock,
        ),

        // Arboreal Cocoa Pods (preserve trunk attachment orientation!)
        Voxel::CropCocoaStage0 => {
            let orient = world.get_shape(pos).1;
            set_shaped_block(
                world,
                modifications,
                pos,
                Voxel::CropCocoaStage1,
                BlockShape::CocoaPod,
                orient,
            )
        }
        Voxel::CropCocoaStage1 => {
            let orient = world.get_shape(pos).1;
            set_shaped_block(
                world,
                modifications,
                pos,
                Voxel::CropCocoaStage2,
                BlockShape::CocoaPod,
                orient,
            )
        }

        // Arboreal Hanging Coconuts & Hanging Tree Fruits
        Voxel::CropCoconutStage1 => set_shaped_block(
            world,
            modifications,
            pos,
            Voxel::CropCoconutStage2,
            BlockShape::HangingFruit,
            0,
        ),
        Voxel::CropCoconutStage2 => set_shaped_block(
            world,
            modifications,
            pos,
            Voxel::CropCoconutStage3,
            BlockShape::HangingFruit,
            0,
        ),
        Voxel::CropHangingAppleStage1 => set_shaped_block(
            world,
            modifications,
            pos,
            Voxel::CropHangingAppleStage2,
            BlockShape::HangingFruit,
            0,
        ),
        Voxel::CropHangingAppleStage2 => set_shaped_block(
            world,
            modifications,
            pos,
            Voxel::CropHangingAppleStage3,
            BlockShape::HangingFruit,
            0,
        ),
        Voxel::CropHangingLemonStage1 => set_shaped_block(
            world,
            modifications,
            pos,
            Voxel::CropHangingLemonStage2,
            BlockShape::HangingFruit,
            0,
        ),
        Voxel::CropHangingLemonStage2 => set_shaped_block(
            world,
            modifications,
            pos,
            Voxel::CropHangingLemonStage3,
            BlockShape::HangingFruit,
            0,
        ),
        Voxel::CropHangingOrangeStage1 => set_shaped_block(
            world,
            modifications,
            pos,
            Voxel::CropHangingOrangeStage2,
            BlockShape::HangingFruit,
            0,
        ),
        Voxel::CropHangingOrangeStage2 => set_shaped_block(
            world,
            modifications,
            pos,
            Voxel::CropHangingOrangeStage3,
            BlockShape::HangingFruit,
            0,
        ),
        Voxel::CropHangingPearStage1 => set_shaped_block(
            world,
            modifications,
            pos,
            Voxel::CropHangingPearStage2,
            BlockShape::HangingFruit,
            0,
        ),
        Voxel::CropHangingPearStage2 => set_shaped_block(
            world,
            modifications,
            pos,
            Voxel::CropHangingPearStage3,
            BlockShape::HangingFruit,
            0,
        ),

        _ => false,
    }
}

/// Checks adjacent neighbors of a removed block. If an adjacent neighbor was an attached cucurbit stem,
/// it detaches and reverts to mature Stage 2, returning any reverted stem coordinates so callers can remesh them.
pub fn handle_cucurbit_fruit_harvest(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    pos: IVec3,
) -> Vec<IVec3> {
    const OFFSETS: [IVec3; 4] = [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z];
    let mut reverted = Vec::new();
    for offset in OFFSETS {
        let n_pos = pos + offset;
        if let Some(n_vox) = world.get_voxel(n_pos) {
            if n_vox == Voxel::CropMelonStemAttached {
                set_block(world, modifications, n_pos, Voxel::CropMelonStemStage2);
                reverted.push(n_pos);
            } else if n_vox == Voxel::CropPumpkinStemAttached {
                set_block(world, modifications, n_pos, Voxel::CropPumpkinStemStage2);
                reverted.push(n_pos);
            }
        }
    }
    reverted
}

fn set_block(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    pos: IVec3,
    voxel: Voxel,
) -> bool {
    set_block_oriented(world, modifications, pos, voxel, 0)
}

fn set_block_oriented(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    pos: IVec3,
    voxel: Voxel,
    orientation: u8,
) -> bool {
    set_shaped_block(
        world,
        modifications,
        pos,
        voxel,
        BlockShape::CrossBillboard,
        orientation,
    )
}

fn set_shaped_block(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    pos: IVec3,
    voxel: Voxel,
    shape: BlockShape,
    orientation: u8,
) -> bool {
    world.set_voxel(pos, voxel);
    world.set_fluid_level(pos, 0);
    world.set_shape(pos, shape, orientation);
    world.set_extra_slab(pos, None);
    modifications.record(pos, voxel);
    modifications.record_fluid_level(pos, 0);
    modifications.record_shape(pos, shape, orientation);
    modifications.record_extra_slab(pos, None);
    true
}

fn set_double_tall(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    bottom_pos: IVec3,
    bottom_voxel: Voxel,
    top_pos: IVec3,
    top_voxel: Voxel,
) -> bool {
    set_block_oriented(world, modifications, bottom_pos, bottom_voxel, 0);
    set_block_oriented(world, modifications, top_pos, top_voxel, 0);
    true
}

fn is_empty_for_plant(world: &VoxelWorld, pos: IVec3) -> bool {
    world
        .get_voxel(pos)
        .is_some_and(|v| v.is_empty() || v.is_fluid())
}

fn try_spawn_cucurbit_fruit(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    stem_pos: IVec3,
    attached_stem_voxel: Voxel,
    fruit_voxel: Voxel,
) -> bool {
    // Orientation mapping for attached stems:
    // 0 = +X (East), 1 = -X (West), 2 = +Z (South), 3 = -Z (North)
    const NEIGHBORS: [(IVec3, u8); 4] = [
        (IVec3::X, 0),
        (IVec3::NEG_X, 1),
        (IVec3::Z, 2),
        (IVec3::NEG_Z, 3),
    ];
    for (offset, stem_orient) in NEIGHBORS {
        let fruit_pos = stem_pos + offset;
        let ground_pos = fruit_pos - IVec3::Y;

        let fruit_empty = is_empty_for_plant(world, fruit_pos);
        let ground_solid = world
            .get_voxel(ground_pos)
            .is_some_and(|v| v.is_collidable() && !v.is_empty() && !v.is_fluid());

        if fruit_empty && ground_solid {
            // Place solid fruit block
            world.set_voxel(fruit_pos, fruit_voxel);
            world.set_fluid_level(fruit_pos, 0);
            world.set_shape(fruit_pos, BlockShape::Full, 0);
            world.set_extra_slab(fruit_pos, None);
            modifications.record(fruit_pos, fruit_voxel);
            modifications.record_fluid_level(fruit_pos, 0);
            modifications.record_shape(fruit_pos, BlockShape::Full, 0);
            modifications.record_extra_slab(fruit_pos, None);

            // Connect stem oriented directly toward the spawned fruit
            set_block_oriented(
                world,
                modifications,
                stem_pos,
                attached_stem_voxel,
                stem_orient,
            );
            return true;
        }
    }
    false
}

#[derive(Resource)]
pub struct CropGrowthTimer(pub Timer);

impl Default for CropGrowthTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(1.2, TimerMode::Repeating))
    }
}

/// Returns true if `voxel` is a growable tree sapling or bamboo sapling.
#[inline(always)]
pub fn is_sapling(voxel: Voxel) -> bool {
    matches!(
        voxel,
        Voxel::AcaciaSapling
            | Voxel::BirchSapling
            | Voxel::CherrySapling
            | Voxel::MahoganySapling
            | Voxel::MangroveSapling
            | Voxel::MapleSapling
            | Voxel::OakSapling
            | Voxel::PalmSapling
            | Voxel::PineSapling
            | Voxel::WillowSapling
            | Voxel::YewSapling
            | Voxel::CypressSapling
            | Voxel::BanyanSapling
            | Voxel::WildBambooSapling
    )
}

/// Maps a tree sapling voxel to its prefab library family name under `assets/prefabs/trees/<family>/`.
pub fn sapling_to_prefab_family(voxel: Voxel) -> Option<&'static str> {
    match voxel {
        Voxel::AcaciaSapling => Some("acacia"),
        Voxel::BirchSapling => Some("birch"),
        Voxel::CherrySapling => Some("cherry"),
        Voxel::MahoganySapling => Some("mahogany"),
        Voxel::MangroveSapling => Some("mangrove"),
        Voxel::MapleSapling => Some("maple"),
        Voxel::OakSapling => Some("oak"),
        Voxel::PalmSapling => Some("palm"),
        Voxel::PineSapling => Some("pine"),
        Voxel::WillowSapling => Some("willow"),
        Voxel::YewSapling => Some("yew"),
        Voxel::CypressSapling => Some("cypress"),
        Voxel::BanyanSapling => Some("banyan"),
        _ => None,
    }
}

/// Grows a sapling at `pos` into a random tree prefab from `PrefabRegistry` (or a bamboo column).
/// Returns all modified world voxel coordinates for remeshing, lighting, and map updates.
pub fn grow_sapling(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    pos: IVec3,
    rng: u64,
) -> Vec<IVec3> {
    let Some(sapling) = world.get_voxel(pos) else {
        return Vec::new();
    };
    if !is_sapling(sapling) {
        return Vec::new();
    }

    if sapling == Voxel::WildBambooSapling {
        let height = 4 + ((rng >> 8) % 4) as i32;
        let mut edited = Vec::with_capacity(height as usize);
        for dy in 0..height {
            let p = pos + IVec3::new(0, dy, 0);
            if dy > 0 && world.get_voxel(p).is_some_and(|v| v != Voxel::Air) {
                break;
            }
            world.set_voxel(p, Voxel::WildBambooStalk);
            world.set_shape(p, BlockShape::Bamboo, 0);
            modifications.record(p, Voxel::WildBambooStalk);
            modifications.record_shape(p, BlockShape::Bamboo, 0);
            edited.push(p);
        }
        return edited;
    }

    let Some(family) = sapling_to_prefab_family(sapling) else {
        return Vec::new();
    };
    let registry = crate::generation::prefabs::get_prefab_registry();
    let Some(prefab) = registry.pick_variant("tree", family, rng as u32) else {
        return Vec::new();
    };

    let rot_steps = ((rng >> 24) & 3) as u8;
    let swap = if sapling == Voxel::MapleSapling {
        let leaf = match (rng >> 32) % 3 {
            0 => Voxel::MapleLeavesOrange,
            1 => Voxel::MapleLeavesRed,
            _ => Voxel::MapleLeavesYellow,
        };
        crate::generation::prefabs::PaletteSwap::for_maple(leaf)
    } else {
        crate::generation::prefabs::PaletteSwap::none()
    };

    // Remove the sapling first so the trunk base occupies its exact cell
    world.set_voxel(pos, Voxel::Air);
    world.set_shape(pos, BlockShape::Full, 0);
    modifications.record(pos, Voxel::Air);
    modifications.record_shape(pos, BlockShape::Full, 0);

    let mut edited = Vec::with_capacity(prefab.blocks.len() + 1);
    edited.push(pos);

    let can_overwrite = |existing: Voxel, is_solid_struct: bool| {
        if is_solid_struct {
            existing == Voxel::Air
                || existing.is_leaves()
                || existing.is_flora_billboard()
                || existing.is_water()
                || existing == Voxel::VegeLeafLitter
        } else {
            existing == Voxel::Air
                || existing.is_flora_billboard()
                || existing == Voxel::VegeLeafLitter
        }
    };

    for b in &prefab.blocks {
        if b.voxel.is_prefab_marker() || b.voxel == Voxel::Air {
            continue;
        }
        let (rdx, rdz) = crate::generation::prefabs::rotate_offset_cw(b.dx, b.dz, rot_steps);
        let wp = IVec3::new(pos.x + rdx as i32, pos.y + b.dy as i32, pos.z + rdz as i32);
        let v = swap.apply(b.voxel);
        let orient =
            crate::generation::prefabs::rotate_shape_orient_cw(v, b.shape, b.orient, rot_steps);
        let is_solid_struct = !v.is_leaves()
            && !v.is_flora_billboard()
            && !matches!(
                v,
                Voxel::VegeVines | Voxel::VegeHangingVinesTip | Voxel::VegeHangingVinesBody
            );
        let Some(existing) = world.get_voxel(wp) else {
            continue;
        };
        if !can_overwrite(existing, is_solid_struct) {
            continue;
        }
        world.set_voxel(wp, v);
        world.set_shape(wp, b.shape, orient);
        modifications.record(wp, v);
        modifications.record_shape(wp, b.shape, orient);
        edited.push(wp);

        if prefab.foundation == crate::generation::prefabs::FoundationMode::RootsDown
            && b.dy <= 0
            && v.is_wood_block()
            && !v.is_branch()
        {
            for down in 1..=4 {
                let fp = wp - IVec3::new(0, down, 0);
                let Some(fe) = world.get_voxel(fp) else {
                    break;
                };
                if !can_overwrite(fe, true) {
                    break;
                }
                world.set_voxel(fp, v);
                world.set_shape(fp, BlockShape::Full, 0);
                modifications.record(fp, v);
                modifications.record_shape(fp, BlockShape::Full, 0);
                edited.push(fp);
            }
        }
    }

    edited
}

pub fn update_crop_growth(
    mut commands: Commands,
    time: Res<Time>,
    menu_state: Option<Res<State<MenuState>>>,
    mut timer: Local<CropGrowthTimer>,
    mut rng: Local<u64>,
    world: Option<ResMut<VoxelWorld>>,
    modifications: Option<ResMut<WorldModificationStore>>,
    queues: Option<ResMut<ChunkStreamingQueues>>,
    light_registry: Option<ResMut<VoxelLightRegistry>>,
    mut map_cache: Option<ResMut<crate::map::MapCache>>,
    player_query: Query<&Transform, With<Player>>,
) {
    if menu_state.is_some_and(|s| *s.get() != MenuState::None) {
        return;
    }
    timer.0.tick(time.delta());
    if !timer.0.just_finished() {
        return;
    }

    let Some(player_tf) = player_query.iter().next() else {
        return;
    };
    let Some(mut world) = world else {
        return;
    };
    let Some(mut modifications) = modifications else {
        return;
    };
    let Some(mut queues) = queues else {
        return;
    };
    let Some(mut light_registry) = light_registry else {
        return;
    };

    if *rng == 0 {
        *rng = 0xA738_495B_12DE_903C;
    }

    let player_base = player_tf.translation.floor().as_ivec3();
    let mut edited_voxels = Vec::new();

    // Sample several candidate positions near the player for natural agricultural ticks
    for _ in 0..12 {
        *rng = rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let rx = (((*rng >> 32) as u32 % 24) as i32) - 12;
        *rng = rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let rz = (((*rng >> 32) as u32 % 24) as i32) - 12;
        *rng = rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let ry = (((*rng >> 32) as u32 % 8) as i32) - 4;

        let sample_pos = player_base + IVec3::new(rx, ry, rz);
        if let Some(vox) = world.get_voxel(sample_pos)
            && is_sapling(vox)
            && world
                .get_voxel(sample_pos - IVec3::Y)
                .is_some_and(|g| g.is_fertile_soil() || g.is_sandy_soil())
        {
            *rng = rng
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            if (*rng % 100) < 6 {
                let grown = grow_sapling(&mut world, &mut modifications, sample_pos, *rng);
                edited_voxels.extend(grown);
            }
        } else if let Some(vox) = world.get_voxel(sample_pos)
            && vox.is_crop_stage()
        {
            let supported = match vox {
                Voxel::CropCocoaStage0 | Voxel::CropCocoaStage1 => [
                    sample_pos + IVec3::X,
                    sample_pos + IVec3::NEG_X,
                    sample_pos + IVec3::Z,
                    sample_pos + IVec3::NEG_Z,
                ]
                .into_iter()
                .any(|p| world.get_voxel(p) == Some(Voxel::MahoganyLog)),
                Voxel::CropCoconutStage1 | Voxel::CropCoconutStage2 => world
                    .get_voxel(sample_pos + IVec3::Y)
                    .is_some_and(|v| matches!(v, Voxel::PalmLeaves | Voxel::PalmLog)),
                Voxel::CropHangingAppleStage1
                | Voxel::CropHangingAppleStage2
                | Voxel::CropHangingLemonStage1
                | Voxel::CropHangingLemonStage2
                | Voxel::CropHangingOrangeStage1
                | Voxel::CropHangingOrangeStage2
                | Voxel::CropHangingPearStage1
                | Voxel::CropHangingPearStage2 => world
                    .get_voxel(sample_pos + IVec3::Y)
                    .is_some_and(|v| v.is_leaves() || v.is_solid_opaque()),
                _ => world
                    .get_voxel(sample_pos - IVec3::Y)
                    .is_some_and(is_tilled_soil),
            };
            if supported {
                *rng = rng
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                // 35% chance to advance stage when selected
                if (*rng % 100) < 35 && advance_crop(&mut world, &mut modifications, sample_pos) {
                    edited_voxels.push(sample_pos);
                    edited_voxels.push(sample_pos + IVec3::Y);
                    if matches!(
                        vox,
                        Voxel::CropMelonStemStage2 | Voxel::CropPumpkinStemStage2
                    ) {
                        edited_voxels.push(sample_pos + IVec3::X);
                        edited_voxels.push(sample_pos + IVec3::NEG_X);
                        edited_voxels.push(sample_pos + IVec3::Z);
                        edited_voxels.push(sample_pos + IVec3::NEG_Z);
                    }
                }
            }
        }
    }

    if edited_voxels.is_empty() {
        return;
    }

    let mut dirty_chunks = Vec::new();
    for &pos in &edited_voxels {
        sync_voxel_light(&mut commands, &world, pos, &mut light_registry);
        dirty_chunks.extend(affected_chunks(pos));
    }
    dirty_chunks.sort_by_key(|c| (c.x, c.y, c.z));
    dirty_chunks.dedup();
    for coord in dirty_chunks {
        if world.get_chunk(coord).is_some() {
            queues.enqueue_priority_remesh(coord);
        }
        if let Some(mc) = map_cache.as_mut() {
            mc.mark_dirty(IVec2::new(coord.x, coord.z));
        }
    }
}

pub struct CropPlugin;

impl Plugin for CropPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_crop_growth);
    }
}
