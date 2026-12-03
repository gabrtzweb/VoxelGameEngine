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
    FrostBlueIceCracked = 4,
    FrostIce = 5,
    FrostIceBlack = 6,
    FrostIceBlackFragile = 7,
    FrostIceBlackPacked = 8,
    FrostIceFragile = 9,
    FrostIcePacked = 10,
    LiquidAcid = 11,
    LiquidBlood = 12,
    LiquidCoreMagma = 13,
    LiquidLava = 14,
    LiquidMolten = 15,
    LiquidOoze = 16,
    LiquidSludge = 17,
    LiquidSpringWater = 18,
    LiquidTar = 19,
    LiquidWater = 20,
    CalicheCoarse = 21,
    CalicheCracked = 22,
    CalicheDirt = 23,
    CalicheGrass = 24,
    ClayBlue = 25,
    ClayRed = 26,
    ClayWhite = 27,
    ClayYellow = 28,
    GravelAshy = 29,
    GravelDirty = 30,
    GravelSandy = 31,
    GravelSnowy = 32,
    LateriteCoarse = 33,
    LateriteDirt = 34,
    LateriteGrass = 35,
    LateriteHardpan = 36,
    LoamCoarse = 37,
    LoamDirt = 38,
    LoamGrass = 39,
    LoamMud = 40,
    LoamMulch = 41,
    LoamRooted = 42,
    LoamSnow = 43,
    LoamTilled = 44,
    MossForest = 45,
    PeatCoarse = 46,
    PeatDirt = 47,
    PeatGrass = 48,
    PeatMud = 49,
    PeatMulch = 50,
    PeatRooted = 51,
    PeatSnow = 52,
    PeatTilled = 53,
    PermafrostCoarse = 54,
    PermafrostDirt = 55,
    PermafrostGrass = 56,
    PermafrostIcy = 57,
    SandCommon = 58,
    SandDune = 59,
    SandRed = 60,
    SandWhite = 61,
    SiltCoarse = 62,
    SiltDirt = 63,
    SiltGrass = 64,
    SiltMud = 65,
    SiltMulch = 66,
    SiltRooted = 67,
    SiltSnow = 68,
    SiltTilled = 69,
    SnowBlock = 70,
    Andesite = 71,
    AndesiteGrass = 72,
    AndesiteSnow = 73,
    Argillite = 74,
    ArgilliteGrass = 75,
    ArgilliteSnow = 76,
    Basalt = 77,
    BasaltGrass = 78,
    BasaltSnow = 79,
    Chalk = 80,
    ChalkGrass = 81,
    ChalkSnow = 82,
    CobbledAndesite = 83,
    CobbledArgillite = 84,
    CobbledBasalt = 85,
    CobbledChalk = 86,
    CobbledDolomite = 87,
    CobbledGabbro = 88,
    CobbledGranite = 89,
    CobbledLimestone = 90,
    CobbledMagma = 91,
    CobbledMantle = 92,
    CobbledMarble = 93,
    CobbledSandstoneCommon = 94,
    CobbledSandstoneDune = 95,
    CobbledSandstoneRed = 96,
    CobbledSandstoneWhite = 97,
    CobbledSlate = 98,
    Dolomite = 99,
    DolomiteGrass = 100,
    DolomiteSnow = 101,
    Gabbro = 102,
    Granite = 103,
    GraniteGrass = 104,
    GraniteSnow = 105,
    Limestone = 106,
    LimestoneGrass = 107,
    LimestoneSnow = 108,
    Magma = 109,
    Mantle = 110,
    Marble = 111,
    MossyAndesite = 112,
    MossyArgillite = 113,
    MossyBasalt = 114,
    MossyChalk = 115,
    MossyCobbledAndesite = 116,
    MossyCobbledArgillite = 117,
    MossyCobbledBasalt = 118,
    MossyCobbledChalk = 119,
    MossyCobbledDolomite = 120,
    MossyCobbledGranite = 121,
    MossyCobbledLimestone = 122,
    MossyDolomite = 123,
    MossyGranite = 124,
    MossyLimestone = 125,
    PebbleChert = 126,
    PebbleChertCluster = 127,
    PebbleFlint = 128,
    PebbleFlintCluster = 129,
    PebbleQuartz = 130,
    PebbleQuartzCluster = 131,
    SandstoneCommon = 132,
    SandstoneDune = 133,
    SandstoneRed = 134,
    SandstoneWhite = 135,
    Slate = 136,
    AcaciaLeaves = 137,
    AcaciaLeavesDead = 138,
    AcaciaLog = 139,
    AcaciaPlanks = 140,
    AcaciaWood = 141,
    BambooLeaves = 142,
    BambooPlanks = 143,
    BambooStalk = 144,
    BirchLeaves = 145,
    BirchLeavesDead = 146,
    BirchLog = 147,
    BirchPlanks = 148,
    BirchWood = 149,
    CherryLeaves = 150,
    CherryLeavesDead = 151,
    CherryLog = 152,
    CherryPlanks = 153,
    CherryWood = 154,
    MahoganyLeaves = 155,
    MahoganyLeavesDead = 156,
    MahoganyLog = 157,
    MahoganyPlanks = 158,
    MahoganyWood = 159,
    MangroveLeaves = 160,
    MangroveLeavesDead = 161,
    MangroveLog = 162,
    MangrovePlanks = 163,
    MangroveRoots = 164,
    MangroveWood = 165,
    MapleLeavesDead = 166,
    MapleLeavesOrange = 167,
    MapleLeavesRed = 168,
    MapleLeavesYellow = 169,
    MapleLog = 170,
    MaplePlanks = 171,
    MapleWood = 172,
    OakLeaves = 173,
    OakLeavesDead = 174,
    OakLog = 175,
    OakPlanks = 176,
    OakWood = 177,
    PalmLeaves = 178,
    PalmLeavesDead = 179,
    PalmLog = 180,
    PalmPlanks = 181,
    PalmWood = 182,
    PineLeaves = 183,
    PineLeavesDead = 184,
    PineLog = 185,
    PinePlanks = 186,
    PineWood = 187,
    RedwoodLeaves = 188,
    RedwoodLeavesDead = 189,
    RedwoodLog = 190,
    RedwoodPlanks = 191,
    RedwoodWood = 192,
    WillowLeaves = 193,
    WillowLeavesDead = 194,
    WillowLog = 195,
    WillowPlanks = 196,
    WillowWood = 197,
    YewLeaves = 198,
    YewLeavesDead = 199,
    YewLog = 200,
    YewPlanks = 201,
    YewWood = 202,
    GemDiamondRough = 203,
    GemEmeraldRough = 204,
    GemJadeRough = 205,
    GemRubyRough = 206,
    GemSapphireRough = 207,
    GemTopazRough = 208,
    OreCoalRaw = 209,
    OreCopperRaw = 210,
    OreGoldRaw = 211,
    OreIronRaw = 212,
    OreSilverRaw = 213,
    OreSulfurRaw = 214,
    OreUraniumRaw = 215,
    CaveCalcite = 216,
    CaveKarst = 217,
    Obsidian = 218,
    FracturedCaveCalcite = 219,
    FracturedCaveKarst = 220,
    CrystalAmethystBlock = 221,
    CrystalAmethystCluster = 222,
    CrystalAmethystGlinted = 223,
    CrystalAquamarineBlock = 224,
    CrystalAquamarineCluster = 225,
    CrystalAquamarineGlinted = 226,
    CrystalCitrineBlock = 227,
    CrystalCitrineCluster = 228,
    CrystalCitrineGlinted = 229,
    CrystalFluoriteBlock = 230,
    CrystalFluoriteCluster = 231,
    CrystalFluoriteGlinted = 232,
    CrystalPinkSaltBlock = 233,
    CrystalPinkSaltCluster = 234,
    CrystalPinkSaltGlinted = 235,
    CrystalSeleniteBlock = 236,
    CrystalSeleniteCluster = 237,
    CrystalSeleniteGlinted = 238,
    FossilAmber = 239,
    FossilBitumen = 240,
    FossilBones = 241,
    FossilMatrix = 242,
    SpeleothemBlueIce = 243,
    SpeleothemCalcite = 244,
    SpeleothemKarst = 245,
    SpeleothemSaltStraw = 246,
    BoneWorms = 247,
    BrainCoral = 248,
    BrainCoralFan = 249,
    BubbleCoral = 250,
    BubbleCoralFan = 251,
    BullKelp = 252,
    Coralstone = 253,
    DeadCoral = 254,
    DeadCoralFan = 255,
    Delesseria = 256,
    DyingCoral = 257,
    DyingCoralFan = 258,
    FireCoral = 259,
    FireCoralFan = 260,
    GeothermalVent = 261,
    HeartCoral = 262,
    HeartCoralFan = 263,
    HornCoral = 264,
    HornCoralFan = 265,
    Kelp = 266,
    LeafCoral = 267,
    LeafCoralFan = 268,
    RedAlgae = 269,
    ReedCoral = 270,
    ReedCoralFan = 271,
    Reefstone = 272,
    Sargassum = 273,
    KelpPlant = 274,
    Seagrass = 275,
    Seaweed = 276,
    SpikeCoral = 277,
    SpikeCoralFan = 278,
    BullKelpPlant = 279,
    StaghornCoral = 280,
    StaghornCoralFan = 281,
    SunCoral = 282,
    SunCoralFan = 283,
    ThornCoral = 284,
    ThornCoralFan = 285,
    TubeCoral = 286,
    TubeCoralFan = 287,
    WaxCoral = 288,
    WaxCoralFan = 289,
    ZigzagCoral = 290,
    ZigzagCoralFan = 291,
    AntHill = 292,
    AntHillOpen = 293,
    BeeNest = 294,
    BirdNest = 295,
    BloodyBone = 296,
    BloodyBrain = 297,
    BloodyFlesh = 298,
    BoneBlock = 299,
    BrainBlock = 300,
    Cobweb = 301,
    CobwebArch = 302,
    CobwebHanging = 303,
    CobwebStretched = 304,
    DustBlock = 305,
    FleshBlock = 306,
    HayNest = 307,
    HoneycombBlock = 308,
    JellyBlock = 309,
    PoopBlock = 310,
    SilkCocoon = 311,
    SlimeBlock = 312,
    SpiderEgg = 313,
    TermiteMound = 314,
    TermiteMoundOpen = 315,
    WaspNest = 316,
    AndesiteBricks = 317,
    ArgilliteBricks = 318,
    Bag = 319,
    Barrel = 320,
    BasaltBricks = 321,
    Basket = 322,
    Bookshelf = 323,
    BookshelfEmpty = 324,
    BrickBlue = 325,
    BrickRed = 326,
    BrickWhite = 327,
    BrickYellow = 328,
    ChalkBricks = 329,
    Crate = 330,
    DolomiteBricks = 331,
    EmitLampBlue = 332,
    EmitLampGreen = 333,
    EmitLampRed = 334,
    EmitLampWarm = 335,
    EmitTorchBlue = 336,
    EmitTorchFire = 337,
    EmitTorchGreen = 338,
    EmitTorchRed = 339,
    EmitTorchWarm = 340,
    Fabric = 341,
    FabricBlack = 342,
    FabricBlue = 343,
    FabricBrown = 344,
    FabricDarkBlue = 345,
    FabricDarkGrey = 346,
    FabricGreen = 347,
    FabricLightGrey = 348,
    FabricLightPink = 349,
    FabricLime = 350,
    FabricOrange = 351,
    FabricPink = 352,
    FabricPurple = 353,
    FabricRed = 354,
    FabricTurquoise = 355,
    FabricWhite = 356,
    FabricYellow = 357,
    GabbroBricks = 358,
    GraniteBricks = 359,
    LimestoneBricks = 360,
    MarbleBricks = 361,
    PathDirty = 362,
    PathSandy = 363,
    PathSnowy = 364,
    PathStony = 365,
    Plaster = 366,
    PlasterBlack = 367,
    PlasterBlue = 368,
    PlasterBrown = 369,
    PlasterDarkBlue = 370,
    PlasterDarkGrey = 371,
    PlasterGreen = 372,
    PlasterLightGrey = 373,
    PlasterLightPink = 374,
    PlasterLime = 375,
    PlasterOrange = 376,
    PlasterPink = 377,
    PlasterPurple = 378,
    PlasterRed = 379,
    PlasterTurquoise = 380,
    PlasterWhite = 381,
    PlasterYellow = 382,
    SandstoneCommonBricks = 383,
    SandstoneDuneBricks = 384,
    SandstoneRedBricks = 385,
    SandstoneWhiteBricks = 386,
    Shingles = 387,
    ShinglesBlack = 388,
    ShinglesBlue = 389,
    ShinglesBrown = 390,
    ShinglesDarkBlue = 391,
    ShinglesDarkGrey = 392,
    ShinglesGreen = 393,
    ShinglesLightGrey = 394,
    ShinglesLightPink = 395,
    ShinglesLime = 396,
    ShinglesOrange = 397,
    ShinglesPink = 398,
    ShinglesPurple = 399,
    ShinglesRed = 400,
    ShinglesTurquoise = 401,
    ShinglesWhite = 402,
    ShinglesYellow = 403,
    SlateBricks = 404,
    Wool = 405,
    WoolBlack = 406,
    WoolBlue = 407,
    WoolBrown = 408,
    WoolDarkBlue = 409,
    WoolDarkGrey = 410,
    WoolGreen = 411,
    WoolLightGrey = 412,
    WoolLightPink = 413,
    WoolLime = 414,
    WoolOrange = 415,
    WoolPink = 416,
    WoolPurple = 417,
    WoolRed = 418,
    WoolTurquoise = 419,
    WoolWhite = 420,
    WoolYellow = 421,
    FungiAmanita = 422,
    FungiAmanitaCap = 423,
    FungiInside = 424,
    FungiPorcini = 425,
    FungiPorciniCap = 426,
    FungiRussula = 427,
    FungiRussulaCap = 428,
    FungiShiitake = 429,
    FungiShiitakeCap = 430,
    FungiStem = 431,
    FungiVerdigris = 432,
    FungiVerdigrisCap = 433,
    VegeWildgrass = 434,
    VegeDrygrass = 435,
    VegeBluffGrass = 436,
    VegeMossgrass = 437,
    VegeTallWildgrassBottom = 438,
    VegeTallWildgrassTop = 439,
    VegeSeaOatsBottom = 440,
    VegeSeaOatsTop = 441,
    VegeFern = 442,
    VegeBracken = 443,
    VegeTallFernBottom = 444,
    VegeTallFernTop = 445,
    VegeTallJungleFernBottom = 446,
    VegeTallJungleFernTop = 447,
    VegeBush = 448,
    VegeRedShrub = 449,
    VegeDeadBush = 450,
    VegeBarrelCactus = 451,
    VegePricklyPearCactus = 452,
    VegeCactus = 453,
    VegeCattailBottom = 454,
    VegeCattailTop = 455,
    VegeLilyPad = 456,
    VegeVines = 457,
    VegeHangingMoss = 458,
    VegeHangingRoots = 459,
    VegeLichen = 460,
    VegeCaveGrowths = 461,
    VegeGrainyCaveGrowths = 462,
    VegeCaveHyssop = 463,
    VegeCaveVines = 464,
    VegeCaveVinesPlant = 465,
    FlowerAllium = 466,
    FlowerBlueHydrangeaBottom = 467,
    FlowerBlueHydrangeaTop = 468,
    FlowerBlueOrchid = 469,
    FlowerCactusFlower = 470,
    FlowerClover = 471,
    FlowerCornflower = 472,
    FlowerDandelion = 473,
    FlowerFoxgloveBottom = 474,
    FlowerFoxgloveTop = 475,
    FlowerGardeniaBottom = 476,
    FlowerGardeniaTop = 477,
    FlowerGlobeMallow = 478,
    FlowerHibiscus = 479,
    FlowerIris = 480,
    FlowerLavender = 481,
    FlowerLilacBottom = 482,
    FlowerLilacTop = 483,
    FlowerLilyOfTheValley = 484,
    FlowerMarigold = 485,
    FlowerOrangeTulip = 486,
    FlowerOrchid = 487,
    FlowerOxeyeDaisy = 488,
    FlowerPeonyBottom = 489,
    FlowerPeonyTop = 490,
    FlowerPinkPetals = 491,
    FlowerPinkTulip = 492,
    FlowerPoppy = 493,
    FlowerRoseBushBottom = 494,
    FlowerRoseBushTop = 495,
    FlowerSnapdragonBottom = 496,
    FlowerSnapdragonTop = 497,
    FlowerWhitePetals = 498,
    FlowerWildflowers = 499,
    TreeCharredLog = 500,
    TreeCharredBark = 501,
    TreeCharredPlanks = 502,
    ElementFire = 503,
    AndesiteRubble = 504,
    ArgilliteRubble = 505,
    BasaltRubble = 506,
    ChalkRubble = 507,
    DolomiteRubble = 508,
    GabbroRubble = 509,
    GraniteRubble = 510,
    LimestoneRubble = 511,
    MarbleRubble = 512,
    SandstoneRubble = 513,
    SandstoneDuneRubble = 514,
    SandstoneRedRubble = 515,
    SandstoneWhiteRubble = 516,
    SlateRubble = 517,
    ObsidianSpike = 518,
    FracturedCaveObsidian = 519,
    BoulderChert = 520,
    BoulderFlint = 521,
    BoulderQuartz = 522,
    BagRice = 523,
    BagSugar = 524,
    // Agricultural Cultivars & Items (Phase 12)
    CropCarrotsStage0 = 525,
    CropCarrotsStage1 = 526,
    CropCarrotsStage2 = 527,
    CropCarrotsStage3 = 528,
    CropPotatoesStage0 = 529,
    CropPotatoesStage1 = 530,
    CropPotatoesStage2 = 531,
    CropPotatoesStage3 = 532,
    CropBeetrootsStage0 = 533,
    CropBeetrootsStage1 = 534,
    CropBeetrootsStage2 = 535,
    CropBeetrootsStage3 = 536,
    CropOnionsStage0 = 537,
    CropOnionsStage1 = 538,
    CropOnionsStage2 = 539,
    CropOnionsStage3 = 540,
    CropGarlicStage0 = 541,
    CropGarlicStage1 = 542,
    CropGarlicStage2 = 543,
    CropGarlicStage3 = 544,
    CropCabbagesStage0 = 545,
    CropCabbagesStage1 = 546,
    CropCabbagesStage2 = 547,
    CropCabbagesStage3 = 548,
    CropLettuceStage0 = 549,
    CropLettuceStage1 = 550,
    CropLettuceStage2 = 551,
    CropLettuceStage3 = 552,
    CropPepperStage0 = 553,
    CropPepperStage1 = 554,
    CropPepperStage2 = 555,
    CropPepperStage3 = 556,
    CropWheatStage0 = 557,
    CropWheatStage1 = 558,
    CropWheatStage2 = 559,
    CropWheatStage3 = 560,
    CropBarleyStage0 = 561,
    CropBarleyStage1 = 562,
    CropBarleyBottomStage2 = 563,
    CropBarleyTopStage2 = 564,
    CropBarleyBottomStage3 = 565,
    CropBarleyTopStage3 = 566,
    CropCornBuddingStage0 = 567,
    CropCornBuddingStage1 = 568,
    CropCornBuddingStage2 = 569,
    CropCornBuddingStage3 = 570,
    CropCornBottomStage0 = 571,
    CropCornTopStage0 = 572,
    CropCornBottomStage1 = 573,
    CropCornTopStage1 = 574,
    CropCornBottomStage2 = 575,
    CropCornTopStage2 = 576,
    CropCornBottomStage3 = 577,
    CropCornTopStage3 = 578,
    CropCoffeeBuddingStage0 = 579,
    CropCoffeeBuddingStage1 = 580,
    CropCoffeeBuddingStage2 = 581,
    CropCoffeeBuddingStage3 = 582,
    CropCoffeeBottomStage0 = 583,
    CropCoffeeTopStage0 = 584,
    CropCoffeeBottomStage1 = 585,
    CropCoffeeTopStage1 = 586,
    CropCoffeeBottomStage2 = 587,
    CropCoffeeTopStage2 = 588,
    CropCoffeeBottomStage3 = 589,
    CropCoffeeTopStage3 = 590,
    CropTomatoesBuddingStage0 = 591,
    CropTomatoesBuddingStage1 = 592,
    CropTomatoesBuddingStage2 = 593,
    CropTomatoesBuddingStage3 = 594,
    CropTomatoesVineStage0 = 595,
    CropTomatoesVineStage1 = 596,
    CropTomatoesVineStage2 = 597,
    CropTomatoesVineStage3 = 598,
    CropRiceStage0 = 599,
    CropRiceStage1 = 600,
    CropRiceStage2 = 601,
    CropRiceStage3 = 602,
    CropRiceSupporting = 603,
    CropRicePaniclesStage0 = 604,
    CropRicePaniclesStage1 = 605,
    CropRicePaniclesStage2 = 606,
    CropRicePaniclesStage3 = 607,
    CropMelonStemStage0 = 608,
    CropMelonStemStage1 = 609,
    CropMelonStemStage2 = 610,
    CropMelonStemAttached = 611,
    CropPumpkinStemStage0 = 612,
    CropPumpkinStemStage1 = 613,
    CropPumpkinStemStage2 = 614,
    CropPumpkinStemAttached = 615,
    MelonBlock = 616,
    PumpkinBlock = 617,
    WildCarrots = 618,
    WildPotatoes = 619,
    WildBeetroots = 620,
    WildOnions = 621,
    WildGarlic = 622,
    WildCabbages = 623,
    WildLettuce = 624,
    WildPepper = 625,
    WildTomatoes = 626,
    WildCoffee = 627,
    WildWheatBottom = 628,
    WildWheatTop = 629,
    WildBarleyBottom = 630,
    WildBarleyTop = 631,
    WildRiceBottom = 632,
    WildRiceTop = 633,
    WildCornBottom = 634,
    WildCornTop = 635,
    WildSugarCaneBottom = 636,
    WildSugarCaneTop = 637,
    WildMelon = 638,
    WildPumpkin = 639,
    ItemWheatSeeds = 640,
    ItemBarleySeeds = 641,
    ItemBeetrootSeeds = 642,
    ItemCabbageSeeds = 643,
    ItemPepperSeeds = 644,
    ItemTomatoSeeds = 645,
    ItemCoffeeSeeds = 646,
    ItemMelonSeeds = 647,
    ItemPumpkinSeeds = 648,
    ItemWheat = 649,
    ItemBarley = 650,
    ItemRice = 651,
    ItemCorn = 652,
    ItemCarrot = 653,
    ItemPotato = 654,
    ItemBeetroot = 655,
    ItemOnion = 656,
    ItemGarlicBulb = 657,
    ItemCabbage = 658,
    ItemLettuce = 659,
    ItemPepper = 660,
    ItemTomato = 661,
    ItemCoffeeBerries = 662,
    ItemCoffeeBeans = 663,
    ItemMelonSlice = 664,
    ItemPumpkinSlice = 665,
    ItemSugarCane = 666,
    ItemSugar = 667,
    ItemBoneMeal = 668,
    StickPile = 669,
    ItemStick = 670,
    CropCocoaStage0 = 671,
    CropCocoaStage1 = 672,
    CropCocoaStage2 = 673,
    CropCoconutStage0 = 674,
    CropCoconutStage1 = 675,
    CropCoconutStage2 = 676,
    ItemCocoaBeans = 677,
    ItemCoconut = 678,
    VegeLeafLitter = 679,
    EmitLampBlueOff = 680,
    EmitLampGreenOff = 681,
    EmitLampRedOff = 682,
    EmitLampWarmOff = 683,
    Campfire = 684,
    CampfireUnlit = 685,
    MossCarpet = 686,
    ItemFlintShard = 687,
    ItemPlantFiber = 688,
    ItemPlantString = 689,
    ToolFireStarter = 690,
    ToolFlintAxe = 691,
    ToolFlintHammer = 692,
    ToolFlintHoe = 693,
    ToolFlintKnife = 694,
    ToolFlintPickaxe = 695,
    ToolFlintShears = 696,
    ToolFlintShovel = 697,
    SeagrassSand = 698,
    SiltTundraGrass = 699,
    LoamTundraGrass = 700,
    PeatTundraGrass = 701,
    VegeArcticMoss = 702,
    VegeArcticGrass = 703,
    PermafrostTundraGrass = 704,
    TallSeagrassBottom = 705,
    TallSeagrassTop = 706,
    Terracotta = 707,
    WhiteTerracotta = 708,
    YellowTerracotta = 709,
    SandPink = 710,
    SandBlack = 711,
    Geyserite = 712,
    RedGeyserite = 713,
    WhiteGeyserite = 714,
    SandstonePink = 715,
    SandstoneBlack = 716,
    CobbledSandstonePink = 717,
    CobbledSandstoneBlack = 718,
    SandstonePinkBricks = 719,
    SandstoneBlackBricks = 720,
    SandstonePinkRubble = 721,
    SandstoneBlackRubble = 722,
    TreeCharredLogLit = 723,
    TreeCharredBarkLit = 724,
    TreeCharredPlanksLit = 725,
    HoneyBlock = 726,
    Ceramic = 727,
    LiquidMilk = 728,
    // Decorative 3D Blocks
    FlowerPot = 729,
    Globe = 730,
    Candle = 731,
    CandleLit = 732,
    // Tools & Buckets
    ToolFlintSpear = 733,
    ToolCeramicBucketEmpty = 734,
    ToolCeramicBucketWater = 735,
    ToolCeramicBucketSpringWater = 736,
    ToolCeramicBucketMilk = 737,
    ToolCeramicBucketBlood = 738,
    ToolIronBucketEmpty = 739,
    ToolIronBucketWater = 740,
    ToolIronBucketSpringWater = 741,
    ToolIronBucketMilk = 742,
    ToolIronBucketLava = 743,
    ToolIronBucketCoreMagma = 744,
    ToolIronBucketMolten = 745,
    ToolIronBucketAcid = 746,
    ToolIronBucketBlood = 747,
    ToolIronBucketOoze = 748,
    ToolIronBucketSludge = 749,
    ToolIronBucketTar = 750,
    // Crafting Materials
    CraftBook = 751,
    CraftString = 752,
    CraftStraw = 753,
    CraftRope = 754,
    CraftPaper = 755,
    CraftCeramic = 756,
    CraftClayBrickBlue = 757,
    CraftClayBrickRed = 758,
    CraftClayBrickWhite = 759,
    CraftClayBrickYellow = 760,
    // World & Creature Drops
    DropClayClumpBlue = 761,
    DropClayClumpRed = 762,
    DropClayClumpWhite = 763,
    DropClayClumpYellow = 764,
    DropSandCommon = 765,
    DropSandDune = 766,
    DropSandRed = 767,
    DropSandWhite = 768,
    DropSandPink = 769,
    DropSandBlack = 770,
    DropKelp = 771,
    DropBullKelp = 772,
    DropSlimeClump = 773,
    DropJellyClump = 774,
    DropHoneyClump = 775,
    DropBone = 776,
    DropFeather = 777,
    DropLeather = 778,
    DropRabbitHide = 779,
    DropRabbitFoot = 780,
    DropRicePanicle = 781,
    DropNautilusShell = 782,
    DropMossClump = 783,
    DropTallow = 784,
    DropHoneycomb = 785,
    EquipQuiver = 786,
    // Mineral & Ore Crafts
    CraftCharcoal = 787,
    CraftCopperIngot = 788,
    CraftIronIngot = 789,
    CraftSilverIngot = 790,
    CraftGoldIngot = 791,
    CraftSulfurPowder = 792,
    CraftUraniumRod = 793,
    // Raw Ore, Gem, Crystal Shard & Mud Drops
    DropRawCoal = 794,
    DropRawCopper = 795,
    DropRawIron = 796,
    DropRawSilver = 797,
    DropRawGold = 798,
    DropRawSulfur = 799,
    DropRawUranium = 800,
    DropGemDiamond = 801,
    DropGemEmerald = 802,
    DropGemJade = 803,
    DropGemRuby = 804,
    DropGemSapphire = 805,
    DropGemTopaz = 806,
    DropCrystalAmethystShard = 807,
    DropCrystalAquamarineShard = 808,
    DropCrystalCitrineShard = 809,
    DropCrystalFluoriteShard = 810,
    DropCrystalPinkSaltShard = 811,
    DropCrystalSeleniteShard = 812,
    DropMudClumpLoam = 813,
    DropMudClumpPeat = 814,
    DropMudClumpSilt = 815,
    // Rings (4 base metals + 12 gem/crystal)
    EquipRingCopper = 816,
    EquipRingIron = 817,
    EquipRingSilver = 818,
    EquipRingGold = 819,
    EquipRingSapphire = 820,
    EquipRingCitrine = 821,
    EquipRingJade = 822,
    EquipRingDiamond = 823,
    EquipRingAmethyst = 824,
    EquipRingFluorite = 825,
    EquipRingAquamarine = 826,
    EquipRingSelenite = 827,
    EquipRingPinkSalt = 828,
    EquipRingEmerald = 829,
    EquipRingRuby = 830,
    EquipRingTopaz = 831,
    // Necklaces (4 base metals + 12 gem/crystal)
    EquipNecklaceCopper = 832,
    EquipNecklaceIron = 833,
    EquipNecklaceSilver = 834,
    EquipNecklaceGold = 835,
    EquipNecklaceSapphire = 836,
    EquipNecklaceCitrine = 837,
    EquipNecklaceJade = 838,
    EquipNecklaceDiamond = 839,
    EquipNecklaceAmethyst = 840,
    EquipNecklaceFluorite = 841,
    EquipNecklaceAquamarine = 842,
    EquipNecklaceSelenite = 843,
    EquipNecklacePinkSalt = 844,
    EquipNecklaceEmerald = 845,
    EquipNecklaceRuby = 846,
    EquipNecklaceTopaz = 847,
    // Wild Berry Bushes (placeable cross-billboard blocks)
    WildSweetBerries = 848,
    WildBlueBerries = 849,
    // Kitchen Containers
    CraftBowl = 850,
    CraftGlassBottle = 851,
    // Drinks
    DrinkAppleCider = 852,
    DrinkBerryJuice = 853,
    DrinkCoconutWater = 854,
    DrinkCoffee = 855,
    DrinkHerbalTea = 856,
    DrinkHoneyBottle = 857,
    DrinkHotCocoa = 858,
    DrinkMelonJuice = 859,
    DrinkMilkBottle = 860,
    DrinkWaterBottle = 861,
    // Foods & Dishes
    FoodApple = 862,
    FoodApplePie = 863,
    FoodApplePieSlice = 864,
    FoodBacon = 865,
    FoodBaconAndEggs = 866,
    FoodBaconCooked = 867,
    FoodBakedPotato = 868,
    FoodBeef = 869,
    FoodBeefCooked = 870,
    FoodBeetrootSoup = 871,
    FoodBlueBerries = 872,
    FoodBread = 873,
    FoodCake = 874,
    FoodCakeSlice = 875,
    FoodChicken = 876,
    FoodChickenCooked = 877,
    FoodChickenCuts = 878,
    FoodChickenCutsCooked = 879,
    FoodCod = 880,
    FoodCodCooked = 881,
    FoodCookedRice = 882,
    FoodCookie = 883,
    FoodEgg = 884,
    FoodFriedEgg = 885,
    FoodFriedRice = 886,
    FoodFruitSalad = 887,
    FoodGarlicBread = 888,
    FoodHam = 889,
    FoodHamSmoked = 890,
    FoodMixedSalad = 891,
    FoodMushroomStew = 892,
    FoodMutton = 893,
    FoodMuttonChops = 894,
    FoodMuttonChopsCooked = 895,
    FoodMuttonCooked = 896,
    FoodPancake = 897,
    FoodPorkchop = 898,
    FoodPorkchopCooked = 899,
    FoodPufferfish = 900,
    FoodRabbit = 901,
    FoodRabbitCooked = 902,
    FoodRoastedCorn = 903,
    FoodRottenFlesh = 904,
    FoodSalmon = 905,
    FoodSalmonCooked = 906,
    FoodSalmonRoll = 907,
    FoodSalmonSlice = 908,
    FoodStuffedPumpkin = 909,
    FoodSweetBerries = 910,
    FoodSweetBerryCheesecake = 911,
    FoodSweetBerryCheesecakeSlice = 912,
    FoodTropicalFish = 913,
    FoodVegetableSoup = 914,
    FoodWheatDough = 915,
}
impl Voxel {
    /// Array containing all active, non-placeholder gameplay voxels (indices 3..=915).
    pub const ALL: [Voxel; 913] = generate_all_voxels();

