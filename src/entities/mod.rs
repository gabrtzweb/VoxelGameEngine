pub mod ai;
pub mod combat;
#[cfg(feature = "dev-tools")]
pub mod inspector;
pub mod physics;
pub mod rig;
pub mod skin;
pub mod spawner;
pub mod species;

use bevy::prelude::*;

pub use ai::MobDebugSettings;
pub use combat::{TargetedMob, TargetedMobInfo};
pub use physics::{Mob, MobPhysics};
pub use rig::spawn_mob_entity;
pub use skin::MobMaterialCache;
pub use spawner::SpawnMobItemEvent;
pub use species::{AnimalKind, EnemyFamily, EnemySubrace, MobDisposition, MobKind};

pub struct EntitiesPlugin;

impl Plugin for EntitiesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MobDebugSettings>()
            .init_resource::<MobMaterialCache>()
            .init_resource::<TargetedMob>()
            .init_resource::<spawner::MobSpawnerState>()
            .add_observer(spawner::handle_spawn_mob_item)
            .add_systems(Startup, skin::preload_mob_assets_startup)
            .add_systems(
                Startup,
                skin::sync_mob_spawner_icons
                    .after(crate::gameplay::setup_block_icons)
                    .after(skin::preload_mob_assets_startup),
            )
            .add_systems(
                Update,
                combat::update_targeted_mob
                    .in_set(crate::gameplay::TargetingSet::UpdateTarget)
                    .run_if(|s: Option<Res<crate::world::WorldSession>>| {
                        s.is_some_and(|s| s.is_active)
                    }),
            )
            .add_systems(
                Update,
                (
                    physics::sync_mob_simulation_distance,
                    spawner::update_natural_mob_spawner,
                    ai::update_mob_ai,
                    physics::step_mob_physics,
                    rig::animate_mob_rigs,
                    combat::handle_player_mob_interaction,
                    combat::update_mob_hit_particles,
                    combat::discover_nearby_mobs_in_journal,
                )
                    .chain()
                    .after(crate::gameplay::TargetingSet::UpdateTarget)
                    .run_if(|s: Option<Res<crate::world::WorldSession>>| {
                        s.is_some_and(|s| s.is_active)
                    }),
            );
        #[cfg(feature = "dev-tools")]
        inspector::register_entities_inspector(app);
    }
}
