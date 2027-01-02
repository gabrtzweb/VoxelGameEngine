use bevy::prelude::*;

use crate::world::{BlockShape, Voxel, VoxelWorld, WorldModificationStore};

fn is_fixture_submerged_in_water(world: &VoxelWorld, world_voxel: IVec3) -> bool {
    const CHECK_DIRS: [IVec3; 5] = [IVec3::Y, IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z];
    if CHECK_DIRS.into_iter().any(|off| {
        world
            .get_voxel(world_voxel + off)
            .is_some_and(Voxel::is_water)
    }) {
        return true;
    }

    let mut cur = world_voxel + IVec3::Y;
    for _ in 0..16 {
        let Some(v) = world.get_voxel(cur) else {
            break;
        };
        if !(v.is_marine_flora() || v.is_coral_fan()) {
            break;
        }
        if CHECK_DIRS
            .into_iter()
            .any(|off| world.get_voxel(cur + off).is_some_and(Voxel::is_water))
        {
            return true;
        }
        cur += IVec3::Y;
    }
    false
}

fn resolve_removed_voxel_replacement(
    world: &VoxelWorld,
    world_voxel: IVec3,
    prev_voxel: Voxel,
) -> Voxel {
    let is_submerged_fixture = (prev_voxel.is_rubble()
        || prev_voxel.is_pebble()
        || prev_voxel.is_marine_flora()
        || prev_voxel.is_coral_fan()
        || prev_voxel.is_shelf_coral_const()
        || prev_voxel.is_fan_worm_const()
        || matches!(
            prev_voxel,
            Voxel::AquaSeaShells
                | Voxel::AquaDeadAlgae
                | Voxel::AquaBarnacles
                | Voxel::AquaSeaUrchin
                | Voxel::AquaSeaPickle
        ))
        && is_fixture_submerged_in_water(world, world_voxel);

    if prev_voxel == Voxel::WaterOccupied || is_submerged_fixture {
        return Voxel::LiquidWater;
    }

    if let Some(above) = world.get_voxel(world_voxel + IVec3::Y)
        && above.is_fluid()
    {
        return above;
    }

    let mut source_fluid: Option<Voxel> = None;
    let mut source_count = 0u8;
    for off in [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z] {
        let neighbor_pos = world_voxel + off;
        if let Some(nv) = world.get_voxel(neighbor_pos)
            && nv.is_fluid()
            && world.get_fluid_level(neighbor_pos) == 0
        {
            if source_fluid.is_none() {
                source_fluid = Some(nv);
            }
            if source_fluid == Some(nv) {
                source_count += 1;
            }
        }
    }
    if let Some(fluid) = source_fluid
        && source_count >= 2
    {
        return fluid;
    }

    Voxel::Air
}

pub fn remove_voxel(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    world_voxel: IVec3,
) -> bool {
    let Some(current_voxel) = world.get_voxel(world_voxel) else {
        return false;
    };

    if current_voxel.is_empty() || current_voxel.is_fluid() || current_voxel.is_unbreakable() {
        return false;
    }

    let replacement = resolve_removed_voxel_replacement(world, world_voxel, current_voxel);

    world.set_voxel(world_voxel, replacement);
    world.set_fluid_level(world_voxel, 0);
    world.set_shape(world_voxel, BlockShape::Full, 0);
    world.set_extra_slab(world_voxel, None);
    modifications.record(world_voxel, replacement);
    modifications.record_fluid_level(world_voxel, 0);
    modifications.record_shape(world_voxel, BlockShape::Full, 0);
    modifications.record_extra_slab(world_voxel, None);

    let reverted =
        crate::gameplay::crops::handle_cucurbit_fruit_harvest(world, modifications, world_voxel);
    let _ = reverted;

    true
}

