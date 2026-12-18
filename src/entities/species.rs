use crate::{core::Localization, generation::BiomeType, player::CharacterSubrace, world::Voxel};

/// Disposition determines baseline AI behavior toward the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MobDisposition {
    /// Calm farm/herd animal: wanders, grazes, flees briefly when struck.
    Passive,
    /// Skittish wildlife (rabbit, deer): flees when the player approaches loudly or too closely.
    Skittish,
    /// Neutral predator (wolf): ignores player unless provoked, then rallies nearby packmates.
    Neutral,
    /// Hostile humanoid enemy: patrols, investigates noises, chases and attacks on sight.
    Hostile,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnemyFamily {
    Orc,
    Goblin,
    Troll,
}

/// The 9 initial hostile enemy subraces (3 families x 3 variants, 3 skin tones each = 27 tones).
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
}

impl EnemySubrace {
    pub const ALL: [Self; 9] = [
        Self::PlainsOrc,
        Self::AshOrc,
        Self::SteppeOrc,
        Self::ForestGoblin,
        Self::CaveGoblin,
        Self::SwampGoblin,
        Self::IceTroll,
        Self::RockTroll,
        Self::DeepTroll,
    ];

    pub fn family(self) -> EnemyFamily {
        match self {
            Self::PlainsOrc | Self::AshOrc | Self::SteppeOrc => EnemyFamily::Orc,
            Self::ForestGoblin | Self::CaveGoblin | Self::SwampGoblin => EnemyFamily::Goblin,
            Self::IceTroll | Self::RockTroll | Self::DeepTroll => EnemyFamily::Troll,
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
        }
    }
}

/// Passive, wild, aquatic, and aerial fauna wired directly to world items/drops.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnimalKind {
    Cow,
    Pig,
    Sheep,
    Chicken,
    Rabbit,
    Deer,
    Wolf,
    Bear,
    Fox,
    Boar,
    Goat,
    Cod,
    Salmon,
    TropicalFish,
    Pufferfish,
    Songbird,
    Owl,
}

impl AnimalKind {
    pub const ALL: [Self; 17] = [
        Self::Cow,
        Self::Pig,
        Self::Sheep,
        Self::Chicken,
        Self::Rabbit,
        Self::Deer,
        Self::Wolf,
        Self::Bear,
        Self::Fox,
        Self::Boar,
        Self::Goat,
        Self::Cod,
        Self::Salmon,
        Self::TropicalFish,
        Self::Pufferfish,
        Self::Songbird,
        Self::Owl,
    ];

    pub fn is_aquatic(self) -> bool {
        matches!(
            self,
            Self::Cod | Self::Salmon | Self::TropicalFish | Self::Pufferfish
        )
    }

