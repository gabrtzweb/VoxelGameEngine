use bevy::prelude::*;

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    PartialOrd,
    Ord,
    Default,
    Reflect,
    serde::Serialize,
    serde::Deserialize,
)]
#[reflect(Default)]
#[repr(u16)]
pub enum Voxel {
    #[default]
    Air = 0,
    Occupied = 1,
    WaterOccupied = 2,
    FrostBlueIce = 3,
    FrostIce = 4,
    FrostIcePacked = 5,
    LiquidAcid = 6,
    LiquidBlood = 7,
    LiquidCoreMagma = 8,
    LiquidLava = 9,
    LiquidMolten = 10,
    LiquidOoze = 11,
    LiquidSludge = 12,
    LiquidSpringWater = 13,
    LiquidTar = 14,
    LiquidWater = 15,
    CalicheCoarse = 16,
    CalicheDirt = 17,
    ClayBlue = 18,
    ClayRed = 19,
    GravelDirty = 20,
    GravelSandy = 21,
    GravelSnowy = 22,
    LateriteCoarse = 23,
    LateriteDirt = 24,
    LoamCoarse = 25,
    LoamDirt = 26,
    Grass = 27,
    Mud = 28,
    Mulch = 29,
    LoamTilled = 30,
    MossForest = 31,
    PeatCoarse = 32,
    PeatDirt = 33,
    PeatTilled = 34,
    PermafrostCoarse = 35,
    PermafrostDirt = 36,
    SandCommon = 37,
    SandDune = 38,
    SandRed = 39,
    SandWhite = 40,
    SiltCoarse = 41,
    SiltDirt = 42,
    SiltTilled = 43,
    SnowBlock = 44,
    Andesite = 45,
    Argillite = 46,
    Basalt = 47,
    CobbledAndesite = 48,
    CobbledArgillite = 49,
    CobbledBasalt = 50,
    CobbledFlintstone = 51,
    CobbledGabbro = 52,
    CobbledGranite = 53,
    CobbledLimestone = 54,
    CobbledMagma = 55,
    CobbledMantle = 56,
    CobbledMarble = 57,
    CobbledSlate = 58,
    Gabbro = 59,
    Granite = 60,
    Limestone = 61,
    Magma = 62,
    Mantle = 63,
    Marble = 64,
    MossyCobbledAndesite = 65,
    MossyCobbledArgillite = 66,
    MossyCobbledBasalt = 67,
    MossyCobbledFlintstone = 68,
    MossyCobbledGabbro = 69,
    MossyCobbledGranite = 70,
    MossyCobbledLimestone = 71,
    MossyCobbledMarble = 72,
    MossyCobbledSlate = 73,
    FlintstonePebble = 74,
    AndesitePebble = 75,
    ArgillitePebble = 76,
    BasaltPebble = 77,
    GabbroPebble = 78,
    GranitePebble = 79,
    LimestonePebble = 80,
    MarblePebble = 81,
    SlatePebble = 82,
    Slate = 83,
    AcaciaLeaves = 84,
    AcaciaLeavesDead = 85,
    AcaciaLog = 86,
    AcaciaPlanks = 87,
    AcaciaWood = 88,
    BambooLeaves = 89,
    BambooPlanks = 90,
    BambooStalk = 91,
    BirchLeaves = 92,
    BirchLeavesDead = 93,
    BirchLog = 94,
    BirchPlanks = 95,
    BirchWood = 96,
    CherryLeaves = 97,
    CherryLeavesDead = 98,
    CherryLog = 99,
    CherryPlanks = 100,
    CherryWood = 101,
    MahoganyLeaves = 102,
    MahoganyLeavesDead = 103,
    MahoganyLog = 104,
    MahoganyPlanks = 105,
    MahoganyWood = 106,
    MangroveLeaves = 107,
    MangroveLeavesDead = 108,
    MangroveLog = 109,
    MangrovePlanks = 110,
    MangroveRoots = 111,
    MangroveWood = 112,
    MapleLeavesDead = 113,
    MapleLeavesOrange = 114,
    MapleLeavesRed = 115,
    MapleLeavesYellow = 116,
    MapleLog = 117,
    MaplePlanks = 118,
    MapleWood = 119,
    OakLeaves = 120,
    OakLeavesDead = 121,
    OakLog = 122,
    OakPlanks = 123,
    OakWood = 124,
    PalmLeaves = 125,
    PalmLeavesDead = 126,
    PalmLog = 127,
    PalmPlanks = 128,
    PalmWood = 129,
    PineLeaves = 130,
    PineLeavesDead = 131,
    PineLog = 132,
    PinePlanks = 133,
    PineWood = 134,
    WillowLeaves = 135,
    WillowLeavesDead = 136,
    WillowLog = 137,
    WillowPlanks = 138,
    WillowWood = 139,
    GemDiamondRough = 140,
    GemEmeraldRough = 141,
    GemJadeRough = 142,
    GemRubyRough = 143,
    GemSapphireRough = 144,
    GemTopazRough = 145,
    OreCoalRaw = 146,
    OreCopperRaw = 147,
    OreGoldRaw = 148,
    OreIronRaw = 149,
    OreSilverRaw = 150,
    OreSulfurRaw = 151,
    OreUraniumRaw = 152,
    CaveCalcite = 153,
    CaveKarst = 154,
    Obsidian = 155,
    CrystalAmethystBlock = 156,
    CrystalAmethystCluster = 157,
    CrystalAmethystGlinted = 158,
    CrystalAquamarineBlock = 159,
    CrystalAquamarineCluster = 160,
    CrystalAquamarineGlinted = 161,
    CrystalCitrineBlock = 162,
    CrystalCitrineCluster = 163,
    CrystalCitrineGlinted = 164,
    FossilAmber = 165,
    FossilBitumen = 166,
    FossilBones = 167,
    FossilMatrix = 168,
    SpeleothemBlueIce = 169,
    SpeleothemCalcite = 170,
    SpeleothemKarst = 171,
    BoneWorms = 172,
    BubbleCoral = 173,
    BubbleCoralFan = 174,
    BullKelp = 175,
    Coralstone = 176,
    Delesseria = 177,
    FireCoral = 178,
    FireCoralFan = 179,
    GeothermalVent = 180,
    HornCoral = 181,
    HornCoralFan = 182,
    Kelp = 183,
    RedAlgae = 184,
    Reefstone = 185,
    Sargassum = 186,
    KelpPlant = 187,
    Seagrass = 188,
    Seaweed = 189,
    SpikeCoral = 190,
    SpikeCoralFan = 191,
    BullKelpPlant = 192,
    StaghornCoral = 193,
    StaghornCoralFan = 194,
    SunCoral = 195,
    SunCoralFan = 196,
    TubeCoral = 197,
    TubeCoralFan = 198,
    AntHill = 199,
    AntHillOpen = 200,
    BeeNest = 201,
    BirdNest = 202,
    BoneBlock = 203,
    Cobweb = 204,
    HayNest = 205,
    PoopBlock = 206,
    SilkCocoon = 207,
    SlimeGreen = 208,
    SlimeRed = 209,
    SlimeBlue = 210,
    SpiderEgg = 211,
    AndesiteBricks = 212,
    ArgilliteBricks = 213,
    Barrel = 214,
    BasaltBricks = 215,
    Bookshelf = 216,
    BookshelfEmpty = 217,
    BrickBlue = 218,
    BrickRed = 219,
    Crate = 220,
    EmitLampBlue = 221,
    EmitLampGreen = 222,
    EmitLampRed = 223,
    EmitLampWarm = 224,
    EmitTorchBlue = 225,
    EmitTorchFire = 226,
    EmitTorchGreen = 227,
    EmitTorchRed = 228,
    EmitTorchWarm = 229,
    Fabric = 230,
    GabbroBricks = 231,
    GraniteBricks = 232,
    LimestoneBricks = 233,
    MarbleBricks = 234,
    PathDirty = 235,
    PathSandy = 236,
    PathSnowy = 237,
    PathStony = 238,
    Plaster = 239,
    Shingles = 240,
    SlateBricks = 241,
    Wool = 242,
    FungiAmanita = 243,
    FungiAmanitaCap = 244,
    FungiInside = 245,
    FungiPorcini = 246,
    FungiPorciniCap = 247,
    FungiStem = 248,
    VegeWildgrass = 249,
    VegeDrygrass = 250,
    VegeBluffGrass = 251,
    VegeMossgrass = 252,
    VegeTallWildgrassBottom = 253,
    VegeTallWildgrassTop = 254,
    VegeSeaOatsBottom = 255,
    VegeSeaOatsTop = 256,
    VegeFern = 257,
    VegeBracken = 258,
    VegeTallFernBottom = 259,
    VegeTallFernTop = 260,
    VegeTallJungleFernBottom = 261,
    VegeTallJungleFernTop = 262,
    VegeBush = 263,
    VegeRedShrub = 264,
    VegeDeadBush = 265,
    VegeBarrelCactus = 266,
    VegePricklyPearCactus = 267,
    VegeCactus = 268,
    VegeCattailBottom = 269,
    VegeCattailTop = 270,
    VegeLilyPad = 271,
    VegeVines = 272,
    VegeHangingMoss = 273,
    VegeHangingRoots = 274,
    VegeLichen = 275,
    VegeCaveGrowths = 276,
    VegeGrainyCaveGrowths = 277,
    VegeCaveHyssop = 278,
    VegeCaveVines = 279,
    VegeCaveVinesPlant = 280,
    FlowerAllium = 281,
    FlowerBlueHydrangeaBottom = 282,
    FlowerBlueHydrangeaTop = 283,
    FlowerBlueOrchid = 284,
    FlowerCactusFlower = 285,
    FlowerClover = 286,
    FlowerCornflower = 287,
    FlowerDandelion = 288,
    FlowerFoxgloveBottom = 289,
    FlowerFoxgloveTop = 290,
    FlowerGardeniaBottom = 291,
    FlowerGardeniaTop = 292,
    FlowerGlobeMallow = 293,
    FlowerHibiscus = 294,
    FlowerIris = 295,
    FlowerLavender = 296,
    FlowerLilacBottom = 297,
    FlowerLilacTop = 298,
    FlowerLilyOfTheValley = 299,
    FlowerMarigold = 300,
    FlowerOrangeTulip = 301,
    FlowerOrchid = 302,
    FlowerOxeyeDaisy = 303,
    FlowerPeonyBottom = 304,
    FlowerPeonyTop = 305,
    FlowerPinkTulip = 306,
    FlowerPoppy = 307,
    FlowerRoseBushBottom = 308,
    FlowerRoseBushTop = 309,
    FlowerSnapdragonBottom = 310,
    FlowerSnapdragonTop = 311,
    TreeCharredLog = 312,
    TreeCharredBark = 313,
    TreeCharredPlanks = 314,
    ElementFire = 315,
    AndesiteRubble = 316,
    ArgilliteRubble = 317,
    BasaltRubble = 318,
    GabbroRubble = 319,
    GraniteRubble = 320,
    LimestoneRubble = 321,
    MarbleRubble = 322,
    SlateRubble = 323,
    ObsidianSpike = 324,
    Flintstone = 325,
    FlintstoneRubble = 326,
    // Agricultural Cultivars & Items (Phase 12)
    CropCarrotsStage0 = 327,
    CropCarrotsStage1 = 328,
    CropCarrotsStage2 = 329,
    CropCarrotsStage3 = 330,
    CropPotatoesStage0 = 331,
    CropPotatoesStage1 = 332,
    CropPotatoesStage2 = 333,
    CropPotatoesStage3 = 334,
    CropBeetrootsStage0 = 335,
    CropBeetrootsStage1 = 336,
    CropBeetrootsStage2 = 337,
    CropBeetrootsStage3 = 338,
    CropOnionsStage0 = 339,
    CropOnionsStage1 = 340,
    CropOnionsStage2 = 341,
    CropOnionsStage3 = 342,
    CropGarlicStage0 = 343,
    CropGarlicStage1 = 344,
    CropGarlicStage2 = 345,
    CropGarlicStage3 = 346,
    CropCabbagesStage0 = 347,
    CropCabbagesStage1 = 348,
    CropCabbagesStage2 = 349,
    CropCabbagesStage3 = 350,
    CropLettuceStage0 = 351,
    CropLettuceStage1 = 352,
    CropLettuceStage2 = 353,
    CropLettuceStage3 = 354,
    CropWheatStage0 = 355,
    CropWheatStage1 = 356,
    CropWheatStage2 = 357,
    CropWheatStage3 = 358,
    CropBarleyStage0 = 359,
    CropBarleyStage1 = 360,
    CropBarleyBottomStage2 = 361,
    CropBarleyTopStage2 = 362,
    CropBarleyBottomStage3 = 363,
    CropBarleyTopStage3 = 364,
    CropTomatoesBuddingStage0 = 365,
    CropTomatoesBuddingStage1 = 366,
    CropTomatoesBuddingStage2 = 367,
    CropTomatoesBuddingStage3 = 368,
    CropTomatoesVineStage0 = 369,
    CropTomatoesVineStage1 = 370,
    CropTomatoesVineStage2 = 371,
    CropTomatoesVineStage3 = 372,
    CropRiceStage0 = 373,
    CropRiceStage1 = 374,
    CropRiceStage2 = 375,
    CropRiceStage3 = 376,
    CropRiceSupporting = 377,
    CropRicePaniclesStage0 = 378,
    CropRicePaniclesStage1 = 379,
    CropRicePaniclesStage2 = 380,
    CropRicePaniclesStage3 = 381,
    CropMelonStemStage0 = 382,
    CropMelonStemStage1 = 383,
    CropMelonStemStage2 = 384,
    CropMelonStemAttached = 385,
    CropPumpkinStemStage0 = 386,
    CropPumpkinStemStage1 = 387,
    CropPumpkinStemStage2 = 388,
    CropPumpkinStemAttached = 389,
    MelonBlock = 390,
    PumpkinBlock = 391,
    WildCarrots = 392,
    WildPotatoes = 393,
    WildBeetroots = 394,
    WildOnions = 395,
    WildGarlic = 396,
    WildCabbages = 397,
    WildLettuce = 398,
    WildTomatoes = 399,
    WildWheatBottom = 400,
    WildWheatTop = 401,
    WildBarleyBottom = 402,
    WildBarleyTop = 403,
    WildRiceBottom = 404,
    WildRiceTop = 405,
    WildSugarCaneBottom = 406,
    WildSugarCaneTop = 407,
    WildMelon = 408,
    WildPumpkin = 409,
    ItemWheatSeeds = 410,
    ItemBarleySeeds = 411,
    ItemBeetrootSeeds = 412,
    ItemCabbageSeeds = 413,
    ItemTomatoSeeds = 414,
    ItemMelonSeeds = 415,
    ItemPumpkinSeeds = 416,
    ItemWheat = 417,
    ItemBarley = 418,
    ItemRice = 419,
    ItemCarrot = 420,
    ItemPotato = 421,
    ItemBeetroot = 422,
    ItemOnion = 423,
    ItemGarlicBulb = 424,
    ItemCabbage = 425,
    ItemLettuce = 426,
    ItemTomato = 427,
    ItemMelonSlice = 428,
    ItemPumpkinSlice = 429,
    ItemSugarCane = 430,
    ItemSugar = 431,
    ItemBoneMeal = 432,
    StickPile = 433,
    ItemStick = 434,
    CropCocoaStage0 = 435,
    CropCocoaStage1 = 436,
    CropCocoaStage2 = 437,
    CropCoconutStage0 = 438,
    CropCoconutStage1 = 439,
    CropCoconutStage2 = 440,
    ItemCocoaBeans = 441,
    ItemCoconut = 442,
    VegeLeafLitter = 443,
    EmitLampBlueOff = 444,
    EmitLampGreenOff = 445,
    EmitLampRedOff = 446,
    EmitLampWarmOff = 447,
    Campfire = 448,
    CampfireUnlit = 449,
    MossCarpet = 450,
    ItemFlintShard = 451,
    ItemPlantFiber = 452,
    ItemPlantString = 453,
    ToolFireStarter = 454,
    ToolFlintAxe = 455,
    ToolFlintHammer = 456,
    ToolFlintHoe = 457,
    ToolFlintKnife = 458,
    ToolFlintPickaxe = 459,
    ToolFlintShears = 460,
    ToolFlintShovel = 461,
    SeagrassSand = 462,
    TundraGrass = 463,
    VegeArcticMoss = 464,
    VegeArcticGrass = 465,
    TallSeagrassBottom = 466,
    TallSeagrassTop = 467,
    Terracotta = 468,
    Geyserite = 469,
    RedGeyserite = 470,
    WhiteGeyserite = 471,
    TreeCharredLogLit = 472,
    TreeCharredBarkLit = 473,
    TreeCharredPlanksLit = 474,
    Ceramic = 475,
    LiquidMilk = 476,
    // Decorative 3D Blocks
    FlowerPot = 477,
    Globe = 478,
    Candle = 479,
    CandleLit = 480,
    // Tools & Buckets
    ToolFlintSpear = 481,
    ToolCeramicBucketEmpty = 482,
    ToolCeramicBucketWater = 483,
    ToolCeramicBucketSpringWater = 484,
    ToolCeramicBucketMilk = 485,
    ToolCeramicBucketBlood = 486,
    ToolIronBucketEmpty = 487,
    ToolIronBucketWater = 488,
    ToolIronBucketSpringWater = 489,
    ToolIronBucketMilk = 490,
    ToolIronBucketLava = 491,
    ToolIronBucketCoreMagma = 492,
    ToolIronBucketMolten = 493,
    ToolIronBucketAcid = 494,
    ToolIronBucketBlood = 495,
    ToolIronBucketOoze = 496,
    ToolIronBucketSludge = 497,
    ToolIronBucketTar = 498,
    // Crafting Materials
    CraftString = 499,
    CraftCeramic = 500,
    CraftClayBrickBlue = 501,
    CraftClayBrickRed = 502,
    // World & Creature Drops
    DropClayClumpBlue = 503,
    DropClayClumpRed = 504,
    DropKelp = 505,
    DropBullKelp = 506,
    SlimeBallGreen = 507,
    SlimeBallRed = 508,
    SlimeBallBlue = 509,
    DropBone = 510,
    DropFeather = 511,
    DropLeather = 512,
    DropRabbitHide = 513,
    DropRabbitFoot = 514,
    DropRicePanicle = 515,
    DropMossClump = 516,
    DropTallow = 517,
    DropHoneycomb = 518,
    EquipQuiver = 519,
    // Mineral & Ore Crafts
    CraftCharcoal = 520,
    CraftCopperIngot = 521,
    CraftIronIngot = 522,
    CraftSilverIngot = 523,
    CraftGoldIngot = 524,
    CraftSulfurPowder = 525,
    CraftUraniumRod = 526,
    // Raw Ore, Gem, Crystal Shard & Mud Drops
    DropRawCoal = 527,
    DropRawCopper = 528,
    DropRawIron = 529,
    DropRawSilver = 530,
    DropRawGold = 531,
    DropRawSulfur = 532,
    DropRawUranium = 533,
    DropGemDiamond = 534,
    DropGemEmerald = 535,
    DropGemJade = 536,
    DropGemRuby = 537,
    DropGemSapphire = 538,
    DropGemTopaz = 539,
    DropCrystalAmethystShard = 540,
    DropCrystalAquamarineShard = 541,
    DropCrystalCitrineShard = 542,
    DropMudClump = 543,
    DropSnowPile = 544,
    DropPoop = 545,
    // Rings (4 base metals + 12 gem/crystal)
    EquipRingCopper = 546,
    EquipRingIron = 547,
    EquipRingSilver = 548,
    EquipRingGold = 549,
    EquipRingSapphire = 550,
    EquipRingCitrine = 551,
    EquipRingJade = 552,
    EquipRingDiamond = 553,
    EquipRingAmethyst = 554,
    EquipRingAquamarine = 555,
    EquipRingEmerald = 556,
    EquipRingRuby = 557,
    EquipRingTopaz = 558,
    // Wild Berry Bushes (placeable cross-billboard blocks)
    WildSweetBerries = 559,
    WildBlueBerries = 560,
    // Kitchen Containers
    CraftBowl = 561,
    CraftGlassBottle = 562,
    // Drinks
    DrinkAppleCider = 563,
    DrinkBerryJuice = 564,
    DrinkCoconutWater = 565,
    DrinkHerbalTea = 566,
    DrinkHoneyBottle = 567,
    DrinkHotCocoa = 568,
    DrinkMelonJuice = 569,
    DrinkMilkBottle = 570,
    DrinkWaterBottle = 571,
    // Foods & Dishes
    FoodApple = 572,
    FoodApplePie = 573,
    FoodApplePieSlice = 574,
    FoodBacon = 575,
    FoodBaconAndEggs = 576,
    FoodBaconCooked = 577,
    FoodBakedPotato = 578,
    FoodBeef = 579,
    FoodBeefCooked = 580,
    FoodBeetrootSoup = 581,
    FoodBlueBerries = 582,
    FoodBread = 583,
    FoodCake = 584,
    FoodCakeSlice = 585,
    FoodChicken = 586,
    FoodChickenCooked = 587,
    FoodChickenCuts = 588,
    FoodChickenCutsCooked = 589,
    FoodCod = 590,
    FoodCodCooked = 591,
    FoodCookedRice = 592,
    FoodCookie = 593,
    FoodEgg = 594,
    FoodFriedEgg = 595,
    FoodFriedRice = 596,
    FoodFruitSalad = 597,
    FoodGarlicBread = 598,
    FoodHam = 599,
    FoodHamSmoked = 600,
    FoodMixedSalad = 601,
    FoodMushroomStew = 602,
    FoodMutton = 603,
    FoodMuttonChops = 604,
    FoodMuttonChopsCooked = 605,
    FoodMuttonCooked = 606,
    FoodPorkchop = 607,
    FoodPorkchopCooked = 608,
    FoodPufferfish = 609,
    FoodRabbit = 610,
    FoodRabbitCooked = 611,
    FoodRottenFlesh = 612,
    FoodSalmon = 613,
    FoodSalmonCooked = 614,
    FoodSalmonRoll = 615,
    FoodSalmonSlice = 616,
    FoodStuffedPumpkin = 617,
    FoodSweetBerries = 618,
    FoodSweetBerryCheesecake = 619,
    FoodSweetBerryCheesecakeSlice = 620,
    FoodTropicalFish = 621,
    FoodVegetableSoup = 622,
    FoodWheatDough = 623,
}
impl Voxel {
    /// Array containing all active, non-placeholder gameplay voxels (indices 3..=901).
    pub const ALL: [Voxel; 621] = generate_all_voxels();

