use crate::{
    audio::{PlaySfxEvent, PlaySpatialSfxEvent},
    world::ArmorAudioMaterial,
};
use bevy::prelude::*;

pub const BUCKET_FILL_PATHS: &[&str] = &[
    "sounds/gameplay/bucket_fill_01.ogg",
    "sounds/gameplay/bucket_fill_02.ogg",
];

pub const BUCKET_EMPTY_PATHS: &[&str] = &[
    "sounds/gameplay/bucket_empty_01.ogg",
    "sounds/gameplay/bucket_empty_02.ogg",
    "sounds/gameplay/bucket_empty_03.ogg",
];

pub const ITEM_DROP_PATHS: &[&str] = &[
    "sounds/gameplay/item_drop_01.ogg",
    "sounds/gameplay/item_drop_02.ogg",
    "sounds/gameplay/item_drop_03.ogg",
    "sounds/gameplay/item_drop_04.ogg",
];

pub const ITEM_PICKUP_PATHS: &[&str] = &[
    "sounds/gameplay/item_pickup_01.ogg",
    "sounds/gameplay/item_pickup_02.ogg",
    "sounds/gameplay/item_pickup_03.ogg",
    "sounds/gameplay/item_pickup_04.ogg",
];

pub const EAT_PATHS: &[&str] = &[
    "sounds/gameplay/eat_01.ogg",
    "sounds/gameplay/eat_02.ogg",
    "sounds/gameplay/eat_03.ogg",
    "sounds/gameplay/eat_04.ogg",
    "sounds/gameplay/eat_05.ogg",
];

pub const DRINK_PATHS: &[&str] = &[
    "sounds/gameplay/drink_01.ogg",
    "sounds/gameplay/drink_02.ogg",
    "sounds/gameplay/drink_03.ogg",
    "sounds/gameplay/drink_04.ogg",
];

pub const XP_ORB_PATHS: &[&str] = &["sounds/gameplay/xp_orb_01.ogg"];

pub const BONEMEAL_FLORA_PATHS: &[&str] = &[
    "sounds/gameplay/bonemeal_flora_01.wav",
    "sounds/gameplay/bonemeal_flora_02.wav",
    "sounds/gameplay/bonemeal_flora_03.wav",
];

pub const BONEMEAL_BIG_PATHS: &[&str] = &[
    "sounds/gameplay/bonemeal_big_01.wav",
    "sounds/gameplay/bonemeal_big_02.wav",
];

pub const BONEMEAL_AQUATIC_PATHS: &[&str] = &[
    "sounds/gameplay/bonemeal_aquatic_01.wav",
    "sounds/gameplay/bonemeal_aquatic_02.wav",
];

/// Acoustic style for Bone Meal fertilization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoneMealSfxStyle {
    Flora,
    BigGrowth,
    Aquatic,
}

pub const LEVEL_UP_PATHS: &[&str] = &[
    "sounds/gameplay/level_up_01.ogg",
    "sounds/gameplay/level_up_02.ogg",
];

pub const ARMOR_LEATHER_PATHS: &[&str] = &[
    "sounds/armor/leather_01.ogg",
    "sounds/armor/leather_02.ogg",
    "sounds/armor/leather_03.ogg",
];
pub const ARMOR_CHAIN_PATHS: &[&str] = &[
    "sounds/armor/chain_01.ogg",
    "sounds/armor/chain_02.ogg",
    "sounds/armor/chain_03.ogg",
];
pub const ARMOR_COPPER_PATHS: &[&str] = &[
    "sounds/armor/copper_01.ogg",
    "sounds/armor/copper_02.ogg",
    "sounds/armor/copper_03.ogg",
];
pub const ARMOR_IRON_PATHS: &[&str] = &[
    "sounds/armor/iron_01.ogg",
    "sounds/armor/iron_02.ogg",
    "sounds/armor/iron_03.ogg",
];
pub const ARMOR_GOLD_PATHS: &[&str] = &[
    "sounds/armor/gold_01.ogg",
    "sounds/armor/gold_02.ogg",
    "sounds/armor/gold_03.ogg",
];
pub const ARMOR_DIAMOND_PATHS: &[&str] = &[
    "sounds/armor/diamond_01.ogg",
    "sounds/armor/diamond_02.ogg",
    "sounds/armor/diamond_03.ogg",
];
pub const ARMOR_TUNGSTEN_PATHS: &[&str] = &[
    "sounds/armor/tungsten_01.ogg",
    "sounds/armor/tungsten_02.ogg",
    "sounds/armor/tungsten_03.ogg",
];