    pub fn is_aerial(self) -> bool {
        matches!(self, Self::Songbird | Self::Owl)
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Cow => "cow",
            Self::Pig => "pig",
            Self::Sheep => "sheep",
            Self::Chicken => "chicken",
            Self::Rabbit => "rabbit",
            Self::Deer => "deer",
            Self::Wolf => "wolf",
            Self::Bear => "bear",
            Self::Fox => "fox",
            Self::Boar => "boar",
            Self::Goat => "goat",
            Self::Cod => "cod",
            Self::Salmon => "salmon",
            Self::TropicalFish => "tropical_fish",
            Self::Pufferfish => "pufferfish",
            Self::Songbird => "songbird",
            Self::Owl => "owl",
        }
    }

    pub const fn loc_key(self) -> &'static str {
        match self {
            Self::Cow => "mob.cow",
            Self::Pig => "mob.pig",
            Self::Sheep => "mob.sheep",
            Self::Chicken => "mob.chicken",
            Self::Rabbit => "mob.rabbit",
            Self::Deer => "mob.deer",
            Self::Wolf => "mob.wolf",
            Self::Bear => "mob.bear",
            Self::Fox => "mob.fox",
            Self::Boar => "mob.boar",
            Self::Goat => "mob.goat",
            Self::Cod => "mob.cod",
            Self::Salmon => "mob.salmon",
            Self::TropicalFish => "mob.tropical_fish",
            Self::Pufferfish => "mob.pufferfish",
            Self::Songbird => "mob.songbird",
            Self::Owl => "mob.owl",
        }
    }

    pub const fn english_name(self) -> &'static str {
        match self {
            Self::Cow => "Cow",
            Self::Pig => "Pig",
            Self::Sheep => "Sheep",
            Self::Chicken => "Chicken",
            Self::Rabbit => "Rabbit",
            Self::Deer => "Deer",
            Self::Wolf => "Wolf",
            Self::Bear => "Bear",
            Self::Fox => "Fox",
            Self::Boar => "Boar",
            Self::Goat => "Goat",
            Self::Cod => "Cod",
            Self::Salmon => "Salmon",
            Self::TropicalFish => "Tropical Fish",
            Self::Pufferfish => "Pufferfish",
            Self::Songbird => "Songbird",
            Self::Owl => "Owl",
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
    pub const ALL: [Self; 35] = [
        Self::Animal(AnimalKind::Cow),
        Self::Animal(AnimalKind::Pig),
        Self::Animal(AnimalKind::Sheep),
        Self::Animal(AnimalKind::Chicken),
        Self::Animal(AnimalKind::Rabbit),
        Self::Animal(AnimalKind::Deer),
        Self::Animal(AnimalKind::Wolf),
        Self::Animal(AnimalKind::Bear),
        Self::Animal(AnimalKind::Fox),
        Self::Animal(AnimalKind::Boar),
        Self::Animal(AnimalKind::Goat),
        Self::Animal(AnimalKind::Cod),
        Self::Animal(AnimalKind::Salmon),
        Self::Animal(AnimalKind::TropicalFish),
        Self::Animal(AnimalKind::Pufferfish),
        Self::Animal(AnimalKind::Songbird),
        Self::Animal(AnimalKind::Owl),
        Self::Enemy(EnemySubrace::PlainsOrc),
        Self::Enemy(EnemySubrace::AshOrc),
        Self::Enemy(EnemySubrace::SteppeOrc),
        Self::Enemy(EnemySubrace::ForestGoblin),
        Self::Enemy(EnemySubrace::CaveGoblin),
        Self::Enemy(EnemySubrace::SwampGoblin),
        Self::Enemy(EnemySubrace::IceTroll),
        Self::Enemy(EnemySubrace::RockTroll),
        Self::Enemy(EnemySubrace::DeepTroll),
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

    pub fn is_enemy(self) -> bool {
        matches!(self, Self::Enemy(_))
    }

    pub fn icon_asset_path(self) -> String {
        match self {
            Self::Animal(a) => format!("textures/interfaces/icons/mobs/{}.png", a.id()),
            Self::Enemy(e) => format!("textures/interfaces/icons/mobs/{}.png", e.id()),
            Self::Npc(s) => s.icon_asset_path(),
        }
    }

    pub fn spec(self) -> MobSpec {
        match self {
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
            Self::Animal(AnimalKind::TropicalFish) => MobSpec {
                max_health: 6.0,
                walk_speed: 2.4,
                run_speed: 4.8,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 7.0,
                hearing_range: 6.0,
                half_width: 0.20,
                height: 0.30,
                disposition: MobDisposition::Skittish,
                drops: &[(Voxel::FoodTropicalFish, 1, 1)],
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
            Self::Animal(AnimalKind::Songbird) => MobSpec {
                max_health: 8.0,
                walk_speed: 4.2,
                run_speed: 7.5,
                attack_damage: 0.0,
                attack_range: 0.0,
                attack_cooldown: 0.0,
                sight_range: 14.0,
                hearing_range: 12.0,
                half_width: 0.18,
                height: 0.32,
                disposition: MobDisposition::Skittish,
                drops: &[(Voxel::FoodChickenCuts, 0, 1)],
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
                height: 0.48,
                disposition: MobDisposition::Skittish,
                drops: &[(Voxel::FoodChickenCuts, 1, 1)],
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
                    half_width: 0.44,
                    height: 1.98,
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
                    half_width: 0.30,
                    height: 1.22,
                    disposition: MobDisposition::Hostile,
                    drops: &[
                        (Voxel::DropRawCopper, 1, 2),
                        (Voxel::FoodRottenFlesh, 0, 1),
                    ],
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
                    half_width: 0.62,
                    height: 2.48,
                    disposition: MobDisposition::Hostile,
                    drops: &[
                        (Voxel::FoodRottenFlesh, 1, 3),
                        (Voxel::DropRawCopper, 1, 3),
                    ],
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

/// Picks a biome-appropriate natural passive/wild animal for spawning, if any.
pub fn pick_biome_animal(biome: BiomeType, roll: u32) -> Option<AnimalKind> {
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
            0 => AnimalKind::Rabbit,
            1 => AnimalKind::Wolf,
            2 => AnimalKind::Bear,
            3 => AnimalKind::Fox,
            4 => AnimalKind::Deer,
            _ => AnimalKind::Owl,
        });
    }
    if name.contains("desert")
        || name.contains("dune")
        || name.contains("badland")
        || name.contains("ash")
        || name.contains("volcan")
        || name.contains("lava")
    {
        return if roll.is_multiple_of(3) {
            Some(AnimalKind::Rabbit)
        } else {
            None
        };
    }
    if name.contains("swamp")
        || name.contains("bog")
        || name.contains("marsh")
        || name.contains("mire")
        || name.contains("mangrove")
    {
        return Some(match roll % 3 {
            0 => AnimalKind::Pig,
            1 => AnimalKind::Boar,
            _ => AnimalKind::Chicken,
        });
    }
    if name.contains("mountain")
        || name.contains("peak")
        || name.contains("cliff")
        || name.contains("highland")
        || name.contains("hill")
    {
        return Some(match roll % 4 {
            0 | 1 => AnimalKind::Goat,
            2 => AnimalKind::Sheep,
            _ => AnimalKind::Bear,
        });
    }
    if name.contains("forest")
        || name.contains("woods")
        || name.contains("taiga")
        || name.contains("jungle")
        || name.contains("grove")
    {
        return Some(match roll % 10 {
            0 => AnimalKind::Deer,
            1 => AnimalKind::Wolf,
            2 => AnimalKind::Bear,
            3 => AnimalKind::Fox,
            4 => AnimalKind::Boar,
            5 => AnimalKind::Pig,
            6 => AnimalKind::Chicken,
            7 => AnimalKind::Rabbit,
            8 => AnimalKind::Songbird,
            _ => AnimalKind::Owl,
        });
    }
    // Plains, meadows, savannas
    Some(match roll % 9 {
        0 => AnimalKind::Cow,
        1 => AnimalKind::Sheep,
        2 => AnimalKind::Pig,
        3 => AnimalKind::Chicken,
        4 => AnimalKind::Rabbit,
        5 => AnimalKind::Deer,
        6 => AnimalKind::Goat,
        7 => AnimalKind::Boar,
        _ => AnimalKind::Songbird,
    })
}

/// Picks a biome-appropriate aquatic fish species for rivers, lakes, and oceans.
pub fn pick_biome_fish(biome: BiomeType, roll: u32) -> AnimalKind {
    let name = biome.name().to_ascii_lowercase();
    if name.contains("coral")
        || name.contains("tropical")
        || name.contains("warm")
        || name.contains("jungle")
    {
        match roll % 3 {
            0 | 1 => AnimalKind::TropicalFish,
            _ => AnimalKind::Pufferfish,
        }
    } else if name.contains("river")
        || name.contains("taiga")
        || name.contains("cold")
        || name.contains("frozen")
    {
        match roll % 3 {
            0 | 1 => AnimalKind::Salmon,
            _ => AnimalKind::Cod,
        }
    } else {
        match roll % 4 {
            0 | 1 => AnimalKind::Cod,
            2 => AnimalKind::Salmon,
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
        return Some(match roll % 4 {
            0 => EnemySubrace::IceTroll,
            1 => EnemySubrace::CaveGoblin,
            _ => EnemySubrace::IceTroll,
        });
    }
    if name.contains("ash")
        || name.contains("volcan")
        || name.contains("basalt")
        || name.contains("magma")
        || name.contains("obsidian")
        || name.contains("wasteland")
    {
        return Some(match roll % 3 {
            0 => EnemySubrace::AshOrc,
            1 => EnemySubrace::AshOrc,
            _ => EnemySubrace::DeepTroll,
        });
    }
    if name.contains("swamp")
        || name.contains("bog")
        || name.contains("marsh")
        || name.contains("mire")
        || name.contains("mangrove")
    {
        return Some(match roll % 3 {
            0 | 1 => EnemySubrace::SwampGoblin,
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
        return Some(match roll % 3 {
            0 => EnemySubrace::RockTroll,
            1 => EnemySubrace::CaveGoblin,
            _ => EnemySubrace::SteppeOrc,
        });
    }
    if name.contains("steppe")
        || name.contains("savanna")
        || name.contains("desert")
        || name.contains("badland")
        || name.contains("shrub")
    {
        return Some(match roll % 3 {
            0 | 1 => EnemySubrace::SteppeOrc,
            _ => EnemySubrace::RockTroll,
        });
    }
    if name.contains("forest")
        || name.contains("woods")
        || name.contains("taiga")
        || name.contains("jungle")
        || name.contains("grove")
    {
        return Some(match roll % 3 {
            0 | 1 => EnemySubrace::ForestGoblin,
            _ => EnemySubrace::PlainsOrc,
        });
    }
    if name.contains("dark") || name.contains("shadow") || name.contains("cursed") {
        return Some(match roll % 2 {
            0 => EnemySubrace::DeepTroll,
            _ => EnemySubrace::CaveGoblin,
        });
    }
    // Plains, meadows, river valleys
    Some(match roll % 3 {
        0 | 1 => EnemySubrace::PlainsOrc,
        _ => EnemySubrace::ForestGoblin,
    })
}