pub(super) fn remove_voxel_collecting(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    world_voxel: IVec3,
    extra_edited: &mut Vec<IVec3>,
    allow_unbreakable: bool,
) -> Option<(Voxel, u8)> {
    let prev_voxel = world.get_voxel(world_voxel)?;
    let (_, prev_orient) = world.get_shape(world_voxel);
    if prev_voxel.is_empty()
        || prev_voxel.is_fluid()
        || (!allow_unbreakable && prev_voxel.is_unbreakable())
    {
        return None;
    }
    let replacement = resolve_removed_voxel_replacement(world, world_voxel, prev_voxel);
    world.set_voxel(world_voxel, replacement);
    world.set_fluid_level(world_voxel, 0);
    world.set_shape(world_voxel, BlockShape::Full, 0);
    world.set_extra_slab(world_voxel, None);
    modifications.record(world_voxel, replacement);
    modifications.record_fluid_level(world_voxel, 0);
    modifications.record_shape(world_voxel, BlockShape::Full, 0);
    modifications.record_extra_slab(world_voxel, None);

    extra_edited.extend(crate::gameplay::crops::handle_cucurbit_fruit_harvest(
        world,
        modifications,
        world_voxel,
    ));
    Some((prev_voxel, prev_orient))
}

pub fn place_voxel(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    world_voxel: IVec3,
    voxel: Voxel,
) -> bool {
    let Some(current_voxel) = world.get_voxel(world_voxel) else {
        return false;
    };

    if !current_voxel.is_empty() && !current_voxel.is_fluid() {
        return false;
    }

    let final_voxel = if current_voxel.is_water() && voxel == Voxel::Occupied {
        Voxel::WaterOccupied
    } else {
        voxel
    };

    let def_shape = final_voxel.default_shape();
    world.set_voxel(world_voxel, final_voxel);
    world.set_fluid_level(world_voxel, 0);
    world.set_shape(world_voxel, def_shape, 0);
    world.set_extra_slab(world_voxel, None);
    modifications.record(world_voxel, final_voxel);
    modifications.record_fluid_level(world_voxel, 0);
    modifications.record_shape(world_voxel, def_shape, 0);
    modifications.record_extra_slab(world_voxel, None);

    let _ =
        crate::gameplay::crops::handle_cucurbit_fruit_harvest(world, modifications, world_voxel);

    true
}

pub fn remove_block(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    block_pos: IVec3,
) -> Vec<IVec3> {
    let mut edited = Vec::new();
    let _ = remove_block_detailed(world, modifications, block_pos, &mut edited, false);
    edited
}

