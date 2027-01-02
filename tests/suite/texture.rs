use bevy::prelude::*;
use voxel_game_engine::{
    meshing::{
        VoxelTextureRegistry,
        greedy::FaceDirection,
        textures::{FaceTextureInfo, build_voxel_texture_array},
    },
    world::Voxel,
};

#[test]
fn test_build_array() {
    let (img, _reg) = build_voxel_texture_array();
    let depth = img.texture_descriptor.size.depth_or_array_layers;
    let data_len = img.data.as_ref().map_or(0, |d| d.len());
    println!("TOTAL LAYERS: {}", depth);
    println!("DATA LEN: {}", data_len);
    println!("EXPECTED DATA LEN: {}", depth as usize * 16 * 16 * 4);
    assert!(
        depth <= 2048,
        "Texture array depth must be <= 2048 to fit GPU limits, got {}",
        depth
    );
}

#[test]
fn test_hybrid_pbr_presets_and_assets() {
    use voxel_game_engine::meshing::textures::{
        build_voxel_texture_array_with_pbr, classify_pbr_preset,
    };

    let leaves = classify_pbr_preset("tree_oak_leaves");
    let wood = classify_pbr_preset("tree_oak_planks");
    let metal = classify_pbr_preset("ore_metal_gold_raw");
    let crystal = classify_pbr_preset("crystal_solid_amethyst");
    let ice = classify_pbr_preset("liquid_frost_ice");
    let glass = classify_pbr_preset("deco_glass");
    let lamp = classify_pbr_preset("deco_lamp_warm_on");
    let pearl = classify_pbr_preset("organic_pearl");
    let snow = classify_pbr_preset("soil_snow");

    assert!(leaves[0] > 220 && leaves[1] == 0, "Leaves must stay matte");
    assert!(wood[0] > 190 && wood[2] > 100, "Wood must be matte with grain bump");
    assert!(metal[1] > 150 && metal[0] < 90, "Gold ore must be metallic and glossy");
    assert!(crystal[0] < 60 && crystal[3] > 200, "Crystal must be smooth and shiny");
    assert!(ice[0] < 50 && ice[3] > 200, "Ice must be smooth and shiny");
    assert!(glass[0] < 40 && glass[3] > 220, "Glass must be smooth and reflective");
    assert!(lamp[0] < 40 && lamp[3] > 220, "Lamp glass must be smooth and reflective");
    assert!(pearl[0] < 60 && pearl[3] > 210, "Pearl must be lustrous and smooth");
    assert!(snow[0] < 140 && snow[3] > 70, "Snow must have subtle frost sparkle");

    let (img, reg, pbr) = build_voxel_texture_array_with_pbr();
    assert!(
        img.texture_descriptor.size.depth_or_array_layers <= 2048,
        "Texture array depth must stay <= 2048"
    );
    assert_eq!(
        voxel_game_engine::meshing::textures::CONNECTED_GLASS_VOXELS.len(),
        11
    );
    assert!(
        voxel_game_engine::meshing::textures::CONNECTED_GLASS_VOXELS
            .iter()
            .all(|&v| reg.get_connected_glass(v).is_some()),
        "All 11 connected glass 5-tile CTM sets must be loaded"
    );
    assert_eq!(pbr.material_lut.texture_descriptor.size.width, 2048);
    assert_eq!(pbr.material_lut.texture_descriptor.size.height, 2);
    assert!(
        pbr.normal_array.texture_descriptor.size.depth_or_array_layers >= 2,
        "Normal array must have at least 2 layers"
    );
    assert!(
        pbr.spec_array.texture_descriptor.size.depth_or_array_layers >= 2,
        "Spec array must have at least 2 layers"
    );
}

