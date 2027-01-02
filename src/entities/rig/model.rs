use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

use super::super::species::{AnimalKind, EnemySubrace};
use super::PX;

/// High-level anatomical role driving procedural bone animation relative to rest pose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
pub enum BoneRole {
    #[default]
    None,
    Body,
    Head,
    Neck,
    Jaw,
    Tail,
    TailFin,
    LeftWing,
    RightWing,
    LeftFin,
    RightFin,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
    FrontLeftLeg,
    FrontRightLeg,
    BackLeftLeg,
    BackRightLeg,
    Tentacle,
    Antenna,
}

#[derive(Clone, Debug, Deserialize)]
pub struct FaceUvRect {
    pub uv: [f32; 2],
    pub uv_size: [f32; 2],
}

#[derive(Clone, Debug, Deserialize)]
pub enum CubeUv {
    Box([f32; 2]),
    Faces {
        north: Option<FaceUvRect>,
        south: Option<FaceUvRect>,
        east: Option<FaceUvRect>,
        west: Option<FaceUvRect>,
        up: Option<FaceUvRect>,
        down: Option<FaceUvRect>,
    },
}

#[derive(Clone, Debug, Deserialize)]
pub struct CubeDef {
    pub origin: [f32; 3],
    pub size: [f32; 3],
    pub uv: CubeUv,
    #[serde(default)]
    pub inflate: f32,
    #[serde(default)]
    pub mirror: bool,
    #[serde(default)]
    pub pivot: Option<[f32; 3]>,
    #[serde(default)]
    pub rotation: Option<[f32; 3]>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BoneDef {
    pub name: String,
    pub parent: Option<String>,
    #[serde(default)]
    pub role: BoneRole,
    pub pivot: [f32; 3],
    #[serde(default)]
    pub rotation: [f32; 3],
    #[serde(default = "default_bone_scale")]
    pub scale: [f32; 3],
    #[serde(default)]
    pub cubes: Vec<CubeDef>,
}

fn default_bone_scale() -> [f32; 3] {
    [1.0, 1.0, 1.0]
}

#[derive(Clone, Debug, Deserialize)]
pub struct EntityModelDef {
    pub tex_width: f32,
    pub tex_height: f32,
    #[serde(default = "default_scale")]
    pub scale: f32,
    pub bones: Vec<BoneDef>,
}

fn default_scale() -> f32 {
    1.0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaceDir {
    North,
    South,
    West,
    East,
    Up,
    Down,
}

/// Applies Euler XYZ rotation in degrees matching our right-handed Y-up model convention.
pub fn euler_xyz_deg(deg: [f32; 3]) -> Quat {
    Quat::from_euler(
        EulerRot::XYZ,
        deg[0].to_radians(),
        deg[1].to_radians(),
        deg[2].to_radians(),
    )
}

/// Computes the 6-face standard box-UV pixel rects `(u0, v0, u1, v1)` for a cube.
pub fn box_uv_rects(
    u: f32,
    v: f32,
    dx: f32,
    dy: f32,
    dz: f32,
    mirror: bool,
) -> [(FaceDir, [f32; 4]); 6] {
    let mut east = [u, v + dz, u + dz, v + dz + dy];
    let mut north = [u + dz, v + dz, u + dz + dx, v + dz + dy];
    let mut west = [u + dz + dx, v + dz, u + 2.0 * dz + dx, v + dz + dy];
    let mut south = [
        u + 2.0 * dz + dx,
        v + dz,
        u + 2.0 * dz + 2.0 * dx,
        v + dz + dy,
    ];
    let mut up = [u + dz, v, u + dz + dx, v + dz];
    let mut down = [u + dz + dx, v + dz, u + dz + 2.0 * dx, v];

    if mirror {
        let flip_u = |r: [f32; 4]| [r[2], r[1], r[0], r[3]];
        north = flip_u(north);
        south = flip_u(south);
        up = flip_u(up);
        down = flip_u(down);
        let old_east = east;
        east = flip_u(west);
        west = flip_u(old_east);
    }

    [
        (FaceDir::North, north),
        (FaceDir::South, south),
        (FaceDir::West, west),
        (FaceDir::East, east),
        (FaceDir::Up, up),
        (FaceDir::Down, down),
    ]
}

/// Returns the UV rect `[u0, v0, u1, v1]` in pixel units for `dir`, if present on this cube.
pub fn cube_face_uv(cube: &CubeDef, dir: FaceDir) -> Option<[f32; 4]> {
    let [sx, sy, sz] = cube.size;
    match &cube.uv {
        CubeUv::Box([u, v]) => {
            let rects = box_uv_rects(*u, *v, sx, sy, sz, cube.mirror);
            rects.into_iter().find(|(d, _)| *d == dir).map(|(_, r)| r)
        }
        CubeUv::Faces {
            north,
            south,
            east,
            west,
            up,
            down,
        } => {
            let f = match dir {
                FaceDir::North => north.as_ref(),
                FaceDir::South => south.as_ref(),
                FaceDir::East => east.as_ref(),
                FaceDir::West => west.as_ref(),
                FaceDir::Up => up.as_ref(),
                FaceDir::Down => down.as_ref(),
            }?;
            Some([
                f.uv[0],
                f.uv[1],
                f.uv[0] + f.uv_size[0],
                f.uv[1] + f.uv_size[1],
            ])
        }
    }
}

/// Emits local vertices (in model pixel units relative to `bone_pivot`) for a cube's 6 faces.
pub fn cube_quads_px(
    cube: &CubeDef,
    bone_pivot: Vec3,
) -> Vec<(FaceDir, [Vec3; 4], [f32; 4], Vec3)> {
    let [ox, oy, oz] = cube.origin;
    let [sx, sy, sz] = cube.size;
    let inf = cube.inflate;
    let x0 = ox - inf;
    let y0 = oy - inf;
    let z0 = oz - inf;
    let x1 = ox + sx + inf;
    let y1 = oy + sy + inf;
    let z1 = oz + sz + inf;

    let faces: [(FaceDir, [Vec3; 4], Vec3); 6] = [
        (
            FaceDir::North,
            [
                Vec3::new(x1, y0, z0),
                Vec3::new(x0, y0, z0),
                Vec3::new(x0, y1, z0),
                Vec3::new(x1, y1, z0),
            ],
            Vec3::NEG_Z,
        ),
        (
            FaceDir::South,
            [
                Vec3::new(x0, y0, z1),
                Vec3::new(x1, y0, z1),
                Vec3::new(x1, y1, z1),
                Vec3::new(x0, y1, z1),
            ],
            Vec3::Z,
        ),
        (
            FaceDir::West,
            [
                Vec3::new(x0, y0, z0),
                Vec3::new(x0, y0, z1),
                Vec3::new(x0, y1, z1),
                Vec3::new(x0, y1, z0),
            ],
            Vec3::NEG_X,
        ),
        (
            FaceDir::East,
            [
                Vec3::new(x1, y0, z1),
                Vec3::new(x1, y0, z0),
                Vec3::new(x1, y1, z0),
                Vec3::new(x1, y1, z1),
            ],
            Vec3::X,
        ),
        (
            FaceDir::Up,
            [
                Vec3::new(x0, y1, z1),
                Vec3::new(x1, y1, z1),
                Vec3::new(x1, y1, z0),
                Vec3::new(x0, y1, z0),
            ],
            Vec3::Y,
        ),
        (
            FaceDir::Down,
            [
                Vec3::new(x0, y0, z0),
                Vec3::new(x1, y0, z0),
                Vec3::new(x1, y0, z1),
                Vec3::new(x0, y0, z1),
            ],
            Vec3::NEG_Y,
        ),
    ];

    let cube_rot = cube.rotation.map(euler_xyz_deg);
    let cube_piv = cube.pivot.map(Vec3::from_array);

    let mut out = Vec::with_capacity(6);
    for (dir, mut verts, mut normal) in faces {
        // Skip zero-area faces on flat planes (fin blades, antennae, feathers)
        match dir {
            FaceDir::North | FaceDir::South if sx == 0.0 || sy == 0.0 => continue,
            FaceDir::East | FaceDir::West if sz == 0.0 || sy == 0.0 => continue,
            FaceDir::Up | FaceDir::Down if sx == 0.0 || sz == 0.0 => continue,
            _ => {}
        }
        let Some(rect) = cube_face_uv(cube, dir) else {
            continue;
        };
        if let (Some(rot), Some(cpiv)) = (cube_rot, cube_piv) {
            for v in &mut verts {
                *v = cpiv + rot * (*v - cpiv);
            }
            normal = rot * normal;
        }
        for v in &mut verts {
            *v -= bone_pivot;
        }
        out.push((dir, verts, rect, normal));
    }
    out
}

/// Builds a Bevy `Mesh` for a single bone's cubes in meter units relative to the bone's pivot.
pub fn build_bone_mesh(bone: &BoneDef, tex_width: f32, tex_height: f32) -> Option<Mesh> {
    if bone.cubes.is_empty() {
        return None;
    }
    let bpiv = Vec3::from_array(bone.pivot);
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    for cube in &bone.cubes {
        for (_dir, verts, rect, normal) in cube_quads_px(cube, bpiv) {
            let base = positions.len() as u32;
            let u0 = rect[0] / tex_width;
            let v0 = rect[1] / tex_height;
            let u1 = rect[2] / tex_width;
            let v1 = rect[3] / tex_height;
            let n = normal.to_array();
            for v in verts {
                positions.push((v * PX).to_array());
                normals.push(n);
            }
            uvs.extend_from_slice(&[[u0, v1], [u1, v1], [u1, v0], [u0, v0]]);
            indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        }
    }

    if positions.is_empty() {
        return None;
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    Some(mesh)
}

/// Cached GPU bone meshes and precomputed local bounds for one loaded `EntityModelDef`.
pub struct CompiledEntityModel {
    pub def: EntityModelDef,
    pub bone_meshes: Vec<Option<Handle<Mesh>>>,
    pub bounds_min: Vec3,
    pub bounds_max: Vec3,
    pub body_bounds_min: Vec3,
    pub body_bounds_max: Vec3,
}

#[inline]
fn is_thin_appendage_role(role: BoneRole) -> bool {
    matches!(
        role,
        BoneRole::LeftFin
            | BoneRole::RightFin
            | BoneRole::LeftWing
            | BoneRole::RightWing
            | BoneRole::TailFin
            | BoneRole::Antenna
            | BoneRole::Tentacle
    )
}

/// Computes full `(min, max)` and tight body-core `(body_min, body_max)` local bounding boxes
/// in the mob's `+Z`-forward meter space, excluding thin protruding fins/wings/tailfins/tentacles/antennae
/// from the body core so collision & hitboxes hug large animals tightly.
pub fn compute_model_bounds(def: &EntityModelDef) -> (Vec3, Vec3, Vec3, Vec3) {
    let bone_map: HashMap<&str, &BoneDef> =
        def.bones.iter().map(|b| (b.name.as_str(), b)).collect();
    let model_rot = Quat::from_rotation_y(std::f32::consts::PI);
    let factor = def.scale * PX;

    let mut min_v = Vec3::splat(f32::INFINITY);
    let mut max_v = Vec3::splat(f32::NEG_INFINITY);
    let mut core_min_v = Vec3::splat(f32::INFINITY);
    let mut core_max_v = Vec3::splat(f32::NEG_INFINITY);
    let mut found = false;
    let mut found_core = false;

    for bone in &def.bones {
        if bone.cubes.is_empty() {
            continue;
        }
        let mut chain: Vec<&BoneDef> = Vec::new();
        let mut cur = Some(bone.name.as_str());
        let mut is_appendage = is_thin_appendage_role(bone.role);
        while let Some(name) = cur {
            if let Some(&b) = bone_map.get(name) {
                if is_thin_appendage_role(b.role) {
                    is_appendage = true;
                }
                chain.push(b);
                cur = b.parent.as_deref();
            } else {
                break;
            }
        }
        for cube in &bone.cubes {
            let [ox, oy, oz] = cube.origin;
            let [sx, sy, sz] = cube.size;
            let inf = cube.inflate;
            let x0 = ox - inf;
            let y0 = oy - inf;
            let z0 = oz - inf;
            let x1 = ox + sx + inf;
            let y1 = oy + sy + inf;
            let z1 = oz + sz + inf;
            let cube_rot = cube.rotation.map(euler_xyz_deg);
            let cube_piv = cube.pivot.map(Vec3::from_array);

            for &cx in &[x0, x1] {
                for &cy in &[y0, y1] {
                    for &cz in &[z0, z1] {
                        let mut v = Vec3::new(cx, cy, cz);
                        if let (Some(rot), Some(cpiv)) = (cube_rot, cube_piv) {
                            v = cpiv + rot * (v - cpiv);
                        }
                        for b in &chain {
                            let piv = Vec3::from_array(b.pivot);
                            let sc = Vec3::from_array(b.scale);
                            let q = euler_xyz_deg(b.rotation);
                            v = piv + q * ((v - piv) * sc);
                        }
                        v = model_rot * (v * factor);
                        min_v = min_v.min(v);
                        max_v = max_v.max(v);
                        found = true;
                        if !is_appendage {
                            core_min_v = core_min_v.min(v);
                            core_max_v = core_max_v.max(v);
                            found_core = true;
                        }
                    }
                }
            }
        }
    }

    if !found {
        let lo = Vec3::new(-0.3, 0.0, -0.3);
        let hi = Vec3::new(0.3, 0.6, 0.3);
        return (lo, hi, lo, hi);
    }
    let pad_bounds = |lo: Vec3, hi: Vec3| -> (Vec3, Vec3) {
        let center = (lo + hi) * 0.5;
        let half = ((hi - lo) * 0.5).max(Vec3::splat(0.18));
        (
            Vec3::new(center.x - half.x, lo.y.min(center.y - half.y), center.z - half.z),
            Vec3::new(center.x + half.x, hi.y.max(center.y + half.y), center.z + half.z),
        )
    };
    let (bmin, bmax) = pad_bounds(min_v, max_v);
    let (cmin, cmax) = if found_core {
        pad_bounds(core_min_v, core_max_v)
    } else {
        (bmin, bmax)
    };
    (bmin, bmax, cmin, cmax)
}

/// Loads `assets/models/entities/<stem>[_baby].json` from disk.
pub fn load_entity_model_def(kind: AnimalKind, is_baby: bool) -> Option<EntityModelDef> {
    let stem = kind.asset_stem();
    let path = if is_baby {
        format!("assets/models/entities/{stem}_baby.json")
    } else {
        format!("assets/models/entities/{stem}.json")
    };
    let text = std::fs::read_to_string(Path::new(&path)).ok()?;
    match serde_json::from_str::<EntityModelDef>(&text) {
        Ok(def) => Some(def),
        Err(err) => {
            warn!("Failed to parse entity model {path}: {err}");
            None
        }
    }
}

/// Loads `assets/models/entities/<model_name>.json` for a hostile enemy subrace.
pub fn load_enemy_model_def(subrace: EnemySubrace) -> Option<EntityModelDef> {
    let name = subrace.model_name();
    let path = format!("assets/models/entities/{name}.json");
    let text = std::fs::read_to_string(Path::new(&path)).ok()?;
    match serde_json::from_str::<EntityModelDef>(&text) {
        Ok(def) => Some(def),
        Err(err) => {
            warn!("Failed to parse enemy model {path}: {err}");
            None
        }
    }
}

/// Spawns a complete hierarchical articulated wildlife rig under `root`,
/// returning `(model_root, all_mesh_entities, animated_bones)`.
pub fn spawn_model_rig(
    commands: &mut Commands,
    root: Entity,
    compiled: &CompiledEntityModel,
    material: Handle<StandardMaterial>,
) -> (Entity, Vec<Entity>, Vec<(Entity, BoneRole, Transform)>) {
    let scale = compiled.def.scale;
    // Rotate model_root by PI around Y so standard -Z forward maps to engine +Z forward.
    let model_root = commands
        .spawn((
            Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI))
                .with_scale(Vec3::splat(scale)),
            Visibility::Visible,
            ChildOf(root),
        ))
        .id();

    let mut bone_pivots: HashMap<&str, Vec3> = HashMap::new();
    for bone in &compiled.def.bones {
        bone_pivots.insert(bone.name.as_str(), Vec3::from_array(bone.pivot));
    }

    let mut spawned: HashMap<&str, Entity> = HashMap::new();
    let mut mesh_entities = Vec::new();
    let mut animated_bones = Vec::new();

    for (idx, bone) in compiled.def.bones.iter().enumerate() {
        let bpiv = Vec3::from_array(bone.pivot);
        let parent_piv = bone
            .parent
            .as_deref()
            .and_then(|p| bone_pivots.get(p).copied())
            .unwrap_or(Vec3::ZERO);
        let parent_entity = bone
            .parent
            .as_deref()
            .and_then(|p| spawned.get(p).copied())
            .unwrap_or(model_root);

        let local_pos = (bpiv - parent_piv) * PX;
        let local_rot = euler_xyz_deg(bone.rotation);
        let local_scale = Vec3::from_array(bone.scale);
        let rest_tf = Transform::from_translation(local_pos)
            .with_rotation(local_rot)
            .with_scale(local_scale);

        let mut ecmd = commands.spawn((rest_tf, Visibility::Visible, ChildOf(parent_entity)));
        if let Some(mesh_handle) = compiled.bone_meshes.get(idx).and_then(|m| m.as_ref()) {
            ecmd.insert((Mesh3d(mesh_handle.clone()), MeshMaterial3d(material.clone())));
            let eid = ecmd.id();
            mesh_entities.push(eid);
            spawned.insert(bone.name.as_str(), eid);
            if bone.role != BoneRole::None {
                animated_bones.push((eid, bone.role, rest_tf));
            }
        } else {
            let eid = ecmd.id();
            spawned.insert(bone.name.as_str(), eid);
            if bone.role != BoneRole::None {
                animated_bones.push((eid, bone.role, rest_tf));
            }
        }
    }

    (model_root, mesh_entities, animated_bones)
}