    /// Safely convert a `u16` id to a `Voxel` variant.
    #[inline(always)]
    pub const fn from_u16(val: u16) -> Option<Self> {
        if val <= 623 {
            // SAFETY: Voxel is #[repr(u16)] with contiguous discriminants from 0 to 901.
            Some(unsafe { std::mem::transmute::<u16, Self>(val) })
        } else {
            None
        }
    }

    #[inline(always)]
    pub const fn is_carpet(self) -> bool {
        matches!(self, Self::MossCarpet)
    }

    #[inline(always)]
    pub const fn is_campfire(self) -> bool {
        matches!(self, Self::Campfire | Self::CampfireUnlit)
    }

    #[inline(always)]
    pub const fn is_unlit_variant(self) -> bool {
        matches!(
            self,
            Self::EmitLampBlueOff
                | Self::EmitLampGreenOff
                | Self::EmitLampRedOff
                | Self::EmitLampWarmOff
                | Self::CampfireUnlit
                | Self::CandleLit
                | Self::TreeCharredLogLit
                | Self::TreeCharredBarkLit
                | Self::TreeCharredPlanksLit
        )
    }

    /// Toggles between lit/on and unlit/off states for lamps, campfires, and charred wood (empty-hand right-click).
    #[inline(always)]
    pub const fn toggle_light_state(self) -> Option<Self> {
        match self {
            Self::EmitLampBlue => Some(Self::EmitLampBlueOff),
            Self::EmitLampBlueOff => Some(Self::EmitLampBlue),
            Self::EmitLampGreen => Some(Self::EmitLampGreenOff),
            Self::EmitLampGreenOff => Some(Self::EmitLampGreen),
            Self::EmitLampRed => Some(Self::EmitLampRedOff),
            Self::EmitLampRedOff => Some(Self::EmitLampRed),
            Self::EmitLampWarm => Some(Self::EmitLampWarmOff),
            Self::EmitLampWarmOff => Some(Self::EmitLampWarm),
            Self::Campfire => Some(Self::CampfireUnlit),
            Self::CampfireUnlit => Some(Self::Campfire),
            Self::Candle => Some(Self::CandleLit),
            Self::CandleLit => Some(Self::Candle),
            Self::TreeCharredLog => Some(Self::TreeCharredLogLit),
            Self::TreeCharredLogLit => Some(Self::TreeCharredLog),
            Self::TreeCharredBark => Some(Self::TreeCharredBarkLit),
            Self::TreeCharredBarkLit => Some(Self::TreeCharredBark),
            Self::TreeCharredPlanks => Some(Self::TreeCharredPlanksLit),
            Self::TreeCharredPlanksLit => Some(Self::TreeCharredPlanks),
            _ => None,
        }
    }

