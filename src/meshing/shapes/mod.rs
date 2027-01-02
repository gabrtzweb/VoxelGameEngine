pub mod crystal;
pub mod fixtures;
pub mod helpers;
pub mod mushroom;
pub mod pillars_walls;
pub mod slabs_stairs;

pub use crystal::*;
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

#[inline]
fn supports_contact_micro_ao(voxel: Voxel, shape: BlockShape) -> bool {
    voxel.is_crystal_cluster()
        || matches!(
            shape,
            BlockShape::OreCluster
                | BlockShape::Rubble
                | BlockShape::Pebble
                | BlockShape::PebbleCluster
                | BlockShape::Speleothem
                | BlockShape::FlowerPot
                | BlockShape::FlowerPotLarge
                | BlockShape::Bucket
                | BlockShape::Candle
                | BlockShape::CeramicPot
                | BlockShape::Campfire
                | BlockShape::Mushroom
                | BlockShape::Gravestone
                | BlockShape::Lantern
                | BlockShape::Book
                | BlockShape::BookOpen
                | BlockShape::Globe
                | BlockShape::Explosive
                | BlockShape::Poop
                | BlockShape::Barnacles
                | BlockShape::SeaUrchin
                | BlockShape::SeaPickle
                | BlockShape::GiantClam
                | BlockShape::Spire
                | BlockShape::StickPile
                | BlockShape::RecessedBox
                | BlockShape::Column
                | BlockShape::BanyanRoot
                | BlockShape::Aloe
                | BlockShape::JungleBrake
                | BlockShape::ElephantEar
                | BlockShape::FlowerBasal
                | BlockShape::FlowerRosette
                | BlockShape::FlowerSplayed
                | BlockShape::FlowerStar
                | BlockShape::Basket
                | BlockShape::Nest
                | BlockShape::Chain
        )
}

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
        if voxel.is_empty() || shape == BlockShape::Full || voxel.is_leaves() {
            continue;
        }
        let world_voxel = chunk_voxel_origin + IVec3::new(x as i32, y as i32, z as i32);
        let start_v = opaque_buffers.positions.len();
        mesh_single_shaped_voxel(
            world,
            chunk,
            x,
            y,
            z,
            voxel,
            shape,
            orientation,
            world_voxel,
            textures,
            opaque_buffers,
            transparent_buffers,
        );
        // Grounded 3D contact micro-AO darkening the bottom 0.32m of decorative/3D props
        if supports_contact_micro_ao(voxel, shape)
            && !voxel.is_light()
            && world
                .get_voxel(world_voxel - IVec3::Y)
                .is_some_and(|v| v.is_solid_opaque())
        {
            let base_y = y as f32;
            for vi in start_v..opaque_buffers.positions.len() {
                let rel_y = (opaque_buffers.positions[vi][1] / crate::world::VOXEL_SIZE) - base_y;
                if (-0.02..0.32).contains(&rel_y) {
                    let t = (rel_y.max(0.0) / 0.32).clamp(0.0, 1.0);
                    let s = t * t * (3.0 - 2.0 * t);
                    let mul = 0.50 + 0.50 * s;
                    let c = &mut opaque_buffers.colors[vi];
                    c[0] *= mul;
                    c[1] *= mul;
                    c[2] *= mul;
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn mesh_single_shaped_voxel(
    world: &impl VoxelAccess,
    chunk: &Chunk,
    x: usize,
    y: usize,
    z: usize,
    voxel: Voxel,
    shape: BlockShape,
    orientation: u8,
    world_voxel: IVec3,
    textures: &VoxelTextureRegistry,
    opaque_buffers: &mut MeshBuffers,
    transparent_buffers: &mut MeshBuffers,
) {
    {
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
        let base_frame_count = if voxel.is_light() && voxel != Voxel::AquaSeaPickle {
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
                | Voxel::CobwebHangingBody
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
            return;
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
            return;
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
            return;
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
            return;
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
            return;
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
            return;
        }
        if voxel.is_hanging_fruit() || shape == BlockShape::HangingFruit {
            if voxel.is_hanging_coconut() {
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
            } else {
                mesh_hanging_tree_fruit(
                    buffers,
                    voxel,
                    fx,
                    fy,
                    fz,
                    side_layer,
                    frame_count_f32,
                    side_tint,
                );
            }
            return;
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
            return;
        }
        if shape == BlockShape::FlowerPot {
            let (dirt_layer, _) =
                textures.get_face_texture_info(voxel, world_voxel, FaceDirection::PositiveY);
            let potted_layer = voxel.resolve_potted_plant(orientation).map(|plant| {
                let (l, fc) =
                    textures.get_face_texture_info(plant, world_voxel, FaceDirection::PositiveX);
                (l, fc as f32)
            });
            fixtures::mesh_flower_pot(buffers, fx, fy, fz, side_layer, dirt_layer, potted_layer);
            return;
        }
        if shape == BlockShape::FlowerPotLarge {
            let (dirt_layer, _) =
                textures.get_face_texture_info(voxel, world_voxel, FaceDirection::PositiveY);
            let potted_layers = voxel.resolve_potted_plant(orientation).map(|body| {
                let tip = body.double_tall_top_partner().unwrap_or(body);
                let (bl, bfc) =
                    textures.get_face_texture_info(body, world_voxel, FaceDirection::PositiveX);
                let (tl, tfc) =
                    textures.get_face_texture_info(tip, world_voxel, FaceDirection::PositiveX);
                ((bl, bfc as f32), (tl, tfc as f32))
            });
            fixtures::mesh_flower_pot_large(
                buffers,
                fx,
                fy,
                fz,
                side_layer,
                dirt_layer,
                potted_layers,
            );
            return;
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
            return;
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
                    orientation,
                    voxel == Voxel::CandleLit,
                    side_layer,
                    textures.torch_flame,
                );
            }
            return;
        }
        if shape == BlockShape::Shelf {
            fixtures::mesh_shelf(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                voxel == Voxel::MushroomShelf,
                side_layer,
                top_layer,
                frame_count_f32,
            );
            if voxel.is_shelf_coral_const()
                && let Some(fluid_voxel) = submerged_fluid_for(world, world_voxel, voxel)
            {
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
            return;
        }
        if shape == BlockShape::Barnacles {
            fixtures::mesh_barnacles(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                frame_count_f32,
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
            return;
        }
        if shape == BlockShape::SeaUrchin {
            fixtures::mesh_sea_urchin(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                frame_count_f32,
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
            return;
        }
        if shape == BlockShape::SeaPickle {
            let fluid_opt = submerged_fluid_for(world, world_voxel, voxel);
            let is_underwater = fluid_opt.is_some_and(Voxel::is_water);
            fixtures::mesh_sea_pickle(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                is_underwater,
                side_layer,
                frame_count_f32,
            );
            if let Some(fluid_voxel) = fluid_opt {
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
            return;
        }
        if shape == BlockShape::FanWorm {
            fixtures::mesh_fan_worm(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                top_layer,
                frame_count_f32,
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
            return;
        }
        if shape == BlockShape::Spire {
            let same_above = world.get_voxel(world_voxel + IVec3::Y) == Some(voxel);
            let spire_layer = if same_above { bottom_layer } else { side_layer };
            mesh_cross_billboard_oriented(
                buffers,
                fx,
                fy,
                fz,
                0,
                spire_layer,
                frame_count_f32,
                [1.0, 1.0, 1.0, 6.0],
            );
            if voxel == Voxel::CypressKnee
                && let Some(fluid_voxel) = submerged_fluid_for(world, world_voxel, voxel)
            {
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
            return;
        }
        if shape == BlockShape::ConnectedSheet {
            if let Some(ref sheets) = textures.connected_sheets {
                fixtures::mesh_connected_sheet(
                    world,
                    world_voxel,
                    buffers,
                    voxel,
                    shape,
                    orientation,
                    fx,
                    fy,
                    fz,
                    sheets,
                    tint,
                );
            }
            if voxel == Voxel::AquaAlgae
                && let Some(fluid_voxel) = submerged_fluid_for(world, world_voxel, voxel)
            {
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
            return;
        }
        if shape == BlockShape::BanyanRoot {
            let above_same = world.get_voxel(world_voxel + IVec3::Y) == Some(voxel);
            let below_same = world.get_voxel(world_voxel - IVec3::Y) == Some(voxel);
            let below2_same = world.get_voxel(world_voxel - IVec3::Y * 2) == Some(voxel);
            let grounded = world
                .get_voxel(world_voxel - IVec3::Y)
                .is_some_and(Voxel::is_solid_opaque);
            let segment = if !below_same {
                if grounded { 4 } else { 3 }
            } else if !above_same {
                0
            } else if !below2_same {
                2
            } else {
                1
            };
            let (root_layer, root_fc) = textures.get_banyan_root_layer(segment, world_voxel);
            mesh_cross_billboard_oriented(
                buffers,
                fx,
                fy,
                fz,
                0,
                root_layer,
                root_fc as f32,
                [1.0, 1.0, 1.0, 6.0],
            );
            return;
        }
        if shape == BlockShape::Poop {
            fixtures::mesh_poop_pile(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                frame_count_f32,
            );
            return;
        }
        if shape == BlockShape::JungleBrake {
            fixtures::mesh_jungle_brake(
                buffers,
                fx,
                fy,
                fz,
                side_layer,
                top_layer,
                frame_count_f32,
                side_tint,
            );
            return;
        }
        if shape == BlockShape::ElephantEar {
            if let Some(ee) = textures.elephant_ear {
                fixtures::mesh_elephant_ear(
                    buffers,
                    fx,
                    fy,
                    fz,
                    orientation,
                    voxel == Voxel::VegeElephantEarTop,
                    ee,
                    frame_count_f32,
                    side_tint,
                );
            }
            return;
        }
        if shape == BlockShape::Clover {
            fixtures::mesh_clover(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                bottom_layer,
                top_layer,
                frame_count_f32,
                side_tint,
            );
            return;
        }
        if shape == BlockShape::FlowerBed {
            fixtures::mesh_flower_bed(
                buffers,
                fx,
                fy,
                fz,
                voxel.is_wall_flower_bed_const(),
                orientation,
                side_layer,
                bottom_layer,
                frame_count_f32,
            );
            return;
        }
        if shape == BlockShape::Aloe {
            fixtures::mesh_aloe(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                frame_count_f32,
            );
            return;
        }
        if shape == BlockShape::FlowerStar {
            fixtures::mesh_flower_star(buffers, fx, fy, fz, side_layer, frame_count_f32);
            return;
        }
        if shape == BlockShape::FlowerSplayed {
            fixtures::mesh_flower_splayed(buffers, fx, fy, fz, side_layer, frame_count_f32);
            return;
        }
        if shape == BlockShape::FlowerRosette {
            fixtures::mesh_flower_rosette(buffers, fx, fy, fz, side_layer, frame_count_f32);
            return;
        }
        if shape == BlockShape::FlowerBasal {
            fixtures::mesh_flower_basal(
                buffers,
                fx,
                fy,
                fz,
                side_layer,
                top_layer,
                voxel == Voxel::FlowerPoppy,
                frame_count_f32,
            );
            return;
        }
        if shape == BlockShape::FlowerEpiphyte {
            fixtures::mesh_flower_epiphyte(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                top_layer,
                bottom_layer,
                frame_count_f32,
            );
            return;
        }
        if shape == BlockShape::GiantClam {
            fixtures::mesh_giant_clam(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                top_layer,
                frame_count_f32,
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
            return;
        }
        if shape == BlockShape::PalmSkirt {
            fixtures::mesh_palm_skirt(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                voxel == Voxel::PalmSkirtTip,
                side_layer,
                top_layer,
                frame_count_f32,
            );
            return;
        }
        if voxel.is_mushroom() || shape == BlockShape::Mushroom {
            mushroom::mesh_mushroom(buffers, world_voxel, fx, fy, fz, voxel, side_layer);
            return;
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
            return;
        }
        if shape == BlockShape::Bucket {
            let fluid_code = orientation >> 2;
            let liquid_surface = Voxel::bucket_code_to_fluid(fluid_code).map(|fluid_v| {
                let (liq_layer, liq_fc) =
                    textures.get_face_texture_info(fluid_v, world_voxel, FaceDirection::PositiveY);
                let fc_f32 = if fluid_v.is_light() {
                    -(liq_fc.max(1) as f32)
                } else {
                    liq_fc.max(1) as f32
                };
                let mut liq_tint = fluid_v.tint_color_at(world_voxel);
                liq_tint[3] = 1.0;
                (liq_layer, fc_f32, liq_tint)
            });
            fixtures::mesh_bucket(
                buffers,
                fx,
                fy,
                fz,
                orientation & 3,
                side_layer,
                frame_count_f32,
                top_tint,
                liquid_surface,
            );
            return;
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
            return;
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
            return;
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
            return;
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
            return;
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
            return;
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
            return;
        }
        if shape == BlockShape::Chain {
            let overhead_ext_px = if orientation.is_multiple_of(3) {
                hanging_overhead_ext_px(world, world_voxel)
            } else {
                0.0
            };
            let pendulum_top_depth = hanging_pendulum_depth(world, world_voxel);
            let connections = chain_connections(world, world_voxel);
            fixtures::mesh_iron_chain(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                frame_count_f32,
                side_tint,
                overhead_ext_px,
                pendulum_top_depth,
                connections,
            );
            return;
        }
        if shape == BlockShape::Lantern {
            let overhead_ext_px = if orientation % 2 == 1 {
                hanging_overhead_ext_px(world, world_voxel)
            } else {
                0.0
            };
            let pendulum_top_depth = hanging_pendulum_depth(world, world_voxel);
            fixtures::mesh_iron_lantern(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                frame_count_f32,
                side_tint,
                overhead_ext_px,
                pendulum_top_depth,
            );
            return;
        }
        if shape == BlockShape::Gravestone {
            fixtures::mesh_gravestone(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                side_layer,
                frame_count_f32,
                side_tint,
            );
            return;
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
            return;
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
            return;
        }
        if voxel.is_bamboo() || shape == BlockShape::Bamboo {
            let is_neighbor_bamboo = |offset: IVec3| -> bool {
                let neighbor_pos = world_voxel + offset;
                world.get_voxel(neighbor_pos).is_some_and(|v| v.is_bamboo())
            };
            let cull_top = is_neighbor_bamboo(IVec3::Y) || is_neighbor_solid(IVec3::Y);
            let cull_bottom = is_neighbor_bamboo(IVec3::NEG_Y) || is_neighbor_solid(IVec3::NEG_Y);

            // Deterministic XZ stalk offset shared across the entire vertical column
            let (offset_x, offset_z) =
                BlockShape::bamboo_column_offset(world_voxel.x, world_voxel.z);

            let mut above_count = 0usize;
            while above_count < 3 && is_neighbor_bamboo(IVec3::Y * (above_count as i32 + 1)) {
                above_count += 1;
            }
            let mut below_count = 0usize;
            while below_count < 12 && is_neighbor_bamboo(IVec3::NEG_Y * (below_count as i32 + 1)) {
                below_count += 1;
            }
            let total_height = below_count + 1 + above_count;
            let (leaf_layer, is_large_leaves) = if total_height == 1 {
                (textures.bamboo_single_leaf.map(|i| i.start_layer), false)
            } else if total_height <= 3 && above_count == 0 {
                (textures.bamboo_small_leaves.map(|i| i.start_layer), false)
            } else if total_height >= 4 && above_count <= 1 {
                (textures.bamboo_large_leaves.map(|i| i.start_layer), true)
            } else if total_height >= 4 && above_count == 2 {
                (textures.bamboo_small_leaves.map(|i| i.start_layer), false)
            } else {
                (None, false)
            };

            mesh_bamboo(
                buffers,
                fx,
                fy,
                fz,
                offset_x,
                offset_z,
                side_layer,
                top_layer,
                bottom_layer,
                leaf_layer,
                is_large_leaves,
                frame_count_f32,
                side_tint,
                top_tint,
                bottom_tint,
                cull_top,
                cull_bottom,
            );
            return;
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
            mesh_attached_stem_leaves(buffers, fx, fy, fz, voxel, textures, side_tint);
            return;
        }
        if mesh_3d_crop(
            buffers,
            voxel,
            world_voxel,
            fx,
            fy,
            fz,
            orientation,
            side_layer,
            frame_count_f32,
            side_tint,
            textures,
        ) {
            return;
        }
        if voxel.id().ends_with("_branch") {
            let ext_dir = match orientation % 6 {
                0 => IVec3::Z,
                1 => IVec3::NEG_Z,
                2 => IVec3::X,
                3 => IVec3::NEG_X,
                4 => IVec3::Y,
                _ => IVec3::NEG_Y,
            };
            let mut dist_to_tip: u8 = 0;
            while dist_to_tip < 3
                && world
                    .get_voxel(world_voxel + ext_dir * (dist_to_tip as i32 + 1))
                    .is_some_and(|v| v.id().ends_with("_branch"))
            {
                dist_to_tip += 1;
            }
            // Compute 6-way connection mask for seamless L/T/cross joints between branches
            let dirs: [(u8, IVec3); 6] = [
                (0, IVec3::Z),
                (1, IVec3::NEG_Z),
                (2, IVec3::X),
                (3, IVec3::NEG_X),
                (4, IVec3::Y),
                (5, IVec3::NEG_Y),
            ];
            let mut connect_mask: u8 = 0;
            for (d, dir) in dirs {
                if dir != ext_dir
                    && dir != -ext_dir
                    && world
                        .get_voxel(world_voxel + dir)
                        .is_some_and(|v| v.id().ends_with("_branch"))
                {
                    connect_mask |= 1 << d;
                }
            }
            let log_voxel = match voxel.id() {
                "tree_acacia_branch" => Some(Voxel::AcaciaLog),
                "tree_birch_branch" => Some(Voxel::BirchLog),
                "tree_cherry_branch" => Some(Voxel::CherryLog),
                "tree_mahogany_branch" => Some(Voxel::MahoganyLog),
                "tree_mangrove_branch" => Some(Voxel::MangroveLog),
                "tree_maple_branch" => Some(Voxel::MapleLog),
                "tree_oak_branch" => Some(Voxel::OakLog),
                "tree_palm_branch" => Some(Voxel::PalmLog),
                "tree_pine_branch" => Some(Voxel::PineLog),
                "tree_willow_branch" => Some(Voxel::WillowLog),
                "tree_yew_branch" => Some(Voxel::YewLog),
                "tree_roots_branch" => Some(Voxel::RootswoodLog),
                "tree_charred_branch" => Some(Voxel::CharredLog),
                "tree_driftwood_branch" => Some(Voxel::DriftwoodLog),
                "tree_cypress_branch" => Some(Voxel::CypressLog),
                "tree_banyan_branch" => Some(Voxel::BanyanLog),
                _ => None,
            };
            let bark_layer = log_voxel
                .map(|lv| {
                    textures
                        .get_face_texture_info(lv, world_voxel, FaceDirection::PositiveX)
                        .0
                })
                .unwrap_or(side_layer);
            fixtures::mesh_tree_branch(
                buffers,
                fx,
                fy,
                fz,
                orientation,
                dist_to_tip,
                connect_mask,
                bark_layer,
                side_layer,
                frame_count_f32,
                side_tint,
            );
            return;
        }
        if matches!(voxel, Voxel::WildSugarCaneBody | Voxel::WildSugarCaneTip) {
            let is_cane =
                |v: Voxel| matches!(v, Voxel::WildSugarCaneBody | Voxel::WildSugarCaneTip);
            let mut below_count = 0usize;
            while below_count < 8
                && world
                    .get_voxel(world_voxel - IVec3::Y * (below_count as i32 + 1))
                    .is_some_and(is_cane)
            {
                below_count += 1;
            }
            let mut above_count = 0usize;
            while above_count < 8
                && world
                    .get_voxel(world_voxel + IVec3::Y * (above_count as i32 + 1))
                    .is_some_and(is_cane)
            {
                above_count += 1;
            }
            let total_height = below_count + 1 + above_count;
            let show_leaves = if total_height == 1 {
                true
            } else if total_height <= 3 {
                above_count == 0
            } else if total_height == 4 {
                above_count <= 1 && below_count > 0
            } else {
                above_count <= 2 && below_count > 0
            };
            fixtures::mesh_sugarcane_3d(
                buffers,
                world_voxel,
                fx,
                fy,
                fz,
                voxel == Voxel::WildSugarCaneTip,
                show_leaves,
                side_layer,
                textures.sugarcane_leaves,
                frame_count_f32,
                side_tint,
            );
            return;
        }
        if voxel.is_crystal_cluster() {
            let eff_frames = if is_shape_underwater {
                (frame_count.max(1) as f32) + 4096.0
            } else {
                frame_count.max(1) as f32
            };
            crystal::mesh_crystal_cluster_3d(
                buffers,
                fx,
                fy,
                fz,
                world_voxel,
                voxel,
                orientation,
                side_layer,
                eff_frames,
            );
            return;
        }
        if voxel.is_ore_cluster() || shape == BlockShape::OreCluster {
            let eff_frames = if is_shape_underwater {
                (frame_count.max(1) as f32) + 4096.0
            } else {
                frame_count.max(1) as f32
            };
            crystal::mesh_ore_cluster_3d(
                buffers,
                fx,
                fy,
                fz,
                world_voxel,
                voxel,
                orientation,
                side_layer,
                eff_frames,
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
            return;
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
            if voxel == Voxel::VegeSedgeGrassBody || voxel == Voxel::VegeCottongrass {
                // Untinted overlay rendered right over the tinted base
                mesh_cross_billboard_oriented(
                    buffers,
                    fx,
                    fy + 0.002,
                    fz,
                    cross_orient,
                    top_layer,
                    frame_count_f32,
                    [1.0, 1.0, 1.0, 5.0],
                );
            }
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
            return;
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
                    | Voxel::AquaConferva
                    | Voxel::AquaDwarfLilyPad
                    | Voxel::VegeLeafLitter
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
            if matches!(voxel, Voxel::AquaSeaShells | Voxel::AquaDeadAlgae)
                && let Some(fluid_voxel) = submerged_fluid_for(world, world_voxel, voxel)
            {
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
            return;
        }
        if shape == BlockShape::WallDecal {
            let mut decal_tint = top_tint;
            decal_tint[3] = 2.4;
            if matches!(
                voxel,
                Voxel::VegeVines | Voxel::VegeMossVines | Voxel::VegeArcticMossVines
            ) {
                let flap_layer = if voxel == Voxel::VegeVines {
                    textures
                        .vine_flaps
                        .map(|f| f.start_layer)
                        .unwrap_or(side_layer)
                } else {
                    side_layer
                };
                let has_air_below = world
                    .get_voxel(world_voxel - IVec3::Y)
                    .is_some_and(Voxel::is_empty);
                mesh_fresh_vines(
                    buffers,
                    fx,
                    fy,
                    fz,
                    orientation,
                    side_layer,
                    flap_layer,
                    has_air_below,
                    frame_count_f32,
                    decal_tint,
                );
            } else {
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
            }
            return;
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
            return;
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
            | BlockShape::FlowerPotLarge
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
            | BlockShape::Chain
            | BlockShape::Lantern
            | BlockShape::Gravestone
            | BlockShape::Nest
            | BlockShape::Shelf
            | BlockShape::Barnacles
            | BlockShape::SeaUrchin
            | BlockShape::SeaPickle
            | BlockShape::Poop
            | BlockShape::JungleBrake
            | BlockShape::ElephantEar
            | BlockShape::Clover
            | BlockShape::FlowerBed
            | BlockShape::GiantClam
            | BlockShape::Aloe
            | BlockShape::FlowerStar
            | BlockShape::FlowerSplayed
            | BlockShape::FlowerRosette
            | BlockShape::FlowerBasal
            | BlockShape::FlowerEpiphyte
            | BlockShape::FanWorm
            | BlockShape::Spire
            | BlockShape::BanyanRoot
            | BlockShape::ConnectedSheet
            | BlockShape::OreCluster
            | BlockShape::PalmSkirt => unreachable!(),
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

/// Meshes tree leaves using volumetric intersecting leaf cards:
/// 3 intersecting oversized double-sided planes per leaf voxel, deterministically tilted
/// around their orthogonal axes by ±8°..±38°, with outward spherical canopy normals and deep canopy AO.
pub fn mesh_bushy_leaves(
    world: &impl VoxelAccess,
    chunk: &Chunk,
    chunk_coordinate: IVec3,
    textures: &VoxelTextureRegistry,
    opaque_buffers: &mut MeshBuffers,
) {
    let chunk_voxel_origin = chunk_coordinate * CHUNK_SIZE as i32;
    let is_hybrid = textures.leaves_style == crate::core::LeavesStyle::Hybrid;
    let half: f32 = if is_hybrid { 0.78 } else { 0.86 };
    const ANGLES_DEG: [f32; 10] = [
        -38.0, -30.0, -22.0, -14.0, -8.0, 8.0, 14.0, 22.0, 30.0, 38.0,
    ];
    const UV_FULL: [[f32; 2]; 4] = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
    const UV_REV: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    const CARD_DIRS: [IVec3; 6] = [
        IVec3::X,
        IVec3::NEG_X,
        IVec3::Y,
        IVec3::NEG_Y,
        IVec3::Z,
        IVec3::NEG_Z,
    ];

    let rot_axis = |v: [f32; 3], axis: u8, angle_rad: f32| -> [f32; 3] {
        let (s, c) = angle_rad.sin_cos();
        match axis {
            0 => [v[0], v[1] * c - v[2] * s, v[1] * s + v[2] * c], // X
            1 => [v[0] * c + v[2] * s, v[1], -v[0] * s + v[2] * c], // Y
            _ => [v[0] * c - v[1] * s, v[0] * s + v[1] * c, v[2]], // Z
        }
    };

    for y in 0..CHUNK_SIZE {
        for z in 0..CHUNK_SIZE {
            for x in 0..CHUNK_SIZE {
                let voxel = chunk.get(x, y, z);
                if !voxel.is_leaves() {
                    continue;
                }
                let world_voxel = chunk_voxel_origin + IVec3::new(x as i32, y as i32, z as i32);

                let mut solid_neighbors = 0usize;
                let mut outward = Vec3::ZERO;
                for dir in CARD_DIRS {
                    let occupied = world
                        .get_voxel(world_voxel + dir)
                        .is_some_and(|adj| adj.is_leaves() || adj.is_solid_opaque());
                    if occupied {
                        solid_neighbors += 1;
                        outward -= dir.as_vec3();
                    } else {
                        outward += dir.as_vec3() * 0.35;
                    }
                }

                if (textures.leaf_culling || is_hybrid) && solid_neighbors == 6 {
                    continue;
                }

                let (layer, frame_count) = textures.get_bushy_leaf_info(voxel, world_voxel);
                let fc = frame_count.max(1) as f32;

                // Outward spherical canopy normal so shadow-facing sides face AWAY from Sun/Moon past shadow range
                let canopy_n = (outward + Vec3::new(0.0, 0.22, 0.0)).normalize_or(Vec3::Y);

                // Deep volumetric canopy self-occlusion AO
                let above1 = world
                    .get_voxel(world_voxel + IVec3::Y)
                    .is_some_and(|v| v.is_leaves() || v.is_solid_opaque());
                let above2 = world
                    .get_voxel(world_voxel + IVec3::Y * 2)
                    .is_some_and(|v| v.is_leaves() || v.is_solid_opaque());
                let below_air = !world
                    .get_voxel(world_voxel - IVec3::Y)
                    .is_some_and(|v| v.is_leaves() || v.is_solid_opaque());
                let mut ao = 1.0 - (solid_neighbors as f32) * 0.055;
                if above1 {
                    ao -= 0.16;
                }
                if above1 && above2 {
                    ao -= 0.14;
                }
                if above1 && below_air {
                    ao -= 0.10;
                }
                let ao = ao.clamp(0.42, 1.0);

                let mut tint = voxel.tint_color_at(world_voxel);
                tint[0] *= ao;
                tint[1] *= ao;
                tint[2] *= ao;
                tint[3] = 3.0; // Type 3: leaf wind rustle + alpha-cutout shading

                let mut h = (world_voxel.x as u32).wrapping_mul(0x85EB_CA6B);
                h ^= (world_voxel.y as u32).wrapping_mul(0xC2B2_AE35);
                h ^= (world_voxel.z as u32).wrapping_mul(0x27D4_EB2D);
                h ^= h >> 16;
                h = h.wrapping_mul(0x1656_67B1);
                h ^= h >> 13;

                let jx = (((h & 0x0F) as f32) / 15.0 - 0.5) * 0.08;
                let jy = ((((h >> 4) & 0x0F) as f32) / 15.0 - 0.5) * 0.08;
                let jz = ((((h >> 8) & 0x0F) as f32) / 15.0 - 0.5) * 0.08;
                let cx = x as f32 + 0.5 + jx;
                let cy = y as f32 + 0.5 + jy;
                let cz = z as f32 + 0.5 + jz;

                let a1 = ANGLES_DEG[((h >> 12) as usize) % ANGLES_DEG.len()].to_radians();
                let a2 = ANGLES_DEG[((h >> 16) as usize) % ANGLES_DEG.len()].to_radians();
                let a3 = ANGLES_DEG[((h >> 20) as usize) % ANGLES_DEG.len()].to_radians();

                let ax1 = if ((h >> 24) & 1) == 0 { 0u8 } else { 2u8 }; // X or Z for up_down
                let ax2 = if ((h >> 25) & 1) == 0 { 0u8 } else { 1u8 }; // X or Y for north_south
                let ax3 = if ((h >> 26) & 1) == 0 { 1u8 } else { 2u8 }; // Y or Z for east_west

                let emit_card = |buf: &mut MeshBuffers,
                                 corners: [[f32; 3]; 4],
                                 base_normal: [f32; 3],
                                 axis: u8,
                                 angle: f32| {
                    let pts = corners.map(|c| {
                        let r = rot_axis(c, axis, angle);
                        [cx + r[0], cy + r[1], cz + r[2]]
                    });
                    let rn = Vec3::from_array(rot_axis(base_normal, axis, angle));
                    let nf = (canopy_n * 0.72 + rn * 0.28)
                        .normalize_or(canopy_n)
                        .to_array();
                    let nb = (canopy_n * 0.72 - rn * 0.28)
                        .normalize_or(canopy_n)
                        .to_array();
                    push_quad_face_uvs(buf, pts, nf, layer, fc, tint, UV_FULL);
                    push_quad_face_uvs(
                        buf,
                        [pts[3], pts[2], pts[1], pts[0]],
                        nb,
                        layer,
                        fc,
                        tint,
                        UV_REV,
                    );
                };

                // 1. Horizontal card (up_down)
                emit_card(
                    opaque_buffers,
                    [
                        [-half, 0.0, half],
                        [half, 0.0, half],
                        [half, 0.0, -half],
                        [-half, 0.0, -half],
                    ],
                    [0.0, 1.0, 0.0],
                    ax1,
                    a1,
                );
                // 2. Vertical north_south card
                emit_card(
                    opaque_buffers,
                    [
                        [-half, -half, 0.0],
                        [half, -half, 0.0],
                        [half, half, 0.0],
                        [-half, half, 0.0],
                    ],
                    [0.0, 0.0, 1.0],
                    ax2,
                    a2,
                );
                // 3. Vertical east_west card
                emit_card(
                    opaque_buffers,
                    [
                        [0.0, -half, -half],
                        [0.0, -half, half],
                        [0.0, half, half],
                        [0.0, half, -half],
                    ],
                    [1.0, 0.0, 0.0],
                    ax3,
                    a3,
                );
            }
        }
    }
}

fn is_hanging_ceiling_support(v: Voxel, s: BlockShape, o: u8) -> bool {
    (s == BlockShape::Full && v.is_solid_opaque())
        || (s == BlockShape::Column && matches!(o % 7, 0 | 5 | 6))
        || (s == BlockShape::Slab && o % 6 == 1)
        || (s == BlockShape::Stair && o % 8 >= 4)
        || (v == Voxel::DecoIronChain && !o.is_multiple_of(3))
}

fn hanging_overhead_ext_px(world: &impl VoxelAccess, world_voxel: IVec3) -> f32 {
    let above = world_voxel + IVec3::Y;
    let Some(v) = world.get_voxel(above) else {
        return 0.0;
    };
    if v == Voxel::Air || v == Voxel::DecoIronChain {
        return 0.0;
    }
    let (s, o) = world.get_shape(above);
    if s == BlockShape::Column && matches!(o % 7, 5 | 6) {
        4.0
    } else if (s == BlockShape::Slab && o % 6 == 1) || (s == BlockShape::Stair && o % 8 >= 4) {
        8.0
    } else {
        0.0
    }
}

fn chain_connections(world: &impl VoxelAccess, world_voxel: IVec3) -> [bool; 6] {
    let is_chain = |p: IVec3| world.get_voxel(p) == Some(Voxel::DecoIronChain);
    let below = world_voxel - IVec3::Y;
    let below_connected = is_chain(below)
        || (world.get_voxel(below) == Some(Voxel::DecoIronLantern) && {
            let (s, o) = world.get_shape(below);
            s == BlockShape::Lantern && o % 2 == 1
        });
    [
        is_chain(world_voxel + IVec3::X),
        is_chain(world_voxel - IVec3::X),
        is_chain(world_voxel + IVec3::Z),
        is_chain(world_voxel - IVec3::Z),
        is_chain(world_voxel + IVec3::Y),
        below_connected,
    ]
}

/// Returns `Some(steps_below_pivot)` when a vertical chain or hanging lantern hangs freely
/// from a top support with no lateral chain connections and nothing solid beneath it.
fn hanging_pendulum_depth(world: &impl VoxelAccess, world_voxel: IVec3) -> Option<f32> {
    let v0 = world.get_voxel(world_voxel)?;
    let (s0, o0) = world.get_shape(world_voxel);
    let is_vert_chain = |v: Voxel, s: BlockShape, o: u8| {
        v == Voxel::DecoIronChain && s == BlockShape::Chain && o.is_multiple_of(3)
    };
    let is_hang_lantern = |v: Voxel, s: BlockShape, o: u8| {
        v == Voxel::DecoIronLantern && s == BlockShape::Lantern && o % 2 == 1
    };
    if !is_vert_chain(v0, s0, o0) && !is_hang_lantern(v0, s0, o0) {
        return None;
    }

    // Walk up to find the top anchor and ensure no lateral chain ties this span down
    let mut steps_up = 0i32;
    let mut cur = world_voxel;
    let mut anchored = false;
    for _ in 0..12 {
        // Lateral horizontal chain stops free pendulum swing
        if [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z]
            .into_iter()
            .any(|off| world.get_voxel(cur + off) == Some(Voxel::DecoIronChain))
        {
            return None;
        }
        let up = cur + IVec3::Y;
        let Some(uv) = world.get_voxel(up) else {
            break;
        };
        let (us, uo) = world.get_shape(up);
        if is_vert_chain(uv, us, uo) {
            steps_up += 1;
            cur = up;
            continue;
        }
        anchored = is_hanging_ceiling_support(uv, us, uo);
        break;
    }
    if !anchored {
        return None;
    }

    // Walk down from world_voxel to ensure bottom hangs freely (air or dangling lantern)
    cur = world_voxel;
    for _ in 0..12 {
        let cv = world.get_voxel(cur)?;
        let (cs, co) = world.get_shape(cur);
        if is_hang_lantern(cv, cs, co) {
            let down = cur - IVec3::Y;
            let free_below = world.get_voxel(down).is_none_or(|dv| dv == Voxel::Air);
            return if free_below {
                Some(steps_up as f32)
            } else {
                None
            };
        }
        if [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z]
            .into_iter()
            .any(|off| world.get_voxel(cur + off) == Some(Voxel::DecoIronChain))
        {
            return None;
        }
        let down = cur - IVec3::Y;
        let Some(dv) = world.get_voxel(down) else {
            return Some(steps_up as f32);
        };
        if dv == Voxel::Air {
            return Some(steps_up as f32);
        }
        let (ds, do_) = world.get_shape(down);
        if is_vert_chain(dv, ds, do_) || is_hang_lantern(dv, ds, do_) {
            cur = down;
            continue;
        }
        return None;
    }
    None
}
