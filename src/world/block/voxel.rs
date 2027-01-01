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
    LiquidAcid = 3,
    LiquidBlood = 4,
    LiquidCoreMagma = 5,
    LiquidLava = 6,
    LiquidMilk = 7,
    LiquidMolten = 8,
    LiquidOoze = 9,
    LiquidSludge = 10,
    LiquidSpringWater = 11,
    LiquidTar = 12,
    LiquidWater = 13,
    FrostBlackIce = 14,
    FrostBlueIce = 15,
    FrostIce = 16,
    FrostIcePacked = 17,
    Grass = 18,
    TundraGrass = 19,
    SeagrassSand = 20,
    Snow = 21,
    Moss = 22,
    MossCarpet = 23,
    ArcticMoss = 24,
    ArcticMossCarpet = 25,
    Ash = 26,
    CalicheCoarse = 27,
    CalicheDirt = 28,
    ClayBluish = 29,
    ClayReddish = 30,
    GravelDirty = 31,
    GravelRocky = 32,
    GravelSandy = 33,
    LateriteCoarse = 34,
    LateriteDirt = 35,
    LoamCoarse = 36,
    LoamDirt = 37,
    LoamTilled = 38,
    Mud = 39,
    PackedMud = 40,
    Mulch = 41,
    Mycelium = 42,
    PeatCoarse = 43,
    PeatDirt = 44,
    PeatTilled = 45,
    PermafrostCoarse = 46,
    PermafrostDirt = 47,
    SandCommon = 48,
    SandDune = 49,
    SandRed = 50,
    SandWhite = 51,
    SiltCoarse = 52,
    SiltDirt = 53,
    SiltTilled = 54,
    Terracotta = 55,
    Andesite = 56,
    CobbledAndesite = 57,
    Argillite = 58,
    CobbledArgillite = 59,
    Basalt = 60,
    CobbledBasalt = 61,
    Gabbro = 62,
    CobbledGabbro = 63,
    Granite = 64,
    CobbledGranite = 65,
    Karst = 66,
    CobbledKarst = 67,
    Limestone = 68,
    CobbledLimestone = 69,
    Magma = 70,
    CobbledMagma = 71,
    Mantle = 72,
    CobbledMantle = 73,
    Marble = 74,
    CobbledMarble = 75,
    GeyseriteRed = 76,
    GeyseriteWhite = 77,
    GeyseriteYellow = 78,
    Obsidian = 79,
    AndesitePebble = 80,
    AndesiteRubble = 81,
    AndesiteSpike = 82,
    ArgillitePebble = 83,
    ArgilliteRubble = 84,
    ArgilliteSpike = 85,
    BasaltPebble = 86,
    BasaltRubble = 87,
    BasaltSpike = 88,
    GabbroPebble = 89,
    GabbroRubble = 90,
    GabbroSpike = 91,
    GranitePebble = 92,
    GraniteRubble = 93,
    GraniteSpike = 94,
    KarstPebble = 95,
    KarstRubble = 96,
    KarstSpike = 97,
    LimestonePebble = 98,
    LimestoneRubble = 99,
    LimestoneSpike = 100,
    MarblePebble = 101,
    MarbleRubble = 102,
    MarbleSpike = 103,
    OreCoal = 104,
    OreSulfur = 105,
    OreUranium = 106,
    OreDiamond = 107,
    OreEmerald = 108,
    OreJade = 109,
    OreRuby = 110,
    OreSapphire = 111,
    OreTopaz = 112,
    OreCopper = 113,
    OreGold = 114,
    OreIron = 115,
    OreSilver = 116,
    OreTungsten = 117,
    OreZinc = 118,
    CrystalAmethystSolid = 119,
    CrystalAmethystCluster = 120,
    CrystalAmethystGlinted = 121,
    CrystalAquamarineSolid = 122,
    CrystalAquamarineCluster = 123,
    CrystalAquamarineGlinted = 124,
    CrystalCitrineSolid = 125,
    CrystalCitrineCluster = 126,
    CrystalCitrineGlinted = 127,
    AlgaeBullwhip = 128,
    AlgaeBullwhipPlant = 129,
    AlgaeDelesseria = 130,
    AlgaeDelesseriaPlant = 131,
    AlgaeKelp = 132,
    AlgaeKelpPlant = 133,
    AlgaeSargassum = 134,
    AlgaeSargassumPlant = 135,
    CoralBrain = 136,
    CoralBrainColony = 137,
    CoralBrainFan = 138,
    CoralBubble = 139,
    CoralBubbleColony = 140,
    CoralBubbleFan = 141,
    CoralFire = 142,
    CoralFireColony = 143,
    CoralFireFan = 144,
    CoralHorn = 145,
    CoralHornColony = 146,
    CoralHornFan = 147,
    CoralStaghorn = 148,
    CoralStaghornColony = 149,
    CoralStaghornFan = 150,
    CoralSun = 151,
    CoralSunColony = 152,
    CoralSunFan = 153,
    CoralThorn = 154,
    CoralThornColony = 155,
    CoralThornFan = 156,
    CoralTube = 157,
    CoralTubeColony = 158,
    CoralTubeFan = 159,
    Coralstone = 160,
    Reefstone = 161,
    GeothermalCobbled = 162,
    GeothermalVent = 163,
    Duckweed = 164,
    LilyPad = 165,
    VictoriaAmazonica = 166,
    WaterLiliesPink = 167,
    WaterLiliesWhite = 168,
    WaterLiliesYellow = 169,
    Seagrass = 170,
    SeagrassBody = 171,
    SeagrassTip = 172,
    Seaweed = 173,
    AcaciaLog = 174,
    AcaciaWood = 175,
    AcaciaBranch = 176,
    AcaciaLeaves = 177,
    AcaciaLeavesDead = 178,
    AcaciaPlanks = 179,
    AcaciaSapling = 180,
    BirchLog = 181,
    BirchWood = 182,
    BirchBranch = 183,
    BirchLeaves = 184,
    BirchLeavesDead = 185,
    BirchPlanks = 186,
    BirchSapling = 187,
    CherryLog = 188,
    CherryWood = 189,
    CherryBranch = 190,
    CherryLeaves = 191,
    CherryLeavesDead = 192,
    CherryPlanks = 193,
    CherrySapling = 194,
    MahoganyLog = 195,
    MahoganyWood = 196,
    MahoganyBranch = 197,
    MahoganyLeaves = 198,
    MahoganyLeavesDead = 199,
    MahoganyPlanks = 200,
    MahoganySapling = 201,
    MangroveLog = 202,
    MangroveWood = 203,
    MangroveBranch = 204,
    MangroveLeaves = 205,
    MangroveLeavesDead = 206,
    MangrovePlanks = 207,
    MangroveSapling = 208,
    MangroveRoots = 209,
    MapleLog = 210,
    MapleWood = 211,
    MapleBranch = 212,
    MapleLeavesOrange = 213,
    MapleLeavesRed = 214,
    MapleLeavesYellow = 215,
    MapleLeavesDead = 216,
    MaplePlanks = 217,
    MapleSapling = 218,
    OakLog = 219,
    OakWood = 220,
    OakBranch = 221,
    OakLeaves = 222,
    OakLeavesDead = 223,
    OakPlanks = 224,
    OakSapling = 225,
    PalmLog = 226,
    PalmWood = 227,
    PalmBranch = 228,
    PalmLeaves = 229,
    PalmLeavesDead = 230,
    PalmPlanks = 231,
    PalmSapling = 232,
    PineLog = 233,
    PineWood = 234,
    PineBranch = 235,
    PineLeaves = 236,
    PineLeavesDead = 237,
    PinePlanks = 238,
    PineSapling = 239,
    WillowLog = 240,
    WillowWood = 241,
    WillowBranch = 242,
    WillowLeaves = 243,
    WillowLeavesDead = 244,
    WillowPlanks = 245,
    WillowSapling = 246,
    YewLog = 247,
    YewWood = 248,
    YewBranch = 249,
    YewLeaves = 250,
    YewLeavesDead = 251,
    YewPlanks = 252,
    YewSapling = 253,
    RootswoodLog = 254,
    RootswoodWood = 255,
    RootswoodBranch = 256,
    CharredLog = 257,
    CharredWood = 258,
    CharredBranch = 259,
    CharredPlanks = 260,
    StickPile = 261,
    MushroomAmanita = 262,
    MushroomAmanitaCap = 263,
    MushroomField = 264,
    MushroomFieldCap = 265,
    MushroomIndigo = 266,
    MushroomIndigoCap = 267,
    MushroomPorcini = 268,
    MushroomPorciniCap = 269,
    MushroomStem = 270,
    MushroomInside = 271,
    VegeArcticMossHangingBody = 272,
    VegeArcticMossHangingTip = 273,
    VegeArcticMossgrass = 274,
    VegeBracken = 275,
    VegeBush = 276,
    VegeCactusBarrel = 277,
    VegeCactusPrickly = 278,
    VegeCattailBody = 279,
    VegeCattailBush = 280,
    VegeCattailTip = 281,
    VegeDeadBush = 282,
    VegeDrygrass = 283,
    VegeFern = 284,
    VegeHangingCaveVinesBody = 285,
    VegeHangingCaveVinesTip = 286,
    VegeHangingRootsBody = 287,
    VegeHangingRootsTip = 288,
    VegeJungleFernBody = 289,
    VegeJungleFernTip = 290,
    VegeLeafLitter = 291,
    VegeMossHangingBody = 292,
    VegeMossHangingTip = 293,
    VegeMossSetaeBody = 294,
    VegeMossSetaeTip = 295,
    VegeMossVines = 296,
    VegeMossgrass = 297,
    VegeMyceliumSprouts = 298,
    VegeRootlet = 299,
    VegeSandyShrub = 300,
    VegeSeaOatsBody = 301,
    VegeSeaOatsTip = 302,
    VegeSilvergrassBody = 303,
    VegeSilvergrassTip = 304,
    VegeTundraBush = 305,
    VegeTundraWildgrass = 306,
    VegeVines = 307,
    VegeWildgrass = 308,
    WildBambooSapling = 309,
    WildBambooStalk = 310,
    WildCactus = 311,
    WildSugarCaneBody = 312,
    WildSugarCaneTip = 313,
    WildBeetroots = 314,
    WildBeetrootsBase = 315,
    WildCabbages = 316,
    WildCabbageBase = 317,
    WildCabbageLeaf = 318,
    WildCarrots = 319,
    WildOnions = 320,
    WildOnionBase = 321,
    WildOnionLeaf = 322,
    WildPotatoes = 323,
    WildPotatoBase = 324,
    WildPotatoLeaf = 325,
    WildRiceBody = 326,
    WildRiceTip = 327,
    WildTomatoes = 328,
    WildWheat = 329,
    MelonBlock = 330,
    PumpkinBlock = 331,
    CropCocoaStage0 = 332,
    CropCocoaStage1 = 333,
    CropCocoaStage2 = 334,
    CropCoconutStage1 = 335,
    CropCoconutStage2 = 336,
    CropCoconutStage3 = 337,
    CropBeetroot = 338,
    CropBeetrootsBase = 339,
    CropBeetrootsStage0 = 340,
    CropBeetrootsStage1 = 341,
    CropBeetrootsStage2 = 342,
    CropBeetrootsStage3 = 343,
    CropBuddingTomatoesStage0 = 344,
    CropBuddingTomatoesStage1 = 345,
    CropBuddingTomatoesStage2 = 346,
    CropBuddingTomatoesStage3 = 347,
    CropCabbage = 348,
    CropCabbageBase = 349,
    CropCabbageBaseLeafs = 350,
    CropCabbagesStage0 = 351,
    CropCabbagesStage1 = 352,
    CropCabbagesStage2 = 353,
    CropCabbagesStage3 = 354,
    CropCarrot = 355,
    CropCarrotsStage0 = 356,
    CropCarrotsStage1 = 357,
    CropCarrotsStage2 = 358,
    CropCarrotsStage3 = 359,
    CropOnion = 360,
    CropOnionBase = 361,
    CropOnionsStage0 = 362,
    CropOnionsStage1 = 363,
    CropOnionsStage2 = 364,
    CropOnionsStage3 = 365,
    CropPotato = 366,
    CropPotatoesBase = 367,
    CropPotatoesStage0 = 368,
    CropPotatoesStage1 = 369,
    CropPotatoesStage2 = 370,
    CropPotatoesStage3 = 371,
    CropPumpkinStemAttached = 372,
    CropPumpkinStemStage0 = 373,
    CropPumpkinStemStage1 = 374,
    CropPumpkinStemStage2 = 375,
    CropRicePaniclesStage0 = 376,
    CropRicePaniclesStage1 = 377,
    CropRicePaniclesStage2 = 378,
    CropRicePaniclesStage3 = 379,
    CropRiceStage0 = 380,
    CropRiceStage1 = 381,
    CropRiceStage2 = 382,
    CropRiceStage3 = 383,
    CropRiceSupporting = 384,
    CropTomato = 385,
    CropTomatoBase = 386,
    CropTomatoesStage0 = 387,
    CropTomatoesStage1 = 388,
    CropTomatoesStage2 = 389,
    CropTomatoesStage3 = 390,
    CropMelonStemAttached = 391,
    CropMelonStemStage0 = 392,
    CropMelonStemStage1 = 393,
    CropMelonStemStage2 = 394,
    CropWheatStage0 = 395,
    CropWheatStage1 = 396,
    CropWheatStage2 = 397,
    CropWheatStage3 = 398,
    BoneBlock = 399,
    FleshBlock = 400,
    FurBlock = 401,
    HoneyBlock = 402,
    JellyBlock = 403,
    Cobweb = 404,
    CobwebArch = 405,
    CobwebFloor = 406,
    CobwebHanging = 407,
    PoopBlock = 408,
    FossilAmber = 409,
    FossilBitumen = 410,
    FossilBones = 411,
    FossilMatrix = 412,
    SlimeBlue = 413,
    SlimeGreen = 414,
    SlimeRed = 415,
    AntHill = 416,
    AntHillOpen = 417,
    BeeNest = 418,
    BirdNest = 419,
    HayNest = 420,
    AndesiteBricks = 421,
    ArgilliteBricks = 422,
    BasaltBricks = 423,
    ClayBricksBluish = 424,
    ClayBricksReddish = 425,
    GabbroBricks = 426,
    GraniteBricks = 427,
    KarstBricks = 428,
    LimestoneBricks = 429,
    MarbleBricks = 430,
    MudBricks = 431,
    Ceramic = 432,
    Fabric = 433,
    FabricBlack = 434,
    FabricBlue = 435,
    FabricGreen = 436,
    FabricOrange = 437,
    FabricPink = 438,
    FabricPurple = 439,
    FabricRed = 440,
    FabricYellow = 441,
    Plaster = 442,
    PlasterFrame = 443,
    PlasterFrameBraceL = 444,
    PlasterFrameBraceR = 445,
    PlasterFrameCross = 446,
    Shingles = 447,
    Wool = 448,
    PathDirty = 449,
    PathSandy = 450,
    PathSnowy = 451,
    DecoBook = 452,
    DecoBookOpen = 453,
    DecoBucketCeramic = 454,
    DecoBucketIron = 455,
    DecoBucketWood = 456,
    DecoExplosive = 457,
    Campfire = 458,
    CampfireUnlit = 459,
    Candle = 460,
    CandleLit = 461,
    CandleHolder = 462,
    CandleHolderLit = 463,
    CeramicPot = 464,
    FlowerPot = 465,
    Globe = 466,
    LampWarm = 467,
    LampWarmOff = 468,
    LampCold = 469,
    LampColdOff = 470,
    LampBlue = 471,
    LampBlueOff = 472,
    LampGreen = 473,
    LampGreenOff = 474,
    LampRed = 475,
    LampRedOff = 476,
    TorchFire = 477,
    TorchWarm = 478,
    TorchCold = 479,
    TorchBlue = 480,
    TorchGreen = 481,
    TorchRed = 482,
    Barrel = 483,
    Bookshelf = 484,
    BookshelfEmpty = 485,
    CrateEmpty = 486,
    CrateBeetroot = 487,
    CrateCabbage = 488,
    CrateCarrot = 489,
    CrateOnion = 490,
    CratePotato = 491,
    CrateTomato = 492,
    HayBale = 493,
    RiceBale = 494,
    StrawBale = 495,
    Tnt = 496,
    ElementFire = 497,
    ElementBlueFire = 498,
    ElementGreenFire = 499,
    ElementPurpleFire = 500,
    NullBlockPrototypeBlack = 501,
    NullBlockPrototypeBlue = 502,
    NullBlockPrototypeGreen = 503,
    NullBlockPrototypeOrange = 504,
    NullBlockPrototypePink = 505,
    NullBlockPrototypePurple = 506,
    NullBlockPrototypeRed = 507,
    NullBlockPrototypeWhite = 508,
    NullBlockPrototypeYellow = 509,
    CraftArrow = 510,
    CraftBoneMeal = 511,
    CraftBowl = 512,
    CraftCeramicClump = 513,
    CraftCharcoal = 514,
    CraftClayBrickBluish = 515,
    CraftClayBrickReddish = 516,
    CraftCocoaBeans = 517,
    CraftDriedAlgae = 518,
    CraftGlassBottle = 519,
    CraftGlassJar = 520,
    CraftIngotCopper = 521,
    CraftIngotGold = 522,
    CraftIngotIron = 523,
    CraftIngotSilver = 524,
    CraftIngotTungsten = 525,
    CraftIngotZinc = 526,
    CraftIronHook = 527,
    CraftPlantString = 528,
    CraftRice = 529,
    CraftString = 530,
    CraftSugar = 531,
    CraftSulfurPowder = 532,
    CraftUraniumRod = 533,
    CraftWheatFlour = 534,
    DropAquaAlgaeBullwhip = 535,
    DropAquaAlgaeDelesseria = 536,
    DropAquaAlgaeKelp = 537,
    DropAquaAlgaeSargassum = 538,
    DropBone = 539,
    DropClayBallBluish = 540,
    DropClayBallReddish = 541,
    DropCoconut = 542,
    DropCrystalAmethystShard = 543,
    DropCrystalAquamarineShard = 544,
    DropCrystalCitrineShard = 545,
    DropEgg = 546,
    DropFeather = 547,
    DropFishBones = 548,
    DropGemDiamond = 549,
    DropGemEmerald = 550,
    DropGemJade = 551,
    DropGemRuby = 552,
    DropGemSapphire = 553,
    DropGemTopaz = 554,
    DropGrassClump = 555,
    DropHoneycomb = 556,
    DropJelly = 557,
    DropLeather = 558,
    DropMudClump = 559,
    DropPlantFiber = 560,
    DropPoop = 561,
    DropRabbitFoot = 562,
    DropRawCoal = 563,
    DropRawCopper = 564,
    DropRawGold = 565,
    DropRawIron = 566,
    DropRawSilver = 567,
    DropRawSulfur = 568,
    DropRawTungsten = 569,
    DropRawUranium = 570,
    DropRawZinc = 571,
    DropRicePanicle = 572,
    DropSeedBeetroot = 573,
    DropSeedCabbage = 574,
    DropSeedMelon = 575,
    DropSeedPumpkin = 576,
    DropSeedTomato = 577,
    DropSeedWheat = 578,
    DropSlimeBallBlue = 579,
    DropSlimeBallGreen = 580,
    DropSlimeBallRed = 581,
    DropSnowPile = 582,
    DropArcticMossClump = 583,
    DropMossClump = 584,
    DropStick = 585,
    DropSugarCane = 586,
    DropTundraGrassClump = 587,
    DropWheat = 588,
    DropWorm = 589,
    EquipCopperBoots = 590,
    EquipCopperChestplate = 591,
    EquipCopperGloves = 592,
    EquipCopperHelmet = 593,
    EquipCopperLeggings = 594,
    EquipIronBoots = 595,
    EquipIronChestplate = 596,
    EquipIronGloves = 597,
    EquipIronHelmet = 598,
    EquipIronLeggings = 599,
    EquipNecklaceCopper = 600,
    EquipNecklaceGold = 601,
    EquipNecklaceIron = 602,
    EquipNecklaceSilver = 603,
    EquipNecklaceTungsten = 604,
    EquipNecklaceZinc = 605,
    EquipQuiver = 606,
    EquipQuiverEmpty = 607,
    EquipRingCopper = 608,
    EquipRingGold = 609,
    EquipRingIron = 610,
    EquipRingSilver = 611,
    EquipRingTungsten = 612,
    EquipRingZinc = 613,
    FoodBaconAndEggs = 614,
    FoodBaconCooked = 615,
    FoodBaconRaw = 616,
    FoodBeefCooked = 617,
    FoodBeefRaw = 618,
    FoodBeetroot = 619,
    FoodBeetrootSoup = 620,
    FoodBread = 621,
    FoodCabbage = 622,
    FoodCarrot = 623,
    FoodCheeseSlice = 624,
    FoodCheeseWheel = 625,
    FoodChickenCooked = 626,
    FoodChickenCuts = 627,
    FoodChickenCutsCooked = 628,
    FoodChickenRaw = 629,
    FoodChocolateBar = 630,
    FoodCoconutOpen = 631,
    FoodCodCooked = 632,
    FoodCodRaw = 633,
    FoodCookedRice = 634,
    FoodCookie = 635,
    FoodDrinkAppleJuice = 636,
    FoodDrinkBerryJuice = 637,
    FoodDrinkCactusJuice = 638,
    FoodDrinkHoneyBottle = 639,
    FoodDrinkHotChocolate = 640,
    FoodDrinkMelonJuice = 641,
    FoodDrinkMilkJar = 642,
    FoodDrinkWaterBottle = 643,
    FoodDrinkWaterCanteen = 644,
    FoodDrinkWaterCanteenEmpty = 645,
    FoodFishFilletCooked = 646,
    FoodFishFilletRaw = 647,
    FoodFriedEgg = 648,
    FoodFriedRice = 649,
    FoodHamCooked = 650,
    FoodHamRaw = 651,
    FoodMelonSlice = 652,
    FoodMixedSalad = 653,
    FoodMushroomStew = 654,
    FoodMutton = 655,
    FoodMuttonChops = 656,
    FoodMuttonChopsCooked = 657,
    FoodMuttonCooked = 658,
    FoodOnion = 659,
    FoodPorkchopCooked = 660,
    FoodPorkchopRaw = 661,
    FoodPotato = 662,
    FoodPotatoBaked = 663,
    FoodPumpkinSlice = 664,
    FoodRabbitCooked = 665,
    FoodRabbitRaw = 666,
    FoodRottenFlesh = 667,
    FoodSalmonCooked = 668,
    FoodSalmonRaw = 669,
    FoodSalmonRoll = 670,
    FoodSalmonSlice = 671,
    FoodSweetBerries = 672,
    FoodTomato = 673,
    #[doc(hidden)]
    Retired674 = 674,
    FoodVegetableSoup = 675,
    ItemBook = 676,
    ToolBucketCeramicBlood = 677,
    ToolBucketCeramicEmpty = 678,
    ToolBucketCeramicMilk = 679,
    ToolBucketCeramicSpringWater = 680,
    ToolBucketCeramicWater = 681,
    ToolBucketIronAcid = 682,
    ToolBucketIronBlood = 683,
    ToolBucketIronCoreMagma = 684,
    ToolBucketIronEmpty = 685,
    ToolBucketIronLava = 686,
    ToolBucketIronMilk = 687,
    ToolBucketIronMolten = 688,
    ToolBucketIronOoze = 689,
    ToolBucketIronSludge = 690,
    ToolBucketIronSpringWater = 691,
    ToolBucketIronTar = 692,
    ToolBucketIronWater = 693,
    ToolBucketWoodBlood = 694,
    ToolBucketWoodEmpty = 695,
    ToolBucketWoodMilk = 696,
    ToolBucketWoodSpringWater = 697,
    ToolBucketWoodWater = 698,
    ToolCopperAxe = 699,
    ToolCopperChisel = 700,
    ToolCopperHammer = 701,
    ToolCopperHoe = 702,
    ToolCopperKnife = 703,
    ToolCopperMace = 704,
    ToolCopperPickaxe = 705,
    ToolCopperSaw = 706,
    ToolCopperShears = 707,
    ToolCopperShovel = 708,
    ToolCopperSpear = 709,
    ToolCopperSword = 710,
    ToolCopperTrident = 711,
    ToolCopperWrench = 712,
    ToolIronAxe = 713,
    ToolIronChisel = 714,
    ToolIronHammer = 715,
    ToolIronHoe = 716,
    ToolIronKnife = 717,
    ToolIronMace = 718,
    ToolIronPickaxe = 719,
    ToolIronSaw = 720,
    ToolIronShears = 721,
    ToolIronShovel = 722,
    ToolIronSpear = 723,
    ToolIronSword = 724,
    ToolIronTrident = 725,
    ToolIronWrench = 726,
    ToolPaintBrush = 727,
    ToolPaintBrushBlue = 728,
    ToolPaintBrushGreen = 729,
    ToolPaintBrushOrange = 730,
    ToolPaintBrushPink = 731,
    ToolPaintBrushPurple = 732,
    ToolPaintBrushRed = 733,
    ToolPaintBrushYellow = 734,
    ToolThrowableBomb = 735,
    ToolThrowableExplosives = 736,
    ToolWandAmethyst = 737,
    ToolWandAquamarine = 738,
    ToolWandCitrine = 739,
    ToolWoodenBow = 740,
    ToolWoodenFireStarter = 741,
    ToolWoodenFishingRod = 742,
    ToolWoodenSword = 743,
    CrateApple = 744,
    CrateLemon = 745,
    CrateOrange = 746,
    CratePear = 747,
    CropHangingAppleStage1 = 748,
    CropHangingAppleStage2 = 749,
    CropHangingAppleStage3 = 750,
    CropHangingLemonStage1 = 751,
    CropHangingLemonStage2 = 752,
    CropHangingLemonStage3 = 753,
    CropHangingOrangeStage1 = 754,
    CropHangingOrangeStage2 = 755,
    CropHangingOrangeStage3 = 756,
    FoodApple = 757,
    FoodLemon = 758,
    FoodOrange = 759,
    FoodPear = 760,
    FoodDrinkLemonJuice = 761,
    FoodDrinkOrangeJuice = 762,
    FoodDrinkPearJuice = 763,
    CropHangingPearStage1 = 764,
    CropHangingPearStage2 = 765,
    CropHangingPearStage3 = 766,
    AquaConferva = 767,
    PrefabAnchor = 768,
    PrefabVoid = 769,
    PrefabSocket = 770,
    CobwebHangingBody = 771,
    VegeHangingVinesTip = 772,
    VegeHangingVinesBody = 773,
    DecoIronChain = 774,
    DecoIronLantern = 775,
    DecoGravestone = 776,
    CrystalQuartzSolid = 777,
    CrystalQuartzCluster = 778,
    CrystalQuartzGlinted = 779,
    CraftAlchemyPaper = 780,
    CraftPaper = 781,
    CraftDyeBlack = 782,
    CraftDyeBlue = 783,
    CraftDyeGreen = 784,
    CraftDyeOrange = 785,
    CraftDyePink = 786,
    CraftDyePurple = 787,
    CraftDyeRed = 788,
    CraftDyeWhite = 789,
    CraftDyeYellow = 790,
    CraftRuneArcane = 791,
    CraftRuneBlood = 792,
    CraftRuneFire = 793,
    CraftRuneFrost = 794,
    CraftRuneLightning = 795,
    CraftRuneNature = 796,
    DropCrystalQuartzShard = 797,
    EquipNecklaceDiamond = 798,
    EquipNecklaceEmerald = 799,
    EquipNecklaceJade = 800,
    EquipNecklaceRuby = 801,
    EquipNecklaceSapphire = 802,
    EquipNecklaceTopaz = 803,
    EquipRingDiamond = 804,
    EquipRingEmerald = 805,
    EquipRingJade = 806,
    EquipRingRuby = 807,
    EquipRingSapphire = 808,
    EquipRingTopaz = 809,
    LootCoinCopper = 810,
    LootCoinSilver = 811,
    LootCoinGold = 812,
    ToolPaintBrushBlack = 813,
    ToolPaintBrushWhite = 814,
    ToolPouch = 815,
    ToolStaffNovice = 816,
    ToolStaffAmethyst = 817,
    ToolStaffAquamarine = 818,
    ToolStaffCitrine = 819,
    ToolStaffQuartz = 820,
    ToolWandNovice = 821,
    ToolWandQuartz = 822,
    EquipLeatherHelmet = 823,
    EquipLeatherChestplate = 824,
    EquipLeatherLeggings = 825,
    EquipLeatherBoots = 826,
    EquipLeatherGloves = 827,
    EquipSilverHelmet = 828,
    EquipSilverChestplate = 829,
    EquipSilverLeggings = 830,
    EquipSilverBoots = 831,
    EquipSilverGloves = 832,
    ToolSilverSword = 833,
    EquipCloakWoven = 834,
    EquipCloakWovenBlack = 835,
    EquipCloakWovenBlue = 836,
    EquipCloakWovenGreen = 837,
    EquipCloakWovenOrange = 838,
    EquipCloakWovenPink = 839,
    EquipCloakWovenPurple = 840,
    EquipCloakWovenRed = 841,
    EquipCloakWovenYellow = 842,
    EquipCloakFur = 843,
    EquipCloakLeaf = 844,
    CraftFabric = 845,
    CraftFabricBlack = 846,
    CraftFabricBlue = 847,
    CraftFabricGreen = 848,
    CraftFabricOrange = 849,
    CraftFabricPink = 850,
    CraftFabricPurple = 851,
    CraftFabricRed = 852,
    CraftFabricYellow = 853,
    AquaSeaShells = 854,
    FlowerPotLarge = 855,
    CoralIvory = 856,
    CoralIvoryColony = 857,
    CoralIvoryFan = 858,
    CoralIvoryShelf = 859,
    CoralBrainShelf = 860,
    CoralBubbleShelf = 861,
    CoralFireShelf = 862,
    CoralHornShelf = 863,
    CoralStaghornShelf = 864,
    CoralSunShelf = 865,
    CoralThornShelf = 866,
    CoralTubeShelf = 867,
    MushroomShelf = 868,
    AquaBarnacles = 869,
    AquaBarnacleMass = 870,
    AquaSeaUrchin = 871,
    AquaSeaPickle = 872,
    AquaFanWormBlue = 873,
    AquaFanWormMagenta = 874,
    AquaFanWormOrange = 875,
    NestSpider = 876,
    NestTermiteMound = 877,
    NestTermiteMoundOpen = 878,
    NestAntSpire = 879,
    NestTermiteSpire = 880,
    DriftwoodLog = 881,
    DriftwoodWood = 882,
    DriftwoodBranch = 883,
    PalmSkirtTip = 884,
    PalmSkirtBody = 885,
    WillowStrandsTip = 886,
    WillowStrandsBody = 887,
    VegeSedgeGrassBody = 888,
    VegeSedgeGrassTip = 889,
    DecoThatch = 890,
    DecoWicker = 891,
    OrganicPearlBlock = 892,
    SoilDriedMud = 893,
    DropPearl = 894,
    PoopPile = 895,
    AquaDwarfLilyPad = 896,
    VegeJungleBrake = 897,
    VegeElephantEarBottom = 898,
    VegeElephantEarTop = 899,
    VegeClover = 900,
    VegeBeachGrass = 901,
    VegeCottongrass = 902,
    AquaGiantClam = 903,
    DropSandCommonPile = 904,
    DropSandDunePile = 905,
    DropSandRedPile = 906,
    DropSandWhitePile = 907,
    AquaSeaWhipBody = 908,
    AquaSeaWhipTip = 909,
    VegeAloe = 910,
    FlowerAllium = 911,
    FlowerAzureBluet = 912,
    FlowerBlueOrchid = 913,
    FlowerBluebell = 914,
    FlowerCactusFlower = 915,
    FlowerCornflower = 916,
    FlowerDandelion = 917,
    FlowerHeather = 918,
    FlowerLilyOfTheValley = 919,
    FlowerLupine = 920,
    FlowerMothOrchid = 921,
    FlowerOxeyeDaisy = 922,
    FlowerPoppy = 923,
    FlowerBegoniaBody = 924,
    FlowerBegoniaTip = 925,
    FlowerFireweedBody = 926,
    FlowerFireweedTip = 927,
    FlowerGardeniaBody = 928,
    FlowerGardeniaTip = 929,
    FlowerGoldenrodBody = 930,
    FlowerGoldenrodTip = 931,
    FlowerHeliconiaBody = 932,
    FlowerHeliconiaTip = 933,
    FlowerHydrangeaBody = 934,
    FlowerHydrangeaTip = 935,
    FlowerLilacBody = 936,
    FlowerLilacTip = 937,
    FlowerMartagonLilyBody = 938,
    FlowerMartagonLilyTip = 939,
    FlowerPeonyBody = 940,
    FlowerPeonyTip = 941,
    FlowerRoseBushBody = 942,
    FlowerRoseBushTip = 943,
    FlowerSnapdragonBody = 944,
    FlowerSnapdragonTip = 945,
    AcaciaStripped = 946,
    BirchStripped = 947,
    CherryStripped = 948,
    MahoganyStripped = 949,
    MangroveStripped = 950,
    MapleStripped = 951,
    OakStripped = 952,
    PalmStripped = 953,
    PineStripped = 954,
    WillowStripped = 955,
    YewStripped = 956,
    RootswoodStripped = 957,
    CharredStripped = 958,
    DriftwoodStripped = 959,
    CypressStripped = 960,
    BanyanStripped = 961,
    CypressLog = 962,
    CypressWood = 963,
    CypressBranch = 964,
    CypressLeaves = 965,
    CypressLeavesDead = 966,
    CypressPlanks = 967,
    CypressSapling = 968,
    CypressKnee = 969,
    BanyanLog = 970,
    BanyanWood = 971,
    BanyanBranch = 972,
    BanyanLeaves = 973,
    BanyanLeavesDead = 974,
    BanyanPlanks = 975,
    BanyanSapling = 976,
    BanyanRoot = 977,
    FurCarpet = 978,
    WoolCarpet = 979,
    FabricCarpet = 980,
    FabricCarpetBlack = 981,
    FabricCarpetBlue = 982,
    FabricCarpetGreen = 983,
    FabricCarpetOrange = 984,
    FabricCarpetPink = 985,
    FabricCarpetPurple = 986,
    FabricCarpetRed = 987,
    FabricCarpetYellow = 988,
    AquaAlgae = 989,
    VegeMossClump = 990,
    VegeLichen = 991,
    VegeIvy = 992,
    AquaPondweed = 993,
    AquaPondweedPlant = 994,
    AquaPondweedMat = 995,
    VegeArcticMossClump = 996,
    VegeArcticMossVines = 997,
    VegeArcticMossSetaeBody = 998,
    VegeArcticMossSetaeTip = 999,
    VegeDesertBloom = 1000,
    AquaDeadAlgae = 1001,
    FlowerPinkPetals = 1002,
    FlowerWildflowers = 1003,
    FlowerForgetMeNot = 1004,
    FlowerWallRose = 1005,
    FlowerWallWisteria = 1006,
    SpawnCow = 1007,
    SpawnPig = 1008,
    SpawnSheep = 1009,
    SpawnRabbit = 1010,
    SpawnDeer = 1011,
    SpawnWolf = 1012,
    SpawnBear = 1013,
    SpawnFox = 1014,
    SpawnBoar = 1015,
    SpawnGoat = 1016,
    SpawnChicken = 1017,
    SpawnOwl = 1018,
    SpawnEagle = 1019,
    SpawnGull = 1020,
    SpawnVulture = 1021,
    SpawnRaven = 1022,
    SpawnBlueJay = 1023,
    SpawnCanary = 1024,
    SpawnCardinal = 1025,
    SpawnFinch = 1026,
    SpawnRobin = 1027,
    SpawnSparrow = 1028,
    SpawnCod = 1029,
    SpawnSalmon = 1030,
    SpawnPufferfish = 1031,
    SpawnAnglerfish = 1032,
    SpawnBass = 1033,
    SpawnCarp = 1034,
    SpawnCatfish = 1035,
    SpawnCavefish = 1036,
    SpawnKoi = 1037,
    SpawnPiranha = 1038,
    SpawnDolphin = 1039,
    SpawnSquid = 1040,
    SpawnTurtle = 1041,
    SpawnOctopus = 1042,
    SpawnStingray = 1043,
    SpawnNarwhal = 1044,
    SpawnReefShark = 1045,
    SpawnGreatWhiteShark = 1046,
    SpawnHammerheadShark = 1047,
    SpawnOrca = 1048,
    SpawnWhale = 1049,
    SpawnAnt = 1050,
    SpawnTermite = 1051,
    SpawnCrocodile = 1052,
    SpawnGiantSquid = 1053,
    SpawnJelly = 1054,
    SpawnOrcPlains = 1055,
    SpawnOrcAsh = 1056,
    SpawnOrcSteppe = 1057,
    SpawnGoblinForest = 1058,
    SpawnGoblinCave = 1059,
    SpawnGoblinSwamp = 1060,
    SpawnTrollIce = 1061,
    SpawnTrollRock = 1062,
    SpawnTrollDeep = 1063,
    SpawnNpcNordling = 1064,
    SpawnNpcSunlander = 1065,
    SpawnNpcCoastalHuman = 1066,
    SpawnNpcWoodElf = 1067,
    SpawnNpcDarkElf = 1068,
    SpawnNpcHighElf = 1069,
    SpawnNpcMountainDwarf = 1070,
    SpawnNpcDeepDwarf = 1071,
    SpawnNpcHillDwarf = 1072,
}

