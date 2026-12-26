use std::collections::HashMap;
use std::fmt::Write as _;

use bevy::prelude::IVec3;

use crate::world::{BlockShape, Voxel};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PrefabRotation {
    None,
    #[default]
    Any90,
    FlipX,
}

impl PrefabRotation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Any90 => "any90",
            Self::FlipX => "flip_x",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.trim() {
            "none" => Self::None,
            "flip_x" => Self::FlipX,
            _ => Self::Any90,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AirMode {
    #[default]
    Ignore,
    Carve,
}

impl AirMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ignore => "ignore",
            Self::Carve => "carve",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.trim() {
            "carve" => Self::Carve,
            _ => Self::Ignore,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FoundationMode {
    #[default]
    None,
    RootsDown,
    StoneSkirt,
}

impl FoundationMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::RootsDown => "roots_down",
            Self::StoneSkirt => "stone_skirt",
        }
    }

    pub fn parse(s: &str) -> Self {
        match s.trim() {
            "roots_down" => Self::RootsDown,
            "stone_skirt" => Self::StoneSkirt,
            _ => Self::None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrefabLodMetrics {
    pub trunk_height: f32,
    pub canopy_radius: f32,
    pub canopy_height: f32,
    pub log_voxel: Voxel,
    pub leaf_voxel: Option<Voxel>,
    pub is_conifer: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrefabSocketEntry {
    pub x: i16,
    pub y: i16,
    pub z: i16,
    pub dir: u8,
    pub tag: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrefabMarkerEntry {
    pub x: i16,
    pub y: i16,
    pub z: i16,
    pub kind: String,
    pub data: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrefabBlock {
    pub dx: i16,
    pub dy: i16,
    pub dz: i16,
    pub voxel: Voxel,
    pub shape: BlockShape,
    pub orient: u8,
}

#[derive(Debug, Clone)]
pub struct PrefabData {
    pub id: String,
    pub category: String,
    pub family: String,
    pub size: [u16; 3],
    pub origin: [i16; 3],
    pub weight: f32,
    pub rotation: PrefabRotation,
    pub air_mode: AirMode,
    pub foundation: FoundationMode,
    pub palette_binding: Option<String>,
    pub lod: Option<PrefabLodMetrics>,
    pub sockets: Vec<PrefabSocketEntry>,
    pub markers: Vec<PrefabMarkerEntry>,
    pub blocks: Vec<PrefabBlock>,
    pub min_offset: IVec3,
    pub max_offset: IVec3,
}

impl PrefabData {
    pub fn recompute_bounds(&mut self) {
        if self.blocks.is_empty() {
            self.min_offset = IVec3::ZERO;
            self.max_offset = IVec3::ZERO;
            return;
        }
        let mut min_v = IVec3::splat(i32::MAX);
        let mut max_v = IVec3::splat(i32::MIN);
        for b in &self.blocks {
            let p = IVec3::new(b.dx as i32, b.dy as i32, b.dz as i32);
            min_v = min_v.min(p);
            max_v = max_v.max(p);
        }
        self.min_offset = min_v;
        self.max_offset = max_v;
    }

    pub fn horizontal_radius(&self) -> i32 {
        let rx = self.min_offset.x.abs().max(self.max_offset.x.abs());
        let rz = self.min_offset.z.abs().max(self.max_offset.z.abs());
        rx.max(rz)
    }
}

/// Computes LOD1/LOD2 proxy tree metrics automatically from a prefab's voxel layout.
pub fn compute_lod_metrics(blocks: &[PrefabBlock], family: &str) -> Option<PrefabLodMetrics> {
    let mut trunk_counts: HashMap<Voxel, usize> = HashMap::new();
    let mut leaf_counts: HashMap<Voxel, usize> = HashMap::new();
    let mut max_trunk_y = i16::MIN;
    let mut min_leaf_y = i16::MAX;
    let mut max_leaf_y = i16::MIN;
    let mut max_leaf_r_sq = 0i32;

    for b in blocks {
        if b.voxel.is_wood_block() && !b.voxel.is_branch() {
            *trunk_counts.entry(b.voxel).or_insert(0) += 1;
            if b.dy > max_trunk_y {
                max_trunk_y = b.dy;
            }
        } else if b.voxel == Voxel::MushroomStem {
            *trunk_counts.entry(b.voxel).or_insert(0) += 1;
            if b.dy > max_trunk_y {
                max_trunk_y = b.dy;
            }
        } else if b.voxel.is_leaves()
            || matches!(
                b.voxel,
                Voxel::MushroomAmanitaCap
                    | Voxel::MushroomPorciniCap
                    | Voxel::MushroomIndigoCap
                    | Voxel::MushroomFieldCap
            )
        {
            *leaf_counts.entry(b.voxel).or_insert(0) += 1;
            if b.dy < min_leaf_y {
                min_leaf_y = b.dy;
            }
            if b.dy > max_leaf_y {
                max_leaf_y = b.dy;
            }
            let r_sq = (b.dx as i32) * (b.dx as i32) + (b.dz as i32) * (b.dz as i32);
            if r_sq > max_leaf_r_sq {
                max_leaf_r_sq = r_sq;
            }
        }
    }

    let log_voxel = trunk_counts
        .into_iter()
        .max_by_key(|&(v, count)| (count, v.id()))
        .map(|(v, _)| v)?;
    let leaf_voxel = leaf_counts
        .into_iter()
        .max_by_key(|&(v, count)| (count, v.id()))
        .map(|(v, _)| v);

    let trunk_height = (max_trunk_y.max(1) as f32).max(1.0);
    let (canopy_radius, canopy_height) = if leaf_voxel.is_some() && max_leaf_y >= min_leaf_y {
        let r = (max_leaf_r_sq as f32).sqrt().max(1.5);
        let h = ((max_leaf_y - min_leaf_y + 1) as f32).max(1.5);
        (r, h)
    } else {
        (0.0, 0.0)
    };

    Some(PrefabLodMetrics {
        trunk_height,
        canopy_radius,
        canopy_height,
        log_voxel,
        leaf_voxel,
        is_conifer: family == "pine",
    })
}

pub fn serialize_prefab(data: &PrefabData) -> String {
    let mut palette: Vec<Voxel> = Vec::new();
    let mut pal_map: HashMap<Voxel, usize> = HashMap::new();
    for b in &data.blocks {
        if let std::collections::hash_map::Entry::Vacant(e) = pal_map.entry(b.voxel) {
            let idx = palette.len();
            e.insert(idx);
            palette.push(b.voxel);
        }
    }

    let mut out = String::with_capacity(data.blocks.len() * 20 + 256);
    let _ = writeln!(out, "PREFAB_V1");
    let _ = writeln!(out, "ID {}", data.id);
    let _ = writeln!(out, "CATEGORY {}", data.category);
    let _ = writeln!(out, "FAMILY {}", data.family);
    let _ = writeln!(
        out,
        "SIZE {} {} {}",
        data.size[0], data.size[1], data.size[2]
    );
    let _ = writeln!(
        out,
        "ORIGIN {} {} {}",
        data.origin[0], data.origin[1], data.origin[2]
    );
    let _ = writeln!(out, "WEIGHT {:.3}", data.weight.max(0.001));
    let _ = writeln!(out, "ROTATION {}", data.rotation.as_str());
    let _ = writeln!(out, "AIR_MODE {}", data.air_mode.as_str());
    let _ = writeln!(out, "FOUNDATION {}", data.foundation.as_str());
    if let Some(ref binding) = data.palette_binding {
        let _ = writeln!(out, "PALETTE_BINDING {binding}");
    }
    if let Some(ref lod) = data.lod {
        let leaf_str = lod.leaf_voxel.map_or("none", |v| v.id());
        let _ = writeln!(
            out,
            "LOD {:.2} {:.2} {:.2} {} {} {}",
            lod.trunk_height,
            lod.canopy_radius,
            lod.canopy_height,
            lod.log_voxel.id(),
            leaf_str,
            lod.is_conifer
        );
    }
    let _ = writeln!(out, "SOCKETS {}", data.sockets.len());
    for s in &data.sockets {
        let _ = writeln!(out, "{} {} {} {} {}", s.x, s.y, s.z, s.dir, s.tag);
    }
    let _ = writeln!(out, "MARKERS {}", data.markers.len());
    for m in &data.markers {
        let _ = writeln!(out, "{} {} {} {} {}", m.x, m.y, m.z, m.kind, m.data);
    }
    let _ = writeln!(out, "PALETTE {}", palette.len());
    for v in &palette {
        let _ = writeln!(out, "{}", v.id());
    }
    let _ = writeln!(out, "BLOCKS {}", data.blocks.len());
    for b in &data.blocks {
        let pi = pal_map[&b.voxel];
        let _ = writeln!(
            out,
            "{} {} {} {pi} {} {}",
            b.dx, b.dy, b.dz, b.shape as u8, b.orient
        );
    }
    out
}

pub fn parse_prefab(raw: &str) -> Option<PrefabData> {
    let mut lines = raw.lines();
    if lines.next()?.trim() != "PREFAB_V1" {
        return None;
    }

    let mut id = String::new();
    let mut category = String::new();
    let mut family = String::new();
    let mut size = [0u16; 3];
    let mut origin = [0i16; 3];
    let mut weight = 1.0f32;
    let mut rotation = PrefabRotation::Any90;
    let mut air_mode = AirMode::Ignore;
    let mut foundation = FoundationMode::None;
    let mut palette_binding: Option<String> = None;
    let mut lod: Option<PrefabLodMetrics> = None;
    let mut sockets = Vec::new();
    let mut markers = Vec::new();
    let mut palette: Vec<Voxel> = Vec::new();
    let mut blocks: Vec<PrefabBlock> = Vec::new();
    let mut parsing_blocks = false;

    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !parsing_blocks {
            if let Some(rest) = trimmed.strip_prefix("ID ") {
                id = rest.trim().to_string();
            } else if let Some(rest) = trimmed.strip_prefix("CATEGORY ") {
                category = rest.trim().to_string();
            } else if let Some(rest) = trimmed.strip_prefix("FAMILY ") {
                family = rest.trim().to_string();
            } else if let Some(rest) = trimmed.strip_prefix("SIZE ") {
                let vals: Vec<u16> = rest
                    .split_whitespace()
                    .filter_map(|s| s.parse().ok())
                    .collect();
                if vals.len() == 3 {
                    size = [vals[0], vals[1], vals[2]];
                }
            } else if let Some(rest) = trimmed.strip_prefix("ORIGIN ") {
                let vals: Vec<i16> = rest
                    .split_whitespace()
                    .filter_map(|s| s.parse().ok())
                    .collect();
                if vals.len() == 3 {
                    origin = [vals[0], vals[1], vals[2]];
                }
            } else if let Some(rest) = trimmed.strip_prefix("WEIGHT ") {
                if let Ok(w) = rest.trim().parse::<f32>() {
                    weight = w.max(0.001);
                }
            } else if let Some(rest) = trimmed.strip_prefix("ROTATION ") {
                rotation = PrefabRotation::parse(rest);
            } else if let Some(rest) = trimmed.strip_prefix("AIR_MODE ") {
                air_mode = AirMode::parse(rest);
            } else if let Some(rest) = trimmed.strip_prefix("FOUNDATION ") {
                foundation = FoundationMode::parse(rest);
            } else if let Some(rest) = trimmed.strip_prefix("PALETTE_BINDING ") {
                let val = rest.trim();
                if !val.is_empty() && val != "none" {
                    palette_binding = Some(val.to_string());
                }
            } else if let Some(rest) = trimmed.strip_prefix("LOD ") {
                let parts: Vec<&str> = rest.split_whitespace().collect();
                if parts.len() >= 6
                    && let (Ok(th), Ok(cr), Ok(ch), Some(lv), Ok(con)) = (
                        parts[0].parse::<f32>(),
                        parts[1].parse::<f32>(),
                        parts[2].parse::<f32>(),
                        Voxel::from_id(parts[3]),
                        parts[5].parse::<bool>(),
                    )
                {
                    let leaf_v = if parts[4] == "none" {
                        None
                    } else {
                        Voxel::from_id(parts[4])
                    };
                    lod = Some(PrefabLodMetrics {
                        trunk_height: th,
                        canopy_radius: cr,
                        canopy_height: ch,
                        log_voxel: lv,
                        leaf_voxel: leaf_v,
                        is_conifer: con,
                    });
                }
            } else if let Some(rest) = trimmed.strip_prefix("SOCKETS ") {
                let count: usize = rest.trim().parse().ok()?;
                sockets.reserve(count);
                for _ in 0..count {
                    let sline = lines.next()?.trim();
                    let mut p = sline.splitn(5, ' ');
                    if let (Some(xs), Some(ys), Some(zs), Some(ds), Some(tag)) =
                        (p.next(), p.next(), p.next(), p.next(), p.next())
                        && let (Ok(x), Ok(y), Ok(z), Ok(dir)) = (
                            xs.parse::<i16>(),
                            ys.parse::<i16>(),
                            zs.parse::<i16>(),
                            ds.parse::<u8>(),
                        )
                    {
                        sockets.push(PrefabSocketEntry {
                            x,
                            y,
                            z,
                            dir,
                            tag: tag.to_string(),
                        });
                    }
                }
            } else if let Some(rest) = trimmed.strip_prefix("MARKERS ") {
                let count: usize = rest.trim().parse().ok()?;
                markers.reserve(count);
                for _ in 0..count {
                    let mline = lines.next()?.trim();
                    let mut p = mline.splitn(5, ' ');
                    if let (Some(xs), Some(ys), Some(zs), Some(kind), Some(data)) =
                        (p.next(), p.next(), p.next(), p.next(), p.next())
                        && let (Ok(x), Ok(y), Ok(z)) =
                            (xs.parse::<i16>(), ys.parse::<i16>(), zs.parse::<i16>())
                    {
                        markers.push(PrefabMarkerEntry {
                            x,
                            y,
                            z,
                            kind: kind.to_string(),
                            data: data.to_string(),
                        });
                    }
                }
            } else if let Some(rest) = trimmed.strip_prefix("PALETTE ") {
                let count: usize = rest.trim().parse().ok()?;
                palette.reserve(count);
                for _ in 0..count {
                    let vid = lines.next()?.trim();
                    palette.push(Voxel::from_id(vid).unwrap_or(Voxel::Air));
                }
            } else if let Some(rest) = trimmed.strip_prefix("BLOCKS ") {
                let count: usize = rest.trim().parse().ok()?;
                blocks.reserve(count);
                parsing_blocks = true;
            }
        } else {
            let mut p = trimmed.split_whitespace();
            let (Some(xs), Some(ys), Some(zs), Some(ps), Some(ss), Some(os)) =
                (p.next(), p.next(), p.next(), p.next(), p.next(), p.next())
            else {
                continue;
            };
            let (Ok(dx), Ok(dy), Ok(dz), Ok(pi), Ok(sh_u8), Ok(orient)) = (
                xs.parse::<i16>(),
                ys.parse::<i16>(),
                zs.parse::<i16>(),
                ps.parse::<usize>(),
                ss.parse::<usize>(),
                os.parse::<u8>(),
            ) else {
                continue;
            };
            if let Some(&voxel) = palette.get(pi) {
                let shape = BlockShape::all()
                    .get(sh_u8)
                    .copied()
                    .unwrap_or(BlockShape::Full);
                blocks.push(PrefabBlock {
                    dx,
                    dy,
                    dz,
                    voxel,
                    shape,
                    orient,
                });
            }
        }
    }

    let mut data = PrefabData {
        id,
        category,
        family,
        size,
        origin,
        weight,
        rotation,
        air_mode,
        foundation,
        palette_binding,
        lod,
        sockets,
        markers,
        blocks,
        min_offset: IVec3::ZERO,
        max_offset: IVec3::ZERO,
    };
    if data.lod.is_none() {
        data.lod = compute_lod_metrics(&data.blocks, &data.family);
    }
    data.recompute_bounds();
    Some(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prefab_round_trip_and_auto_lod() {
        let blocks = vec![
            PrefabBlock {
                dx: 0,
                dy: 0,
                dz: 0,
                voxel: Voxel::OakLog,
                shape: BlockShape::Full,
                orient: 0,
            },
            PrefabBlock {
                dx: 0,
                dy: 1,
                dz: 0,
                voxel: Voxel::OakLog,
                shape: BlockShape::Full,
                orient: 0,
            },
            PrefabBlock {
                dx: 1,
                dy: 1,
                dz: 0,
                voxel: Voxel::OakBranch,
                shape: BlockShape::CrossBillboard,
                orient: 2,
            },
            PrefabBlock {
                dx: -1,
                dy: 2,
                dz: 0,
                voxel: Voxel::OakLeaves,
                shape: BlockShape::Full,
                orient: 0,
            },
            PrefabBlock {
                dx: 0,
                dy: 3,
                dz: 1,
                voxel: Voxel::OakLeaves,
                shape: BlockShape::Full,
                orient: 0,
            },
        ];
        let mut p = PrefabData {
            id: "oak_test".to_string(),
            category: "tree".to_string(),
            family: "oak".to_string(),
            size: [5, 5, 5],
            origin: [2, 0, 2],
            weight: 1.5,
            rotation: PrefabRotation::Any90,
            air_mode: AirMode::Ignore,
            foundation: FoundationMode::RootsDown,
            palette_binding: Some("rock=host_stone".to_string()),
            lod: compute_lod_metrics(&blocks, "oak"),
            sockets: vec![PrefabSocketEntry {
                x: 0,
                y: 0,
                z: 2,
                dir: 0,
                tag: "door".to_string(),
            }],
            markers: vec![PrefabMarkerEntry {
                x: 1,
                y: 0,
                z: 0,
                kind: "chest".to_string(),
                data: "loot_common".to_string(),
            }],
            blocks,
            min_offset: IVec3::ZERO,
            max_offset: IVec3::ZERO,
        };
        p.recompute_bounds();
        let text = serialize_prefab(&p);
        assert!(text.starts_with("PREFAB_V1\n"));
        let parsed = parse_prefab(&text).expect("parse must succeed");
        assert_eq!(parsed.id, "oak_test");
        assert_eq!(parsed.category, "tree");
        assert_eq!(parsed.family, "oak");
        assert_eq!(parsed.foundation, FoundationMode::RootsDown);
        assert_eq!(parsed.blocks, p.blocks);
        assert_eq!(parsed.sockets, p.sockets);
        assert_eq!(parsed.markers, p.markers);
        assert_eq!(parsed.min_offset, IVec3::new(-1, 0, 0));
        assert_eq!(parsed.max_offset, IVec3::new(1, 3, 1));
        let lod = parsed.lod.expect("lod must be computed");
        assert_eq!(lod.log_voxel, Voxel::OakLog);
        assert_eq!(lod.leaf_voxel, Some(Voxel::OakLeaves));
    }

    #[test]
    fn test_compute_lod_metrics_tie_breaker_is_deterministic() {
        let blocks = vec![
            PrefabBlock {
                dx: 0,
                dy: 0,
                dz: 0,
                voxel: Voxel::MahoganyLog,
                shape: BlockShape::Full,
                orient: 0,
            },
            PrefabBlock {
                dx: 0,
                dy: 1,
                dz: 0,
                voxel: Voxel::MahoganyWood,
                shape: BlockShape::Full,
                orient: 0,
            },
        ];
        // "tree_mahogany_log" > "tree_mahogany_bark" lexicographically, so tie always picks MahoganyLog.
        for _ in 0..32 {
            let lod = compute_lod_metrics(&blocks, "mahogany").expect("lod must be computed");
            assert_eq!(lod.log_voxel, Voxel::MahoganyLog);
        }
    }
}
