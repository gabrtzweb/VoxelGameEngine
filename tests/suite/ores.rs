use voxel_game_engine::{
    generation::{biome::BiomeType, strata::StrataGenerator},
    world::Voxel,
};

#[test]
fn test_subterranean_strata_depths() {
    let strata = StrataGenerator::default();
    let config = BiomeType::AlpinePeaks.config();

    // Bedrock floor strictly Mantle at -254
    let mantle_block = strata.solid_voxel_at(0, -254, 0, 100, &config, 12345);
    assert_eq!(mantle_block, Voxel::Mantle);

    // Deep crust at -150 should be Slate or Gabbro
    let deep_block = strata.solid_voxel_at(0, -150, 0, 100, &config, 12345);
    assert!(
        matches!(deep_block, Voxel::Gabbro | Voxel::Marble),
        "Expected deep crust rock (Gabbro/Marble), got {:?}",
        deep_block
    );

    // Middle crust at -70 should be Dolomite, Andesite, Limestone, Argillite, or Granite/Marble pocket
    let mid_block = strata.solid_voxel_at(0, -70, 0, 100, &config, 12345);
    assert!(
        matches!(
            mid_block,
            Voxel::Andesite
                | Voxel::Limestone
                | Voxel::Argillite
                | Voxel::Granite
                | Voxel::Marble
        ),
        "Expected middle crust rock, got {:?}",
        mid_block
    );
}

#[test]
fn test_surface_crust_mother_rocks() {
    let strata = StrataGenerator::default();

    // 1. Tundra (Permafrost subsoil -> must yield Andesite mother rock in 4-8 block surface crust)
    let tundra = BiomeType::Tundra.config();
    let tundra_crust = strata.solid_voxel_at(0, 50, 0, 6, &tundra, 12345);
    assert_eq!(
        tundra_crust,
        Voxel::Andesite,
        "Tundra permafrost surface crust must yield Andesite, got {:?}",
        tundra_crust
    );

    // 1b. Taiga (Silt subsoil -> must yield Limestone mother rock in 4-8 block surface crust)
    let taiga = BiomeType::Taiga.config();
    let taiga_crust = strata.solid_voxel_at(0, 50, 0, 6, &taiga, 12345);
    assert_eq!(
        taiga_crust,
        Voxel::Limestone,
        "Taiga silt surface crust must yield Limestone, got {:?}",
        taiga_crust
    );

    // 2. Loam soil -> Granite mother rock
    let plains = BiomeType::HighlandPlateau.config();
    let plains_crust = strata.solid_voxel_at(0, 50, 0, 6, &plains, 12345);
    assert_eq!(
        plains_crust,
        Voxel::Granite,
        "Plains loam surface crust must yield Granite, got {:?}",
        plains_crust
    );

    // 3. Rainforest (Laterite soil -> Basalt mother rock)
    let rainforest = BiomeType::Rainforest.config();
    let rainforest_crust = strata.solid_voxel_at(0, 50, 0, 6, &rainforest, 12345);
    assert_eq!(
        rainforest_crust,
        Voxel::Basalt,
        "Rainforest laterite surface crust must yield Basalt, got {:?}",
        rainforest_crust
    );

    // 4. MangroveSwamp (Peat subsoil -> Argillite mother rock below subsoil depth)
    let swamp = BiomeType::MangroveSwamp.config();
    let swamp_crust = strata.solid_voxel_at(0, 50, 0, swamp.subsoil_depth + 2, &swamp, 12345);
    assert_eq!(
        swamp_crust,
        Voxel::Argillite,
        "MangroveSwamp peat surface crust must yield Argillite, got {:?}",
        swamp_crust
    );
}

#[test]
fn test_crossmesh_marine_flora() {
    assert!(Voxel::RedAlgae.is_cross_billboard());
    assert!(Voxel::Seaweed.is_cross_billboard());
    assert!(Voxel::Sargassum.is_cross_billboard());
}

#[test]
fn test_lava_basin_generation_and_opaque_fluid_properties() {
    use voxel_game_engine::meshing::greedy::should_render_face;

    // 1. Fluid opacity classification
    assert!(Voxel::LiquidLava.is_fluid_opaque());
    assert!(Voxel::LiquidCoreMagma.is_fluid_opaque());
    assert!(Voxel::LiquidTar.is_fluid_opaque());
    assert!(!Voxel::LiquidLava.is_fluid_transparent());
    assert!(Voxel::LiquidWater.is_fluid_transparent());
    assert!(Voxel::LiquidSpringWater.is_fluid_transparent());

    // 2. Fluid face culling: solid rock adjacent to all fluids (including opaque lava)
    // still renders its face because Smooth Flow lowers fluid surfaces by 0.10m, exposing the rim.
    assert!(should_render_face(Voxel::Granite, Voxel::LiquidLava));
    // Solid rock beneath transparent water renders its face as well
    assert!(should_render_face(Voxel::Granite, Voxel::LiquidWater));

    // 3. Submerged rubble / pebble face culling: water does not render an artificial face against rubble
    assert!(!should_render_face(Voxel::LiquidWater, Voxel::BasaltRubble));
    assert!(!should_render_face(
        Voxel::LiquidWater,
        Voxel::GraniteRubble
    ));
    assert!(!should_render_face(
        Voxel::LiquidWater,
        Voxel::FlintstonePebble
    ));
    assert!(Voxel::BasaltRubble.is_rubble());
    assert!(Voxel::BasaltRubble.has_custom_mesh());
}