const GROUP_LIQUIDS_FROST: &[Voxel] = &[
    Voxel::LiquidAcid,
    Voxel::LiquidBlood,
    Voxel::LiquidCoreMagma,
    Voxel::LiquidLava,
    Voxel::LiquidMilk,
    Voxel::LiquidMolten,
    Voxel::LiquidOoze,
    Voxel::LiquidSludge,
    Voxel::LiquidSpringWater,
    Voxel::LiquidTar,
    Voxel::LiquidWater,
    Voxel::FrostBlackIce,
    Voxel::FrostBlueIce,
    Voxel::FrostIce,
    Voxel::FrostIcePacked,
];

const GROUP_SOILS_TURFS: &[Voxel] = &[
    Voxel::Grass,
    Voxel::TundraGrass,
    Voxel::SeagrassSand,
    Voxel::Snow,
    Voxel::Moss,
    Voxel::MossCarpet,
    Voxel::ArcticMoss,
    Voxel::ArcticMossCarpet,
    Voxel::Ash,
    Voxel::CalicheCoarse,
    Voxel::CalicheDirt,
    Voxel::ClayBluish,
    Voxel::ClayReddish,
    Voxel::GravelDirty,
    Voxel::GravelRocky,
    Voxel::GravelSandy,
    Voxel::LateriteCoarse,
    Voxel::LateriteDirt,
    Voxel::LoamCoarse,
    Voxel::LoamDirt,
    Voxel::LoamTilled,
    Voxel::Mud,
    Voxel::PackedMud,
    Voxel::SoilDriedMud,
    Voxel::Mulch,
    Voxel::Mycelium,
    Voxel::PeatCoarse,
    Voxel::PeatDirt,
    Voxel::PeatTilled,
    Voxel::PermafrostCoarse,
    Voxel::PermafrostDirt,
    Voxel::SandCommon,
    Voxel::SandDune,
    Voxel::SandRed,
    Voxel::SandWhite,
    Voxel::SiltCoarse,
    Voxel::SiltDirt,
    Voxel::SiltTilled,
    Voxel::Terracotta,
];

