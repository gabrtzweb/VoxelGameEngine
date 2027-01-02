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
    let max_id = (Voxel::ALL.len() + 3) as u16;
    for id in 0..=max_id {
        let maybe_voxel = Voxel::from_u16(id);
        assert!(
            maybe_voxel.is_some(),
            "Voxel discriminant {id} must be valid"
        );
        assert_eq!(maybe_voxel.unwrap() as u16, id);
    }
    assert_eq!(Voxel::from_u16(max_id + 1), None);
    assert_eq!(Voxel::from_u16(2048), None);

    assert_eq!(Voxel::ALL.len(), 1123);
    for (idx, &voxel) in Voxel::ALL.iter().enumerate() {
        let expected_id = if (idx + 3) < 674 { idx + 3 } else { idx + 4 } as u16;
        assert_eq!(voxel as u16, expected_id);
    }
    assert_eq!(Voxel::ALL[0], Voxel::LiquidAcid);
    assert_eq!(
        Voxel::ALL.last().copied(),
        Some(Voxel::DecoGlassBlack)
    );
    assert_eq!(Voxel::from_u16(1007), Some(Voxel::SpawnCow));
    assert_eq!(Voxel::from_u16(1096), Some(Voxel::SpawnBanshee));
    assert_eq!(Voxel::from_u16(1097), Some(Voxel::OreCoalCluster));
    assert_eq!(Voxel::from_u16(1111), Some(Voxel::OreZincCluster));
    assert_eq!(Voxel::from_u16(1112), Some(Voxel::CrystalAmethystGlintedSolid));
    assert_eq!(
        Voxel::from_u16(1113),
        Some(Voxel::CrystalAquamarineGlintedSolid)
    );
    assert_eq!(Voxel::from_u16(1114), Some(Voxel::CrystalCitrineGlintedSolid));
    assert_eq!(Voxel::from_u16(1115), Some(Voxel::CrystalQuartzGlintedSolid));
    assert_eq!(Voxel::from_u16(1116), Some(Voxel::DecoGlass));
    assert_eq!(Voxel::from_u16(1117), Some(Voxel::DecoGlassTinted));
    assert_eq!(Voxel::from_u16(1124), Some(Voxel::DecoGlassYellow));
    assert_eq!(Voxel::from_u16(1125), Some(Voxel::DecoGlassWhite));
    assert_eq!(Voxel::from_u16(1126), Some(Voxel::DecoGlassBlack));
    assert_eq!(Voxel::from_u16(1127), None);
    for gs in [
        Voxel::CrystalAmethystGlintedSolid,
        Voxel::CrystalAquamarineGlintedSolid,
        Voxel::CrystalCitrineGlintedSolid,
        Voxel::CrystalQuartzGlintedSolid,
    ] {
        assert!(gs.is_crystal_solid_block());
        assert!(gs.is_solid_opaque());
    }
    // Verify walkable OreCluster floor hitboxes for all 3 categories (0=Metal, 1=Chemical, 2=Gem)
    for cat_bits in [0u8, 8u8, 16u8] {
        let (bbox, _) = BlockShape::OreCluster.local_boxes(cat_bits);
        assert!(
            bbox[1].y <= 0.55,
            "OreCluster category orient {cat_bits} must be step-walkable (height {})",
            bbox[1].y
        );
    }
    assert!(Voxel::SpawnCow.is_inventory_only_item());
    assert!(Voxel::SpawnCow.is_mob_spawner());
    assert!(Voxel::SpawnBanshee.is_mob_spawner());
    for cluster in [
        Voxel::OreCoalCluster,
        Voxel::OreSulfurCluster,
        Voxel::OreUraniumCluster,
        Voxel::OreDiamondCluster,
        Voxel::OreEmeraldCluster,
        Voxel::OreJadeCluster,
        Voxel::OreRubyCluster,
        Voxel::OreSapphireCluster,
        Voxel::OreTopazCluster,
        Voxel::OreCopperCluster,
        Voxel::OreGoldCluster,
        Voxel::OreIronCluster,
        Voxel::OreSilverCluster,
        Voxel::OreTungstenCluster,
        Voxel::OreZincCluster,
    ] {
        assert!(cluster.is_ore_cluster());
        assert_eq!(cluster.default_shape(), BlockShape::OreCluster);
        assert!(cluster.is_collidable());
        assert!(!cluster.is_solid_opaque());
    }

    assert_eq!(Voxel::from_u16(989), Some(Voxel::AquaAlgae));
    assert_eq!(Voxel::from_u16(990), Some(Voxel::VegeMossClump));
    assert_eq!(Voxel::from_u16(991), Some(Voxel::VegeLichen));
    assert_eq!(Voxel::from_u16(992), Some(Voxel::VegeIvy));
    assert_eq!(Voxel::from_u16(993), Some(Voxel::AquaPondweed));
    assert_eq!(Voxel::from_u16(994), Some(Voxel::AquaPondweedPlant));
    assert_eq!(Voxel::from_u16(995), Some(Voxel::AquaPondweedMat));
    assert_eq!(Voxel::from_u16(996), Some(Voxel::VegeArcticMossClump));
    assert_eq!(Voxel::from_u16(997), Some(Voxel::VegeArcticMossVines));
    assert_eq!(Voxel::from_u16(998), Some(Voxel::VegeArcticMossSetaeBody));
    assert_eq!(Voxel::from_u16(999), Some(Voxel::VegeArcticMossSetaeTip));
    assert_eq!(Voxel::from_u16(1000), Some(Voxel::VegeDesertBloom));
    assert_eq!(Voxel::from_u16(1001), Some(Voxel::AquaDeadAlgae));
    assert_eq!(Voxel::from_u16(1002), Some(Voxel::FlowerPinkPetals));
    assert_eq!(Voxel::from_u16(1003), Some(Voxel::FlowerWildflowers));
    assert_eq!(Voxel::from_u16(1004), Some(Voxel::FlowerForgetMeNot));
    assert_eq!(Voxel::from_u16(1005), Some(Voxel::FlowerWallRose));
    assert_eq!(Voxel::from_u16(1006), Some(Voxel::FlowerWallWisteria));

    let creative_all = voxel_game_engine::menu::inventory::filtered_creative_blocks(
        voxel_game_engine::menu::inventory::CreativeCategory::All,
        "",
        None,
    );
    for placeable in [
        Voxel::AquaAlgae,
        Voxel::VegeMossClump,
        Voxel::VegeArcticMossClump,
        Voxel::OreCoalCluster,
        Voxel::OreDiamondCluster,
        Voxel::OreZincCluster,
        Voxel::CrystalAmethystGlintedSolid,
        Voxel::CrystalQuartzGlintedSolid,
        Voxel::VegeArcticMossVines,
        Voxel::VegeArcticMossSetaeBody,
        Voxel::VegeDesertBloom,
        Voxel::AquaDeadAlgae,
        Voxel::FlowerPinkPetals,
        Voxel::FlowerWildflowers,
        Voxel::FlowerForgetMeNot,
        Voxel::FlowerWallRose,
        Voxel::FlowerWallWisteria,
        Voxel::VegeLichen,
        Voxel::VegeIvy,
        Voxel::AquaPondweed,
    ] {
        assert!(
            Voxel::ALL.contains(&placeable),
            "{placeable:?} must be present in Voxel::ALL"
        );
        assert!(
            creative_all.contains(&placeable),
            "{placeable:?} must be visible in Creative Inventory"
        );
    }
    assert!(!creative_all.contains(&Voxel::DropArcticMossClump));
    assert!(!creative_all.contains(&Voxel::VegeArcticMossSetaeTip));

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
    assert_eq!(BlockShape::all().len(), 60);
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
fn test_smart_pick_block_creative() {
    use voxel_game_engine::gameplay::interaction::{SelectedVoxel, pick_voxel_creative};
    use voxel_game_engine::player::hotbar::Hotbar;

    let mut hb = Hotbar::default();
    let mut sel = SelectedVoxel(None);
    // Slots 0..4 occupied, active_slot = 1 (occupied), slots 4..9 empty
    hb.slots[0] = Some(Voxel::LoamCoarse);
    hb.counts[0] = 64;
    hb.slots[1] = Some(Voxel::Basalt);
    hb.counts[1] = 64;
    hb.slots[2] = Some(Voxel::Granite);
    hb.counts[2] = 64;
    hb.slots[3] = Some(Voxel::Limestone);
    hb.counts[3] = 64;
    hb.active_slot = 1;

    // 1. Picking new block when active slot is occupied puts it in first empty slot (4) & selects 4
    pick_voxel_creative(&mut hb, &mut sel, Voxel::Marble);
    assert_eq!(hb.active_slot, 4);
    assert_eq!(hb.slots[4], Some(Voxel::Marble));
    assert_eq!(hb.slots[1], Some(Voxel::Basalt)); // preserved!
    assert_eq!(sel.0, Some(Voxel::Marble));

    // 2. Picking already-present block switches active slot to it without duplicating
    hb.active_slot = 6;
    pick_voxel_creative(&mut hb, &mut sel, Voxel::LoamCoarse);
    assert_eq!(hb.active_slot, 0);
    assert_eq!(hb.slots[6], None);
    assert_eq!(sel.0, Some(Voxel::LoamCoarse));

    // 3. Picking new block when active slot is empty puts it directly in active slot
    hb.active_slot = 7;
    pick_voxel_creative(&mut hb, &mut sel, Voxel::Obsidian);
    assert_eq!(hb.active_slot, 7);
    assert_eq!(hb.slots[7], Some(Voxel::Obsidian));
    assert_eq!(sel.0, Some(Voxel::Obsidian));

    // 4. All 9 slots full -> replaces active slot
    for i in 0..9 {
        hb.slots[i] = Some(Voxel::Basalt);
        hb.counts[i] = 64;
    }
    hb.active_slot = 3;
    pick_voxel_creative(&mut hb, &mut sel, Voxel::Andesite);
    assert_eq!(hb.active_slot, 3);
    assert_eq!(hb.slots[3], Some(Voxel::Andesite));
    assert_eq!(sel.0, Some(Voxel::Andesite));
}

