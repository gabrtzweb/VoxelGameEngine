# Tracker de Refatoração e Correções

Plano executivo derivado integralmente dos achados de `docs/architecture_audit.md` nos **13 módulos** do projeto. O arquivo `docs/architecture_audit.md` permanece intacto como registro histórico do diagnóstico inicial; o progresso das correções é acompanhado aqui por ondas e lotes pequenos.

**Protocolo por lote:** implementar um lote isolado → validar com `cargo check` / `cargo test` → testar no jogo → marcar os itens concluídos (`[x]`) neste documento.

---

## Decisões de Produto Registradas

- **Presets de performance (`PerformancePreset` / `apply_preset`):** sistema removido do jogo; todos os resíduos devem ser eliminados.
- **`cycle_grass_style` e estilos antigos de grama:** somente o estilo `segmented` existe hoje; remover alternância de estilo e código do estilo antigo.
- **FSR (`UpscalingFilter::Fsr1` / `render_scale`):** verificar na prática se é inoperante/no-op e remover caso confirmado.
- **`src/generation/trees.rs`:** manter apenas geração de árvores neste arquivo e extrair as demais features de mundo para arquivos próprios.
- **Outcrops de grass e snow:** removidos do jogo; código morto deve ser excluído.
- **`gui_scale`:** removido das configurações (cada interface terá tamanho fixo ajustado manualmente); eliminar todo código e estado de `gui_scale`.

---

## Onda 1 — Faxina Geral de Código Morto, Stubs e Features Removidas

### Lote 1.1 — Core, Config e Main (Presets, gui_scale, Grass Style, FSR)

- [x] Remover `PerformancePreset`, campo `preset`, `apply_preset` (`src/core/config.rs:1043,1233-1256`) e variantes/handlers `DecPreset`/`IncPreset` (`src/menu/settings.rs`).
- [x] Remover todo código de `gui_scale` (`src/core/config.rs:605,1079,1166`, `src/main.rs:164`, `src/menu/mod.rs:180,214,740`, `src/menu/settings.rs:3006`, `src/menu/creative_inventory.rs`, `src/player/survival_hud.rs:2353`), preservando os tamanhos fixos de cada UI.
- [x] Remover `cycle_grass_style` (`src/core/config.rs:631,860-862`), `CycleGrassStyle` (`src/menu/settings.rs`) e `GrassStyle` com variante única (`src/environment/foliage/config.rs:5-9`).
- [x] Inspecionar e remover `UpscalingFilter::Fsr1` (no-op idêntico ao Bilinear em `src/core/render_scale.rs:217-221`) e evitar render target off-screen permanente em escala 100% (`src/core/render_scale.rs:206-251`).
- [x] Eliminar estado duplicado entre `shadow_quality` e `shadows_enabled` (`src/core/config.rs:540-544`).
- [x] Remover alias redundante `Localization::t_args` (`src/core/localization.rs:148-150`) e clone desnecessário de `fallback` quando `active_locale == EnUs` (`src/core/localization.rs:99-105`).

### Lote 1.2 — World, Simulation e Generation (Blocos, Cultivos e Terreno)

- [x] Remover `src/simulation/crops.rs` (268 linhas de código morto paralelo a `src/gameplay/crops.rs`, mais `tests/suite/crops.rs` órfão) e campo `LightState::count` não utilizado (`src/simulation/lighting.rs:15`).
- [x] Remover outcrops mortos `rock_to_outcrop_grass` / `rock_to_outcrop_snow` (`src/generation/generator.rs:1365-1372`), no-ops `LOGICAL_BLOCK_VOXELS`/`logical_block_bottom`/`logical_block_top` (`:15,2126-2132`), campo sempre `false` `TerrainColumn::is_underground_river` (`:373`), campo não lido `StrataGenerator::upper_crust_y` (`src/generation/strata.rs:9`), rótulo obsoleto em `src/generation/inspector.rs:73`, `trait IsZeroExt` (`src/generation/trees.rs:2770-2778`) e triplicata de `BiomeType::Mudflats` (`src/generation/laboratory_map.rs:803-805`).
- [x] Remover ruído 3D desperdiçado em ramos idênticos (`src/generation/strata.rs:282-350`, `src/generation/generator.rs:1679-1683`, `src/generation/trees.rs:1599-1600`) e remover `tree_density`, `vein_frequency` sem uso e `src/generation/ores.rs` (`populate_chunk_ores`/`geodes` no-ops e `crystal_clusters`/`speleothems` sem chamadores).
- [x] Remover código morto em `src/world/block/`: `PAINT_PALETTE` (`catalog.rs:601-627`), `is_basket_const()` + `FLAG_BASKET` (`props.rs`), `is_necklace()` (`voxel.rs:827-829`), `#![allow(dead_code)]` em `src/world/cache.rs:1` e `src/world/block/mod.rs:1`, comentários obsoletos (`voxel.rs:658,665,984`) e constante duplicada `MAX_VOXEL_COUNT` (`props.rs:166`). *(Nota: `is_painted()`/`paint_color()` mantidos por terem teste ativo em `tests/suite/block.rs`.)*