const GROUP_ROCKS_PEBBLES: &[Voxel] = &[
    Voxel::Andesite,
    Voxel::CobbledAndesite,
    Voxel::Argillite,
    Voxel::CobbledArgillite,
    Voxel::Basalt,
    Voxel::CobbledBasalt,
    Voxel::Gabbro,
    Voxel::CobbledGabbro,
    Voxel::Granite,
    Voxel::CobbledGranite,
    Voxel::Karst,
    Voxel::CobbledKarst,
    Voxel::Limestone,
    Voxel::CobbledLimestone,
    Voxel::Magma,
    Voxel::CobbledMagma,
    Voxel::Mantle,
    Voxel::CobbledMantle,
    Voxel::Marble,
    Voxel::CobbledMarble,
    Voxel::GeyseriteRed,
    Voxel::GeyseriteWhite,
    Voxel::GeyseriteYellow,
    Voxel::Obsidian,
    Voxel::AndesitePebble,
    Voxel::AndesiteRubble,
    Voxel::AndesiteSpike,
    Voxel::ArgillitePebble,
    Voxel::ArgilliteRubble,
    Voxel::ArgilliteSpike,
    Voxel::BasaltPebble,
    Voxel::BasaltRubble,
    Voxel::BasaltSpike,
    Voxel::GabbroPebble,
    Voxel::GabbroRubble,
    Voxel::GabbroSpike,
    Voxel::GranitePebble,
    Voxel::GraniteRubble,
    Voxel::GraniteSpike,
    Voxel::KarstPebble,
    Voxel::KarstRubble,
    Voxel::KarstSpike,
    Voxel::LimestonePebble,
    Voxel::LimestoneRubble,
    Voxel::LimestoneSpike,
    Voxel::MarblePebble,
    Voxel::MarbleRubble,
    Voxel::MarbleSpike,
];

const GROUP_ORES: &[Voxel] = &[
    Voxel::OreCoal,
    Voxel::OreSulfur,
    Voxel::OreUranium,
    Voxel::OreDiamond,
    Voxel::OreEmerald,
    Voxel::OreJade,
    Voxel::OreRuby,
    Voxel::OreSapphire,
    Voxel::OreTopaz,
    Voxel::OreCopper,
    Voxel::OreGold,
    Voxel::OreIron,
    Voxel::OreSilver,
    Voxel::OreTungsten,
    Voxel::OreZinc,
];

const GROUP_CRYSTALS: &[Voxel] = &[
    Voxel::CrystalAmethystSolid,
    Voxel::CrystalAmethystCluster,
    Voxel::CrystalAmethystGlinted,
    Voxel::CrystalAquamarineSolid,
    Voxel::CrystalAquamarineCluster,
    Voxel::CrystalAquamarineGlinted,
    Voxel::CrystalCitrineSolid,
    Voxel::CrystalCitrineCluster,
    Voxel::CrystalCitrineGlinted,
    Voxel::CrystalQuartzSolid,
    Voxel::CrystalQuartzCluster,
    Voxel::CrystalQuartzGlinted,
];

