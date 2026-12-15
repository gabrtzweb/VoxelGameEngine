use bevy::prelude::IVec3;

use super::push_quad_face_uvs;
use crate::meshing::greedy::MeshBuffers;
use crate::world::Voxel;

/// Axis-aligned sub-box in 0..=16 voxel pixel coordinates with per-face UV rects.
/// `sides` order: `[north (-Z), east (+X), south (+Z), west (-X)]`.
struct MushroomBox {
    min: [f32; 3],
    max: [f32; 3],
    up: Option<[f32; 4]>,
    down: Option<[f32; 4]>,
    sides: [Option<[f32; 4]>; 4],
}

const RED_MUSHROOM_VARIANTS: &[&[MushroomBox]] = &[
    // red_mushroom.json
    &[
        MushroomBox {
            min: [11.0, 1.0, 9.0],
            max: [15.0, 3.0, 13.0],
            up: Some([10.0, 2.0, 14.0, 6.0]),
            down: Some([2.0, 0.0, 6.0, 4.0]),
            sides: [
                Some([2.0, 10.0, 6.0, 12.0]),
                Some([2.0, 10.0, 6.0, 12.0]),
                Some([2.0, 10.0, 6.0, 12.0]),
                Some([2.0, 10.0, 6.0, 12.0]),
            ],
        },
        MushroomBox {
            min: [3.0, 1.0, 2.0],
            max: [7.0, 4.0, 6.0],
            up: Some([2.0, 4.0, 6.0, 8.0]),
            down: Some([2.0, 0.0, 6.0, 4.0]),
            sides: [
                Some([2.0, 9.0, 6.0, 12.0]),
                Some([8.0, 10.0, 12.0, 13.0]),
                Some([2.0, 9.0, 6.0, 12.0]),
                Some([2.0, 9.0, 6.0, 12.0]),
            ],
        },
        MushroomBox {
            min: [4.0, 0.0, 3.0],
            max: [6.0, 2.0, 5.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([3.0, 11.0, 5.0, 13.0]),
                Some([3.0, 11.0, 5.0, 13.0]),
                Some([3.0, 11.0, 5.0, 13.0]),
                Some([3.0, 11.0, 5.0, 13.0]),
            ],
        },
        MushroomBox {
            min: [12.0, 0.0, 10.0],
            max: [14.0, 2.0, 12.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([3.0, 11.0, 5.0, 13.0]),
                Some([3.0, 11.0, 5.0, 13.0]),
                Some([3.0, 11.0, 5.0, 13.0]),
                Some([3.0, 11.0, 5.0, 13.0]),
            ],
        },
        MushroomBox {
            min: [7.0, 0.0, 13.0],
            max: [8.0, 1.0, 14.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
            ],
        },
        MushroomBox {
            min: [3.0, 0.0, 9.0],
            max: [4.0, 1.0, 10.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
            ],
        },
        MushroomBox {
            min: [11.0, 0.0, 4.0],
            max: [12.0, 1.0, 5.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
            ],
        },
        MushroomBox {
            min: [6.0, 1.0, 12.0],
            max: [9.0, 2.0, 15.0],
            up: Some([2.0, 5.0, 5.0, 8.0]),
            down: Some([3.0, 0.0, 6.0, 3.0]),
            sides: [
                Some([2.0, 9.0, 5.0, 10.0]),
                Some([3.0, 10.0, 6.0, 11.0]),
                Some([3.0, 9.0, 6.0, 10.0]),
                Some([3.0, 10.0, 6.0, 11.0]),
            ],
        },
        MushroomBox {
            min: [2.0, 1.0, 8.0],
            max: [5.0, 2.0, 11.0],
            up: Some([3.0, 5.0, 6.0, 8.0]),
            down: Some([3.0, 0.0, 6.0, 3.0]),
            sides: [
                Some([3.0, 9.0, 6.0, 10.0]),
                Some([2.0, 10.0, 5.0, 11.0]),
                Some([3.0, 10.0, 6.0, 11.0]),
                Some([2.0, 9.0, 5.0, 10.0]),
            ],
        },
        MushroomBox {
            min: [10.0, 1.0, 3.0],
            max: [13.0, 2.0, 6.0],
            up: Some([3.0, 4.0, 6.0, 7.0]),
            down: Some([3.0, 0.0, 6.0, 3.0]),
            sides: [
                Some([3.0, 9.0, 6.0, 10.0]),
                Some([2.0, 9.0, 5.0, 10.0]),
                Some([2.0, 9.0, 5.0, 10.0]),
                Some([2.0, 9.0, 5.0, 10.0]),
            ],
        },
    ],
    // red_mushroom1.json
    &[
        MushroomBox {
            min: [10.0, 1.0, 6.0],
            max: [14.0, 3.0, 10.0],
            up: Some([2.0, 4.0, 6.0, 8.0]),
            down: Some([2.0, 0.0, 6.0, 4.0]),
            sides: [
                Some([2.0, 10.0, 6.0, 12.0]),
                Some([2.0, 10.0, 6.0, 12.0]),
                Some([2.0, 10.0, 6.0, 12.0]),
                Some([2.0, 10.0, 6.0, 12.0]),
            ],
        },
        MushroomBox {
            min: [5.0, 4.0, 5.0],
            max: [11.0, 8.0, 11.0],
            up: Some([9.0, 1.0, 15.0, 7.0]),
            down: Some([2.0, 0.0, 6.0, 4.0]),
            sides: [
                Some([9.0, 9.0, 15.0, 13.0]),
                Some([9.0, 9.0, 15.0, 13.0]),
                Some([9.0, 9.0, 15.0, 13.0]),
                Some([9.0, 9.0, 15.0, 13.0]),
            ],
        },
        MushroomBox {
            min: [7.0, 0.0, 7.0],
            max: [9.0, 4.0, 9.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([3.0, 12.0, 5.0, 16.0]),
                Some([3.0, 12.0, 5.0, 16.0]),
                Some([3.0, 12.0, 5.0, 16.0]),
                Some([3.0, 12.0, 5.0, 16.0]),
            ],
        },
        MushroomBox {
            min: [11.0, 0.0, 7.0],
            max: [13.0, 2.0, 9.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([3.0, 11.0, 5.0, 13.0]),
                Some([3.0, 11.0, 5.0, 13.0]),
                Some([3.0, 11.0, 5.0, 13.0]),
                Some([3.0, 11.0, 5.0, 13.0]),
            ],
        },
        MushroomBox {
            min: [5.0, 0.0, 5.0],
            max: [6.0, 1.0, 6.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
            ],
        },
        MushroomBox {
            min: [7.0, 0.0, 11.0],
            max: [8.0, 1.0, 12.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
            ],
        },
        MushroomBox {
            min: [4.0, 1.0, 4.0],
            max: [7.0, 2.0, 7.0],
            up: Some([2.0, 4.0, 5.0, 7.0]),
            down: Some([3.0, 0.0, 6.0, 3.0]),
            sides: [
                Some([3.0, 9.0, 6.0, 10.0]),
                Some([2.0, 11.0, 5.0, 12.0]),
                Some([2.0, 11.0, 5.0, 12.0]),
                Some([3.0, 10.0, 6.0, 11.0]),
            ],
        },
        MushroomBox {
            min: [6.0, 1.0, 10.0],
            max: [9.0, 2.0, 13.0],
            up: Some([3.0, 5.0, 6.0, 8.0]),
            down: Some([3.0, 0.0, 6.0, 3.0]),
            sides: [
                Some([3.0, 9.0, 6.0, 10.0]),
                Some([2.0, 10.0, 5.0, 11.0]),
                Some([3.0, 10.0, 6.0, 11.0]),
                Some([2.0, 9.0, 5.0, 10.0]),
            ],
        },
    ],
    // red_mushroom2.json
    &[
        MushroomBox {
            min: [3.0, 3.0, 5.0],
            max: [7.0, 6.0, 9.0],
            up: Some([10.0, 2.0, 14.0, 6.0]),
            down: Some([2.0, 0.0, 6.0, 4.0]),
            sides: [
                Some([2.0, 9.0, 6.0, 12.0]),
                Some([2.0, 9.0, 6.0, 12.0]),
                Some([2.0, 9.0, 6.0, 12.0]),
                Some([2.0, 9.0, 6.0, 12.0]),
            ],
        },
        MushroomBox {
            min: [9.0, 1.0, 9.0],
            max: [13.0, 4.0, 13.0],
            up: Some([2.0, 4.0, 6.0, 8.0]),
            down: Some([2.0, 0.0, 6.0, 4.0]),
            sides: [
                Some([2.0, 9.0, 6.0, 12.0]),
                Some([2.0, 9.0, 6.0, 12.0]),
                Some([2.0, 9.0, 6.0, 12.0]),
                Some([2.0, 9.0, 6.0, 12.0]),
            ],
        },
        MushroomBox {
            min: [10.0, 0.0, 10.0],
            max: [12.0, 2.0, 12.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([3.0, 11.0, 5.0, 13.0]),
                Some([3.0, 11.0, 5.0, 13.0]),
                Some([3.0, 11.0, 5.0, 13.0]),
                Some([3.0, 11.0, 5.0, 13.0]),
            ],
        },
        MushroomBox {
            min: [4.0, 0.0, 6.0],
            max: [6.0, 3.0, 8.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([3.0, 12.0, 5.0, 15.0]),
                Some([3.0, 12.0, 5.0, 15.0]),
                Some([3.0, 12.0, 5.0, 15.0]),
                Some([3.0, 12.0, 5.0, 15.0]),
            ],
        },
        MushroomBox {
            min: [10.0, 0.0, 4.0],
            max: [11.0, 1.0, 5.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
            ],
        },
        MushroomBox {
            min: [9.0, 1.0, 3.0],
            max: [12.0, 2.0, 6.0],
            up: Some([3.0, 5.0, 6.0, 8.0]),
            down: Some([3.0, 0.0, 6.0, 3.0]),
            sides: [
                Some([3.0, 9.0, 6.0, 10.0]),
                Some([2.0, 10.0, 5.0, 11.0]),
                Some([3.0, 10.0, 6.0, 11.0]),
                Some([2.0, 9.0, 5.0, 10.0]),
            ],
        },
    ],
    // red_mushroom3.json
    &[
        MushroomBox {
            min: [4.0, 2.0, 5.0],
            max: [12.0, 7.0, 13.0],
            up: Some([8.0, 0.0, 16.0, 8.0]),
            down: Some([2.0, 0.0, 6.0, 4.0]),
            sides: [
                Some([8.0, 8.0, 16.0, 13.0]),
                Some([8.0, 8.0, 16.0, 13.0]),
                Some([8.0, 8.0, 16.0, 13.0]),
                Some([8.0, 8.0, 16.0, 13.0]),
            ],
        },
        MushroomBox {
            min: [5.0, 6.0, 6.0],
            max: [11.0, 8.0, 12.0],
            up: Some([9.0, 1.0, 15.0, 7.0]),
            down: None,
            sides: [
                Some([9.0, 8.0, 15.0, 10.0]),
                Some([9.0, 8.0, 15.0, 10.0]),
                Some([9.0, 8.0, 15.0, 10.0]),
                Some([9.0, 8.0, 15.0, 10.0]),
            ],
        },
        MushroomBox {
            min: [3.0, 0.5, 3.0],
            max: [6.0, 1.5, 6.0],
            up: Some([13.0, 4.0, 16.0, 7.0]),
            down: Some([2.0, 0.0, 6.0, 4.0]),
            sides: [
                Some([2.0, 11.0, 5.0, 12.0]),
                Some([3.0, 11.0, 6.0, 12.0]),
                Some([3.0, 11.0, 6.0, 12.0]),
                Some([10.0, 1.0, 13.0, 2.0]),
            ],
        },
        MushroomBox {
            min: [6.0, 0.0, 7.0],
            max: [10.0, 3.0, 11.0],
            up: None,
            down: Some([2.0, 0.0, 6.0, 4.0]),
            sides: [
                Some([10.0, 13.0, 14.0, 16.0]),
                Some([10.0, 13.0, 14.0, 16.0]),
                Some([10.0, 13.0, 14.0, 16.0]),
                Some([10.0, 13.0, 14.0, 16.0]),
            ],
        },
        MushroomBox {
            min: [4.0, 0.0, 4.0],
            max: [5.0, 1.0, 5.0],
            up: None,
            down: Some([4.0, 13.0, 5.0, 14.0]),
            sides: [
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
            ],
        },
    ],
];

