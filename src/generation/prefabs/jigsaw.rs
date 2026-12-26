use std::collections::VecDeque;
use std::sync::Arc;

use bevy::prelude::IVec3;

use super::format::PrefabData;
use super::registry::PrefabRegistry;
use super::stamper::stamp_prefab_into_chunk;
use super::transform::{PaletteSwap, rotate_offset_cw};
use crate::world::BlockShape;

/// Socket direction vector matching `PrefabSocket` `orient % 6`:
/// `0 = +Z`, `1 = -Z`, `2 = +X`, `3 = -X`, `4 = +Y`, `5 = -Y`.
#[inline]
pub fn socket_dir_vec(dir: u8) -> IVec3 {
    match dir % 6 {
        0 => IVec3::Z,
        1 => IVec3::NEG_Z,
        2 => IVec3::X,
        3 => IVec3::NEG_X,
        4 => IVec3::Y,
        _ => IVec3::NEG_Y,
    }
}

/// Returns the opposite socket direction facing back toward a connecting socket.
#[inline]
pub fn opposite_socket_dir(dir: u8) -> u8 {
    match dir % 6 {
        0 => 1,
        1 => 0,
        2 => 3,
        3 => 2,
        4 => 5,
        _ => 4,
    }
}

/// Rotates a socket direction clockwise around +Y by `rot_steps * 90°`.
/// Matches `rotate_offset_cw`: `0 (+Z) -> 3 (-X) -> 1 (-Z) -> 2 (+X) -> 0 (+Z)`.
#[inline]
pub fn rotate_socket_dir_cw(dir: u8, rot_steps: u8) -> u8 {
    let mut d = dir % 6;
    for _ in 0..(rot_steps & 3) {
        d = match d {
            0 => 3,
            3 => 1,
            1 => 2,
            2 => 0,
            other => other,
        };
    }
    d
}

/// Solves the CW 90° rotation step needed so a child's local socket faces opposite `parent_dir_world`.
pub fn solve_socket_rotation(parent_dir_world: u8, child_dir_local: u8) -> Option<u8> {
    let target = opposite_socket_dir(parent_dir_world);
    (0..4u8).find(|&rot| rotate_socket_dir_cw(child_dir_local, rot) == target)
}

/// Computes world-space inclusive AABB `(min, max)` of a prefab's blocks at `anchor` rotated by `rot_steps`.
pub fn rotated_prefab_bounds(prefab: &PrefabData, anchor: IVec3, rot_steps: u8) -> (IVec3, IVec3) {
    if prefab.blocks.is_empty() {
        return (anchor, anchor);
    }
    let mut bmin = IVec3::splat(i32::MAX);
    let mut bmax = IVec3::splat(i32::MIN);
    for b in &prefab.blocks {
        let (rdx, rdz) = rotate_offset_cw(b.dx, b.dz, rot_steps);
        let p = IVec3::new(
            anchor.x + rdx as i32,
            anchor.y + b.dy as i32,
            anchor.z + rdz as i32,
        );
        bmin = bmin.min(p);
        bmax = bmax.max(p);
    }
    (bmin, bmax)
}

#[derive(Debug, Clone)]
pub struct JigsawPiece {
    pub prefab: Arc<PrefabData>,
    pub anchor: IVec3,
    pub rot_steps: u8,
    pub bounds_min: IVec3,
    pub bounds_max: IVec3,
}

#[derive(Debug, Clone)]
struct OpenSocket {
    pos: IVec3,
    dir: u8,
    tag: String,
    depth: u8,
}

#[inline]
fn aabb_overlaps(a_min: IVec3, a_max: IVec3, b_min: IVec3, b_max: IVec3) -> bool {
    a_min.x <= b_max.x
        && a_max.x >= b_min.x
        && a_min.y <= b_max.y
        && a_max.y >= b_min.y
        && a_min.z <= b_max.z
        && a_max.z >= b_min.z
}

#[inline]
fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

