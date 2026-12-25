use bevy::prelude::*;
use voxel_game_engine::world::block::{BlockShape, NaturalRotationMode, PillarAxis, Voxel};

#[test]
fn test_natural_rotation_modes() {
    // Natural isotropic blocks: rock, sand, gravel, dirt
    assert_eq!(
        Voxel::Granite.natural_rotation_mode(),
        NaturalRotationMode::Isotropic
    );
    assert_eq!(
        Voxel::Basalt.natural_rotation_mode(),
        NaturalRotationMode::Isotropic
    );
    assert_eq!(
        Voxel::Andesite.natural_rotation_mode(),
        NaturalRotationMode::Isotropic
    );
    assert_eq!(
        Voxel::SandCommon.natural_rotation_mode(),
        NaturalRotationMode::Isotropic
    );
    assert_eq!(
        Voxel::LoamDirt.natural_rotation_mode(),
        NaturalRotationMode::Isotropic
    );
    assert_eq!(
        Voxel::GravelSandy.natural_rotation_mode(),
        NaturalRotationMode::Isotropic
    );

    // Full 6-sided grass blocks rotate isotropically
    assert_eq!(
        Voxel::Grass.natural_rotation_mode(),
        NaturalRotationMode::Isotropic
    );
    assert_eq!(
        Voxel::TundraGrass.natural_rotation_mode(),
        NaturalRotationMode::Isotropic
    );

    // Natural soils with side overlays: top rotated 4-way, side flipped horizontally only
    assert_eq!(
        Voxel::LoamTilled.natural_rotation_mode(),
        NaturalRotationMode::SoilSide
    );
    assert_eq!(
        Voxel::Mulch.natural_rotation_mode(),
        NaturalRotationMode::Isotropic
    );

    // Directional / architectural blocks: must NOT rotate
    assert_eq!(
        Voxel::OakLog.natural_rotation_mode(),
        NaturalRotationMode::None
    );
    assert_eq!(
        Voxel::BirchPlanks.natural_rotation_mode(),
        NaturalRotationMode::None
    );
    assert_eq!(
        Voxel::ClayBricksReddish.natural_rotation_mode(),
        NaturalRotationMode::None
    );
    assert_eq!(
        Voxel::Barrel.natural_rotation_mode(),
        NaturalRotationMode::None
    );
    assert_eq!(
        Voxel::TorchFire.natural_rotation_mode(),
        NaturalRotationMode::None
    );
}

#[test]
fn test_axis_aligned_pillar_properties() {
    // Normal to axis conversion
    assert_eq!(PillarAxis::from_normal(IVec3::new(1, 0, 0)), PillarAxis::X);
    assert_eq!(PillarAxis::from_normal(IVec3::new(-1, 0, 0)), PillarAxis::X);
    assert_eq!(PillarAxis::from_normal(IVec3::new(0, 0, 1)), PillarAxis::Z);
    assert_eq!(PillarAxis::from_normal(IVec3::new(0, 0, -1)), PillarAxis::Z);
    assert_eq!(PillarAxis::from_normal(IVec3::new(0, 1, 0)), PillarAxis::Y);
    assert_eq!(PillarAxis::from_normal(IVec3::new(0, -1, 0)), PillarAxis::Y);

    // Axis-aligned pillar detection
    assert!(Voxel::OakLog.is_axis_aligned());
    assert!(Voxel::OakWood.is_axis_aligned());
    assert!(Voxel::BoneBlock.is_axis_aligned());
    assert!(Voxel::GeothermalVent.is_axis_aligned());
    assert!(!Voxel::WildBambooStalk.is_axis_aligned());
    assert_eq!(Voxel::WildBambooStalk.default_shape(), BlockShape::Bamboo);

    // Non-pillar blocks
    assert!(!Voxel::OakPlanks.is_axis_aligned());
    assert!(!Voxel::Granite.is_axis_aligned());
    assert!(!Voxel::LoamDirt.is_axis_aligned());

    // BlockShape::Full has 3 orientations (Y, X, Z)
    assert_eq!(BlockShape::Full.orientation_count(), 3);
    assert_eq!(BlockShape::Full.orientation_name(0), "Vertical (Y)");
    assert_eq!(BlockShape::Full.orientation_name(1), "Horizontal (X)");
    assert_eq!(BlockShape::Full.orientation_name(2), "Horizontal (Z)");
}