pub(super) fn remove_block_detailed(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    block_pos: IVec3,
    edited_out: &mut Vec<IVec3>,
    allow_unbreakable: bool,
) -> Vec<(IVec3, Voxel, u8)> {
    let mut extra_reverted = Vec::new();
    let Some((target_voxel, target_orient)) = remove_voxel_collecting(
        world,
        modifications,
        block_pos,
        &mut extra_reverted,
        allow_unbreakable,
    ) else {
        return Vec::new();
    };

    let mut broken = vec![(block_pos, target_voxel, target_orient)];
    edited_out.push(block_pos);
    edited_out.extend(extra_reverted);

    let push_removed = |world: &mut VoxelWorld,
                        modifications: &mut WorldModificationStore,
                        pos: IVec3,
                        broken: &mut Vec<(IVec3, Voxel, u8)>,
                        edited_out: &mut Vec<IVec3>|
     -> bool {
        let mut extra = Vec::new();
        if let Some((pv, po)) =
            remove_voxel_collecting(world, modifications, pos, &mut extra, false)
        {
            edited_out.push(pos);
            edited_out.extend(extra);
            broken.push((pos, pv, po));
            true
        } else {
            false
        }
    };

    // If breaking the top half of a double-tall plant, also break the bottom partner
    if target_voxel.is_double_tall_top() {
        let bottom_pos = block_pos - IVec3::Y;
        if let Some(bv) = world.get_voxel(bottom_pos)
            && target_voxel.double_tall_bottom_partner() == Some(bv)
        {
            push_removed(world, modifications, bottom_pos, &mut broken, edited_out);
        }
    }

    // 1. Blocks resting on top of this block (and cascading upwards for stacks like bamboo)
    let mut check_pos = block_pos + IVec3::Y;
    while let Some(v) = world.get_voxel(check_pos) {
        if v.requires_floor_support() {
            if push_removed(world, modifications, check_pos, &mut broken, edited_out) {
                check_pos += IVec3::Y;
            } else {
                break;
            }
        } else if v == Voxel::VegeRootlet {
            let (_, o) = world.get_shape(check_pos);
            if o == 0 {
                push_removed(world, modifications, check_pos, &mut broken, edited_out);
            }
            break;
        } else if v.is_torch() {
            let (s, o) = world.get_shape(check_pos);
            if s == BlockShape::Torch && o == 0 {
                push_removed(world, modifications, check_pos, &mut broken, edited_out);
            }
            break;
        } else if v.is_bamboo() || v.is_spire_const() {
            if push_removed(world, modifications, check_pos, &mut broken, edited_out) {
                check_pos += IVec3::Y;
            } else {
                break;
            }
        } else {
            break;
        }
    }

    // Stacked Marine Algae & Sugar Cane cascading upwards
    let mut stack_up_pos = block_pos + IVec3::Y;
    while let Some(v) = world.get_voxel(stack_up_pos) {
        if matches!(
            v,
            Voxel::AlgaeKelp
                | Voxel::AlgaeKelpPlant
                | Voxel::AlgaeBullwhip
                | Voxel::AlgaeBullwhipPlant
                | Voxel::AlgaeDelesseria
                | Voxel::AlgaeDelesseriaPlant
                | Voxel::AlgaeSargassum
                | Voxel::AlgaeSargassumPlant
                | Voxel::AquaPondweed
                | Voxel::AquaPondweedPlant
                | Voxel::AquaPondweedMat
                | Voxel::WildSugarCaneTip
                | Voxel::WildSugarCaneBody
                | Voxel::WildCactus
        ) {
            if push_removed(world, modifications, stack_up_pos, &mut broken, edited_out) {
                stack_up_pos += IVec3::Y;
            } else {
                break;
            }
        } else {
            break;
        }
    }

    // If block directly below was a stacked algae/cane body segment, it is now the top tip
    let stack_below_pos = block_pos - IVec3::Y;
    if let Some(v) = world.get_voxel(stack_below_pos) {
        let converted_tip = match v {
            Voxel::AlgaeKelpPlant => Some(Voxel::AlgaeKelp),
            Voxel::AlgaeBullwhipPlant => Some(Voxel::AlgaeBullwhip),
            Voxel::AlgaeDelesseriaPlant => Some(Voxel::AlgaeDelesseria),
            Voxel::AlgaeSargassumPlant => Some(Voxel::AlgaeSargassum),
            Voxel::AquaPondweedPlant => Some(Voxel::AquaPondweed),
            Voxel::WildSugarCaneBody => Some(Voxel::WildSugarCaneTip),
            _ => None,
        };
        if let Some(tip) = converted_tip {
            world.set_voxel(stack_below_pos, tip);
            modifications.record(stack_below_pos, tip);
            edited_out.push(stack_below_pos);
        }
    }

    // Hanging vines/moss below this block (cascade downwards)
    let mut vine_down_pos = block_pos - IVec3::Y;
    while let Some(v) = world.get_voxel(vine_down_pos) {
        if matches!(
            v,
            Voxel::VegeHangingCaveVinesTip
                | Voxel::VegeHangingCaveVinesBody
                | Voxel::VegeMossHangingTip
                | Voxel::VegeMossHangingBody
                | Voxel::VegeArcticMossHangingTip
                | Voxel::VegeArcticMossHangingBody
                | Voxel::VegeHangingRootsTip
                | Voxel::VegeHangingRootsBody
                | Voxel::VegeHangingVinesTip
                | Voxel::VegeHangingVinesBody
                | Voxel::WillowStrandsTip
                | Voxel::WillowStrandsBody
                | Voxel::PalmSkirtTip
                | Voxel::PalmSkirtBody
                | Voxel::CobwebHanging
                | Voxel::CobwebHangingBody
        ) {
            if push_removed(world, modifications, vine_down_pos, &mut broken, edited_out) {
                vine_down_pos -= IVec3::Y;
            } else {
                break;
            }
        } else {
            break;
        }
    }

    // Speleothems cascading downwards (hanging stalactites losing support)
    let mut speleo_down_pos = block_pos - IVec3::Y;
    while let Some(v) = world.get_voxel(speleo_down_pos) {
        if v.is_speleothem() {
            let has_floor_support = {
                let mut check = speleo_down_pos - IVec3::Y;
                let mut supported = false;
                while let Some(nv) = world.get_voxel(check) {
                    if nv == v {
                        check -= IVec3::Y;
                    } else {
                        supported = nv.is_solid_opaque();
                        break;
                    }
                }
                supported
            };
            if !has_floor_support
                && push_removed(
                    world,
                    modifications,
                    speleo_down_pos,
                    &mut broken,
                    edited_out,
                )
            {
                speleo_down_pos -= IVec3::Y;
            } else {
                break;
            }
        } else {
            break;
        }
    }

    // Speleothems cascading upwards (standing stalagmites losing support)
    let mut speleo_up_pos = block_pos + IVec3::Y;
    while let Some(v) = world.get_voxel(speleo_up_pos) {
        if v.is_speleothem() {
            let has_ceil_support = {
                let mut check = speleo_up_pos + IVec3::Y;
                let mut supported = false;
                while let Some(nv) = world.get_voxel(check) {
                    if nv == v {
                        check += IVec3::Y;
                    } else {
                        supported = nv.is_solid_opaque();
                        break;
                    }
                }
                supported
            };
            if !has_ceil_support
                && push_removed(world, modifications, speleo_up_pos, &mut broken, edited_out)
            {
                speleo_up_pos += IVec3::Y;
            } else {
                break;
            }
        } else {
            break;
        }
    }

    // Banyan roots cascading downwards (aerial segment losing ceiling support and ungrounded)
    let mut banyan_down_pos = block_pos - IVec3::Y;
    while world.get_voxel(banyan_down_pos) == Some(Voxel::BanyanRoot) {
        let has_floor_support = {
            let mut check = banyan_down_pos - IVec3::Y;
            let mut supported = false;
            while let Some(nv) = world.get_voxel(check) {
                if nv == Voxel::BanyanRoot {
                    check -= IVec3::Y;
                } else {
                    supported = nv.is_solid_opaque();
                    break;
                }
            }
            supported
        };
        if !has_floor_support
            && push_removed(
                world,
                modifications,
                banyan_down_pos,
                &mut broken,
                edited_out,
            )
        {
            banyan_down_pos -= IVec3::Y;
        } else {
            break;
        }
    }

    // Banyan roots cascading upwards (standing segment losing floor support and unattached above)
    let mut banyan_up_pos = block_pos + IVec3::Y;
    while world.get_voxel(banyan_up_pos) == Some(Voxel::BanyanRoot) {
        let has_ceil_support = {
            let mut check = banyan_up_pos + IVec3::Y;
            let mut supported = false;
            while let Some(nv) = world.get_voxel(check) {
                if nv == Voxel::BanyanRoot {
                    check += IVec3::Y;
                } else {
                    supported = nv.is_solid_opaque() || nv.is_leaves();
                    break;
                }
            }
            supported
        };
        if !has_ceil_support
            && push_removed(world, modifications, banyan_up_pos, &mut broken, edited_out)
        {
            banyan_up_pos += IVec3::Y;
        } else {
            break;
        }
    }

    let vine_above_pos = block_pos + IVec3::Y;
    if let Some(v) = world.get_voxel(vine_above_pos) {
        let converted_tip = match v {
            Voxel::VegeHangingCaveVinesBody => Some(Voxel::VegeHangingCaveVinesTip),
            Voxel::VegeMossHangingBody => Some(Voxel::VegeMossHangingTip),
            Voxel::VegeArcticMossHangingBody => Some(Voxel::VegeArcticMossHangingTip),
            Voxel::VegeHangingRootsBody => Some(Voxel::VegeHangingRootsTip),
            Voxel::VegeHangingVinesBody => Some(Voxel::VegeHangingVinesTip),
            Voxel::WillowStrandsBody => Some(Voxel::WillowStrandsTip),
            Voxel::PalmSkirtBody => Some(Voxel::PalmSkirtTip),
            Voxel::CobwebHangingBody => Some(Voxel::CobwebHanging),
            _ => None,
        };
        if let Some(tip) = converted_tip {
            world.set_voxel(vine_above_pos, tip);
            modifications.record(vine_above_pos, tip);
            edited_out.push(vine_above_pos);
        }
    }

    // 2. Wall torches and directional 6-face crystal clusters / coral fans attached to this block:
    // Above (+Y): floor-mounted crystal cluster, coral fan (orientation 0), or wall decal (orient 0)
    let above_pos = block_pos + IVec3::Y;
    if let Some(v) = world.get_voxel(above_pos) {
        let (s, o) = world.get_shape(above_pos);
        if (v.is_crystal_cluster() && s == BlockShape::CrossBillboard && o == 0)
            || (v.is_ore_cluster() && s == BlockShape::OreCluster && (o & 7) == 0)
            || (v.is_coral_fan() && s == BlockShape::CoralFan && o == 0)
            || (matches!(s, BlockShape::Barnacles | BlockShape::SeaUrchin) && (o & 7) == 0)
            || (s == BlockShape::WallDecal && o == 0)
        {
            push_removed(world, modifications, above_pos, &mut broken, edited_out);
        }
    }

    // Below (-Y): ceiling-mounted crystal cluster (orientation 1), hanging cobweb/roots/arch, hanging rootlet (orient 1), or wall decal (orient 1)
    let below_pos = block_pos - IVec3::Y;
    if let Some(v) = world.get_voxel(below_pos) {
        let (s, o) = world.get_shape(below_pos);
        if (v.is_crystal_cluster() && s == BlockShape::CrossBillboard && o == 1)
            || (v.is_ore_cluster() && s == BlockShape::OreCluster && (o & 7) == 1)
            || matches!(
                v,
                Voxel::CobwebHanging
                    | Voxel::CobwebHangingBody
                    | Voxel::CobwebArch
                    | Voxel::VegeHangingVinesTip
                    | Voxel::VegeHangingVinesBody
                    | Voxel::WillowStrandsTip
                    | Voxel::WillowStrandsBody
            )
            || (matches!(s, BlockShape::Barnacles | BlockShape::SeaUrchin) && (o & 7) == 1)
            || (v == Voxel::VegeRootlet && o == 1)
            || (s == BlockShape::WallDecal && o == 1)
        {
            push_removed(world, modifications, below_pos, &mut broken, edited_out);
        }
    }

    // South neighbor (+Z) has torch (orient 1), crystal cluster (orient 2), coral fan (orient 1), shelf/palm skirt (facing 0), barnacles/urchin (face 2), or wall decal (orient 2)
    let south_pos = block_pos + IVec3::Z;
    if let Some(v) = world.get_voxel(south_pos) {
        let (s, o) = world.get_shape(south_pos);
        if (v.is_torch() && s == BlockShape::Torch && o == 1)
            || (v.is_crystal_cluster() && s == BlockShape::CrossBillboard && o == 2)
            || (v.is_ore_cluster() && s == BlockShape::OreCluster && (o & 7) == 2)
            || (v.is_coral_fan() && s == BlockShape::CoralFan && o == 1)
            || (s == BlockShape::Shelf && (o & 3) == 0)
            || (s == BlockShape::FlowerEpiphyte && (o & 3) == 0)
            || (s == BlockShape::PalmSkirt && (o & 3) == 0)
            || (matches!(s, BlockShape::Barnacles | BlockShape::SeaUrchin) && (o & 7) == 2)
            || (v.is_wall_flower_bed_const() && s == BlockShape::FlowerBed && (o & 7) == 2)
            || (s == BlockShape::WallDecal && o == 2)
        {
            push_removed(world, modifications, south_pos, &mut broken, edited_out);
        }
    }

    // North neighbor (-Z) has torch (orient 2), crystal cluster (orient 3), coral fan (orient 2), shelf/palm skirt (facing 2), barnacles/urchin (face 3), or wall decal (orient 3)
    let north_pos = block_pos - IVec3::Z;
    if let Some(v) = world.get_voxel(north_pos) {
        let (s, o) = world.get_shape(north_pos);
        if (v.is_torch() && s == BlockShape::Torch && o == 2)
            || (v.is_crystal_cluster() && s == BlockShape::CrossBillboard && o == 3)
            || (v.is_ore_cluster() && s == BlockShape::OreCluster && (o & 7) == 3)
            || (v.is_coral_fan() && s == BlockShape::CoralFan && o == 2)
            || (s == BlockShape::Shelf && (o & 3) == 2)
            || (s == BlockShape::FlowerEpiphyte && (o & 3) == 2)
            || (s == BlockShape::PalmSkirt && (o & 3) == 2)
            || (matches!(s, BlockShape::Barnacles | BlockShape::SeaUrchin) && (o & 7) == 3)
            || (v.is_wall_flower_bed_const() && s == BlockShape::FlowerBed && (o & 7) == 3)
            || (s == BlockShape::WallDecal && o == 3)
        {
            push_removed(world, modifications, north_pos, &mut broken, edited_out);
        }
    }

    // East neighbor (+X) has torch (orient 3), crystal cluster (orient 4), coral fan (orient 3), shelf/palm skirt (facing 3), barnacles/urchin (face 4), or wall decal (orient 4)
    let east_pos = block_pos + IVec3::X;
    if let Some(v) = world.get_voxel(east_pos) {
        let (s, o) = world.get_shape(east_pos);
        if (v.is_torch() && s == BlockShape::Torch && o == 3)
            || (v.is_crystal_cluster() && s == BlockShape::CrossBillboard && o == 4)
            || (v.is_ore_cluster() && s == BlockShape::OreCluster && (o & 7) == 4)
            || (v.is_coral_fan() && s == BlockShape::CoralFan && o == 3)
            || (s == BlockShape::Shelf && (o & 3) == 3)
            || (s == BlockShape::FlowerEpiphyte && (o & 3) == 3)
            || (s == BlockShape::PalmSkirt && (o & 3) == 3)
            || (matches!(s, BlockShape::Barnacles | BlockShape::SeaUrchin) && (o & 7) == 4)
            || (v.is_wall_flower_bed_const() && s == BlockShape::FlowerBed && (o & 7) == 4)
            || (s == BlockShape::WallDecal && o == 4)
        {
            push_removed(world, modifications, east_pos, &mut broken, edited_out);
        }
    }

    // West neighbor (-X) has torch (orient 4), crystal cluster (orient 5), coral fan (orient 4), shelf/palm skirt (facing 1), barnacles/urchin (face 5), or wall decal (orient 5)
    let west_pos = block_pos - IVec3::X;
    if let Some(v) = world.get_voxel(west_pos) {
        let (s, o) = world.get_shape(west_pos);
        if (v.is_torch() && s == BlockShape::Torch && o == 4)
            || (v.is_crystal_cluster() && s == BlockShape::CrossBillboard && o == 5)
            || (v.is_ore_cluster() && s == BlockShape::OreCluster && (o & 7) == 5)
            || (v.is_coral_fan() && s == BlockShape::CoralFan && o == 4)
            || (s == BlockShape::Shelf && (o & 3) == 1)
            || (s == BlockShape::FlowerEpiphyte && (o & 3) == 1)
            || (s == BlockShape::PalmSkirt && (o & 3) == 1)
            || (matches!(s, BlockShape::Barnacles | BlockShape::SeaUrchin) && (o & 7) == 5)
            || (v.is_wall_flower_bed_const() && s == BlockShape::FlowerBed && (o & 7) == 5)
            || (s == BlockShape::WallDecal && o == 5)
        {
            push_removed(world, modifications, west_pos, &mut broken, edited_out);
        }
    }

    // 3. Detach ConnectedSheet faces that were attached to `block_pos`
    const SHEET_NEIGHBORS: [(IVec3, u8); 6] = [
        (IVec3::Z, 0x01),     // south neighbor (+Z) attached to its North (-Z) face
        (IVec3::NEG_X, 0x02), // west neighbor (-X) attached to its East (+X) face
        (IVec3::NEG_Z, 0x04), // north neighbor (-Z) attached to its South (+Z) face
        (IVec3::X, 0x08),     // east neighbor (+X) attached to its West (-X) face
        (IVec3::NEG_Y, 0x10), // below neighbor (-Y) attached to its Up (+Y/ceiling) face
        (IVec3::Y, 0x20),     // above neighbor (+Y) attached to its Down (-Y/floor) face
    ];
    for &(offset, attached_bit) in &SHEET_NEIGHBORS {
        let np = block_pos + offset;
        if let Some(v) = world.get_voxel(np)
            && v.is_connected_sheet_const()
            && v != Voxel::AquaPondweedMat
        {
            let (s, o) = world.get_shape(np);
            if s == BlockShape::ConnectedSheet && (o & attached_bit) != 0 {
                let remaining = o & !attached_bit;
                if (remaining & 0x3F) == 0 {
                    push_removed(world, modifications, np, &mut broken, edited_out);
                } else {
                    let next_o = if matches!(
                        v,
                        Voxel::AquaAlgae | Voxel::VegeMossClump | Voxel::VegeArcticMossClump
                    ) && (remaining & 0x20) == 0
                    {
                        remaining & !0x40
                    } else {
                        remaining
                    };
                    world.set_shape(np, BlockShape::ConnectedSheet, next_o);
                    modifications.record_shape(np, BlockShape::ConnectedSheet, next_o);
                    edited_out.push(np);
                }
            }
        }
    }

    // 4. Cascade-remove any dangling tree branches whose support face was broken
    let mut branch_queue = vec![block_pos];
    let branch_dirs: [(IVec3, u8); 6] = [
        (IVec3::Z, 0),
        (IVec3::NEG_Z, 1),
        (IVec3::X, 2),
        (IVec3::NEG_X, 3),
        (IVec3::Y, 4),
        (IVec3::NEG_Y, 5),
    ];
    while let Some(removed_pos) = branch_queue.pop() {
        for &(offset, required_orient) in &branch_dirs {
            let np = removed_pos + offset;
            if let Some(v) = world.get_voxel(np)
                && v.id().ends_with("_branch")
                && world.get_shape(np).1 % 6 == required_orient
                && push_removed(world, modifications, np, &mut broken, edited_out)
            {
                branch_queue.push(np);
            }
        }
    }

    broken
}