const GROUP_AQUATIC_CORALS: &[Voxel] = &[
    Voxel::AlgaeBullwhip,
    Voxel::AlgaeBullwhipPlant,
    Voxel::AlgaeDelesseria,
    Voxel::AlgaeDelesseriaPlant,
    Voxel::AlgaeKelp,
    Voxel::AlgaeKelpPlant,
    Voxel::AlgaeSargassum,
    Voxel::AlgaeSargassumPlant,
    Voxel::CoralBrain,
    Voxel::CoralBrainColony,
    Voxel::CoralBrainFan,
    Voxel::CoralBrainShelf,
    Voxel::CoralBubble,
    Voxel::CoralBubbleColony,
    Voxel::CoralBubbleFan,
    Voxel::CoralBubbleShelf,
    Voxel::CoralFire,
    Voxel::CoralFireColony,
    Voxel::CoralFireFan,
    Voxel::CoralFireShelf,
    Voxel::CoralHorn,
    Voxel::CoralHornColony,
    Voxel::CoralHornFan,
    Voxel::CoralHornShelf,
    Voxel::CoralIvory,
    Voxel::CoralIvoryColony,
    Voxel::CoralIvoryFan,
    Voxel::CoralIvoryShelf,
    Voxel::CoralStaghorn,
    Voxel::CoralStaghornColony,
    Voxel::CoralStaghornFan,
    Voxel::CoralStaghornShelf,
    Voxel::CoralSun,
    Voxel::CoralSunColony,
    Voxel::CoralSunFan,
    Voxel::CoralSunShelf,
    Voxel::CoralThorn,
    Voxel::CoralThornColony,
    Voxel::CoralThornFan,
    Voxel::CoralThornShelf,
    Voxel::CoralTube,
    Voxel::CoralTubeColony,
    Voxel::CoralTubeFan,
    Voxel::CoralTubeShelf,
    Voxel::Coralstone,
    Voxel::Reefstone,
    Voxel::GeothermalCobbled,
    Voxel::GeothermalVent,
    Voxel::Duckweed,
    Voxel::LilyPad,
    Voxel::VictoriaAmazonica,
    Voxel::WaterLiliesPink,
    Voxel::WaterLiliesWhite,
    Voxel::WaterLiliesYellow,
    Voxel::AquaConferva,
    Voxel::AquaDwarfLilyPad,
    Voxel::AquaGiantClam,
    Voxel::AquaSeaShells,
    Voxel::AquaBarnacles,
    Voxel::AquaBarnacleMass,
    Voxel::AquaSeaUrchin,
    Voxel::AquaSeaPickle,
    Voxel::AquaFanWormBlue,
    Voxel::AquaFanWormMagenta,
    Voxel::AquaFanWormOrange,
    Voxel::Seagrass,
    Voxel::SeagrassBody,
    Voxel::SeagrassTip,
    Voxel::Seaweed,
    Voxel::AquaSeaWhipBody,
    Voxel::AquaSeaWhipTip,
    Voxel::AquaAlgae,
    Voxel::AquaPondweed,
    Voxel::AquaPondweedPlant,
    Voxel::AquaPondweedMat,
    Voxel::AquaDeadAlgae,
];

const GROUP_TREES_WOOD: &[Voxel] = &[
    Voxel::AcaciaLog,
    Voxel::AcaciaWood,
    Voxel::AcaciaBranch,
    Voxel::AcaciaLeaves,
    Voxel::AcaciaLeavesDead,
    Voxel::AcaciaPlanks,
    Voxel::AcaciaSapling,
    Voxel::BirchLog,
    Voxel::BirchWood,
    Voxel::BirchBranch,
    Voxel::BirchLeaves,
    Voxel::BirchLeavesDead,
    Voxel::BirchPlanks,
    Voxel::BirchSapling,
    Voxel::CherryLog,
    Voxel::CherryWood,
    Voxel::CherryBranch,
    Voxel::CherryLeaves,
    Voxel::CherryLeavesDead,
    Voxel::CherryPlanks,
    Voxel::CherrySapling,
    Voxel::MahoganyLog,
    Voxel::MahoganyWood,
    Voxel::MahoganyBranch,
    Voxel::MahoganyLeaves,
    Voxel::MahoganyLeavesDead,
    Voxel::MahoganyPlanks,
    Voxel::MahoganySapling,
    Voxel::MangroveLog,
    Voxel::MangroveWood,
    Voxel::MangroveBranch,
    Voxel::MangroveLeaves,
    Voxel::MangroveLeavesDead,
    Voxel::MangrovePlanks,
    Voxel::MangroveSapling,
    Voxel::MangroveRoots,
    Voxel::MapleLog,
    Voxel::MapleWood,
    Voxel::MapleBranch,
    Voxel::MapleLeavesOrange,
    Voxel::MapleLeavesRed,
    Voxel::MapleLeavesYellow,
    Voxel::MapleLeavesDead,
    Voxel::MaplePlanks,
    Voxel::MapleSapling,
    Voxel::OakLog,
    Voxel::OakWood,
    Voxel::OakBranch,
    Voxel::OakLeaves,
    Voxel::OakLeavesDead,
    Voxel::OakPlanks,
    Voxel::OakSapling,
    Voxel::PalmLog,
    Voxel::PalmWood,
    Voxel::PalmBranch,
    Voxel::PalmLeaves,
    Voxel::PalmLeavesDead,
    Voxel::PalmPlanks,
    Voxel::PalmSapling,
    Voxel::PalmSkirtTip,
    Voxel::PalmSkirtBody,
    Voxel::PineLog,
    Voxel::PineWood,
    Voxel::PineBranch,
    Voxel::PineLeaves,
    Voxel::PineLeavesDead,
    Voxel::PinePlanks,
    Voxel::PineSapling,
    Voxel::WillowLog,
    Voxel::WillowWood,
    Voxel::WillowBranch,
    Voxel::WillowLeaves,
    Voxel::WillowLeavesDead,
    Voxel::WillowPlanks,
    Voxel::WillowSapling,
    Voxel::WillowStrandsTip,
    Voxel::WillowStrandsBody,
    Voxel::YewLog,
    Voxel::YewWood,
    Voxel::YewBranch,
    Voxel::YewLeaves,
    Voxel::YewLeavesDead,
    Voxel::YewPlanks,
    Voxel::YewSapling,
    Voxel::RootswoodLog,
    Voxel::RootswoodWood,
    Voxel::RootswoodBranch,
    Voxel::CharredLog,
    Voxel::CharredWood,
    Voxel::CharredBranch,
    Voxel::CharredPlanks,
    Voxel::DriftwoodLog,
    Voxel::DriftwoodWood,
    Voxel::DriftwoodBranch,
    Voxel::DriftwoodStripped,
    Voxel::AcaciaStripped,
    Voxel::BirchStripped,
    Voxel::CherryStripped,
    Voxel::MahoganyStripped,
    Voxel::MangroveStripped,
    Voxel::MapleStripped,
    Voxel::OakStripped,
    Voxel::PalmStripped,
    Voxel::PineStripped,
    Voxel::WillowStripped,
    Voxel::YewStripped,
    Voxel::RootswoodStripped,
    Voxel::CharredStripped,
    Voxel::CypressLog,
    Voxel::CypressWood,
    Voxel::CypressStripped,
    Voxel::CypressBranch,
    Voxel::CypressLeaves,
    Voxel::CypressLeavesDead,
    Voxel::CypressPlanks,
    Voxel::CypressSapling,
    Voxel::CypressKnee,
    Voxel::BanyanLog,
    Voxel::BanyanWood,
    Voxel::BanyanStripped,
    Voxel::BanyanBranch,
    Voxel::BanyanLeaves,
    Voxel::BanyanLeavesDead,
    Voxel::BanyanPlanks,
    Voxel::BanyanSapling,
    Voxel::BanyanRoot,
    Voxel::StickPile,
];

const GROUP_MUSHROOMS: &[Voxel] = &[
    Voxel::MushroomAmanita,
    Voxel::MushroomAmanitaCap,
    Voxel::MushroomField,
    Voxel::MushroomFieldCap,
    Voxel::MushroomIndigo,
    Voxel::MushroomIndigoCap,
    Voxel::MushroomPorcini,
    Voxel::MushroomPorciniCap,
    Voxel::MushroomStem,
    Voxel::MushroomInside,
    Voxel::MushroomShelf,
];

const GROUP_VEGETATION: &[Voxel] = &[
    Voxel::VegeArcticMossHangingBody,
    Voxel::VegeArcticMossHangingTip,
    Voxel::VegeArcticMossgrass,
    Voxel::VegeAloe,
    Voxel::VegeBracken,
    Voxel::VegeBush,
    Voxel::VegeCactusBarrel,
    Voxel::VegeCactusPrickly,
    Voxel::VegeCattailBody,
    Voxel::VegeCattailBush,
    Voxel::VegeCattailTip,
    Voxel::VegeDeadBush,
    Voxel::VegeDrygrass,
    Voxel::VegeBeachGrass,
    Voxel::VegeClover,
    Voxel::VegeCottongrass,
    Voxel::VegeMossClump,
    Voxel::VegeArcticMossClump,
    Voxel::VegeLichen,
    Voxel::VegeIvy,
    Voxel::VegeDesertBloom,
    Voxel::VegeElephantEarBottom,
    Voxel::VegeElephantEarTop,
    Voxel::VegeFern,
    Voxel::VegeHangingCaveVinesBody,
    Voxel::VegeHangingCaveVinesTip,
    Voxel::VegeHangingRootsBody,
    Voxel::VegeHangingRootsTip,
    Voxel::VegeHangingVinesBody,
    Voxel::VegeHangingVinesTip,
    Voxel::VegeJungleBrake,
    Voxel::VegeJungleFernBody,
    Voxel::VegeJungleFernTip,
    Voxel::VegeLeafLitter,
    Voxel::VegeMossHangingBody,
    Voxel::VegeMossHangingTip,
    Voxel::VegeMossSetaeBody,
    Voxel::VegeMossSetaeTip,
    Voxel::VegeMossVines,
    Voxel::VegeArcticMossSetaeBody,
    Voxel::VegeArcticMossSetaeTip,
    Voxel::VegeArcticMossVines,
    Voxel::VegeMossgrass,
    Voxel::VegeMyceliumSprouts,
    Voxel::VegeRootlet,
    Voxel::VegeSandyShrub,
    Voxel::VegeSeaOatsBody,
    Voxel::VegeSeaOatsTip,
    Voxel::VegeSedgeGrassBody,
    Voxel::VegeSedgeGrassTip,
    Voxel::VegeSilvergrassBody,
    Voxel::VegeSilvergrassTip,
    Voxel::VegeTundraBush,
    Voxel::VegeTundraWildgrass,
    Voxel::VegeVines,
    Voxel::VegeWildgrass,
];

const GROUP_WILD_FLORA: &[Voxel] = &[
    Voxel::WildBambooSapling,
    Voxel::WildBambooStalk,
    Voxel::WildCactus,
    Voxel::WildSugarCaneBody,
    Voxel::WildSugarCaneTip,
    Voxel::WildBeetroots,
    Voxel::WildBeetrootsBase,
    Voxel::WildCabbages,
    Voxel::WildCabbageBase,
    Voxel::WildCabbageLeaf,
    Voxel::WildCarrots,
    Voxel::WildOnions,
    Voxel::WildOnionBase,
    Voxel::WildOnionLeaf,
    Voxel::WildPotatoes,
    Voxel::WildPotatoBase,
    Voxel::WildPotatoLeaf,
    Voxel::WildRiceBody,
    Voxel::WildRiceTip,
    Voxel::WildTomatoes,
    Voxel::WildWheat,
];

const GROUP_CROPS: &[Voxel] = &[
    Voxel::MelonBlock,
    Voxel::PumpkinBlock,
    Voxel::CropCocoaStage0,
    Voxel::CropCocoaStage1,
    Voxel::CropCocoaStage2,
    Voxel::CropCoconutStage1,
    Voxel::CropCoconutStage2,
    Voxel::CropCoconutStage3,
    Voxel::CropHangingAppleStage1,
    Voxel::CropHangingAppleStage2,
    Voxel::CropHangingAppleStage3,
    Voxel::CropHangingLemonStage1,
    Voxel::CropHangingLemonStage2,
    Voxel::CropHangingLemonStage3,
    Voxel::CropHangingOrangeStage1,
    Voxel::CropHangingOrangeStage2,
    Voxel::CropHangingOrangeStage3,
    Voxel::CropHangingPearStage1,
    Voxel::CropHangingPearStage2,
    Voxel::CropHangingPearStage3,
    Voxel::CropBeetroot,
    Voxel::CropBeetrootsBase,
    Voxel::CropBeetrootsStage0,
    Voxel::CropBeetrootsStage1,
    Voxel::CropBeetrootsStage2,
    Voxel::CropBeetrootsStage3,
    Voxel::CropBuddingTomatoesStage0,
    Voxel::CropBuddingTomatoesStage1,
    Voxel::CropBuddingTomatoesStage2,
    Voxel::CropBuddingTomatoesStage3,
    Voxel::CropCabbage,
    Voxel::CropCabbageBase,
    Voxel::CropCabbageBaseLeafs,
    Voxel::CropCabbagesStage0,
    Voxel::CropCabbagesStage1,
    Voxel::CropCabbagesStage2,
    Voxel::CropCabbagesStage3,
    Voxel::CropCarrot,
    Voxel::CropCarrotsStage0,
    Voxel::CropCarrotsStage1,
    Voxel::CropCarrotsStage2,
    Voxel::CropCarrotsStage3,
    Voxel::CropOnion,
    Voxel::CropOnionBase,
    Voxel::CropOnionsStage0,
    Voxel::CropOnionsStage1,
    Voxel::CropOnionsStage2,
    Voxel::CropOnionsStage3,
    Voxel::CropPotato,
    Voxel::CropPotatoesBase,
    Voxel::CropPotatoesStage0,
    Voxel::CropPotatoesStage1,
    Voxel::CropPotatoesStage2,
    Voxel::CropPotatoesStage3,
    Voxel::CropPumpkinStemAttached,
    Voxel::CropPumpkinStemStage0,
    Voxel::CropPumpkinStemStage1,
    Voxel::CropPumpkinStemStage2,
    Voxel::CropRicePaniclesStage0,
    Voxel::CropRicePaniclesStage1,
    Voxel::CropRicePaniclesStage2,
    Voxel::CropRicePaniclesStage3,
    Voxel::CropRiceStage0,
    Voxel::CropRiceStage1,
    Voxel::CropRiceStage2,
    Voxel::CropRiceStage3,
    Voxel::CropRiceSupporting,
    Voxel::CropTomato,
    Voxel::CropTomatoBase,
    Voxel::CropTomatoesStage0,
    Voxel::CropTomatoesStage1,
    Voxel::CropTomatoesStage2,
    Voxel::CropTomatoesStage3,
    Voxel::CropMelonStemAttached,
    Voxel::CropMelonStemStage0,
    Voxel::CropMelonStemStage1,
    Voxel::CropMelonStemStage2,
    Voxel::CropWheatStage0,
    Voxel::CropWheatStage1,
    Voxel::CropWheatStage2,
    Voxel::CropWheatStage3,
];