/// Flat list of all gameplay & armor SFX asset paths (used by integration tests).
pub const GAMEPLAY_SFX_PATHS: &[&str] = &[
    "sounds/gameplay/bucket_fill_01.ogg",
    "sounds/gameplay/bucket_fill_02.ogg",
    "sounds/gameplay/bucket_empty_01.ogg",
    "sounds/gameplay/bucket_empty_02.ogg",
    "sounds/gameplay/bucket_empty_03.ogg",
    "sounds/gameplay/item_drop_01.ogg",
    "sounds/gameplay/item_drop_02.ogg",
    "sounds/gameplay/item_drop_03.ogg",
    "sounds/gameplay/item_drop_04.ogg",
    "sounds/gameplay/item_pickup_01.ogg",
    "sounds/gameplay/item_pickup_02.ogg",
    "sounds/gameplay/item_pickup_03.ogg",
    "sounds/gameplay/item_pickup_04.ogg",
    "sounds/gameplay/eat_01.ogg",
    "sounds/gameplay/eat_02.ogg",
    "sounds/gameplay/eat_03.ogg",
    "sounds/gameplay/eat_04.ogg",
    "sounds/gameplay/eat_05.ogg",
    "sounds/gameplay/drink_01.ogg",
    "sounds/gameplay/drink_02.ogg",
    "sounds/gameplay/drink_03.ogg",
    "sounds/gameplay/drink_04.ogg",
    "sounds/gameplay/xp_orb_01.ogg",
    "sounds/gameplay/bonemeal_flora_01.wav",
    "sounds/gameplay/bonemeal_flora_02.wav",
    "sounds/gameplay/bonemeal_flora_03.wav",
    "sounds/gameplay/bonemeal_big_01.wav",
    "sounds/gameplay/bonemeal_big_02.wav",
    "sounds/gameplay/bonemeal_aquatic_01.wav",
    "sounds/gameplay/bonemeal_aquatic_02.wav",
    "sounds/gameplay/level_up_01.ogg",
    "sounds/gameplay/level_up_02.ogg",
    "sounds/armor/leather_01.ogg",
    "sounds/armor/leather_02.ogg",
    "sounds/armor/leather_03.ogg",
    "sounds/armor/chain_01.ogg",
    "sounds/armor/chain_02.ogg",
    "sounds/armor/chain_03.ogg",
    "sounds/armor/copper_01.ogg",
    "sounds/armor/copper_02.ogg",
    "sounds/armor/copper_03.ogg",
    "sounds/armor/iron_01.ogg",
    "sounds/armor/iron_02.ogg",
    "sounds/armor/iron_03.ogg",
    "sounds/armor/gold_01.ogg",
    "sounds/armor/gold_02.ogg",
    "sounds/armor/gold_03.ogg",
    "sounds/armor/diamond_01.ogg",
    "sounds/armor/diamond_02.ogg",
    "sounds/armor/diamond_03.ogg",
    "sounds/armor/tungsten_01.ogg",
    "sounds/armor/tungsten_02.ogg",
    "sounds/armor/tungsten_03.ogg",
];

/// Events for common non-block gameplay sound effects (buckets, drops, consumables, progression, armor).
#[derive(Event, Debug, Clone, Copy)]
pub enum GameplaySfxEvent {
    BucketFill {
        position: Vec3,
        viscous: bool,
    },
    BucketEmpty {
        position: Vec3,
        viscous: bool,
    },
    ItemDrop,
    ItemPickup,
    EatTick,
    EatFinish,
    DrinkTick,
    DrinkFinish,
    XpOrb,
    LevelUp,
    BoneMeal {
        position: Vec3,
        style: BoneMealSfxStyle,
    },
    ArmorEquip(ArmorAudioMaterial),
}

