use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, OnceLock, RwLock};

use serde::{Deserialize, Serialize};

use super::format::{PrefabData, parse_prefab};

pub const PREFABS_DIR: &str = "assets/prefabs";
pub const LIBRARY_PLOTS_PATH: &str = "assets/prefabs/library_plots.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryPlot {
    pub id: String,
    pub category: String,
    pub family: String,
    pub variant: String,
    pub prefab_path: String,
    pub min: [i32; 3],
    pub max: [i32; 3],
    pub anchor: [i32; 3],
    #[serde(default = "default_weight")]
    pub weight: f32,
    #[serde(default = "default_rotation")]
    pub rotation: String,
    #[serde(default = "default_air_mode")]
    pub air_mode: String,
    #[serde(default = "default_foundation")]
    pub foundation: String,
    #[serde(default)]
    pub palette_binding: Option<String>,
}

fn default_weight() -> f32 {
    1.0
}
fn default_rotation() -> String {
    "any90".to_string()
}
fn default_air_mode() -> String {
    "ignore".to_string()
}
fn default_foundation() -> String {
    "none".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LibraryPlotsManifest {
    pub version: u32,
    pub plots: Vec<LibraryPlot>,
}

pub fn load_library_plots_manifest() -> LibraryPlotsManifest {
    let Ok(raw) = std::fs::read_to_string(LIBRARY_PLOTS_PATH) else {
        return LibraryPlotsManifest {
            version: 1,
            plots: Vec::new(),
        };
    };
    serde_json::from_str(&raw).unwrap_or_else(|_| LibraryPlotsManifest {
        version: 1,
        plots: Vec::new(),
    })
}

pub fn save_library_plots_manifest(manifest: &LibraryPlotsManifest) -> Result<(), String> {
    let path = Path::new(LIBRARY_PLOTS_PATH);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(manifest).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}

#[derive(Debug, Default)]
pub struct PrefabRegistry {
    by_family: HashMap<(String, String), Vec<Arc<PrefabData>>>,
    total_prefabs: usize,
}

impl PrefabRegistry {
    pub fn load_from_dir(dir: &Path) -> Self {
        let mut by_family: HashMap<(String, String), Vec<Arc<PrefabData>>> = HashMap::new();
        let mut files = Vec::new();
        collect_prefab_files(dir, &mut files);
        files.sort();

        let mut total_prefabs = 0usize;
        for file in files {
            let Ok(raw) = std::fs::read_to_string(&file) else {
                continue;
            };
            let Some(prefab) = parse_prefab(&raw) else {
                continue;
            };
            if prefab.blocks.is_empty() {
                continue;
            }
            let key = (prefab.category.clone(), prefab.family.clone());
            by_family.entry(key).or_default().push(Arc::new(prefab));
            total_prefabs += 1;
        }

        // Deterministic variant order inside each family
        for list in by_family.values_mut() {
            list.sort_by(|a, b| a.id.cmp(&b.id));
        }

        Self {
            by_family,
            total_prefabs,
        }
    }

    pub fn from_prefabs(prefabs: Vec<Arc<PrefabData>>) -> Self {
        let mut by_family: HashMap<(String, String), Vec<Arc<PrefabData>>> = HashMap::new();
        let mut total_prefabs = 0usize;
        for prefab in prefabs {
            if prefab.blocks.is_empty() {
                continue;
            }
            let key = (prefab.category.clone(), prefab.family.clone());
            by_family.entry(key).or_default().push(prefab);
            total_prefabs += 1;
        }
        for list in by_family.values_mut() {
            list.sort_by(|a, b| a.id.cmp(&b.id));
        }
        Self {
            by_family,
            total_prefabs,
        }
    }

    pub fn prefabs_with_socket_tag(&self, tag: &str) -> Vec<Arc<PrefabData>> {
        let mut matches = Vec::new();
        for list in self.by_family.values() {
            for p in list {
                if p.sockets.iter().any(|s| s.tag == tag) {
                    matches.push(p.clone());
                }
            }
        }
        matches.sort_by(|a, b| a.id.cmp(&b.id));
        matches
    }

    #[inline]
    pub fn total_count(&self) -> usize {
        self.total_prefabs
    }

    pub fn all_prefabs_sorted(&self) -> Vec<Arc<PrefabData>> {
        let mut all: Vec<Arc<PrefabData>> = self
            .by_family
            .values()
            .flat_map(|list| list.iter().cloned())
            .collect();
        all.sort_by(|a, b| {
            a.category
                .cmp(&b.category)
                .then_with(|| a.family.cmp(&b.family))
                .then_with(|| a.id.cmp(&b.id))
        });
        all
    }

    pub fn find_by_id(&self, id: &str) -> Option<Arc<PrefabData>> {
        self.by_family
            .values()
            .flat_map(|list| list.iter())
            .find(|p| p.id == id)
            .cloned()
    }

    pub fn variants(&self, category: &str, family: &str) -> &[Arc<PrefabData>] {
        self.by_family
            .get(&(category.to_string(), family.to_string()))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn pick_variant(&self, category: &str, family: &str, hash: u32) -> Option<&PrefabData> {
        let list = self.variants(category, family);
        if list.is_empty() {
            return None;
        }
        if list.len() == 1 {
            return Some(&list[0]);
        }
        let total_w: f32 = list.iter().map(|p| p.weight.max(0.001)).sum();
        let r = ((hash & 0x00FF_FFFF) as f32 / 16_777_216.0) * total_w;
        let mut acc = 0.0f32;
        for p in list {
            acc += p.weight.max(0.001);
            if r < acc {
                return Some(p);
            }
        }
        list.last().map(|p| p.as_ref())
    }
}

fn collect_prefab_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_prefab_files(&path, out);
        } else if path.extension().and_then(|s| s.to_str()) == Some("dprefab") {
            out.push(path);
        }
    }
}