### Lote 1.3 — Player, Entities, Meshing, Environment e Audio

- [x] `Player`: remover componentes legados nunca spawnados (`PlayerFirstPersonRig`, `PlayerFirstPersonArm`, `PlayerFirstPersonHeldItem` em `src/player/model.rs` e `src/menu/diorama.rs`), `PlayerRaceMaterials` obsoleto, `armor_slots` mortos (`src/player/inventory.rs`), ramo inalcançável (`src/player/state.rs:111-114`) e nome hardcoded `"Rodrigo"` (`src/player/appearance.rs:348`). *(Nota: `CharacterRace::PLAYABLE`/paletas de `race.rs` e re-export `controller.rs` foram mantidos pois ainda possuem chamadores e testes ativos em `creative_inventory.rs` e `tests/suite/menu.rs` — consolidação segue para a Onda 4.)*
- [x] `Entities`: remover parâmetro mutável não utilizado `player_inv` (`src/entities/combat.rs:229,312`) e marcar `test_export_entity_uv_pngs` com `#[ignore]` (`src/entities/skin.rs:1004`). *(Nota: braços `_ =>` em `species.rs` exigidos pela exaustividade do `match` sobre `EnemySubrace`.)*
- [x] `Meshing`: remover `VoxelVertexPacked` não usado (`src/meshing/greedy.rs:198-300`), `if` duplicado (`:1888-1895`), 3º campo `u8` sempre `0` em `CaveCullingState::traversal_queue` (`src/meshing/culling.rs:31`), `ChunkMeshRegistry::columns` com único leitor `dead_code` (`src/meshing/pipeline.rs`) e wrapper redundante `push_quad_face_with_uvs` (`src/meshing/shapes/mod.rs`, substituído por `push_quad_face_uvs`).
- [x] `Environment` & `Audio`: remover `WindBladeParticleTimer` (`src/environment/foliage/particles.rs`), `GRASS_PLANT_SHADER_PATH`/`grainy_texture` (`src/environment/foliage/material.rs`), `CloudLayerConfig::grid_radius` (`src/environment/clouds.rs`), `generate_star_directions` (`src/environment/stars.rs`), `PendingThunder::strike_pos` (`src/audio/weather_audio.rs`) e `insect_long1.ogg` duplicado (`src/audio/ambience.rs`).

### Lote 1.4 — Gameplay, Menu e Map (Sistemas No-op e Branches Mortos)

- [x] `Gameplay`: remover 6 checagens inalcançáveis `fallback_image.is_none()` (`src/gameplay/icon.rs`), ramo idêntico `"Buff: "` (`src/gameplay/consumables.rs:605`) e função identidade `block_origin_from_voxel` (`src/gameplay/targeting.rs:183-185`).
- [x] `Menu`: remover sistemas vazios `update_settings_card_scale` (`src/menu/settings.rs`) e `update_controls_card_scale` (`src/menu/controls.rs`), consultas mortas a `ThemedButton`, ações/branches mortos (`ToggleSubtitles`, `CancelRebind`, `BackToActionMenu`, `is_editing` inalcançável em `race_selection.rs`, `if left_clicked` redundante 9× em `menu_bar.rs`, tautologia `time_pause.is_some()` em `settings.rs`), `std::env::var("USERNAME")` (`skills.rs`, `creative_inventory.rs`), e unificar `"Alpha 0.1.0"` → `"Alpha 0.3.0"` (`loading.rs`).
- [x] `Map`: remover duplo clareamento de chunk grid (`src/map/world_map.rs:2422-2426`), privar `WORLD_MAP_VIEWPORT_WIDTH/HEIGHT` (usados como fallback de layout) e clonar `TerrainGenerator` ativo na task de preload (`src/map/world_map.rs`).