const GROUP_ORGANIC_NESTS: &[Voxel] = &[
    Voxel::BoneBlock,
    Voxel::FleshBlock,
    Voxel::FurBlock,
    Voxel::HoneyBlock,
    Voxel::JellyBlock,
    Voxel::Cobweb,
    Voxel::CobwebArch,
    Voxel::CobwebFloor,
    Voxel::CobwebHanging,
    Voxel::PoopBlock,
    Voxel::PoopPile,
    Voxel::FossilAmber,
    Voxel::FossilBitumen,
    Voxel::FossilBones,
    Voxel::FossilMatrix,
    Voxel::SlimeBlue,
    Voxel::SlimeGreen,
    Voxel::SlimeRed,
    Voxel::AntHill,
    Voxel::AntHillOpen,
    Voxel::NestAntSpire,
    Voxel::NestTermiteMound,
    Voxel::NestTermiteMoundOpen,
    Voxel::NestTermiteSpire,
    Voxel::NestSpider,
    Voxel::OrganicPearlBlock,
    Voxel::FurCarpet,
    Voxel::BeeNest,
    Voxel::BirdNest,
    Voxel::HayNest,
];

const GROUP_DECORATION_LIGHTS: &[Voxel] = &[
    Voxel::AndesiteBricks,
    Voxel::ArgilliteBricks,
    Voxel::BasaltBricks,
    Voxel::ClayBricksBluish,
    Voxel::ClayBricksReddish,
    Voxel::GabbroBricks,
    Voxel::GraniteBricks,
    Voxel::KarstBricks,
    Voxel::LimestoneBricks,
    Voxel::MarbleBricks,
    Voxel::MudBricks,
    Voxel::Ceramic,
    Voxel::Fabric,
    Voxel::FabricBlack,
    Voxel::FabricBlue,
    Voxel::FabricGreen,
    Voxel::FabricOrange,
    Voxel::FabricPink,
    Voxel::FabricPurple,
    Voxel::FabricRed,
    Voxel::FabricYellow,
    Voxel::FabricCarpet,
    Voxel::FabricCarpetBlack,
    Voxel::FabricCarpetBlue,
    Voxel::FabricCarpetGreen,
    Voxel::FabricCarpetOrange,
    Voxel::FabricCarpetPink,
    Voxel::FabricCarpetPurple,
    Voxel::FabricCarpetRed,
    Voxel::FabricCarpetYellow,
    Voxel::Plaster,
    Voxel::PlasterFrame,
    Voxel::PlasterFrameBraceL,
    Voxel::PlasterFrameBraceR,
    Voxel::PlasterFrameCross,
    Voxel::Shingles,
    Voxel::DecoThatch,
    Voxel::DecoWicker,
    Voxel::Wool,
    Voxel::WoolCarpet,
    Voxel::PathDirty,
    Voxel::PathSandy,
    Voxel::PathSnowy,
    Voxel::DecoBook,
    Voxel::DecoBookOpen,
    Voxel::DecoBucketCeramic,
    Voxel::DecoBucketIron,
    Voxel::DecoBucketWood,
    Voxel::DecoExplosive,
    Voxel::Campfire,
    Voxel::CampfireUnlit,
    Voxel::Candle,
    Voxel::CandleLit,
    Voxel::CandleHolder,
    Voxel::CandleHolderLit,
    Voxel::CeramicPot,
    Voxel::DecoGravestone,
    Voxel::DecoIronChain,
    Voxel::DecoIronLantern,
    Voxel::FlowerPot,
    Voxel::FlowerPotLarge,
    Voxel::Globe,
    Voxel::LampWarm,
    Voxel::LampWarmOff,
    Voxel::LampCold,
    Voxel::LampColdOff,
    Voxel::LampBlue,
    Voxel::LampBlueOff,
    Voxel::LampGreen,
    Voxel::LampGreenOff,
    Voxel::LampRed,
    Voxel::LampRedOff,
    Voxel::TorchFire,
    Voxel::TorchWarm,
    Voxel::TorchCold,
    Voxel::TorchBlue,
    Voxel::TorchGreen,
    Voxel::TorchRed,
];

const GROUP_UTILITY_STORAGE: &[Voxel] = &[
    Voxel::Barrel,
    Voxel::Bookshelf,
    Voxel::BookshelfEmpty,
    Voxel::CrateEmpty,
    Voxel::CrateBeetroot,
    Voxel::CrateCabbage,
    Voxel::CrateCarrot,
    Voxel::CrateOnion,
    Voxel::CratePotato,
    Voxel::CrateTomato,
    Voxel::CrateApple,
    Voxel::CrateLemon,
    Voxel::CrateOrange,
    Voxel::CratePear,
    Voxel::HayBale,
    Voxel::RiceBale,
    Voxel::StrawBale,
    Voxel::Tnt,
    Voxel::NullBlockPrototypeBlack,
    Voxel::NullBlockPrototypeBlue,
    Voxel::NullBlockPrototypeGreen,
    Voxel::NullBlockPrototypeOrange,
    Voxel::NullBlockPrototypePink,
    Voxel::NullBlockPrototypePurple,
    Voxel::NullBlockPrototypeRed,
    Voxel::NullBlockPrototypeWhite,
    Voxel::NullBlockPrototypeYellow,
];

const GROUP_ELEMENTS: &[Voxel] = &[
    Voxel::ElementFire,
    Voxel::ElementBlueFire,
    Voxel::ElementGreenFire,
    Voxel::ElementPurpleFire,
];

const GROUP_PREFAB_TOOLS: &[Voxel] = &[Voxel::PrefabAnchor, Voxel::PrefabVoid, Voxel::PrefabSocket];

const GROUP_FLOWERS: &[Voxel] = &[
    Voxel::FlowerAllium,
    Voxel::FlowerAzureBluet,
    Voxel::FlowerBlueOrchid,
    Voxel::FlowerBluebell,
    Voxel::FlowerCactusFlower,
    Voxel::FlowerCornflower,
    Voxel::FlowerDandelion,
    Voxel::FlowerHeather,
    Voxel::FlowerLilyOfTheValley,
    Voxel::FlowerLupine,
    Voxel::FlowerMothOrchid,
    Voxel::FlowerOxeyeDaisy,
    Voxel::FlowerPoppy,
    Voxel::FlowerBegoniaBody,
    Voxel::FlowerBegoniaTip,
    Voxel::FlowerFireweedBody,
    Voxel::FlowerFireweedTip,
    Voxel::FlowerGardeniaBody,
    Voxel::FlowerGardeniaTip,
    Voxel::FlowerGoldenrodBody,
    Voxel::FlowerGoldenrodTip,
    Voxel::FlowerHeliconiaBody,
    Voxel::FlowerHeliconiaTip,
    Voxel::FlowerHydrangeaBody,
    Voxel::FlowerHydrangeaTip,
    Voxel::FlowerLilacBody,
    Voxel::FlowerLilacTip,
    Voxel::FlowerMartagonLilyBody,
    Voxel::FlowerMartagonLilyTip,
    Voxel::FlowerPeonyBody,
    Voxel::FlowerPeonyTip,
    Voxel::FlowerRoseBushBody,
    Voxel::FlowerRoseBushTip,
    Voxel::FlowerSnapdragonBody,
    Voxel::FlowerSnapdragonTip,
    Voxel::FlowerPinkPetals,
    Voxel::FlowerWildflowers,
    Voxel::FlowerForgetMeNot,
    Voxel::FlowerWallRose,
    Voxel::FlowerWallWisteria,
];

const GROUP_MOB_SPAWNERS: &[Voxel] = &[
    Voxel::SpawnCow,
    Voxel::SpawnPig,
    Voxel::SpawnSheep,
    Voxel::SpawnRabbit,
    Voxel::SpawnDeer,
    Voxel::SpawnWolf,
    Voxel::SpawnBear,
    Voxel::SpawnFox,
    Voxel::SpawnBoar,
    Voxel::SpawnGoat,
    Voxel::SpawnChicken,
    Voxel::SpawnOwl,
    Voxel::SpawnEagle,
    Voxel::SpawnGull,
    Voxel::SpawnVulture,
    Voxel::SpawnRaven,
    Voxel::SpawnBlueJay,
    Voxel::SpawnCanary,
    Voxel::SpawnCardinal,
    Voxel::SpawnFinch,
    Voxel::SpawnRobin,
    Voxel::SpawnSparrow,
    Voxel::SpawnCod,
    Voxel::SpawnSalmon,
    Voxel::SpawnPufferfish,
    Voxel::SpawnAnglerfish,
    Voxel::SpawnBass,
    Voxel::SpawnCarp,
    Voxel::SpawnCatfish,
    Voxel::SpawnCavefish,
    Voxel::SpawnKoi,
    Voxel::SpawnPiranha,
    Voxel::SpawnDolphin,
    Voxel::SpawnSquid,
    Voxel::SpawnTurtle,
    Voxel::SpawnOctopus,
    Voxel::SpawnStingray,
    Voxel::SpawnNarwhal,
    Voxel::SpawnReefShark,
    Voxel::SpawnGreatWhiteShark,
    Voxel::SpawnHammerheadShark,
    Voxel::SpawnOrca,
    Voxel::SpawnWhale,
    Voxel::SpawnAnt,
    Voxel::SpawnTermite,
    Voxel::SpawnCrocodile,
    Voxel::SpawnGiantSquid,
    Voxel::SpawnJelly,
    Voxel::SpawnOrcPlains,
    Voxel::SpawnOrcAsh,
    Voxel::SpawnOrcSteppe,
    Voxel::SpawnGoblinForest,
    Voxel::SpawnGoblinCave,
    Voxel::SpawnGoblinSwamp,
    Voxel::SpawnTrollIce,
    Voxel::SpawnTrollRock,
    Voxel::SpawnTrollDeep,
    Voxel::SpawnNpcNordling,
    Voxel::SpawnNpcSunlander,
    Voxel::SpawnNpcCoastalHuman,
    Voxel::SpawnNpcWoodElf,
    Voxel::SpawnNpcDarkElf,
    Voxel::SpawnNpcHighElf,
    Voxel::SpawnNpcMountainDwarf,
    Voxel::SpawnNpcDeepDwarf,
    Voxel::SpawnNpcHillDwarf,
];

const CATALOG_GROUPS: &[(&str, &[Voxel])] = &[
    ("Liquids & Frost", GROUP_LIQUIDS_FROST),
    ("Soils & Turfs", GROUP_SOILS_TURFS),
    ("Rocks & Pebbles", GROUP_ROCKS_PEBBLES),
    ("Ores", GROUP_ORES),
    ("Crystals", GROUP_CRYSTALS),
    ("Aquatic & Corals", GROUP_AQUATIC_CORALS),
    ("Trees & Wood", GROUP_TREES_WOOD),
    ("Mushrooms", GROUP_MUSHROOMS),
    ("Flowers", GROUP_FLOWERS),
    ("Vegetation", GROUP_VEGETATION),
    ("Wild Flora", GROUP_WILD_FLORA),
    ("Crops", GROUP_CROPS),
    ("Organic & Nests", GROUP_ORGANIC_NESTS),
    ("Decoration & Lights", GROUP_DECORATION_LIGHTS),
    ("Utility & Storage", GROUP_UTILITY_STORAGE),
    ("Elements", GROUP_ELEMENTS),
    ("Prefab Tools", GROUP_PREFAB_TOOLS),
    ("Mob Miniatures", GROUP_MOB_SPAWNERS),
];

impl Voxel {
    /// Array containing all active, non-placeholder gameplay voxels (indices 3..=1072).
    pub const ALL: [Voxel; 1069] = generate_all_voxels();

    pub const WORLD_BLOCK_COUNT: usize = 574;