static PREFAB_REGISTRY_CACHE: OnceLock<RwLock<Arc<PrefabRegistry>>> = OnceLock::new();

pub fn get_prefab_registry() -> Arc<PrefabRegistry> {
    let lock = PREFAB_REGISTRY_CACHE.get_or_init(|| {
        RwLock::new(Arc::new(PrefabRegistry::load_from_dir(Path::new(
            PREFABS_DIR,
        ))))
    });
    if let Ok(guard) = lock.read() {
        return guard.clone();
    }
    Arc::new(PrefabRegistry::default())
}

pub fn reload_prefab_registry() -> usize {
    let fresh = Arc::new(PrefabRegistry::load_from_dir(Path::new(PREFABS_DIR)));
    let count = fresh.total_count();
    let lock = PREFAB_REGISTRY_CACHE.get_or_init(|| RwLock::new(fresh.clone()));
    if let Ok(mut guard) = lock.write() {
        *guard = fresh;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_disk_prefabs_parse_and_have_valid_metrics() {
        let reg = PrefabRegistry::load_from_dir(Path::new(PREFABS_DIR));
        assert!(
            reg.total_count() >= 99,
            "Expected at least 99 generated prefabs, loaded {}",
            reg.total_count()
        );
        let manifest = load_library_plots_manifest();
        assert!(
            manifest.plots.len() >= 103,
            "Expected at least 103 plots in library_plots.json, found {}",
            manifest.plots.len()
        );
        // Verify zero Slab/Stair shapes on leaves in any tree or bush prefab
        for (cat, fam) in [
            ("tree", "oak"),
            ("tree", "birch"),
            ("tree", "pine"),
            ("tree", "maple"),
            ("tree", "yew"),
            ("tree", "mahogany"),
            ("tree", "willow"),
            ("tree", "mangrove"),
            ("tree", "cherry"),
            ("tree", "acacia"),
            ("tree", "palm"),
            ("bush", "generic"),
        ] {
            let vars = reg.variants(cat, fam);
            assert!(!vars.is_empty(), "Missing prefabs for {cat}/{fam}");
            for p in vars {
                assert!(p.lod.is_some(), "Missing LOD metrics for {}", p.id);
                for b in &p.blocks {
                    if b.voxel.is_leaves() {
                        assert_eq!(
                            b.shape,
                            crate::world::BlockShape::Full,
                            "Leaf block in {} must be Full for 3D bushy leaves",
                            p.id
                        );
                    }
                }
            }
        }
    }
}