---

## Onda 2 — Bugs Confirmados (P0), Integridade de Estado e Ciclo de Vida de Sessão

### Lote 2.1 — Main, Core e World (Boot, Cache e Integridade)

- [x] `Main`: proteger `set_window_icons` com `#[cfg(target_os = "windows")]`, eliminar `.expect()` fatal por caminho relativo ao CWD e adicionar retry seguro (`src/main.rs:29,31-59,269`); revisar filtro `bevy_ecs::system::system=error` (`:194`) e reabilitar testes unitários (`Cargo.toml:7-16,49-51`).
- [x] `Core`: completar `from_config_str`/`parse_key_code` (`src/core/controls.rs:326-496`), usar HWND primário do Bevy em `confine_mouse_to_window` (`src/core/window_clip.rs:34`), parear `timeEndPeriod(1)` (`src/core/dynamic_fps.rs:248`) e corrigir `scale_alkhemikal_fonts` para escalar apenas fonte Alkhemikal (`src/core/font.rs:53-63`).
- [x] `World`: limpar `ChunkCache` e `column_height_cache` em `handle_terrain_generator_reload` (`src/world/streaming/manager.rs:142-224`), limpar `fluid_levels` e corrigir `modified_chunks` (`src/world/modifications.rs:134-142`), corrigir política LRU em `ChunkCache` (`src/world/cache.rs:48-86`), sincronizar `remesh_set`/`remesh` em `unloader.rs:44`, validar `index < CHUNK_VOLUME` em `Chunk::set_shape_raw` (`src/world/chunk.rs:525-529`), corrigir `is_unbreakable`/`base_break_time_secs` e `is_secondary_light_variant` (`src/world/block/`), e alinhar `DEFAULT_RENDER_DISTANCE`/`DEFAULT_LOD_RENDER_DISTANCE` (`manager.rs:21-22`).

### Lote 2.2 — Simulation, Generation e Meshing

- [x] `Simulation`: inicializar `VoxelLightRegistry` em `SimulationPlugin` (`src/simulation/mod.rs`), usar `commands.get_entity(...)` em `sync_block_light` (`src/simulation/lighting.rs:149,190`), corrigir colisão de `pool_key` e falta de `VOXEL_SIZE` no `centroid` da lava (`:85-109`), atualizar luzes de lava dinâmica, e corrigir limite fixo de 32 blocos em `is_supported_by_ground` (`src/simulation/fluid.rs:386`).
- [x] `Generation`: remover parâmetro morto `seed` de `sample_blended_biome_color` (`src/generation/biome.rs`) e seed fixa `1337` de `catalog.rs` e `map/color.rs`; trocar `.abs()` por `.unsigned_abs()` (`generator.rs`); sincronizar `sea_level` no inspector; corrigir ramo inalcançável `WarmOcean` (`flora.rs`), ninhos duplos em Oak gigante (`trees.rs`) e `BlockShape::Mushroom` em cogumelos gigantes (`trees.rs`).
- [x] `Meshing`: corrigir grama distante reaparecendo após remesh (`src/meshing/pipeline.rs:620-622`), corrigir hash de `mesh_stick_pile` para usar `world_voxel` (`src/meshing/shapes/fixtures.rs:2044-2047`) e corrigir alpha-tag de `extra_voxel` (`LiquidLava`/`is_leaves`) em `mesh_slab` (`src/meshing/shapes/slabs_stairs.rs:96-106`).

### Lote 2.3 — Player, Entities e Gameplay