#[test]
fn test_voxel_box_overlaps_player() {
    use voxel_game_engine::gameplay::interaction::edit::voxel_box_overlaps_player;

    let p_min = Vec3::new(0.2, 14.0, 0.2);
    let p_max = Vec3::new(0.8, 15.8, 0.8);
    // Placing full block inside feet/legs voxel -> blocked!
    assert!(voxel_box_overlaps_player(
        IVec3::new(0, 14, 0),
        BlockShape::Full,
        0,
        p_min,
        p_max
    ));
    // Placing full block flush below feet (y=13..14) -> allowed!
    assert!(!voxel_box_overlaps_player(
        IVec3::new(0, 13, 0),
        BlockShape::Full,
        0,
        p_min,
        p_max
    ));
    // After jumping clear (y=15.05..16.85) -> placing at y=14 is allowed!
    assert!(!voxel_box_overlaps_player(
        IVec3::new(0, 14, 0),
        BlockShape::Full,
        0,
        Vec3::new(0.2, 15.05, 0.2),
        Vec3::new(0.8, 16.85, 0.8)
    ));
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
    let sum_def =
        |pieces: [Voxel; 5]| -> u16 { pieces.into_iter().map(Voxel::armor_defense).sum() };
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

#[test]
fn test_phase19b_durability_progression_and_wear() {
    // Weapon/tool max durability progression: Wooden < Copper < Silver < Iron
    let wd = Voxel::ToolWoodenSword.max_durability().unwrap();
    let cu = Voxel::ToolCopperSword.max_durability().unwrap();
    let ag = Voxel::ToolSilverSword.max_durability().unwrap();
    let fe = Voxel::ToolIronSword.max_durability().unwrap();
    assert!(wd < cu && cu < ag && ag < fe);

    // Armor chestplate durability progression: Leather < Copper < Silver < Iron
    let lc = Voxel::EquipLeatherChestplate.max_durability().unwrap();
    let cc = Voxel::EquipCopperChestplate.max_durability().unwrap();
    let sc = Voxel::EquipSilverChestplate.max_durability().unwrap();
    let fc = Voxel::EquipIronChestplate.max_durability().unwrap();
    assert!(lc < cc && cc < sc && sc < fc);

    // Cloaks have durability; blocks/rings/necklaces do not
    assert!(Voxel::EquipCloakWoven.max_durability().is_some());
    assert!(
        Voxel::EquipCloakFur.max_durability().unwrap()
            > Voxel::EquipCloakWoven.max_durability().unwrap()
    );
    assert!(Voxel::Grass.max_durability().is_none());
    assert!(Voxel::EquipRingRuby.max_durability().is_none());
    assert!(Voxel::EquipNecklaceDiamond.max_durability().is_none());

    // Hotbar active tool wear & breakage
    let mut hb = voxel_game_engine::player::hotbar::Hotbar::default();
    hb.slots[0] = Some(Voxel::ToolWoodenSword);
    hb.counts[0] = 1;
    hb.durabilities[0] = None;
    hb.active_slot = 0;
    assert_eq!(hb.damage_active_tool(10), None);
    assert_eq!(hb.durabilities[0], Some(wd - 10));
    assert_eq!(hb.damage_active_tool(wd), Some(Voxel::ToolWoodenSword));
    assert_eq!(hb.slots[0], None);
    assert_eq!(hb.counts[0], 0);
    assert_eq!(hb.durabilities[0], None);

    // Equipped armor/gloves/cloak wear & auto-unequip
    let mut inv = voxel_game_engine::player::PlayerInventory::default();
    inv.helmet_slot = Some(Voxel::EquipLeatherHelmet);
    inv.gloves_slot = Some(Voxel::EquipLeatherGloves);
    inv.gloves_count = 1;
    inv.gloves_durability = Some(2);
    inv.cloak_slot = Some(Voxel::EquipCloakWoven);
    inv.cloak_count = 1;
    let broken = inv.damage_equipped_armor(3);
    assert_eq!(broken, vec![Voxel::EquipLeatherGloves]);
    assert!(inv.gloves_slot.is_none());
    assert_eq!(inv.gloves_count, 0);
    assert_eq!(
        inv.helmet_durability,
        Some(Voxel::EquipLeatherHelmet.max_durability().unwrap() - 3)
    );
    assert_eq!(
        inv.cloak_durability,
        Some(Voxel::EquipCloakWoven.max_durability().unwrap() - 3)
    );
}

#[test]
fn test_phase19_consumables_polish() {
    use voxel_game_engine::gameplay::consumables::{ConsumableBuff, consumable_spec};

    // Whole coconut must NOT be edible; only open coconut is edible (hunger + thirst)
    assert!(consumable_spec(Voxel::DropCoconut).is_none());
    let open_coco =
        consumable_spec(Voxel::FoodCoconutOpen).expect("FoodCoconutOpen must be edible");
    assert!(open_coco.hunger > 0.0 && open_coco.thirst > 0.0);

    // Every food_* voxel except the empty canteen must have a consumable spec and positive duration
    for v in Voxel::ALL {
        if v.id().starts_with("food_") && v != Voxel::FoodDrinkWaterCanteenEmpty {
            let spec =
                consumable_spec(v).unwrap_or_else(|| panic!("{v:?} missing consumable_spec"));
            assert!(
                spec.consume_secs > 0.0,
                "{v:?} must have positive consume_secs"
            );
        }
    }

    // Cheese wheel is intentionally slow/wasteful compared to slicing
    let wheel = consumable_spec(Voxel::FoodCheeseWheel).unwrap();
    let slice = consumable_spec(Voxel::FoodCheeseSlice).unwrap();
    assert!(wheel.consume_secs > slice.consume_secs * 2.0);

    // Milk jar returns CraftGlassJar
    assert_eq!(
        consumable_spec(Voxel::FoodDrinkMilkJar)
            .unwrap()
            .return_container,
        Some(Voxel::CraftGlassJar)
    );

    // Mana food buffs
    for v in [
        Voxel::FoodLemon,
        Voxel::FoodPear,
        Voxel::FoodDrinkLemonJuice,
        Voxel::FoodDrinkPearJuice,
        Voxel::FoodChocolateBar,
    ] {
        let buff = consumable_spec(v).unwrap().buff;
        assert!(
            matches!(
                buff,
                ConsumableBuff::MaxMana(_) | ConsumableBuff::ManaRegen(_)
            ),
            "{v:?} expected Mana buff, got {buff:?}"
        );
    }

    // Raw meats and raw fish apply Poisoned
    for v in [
        Voxel::FoodBeefRaw,
        Voxel::FoodChickenRaw,
        Voxel::FoodCodRaw,
        Voxel::FoodFishFilletRaw,
    ] {
        assert_eq!(
            consumable_spec(v).unwrap().buff,
            ConsumableBuff::Poisoned,
            "{v:?} must apply Poisoned"
        );
    }
}
