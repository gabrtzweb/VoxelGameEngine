use crate::{core::Localization, generation::BiomeType, player::CharacterSubrace, world::Voxel};

/// Disposition determines baseline AI behavior toward the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MobDisposition {
    /// Calm farm/herd animal: wanders, grazes, flees briefly when struck.
    Passive,
    /// Skittish wildlife (rabbit, deer, fish, small birds): flees when the player approaches closely.
    Skittish,
    /// Neutral predator (wolf, bear, boar, sharks): ignores player unless provoked or threatened.
    Neutral,
    /// Hostile creature: patrols, chases, and attacks on sight.
    Hostile,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnemyFamily {
    Orc,
    Goblin,
    Troll,
    Skeleton,
    Slime,
    Ghoul,
    Wraith,
    Banshee,
}

/// Hostile enemy subraces (Orcs, Goblins, Trolls, Skeletons, Slimes, Ghoul, Wraith, Banshee).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnemySubrace {
    // Orcs
    PlainsOrc,
    AshOrc,
    SteppeOrc,
    // Goblins
    ForestGoblin,
    CaveGoblin,
    SwampGoblin,
    // Trolls
    IceTroll,
    RockTroll,
    DeepTroll,
    // Skeletons (3 distinct silhouettes x 3 biome variants each)
    SkeletonSoldier,
    SkeletonStalker,
    SkeletonBrute,
    // Slimes (linked to existing Slime blocks & Slime Ball drops)
    SlimeGreen,
    SlimeBlue,
    SlimeRed,
    // Undead & Spectral horrors
    Ghoul,
    Wraith,
    Banshee,
}

impl EnemySubrace {
    pub const ALL: [Self; 18] = [
        Self::PlainsOrc,
        Self::AshOrc,
        Self::SteppeOrc,
        Self::ForestGoblin,
        Self::CaveGoblin,
        Self::SwampGoblin,
        Self::IceTroll,
        Self::RockTroll,
        Self::DeepTroll,
        Self::SkeletonSoldier,
        Self::SkeletonStalker,
        Self::SkeletonBrute,
        Self::SlimeGreen,
        Self::SlimeBlue,
        Self::SlimeRed,
        Self::Ghoul,
        Self::Wraith,
        Self::Banshee,
    ];

    pub fn family(self) -> EnemyFamily {
        match self {
            Self::PlainsOrc | Self::AshOrc | Self::SteppeOrc => EnemyFamily::Orc,
            Self::ForestGoblin | Self::CaveGoblin | Self::SwampGoblin => EnemyFamily::Goblin,
            Self::IceTroll | Self::RockTroll | Self::DeepTroll => EnemyFamily::Troll,
            Self::SkeletonSoldier | Self::SkeletonStalker | Self::SkeletonBrute => {
                EnemyFamily::Skeleton
            }
            Self::SlimeGreen | Self::SlimeBlue | Self::SlimeRed => EnemyFamily::Slime,
            Self::Ghoul => EnemyFamily::Ghoul,
            Self::Wraith => EnemyFamily::Wraith,
            Self::Banshee => EnemyFamily::Banshee,
        }
    }

    pub fn model_name(self) -> &'static str {
        match self {
            Self::PlainsOrc | Self::AshOrc | Self::SteppeOrc => "enemy_orc",
            Self::ForestGoblin | Self::CaveGoblin | Self::SwampGoblin => "enemy_goblin",
            Self::IceTroll | Self::RockTroll | Self::DeepTroll => "enemy_troll",
            Self::SkeletonSoldier => "enemy_skeleton_soldier",
            Self::SkeletonStalker => "enemy_skeleton_stalker",
            Self::SkeletonBrute => "enemy_skeleton_brute",
            Self::SlimeGreen | Self::SlimeBlue | Self::SlimeRed => "enemy_slime",
            Self::Ghoul => "enemy_ghoul",
            Self::Wraith => "enemy_wraith",
            Self::Banshee => "enemy_banshee",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::PlainsOrc => "orc_plains",
            Self::AshOrc => "orc_ash",
            Self::SteppeOrc => "orc_steppe",
            Self::ForestGoblin => "goblin_forest",
            Self::CaveGoblin => "goblin_cave",
            Self::SwampGoblin => "goblin_swamp",
            Self::IceTroll => "troll_ice",
            Self::RockTroll => "troll_rock",
            Self::DeepTroll => "troll_deep",
            Self::SkeletonSoldier => "skeleton_soldier",
            Self::SkeletonStalker => "skeleton_stalker",
            Self::SkeletonBrute => "skeleton_brute",
            Self::SlimeGreen => "slime_green",
            Self::SlimeBlue => "slime_blue",
            Self::SlimeRed => "slime_red",
            Self::Ghoul => "ghoul",
            Self::Wraith => "wraith",
            Self::Banshee => "banshee",
        }
    }

    pub const fn loc_key(self) -> &'static str {
        match self {
            Self::PlainsOrc => "mob.orc_plains",
            Self::AshOrc => "mob.orc_ash",
            Self::SteppeOrc => "mob.orc_steppe",
            Self::ForestGoblin => "mob.goblin_forest",
            Self::CaveGoblin => "mob.goblin_cave",
            Self::SwampGoblin => "mob.goblin_swamp",
            Self::IceTroll => "mob.troll_ice",
            Self::RockTroll => "mob.troll_rock",
            Self::DeepTroll => "mob.troll_deep",
            Self::SkeletonSoldier => "mob.skeleton_soldier",
            Self::SkeletonStalker => "mob.skeleton_stalker",
            Self::SkeletonBrute => "mob.skeleton_brute",
            Self::SlimeGreen => "mob.slime_green",
            Self::SlimeBlue => "mob.slime_blue",
            Self::SlimeRed => "mob.slime_red",
            Self::Ghoul => "mob.ghoul",
            Self::Wraith => "mob.wraith",
            Self::Banshee => "mob.banshee",
        }
    }

    pub const fn english_name(self) -> &'static str {
        match self {
            Self::PlainsOrc => "Plains Orc",
            Self::AshOrc => "Ash Orc",
            Self::SteppeOrc => "Steppe Orc",
            Self::ForestGoblin => "Forest Goblin",
            Self::CaveGoblin => "Cave Goblin",
            Self::SwampGoblin => "Swamp Goblin",
            Self::IceTroll => "Ice Troll",
            Self::RockTroll => "Rock Troll",
            Self::DeepTroll => "Deep Troll",
            Self::SkeletonSoldier => "Skeleton Soldier",
            Self::SkeletonStalker => "Skeleton Stalker",
            Self::SkeletonBrute => "Skeleton Brute",
            Self::SlimeGreen => "Green Slime",
            Self::SlimeBlue => "Blue Slime",
            Self::SlimeRed => "Red Slime",
            Self::Ghoul => "Ghoul",
            Self::Wraith => "Wraith",
            Self::Banshee => "Banshee",
        }
    }
}

/// Passive, wild, aquatic, aerial, and insect fauna using custom UV 3D models.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnimalKind {
    // Mammals (10)
    Cow,
    Pig,
    Sheep,
    Rabbit,
    Deer,
    Wolf,
    Bear,
    Fox,
    Boar,
    Goat,
    // Birds (12)
    Chicken,
    Owl,
    Eagle,
    Gull,
    Vulture,
    Raven,
    BlueJay,
    Canary,
    Cardinal,
    Finch,
    Robin,
    Sparrow,
    // Aquatic (21)
    Cod,
    Salmon,
    Pufferfish,
    Anglerfish,
    Bass,
    Carp,
    Catfish,
    Cavefish,
    Koi,
    Piranha,
    Dolphin,
    Squid,
    Turtle,
    Octopus,
    Stingray,
    Narwhal,
    ReefShark,
    GreatWhiteShark,
    HammerheadShark,
    Orca,
    Whale,
    // Insects (2)
    Ant,
    Termite,
    // Reptiles (1)
    Crocodile,
    // New Aquatic
    GiantSquid,
    Jelly,
    // Pass-2 Birds (2)
    Duck,
    Bat,
    // Pass-2 Terrestrial Mammals (6)
    Horse,
    Camel,
    Gorilla,
    Panda,
    PolarBear,
    Lion,
    // Pass-2 Insects & Arachnids (4)
    Bee,
    Scorpion,
    Spider,
    GiantSpider,
    // Pass-2 Reptiles, Amphibians & Crustaceans (3)
    Tortoise,
    Frog,
    Crab,
}