- [x] `Player`: consultar `ControlSettings` em `movement.rs:513,522` e `hotbar.rs:1120-1135`, corrigir `player_submersion` para considerar postura e escala racial (`water.rs:135-147`), usar `dt` em `dynamic_light.rs:74`, e parar de recriar textura 128×128 e meshes sem alteração em `survival_hud.rs:1545-1566` e `model.rs:450-459`.
- [x] `Entities`: eliminar vazamento de `Mesh` GPU por spawn (cache por `EnemyFamily`/`AnimalKind`/NPC em `skin.rs`/`rig.rs`), aplicar `defense`/`damage_taken`/knockback em `ai.rs`, adicionar checagem de linha de visão (LOS) em percepção/mira/interação (`ai.rs`, `combat.rs`), avançar RNG nos drops (`combat.rs`), incluir aves em `pick_biome_animal` (`species.rs:669-754`) e restringir alerta de matilha a lobos (`combat.rs:362-384`).
- [x] `Gameplay`: corrigir `BlockPlaceEvent` duplicado e consumo de item ao girar `Globe` (`interaction.rs:352-401,1027-1058`), emitir drops/eventos em quebra em cascata (`:1005-1026`), incluir remesh lateral de cucurbitáceas (`crops.rs:750-751`, `interaction.rs:1132`), corrigir RNG com viés negativo e crescimento de cacau/coco (`crops.rs:728-743`), resolver conflito plantar vs comer + bloquear Spectator + tratar container cheio (`consumables.rs:870-959`), corrigir overlay de quebra preso e colisão de `debris_meshes` (`feedback.rs:224-228,524-558`), e respeitar `ControlSettings`/`MenuState` em `debug.rs:36-49`.

### Lote 2.4 — Environment, Audio, Menu e Map

- [x] `Environment`: adicionar `NoFrustumCulling` em `WeatherBatchMesh`/`FallingLeafBatchMesh`, corrigir arrasto de pegadas e upload contínuo em `update_grass_trail_field` (`trail.rs:130,143-147`), liberar `GroundFog` em tempo limpo úmido (`emitters.rs:99-107`), aplicar `.min(1.0)` em fatores `lerp` (`state.rs:417-421`, `buffer.rs:231-280`), corrigir `dt²` (`world_particles.rs:1404-1406`), corrigir mapeamento de `YewLeaves` (`foliage/particles.rs:408`) e respeitar `ControlSettings` em `F6`/`F7`.
- [x] `Audio`: corrigir corte prematuro de músicas em 190s (`music.rs:273-296`), utilizar todas as 12 variantes de trovão e checar `master <= 0.001` (`weather_audio.rs:246-272`), respeitar submersão/subsolo em `weather_audio.rs`, simplificar `sync_mute_on_unfocus` (`audio/mod.rs:66-80`) e implementar espacialização 3D real em `sfx.rs:92-127` + `SpatialListener`.
- [x] `Menu` & `Map`: corrigir `Enter`/`Escape` saindo de `race_selection` ao desfocar input (`race_selection.rs:2089-2127`), ramp count dinâmico no randomize de pele (`:2510`), contadores do Journal (`journal.rs:348-365,1341-1399`), hitbox HiDPI/direção da câmera no drop (`creative_inventory.rs:4337-4357`), restauração de inventário no editor de diorama (`diorama.rs:1152-1168`), `.chain()` em `controls.rs:85-95`, sincronia de `PauseBannerRightEdge` (`pause.rs:613-639`), respeitar `preload_full_world_map` (`world_map.rs:462-571,2387-2418`), corrigir conflito `Escape`/`M` ao renomear waypoint (`menu/mod.rs:557-559`), uniformizar `safe_zoom` e multiplicar pan por teclado por `dt` (`world_map.rs:1982,2029,2072`).

### Lote 2.5 — Guardas de Pausa/Menu e Teardown Unificado de Sessão

- [x] Adicionar `.run_if(in_state(MenuState::None))` / guarda de `WorldSession` + `dt > 0.0` (preservando `MenuPauseMode::Never`) em: `run_fluid_simulation`, `update_minimap_ui`, `sync_minimap_terrain`, `sync_minimap_marker`, `animate_mob_rigs`, `update_current_target`, `update_animated_block_icons`, `track_journal_progress`, `advance_environment_clock`/`advance_weather_simulation`/`sync_sky_dome`, `ambience.rs`/`weather_audio.rs`/`footsteps.rs`, e evitar contenção de `PauseMenuPlugin`/`MenuDioramaPlugin` durante `MenuState::None`.
- [x] Centralizar teardown único de sessão ao voltar ao `MainMenu` ou reiniciar mundo (unificando `loading.rs` `teardown_world_session` e `pause.rs:Restart`), limpando `FluidUpdateQueue`, `WorldWaypoints` (com plano futuro de persistência por mundo), `LodMeshRegistry`, `PlayerVitals`, caches e luzes.

