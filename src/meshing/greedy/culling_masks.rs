use super::*;
use crate::world::{BlockShape, CHUNK_SIZE, Chunk, Voxel};

pub fn should_render_face(voxel: Voxel, neighbor: Voxel) -> bool {
    if voxel.is_fluid() {
        if neighbor.is_marine_flora()
            || neighbor.is_coral_plant()
            || neighbor.is_coral_fan()
            || neighbor.is_shelf_coral_const()
            || neighbor.is_fan_worm_const()
            || matches!(
                neighbor,
                Voxel::AquaSeaShells
                    | Voxel::AquaDeadAlgae
                    | Voxel::AquaBarnacles
                    | Voxel::AquaSeaUrchin
                    | Voxel::AquaSeaPickle
                    | Voxel::AquaGiantClam
                    | Voxel::AquaAlgae
                    | Voxel::CypressKnee
            )
            || neighbor.is_rubble()
            || neighbor.is_pebble()
        {
            return false;
        }
        return neighbor.is_empty()
            || neighbor == Voxel::Occupied
            || (neighbor.is_fluid()
                && neighbor != voxel
                && !(voxel.is_water() && neighbor.is_water()))
            || (!neighbor.is_fluid() && (neighbor.is_transparent() || neighbor.is_leaves()));
    }

    if voxel.is_transparent() {
        return neighbor.is_empty()
            || neighbor == Voxel::Occupied
            || neighbor.is_fluid()
            || neighbor.is_leaves()
            || (neighbor.is_transparent() && neighbor != voxel);
    }

    if voxel.is_leaves() {
        // Leaves cull against solid opaque blocks (trunks, branches, dirt, stone)
        // but render against air, water, and adjacent leaves for dense volumetric foliage.
        return !neighbor.is_solid_opaque();
    }

    // Solid opaque blocks render against air, transparent fluids, leaves, transparent blocks, occupied cells, or custom mesh blocks.
    // Solid opaque blocks render against air, non-solid blocks, AND all fluids (including opaque fluids
    // like Lava/Tar/Blood) because Smooth Flow lowers fluid surfaces by 0.10m, exposing the upper rim of adjacent walls.
    neighbor.is_empty()
        || !neighbor.is_solid_opaque()
        || neighbor.has_custom_mesh()
        || neighbor.is_transparent()
        || neighbor.is_leaves()
        || neighbor.is_fluid_transparent()
        || neighbor == Voxel::Occupied
        || matches!(
            neighbor,
            Voxel::LampWarm
                | Voxel::LampCold
                | Voxel::LampBlue
                | Voxel::LampGreen
                | Voxel::LampRed
        )
}

pub fn greedy_merge_mask(
    mask: &mut [Option<FaceKey>; MASK_SIZE],
    direction: FaceDirection,
    slice: usize,
    opaque_buffers: &mut MeshBuffers,
    transparent_buffers: &mut MeshBuffers,
) {
    let mut populated = [0u16; CHUNK_SIZE];
    for v in 0..CHUNK_SIZE {
        let mut row_bits = 0u16;
        for u in 0..CHUNK_SIZE {
            if mask[mask_index(u, v)].is_some() {
                row_bits |= 1 << u;
            }
        }
        populated[v] = row_bits;
    }

    for v in 0..CHUNK_SIZE {
        while populated[v] != 0 {
            let u = populated[v].trailing_zeros() as usize;

            let index = mask_index(u, v);
            let Some(key) = mask[index] else {
                populated[v] &= !(1 << u);
                continue;
            };

            let (width, height) = if key.is_isolated_voxel {
                (1, 1)
            } else {
                let mut width = 1;

                while u + width < CHUNK_SIZE {
                    let candidate = mask[mask_index(u + width, v)];

                    if candidate.is_some_and(|c| c.matches(key)) {
                        width += 1;
                    } else {
                        break;
                    }
                }

                let mut height = 1;

                'rows: while v + height < CHUNK_SIZE {
                    for du in 0..width {
                        let candidate = mask[mask_index(u + du, v + height)];

                        if !candidate.is_some_and(|c| c.matches(key)) {
                            break 'rows;
                        }
                    }

                    height += 1;
                }

                (width, height)
            };

            let width_mask = if width >= 16 {
                0xFFFFu16
            } else {
                ((1u16 << width) - 1) << u
            };
            let clear_mask = !width_mask;

            for dv in 0..height {
                populated[v + dv] &= clear_mask;
                for du in 0..width {
                    mask[mask_index(u + du, v + dv)] = None;
                }
            }

            let target_buffers = if key.voxel.is_transparent() || key.voxel.is_fluid() {
                &mut *transparent_buffers
            } else {
                &mut *opaque_buffers
            };

            target_buffers.push_quad(direction, key, slice, u, v, width, height);
        }
    }
}