    /// Ordered block categories for the Block Laboratory and Creative Inventory.
    pub const fn catalog_groups() -> &'static [(&'static str, &'static [Voxel])] {
        CATALOG_GROUPS
    }

    /// Safely convert a `u16` id to a `Voxel` variant.
    #[inline(always)]
    pub const fn from_u16(val: u16) -> Option<Self> {
        if val <= 1072 {
            // SAFETY: Voxel is #[repr(u16)] with contiguous discriminants from 0 to 1072.
            Some(unsafe { std::mem::transmute::<u16, Self>(val) })
        } else {
            None
        }
    }


    /// True for Creative summoning miniature items (`SpawnCow` .. `SpawnNpcHillDwarf`).
    #[inline(always)]
    pub const fn is_mob_spawner(self) -> bool {
        let id = self as u16;
        id >= Self::SpawnCow as u16 && id <= Self::SpawnNpcHillDwarf as u16
    }

    /// Maps a summoning miniature item to its corresponding `MobKind`.
    pub fn mob_spawner_kind(self) -> Option<crate::entities::MobKind> {
        use crate::entities::{AnimalKind, EnemySubrace, MobKind};
        use crate::player::CharacterSubrace;
        match self {
            Self::SpawnCow => Some(MobKind::Animal(AnimalKind::Cow)),
            Self::SpawnPig => Some(MobKind::Animal(AnimalKind::Pig)),
            Self::SpawnSheep => Some(MobKind::Animal(AnimalKind::Sheep)),
            Self::SpawnRabbit => Some(MobKind::Animal(AnimalKind::Rabbit)),
            Self::SpawnDeer => Some(MobKind::Animal(AnimalKind::Deer)),
            Self::SpawnWolf => Some(MobKind::Animal(AnimalKind::Wolf)),
            Self::SpawnBear => Some(MobKind::Animal(AnimalKind::Bear)),
            Self::SpawnFox => Some(MobKind::Animal(AnimalKind::Fox)),
            Self::SpawnBoar => Some(MobKind::Animal(AnimalKind::Boar)),
            Self::SpawnGoat => Some(MobKind::Animal(AnimalKind::Goat)),
            Self::SpawnChicken => Some(MobKind::Animal(AnimalKind::Chicken)),
            Self::SpawnOwl => Some(MobKind::Animal(AnimalKind::Owl)),
            Self::SpawnEagle => Some(MobKind::Animal(AnimalKind::Eagle)),
            Self::SpawnGull => Some(MobKind::Animal(AnimalKind::Gull)),
            Self::SpawnVulture => Some(MobKind::Animal(AnimalKind::Vulture)),
            Self::SpawnRaven => Some(MobKind::Animal(AnimalKind::Raven)),
            Self::SpawnBlueJay => Some(MobKind::Animal(AnimalKind::BlueJay)),
            Self::SpawnCanary => Some(MobKind::Animal(AnimalKind::Canary)),
            Self::SpawnCardinal => Some(MobKind::Animal(AnimalKind::Cardinal)),
            Self::SpawnFinch => Some(MobKind::Animal(AnimalKind::Finch)),
            Self::SpawnRobin => Some(MobKind::Animal(AnimalKind::Robin)),
            Self::SpawnSparrow => Some(MobKind::Animal(AnimalKind::Sparrow)),
            Self::SpawnCod => Some(MobKind::Animal(AnimalKind::Cod)),
            Self::SpawnSalmon => Some(MobKind::Animal(AnimalKind::Salmon)),
            Self::SpawnPufferfish => Some(MobKind::Animal(AnimalKind::Pufferfish)),
            Self::SpawnAnglerfish => Some(MobKind::Animal(AnimalKind::Anglerfish)),
            Self::SpawnBass => Some(MobKind::Animal(AnimalKind::Bass)),
            Self::SpawnCarp => Some(MobKind::Animal(AnimalKind::Carp)),
            Self::SpawnCatfish => Some(MobKind::Animal(AnimalKind::Catfish)),
            Self::SpawnCavefish => Some(MobKind::Animal(AnimalKind::Cavefish)),
            Self::SpawnKoi => Some(MobKind::Animal(AnimalKind::Koi)),
            Self::SpawnPiranha => Some(MobKind::Animal(AnimalKind::Piranha)),
            Self::SpawnDolphin => Some(MobKind::Animal(AnimalKind::Dolphin)),
            Self::SpawnSquid => Some(MobKind::Animal(AnimalKind::Squid)),
            Self::SpawnTurtle => Some(MobKind::Animal(AnimalKind::Turtle)),
            Self::SpawnOctopus => Some(MobKind::Animal(AnimalKind::Octopus)),
            Self::SpawnStingray => Some(MobKind::Animal(AnimalKind::Stingray)),
            Self::SpawnNarwhal => Some(MobKind::Animal(AnimalKind::Narwhal)),
            Self::SpawnReefShark => Some(MobKind::Animal(AnimalKind::ReefShark)),
            Self::SpawnGreatWhiteShark => Some(MobKind::Animal(AnimalKind::GreatWhiteShark)),
            Self::SpawnHammerheadShark => Some(MobKind::Animal(AnimalKind::HammerheadShark)),
            Self::SpawnOrca => Some(MobKind::Animal(AnimalKind::Orca)),
            Self::SpawnWhale => Some(MobKind::Animal(AnimalKind::Whale)),
            Self::SpawnAnt => Some(MobKind::Animal(AnimalKind::Ant)),
            Self::SpawnTermite => Some(MobKind::Animal(AnimalKind::Termite)),
            Self::SpawnCrocodile => Some(MobKind::Animal(AnimalKind::Crocodile)),
            Self::SpawnGiantSquid => Some(MobKind::Animal(AnimalKind::GiantSquid)),
            Self::SpawnJelly => Some(MobKind::Animal(AnimalKind::Jelly)),
            Self::SpawnOrcPlains => Some(MobKind::Enemy(EnemySubrace::PlainsOrc)),
            Self::SpawnOrcAsh => Some(MobKind::Enemy(EnemySubrace::AshOrc)),
            Self::SpawnOrcSteppe => Some(MobKind::Enemy(EnemySubrace::SteppeOrc)),
            Self::SpawnGoblinForest => Some(MobKind::Enemy(EnemySubrace::ForestGoblin)),
            Self::SpawnGoblinCave => Some(MobKind::Enemy(EnemySubrace::CaveGoblin)),
            Self::SpawnGoblinSwamp => Some(MobKind::Enemy(EnemySubrace::SwampGoblin)),
            Self::SpawnTrollIce => Some(MobKind::Enemy(EnemySubrace::IceTroll)),
            Self::SpawnTrollRock => Some(MobKind::Enemy(EnemySubrace::RockTroll)),
            Self::SpawnTrollDeep => Some(MobKind::Enemy(EnemySubrace::DeepTroll)),
            Self::SpawnNpcNordling => Some(MobKind::Npc(CharacterSubrace::Nordling)),
            Self::SpawnNpcSunlander => Some(MobKind::Npc(CharacterSubrace::Sunlander)),
            Self::SpawnNpcCoastalHuman => Some(MobKind::Npc(CharacterSubrace::CoastalHuman)),
            Self::SpawnNpcWoodElf => Some(MobKind::Npc(CharacterSubrace::WoodElf)),
            Self::SpawnNpcDarkElf => Some(MobKind::Npc(CharacterSubrace::DarkElf)),
            Self::SpawnNpcHighElf => Some(MobKind::Npc(CharacterSubrace::HighElf)),
            Self::SpawnNpcMountainDwarf => Some(MobKind::Npc(CharacterSubrace::MountainDwarf)),
            Self::SpawnNpcDeepDwarf => Some(MobKind::Npc(CharacterSubrace::DeepDwarf)),
            Self::SpawnNpcHillDwarf => Some(MobKind::Npc(CharacterSubrace::HillDwarf)),
            _ => None,
        }
    }

    /// Maps a `MobKind` to its summoning miniature item.
    pub fn from_mob_kind(kind: crate::entities::MobKind) -> Option<Self> {
        use crate::entities::{AnimalKind, EnemySubrace, MobKind};
        use crate::player::CharacterSubrace;
        match kind {
            MobKind::Animal(AnimalKind::Cow) => Some(Self::SpawnCow),
            MobKind::Animal(AnimalKind::Pig) => Some(Self::SpawnPig),
            MobKind::Animal(AnimalKind::Sheep) => Some(Self::SpawnSheep),
            MobKind::Animal(AnimalKind::Rabbit) => Some(Self::SpawnRabbit),
            MobKind::Animal(AnimalKind::Deer) => Some(Self::SpawnDeer),
            MobKind::Animal(AnimalKind::Wolf) => Some(Self::SpawnWolf),
            MobKind::Animal(AnimalKind::Bear) => Some(Self::SpawnBear),
            MobKind::Animal(AnimalKind::Fox) => Some(Self::SpawnFox),
            MobKind::Animal(AnimalKind::Boar) => Some(Self::SpawnBoar),
            MobKind::Animal(AnimalKind::Goat) => Some(Self::SpawnGoat),
            MobKind::Animal(AnimalKind::Chicken) => Some(Self::SpawnChicken),
            MobKind::Animal(AnimalKind::Owl) => Some(Self::SpawnOwl),
            MobKind::Animal(AnimalKind::Eagle) => Some(Self::SpawnEagle),
            MobKind::Animal(AnimalKind::Gull) => Some(Self::SpawnGull),
            MobKind::Animal(AnimalKind::Vulture) => Some(Self::SpawnVulture),
            MobKind::Animal(AnimalKind::Raven) => Some(Self::SpawnRaven),
            MobKind::Animal(AnimalKind::BlueJay) => Some(Self::SpawnBlueJay),
            MobKind::Animal(AnimalKind::Canary) => Some(Self::SpawnCanary),
            MobKind::Animal(AnimalKind::Cardinal) => Some(Self::SpawnCardinal),
            MobKind::Animal(AnimalKind::Finch) => Some(Self::SpawnFinch),
            MobKind::Animal(AnimalKind::Robin) => Some(Self::SpawnRobin),
            MobKind::Animal(AnimalKind::Sparrow) => Some(Self::SpawnSparrow),
            MobKind::Animal(AnimalKind::Cod) => Some(Self::SpawnCod),
            MobKind::Animal(AnimalKind::Salmon) => Some(Self::SpawnSalmon),
            MobKind::Animal(AnimalKind::Pufferfish) => Some(Self::SpawnPufferfish),
            MobKind::Animal(AnimalKind::Anglerfish) => Some(Self::SpawnAnglerfish),
            MobKind::Animal(AnimalKind::Bass) => Some(Self::SpawnBass),
            MobKind::Animal(AnimalKind::Carp) => Some(Self::SpawnCarp),
            MobKind::Animal(AnimalKind::Catfish) => Some(Self::SpawnCatfish),
            MobKind::Animal(AnimalKind::Cavefish) => Some(Self::SpawnCavefish),
            MobKind::Animal(AnimalKind::Koi) => Some(Self::SpawnKoi),
            MobKind::Animal(AnimalKind::Piranha) => Some(Self::SpawnPiranha),
            MobKind::Animal(AnimalKind::Dolphin) => Some(Self::SpawnDolphin),
            MobKind::Animal(AnimalKind::Squid) => Some(Self::SpawnSquid),
            MobKind::Animal(AnimalKind::Turtle) => Some(Self::SpawnTurtle),
            MobKind::Animal(AnimalKind::Octopus) => Some(Self::SpawnOctopus),
            MobKind::Animal(AnimalKind::Stingray) => Some(Self::SpawnStingray),
            MobKind::Animal(AnimalKind::Narwhal) => Some(Self::SpawnNarwhal),
            MobKind::Animal(AnimalKind::ReefShark) => Some(Self::SpawnReefShark),
            MobKind::Animal(AnimalKind::GreatWhiteShark) => Some(Self::SpawnGreatWhiteShark),
            MobKind::Animal(AnimalKind::HammerheadShark) => Some(Self::SpawnHammerheadShark),
            MobKind::Animal(AnimalKind::Orca) => Some(Self::SpawnOrca),
            MobKind::Animal(AnimalKind::Whale) => Some(Self::SpawnWhale),
            MobKind::Animal(AnimalKind::Ant) => Some(Self::SpawnAnt),
            MobKind::Animal(AnimalKind::Termite) => Some(Self::SpawnTermite),
            MobKind::Animal(AnimalKind::Crocodile) => Some(Self::SpawnCrocodile),
            MobKind::Animal(AnimalKind::GiantSquid) => Some(Self::SpawnGiantSquid),
            MobKind::Animal(AnimalKind::Jelly) => Some(Self::SpawnJelly),
            MobKind::Enemy(EnemySubrace::PlainsOrc) => Some(Self::SpawnOrcPlains),
            MobKind::Enemy(EnemySubrace::AshOrc) => Some(Self::SpawnOrcAsh),
            MobKind::Enemy(EnemySubrace::SteppeOrc) => Some(Self::SpawnOrcSteppe),
            MobKind::Enemy(EnemySubrace::ForestGoblin) => Some(Self::SpawnGoblinForest),
            MobKind::Enemy(EnemySubrace::CaveGoblin) => Some(Self::SpawnGoblinCave),
            MobKind::Enemy(EnemySubrace::SwampGoblin) => Some(Self::SpawnGoblinSwamp),
            MobKind::Enemy(EnemySubrace::IceTroll) => Some(Self::SpawnTrollIce),
            MobKind::Enemy(EnemySubrace::RockTroll) => Some(Self::SpawnTrollRock),
            MobKind::Enemy(EnemySubrace::DeepTroll) => Some(Self::SpawnTrollDeep),
            MobKind::Npc(CharacterSubrace::Nordling) => Some(Self::SpawnNpcNordling),
            MobKind::Npc(CharacterSubrace::Sunlander) => Some(Self::SpawnNpcSunlander),
            MobKind::Npc(CharacterSubrace::CoastalHuman) => Some(Self::SpawnNpcCoastalHuman),
            MobKind::Npc(CharacterSubrace::WoodElf) => Some(Self::SpawnNpcWoodElf),
            MobKind::Npc(CharacterSubrace::DarkElf) => Some(Self::SpawnNpcDarkElf),
            MobKind::Npc(CharacterSubrace::HighElf) => Some(Self::SpawnNpcHighElf),
            MobKind::Npc(CharacterSubrace::MountainDwarf) => Some(Self::SpawnNpcMountainDwarf),
            MobKind::Npc(CharacterSubrace::DeepDwarf) => Some(Self::SpawnNpcDeepDwarf),
            MobKind::Npc(CharacterSubrace::HillDwarf) => Some(Self::SpawnNpcHillDwarf),
        }
    }

    #[inline(always)]
    pub const fn is_carpet(self) -> bool {
        matches!(
            self,
            Self::MossCarpet
                | Self::ArcticMossCarpet
                | Self::FurCarpet
                | Self::WoolCarpet
                | Self::FabricCarpet
                | Self::FabricCarpetBlack
                | Self::FabricCarpetBlue
                | Self::FabricCarpetGreen
                | Self::FabricCarpetOrange
                | Self::FabricCarpetPink
                | Self::FabricCarpetPurple
                | Self::FabricCarpetRed
                | Self::FabricCarpetYellow
        )
    }

    #[inline(always)]
    pub const fn is_prefab_marker(self) -> bool {
        matches!(
            self,
            Self::PrefabAnchor | Self::PrefabVoid | Self::PrefabSocket
        )
    }

    #[inline(always)]
    pub const fn is_branch(self) -> bool {
        matches!(
            self,
            Self::AcaciaBranch
                | Self::BirchBranch
                | Self::CherryBranch
                | Self::MahoganyBranch
                | Self::MangroveBranch
                | Self::MapleBranch
                | Self::OakBranch
                | Self::PalmBranch
                | Self::PineBranch
                | Self::WillowBranch
                | Self::YewBranch
                | Self::CharredBranch
                | Self::RootswoodBranch
                | Self::DriftwoodBranch
                | Self::CypressBranch
                | Self::BanyanBranch
        )
    }

    #[inline(always)]
    pub const fn is_campfire(self) -> bool {
        matches!(self, Self::Campfire | Self::CampfireUnlit)
    }

    #[inline(always)]
    pub const fn is_secondary_light_variant(self) -> bool {
        matches!(
            self,
            Self::LampBlueOff
                | Self::LampColdOff
                | Self::LampGreenOff
                | Self::LampRedOff
                | Self::LampWarmOff
                | Self::CampfireUnlit
                | Self::CandleLit
                | Self::CandleHolderLit
        )
    }

    #[inline(always)]
    pub const fn toggle_light_state(self) -> Option<Self> {
        match self {
            Self::LampBlue => Some(Self::LampBlueOff),
            Self::LampBlueOff => Some(Self::LampBlue),
            Self::LampCold => Some(Self::LampColdOff),
            Self::LampColdOff => Some(Self::LampCold),
            Self::LampGreen => Some(Self::LampGreenOff),
            Self::LampGreenOff => Some(Self::LampGreen),
            Self::LampRed => Some(Self::LampRedOff),
            Self::LampRedOff => Some(Self::LampRed),
            Self::LampWarm => Some(Self::LampWarmOff),
            Self::LampWarmOff => Some(Self::LampWarm),
            Self::Campfire => Some(Self::CampfireUnlit),
            Self::CampfireUnlit => Some(Self::Campfire),
            Self::Candle => Some(Self::CandleLit),
            Self::CandleLit => Some(Self::Candle),
            Self::CandleHolder => Some(Self::CandleHolderLit),
            Self::CandleHolderLit => Some(Self::CandleHolder),
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn canonical_item_voxel(self) -> Self {
        match self {
            Self::LampBlueOff => Self::LampBlue,
            Self::LampColdOff => Self::LampCold,
            Self::LampGreenOff => Self::LampGreen,
            Self::LampRedOff => Self::LampRed,
            Self::LampWarmOff => Self::LampWarm,
            Self::CampfireUnlit => Self::Campfire,
            Self::CandleLit => Self::Candle,
            Self::CandleHolderLit => Self::CandleHolder,
            Self::VegeHangingCaveVinesBody => Self::VegeHangingCaveVinesTip,
            Self::VegeMossHangingBody => Self::VegeMossHangingTip,
            Self::VegeArcticMossHangingBody => Self::VegeArcticMossHangingTip,
            Self::AlgaeBullwhipPlant => Self::AlgaeBullwhip,
            Self::AlgaeDelesseriaPlant => Self::AlgaeDelesseria,
            Self::AlgaeKelpPlant => Self::AlgaeKelp,
            Self::AlgaeSargassumPlant => Self::AlgaeSargassum,
            Self::WildSugarCaneBody => Self::WildSugarCaneTip,
            Self::DecoBook => Self::ItemBook,
            Self::DecoBookOpen => Self::ItemBook,
            Self::VegeHangingRootsBody => Self::VegeHangingRootsTip,
            Self::CobwebHangingBody => Self::CobwebHanging,
            Self::VegeHangingVinesBody => Self::VegeHangingVinesTip,
            Self::DecoBucketCeramic => Self::ToolBucketCeramicEmpty,
            Self::DecoBucketIron => Self::ToolBucketIronEmpty,
            Self::DecoBucketWood => Self::ToolBucketWoodEmpty,
            Self::DecoExplosive => Self::ToolThrowableExplosives,
            Self::PalmSkirtBody => Self::PalmSkirtTip,
            Self::WillowStrandsBody => Self::WillowStrandsTip,
            Self::VegeSedgeGrassTip => Self::VegeSedgeGrassBody,
            Self::PoopPile => Self::DropPoop,
            Self::VegeElephantEarTop => Self::VegeElephantEarBottom,
            Self::AquaSeaWhipTip => Self::AquaSeaWhipBody,
            Self::FlowerBegoniaTip => Self::FlowerBegoniaBody,
            Self::FlowerFireweedTip => Self::FlowerFireweedBody,
            Self::FlowerGardeniaTip => Self::FlowerGardeniaBody,
            Self::FlowerGoldenrodTip => Self::FlowerGoldenrodBody,
            Self::FlowerHeliconiaTip => Self::FlowerHeliconiaBody,
            Self::FlowerHydrangeaTip => Self::FlowerHydrangeaBody,
            Self::FlowerLilacTip => Self::FlowerLilacBody,
            Self::FlowerMartagonLilyTip => Self::FlowerMartagonLilyBody,
            Self::FlowerPeonyTip => Self::FlowerPeonyBody,
            Self::FlowerRoseBushTip => Self::FlowerRoseBushBody,
            Self::FlowerSnapdragonTip => Self::FlowerSnapdragonBody,
            _ => self,
        }
    }

    /// Resolves a potted small flower (`1..=13`) from `FlowerPot` orientation bits.
    #[inline(always)]
    pub const fn potted_small_flower_from_code(code: u8) -> Option<Self> {
        match code {
            1 => Some(Self::FlowerAllium),
            2 => Some(Self::FlowerAzureBluet),
            3 => Some(Self::FlowerBlueOrchid),
            4 => Some(Self::FlowerBluebell),
            5 => Some(Self::FlowerCactusFlower),
            6 => Some(Self::FlowerCornflower),
            7 => Some(Self::FlowerDandelion),
            8 => Some(Self::FlowerHeather),
            9 => Some(Self::FlowerLilyOfTheValley),
            10 => Some(Self::FlowerLupine),
            11 => Some(Self::FlowerMothOrchid),
            12 => Some(Self::FlowerOxeyeDaisy),
            13 => Some(Self::FlowerPoppy),
            _ => None,
        }
    }

    /// Encodes a single-block flower into its `FlowerPot` orientation code (`1..=13`).
    #[inline(always)]
    pub const fn potted_small_flower_code(self) -> Option<u8> {
        match self {
            Self::FlowerAllium => Some(1),
            Self::FlowerAzureBluet => Some(2),
            Self::FlowerBlueOrchid => Some(3),
            Self::FlowerBluebell => Some(4),
            Self::FlowerCactusFlower => Some(5),
            Self::FlowerCornflower => Some(6),
            Self::FlowerDandelion => Some(7),
            Self::FlowerHeather => Some(8),
            Self::FlowerLilyOfTheValley => Some(9),
            Self::FlowerLupine => Some(10),
            Self::FlowerMothOrchid => Some(11),
            Self::FlowerOxeyeDaisy => Some(12),
            Self::FlowerPoppy => Some(13),
            _ => None,
        }
    }

    /// Resolves a potted double-tall flower body (`1..=11`) from `FlowerPotLarge` orientation bits.
    #[inline(always)]
    pub const fn potted_large_flower_from_code(code: u8) -> Option<Self> {
        match code {
            1 => Some(Self::FlowerBegoniaBody),
            2 => Some(Self::FlowerFireweedBody),
            3 => Some(Self::FlowerGardeniaBody),
            4 => Some(Self::FlowerGoldenrodBody),
            5 => Some(Self::FlowerHeliconiaBody),
            6 => Some(Self::FlowerHydrangeaBody),
            7 => Some(Self::FlowerLilacBody),
            8 => Some(Self::FlowerMartagonLilyBody),
            9 => Some(Self::FlowerPeonyBody),
            10 => Some(Self::FlowerRoseBushBody),
            11 => Some(Self::FlowerSnapdragonBody),
            _ => None,
        }
    }

    /// Encodes a double-tall flower into its `FlowerPotLarge` orientation code (`1..=11`).
    #[inline(always)]
    pub const fn potted_large_flower_code(self) -> Option<u8> {
        match self {
            Self::FlowerBegoniaBody => Some(1),
            Self::FlowerFireweedBody => Some(2),
            Self::FlowerGardeniaBody => Some(3),
            Self::FlowerGoldenrodBody => Some(4),
            Self::FlowerHeliconiaBody => Some(5),
            Self::FlowerHydrangeaBody => Some(6),
            Self::FlowerLilacBody => Some(7),
            Self::FlowerMartagonLilyBody => Some(8),
            Self::FlowerPeonyBody => Some(9),
            Self::FlowerRoseBushBody => Some(10),
            Self::FlowerSnapdragonBody => Some(11),
            _ => None,
        }
    }

    /// Resolves the flower planted inside a `FlowerPot` or `FlowerPotLarge` from its orientation code.
    #[inline(always)]
    pub const fn resolve_potted_plant(self, orientation: u8) -> Option<Self> {
        match self {
            Self::FlowerPot => Self::potted_small_flower_from_code(orientation),
            Self::FlowerPotLarge => Self::potted_large_flower_from_code(orientation),
            _ => None,
        }
    }

    /// Returns the orientation code for planting `plant` inside `self` (`FlowerPot` or `FlowerPotLarge`).
    #[inline(always)]
    pub const fn potted_code_for_plant(self, plant: Self) -> Option<u8> {
        let canonical = plant.canonical_item_voxel();
        match self {
            Self::FlowerPot => canonical.potted_small_flower_code(),
            Self::FlowerPotLarge => canonical.potted_large_flower_code(),
            _ => None,
        }
    }

    /// Resolves a placed bucket voxel (`DecoBucket*`) plus its chunk shape orientation bits
    /// into the exact canonical bucket item (filled with its liquid, or empty).
    #[inline(always)]
    pub const fn resolve_placed_bucket_item(self, orientation: u8) -> Option<Self> {
        let empty_b = match self {
            Self::DecoBucketCeramic => Self::ToolBucketCeramicEmpty,
            Self::DecoBucketIron => Self::ToolBucketIronEmpty,
            Self::DecoBucketWood => Self::ToolBucketWoodEmpty,
            _ => return None,
        };
        if let Some(fluid) = Self::bucket_code_to_fluid(orientation >> 2)
            && let Some(filled) = empty_b.bucket_filled_with(fluid)
        {
            Some(filled)
        } else {
            Some(empty_b)
        }
    }

    #[inline(always)]
    pub const fn is_empty_bucket(self) -> bool {
        matches!(
            self,
            Self::ToolBucketCeramicEmpty | Self::ToolBucketIronEmpty | Self::ToolBucketWoodEmpty
        )
    }

    #[inline(always)]
    pub const fn bucket_filled_with(self, fluid: Self) -> Option<Self> {
        match (self, fluid) {
            (Self::ToolBucketWoodEmpty, Self::LiquidWater | Self::WaterOccupied) => {
                Some(Self::ToolBucketWoodWater)
            }
            (Self::ToolBucketWoodEmpty, Self::LiquidSpringWater) => {
                Some(Self::ToolBucketWoodSpringWater)
            }
            (Self::ToolBucketWoodEmpty, Self::LiquidMilk) => Some(Self::ToolBucketWoodMilk),
            (Self::ToolBucketWoodEmpty, Self::LiquidBlood) => Some(Self::ToolBucketWoodBlood),
            (Self::ToolBucketCeramicEmpty, Self::LiquidWater | Self::WaterOccupied) => {
                Some(Self::ToolBucketCeramicWater)
            }
            (Self::ToolBucketCeramicEmpty, Self::LiquidSpringWater) => {
                Some(Self::ToolBucketCeramicSpringWater)
            }
            (Self::ToolBucketCeramicEmpty, Self::LiquidMilk) => Some(Self::ToolBucketCeramicMilk),
            (Self::ToolBucketCeramicEmpty, Self::LiquidBlood) => Some(Self::ToolBucketCeramicBlood),
            (Self::ToolBucketIronEmpty, Self::LiquidWater | Self::WaterOccupied) => {
                Some(Self::ToolBucketIronWater)
            }
            (Self::ToolBucketIronEmpty, Self::LiquidSpringWater) => {
                Some(Self::ToolBucketIronSpringWater)
            }
            (Self::ToolBucketIronEmpty, Self::LiquidMilk) => Some(Self::ToolBucketIronMilk),
            (Self::ToolBucketIronEmpty, Self::LiquidLava) => Some(Self::ToolBucketIronLava),
            (Self::ToolBucketIronEmpty, Self::LiquidCoreMagma) => {
                Some(Self::ToolBucketIronCoreMagma)
            }
            (Self::ToolBucketIronEmpty, Self::LiquidMolten) => Some(Self::ToolBucketIronMolten),
            (Self::ToolBucketIronEmpty, Self::LiquidAcid) => Some(Self::ToolBucketIronAcid),
            (Self::ToolBucketIronEmpty, Self::LiquidBlood) => Some(Self::ToolBucketIronBlood),
            (Self::ToolBucketIronEmpty, Self::LiquidOoze) => Some(Self::ToolBucketIronOoze),
            (Self::ToolBucketIronEmpty, Self::LiquidSludge) => Some(Self::ToolBucketIronSludge),
            (Self::ToolBucketIronEmpty, Self::LiquidTar) => Some(Self::ToolBucketIronTar),
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn bucket_fluid(self) -> Option<(Self, Self)> {
        match self {
            Self::ToolBucketWoodWater => Some((Self::LiquidWater, Self::ToolBucketWoodEmpty)),
            Self::ToolBucketWoodSpringWater => {
                Some((Self::LiquidSpringWater, Self::ToolBucketWoodEmpty))
            }
            Self::ToolBucketWoodMilk => Some((Self::LiquidMilk, Self::ToolBucketWoodEmpty)),
            Self::ToolBucketWoodBlood => Some((Self::LiquidBlood, Self::ToolBucketWoodEmpty)),
            Self::ToolBucketCeramicWater => Some((Self::LiquidWater, Self::ToolBucketCeramicEmpty)),
            Self::ToolBucketCeramicSpringWater => {
                Some((Self::LiquidSpringWater, Self::ToolBucketCeramicEmpty))
            }
            Self::ToolBucketCeramicMilk => Some((Self::LiquidMilk, Self::ToolBucketCeramicEmpty)),
            Self::ToolBucketCeramicBlood => Some((Self::LiquidBlood, Self::ToolBucketCeramicEmpty)),
            Self::ToolBucketIronWater => Some((Self::LiquidWater, Self::ToolBucketIronEmpty)),
            Self::ToolBucketIronSpringWater => {
                Some((Self::LiquidSpringWater, Self::ToolBucketIronEmpty))
            }
            Self::ToolBucketIronMilk => Some((Self::LiquidMilk, Self::ToolBucketIronEmpty)),
            Self::ToolBucketIronLava => Some((Self::LiquidLava, Self::ToolBucketIronEmpty)),
            Self::ToolBucketIronCoreMagma => {
                Some((Self::LiquidCoreMagma, Self::ToolBucketIronEmpty))
            }
            Self::ToolBucketIronMolten => Some((Self::LiquidMolten, Self::ToolBucketIronEmpty)),
            Self::ToolBucketIronAcid => Some((Self::LiquidAcid, Self::ToolBucketIronEmpty)),
            Self::ToolBucketIronBlood => Some((Self::LiquidBlood, Self::ToolBucketIronEmpty)),
            Self::ToolBucketIronOoze => Some((Self::LiquidOoze, Self::ToolBucketIronEmpty)),
            Self::ToolBucketIronSludge => Some((Self::LiquidSludge, Self::ToolBucketIronEmpty)),
            Self::ToolBucketIronTar => Some((Self::LiquidTar, Self::ToolBucketIronEmpty)),
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn is_bucket(self) -> bool {
        self.is_empty_bucket() || self.bucket_fluid().is_some()
    }

    #[inline(always)]
    pub const fn bucket_fluid_to_code(fluid: Self) -> u8 {
        match fluid {
            Self::LiquidWater | Self::WaterOccupied => 1,
            Self::LiquidSpringWater => 2,
            Self::LiquidLava => 3,
            Self::LiquidAcid => 4,
            Self::LiquidBlood => 5,
            Self::LiquidMilk => 6,
            Self::LiquidOoze => 7,
            Self::LiquidSludge => 8,
            Self::LiquidTar => 9,
            Self::LiquidMolten => 10,
            Self::LiquidCoreMagma => 11,
            _ => 0,
        }
    }

    #[inline(always)]
    pub const fn bucket_code_to_fluid(code: u8) -> Option<Self> {
        match code {
            1 => Some(Self::LiquidWater),
            2 => Some(Self::LiquidSpringWater),
            3 => Some(Self::LiquidLava),
            4 => Some(Self::LiquidAcid),
            5 => Some(Self::LiquidBlood),
            6 => Some(Self::LiquidMilk),
            7 => Some(Self::LiquidOoze),
            8 => Some(Self::LiquidSludge),
            9 => Some(Self::LiquidTar),
            10 => Some(Self::LiquidMolten),
            11 => Some(Self::LiquidCoreMagma),
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn is_ring(self) -> bool {
        matches!(
            self,
            Self::EquipRingCopper
                | Self::EquipRingDiamond
                | Self::EquipRingEmerald
                | Self::EquipRingGold
                | Self::EquipRingIron
                | Self::EquipRingJade
                | Self::EquipRingRuby
                | Self::EquipRingSapphire
                | Self::EquipRingSilver
                | Self::EquipRingTopaz
                | Self::EquipRingTungsten
                | Self::EquipRingZinc
        )
    }

    #[inline(always)]
    pub const fn is_necklace(self) -> bool {
        matches!(
            self,
            Self::EquipNecklaceCopper
                | Self::EquipNecklaceDiamond
                | Self::EquipNecklaceEmerald
                | Self::EquipNecklaceGold
                | Self::EquipNecklaceIron
                | Self::EquipNecklaceJade
                | Self::EquipNecklaceRuby
                | Self::EquipNecklaceSapphire
                | Self::EquipNecklaceSilver
                | Self::EquipNecklaceTopaz
                | Self::EquipNecklaceTungsten
                | Self::EquipNecklaceZinc
        )
    }

    #[inline(always)]
    pub const fn is_gloves(self) -> bool {
        matches!(
            self,
            Self::EquipCopperGloves
                | Self::EquipIronGloves
                | Self::EquipLeatherGloves
                | Self::EquipSilverGloves
        )
    }

    #[inline(always)]
    pub const fn is_cloak(self) -> bool {
        let id = self as u16;
        id >= Self::EquipCloakWoven as u16 && id <= Self::EquipCloakLeaf as u16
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
            Self::CropCoconutStage1 | Self::CropCoconutStage2 | Self::CropCoconutStage3
        )
    }

    #[inline(always)]
    pub const fn is_hanging_fruit(self) -> bool {
        matches!(
            self,
            Self::CropCoconutStage1
                | Self::CropCoconutStage2
                | Self::CropCoconutStage3
                | Self::CropHangingAppleStage1
                | Self::CropHangingAppleStage2
                | Self::CropHangingAppleStage3
                | Self::CropHangingLemonStage1
                | Self::CropHangingLemonStage2
                | Self::CropHangingLemonStage3
                | Self::CropHangingOrangeStage1
                | Self::CropHangingOrangeStage2
                | Self::CropHangingOrangeStage3
                | Self::CropHangingPearStage1
                | Self::CropHangingPearStage2
                | Self::CropHangingPearStage3
        )
    }

    #[inline(always)]
    pub const fn is_shelf_coral_const(self) -> bool {
        matches!(
            self,
            Self::CoralIvoryShelf
                | Self::CoralBrainShelf
                | Self::CoralBubbleShelf
                | Self::CoralFireShelf
                | Self::CoralHornShelf
                | Self::CoralStaghornShelf
                | Self::CoralSunShelf
                | Self::CoralThornShelf
                | Self::CoralTubeShelf
        )
    }

    #[inline(always)]
    pub const fn is_shelf_const(self) -> bool {
        self.is_shelf_coral_const() || matches!(self, Self::MushroomShelf)
    }

    #[inline(always)]
    pub const fn is_fan_worm_const(self) -> bool {
        matches!(
            self,
            Self::AquaFanWormBlue | Self::AquaFanWormMagenta | Self::AquaFanWormOrange
        )
    }

    #[inline(always)]
    pub const fn is_spire_const(self) -> bool {
        matches!(
            self,
            Self::NestAntSpire | Self::NestTermiteSpire | Self::CypressKnee
        )
    }

    #[inline(always)]
    pub const fn is_palm_skirt_const(self) -> bool {
        matches!(self, Self::PalmSkirtTip | Self::PalmSkirtBody)
    }

    #[inline(always)]
    pub const fn is_willow_strands_const(self) -> bool {
        matches!(self, Self::WillowStrandsTip | Self::WillowStrandsBody)
    }

    #[inline(always)]
    pub const fn is_double_tall_bottom(self) -> bool {
        matches!(
            self,
            Self::SeagrassBody
                | Self::AquaSeaWhipBody
                | Self::VegeCattailBody
                | Self::VegeJungleFernBody
                | Self::VegeMossSetaeBody
                | Self::VegeArcticMossSetaeBody
                | Self::VegeSeaOatsBody
                | Self::VegeSedgeGrassBody
                | Self::VegeElephantEarBottom
                | Self::VegeSilvergrassBody
                | Self::WildRiceBody
                | Self::CropRiceSupporting
                | Self::CropBuddingTomatoesStage3
                | Self::FlowerBegoniaBody
                | Self::FlowerFireweedBody
                | Self::FlowerGardeniaBody
                | Self::FlowerGoldenrodBody
                | Self::FlowerHeliconiaBody
                | Self::FlowerHydrangeaBody
                | Self::FlowerLilacBody
                | Self::FlowerMartagonLilyBody
                | Self::FlowerPeonyBody
                | Self::FlowerRoseBushBody
                | Self::FlowerSnapdragonBody
        )
    }

    #[inline(always)]
    pub const fn is_double_tall_top(self) -> bool {
        matches!(
            self,
            Self::SeagrassTip
                | Self::AquaSeaWhipTip
                | Self::VegeCattailTip
                | Self::VegeJungleFernTip
                | Self::VegeMossSetaeTip
                | Self::VegeArcticMossSetaeTip
                | Self::VegeSeaOatsTip
                | Self::VegeSedgeGrassTip
                | Self::VegeElephantEarTop
                | Self::VegeSilvergrassTip
                | Self::WildRiceTip
                | Self::CropRicePaniclesStage0
                | Self::CropRicePaniclesStage1
                | Self::CropRicePaniclesStage2
                | Self::CropRicePaniclesStage3
                | Self::CropTomatoesStage0
                | Self::CropTomatoesStage1
                | Self::CropTomatoesStage2
                | Self::CropTomatoesStage3
                | Self::FlowerBegoniaTip
                | Self::FlowerFireweedTip
                | Self::FlowerGardeniaTip
                | Self::FlowerGoldenrodTip
                | Self::FlowerHeliconiaTip
                | Self::FlowerHydrangeaTip
                | Self::FlowerLilacTip
                | Self::FlowerMartagonLilyTip
                | Self::FlowerPeonyTip
                | Self::FlowerRoseBushTip
                | Self::FlowerSnapdragonTip
        )
    }

    #[inline(always)]
    pub const fn double_tall_top_partner(self) -> Option<Voxel> {
        match self {
            Self::SeagrassBody => Some(Self::SeagrassTip),
            Self::AquaSeaWhipBody => Some(Self::AquaSeaWhipTip),
            Self::VegeCattailBody => Some(Self::VegeCattailTip),
            Self::VegeJungleFernBody => Some(Self::VegeJungleFernTip),
            Self::VegeMossSetaeBody => Some(Self::VegeMossSetaeTip),
            Self::VegeArcticMossSetaeBody => Some(Self::VegeArcticMossSetaeTip),
            Self::VegeSeaOatsBody => Some(Self::VegeSeaOatsTip),
            Self::VegeSedgeGrassBody => Some(Self::VegeSedgeGrassTip),
            Self::VegeElephantEarBottom => Some(Self::VegeElephantEarTop),
            Self::VegeSilvergrassBody => Some(Self::VegeSilvergrassTip),
            Self::WildRiceBody => Some(Self::WildRiceTip),
            Self::FlowerBegoniaBody => Some(Self::FlowerBegoniaTip),
            Self::FlowerFireweedBody => Some(Self::FlowerFireweedTip),
            Self::FlowerGardeniaBody => Some(Self::FlowerGardeniaTip),
            Self::FlowerGoldenrodBody => Some(Self::FlowerGoldenrodTip),
            Self::FlowerHeliconiaBody => Some(Self::FlowerHeliconiaTip),
            Self::FlowerHydrangeaBody => Some(Self::FlowerHydrangeaTip),
            Self::FlowerLilacBody => Some(Self::FlowerLilacTip),
            Self::FlowerMartagonLilyBody => Some(Self::FlowerMartagonLilyTip),
            Self::FlowerPeonyBody => Some(Self::FlowerPeonyTip),
            Self::FlowerRoseBushBody => Some(Self::FlowerRoseBushTip),
            Self::FlowerSnapdragonBody => Some(Self::FlowerSnapdragonTip),
            _ => None,
        }
    }

    #[inline(always)]
    pub const fn double_tall_bottom_partner(self) -> Option<Voxel> {
        match self {
            Self::SeagrassTip => Some(Self::SeagrassBody),
            Self::AquaSeaWhipTip => Some(Self::AquaSeaWhipBody),
            Self::VegeCattailTip => Some(Self::VegeCattailBody),
            Self::VegeJungleFernTip => Some(Self::VegeJungleFernBody),
            Self::VegeMossSetaeTip => Some(Self::VegeMossSetaeBody),
            Self::VegeArcticMossSetaeTip => Some(Self::VegeArcticMossSetaeBody),
            Self::VegeSeaOatsTip => Some(Self::VegeSeaOatsBody),
            Self::VegeSedgeGrassTip => Some(Self::VegeSedgeGrassBody),
            Self::VegeElephantEarTop => Some(Self::VegeElephantEarBottom),
            Self::VegeSilvergrassTip => Some(Self::VegeSilvergrassBody),
            Self::WildRiceTip => Some(Self::WildRiceBody),
            Self::FlowerBegoniaTip => Some(Self::FlowerBegoniaBody),
            Self::FlowerFireweedTip => Some(Self::FlowerFireweedBody),
            Self::FlowerGardeniaTip => Some(Self::FlowerGardeniaBody),
            Self::FlowerGoldenrodTip => Some(Self::FlowerGoldenrodBody),
            Self::FlowerHeliconiaTip => Some(Self::FlowerHeliconiaBody),
            Self::FlowerHydrangeaTip => Some(Self::FlowerHydrangeaBody),
            Self::FlowerLilacTip => Some(Self::FlowerLilacBody),
            Self::FlowerMartagonLilyTip => Some(Self::FlowerMartagonLilyBody),
            Self::FlowerPeonyTip => Some(Self::FlowerPeonyBody),
            Self::FlowerRoseBushTip => Some(Self::FlowerRoseBushBody),
            Self::FlowerSnapdragonTip => Some(Self::FlowerSnapdragonBody),
            Self::CropTomatoesStage0
            | Self::CropTomatoesStage1
            | Self::CropTomatoesStage2
            | Self::CropTomatoesStage3 => Some(Self::CropBuddingTomatoesStage3),
            Self::CropRicePaniclesStage0
            | Self::CropRicePaniclesStage1
            | Self::CropRicePaniclesStage2
            | Self::CropRicePaniclesStage3 => Some(Self::CropRiceSupporting),
            _ => None,
        }
    }
}

const fn generate_all_voxels() -> [Voxel; 1069] {
    let mut arr = [Voxel::Air; 1069];
    let mut write_idx = 0;
    let mut id = 3u16;
    while id <= 1072 {
        if id != 674 {
            arr[write_idx] = unsafe { std::mem::transmute::<u16, Voxel>(id) };
            write_idx += 1;
        }
        id += 1;
    }
    arr
}

const _: () = {
    assert!(Voxel::ALL[Voxel::ALL.len() - 1] as u16 == 1072);
    assert!(Voxel::ALL.len() + 4 == crate::world::block::data::VOXEL_DATA.len());
};