---

## Onda 3 — Performance em Hot Paths, Alocações por Frame e I/O Assíncrono

### Lote 3.1 — Alocações e Mutações ECS por Frame em UI, HUD, Menus e Map

- [x] `creative_inventory.rs`: cachear `filtered_creative_blocks` apenas quando busca/aba mudar; desativar câmera 3D na aba Creative; eliminar rebuild completo da árvore UI por tecla/clique em `creative_inventory.rs`, `race_selection.rs`, `screenshots.rs`, `main_menu.rs` e `world_map.rs`.
- [x] Eliminar mutações incondicionais e alocações de `String` todo frame em: `survival_hud.rs`, `hotbar.rs`, `player/mod.rs`, `target_hud.rs`, `radial_menu.rs`, `interaction.rs`/`consumables.rs` (`ResMut` só quando mudar), `menu_bar.rs`, `journal.rs`, `menu/mod.rs` (`update_custom_cursor`), `settings.rs` (filtros `With<...>` + `is_changed()` antes de escrever), `controls.rs`, `pause.rs`, `quests.rs`, `skills.rs`, `minimap.rs` (ler `PlayerEnvironmentStatus.current_biome` em vez de `sample_column`) e `world_map.rs`.
- [x] `Core`: cachear estado Win32 em `window_clip.rs`, reagir a `WindowResized` em `window_aspect.rs`, remover busy-wait de 2 ms nos modos econômicos (`dynamic_fps.rs`), usar `VecDeque` em `dev_stats.rs`, e eliminar construções de `ControlSettings::default()` e `format!` por lookup em `controls.rs`, `input_prompts.rs` e `localization.rs`. *(Nota: `ui_scale.rs` foi removido na Onda 1.)*

### Lote 3.2 — I/O Síncrono na Main Thread e RAM Retida em MAIN_WORLD

- [x] Aplicar debounce/escrita assíncrona em `cfg.save()` / saves de disco disparados por cliques de UI (`settings.rs`, `controls.rs`, `world_map.rs`, `dev_stats.rs`, `pause.rs`, `appearance.rs`) e eliminar `create_dir_all`/`exists()` repetidos em `screenshot.rs`.
- [x] Otimizar carregamento de PNGs e liberar cópia em RAM (`RenderAssetUsages::RENDER_WORLD`) em `meshing/textures.rs`, `gameplay/icon.rs` (cache de PNGs abertos + ícones estáticos em `RENDER_WORLD`), `gameplay/item_drops.rs`, `gameplay/feedback.rs`, `environment/celestial.rs`, `environment/stars.rs`, `environment/particles/{ambient_fish,dragonflies,fluid_bubbles,fluid_splashes}.rs` e previews assíncronos em `menu/screenshots.rs`.

### Lote 3.3 — Hot Paths de CPU em World, Meshing, Generation, Environment, Map, Simulation e Audio

- [x] `World`: usar `Voxel::from_u16` O(1) em `decode_voxel_u16`, inserir hits de `ChunkCache` diretamente sem task pool, compactar paletas em `ChunkStorage::set`, padronizar `bevy::platform::collections::HashMap`, usar evicção suave em `column_height_cache`, e reduzir alocações em `plan_chunk_streaming`. *(Nota: `TerrainGenerator` já era compartilhado por `Arc` em runtime; mantido assim.)*
- [x] `Meshing`: reduzir `extract_slice_bitmask` de 6 para 3 passes, mover buffers em `take_mesh()`, pular `compute_chunk_visibility_mask` em superfície, unificar 3 varreduras em `update_cave_culling_system`, e eliminar alocações em `start_meshing_tasks`/`collect_meshing_tasks`.
- [x] `Generation`: eliminar recálculo 5× de vizinhos na geração de colunas (`sample_column_all` + bloco 18×18 em `get_or_build_chunk_columns`), avaliar `surface_material_at` 1× em `generate_chunk`, e aliviar contenção do `Mutex` global via `SHARED_COLUMN_CACHE` com 16 shards.
- [x] `Environment`: multiplicar `emit_weather_particles` por `dt`, reduzir probes `get_voxel` com cache por coluna + leitura de `PlayerEnvironmentStatus.current_biome`, eliminar raycasts celestes desnecessários abaixo do horizonte em `environment/mod.rs`, reutilizar os 5 `Vec`s de malha nos 10 pools de partículas (`weather/particles/renderer.rs`, `foliage/particles.rs` e os 8 sistemas em `environment/particles/`), remover `.chain()` artificial entre partículas em `EnvironmentPlugin`, compartilhar `StandardMaterial` de raio e evitar mutação de assets ociosos (`celestial.rs`, `stars.rs`).
- [x] `Simulation`, `Entities` & `Audio`: reutilizar `&mut Vec<IVec3>` em `fluid.rs` + early-exit por paleta/uniformidade em `sync_chunk_lights`, aplicar throttle de `0.5s` em `discover_nearby_mobs_in_journal`, e pausar os loops Vorbis em volume `<= 0.0001` em `audio/ambience.rs` e `audio/weather_audio.rs`. *(Nota: etapas guiadas por profiler — rasterização CPU de `world_map.rs`, budget de `MapCache` e sistemas de `player` — permanecem para medição dedicada com profiler.)*

