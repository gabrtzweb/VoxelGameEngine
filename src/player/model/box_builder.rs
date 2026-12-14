
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
};





#[derive(Clone, Copy)]
pub(super) struct BoxUvFaces {
    /// `[x, y, width, height]` in texels inside the `128x128` skin atlas.
    pub(super) front: [u32; 4],
    pub(super) back: [u32; 4],
    pub(super) right: [u32; 4],
    pub(super) left: [u32; 4],
    pub(super) top: [u32; 4],
    pub(super) bottom: [u32; 4],
}

impl BoxUvFaces {
    pub(super) const fn uniform(x: u32, y: u32, w: u32, h: u32) -> Self {
        let r = [x, y, w, h];
        Self {
            front: r,
            back: r,
            right: r,
            left: r,
            top: r,
            bottom: r,
        }
    }
}

#[derive(Default)]
pub(super) struct VoxelBoxBuilder(crate::meshing::UvBoxBuilder);

impl VoxelBoxBuilder {
    pub(super) fn add_box_uv(&mut self, size: Vec3, center: Vec3, faces: BoxUvFaces) {
        let to_f32 = |r: [u32; 4]| [r[0] as f32, r[1] as f32, r[2] as f32, r[3] as f32];
        self.0.add_box_per_face(
            size,
            center,
            [
                to_f32(faces.front),
                to_f32(faces.back),
                to_f32(faces.left),
                to_f32(faces.right),
                to_f32(faces.top),
                to_f32(faces.bottom),
            ],
            super::super::appearance::SKIN_ATLAS_SIZE as f32,
        );
    }

    pub(super) fn build(self) -> Mesh {
        self.0
            .build(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
    }
}
