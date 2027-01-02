use bevy::{
    camera::primitives::{Aabb, MeshAabb},
    light::NotShadowCaster,
    prelude::*,
};

use super::*;
use crate::meshing::{
    culling::{ChunkCoordinate, SubterraneanChunkMesh},
    greedy::ChunkMeshes,
};

pub fn sync_chunk_render(
    commands: &mut Commands,
    world: &VoxelWorld,
    coordinate: IVec3,
    registry: &mut ChunkMeshRegistry,
    meshes: &mut Assets<Mesh>,
    material: &ChunkMaterial,
) {
    if world.get_chunk(coordinate).is_none() {
        remove_chunk_render(commands, coordinate, registry, meshes);
        return;
    }

    let is_subterranean = world
        .get_chunk(coordinate)
        .is_some_and(Chunk::is_subterranean);
    let rebuilt = ChunkMesher::build_meshes(world, coordinate, &material.texture_registry);
    apply_chunk_mesh(
        commands,
        coordinate,
        rebuilt,
        is_subterranean,
        None,
        registry,
        meshes,
        material,
    );
}

pub fn apply_chunk_mesh(
    commands: &mut Commands,
    coordinate: IVec3,
    rebuilt: ChunkMeshes,
    is_subterranean: bool,
    culling_state: Option<&CaveCullingState>,
    registry: &mut ChunkMeshRegistry,
    meshes: &mut Assets<Mesh>,
    material: &ChunkMaterial,
) {
    let translation = VoxelWorld::chunk_translation(coordinate);
    let column = IVec2::new(coordinate.x, coordinate.z);
    let was_empty;

    let initial_visibility = if is_subterranean {
        if culling_state
            .is_none_or(|cs| !cs.is_player_underground || cs.visible_chunks.contains(&coordinate))
        {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    } else {
        Visibility::Inherited
    };

    let old_verts;
    let old_tris;
    let new_verts;
    let new_tris;

    let is_empty = {
        let entry = registry.entries.entry(coordinate).or_default();
        was_empty = entry.is_empty();
        old_verts = entry.vertex_count();
        old_tris = entry.triangle_count();
        entry.is_subterranean = is_subterranean;
        entry.visibility_mask = rebuilt.visibility_mask;

        let chunk_aabb =
            Aabb::from_min_max(Vec3::ZERO, Vec3::splat(crate::world::CHUNK_SIZE as f32));
        let no_shadows = is_subterranean
            || culling_state.is_some_and(|cs| {
                cs.last_player_chunk.x != i32::MIN
                    && ((coordinate.x - cs.last_player_chunk.x).abs() > MAX_SHADOW_CASTER_CHUNKS
                        || (coordinate.z - cs.last_player_chunk.z).abs() > MAX_SHADOW_CASTER_CHUNKS)
            });

        sync_render_part(
            commands,
            meshes,
            &mut entry.opaque,
            rebuilt.opaque,
            &material.opaque,
            translation,
            chunk_aabb,
            Some(coordinate),
            is_subterranean,
            initial_visibility,
            no_shadows,
        );

        sync_render_part(
            commands,
            meshes,
            &mut entry.transparent,
            rebuilt.transparent,
            &material.transparent,
            translation,
            chunk_aabb,
            Some(coordinate),
            is_subterranean,
            initial_visibility,
            true,
        );

        let (glass_mesh, glass_translation) = match rebuilt.glass {
            Some((mesh, centroid)) => (Some(mesh), translation + centroid),
            None => (None, translation),
        };
        sync_render_part(
            commands,
            meshes,
            &mut entry.glass,
            glass_mesh,
            &material.glass,
            glass_translation,
            chunk_aabb,
            Some(coordinate),
            is_subterranean,
            initial_visibility,
            true,
        );

        let (glass_colored_mesh, glass_colored_translation) = match rebuilt.glass_colored {
            Some((mesh, centroid)) => (Some(mesh), translation + centroid),
            None => (None, translation),
        };
        sync_render_part(
            commands,
            meshes,
            &mut entry.glass_colored,
            glass_colored_mesh,
            &material.glass,
            glass_colored_translation,
            chunk_aabb,
            Some(coordinate),
            is_subterranean,
            initial_visibility,
            true,
        );

        sync_render_part(
            commands,
            meshes,
            &mut entry.tinted_glass_shadow,
            rebuilt.tinted_glass_shadow,
            &material.tinted_glass_shadow,
            translation,
            chunk_aabb,
            Some(coordinate),
            is_subterranean,
            initial_visibility,
            no_shadows,
        );

        if let Some(grass_material) = &material.grass {
            let is_near_grass = culling_state.is_none_or(|cs| {
                cs.last_player_chunk.x == i32::MIN
                    || ((coordinate.x - cs.last_player_chunk.x).abs() <= 5
                        && (coordinate.z - cs.last_player_chunk.z).abs() <= 5)
            });
            let grass_visibility = if initial_visibility == Visibility::Inherited && is_near_grass {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            sync_render_part(
                commands,
                meshes,
                &mut entry.grass,
                rebuilt.grass,
                grass_material,
                translation,
                chunk_aabb,
                Some(coordinate),
                is_subterranean,
                grass_visibility,
                true,
            );
        } else {
            remove_render_part(commands, meshes, &mut entry.grass);
        }

        new_verts = entry.vertex_count();
        new_tris = entry.triangle_count();
        entry.is_empty()
    };

    registry.total_vertices = registry.total_vertices.saturating_sub(old_verts) + new_verts;
    registry.total_triangles = registry.total_triangles.saturating_sub(old_tris) + new_tris;

    if is_empty {
        if !was_empty {
            registry.entries.remove(&coordinate);
            if !is_subterranean && let Some(count) = registry.surface_columns.get_mut(&column) {
                *count = count.saturating_sub(1);
                if *count == 0 {
                    registry.surface_columns.remove(&column);
                }
            }
        } else {
            registry.entries.remove(&coordinate);
        }
    } else if was_empty && !is_subterranean {
        *registry.surface_columns.entry(column).or_default() += 1;
    }
}

fn sync_render_part<M: Material>(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    part: &mut Option<ChunkRenderPart>,
    rebuilt_mesh: Option<Mesh>,
    material: &Handle<M>,
    translation: Vec3,
    aabb: Aabb,
    coordinate: Option<IVec3>,
    is_subterranean: bool,
    initial_visibility: Visibility,
    no_shadows: bool,
) {
    let Some(rebuilt_mesh) = rebuilt_mesh else {
        remove_render_part(commands, meshes, part);
        return;
    };

    let vertex_count = rebuilt_mesh.count_vertices();
    let triangle_count = rebuilt_mesh
        .indices()
        .map(|indices| indices.len() / 3)
        .unwrap_or(0);

    let tight_aabb = rebuilt_mesh.get_aabb().unwrap_or(aabb);

    if let Some(existing) = part.as_mut() {
        let new_handle = meshes.add(rebuilt_mesh);
        let old_id = existing.mesh_handle.id();
        existing.mesh_handle = new_handle.clone();
        existing.vertex_count = vertex_count;
        existing.triangle_count = triangle_count;
        if let Ok(mut entity_cmds) = commands.get_entity(existing.entity) {
            entity_cmds.try_insert((
                Mesh3d(new_handle),
                Transform::from_translation(translation),
                tight_aabb,
            ));
            if no_shadows {
                entity_cmds.try_insert(NotShadowCaster);
            } else {
                entity_cmds.try_remove::<NotShadowCaster>();
            }
            entity_cmds.try_insert(initial_visibility);
        }
        meshes.remove(old_id);
        return;
    }

    remove_render_part(commands, meshes, part);

    let mesh_handle = meshes.add(rebuilt_mesh);

    let mut entity_cmds = commands.spawn((
        Mesh3d(mesh_handle.clone()),
        MeshMaterial3d(material.clone()),
        Transform::from_translation(translation),
        tight_aabb,
        initial_visibility,
    ));

    if let Some(coord) = coordinate {
        entity_cmds.insert(ChunkCoordinate(coord));
    }

    if is_subterranean {
        entity_cmds.insert(SubterraneanChunkMesh);
    }

    if no_shadows {
        entity_cmds.insert(NotShadowCaster);
    }

    let entity = entity_cmds.id();

    *part = Some(ChunkRenderPart {
        entity,
        mesh_handle,
        vertex_count,
        triangle_count,
    });
}

fn remove_render_part(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    part: &mut Option<ChunkRenderPart>,
) {
    let Some(render_part) = part.take() else {
        return;
    };

    if let Ok(mut entity_cmds) = commands.get_entity(render_part.entity) {
        entity_cmds.despawn();
    }
    meshes.remove(render_part.mesh_handle.id());
}

pub fn remove_chunk_render(
    commands: &mut Commands,
    coordinate: IVec3,
    registry: &mut ChunkMeshRegistry,
    meshes: &mut Assets<Mesh>,
) {
    let Some(mut render_data) = registry.entries.remove(&coordinate) else {
        return;
    };

    registry.total_vertices = registry
        .total_vertices
        .saturating_sub(render_data.vertex_count());
    registry.total_triangles = registry
        .total_triangles
        .saturating_sub(render_data.triangle_count());

    let column = IVec2::new(coordinate.x, coordinate.z);
    if !render_data.is_empty()
        && !render_data.is_subterranean
        && let Some(count) = registry.surface_columns.get_mut(&column)
    {
        *count = count.saturating_sub(1);
        if *count == 0 {
            registry.surface_columns.remove(&column);
        }
    }

    remove_render_part(commands, meshes, &mut render_data.opaque);
    remove_render_part(commands, meshes, &mut render_data.transparent);
    remove_render_part(commands, meshes, &mut render_data.glass);
    remove_render_part(commands, meshes, &mut render_data.glass_colored);
    remove_render_part(commands, meshes, &mut render_data.tinted_glass_shadow);
    remove_render_part(commands, meshes, &mut render_data.grass);
}

pub fn apply_lod_mesh(
    commands: &mut Commands,
    coordinate: IVec2,
    lod: crate::meshing::lod::ChunkLod,
    mod_revision: u64,
    rebuilt: ChunkMeshes,
    registry: &mut LodMeshRegistry,
    meshes: &mut Assets<Mesh>,
    material: &ChunkMaterial,
) {
    let translation = Vec3::new(
        coordinate.x as f32 * crate::world::CHUNK_SIZE as f32,
        0.0,
        coordinate.y as f32 * crate::world::CHUNK_SIZE as f32,
    );

    let old_verts;
    let old_tris;
    let new_verts;
    let new_tris;

    let is_empty = {
        let entry = registry.entries.entry(coordinate).or_default();
        old_verts = entry.vertex_count();
        old_tris = entry.triangle_count();

        let region_size = lod.world_size();
        let lod_aabb = Aabb::from_min_max(
            Vec3::new(0.0, -256.0, 0.0),
            Vec3::new(region_size, 256.0, region_size),
        );

        sync_render_part(
            commands,
            meshes,
            &mut entry.opaque,
            rebuilt.opaque,
            &material.lod_opaque,
            translation,
            lod_aabb,
            None,
            false,
            Visibility::Inherited,
            true,
        );

        sync_render_part(
            commands,
            meshes,
            &mut entry.transparent,
            rebuilt.transparent,
            &material.transparent,
            translation,
            lod_aabb,
            None,
            false,
            Visibility::Inherited,
            true,
        );

        new_verts = entry.vertex_count();
        new_tris = entry.triangle_count();
        entry.is_empty()
    };

    registry.total_vertices = registry.total_vertices.saturating_sub(old_verts) + new_verts;
    registry.total_triangles = registry.total_triangles.saturating_sub(old_tris) + new_tris;

    if is_empty {
        registry.entries.remove(&coordinate);
        registry.lods.remove(&coordinate);
        registry.mod_revisions.remove(&coordinate);
    } else {
        registry.lods.insert(coordinate, lod);
        registry.mod_revisions.insert(coordinate, mod_revision);
    }
}

pub fn remove_lod_render(
    commands: &mut Commands,
    coordinate: IVec2,
    registry: &mut LodMeshRegistry,
    meshes: &mut Assets<Mesh>,
) {
    registry.lods.remove(&coordinate);
    registry.mod_revisions.remove(&coordinate);
    let Some(mut render_data) = registry.entries.remove(&coordinate) else {
        return;
    };

    registry.total_vertices = registry
        .total_vertices
        .saturating_sub(render_data.vertex_count());
    registry.total_triangles = registry
        .total_triangles
        .saturating_sub(render_data.triangle_count());

    remove_render_part(commands, meshes, &mut render_data.opaque);
    remove_render_part(commands, meshes, &mut render_data.transparent);
}