#[derive(Resource)]
struct GameplaySfxCache {
    bucket_fill: Vec<Handle<AudioSource>>,
    bucket_empty: Vec<Handle<AudioSource>>,
    item_drop: Vec<Handle<AudioSource>>,
    item_pickup: Vec<Handle<AudioSource>>,
    eat: Vec<Handle<AudioSource>>,
    drink: Vec<Handle<AudioSource>>,
    xp_orb: Vec<Handle<AudioSource>>,
    bonemeal_flora: Vec<Handle<AudioSource>>,
    bonemeal_big: Vec<Handle<AudioSource>>,
    bonemeal_aquatic: Vec<Handle<AudioSource>>,
    level_up: Vec<Handle<AudioSource>>,
    armor_leather: Vec<Handle<AudioSource>>,
    armor_chain: Vec<Handle<AudioSource>>,
    armor_copper: Vec<Handle<AudioSource>>,
    armor_iron: Vec<Handle<AudioSource>>,
    armor_gold: Vec<Handle<AudioSource>>,
    armor_diamond: Vec<Handle<AudioSource>>,
    armor_tungsten: Vec<Handle<AudioSource>>,
    rng_state: u64,
}

impl FromWorld for GameplaySfxCache {
    fn from_world(world: &mut World) -> Self {
        let server = world.resource::<AssetServer>();
        let load_all = |paths: &[&'static str]| paths.iter().map(|p| server.load(*p)).collect();
        Self {
            bucket_fill: load_all(BUCKET_FILL_PATHS),
            bucket_empty: load_all(BUCKET_EMPTY_PATHS),
            item_drop: load_all(ITEM_DROP_PATHS),
            item_pickup: load_all(ITEM_PICKUP_PATHS),
            eat: load_all(EAT_PATHS),
            drink: load_all(DRINK_PATHS),
            xp_orb: load_all(XP_ORB_PATHS),
            bonemeal_flora: load_all(BONEMEAL_FLORA_PATHS),
            bonemeal_big: load_all(BONEMEAL_BIG_PATHS),
            bonemeal_aquatic: load_all(BONEMEAL_AQUATIC_PATHS),
            level_up: load_all(LEVEL_UP_PATHS),
            armor_leather: load_all(ARMOR_LEATHER_PATHS),
            armor_chain: load_all(ARMOR_CHAIN_PATHS),
            armor_copper: load_all(ARMOR_COPPER_PATHS),
            armor_iron: load_all(ARMOR_IRON_PATHS),
            armor_gold: load_all(ARMOR_GOLD_PATHS),
            armor_diamond: load_all(ARMOR_DIAMOND_PATHS),
            armor_tungsten: load_all(ARMOR_TUNGSTEN_PATHS),
            rng_state: 0x2545_F491_4F6C_DD1D,
        }
    }
}

impl GameplaySfxCache {
    fn next_f32(&mut self) -> f32 {
        crate::core::FastRng::step_f32(&mut self.rng_state)
    }
}

fn pick_handle(rng: &mut u64, list: &[Handle<AudioSource>]) -> Option<Handle<AudioSource>> {
    if list.is_empty() {
        return None;
    }
    let idx = (crate::core::FastRng::step_f32(rng) * list.len() as f32) as usize % list.len();
    Some(list[idx].clone())
}

pub struct GameplaySfxPlugin;

impl Plugin for GameplaySfxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameplaySfxCache>()
            .add_observer(handle_gameplay_sfx);
    }
}

