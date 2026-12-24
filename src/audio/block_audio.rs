use crate::{
    audio::{PlaySpatialSfxEvent, material::SoundMaterial},
    gameplay::feedback::{BlockBreakEvent, BlockHitEvent, BlockPlaceEvent},
};
use bevy::{platform::collections::HashMap, prelude::*};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum BlockSoundKind {
    Break,
    Place,
    Hit,
}

#[derive(Resource, Default)]
struct BlockSoundCache {
    handles: HashMap<(SoundMaterial, BlockSoundKind), Vec<Handle<AudioSource>>>,
    rng_state: u64,
}

impl BlockSoundCache {
    fn next_float(&mut self) -> f32 {
        if self.rng_state == 0 {
            self.rng_state = 0x5851_F42D_4C95_7F2D;
        }
        crate::core::FastRng::step_f32(&mut self.rng_state)
    }

    fn get_or_load(
        &mut self,
        material: SoundMaterial,
        kind: BlockSoundKind,
        asset_server: &AssetServer,
    ) -> Option<Handle<AudioSource>> {
        self.handles.entry((material, kind)).or_insert_with(|| {
            let paths = match kind {
                BlockSoundKind::Break => material.break_sounds(),
                BlockSoundKind::Place => material.place_sounds(),
                BlockSoundKind::Hit => material.hit_sounds(),
            };
            paths.iter().map(|p| asset_server.load(*p)).collect()
        });

        let rand = self.next_float();
        let list = self.handles.get(&(material, kind))?;
        if list.is_empty() {
            None
        } else {
            let idx = (rand * list.len() as f32) as usize % list.len();
            Some(list[idx].clone())
        }
    }
}

pub struct BlockAudioPlugin;

impl Plugin for BlockAudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BlockSoundCache>()
            .add_observer(handle_block_break_audio)
            .add_observer(handle_block_place_audio)
            .add_observer(handle_block_hit_audio);
    }
}

fn handle_block_break_audio(
    event: On<BlockBreakEvent>,
    asset_server: Res<AssetServer>,
    mut cache: ResMut<BlockSoundCache>,
    mut commands: Commands,
) {
    let voxel = event.voxel;
    if voxel.is_empty() || voxel.is_fluid() {
        return;
    }

    let material = SoundMaterial::from_voxel(voxel);
    let rand_val = cache.next_float();
    let sound_opt = cache.get_or_load(material, BlockSoundKind::Break, &asset_server);

    let Some(sound) = sound_opt else {
        return;
    };

    let world_pos = event.position.as_vec3() + Vec3::splat(0.5);
    // Subtle pitch variation between 0.94 and 1.06 scaled by material timbre
    let speed = (0.94 + rand_val * 0.12) * material.pitch_multiplier();

    commands.trigger(PlaySpatialSfxEvent::new(sound, world_pos, 0.82, 28.0).with_speed(speed));
}

fn handle_block_place_audio(
    event: On<BlockPlaceEvent>,
    asset_server: Res<AssetServer>,
    mut cache: ResMut<BlockSoundCache>,
    mut commands: Commands,
) {
    let voxel = event.voxel;
    if voxel.is_empty() || voxel.is_fluid() {
        return;
    }

    let material = SoundMaterial::from_voxel(voxel);
    let rand_val = cache.next_float();
    let sound_opt = cache.get_or_load(material, BlockSoundKind::Place, &asset_server);

    let Some(sound) = sound_opt else {
        return;
    };

    let world_pos = event.position.as_vec3() + Vec3::splat(0.5);
    let speed = (0.94 + rand_val * 0.12) * material.pitch_multiplier();

    commands.trigger(PlaySpatialSfxEvent::new(sound, world_pos, 0.78, 24.0).with_speed(speed));
}

fn handle_block_hit_audio(
    event: On<BlockHitEvent>,
    time: Res<Time<Real>>,
    asset_server: Res<AssetServer>,
    mut cache: ResMut<BlockSoundCache>,
    mut last_hit_time: Local<Option<f64>>,
    mut commands: Commands,
) {
    let voxel = event.voxel;
    if voxel.is_empty() || voxel.is_fluid() {
        return;
    }

    let now = time.elapsed_secs_f64();
    if let Some(prev) = *last_hit_time
        && now - prev < 0.18
    {
        return;
    }
    *last_hit_time = Some(now);

    let material = SoundMaterial::from_voxel(voxel);
    let rand_val = cache.next_float();
    let Some(sound) = cache.get_or_load(material, BlockSoundKind::Hit, &asset_server) else {
        return;
    };

    let world_pos = event.position.as_vec3() + Vec3::splat(0.5);
    let speed = (0.92 + rand_val * 0.16) * material.pitch_multiplier();

    commands.trigger(PlaySpatialSfxEvent::new(sound, world_pos, 0.62, 22.0).with_speed(speed));
}