impl AnimalKind {
    pub const ALL: [Self; 63] = [
        // Mammals (16)
        Self::Cow,
        Self::Pig,
        Self::Sheep,
        Self::Rabbit,
        Self::Deer,
        Self::Wolf,
        Self::Bear,
        Self::Fox,
        Self::Boar,
        Self::Goat,
        Self::Horse,
        Self::Camel,
        Self::Gorilla,
        Self::Panda,
        Self::PolarBear,
        Self::Lion,
        // Birds & Aerial (14)
        Self::Chicken,
        Self::Owl,
        Self::Eagle,
        Self::Gull,
        Self::Vulture,
        Self::Raven,
        Self::BlueJay,
        Self::Canary,
        Self::Cardinal,
        Self::Finch,
        Self::Robin,
        Self::Sparrow,
        Self::Duck,
        Self::Bat,
        // Aquatic (23)
        Self::Cod,
        Self::Salmon,
        Self::Pufferfish,
        Self::Anglerfish,
        Self::Bass,
        Self::Carp,
        Self::Catfish,
        Self::Cavefish,
        Self::Koi,
        Self::Piranha,
        Self::Dolphin,
        Self::Squid,
        Self::Turtle,
        Self::Octopus,
        Self::Stingray,
        Self::Narwhal,
        Self::ReefShark,
        Self::GreatWhiteShark,
        Self::HammerheadShark,
        Self::Orca,
        Self::Whale,
        Self::GiantSquid,
        Self::Jelly,
        // Insects & Arachnids (6)
        Self::Ant,
        Self::Termite,
        Self::Bee,
        Self::Scorpion,
        Self::Spider,
        Self::GiantSpider,
        // Reptiles, Amphibians & Crustaceans (4)
        Self::Crocodile,
        Self::Tortoise,
        Self::Frog,
        Self::Crab,
    ];