fn handle_gameplay_sfx(
    trigger: On<GameplaySfxEvent>,
    mut cache: ResMut<GameplaySfxCache>,
    mut commands: Commands,
) {
    let ev = *trigger.event();
    let cache = &mut *cache;
    match ev {
        GameplaySfxEvent::BucketFill { position, viscous } => {
            if let Some(sound) = pick_handle(&mut cache.rng_state, &cache.bucket_fill) {
                let speed = if viscous {
                    0.74 + cache.next_f32() * 0.10
                } else {
                    0.94 + cache.next_f32() * 0.14
                };
                commands.trigger(
                    PlaySpatialSfxEvent::new(sound, position, 0.85, 22.0).with_speed(speed),
                );
            }
        }
        GameplaySfxEvent::BucketEmpty { position, viscous } => {
            if let Some(sound) = pick_handle(&mut cache.rng_state, &cache.bucket_empty) {
                let speed = if viscous {
                    0.74 + cache.next_f32() * 0.10
                } else {
                    0.94 + cache.next_f32() * 0.14
                };
                commands.trigger(
                    PlaySpatialSfxEvent::new(sound, position, 0.85, 22.0).with_speed(speed),
                );
            }
        }
        GameplaySfxEvent::ItemDrop => {
            if let Some(sound) = pick_handle(&mut cache.rng_state, &cache.item_drop) {
                let speed = 0.94 + cache.next_f32() * 0.14;
                commands.trigger(PlaySfxEvent::new(sound, 0.62).with_speed(speed));
            }
        }
        GameplaySfxEvent::ItemPickup => {
            if let Some(sound) = pick_handle(&mut cache.rng_state, &cache.item_pickup) {
                let speed = 0.96 + cache.next_f32() * 0.18;
                commands.trigger(PlaySfxEvent::new(sound, 0.58).with_speed(speed));
            }
        }
        GameplaySfxEvent::EatTick => {
            if let Some(sound) = pick_handle(&mut cache.rng_state, &cache.eat) {
                let speed = 0.92 + cache.next_f32() * 0.18;
                commands.trigger(PlaySfxEvent::new(sound, 0.60).with_speed(speed));
            }
        }
        GameplaySfxEvent::EatFinish => {
            if let Some(sound) = pick_handle(&mut cache.rng_state, &cache.eat) {
                let speed = 0.88 + cache.next_f32() * 0.12;
                commands.trigger(PlaySfxEvent::new(sound, 0.78).with_speed(speed));
            }
        }
        GameplaySfxEvent::DrinkTick => {
            if let Some(sound) = pick_handle(&mut cache.rng_state, &cache.drink) {
                let speed = 0.94 + cache.next_f32() * 0.14;
                commands.trigger(PlaySfxEvent::new(sound, 0.58).with_speed(speed));
            }
        }
        GameplaySfxEvent::DrinkFinish => {
            if let Some(sound) = pick_handle(&mut cache.rng_state, &cache.drink) {
                let speed = 0.92 + cache.next_f32() * 0.12;
                commands.trigger(PlaySfxEvent::new(sound, 0.72).with_speed(speed));
            }
        }
        GameplaySfxEvent::XpOrb => {
            if let Some(sound) = pick_handle(&mut cache.rng_state, &cache.xp_orb) {
                let speed = 0.92 + cache.next_f32() * 0.23;
                commands.trigger(PlaySfxEvent::new(sound, 0.65).with_speed(speed));
            }
        }
        GameplaySfxEvent::LevelUp => {
            if let Some(sound) = pick_handle(&mut cache.rng_state, &cache.level_up) {
                commands.trigger(PlaySfxEvent::new(sound, 0.85));
            }
        }
        GameplaySfxEvent::BoneMeal { position, style } => {
            let (list, vol) = match style {
                BoneMealSfxStyle::Flora => (&cache.bonemeal_flora, 0.72),
                BoneMealSfxStyle::BigGrowth => (&cache.bonemeal_big, 0.84),
                BoneMealSfxStyle::Aquatic => (&cache.bonemeal_aquatic, 0.76),
            };
            if let Some(sound) = pick_handle(&mut cache.rng_state, list) {
                let speed = 0.94 + cache.next_f32() * 0.14;
                commands.trigger(
                    PlaySpatialSfxEvent::new(sound, position, vol, 24.0).with_speed(speed),
                );
            }
        }
        GameplaySfxEvent::ArmorEquip(mat) => {
            let list = match mat {
                ArmorAudioMaterial::Leather => &cache.armor_leather,
                ArmorAudioMaterial::Chain => &cache.armor_chain,
                ArmorAudioMaterial::Copper => &cache.armor_copper,
                ArmorAudioMaterial::Iron => &cache.armor_iron,
                ArmorAudioMaterial::Gold => &cache.armor_gold,
                ArmorAudioMaterial::Diamond => &cache.armor_diamond,
                ArmorAudioMaterial::Tungsten => &cache.armor_tungsten,
            };
            if let Some(sound) = pick_handle(&mut cache.rng_state, list) {
                let speed = 0.95 + cache.next_f32() * 0.10;
                commands.trigger(PlaySfxEvent::new(sound, 0.78).with_speed(speed));
            }
        }
    }
}
