use bevy::{
    gizmos::config::{DefaultGizmoConfigGroup, GizmoConfigStore},
    prelude::*,
};

use crate::{
    meshing::ChunkMeshRegistry,
    player::PlayerCamera,
    world::{CHUNK_WORLD_SIZE, VoxelWorld},
};

const DEBUG_RENDER_DISTANCE: f32 = 96.0;

#[derive(Resource, Default)]
pub struct VoxelDebugSettings {
    pub enabled: bool,
}

pub struct VoxelDebugPlugin;

impl Plugin for VoxelDebugPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<VoxelDebugSettings>()
            .add_systems(Startup, configure_gizmos)
            .add_systems(Update, (toggle_debug, draw_chunk_outlines));
    }
}

fn configure_gizmos(mut config_store: ResMut<GizmoConfigStore>) {
    let (config, _) = config_store.config_mut::<DefaultGizmoConfigGroup>();

    config.line.width = 1.5;
    config.depth_bias = -0.0001;
}

fn toggle_debug(
    keyboard: Res<ButtonInput<KeyCode>>,
    controls: Option<Res<crate::core::ControlSettings>>,
    menu_state: Option<Res<State<crate::menu::MenuState>>>,
    world_session: Option<Res<crate::world::WorldSession>>,
    mut settings: ResMut<VoxelDebugSettings>,
) {
    if !world_session.as_ref().is_some_and(|s| s.is_active)
        || menu_state
            .as_ref()
            .is_some_and(|s| *s.get() != crate::menu::MenuState::None)
    {
        return;
    }
    let f2_rebound = controls.as_ref().is_some_and(|c| {
        c.bindings
            .values()
            .any(|b| *b == crate::core::InputBinding::Key(KeyCode::F2))
    });
    if !f2_rebound && keyboard.just_pressed(KeyCode::F2) {
        settings.enabled = !settings.enabled;

        info!(
            "Chunk debug: {}",
            if settings.enabled {
                "enabled"
            } else {
                "disabled"
            }
        );
    }
}

fn draw_chunk_outlines(
    settings: Res<VoxelDebugSettings>,
    registry: Res<ChunkMeshRegistry>,
    camera: Single<&GlobalTransform, (With<Camera3d>, With<PlayerCamera>)>,
    mob_query: Query<(&Transform, &crate::entities::MobPhysics), With<crate::entities::Mob>>,
    mut gizmos: Gizmos,
) {
    if !settings.enabled {
        return;
    }

    let camera_position = camera.translation();
    let chunk_color = Color::srgba(0.1, 0.75, 1.0, 0.9);
    let max_dist_sq = DEBUG_RENDER_DISTANCE * DEBUG_RENDER_DISTANCE;

    for &coordinate in registry.iter_coordinates() {
        let chunk_origin = VoxelWorld::chunk_translation(coordinate);
        let chunk_center = chunk_origin + Vec3::splat(CHUNK_WORLD_SIZE * 0.5);

        if camera_position.distance_squared(chunk_center) > max_dist_sq {
            continue;
        }

        gizmos.cube(
            Transform::from_translation(chunk_center).with_scale(Vec3::splat(CHUNK_WORLD_SIZE)),
            chunk_color,
        );
    }

    let hitbox_color = Color::srgba(0.20, 1.0, 0.35, 0.95);
    let facing_color = Color::srgba(1.0, 0.85, 0.15, 0.95);
    for (mob_tf, phys) in &mob_query {
        if !phys.in_sim_range || camera_position.distance_squared(mob_tf.translation) > max_dist_sq
        {
            continue;
        }
        let size = (phys.hitbox_max - phys.hitbox_min).max(Vec3::splat(0.05));
        let local_center = (phys.hitbox_min + phys.hitbox_max) * 0.5;
        let rot = Quat::from_rotation_y(phys.facing_yaw);
        let world_center = mob_tf.translation + rot * local_center;

        gizmos.cube(
            Transform::from_translation(world_center)
                .with_rotation(rot)
                .with_scale(size),
            hitbox_color,
        );
        gizmos.line(
            world_center,
            world_center + rot * Vec3::Z * (size.z * 0.5 + 0.25),
            facing_color,
        );
    }
}