const BROWN_MUSHROOM_VARIANTS: &[&[MushroomBox]] = &[
    // brown_mushroom.json
    &[
        MushroomBox {
            min: [10.0, 3.0, 5.0],
            max: [14.0, 4.0, 9.0],
            up: Some([2.0, 4.0, 6.0, 8.0]),
            down: Some([2.0, 0.0, 6.0, 4.0]),
            sides: [
                Some([2.0, 10.0, 6.0, 11.0]),
                Some([2.0, 10.0, 6.0, 11.0]),
                Some([2.0, 10.0, 6.0, 11.0]),
                Some([2.0, 10.0, 6.0, 11.0]),
            ],
        },
        MushroomBox {
            min: [4.0, 6.0, 4.0],
            max: [12.0, 8.0, 12.0],
            up: Some([8.0, 0.0, 16.0, 8.0]),
            down: Some([8.0, 0.0, 16.0, 8.0]),
            sides: [
                Some([8.0, 9.0, 16.0, 11.0]),
                Some([8.0, 9.0, 16.0, 11.0]),
                Some([8.0, 9.0, 16.0, 11.0]),
                Some([8.0, 9.0, 16.0, 11.0]),
            ],
        },
        MushroomBox {
            min: [7.0, 0.0, 7.0],
            max: [9.0, 6.0, 9.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([11.0, 10.0, 13.0, 16.0]),
                Some([11.0, 10.0, 13.0, 16.0]),
                Some([11.0, 10.0, 13.0, 16.0]),
                Some([11.0, 10.0, 13.0, 16.0]),
            ],
        },
        MushroomBox {
            min: [11.5, 0.0, 6.5],
            max: [12.5, 3.0, 7.5],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([12.0, 11.0, 13.0, 14.0]),
                Some([12.0, 11.0, 13.0, 14.0]),
                Some([12.0, 11.0, 13.0, 14.0]),
                Some([12.0, 11.0, 13.0, 14.0]),
            ],
        },
        MushroomBox {
            min: [7.0, 0.0, 11.0],
            max: [8.0, 2.0, 12.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([4.0, 12.0, 5.0, 14.0]),
                Some([4.0, 12.0, 5.0, 14.0]),
                Some([4.0, 12.0, 5.0, 14.0]),
                Some([4.0, 12.0, 5.0, 14.0]),
            ],
        },
        MushroomBox {
            min: [3.0, 0.0, 4.0],
            max: [4.0, 1.0, 5.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
            ],
        },
        MushroomBox {
            min: [2.0, 1.0, 3.0],
            max: [5.0, 2.0, 6.0],
            up: Some([2.0, 4.0, 5.0, 7.0]),
            down: Some([3.0, 0.0, 6.0, 3.0]),
            sides: [
                Some([3.0, 9.0, 6.0, 10.0]),
                Some([2.0, 11.0, 5.0, 12.0]),
                Some([2.0, 11.0, 5.0, 12.0]),
                Some([3.0, 10.0, 6.0, 11.0]),
            ],
        },
        MushroomBox {
            min: [6.0, 2.0, 10.0],
            max: [9.0, 3.0, 13.0],
            up: Some([3.0, 5.0, 6.0, 8.0]),
            down: Some([3.0, 0.0, 6.0, 3.0]),
            sides: [
                Some([3.0, 9.0, 6.0, 10.0]),
                Some([2.0, 10.0, 5.0, 11.0]),
                Some([3.0, 10.0, 6.0, 11.0]),
                Some([2.0, 9.0, 5.0, 10.0]),
            ],
        },
    ],
    // brown_mushroom1.json
    &[
        MushroomBox {
            min: [2.0, 2.0, 11.0],
            max: [6.0, 3.0, 15.0],
            up: Some([2.0, 4.0, 6.0, 8.0]),
            down: Some([2.0, 0.0, 6.0, 4.0]),
            sides: [
                Some([2.0, 10.0, 6.0, 11.0]),
                Some([2.0, 10.0, 6.0, 11.0]),
                Some([2.0, 10.0, 6.0, 11.0]),
                Some([2.0, 10.0, 6.0, 11.0]),
            ],
        },
        MushroomBox {
            min: [6.0, 4.0, 2.0],
            max: [12.0, 6.0, 8.0],
            up: Some([9.0, 1.0, 15.0, 7.0]),
            down: Some([9.0, 1.0, 15.0, 7.0]),
            sides: [
                Some([9.0, 9.0, 15.0, 11.0]),
                Some([9.0, 9.0, 15.0, 11.0]),
                Some([9.0, 9.0, 15.0, 11.0]),
                Some([9.0, 9.0, 15.0, 11.0]),
            ],
        },
        MushroomBox {
            min: [8.0, 0.0, 4.0],
            max: [10.0, 4.0, 6.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([11.0, 12.0, 13.0, 16.0]),
                Some([11.0, 13.0, 13.0, 16.0]),
                Some([11.0, 12.0, 13.0, 16.0]),
                Some([11.0, 12.0, 13.0, 16.0]),
            ],
        },
        MushroomBox {
            min: [3.5, 0.0, 12.5],
            max: [4.5, 2.0, 13.5],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([4.0, 12.0, 5.0, 14.0]),
                Some([4.0, 12.0, 5.0, 14.0]),
                Some([4.0, 12.0, 5.0, 14.0]),
                Some([4.0, 12.0, 5.0, 14.0]),
            ],
        },
        MushroomBox {
            min: [12.0, 0.0, 10.0],
            max: [13.0, 1.0, 11.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
            ],
        },
        MushroomBox {
            min: [11.0, 1.0, 9.0],
            max: [14.0, 2.0, 12.0],
            up: Some([3.0, 5.0, 6.0, 8.0]),
            down: Some([3.0, 0.0, 6.0, 3.0]),
            sides: [
                Some([3.0, 9.0, 6.0, 10.0]),
                Some([2.0, 10.0, 5.0, 11.0]),
                Some([3.0, 10.0, 6.0, 11.0]),
                Some([2.0, 9.0, 5.0, 10.0]),
            ],
        },
    ],
    // brown_mushroom2_unused.json
    &[
        MushroomBox {
            min: [11.0, 2.0, 3.0],
            max: [15.0, 3.0, 7.0],
            up: Some([2.0, 4.0, 6.0, 8.0]),
            down: Some([2.0, 0.0, 6.0, 4.0]),
            sides: [
                Some([2.0, 10.0, 6.0, 11.0]),
                Some([2.0, 10.0, 6.0, 11.0]),
                Some([2.0, 10.0, 6.0, 11.0]),
                Some([2.0, 10.0, 6.0, 11.0]),
            ],
        },
        MushroomBox {
            min: [5.0, 6.0, 4.0],
            max: [13.0, 9.0, 12.0],
            up: Some([8.0, 0.0, 16.0, 8.0]),
            down: Some([8.0, 0.0, 16.0, 8.0]),
            sides: [
                Some([8.0, 8.0, 16.0, 11.0]),
                Some([8.0, 8.0, 16.0, 11.0]),
                Some([8.0, 8.0, 16.0, 11.0]),
                Some([8.0, 8.0, 16.0, 11.0]),
            ],
        },
        MushroomBox {
            min: [1.0, 3.0, 8.0],
            max: [7.0, 5.0, 14.0],
            up: Some([9.0, 1.0, 15.0, 7.0]),
            down: Some([9.0, 1.0, 15.0, 7.0]),
            sides: [
                Some([9.0, 9.0, 15.0, 11.0]),
                Some([9.0, 9.0, 15.0, 11.0]),
                Some([9.0, 9.0, 15.0, 11.0]),
                Some([9.0, 9.0, 15.0, 11.0]),
            ],
        },
        MushroomBox {
            min: [8.0, 0.0, 7.0],
            max: [10.0, 6.0, 9.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([11.0, 10.0, 13.0, 16.0]),
                Some([11.0, 10.0, 13.0, 16.0]),
                Some([11.0, 10.0, 13.0, 16.0]),
                Some([11.0, 10.0, 13.0, 16.0]),
            ],
        },
        MushroomBox {
            min: [3.0, 0.0, 10.0],
            max: [5.0, 3.0, 12.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([11.0, 13.0, 13.0, 16.0]),
                Some([11.0, 13.0, 13.0, 16.0]),
                Some([11.0, 13.0, 13.0, 16.0]),
                Some([11.0, 13.0, 13.0, 16.0]),
            ],
        },
        MushroomBox {
            min: [12.5, 0.0, 4.5],
            max: [13.5, 2.0, 5.5],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([4.0, 12.0, 5.0, 14.0]),
                Some([4.0, 12.0, 5.0, 14.0]),
                Some([4.0, 12.0, 5.0, 14.0]),
                Some([4.0, 12.0, 5.0, 14.0]),
            ],
        },
        MushroomBox {
            min: [11.0, 0.0, 9.0],
            max: [12.0, 1.0, 10.0],
            up: None,
            down: Some([3.0, 1.0, 5.0, 3.0]),
            sides: [
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
                Some([4.0, 13.0, 5.0, 14.0]),
            ],
        },
        MushroomBox {
            min: [10.0, 1.0, 8.0],
            max: [13.0, 2.0, 11.0],
            up: Some([3.0, 5.0, 6.0, 8.0]),
            down: Some([3.0, 0.0, 6.0, 3.0]),
            sides: [
                Some([3.0, 9.0, 6.0, 10.0]),
                Some([2.0, 10.0, 5.0, 11.0]),
                Some([3.0, 10.0, 6.0, 11.0]),
                Some([2.0, 9.0, 5.0, 10.0]),
            ],
        },
    ],
];