    /// Safely convert a `u16` id to a `Voxel` variant.
    #[inline(always)]
    pub const fn from_u16(val: u16) -> Option<Self> {
        if val <= 915 {
            // SAFETY: Voxel is #[repr(u16)] with contiguous discriminants from 0 to 915.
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
        let id = self as u16;
        id >= Self::EquipNecklaceCopper as u16 && id <= Self::EquipNecklaceTopaz as u16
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
                | Self::CropCornBottomStage0
                | Self::CropCornBottomStage1
                | Self::CropCornBottomStage2
                | Self::CropCornBottomStage3
                | Self::CropCoffeeBottomStage0
                | Self::CropCoffeeBottomStage1
                | Self::CropCoffeeBottomStage2
                | Self::CropCoffeeBottomStage3
                | Self::CropTomatoesBuddingStage3
                | Self::CropRiceSupporting
                | Self::WildWheatBottom
                | Self::WildBarleyBottom
                | Self::WildRiceBottom
                | Self::WildCornBottom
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
                | Self::CropCornTopStage0
                | Self::CropCornTopStage1
                | Self::CropCornTopStage2
                | Self::CropCornTopStage3
                | Self::CropCoffeeTopStage0
                | Self::CropCoffeeTopStage1
                | Self::CropCoffeeTopStage2
                | Self::CropCoffeeTopStage3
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
                | Self::WildCornTop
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
            Self::CropCornBottomStage0 => Some(Self::CropCornTopStage0),
            Self::CropCornBottomStage1 => Some(Self::CropCornTopStage1),
            Self::CropCornBottomStage2 => Some(Self::CropCornTopStage2),
            Self::CropCornBottomStage3 => Some(Self::CropCornTopStage3),
            Self::CropCoffeeBottomStage0 => Some(Self::CropCoffeeTopStage0),
            Self::CropCoffeeBottomStage1 => Some(Self::CropCoffeeTopStage1),
            Self::CropCoffeeBottomStage2 => Some(Self::CropCoffeeTopStage2),
            Self::CropCoffeeBottomStage3 => Some(Self::CropCoffeeTopStage3),
            Self::WildWheatBottom => Some(Self::WildWheatTop),
            Self::WildBarleyBottom => Some(Self::WildBarleyTop),
            Self::WildRiceBottom => Some(Self::WildRiceTop),
            Self::WildCornBottom => Some(Self::WildCornTop),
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
            Self::CropCornTopStage0 => Some(Self::CropCornBottomStage0),
            Self::CropCornTopStage1 => Some(Self::CropCornBottomStage1),
            Self::CropCornTopStage2 => Some(Self::CropCornBottomStage2),
            Self::CropCornTopStage3 => Some(Self::CropCornBottomStage3),
            Self::CropCoffeeTopStage0 => Some(Self::CropCoffeeBottomStage0),
            Self::CropCoffeeTopStage1 => Some(Self::CropCoffeeBottomStage1),
            Self::CropCoffeeTopStage2 => Some(Self::CropCoffeeBottomStage2),
            Self::CropCoffeeTopStage3 => Some(Self::CropCoffeeBottomStage3),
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
            Self::WildCornTop => Some(Self::WildCornBottom),
            Self::WildSugarCaneTop => Some(Self::WildSugarCaneBottom),
            _ => None,
        }
    }
}

const fn generate_all_voxels() -> [Voxel; 913] {
    let mut arr = [Voxel::Air; 913];
    let mut i = 0;
    while i < arr.len() {
        // Active gameplay blocks start at discriminant 3 (indices 3..=915)
        let id = (i + 3) as u16;
        arr[i] = unsafe { std::mem::transmute::<u16, Voxel>(id) };
        i += 1;
    }
    arr
}

const _: () = {
    assert!(Voxel::ALL[Voxel::ALL.len() - 1] as u16 == 915);
};
