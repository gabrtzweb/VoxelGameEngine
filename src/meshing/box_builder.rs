use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

/// Shared builder for pixel-atlas UV box meshes used by character and mob rigs.
#[derive(Default)]
pub struct UvBoxBuilder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl UvBoxBuilder {
    /// Appends an axis-aligned box with uniform front/other pixel rects `[x, y, w, h]`.
    pub fn add_box(
        &mut self,
        size: Vec3,
        center: Vec3,
        uv_front: [f32; 4],
        uv_other: [f32; 4],
        atlas_size: f32,
    ) {
        self.add_box_per_face(
            size,
            center,
            [uv_front, uv_other, uv_other, uv_other, uv_other, uv_other],
            atlas_size,
        );
    }

    /// Appends an axis-aligned box with explicit UV pixel rects for:
    /// `[front(+Z), back(-Z), pos_x(+X), neg_x(-X), top(+Y), bottom(-Y)]`.
    pub fn add_box_per_face(
        &mut self,
        size: Vec3,
        center: Vec3,
        face_rects: [[f32; 4]; 6],
        atlas_size: f32,
    ) {
        let hx = size.x * 0.5;
        let hy = size.y * 0.5;
        let hz = size.z * 0.5;
        let cx = center.x;
        let cy = center.y;
        let cz = center.z;
        let x0 = cx - hx;
        let x1 = cx + hx;
        let y0 = cy - hy;
        let y1 = cy + hy;
        let z0 = cz - hz;
        let z1 = cz + hz;

        let faces: [([f32; 3], [[f32; 3]; 4], [f32; 4]); 6] = [
            (
                [0.0, 0.0, 1.0],
                [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
                face_rects[0],
            ),
            (
                [0.0, 0.0, -1.0],
                [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]],
                face_rects[1],
            ),
            (
                [1.0, 0.0, 0.0],
                [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
                face_rects[2],
            ),
            (
                [-1.0, 0.0, 0.0],
                [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
                face_rects[3],
            ),
            (
                [0.0, 1.0, 0.0],
                [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
                face_rects[4],
            ),
            (
                [0.0, -1.0, 0.0],
                [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
                face_rects[5],
            ),
        ];

        for (normal, verts, rect) in faces {
            let base = self.positions.len() as u32;
            let u0 = rect[0] / atlas_size;
            let v0 = rect[1] / atlas_size;
            let u1 = (rect[0] + rect[2]) / atlas_size;
            let v1 = (rect[1] + rect[3]) / atlas_size;

            self.positions.extend_from_slice(&verts);
            self.normals.extend_from_slice(&[normal; 4]);
            self.uvs
                .extend_from_slice(&[[u0, v1], [u1, v1], [u1, v0], [u0, v0]]);
            self.indices
                .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }

    pub fn build(self, usages: RenderAssetUsages) -> Mesh {
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, usages);
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_indices(Indices::U32(self.indices));
        mesh
    }
}