fn candidate_hash(seed: u64, piece_count: usize, pos: IVec3, id: &str, socket_idx: usize) -> u64 {
    let mut h = seed ^ ((piece_count as u64).wrapping_mul(0x517C_C1B7_2722_0A95));
    h ^= (pos.x as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= (pos.y as i64 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= (pos.z as i64 as u64).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= socket_idx as u64;
    for byte in id.bytes() {
        h = splitmix64(h ^ byte as u64);
    }
    splitmix64(h)
}

/// Recursively assembles a multi-piece structure by matching `PrefabSocket` tags and directions.
pub fn assemble_jigsaw_structure(
    registry: &PrefabRegistry,
    root_prefab: Arc<PrefabData>,
    root_anchor: IVec3,
    root_rot_steps: u8,
    seed: u64,
    max_depth: u8,
    max_pieces: usize,
) -> Vec<JigsawPiece> {
    if max_pieces == 0 {
        return Vec::new();
    }

    let root_rot = root_rot_steps & 3;
    let (root_min, root_max) = rotated_prefab_bounds(&root_prefab, root_anchor, root_rot);
    let mut pieces = vec![JigsawPiece {
        prefab: root_prefab.clone(),
        anchor: root_anchor,
        rot_steps: root_rot,
        bounds_min: root_min,
        bounds_max: root_max,
    }];

    let mut queue = VecDeque::new();
    for s in &root_prefab.sockets {
        let (rdx, rdz) = rotate_offset_cw(s.x, s.z, root_rot);
        queue.push_back(OpenSocket {
            pos: IVec3::new(
                root_anchor.x + rdx as i32,
                root_anchor.y + s.y as i32,
                root_anchor.z + rdz as i32,
            ),
            dir: rotate_socket_dir_cw(s.dir, root_rot),
            tag: s.tag.clone(),
            depth: 0,
        });
    }

    while let Some(open) = queue.pop_front() {
        if pieces.len() >= max_pieces {
            break;
        }
        if open.depth >= max_depth {
            continue;
        }

        let matching = registry.prefabs_with_socket_tag(&open.tag);
        let mut candidates: Vec<(u64, Arc<PrefabData>, usize, u8)> = Vec::new();
        for cand in matching {
            for (s_idx, cs) in cand.sockets.iter().enumerate() {
                if cs.tag != open.tag {
                    continue;
                }
                if let Some(rot) = solve_socket_rotation(open.dir, cs.dir) {
                    let h = candidate_hash(seed, pieces.len(), open.pos, &cand.id, s_idx);
                    candidates.push((h, cand.clone(), s_idx, rot));
                }
            }
        }
        candidates.sort_by_key(|c| (c.0, c.2));

        let parent_step = socket_dir_vec(open.dir);
        for (_, cand, matched_idx, rot) in candidates {
            let cs = &cand.sockets[matched_idx];
            let (cdx, cdz) = rotate_offset_cw(cs.x, cs.z, rot);
            let child_socket_rot_offset = IVec3::new(cdx as i32, cs.y as i32, cdz as i32);
            let child_anchor = open.pos + parent_step - child_socket_rot_offset;
            let (bmin, bmax) = rotated_prefab_bounds(&cand, child_anchor, rot);

            if pieces
                .iter()
                .any(|p| aabb_overlaps(p.bounds_min, p.bounds_max, bmin, bmax))
            {
                continue;
            }

            for (i, s) in cand.sockets.iter().enumerate() {
                if i == matched_idx {
                    continue;
                }
                let (rdx, rdz) = rotate_offset_cw(s.x, s.z, rot);
                queue.push_back(OpenSocket {
                    pos: IVec3::new(
                        child_anchor.x + rdx as i32,
                        child_anchor.y + s.y as i32,
                        child_anchor.z + rdz as i32,
                    ),
                    dir: rotate_socket_dir_cw(s.dir, rot),
                    tag: s.tag.clone(),
                    depth: open.depth + 1,
                });
            }

            pieces.push(JigsawPiece {
                prefab: cand,
                anchor: child_anchor,
                rot_steps: rot,
                bounds_min: bmin,
                bounds_max: bmax,
            });
            break;
        }
    }

    pieces
}

/// Stamps every piece of an assembled jigsaw structure into the target chunk buffer.
pub fn stamp_assembled_structure_into_chunk(
    voxels: &mut [crate::world::Voxel],
    chunk_shapes: &mut Vec<(usize, BlockShape, u8)>,
    chunk_origin: IVec3,
    pieces: &[JigsawPiece],
    swap: &PaletteSwap,
    terrain_height_at: impl Fn(i32, i32) -> i32,
) -> bool {
    let mut wrote_any = false;
    for piece in pieces {
        if stamp_prefab_into_chunk(
            voxels,
            chunk_shapes,
            chunk_origin,
            &piece.prefab,
            piece.anchor,
            piece.rot_steps,
            swap,
            &terrain_height_at,
        ) {
            wrote_any = true;
        }
    }
    wrote_any
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generation::prefabs::format::{
        AirMode, FoundationMode, PrefabBlock, PrefabRotation, PrefabSocketEntry,
    };
    use crate::world::{CHUNK_SIZE, Voxel};

    fn make_prefab(
        id: &str,
        blocks: Vec<(i16, i16, i16, Voxel)>,
        sockets: Vec<(i16, i16, i16, u8, &str)>,
    ) -> Arc<PrefabData> {
        let mut p = PrefabData {
            id: id.to_string(),
            category: "structure".to_string(),
            family: "test".to_string(),
            size: [4, 4, 4],
            origin: [0, 0, 0],
            weight: 1.0,
            rotation: PrefabRotation::Any90,
            air_mode: AirMode::Ignore,
            foundation: FoundationMode::None,
            palette_binding: None,
            lod: None,
            sockets: sockets
                .into_iter()
                .map(|(x, y, z, dir, tag)| PrefabSocketEntry {
                    x,
                    y,
                    z,
                    dir,
                    tag: tag.to_string(),
                })
                .collect(),
            markers: Vec::new(),
            blocks: blocks
                .into_iter()
                .map(|(dx, dy, dz, voxel)| PrefabBlock {
                    dx,
                    dy,
                    dz,
                    voxel,
                    shape: BlockShape::Full,
                    orient: 0,
                })
                .collect(),
            min_offset: IVec3::ZERO,
            max_offset: IVec3::ZERO,
        };
        p.recompute_bounds();
        Arc::new(p)
    }

    #[test]
    fn test_socket_rotation_and_alignment() {
        let root = make_prefab(
            "root",
            vec![(0, 0, 0, Voxel::Andesite), (1, 0, 0, Voxel::Andesite)],
            vec![(1, 0, 0, 2, "door")], // +X
        );
        let child = make_prefab(
            "child",
            vec![(0, 0, 0, Voxel::Limestone), (0, 0, -1, Voxel::Limestone)],
            vec![(0, 0, 0, 0, "door")], // +Z -> rot 1 faces -X
        );
        assert_eq!(solve_socket_rotation(2, 0), Some(1));

        let reg = PrefabRegistry::from_prefabs(vec![child]);
        let pieces = assemble_jigsaw_structure(&reg, root, IVec3::ZERO, 0, 42, 1, 4);
        assert_eq!(pieces.len(), 2);
        let cp = &pieces[1];
        assert_eq!(cp.rot_steps, 1);
        assert_eq!(cp.anchor, IVec3::new(2, 0, 0));
        assert!(!aabb_overlaps(
            pieces[0].bounds_min,
            pieces[0].bounds_max,
            cp.bounds_min,
            cp.bounds_max
        ));
    }

    #[test]
    fn test_jigsaw_collision_rejection() {
        let root = make_prefab(
            "root",
            vec![
                (0, 0, 0, Voxel::Andesite),
                (1, 0, 0, Voxel::Andesite),
                (2, 0, 0, Voxel::Andesite),
            ],
            vec![(1, 0, 0, 2, "hall")],
        );
        // Socket at +X points into root's own (2, 0, 0) block, so every child collides
        let colliding = make_prefab(
            "bad_child",
            vec![(0, 0, 0, Voxel::Limestone)],
            vec![(0, 0, 0, 3, "hall")],
        );
        let reg = PrefabRegistry::from_prefabs(vec![colliding]);
        let pieces = assemble_jigsaw_structure(&reg, root, IVec3::ZERO, 0, 7, 2, 4);
        assert_eq!(pieces.len(), 1);
    }

    #[test]
    fn test_jigsaw_multi_depth_and_chunk_stamp() {
        let root = make_prefab(
            "seg0",
            vec![(0, 0, 0, Voxel::Andesite)],
            vec![(0, 0, 0, 2, "link")], // +X
        );
        let corridor = make_prefab(
            "seg1",
            vec![(0, 0, 0, Voxel::Limestone)],
            vec![
                (0, 0, 0, 3, "link"), // -X
                (0, 0, 0, 2, "link"), // +X
            ],
        );
        let reg = PrefabRegistry::from_prefabs(vec![corridor]);
        let pieces = assemble_jigsaw_structure(&reg, root, IVec3::new(2, 2, 2), 0, 99, 2, 3);
        assert_eq!(pieces.len(), 3);

        let mut voxels = vec![Voxel::Air; CHUNK_SIZE * CHUNK_SIZE * CHUNK_SIZE];
        let mut shapes = Vec::new();
        let wrote = stamp_assembled_structure_into_chunk(
            &mut voxels,
            &mut shapes,
            IVec3::ZERO,
            &pieces,
            &PaletteSwap::none(),
            |_, _| 0,
        );
        assert!(wrote);
        let idx = |x: usize, y: usize, z: usize| x + z * CHUNK_SIZE + y * CHUNK_SIZE * CHUNK_SIZE;
        assert_eq!(voxels[idx(2, 2, 2)], Voxel::Andesite);
        assert_eq!(voxels[idx(3, 2, 2)], Voxel::Limestone);
        assert_eq!(voxels[idx(4, 2, 2)], Voxel::Limestone);
    }
}