#[test]
fn test_voxel_discriminants_continuity() {
    let max_id = (Voxel::ALL.len() + 2) as u16;
    for id in 0..=max_id {
        let maybe_voxel = Voxel::from_u16(id);
        assert!(
            maybe_voxel.is_some(),
            "Voxel discriminant {id} must be valid"
        );
        assert_eq!(maybe_voxel.unwrap() as u16, id);
    }
    assert_eq!(Voxel::from_u16(max_id + 1), None);
    assert_eq!(Voxel::from_u16(1000), None);

    assert_eq!(Voxel::ALL.len(), 842);
    for (idx, &voxel) in Voxel::ALL.iter().enumerate() {
        assert_eq!(voxel as u16, (idx + 3) as u16);
    }
    assert_eq!(Voxel::ALL[0], Voxel::LiquidAcid);
    assert_eq!(Voxel::ALL.last().copied(), Some(Voxel::EquipCloakLeaf));

    assert!(Voxel::VegeWildgrass.is_cross_billboard());
    assert!(!Voxel::VegeWildgrass.is_inventory_only_item());
    assert!(Voxel::FoodBread.is_inventory_only_item());

    // Deco path connected texture priority sits strictly above soils and below grass/snow
    for path in [Voxel::PathDirty, Voxel::PathSandy, Voxel::PathSnowy] {
        assert!(path.transition_priority() > Voxel::LoamDirt.transition_priority());
        assert!(path.transition_priority() < Voxel::Grass.transition_priority());
        assert!(path.transition_priority() < Voxel::Snow.transition_priority());
    }

    // Regression: soils, terracottas, sand, and melon/pumpkin must stay full placeable blocks
    for solid in [
        Voxel::TundraGrass,
        Voxel::Terracotta,
        Voxel::MelonBlock,
        Voxel::PumpkinBlock,
    ] {
        assert!(
            !solid.is_cross_billboard(),
            "{solid:?} must not be cross billboard"
        );
        assert!(
            !solid.is_inventory_only_item(),
            "{solid:?} must be placeable"
        );
    }
}

#[test]
fn test_block_shapes_all() {
    assert_eq!(BlockShape::all().len(), 37);
    assert_eq!(Voxel::BirdNest.default_shape(), BlockShape::Nest);
    assert_eq!(Voxel::HayNest.default_shape(), BlockShape::Nest);
    assert_eq!(Voxel::FlowerPot.default_shape(), BlockShape::FlowerPot);
    assert_eq!(Voxel::Globe.default_shape(), BlockShape::Globe);
    assert_eq!(Voxel::Candle.default_shape(), BlockShape::Candle);
    assert_eq!(Voxel::CandleLit.default_shape(), BlockShape::Candle);
    assert_eq!(Voxel::MushroomAmanita.default_shape(), BlockShape::Mushroom);
    assert_eq!(Voxel::MushroomPorcini.default_shape(), BlockShape::Mushroom);
    assert!(!Voxel::MushroomAmanita.is_cross_billboard());
    assert!(!Voxel::MushroomPorcini.is_cross_billboard());
    assert!(Voxel::MushroomAmanita.is_shape_locked());
    assert!(Voxel::MushroomPorcini.is_shape_locked());
    assert_eq!(Voxel::Campfire.default_shape(), BlockShape::Campfire);
    assert!(Voxel::Campfire.is_shape_locked());
    assert_eq!(Voxel::MossCarpet.default_shape(), BlockShape::Carpet);
    assert!(Voxel::MossCarpet.is_shape_locked());
    assert!(Voxel::MossCarpet.requires_floor_support());
    assert_eq!(Voxel::AndesiteRubble.default_shape(), BlockShape::Rubble);
    assert!(Voxel::AndesiteRubble.is_shape_locked());
    assert!(Voxel::AndesiteRubble.requires_floor_support());
    assert_eq!(BlockShape::shapable().len(), 4);
    assert!(Voxel::BirdNest.is_shape_locked());
    assert!(Voxel::HayNest.is_shape_locked());
    assert_eq!(Voxel::CrateEmpty.default_shape(), BlockShape::RecessedBox);
    assert!(!Voxel::CrateEmpty.is_solid_opaque());
}