#[test]
fn test_oriented_pillar_textures() {
    let mut registry = VoxelTextureRegistry::default();
    let side = FaceTextureInfo {
        start_layer: 10,
        variant_count: 1,
        frame_count: 1,
    };
    let top = FaceTextureInfo {
        start_layer: 20,
        variant_count: 1,
        frame_count: 1,
    };
    let bottom = FaceTextureInfo {
        start_layer: 21,
        variant_count: 1,
        frame_count: 1,
    };

    registry.register_multi_face(Voxel::OakLog, side, top, bottom);

    // Axis Y (orientation 0): Top/Bottom get caps, lateral get side
    assert_eq!(
        registry
            .get_face_texture_info_oriented(Voxel::OakLog, IVec3::ZERO, FaceDirection::PositiveY, 0)
            .0,
        20
    );
    assert_eq!(
        registry
            .get_face_texture_info_oriented(Voxel::OakLog, IVec3::ZERO, FaceDirection::NegativeY, 0)
            .0,
        21
    );
    assert_eq!(
        registry
            .get_face_texture_info_oriented(Voxel::OakLog, IVec3::ZERO, FaceDirection::PositiveX, 0)
            .0,
        10
    );
    assert_eq!(
        registry
            .get_face_texture_info_oriented(Voxel::OakLog, IVec3::ZERO, FaceDirection::PositiveZ, 0)
            .0,
        10
    );

    // Axis X (orientation 1): PositiveX/NegativeX get caps, Y/Z get side
    assert_eq!(
        registry
            .get_face_texture_info_oriented(Voxel::OakLog, IVec3::ZERO, FaceDirection::PositiveX, 1)
            .0,
        20
    );
    assert_eq!(
        registry
            .get_face_texture_info_oriented(Voxel::OakLog, IVec3::ZERO, FaceDirection::NegativeX, 1)
            .0,
        21
    );
    assert_eq!(
        registry
            .get_face_texture_info_oriented(Voxel::OakLog, IVec3::ZERO, FaceDirection::PositiveY, 1)
            .0,
        10
    );
    assert_eq!(
        registry
            .get_face_texture_info_oriented(Voxel::OakLog, IVec3::ZERO, FaceDirection::NegativeY, 1)
            .0,
        10
    );
    assert_eq!(
        registry
            .get_face_texture_info_oriented(Voxel::OakLog, IVec3::ZERO, FaceDirection::PositiveZ, 1)
            .0,
        10
    );

    // Axis Z (orientation 2): PositiveZ/NegativeZ get caps, X/Y get side
    assert_eq!(
        registry
            .get_face_texture_info_oriented(Voxel::OakLog, IVec3::ZERO, FaceDirection::PositiveZ, 2)
            .0,
        20
    );
    assert_eq!(
        registry
            .get_face_texture_info_oriented(Voxel::OakLog, IVec3::ZERO, FaceDirection::NegativeZ, 2)
            .0,
        21
    );
    assert_eq!(
        registry
            .get_face_texture_info_oriented(Voxel::OakLog, IVec3::ZERO, FaceDirection::PositiveX, 2)
            .0,
        10
    );
    assert_eq!(
        registry
            .get_face_texture_info_oriented(Voxel::OakLog, IVec3::ZERO, FaceDirection::NegativeX, 2)
            .0,
        10
    );
    assert_eq!(
        registry
            .get_face_texture_info_oriented(Voxel::OakLog, IVec3::ZERO, FaceDirection::PositiveY, 2)
            .0,
        10
    );
}

#[test]
fn test_pillar_and_leaves_textures_and_tinting() {
    // 1. Pillar blocks must have distinct bark/side textures, never top rings on sides!
    assert_eq!(Voxel::OakLog.side_texture_name(), Some("tree_oak_bark"));
    assert_eq!(Voxel::OakLog.top_texture_name(), Some("tree_oak_log"));
    assert_eq!(
        Voxel::BoneBlock.side_texture_name(),
        Some("organic_bone_side")
    );
    assert_eq!(
        Voxel::BoneBlock.top_texture_name(),
        Some("organic_bone_top")
    );
    assert_eq!(
        Voxel::WildBambooStalk.texture_name(),
        Some("wild_bamboo_stalk")
    );

    // 2. Dead leaves, seasonal maple leaves, cherry, and aspen must NOT be tinted!
    assert!(!Voxel::OakLeavesDead.is_tinted());
    assert!(!Voxel::BirchLeavesDead.is_tinted());
    assert!(!Voxel::PineLeavesDead.is_tinted());
    assert!(!Voxel::MapleLeavesOrange.is_tinted());
    assert!(!Voxel::MapleLeavesRed.is_tinted());
    assert!(!Voxel::MapleLeavesYellow.is_tinted());
    assert!(!Voxel::MapleLeavesDead.is_tinted());
    assert!(!Voxel::CherryLeaves.is_tinted());
    assert!(!Voxel::CherryLeaves.is_tinted());

    // 3. Living grayscale canopy species MUST be tinted
    assert!(Voxel::OakLeaves.is_tinted());
    assert!(Voxel::BirchLeaves.is_tinted());
    assert!(Voxel::PalmLeaves.is_tinted());
    assert!(Voxel::AcaciaLeaves.is_tinted());
}

