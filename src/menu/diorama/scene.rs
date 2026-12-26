use super::*;

use bevy::prelude::*;

use crate::{
    environment::EnvironmentState,
    meshing::{ChunkMaterial, ChunkMeshRegistry, sync_chunk_render},
    simulation::VoxelLightRegistry,
    world::{BlockShape, Chunk, Voxel, VoxelWorld, WorldSession},
};

use super::super::MenuState;

/// Generates a square `96×96` (`x, z ∈ -64..=31`) **Verdant Woods** panorama diorama with ZERO trees:
/// - Level foreground campfire clearing (`y = 20`) with Campfire, oak benches, A-frame tent,
///   lantern post, barrels & crates
/// - Flowing creek opening into a moonlit lake on the left (`+Z`) with lily pads & seagrass
/// - 2-tier background relief: rocky mossy Tier 1 ruins terrace (`x ∈ -10..-25`) + tall rolling
///   Tier 2 ridge (`x ∈ -27..-62`) with a central saddle framing the Full Moon
/// - Natural Verdant Woods ground patches (`Grass`, `Moss`, `LoamCoarse`, `LoamDirt`, `Mulch`,
///   `PathDirty`, pebbles, grass tufts, ferns) and 4-sided `NullBlockPrototypeBlack` + `OakLeaves` walls.
pub(super) fn build_default_campfire_diorama() -> MenuDioramaData {
    use crate::core::noise::{fractal_noise_2d, hash_2d};
    use std::collections::HashMap;

    let min_x = -64i32;
    let max_x = 31i32;
    let min_z = -64i32;
    let max_z = 31i32;
    let w = (max_x - min_x + 1) as usize;
    let h = (max_z - min_z + 1) as usize;
    let water_y = 19i32;
    let camp_y = 20i32;

    let smoothstep = |e0: f32, e1: f32, x: f32| -> f32 {
        let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };

    let mut heights = vec![camp_y; w * h];
    let mut is_water_col = vec![false; w * h];

    // 1. Compute terrain heightfield & creek/lake carving
    for z in min_z..=max_z {
        for x in min_x..=max_x {
            let fx = x as f32;
            let fz = z as f32;
            let n1 = fractal_noise_2d(fx, fz, 0.04, 3, 0.5, 42_137);
            let n2 = fractal_noise_2d(fx, fz, 0.11, 2, 0.5, 77_311);

            // Base gently rolling foreground
            let mut y = camp_y as f32 + n1 * 1.6 + n2 * 0.6;

            // Tier 1: Midground ruins terrace escarpment rising steeply around x = -10..-14
            let tier1 = smoothstep(-9.0, -14.0, fx);
            y += tier1 * 5.2;

            // Tier 2: Tall rolling mountain/hill ridge behind the ruins (x = -26..-60)
            let tier2 = smoothstep(-24.0, -40.0, fx);
            let saddle = smoothstep(5.0, 26.0, fz.abs()); // Lower central saddle framing the Full Moon
            y += tier2 * (7.5 + saddle * 6.5) + tier2 * n1 * 3.0;

            // Slight natural rise along far North (-Z) flank so camp feels nestled in a valley
            let north_rise = smoothstep(-16.0, -44.0, fz) * 4.5 * (1.0 - tier2 * 0.5);
            y += north_rise;

            // Flatten central camp clearing (x in -7..10, z in -13..4) smoothly around y = 20
            let dx_c = if fx < -6.0 {
                -6.0 - fx
            } else if fx > 9.0 {
                fx - 9.0
            } else {
                0.0
            };
            let dz_c = if fz < -12.0 {
                -12.0 - fz
            } else if fz > 3.0 {
                fz - 3.0
            } else {
                0.0
            };
            let camp_dist = dx_c.hypot(dz_c);
            let camp_blend = 1.0 - smoothstep(0.0, 4.5, camp_dist);
            y = y + (camp_y as f32 - y) * camp_blend;

            // Flatten ruins terrace pockets slightly around Tier 1 (x in -15..-24, z in -16..10)
            if (-25.0..=-14.0).contains(&fx) && (-16.0..=10.0).contains(&fz) {
                let ruin_flat = 1.0 - smoothstep(3.0, 7.0, ((fx + 19.0) * 0.9).abs());
                y = y + (25.0 - y) * (ruin_flat * 0.65);
            }

            // Creek & Moonlit Lake on the left (South, +Z) side of camp
            let creek_center_z = 7.5 + (fx * 0.14).sin() * 1.4;
            let creek_half_w = 2.4 + n2 * 0.6;
            let in_creek =
                (-22.0..=12.0).contains(&fx) && (fz - creek_center_z).abs() < creek_half_w;
            let lake_d = ((fx + 8.0) / 21.0).powi(2) + ((fz - 17.5) / 8.8).powi(2);
            let in_lake = lake_d < 1.0 + n1 * 0.16;

            let idx = (z - min_z) as usize * w + (x - min_x) as usize;
            if in_lake || in_creek {
                let bed_depth = if in_lake {
                    ((1.0 - lake_d).clamp(0.0, 1.0) * 2.4 + 0.8) as i32
                } else {
                    1 + ((1.0 - (fz - creek_center_z).abs() / creek_half_w).clamp(0.0, 1.0) * 1.2)
                        as i32
                };
                heights[idx] = (water_y - bed_depth).max(15);
                is_water_col[idx] = true;
            } else {
                heights[idx] = y.round().clamp(16.0, 40.0) as i32;
            }
        }
    }

    let mut map: HashMap<(i32, i32, i32), (Voxel, BlockShape, u8)> = HashMap::with_capacity(64_000);
    let mut set_b = |x: i32, y: i32, z: i32, v: Voxel, s: BlockShape, o: u8| {
        if (min_x..=max_x).contains(&x) && (min_z..=max_z).contains(&z) && (12..=62).contains(&y) {
            map.insert((x, y, z), (v, s, o));
        }
    };

    // 2. Build 4-layer ground stack + natural Verdant Woods ground patches + cliff rock faces
    for z in min_z..=max_z {
        for x in min_x..=max_x {
            let idx = (z - min_z) as usize * w + (x - min_x) as usize;
            let sy = heights[idx];
            let wet = is_water_col[idx];
            let h = hash_2d(x, z, 0xD10A_7711);
            let patch_n = fractal_noise_2d(x as f32, z as f32, 0.11, 2, 0.5, 91_237);
            let moss_n = fractal_noise_2d(x as f32, z as f32, 0.09, 2, 0.5, 33_445);

            // Detect steep slope to expose dirt/cobble cliff face instead of solid grass walls
            let mut min_nb = sy;
            for (nx, nz) in [(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)] {
                if (min_x..=max_x).contains(&nx) && (min_z..=max_z).contains(&nz) {
                    let ni = (nz - min_z) as usize * w + (nx - min_x) as usize;
                    min_nb = min_nb.min(heights[ni]);
                }
            }
            let drop = sy - min_nb;

            let surf_v = if wet {
                match h % 4 {
                    0 => Voxel::GravelSandy,
                    1 => Voxel::SandCommon,
                    _ => Voxel::LoamDirt,
                }
            } else if (-3..=4).contains(&x) && (-10..=-4).contains(&z) && (h % 3 == 0) {
                Voxel::PathDirty
            } else if drop >= 2 {
                if h % 3 == 0 {
                    Voxel::CobbledAndesite
                } else if h % 5 == 0 {
                    Voxel::CobbledLimestone
                } else {
                    Voxel::LoamCoarse
                }
            } else if moss_n > 0.34 {
                Voxel::Moss
            } else if patch_n > 0.38 {
                if h % 2 == 0 {
                    Voxel::LoamCoarse
                } else {
                    Voxel::Mulch
                }
            } else if patch_n < -0.45 && (x < -8 || z > 3) {
                Voxel::LoamDirt
            } else {
                Voxel::Grass
            };

            let fill_bottom = (sy - 3).min(min_nb - 1).max(12);
            for y in fill_bottom..sy {
                let v = if y == fill_bottom {
                    Voxel::NullBlockPrototypeBlack
                } else if y == sy - 2 && drop < 2 {
                    Voxel::Granite
                } else if y == sy - 1 {
                    if drop >= 2 && h % 2 == 0 {
                        Voxel::CobbledAndesite
                    } else {
                        Voxel::LoamDirt
                    }
                } else {
                    Voxel::LoamDirt
                };
                set_b(x, y, z, v, BlockShape::Full, 0);
            }
            set_b(x, sy, z, surf_v, BlockShape::Full, 0);

            if wet {
                for wy in (sy + 1)..=water_y {
                    set_b(x, wy, z, Voxel::LiquidWater, BlockShape::Full, 0);
                }
                // Sparse underwater seagrass & floating lily pads
                if sy <= water_y - 2 && (h % 19 == 0) {
                    set_b(x, sy + 1, z, Voxel::Seagrass, BlockShape::CrossBillboard, 0);
                }
                if (-22..=8).contains(&x) && (12..=22).contains(&z) && (h % 29 == 0) {
                    set_b(x, water_y + 1, z, Voxel::LilyPad, BlockShape::FlatPad, 0);
                }
            } else {
                // Shoreline cobble stones & scattered flora/pebbles (clear of camp benches/tent/camera)
                let near_camp = (-4..=4).contains(&x) && (-12..=4).contains(&z);
                let in_cam_line = (1..=10).contains(&x) && (-2..=4).contains(&z);
                let is_border =
                    x <= min_x + 2 || x >= max_x - 2 || z <= min_z + 2 || z >= max_z - 2;
                if !near_camp && !in_cam_line && !is_border && drop <= 1 {
                    if sy == water_y && (h % 9 == 0) {
                        set_b(x, sy, z, Voxel::CobbledLimestone, BlockShape::Full, 0);
                    } else if surf_v == Voxel::Grass && (h % 17 == 0) {
                        set_b(
                            x,
                            sy + 1,
                            z,
                            Voxel::VegeWildgrass,
                            BlockShape::CrossBillboard,
                            0,
                        );
                    } else if surf_v == Voxel::Grass && (h % 31 == 0) {
                        set_b(x, sy + 1, z, Voxel::VegeFern, BlockShape::CrossBillboard, 0);
                    } else if (surf_v == Voxel::Moss || moss_n > 0.28) && (h % 14 == 0) {
                        set_b(x, sy + 1, z, Voxel::MossCarpet, BlockShape::Carpet, 0);
                    } else if h % 27 == 0 {
                        let pv = if h % 2 == 0 {
                            Voxel::AndesitePebble
                        } else {
                            Voxel::LimestonePebble
                        };
                        set_b(
                            x,
                            sy + 1,
                            z,
                            pv,
                            BlockShape::Pebble,
                            ((h % 4) as u8) | (((h >> 4) % 3) as u8) << 2,
                        );
                    }
                }
            }
        }
    }

    // 3. Weathered stone ruins on Tier 1 terrace (x in -14..-24, z in -16..10)
    let ruin_y =
        |rx: i32, rz: i32| -> i32 { heights[(rz - min_z) as usize * w + (rx - min_x) as usize] };
    let brick_var = |x: i32, y: i32, z: i32| -> Voxel {
        let h = hash_2d(x + y * 13, z - y * 7, 0x7011_4412);
        match h % 4 {
            0 => Voxel::AndesiteBricks,
            1 => Voxel::CobbledAndesite,
            _ => Voxel::LimestoneBricks,
        }
    };

    // 3a. Left Ruined Archway (x = -16, z = 2..=6)
    let la_base = ruin_y(-16, 4).max(24);
    for pz in [2, 6] {
        for py in 0..=4 {
            set_b(
                -16,
                la_base + py,
                pz,
                brick_var(-16, py, pz),
                BlockShape::Full,
                0,
            );
        }
    }
    set_b(
        -16,
        la_base + 3,
        3,
        Voxel::LimestoneBricks,
        BlockShape::Stair,
        7,
    );
    set_b(
        -16,
        la_base + 3,
        5,
        Voxel::LimestoneBricks,
        BlockShape::Stair,
        6,
    );
    for pz in 2..=6 {
        set_b(
            -16,
            la_base + 4,
            pz,
            brick_var(-16, 4, pz),
            BlockShape::Full,
            0,
        );
    }
    set_b(
        -16,
        la_base + 5,
        3,
        Voxel::LimestoneBricks,
        BlockShape::Slab,
        0,
    );
    set_b(
        -16,
        la_base + 5,
        4,
        Voxel::AndesiteBricks,
        BlockShape::Full,
        0,
    );
    set_b(
        -16,
        la_base + 5,
        5,
        Voxel::LimestoneBricks,
        BlockShape::Slab,
        0,
    );
    // Hanging vines facing +X toward the camera
    for (vy, vz) in [(4, 2), (3, 2), (4, 6), (3, 6), (2, 6)] {
        set_b(
            -15,
            la_base + vy,
            vz,
            Voxel::VegeVines,
            BlockShape::WallDecal,
            4,
        );
    }
    // Crumbling wing stones
    set_b(
        -16,
        la_base + 1,
        7,
        Voxel::CobbledLimestone,
        BlockShape::Full,
        0,
    );
    set_b(
        -16,
        la_base + 2,
        7,
        Voxel::CobbledAndesite,
        BlockShape::Slab,
        0,
    );
    set_b(
        -16,
        la_base + 1,
        1,
        Voxel::CobbledLimestone,
        BlockShape::Full,
        0,
    );
    set_b(
        -16,
        la_base + 2,
        1,
        Voxel::MossCarpet,
        BlockShape::Carpet,
        0,
    );

    // 3b. Central Standing Broken Column (x = -23, z = -1)
    let cc_base = ruin_y(-23, -1).max(25);
    for py in 0..=4 {
        set_b(
            -23,
            cc_base + py,
            -1,
            Voxel::LimestoneBricks,
            BlockShape::Column,
            0,
        );
    }
    set_b(
        -23,
        cc_base + 5,
        -1,
        Voxel::AndesiteBricks,
        BlockShape::Slab,
        0,
    );
    set_b(
        -22,
        cc_base + 4,
        -1,
        Voxel::VegeMossVines,
        BlockShape::WallDecal,
        4,
    );
    set_b(
        -22,
        cc_base + 3,
        -1,
        Voxel::VegeMossVines,
        BlockShape::WallDecal,
        4,
    );

    // 3c. Right Standing Pillar + Ruined Arch Wall (x = -16, z = -6..-13)
    let rp_base = ruin_y(-16, -6).max(24);
    for py in 0..=5 {
        set_b(
            -16,
            rp_base + py,
            -6,
            Voxel::LimestoneBricks,
            BlockShape::Column,
            0,
        );
    }
    set_b(
        -16,
        rp_base + 6,
        -6,
        Voxel::AndesiteBricks,
        BlockShape::Slab,
        0,
    );
    let rw_base = ruin_y(-17, -10).max(24);
    for pz in [-9, -13] {
        for py in 0..=3 {
            set_b(
                -17,
                rw_base + py,
                pz,
                brick_var(-17, py, pz),
                BlockShape::Full,
                0,
            );
        }
    }
    set_b(
        -17,
        rw_base + 3,
        -10,
        Voxel::LimestoneBricks,
        BlockShape::Stair,
        7,
    );
    set_b(
        -17,
        rw_base + 3,
        -12,
        Voxel::LimestoneBricks,
        BlockShape::Stair,
        6,
    );
    set_b(
        -17,
        rw_base + 4,
        -10,
        Voxel::LimestoneBricks,
        BlockShape::Full,
        0,
    );
    set_b(
        -17,
        rw_base + 4,
        -11,
        Voxel::AndesiteBricks,
        BlockShape::Full,
        0,
    );
    set_b(
        -17,
        rw_base + 4,
        -12,
        Voxel::LimestoneBricks,
        BlockShape::Slab,
        0,
    );
    set_b(
        -16,
        rw_base + 4,
        -10,
        Voxel::VegeVines,
        BlockShape::WallDecal,
        4,
    );
    set_b(
        -16,
        rw_base + 3,
        -10,
        Voxel::VegeVines,
        BlockShape::WallDecal,
        4,
    );
    set_b(
        -16,
        rw_base + 3,
        -12,
        Voxel::VegeMossVines,
        BlockShape::WallDecal,
        4,
    );

    // Hanging cliff vines along Tier 1 escarpment face (x = -10..-13)
    for vz in (-12..=5).step_by(3) {
        for vx in (-14..=-9).rev() {
            let cy = ruin_y(vx, vz);
            let nb_y = ruin_y(vx + 1, vz);
            if cy - nb_y >= 2 {
                set_b(
                    vx + 1,
                    cy,
                    vz,
                    Voxel::VegeMossVines,
                    BlockShape::WallDecal,
                    4,
                );
                set_b(
                    vx + 1,
                    cy - 1,
                    vz,
                    Voxel::VegeMossVines,
                    BlockShape::WallDecal,
                    4,
                );
                break;
            }
        }
    }

    // 4. Camp Clearing: Campfire + Benches + A-Frame Tent + Lantern Post + Barrels & Crates
    // Campfire at (0, 21, 1)
    set_b(0, 21, 1, Voxel::Campfire, BlockShape::Campfire, 0);
    // Across-the-fire bench (West, x = -3, z = 0..=2)
    for bz in 0..=2 {
        set_b(-3, 21, bz, Voxel::OakWood, BlockShape::Slab, 0);
    }
    // Right-side Hero sitting bench (North, z = -2, x = -1..=2)
    for bx in -1..=2 {
        set_b(bx, 21, -2, Voxel::OakWood, BlockShape::Slab, 0);
    }

    // A-Frame Canvas Tent (x = -2..=1, z = -9..=-6, ridge running along X at z = -7.5)
    for tx in -2..=1 {
        set_b(tx, 21, -9, Voxel::Fabric, BlockShape::Stair, 2);
        set_b(tx, 22, -8, Voxel::Fabric, BlockShape::Stair, 2);
        set_b(tx, 21, -6, Voxel::Fabric, BlockShape::Stair, 3);
        set_b(tx, 22, -7, Voxel::Fabric, BlockShape::Stair, 3);
        set_b(tx, 23, -8, Voxel::Fabric, BlockShape::Slab, 0);
        set_b(tx, 23, -7, Voxel::Fabric, BlockShape::Slab, 0);
    }
    // Tent wooden poles at front (+X) & back (-X) openings
    for py in 21..=23 {
        set_b(1, py, -8, Voxel::OakWood, BlockShape::Column, 0);
    }
    // Warm cozy dirt patch right in front of tent entrance
    set_b(1, 20, -5, Voxel::PathDirty, BlockShape::Full, 0);
    set_b(2, 20, -5, Voxel::PathDirty, BlockShape::Full, 0);
    set_b(2, 20, -6, Voxel::PathDirty, BlockShape::Full, 0);

    // Wooden Lantern Post beside the tent (x = 1, z = -10, arm extending +Z to z = -9)
    for py in 21..=24 {
        set_b(1, py, -10, Voxel::OakWood, BlockShape::Column, 0);
    }
    set_b(1, 24, -9, Voxel::OakWood, BlockShape::Column, 6);
    set_b(1, 23, -9, Voxel::LampWarm, BlockShape::Full, 0);

    // Barrels & Crates cluster beside tent & lantern post
    set_b(2, 21, -9, Voxel::Barrel, BlockShape::RecessedBox, 0);
    set_b(3, 21, -9, Voxel::CrateApple, BlockShape::RecessedBox, 0);
    set_b(3, 21, -10, Voxel::CrateEmpty, BlockShape::RecessedBox, 0);
    set_b(3, 22, -10, Voxel::CratePotato, BlockShape::RecessedBox, 0);
    set_b(2, 21, -10, Voxel::Barrel, BlockShape::RecessedBox, 0);

    // 5. 4-sided perimeter walls (outer NullBlockPrototypeBlack, inner OakLeaves hedge)
    for z in min_z..=max_z {
        for x in min_x..=max_x {
            let is_outer = x == min_x || x == max_x || z == min_z || z == max_z;
            let is_inner =
                !is_outer && (x == min_x + 1 || x == max_x - 1 || z == min_z + 1 || z == max_z - 1);
            if !is_outer && !is_inner {
                continue;
            }
            let sy = heights[(z - min_z) as usize * w + (x - min_x) as usize];
            let wall_v = if is_outer {
                Voxel::NullBlockPrototypeBlack
            } else {
                Voxel::OakLeaves
            };
            let wall_top = (sy + 12).min(62);
            for y in (sy + 1)..=wall_top {
                set_b(x, y, z, wall_v, BlockShape::Full, 0);
            }
        }
    }

    let mut blocks = Vec::with_capacity(map.len());
    for ((x, y, z), (v, s, o)) in map {
        blocks.push(DioramaBlockEntry {
            x: x as i16,
            y: y as i16,
            z: z as i16,
            v,
            s,
            o,
        });
    }
    blocks.sort_by_key(|b| (b.y, b.z, b.x));

    let ground_y = 21.0;
    MenuDioramaData {
        version: DIORAMA_VERSION,
        camera_splash_pos: [7.8, ground_y + 2.0, 1.2],
        camera_splash_look: [-8.0, ground_y + 2.8, -0.5],
        camera_action_pos: [6.4, ground_y + 1.6, 1.0],
        camera_action_look: [-8.0, ground_y + 2.4, -0.6],
        seat_pos: [0.5, ground_y + 0.5, -1.5],
        seat_yaw: 0.35,
        campfire_pos: [0.5, ground_y + 0.92, 1.5],
        time_of_day: DIORAMA_DISPLAY_TIME,
        blocks,
    }
}