    /// Normalizes secondary toggle variants back to their canonical item when picked or dropped.
    #[inline(always)]
    pub const fn canonical_item_voxel(self) -> Self {
        match self {
            Self::EmitLampBlueOff => Self::EmitLampBlue,
            Self::EmitLampGreenOff => Self::EmitLampGreen,
            Self::EmitLampRedOff => Self::EmitLampRed,
            Self::EmitLampWarmOff => Self::EmitLampWarm,
            Self::CampfireUnlit => Self::Campfire,
            Self::CandleLit => Self::Candle,
            Self::TreeCharredLogLit => Self::TreeCharredLog,
            Self::TreeCharredBarkLit => Self::TreeCharredBark,
            Self::TreeCharredPlanksLit => Self::TreeCharredPlanks,
            _ => self,
        }
    }

    #[inline(always)]
    pub const fn is_empty_bucket(self) -> bool {
        matches!(
            self,
            Self::ToolCeramicBucketEmpty | Self::ToolIronBucketEmpty
        )
    }

    /// Maps an empty ceramic or iron bucket + a target fluid voxel to the corresponding filled bucket.
    #[inline(always)]
    pub const fn bucket_filled_with(self, fluid: Self) -> Option<Self> {
        match (self, fluid) {
            // Ceramic bucket: cold / safe / organic liquids only
            (Self::ToolCeramicBucketEmpty, Self::LiquidWater | Self::WaterOccupied) => {
                Some(Self::ToolCeramicBucketWater)
            }
            (Self::ToolCeramicBucketEmpty, Self::LiquidSpringWater) => {
                Some(Self::ToolCeramicBucketSpringWater)
            }
            (Self::ToolCeramicBucketEmpty, Self::LiquidMilk) => Some(Self::ToolCeramicBucketMilk),
            (Self::ToolCeramicBucketEmpty, Self::LiquidBlood) => {
                Some(Self::ToolCeramicBucketBlood)
            }
            // Iron bucket: all 11 liquids
            (Self::ToolIronBucketEmpty, Self::LiquidWater | Self::WaterOccupied) => {
                Some(Self::ToolIronBucketWater)
            }
            (Self::ToolIronBucketEmpty, Self::LiquidSpringWater) => {
                Some(Self::ToolIronBucketSpringWater)
            }
            (Self::ToolIronBucketEmpty, Self::LiquidMilk) => Some(Self::ToolIronBucketMilk),
            (Self::ToolIronBucketEmpty, Self::LiquidLava) => Some(Self::ToolIronBucketLava),
            (Self::ToolIronBucketEmpty, Self::LiquidCoreMagma) => {
                Some(Self::ToolIronBucketCoreMagma)
            }
            (Self::ToolIronBucketEmpty, Self::LiquidMolten) => Some(Self::ToolIronBucketMolten),
            (Self::ToolIronBucketEmpty, Self::LiquidAcid) => Some(Self::ToolIronBucketAcid),
            (Self::ToolIronBucketEmpty, Self::LiquidBlood) => Some(Self::ToolIronBucketBlood),
            (Self::ToolIronBucketEmpty, Self::LiquidOoze) => Some(Self::ToolIronBucketOoze),
            (Self::ToolIronBucketEmpty, Self::LiquidSludge) => Some(Self::ToolIronBucketSludge),
            (Self::ToolIronBucketEmpty, Self::LiquidTar) => Some(Self::ToolIronBucketTar),
            _ => None,
        }
    }

