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
    Gabbro = 58,
    Granite = 59,
    Limestone = 60,
    Magma = 61,
    Mantle = 62,
    Marble = 63,
    MossyCobbledAndesite = 64,
    MossyCobbledArgillite = 65,
    MossyCobbledBasalt = 66,
    MossyCobbledFlintstone = 67,
    MossyCobbledGabbro = 68,
    MossyCobbledGranite = 69,
    MossyCobbledLimestone = 70,
    MossyCobbledMarble = 71,
    FlintstonePebble = 72,
    AndesitePebble = 73,
    ArgillitePebble = 74,
    BasaltPebble = 75,
    GabbroPebble = 76,
    GranitePebble = 77,
    LimestonePebble = 78,
    MarblePebble = 79,
    AcaciaLeaves = 80,
    AcaciaLeavesDead = 81,
    AcaciaLog = 82,
    AcaciaPlanks = 83,
    AcaciaWood = 84,
    BambooLeaves = 85,
    BambooPlanks = 86,
    BambooStalk = 87,
    BirchLeaves = 88,
    BirchLeavesDead = 89,
    BirchLog = 90,
    BirchPlanks = 91,
    BirchWood = 92,
    CherryLeaves = 93,
    CherryLeavesDead = 94,
    CherryLog = 95,
    CherryPlanks = 96,
    CherryWood = 97,
    MahoganyLeaves = 98,
    MahoganyLeavesDead = 99,
    MahoganyLog = 100,
    MahoganyPlanks = 101,
    MahoganyWood = 102,
    MangroveLeaves = 103,
    MangroveLeavesDead = 104,
    MangroveLog = 105,
    MangrovePlanks = 106,
    MangroveRoots = 107,
    MangroveWood = 108,
    MapleLeavesDead = 109,
    MapleLeavesOrange = 110,
    MapleLeavesRed = 111,
    MapleLeavesYellow = 112,
    MapleLog = 113,
    MaplePlanks = 114,
    MapleWood = 115,
    OakLeaves = 116,
    OakLeavesDead = 117,
    OakLog = 118,
    OakPlanks = 119,
    OakWood = 120,
    PalmLeaves = 121,
    PalmLeavesDead = 122,
    PalmLog = 123,
    PalmPlanks = 124,
    PalmWood = 125,
    PineLeaves = 126,
    PineLeavesDead = 127,
    PineLog = 128,
    PinePlanks = 129,
    PineWood = 130,
    WillowLeaves = 131,
    WillowLeavesDead = 132,
    WillowLog = 133,
    WillowPlanks = 134,
    WillowWood = 135,
    YewLeaves = 136,
    YewLeavesDead = 137,
    YewLog = 138,
    YewPlanks = 139,
    YewWood = 140,
    GemDiamondRough = 141,
    GemEmeraldRough = 142,
    GemJadeRough = 143,
    GemRubyRough = 144,
    GemSapphireRough = 145,
    GemTopazRough = 146,
    OreCoalRaw = 147,
    OreCopperRaw = 148,
    OreGoldRaw = 149,
    OreIronRaw = 150,
    OreSilverRaw = 151,
    OreSulfurRaw = 152,
    OreUraniumRaw = 153,
    CaveCalcite = 154,
    CaveKarst = 155,
    Obsidian = 156,
    CrystalAmethystBlock = 157,
    CrystalAmethystCluster = 158,
    CrystalAmethystGlinted = 159,
    CrystalAquamarineBlock = 160,
    CrystalAquamarineCluster = 161,
    CrystalAquamarineGlinted = 162,
    CrystalCitrineBlock = 163,
    CrystalCitrineCluster = 164,
    CrystalCitrineGlinted = 165,
    FossilAmber = 166,
    FossilBitumen = 167,
    FossilBones = 168,
    FossilMatrix = 169,
    SpeleothemBlueIce = 170,
    SpeleothemCalcite = 171,
    SpeleothemKarst = 172,
    BoneWorms = 173,
    BubbleCoral = 174,
    BubbleCoralFan = 175,
    BullKelp = 176,
    Coralstone = 177,
    Delesseria = 178,
    FireCoral = 179,
    FireCoralFan = 180,
    GeothermalVent = 181,
    HornCoral = 182,
    HornCoralFan = 183,
    Kelp = 184,
    RedAlgae = 185,
    Reefstone = 186,
    Sargassum = 187,
    KelpPlant = 188,
    Seagrass = 189,
    Seaweed = 190,
    SpikeCoral = 191,
    SpikeCoralFan = 192,
    BullKelpPlant = 193,
    StaghornCoral = 194,
    StaghornCoralFan = 195,
    SunCoral = 196,
    SunCoralFan = 197,
    TubeCoral = 198,
    TubeCoralFan = 199,
    AntHill = 200,
    AntHillOpen = 201,
    BeeNest = 202,
    BirdNest = 203,
    BoneBlock = 204,
    Cobweb = 205,
    HayNest = 206,
    PoopBlock = 207,
    SilkCocoon = 208,
    SlimeGreen = 209,
    SlimeRed = 210,
    SlimeBlue = 211,
    SpiderEgg = 212,
    AndesiteBricks = 213,
    ArgilliteBricks = 214,
    Barrel = 215,
    BasaltBricks = 216,
    Bookshelf = 217,
    BookshelfEmpty = 218,
    BrickBlue = 219,
    BrickRed = 220,
    Crate = 221,
    EmitLampBlue = 222,
    EmitLampGreen = 223,
    EmitLampRed = 224,
    EmitLampWarm = 225,
    EmitTorchBlue = 226,
    EmitTorchFire = 227,
    EmitTorchGreen = 228,
    EmitTorchRed = 229,
    EmitTorchWarm = 230,
    Fabric = 231,
    GabbroBricks = 232,
    GraniteBricks = 233,
    LimestoneBricks = 234,
    MarbleBricks = 235,
    PathDirty = 236,
    PathSandy = 237,
    PathSnowy = 238,
    PathStony = 239,
    Plaster = 240,
    Shingles = 241,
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
    ObsidianSpike = 323,
    Flintstone = 324,
    FlintstoneRubble = 325,
    // Agricultural Cultivars & Items (Phase 12)
    CropCarrotsStage0 = 326,
    CropCarrotsStage1 = 327,
    CropCarrotsStage2 = 328,
    CropCarrotsStage3 = 329,
    CropPotatoesStage0 = 330,
    CropPotatoesStage1 = 331,
    CropPotatoesStage2 = 332,
    CropPotatoesStage3 = 333,
    CropBeetrootsStage0 = 334,
    CropBeetrootsStage1 = 335,
    CropBeetrootsStage2 = 336,
    CropBeetrootsStage3 = 337,
    CropOnionsStage0 = 338,
    CropOnionsStage1 = 339,
    CropOnionsStage2 = 340,
    CropOnionsStage3 = 341,
    CropGarlicStage0 = 342,
    CropGarlicStage1 = 343,
    CropGarlicStage2 = 344,
    CropGarlicStage3 = 345,
    CropCabbagesStage0 = 346,
    CropCabbagesStage1 = 347,
    CropCabbagesStage2 = 348,
    CropCabbagesStage3 = 349,
    CropLettuceStage0 = 350,
    CropLettuceStage1 = 351,
    CropLettuceStage2 = 352,
    CropLettuceStage3 = 353,
    CropWheatStage0 = 354,
    CropWheatStage1 = 355,
    CropWheatStage2 = 356,
    CropWheatStage3 = 357,
    CropBarleyStage0 = 358,
    CropBarleyStage1 = 359,
    CropBarleyBottomStage2 = 360,
    CropBarleyTopStage2 = 361,
    CropBarleyBottomStage3 = 362,
    CropBarleyTopStage3 = 363,
    CropTomatoesBuddingStage0 = 364,
    CropTomatoesBuddingStage1 = 365,
    CropTomatoesBuddingStage2 = 366,
    CropTomatoesBuddingStage3 = 367,
    CropTomatoesVineStage0 = 368,
    CropTomatoesVineStage1 = 369,
    CropTomatoesVineStage2 = 370,
    CropTomatoesVineStage3 = 371,
    CropRiceStage0 = 372,
    CropRiceStage1 = 373,
    CropRiceStage2 = 374,
    CropRiceStage3 = 375,
    CropRiceSupporting = 376,
    CropRicePaniclesStage0 = 377,
    CropRicePaniclesStage1 = 378,
    CropRicePaniclesStage2 = 379,
    CropRicePaniclesStage3 = 380,
    CropMelonStemStage0 = 381,
    CropMelonStemStage1 = 382,
    CropMelonStemStage2 = 383,
    CropMelonStemAttached = 384,
    CropPumpkinStemStage0 = 385,
    CropPumpkinStemStage1 = 386,
    CropPumpkinStemStage2 = 387,
    CropPumpkinStemAttached = 388,
    MelonBlock = 389,
    PumpkinBlock = 390,
    WildCarrots = 391,
    WildPotatoes = 392,
    WildBeetroots = 393,
    WildOnions = 394,
    WildGarlic = 395,
    WildCabbages = 396,
    WildLettuce = 397,
    WildTomatoes = 398,
    WildWheatBottom = 399,
    WildWheatTop = 400,
    WildBarleyBottom = 401,
    WildBarleyTop = 402,
    WildRiceBottom = 403,
    WildRiceTop = 404,
    WildSugarCaneBottom = 405,
    WildSugarCaneTop = 406,
    WildMelon = 407,
    WildPumpkin = 408,
    ItemWheatSeeds = 409,
    ItemBarleySeeds = 410,
    ItemBeetrootSeeds = 411,
    ItemCabbageSeeds = 412,
    ItemTomatoSeeds = 413,
    ItemMelonSeeds = 414,
    ItemPumpkinSeeds = 415,
    ItemWheat = 416,
    ItemBarley = 417,
    ItemRice = 418,
    ItemCarrot = 419,
    ItemPotato = 420,
    ItemBeetroot = 421,
    ItemOnion = 422,
    ItemGarlicBulb = 423,
    ItemCabbage = 424,
    ItemLettuce = 425,
    ItemTomato = 426,
    ItemMelonSlice = 427,
    ItemPumpkinSlice = 428,
    ItemSugarCane = 429,
    ItemSugar = 430,
    ItemBoneMeal = 431,
    StickPile = 432,
    ItemStick = 433,
    CropCocoaStage0 = 434,
    CropCocoaStage1 = 435,
    CropCocoaStage2 = 436,
    CropCoconutStage0 = 437,
    CropCoconutStage1 = 438,
    CropCoconutStage2 = 439,
    ItemCocoaBeans = 440,
    ItemCoconut = 441,
    VegeLeafLitter = 442,
    EmitLampBlueOff = 443,
    EmitLampGreenOff = 444,
    EmitLampRedOff = 445,
    EmitLampWarmOff = 446,
    Campfire = 447,
    CampfireUnlit = 448,
    MossCarpet = 449,
    ItemFlintShard = 450,
    ItemPlantFiber = 451,
    ItemPlantString = 452,
    ToolFireStarter = 453,
    ToolFlintAxe = 454,
    ToolFlintHammer = 455,
    ToolFlintHoe = 456,
    ToolFlintKnife = 457,
    ToolFlintPickaxe = 458,
    ToolFlintShears = 459,
    ToolFlintShovel = 460,
    SeagrassSand = 461,
    TundraGrass = 462,
    VegeArcticMoss = 463,
    VegeArcticGrass = 464,
    TallSeagrassBottom = 465,
    TallSeagrassTop = 466,
    Terracotta = 467,
    Geyserite = 468,
    RedGeyserite = 469,
    WhiteGeyserite = 470,
    TreeCharredLogLit = 471,
    TreeCharredBarkLit = 472,
    TreeCharredPlanksLit = 473,
    Ceramic = 474,
    LiquidMilk = 475,
    // Decorative 3D Blocks
    FlowerPot = 476,
    Globe = 477,
    Candle = 478,
    CandleLit = 479,
    // Tools & Buckets
    ToolFlintSpear = 480,
    ToolCeramicBucketEmpty = 481,
    ToolCeramicBucketWater = 482,
    ToolCeramicBucketSpringWater = 483,
    ToolCeramicBucketMilk = 484,
    ToolCeramicBucketBlood = 485,
    ToolIronBucketEmpty = 486,
    ToolIronBucketWater = 487,
    ToolIronBucketSpringWater = 488,
    ToolIronBucketMilk = 489,
    ToolIronBucketLava = 490,
    ToolIronBucketCoreMagma = 491,
    ToolIronBucketMolten = 492,
    ToolIronBucketAcid = 493,
    ToolIronBucketBlood = 494,
    ToolIronBucketOoze = 495,
    ToolIronBucketSludge = 496,
    ToolIronBucketTar = 497,
    // Crafting Materials
    CraftString = 498,
    CraftCeramic = 499,
    CraftClayBrickBlue = 500,
    CraftClayBrickRed = 501,
    // World & Creature Drops
    DropClayClumpBlue = 502,
    DropClayClumpRed = 503,
    DropKelp = 504,
    DropBullKelp = 505,
    SlimeBallGreen = 506,
    SlimeBallRed = 507,
    SlimeBallBlue = 508,
    DropBone = 509,
    DropFeather = 510,
    DropLeather = 511,
    DropRabbitHide = 512,
    DropRabbitFoot = 513,
    DropRicePanicle = 514,
    DropMossClump = 515,
    DropTallow = 516,
    DropHoneycomb = 517,
    EquipQuiver = 518,
    // Mineral & Ore Crafts
    CraftCharcoal = 519,
    CraftCopperIngot = 520,
    CraftIronIngot = 521,
    CraftSilverIngot = 522,
    CraftGoldIngot = 523,
    CraftSulfurPowder = 524,
    CraftUraniumRod = 525,
    // Raw Ore, Gem, Crystal Shard & Mud Drops
    DropRawCoal = 526,
    DropRawCopper = 527,
    DropRawIron = 528,
    DropRawSilver = 529,
    DropRawGold = 530,
    DropRawSulfur = 531,
    DropRawUranium = 532,
    DropGemDiamond = 533,
    DropGemEmerald = 534,
    DropGemJade = 535,
    DropGemRuby = 536,
    DropGemSapphire = 537,
    DropGemTopaz = 538,
    DropCrystalAmethystShard = 539,
    DropCrystalAquamarineShard = 540,
    DropCrystalCitrineShard = 541,
    DropMudClump = 542,
    DropSnowPile = 543,
    DropPoop = 544,
    // Rings (4 base metals + 12 gem/crystal)
    EquipRingCopper = 545,
    EquipRingIron = 546,
    EquipRingSilver = 547,
    EquipRingGold = 548,
    EquipRingSapphire = 549,
    EquipRingCitrine = 550,
    EquipRingJade = 551,
    EquipRingDiamond = 552,
    EquipRingAmethyst = 553,
    EquipRingAquamarine = 554,
    EquipRingEmerald = 555,
    EquipRingRuby = 556,
    EquipRingTopaz = 557,
    // Wild Berry Bushes (placeable cross-billboard blocks)
    WildSweetBerries = 558,
    WildBlueBerries = 559,
    // Kitchen Containers
    CraftBowl = 560,
    CraftGlassBottle = 561,
    // Drinks
    DrinkAppleCider = 562,
    DrinkBerryJuice = 563,
    DrinkCoconutWater = 564,
    DrinkHerbalTea = 565,
    DrinkHoneyBottle = 566,
    DrinkHotCocoa = 567,
    DrinkMelonJuice = 568,
    DrinkMilkBottle = 569,
    DrinkWaterBottle = 570,
    // Foods & Dishes
    FoodApple = 571,
    FoodApplePie = 572,
    FoodApplePieSlice = 573,
    FoodBacon = 574,
    FoodBaconAndEggs = 575,
    FoodBaconCooked = 576,
    FoodBakedPotato = 577,
    FoodBeef = 578,
    FoodBeefCooked = 579,
    FoodBeetrootSoup = 580,
    FoodBlueBerries = 581,
    FoodBread = 582,
    FoodCake = 583,
    FoodCakeSlice = 584,
    FoodChicken = 585,
    FoodChickenCooked = 586,
    FoodChickenCuts = 587,
    FoodChickenCutsCooked = 588,
    FoodCod = 589,
    FoodCodCooked = 590,
    FoodCookedRice = 591,
    FoodCookie = 592,
    FoodEgg = 593,
    FoodFriedEgg = 594,
    FoodFriedRice = 595,
    FoodFruitSalad = 596,
    FoodGarlicBread = 597,
    FoodHam = 598,
    FoodHamSmoked = 599,
    FoodMixedSalad = 600,
    FoodMushroomStew = 601,
    FoodMutton = 602,
    FoodMuttonChops = 603,
    FoodMuttonChopsCooked = 604,
    FoodMuttonCooked = 605,
    FoodPorkchop = 606,
    FoodPorkchopCooked = 607,
    FoodPufferfish = 608,
    FoodRabbit = 609,
    FoodRabbitCooked = 610,
    FoodRottenFlesh = 611,
    FoodSalmon = 612,
    FoodSalmonCooked = 613,
    FoodSalmonRoll = 614,
    FoodSalmonSlice = 615,
    FoodStuffedPumpkin = 616,
    FoodSweetBerries = 617,
    FoodSweetBerryCheesecake = 618,
    FoodSweetBerryCheesecakeSlice = 619,
    FoodTropicalFish = 620,
    FoodVegetableSoup = 621,
    FoodWheatDough = 622,
}
impl Voxel {
    /// Array containing all active, non-placeholder gameplay voxels (indices 3..=901).
    pub const ALL: [Voxel; 620] = generate_all_voxels();

    /// Safely convert a `u16` id to a `Voxel` variant.
    #[inline(always)]
    pub const fn from_u16(val: u16) -> Option<Self> {
        if val <= 622 {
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

const fn generate_all_voxels() -> [Voxel; 620] {
    let mut arr = [Voxel::Air; 620];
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
    assert!(Voxel::ALL[Voxel::ALL.len() - 1] as u16 == 622);
};