#[inline]
fn hash_voxel_pos(p: IVec3) -> u32 {
    let mut h = (p.x as u32).wrapping_mul(374_761_393)
        ^ (p.y as u32).wrapping_mul(668_265_263)
        ^ (p.z as u32).wrapping_mul(2_147_483_647);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^ (h >> 16)
}

#[inline]
fn uv_rect(r: [f32; 4]) -> [[f32; 2]; 4] {
    let [u0, v0, u1, v1] = [r[0] / 16.0, r[1] / 16.0, r[2] / 16.0, r[3] / 16.0];
    [[u0, v1], [u1, v1], [u1, v0], [u0, v0]]
}

/// Emits a 3D multi-variant mushroom cluster (`FungiAmanita` = 4 variants, `FungiPorcini` = 3 variants)
/// with deterministic position-based variant selection and 90-degree XZ rotation.
pub fn mesh_mushroom(
    buffers: &mut MeshBuffers,
    world_voxel: IVec3,
    fx: f32,
    fy: f32,
    fz: f32,
    voxel: Voxel,
    layer: u16,
) {
    let variants = match voxel {
        Voxel::FungiAmanita => RED_MUSHROOM_VARIANTS,
        _ => BROWN_MUSHROOM_VARIANTS,
    };
    let h = hash_voxel_pos(world_voxel);
    let variant = variants[(h as usize) % variants.len()];
    let rot = ((h >> 8) as usize) & 3;
    let tint = [1.0, 1.0, 1.0, 0.0];

    for b in variant {
        let (rx0, rx1, rz0, rz1) = match rot {
            0 => (b.min[0], b.max[0], b.min[2], b.max[2]),
            1 => (16.0 - b.max[2], 16.0 - b.min[2], b.min[0], b.max[0]),
            2 => (
                16.0 - b.max[0],
                16.0 - b.min[0],
                16.0 - b.max[2],
                16.0 - b.min[2],
            ),
            _ => (b.min[2], b.max[2], 16.0 - b.max[0], 16.0 - b.min[0]),
        };

        let x0 = fx + rx0 / 16.0;
        let x1 = fx + rx1 / 16.0;
        let y0 = fy + b.min[1] / 16.0;
        let y1 = fy + b.max[1] / 16.0;
        let z0 = fz + rz0 / 16.0;
        let z1 = fz + rz1 / 16.0;

        if let Some(uv) = b.up {
            push_quad_face_uvs(
                buffers,
                [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
                [0.0, 1.0, 0.0],
                layer,
                1.0,
                tint,
                uv_rect(uv),
            );
        }
        if let Some(uv) = b.down {
            push_quad_face_uvs(
                buffers,
                [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
                [0.0, -1.0, 0.0],
                layer,
                1.0,
                tint,
                uv_rect(uv),
            );
        }

        let north_uv = b.sides[(4 - rot) & 3];
        let east_uv = b.sides[(5 - rot) & 3];
        let south_uv = b.sides[(6 - rot) & 3];
        let west_uv = b.sides[(7 - rot) & 3];

        // -Z (north)
        if let Some(uv) = north_uv {
            push_quad_face_uvs(
                buffers,
                [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]],
                [0.0, 0.0, -1.0],
                layer,
                1.0,
                tint,
                uv_rect(uv),
            );
        }
        // +X (east)
        if let Some(uv) = east_uv {
            push_quad_face_uvs(
                buffers,
                [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
                [1.0, 0.0, 0.0],
                layer,
                1.0,
                tint,
                uv_rect(uv),
            );
        }
        // +Z (south)
        if let Some(uv) = south_uv {
            push_quad_face_uvs(
                buffers,
                [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
                [0.0, 0.0, 1.0],
                layer,
                1.0,
                tint,
                uv_rect(uv),
            );
        }
        // -X (west)
        if let Some(uv) = west_uv {
            push_quad_face_uvs(
                buffers,
                [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
                [-1.0, 0.0, 0.0],
                layer,
                1.0,
                tint,
                uv_rect(uv),
            );
        }
    }
}