#[test]
fn test_build_mask_texture_array() {
    use voxel_game_engine::meshing::textures::build_mask_texture_array;
    let img = build_mask_texture_array();
    let depth = img.texture_descriptor.size.depth_or_array_layers;
    assert_eq!(
        depth, 119,
        "Mask texture array must have 119 layers (7 categories x 17 masks)"
    );
    assert_eq!(img.texture_descriptor.size.width, 16);
    assert_eq!(img.texture_descriptor.size.height, 16);
}

#[test]
fn test_connected_textures_priority_and_transition() {
    use voxel_game_engine::{
        meshing::{greedy::compute_block_transition, textures::build_voxel_texture_array},
        world::{Chunk, VoxelWorld},
    };

    // 1. Verify priority levels:
    // Snow(10) > Grass(9) > Path(8) > Dirt(7) > Gravel(6) > SandCommon(5) > OtherSands(4) > Clay(3) > Rock(2) > Wood(1) > None(0)
    assert_eq!(Voxel::Snow.transition_priority(), 10);
    assert_eq!(Voxel::Grass.transition_priority(), 9);
    assert_eq!(Voxel::LoamDirt.transition_priority(), 7);
    assert_eq!(Voxel::GravelSandy.transition_priority(), 6);
    assert_eq!(Voxel::SandCommon.transition_priority(), 5);
    assert_eq!(Voxel::SandDune.transition_priority(), 4);
    assert_eq!(Voxel::ClayBluish.transition_priority(), 3);
    assert_eq!(Voxel::Granite.transition_priority(), 2);
    assert_eq!(Voxel::OakPlanks.transition_priority(), 1);
    assert_eq!(Voxel::LiquidWater.transition_priority(), 0);
    assert_eq!(Voxel::Air.transition_priority(), 0);

    // 2. Setup a test world: Sand with Grass neighbor
    let mut world = VoxelWorld::default();
    let mut chunk = Chunk::new();

    // Center sand block at (5, 5, 5)
    chunk.set(5, 5, 5, Voxel::SandCommon);

    // North neighbor at (5, 5, 4) is Grass (priority 5 > sand 3)
    chunk.set(5, 5, 4, Voxel::Grass);

    world.insert_chunk(IVec3::ZERO, chunk);
    world.insert_chunk(IVec3::new(1, 0, 0), Chunk::new());

    let (_, reg) = build_voxel_texture_array();
    use voxel_game_engine::meshing::greedy::FaceDirection;

    let (ov_layer, mask_idx, packed_tint) = compute_block_transition(
        &world,
        IVec3::new(5, 5, 5),
        Voxel::SandCommon,
        FaceDirection::PositiveY,
        &reg,
    );

    // North only: bitmask 1 -> mask file 15 -> mask index 16
    assert_eq!(
        mask_idx, 16,
        "North neighbor must map to mask index 16 (mask 15)"
    );
    assert!(ov_layer > 0);
    assert!(
        packed_tint > 0,
        "Grass overlay must carry packed biome grass tint"
    );

    // 3. Snow next to Grass: Snow (10) must spill onto Grass (9)
    world.set_voxel(IVec3::new(6, 5, 4), Voxel::Snow);
    let (snow_ov, grass_snow_mask, snow_tint) = compute_block_transition(
        &world,
        IVec3::new(5, 5, 4),
        Voxel::Grass,
        FaceDirection::PositiveY,
        &reg,
    );
    assert!(
        (52..=68).contains(&grass_snow_mask),
        "Snow mask must be in snow category (52..=68)"
    );
    assert_eq!(
        snow_ov, 0,
        "Snow is pre-colored in mask, does not sample voxel texture"
    );
    assert_eq!(snow_tint, 0);

    // 4. Priority hierarchy: Gravel (6) > SandCommon (5) > SandDune (4) > ClayBlue (3) > Granite (2)
    world.set_voxel(IVec3::new(5, 5, 6), Voxel::GravelSandy);
    world.set_voxel(IVec3::new(5, 5, 7), Voxel::SandCommon);
    let (_, sand_mask, _) = compute_block_transition(
        &world,
        IVec3::new(5, 5, 7),
        Voxel::SandCommon,
        FaceDirection::PositiveY,
        &reg,
    );
    assert!(
        (18..=34).contains(&sand_mask),
        "Gravel (6) must spill onto SandCommon (5)"
    );

    world.set_voxel(IVec3::new(5, 5, 8), Voxel::SandDune);
    let (_, dune_mask, _) = compute_block_transition(
        &world,
        IVec3::new(5, 5, 8),
        Voxel::SandDune,
        FaceDirection::PositiveY,
        &reg,
    );
    assert!(
        (18..=34).contains(&dune_mask),
        "SandCommon (5) must spill onto SandDune (4)"
    );

    world.set_voxel(IVec3::new(5, 5, 9), Voxel::ClayBluish);
    let (_, clay_mask, _) = compute_block_transition(
        &world,
        IVec3::new(5, 5, 9),
        Voxel::ClayBluish,
        FaceDirection::PositiveY,
        &reg,
    );
    assert!(
        (18..=34).contains(&clay_mask),
        "SandDune (4) must spill onto ClayBluish (3)"
    );

    // 5. Rocks use GenericRock mask category (35..=51)
    world.set_voxel(IVec3::new(5, 5, 10), Voxel::CobbledGranite);
    world.set_voxel(IVec3::new(5, 5, 11), Voxel::OakPlanks);
    let (rock_ov, wood_rock_mask, _) = compute_block_transition(
        &world,
        IVec3::new(5, 5, 11),
        Voxel::OakPlanks,
        FaceDirection::PositiveY,
        &reg,
    );
    assert!(
        (35..=51).contains(&wood_rock_mask),
        "Cobbled rock must use GenericRock mask category (35..=51)"
    );
    assert!(rock_ov > 0, "Cobbled rock receives rock texture via code");

    // 6. Lateral wall transitions (e.g. PositiveX face on a vertical cave wall)
    world.set_voxel(IVec3::new(10, 5, 5), Voxel::Granite);
    world.set_voxel(IVec3::new(10, 6, 5), Voxel::CobbledGranite); // Block above (+Y) on the wall
    let (lat_ov, lat_mask, _) = compute_block_transition(
        &world,
        IVec3::new(10, 5, 5),
        Voxel::Granite,
        FaceDirection::PositiveX,
        &reg,
    );
    assert!(
        (35..=51).contains(&lat_mask),
        "CobbledGranite must spill onto Granite on lateral wall"
    );
    assert!(lat_ov > 0, "Overlay texture for lateral face must be valid");

    // Sand on wall next to Granite: Sand (5) spills over Granite (2)
    world.set_voxel(IVec3::new(10, 5, 6), Voxel::SandCommon);
    let (sand_lat_ov, sand_lat_mask, _) = compute_block_transition(
        &world,
        IVec3::new(10, 5, 5),
        Voxel::Granite,
        FaceDirection::PositiveX,
        &reg,
    );
    assert!(
        (18..=34).contains(&sand_lat_mask),
        "SandCommon must spill onto Granite on lateral wall"
    );
    assert!(sand_lat_ov > 0);

    // 7. Rock blocks participate in connected textures with rock mask category
    assert_eq!(Voxel::Limestone.transition_priority(), 2);
    assert_eq!(Voxel::Karst.transition_priority(), 2);

    // 8. Full 6-sided Grass block above raw dirt spills onto the vertical dirt face below it
    world.set_voxel(IVec3::new(26, 5, 5), Voxel::LoamDirt);
    world.set_voxel(IVec3::new(26, 6, 5), Voxel::Grass);
    let (_, grass_wall_mask, _) = compute_block_transition(
        &world,
        IVec3::new(26, 5, 5),
        Voxel::LoamDirt,
        FaceDirection::PositiveX,
        &reg,
    );
    assert!(
        (1..=17).contains(&grass_wall_mask),
        "Full 6-sided Grass above LoamDirt on vertical wall must spill grass onto LoamDirt"
    );

    // 9. Floor corner transition on vertical walls:
    // When a wall block touches a floor transition (Sand) at Down, and meets a different solid rock at Right,
    // it includes the corner bit so the floor transition curves up into the corner (Mask 3: Bottom + Right).
    world.set_voxel(IVec3::new(30, 5, 5), Voxel::Granite);
    world.set_voxel(IVec3::new(30, 4, 5), Voxel::SandCommon); // Floor (Down) is Sand
    world.set_voxel(IVec3::new(30, 5, 6), Voxel::Basalt); // Right is Basalt
    let (_, corner_mask, _) = compute_block_transition(
        &world,
        IVec3::new(30, 5, 5),
        Voxel::Granite,
        FaceDirection::PositiveX,
        &reg,
    );
    // Mask 3 is in sand category (18..=34). Specifically: category.base_layer() + 3 + 1 = 17 + 3 + 1 = 21
    assert_eq!(
        corner_mask, 21,
        "Floor transition on wall must curve into the corner (Mask 3 = index 21) when meeting a different solid block"
    );
}