pub fn mask_index(u: usize, v: usize) -> usize {
    u + v * CHUNK_SIZE
}

pub fn mask_to_voxel(direction: FaceDirection, slice: usize, u: usize, v: usize) -> IVec3 {
    match direction {
        FaceDirection::PositiveX | FaceDirection::NegativeX => {
            IVec3::new(slice as i32, v as i32, u as i32)
        }
        FaceDirection::PositiveY | FaceDirection::NegativeY => {
            IVec3::new(u as i32, slice as i32, v as i32)
        }
        FaceDirection::PositiveZ | FaceDirection::NegativeZ => {
            IVec3::new(u as i32, v as i32, slice as i32)
        }
    }
}

pub fn quad_vertices(
    direction: FaceDirection,
    slice: usize,
    u: usize,
    v: usize,
    width: usize,
    height: usize,
) -> [[f32; 3]; 4] {
    let slice = slice as f32;
    let u0 = u as f32;
    let u1 = (u + width) as f32;
    let v0 = v as f32;
    let v1 = (v + height) as f32;

    match direction {
        FaceDirection::PositiveX => {
            let x = slice + 1.0;
            [[x, v0, u0], [x, v1, u0], [x, v1, u1], [x, v0, u1]]
        }
        FaceDirection::NegativeX => {
            let x = slice;
            [[x, v0, u1], [x, v1, u1], [x, v1, u0], [x, v0, u0]]
        }
        FaceDirection::PositiveY => {
            let y = slice + 1.0;
            [[u0, y, v0], [u0, y, v1], [u1, y, v1], [u1, y, v0]]
        }
        FaceDirection::NegativeY => {
            let y = slice;
            [[u0, y, v1], [u0, y, v0], [u1, y, v0], [u1, y, v1]]
        }
        FaceDirection::PositiveZ => {
            let z = slice + 1.0;
            [[u1, v0, z], [u1, v1, z], [u0, v1, z], [u0, v0, z]]
        }
        FaceDirection::NegativeZ => {
            let z = slice;
            [[u0, v0, z], [u0, v1, z], [u1, v1, z], [u1, v0, z]]
        }
    }
}

pub fn face_uv_to_voxel(face: usize, u: usize, v: usize) -> (usize, usize, usize) {
    match face {
        0 => (0, v, u),              // NegativeX: x=0, y=v, z=u
        1 => (CHUNK_SIZE - 1, v, u), // PositiveX: x=15, y=v, z=u
        2 => (u, 0, v),              // NegativeY: x=u, y=0, z=v
        3 => (u, CHUNK_SIZE - 1, v), // PositiveY: x=u, y=15, z=v
        4 => (u, v, 0),              // NegativeZ: x=u, y=v, z=0
        _ => (u, v, CHUNK_SIZE - 1), // PositiveZ: x=u, y=v, z=15
    }
}

