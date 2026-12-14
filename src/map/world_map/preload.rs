use bevy::prelude::*;

use crate::world::Voxel;

use super::super::color::apply_relief_shading;


pub(super) struct PreloadedMapBuffer {
    pub(super) fingerprint: u64,
    pub(super) width: u32,
    pub(super) height: u32,
    /// Pre-shaded RGB (3 bytes per pixel) matching the in-game World Map terrain.
    pub(super) rgb: Vec<u8>,
    pub(super) heights: Vec<i16>,
    pub(super) is_water: Vec<u8>,
}

/// Cached bounded world terrain overview rendered asynchronously for `[M]` World Map.
#[derive(Resource, Default)]
pub struct PreloadedWorldMap {
    pub(super) data: Option<PreloadedMapBuffer>,
    pub(super) in_flight_fingerprint: Option<u64>,
    pub(super) in_flight: Option<bevy::tasks::Task<PreloadedMapBuffer>>,
    pub version: u64,
}

impl PreloadedWorldMap {
    #[inline]
    pub(super) fn sample(
        &self,
        wx: i32,
        wz: i32,
        fingerprint: u64,
        world_width: f32,
        world_height: f32,
        show_elevation: bool,
    ) -> Option<[u8; 4]> {
        let buf = self.data.as_ref()?;
        if buf.fingerprint != fingerprint {
            return None;
        }
        let half_w = world_width * 0.5;
        let half_h = world_height * 0.5;
        let u = ((wx as f32 + half_w) / world_width).clamp(0.0, 0.99999);
        let v = ((wz as f32 + half_h) / world_height).clamp(0.0, 0.99999);
        let px = (u * buf.width as f32) as usize;
        let py = (v * buf.height as f32) as usize;
        let idx = py * buf.width as usize + px;
        let off = idx * 3;
        let mut c = [buf.rgb[off], buf.rgb[off + 1], buf.rgb[off + 2], 255];

        if show_elevation && buf.is_water[idx] == 0 && py > 0 {
            let h = buf.heights[idx];
            let nh = buf.heights[(py - 1) * buf.width as usize + px];
            if (h >> 3) != (nh >> 3) {
                c[0] = (c[0] as f32 * 0.88) as u8;
                c[1] = (c[1] as f32 * 0.88) as u8;
                c[2] = (c[2] as f32 * 0.88) as u8;
            }
        }
        Some(c)
    }
}


pub(super) fn sync_preloaded_world_map(
    local_config: Option<Res<crate::core::LocalConfig>>,
    terrain_generator: Option<Res<crate::generation::TerrainGenerator>>,
    mut preloaded: ResMut<PreloadedWorldMap>,
) {
    let preload_enabled = local_config
        .as_deref()
        .is_some_and(|s| s.preload_full_world_map);
    if !preload_enabled {
        if preloaded.in_flight.is_some() {
            preloaded.in_flight = None;
            preloaded.in_flight_fingerprint = None;
        }
        return;
    }

    // Poll any in-flight background render first
    if let Some(ref mut task) = preloaded.in_flight
        && let Some(buf) = bevy::tasks::block_on(bevy::tasks::poll_once(task))
    {
        info!(
            "Preloaded Laboratory World Map ({}x{}) ready",
            buf.width, buf.height
        );
        preloaded.data = Some(buf);
        preloaded.in_flight = None;
        preloaded.in_flight_fingerprint = None;
        preloaded.version = preloaded.version.wrapping_add(1);
    }

    let Some(gen_res) = terrain_generator.as_deref() else {
        return;
    };

    // Authored Laboratory radial world preloads on `[M]`.
    let lab_map = &gen_res.laboratory_map;
    let (world_w, world_h) = lab_map.world_dimensions();
    let fp = lab_map.fingerprint();
    let out_w = 1024u32;
    let out_h = 1024u32;

    let already_ready = preloaded.data.as_ref().is_some_and(|d| d.fingerprint == fp);
    let already_running = preloaded.in_flight_fingerprint == Some(fp);
    if already_ready || already_running {
        return;
    }

    let terrain_gen = gen_res.clone();
    let pool = bevy::tasks::AsyncComputeTaskPool::get();
    let task = pool.spawn(async move {
        let n = (out_w * out_h) as usize;
        let mut rgb = vec![0u8; n * 3];
        let mut heights = vec![0i16; n];
        let mut is_water = vec![0u8; n];

        for py in 0..out_h {
            let v = (py as f32 + 0.5) / out_h as f32;
            let wz = ((v - 0.5) * world_h).floor() as i32;

            for px in 0..out_w {
                let u = (px as f32 + 0.5) / out_w as f32;
                let wx = ((u - 0.5) * world_w).floor() as i32;

                let col = terrain_gen.sample_column(wx, wz);
                let (eff_h, surface_mat) =
                    terrain_gen.lod_surface_height_and_material(wx, wz, col);

                let (base_col, height, water_flag) =
                    if let Some(wl) = col.water_level && col.terrain_height < wl {
                        let depth = (wl - col.terrain_height).clamp(1, 255) as u8;
                        (
                            crate::map::color::voxel_map_color_at(
                                Voxel::LiquidWater,
                                depth,
                                wx,
                                wz,
                            ),
                            wl as i16,
                            1u8,
                        )
                    } else {
                        (
                            crate::map::color::voxel_map_color_at(surface_mat, 0, wx, wz),
                            eff_h as i16,
                            0u8,
                        )
                    };

                let idx = (py * out_w + px) as usize;
                heights[idx] = height;
                is_water[idx] = water_flag;
                let north_h = if py > 0 {
                    Some(heights[((py - 1) * out_w + px) as usize])
                } else {
                    None
                };
                let shaded = apply_relief_shading(base_col, height, north_h);
                let off = idx * 3;
                rgb[off] = shaded[0];
                rgb[off + 1] = shaded[1];
                rgb[off + 2] = shaded[2];
            }
        }

        PreloadedMapBuffer {
            fingerprint: fp,
            width: out_w,
            height: out_h,
            rgb,
            heights,
            is_water,
        }
    });

    preloaded.in_flight = Some(task);
    preloaded.in_flight_fingerprint = Some(fp);
}