#[test]
fn test_slab_and_stair_connected_textures() {
    use voxel_game_engine::{
        meshing::{greedy::ChunkMesher, textures::build_voxel_texture_array},
        world::{BlockShape, Chunk, VoxelWorld},
    };

    let mut world = VoxelWorld::default();
    let mut chunk = Chunk::new();

    // Place a Sand slab at (5, 5, 5)
    chunk.set(5, 5, 5, Voxel::SandCommon);
    chunk.set_shape(5, 5, 5, BlockShape::Slab, 0);

    // Place a Grass block to the North at (5, 5, 4)
    chunk.set(5, 5, 4, Voxel::Grass);

    // Place a Granite stair at (8, 5, 5) with a Grass block to North
    chunk.set(8, 5, 5, Voxel::Granite);
    chunk.set_shape(8, 5, 5, BlockShape::Stair, 0);
    chunk.set(8, 5, 4, Voxel::Grass);

    world.insert_chunk(IVec3::ZERO, chunk);
    world.insert_chunk(IVec3::new(1, 0, 0), Chunk::new());

    let (_, reg) = build_voxel_texture_array();
    let meshes = ChunkMesher::build_meshes(&world, IVec3::ZERO, &reg);
    let opaque_mesh = meshes.opaque.expect("Opaque mesh must be present");

    // Verify that vertices in the opaque mesh contain connected-texture mask metadata
    use bevy::render::mesh::VertexAttributeValues;
    let uv_b_attr = opaque_mesh
        .attribute(bevy::prelude::Mesh::ATTRIBUTE_UV_1)
        .unwrap();
    let VertexAttributeValues::Float32x2(uv_bs) = uv_b_attr else {
        panic!("UV_1 must be Float32x2");
    };

    let color_attr = opaque_mesh
        .attribute(bevy::prelude::Mesh::ATTRIBUTE_COLOR)
        .unwrap();
    let VertexAttributeValues::Float32x4(colors) = color_attr else {
        panic!("COLOR must be Float32x4");
    };

    // At least one vertex must have a mask applied (uv_b.y >= 16.0) and negative packed alpha (color.a < -0.5)
    let found_mask_face = uv_bs
        .iter()
        .zip(colors.iter())
        .any(|(uv_b, color)| uv_b[1] >= 16.0 && color[3] < -0.5);

    assert!(
        found_mask_face,
        "Slab / Stair top faces connecting to higher priority neighbor must have connected-texture mask vertices"
    );
}
