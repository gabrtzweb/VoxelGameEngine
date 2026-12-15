use crate::world::Voxel;

/// Evaluates survival drops when a crop or wild plant is broken.
pub fn evaluate_crop_break_drops(voxel: Voxel, rng: &mut u64) -> Vec<(Voxel, u32)> {
    let mut next_rand = || {
        if *rng == 0 {
            *rng = 0x85EB_CA6B_C2B2_AE35;
        }
        *rng = rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (*rng >> 33) as u32
    };

    match voxel {
        // Mature root / tuber crops (Stage 3)
        Voxel::CropCarrotsStage3 => {
            let bonus = (next_rand() % 3) + 1; // 1..3
            vec![(Voxel::ItemCarrot, 1 + bonus)]
        }
        Voxel::CropPotatoesStage3 => {
            let bonus = (next_rand() % 3) + 1;
            vec![(Voxel::ItemPotato, 1 + bonus)]
        }
        Voxel::CropBeetrootsStage3 => {
            let seeds = (next_rand() % 3) + 1;
            vec![(Voxel::ItemBeetroot, 1), (Voxel::ItemBeetrootSeeds, seeds)]
        }
        Voxel::CropOnionsStage3 => {
            let bonus = (next_rand() % 2) + 1;
            vec![(Voxel::ItemOnion, 1 + bonus)]
        }
        Voxel::CropGarlicStage3 => {
            let bonus = (next_rand() % 3) + 1;
            vec![(Voxel::ItemGarlicBulb, 1 + bonus)]
        }
        Voxel::CropCabbagesStage3 => {
            let seeds = (next_rand() % 3) + 1;
            vec![(Voxel::ItemCabbage, 1), (Voxel::ItemCabbageSeeds, seeds)]
        }
        Voxel::CropLettuceStage3 => {
            let bonus = (next_rand() % 2) + 1;
            vec![(Voxel::ItemLettuce, 1 + bonus)]
        }
        Voxel::CropWheatStage3 => {
            let seeds = (next_rand() % 3) + 1;
            vec![(Voxel::ItemWheat, 1), (Voxel::ItemWheatSeeds, seeds)]
        }

        // Mature double-tall crops
        Voxel::CropBarleyBottomStage3 | Voxel::CropBarleyTopStage3 => {
            let seeds = (next_rand() % 3) + 1;
            vec![(Voxel::ItemBarley, 1), (Voxel::ItemBarleySeeds, seeds)]
        }
        Voxel::CropTomatoesVineStage3 | Voxel::CropTomatoesBuddingStage3 => {
            let tomatoes = (next_rand() % 3) + 1;
            let seeds = (next_rand() % 2) + 1;
            vec![
                (Voxel::ItemTomato, tomatoes),
                (Voxel::ItemTomatoSeeds, seeds),
            ]
        }
        Voxel::CropRicePaniclesStage3 => {
            let panicles = (next_rand() % 3) + 2;
            vec![(Voxel::DropRicePanicle, panicles)]
        }

        // Immature crops (drop seed recovery)
        Voxel::CropCarrotsStage0 | Voxel::CropCarrotsStage1 | Voxel::CropCarrotsStage2 => {
            vec![(Voxel::ItemCarrot, 1)]
        }
        Voxel::CropPotatoesStage0 | Voxel::CropPotatoesStage1 | Voxel::CropPotatoesStage2 => {
            vec![(Voxel::ItemPotato, 1)]
        }
        Voxel::CropBeetrootsStage0 | Voxel::CropBeetrootsStage1 | Voxel::CropBeetrootsStage2 => {
            vec![(Voxel::ItemBeetrootSeeds, 1)]
        }
        Voxel::CropOnionsStage0 | Voxel::CropOnionsStage1 | Voxel::CropOnionsStage2 => {
            vec![(Voxel::ItemOnion, 1)]
        }
        Voxel::CropGarlicStage0 | Voxel::CropGarlicStage1 | Voxel::CropGarlicStage2 => {
            vec![(Voxel::ItemGarlicBulb, 1)]
        }
        Voxel::CropCabbagesStage0 | Voxel::CropCabbagesStage1 | Voxel::CropCabbagesStage2 => {
            vec![(Voxel::ItemCabbageSeeds, 1)]
        }
        Voxel::CropLettuceStage0 | Voxel::CropLettuceStage1 | Voxel::CropLettuceStage2 => {
            vec![(Voxel::ItemLettuce, 1)]
        }
        Voxel::CropWheatStage0 | Voxel::CropWheatStage1 | Voxel::CropWheatStage2 => {
            vec![(Voxel::ItemWheatSeeds, 1)]
        }
        Voxel::CropBarleyStage0
        | Voxel::CropBarleyStage1
        | Voxel::CropBarleyBottomStage2
        | Voxel::CropBarleyTopStage2 => vec![(Voxel::ItemBarleySeeds, 1)],
        Voxel::CropTomatoesBuddingStage0
        | Voxel::CropTomatoesBuddingStage1
        | Voxel::CropTomatoesBuddingStage2
        | Voxel::CropTomatoesVineStage0
        | Voxel::CropTomatoesVineStage1
        | Voxel::CropTomatoesVineStage2 => vec![(Voxel::ItemTomatoSeeds, 1)],
        Voxel::CropRiceStage0
        | Voxel::CropRiceStage1
        | Voxel::CropRiceStage2
        | Voxel::CropRiceStage3
        | Voxel::CropRiceSupporting
        | Voxel::CropRicePaniclesStage0
        | Voxel::CropRicePaniclesStage1
        | Voxel::CropRicePaniclesStage2 => vec![(Voxel::DropRicePanicle, 1)],

        // Cucurbit Stems
        Voxel::CropMelonStemStage0
        | Voxel::CropMelonStemStage1
        | Voxel::CropMelonStemStage2
        | Voxel::CropMelonStemAttached => vec![(Voxel::ItemMelonSeeds, 1)],
        Voxel::CropPumpkinStemStage0
        | Voxel::CropPumpkinStemStage1
        | Voxel::CropPumpkinStemStage2
        | Voxel::CropPumpkinStemAttached => vec![(Voxel::ItemPumpkinSeeds, 1)],

        // Cucurbit Fruit Blocks
        Voxel::MelonBlock | Voxel::WildMelon => {
            let slices = (next_rand() % 5) + 3; // 3..7 slices
            vec![(Voxel::ItemMelonSlice, slices)]
        }
        Voxel::PumpkinBlock | Voxel::WildPumpkin => {
            let slices = (next_rand() % 3) + 2; // 2..4 slices
            let seeds = (next_rand() % 3) + 1; // 1..3 seeds
            vec![
                (Voxel::ItemPumpkinSlice, slices),
                (Voxel::ItemPumpkinSeeds, seeds),
            ]
        }

        // Ancestral Wild Varieties
        Voxel::WildCarrots => vec![(Voxel::ItemCarrot, 2)],
        Voxel::WildPotatoes => vec![(Voxel::ItemPotato, 2)],
        Voxel::WildBeetroots => vec![(Voxel::ItemBeetroot, 1), (Voxel::ItemBeetrootSeeds, 1)],
        Voxel::WildOnions => vec![(Voxel::ItemOnion, 2)],
        Voxel::WildGarlic => vec![(Voxel::ItemGarlicBulb, 2)],
        Voxel::WildCabbages => vec![(Voxel::ItemCabbage, 1), (Voxel::ItemCabbageSeeds, 1)],
        Voxel::WildLettuce => vec![(Voxel::ItemLettuce, 2)],
        Voxel::WildTomatoes => vec![(Voxel::ItemTomato, 2), (Voxel::ItemTomatoSeeds, 1)],
        Voxel::WildWheatBottom | Voxel::WildWheatTop => {
            vec![(Voxel::ItemWheat, 1), (Voxel::ItemWheatSeeds, 1)]
        }
        Voxel::WildBarleyBottom | Voxel::WildBarleyTop => {
            vec![(Voxel::ItemBarley, 1), (Voxel::ItemBarleySeeds, 1)]
        }
        Voxel::WildRiceBottom | Voxel::WildRiceTop => vec![(Voxel::DropRicePanicle, 2)],
        Voxel::WildSugarCaneBottom | Voxel::WildSugarCaneTop => vec![(Voxel::ItemSugarCane, 2)],

        // Forest Floor Ground Loot
        Voxel::StickPile => {
            let count = (next_rand() % 3) + 1; // 1..3 sticks
            vec![(Voxel::ItemStick, count)]
        }

        // Arboreal Crops (Cocoa & Coconut)
        Voxel::CropCocoaStage2 => {
            let count = (next_rand() % 2) + 2; // 2..3 cocoa beans
            vec![(Voxel::ItemCocoaBeans, count)]
        }
        Voxel::CropCocoaStage0 | Voxel::CropCocoaStage1 => vec![(Voxel::ItemCocoaBeans, 1)],
        Voxel::CropCoconutStage2 => {
            let count = (next_rand() % 2) + 1; // 1..2 coconuts
            vec![(Voxel::ItemCoconut, count)]
        }
        Voxel::CropCoconutStage0 | Voxel::CropCoconutStage1 => vec![(Voxel::ItemCoconut, 1)],

        // Clay Blocks -> Clay Clumps
        Voxel::ClayBlue => vec![(Voxel::DropClayClumpBlue, (next_rand() % 3) + 2)],
        Voxel::ClayRed => vec![(Voxel::DropClayClumpRed, (next_rand() % 3) + 2)],

        // Organic Slime Blocks -> Slime Balls
        Voxel::SlimeGreen => vec![(Voxel::SlimeBallGreen, (next_rand() % 3) + 2)],
        Voxel::SlimeRed => vec![(Voxel::SlimeBallRed, (next_rand() % 3) + 2)],
        Voxel::SlimeBlue => vec![(Voxel::SlimeBallBlue, (next_rand() % 3) + 2)],

        // Marine Kelp -> Kelp / Bull Kelp drops
        Voxel::Kelp | Voxel::KelpPlant => vec![(Voxel::DropKelp, 1)],
        Voxel::BullKelp | Voxel::BullKelpPlant => vec![(Voxel::DropBullKelp, 1)],

        // Moss Block -> Moss Clumps (MossCarpet still drops itself)
        Voxel::MossForest => vec![(Voxel::DropMossClump, (next_rand() % 3) + 2)],

        // Flesh Blocks -> Tallow drops (rendered animal fat)

        // Mud Block -> Mud Clumps
        Voxel::Mud => vec![(Voxel::DropMudClump, (next_rand() % 3) + 2)],

        // Snow, Poop, BeeNest & BoneBlock -> Drops
        Voxel::SnowBlock => vec![(Voxel::DropSnowPile, (next_rand() % 3) + 2)],
        Voxel::PoopBlock => vec![(Voxel::DropPoop, (next_rand() % 3) + 2)],
        Voxel::BeeNest => vec![(Voxel::DropHoneycomb, (next_rand() % 3) + 1)],
        Voxel::BoneBlock => vec![(Voxel::DropBone, (next_rand() % 3) + 2)],

        // Raw Ore Blocks -> Raw Ore Drops
        Voxel::OreCoalRaw => vec![(Voxel::DropRawCoal, (next_rand() % 2) + 1)],
        Voxel::OreCopperRaw => vec![(Voxel::DropRawCopper, (next_rand() % 2) + 1)],
        Voxel::OreIronRaw => vec![(Voxel::DropRawIron, (next_rand() % 2) + 1)],
        Voxel::OreSilverRaw => vec![(Voxel::DropRawSilver, (next_rand() % 2) + 1)],
        Voxel::OreGoldRaw => vec![(Voxel::DropRawGold, (next_rand() % 2) + 1)],
        Voxel::OreSulfurRaw => vec![(Voxel::DropRawSulfur, (next_rand() % 2) + 1)],
        Voxel::OreUraniumRaw => vec![(Voxel::DropRawUranium, (next_rand() % 2) + 1)],

        // Rough Gem Blocks -> Gem Drops
        Voxel::GemDiamondRough => vec![(Voxel::DropGemDiamond, 1)],
        Voxel::GemEmeraldRough => vec![(Voxel::DropGemEmerald, 1)],
        Voxel::GemJadeRough => vec![(Voxel::DropGemJade, 1)],
        Voxel::GemRubyRough => vec![(Voxel::DropGemRuby, 1)],
        Voxel::GemSapphireRough => vec![(Voxel::DropGemSapphire, 1)],
        Voxel::GemTopazRough => vec![(Voxel::DropGemTopaz, 1)],

        // Crystal Clusters & Solid Blocks -> Crystal Shards
        Voxel::CrystalAmethystCluster => {
            vec![(Voxel::DropCrystalAmethystShard, (next_rand() % 2) + 1)]
        }
        Voxel::CrystalAmethystGlinted | Voxel::CrystalAmethystBlock => {
            vec![(Voxel::DropCrystalAmethystShard, (next_rand() % 2) + 2)]
        }
        Voxel::CrystalAquamarineCluster => {
            vec![(Voxel::DropCrystalAquamarineShard, (next_rand() % 2) + 1)]
        }
        Voxel::CrystalAquamarineGlinted | Voxel::CrystalAquamarineBlock => {
            vec![(Voxel::DropCrystalAquamarineShard, (next_rand() % 2) + 2)]
        }
        Voxel::CrystalCitrineCluster => {
            vec![(Voxel::DropCrystalCitrineShard, (next_rand() % 2) + 1)]
        }
        Voxel::CrystalCitrineGlinted | Voxel::CrystalCitrineBlock => {
            vec![(Voxel::DropCrystalCitrineShard, (next_rand() % 2) + 2)]
        }

        // Wild Berry Bushes -> Sweet Berries / Blueberries
        Voxel::WildSweetBerries => vec![(Voxel::FoodSweetBerries, (next_rand() % 2) + 2)],
        Voxel::WildBlueBerries => vec![(Voxel::FoodBlueBerries, (next_rand() % 2) + 2)],

        // Tree Leaves (without shears): nothing by default, occasional sticks, and apples from Oak
        v if v.is_leaves() => {
            let mut leaf_drops = Vec::new();
            if next_rand() % 100 < 18 {
                leaf_drops.push((Voxel::ItemStick, 1));
            }
            if v == Voxel::OakLeaves && next_rand() % 100 < 8 {
                leaf_drops.push((Voxel::FoodApple, 1));
            }
            leaf_drops
        }

        // Lit Candle drops unlit Candle
        Voxel::CandleLit => vec![(Voxel::Candle, 1)],

        // Default: block drops itself
        _ => vec![(voxel, 1)],
    }
}
