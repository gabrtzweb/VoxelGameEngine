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
            vec![(Voxel::FoodCarrot, 1 + bonus)]
        }
        Voxel::CropPotatoesStage3 => {
            let bonus = (next_rand() % 3) + 1;
            vec![(Voxel::FoodPotato, 1 + bonus)]
        }
        Voxel::CropBeetrootsStage3 => {
            let seeds = (next_rand() % 3) + 1;
            vec![(Voxel::FoodBeetroot, 1), (Voxel::DropSeedBeetroot, seeds)]
        }
        Voxel::CropOnionsStage3 => {
            let bonus = (next_rand() % 2) + 1;
            vec![(Voxel::FoodOnion, 1 + bonus)]
        }
        Voxel::CropCabbagesStage3 => {
            let seeds = (next_rand() % 3) + 1;
            vec![(Voxel::FoodCabbage, 1), (Voxel::DropSeedCabbage, seeds)]
        }
        Voxel::CropWheatStage3 => {
            let seeds = (next_rand() % 3) + 1;
            vec![(Voxel::DropWheat, 1), (Voxel::DropSeedWheat, seeds)]
        }

        // Mature double-tall crops
        Voxel::CropTomatoesStage3 | Voxel::CropBuddingTomatoesStage3 => {
            let tomatoes = (next_rand() % 3) + 1;
            let seeds = (next_rand() % 2) + 1;
            vec![
                (Voxel::FoodTomato, tomatoes),
                (Voxel::DropSeedTomato, seeds),
            ]
        }
        Voxel::CropRicePaniclesStage3 => {
            let panicles = (next_rand() % 3) + 2;
            vec![(Voxel::DropRicePanicle, panicles)]
        }

        // Immature crops (drop seed recovery)
        Voxel::CropCarrotsStage0 | Voxel::CropCarrotsStage1 | Voxel::CropCarrotsStage2 => {
            vec![(Voxel::FoodCarrot, 1)]
        }
        Voxel::CropPotatoesStage0 | Voxel::CropPotatoesStage1 | Voxel::CropPotatoesStage2 => {
            vec![(Voxel::FoodPotato, 1)]
        }
        Voxel::CropBeetrootsStage0 | Voxel::CropBeetrootsStage1 | Voxel::CropBeetrootsStage2 => {
            vec![(Voxel::DropSeedBeetroot, 1)]
        }
        Voxel::CropOnionsStage0 | Voxel::CropOnionsStage1 | Voxel::CropOnionsStage2 => {
            vec![(Voxel::FoodOnion, 1)]
        }
        Voxel::CropCabbagesStage0 | Voxel::CropCabbagesStage1 | Voxel::CropCabbagesStage2 => {
            vec![(Voxel::DropSeedCabbage, 1)]
        }
        Voxel::CropWheatStage0 | Voxel::CropWheatStage1 | Voxel::CropWheatStage2 => {
            vec![(Voxel::DropSeedWheat, 1)]
        }
        Voxel::CropBuddingTomatoesStage0
        | Voxel::CropBuddingTomatoesStage1
        | Voxel::CropBuddingTomatoesStage2
        | Voxel::CropTomatoesStage0
        | Voxel::CropTomatoesStage1
        | Voxel::CropTomatoesStage2 => vec![(Voxel::DropSeedTomato, 1)],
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
        | Voxel::CropMelonStemAttached => vec![(Voxel::DropSeedMelon, 1)],
        Voxel::CropPumpkinStemStage0
        | Voxel::CropPumpkinStemStage1
        | Voxel::CropPumpkinStemStage2
        | Voxel::CropPumpkinStemAttached => vec![(Voxel::DropSeedPumpkin, 1)],

        // Cucurbit Fruit Blocks
        Voxel::MelonBlock => {
            let slices = (next_rand() % 5) + 3; // 3..7 slices
            vec![(Voxel::FoodMelonSlice, slices)]
        }
        Voxel::PumpkinBlock => {
            let slices = (next_rand() % 3) + 2; // 2..4 slices
            let seeds = (next_rand() % 3) + 1; // 1..3 seeds
            vec![
                (Voxel::FoodPumpkinSlice, slices),
                (Voxel::DropSeedPumpkin, seeds),
            ]
        }

        // Ancestral Wild Varieties
        Voxel::WildCarrots => vec![(Voxel::FoodCarrot, 2)],
        Voxel::WildPotatoes => vec![(Voxel::FoodPotato, 2)],
        Voxel::WildBeetroots => vec![(Voxel::FoodBeetroot, 1), (Voxel::DropSeedBeetroot, 1)],
        Voxel::WildOnions => vec![(Voxel::FoodOnion, 2)],
        Voxel::WildCabbages => vec![(Voxel::FoodCabbage, 1), (Voxel::DropSeedCabbage, 1)],
        Voxel::WildTomatoes => vec![(Voxel::FoodTomato, 2), (Voxel::DropSeedTomato, 1)],
        Voxel::WildWheat => {
            vec![(Voxel::DropWheat, 1), (Voxel::DropSeedWheat, 1)]
        }
        Voxel::WildRiceBody | Voxel::WildRiceTip => vec![(Voxel::DropRicePanicle, 2)],
        Voxel::WildSugarCaneBody | Voxel::WildSugarCaneTip => vec![(Voxel::DropSugarCane, 2)],

        // Forest Floor Ground Loot
        Voxel::StickPile => {
            let count = (next_rand() % 3) + 1; // 1..3 sticks
            vec![(Voxel::DropStick, count)]
        }

        // Arboreal Crops (Cocoa & Coconut)
        Voxel::CropCocoaStage2 => {
            let count = (next_rand() % 2) + 2; // 2..3 cocoa beans
            vec![(Voxel::CraftCocoaBeans, count)]
        }
        Voxel::CropCocoaStage0 | Voxel::CropCocoaStage1 => vec![(Voxel::CraftCocoaBeans, 1)],
        Voxel::CropCoconutStage3 => {
            let count = (next_rand() % 2) + 1; // 1..2 coconuts
            vec![(Voxel::DropCoconut, count)]
        }
        Voxel::CropCoconutStage1 | Voxel::CropCoconutStage2 => vec![(Voxel::DropCoconut, 1)],
        Voxel::CropHangingAppleStage3 => vec![(Voxel::FoodApple, (next_rand() % 2) + 1)],
        Voxel::CropHangingAppleStage1 | Voxel::CropHangingAppleStage2 => {
            vec![(Voxel::FoodApple, 1)]
        }
        Voxel::CropHangingLemonStage3 => vec![(Voxel::FoodLemon, (next_rand() % 2) + 1)],
        Voxel::CropHangingLemonStage1 | Voxel::CropHangingLemonStage2 => {
            vec![(Voxel::FoodLemon, 1)]
        }
        Voxel::CropHangingOrangeStage3 => vec![(Voxel::FoodOrange, (next_rand() % 2) + 1)],
        Voxel::CropHangingOrangeStage1 | Voxel::CropHangingOrangeStage2 => {
            vec![(Voxel::FoodOrange, 1)]
        }
        Voxel::CropHangingPearStage3 => vec![(Voxel::FoodPear, (next_rand() % 2) + 1)],
        Voxel::CropHangingPearStage1 | Voxel::CropHangingPearStage2 => vec![(Voxel::FoodPear, 1)],

        // Clay Blocks -> Clay Clumps
        Voxel::ClayBluish => vec![(Voxel::DropClayBallBluish, (next_rand() % 3) + 2)],
        Voxel::ClayReddish => vec![(Voxel::DropClayBallReddish, (next_rand() % 3) + 2)],

        // Organic Slime, Jelly & Honey Blocks -> Drops
        Voxel::SlimeGreen => vec![(Voxel::DropSlimeBallGreen, (next_rand() % 3) + 2)],
        Voxel::SlimeRed => vec![(Voxel::DropSlimeBallRed, (next_rand() % 3) + 2)],
        Voxel::SlimeBlue => vec![(Voxel::DropSlimeBallBlue, (next_rand() % 3) + 2)],
        Voxel::JellyBlock => vec![(Voxel::DropJelly, (next_rand() % 3) + 2)],
        Voxel::HoneyBlock => vec![(Voxel::DropHoneycomb, (next_rand() % 3) + 2)],

        // Marine Algae & Pondweed -> placeable items
        Voxel::AlgaeKelp | Voxel::AlgaeKelpPlant => vec![(Voxel::AlgaeKelp, 1)],
        Voxel::AlgaeBullwhip | Voxel::AlgaeBullwhipPlant => vec![(Voxel::AlgaeBullwhip, 1)],
        Voxel::AlgaeDelesseria | Voxel::AlgaeDelesseriaPlant => {
            vec![(Voxel::AlgaeDelesseria, 1)]
        }
        Voxel::AlgaeSargassum | Voxel::AlgaeSargassumPlant => {
            vec![(Voxel::AlgaeSargassum, 1)]
        }
        Voxel::AquaPondweed | Voxel::AquaPondweedPlant | Voxel::AquaPondweedMat => {
            vec![(Voxel::AquaPondweed, 1)]
        }

        // Moss Blocks -> Moss Clumps (MossCarpet still drops itself)
        Voxel::Moss => vec![(Voxel::VegeMossClump, (next_rand() % 3) + 2)],
        Voxel::ArcticMoss => vec![(Voxel::VegeArcticMossClump, (next_rand() % 3) + 2)],

        // Sand Blocks -> Sand Piles
        Voxel::SandCommon | Voxel::SeagrassSand => {
            vec![(Voxel::DropSandCommonPile, (next_rand() % 3) + 2)]
        }
        Voxel::SandDune => vec![(Voxel::DropSandDunePile, (next_rand() % 3) + 2)],
        Voxel::SandRed => vec![(Voxel::DropSandRedPile, (next_rand() % 3) + 2)],
        Voxel::SandWhite => vec![(Voxel::DropSandWhitePile, (next_rand() % 3) + 2)],

        // Grass Blocks -> Grass Clumps
        Voxel::Grass => vec![(Voxel::DropGrassClump, 1)],
        Voxel::TundraGrass => vec![(Voxel::DropTundraGrassClump, 1)],

        // Flesh Blocks -> Tallow drops (rendered animal fat)

        // Mud Block -> Mud Clumps
        Voxel::Mud => vec![(Voxel::DropMudClump, (next_rand() % 3) + 2)],

        // Snow, Poop, BeeNest & BoneBlock -> Drops
        Voxel::Snow => vec![(Voxel::DropSnowPile, (next_rand() % 3) + 2)],
        Voxel::PoopBlock => vec![(Voxel::DropPoop, (next_rand() % 3) + 2)],
        Voxel::PoopPile => vec![(Voxel::DropPoop, 1)],
        Voxel::BeeNest => vec![(Voxel::DropHoneycomb, (next_rand() % 3) + 1)],
        Voxel::BoneBlock => vec![(Voxel::DropBone, (next_rand() % 3) + 2)],

        // Raw Ore Blocks & Ore Clusters -> Raw Ore Drops
        Voxel::OreCoal | Voxel::OreCoalCluster => {
            vec![(Voxel::DropRawCoal, (next_rand() % 2) + 1)]
        }
        Voxel::OreCopper | Voxel::OreCopperCluster => {
            vec![(Voxel::DropRawCopper, (next_rand() % 2) + 1)]
        }
        Voxel::OreIron | Voxel::OreIronCluster => {
            vec![(Voxel::DropRawIron, (next_rand() % 2) + 1)]
        }
        Voxel::OreSilver | Voxel::OreSilverCluster => {
            vec![(Voxel::DropRawSilver, (next_rand() % 2) + 1)]
        }
        Voxel::OreGold | Voxel::OreGoldCluster => {
            vec![(Voxel::DropRawGold, (next_rand() % 2) + 1)]
        }
        Voxel::OreSulfur | Voxel::OreSulfurCluster => {
            vec![(Voxel::DropRawSulfur, (next_rand() % 2) + 1)]
        }
        Voxel::OreTungsten | Voxel::OreTungstenCluster => {
            vec![(Voxel::DropRawTungsten, (next_rand() % 2) + 1)]
        }
        Voxel::OreUranium | Voxel::OreUraniumCluster => {
            vec![(Voxel::DropRawUranium, (next_rand() % 2) + 1)]
        }
        Voxel::OreZinc | Voxel::OreZincCluster => {
            vec![(Voxel::DropRawZinc, (next_rand() % 2) + 1)]
        }

        // Rough Gem Blocks & Gem Clusters -> Gem Drops
        Voxel::OreDiamond | Voxel::OreDiamondCluster => vec![(Voxel::DropGemDiamond, 1)],
        Voxel::OreEmerald | Voxel::OreEmeraldCluster => vec![(Voxel::DropGemEmerald, 1)],
        Voxel::OreJade | Voxel::OreJadeCluster => vec![(Voxel::DropGemJade, 1)],
        Voxel::OreRuby | Voxel::OreRubyCluster => vec![(Voxel::DropGemRuby, 1)],
        Voxel::OreSapphire | Voxel::OreSapphireCluster => vec![(Voxel::DropGemSapphire, 1)],
        Voxel::OreTopaz | Voxel::OreTopazCluster => vec![(Voxel::DropGemTopaz, 1)],

        // Crystal Clusters & Solid Blocks -> Crystal Shards
        Voxel::CrystalAmethystCluster => {
            vec![(Voxel::DropCrystalAmethystShard, (next_rand() % 2) + 1)]
        }
        Voxel::CrystalAmethystGlinted
        | Voxel::CrystalAmethystSolid
        | Voxel::CrystalAmethystGlintedSolid => {
            vec![(Voxel::DropCrystalAmethystShard, (next_rand() % 2) + 2)]
        }
        Voxel::CrystalAquamarineCluster => {
            vec![(Voxel::DropCrystalAquamarineShard, (next_rand() % 2) + 1)]
        }
        Voxel::CrystalAquamarineGlinted
        | Voxel::CrystalAquamarineSolid
        | Voxel::CrystalAquamarineGlintedSolid => {
            vec![(Voxel::DropCrystalAquamarineShard, (next_rand() % 2) + 2)]
        }
        Voxel::CrystalCitrineCluster => {
            vec![(Voxel::DropCrystalCitrineShard, (next_rand() % 2) + 1)]
        }
        Voxel::CrystalCitrineGlinted
        | Voxel::CrystalCitrineSolid
        | Voxel::CrystalCitrineGlintedSolid => {
            vec![(Voxel::DropCrystalCitrineShard, (next_rand() % 2) + 2)]
        }
        Voxel::CrystalQuartzCluster => {
            vec![(Voxel::DropCrystalQuartzShard, (next_rand() % 2) + 1)]
        }
        Voxel::CrystalQuartzGlinted
        | Voxel::CrystalQuartzSolid
        | Voxel::CrystalQuartzGlintedSolid => {
            vec![(Voxel::DropCrystalQuartzShard, (next_rand() % 2) + 2)]
        }

        // Tree Leaves (without shears): nothing by default, occasional sticks
        v if v.is_leaves() => {
            let mut leaf_drops = Vec::new();
            if next_rand() % 100 < 18 {
                leaf_drops.push((Voxel::DropStick, 1));
            }
            leaf_drops
        }

        // Lit Candles & Placed 3D items -> canonical items
        Voxel::CandleLit => vec![(Voxel::Candle, 1)],
        Voxel::CandleHolderLit => vec![(Voxel::CandleHolder, 1)],
        Voxel::DecoBook | Voxel::DecoBookOpen => vec![(Voxel::ItemBook, 1)],
        Voxel::DecoBucketCeramic => vec![(Voxel::ToolBucketCeramicEmpty, 1)],
        Voxel::DecoBucketIron => vec![(Voxel::ToolBucketIronEmpty, 1)],
        Voxel::DecoBucketWood => vec![(Voxel::ToolBucketWoodEmpty, 1)],
        Voxel::DecoExplosive => vec![(Voxel::ToolThrowableExplosives, 1)],

        // Default: block drops itself
        _ => vec![(voxel, 1)],
    }
}