    /// For a filled bucket, returns `(fluid_to_place, empty_bucket_to_return)`.
    #[inline(always)]
    pub const fn bucket_fluid(self) -> Option<(Self, Self)> {
        match self {
            Self::ToolCeramicBucketWater => Some((Self::LiquidWater, Self::ToolCeramicBucketEmpty)),
            Self::ToolCeramicBucketSpringWater => {
                Some((Self::LiquidSpringWater, Self::ToolCeramicBucketEmpty))
            }
            Self::ToolCeramicBucketMilk => Some((Self::LiquidMilk, Self::ToolCeramicBucketEmpty)),
            Self::ToolCeramicBucketBlood => Some((Self::LiquidBlood, Self::ToolCeramicBucketEmpty)),
            Self::ToolIronBucketWater => Some((Self::LiquidWater, Self::ToolIronBucketEmpty)),
            Self::ToolIronBucketSpringWater => {
                Some((Self::LiquidSpringWater, Self::ToolIronBucketEmpty))
            }
            Self::ToolIronBucketMilk => Some((Self::LiquidMilk, Self::ToolIronBucketEmpty)),
            Self::ToolIronBucketLava => Some((Self::LiquidLava, Self::ToolIronBucketEmpty)),
            Self::ToolIronBucketCoreMagma => {
                Some((Self::LiquidCoreMagma, Self::ToolIronBucketEmpty))
            }
            Self::ToolIronBucketMolten => Some((Self::LiquidMolten, Self::ToolIronBucketEmpty)),
            Self::ToolIronBucketAcid => Some((Self::LiquidAcid, Self::ToolIronBucketEmpty)),
            Self::ToolIronBucketBlood => Some((Self::LiquidBlood, Self::ToolIronBucketEmpty)),
            Self::ToolIronBucketOoze => Some((Self::LiquidOoze, Self::ToolIronBucketEmpty)),
            Self::ToolIronBucketSludge => Some((Self::LiquidSludge, Self::ToolIronBucketEmpty)),
            Self::ToolIronBucketTar => Some((Self::LiquidTar, Self::ToolIronBucketEmpty)),
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn is_bucket(self) -> bool {
        self.is_empty_bucket() || self.bucket_fluid().is_some()
    }

    #[inline(always)]
    pub const fn is_ring(self) -> bool {
        let id = self as u16;
        id >= Self::EquipRingCopper as u16 && id <= Self::EquipRingTopaz as u16
    }

    #[inline(always)]
    pub const fn is_necklace(self) -> bool {
        false
    }

    #[inline(always)]
    pub const fn is_leaf_litter(self) -> bool {
        matches!(self, Self::VegeLeafLitter)
    }

    #[inline(always)]
    pub const fn is_stick_pile(self) -> bool {
        matches!(self, Self::StickPile)
    }

    #[inline(always)]
    pub const fn is_cocoa_pod(self) -> bool {
        matches!(
            self,
            Self::CropCocoaStage0 | Self::CropCocoaStage1 | Self::CropCocoaStage2
        )
    }

    #[inline(always)]
    pub const fn is_hanging_coconut(self) -> bool {
        matches!(
            self,
            Self::CropCoconutStage0 | Self::CropCoconutStage1 | Self::CropCoconutStage2
        )
    }

    #[inline(always)]
    pub const fn is_double_tall_bottom(self) -> bool {
        matches!(
            self,
            Self::VegeTallWildgrassBottom
                | Self::TallSeagrassBottom
                | Self::VegeSeaOatsBottom
                | Self::VegeTallFernBottom
                | Self::VegeTallJungleFernBottom
                | Self::VegeCattailBottom
                | Self::FlowerBlueHydrangeaBottom
                | Self::FlowerFoxgloveBottom
                | Self::FlowerGardeniaBottom
                | Self::FlowerLilacBottom
                | Self::FlowerPeonyBottom
                | Self::FlowerRoseBushBottom
                | Self::FlowerSnapdragonBottom
                | Self::CropBarleyBottomStage2
                | Self::CropBarleyBottomStage3
                | Self::CropTomatoesBuddingStage3
                | Self::CropRiceSupporting
                | Self::WildWheatBottom
                | Self::WildBarleyBottom
                | Self::WildRiceBottom
                | Self::WildSugarCaneBottom
        )
    }

    #[inline(always)]
    pub const fn is_double_tall_top(self) -> bool {
        matches!(
            self,
            Self::VegeTallWildgrassTop
                | Self::TallSeagrassTop
                | Self::VegeSeaOatsTop
                | Self::VegeTallFernTop
                | Self::VegeTallJungleFernTop
                | Self::VegeCattailTop
                | Self::FlowerBlueHydrangeaTop
                | Self::FlowerFoxgloveTop
                | Self::FlowerGardeniaTop
                | Self::FlowerLilacTop
                | Self::FlowerPeonyTop
                | Self::FlowerRoseBushTop
                | Self::FlowerSnapdragonTop
                | Self::CropBarleyTopStage2
                | Self::CropBarleyTopStage3
                | Self::CropTomatoesVineStage0
                | Self::CropTomatoesVineStage1
                | Self::CropTomatoesVineStage2
                | Self::CropTomatoesVineStage3
                | Self::CropRicePaniclesStage0
                | Self::CropRicePaniclesStage1
                | Self::CropRicePaniclesStage2
                | Self::CropRicePaniclesStage3
                | Self::WildWheatTop
                | Self::WildBarleyTop
                | Self::WildRiceTop
                | Self::WildSugarCaneTop
        )
    }

    #[inline(always)]
    pub const fn double_tall_top_partner(self) -> Option<Voxel> {
        match self {
            Self::VegeTallWildgrassBottom => Some(Self::VegeTallWildgrassTop),
            Self::TallSeagrassBottom => Some(Self::TallSeagrassTop),
            Self::VegeSeaOatsBottom => Some(Self::VegeSeaOatsTop),
            Self::VegeTallFernBottom => Some(Self::VegeTallFernTop),
            Self::VegeTallJungleFernBottom => Some(Self::VegeTallJungleFernTop),
            Self::VegeCattailBottom => Some(Self::VegeCattailTop),
            Self::FlowerBlueHydrangeaBottom => Some(Self::FlowerBlueHydrangeaTop),
            Self::FlowerFoxgloveBottom => Some(Self::FlowerFoxgloveTop),
            Self::FlowerGardeniaBottom => Some(Self::FlowerGardeniaTop),
            Self::FlowerLilacBottom => Some(Self::FlowerLilacTop),
            Self::FlowerPeonyBottom => Some(Self::FlowerPeonyTop),
            Self::FlowerRoseBushBottom => Some(Self::FlowerRoseBushTop),
            Self::FlowerSnapdragonBottom => Some(Self::FlowerSnapdragonTop),
            Self::CropBarleyBottomStage2 => Some(Self::CropBarleyTopStage2),
            Self::CropBarleyBottomStage3 => Some(Self::CropBarleyTopStage3),
            Self::WildWheatBottom => Some(Self::WildWheatTop),
            Self::WildBarleyBottom => Some(Self::WildBarleyTop),
            Self::WildRiceBottom => Some(Self::WildRiceTop),
            Self::WildSugarCaneBottom => Some(Self::WildSugarCaneTop),
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn double_tall_bottom_partner(self) -> Option<Voxel> {
        match self {
            Self::VegeTallWildgrassTop => Some(Self::VegeTallWildgrassBottom),
            Self::TallSeagrassTop => Some(Self::TallSeagrassBottom),
            Self::VegeSeaOatsTop => Some(Self::VegeSeaOatsBottom),
            Self::VegeTallFernTop => Some(Self::VegeTallFernBottom),
            Self::VegeTallJungleFernTop => Some(Self::VegeTallJungleFernBottom),
            Self::VegeCattailTop => Some(Self::VegeCattailBottom),
            Self::FlowerBlueHydrangeaTop => Some(Self::FlowerBlueHydrangeaBottom),
            Self::FlowerFoxgloveTop => Some(Self::FlowerFoxgloveBottom),
            Self::FlowerGardeniaTop => Some(Self::FlowerGardeniaBottom),
            Self::FlowerLilacTop => Some(Self::FlowerLilacBottom),
            Self::FlowerPeonyTop => Some(Self::FlowerPeonyBottom),
            Self::FlowerRoseBushTop => Some(Self::FlowerRoseBushBottom),
            Self::FlowerSnapdragonTop => Some(Self::FlowerSnapdragonBottom),
            Self::CropBarleyTopStage2 => Some(Self::CropBarleyBottomStage2),
            Self::CropBarleyTopStage3 => Some(Self::CropBarleyBottomStage3),
            Self::CropTomatoesVineStage0
            | Self::CropTomatoesVineStage1
            | Self::CropTomatoesVineStage2
            | Self::CropTomatoesVineStage3 => Some(Self::CropTomatoesBuddingStage3),
            Self::CropRicePaniclesStage0
            | Self::CropRicePaniclesStage1
            | Self::CropRicePaniclesStage2
            | Self::CropRicePaniclesStage3 => Some(Self::CropRiceSupporting),
            Self::WildWheatTop => Some(Self::WildWheatBottom),
            Self::WildBarleyTop => Some(Self::WildBarleyBottom),
            Self::WildRiceTop => Some(Self::WildRiceBottom),
            Self::WildSugarCaneTop => Some(Self::WildSugarCaneBottom),
            _ => None,
        }
    }
}

const fn generate_all_voxels() -> [Voxel; 621] {
    let mut arr = [Voxel::Air; 621];
    let mut i = 0;
    while i < arr.len() {
        // Active gameplay blocks start at discriminant 3 (indices 3..=657)
        let id = (i + 3) as u16;
        arr[i] = unsafe { std::mem::transmute::<u16, Voxel>(id) };
        i += 1;
    }
    arr
}

const _: () = {
    assert!(Voxel::ALL[Voxel::ALL.len() - 1] as u16 == 623);
};