/// Evaluates face-to-face visibility through non-solid voxels inside a chunk.
///
/// Returns a 36-bit bitmask where bit `(in_face * 6 + out_face)` is set if sight/air
/// can traverse continuously from `in_face` to `out_face` without being blocked by solid opaque blocks.
pub fn compute_chunk_visibility_mask(chunk: &Chunk) -> u64 {
    if chunk.is_empty() {
        return (1u64 << 36) - 1;
    }

    if chunk.is_fully_solid_opaque() {
        return 0;
    }

    // 4096 bits = 64 u64 words
    let mut visited = [0u64; 64];

    // Mask solid opaque blocks as visited so flood fill cannot enter them
    for y in 0..CHUNK_SIZE {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let voxel = chunk.get(x, y, z);
                if voxel.is_solid_opaque() && chunk.get_shape(x, y, z).0 == BlockShape::Full {
                    let idx = x + z * CHUNK_SIZE + y * CHUNK_SIZE * CHUNK_SIZE;
                    visited[idx / 64] |= 1u64 << (idx % 64);
                }
            }
        }
    }

    let mut connectivity: u64 = 0;
    // Chunk volume is 4096 voxels. Each voxel index is visited at most once,
    // so a fixed stack buffer of 4096 u16 avoids all heap allocations in the mesher.
    let mut queue = [0u16; CHUNK_VOLUME];

    for start_face in 0..6 {
        for v in 0..CHUNK_SIZE {
            for u in 0..CHUNK_SIZE {
                let (x, y, z) = face_uv_to_voxel(start_face, u, v);
                let idx = x + z * CHUNK_SIZE + y * CHUNK_SIZE * CHUNK_SIZE;

                if (visited[idx / 64] & (1u64 << (idx % 64))) != 0 {
                    continue;
                }

                visited[idx / 64] |= 1u64 << (idx % 64);
                let mut head = 0usize;
                let mut tail = 0usize;
                queue[tail] = idx as u16;
                tail += 1;

                let mut touched_faces = 1u8 << start_face;

                while head < tail {
                    let cur = queue[head] as usize;
                    head += 1;

                    let cx = cur % CHUNK_SIZE;
                    let cz = (cur / CHUNK_SIZE) % CHUNK_SIZE;
                    let cy = cur / (CHUNK_SIZE * CHUNK_SIZE);

                    if cx == 0 {
                        touched_faces |= 1 << 0;
                    }
                    if cx == CHUNK_SIZE - 1 {
                        touched_faces |= 1 << 1;
                    }
                    if cy == 0 {
                        touched_faces |= 1 << 2;
                    }
                    if cy == CHUNK_SIZE - 1 {
                        touched_faces |= 1 << 3;
                    }
                    if cz == 0 {
                        touched_faces |= 1 << 4;
                    }
                    if cz == CHUNK_SIZE - 1 {
                        touched_faces |= 1 << 5;
                    }

                    if cx > 0 {
                        let n_idx = cur - 1;
                        if (visited[n_idx / 64] & (1u64 << (n_idx % 64))) == 0 {
                            visited[n_idx / 64] |= 1u64 << (n_idx % 64);
                            queue[tail] = n_idx as u16;
                            tail += 1;
                        }
                    }
                    if cx + 1 < CHUNK_SIZE {
                        let n_idx = cur + 1;
                        if (visited[n_idx / 64] & (1u64 << (n_idx % 64))) == 0 {
                            visited[n_idx / 64] |= 1u64 << (n_idx % 64);
                            queue[tail] = n_idx as u16;
                            tail += 1;
                        }
                    }
                    if cz > 0 {
                        let n_idx = cur - CHUNK_SIZE;
                        if (visited[n_idx / 64] & (1u64 << (n_idx % 64))) == 0 {
                            visited[n_idx / 64] |= 1u64 << (n_idx % 64);
                            queue[tail] = n_idx as u16;
                            tail += 1;
                        }
                    }
                    if cz + 1 < CHUNK_SIZE {
                        let n_idx = cur + CHUNK_SIZE;
                        if (visited[n_idx / 64] & (1u64 << (n_idx % 64))) == 0 {
                            visited[n_idx / 64] |= 1u64 << (n_idx % 64);
                            queue[tail] = n_idx as u16;
                            tail += 1;
                        }
                    }
                    if cy > 0 {
                        let n_idx = cur - CHUNK_SIZE * CHUNK_SIZE;
                        if (visited[n_idx / 64] & (1u64 << (n_idx % 64))) == 0 {
                            visited[n_idx / 64] |= 1u64 << (n_idx % 64);
                            queue[tail] = n_idx as u16;
                            tail += 1;
                        }
                    }
                    if cy + 1 < CHUNK_SIZE {
                        let n_idx = cur + CHUNK_SIZE * CHUNK_SIZE;
                        if (visited[n_idx / 64] & (1u64 << (n_idx % 64))) == 0 {
                            visited[n_idx / 64] |= 1u64 << (n_idx % 64);
                            queue[tail] = n_idx as u16;
                            tail += 1;
                        }
                    }
                }

                for f1 in 0..6 {
                    if (touched_faces & (1 << f1)) != 0 {
                        for f2 in 0..6 {
                            if (touched_faces & (1 << f2)) != 0 {
                                connectivity |= 1u64 << (f1 * 6 + f2);
                            }
                        }
                    }
                }
            }
        }
    }

    connectivity
}