#[test]
fn test_flora_support_and_collision() {
    assert!(Voxel::KarstPebble.requires_floor_support());
    assert_eq!(Voxel::KarstPebble.default_shape(), BlockShape::Pebble);
    assert!(Voxel::KarstRubble.is_rubble());
    assert_eq!(Voxel::KarstRubble.default_shape(), BlockShape::Rubble);
    assert!(Voxel::MushroomAmanita.requires_floor_support());
    assert!(Voxel::MushroomPorcini.requires_floor_support());
    assert!(Voxel::Seagrass.requires_floor_support());
    assert!(!Voxel::CoralFireFan.requires_floor_support());
    assert!(!Voxel::CoralBubbleFan.requires_floor_support());
    assert!(Voxel::VegeLeafLitter.requires_floor_support());
    assert!(Voxel::AlgaeKelp.requires_floor_support());
    assert!(!Voxel::Grass.requires_floor_support());

    // Mushrooms have no solid player collision
    assert!(!Voxel::MushroomAmanita.is_collidable());
    assert!(!Voxel::MushroomPorcini.is_collidable());
    // Regular leaves remain solid blocks
    assert!(Voxel::OakLeaves.is_collidable());

    // Wild Flora
    assert!(Voxel::VegeWildgrass.requires_floor_support());
    assert!(!Voxel::VegeHangingCaveVinesTip.requires_floor_support());
    assert!(!Voxel::VegeWildgrass.is_collidable());
    assert!(Voxel::WildCactus.is_collidable());
    assert!(!Voxel::WildCactus.is_solid_opaque());
    assert_eq!(
        Voxel::VegeWildgrass.default_shape(),
        BlockShape::CrossBillboard
    );
    assert_eq!(Voxel::WildCactus.default_shape(), BlockShape::Cactus);
    assert_eq!(Voxel::LilyPad.default_shape(), BlockShape::FlatPad);
    assert_eq!(Voxel::VegeVines.default_shape(), BlockShape::WallDecal);
    assert!(Voxel::CrystalAmethystCluster.is_collidable());
    assert!(!Voxel::CoralFireFan.is_collidable());
}

#[test]
fn test_painted_blocks_and_solid_light_tint_colors() {
    let unpainted = [
        Voxel::ClayBricksReddish,
        Voxel::ClayBricksBluish,
        Voxel::Fabric,
        Voxel::Plaster,
        Voxel::Shingles,
        Voxel::Wool,
        Voxel::CrateEmpty,
        Voxel::LampWarm,
        Voxel::LampBlue,
        Voxel::LampGreen,
        Voxel::LampRed,
    ];
    for v in unpainted {
        assert!(!v.is_painted(), "{v:?} must not be painted");
        assert_eq!(v.paint_color(), None, "{v:?} must have no paint color");
        assert_eq!(v.tint_color(), [1.0, 1.0, 1.0, 1.0]);
    }
}

#[test]
fn test_phase19_equipment_stats_and_tiers() {
    // Cloaks
    assert!(Voxel::EquipCloakWoven.is_cloak());
    assert!(Voxel::EquipCloakFur.is_cloak());
    assert!(Voxel::EquipCloakLeaf.is_cloak());
    assert!(!Voxel::EquipCopperHelmet.is_cloak());
    assert!(Voxel::EquipCloakFur.equipment_stats().cold_resist > 0.25);
    assert!(Voxel::EquipCloakLeaf.equipment_stats().max_stamina > 0.0);

    // Gloves
    assert!(Voxel::EquipLeatherGloves.is_gloves());
    assert!(Voxel::EquipSilverGloves.is_gloves());

    // Armor defense progression
    let sum_def = |pieces: [Voxel; 5]| -> u16 { pieces.into_iter().map(Voxel::armor_defense).sum() };
    let leather = sum_def([
        Voxel::EquipLeatherHelmet,
        Voxel::EquipLeatherChestplate,
        Voxel::EquipLeatherLeggings,
        Voxel::EquipLeatherBoots,
        Voxel::EquipLeatherGloves,
    ]);
    let copper = sum_def([
        Voxel::EquipCopperHelmet,
        Voxel::EquipCopperChestplate,
        Voxel::EquipCopperLeggings,
        Voxel::EquipCopperBoots,
        Voxel::EquipCopperGloves,
    ]);
    let iron = sum_def([
        Voxel::EquipIronHelmet,
        Voxel::EquipIronChestplate,
        Voxel::EquipIronLeggings,
        Voxel::EquipIronBoots,
        Voxel::EquipIronGloves,
    ]);
    let silver = sum_def([
        Voxel::EquipSilverHelmet,
        Voxel::EquipSilverChestplate,
        Voxel::EquipSilverLeggings,
        Voxel::EquipSilverBoots,
        Voxel::EquipSilverGloves,
    ]);
    assert!(leather < copper && copper < silver && silver < iron);

    // Weapon & tool tier progression (Copper < Iron < Silver)
    let cu_sword = Voxel::ToolCopperSword.melee_stats().unwrap().0;
    let fe_sword = Voxel::ToolIronSword.melee_stats().unwrap().0;
    let ag_sword = Voxel::ToolSilverSword.melee_stats().unwrap().0;
    assert!(cu_sword < fe_sword && fe_sword < ag_sword);

    let cu_pick = Voxel::Granite.tool_speed_multiplier(Some(Voxel::ToolCopperPickaxe));
    let fe_pick = Voxel::Granite.tool_speed_multiplier(Some(Voxel::ToolIronPickaxe));
    assert!(cu_pick < fe_pick);
}
