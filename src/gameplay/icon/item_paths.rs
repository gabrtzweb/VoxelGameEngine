use crate::world::Voxel;

pub fn voxel_item_texture_path(voxel: Voxel) -> Option<&'static str> {
    match voxel {
        Voxel::AlgaeBullwhip | Voxel::AlgaeBullwhipPlant | Voxel::DropAquaAlgaeBullwhip => {
            Some("assets/textures/items/item_aqua_algae_bullwhip.png")
        }
        Voxel::AlgaeDelesseria | Voxel::AlgaeDelesseriaPlant | Voxel::DropAquaAlgaeDelesseria => {
            Some("assets/textures/items/item_aqua_algae_delesseria.png")
        }
        Voxel::AlgaeKelp | Voxel::AlgaeKelpPlant | Voxel::DropAquaAlgaeKelp => {
            Some("assets/textures/items/item_aqua_algae_kelp.png")
        }
        Voxel::AlgaeSargassum | Voxel::AlgaeSargassumPlant | Voxel::DropAquaAlgaeSargassum => {
            Some("assets/textures/items/item_aqua_algae_sargassum.png")
        }
        Voxel::AquaAlgae => Some("assets/textures/items/item_algae.png"),
        Voxel::AquaPondweed | Voxel::AquaPondweedPlant | Voxel::AquaPondweedMat => {
            Some("assets/textures/items/item_pondweed.png")
        }
        Voxel::VegeIvy => Some("assets/textures/items/item_ivy.png"),
        Voxel::VegeLichen => Some("assets/textures/items/item_lichen.png"),
        Voxel::VegeMossClump | Voxel::DropMossClump => {
            Some("assets/textures/items/item_moss_clump.png")
        }
        Voxel::VegeArcticMossClump | Voxel::DropArcticMossClump => {
            Some("assets/textures/items/item_arctic_moss_clump.png")
        }
        Voxel::VegeMossVines => Some("assets/textures/items/item_moss_vines.png"),
        Voxel::VegeArcticMossVines => Some("assets/textures/items/item_arctic_moss_vines.png"),
        Voxel::AquaDeadAlgae => Some("assets/textures/items/item_dead_algae.png"),
        Voxel::AndesitePebble => Some("assets/textures/items/item_pebble_andesite.png"),
        Voxel::AndesiteRubble => Some("assets/textures/items/item_rubble_andesite.png"),
        Voxel::AndesiteSpike => Some("assets/textures/items/item_spike_andesite.png"),
        Voxel::ArgillitePebble => Some("assets/textures/items/item_pebble_argillite.png"),
        Voxel::ArgilliteRubble => Some("assets/textures/items/item_rubble_argillite.png"),
        Voxel::ArgilliteSpike => Some("assets/textures/items/item_spike_argillite.png"),
        Voxel::BasaltPebble => Some("assets/textures/items/item_pebble_basalt.png"),
        Voxel::BasaltRubble => Some("assets/textures/items/item_rubble_basalt.png"),
        Voxel::BasaltSpike => Some("assets/textures/items/item_spike_basalt.png"),
        Voxel::Campfire => Some("assets/textures/items/item_campfire.png"),
        Voxel::CampfireUnlit => Some("assets/textures/items/item_campfire.png"),
        Voxel::Candle => Some("assets/textures/items/item_candle.png"),
        Voxel::CandleHolder => Some("assets/textures/items/item_candle_holder.png"),
        Voxel::CandleHolderLit => Some("assets/textures/items/item_candle_holder.png"),
        Voxel::CandleLit => Some("assets/textures/items/item_candle.png"),
        Voxel::CeramicPot => Some("assets/textures/items/item_ceramic_pot.png"),
        Voxel::FlowerPot => Some("assets/textures/items/item_flower_pot.png"),
        Voxel::FlowerPotLarge => Some("assets/textures/items/item_flower_pot_large.png"),
        Voxel::AquaSeaShells => Some("assets/textures/items/item_sea_shells.png"),
        Voxel::AquaBarnacles => Some("assets/textures/items/item_barnacles.png"),
        Voxel::AquaSeaUrchin => Some("assets/textures/items/item_sea_urchin.png"),
        Voxel::AquaSeaPickle => Some("assets/textures/items/item_sea_pickle.png"),
        Voxel::AquaConferva => Some("assets/textures/items/item_conferva.png"),
        Voxel::AquaSeaWhipBody | Voxel::AquaSeaWhipTip => {
            Some("assets/textures/items/item_sea_whip.png")
        }
        Voxel::VegeAloe => Some("assets/textures/items/item_aloe.png"),
        Voxel::FlowerMothOrchid => Some("assets/textures/items/item_moth_orchid.png"),
        Voxel::FlowerPinkPetals => Some("assets/textures/items/item_pink_petals.png"),
        Voxel::FlowerWildflowers => Some("assets/textures/items/item_wildflowers.png"),
        Voxel::FlowerForgetMeNot => Some("assets/textures/items/item_forget_me_not.png"),
        Voxel::FlowerWallRose => Some("assets/textures/items/item_wall_rose.png"),
        Voxel::FlowerWallWisteria => Some("assets/textures/items/item_wall_wisteria.png"),
        Voxel::FlowerPoppy => Some("assets/textures/blocks/flower_poppy.png"),
        Voxel::FlowerBegoniaBody | Voxel::FlowerBegoniaTip => {
            Some("assets/textures/blocks/flower_begonia_tip.png")
        }
        Voxel::FlowerFireweedBody | Voxel::FlowerFireweedTip => {
            Some("assets/textures/blocks/flower_fireweed_tip.png")
        }
        Voxel::FlowerGardeniaBody | Voxel::FlowerGardeniaTip => {
            Some("assets/textures/blocks/flower_gardenia_tip.png")
        }
        Voxel::FlowerGoldenrodBody | Voxel::FlowerGoldenrodTip => {
            Some("assets/textures/blocks/flower_goldenrod_tip.png")
        }
        Voxel::FlowerHeliconiaBody | Voxel::FlowerHeliconiaTip => {
            Some("assets/textures/blocks/flower_heliconia_tip.png")
        }
        Voxel::FlowerHydrangeaBody | Voxel::FlowerHydrangeaTip => {
            Some("assets/textures/blocks/flower_hydrangea_tip.png")
        }
        Voxel::FlowerLilacBody | Voxel::FlowerLilacTip => {
            Some("assets/textures/blocks/flower_lilac_tip.png")
        }
        Voxel::FlowerMartagonLilyBody | Voxel::FlowerMartagonLilyTip => {
            Some("assets/textures/blocks/flower_martagon_lily_tip.png")
        }
        Voxel::FlowerPeonyBody | Voxel::FlowerPeonyTip => {
            Some("assets/textures/blocks/flower_peony_tip.png")
        }
        Voxel::FlowerRoseBushBody | Voxel::FlowerRoseBushTip => {
            Some("assets/textures/blocks/flower_rose_bush_tip.png")
        }
        Voxel::FlowerSnapdragonBody | Voxel::FlowerSnapdragonTip => {
            Some("assets/textures/blocks/flower_snapdragon_tip.png")
        }
        Voxel::DropPearl => Some("assets/textures/items/drop_pearl.png"),
        Voxel::NestAntSpire => Some("assets/textures/items/item_ant_spire.png"),
        Voxel::NestTermiteSpire => Some("assets/textures/items/item_termite_spire.png"),
        Voxel::CypressKnee => Some("assets/textures/items/item_cypress_knee.png"),
        Voxel::BanyanRoot => Some("assets/textures/items/item_banyan_root.png"),
        Voxel::PoopPile => Some("assets/textures/items/item_poop.png"),
        Voxel::VegeJungleBrake => Some("assets/textures/items/item_jungle_brake.png"),
        Voxel::VegeElephantEarBottom | Voxel::VegeElephantEarTop => {
            Some("assets/textures/items/item_elephant_ear.png")
        }
        Voxel::VegeClover => Some("assets/textures/items/item_clover.png"),
        Voxel::GabbroPebble => Some("assets/textures/items/item_pebble_gabbro.png"),
        Voxel::GabbroRubble => Some("assets/textures/items/item_rubble_gabbro.png"),
        Voxel::GabbroSpike => Some("assets/textures/items/item_spike_gabbro.png"),
        Voxel::Globe => Some("assets/textures/items/item_globe.png"),
        Voxel::ItemBook => Some("assets/textures/items/item_book.png"),
        Voxel::DecoBook => Some("assets/textures/items/item_book.png"),
        Voxel::DecoBookOpen => Some("assets/textures/items/item_book.png"),
        Voxel::DecoExplosive => Some("assets/textures/items/tool_throwable_explosives.png"),
        Voxel::DecoGravestone => Some("assets/textures/items/item_gravestone.png"),
        Voxel::DecoIronChain => Some("assets/textures/items/item_iron_chain.png"),
        Voxel::DecoIronLantern => Some("assets/textures/items/item_iron_lantern.png"),
        Voxel::GranitePebble => Some("assets/textures/items/item_pebble_granite.png"),
        Voxel::GraniteRubble => Some("assets/textures/items/item_rubble_granite.png"),
        Voxel::GraniteSpike => Some("assets/textures/items/item_spike_granite.png"),
        Voxel::KarstPebble => Some("assets/textures/items/item_pebble_karst.png"),
        Voxel::KarstRubble => Some("assets/textures/items/item_rubble_karst.png"),
        Voxel::KarstSpike => Some("assets/textures/items/item_spike_karst.png"),
        Voxel::LimestonePebble => Some("assets/textures/items/item_pebble_limestone.png"),
        Voxel::LimestoneRubble => Some("assets/textures/items/item_rubble_limestone.png"),
        Voxel::LimestoneSpike => Some("assets/textures/items/item_spike_limestone.png"),
        Voxel::MarblePebble => Some("assets/textures/items/item_pebble_marble.png"),
        Voxel::MarbleRubble => Some("assets/textures/items/item_rubble_marble.png"),
        Voxel::MarbleSpike => Some("assets/textures/items/item_spike_marble.png"),
        Voxel::MushroomAmanita => Some("assets/textures/items/item_mushroom_red.png"),
        Voxel::MushroomField => Some("assets/textures/items/item_mushroom_white.png"),
        Voxel::MushroomIndigo => Some("assets/textures/items/item_mushroom_blue.png"),
        Voxel::MushroomPorcini => Some("assets/textures/items/item_mushroom_brown.png"),
        Voxel::StickPile => Some("assets/textures/items/item_stick_pile.png"),
        Voxel::TorchBlue => Some("assets/textures/items/item_torch_blue.png"),
        Voxel::TorchCold => Some("assets/textures/items/item_torch_cold.png"),
        Voxel::TorchFire => Some("assets/textures/items/item_torch.png"),
        Voxel::TorchGreen => Some("assets/textures/items/item_torch_green.png"),
        Voxel::TorchRed => Some("assets/textures/items/item_torch_red.png"),
        Voxel::TorchWarm => Some("assets/textures/items/item_torch_warm.png"),
        Voxel::VegeLeafLitter => Some("assets/textures/items/item_leaf_litter.png"),
        Voxel::VegeVines => Some("assets/textures/items/item_vines.png"),
        Voxel::WildBambooStalk => Some("assets/textures/items/item_bamboo.png"),
        Voxel::CraftArrow => Some("assets/textures/items/craft_arrow.png"),
        Voxel::CraftBoneMeal => Some("assets/textures/items/craft_bone_meal.png"),
        Voxel::CraftBowl => Some("assets/textures/items/craft_bowl.png"),
        Voxel::CraftCeramicClump => Some("assets/textures/items/craft_ceramic_clump.png"),
        Voxel::CraftCharcoal => Some("assets/textures/items/craft_charcoal.png"),
        Voxel::CraftClayBrickBluish => Some("assets/textures/items/craft_clay_brick_bluish.png"),
        Voxel::CraftClayBrickReddish => Some("assets/textures/items/craft_clay_brick_reddish.png"),
        Voxel::CraftCocoaBeans => Some("assets/textures/items/craft_cocoa_beans.png"),
        Voxel::CraftDriedAlgae => Some("assets/textures/items/craft_dried_algae.png"),
        Voxel::CraftGlassBottle => Some("assets/textures/items/craft_glass_bottle.png"),
        Voxel::CraftGlassJar => Some("assets/textures/items/craft_glass_jar.png"),
        Voxel::CraftIngotCopper => Some("assets/textures/items/craft_ingot_copper.png"),
        Voxel::CraftIngotGold => Some("assets/textures/items/craft_ingot_gold.png"),
        Voxel::CraftIngotIron => Some("assets/textures/items/craft_ingot_iron.png"),
        Voxel::CraftIngotSilver => Some("assets/textures/items/craft_ingot_silver.png"),
        Voxel::CraftIngotTungsten => Some("assets/textures/items/craft_ingot_tungsten.png"),
        Voxel::CraftIngotZinc => Some("assets/textures/items/craft_ingot_zinc.png"),
        Voxel::CraftIronHook => Some("assets/textures/items/craft_iron_hook.png"),
        Voxel::CraftPlantString => Some("assets/textures/items/craft_plant_string.png"),
        Voxel::CraftRice => Some("assets/textures/items/craft_rice.png"),
        Voxel::CraftString => Some("assets/textures/items/craft_string.png"),
        Voxel::CraftSugar => Some("assets/textures/items/craft_sugar.png"),
        Voxel::CraftSulfurPowder => Some("assets/textures/items/craft_sulfur_powder.png"),
        Voxel::CraftUraniumRod => Some("assets/textures/items/craft_uranium_rod.png"),
        Voxel::CraftWheatFlour => Some("assets/textures/items/craft_wheat_flour.png"),
        Voxel::DropBone => Some("assets/textures/items/drop_bone.png"),
        Voxel::DropClayBallBluish => Some("assets/textures/items/drop_clay_ball_bluish.png"),
        Voxel::DropClayBallReddish => Some("assets/textures/items/drop_clay_ball_reddish.png"),
        Voxel::DropCoconut => Some("assets/textures/items/drop_coconut.png"),
        Voxel::DropCrystalAmethystShard => {
            Some("assets/textures/items/drop_crystal_amethyst_shard.png")
        }
        Voxel::DropCrystalAquamarineShard => {
            Some("assets/textures/items/drop_crystal_aquamarine_shard.png")
        }
        Voxel::DropCrystalCitrineShard => {
            Some("assets/textures/items/drop_crystal_citrine_shard.png")
        }
        Voxel::DropEgg => Some("assets/textures/items/drop_egg.png"),
        Voxel::DropFeather => Some("assets/textures/items/drop_feather.png"),
        Voxel::DropFishBones => Some("assets/textures/items/drop_fish_bones.png"),
        Voxel::DropGemDiamond => Some("assets/textures/items/drop_gem_diamond.png"),
        Voxel::DropGemEmerald => Some("assets/textures/items/drop_gem_emerald.png"),
        Voxel::DropGemJade => Some("assets/textures/items/drop_gem_jade.png"),
        Voxel::DropGemRuby => Some("assets/textures/items/drop_gem_ruby.png"),
        Voxel::DropGemSapphire => Some("assets/textures/items/drop_gem_sapphire.png"),
        Voxel::DropGemTopaz => Some("assets/textures/items/drop_gem_topaz.png"),
        Voxel::DropGrassClump => Some("assets/textures/items/drop_grass_clump.png"),
        Voxel::DropHoneycomb => Some("assets/textures/items/drop_honeycomb.png"),
        Voxel::DropJelly => Some("assets/textures/items/drop_jelly.png"),
        Voxel::DropLeather => Some("assets/textures/items/drop_leather.png"),
        Voxel::DropMudClump => Some("assets/textures/items/drop_mud_clump.png"),
        Voxel::DropPlantFiber => Some("assets/textures/items/drop_plant_fiber.png"),
        Voxel::DropPoop => Some("assets/textures/items/item_poop.png"),
        Voxel::DropRabbitFoot => Some("assets/textures/items/drop_rabbit_foot.png"),
        Voxel::DropRawCoal => Some("assets/textures/items/drop_chem_raw_coal.png"),
        Voxel::DropRawCopper => Some("assets/textures/items/drop_raw_copper.png"),
        Voxel::DropRawGold => Some("assets/textures/items/drop_raw_gold.png"),
        Voxel::DropRawIron => Some("assets/textures/items/drop_raw_iron.png"),
        Voxel::DropRawSilver => Some("assets/textures/items/drop_raw_silver.png"),
        Voxel::DropRawSulfur => Some("assets/textures/items/drop_chem_raw_sulfur.png"),
        Voxel::DropRawTungsten => Some("assets/textures/items/drop_raw_tungsten.png"),
        Voxel::DropRawUranium => Some("assets/textures/items/drop_chem_raw_uranium.png"),
        Voxel::DropRawZinc => Some("assets/textures/items/drop_raw_zinc.png"),
        Voxel::DropRicePanicle => Some("assets/textures/items/drop_rice_panicle.png"),
        Voxel::DropSeedBeetroot => Some("assets/textures/items/drop_seed_beetroot.png"),
        Voxel::DropSeedCabbage => Some("assets/textures/items/drop_seed_cabbage.png"),
        Voxel::DropSeedMelon => Some("assets/textures/items/drop_seed_melon.png"),
        Voxel::DropSeedPumpkin => Some("assets/textures/items/drop_seed_pumpkin.png"),
        Voxel::DropSeedTomato => Some("assets/textures/items/drop_seed_tomato.png"),
        Voxel::DropSeedWheat => Some("assets/textures/items/drop_seed_wheat.png"),
        Voxel::DropSlimeBallBlue => Some("assets/textures/items/drop_slime_ball_blue.png"),
        Voxel::DropSlimeBallGreen => Some("assets/textures/items/drop_slime_ball_green.png"),
        Voxel::DropSlimeBallRed => Some("assets/textures/items/drop_slime_ball_red.png"),
        Voxel::DropSnowPile => Some("assets/textures/items/drop_snow_pile.png"),
        Voxel::DropSandCommonPile => Some("assets/textures/items/drop_sand_common_pile.png"),
        Voxel::DropSandDunePile => Some("assets/textures/items/drop_sand_dune_pile.png"),
        Voxel::DropSandRedPile => Some("assets/textures/items/drop_sand_red_pile.png"),
        Voxel::DropSandWhitePile => Some("assets/textures/items/drop_sand_white_pile.png"),
        Voxel::DropStick => Some("assets/textures/items/drop_stick.png"),
        Voxel::DropSugarCane => Some("assets/textures/items/drop_sugar_cane.png"),
        Voxel::DropTundraGrassClump => Some("assets/textures/items/drop_tundra_grass_clump.png"),
        Voxel::DropWheat => Some("assets/textures/items/drop_wheat.png"),
        Voxel::DropWorm => Some("assets/textures/items/drop_worm.png"),
        Voxel::EquipCopperBoots => Some("assets/textures/items/equip_copper_boots.png"),
        Voxel::EquipCopperChestplate => Some("assets/textures/items/equip_copper_chestplate.png"),
        Voxel::EquipCopperGloves => Some("assets/textures/items/equip_copper_gloves.png"),
        Voxel::EquipCopperHelmet => Some("assets/textures/items/equip_copper_helmet.png"),
        Voxel::EquipCopperLeggings => Some("assets/textures/items/equip_copper_leggings.png"),
        Voxel::EquipIronBoots => Some("assets/textures/items/equip_iron_boots.png"),
        Voxel::EquipIronChestplate => Some("assets/textures/items/equip_iron_chestplate.png"),
        Voxel::EquipIronGloves => Some("assets/textures/items/equip_iron_gloves.png"),
        Voxel::EquipIronHelmet => Some("assets/textures/items/equip_iron_helmet.png"),
        Voxel::EquipIronLeggings => Some("assets/textures/items/equip_iron_leggings.png"),
        Voxel::EquipNecklaceCopper => Some("assets/textures/items/equip_necklace_copper.png"),
        Voxel::EquipNecklaceGold => Some("assets/textures/items/equip_necklace_gold.png"),
        Voxel::EquipNecklaceIron => Some("assets/textures/items/equip_necklace_iron.png"),
        Voxel::EquipNecklaceSilver => Some("assets/textures/items/equip_necklace_silver.png"),
        Voxel::EquipNecklaceTungsten => Some("assets/textures/items/equip_necklace_tungsten.png"),
        Voxel::EquipNecklaceZinc => Some("assets/textures/items/equip_necklace_zinc.png"),
        Voxel::EquipQuiver => Some("assets/textures/items/equip_quiver.png"),
        Voxel::EquipQuiverEmpty => Some("assets/textures/items/equip_quiver_empty.png"),
        Voxel::EquipRingCopper => Some("assets/textures/items/equip_ring_copper.png"),
        Voxel::EquipRingGold => Some("assets/textures/items/equip_ring_gold.png"),
        Voxel::EquipRingIron => Some("assets/textures/items/equip_ring_iron.png"),
        Voxel::EquipRingSilver => Some("assets/textures/items/equip_ring_silver.png"),
        Voxel::EquipRingTungsten => Some("assets/textures/items/equip_ring_tungsten.png"),
        Voxel::EquipRingZinc => Some("assets/textures/items/equip_ring_zinc.png"),
        Voxel::FoodBaconAndEggs => Some("assets/textures/items/food_bacon_and_eggs.png"),
        Voxel::FoodBaconCooked => Some("assets/textures/items/food_bacon_cooked.png"),
        Voxel::FoodBaconRaw => Some("assets/textures/items/food_bacon_raw.png"),
        Voxel::FoodBeefCooked => Some("assets/textures/items/food_beef_cooked.png"),
        Voxel::FoodBeefRaw => Some("assets/textures/items/food_beef_raw.png"),
        Voxel::FoodBeetroot => Some("assets/textures/items/food_beetroot.png"),
        Voxel::FoodBeetrootSoup => Some("assets/textures/items/food_beetroot_soup.png"),
        Voxel::FoodBread => Some("assets/textures/items/food_bread.png"),
        Voxel::FoodCabbage => Some("assets/textures/items/food_cabbage.png"),
        Voxel::FoodCarrot => Some("assets/textures/items/food_carrot.png"),
        Voxel::FoodCheeseSlice => Some("assets/textures/items/food_cheese_slice.png"),
        Voxel::FoodCheeseWheel => Some("assets/textures/items/food_cheese_wheel.png"),
        Voxel::FoodChickenCooked => Some("assets/textures/items/food_chicken_cooked.png"),
        Voxel::FoodChickenCuts => Some("assets/textures/items/food_chicken_cuts.png"),
        Voxel::FoodChickenCutsCooked => Some("assets/textures/items/food_chicken_cuts_cooked.png"),
        Voxel::FoodChickenRaw => Some("assets/textures/items/food_chicken_raw.png"),
        Voxel::FoodChocolateBar => Some("assets/textures/items/food_chocolate_bar.png"),
        Voxel::FoodCoconutOpen => Some("assets/textures/items/food_coconut_open.png"),
        Voxel::FoodCodCooked => Some("assets/textures/items/food_cod_cooked.png"),
        Voxel::FoodCodRaw => Some("assets/textures/items/food_cod_raw.png"),
        Voxel::FoodCookedRice => Some("assets/textures/items/food_cooked_rice.png"),
        Voxel::FoodCookie => Some("assets/textures/items/food_cookie.png"),
        Voxel::FoodDrinkAppleJuice => Some("assets/textures/items/food_drink_apple_juice.png"),
        Voxel::FoodApple => Some("assets/textures/items/food_apple.png"),
        Voxel::FoodLemon => Some("assets/textures/items/food_lemon.png"),
        Voxel::FoodOrange => Some("assets/textures/items/food_orange.png"),
        Voxel::FoodPear => Some("assets/textures/items/food_pear.png"),
        Voxel::FoodDrinkLemonJuice => Some("assets/textures/items/food_drink_lemon_juice.png"),
        Voxel::FoodDrinkOrangeJuice => Some("assets/textures/items/food_drink_orange_juice.png"),
        Voxel::FoodDrinkPearJuice => Some("assets/textures/items/food_drink_pear_juice.png"),
        Voxel::FoodDrinkBerryJuice => Some("assets/textures/items/food_drink_berry_juice.png"),
        Voxel::FoodDrinkCactusJuice => Some("assets/textures/items/food_drink_cactus_juice.png"),
        Voxel::FoodDrinkHoneyBottle => Some("assets/textures/items/food_drink_honey_bottle.png"),
        Voxel::FoodDrinkHotChocolate => Some("assets/textures/items/food_drink_hot_chocolate.png"),
        Voxel::FoodDrinkMelonJuice => Some("assets/textures/items/food_drink_melon_juice.png"),
        Voxel::FoodDrinkMilkJar => Some("assets/textures/items/food_drink_milk_jar.png"),
        Voxel::FoodDrinkWaterBottle => Some("assets/textures/items/food_drink_water_bottle.png"),
        Voxel::FoodDrinkWaterCanteen => Some("assets/textures/items/food_drink_water_canteen.png"),
        Voxel::FoodDrinkWaterCanteenEmpty => {
            Some("assets/textures/items/food_drink_water_canteen_empty.png")
        }
        Voxel::FoodFishFilletCooked => Some("assets/textures/items/food_fish_fillet_cooked.png"),
        Voxel::FoodFishFilletRaw => Some("assets/textures/items/food_fish_fillet_raw.png"),
        Voxel::FoodFriedEgg => Some("assets/textures/items/food_fried_egg.png"),
        Voxel::FoodFriedRice => Some("assets/textures/items/food_fried_rice.png"),
        Voxel::FoodHamCooked => Some("assets/textures/items/food_ham_cooked.png"),
        Voxel::FoodHamRaw => Some("assets/textures/items/food_ham_raw.png"),
        Voxel::FoodMelonSlice => Some("assets/textures/items/food_melon_slice.png"),
        Voxel::FoodMixedSalad => Some("assets/textures/items/food_mixed_salad.png"),
        Voxel::FoodMushroomStew => Some("assets/textures/items/food_mushroom_stew.png"),
        Voxel::FoodMutton => Some("assets/textures/items/food_mutton.png"),
        Voxel::FoodMuttonChops => Some("assets/textures/items/food_mutton_chops.png"),
        Voxel::FoodMuttonChopsCooked => Some("assets/textures/items/food_mutton_chops_cooked.png"),
        Voxel::FoodMuttonCooked => Some("assets/textures/items/food_mutton_cooked.png"),
        Voxel::FoodOnion => Some("assets/textures/items/food_onion.png"),
        Voxel::FoodPorkchopCooked => Some("assets/textures/items/food_porkchop_cooked.png"),
        Voxel::FoodPorkchopRaw => Some("assets/textures/items/food_porkchop_raw.png"),
        Voxel::FoodPotato => Some("assets/textures/items/food_potato.png"),
        Voxel::FoodPotatoBaked => Some("assets/textures/items/food_potato_baked.png"),
        Voxel::FoodPumpkinSlice => Some("assets/textures/items/food_pumpkin_slice.png"),
        Voxel::FoodRabbitCooked => Some("assets/textures/items/food_rabbit_cooked.png"),
        Voxel::FoodRabbitRaw => Some("assets/textures/items/food_rabbit_raw.png"),
        Voxel::FoodRottenFlesh => Some("assets/textures/items/food_rotten_flesh.png"),
        Voxel::FoodSalmonCooked => Some("assets/textures/items/food_salmon_cooked.png"),
        Voxel::FoodSalmonRaw => Some("assets/textures/items/food_salmon_raw.png"),
        Voxel::FoodSalmonRoll => Some("assets/textures/items/food_salmon_roll.png"),
        Voxel::FoodSalmonSlice => Some("assets/textures/items/food_salmon_slice.png"),
        Voxel::FoodSweetBerries => Some("assets/textures/items/food_sweet_berries.png"),
        Voxel::FoodTomato => Some("assets/textures/items/food_tomato.png"),
        Voxel::FoodVegetableSoup => Some("assets/textures/items/food_vegetable_soup.png"),
        Voxel::ToolBucketCeramicBlood => {
            Some("assets/textures/items/tool_bucket_ceramic_blood.png")
        }
        Voxel::ToolBucketCeramicEmpty => {
            Some("assets/textures/items/tool_bucket_ceramic_empty.png")
        }
        Voxel::ToolBucketCeramicMilk => Some("assets/textures/items/tool_bucket_ceramic_milk.png"),
        Voxel::ToolBucketCeramicSpringWater => {
            Some("assets/textures/items/tool_bucket_ceramic_spring_water.png")
        }
        Voxel::ToolBucketCeramicWater => {
            Some("assets/textures/items/tool_bucket_ceramic_water.png")
        }
        Voxel::ToolBucketIronAcid => Some("assets/textures/items/tool_bucket_iron_acid.png"),
        Voxel::ToolBucketIronBlood => Some("assets/textures/items/tool_bucket_iron_blood.png"),
        Voxel::ToolBucketIronCoreMagma => {
            Some("assets/textures/items/tool_bucket_iron_core_magma.png")
        }
        Voxel::ToolBucketIronEmpty => Some("assets/textures/items/tool_bucket_iron_empty.png"),
        Voxel::ToolBucketIronLava => Some("assets/textures/items/tool_bucket_iron_lava.png"),
        Voxel::ToolBucketIronMilk => Some("assets/textures/items/tool_bucket_iron_milk.png"),
        Voxel::ToolBucketIronMolten => Some("assets/textures/items/tool_bucket_iron_molten.png"),
        Voxel::ToolBucketIronOoze => Some("assets/textures/items/tool_bucket_iron_ooze.png"),
        Voxel::ToolBucketIronSludge => Some("assets/textures/items/tool_bucket_iron_sludge.png"),
        Voxel::ToolBucketIronSpringWater => {
            Some("assets/textures/items/tool_bucket_iron_spring_water.png")
        }
        Voxel::ToolBucketIronTar => Some("assets/textures/items/tool_bucket_iron_tar.png"),
        Voxel::ToolBucketIronWater => Some("assets/textures/items/tool_bucket_iron_water.png"),
        Voxel::ToolBucketWoodBlood => Some("assets/textures/items/tool_bucket_wood_blood.png"),
        Voxel::ToolBucketWoodEmpty => Some("assets/textures/items/tool_bucket_wood_empty.png"),
        Voxel::ToolBucketWoodMilk => Some("assets/textures/items/tool_bucket_wood_milk.png"),
        Voxel::ToolBucketWoodSpringWater => {
            Some("assets/textures/items/tool_bucket_wood_spring_water.png")
        }
        Voxel::ToolBucketWoodWater => Some("assets/textures/items/tool_bucket_wood_water.png"),
        Voxel::ToolCopperAxe => Some("assets/textures/items/tool_copper_axe.png"),
        Voxel::ToolCopperChisel => Some("assets/textures/items/tool_copper_chisel.png"),
        Voxel::ToolCopperHammer => Some("assets/textures/items/tool_copper_hammer.png"),
        Voxel::ToolCopperHoe => Some("assets/textures/items/tool_copper_hoe.png"),
        Voxel::ToolCopperKnife => Some("assets/textures/items/tool_copper_knife.png"),
        Voxel::ToolCopperMace => Some("assets/textures/items/tool_copper_mace.png"),
        Voxel::ToolCopperPickaxe => Some("assets/textures/items/tool_copper_pickaxe.png"),
        Voxel::ToolCopperSaw => Some("assets/textures/items/tool_copper_saw.png"),
        Voxel::ToolCopperShears => Some("assets/textures/items/tool_copper_shears.png"),
        Voxel::ToolCopperShovel => Some("assets/textures/items/tool_copper_shovel.png"),
        Voxel::ToolCopperSpear => Some("assets/textures/items/tool_copper_spear.png"),
        Voxel::ToolCopperSword => Some("assets/textures/items/tool_copper_sword.png"),
        Voxel::ToolCopperTrident => Some("assets/textures/items/tool_copper_trident.png"),
        Voxel::ToolCopperWrench => Some("assets/textures/items/tool_copper_wrench.png"),
        Voxel::ToolIronAxe => Some("assets/textures/items/tool_iron_axe.png"),
        Voxel::ToolIronChisel => Some("assets/textures/items/tool_iron_chisel.png"),
        Voxel::ToolIronHammer => Some("assets/textures/items/tool_iron_hammer.png"),
        Voxel::ToolIronHoe => Some("assets/textures/items/tool_iron_hoe.png"),
        Voxel::ToolIronKnife => Some("assets/textures/items/tool_iron_knife.png"),
        Voxel::ToolIronMace => Some("assets/textures/items/tool_iron_mace.png"),
        Voxel::ToolIronPickaxe => Some("assets/textures/items/tool_iron_pickaxe.png"),
        Voxel::ToolIronSaw => Some("assets/textures/items/tool_iron_saw.png"),
        Voxel::ToolIronShears => Some("assets/textures/items/tool_iron_shears.png"),
        Voxel::ToolIronShovel => Some("assets/textures/items/tool_iron_shovel.png"),
        Voxel::ToolIronSpear => Some("assets/textures/items/tool_iron_spear.png"),
        Voxel::ToolIronSword => Some("assets/textures/items/tool_iron_sword.png"),
        Voxel::ToolIronTrident => Some("assets/textures/items/tool_iron_trident.png"),
        Voxel::ToolIronWrench => Some("assets/textures/items/tool_iron_wrench.png"),
        Voxel::ToolPaintBrush => Some("assets/textures/items/tool_paint_brush.png"),
        Voxel::ToolPaintBrushBlue => Some("assets/textures/items/tool_paint_brush_blue.png"),
        Voxel::ToolPaintBrushGreen => Some("assets/textures/items/tool_paint_brush_green.png"),
        Voxel::ToolPaintBrushOrange => Some("assets/textures/items/tool_paint_brush_orange.png"),
        Voxel::ToolPaintBrushPink => Some("assets/textures/items/tool_paint_brush_pink.png"),
        Voxel::ToolPaintBrushPurple => Some("assets/textures/items/tool_paint_brush_purple.png"),
        Voxel::ToolPaintBrushRed => Some("assets/textures/items/tool_paint_brush_red.png"),
        Voxel::ToolPaintBrushYellow => Some("assets/textures/items/tool_paint_brush_yellow.png"),
        Voxel::ToolThrowableBomb => Some("assets/textures/items/tool_throwable_bomb.png"),
        Voxel::ToolThrowableExplosives => {
            Some("assets/textures/items/tool_throwable_explosives.png")
        }
        Voxel::ToolWandAmethyst => Some("assets/textures/items/tool_wand_amethyst.png"),
        Voxel::ToolWandAquamarine => Some("assets/textures/items/tool_wand_aquamarine.png"),
        Voxel::ToolWandCitrine => Some("assets/textures/items/tool_wand_citrine.png"),
        Voxel::ToolWoodenBow => Some("assets/textures/items/tool_wooden_bow.png"),
        Voxel::ToolWoodenFireStarter => Some("assets/textures/items/tool_wooden_fire_starter.png"),
        Voxel::ToolWoodenFishingRod => Some("assets/textures/items/tool_wooden_fishing_rod.png"),
        Voxel::ToolWoodenSword => Some("assets/textures/items/tool_wooden_sword.png"),
        Voxel::CraftAlchemyPaper => Some("assets/textures/items/craft_alchemy_paper.png"),
        Voxel::CraftPaper => Some("assets/textures/items/craft_paper.png"),
        Voxel::CraftDyeBlack => Some("assets/textures/items/craft_dye_black.png"),
        Voxel::CraftDyeBlue => Some("assets/textures/items/craft_dye_blue.png"),
        Voxel::CraftDyeGreen => Some("assets/textures/items/craft_dye_green.png"),
        Voxel::CraftDyeOrange => Some("assets/textures/items/craft_dye_orange.png"),
        Voxel::CraftDyePink => Some("assets/textures/items/craft_dye_pink.png"),
        Voxel::CraftDyePurple => Some("assets/textures/items/craft_dye_purple.png"),
        Voxel::CraftDyeRed => Some("assets/textures/items/craft_dye_red.png"),
        Voxel::CraftDyeWhite => Some("assets/textures/items/craft_dye_white.png"),
        Voxel::CraftDyeYellow => Some("assets/textures/items/craft_dye_yellow.png"),
        Voxel::CraftRuneArcane => Some("assets/textures/items/craft_rune_arcane.png"),
        Voxel::CraftRuneBlood => Some("assets/textures/items/craft_rune_blood.png"),
        Voxel::CraftRuneFire => Some("assets/textures/items/craft_rune_fire.png"),
        Voxel::CraftRuneFrost => Some("assets/textures/items/craft_rune_frost.png"),
        Voxel::CraftRuneLightning => Some("assets/textures/items/craft_rune_lightning.png"),
        Voxel::CraftRuneNature => Some("assets/textures/items/craft_rune_nature.png"),
        Voxel::DropCrystalQuartzShard => {
            Some("assets/textures/items/drop_crystal_quartz_shard.png")
        }
        Voxel::EquipNecklaceDiamond => Some("assets/textures/items/equip_necklace_diamond.png"),
        Voxel::EquipNecklaceEmerald => Some("assets/textures/items/equip_necklace_emerald.png"),
        Voxel::EquipNecklaceJade => Some("assets/textures/items/equip_necklace_jade.png"),
        Voxel::EquipNecklaceRuby => Some("assets/textures/items/equip_necklace_ruby.png"),
        Voxel::EquipNecklaceSapphire => Some("assets/textures/items/equip_necklace_sapphire.png"),
        Voxel::EquipNecklaceTopaz => Some("assets/textures/items/equip_necklace_topaz.png"),
        Voxel::EquipRingDiamond => Some("assets/textures/items/equip_ring_diamond.png"),
        Voxel::EquipRingEmerald => Some("assets/textures/items/equip_ring_emerald.png"),
        Voxel::EquipRingJade => Some("assets/textures/items/equip_ring_jade.png"),
        Voxel::EquipRingRuby => Some("assets/textures/items/equip_ring_ruby.png"),
        Voxel::EquipRingSapphire => Some("assets/textures/items/equip_ring_sapphire.png"),
        Voxel::EquipRingTopaz => Some("assets/textures/items/equip_ring_topaz.png"),
        Voxel::LootCoinCopper => Some("assets/textures/items/loot_coin_copper.png"),
        Voxel::LootCoinSilver => Some("assets/textures/items/loot_coin_silver.png"),
        Voxel::LootCoinGold => Some("assets/textures/items/loot_coin_gold.png"),
        Voxel::ToolPaintBrushBlack => Some("assets/textures/items/tool_paint_brush_black.png"),
        Voxel::ToolPaintBrushWhite => Some("assets/textures/items/tool_paint_brush_white.png"),
        Voxel::ToolPouch => Some("assets/textures/items/tool_pouch.png"),
        Voxel::ToolStaffNovice => Some("assets/textures/items/tool_staff_novice.png"),
        Voxel::ToolStaffAmethyst => Some("assets/textures/items/tool_staff_amethyst.png"),
        Voxel::ToolStaffAquamarine => Some("assets/textures/items/tool_staff_aquamarine.png"),
        Voxel::ToolStaffCitrine => Some("assets/textures/items/tool_staff_citrine.png"),
        Voxel::ToolStaffQuartz => Some("assets/textures/items/tool_staff_quartz.png"),
        Voxel::ToolWandNovice => Some("assets/textures/items/tool_wand_novice.png"),
        Voxel::ToolWandQuartz => Some("assets/textures/items/tool_wand_quartz.png"),
        Voxel::EquipLeatherHelmet => Some("assets/textures/items/equip_leather_helmet.png"),
        Voxel::EquipLeatherChestplate => Some("assets/textures/items/equip_leather_chestplate.png"),
        Voxel::EquipLeatherLeggings => Some("assets/textures/items/equip_leather_leggings.png"),
        Voxel::EquipLeatherBoots => Some("assets/textures/items/equip_leather_boots.png"),
        Voxel::EquipLeatherGloves => Some("assets/textures/items/equip_leather_gloves.png"),
        Voxel::EquipSilverHelmet => Some("assets/textures/items/equip_silver_helmet.png"),
        Voxel::EquipSilverChestplate => Some("assets/textures/items/equip_silver_chestplate.png"),
        Voxel::EquipSilverLeggings => Some("assets/textures/items/equip_silver_leggings.png"),
        Voxel::EquipSilverBoots => Some("assets/textures/items/equip_silver_boots.png"),
        Voxel::EquipSilverGloves => Some("assets/textures/items/equip_silver_gloves.png"),
        Voxel::ToolSilverSword => Some("assets/textures/items/tool_silver_sword.png"),
        Voxel::EquipCloakWoven => Some("assets/textures/items/equip_cloak_woven.png"),
        Voxel::EquipCloakWovenBlack => Some("assets/textures/items/equip_cloak_woven_black.png"),
        Voxel::EquipCloakWovenBlue => Some("assets/textures/items/equip_cloak_woven_blue.png"),
        Voxel::EquipCloakWovenGreen => Some("assets/textures/items/equip_cloak_woven_green.png"),
        Voxel::EquipCloakWovenOrange => Some("assets/textures/items/equip_cloak_woven_orange.png"),
        Voxel::EquipCloakWovenPink => Some("assets/textures/items/equip_cloak_woven_pink.png"),
        Voxel::EquipCloakWovenPurple => Some("assets/textures/items/equip_cloak_woven_purple.png"),
        Voxel::EquipCloakWovenRed => Some("assets/textures/items/equip_cloak_woven_red.png"),
        Voxel::EquipCloakWovenYellow => Some("assets/textures/items/equip_cloak_woven_yellow.png"),
        Voxel::EquipCloakFur => Some("assets/textures/items/equip_cloak_fur.png"),
        Voxel::EquipCloakLeaf => Some("assets/textures/items/equip_cloak_leaf.png"),
        Voxel::CraftFabric => Some("assets/textures/items/craft_fabric.png"),
        Voxel::CraftFabricBlack => Some("assets/textures/items/craft_fabric_black.png"),
        Voxel::CraftFabricBlue => Some("assets/textures/items/craft_fabric_blue.png"),
        Voxel::CraftFabricGreen => Some("assets/textures/items/craft_fabric_green.png"),
        Voxel::CraftFabricOrange => Some("assets/textures/items/craft_fabric_orange.png"),
        Voxel::CraftFabricPink => Some("assets/textures/items/craft_fabric_pink.png"),
        Voxel::CraftFabricPurple => Some("assets/textures/items/craft_fabric_purple.png"),
        Voxel::CraftFabricRed => Some("assets/textures/items/craft_fabric_red.png"),
        Voxel::CraftFabricYellow => Some("assets/textures/items/craft_fabric_yellow.png"),
        Voxel::CrystalAmethystCluster => {
            Some("assets/textures/items/item_crystal_cluster_amethyst.png")
        }
        Voxel::CrystalAmethystGlinted => {
            Some("assets/textures/items/item_crystal_glinted_cluster_amethyst.png")
        }
        Voxel::CrystalAquamarineCluster => {
            Some("assets/textures/items/item_crystal_cluster_aquamarine.png")
        }
        Voxel::CrystalAquamarineGlinted => {
            Some("assets/textures/items/item_crystal_glinted_cluster_aquamarine.png")
        }
        Voxel::CrystalCitrineCluster => {
            Some("assets/textures/items/item_crystal_cluster_citrine.png")
        }
        Voxel::CrystalCitrineGlinted => {
            Some("assets/textures/items/item_crystal_glinted_cluster_citrine.png")
        }
        Voxel::CrystalQuartzCluster => {
            Some("assets/textures/items/item_crystal_cluster_quartz.png")
        }
        Voxel::CrystalQuartzGlinted => {
            Some("assets/textures/items/item_crystal_glinted_cluster_quartz.png")
        }
        Voxel::OreCoalCluster => Some("assets/textures/items/item_ore_cluster_coal.png"),
        Voxel::OreSulfurCluster => Some("assets/textures/items/item_ore_cluster_sulfur.png"),
        Voxel::OreUraniumCluster => Some("assets/textures/items/item_ore_cluster_uranium.png"),
        Voxel::OreDiamondCluster => Some("assets/textures/items/item_ore_cluster_diamond.png"),
        Voxel::OreEmeraldCluster => Some("assets/textures/items/item_ore_cluster_emerald.png"),
        Voxel::OreJadeCluster => Some("assets/textures/items/item_ore_cluster_jade.png"),
        Voxel::OreRubyCluster => Some("assets/textures/items/item_ore_cluster_ruby.png"),
        Voxel::OreSapphireCluster => Some("assets/textures/items/item_ore_cluster_sapphire.png"),
        Voxel::OreTopazCluster => Some("assets/textures/items/item_ore_cluster_topaz.png"),
        Voxel::OreCopperCluster => Some("assets/textures/items/item_ore_cluster_copper.png"),
        Voxel::OreGoldCluster => Some("assets/textures/items/item_ore_cluster_gold.png"),
        Voxel::OreIronCluster => Some("assets/textures/items/item_ore_cluster_iron.png"),
        Voxel::OreSilverCluster => Some("assets/textures/items/item_ore_cluster_silver.png"),
        Voxel::OreTungstenCluster => Some("assets/textures/items/item_ore_cluster_tungsten.png"),
        Voxel::OreZincCluster => Some("assets/textures/items/item_ore_cluster_zinc.png"),
        _ => None,
    }
}