pub fn place_block(
    world: &mut VoxelWorld,
    modifications: &mut WorldModificationStore,
    block_pos: IVec3,
    voxel: Voxel,
) -> Vec<IVec3> {
    if let Some(top_partner) = voxel.double_tall_top_partner() {
        let top_pos = block_pos + IVec3::Y;
        let Some(above_voxel) = world.get_voxel(top_pos) else {
            return Vec::new();
        };
        if !above_voxel.is_empty() && !above_voxel.is_fluid() {
            return Vec::new();
        }

        if place_voxel(world, modifications, block_pos, voxel) {
            if place_voxel(world, modifications, top_pos, top_partner) {
                return vec![block_pos, top_pos];
            } else {
                remove_voxel(world, modifications, block_pos);
                return Vec::new();
            }
        }
        return Vec::new();
    }

    if place_voxel(world, modifications, block_pos, voxel) {
        vec![block_pos]
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_world() -> (VoxelWorld, WorldModificationStore) {
        let mut world = VoxelWorld::default();
        world.insert_chunk(IVec3::ZERO, crate::world::Chunk::filled(Voxel::Air));
        (world, WorldModificationStore::default())
    }

    #[test]
    fn banyan_root_cascades_down_when_ungrounded() {
        let (mut world, mut mods) = test_world();
        world.set_voxel(IVec3::new(4, 10, 4), Voxel::BanyanLeaves);
        for y in 6..=9 {
            world.set_voxel(IVec3::new(4, y, 4), Voxel::BanyanRoot);
        }
        let mut edited = Vec::new();
        let broken = remove_block_detailed(
            &mut world,
            &mut mods,
            IVec3::new(4, 10, 4),
            &mut edited,
            false,
        );
        assert_eq!(broken.len(), 5);
        for y in 6..=10 {
            assert_eq!(world.get_voxel(IVec3::new(4, y, 4)), Some(Voxel::Air));
        }
    }

    #[test]
    fn banyan_root_cascades_up_when_unceilinged() {
        let (mut world, mut mods) = test_world();
        world.set_voxel(IVec3::new(4, 1, 4), Voxel::Grass);
        for y in 2..=5 {
            world.set_voxel(IVec3::new(4, y, 4), Voxel::BanyanRoot);
        }
        let mut edited = Vec::new();
        let broken = remove_block_detailed(
            &mut world,
            &mut mods,
            IVec3::new(4, 1, 4),
            &mut edited,
            false,
        );
        assert_eq!(broken.len(), 5);
        for y in 1..=5 {
            assert_eq!(world.get_voxel(IVec3::new(4, y, 4)), Some(Voxel::Air));
        }
    }

    #[test]
    fn banyan_root_dual_anchored_splits_cleanly() {
        let (mut world, mut mods) = test_world();
        world.set_voxel(IVec3::new(4, 1, 4), Voxel::Grass);
        world.set_voxel(IVec3::new(4, 8, 4), Voxel::BanyanLeaves);
        for y in 2..=7 {
            world.set_voxel(IVec3::new(4, y, 4), Voxel::BanyanRoot);
        }
        let mut edited = Vec::new();
        let broken = remove_block_detailed(
            &mut world,
            &mut mods,
            IVec3::new(4, 5, 4),
            &mut edited,
            false,
        );
        // Only the middle block breaks; top half stays anchored to leaves, bottom half to grass
        assert_eq!(broken.len(), 1);
        for y in 2..=4 {
            assert_eq!(
                world.get_voxel(IVec3::new(4, y, 4)),
                Some(Voxel::BanyanRoot)
            );
        }
        for y in 6..=7 {
            assert_eq!(
                world.get_voxel(IVec3::new(4, y, 4)),
                Some(Voxel::BanyanRoot)
            );
        }
        // Breaking the canopy now cascades the hanging upper half (6..=7)
        let broken2 = remove_block_detailed(
            &mut world,
            &mut mods,
            IVec3::new(4, 8, 4),
            &mut edited,
            false,
        );
        assert_eq!(broken2.len(), 3);
        assert_eq!(world.get_voxel(IVec3::new(4, 6, 4)), Some(Voxel::Air));
        assert_eq!(world.get_voxel(IVec3::new(4, 7, 4)), Some(Voxel::Air));
        // Bottom half stays standing on Grass until Grass is broken
        assert_eq!(
            world.get_voxel(IVec3::new(4, 2, 4)),
            Some(Voxel::BanyanRoot)
        );
        let broken3 = remove_block_detailed(
            &mut world,
            &mut mods,
            IVec3::new(4, 1, 4),
            &mut edited,
            false,
        );
        assert_eq!(broken3.len(), 4);
        assert_eq!(world.get_voxel(IVec3::new(4, 4, 4)), Some(Voxel::Air));
    }
}