pub(super) fn populate_world_with_diorama(
    commands: &mut Commands,
    world: &mut VoxelWorld,
    registry: &mut ChunkMeshRegistry,
    meshes: &mut Assets<Mesh>,
    material: &ChunkMaterial,
    data: &MenuDioramaData,
    mut fluid_queue: Option<&mut crate::simulation::fluid::FluidUpdateQueue>,
) {
    registry.clear(commands);
    world.clear();
    if let Some(ref mut fq) = fluid_queue {
        fq.clear();
    }

    // Ensure all diorama chunks exist
    for cy in DIORAMA_MIN_CY..=DIORAMA_MAX_CY {
        for cz in DIORAMA_MIN_CZ..=DIORAMA_MAX_CZ {
            for cx in DIORAMA_MIN_CX..=DIORAMA_MAX_CX {
                world.insert_chunk(IVec3::new(cx, cy, cz), Chunk::new());
            }
        }
    }

    for entry in &data.blocks {
        let wp = IVec3::new(entry.x as i32, entry.y as i32, entry.z as i32);
        world.set_voxel(wp, entry.v);
        if entry.v.is_fluid() {
            if entry.o > 0 {
                world.set_fluid_level(wp, entry.o);
            }
        } else if entry.s != BlockShape::Full || entry.o != 0 {
            world.set_shape(wp, entry.s, entry.o);
        }
    }

    if let Some(ref mut fq) = fluid_queue {
        for entry in &data.blocks {
            if entry.v.is_fluid() {
                fq.enqueue(IVec3::new(entry.x as i32, entry.y as i32, entry.z as i32));
            }
        }
    }

    for cy in DIORAMA_MIN_CY..=DIORAMA_MAX_CY {
        for cz in DIORAMA_MIN_CZ..=DIORAMA_MAX_CZ {
            for cx in DIORAMA_MIN_CX..=DIORAMA_MAX_CX {
                sync_chunk_render(
                    commands,
                    world,
                    IVec3::new(cx, cy, cz),
                    registry,
                    meshes,
                    material,
                );
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn sync_diorama_lifecycle(
    mut commands: Commands,
    menu_state: Res<State<MenuState>>,
    world_session: Option<Res<WorldSession>>,
    loading_purpose: Option<Res<super::super::loading::LoadingPurpose>>,
    mut diorama: ResMut<MenuDioramaState>,
    mut world: ResMut<VoxelWorld>,
    mut registry: ResMut<ChunkMeshRegistry>,
    mut meshes: ResMut<Assets<Mesh>>,
    chunk_material: Option<Res<ChunkMaterial>>,
    mut env_state: Option<ResMut<EnvironmentState>>,
    local_config: Option<Res<crate::core::LocalConfig>>,
    mut light_registry: Option<ResMut<VoxelLightRegistry>>,
    mut fluid_queue: Option<ResMut<crate::simulation::fluid::FluidUpdateQueue>>,
    campfire_lights: Query<Entity, With<DioramaCampfireLight>>,
) {
    let session_active = world_session.as_ref().is_some_and(|s| s.is_active);
    let returning_to_menu = *menu_state.get() == MenuState::Loading
        && loading_purpose
            .is_some_and(|p| *p == super::super::loading::LoadingPurpose::ReturningToMainMenu);
    let in_menu_backdrop = !session_active
        && (returning_to_menu
            || matches!(
                *menu_state.get(),
                MenuState::MainMenu
                    | MenuState::RaceSelection
                    | MenuState::Settings
                    | MenuState::Controls
                    | MenuState::Screenshots
            ));
    let need_diorama = in_menu_backdrop || (!session_active && diorama.editing);

    if !need_diorama {
        if diorama.loaded {
            for e in &campfire_lights {
                commands.entity(e).despawn();
            }
            if let Some(ref mut lr) = light_registry {
                for cy in DIORAMA_MIN_CY..=DIORAMA_MAX_CY {
                    for cz in DIORAMA_MIN_CZ..=DIORAMA_MAX_CZ {
                        for cx in DIORAMA_MIN_CX..=DIORAMA_MAX_CX {
                            crate::simulation::lighting::remove_chunk_lights(
                                &mut commands,
                                IVec3::new(cx, cy, cz),
                                lr,
                            );
                        }
                    }
                }
            }
            if let Some(ref mut fq) = fluid_queue {
                fq.clear();
            }
            diorama.loaded = false;
            diorama.editing = false;
            diorama.cam_initialized = false;
            crate::generation::biome::set_forced_biome_tint(None);
            if let Some(ref mut env) = env_state {
                env.day_count = 1;
                env.time_of_day = crate::environment::time::NEW_WORLD_START_TIME;
                env.phase = crate::environment::DayPhase::Morning;
                env.is_time_paused = local_config.as_ref().is_some_and(|c| c.is_time_paused);
            }
        }
        return;
    }

    // Load diorama chunks on first entry to Main Menu
    if !diorama.loaded
        && let Some(ref mat) = chunk_material
    {
        crate::generation::biome::set_forced_biome_tint(Some(
            crate::generation::BiomeType::VerdantWoods,
        ));
        let data = load_or_generate_diorama();
        populate_world_with_diorama(
            &mut commands,
            &mut world,
            &mut registry,
            &mut meshes,
            mat,
            &data,
            fluid_queue.as_deref_mut(),
        );

        // Sync ALL point lights (Campfire, Iron Lantern, Candles, Lamps, Torches) via VoxelLightRegistry
        // so breaking/replacing any light block inside the Diorama Editor cleanly removes/updates its light!
        if let Some(ref mut lr) = light_registry {
            for cy in DIORAMA_MIN_CY..=DIORAMA_MAX_CY {
                for cz in DIORAMA_MIN_CZ..=DIORAMA_MAX_CZ {
                    for cx in DIORAMA_MIN_CX..=DIORAMA_MAX_CX {
                        crate::simulation::lighting::sync_chunk_lights(
                            &mut commands,
                            &world,
                            IVec3::new(cx, cy, cz),
                            lr,
                        );
                    }
                }
            }
        }

        if let Some(ref mut env) = env_state {
            env.time_of_day = data.time_of_day;
            env.phase = crate::environment::DayPhase::from_time(data.time_of_day);
            env.day_count = 16; // Day 16 = Full Moon glowing straight ahead in the West!
        }
        diorama.cam_pos = Vec3::from_array(data.camera_splash_pos);
        diorama.cam_look = Vec3::from_array(data.camera_splash_look);
        diorama.cam_initialized = true;
        diorama.data = data;
        diorama.loaded = true;
    }
}