    pub const fn category_prefix(self) -> &'static str {
        match self {
            Self::Cow
            | Self::Pig
            | Self::Sheep
            | Self::Rabbit
            | Self::Deer
            | Self::Wolf
            | Self::Bear
            | Self::Fox
            | Self::Boar
            | Self::Goat
            | Self::Horse
            | Self::Camel
            | Self::Gorilla
            | Self::Panda
            | Self::PolarBear
            | Self::Lion => "mammal",
            Self::Chicken
            | Self::Owl
            | Self::Eagle
            | Self::Gull
            | Self::Vulture
            | Self::Raven
            | Self::BlueJay
            | Self::Canary
            | Self::Cardinal
            | Self::Finch
            | Self::Robin
            | Self::Sparrow
            | Self::Duck
            | Self::Bat => "bird",
            Self::Ant
            | Self::Termite
            | Self::Bee
            | Self::Scorpion
            | Self::Spider
            | Self::GiantSpider => "insect",
            Self::Crocodile | Self::Tortoise | Self::Frog | Self::Crab => "reptile",
            _ => "aquatic",
        }
    }

    pub fn asset_stem(self) -> String {
        format!("{}_{}", self.category_prefix(), self.id())
    }

    /// Only insects & arachnids are adult-only; all 57 other wildlife species have baby forms.
    pub const fn has_baby(self) -> bool {
        !self.is_insect()
    }

    pub const fn is_aquatic(self) -> bool {
        matches!(
            self,
            Self::Cod
                | Self::Salmon
                | Self::Pufferfish
                | Self::Anglerfish
                | Self::Bass
                | Self::Carp
                | Self::Catfish
                | Self::Cavefish
                | Self::Koi
                | Self::Piranha
                | Self::Dolphin
                | Self::Squid
                | Self::Turtle
                | Self::Octopus
                | Self::Stingray
                | Self::Narwhal
                | Self::ReefShark
                | Self::GreatWhiteShark
                | Self::HammerheadShark
                | Self::Orca
                | Self::Whale
                | Self::GiantSquid
                | Self::Jelly
        )
    }

    pub const fn is_aerial(self) -> bool {
        matches!(
            self,
            Self::Owl
                | Self::Eagle
                | Self::Gull
                | Self::Vulture
                | Self::Raven
                | Self::BlueJay
                | Self::Canary
                | Self::Cardinal
                | Self::Finch
                | Self::Robin
                | Self::Sparrow
                | Self::Bat
                | Self::Bee
        )
    }

    pub const fn is_insect(self) -> bool {
        matches!(
            self,
            Self::Ant
                | Self::Termite
                | Self::Bee
                | Self::Scorpion
                | Self::Spider
                | Self::GiantSpider
        )
    }

    pub const fn is_giant_aquatic(self) -> bool {
        matches!(
            self,
            Self::Whale
                | Self::Orca
                | Self::GreatWhiteShark
                | Self::HammerheadShark
                | Self::Narwhal
                | Self::ReefShark
                | Self::Stingray
                | Self::GiantSquid
        )
    }

    /// Exact number of texture variants present in `assets/textures/entities/`.
    pub const fn variant_count(self) -> u8 {
        match self {
            Self::Cow
            | Self::Pig
            | Self::Sheep
            | Self::Chicken
            | Self::Rabbit
            | Self::Deer
            | Self::Wolf
            | Self::Fox
            | Self::Goat
            | Self::Horse
            | Self::Tortoise
            | Self::Frog
            | Self::Crab => 3,
            Self::Salmon
            | Self::Owl
            | Self::Gorilla
            | Self::Panda
            | Self::Scorpion
            | Self::Spider
            | Self::GiantSpider => 2,
            _ => 1,
        }
    }

    pub const fn id(self) -> &'static str {
        match self {
            Self::Cow => "cow",
            Self::Pig => "pig",
            Self::Sheep => "sheep",
            Self::Rabbit => "rabbit",
            Self::Deer => "deer",
            Self::Wolf => "wolf",
            Self::Bear => "bear",
            Self::Fox => "fox",
            Self::Boar => "boar",
            Self::Goat => "goat",
            Self::Chicken => "chicken",
            Self::Owl => "owl",
            Self::Eagle => "eagle",
            Self::Gull => "gull",
            Self::Vulture => "vulture",
            Self::Raven => "raven",
            Self::BlueJay => "blue_jay",
            Self::Canary => "canary",
            Self::Cardinal => "cardinal",
            Self::Finch => "finch",
            Self::Robin => "robin",
            Self::Sparrow => "sparrow",
            Self::Cod => "cod",
            Self::Salmon => "salmon",
            Self::Pufferfish => "pufferfish",
            Self::Anglerfish => "anglerfish",
            Self::Bass => "bass",
            Self::Carp => "carp",
            Self::Catfish => "catfish",
            Self::Cavefish => "cavefish",
            Self::Koi => "koi",
            Self::Piranha => "piranha",
            Self::Dolphin => "dolphin",
            Self::Squid => "squid",
            Self::Turtle => "turtle",
            Self::Octopus => "octopus",
            Self::Stingray => "stingray",
            Self::Narwhal => "narwhal",
            Self::ReefShark => "reef_shark",
            Self::GreatWhiteShark => "great_white_shark",
            Self::HammerheadShark => "hammerhead_shark",
            Self::Orca => "orca",
            Self::Whale => "whale",
            Self::Ant => "ant",
            Self::Termite => "termite",
            Self::Crocodile => "crocodile",
            Self::GiantSquid => "giant_squid",
            Self::Jelly => "jelly",
            Self::Duck => "duck",
            Self::Bat => "bat",
            Self::Horse => "horse",
            Self::Camel => "camel",
            Self::Gorilla => "gorilla",
            Self::Panda => "panda",
            Self::PolarBear => "polar_bear",
            Self::Lion => "lion",
            Self::Bee => "bee",
            Self::Scorpion => "scorpion",
            Self::Spider => "spider",
            Self::GiantSpider => "giant_spider",
            Self::Tortoise => "tortoise",
            Self::Frog => "frog",
            Self::Crab => "crab",
        }
    }

    pub const fn loc_key(self) -> &'static str {
        match self {
            Self::Cow => "mob.cow",
            Self::Pig => "mob.pig",
            Self::Sheep => "mob.sheep",
            Self::Rabbit => "mob.rabbit",
            Self::Deer => "mob.deer",
            Self::Wolf => "mob.wolf",
            Self::Bear => "mob.bear",
            Self::Fox => "mob.fox",
            Self::Boar => "mob.boar",
            Self::Goat => "mob.goat",
            Self::Chicken => "mob.chicken",
            Self::Owl => "mob.owl",
            Self::Eagle => "mob.eagle",
            Self::Gull => "mob.gull",
            Self::Vulture => "mob.vulture",
            Self::Raven => "mob.raven",
            Self::BlueJay => "mob.blue_jay",
            Self::Canary => "mob.canary",
            Self::Cardinal => "mob.cardinal",
            Self::Finch => "mob.finch",
            Self::Robin => "mob.robin",
            Self::Sparrow => "mob.sparrow",
            Self::Cod => "mob.cod",
            Self::Salmon => "mob.salmon",
            Self::Pufferfish => "mob.pufferfish",
            Self::Anglerfish => "mob.anglerfish",
            Self::Bass => "mob.bass",
            Self::Carp => "mob.carp",
            Self::Catfish => "mob.catfish",
            Self::Cavefish => "mob.cavefish",
            Self::Koi => "mob.koi",
            Self::Piranha => "mob.piranha",
            Self::Dolphin => "mob.dolphin",
            Self::Squid => "mob.squid",
            Self::Turtle => "mob.turtle",
            Self::Octopus => "mob.octopus",
            Self::Stingray => "mob.stingray",
            Self::Narwhal => "mob.narwhal",
            Self::ReefShark => "mob.reef_shark",
            Self::GreatWhiteShark => "mob.great_white_shark",
            Self::HammerheadShark => "mob.hammerhead_shark",
            Self::Orca => "mob.orca",
            Self::Whale => "mob.whale",
            Self::Ant => "mob.ant",
            Self::Termite => "mob.termite",
            Self::Crocodile => "mob.crocodile",
            Self::GiantSquid => "mob.giant_squid",
            Self::Jelly => "mob.jelly",
            Self::Duck => "mob.duck",
            Self::Bat => "mob.bat",
            Self::Horse => "mob.horse",
            Self::Camel => "mob.camel",
            Self::Gorilla => "mob.gorilla",
            Self::Panda => "mob.panda",
            Self::PolarBear => "mob.polar_bear",
            Self::Lion => "mob.lion",
            Self::Bee => "mob.bee",
            Self::Scorpion => "mob.scorpion",
            Self::Spider => "mob.spider",
            Self::GiantSpider => "mob.giant_spider",
            Self::Tortoise => "mob.tortoise",
            Self::Frog => "mob.frog",
            Self::Crab => "mob.crab",
        }
    }

    pub const fn english_name(self) -> &'static str {
        match self {
            Self::Cow => "Cow",
            Self::Pig => "Pig",
            Self::Sheep => "Sheep",
            Self::Rabbit => "Rabbit",
            Self::Deer => "Deer",
            Self::Wolf => "Wolf",
            Self::Bear => "Bear",
            Self::Fox => "Fox",
            Self::Boar => "Boar",
            Self::Goat => "Goat",
            Self::Chicken => "Chicken",
            Self::Owl => "Owl",
            Self::Eagle => "Eagle",
            Self::Gull => "Gull",
            Self::Vulture => "Vulture",
            Self::Raven => "Raven",
            Self::BlueJay => "Blue Jay",
            Self::Canary => "Canary",
            Self::Cardinal => "Cardinal",
            Self::Finch => "Finch",
            Self::Robin => "Robin",
            Self::Sparrow => "Sparrow",
            Self::Cod => "Cod",
            Self::Salmon => "Salmon",
            Self::Pufferfish => "Pufferfish",
            Self::Anglerfish => "Anglerfish",
            Self::Bass => "Bass",
            Self::Carp => "Carp",
            Self::Catfish => "Catfish",
            Self::Cavefish => "Cavefish",
            Self::Koi => "Koi",
            Self::Piranha => "Piranha",
            Self::Dolphin => "Dolphin",
            Self::Squid => "Squid",
            Self::Turtle => "Sea Turtle",
            Self::Octopus => "Octopus",
            Self::Stingray => "Stingray",
            Self::Narwhal => "Narwhal",
            Self::ReefShark => "Reef Shark",
            Self::GreatWhiteShark => "Great White Shark",
            Self::HammerheadShark => "Hammerhead Shark",
            Self::Orca => "Orca",
            Self::Whale => "Whale",
            Self::Ant => "Ant",
            Self::Termite => "Termite",
            Self::Crocodile => "Crocodile",
            Self::GiantSquid => "Giant Squid",
            Self::Jelly => "Jellyfish",
            Self::Duck => "Duck",
            Self::Bat => "Bat",
            Self::Horse => "Horse",
            Self::Camel => "Camel",
            Self::Gorilla => "Gorilla",
            Self::Panda => "Panda",
            Self::PolarBear => "Polar Bear",
            Self::Lion => "Lion",
            Self::Bee => "Bee",
            Self::Scorpion => "Scorpion",
            Self::Spider => "Spider",
            Self::GiantSpider => "Giant Spider",
            Self::Tortoise => "Tortoise",
            Self::Frog => "Frog",
            Self::Crab => "Crab",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MobKind {
    Animal(AnimalKind),
    Enemy(EnemySubrace),
    Npc(CharacterSubrace),
}

impl MobKind {
    pub const ALL: [Self; 90] = [
        // Mammals (16)
        Self::Animal(AnimalKind::Cow),
        Self::Animal(AnimalKind::Pig),
        Self::Animal(AnimalKind::Sheep),
        Self::Animal(AnimalKind::Rabbit),
        Self::Animal(AnimalKind::Deer),
        Self::Animal(AnimalKind::Wolf),
        Self::Animal(AnimalKind::Bear),
        Self::Animal(AnimalKind::Fox),
        Self::Animal(AnimalKind::Boar),
        Self::Animal(AnimalKind::Goat),
        Self::Animal(AnimalKind::Horse),
        Self::Animal(AnimalKind::Camel),
        Self::Animal(AnimalKind::Gorilla),
        Self::Animal(AnimalKind::Panda),
        Self::Animal(AnimalKind::PolarBear),
        Self::Animal(AnimalKind::Lion),
        // Birds & Aerial (14)
        Self::Animal(AnimalKind::Chicken),
        Self::Animal(AnimalKind::Owl),
        Self::Animal(AnimalKind::Eagle),
        Self::Animal(AnimalKind::Gull),
        Self::Animal(AnimalKind::Vulture),
        Self::Animal(AnimalKind::Raven),
        Self::Animal(AnimalKind::BlueJay),
        Self::Animal(AnimalKind::Canary),
        Self::Animal(AnimalKind::Cardinal),
        Self::Animal(AnimalKind::Finch),
        Self::Animal(AnimalKind::Robin),
        Self::Animal(AnimalKind::Sparrow),
        Self::Animal(AnimalKind::Duck),
        Self::Animal(AnimalKind::Bat),
        // Aquatic (23)
        Self::Animal(AnimalKind::Cod),
        Self::Animal(AnimalKind::Salmon),
        Self::Animal(AnimalKind::Pufferfish),
        Self::Animal(AnimalKind::Anglerfish),
        Self::Animal(AnimalKind::Bass),
        Self::Animal(AnimalKind::Carp),
        Self::Animal(AnimalKind::Catfish),
        Self::Animal(AnimalKind::Cavefish),
        Self::Animal(AnimalKind::Koi),
        Self::Animal(AnimalKind::Piranha),
        Self::Animal(AnimalKind::Dolphin),
        Self::Animal(AnimalKind::Squid),
        Self::Animal(AnimalKind::Turtle),
        Self::Animal(AnimalKind::Octopus),
        Self::Animal(AnimalKind::Stingray),
        Self::Animal(AnimalKind::Narwhal),
        Self::Animal(AnimalKind::ReefShark),
        Self::Animal(AnimalKind::GreatWhiteShark),
        Self::Animal(AnimalKind::HammerheadShark),
        Self::Animal(AnimalKind::Orca),
        Self::Animal(AnimalKind::Whale),
        // Insects & Arachnids (6)
        Self::Animal(AnimalKind::Ant),
        Self::Animal(AnimalKind::Termite),
        Self::Animal(AnimalKind::Bee),
        Self::Animal(AnimalKind::Scorpion),
        Self::Animal(AnimalKind::Spider),
        Self::Animal(AnimalKind::GiantSpider),
        // Reptiles, Amphibians & Crustaceans (4)
        Self::Animal(AnimalKind::Crocodile),
        Self::Animal(AnimalKind::Tortoise),
        Self::Animal(AnimalKind::Frog),
        Self::Animal(AnimalKind::Crab),
        // Giant Squid & Jellyfish
        Self::Animal(AnimalKind::GiantSquid),
        Self::Animal(AnimalKind::Jelly),
        // Enemies (18)
        Self::Enemy(EnemySubrace::PlainsOrc),
        Self::Enemy(EnemySubrace::AshOrc),
        Self::Enemy(EnemySubrace::SteppeOrc),
        Self::Enemy(EnemySubrace::ForestGoblin),
        Self::Enemy(EnemySubrace::CaveGoblin),
        Self::Enemy(EnemySubrace::SwampGoblin),
        Self::Enemy(EnemySubrace::IceTroll),
        Self::Enemy(EnemySubrace::RockTroll),
        Self::Enemy(EnemySubrace::DeepTroll),
        Self::Enemy(EnemySubrace::SkeletonSoldier),
        Self::Enemy(EnemySubrace::SkeletonStalker),
        Self::Enemy(EnemySubrace::SkeletonBrute),
        Self::Enemy(EnemySubrace::SlimeGreen),
        Self::Enemy(EnemySubrace::SlimeBlue),
        Self::Enemy(EnemySubrace::SlimeRed),
        Self::Enemy(EnemySubrace::Ghoul),
        Self::Enemy(EnemySubrace::Wraith),
        Self::Enemy(EnemySubrace::Banshee),
        // NPCs (9)
        Self::Npc(CharacterSubrace::Nordling),
        Self::Npc(CharacterSubrace::Sunlander),
        Self::Npc(CharacterSubrace::CoastalHuman),
        Self::Npc(CharacterSubrace::WoodElf),
        Self::Npc(CharacterSubrace::DarkElf),
        Self::Npc(CharacterSubrace::HighElf),
        Self::Npc(CharacterSubrace::MountainDwarf),
        Self::Npc(CharacterSubrace::DeepDwarf),
        Self::Npc(CharacterSubrace::HillDwarf),
    ];

    pub fn is_aquatic(self) -> bool {
        matches!(self, Self::Animal(a) if a.is_aquatic())
    }

    pub fn is_aerial(self) -> bool {
        matches!(self, Self::Animal(a) if a.is_aerial())
    }

    pub fn is_hovering(self) -> bool {
        matches!(
            self,
            Self::Enemy(EnemySubrace::Wraith | EnemySubrace::Banshee)
        )
    }

    pub fn is_npc(self) -> bool {
        matches!(self, Self::Npc(_))
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Animal(a) => a.id(),
            Self::Enemy(e) => e.id(),
            Self::Npc(s) => match s {
                CharacterSubrace::Nordling => "npc_nordling",
                CharacterSubrace::Sunlander => "npc_sunlander",
                CharacterSubrace::CoastalHuman => "npc_coastal_human",
                CharacterSubrace::WoodElf => "npc_wood_elf",
                CharacterSubrace::DarkElf => "npc_dark_elf",
                CharacterSubrace::HighElf => "npc_high_elf",
                CharacterSubrace::MountainDwarf => "npc_mountain_dwarf",
                CharacterSubrace::DeepDwarf => "npc_deep_dwarf",
                CharacterSubrace::HillDwarf => "npc_hill_dwarf",
            },
        }
    }

    pub fn display_name(self, loc: Option<&Localization>) -> String {
        match self {
            Self::Animal(a) => loc
                .map_or(a.english_name(), |l| l.t(a.loc_key()))
                .to_string(),
            Self::Enemy(e) => loc
                .map_or(e.english_name(), |l| l.t(e.loc_key()))
                .to_string(),
            Self::Npc(s) => s.display_name(loc).to_string(),
        }
    }

    pub fn display_name_with_age(self, is_baby: bool, loc: Option<&Localization>) -> String {
        let base = self.display_name(loc);
        if is_baby {
            let tmpl = loc.map_or("Baby {name}", |l| l.t("mob.baby_prefix"));
            tmpl.replace("{name}", &base)
        } else {
            base
        }
    }

    pub fn is_enemy(self) -> bool {
        matches!(self, Self::Enemy(_))
    }

    pub fn spec(self) -> MobSpec {
        match self {
            // === MAMMALS ===
            Self::Animal(AnimalKind::Cow) => MobSpec {
                max_health: 40.0,
                walk_speed: 1.9,
                run_speed: 4.2,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 10.0,
                hearing_range: 8.0,
                half_width: 0.48,
                height: 1.38,
                disposition: MobDisposition::Passive,
                drops: &[(Voxel::FoodBeefRaw, 1, 3)],
            },
            Self::Animal(AnimalKind::Pig) => MobSpec {
                max_health: 28.0,
                walk_speed: 2.1,
                run_speed: 4.6,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 10.0,
                hearing_range: 9.0,
                half_width: 0.42,
                height: 0.92,
                disposition: MobDisposition::Passive,
                drops: &[(Voxel::FoodPorkchopRaw, 1, 2), (Voxel::FoodBaconRaw, 0, 2)],
            },
            Self::Animal(AnimalKind::Sheep) => MobSpec {
                max_health: 26.0,
                walk_speed: 2.0,
                run_speed: 4.4,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 10.0,
                hearing_range: 9.0,
                half_width: 0.42,
                height: 1.24,
                disposition: MobDisposition::Passive,
                drops: &[(Voxel::FoodMutton, 1, 2), (Voxel::FoodMuttonChops, 0, 1)],
            },
            Self::Animal(AnimalKind::Rabbit) => MobSpec {
                max_health: 10.0,
                walk_speed: 2.6,
                run_speed: 6.4,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 12.0,
                hearing_range: 12.0,
                half_width: 0.22,
                height: 0.50,
                disposition: MobDisposition::Skittish,
                drops: &[(Voxel::FoodRabbitRaw, 1, 1)],
            },
            Self::Animal(AnimalKind::Deer) => MobSpec {
                max_health: 34.0,
                walk_speed: 2.5,
                run_speed: 7.0,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 16.0,
                hearing_range: 16.0,
                half_width: 0.44,
                height: 1.56,
                disposition: MobDisposition::Skittish,
                drops: &[(Voxel::FoodBeefRaw, 1, 2)],
            },
            Self::Animal(AnimalKind::Wolf) => MobSpec {
                max_health: 36.0,
                walk_speed: 2.8,
                run_speed: 6.2,
                attack_damage: 7.0,
                attack_range: 1.75,
                attack_cooldown: 1.15,
                sight_range: 18.0,
                hearing_range: 15.0,
                half_width: 0.36,
                height: 0.88,
                disposition: MobDisposition::Neutral,
                drops: &[(Voxel::FoodRottenFlesh, 0, 1)],
            },
            Self::Animal(AnimalKind::Bear) => MobSpec {
                max_health: 95.0,
                walk_speed: 2.0,
                run_speed: 5.0,
                attack_damage: 14.0,
                attack_range: 2.2,
                attack_cooldown: 1.45,
                sight_range: 16.0,
                hearing_range: 14.0,
                half_width: 0.56,
                height: 1.42,
                disposition: MobDisposition::Neutral,
                drops: &[(Voxel::FoodBeefRaw, 2, 4)],
            },
            Self::Animal(AnimalKind::Fox) => MobSpec {
                max_health: 18.0,
                walk_speed: 2.8,
                run_speed: 6.6,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 14.0,
                hearing_range: 14.0,
                half_width: 0.28,
                height: 0.62,
                disposition: MobDisposition::Skittish,
                drops: &[(Voxel::FoodRabbitRaw, 0, 1)],
            },
            Self::Animal(AnimalKind::Boar) => MobSpec {
                max_health: 42.0,
                walk_speed: 2.4,
                run_speed: 5.6,
                attack_damage: 8.5,
                attack_range: 1.75,
                attack_cooldown: 1.25,
                sight_range: 14.0,
                hearing_range: 12.0,
                half_width: 0.44,
                height: 0.96,
                disposition: MobDisposition::Neutral,
                drops: &[(Voxel::FoodPorkchopRaw, 1, 3), (Voxel::FoodBaconRaw, 1, 2)],
            },
            Self::Animal(AnimalKind::Goat) => MobSpec {
                max_health: 28.0,
                walk_speed: 2.4,
                run_speed: 5.2,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 12.0,
                hearing_range: 10.0,
                half_width: 0.36,
                height: 1.12,
                disposition: MobDisposition::Passive,
                drops: &[(Voxel::FoodMutton, 1, 2)],
            },

            // === BIRDS ===
            Self::Animal(AnimalKind::Chicken) => MobSpec {
                max_health: 12.0,
                walk_speed: 2.0,
                run_speed: 4.8,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 9.0,
                hearing_range: 8.0,
                half_width: 0.24,
                height: 0.68,
                disposition: MobDisposition::Passive,
                drops: &[(Voxel::FoodChickenRaw, 1, 1), (Voxel::DropEgg, 0, 1)],
            },
            Self::Animal(AnimalKind::Owl) => MobSpec {
                max_health: 14.0,
                walk_speed: 3.8,
                run_speed: 6.8,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 18.0,
                hearing_range: 16.0,
                half_width: 0.24,
                height: 0.56,
                disposition: MobDisposition::Skittish,
                drops: &[(Voxel::FoodChickenCuts, 1, 1)],
            },
            Self::Animal(AnimalKind::Eagle) => MobSpec {
                max_health: 24.0,
                walk_speed: 4.6,
                run_speed: 8.2,
                attack_damage: 6.0,
                attack_range: 1.5,
                attack_cooldown: 1.3,
                sight_range: 24.0,
                hearing_range: 16.0,
                half_width: 0.32,
                height: 0.64,
                disposition: MobDisposition::Neutral,
                drops: &[(Voxel::FoodChickenCuts, 1, 2)],
            },
            Self::Animal(AnimalKind::Gull) => MobSpec {
                max_health: 12.0,
                walk_speed: 4.0,
                run_speed: 7.2,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 16.0,
                hearing_range: 12.0,
                half_width: 0.22,
                height: 0.48,
                disposition: MobDisposition::Skittish,
                drops: &[(Voxel::FoodChickenCuts, 0, 1)],
            },
            Self::Animal(AnimalKind::Vulture) => MobSpec {
                max_health: 22.0,
                walk_speed: 4.0,
                run_speed: 7.0,
                attack_damage: 5.0,
                attack_range: 1.5,
                attack_cooldown: 1.4,
                sight_range: 22.0,
                hearing_range: 14.0,
                half_width: 0.34,
                height: 0.68,
                disposition: MobDisposition::Neutral,
                drops: &[(Voxel::FoodRottenFlesh, 0, 1), (Voxel::FoodChickenCuts, 0, 1)],
            },
            Self::Animal(AnimalKind::Raven) => MobSpec {
                max_health: 12.0,
                walk_speed: 4.0,
                run_speed: 7.4,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 16.0,
                hearing_range: 14.0,
                half_width: 0.20,
                height: 0.46,
                disposition: MobDisposition::Skittish,
                drops: &[(Voxel::FoodChickenCuts, 0, 1)],
            },
            Self::Animal(
                AnimalKind::BlueJay
                | AnimalKind::Canary
                | AnimalKind::Cardinal
                | AnimalKind::Finch
                | AnimalKind::Robin
                | AnimalKind::Sparrow,
            ) => MobSpec {
                max_health: 8.0,
                walk_speed: 4.2,
                run_speed: 7.5,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 14.0,
                hearing_range: 12.0,
                half_width: 0.18,
                height: 0.34,
                disposition: MobDisposition::Skittish,
                drops: &[(Voxel::FoodChickenCuts, 0, 1)],
            },

            // === AQUATIC ===
            Self::Animal(AnimalKind::Cod) => MobSpec {
                max_health: 8.0,
                walk_speed: 2.2,
                run_speed: 4.5,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 8.0,
                hearing_range: 6.0,
                half_width: 0.24,
                height: 0.32,
                disposition: MobDisposition::Skittish,
                drops: &[(Voxel::FoodCodRaw, 1, 1)],
            },
            Self::Animal(AnimalKind::Salmon) => MobSpec {
                max_health: 10.0,
                walk_speed: 2.5,
                run_speed: 5.0,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 8.0,
                hearing_range: 6.0,
                half_width: 0.26,
                height: 0.36,
                disposition: MobDisposition::Skittish,
                drops: &[(Voxel::FoodSalmonRaw, 1, 1)],
            },
            Self::Animal(AnimalKind::Pufferfish) => MobSpec {
                max_health: 10.0,
                walk_speed: 1.8,
                run_speed: 3.4,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 7.0,
                hearing_range: 5.0,
                half_width: 0.26,
                height: 0.38,
                disposition: MobDisposition::Passive,
                drops: &[(Voxel::FoodFishFilletRaw, 1, 1)],
            },
            Self::Animal(AnimalKind::Anglerfish) => MobSpec {
                max_health: 16.0,
                walk_speed: 2.0,
                run_speed: 4.2,
                attack_damage: 4.0,
                attack_range: 1.3,
                attack_cooldown: 1.2,
                sight_range: 10.0,
                hearing_range: 8.0,
                half_width: 0.32,
                height: 0.48,
                disposition: MobDisposition::Neutral,
                drops: &[(Voxel::FoodFishFilletRaw, 1, 1)],
            },
            Self::Animal(AnimalKind::Bass) => MobSpec {
                max_health: 10.0,
                walk_speed: 2.4,
                run_speed: 4.8,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 8.0,
                hearing_range: 6.0,
                half_width: 0.26,
                height: 0.34,
                disposition: MobDisposition::Skittish,
                drops: &[(Voxel::FoodFishFilletRaw, 1, 1)],
            },
            Self::Animal(AnimalKind::Carp | AnimalKind::Koi) => MobSpec {
                max_health: 14.0,
                walk_speed: 2.1,
                run_speed: 4.2,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 8.0,
                hearing_range: 6.0,
                half_width: 0.32,
                height: 0.42,
                disposition: MobDisposition::Passive,
                drops: &[(Voxel::FoodFishFilletRaw, 1, 2)],
            },
            Self::Animal(AnimalKind::Catfish) => MobSpec {
                max_health: 16.0,
                walk_speed: 2.0,
                run_speed: 4.0,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 8.0,
                hearing_range: 6.0,
                half_width: 0.34,
                height: 0.38,
                disposition: MobDisposition::Passive,
                drops: &[(Voxel::FoodFishFilletRaw, 1, 2)],
            },
            Self::Animal(AnimalKind::Cavefish) => MobSpec {
                max_health: 6.0,
                walk_speed: 2.2,
                run_speed: 4.4,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 6.0,
                hearing_range: 6.0,
                half_width: 0.20,
                height: 0.26,
                disposition: MobDisposition::Skittish,
                drops: &[(Voxel::FoodFishFilletRaw, 1, 1)],
            },
            Self::Animal(AnimalKind::Piranha) => MobSpec {
                max_health: 14.0,
                walk_speed: 3.0,
                run_speed: 5.8,
                attack_damage: 5.0,
                attack_range: 1.25,
                attack_cooldown: 0.9,
                sight_range: 12.0,
                hearing_range: 10.0,
                half_width: 0.24,
                height: 0.34,
                disposition: MobDisposition::Neutral,
                drops: &[(Voxel::FoodFishFilletRaw, 1, 1)],
            },
            Self::Animal(AnimalKind::Dolphin) => MobSpec {
                max_health: 36.0,
                walk_speed: 3.4,
                run_speed: 6.8,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 14.0,
                hearing_range: 12.0,
                half_width: 0.48,
                height: 0.68,
                disposition: MobDisposition::Passive,
                drops: &[(Voxel::FoodCodRaw, 1, 2)],
            },
            Self::Animal(AnimalKind::Squid) => MobSpec {
                max_health: 16.0,
                walk_speed: 1.8,
                run_speed: 3.6,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 8.0,
                hearing_range: 6.0,
                half_width: 0.40,
                height: 1.12,
                disposition: MobDisposition::Passive,
                drops: &[(Voxel::FoodFishFilletRaw, 1, 1)],
            },
            Self::Animal(AnimalKind::Turtle) => MobSpec {
                max_health: 40.0,
                walk_speed: 1.5,
                run_speed: 3.2,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 10.0,
                hearing_range: 8.0,
                half_width: 0.62,
                height: 0.56,
                disposition: MobDisposition::Passive,
                drops: &[(Voxel::FoodFishFilletRaw, 1, 1)],
            },
            Self::Animal(AnimalKind::Octopus) => MobSpec {
                max_health: 22.0,
                walk_speed: 2.0,
                run_speed: 4.0,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 10.0,
                hearing_range: 8.0,
                half_width: 0.44,
                height: 0.56,
                disposition: MobDisposition::Skittish,
                drops: &[(Voxel::FoodFishFilletRaw, 1, 2)],
            },
            Self::Animal(AnimalKind::Stingray) => MobSpec {
                max_health: 26.0,
                walk_speed: 2.4,
                run_speed: 4.8,
                attack_damage: 5.0,
                attack_range: 1.6,
                attack_cooldown: 1.3,
                sight_range: 12.0,
                hearing_range: 10.0,
                half_width: 0.72,
                height: 0.36,
                disposition: MobDisposition::Neutral,
                drops: &[(Voxel::FoodFishFilletRaw, 1, 2)],
            },
            Self::Animal(AnimalKind::Narwhal) => MobSpec {
                max_health: 65.0,
                walk_speed: 3.0,
                run_speed: 6.2,
                attack_damage: 8.0,
                attack_range: 2.2,
                attack_cooldown: 1.4,
                sight_range: 14.0,
                hearing_range: 12.0,
                half_width: 0.65,
                height: 0.90,
                disposition: MobDisposition::Neutral,
                drops: &[(Voxel::FoodFishFilletRaw, 2, 3)],
            },
            Self::Animal(AnimalKind::ReefShark) => MobSpec {
                max_health: 48.0,
                walk_speed: 3.0,
                run_speed: 6.4,
                attack_damage: 9.0,
                attack_range: 2.0,
                attack_cooldown: 1.25,
                sight_range: 16.0,
                hearing_range: 14.0,
                half_width: 0.56,
                height: 0.72,
                disposition: MobDisposition::Neutral,
                drops: &[(Voxel::FoodFishFilletRaw, 2, 3)],
            },
            Self::Animal(AnimalKind::GreatWhiteShark | AnimalKind::HammerheadShark) => MobSpec {
                max_health: 90.0,
                walk_speed: 3.2,
                run_speed: 7.0,
                attack_damage: 14.0,
                attack_range: 2.6,
                attack_cooldown: 1.3,
                sight_range: 20.0,
                hearing_range: 16.0,
                half_width: 0.85,
                height: 1.10,
                disposition: MobDisposition::Neutral,
                drops: &[(Voxel::FoodFishFilletRaw, 3, 5)],
            },
            Self::Animal(AnimalKind::Orca) => MobSpec {
                max_health: 120.0,
                walk_speed: 3.4,
                run_speed: 7.2,
                attack_damage: 15.0,
                attack_range: 2.8,
                attack_cooldown: 1.4,
                sight_range: 20.0,
                hearing_range: 18.0,
                half_width: 0.95,
                height: 1.35,
                disposition: MobDisposition::Neutral,
                drops: &[(Voxel::FoodFishFilletRaw, 3, 6)],
            },
            Self::Animal(AnimalKind::Whale) => MobSpec {
                max_health: 220.0,
                walk_speed: 2.4,
                run_speed: 4.8,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 24.0,
                hearing_range: 20.0,
                half_width: 1.45,
                height: 1.85,
                disposition: MobDisposition::Passive,
                drops: &[(Voxel::FoodFishFilletRaw, 4, 8)],
            },

            // === INSECTS ===
            Self::Animal(AnimalKind::Ant | AnimalKind::Termite) => MobSpec {
                max_health: 4.0,
                walk_speed: 1.8,
                run_speed: 3.2,
                attack_damage: 1.5,
                attack_range: 0.8,
                attack_cooldown: 1.0,
                sight_range: 6.0,
                hearing_range: 6.0,
                half_width: 0.16,
                height: 0.22,
                disposition: MobDisposition::Passive,
                drops: &[],
            },

            // === REPTILES & NEW AQUATIC ===
            Self::Animal(AnimalKind::Crocodile) => MobSpec {
                max_health: 65.0,
                walk_speed: 2.0,
                run_speed: 4.8,
                attack_damage: 12.0,
                attack_range: 2.2,
                attack_cooldown: 1.35,
                sight_range: 16.0,
                hearing_range: 14.0,
                half_width: 0.65,
                height: 0.68,
                disposition: MobDisposition::Neutral,
                drops: &[(Voxel::FoodBeefRaw, 1, 3)],
            },
            Self::Animal(AnimalKind::GiantSquid) => MobSpec {
                max_health: 85.0,
                walk_speed: 2.4,
                run_speed: 5.2,
                attack_damage: 11.0,
                attack_range: 2.5,
                attack_cooldown: 1.4,
                sight_range: 18.0,
                hearing_range: 14.0,
                half_width: 0.72,
                height: 2.2,
                disposition: MobDisposition::Neutral,
                drops: &[(Voxel::FoodFishFilletRaw, 2, 4)],
            },
            Self::Animal(AnimalKind::Jelly) => MobSpec {
                max_health: 14.0,
                walk_speed: 1.3,
                run_speed: 2.4,
                attack_damage: 3.0,
                attack_range: 1.2,
                attack_cooldown: 1.2,
                sight_range: 8.0,
                hearing_range: 6.0,
                half_width: 0.42,
                height: 0.85,
                disposition: MobDisposition::Passive,
                drops: &[],
            },
            Self::Animal(AnimalKind::Duck) => MobSpec {
                max_health: 10.0, walk_speed: 1.8, run_speed: 3.4, attack_damage: 1.0,
                attack_range: 0.9, attack_cooldown: 1.4, sight_range: 10.0, hearing_range: 8.0,
                half_width: 0.28, height: 0.65, disposition: MobDisposition::Passive,
                drops: &[(Voxel::DropFeather, 1, 2)],
            },
            Self::Animal(AnimalKind::Bat) => MobSpec {
                max_health: 6.0, walk_speed: 2.8, run_speed: 4.8, attack_damage: 1.0,
                attack_range: 0.8, attack_cooldown: 1.2, sight_range: 12.0, hearing_range: 12.0,
                half_width: 0.26, height: 0.50, disposition: MobDisposition::Skittish,
                drops: &[],
            },
            Self::Animal(AnimalKind::Horse) => MobSpec {
                max_health: 36.0, walk_speed: 2.6, run_speed: 6.2, attack_damage: 4.0,
                attack_range: 1.6, attack_cooldown: 1.3, sight_range: 14.0, hearing_range: 12.0,
                half_width: 0.50, height: 1.50, disposition: MobDisposition::Passive,
                drops: &[(Voxel::DropLeather, 1, 2)],
            },
            Self::Animal(AnimalKind::Camel) => MobSpec {
                max_health: 40.0, walk_speed: 2.0, run_speed: 4.8, attack_damage: 4.0,
                attack_range: 1.8, attack_cooldown: 1.4, sight_range: 14.0, hearing_range: 10.0,
                half_width: 0.58, height: 1.85, disposition: MobDisposition::Passive,
                drops: &[(Voxel::DropLeather, 1, 2)],
            },
            Self::Animal(AnimalKind::Gorilla) => MobSpec {
                max_health: 48.0, walk_speed: 2.1, run_speed: 4.6, attack_damage: 8.0,
                attack_range: 1.8, attack_cooldown: 1.2, sight_range: 14.0, hearing_range: 12.0,
                half_width: 0.62, height: 2.08, disposition: MobDisposition::Neutral,
                drops: &[],
            },
            Self::Animal(AnimalKind::Panda) => MobSpec {
                max_health: 34.0, walk_speed: 1.6, run_speed: 3.4, attack_damage: 6.0,
                attack_range: 1.6, attack_cooldown: 1.35, sight_range: 12.0, hearing_range: 10.0,
                half_width: 0.54, height: 1.15, disposition: MobDisposition::Neutral,
                drops: &[],
            },
            Self::Animal(AnimalKind::PolarBear) => MobSpec {
                max_health: 52.0, walk_speed: 2.1, run_speed: 4.7, attack_damage: 9.0,
                attack_range: 1.9, attack_cooldown: 1.25, sight_range: 16.0, hearing_range: 12.0,
                half_width: 0.72, height: 1.72, disposition: MobDisposition::Neutral,
                drops: &[(Voxel::FoodFishFilletRaw, 1, 2)],
            },
            Self::Animal(AnimalKind::Lion) => MobSpec {
                max_health: 46.0, walk_speed: 2.5, run_speed: 5.8, attack_damage: 9.0,
                attack_range: 1.8, attack_cooldown: 1.1, sight_range: 18.0, hearing_range: 14.0,
                half_width: 0.48, height: 1.15, disposition: MobDisposition::Neutral,
                drops: &[(Voxel::DropLeather, 1, 2)],
            },
            Self::Animal(AnimalKind::Bee) => MobSpec {
                max_health: 8.0, walk_speed: 2.4, run_speed: 4.2, attack_damage: 3.0,
                attack_range: 0.9, attack_cooldown: 1.2, sight_range: 10.0, hearing_range: 8.0,
                half_width: 0.22, height: 0.35, disposition: MobDisposition::Neutral,
                drops: &[],
            },
            Self::Animal(AnimalKind::Scorpion) => MobSpec {
                max_health: 16.0, walk_speed: 2.0, run_speed: 3.8, attack_damage: 5.0,
                attack_range: 1.1, attack_cooldown: 1.15, sight_range: 10.0, hearing_range: 8.0,
                half_width: 0.34, height: 0.45, disposition: MobDisposition::Neutral,
                drops: &[],
            },
            Self::Animal(AnimalKind::Spider) => MobSpec {
                max_health: 12.0, walk_speed: 2.3, run_speed: 4.2, attack_damage: 4.0,
                attack_range: 1.0, attack_cooldown: 1.1, sight_range: 11.0, hearing_range: 8.0,
                half_width: 0.30, height: 0.35, disposition: MobDisposition::Neutral,
                drops: &[],
            },
            Self::Animal(AnimalKind::GiantSpider) => MobSpec {
                max_health: 28.0, walk_speed: 2.6, run_speed: 4.9, attack_damage: 6.0,
                attack_range: 1.5, attack_cooldown: 1.05, sight_range: 16.0, hearing_range: 12.0,
                half_width: 0.58, height: 0.85, disposition: MobDisposition::Neutral,
                drops: &[],
            },
            Self::Animal(AnimalKind::Tortoise) => MobSpec {
                max_health: 30.0, walk_speed: 0.8, run_speed: 1.3, attack_damage: 1.0,
                attack_range: 1.0, attack_cooldown: 1.6, sight_range: 8.0, hearing_range: 6.0,
                half_width: 0.44, height: 0.58, disposition: MobDisposition::Passive,
                drops: &[],
            },
            Self::Animal(AnimalKind::Frog) => MobSpec {
                max_health: 8.0, walk_speed: 1.5, run_speed: 3.0, attack_damage: 1.0,
                attack_range: 0.8, attack_cooldown: 1.4, sight_range: 9.0, hearing_range: 8.0,
                half_width: 0.24, height: 0.36, disposition: MobDisposition::Skittish,
                drops: &[],
            },
            Self::Animal(AnimalKind::Crab) => MobSpec {
                max_health: 12.0, walk_speed: 1.6, run_speed: 2.8, attack_damage: 2.0,
                attack_range: 0.9, attack_cooldown: 1.3, sight_range: 9.0, hearing_range: 7.0,
                half_width: 0.32, height: 0.40, disposition: MobDisposition::Neutral,
                drops: &[],
            },

            Self::Npc(subrace) => {
                let attrs = subrace.attributes();
                let height = match subrace.parent_race() {
                    crate::player::CharacterRace::Dwarf => 1.56,
                    crate::player::CharacterRace::Elf => 1.94,
                    crate::player::CharacterRace::Human => 1.80,
                };
                MobSpec {
                    max_health: attrs.max_health as f32,
                    walk_speed: 2.6 * attrs.move_speed_multiplier,
                    run_speed: 5.2 * attrs.move_speed_multiplier,
                    attack_damage: 9.0,
                    attack_range: 2.0,
                    attack_cooldown: 1.15,
                    sight_range: 18.0,
                    hearing_range: 14.0,
                    half_width: 0.34,
                    height,
                    disposition: MobDisposition::Neutral,
                    drops: &[(Voxel::FoodBread, 0, 1)],
                }
            }
            Self::Enemy(subrace) => match subrace.family() {
                EnemyFamily::Orc => MobSpec {
                    max_health: match subrace {
                        EnemySubrace::AshOrc => 85.0,
                        EnemySubrace::SteppeOrc => 75.0,
                        EnemySubrace::PlainsOrc => 70.0,
                        _ => 75.0,
                    },
                    walk_speed: 2.5,
                    run_speed: 4.8,
                    attack_damage: 11.0,
                    attack_range: 2.1,
                    attack_cooldown: 1.35,
                    sight_range: 20.0,
                    hearing_range: 14.0,
                    half_width: 0.52,
                    height: 2.22,
                    disposition: MobDisposition::Hostile,
                    drops: &[(Voxel::FoodBeefRaw, 0, 1), (Voxel::DropRawCopper, 1, 2)],
                },
                EnemyFamily::Goblin => MobSpec {
                    max_health: match subrace {
                        EnemySubrace::CaveGoblin => 42.0,
                        EnemySubrace::SwampGoblin => 40.0,
                        EnemySubrace::ForestGoblin => 36.0,
                        _ => 38.0,
                    },
                    walk_speed: 2.9,
                    run_speed: 5.7,
                    attack_damage: 6.5,
                    attack_range: 1.65,
                    attack_cooldown: 0.95,
                    sight_range: 18.0,
                    hearing_range: 16.0,
                    half_width: 0.34,
                    height: 1.32,
                    disposition: MobDisposition::Hostile,
                    drops: &[(Voxel::DropRawCopper, 1, 2), (Voxel::FoodRottenFlesh, 0, 1)],
                },
                EnemyFamily::Troll => MobSpec {
                    max_health: match subrace {
                        EnemySubrace::DeepTroll => 180.0,
                        EnemySubrace::IceTroll => 155.0,
                        EnemySubrace::RockTroll => 165.0,
                        _ => 160.0,
                    },
                    walk_speed: 1.9,
                    run_speed: 3.7,
                    attack_damage: 19.0,
                    attack_range: 2.65,
                    attack_cooldown: 1.95,
                    sight_range: 18.0,
                    hearing_range: 12.0,
                    half_width: 0.80,
                    height: 3.08,
                    disposition: MobDisposition::Hostile,
                    drops: &[(Voxel::FoodRottenFlesh, 1, 3), (Voxel::DropRawCopper, 1, 3)],
                },
                EnemyFamily::Skeleton => match subrace {
                    EnemySubrace::SkeletonBrute => MobSpec {
                        max_health: 115.0,
                        walk_speed: 2.1,
                        run_speed: 4.1,
                        attack_damage: 14.5,
                        attack_range: 2.25,
                        attack_cooldown: 1.60,
                        sight_range: 18.0,
                        hearing_range: 13.0,
                        half_width: 0.50,
                        height: 2.30,
                        disposition: MobDisposition::Hostile,
                        drops: &[(Voxel::DropRawIron, 1, 2)],
                    },
                    EnemySubrace::SkeletonStalker => MobSpec {
                        max_health: 44.0,
                        walk_speed: 3.0,
                        run_speed: 5.9,
                        attack_damage: 8.0,
                        attack_range: 1.75,
                        attack_cooldown: 0.90,
                        sight_range: 22.0,
                        hearing_range: 16.0,
                        half_width: 0.34,
                        height: 1.74,
                        disposition: MobDisposition::Hostile,
                        drops: &[(Voxel::DropRawCopper, 1, 1)],
                    },
                    _ => MobSpec {
                        max_health: 64.0,
                        walk_speed: 2.4,
                        run_speed: 4.8,
                        attack_damage: 10.0,
                        attack_range: 2.0,
                        attack_cooldown: 1.25,
                        sight_range: 20.0,
                        hearing_range: 14.0,
                        half_width: 0.38,
                        height: 1.92,
                        disposition: MobDisposition::Hostile,
                        drops: &[(Voxel::DropRawIron, 0, 1), (Voxel::DropRawCopper, 1, 1)],
                    },
                },
                EnemyFamily::Slime => MobSpec {
                    max_health: match subrace {
                        EnemySubrace::SlimeRed => 48.0,
                        EnemySubrace::SlimeBlue => 36.0,
                        _ => 32.0,
                    },
                    walk_speed: 1.8,
                    run_speed: 3.4,
                    attack_damage: match subrace {
                        EnemySubrace::SlimeRed => 8.5,
                        _ => 6.0,
                    },
                    attack_range: 1.45,
                    attack_cooldown: 1.20,
                    sight_range: 16.0,
                    hearing_range: 10.0,
                    half_width: 0.72,
                    height: 1.48,
                    disposition: MobDisposition::Hostile,
                    drops: match subrace {
                        EnemySubrace::SlimeBlue => &[(Voxel::DropSlimeBallBlue, 1, 3)],
                        EnemySubrace::SlimeRed => &[(Voxel::DropSlimeBallRed, 1, 3)],
                        _ => &[(Voxel::DropSlimeBallGreen, 1, 3)],
                    },
                },
                EnemyFamily::Ghoul => MobSpec {
                    max_health: 58.0,
                    walk_speed: 2.8,
                    run_speed: 5.8,
                    attack_damage: 9.5,
                    attack_range: 1.85,
                    attack_cooldown: 1.05,
                    sight_range: 20.0,
                    hearing_range: 18.0,
                    half_width: 0.38,
                    height: 1.66,
                    disposition: MobDisposition::Hostile,
                    drops: &[(Voxel::FoodRottenFlesh, 1, 2)],
                },
                EnemyFamily::Wraith => MobSpec {
                    max_health: 78.0,
                    walk_speed: 2.5,
                    run_speed: 5.0,
                    attack_damage: 13.0,
                    attack_range: 2.20,
                    attack_cooldown: 1.30,
                    sight_range: 24.0,
                    hearing_range: 18.0,
                    half_width: 0.42,
                    height: 2.15,
                    disposition: MobDisposition::Hostile,
                    drops: &[(Voxel::DropRawIron, 0, 1)],
                },
                EnemyFamily::Banshee => MobSpec {
                    max_health: 68.0,
                    walk_speed: 2.7,
                    run_speed: 5.4,
                    attack_damage: 12.0,
                    attack_range: 2.40,
                    attack_cooldown: 1.25,
                    sight_range: 24.0,
                    hearing_range: 20.0,
                    half_width: 0.38,
                    height: 2.05,
                    disposition: MobDisposition::Hostile,
                    drops: &[(Voxel::DropRawCopper, 1, 2)],
                },
            },
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MobSpec {
    pub max_health: f32,
    pub walk_speed: f32,
    pub run_speed: f32,
    pub attack_damage: f32,
    pub attack_range: f32,
    pub attack_cooldown: f32,
    pub sight_range: f32,
    pub hearing_range: f32,
    pub half_width: f32,
    pub height: f32,
    pub disposition: MobDisposition,
    pub drops: &'static [(Voxel, u32, u32)],
}

/// Picks a biome-appropriate natural land/air wildlife species for spawning.
pub fn pick_biome_animal(biome: BiomeType, roll: u32) -> Option<AnimalKind> {
    let name = biome.name().to_ascii_lowercase();
    if name.contains("ocean") || name.contains("trench") || name.contains("coral") {
        return None;
    }
    if name.contains("beach") || name.contains("coast") || name.contains("shore") {
        return Some(match roll % 3 {
            0 => AnimalKind::Gull,
            1 => AnimalKind::Turtle,
            _ => AnimalKind::Gull,
        });
    }
    if name.contains("tundra")
        || name.contains("glacier")
        || name.contains("ice")
        || name.contains("snow")
        || name.contains("arctic")
        || name.contains("frozen")
    {
        return Some(match roll % 7 {
            0 => AnimalKind::Rabbit,
            1 => AnimalKind::Wolf,
            2 => AnimalKind::PolarBear,
            3 => AnimalKind::Fox,
            4 => AnimalKind::Deer,
            5 => AnimalKind::Owl,
            _ => AnimalKind::Bear,
        });
    }
    if name.contains("desert")
        || name.contains("dune")
        || name.contains("badland")
        || name.contains("ash")
        || name.contains("volcan")
        || name.contains("lava")
        || name.contains("savanna")
    {
        return Some(match roll % 9 {
            0 => AnimalKind::Vulture,
            1 => AnimalKind::Fox,
            2 => AnimalKind::Termite,
            3 => AnimalKind::Rabbit,
            4 => AnimalKind::Camel,
            5 => AnimalKind::Lion,
            6 => AnimalKind::Scorpion,
            7 => AnimalKind::Tortoise,
            _ => AnimalKind::Eagle,
        });
    }
    if name.contains("swamp")
        || name.contains("bog")
        || name.contains("marsh")
        || name.contains("mire")
        || name.contains("mangrove")
    {
        return Some(match roll % 10 {
            0 => AnimalKind::Pig,
            1 => AnimalKind::Boar,
            2 => AnimalKind::Raven,
            3 => AnimalKind::Turtle,
            4 => AnimalKind::Crocodile,
            5 => AnimalKind::Frog,
            6 => AnimalKind::Duck,
            7 => AnimalKind::Crab,
            8 => AnimalKind::Spider,
            _ => AnimalKind::GiantSpider,
        });
    }
    if name.contains("mountain")
        || name.contains("peak")
        || name.contains("cliff")
        || name.contains("highland")
        || name.contains("hill")
    {
        return Some(match roll % 7 {
            0 | 1 => AnimalKind::Goat,
            2 => AnimalKind::Sheep,
            3 => AnimalKind::Bear,
            4 => AnimalKind::Eagle,
            5 => AnimalKind::Bat,
            _ => AnimalKind::Raven,
        });
    }
    if name.contains("forest")
        || name.contains("woods")
        || name.contains("taiga")
        || name.contains("jungle")
        || name.contains("grove")
    {
        return Some(match roll % 22 {
            0 => AnimalKind::Deer,
            1 => AnimalKind::Wolf,
            2 => AnimalKind::Bear,
            3 => AnimalKind::Fox,
            4 => AnimalKind::Boar,
            5 => AnimalKind::Pig,
            6 => AnimalKind::Chicken,
            7 => AnimalKind::Rabbit,
            8 => AnimalKind::Owl,
            9 => AnimalKind::Raven,
            10 => AnimalKind::BlueJay,
            11 => AnimalKind::Cardinal,
            12 => AnimalKind::Finch,
            13 => AnimalKind::Robin,
            14 => AnimalKind::Ant,
            15 => AnimalKind::Gorilla,
            16 => AnimalKind::Panda,
            17 => AnimalKind::Bee,
            18 => AnimalKind::Spider,
            19 => AnimalKind::GiantSpider,
            20 => AnimalKind::Bat,
            _ => AnimalKind::Sparrow,
        });
    }
    // Plains, meadows, grasslands
    Some(match roll % 17 {
        0 => AnimalKind::Cow,
        1 => AnimalKind::Sheep,
        2 => AnimalKind::Pig,
        3 => AnimalKind::Chicken,
        4 => AnimalKind::Rabbit,
        5 => AnimalKind::Deer,
        6 => AnimalKind::Goat,
        7 => AnimalKind::Horse,
        8 => AnimalKind::Duck,
        9 => AnimalKind::Bee,
        10 => AnimalKind::Tortoise,
        11 => AnimalKind::Canary,
        12 => AnimalKind::Robin,
        13 => AnimalKind::Sparrow,
        14 => AnimalKind::Finch,
        15 => AnimalKind::Ant,
        _ => AnimalKind::Gull,
    })
}

/// Picks a biome-appropriate aquatic wildlife species for rivers, lakes, caves, and oceans.
pub fn pick_biome_fish(biome: BiomeType, roll: u32) -> AnimalKind {
    let name = biome.name().to_ascii_lowercase();
    if name.contains("deep") || name.contains("trench") {
        match roll % 8 {
            0 => AnimalKind::Anglerfish,
            1 => AnimalKind::Whale,
            2 => AnimalKind::Orca,
            3 => AnimalKind::GreatWhiteShark,
            4 => AnimalKind::Squid,
            5 => AnimalKind::GiantSquid,
            6 => AnimalKind::Jelly,
            _ => AnimalKind::HammerheadShark,
        }
    } else if name.contains("frozen") || name.contains("arctic") || name.contains("ice") {
        match roll % 5 {
            0 => AnimalKind::Narwhal,
            1 => AnimalKind::Orca,
            2 => AnimalKind::Salmon,
            3 => AnimalKind::Cod,
            _ => AnimalKind::Squid,
        }
    } else if name.contains("coral") || name.contains("tropical") || name.contains("warm") {
        match roll % 8 {
            0 => AnimalKind::ReefShark,
            1 => AnimalKind::Turtle,
            2 => AnimalKind::Dolphin,
            3 => AnimalKind::Stingray,
            4 => AnimalKind::Octopus,
            5 => AnimalKind::Pufferfish,
            6 => AnimalKind::HammerheadShark,
            _ => AnimalKind::Koi,
        }
    } else if name.contains("jungle") || name.contains("swamp") || name.contains("marsh") {
        match roll % 5 {
            0 => AnimalKind::Piranha,
            1 => AnimalKind::Catfish,
            2 => AnimalKind::Carp,
            3 => AnimalKind::Bass,
            _ => AnimalKind::Cavefish,
        }
    } else if name.contains("river") || name.contains("taiga") || name.contains("cold") {
        match roll % 5 {
            0 => AnimalKind::Salmon,
            1 => AnimalKind::Bass,
            2 => AnimalKind::Carp,
            3 => AnimalKind::Catfish,
            _ => AnimalKind::Koi,
        }
    } else {
        match roll % 9 {
            0 | 1 => AnimalKind::Cod,
            2 => AnimalKind::Salmon,
            3 => AnimalKind::Dolphin,
            4 => AnimalKind::Squid,
            5 => AnimalKind::Turtle,
            6 => AnimalKind::Octopus,
            7 => AnimalKind::Stingray,
            _ => AnimalKind::Pufferfish,
        }
    }
}

/// Picks a biome-appropriate enemy subrace from the 9 initial Orc/Goblin/Troll variants.
pub fn pick_biome_enemy(biome: BiomeType, roll: u32) -> Option<EnemySubrace> {
    let name = biome.name().to_ascii_lowercase();
    if name.contains("ocean") || name.contains("trench") || name.contains("coral") {
        return None;
    }
    if name.contains("tundra")
        || name.contains("glacier")
        || name.contains("ice")
        || name.contains("snow")
        || name.contains("arctic")
        || name.contains("frozen")
    {
        return Some(match roll % 6 {
            0 | 1 => EnemySubrace::IceTroll,
            2 => EnemySubrace::SlimeBlue,
            3 => EnemySubrace::Wraith,
            4 => EnemySubrace::SkeletonSoldier,
            _ => EnemySubrace::CaveGoblin,
        });
    }
    if name.contains("ash")
        || name.contains("volcan")
        || name.contains("basalt")
        || name.contains("magma")
        || name.contains("obsidian")
        || name.contains("wasteland")
    {
        return Some(match roll % 6 {
            0 | 1 => EnemySubrace::AshOrc,
            2 => EnemySubrace::SlimeRed,
            3 => EnemySubrace::SkeletonBrute,
            4 => EnemySubrace::DeepTroll,
            _ => EnemySubrace::Wraith,
        });
    }
    if name.contains("swamp")
        || name.contains("bog")
        || name.contains("marsh")
        || name.contains("mire")
        || name.contains("mangrove")
    {
        return Some(match roll % 7 {
            0 | 1 => EnemySubrace::SwampGoblin,
            2 => EnemySubrace::SlimeGreen,
            3 => EnemySubrace::Ghoul,
            4 => EnemySubrace::Banshee,
            5 => EnemySubrace::SkeletonStalker,
            _ => EnemySubrace::PlainsOrc,
        });
    }
    if name.contains("mountain")
        || name.contains("peak")
        || name.contains("cliff")
        || name.contains("canyon")
        || name.contains("mesa")
        || name.contains("crag")
        || name.contains("highland")
    {
        return Some(match roll % 6 {
            0 => EnemySubrace::RockTroll,
            1 => EnemySubrace::CaveGoblin,
            2 => EnemySubrace::SkeletonBrute,
            3 => EnemySubrace::SkeletonSoldier,
            4 => EnemySubrace::SlimeBlue,
            _ => EnemySubrace::SteppeOrc,
        });
    }
    if name.contains("steppe")
        || name.contains("savanna")
        || name.contains("desert")
        || name.contains("badland")
        || name.contains("shrub")
    {
        return Some(match roll % 5 {
            0 | 1 => EnemySubrace::SteppeOrc,
            2 => EnemySubrace::SkeletonSoldier,
            3 => EnemySubrace::SkeletonStalker,
            _ => EnemySubrace::RockTroll,
        });
    }
    if name.contains("forest")
        || name.contains("woods")
        || name.contains("taiga")
        || name.contains("jungle")
        || name.contains("grove")
    {
        return Some(match roll % 7 {
            0 | 1 => EnemySubrace::ForestGoblin,
            2 => EnemySubrace::SlimeGreen,
            3 => EnemySubrace::SkeletonStalker,
            4 => EnemySubrace::Ghoul,
            5 => EnemySubrace::Banshee,
            _ => EnemySubrace::PlainsOrc,
        });
    }
    if name.contains("dark") || name.contains("shadow") || name.contains("cursed") {
        return Some(match roll % 6 {
            0 => EnemySubrace::DeepTroll,
            1 => EnemySubrace::Wraith,
            2 => EnemySubrace::Banshee,
            3 => EnemySubrace::Ghoul,
            4 => EnemySubrace::SkeletonBrute,
            _ => EnemySubrace::CaveGoblin,
        });
    }
    // Plains, meadows, river valleys
    Some(match roll % 6 {
        0 => EnemySubrace::PlainsOrc,
        1 => EnemySubrace::ForestGoblin,
        2 => EnemySubrace::SkeletonSoldier,
        3 => EnemySubrace::SlimeGreen,
        4 => EnemySubrace::Ghoul,
        _ => EnemySubrace::Wraith,
    })
}