---

## Onda 4 — Deduplicação de Infraestrutura e Desacoplamento Arquitetural

### Lote 4.1 — Infraestrutura Compartilhada de UI e Localização

- [x] Transformar `DarkFantasyUiKit` em `Resource` único carregado no `Startup` (substituindo 10+ chamadas `load`) e centralizar `make_font` + botões ribbon (`FantasyButtonStyle`). *(Implementado via `FromWorld` + `ui_text_font` em `src/menu/theme.rs`, registrado no `MenuPlugin` e migrado em 14 módulos).*
- [x] Criar widget único de input de texto (`KeyboardInput`, unificando `race_selection.rs`, `journal.rs`, `creative_inventory.rs` e `world_map.rs`). *(Helper central `src/menu/text_input.rs` com `TextInputOutcome`, `apply_keyboard_input` e `apply_filtered_keyboard_input`).*
- [x] Unificar formatação de relógio/clima/ícones (`minimap.rs`, `menu_bar.rs`, `journal.rs`) e helper centralizado de estados de pausa (`MenuState`).
- [x] Migrar todas as strings PT/EN hardcoded para `assets/lang/*.json` (`entities/species.rs`, `gameplay/consumables.rs`, `target_hud.rs`, `radial_menu.rs`, `player/survival_hud.rs`, `menu/*`, `map/minimap.rs`). *(53 chaves adicionadas em `assets/lang/en_US.json` e `assets/lang/pt_BR.json`).*

### Lote 4.2 — Infraestrutura de Engine, Config e Limites de Domínio

- [x] Unificar PRNG/LCG e hashes 2D/3D em `src/core/noise.rs` (eliminando cópias em `player`, `entities`, `meshing`, `generation`, `environment`, `gameplay` e `audio`). *(Adicionado `FastRng` em `src/core/noise.rs` e substituídos LCGs duplicados em `audio`, `weather`, `foliage` e 7 módulos de `particles`; hashes específicos de terreno/geração preservados sem alteração de determinismo).*
- [x] Unificar builders de caixas UV (`UvBoxBuilder`/`VoxelBoxBuilder`/`push_*_box`/`create_cube_mesh`), conversão mundo → voxel, conversão cursor → viewport → mundo (`world_map.rs`), e helpers/listas duplicadas em `world/block/` e `meshing/`. *(`UvBoxBuilder` em `src/meshing/box_builder.rs` para `entities/rig.rs` e `player/model.rs`, `cursor_to_map_coords` em `src/map/world_map.rs` e `src/world/fluid_geom.rs`; refatoração estrutural maior de `world/block/` e `meshing/` segue no Lote 5.2).*
- [x] Unificar `LocalConfig` eliminando `GameSettings` como segunda fonte de verdade; particionar `LocalConfig` por domínio; mover bootstrap de `main.rs` para métodos de `LocalConfig`/`ScreenMode`; organizar plugins em `PluginGroup` + feature flag para `EguiPlugin`/`TerrainInspectorPlugin`/`DevStatsPlugin`. *(`GameSettings` removido e migrado para `LocalConfig`; `ScreenMode` em `src/core/config.rs`; `VoxelEnginePlugins` em `src/lib.rs` e feature `dev-tools` no `Cargo.toml`; esquema plano do `local_config.json` preservado por retrocompatibilidade).*
- [x] Resolver inversão de dependência em `src/core/` (desacoplar `dev_stats.rs`, `screenshot.rs`, `window_clip.rs`, `dynamic_fps.rs`, `render_scale.rs`, `localization.rs` de `menu`/`player`/`world`). *(Via `CoreRuntimeBridge` em `src/core/mod.rs`, `MainRenderCamera` em `src/core/render_scale.rs` e trait `LocalizedVoxel` em `src/core/localization.rs`).*
- [x] Corrigir acoplamentos de domínio: mover VFX de `audio/footsteps.rs` para `environment/particles`, centralizar `ui_volume` em `AudioSettings`, substituir `SoundMaterial::from_voxel` por categoria sem `.label().contains()`, e mover `compute_fluid_corner_offsets` para módulo compartilhado de geometria. *(Também atualizados os testes em `tests/suite/menu.rs` e `tests/suite/ores.rs` e corrigido `SoundMaterial::from_voxel` para `Voxel::GravelSandy`).*

