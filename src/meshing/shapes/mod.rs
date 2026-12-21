pub mod fixtures;
pub mod helpers;
pub mod mushroom;
pub mod pillars_walls;
pub mod slabs_stairs;

pub use fixtures::*;
pub use helpers::{
    is_submerged_fixture, mesh_waterlogged_envelope, push_quad_face, push_quad_face_mask,
    push_quad_face_uvs, push_shape_box, push_shape_box_with_transition, submerged_fluid_for,
};
pub use mushroom::*;
pub use pillars_walls::*;
pub use slabs_stairs::*;

use bevy::prelude::*;

use super::{
    greedy::{FaceDirection, MeshBuffers},
    textures::VoxelTextureRegistry,
};
use crate::world::{BlockShape, CHUNK_SIZE, Chunk, Voxel, VoxelAccess};

pub fn mesh_shaped_voxels(
    world: &impl VoxelAccess,
    chunk: &Chunk,
    chunk_coordinate: IVec3,
    textures: &VoxelTextureRegistry,
    opaque_buffers: &mut MeshBuffers,
    transparent_buffers: &mut MeshBuffers,
) {
    let chunk_voxel_origin = chunk_coordinate * CHUNK_SIZE as i32;
    for (&index, &(shape, orientation)) in chunk.shapes() {
        let (x, y, z) = Chunk::index_to_xyz(index);
        let voxel = chunk.get(x, y, z);
        if voxel.is_empty() || shape == BlockShape::Full {
            continue;
        }
        let is_transparent_pass = (voxel.is_transparent() || voxel.is_fluid_transparent())
            && !voxel.is_cross_billboard()
            && shape != BlockShape::CrossBillboard
            && shape != BlockShape::FlatPad
            && shape != BlockShape::WallDecal
            && shape != BlockShape::Cactus
            && shape != BlockShape::Speleothem
            && !voxel.is_speleothem();
        let buffers = if is_transparent_pass {
            &mut *transparent_buffers
        } else {
            &mut *opaque_buffers
        };
        let world_voxel = chunk_voxel_origin + IVec3::new(x as i32, y as i32, z as i32);
        let (side_layer, frame_count) =
            textures.get_face_texture_info(voxel, world_voxel, FaceDirection::PositiveX);
        let (top_layer, _) =
            textures.get_face_texture_info(voxel, world_voxel, FaceDirection::PositiveY);
        let (bottom_layer, _) =
            textures.get_face_texture_info(voxel, world_voxel, FaceDirection::NegativeY);
        let rot_mode = if voxel.has_custom_mesh() || shape != BlockShape::Full {
            0
        } else {
            voxel.natural_rotation_mode() as u8
        };
        let base_frame_count = if voxel.is_light() {
            -(frame_count.max(1) as f32)
        } else if frame_count == 1 && rot_mode > 0 {
            1.0 + (rot_mode as f32) * 0.25
        } else {
            frame_count as f32
        };
        let is_shape_underwater = !voxel.is_fluid()
            && (voxel.is_marine_flora()
                || voxel.is_coral_plant()
                || voxel.is_coral_fan()
                || is_submerged_fixture(world, world_voxel, voxel)
                || world.get_voxel(world_voxel + IVec3::Y).is_some_and(|v| {
                    v.is_fluid() || v.is_marine_flora() || v.is_coral_plant() || v.is_coral_fan()
                }));
        let frame_count_f32 = if is_shape_underwater {
            base_frame_count.signum() * (base_frame_count.abs() + 4096.0)
        } else {
            base_frame_count
        };
        let mut tint = voxel.tint_color_at(world_voxel);
        // Subtle substrate-aware tint modulation for grayscale flora:
        // Desaturates/warms biome green slightly on sandy/arid or bare dirt substrates so plants
        // never look unnaturally neon against beach sand or bare earth.
        if voxel.is_tinted_flora() {
            let ground_pos = if voxel.is_double_tall_top() {
                world_voxel - IVec3::Y * 2
            } else {
                world_voxel - IVec3::Y
            };
            if let Some(ground) = world.get_voxel(ground_pos) {
                if ground.is_sandy_soil() {
                    let dry_olive = [0.74, 0.78, 0.44];
                    let t = 0.45;
                    tint[0] = tint[0] * (1.0 - t) + dry_olive[0] * t;
                    tint[1] = tint[1] * (1.0 - t) + dry_olive[1] * t;
                    tint[2] = tint[2] * (1.0 - t) + dry_olive[2] * t;
                } else if !ground.is_grass_soil() && ground.is_fertile_soil() {
                    let earthy_green = [0.56, 0.76, 0.40];
                    let t = 0.18;
                    tint[0] = tint[0] * (1.0 - t) + earthy_green[0] * t;
                    tint[1] = tint[1] * (1.0 - t) + earthy_green[1] * t;
                    tint[2] = tint[2] * (1.0 - t) + earthy_green[2] * t;
                }
            }
            // Subtle botanical contrast so 1-block tinted vegetation (ferns, tufts, tall grass)
            // stands out cleanly against the matching grass turf and 3D procedural grass carpet.
            tint[0] *= 0.80;
            tint[1] *= 0.87;
            tint[2] *= 0.85;
        }
        tint[3] = if voxel.is_water() {
            1.0
        } else if voxel.is_fluid() {
            2.0
        } else if voxel.is_leaves() {
            3.0
        } else if voxel.is_marine_flora() || voxel.is_coral_fan() || shape == BlockShape::CoralFan {
            4.0
        } else if matches!(
            voxel,
            Voxel::WildSugarCaneBody
                | Voxel::WildSugarCaneTip
                | Voxel::CobwebHanging
                | Voxel::CobwebArch
                | Voxel::CobwebFloor
        ) {
            6.0
        } else if voxel.is_flora_billboard() || voxel.is_crop_billboard() {
            5.0
        } else if voxel.is_cross_billboard()
            || shape == BlockShape::CrossBillboard
            || voxel.is_speleothem()
            || shape == BlockShape::Speleothem
        {
            6.0
        } else if is_transparent_pass {
            0.0
        } else if voxel.is_painted() {
            0.6
        } else {
            1.0
        };
        let top_tint = tint;
        let is_grass = voxel == Voxel::Grass;
        let is_turf = voxel.has_surface_turf();
        let bottom_tint = if is_grass {
            [tint[0], tint[1], tint[2], 1.35]
        } else {
            tint
        };
        let mut side_tint = tint;
        if is_grass {
            side_tint[3] = 1.35;
        }
        let is_neighbor_solid = |offset: IVec3| -> bool {
            let neighbor_pos = world_voxel + offset;
            let (n_shape, _) = world.get_shape(neighbor_pos);
            world
                .get_voxel(neighbor_pos)
                .is_some_and(|v| v.is_solid_opaque() && n_shape == BlockShape::Full)
        };
        let fx = x as f32;
        let fy = y as f32;
        let fz = z as f32;
        if shape == BlockShape::Basket {
            mesh_basket(
                buffers,
                fx,
                fy,
                fz,
                top_layer,
                bottom_layer,
                side_layer,
                frame_count_f32,
                top_tint,
                bottom_tint,
                side_tint,
                &is_neighbor_solid,
            );
            continue;
        }
        if voxel.is_torch() || shape == BlockShape::Torch {
            let flame = (voxel == Voxel::TorchFire)
                .then_some(textures.torch_flame)
                .flatten();
            mesh_torch(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                frame_count_f32,
                side_tint,
                flame,
            );
            continue;
        }
        if voxel.is_pebble() || matches!(shape, BlockShape::Pebble | BlockShape::PebbleCluster) {
            let pebble_shape = if matches!(shape, BlockShape::Pebble | BlockShape::PebbleCluster) {
                shape
            } else {
                voxel.default_shape()
            };
            mesh_pebble(
                buffers,
                fx,
                fy,
                fz,
                pebble_shape,
                orientation,
                side_layer,
                frame_count_f32,
                side_tint,
            );
            if let Some(fluid_voxel) = submerged_fluid_for(world, world_voxel, voxel) {
                let fluid_buf = if fluid_voxel.is_fluid_opaque() {
                    &mut *opaque_buffers
                } else {
                    &mut *transparent_buffers
                };
                mesh_waterlogged_envelope(
                    world,
                    fluid_buf,
                    fluid_voxel,
                    world_voxel,
                    fx,
                    fy,
                    fz,
                    textures,
                );
            }
            continue;
        }
        if voxel.is_rubble() || shape == BlockShape::Rubble {
            mesh_rubble(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                frame_count_f32,
                side_tint,
            );
            if let Some(fluid_voxel) = submerged_fluid_for(world, world_voxel, voxel) {
                let fluid_buf = if fluid_voxel.is_fluid_opaque() {
                    &mut *opaque_buffers
                } else {
                    &mut *transparent_buffers
                };
                mesh_waterlogged_envelope(
                    world,
                    fluid_buf,
                    fluid_voxel,
                    world_voxel,
                    fx,
                    fy,
                    fz,
                    textures,
                );
            }
            continue;
        }
        if voxel.is_stick_pile() || shape == BlockShape::StickPile {
            mesh_stick_pile(
                buffers,
                world_voxel,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                frame_count_f32,
                side_tint,
            );
            if let Some(fluid_voxel) = submerged_fluid_for(world, world_voxel, voxel) {
                let fluid_buf = if fluid_voxel.is_fluid_opaque() {
                    &mut *opaque_buffers
                } else {
                    &mut *transparent_buffers
                };
                mesh_waterlogged_envelope(
                    world,
                    fluid_buf,
                    fluid_voxel,
                    world_voxel,
                    fx,
                    fy,
                    fz,
                    textures,
                );
            }
            continue;
        }
        if voxel.is_cocoa_pod() || shape == BlockShape::CocoaPod {
            let stage = match voxel {
                Voxel::CropCocoaStage0 => 0,
                Voxel::CropCocoaStage1 => 1,
                _ => 2,
            };
            mesh_cocoa_pod(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                stage,
                side_layer,
                frame_count_f32,
                side_tint,
            );
            continue;
        }
        if voxel.is_hanging_coconut() || shape == BlockShape::HangingFruit {
            let stage = match voxel {
                Voxel::CropCoconutStage1 => 0,
                Voxel::CropCoconutStage2 => 1,
                _ => 2,
            };
            mesh_hanging_coconut(
                buffers,
                fx,
                fy,
                fz,
                stage,
                side_layer,
                frame_count_f32,
                side_tint,
            );
            continue;
        }
        if voxel.is_campfire() || shape == BlockShape::Campfire {
            let (lit_layer, lit_frames) =
                textures.get_face_texture_info(voxel, world_voxel, FaceDirection::PositiveY);
            let (fire_layer, fire_frames) =
                textures.get_face_texture_info(voxel, world_voxel, FaceDirection::NegativeY);
            fixtures::mesh_campfire(
                buffers,
                fx,
                fy,
                fz,
                voxel == Voxel::Campfire,
                side_layer,
                lit_layer,
                lit_frames as f32,
                fire_layer,
                fire_frames as f32,
            );
            continue;
        }
        if shape == BlockShape::FlowerPot {
            let (dirt_layer, _) =
                textures.get_face_texture_info(voxel, world_voxel, FaceDirection::PositiveY);
            fixtures::mesh_flower_pot(buffers, fx, fy, fz, side_layer, dirt_layer);
            continue;
        }
        if shape == BlockShape::Globe {
            let (ball_a_layer, _) =
                textures.get_face_texture_info(voxel, world_voxel, FaceDirection::PositiveY);
            let (ball_b_layer, _) =
                textures.get_face_texture_info(voxel, world_voxel, FaceDirection::NegativeY);
            fixtures::mesh_globe(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                ball_a_layer,
                ball_b_layer,
            );
            continue;
        }
        if shape == BlockShape::Candle {
            if matches!(voxel, Voxel::CandleHolder | Voxel::CandleHolderLit) {
                let (candle_layer, _) = textures.get_face_texture_info(
                    Voxel::Candle,
                    world_voxel,
                    FaceDirection::PositiveX,
                );
                fixtures::mesh_candle_holder(
                    buffers,
                    fx,
                    fy,
                    fz,
                    voxel == Voxel::CandleHolderLit,
                    side_layer,
                    candle_layer,
                    textures.torch_flame,
                );
            } else {
                fixtures::mesh_candle(
                    buffers,
                    fx,
                    fy,
                    fz,
                    voxel == Voxel::CandleLit,
                    side_layer,
                    textures.torch_flame,
                );
            }
            continue;
        }
        if voxel.is_mushroom() || shape == BlockShape::Mushroom {
            mushroom::mesh_mushroom(buffers, world_voxel, fx, fy, fz, voxel, side_layer);
            continue;
        }
        if shape == BlockShape::CeramicPot {
            fixtures::mesh_ceramic_pot(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                top_layer,
                frame_count_f32,
                top_tint,
            );
            continue;
        }
        if shape == BlockShape::Bucket {
            fixtures::mesh_bucket(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                frame_count_f32,
                top_tint,
            );
            continue;
        }
        if shape == BlockShape::RecessedBox {
            if matches!(voxel, Voxel::Bookshelf | Voxel::BookshelfEmpty) {
                let depth_px = if voxel == Voxel::BookshelfEmpty {
                    8.0
                } else {
                    1.0
                };
                let front_dir = match orientation % 4 {
                    1 => FaceDirection::PositiveX,
                    2 => FaceDirection::NegativeZ,
                    3 => FaceDirection::NegativeX,
                    _ => FaceDirection::PositiveZ,
                };
                let (front_layer, _) = textures.get_face_texture_info_oriented(
                    voxel,
                    world_voxel,
                    front_dir,
                    orientation,
                );
                fixtures::mesh_bookshelf(
                    buffers,
                    fx,
                    fy,
                    fz,
                    orientation,
                    depth_px,
                    front_layer,
                    top_layer,
                    bottom_layer,
                    side_layer,
                    frame_count_f32,
                    top_tint,
                    bottom_tint,
                    side_tint,
                    &is_neighbor_solid,
                );
            } else if voxel == Voxel::CrateEmpty {
                fixtures::mesh_hollow_crate(
                    buffers,
                    fx,
                    fy,
                    fz,
                    top_layer,
                    bottom_layer,
                    side_layer,
                    frame_count_f32,
                    top_tint,
                    bottom_tint,
                    side_tint,
                    &is_neighbor_solid,
                );
            } else {
                let rim_px = if voxel == Voxel::Barrel { 1.0 } else { 2.0 };
                fixtures::mesh_recessed_box(
                    buffers,
                    fx,
                    fy,
                    fz,
                    rim_px,
                    top_layer,
                    bottom_layer,
                    side_layer,
                    frame_count_f32,
                    top_tint,
                    bottom_tint,
                    side_tint,
                    &is_neighbor_solid,
                );
            }
            continue;
        }
        if shape == BlockShape::Nest {
            fixtures::mesh_nest(
                buffers,
                fx,
                fy,
                fz,
                top_layer,
                bottom_layer,
                side_layer,
                frame_count_f32,
                top_tint,
                bottom_tint,
                side_tint,
                &is_neighbor_solid,
            );
            continue;
        }
        if shape == BlockShape::Book {
            fixtures::mesh_book(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                frame_count_f32,
                side_tint,
            );
            continue;
        }
        if shape == BlockShape::BookOpen {
            fixtures::mesh_book_open(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                frame_count_f32,
                side_tint,
            );
            continue;
        }
        if shape == BlockShape::Explosive {
            fixtures::mesh_explosive(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                frame_count_f32,
                side_tint,
            );
            continue;
        }
        if shape == BlockShape::CobwebArch {
            fixtures::mesh_cobweb_arch(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                frame_count_f32,
                side_tint,
            );
            continue;
        }
        if shape == BlockShape::CoralFan {
            let fan_orient = if voxel == Voxel::CobwebFloor {
                0
            } else {
                orientation
            };
            fixtures::mesh_coral_fan(
                buffers,
                fx,
                fy,
                fz,
                fan_orient,
                side_layer,
                frame_count_f32,
                side_tint,
            );
            if voxel.is_coral_fan() {
                mesh_waterlogged_envelope(
                    world,
                    transparent_buffers,
                    Voxel::LiquidWater,
                    world_voxel,
                    fx,
                    fy,
                    fz,
                    textures,
                );
            }
            continue;
        }
        if voxel.is_speleothem() || shape == BlockShape::Speleothem {
            let (dir, piece) = determine_speleothem_part(world, world_voxel, voxel);
            let layer = if let Some(layers) = textures.get_speleothem_layers(voxel) {
                match (dir, piece) {
                    (SpeleothemDirection::Down, SpeleothemPiece::Base) => layers.down_base,
                    (SpeleothemDirection::Down, SpeleothemPiece::Frustum) => layers.down_frustum,
                    (SpeleothemDirection::Down, SpeleothemPiece::Middle) => layers.down_middle,
                    (SpeleothemDirection::Down, SpeleothemPiece::Tip) => layers.down_tip,
                    (SpeleothemDirection::Down, SpeleothemPiece::TipMerge) => layers.down_tip_merge,
                    (SpeleothemDirection::Up, SpeleothemPiece::Base) => layers.up_base,
                    (SpeleothemDirection::Up, SpeleothemPiece::Frustum) => layers.up_frustum,
                    (SpeleothemDirection::Up, SpeleothemPiece::Middle) => layers.up_middle,
                    (SpeleothemDirection::Up, SpeleothemPiece::Tip) => layers.up_tip,
                    (SpeleothemDirection::Up, SpeleothemPiece::TipMerge) => layers.up_tip_merge,
                }
            } else {
                side_layer
            };
            mesh_speleothem(
                buffers,
                fx,
                fy,
                fz,
                dir,
                piece,
                layer,
                frame_count_f32,
                [1.0, 1.0, 1.0, 1.0],
            );
            continue;
        }
        if voxel.is_bamboo() || shape == BlockShape::Bamboo {
            let is_neighbor_bamboo = |offset: IVec3| -> bool {
                let neighbor_pos = world_voxel + offset;
                world.get_voxel(neighbor_pos).is_some_and(|v| v.is_bamboo())
            };
            let cull_top = is_neighbor_bamboo(IVec3::Y) || is_neighbor_solid(IVec3::Y);
            let cull_bottom = is_neighbor_bamboo(IVec3::NEG_Y) || is_neighbor_solid(IVec3::NEG_Y);
            mesh_bamboo(
                buffers,
                fx,
                fy,
                fz,
                side_layer,
                top_layer,
                bottom_layer,
                frame_count_f32,
                side_tint,
                top_tint,
                bottom_tint,
                cull_top,
                cull_bottom,
            );
            continue;
        }
        if matches!(
            voxel,
            Voxel::CropMelonStemAttached | Voxel::CropPumpkinStemAttached
        ) {
            let target_fruit = if voxel == Voxel::CropMelonStemAttached {
                Voxel::MelonBlock
            } else {
                Voxel::PumpkinBlock
            };
            let stem_orient = if world.get_voxel(world_voxel + IVec3::X) == Some(target_fruit) {
                0
            } else if world.get_voxel(world_voxel + IVec3::NEG_X) == Some(target_fruit) {
                1
            } else if world.get_voxel(world_voxel + IVec3::Z) == Some(target_fruit) {
                2
            } else if world.get_voxel(world_voxel + IVec3::NEG_Z) == Some(target_fruit) {
                3
            } else {
                orientation % 4
            };
            mesh_attached_stem(
                buffers,
                fx,
                fy,
                fz,
                stem_orient,
                side_layer,
                frame_count_f32,
                side_tint,
            );
            continue;
        }
        if voxel.is_cross_billboard() || shape == BlockShape::CrossBillboard {
            let (cross_layer, cross_orient) = if voxel == Voxel::VegeRootlet && orientation == 1 {
                (top_layer, 0)
            } else {
                (side_layer, orientation)
            };
            mesh_cross_billboard_oriented(
                buffers,
                fx,
                fy,
                fz,
                cross_orient,
                cross_layer,
                frame_count_f32,
                side_tint,
            );
            if voxel.id().ends_with("_sapling")
                && world
                    .get_voxel(world_voxel - IVec3::Y)
                    .is_some_and(Voxel::is_solid_opaque)
                && let Some(patch) = textures.dirt_patch_overlay
            {
                let mut h = (world_voxel.x as u32).wrapping_mul(0x85EB_CA6B);
                h ^= (world_voxel.y as u32).wrapping_mul(0xC2B2_AE35);
                h ^= (world_voxel.z as u32).wrapping_mul(0x27D4_EB2D);
                h ^= h >> 16;
                let patch_layer =
                    patch.start_layer + (h % patch.variant_count.max(1) as u32) as u16;
                let py = fy + 0.004;
                push_quad_face_uvs(
                    buffers,
                    [
                        [fx, py, fz + 1.0],
                        [fx + 1.0, py, fz + 1.0],
                        [fx + 1.0, py, fz],
                        [fx, py, fz],
                    ],
                    [0.0, 1.0, 0.0],
                    patch_layer,
                    1.0,
                    [1.0, 1.0, 1.0, 1.0],
                    [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
                );
            }
            if voxel.is_marine_flora() || voxel.is_coral_plant() || voxel.is_coral_fan() {
                mesh_waterlogged_envelope(
                    world,
                    transparent_buffers,
                    Voxel::LiquidWater,
                    world_voxel,
                    fx,
                    fy,
                    fz,
                    textures,
                );
            }
            continue;
        }
        if shape == BlockShape::FlatPad {
            let on_water = matches!(
                voxel,
                Voxel::LilyPad
                    | Voxel::Duckweed
                    | Voxel::VictoriaAmazonica
                    | Voxel::WaterLiliesPink
                    | Voxel::WaterLiliesWhite
                    | Voxel::WaterLiliesYellow
            ) && world
                .get_voxel(world_voxel - IVec3::Y)
                .is_some_and(Voxel::is_water);
            mesh_flat_pad(
                buffers,
                world_voxel,
                on_water,
                fx,
                fy,
                fz,
                voxel,
                orientation,
                side_layer,
                frame_count_f32,
                top_tint,
                textures,
            );
            continue;
        }
        if shape == BlockShape::WallDecal {
            let mut decal_tint = top_tint;
            decal_tint[3] = 2.4;
            mesh_wall_decal(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                frame_count_f32,
                decal_tint,
            );
            continue;
        }
        if shape == BlockShape::Cactus {
            let is_neighbor_cactus_or_opaque = |offset: IVec3| -> bool {
                let neighbor_pos = world_voxel + offset;
                world
                    .get_voxel(neighbor_pos)
                    .is_some_and(|v| v == Voxel::WildCactus || v.is_solid_opaque())
            };
            mesh_cactus(
                buffers,
                fx,
                fy,
                fz,
                top_layer,
                bottom_layer,
                side_layer,
                frame_count_f32,
                top_tint,
                bottom_tint,
                side_tint,
                &is_neighbor_cactus_or_opaque,
            );
            continue;
        }
        let (box_a, maybe_box_b) = shape.local_boxes(orientation);
        match shape {
            BlockShape::Torch
            | BlockShape::Basket
            | BlockShape::Pebble
            | BlockShape::PebbleCluster
            | BlockShape::Bamboo
            | BlockShape::CrossBillboard
            | BlockShape::FlatPad
            | BlockShape::WallDecal
            | BlockShape::Cactus
            | BlockShape::Rubble
            | BlockShape::Speleothem
            | BlockShape::StickPile
            | BlockShape::CocoaPod
            | BlockShape::HangingFruit
            | BlockShape::Campfire
            | BlockShape::FlowerPot
            | BlockShape::Globe
            | BlockShape::Candle
            | BlockShape::Mushroom
            | BlockShape::CoralFan
            | BlockShape::CeramicPot
            | BlockShape::Bucket
            | BlockShape::RecessedBox
            | BlockShape::Book
            | BlockShape::BookOpen
            | BlockShape::Explosive
            | BlockShape::CobwebArch
            | BlockShape::Nest => unreachable!(),
            BlockShape::Full | BlockShape::Column | BlockShape::Cocoon | BlockShape::Carpet => {
                mesh_column_cocoon(
                    world,
                    world_voxel,
                    buffers,
                    voxel,
                    shape,
                    orientation,
                    fx,
                    fy,
                    fz,
                    box_a,
                    top_layer,
                    bottom_layer,
                    side_layer,
                    frame_count_f32,
                    top_tint,
                    bottom_tint,
                    side_tint,
                    &is_neighbor_solid,
                    is_grass,
                );
            }
            BlockShape::Slab => {
                mesh_slab(
                    world,
                    voxel,
                    is_transparent_pass,
                    transparent_buffers,
                    opaque_buffers,
                    chunk,
                    x,
                    y,
                    z,
                    orientation,
                    fx,
                    fy,
                    fz,
                    box_a,
                    top_layer,
                    bottom_layer,
                    side_layer,
                    frame_count_f32,
                    top_tint,
                    bottom_tint,
                    side_tint,
                    &is_neighbor_solid,
                    is_turf,
                    textures,
                    world_voxel,
                );
                if let Some(fluid_voxel) = submerged_fluid_for(world, world_voxel, voxel) {
                    let fluid_buf = if fluid_voxel.is_fluid_opaque() {
                        &mut *opaque_buffers
                    } else {
                        &mut *transparent_buffers
                    };
                    mesh_waterlogged_envelope(
                        world,
                        fluid_buf,
                        fluid_voxel,
                        world_voxel,
                        fx,
                        fy,
                        fz,
                        textures,
                    );
                }
            }
            BlockShape::Stair => {
                mesh_stair(
                    world,
                    world_voxel,
                    voxel,
                    textures,
                    buffers,
                    fx,
                    fy,
                    fz,
                    orientation,
                    box_a,
                    maybe_box_b,
                    top_layer,
                    bottom_layer,
                    side_layer,
                    frame_count_f32,
                    top_tint,
                    bottom_tint,
                    side_tint,
                    &is_neighbor_solid,
                    is_turf,
                );
                if let Some(fluid_voxel) = submerged_fluid_for(world, world_voxel, voxel) {
                    let fluid_buf = if fluid_voxel.is_fluid_opaque() {
                        &mut *opaque_buffers
                    } else {
                        &mut *transparent_buffers
                    };
                    mesh_waterlogged_envelope(
                        world,
                        fluid_buf,
                        fluid_voxel,
                        world_voxel,
                        fx,
                        fy,
                        fz,
                        textures,
                    );
                }
            }
        }
    }
}