---

## Onda 5 — Modularização dos Arquivos Monolíticos

### Lote 5.1 — Generation (Separar trees.rs e Fatiar generator.rs / flora.rs)

- [ ] Deixar apenas árvores em `src/generation/trees.rs` (4.339 linhas) e mover cogumelos gigantes, arbustos, boulders, sea stacks, cupinzeiros, monólitos, troncos caídos, ninhos e amostragem LOD para arquivos próprios (unificando seleção LOD0/LOD).
- [ ] Fatiar `src/generation/generator.rs` (2.136 linhas) e `src/generation/flora.rs` (1.939 linhas), deduplicando samplers celulares 3×3; mover `src/generation/inspector.rs` para módulo de debug.

### Lote 5.2 — World e Meshing

- [ ] Avaliar separação entre blocos de mundo e itens de inventário no mega-enum `Voxel` (removendo `transmute` e faixas numéricas frágeis) e eliminar matching por substring em `props.rs`/`connection.rs`.
- [ ] Fatiar `src/meshing/shapes/fixtures.rs` (2.888 linhas), extrair culling/transições de `greedy.rs` (2.016 linhas), desmembrar `shapes/mod.rs` (1.319 linhas), `lod.rs` (1.139 linhas, unificando 4 loops de paredes) e `pipeline.rs` (1.067 linhas).

### Lote 5.3 — Player, Entities, Environment e Gameplay

- [ ] Fatiar `src/player/survival_hud.rs` (2.426 linhas → vitais, retrato 3D, HUD), `src/player/model.rs` (1.917 linhas) e `src/player/hotbar.rs` (1.211 linhas).
- [ ] Fatiar `src/entities/rig.rs` (1.513 linhas), `src/entities/skin.rs` (1.015 linhas) e separar UI de inspector de `src/entities/spawner.rs`.
- [ ] Fatiar `src/environment/particles/world_particles.rs` (1.683 linhas), `src/environment/clouds.rs` (875 linhas), `src/environment/weather/particles/emitters.rs` (701 linhas) e extrair base comum dos 9 pools de partículas.
- [ ] Fatiar `src/gameplay/interaction.rs` (1.454 linhas), `src/gameplay/icon.rs` (1.225 linhas), `src/gameplay/consumables.rs` (990 linhas) e extrair tabela geral de drops de `src/gameplay/crops.rs`.

### Lote 5.4 — Map Modularizado

- [ ] Fatiar `src/map/world_map.rs` (2.725 linhas) em: modelo de waypoints/dados, preload assíncrono, construção de UI, input/menu de contexto e rasterização/overlays.

### Lote 5.5 — Menu Modularizado

- [ ] Fatiar gradualmente (um arquivo por vez): `creative_inventory.rs` (4.788 linhas), `settings.rs` (3.726 linhas), `journal.rs` (3.339 linhas), `race_selection.rs` (2.652 linhas), `main_menu.rs` (1.974 linhas), `controls.rs` (1.341 linhas), `diorama.rs` (1.235 linhas) e `skills.rs` (1.228 linhas).
