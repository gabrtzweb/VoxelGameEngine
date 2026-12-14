# Plano de Auditoria

## Resumo da Contagem de Arquivos (Diretório `src/`)

**Total de arquivos:** 159

### Contagem por Diretório/Subdiretório

| Diretório | Quantidade de Arquivos |
| ----------- | ------------------------ |
| `src/player/` | 16 |
| `src/menu/` | 15 |
| `src/core/` | 15 |
| `src/gameplay/` | 12 |
| `src/audio/` | 10 |
| `src/environment/particles/` | 9 |
| `src/generation/` | 9 |
| `src/entities/` | 8 |
| `src/environment/` | 8 |
| `src/world/block/` | 7 |
| `src/meshing/` | 7 |
| `src/world/streaming/` | 7 |
| `src/environment/foliage/` | 7 |
| `src/world/` | 5 |
| `src/meshing/shapes/` | 5 |
| `src/map/` | 5 |
| `src/simulation/` | 4 |
| `src/environment/weather/particles/` | 4 |
| `src/environment/weather/` | 4 |
| `src/` (raiz) | 2 |

**Validação:** A soma de todos os diretórios (159) corresponde exatamente ao total de arquivos encontrados na varredura recursiva.

---

A seguir estão listados os módulos de auditoria ordenados do mais crítico para o menos crítico, baseados na importância para a funcionalidade básica do jogo e na complexidade da implementação:

## Módulos Críticos — Núcleo do Jogo

- [x] **Core** (`src/core/`)
  - `src/core/config.rs` (1377 linhas) — Configurações centrais
  - `src/core/controls.rs` (637 linhas) — Sistema de controle
  - `src/core/dev_stats.rs` (508 linhas) — Estatísticas de desenvolvimento
  - `src/core/dynamic_fps.rs` (261 linhas) — FPS dinâmico
  - `src/core/font.rs` (63 linhas) — Sistema de fontes
  - `src/core/input_prompts.rs` (382 linhas) — Prompts de entrada
  - `src/core/localization.rs` (178 linhas) — Localização
  - `src/core/math.rs` (39 linhas) — Matemática básica
  - `src/core/mod.rs` (33 linhas) — Módulo core
  - `src/core/noise.rs` (666 linhas) — Gerador de ruído
  - `src/core/render_scale.rs` (252 linhas) — Escala de renderização
  - `src/core/screenshot.rs` (409 linhas) — Captura de tela
  - `src/core/ui_scale.rs` (44 linhas) — Escala da interface
  - `src/core/window_aspect.rs` (120 linhas) — Aspecto da janela
  - `src/core/window_clip.rs` (126 linhas) — Clipping da janela

- [x] **World** (`src/world/`, `src/world/block/`, `src/world/streaming/`)
  - `src/world/cache.rs` (336 linhas) — Cache de dados
  - `src/world/chunk.rs` (580 linhas) — Chunk do mundo
  - `src/world/mod.rs` (34 linhas) — Módulo world
  - `src/world/modifications.rs` (143 linhas) — Modificações do mundo
  - `src/world/storage.rs` (319 linhas) — Armazenamento do mundo
  - `src/world/block/catalog.rs` (1072 linhas) — Catálogo de blocos
  - `src/world/block/connection.rs` (194 linhas) — Conexões de blocos
  - `src/world/block/data.rs` (626 linhas) — Dados do mundo
  - `src/world/block/mod.rs` (15 linhas) — Módulo block
  - `src/world/block/props.rs` (1064 linhas) — Propriedades
  - `src/world/block/shape.rs` (527 linhas) — Formas de blocos
  - `src/world/block/voxel.rs` (994 linhas) — Voxel
  - `src/world/streaming/loader.rs` (148 linhas) — Carregador
  - `src/world/streaming/lod_scheduler.rs` (136 linhas) — Agendador LOD
  - `src/world/streaming/manager.rs` (230 linhas) — Manager
  - `src/world/streaming/mod.rs` (16 linhas) — Módulo streaming
  - `src/world/streaming/planner.rs` (466 linhas) — Planejador
  - `src/world/streaming/queues.rs` (30 linhas) — Filas
  - `src/world/streaming/unloader.rs` (61 linhas) — Descarregador

- [x] **Player** (`src/player/`)
  - `src/player/appearance.rs` (964 linhas) — Aparência do jogador
  - `src/player/camera.rs` (221 linhas) — Câmera
  - `src/player/collision.rs` (501 linhas) — Colisão
  - `src/player/controller.rs` (4 linhas) — Controller
  - `src/player/dynamic_light.rs` (99 linhas) — Luz dinâmica
  - `src/player/game_mode.rs` (135 linhas) — Modo de jogo
  - `src/player/hotbar.rs` (1211 linhas) — Hotbar
  - `src/player/inventory.rs` (110 linhas) — Inventário
  - `src/player/mod.rs` (626 linhas) — Módulo player
  - `src/player/model.rs` (1917 linhas) — Modelo do jogador
  - `src/player/movement.rs` (886 linhas) — Movimento
  - `src/player/race.rs` (659 linhas) — Raça
  - `src/player/spectator.rs` (103 linhas) — Espectador
  - `src/player/state.rs` (166 linhas) — Estado do jogador
  - `src/player/survival_hud.rs` (2426 linhas) — HUD de sobrevivência
  - `src/player/water.rs` (173 linhas) — Água

## Módulos de Entidades e Física

- [x] **Entities** (`src/entities/`)
  - `src/entities/ai.rs` (539 linhas) — IA de entidades
  - `src/entities/combat.rs` (416 linhas) — Combate
  - `src/entities/mod.rs` (43 linhas) — Módulo entities
  - `src/entities/physics.rs` (316 linhas) — Física
  - `src/entities/rig.rs` (1513 linhas) — Rig
  - `src/entities/skin.rs` (1015 linhas) — Pele/aparência da entidade
  - `src/entities/spawner.rs` (555 linhas) — Spawner
  - `src/entities/species.rs` (868 linhas) — Espécies

- [x] **Meshing** (`src/meshing/`, `src/meshing/shapes/`)
  - `src/meshing/async_mesher.rs` (344 linhas) — Mesh assíncrono
  - `src/meshing/culling.rs` (657 linhas) — Culling de renderização
  - `src/meshing/greedy.rs` (2016 linhas) — Algoritmo greedy
  - `src/meshing/lod.rs` (1139 linhas) — LOD (Level of Detail)
  - `src/meshing/mod.rs` (38 linhas) — Módulo meshing
  - `src/meshing/pipeline.rs` (1067 linhas) — Pipeline de renderização
  - `src/meshing/textures.rs` (1131 linhas) — Texturas
  - `src/meshing/shapes/fixtures.rs` (2888 linhas) — Fixtures
  - `src/meshing/shapes/mod.rs` (1319 linhas) — Módulo shapes
  - `src/meshing/shapes/mushroom.rs` (222 linhas) — Cogumelos
  - `src/meshing/shapes/pillars_walls.rs` (362 linhas) — Pilares e paredes
  - `src/meshing/shapes/slabs_stairs.rs` (326 linhas) — Lajes e escadas

## Módulos de Geração do Mundo

- [x] **Generation** (`src/generation/`)
  - `src/generation/biome.rs` (823 linhas) — Biomas
  - `src/generation/flora.rs` (1939 linhas) — Flora
  - `src/generation/generator.rs` (2136 linhas) — Gerador de mundo
  - `src/generation/inspector.rs` (174 linhas) — Inspector
  - `src/generation/laboratory_map.rs` (815 linhas) — Mapa do laboratório
  - `src/generation/mod.rs` (15 linhas) — Módulo generation
  - `src/generation/ores.rs` (239 linhas) — Minérios
  - `src/generation/strata.rs` (351 linhas) — Estratos
  - `src/generation/trees.rs` (4339 linhas) — Árvores

- [x] **Environment** (`src/environment/`, `src/environment/foliage/`, `src/environment/particles/`, `src/environment/weather/`)
  - `src/environment/atmosphere.rs` (654 linhas) — Atmosfera
  - `src/environment/celestial.rs` (534 linhas) — Celestes
  - `src/environment/clouds.rs` (875 linhas) — Nuvens
  - `src/environment/mod.rs` (328 linhas) — Módulo environment
  - `src/environment/post_process.rs` (768 linhas) — Pós-processamento
  - `src/environment/sky.rs` (360 linhas) — Céu
  - `src/environment/stars.rs` (257 linhas) — Estrelas
  - `src/environment/time.rs` (286 linhas) — Tempo

  ### Submódulos de Environment

  #### Foliage (`src/environment/foliage/`)

  - `src/environment/foliage/config.rs` (66 linhas) — Configuração de vegetação
  - `src/environment/foliage/generator.rs` (250 linhas) — Gerador de vegetação
  - `src/environment/foliage/material.rs` (138 linhas) — Materiais da vegetação
  - `src/environment/foliage/mod.rs` (60 linhas) — Módulo foliage
  - `src/environment/foliage/particles.rs` (674 linhas) — Partículas de vegetação
  - `src/environment/foliage/trail.rs` (179 linhas) — Rastro
  - `src/environment/foliage/uniforms.rs` (166 linhas) — Uniformes de shader

  #### Particles (`src/environment/particles/`)

  - `src/environment/particles/ambient_fish.rs` (441 linhas) — Peixes ambientais
  - `src/environment/particles/dragonflies.rs` (377 linhas) — Libélulas
  - `src/environment/particles/fluid_bubbles.rs` (309 linhas) — Bolhas de fluido
  - `src/environment/particles/fluid_splashes.rs` (471 linhas) — Respingos de fluido
  - `src/environment/particles/mod.rs` (28 linhas) — Módulo particles
  - `src/environment/particles/shooting_stars.rs` (291 linhas) — Estrelas cadentes
  - `src/environment/particles/water_godrays.rs` (312 linhas) — Raios de luz na água
  - `src/environment/particles/wind_streaks.rs` (354 linhas) — Rajadas de vento
  - `src/environment/particles/world_particles.rs` (1683 linhas) — Partículas do mundo

  #### Weather (`src/environment/weather/`)

  - `src/environment/weather/lightning.rs` (455 linhas) — Relâmpagos
  - `src/environment/weather/mod.rs` (41 linhas) — Módulo weather
  - `src/environment/weather/state.rs` (427 linhas) — Estado do clima
  - `src/environment/weather/wind.rs` (106 linhas) — Vento

  #### Weather Particles (`src/environment/weather/particles/`)

  - `src/environment/weather/particles/mod.rs` (35 linhas) — Módulo weather/particles
  - `src/environment/weather/particles/renderer.rs` (268 linhas) — Renderizador
  - `src/environment/weather/particles/buffer.rs` (289 linhas) — Buffer de partículas
  - `src/environment/weather/particles/emitters.rs` (701 linhas) — Emissores de partículas

## Sistemas de Gameplay

- [x] **Gameplay** (`src/gameplay/`)
  - `src/gameplay/consumables.rs` (990 linhas) — Consumíveis
  - `src/gameplay/crops.rs` (781 linhas) — Cultivos
  - `src/gameplay/debug.rs` (79 linhas) — Ferramentas de debug
  - `src/gameplay/feedback.rs` (623 linhas) — Feedback ao jogador
  - `src/gameplay/icon.rs` (1225 linhas) — Ícones
  - `src/gameplay/interaction.rs` (1454 linhas) — Interação
  - `src/gameplay/item_drops.rs` (913 linhas) — Queda de itens
  - `src/gameplay/mod.rs` (54 linhas) — Módulo gameplay
  - `src/gameplay/radial_menu.rs` (241 linhas) — Menu radial
  - `src/gameplay/shaping.rs` (297 linhas) — Modelagem
  - `src/gameplay/targeting.rs` (416 linhas) — Alvo
  - `src/gameplay/target_hud.rs` (359 linhas) — HUD de mira

- [x] **Audio** (`src/audio/`)
  - `src/audio/ambience.rs` (330 linhas) — Ambiente sonoro
  - `src/audio/block_audio.rs` (115 linhas) — Áudio de blocos
  - `src/audio/footsteps.rs` (357 linhas) — Sons de passos
  - `src/audio/material.rs` (532 linhas) — Materiais sonoros
  - `src/audio/mod.rs` (89 linhas) — Módulo audio
  - `src/audio/music.rs` (352 linhas) — Música
  - `src/audio/settings.rs` (56 linhas) — Configurações de áudio
  - `src/audio/sfx.rs` (127 linhas) — SFX
  - `src/audio/ui.rs` (79 linhas) — Áudio da interface
  - `src/audio/weather_audio.rs` (287 linhas) — Áudio do clima

## Interface do Usuário e Menu

- [x] **Menu** (`src/menu/`)
  - `src/menu/controls.rs` (1341 linhas) — Controles do menu
  - `src/menu/creative_inventory.rs` (4788 linhas) — Inventário criativo
  - `src/menu/diorama.rs` (1235 linhas) — Diorama
  - `src/menu/journal.rs` (3339 linhas) — Journal
  - `src/menu/loading.rs` (700 linhas) — Tela de carregamento
  - `src/menu/main_menu.rs` (1974 linhas) — Menu principal
  - `src/menu/menu_bar.rs` (669 linhas) — Barra do menu
  - `src/menu/mod.rs` (963 linhas) — Módulo menu
  - `src/menu/pause.rs` (1041 linhas) — Pause screen
  - `src/menu/quests.rs` (230 linhas) — Missões
  - `src/menu/race_selection.rs` (2652 linhas) — Seleção de raça
  - `src/menu/screenshots.rs` (958 linhas) — Capturas
  - `src/menu/settings.rs` (3726 linhas) — Configurações
  - `src/menu/skills.rs` (1228 linhas) — Habilidades
  - `src/menu/theme.rs` (966 linhas) — Tema

## Mapa e Minimapas

- [x] **Map** (`src/map/`)
  - `src/map/cache.rs` (392 linhas) — Cache de mapa
  - `src/map/color.rs` (120 linhas) — Cores do mapa
  - `src/map/minimap.rs` (827 linhas) — Minimapas
  - `src/map/mod.rs` (25 linhas) — Módulo map
  - `src/map/world_map.rs` (2725 linhas) — Mapa mundial

## Simulação e Física

- [x] **Simulation** (`src/simulation/`)
  - `src/simulation/crops.rs` (268 linhas) — Simulação de cultivos
  - `src/simulation/fluid.rs` (494 linhas) — Simulação de fluido
  - `src/simulation/lighting.rs` (196 linhas) — Iluminação
  - `src/simulation/mod.rs` (17 linhas) — Módulo simulation

## Sistema Principal

- [x] **Main** (`src/`)
  - `src/lib.rs` (12 linhas) — Biblioteca principal
  - `src/main.rs` (271 linhas) — Ponto de entrada

---

## Achados por Módulo

### Core (`src/core/`)

#### Alta — Core

- **[Confirmado no código] Arquivo monolítico, sobrescrita silenciosa de config e presets inconsistentes (`src/core/config.rs`):**
  - `LocalConfig` (`src/core/config.rs:447-758`) concentra >60 campos planos de domínios distintos (render/GPU, áudio, controles, UI/menu, câmera, mapa, gameplay, debug) com ~50 funções `default_*()` manuais. Deveria ser particionada por domínio (ex.: `GraphicsConfig`, `AudioConfig`, `UiConfig`, `GameplayConfig`).
  - `LocalConfig::load_or_default` (`src/core/config.rs:1166`) força `config.gui_scale = 3;` após desserializar `local_config.json`, descartando silenciosamente a escolha do usuário.
  - `LocalConfig::default()` (`src/core/config.rs:1043`) define `preset: Some(PerformancePreset::Medium)`, mas seus valores (`render_distance: 12`, `lod_render_distance: 52`, `render_scale: 0.75`, `target_fps: Unlocked`, `mesh_upload_budget: 24`, `transmission_enabled: true`, `leaf_culling: true`) divergem de `apply_preset(PerformancePreset::Medium)` (`src/core/config.rs:1233-1256`).
  - Estado duplicado entre `shadow_quality` e `shadows_enabled` (`src/core/config.rs:540-544`), exigindo sincronização manual em `apply_preset`.
  - `cycle_grass_style` (`src/core/config.rs:860-862`) é no-op e retorna sempre `"segmented"`, contradizendo o comentário em `src/core/config.rs:631`.

- **[Confirmado no código] Inversão de dependência — `src/core/` acoplado a módulos de alto nível:**
  - `src/core/dev_stats.rs:7-14,190-196` importa `environment`, `gameplay`, `generation`, `meshing`, `player`, `world` e `menu`. `DevStatsPlugin` é um HUD de diagnóstico de alto nível e não pertence à camada base `core`.
  - `src/core/screenshot.rs:15` importa `crate::menu::{MenuState, theme::palette}` e mistura captura de tela com UI (toast e flash overlay).
  - `src/core/window_clip.rs:3,85` importa `crate::menu::{GameSettings, MenuState, ScreenMode}` e `crate::player::InspectorInteraction`.
  - `src/core/dynamic_fps.rs:150-151,198-206` importa `crate::menu::{MenuState, MenuReturnTarget}` para impor cap de 120 FPS no menu principal.
  - `src/core/render_scale.rs:15,137-138` importa `crate::player::PlayerCamera` e acopla a inicialização de `bevy_egui::PrimaryEguiContext` ao sistema de render scale.
  - `src/core/localization.rs:154` depende de `crate::world::Voxel` em `Localization::t_block`.

- **[Confirmado no código / Suspeita — exige profiling] Render target off-screen permanente em 100% de escala e `FSR 1.0` não implementado (`src/core/render_scale.rs`):**
  - Apesar do comentário em `src/core/render_scale.rs:142` indicar ocultar o nó em 100%, `sync_render_scale` (`src/core/render_scale.rs:206-251`) mantém `Camera3d` renderizando para `RenderTarget::Image` (`Rgba8UnormSrgb`) e exibindo `RenderScaleBackgroundNode` (`Display::Flex`) via `Camera2d` mesmo com `render_scale == 1.00`.
  - `UpscalingFilter::Fsr1` e `UpscalingFilter::Bilinear` executam o mesmo ramo (`ImageSampler::linear()`) em `src/core/render_scale.rs:217-221`, sem passe de reconstrução FSR 1.0.
  - *[Suspeita — exige profiling]*: o passe extra de cópia/composição em escala nativa (100%) pode adicionar latência e custo de bandwidth de VRAM em 1440p/4K.

#### Média — Core

- **[Confirmado no código] Chamadas Win32 por frame sem cache de estado e alvo de janela frágil (`src/core/window_clip.rs`):**
  - `manage_cursor_confinement` (`src/core/window_clip.rs:78-118`) chama `confine_mouse_to_window` em todo frame no `PreUpdate` (invocando `GetForegroundWindow`, `GetClientRect`, `ClientToScreen` 2x e `ClipCursor`), mesmo quando foco, modo de tela e geometria não mudaram.
  - `confine_mouse_to_window` (`src/core/window_clip.rs:34`) usa `GetForegroundWindow()` em vez do HWND da janela primária do Bevy, podendo atuar sobre outra janela em transições de foco.

- **[Confirmado no código / Suspeita — exige profiling] Busy-wait no pacer de FPS e `timeBeginPeriod(1)` sem liberação (`src/core/dynamic_fps.rs`):**
  - `dynamic_fps_pacer` (`src/core/dynamic_fps.rs:218-240`) executa spin-loop (`std::hint::spin_loop()`) nos últimos 2 ms de todo frame limitado, inclusive em estados de economia de energia (`Idle`, `Unfocused`, `Battery`).
  - `DynamicFpsPlugin::build` (`src/core/dynamic_fps.rs:248`) chama `timeBeginPeriod(1)` no Windows sem correspondente `timeEndPeriod(1)`.
  - *[Suspeita — exige profiling]*: o spin-loop de 2 ms por frame pode elevar o consumo de CPU e bateria justamente nos modos de economia.

- **[Confirmado no código] Alocações evitáveis em hot paths e sistemas de atualização:**
  - `ControlSettings::get_binding` (`src/core/controls.rs:574-582`) e `InputPromptAtlas::tiles_for_action` (`src/core/input_prompts.rs:194-196`) constroem `ControlSettings::default()` (alocando um `HashMap` de 33 itens) como fallback para consultar uma única ação.
  - `Localization::t_block` (`src/core/localization.rs:154-163`) aloca `String` via `format!("block.{}", voxel.id())` a cada lookup; `Localization::t_fmt` (`src/core/localization.rs:137-144`) aloca `placeholder` e uma nova `String` por argumento no loop.
  - `update_dev_stats` (`src/core/dev_stats.rs:235-237,256-263`) usa `Vec::remove(0)` (shift O(n) por frame em vez de `VecDeque`/ring buffer), clona e ordena `fps_history` a cada 0,25 s, e reescreve `*bg_color`/`*border_color` a cada intervalo mesmo sem mudança de modo. *[Suspeita — exige profiling]*: em `DebugHudMode::Extended`, `laboratory_map.sample_column_data` (`src/core/dev_stats.rs:405`) roda na thread principal a cada 0,25 s.

- **[Confirmado no código] I/O síncrono na thread principal:**
  - `handle_debug_hud_input` (`src/core/dev_stats.rs:170`) chama `cfg.save()` (`fs::write` síncrono em `src/core/config.rs:1177`) dentro de `Update`, descartando erros silenciosamente.
  - `screenshots_dir` (`src/core/screenshot.rs:19-27`) executa `std::fs::create_dir_all` em toda chamada, e `next_screenshot_path` (`src/core/screenshot.rs:94-101`) faz checagens síncronas `exists()` na thread principal.

#### Baixa — Core

- **[Confirmado no código] Desserialização incompleta de bindings em `src/core/controls.rs`:**
  - `InputBinding::to_config_str` (`src/core/controls.rs:326-331`) serializa `MouseButton::Other(n)` e qualquer `KeyCode` via `Debug`, mas `from_config_str`/`parse_key_code` (`src/core/controls.rs:334-348,426-496`) não parseiam `MouseButton::Other` nem várias teclas suportadas por `src/core/input_prompts.rs:52-165` (ex.: `Delete`, `Home`, `Minus`, `Equal`, `BracketLeft`, `Numpad*`).
  - `key_code_display_name` (`src/core/controls.rs:352-423`) e `parse_key_code` (`src/core/controls.rs:426-496`) duplicam manualmente listas longas de variantes.

- **[Confirmado no código] Boilerplate duplicado e redundâncias menores:**
  - 10 enums em `src/core/config.rs` (além de `DebugHudMode` em `src/core/dev_stats.rs:29-47` e `Locale` em `src/core/localization.rs:39-51`) repetem `next()`/`prev()` manualmente; `next_render_scale`/`prev_render_scale` (`src/core/config.rs:1325-1341`) e `next_mesh_upload_budget`/`prev_mesh_upload_budget` (`src/core/config.rs:1361-1377`) repetem o mesmo padrão de navegação em array.
  - `Localization::reload_active` (`src/core/localization.rs:99-105`) clona o `HashMap` inteiro de `fallback` para `translations` quando `active_locale == Locale::EnUs`, duplicando a tabela em memória sem necessidade (pois `t()` já recorre a `fallback`). `t_args` (`src/core/localization.rs:148-150`) é alias redundante de `t_fmt`.
  - `spawn_screenshot_toast` (`src/core/screenshot.rs:338-340`) recria `FontSource::from(f.handle.clone())` em vez de usar `AppFont::source()` (`src/core/font.rs:23-25`).
  - `enforce_aspect_ratio_16_9` (`src/core/window_aspect.rs:38-120`) e `update_adaptive_ui_scale` (`src/core/ui_scale.rs:20-44`) fazem polling de `Window` todo frame em vez de reagir a `WindowResized`.
  - `scale_alkhemikal_fonts` (`src/core/font.rs:53-63`) escala todo `TextFont` sem verificar se a fonte é efetivamente Alkhemikal.

- **[Confirmado no código / Suspeita — exige profiling] Pseudo-SIMD escalar e micro-divergência de precisão em `src/core/noise.rs`:**
  - `Simd4f`/`Simd4u`/`Simd4i` (`src/core/noise.rs:282-509`) operam elemento-a-elemento em arrays sem intrinsics SIMD reais. *[Suspeita — exige profiling]*: requer verificação de assembly/benchmark para confirmar se o LLVM auto-vetoriza `hash_2d_x4` e `gather_grad2d`.
  - `hash_2d_f32` (`src/core/noise.rs:53`) divide por `u32::MAX as f32` enquanto `hash_2d_f32_x4` (`src/core/noise.rs:527-533`) multiplica pelo inverso, podendo introduzir diferenças de 1 ULP entre os caminhos escalar e x4.

### World (`src/world/`, `src/world/block/`, `src/world/streaming/`)

#### Alta — World

- **[Confirmado no código] Bugs de integridade de estado em cache, modificações e reload de terreno:**
  - `handle_terrain_generator_reload` (`src/world/streaming/manager.rs:142-224`) limpa `world`, `modifications`, `map_cache` e filas, mas **não limpa `ChunkCache` nem `state.column_height_cache`**. Após reload/troca de seed, `start_generation_tasks` (`src/world/streaming/loader.rs:57-68`) continua servindo chunks antigos do cache e `plan_chunk_streaming` reutiliza limites de altura do terreno anterior.
  - `WorldModificationStore::clear` (`src/world/modifications.rs:134-138`) limpa `chunks`, `shapes` e `extra_slabs`, mas **esquece `self.fluid_levels`**, vazando níveis de fluido entre sessões/reloads. Além disso, `modified_chunks` (`src/world/modifications.rs:140-142`) só retorna chaves de `self.chunks`, omitindo chunks alterados apenas em `shapes`, `extra_slabs` ou `fluid_levels`.
  - `ChunkCache` (`src/world/cache.rs:48-86`) declara política LRU, mas `get()` não atualiza `lru_order` e `take()` remove de `entries` sem remover de `lru_order`, acumulando entradas obsoletas na fila e podendo causar evicções incorretas em `insert()`.
  - `process_chunk_unloads` (`src/world/streaming/unloader.rs:44`) remove `coordinate` de `queues.remesh_set` sem removê-la de `queues.remesh`, dessincronizando conjunto e `VecDeque`.

- **[Confirmado no código] Mega-enum `Voxel` mistura blocos e itens de inventário, depende de `transmute` e faixas numéricas frágeis (`src/world/block/`):**
  - `Voxel` (`src/world/block/voxel.rs:19-656`) reúne 623 variantes combinando blocos de mundo com >150 itens exclusivamente de inventário (`Item*`, `Tool*`, `Craft*`, `Drop*`, `Equip*`, `Drink*`, `Food*`), exigindo guardas como `is_inventory_only_item` (`src/world/block/props.rs:446-463`) e fazendo itens de inventário caírem em `is_crop_billboard` (`src/world/block/props.rs:407-430`).
  - `Voxel::from_u16` (`src/world/block/voxel.rs:663-670`) e `generate_all_voxels` (`src/world/block/voxel.rs:980-990`) usam `unsafe { std::mem::transmute::<u16, Voxel>(...) }` com limites hardcoded (`622`/`620`), enquanto múltiplos predicados em `props.rs` e `catalog.rs` checam faixas de discriminantes (`ROCKS_START..=ROCKS_END`, `TREES_START..=TREES_END`, `AGRI_ITEM_START..=AGRI_ITEM_END`, `EquipRingCopper..=EquipRingTopaz`).
  - Vazamento de responsabilidades para `src/world/block/`: `base_break_time_secs` e `tool_speed_multiplier` (`src/world/block/props.rs:497-616`) inferem regras de gameplay via `starts_with`/`contains` em strings de ID/textura; `Voxel::tint_color_at` (`src/world/block/catalog.rs:649-662`) chama `crate::generation::sample_blended_biome_color` com seed hardcoded `1337`, ignorando a seed real do mundo.
  - Inconsistências de classificação: `is_unbreakable` (`src/world/block/props.rs:1041-1043`) inclui `Mantle | CobbledMantle`, mas `base_break_time_secs` (`src/world/block/props.rs:498`) só retorna `f32::INFINITY` para `Mantle`; `is_unlit_variant` (`src/world/block/voxel.rs:683-696`) inclui variantes acesas (`CandleLit`, `TreeCharred*Lit`).

- **[Confirmado no código / Suspeita — exige profiling] Gargalos de deserialização, armazenamento de chunk e agendamento de cache:**
  - `decode_voxel_u16` (`src/world/cache.rs:176-185`) faz busca linear O(N) em `Voxel::ALL` (620 itens) para cada voxel em `deserialize_chunk`, apesar de `Voxel::from_u16` (`src/world/block/voxel.rs:663-670`) ser O(1). No modo `Paletted` (`src/world/cache.rs:230-241`), `deserialize_chunk` expande para `Vec<Voxel>` (4.096 elementos) apenas para `Chunk::from_voxels` recompactar novamente.
  - `Chunk::set_shape_raw` (`src/world/chunk.rs:525-529`) não valida `index < CHUNK_VOLUME`, podendo causar panic em `mask[index >> 6]` ao desserializar dados corrompidos (`src/world/cache.rs:300`).
  - `start_generation_tasks` (`src/world/streaming/loader.rs:57-68`) despacha chunks já presentes no `ChunkCache` para o `AsyncComputeTaskPool` em vez de inseri-los diretamente, adicionando overhead de task/entidade e latência de frame; também clona `TerrainGenerator` inteiro por tarefa (`src/world/streaming/loader.rs:70`, `src/world/streaming/lod_scheduler.rs:43`).
  - `Chunk::is_uniform` (`src/world/chunk.rs:409-419`) só retorna `true` em `Paletted` quando `*palette_len == 1`, mas `ChunkStorage::set` (`src/world/chunk.rs:71-110`) nunca compacta entradas não usadas da paleta, impedindo chunks editados de regredir para `Uniform`.

#### Média — World

- **[Confirmado no código / Suspeita — exige profiling] Alocações por cruzamento de chunk, reset abrupto de cache de altura e hashers inconsistentes:**
  - `plan_chunk_streaming` (`src/world/streaming/planner.rs:136-190,303-360`) aloca diversas coleções temporárias (`HashSet`/`HashMap`/`Vec`) a cada fronteira de chunk, inclusive `active_meshing_cols` (`src/world/streaming/planner.rs:187-190`) mesmo quando `lod_render_distance == 0`.
  - `state.column_height_cache` (`src/world/streaming/planner.rs:101-103`) executa `.clear()` total ao exceder 8.192 entradas, forçando recálculo simultâneo de ruído na thread principal. *[Suspeita — exige profiling]*: potencial micro-stutter em deslocamentos longos.
  - `src/world/modifications.rs:1`, `src/world/streaming/manager.rs:1`, `src/world/streaming/planner.rs:2` e `src/world/streaming/queues.rs:3` usam `std::collections::{HashMap, HashSet}` (SipHash) para chaves `IVec3`/`IVec2`, enquanto `storage.rs`, `chunk.rs` e `cache.rs` usam `bevy::platform::collections::HashMap`. *[Suspeita — exige profiling]*: overhead em distâncias de render altas.
  - `ChunkStreamingPlugin` (`src/world/streaming/manager.rs:106-140`) acumula acoplamento cruzado com `generation`, `simulation::lighting`, `meshing`, `player`, `map` e `menu` (inicializando inclusive `TerrainGenerator` e `VoxelLightRegistry`).

- **[Confirmado no código] Código duplicado em `world/block/` e `world/streaming/`:**
  - Lógica de priorização por cone de visão (`current_fwd.dot(...)`) copiada 4 vezes em `src/world/streaming/planner.rs:66-77,80-94,157-168,362-377`.
  - Conversão `u8 -> BlockShape` duplicada manualmente em `src/world/cache.rs:272-299` em vez de `BlockShape::from_u8` em `src/world/block/shape.rs`; lista de 22 variantes de `BlockShape` hardcoded em `Chunk::set` (`src/world/chunk.rs:359-385`).
  - Métodos duplicados em `Voxel`: `id`/`label` (`src/world/block/catalog.rs:8-15`) vs `id_str`/`label_str` (`src/world/block/props.rs:1046-1063`); `is_grass_soil` (`src/world/block/catalog.rs:294-296`) vs `has_grass_turf` (`src/world/block/props.rs:337-339`); `is_pillar_block` (`src/world/block/catalog.rs:532-534`) vs `is_axis_aligned`; listas de plantas duplas repetidas entre `is_double_tall_*` (`src/world/block/voxel.rs:858-917`) e `double_tall_*_partner` (`src/world/block/voxel.rs:920-977`).
  - Constante `1024` duplicada como `MAX_VOXEL_TYPES` (`src/world/chunk.rs:4`) e `MAX_VOXEL_COUNT` (`src/world/block/props.rs:166`).

#### Baixa — World

- **[Confirmado no código] Constantes divergentes, código morto e pequenas ineficiências:**
  - `DEFAULT_RENDER_DISTANCE = 8` e `DEFAULT_LOD_RENDER_DISTANCE = 8` (`src/world/streaming/manager.rs:21-22`) divergem de `src/core/config.rs:888-894` (`12` e `52`).
  - Código morto/placeholder: `PAINT_PALETTE` e `paint_color() -> None` (`src/world/block/catalog.rs:601-627`), `is_basket_const() -> false` (`src/world/block/props.rs:202-204`), `is_necklace() -> false` (`src/world/block/voxel.rs:827-829`), e `#![allow(dead_code)]` em `src/world/cache.rs:1` e `src/world/block/mod.rs:1`.
  - Comentários desatualizados em `src/world/block/voxel.rs:658,665,984` referenciando discriminantes `901`/`657` em vez de `622`.
  - `ConnectedCategory::can_connect_to` (`src/world/block/connection.rs:145-151`) usa matching por substring em `id_str()` (`contains("bar")`, `"wall"`, `"fence"`, `"glass"`), sujeito a falsos positivos.
  - `Voxel::from_id` (`src/world/block/catalog.rs:17-22`) faz busca linear em 623 entradas; `affected_chunks` (`src/world/storage.rs:292-319`) aloca `Vec` no heap para no máximo 4 coordenadas.
  - `Chunk::from_voxels` (`src/world/chunk.rs:248-257`) e `Chunk::filled` (`src/world/chunk.rs:196-204`) populam `shapes` e alocam `shape_mask` (512 B) para cada flora/prop mesmo com `orientation == 0` (forma padrão derivável de `voxel.default_shape()`).

### Player (`src/player/`)

#### Alta — Player

- **[Confirmado no código] Arquivos monolíticos misturando simulação, rendering 3D e UI (`src/player/survival_hud.rs`, `src/player/model.rs`, `src/player/hotbar.rs`):**
  - `src/player/survival_hud.rs` (2.426 linhas) concentra: simulação de sobrevivência (fome, sede, oxigênio, afogamento, dano de queda, temperatura, morte e respawn em `:1119-1523`), cena 3D completa de retrato em `RenderLayers::layer(8)` (`:410-526,1525-1577`), geração procedural de texturas de anéis na CPU (`:276-342`), barra de mineração, toast de modo de jogo e 380 linhas em `sync_survival_hud_scale` (`:2046-2426`) com 14 queries mutuamente exclusivas de `&mut Node`. Deveria ser dividido em simulação de vitais, retrato 3D e HUD.
  - `src/player/model.rs` (1.917 linhas) mistura construção procedural de malhas de personagem (`:1390-1917`), máquina de animação/diorama (`:609-1384`), sincronização de itens segurados (`:463-606`) e entidades permanentes de warmup de shader com `NoFrustumCulling` em `y = -500.0` (`:246-293`).
  - `src/player/hotbar.rs` (1.211 linhas) mistura recurso de dados `Hotbar`, tratamento de input/drop/swap-hands e construção/atualização de toda a UI da hotbar + barra de XP + tooltip.

- **[Confirmado no código] Bugs de lógica, input hardcoded e inconsistências de estado:**
  - `creative_movement` (`src/player/movement.rs:513,522`) e `update_hotbar_tooltip` (`src/player/hotbar.rs:1120-1135`) checam `KeyCode::KeyZ` e `Digit1..Digit9` hardcoded em vez de `ControlSettings` (`InputAction::Zoom` / `Hotbar1..9`), quebrando rebinds customizados.
  - `sync_hud_portrait_3d` (`src/player/survival_hud.rs:1545-1566`) recompõe a textura 128×128 na CPU e cria novos `Mesh` em `Assets<Mesh>` toda vez que o jogador fecha qualquer menu (`menu_returned`), mesmo sem alterar aparência, além de duplicar textura e `StandardMaterial` em vez de reutilizar `PlayerCharacterMaterial` (`src/player/appearance.rs:468-471`). `sync_player_race_materials` (`src/player/model.rs:450-459`) também adiciona novos `Mesh` sem remover os antigos.
  - Leitura inconsistente entre `LocalConfig` e `GameSettings`: `update_player_dynamic_light` (`src/player/dynamic_light.rs:28`) e `sync_camera_*` (`src/player/mod.rs:367,414,438`) leem `LocalConfig`, enquanto `movement.rs:568` e `model.rs:504,788` leem `GameSettings`.
  - `player_submersion` (`src/player/water.rs:135-147`) usa `PLAYER_HEIGHT` fixo (1,8 m) ignorando postura (`Crouching`/`Crawling`) e escala racial (`root_scale.y`), ao contrário de `movement.rs:201-207`.
  - `sync_survival_hud_scale` (`src/player/survival_hud.rs:2417-2425`) sobrescreve `TextFont::font_size` diretamente após `FontPlugin` marcar entidades com `AlkhemikalScaled` (`src/core/font.rs:53-63`), divergindo do escalonamento do restante da UI.

- **[Confirmado no código / Suspeita — exige profiling] Hot paths de UI com alocações/mutações por frame e varreduras na thread principal:**
  - `update_survival_hud_ui` (`src/player/survival_hud.rs:1684-1699,1746-1846`) aloca 3 `String` via `format!` todo frame (mesmo sem mudança em HP/Mana/Stamina) e reatribui incondicionalmente `Node::width`, `BackgroundColor`, `BorderColor` e `ImageNode::color` todo frame, disparando change detection de UI continuamente.
  - `update_crosshair_visibility` (`src/player/mod.rs:614-625`), `update_hotbar_tooltip` (`src/player/hotbar.rs:1162-1167`) e `sync_survival_buffs_hud` (`src/player/survival_hud.rs:1882-1930`) reescrevem componentes de UI e/ou formatam `String` de timer todo frame mesmo sem mudança de estado.
  - `update_player_environment_status` (`src/player/state.rs:97-116`) executa até `4 × 24 = 96` chamadas a `terrain_gen.sample_column` na thread principal ao mudar de bloco sob teto. *[Suspeita — exige profiling]*: potencial pico de CPU ao correr em cavernas.
  - `update_player_temperature` (`src/player/survival_hud.rs:1463-1489`) varre `9 × 9 × 4 = 324` voxels via `w.get_voxel` a cada 0,45 s na thread principal (checando ainda `v.id().contains("lava")` por voxel). *[Suspeita — exige profiling]*: custo em CPU do scan periódico.
  - `resolve_third_person_camera_distance` (`src/player/camera.rs:179-218`) faz raymarch de passo fixo de 5 cm (até 160 iterações a 8 m) com loop 3D de `world.get_voxel` a cada passo todo frame em 3ª pessoa. *[Suspeita — exige profiling]*: pode ser substituído por DDA de voxel caso impacte frame time.

#### Média — Player

- **[Confirmado no código] Código duplicado em `src/player/` e com `src/core/`:**
  - `hash2d` e `smooth_noise` em `src/player/appearance.rs:942-964` reimplementam ruído 2D já presente em `src/core/noise.rs`.
  - Conversão posição mundo → voxel duplicada em `src/player/water.rs:149-155`, `src/player/state.rs:59-62`, `src/player/camera.rs:187-192` e `src/player/collision.rs:488-498`.
  - `resolve_x` e `resolve_z` (`src/player/collision.rs:134-266`) duplicam ~130 linhas e chamam `collides_at` seguido de `overlapping_solid_voxels`, varrendo os mesmos voxels duas vezes quando há colisão.
  - Animações de `LeftArm`/`RightArm` e `LeftLeg`/`RightLeg` (`src/player/model.rs:1176-1381`), posicionamento de item segurado (`src/player/model.rs:956-1015`) e troca de mesh/material (`src/player/model.rs:531-604`) são blocos espelhados duplicados.
  - Lista de 6 estados de pausa (`MenuState`) repetida em `src/player/movement.rs:166-173`, `src/player/model.rs:741-751` e `src/player/survival_hud.rs:1194-1204,1390-1400`; leitura de `ControlSettings` com fallback manual repetida ~20 vezes em `spectator.rs`, `movement.rs`, `hotbar.rs` e `model.rs`.
  - `short_binding_label` (`src/player/hotbar.rs:222-243`) duplica formatação de `InputBinding::display_name` (`src/core/controls.rs:306-323`); `try_stack_existing` duplicado entre `Hotbar` (`src/player/hotbar.rs:67-81`) e `PlayerInventory` (`src/player/inventory.rs:72-87`).
  - Paletas de cores em `CharacterRace` e `CharacterSubrace` (`src/player/race.rs:148-181,593-637`) duplicadas e obsoletas frente a `skin_ramps_for_origin` (`src/player/appearance.rs:125-182`); `CharacterRace::ALL` e `PLAYABLE` (`src/player/race.rs:32-43`) são idênticos.

- **[Confirmado no código] Estruturas legadas/redundantes e I/O síncrono:**
  - Componentes legados `PlayerFirstPersonRig`, `PlayerFirstPersonArm` e `PlayerFirstPersonHeldItem` (`src/player/model.rs:57-63,657-695,944-953`) nunca são spawnados, mas permanecem em 3 queries de `update_player_model` e `sync_held_item_meshes`, inflando filtros `Without<...>`.
  - `PlayerRaceMaterials` (`src/player/model.rs:116-122,224-234`) guarda 4 clones do mesmo `Handle<StandardMaterial>` e não é atualizado em `sync_player_race_materials`.
  - `CharacterRoster::load_from_disk` / `save_to_disk` (`src/player/appearance.rs:497-533`) realizam I/O síncrono na thread principal ignorando erros; `CharacterAppearance::default()` (`src/player/appearance.rs:348`) contém nome pessoal hardcoded (`"Rodrigo"`).

#### Baixa — Player

- **[Confirmado no código] Organização, código morto e detalhes menores:**
  - `src/player/controller.rs` (4 linhas) é apenas um re-export fino de `camera` e `movement`.
  - `update_player_dynamic_light` (`src/player/dynamic_light.rs:74`) usa `lerp(light_pos, 0.5)` dependente de framerate (sem `dt`).
  - `sync_survival_buffs_hud` (`src/player/survival_hud.rs:1883-1884`) checa `active_locale.code().starts_with("pt")` hardcoded em vez de chave de tradução em `Localization`.
  - `update_player_environment_status` (`src/player/state.rs:111-114`) possui ramo `else if p.y >= col_here.terrain_height` inalcançável (já tratado na linha 102).
  - `sync_camera_anti_aliasing` (`src/player/mod.rs:437-476`) reinserta componentes `Msaa`/`Fxaa` sempre que qualquer campo de `LocalConfig` muda, sem comparar com o modo atual.
  - `src/player/inventory.rs:23-24,46` mantém `armor_slots` e métodos marcados com `#[allow(dead_code)]`.

### Entities (`src/entities/`)

#### Alta — Entities

- **[Confirmado no código] Vazamento/duplicação de `Mesh` GPU a cada spawn de mob (`src/entities/rig.rs`):**
  - `build_enemy_rig` (`src/entities/rig.rs:381-402`), `build_npc_rig` (`src/entities/rig.rs:493-502`) e `build_animal_rig` (`src/entities/rig.rs:617-654,742-785,882-903,1091,1265-1286`) chamam `meshes.add(...)` para cabeça, corpo, braços/asas, pernas e cauda a cada spawn, sem cache por `(MobKind, variant)` e sem remover os handles de `Assets<Mesh>` ao morrer/despawnar (`src/entities/combat.rs:353`, `src/entities/spawner.rs:138,160,544`). Diferente de `MobMaterialCache` e `MobSharedAssets`, os `Mesh` de corpo/membros acumulam indefinidamente em `Assets<Mesh>` ao longo da sessão.

- **[Confirmado no código] Bugs de lógica em combate, IA e spawner (`src/entities/combat.rs`, `src/entities/ai.rs`, `src/entities/spawner.rs`, `src/entities/species.rs`):**
  - Dano de ataque inimigo (`update_mob_ai`, `src/entities/ai.rs:519`) subtrai `spec.attack_damage` diretamente de `v.health`, ignorando `RaceAttributes::defense`, `JournalProgress.damage_taken` e knockback.
  - Falta checagem de linha de visão (LOS) em percepção (`update_mob_ai`, `src/entities/ai.rs:287-307`) e em mira/interação (`update_targeted_mob`, `src/entities/combat.rs:145-170`; `handle_player_mob_interaction`, `src/entities/combat.rs:270-287`): mobs detectam o jogador através de paredes sólidas e o jogador pode mirar, atacar ou ordenhar mobs através de blocos.
  - RNG de drops não avança em `handle_player_mob_interaction` (`src/entities/combat.rs:345-348`): usa `ai.rng_state % range` sem chamar `next_rand()`, reutilizando o mesmo estado entre múltiplos drops.
  - Aves (`AnimalKind::Songbird` e `AnimalKind::Owl`) nunca spawnam naturalmente: `pick_biome_animal` (`src/entities/species.rs:669-754`) nunca as retorna, embora `src/entities/spawner.rs:215-221` trate `animal.is_aerial()`.
  - Alerta de matilha em `handle_player_mob_interaction` (`src/entities/combat.rs:362-366,376-384`) dispara `pack_alert_origin` para qualquer mob `Neutral` atingido (como `Bear`, `Boar` ou `Npc`), provocando todos os lobos (`Wolf`) em um raio de 14 m.

- **[Confirmado no código] I/O síncrono na thread principal e preload pesado no `Startup` (`src/entities/skin.rs`, `src/entities/spawner.rs`):**
  - `preload_mob_assets_startup` (`src/entities/skin.rs:217-233`) executa 78 carregamentos síncronos (`26 espécies × 3 variantes`) via `Path::exists()` + `image::open()` (ou geração procedural) na thread principal durante o `Startup`, ignorando o `AssetServer` assíncrono (`_asset_server` não usado em `src/entities/skin.rs:242`).
  - `export_all_entity_uv_pngs` (`src/entities/skin.rs:439-490`) grava até 79 PNGs sincronamente na thread principal a partir do inspector (`src/entities/spawner.rs:536-539`), e o teste `test_export_entity_uv_pngs` (`src/entities/skin.rs:1005-1014`) escreve diretamente em `assets/textures/entities/` do workspace como efeito colateral de `cargo test`.

#### Média — Entities

- **[Confirmado no código] Arquivos monolíticos e responsabilidades misturadas (`src/entities/rig.rs`, `src/entities/skin.rs`, `src/entities/spawner.rs`):**
  - `src/entities/rig.rs` (1.513 linhas) mistura builder genérico de caixas UV (`UvBoxBuilder`), construção de rigs (inimigos, NPCs, aves, peixes, quadrúpedes), spawn de entidades + barra de HP e animação (`animate_mob_rigs`).
  - `src/entities/skin.rs` (1.015 linhas) mistura cache de materiais/ativos compartilhados (`MobMaterialCache`, `MobSharedAssets`), gerador procedural de skins (`PixelCanvas`), gerador de aparência de NPC e exportador de PNGs.
  - `src/entities/spawner.rs` (555 linhas) mistura spawner natural de biomas (`:118-241`) com a janela `egui` do F1 Inspector (`:245-555`).

- **[Confirmado no código] Código duplicado em `src/entities/` e com `src/player/` / `src/core/`:**
  - `UvBoxBuilder` (`src/entities/rig.rs:47-166`) duplica `VoxelBoxBuilder` (`src/player/model.rs:1816-1917`); `wang_hash` (`src/entities/skin.rs:494-499`) duplica `hash_2d` (`src/core/noise.rs:39-49`); `lerp_rgb` (`src/entities/skin.rs:502-509`) duplica `src/player/appearance.rs:917-924`.
  - Mesmo LCG (`1_664_525` / `1_013_904_223`) replicado 3 vezes: `MobAi::next_rand` (`src/entities/ai.rs:106-112`), `spawn_mob_hit_particles` (`src/entities/combat.rs:48-52`) e `MobSpawnerState::next_u32/next_f32` (`src/entities/spawner.rs:44-51`).
  - Raycast contra AABBs de mobs duplicado entre `update_targeted_mob` (`src/entities/combat.rs:145-170`) e `handle_player_mob_interaction` (`src/entities/combat.rs:270-287`), inclusive com margens divergentes (`0.14/0.12` vs `0.12/0.10`).
  - Resolução de colisão X/Z com auto-step duplicada em `step_mob_physics` (`src/entities/physics.rs:222-256`) e normalização angular em `turn_toward` (`src/entities/ai.rs:115-128`) duplica `src/player/movement.rs:553-559`.
  - `pick_biome_animal`, `pick_biome_fish` e `pick_biome_enemy` (`src/entities/species.rs:669-868`) alocam `biome.name().to_ascii_lowercase()` e classificam biomas via dezenas de `.contains(...)` em vez de `match` direto em `BiomeType`.

- **[Confirmado no código / Suspeita — exige profiling] Hot paths e custos por frame:**
  - `animate_mob_rigs` (`src/entities/rig.rs:1368-1513`) roda mesmo com o jogo pausado ou no menu (sem checar `WorldSession`/`MenuState`, diferente de `ai.rs` e `physics.rs`), atualizando todos os membros de todos os mobs todo frame.
  - `discover_nearby_mobs_in_journal` (`src/entities/combat.rs:397-416`) chama `journal.record_mob(mob.kind.id())` todo frame para cada mob dentro de 14 m, sem throttle nem verificação prévia.
  - `step_mob_physics` (`src/entities/physics.rs:87-107`) usa `mob_collides_at` com caixas cheias de voxel (ignorando `BlockShape` como slabs/escadas/cercas, ao contrário de `src/player/collision.rs`), e `update_mob_ai` (`src/entities/ai.rs:444-450`) executa `is_safe_step_ahead` (até 4 `world.get_voxel`) por mob em `Wander`/`ReturnHome` todo frame. *[Suspeita — exige profiling]*: com o limite atual de 26 mobs o custo é baixo, mas pode escalar mal se o cap crescer.

#### Baixa — Entities

- **[Confirmado no código] Localização hardcoded, inconsistências menores e redundâncias:**
  - `EnemySubrace::display_name` (`src/entities/species.rs:80-106`), `AnimalKind::display_name` (`src/entities/species.rs:185-227`) e `MobKind::display_name` (`src/entities/species.rs:306-313`) usam strings PT/EN hardcoded checando `active_locale.code().starts_with("pt")` em vez de chaves em `Localization` (`assets/lang/*.json`).
  - `MobMaterialCache` (`src/entities/skin.rs:134-138`) usa `std::collections::HashMap` em vez de `bevy::platform::collections::HashMap`.
  - `handle_player_mob_interaction` (`src/entities/combat.rs:229,312`) pede `mut player_inv: Option<ResMut<PlayerInventory>>` sem usar (`let _ = &mut player_inv;`), impondo contenção mutável desnecessária no scheduler; `MobRigRefs::limbs` (`src/entities/rig.rs:21`) aloca `Vec` no heap por mob para 3–5 membros.
  - `MobSpawnerState` (`src/entities/spawner.rs:159`) usa `distance()` com `sqrt` em vez de `distance_squared()`; `MobRigRefs` inicializa `hp_bar_root`/`hp_bar_fill` com `Entity::PLACEHOLDER` antes de preencher (`src/entities/rig.rs:472-473,593-594,719-720,841-842,959-960,1362-1363`).
  - Braços `_ => ...` inalcançáveis nos `match subrace` internos de `MobKind::spec()` (`src/entities/species.rs:595,614,633`).

### Meshing (`src/meshing/`, `src/meshing/shapes/`)

#### Alta — Meshing

- **[Confirmado no código] I/O síncrono pesado no `Startup` com milhares de probes no filesystem e cópia em RAM de texture arrays (`src/meshing/textures.rs`):**
  - `build_voxel_texture_array_with_resolution` (`src/meshing/textures.rs:288-841`) e `load_all_variants_for` (`src/meshing/textures.rs:892-1001`) executam sincronamente na thread principal durante `Startup` (`setup_chunk_material`, `src/meshing/pipeline.rs:328`), chamando `Path::exists()` + `image::open()` para todas as faces dos ~620 voxels. Para cada textura não-animada, `load_all_variants_for` testa até 7 caminhos primários + 2 legados e entra em `for i in 1..64` alocando 4–6 `String`s por iteração até falhar; `build_mask_texture_array` (`src/meshing/textures.rs:1100-1131`) executa mais 85 `image::open()` síncronos.
  - Ambos os texture arrays são criados com `RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD` (`src/meshing/textures.rs:835,1127`), mantendo permanentemente uma cópia completa dos arrays em RAM na CPU mesmo sem leituras posteriores fora da GPU.

- **[Confirmado no código] Bugs de visibilidade de grama, hash local em `stick_pile` e alpha divergente em `mesh_slab` (`src/meshing/pipeline.rs`, `src/meshing/shapes/fixtures.rs`, `src/meshing/shapes/slabs_stairs.rs`):**
  - **Grama distante reaparece após remesh (`src/meshing/pipeline.rs:620-622`):** em `sync_render_part`, ao atualizar uma parte já existente (`part.as_mut()`), `if !is_subterranean || initial_visibility == Visibility::Inherited` força `Visibility::Inherited` para qualquer chunk de superfície, sobrescrevendo `initial_visibility = Visibility::Hidden` calculado para grama além de 5 chunks (`src/meshing/pipeline.rs:525-529`).
  - **Hash de variante em `mesh_stick_pile` usa coordenadas locais (`src/meshing/shapes/fixtures.rs:2044-2047`):** usa `(fx, fy, fz)` (`0..15` locais do chunk) em vez de `world_voxel`, repetindo o mesmo layout a cada 16 blocos.
  - **Alpha-tag incompleto para `extra_voxel` em `mesh_slab` (`src/meshing/shapes/slabs_stairs.rs:96-106`):** omite os casos `LiquidLava` (`4.0`) e `is_leaves()` (`3.0`), divergindo de `src/meshing/greedy.rs:393-409` e `src/meshing/shapes/mod.rs:109-134`.

- **[Confirmado no código / Suspeita — exige profiling] Trabalho redundante nos hot paths de meshing e culling (`src/meshing/greedy.rs`, `src/meshing/culling.rs`):**
  - **6 varreduras completas do chunk em `extract_slice_bitmask` (`src/meshing/greedy.rs:795,822-823`):** `build_meshes_with_lod` extrai 16 fatias para cada uma das 6 direções (24.576 consultas de voxel+shape por chunk), embora pares opostos (`+X/-X`, `+Y/-Y`, `+Z/-Z`) gerem exatamente os mesmos bitmasks (2× trabalho redundante; 1 passe de 4.096 voxels bastaria para os 3 eixos).
  - **Clonagem total de buffers anulando `THREAD_SCRATCH_BUFFERS` (`src/meshing/greedy.rs:642-665,1166-1168`):** apesar de reutilizar buffers `thread_local`, `build_meshes_with_lod` chama `to_mesh()`, clonando os 5 `Vec`s de atributos (`positions`, `normals`, `uvs`, `uv_bs`, `colors`) e alocando um novo `Vec<u16>` de índices por chunk.
  - **`compute_chunk_visibility_mask` roda em todos os chunks (`src/meshing/greedy.rs:1163,1376-1515`):** executa varredura de 4.096 voxels + flood-fill BFS inclusive em chunks de superfície cujo `visibility_mask` é ignorado no fast-path de superfície (`src/meshing/culling.rs:364-463`). *[Suspeita — exige profiling]*: custo acumulado em bursts de streaming inicial.
  - **Varreduras repetidas na thread principal em `update_cave_culling_system` (`src/meshing/culling.rs:194-230,314-462`):** a cada bloco andado (`moved_block`), `is_position_underground` faz até 96 chamadas `world.get_voxel` para cima; ao trocar de chunk na superfície (`moved_chunk`), itera `registry.iter_coordinates()` **3 vezes** (`:327` sombras, `:407` grama, `:439` telemetria); e a cada mudança em `registry.len()`, reitera todo o `registry` para telemetria (`:439-456`). *[Suspeita — exige profiling]*: potencial impacto em `render_distance` elevada.

#### Média — Meshing

- **[Confirmado no código] Arquivos monolíticos e responsabilidades misturadas (`src/meshing/shapes/fixtures.rs`, `src/meshing/greedy.rs`, `src/meshing/shapes/mod.rs`, `src/meshing/lod.rs`, `src/meshing/pipeline.rs`):**
  - `src/meshing/shapes/fixtures.rs` (2.888 linhas) agrega 16 geradores geométricos independentes (cestas, tochas, seixos, serrapilheira/pétalas, decals, cactos, billboards, caules, bambu, entulho, espeleotemas, galhos, cacau, coco, fogueira, vaso, globo, vela).
  - `src/meshing/greedy.rs` (2.016 linhas) mistura buffers de malha, struct não usada `VoxelVertexPacked`, algoritmo greedy, emissão de grama procedural, flood-fill de visibilidade (`compute_chunk_visibility_mask`, responsabilidade de `culling.rs`) e transições de texturas conectadas (`compute_block_transition` / `TransitionCategory`).
  - `src/meshing/shapes/mod.rs` (1.319 linhas) concentra `mesh_shaped_voxels` (~700 linhas, `:19-715`) em cascata de `if` + `match` redundante (`unreachable!()` em `:580-598`), além de waterlogging (`submerged_fluid_for`, `mesh_waterlogged_envelope`).
  - `src/meshing/lod.rs` (1.139 linhas) concentra quase toda a lógica em `build_lod_mesh` (~750 linhas, `:301-1052`); `src/meshing/pipeline.rs` (1.067 linhas) mistura materiais, registries de chunks/LODs e sincronização climática/atmosférica (`sync_voxel_shader_settings`, `:814-1067`, acoplado a `environment`, `player`, `menu`, `core`, `world`).

- **[Confirmado no código] Código duplicado em `src/meshing/`:**
  - **4 loops de paredes verticais quase idênticos em `build_lod_mesh` (`src/meshing/lod.rs:469-679`):** ~210 linhas copiadas para West, East, North e South; `lod_flora_tint` (`src/meshing/lod.rs:104-123`) duplica a modulação de tint por substrato de `src/meshing/shapes/mod.rs:82-102` (sem os fatores de contraste `0.80/0.87/0.85`).
  - **Flood-fill 4096-voxel duplicado:** `get_camera_reachable_faces` (`src/meshing/culling.rs:110-189`) duplica a marcação de sólidos e BFS 6-vizinhos de `compute_chunk_visibility_mask` (`src/meshing/greedy.rs:1386-1499`).
  - **Duplicação em `compute_block_transition` (`src/meshing/greedy.rs:1796-2010`):** mapeamento `underlying_block()` e `match category` repetidos entre vizinhos ortogonais e diagonais, além de um `if` literalmente duplicado em linhas consecutivas (`// Grass never overlays onto grass`, `src/meshing/greedy.rs:1888-1895`).
  - **Helpers de quad/cuboide e alpha-tag duplicados:** `push_quad_face_with_uvs` (`src/meshing/shapes/mod.rs:1089-1107`) é wrapper 1:1 de `push_quad_face_uvs`; `push_torch_stick_box` (`src/meshing/shapes/fixtures.rs:134-270`), `push_pebble_element` (`:632-799`), `emit_pixel_box` (`:2580-2669`), `mesh_mushroom` (`src/meshing/shapes/mushroom.rs:130-221`) e `push_lod_box` (`src/meshing/lod.rs:1056-1139`) reimplementam cuboides UV; o mapeamento `voxel -> tint[3]` repete-se em `src/meshing/greedy.rs:393-409,991-1005`, `src/meshing/shapes/mod.rs:109-134` e `src/meshing/shapes/slabs_stairs.rs:96-106`.
  - **Blending e registro de espeleotemas duplicados em `src/meshing/textures.rs`:** loop pixel-a-pixel em `:345-380` duplica `blend_single_overlay_frame` (`:849-882`); 16 chamadas inline idênticas a `get_or_load_face` em `:607-809`; e o bloco de waterlogging repete-se 5 vezes em `src/meshing/shapes/mod.rs:204-220,234-250,264-280,654-670,695-711`.

- **[Confirmado no código] Alocações evitáveis por frame/tarefa e hashers inconsistentes (`src/meshing/async_mesher.rs`, `src/meshing/culling.rs`, `src/meshing/lod.rs`):**
  - `start_meshing_tasks` (`src/meshing/async_mesher.rs:95`) aloca `std::collections::HashSet<IVec3>` todo frame antes de checar se `queues.remesh` está vazia.
  - `collect_meshing_tasks` (`src/meshing/async_mesher.rs:268,277-282`) faz buscas lineares `Vec::contains` em `finished_coords`/`candidate_lod_columns` e aloca `std::collections::HashSet<IVec2>`.
  - `src/meshing/culling.rs:2,29-30` e `src/meshing/async_mesher.rs:1` usam `std::collections::HashSet` (SipHash) para `IVec3`/`IVec2` em vez de `bevy::platform::collections::HashSet` (usado em `src/meshing/pipeline.rs:1`).
  - `build_lod_mesh` (`src/meshing/lod.rs:316-319,352-354,389`) aloca 8 `Vec`s no heap para grades de tamanho fixo (`16×16` e `18×18` em `Lod1`/`Lod2`/`Lod3`); `get_camera_reachable_faces` (`src/meshing/culling.rs:130`) aloca `Vec::with_capacity(256)` em vez de usar array na stack como `src/meshing/greedy.rs:1404`.

#### Baixa — Meshing

- **[Confirmado no código] Código morto, divergências menores e redundâncias:**
  - `VoxelVertexPacked` (`src/meshing/greedy.rs:198-300`) não é usado na pipeline (apenas no teste unitário `:1522-1545`), enquanto a malha permanece no formato de 56 bytes/vértice.
  - `CaveCullingState::traversal_queue` (`src/meshing/culling.rs:31,521,526,551`) armazena um 3º campo `u8` sempre `0` e ignorado.
  - `ChunkMeshRegistry::columns` (`src/meshing/pipeline.rs:170,213-217`) é mantido em toda inserção/remoção (`:558-563,574,696-701`), mas seu único leitor `has_column_mesh` está com `#[allow(dead_code)]`.
  - Quantização de `tint_color_at` diverge entre `1/32` (`src/meshing/greedy.rs:988`) e `1/64` (`src/meshing/lod.rs:381-383`), e `MAX_VOXEL_VARIANTS = 2048` (`src/meshing/textures.rs:17`) diverge de `MAX_VOXEL_TYPES = 1024` (`src/world/chunk.rs:4`).
  - Hashes 3D ad-hoc em `src/meshing/shapes/mushroom.rs:96-102`, `src/meshing/textures.rs:237-247` e `src/meshing/shapes/fixtures.rs:2044-2046` em vez de utilitário compartilhado em `src/core/noise.rs`.

### Generation (`src/generation/`)

#### Alta — Generation

- **[Confirmado no código / Suspeita — exige profiling] Multiplicação severa de avaliações de ruído e contenção de `Mutex` global na geração de colunas (`src/generation/generator.rs`, `src/generation/laboratory_map.rs`):**
  - **Recálculo 5× por coluna e classificação redundante:** `get_or_build_chunk_columns` (`src/generation/generator.rs:499-535`) chama `build_terrain_column` para os 256 pontos do chunk, onde `get_effective_height` (`src/generation/generator.rs:1053-1071`) consulta `continuous_height_and_biome` + `sample_water_level` para os **4 vizinhos `(x±1, z±1)` sem passar pelo cache** (`5×` avaliações de altura/água por coluna). Além disso, `sample_column_data` (`src/generation/laboratory_map.rs:680-780`), `sample_water_kind` (`:614-663`) e `sample_inland_bank` (`:671-673`) invocam `self.classify()` e os samplers celulares separadamente para a mesma coordenada, e `blended_terrestrial_height` (`:568-611`) chama `classify()` 4 vezes no fast-path e até **13 vezes** (+ 9× `base_terrestrial_height`) perto de qualquer borda de bioma.
  - **Contenção em `Mutex` global com SipHash (`src/generation/generator.rs:454-552`):** `SHARED_COLUMN_CACHE` mantém um único `std::sync::Mutex<SharedColumnCache>` sobre `std::collections::HashMap`, bloqueado em cada `get_or_build_chunk_columns` e `sample_column_cached` por todas as threads do `AsyncComputeTaskPool` (incluindo buscas de árvores/boulders/arbustos em `src/generation/trees.rs`). *[Suspeita — exige profiling]*: contenção de lock durante bursts paralelos de streaming.
  - **`voxel_at` recalcula `surface_material_at` até 3× por coluna (`src/generation/generator.rs:2034-2036,2091-2112`):** para `logical_depth` 0, 1 e 2, chama `surface_material_at(world_x, column.terrain_height, world_z, column)` repetidamente para o mesmo `(x, z)`, refazendo ruídos 2D e buscas celulares 3×3 em cada camada.

- **[Confirmado no código] Parâmetros desconectados no gerador/inspector, bugs de lógica e geração subterrânea órfã (`src/generation/generator.rs`, `src/generation/inspector.rs`, `src/generation/biome.rs`, `src/generation/ores.rs`, `src/generation/flora.rs`, `src/generation/trees.rs`):**
  - **Sliders do inspector sem efeito ou dessincronizados:** `TerrainGenerator::tree_density` (`src/generation/generator.rs:420,441`; slider em `src/generation/inspector.rs:100-103`) inicia em `0.0` e nunca é lido em `generate_chunk` ou `src/generation/trees.rs`; `StrataGenerator::vein_frequency` (`src/generation/strata.rs:14`; slider em `src/generation/inspector.rs:94`) não é usado em `solid_voxel_at`; e alterar `generator.sea_level` (`src/generation/inspector.rs:86`) não atualiza `laboratory_map.sea_level` (imutável em `Arc<LaboratoryWorldMap>`), dessincronizando o nível do mar entre `src/generation/generator.rs` e `src/generation/laboratory_map.rs`.
  - **`sample_blended_biome_color` ignora `seed` (`src/generation/biome.rs:698-763`):** embora aceite `seed: u32` e o inclua na chave do cache (`:783,789`), `compute_blended_tints_cell` (`:698,719-722`) instancia `LaboratoryWorldMap::default()` e nunca utiliza `seed`.
  - **Overflow potencial em `build_terrain_column` (`src/generation/generator.rs:1121-1124`):** aplica `.abs()` em `i32` resultante de hash, podendo entrar em panic se o valor for `i32::MIN` (ao contrário de `.unsigned_abs()` em `:749`).
  - **Geração subterrânea desativada/órfã (`src/generation/ores.rs:6-14,18-239`):** `populate_chunk_ores` e `populate_chunk_geodes` são no-ops vazios, e `populate_chunk_crystal_clusters` / `populate_chunk_speleothems` não são chamados em `src/generation/generator.rs` nem em `src/generation/flora.rs` (além de fazerem buscas lineares O(N) `chunk_shapes.iter().any(...)` em `:99,159,203,218`).
  - **Inconsistências em `flora.rs` e `trees.rs`:** em `src/generation/flora.rs:831-837`, `col.biome != BiomeType::WarmOcean` torna inalcançável o ramo `else if col.biome == BiomeType::WarmOcean` (`:836`); em `src/generation/trees.rs:2933-2935`, `TreeArchetype::Oak` gigante chama `maybe_stamp_tree_nests` duas vezes (a 2ª com `ry + 8` fixo); e `stamp_under_giant_mushroom` (`src/generation/trees.rs:3968-3975`) usa `BlockShape::CrossBillboard` em vez de `BlockShape::Mushroom` (`:2121,2183`).

#### Média — Generation

- **[Confirmado no código] Arquivos monolíticos e responsabilidades acumuladas (`src/generation/trees.rs`, `src/generation/generator.rs`, `src/generation/flora.rs`, `src/generation/inspector.rs`):**
  - `src/generation/trees.rs` (4.339 linhas) mistura 13 arquétipos de árvores, cogumelos gigantes, arbustos, pedregulhos terrestres/submarinos/costeiros, sea stacks (`stamp_reefstone_spire`), cupinzeiros (`AntHill`), monólitos de gabro/obsidiana, troncos caídos, ninhos e amostragem LOD (`sample_lod_trees_in_region`); `populate_chunk_boulders_and_bushes` sozinha tem ~1.280 linhas (`:927-2205`).
  - `src/generation/generator.rs` (2.136 linhas) acumula cache global de colunas, 4 samplers celulares de biomas especiais, orquestração de geração de chunks, shaping de overhangs e `surface_material_at` (~590 linhas, `:1374-1966`).
  - `src/generation/flora.rs` (1.939 linhas) concentra scatter geológico, flora terrestre, flora marinha/corais (`populate_marine_column`, ~555 linhas em `:660-1213`), culturas selvagens e seletor LOD.
  - `src/generation/inspector.rs` (174 linhas) acopla UI `egui` diretamente dentro de `generation` com dependências de `player`, `world::streaming` e `meshing`.

- **[Confirmado no código] Código duplicado em `src/generation/` e com `src/core/`:**
  - **Samplers celulares 3×3 repetidos 5 vezes:** `sample_geothermal_spring` (`src/generation/generator.rs:45-104`), `sample_swamp_sludge_pool` (`:123-167`), `sample_misty_tar_pool` (`:178-229`), `sample_volcanic_caldera` (`:242-329`, 2×) e `sample_lab_inland_feature_geom` (`src/generation/laboratory_map.rs:270-306`).
  - **Seleção de árvores duplicada entre LOD0 e LOD:** `populate_chunk_trees` (`src/generation/trees.rs:704-756`) e `sample_lod_trees_in_region` (`:4185-4236`) replicam grade celular, regras de profundidade em pântano, filtros de coluna, roll de chance e redução de densidade na ilha central.
  - **Features aquáticas duplicadas em `src/generation/laboratory_map.rs` (`:614-663` vs `:692-766`)** e checagem de proximidade costeira (`near_land`) duplicada em `src/generation/trees.rs:1493-1511` vs `:1681-1698`.
  - **Hashes/ruído/utilitários duplicados:** `hash2d`/`patch_noise` (`src/generation/flora.rs:23-62`) e `hash_tree_cell` (`src/generation/trees.rs:28-38`) duplicam `src/core/noise.rs`; `smoothstep` (`src/generation/laboratory_map.rs:95-98`) repete a fórmula inline de `src/generation/generator.rs:347,350,359`; `inward_orient` de escadas é repetido 6 vezes em `src/generation/trees.rs:593-599,2323-2329,3830-3836,3910-3916,3995-4001,4107-4113`.
  - **Closures `column_at`/`ground_at` duplicadas** em `src/generation/generator.rs:810-826` vs `:839-855`, e lógica de praias (`is_gravel_specialist` + `beach_noise`) duplicada entre `surface_material_at` (`:1708-1761`) e `voxel_at` (`:2049-2089`).

- **[Confirmado no código] Ruído 3D desperdiçado em ramos idênticos e `sample_columns_x4` sem SIMD (`src/generation/strata.rs`, `src/generation/generator.rs`):**
  - `StrataGenerator::solid_voxel_at` (`src/generation/strata.rs:291-301`) avalia `gradient_noise_3d` (`gabbro_noise`) e retorna `Voxel::Gabbro` em ambos os ramos (`if` e `else`); ramos idênticos também aparecem em `src/generation/strata.rs:282-286` (`Limestone`), `:318-322` (`Gabbro`), `canyon_strata_voxel` (`:339-350`, 8 braços retornando `ClayRed`), `src/generation/generator.rs:1679-1683` (`Mud`) e `src/generation/trees.rs:1599-1600` (`GabbroRubble`).
  - `sample_columns_x4` / `continuous_height_and_biome_x4` (`src/generation/generator.rs:915-927,1184-1199`) documentam "4-wide SIMD noise", mas apenas executam 4 chamadas escalares sequenciais.

#### Baixa — Generation

- **[Confirmado no código] Código morto, textos obsoletos e pequenas redundâncias:**
  - `rock_to_outcrop_grass` (`src/generation/generator.rs:1365-1367`) é identidade; `rock_to_outcrop_snow` (`:1370-1372`) ignora o parâmetro e sempre retorna `Voxel::SnowBlock`; `LOGICAL_BLOCK_VOXELS = 1` (`:15`) torna `logical_block_bottom`/`logical_block_top` (`:2126-2132`) no-ops.
  - `StrataGenerator::upper_crust_y` (`src/generation/strata.rs:9`) não é lido; `TerrainColumn::is_underground_river` (`src/generation/generator.rs:373`) é sempre `false` (`src/generation/laboratory_map.rs:779`).
  - `src/generation/inspector.rs:73` exibe rótulo obsoleto `"Vegetation: Bypassed during terrain overhaul"`.
  - `trait IsZeroExt` (`src/generation/trees.rs:2770-2778`) existe para um único uso em `:2752`; `chunk_idx` duplicado em `src/generation/flora.rs:17` e `src/generation/trees.rs:46`; `laboratory_map_contains_all_26_biomes` (`src/generation/laboratory_map.rs:803-805`) repete `seen.insert(BiomeType::Mudflats)` 3 vezes.

### Environment (`src/environment/`, `src/environment/foliage/`, `src/environment/particles/`, `src/environment/weather/`)

#### Alta — Environment

- **[Confirmado no código / Suspeita — exige profiling] Emissão de partículas dependente de FPS e varredura massiva de voxels/raycasts por frame (`src/environment/weather/particles/emitters.rs`, `src/environment/particles/world_particles.rs`, `src/environment/foliage/particles.rs`, `src/environment/mod.rs`):**
  - **Spawning de clima sem `dt` e até ~2.950 `get_voxel`/frame:** `emit_weather_particles` (`src/environment/weather/particles/emitters.rs:150,217,274,335,413,506,586`) calcula `spawn_count` por frame sem multiplicar por `dt` (apenas `GroundFog` em `:660` usa `dt`), escalando densidade e custo linearmente com o FPS. Em chuva forte, executa até `42 × 61` (`find_column_surface_y`, `:164`) + `15 × 25` (`:424`) + `7 × 3` (`:516`) ≈ 2.950 chamadas `voxel_world.get_voxel` por frame na main thread (e até ~2.440 em nevasca), além de chamar `terrain_generator.sample_column` (`:132-137`) todo frame durante clima ativo em vez de ler `PlayerEnvironmentStatus.current_biome` (descartando `_water_color`).
  - **Varredura de voxels sem throttle em `world_particles` e `foliage/particles`:** `update_world_particles` (`src/environment/particles/world_particles.rs:805-951,1169-1223,1275-1318`) itera todas as entradas de `VoxelLightRegistry::entries` todo frame, executa 26 probes aleatórios de lava todo frame fora d'água (até 52 `get_voxel`/frame mesmo em biomas sem lava), 16 probes submarinos com `cam_pos.y <= 24.0`, até 14 varreduras verticais + checagens de céu na chuva e 1 `get_voxel` por partícula ativa (até 1.280). `update_falling_leaf_particles` (`src/environment/foliage/particles.rs:446-466,568-575`) soma até 42 probes + até 768 `get_voxel`/frame sem throttle. *[Suspeita — exige profiling]*: picos de frame time em chuva/florestas densas.
  - **Raycasts celestes duplicados todo frame:** `sync_celestial_system` (`src/environment/mod.rs:179-186`) chama `post_process::calculate_celestial_visibility` duas vezes todo frame (10 raycasts DDA de até 96m/frame, sem cache e mesmo com sol/lua abaixo do horizonte), duplicando o teste que `update_post_process_light_position` (`src/environment/post_process.rs:570-585`) já faz com cache a cada 4 frames.

- **[Confirmado no código] Bugs de frustum culling, rastro de grama, fog de biomas e clamping (`src/environment/weather/particles/renderer.rs`, `src/environment/foliage/particles.rs`, `src/environment/foliage/trail.rs`, `src/environment/weather/particles/emitters.rs`, `src/environment/weather/state.rs`, `src/environment/weather/particles/buffer.rs`, `src/environment/particles/world_particles.rs`):**
  - **Ausência de `NoFrustumCulling` em batches dinâmicos na origem:** `WeatherBatchMesh` (`src/environment/weather/particles/renderer.rs:51-59`) e `FallingLeafBatchMesh` (`src/environment/foliage/particles.rs:370-378`) são spawnados com `Transform::default()` e triângulo degenerado em `(0,0,0)` sem `NoFrustumCulling` (ao contrário de `WorldParticleBatchMesh`, `AmbientFishBatchMesh`, etc.), sujeitando chuva/neve/folhas a frustum culling ao afastar-se da origem.
  - **`update_grass_trail_field` arrasta pegadas e força upload contínuo (`src/environment/foliage/trail.rs:130,143-147`):** atualiza `origin_world_xz` todo frame sem deslocar/limpar `pixels`, arrastando pegadas antigas com o jogador; além disso, `else if had_active || dt > 0.0` (`:145`) é sempre verdadeiro com `dt > 0.0`, carimbando todo frame mesmo parado e mantendo uploads da textura GPU a 25 Hz indefinidamente.
  - **Fog de biomas úmidos bloqueado em tempo limpo (`src/environment/weather/particles/emitters.rs:99-107` vs `:630-655`):** o early-return quando não há precipitação e o vento é `<= 4 m/s` impede o bloco de `GroundFog` (`:657-700`) de rodar em pântanos/florestas úmidas, contrariando o comentário em `:628`.
  - **Fatores de `lerp` sem clamp e bugs pontuais:** `advance_weather_simulation` (`src/environment/weather/state.rs:417-421`) e `WeatherParticlePool::tick` (`src/environment/weather/particles/buffer.rs:231-280`, com `dt` sem clamp em `emitters.rs:88`) usam `lerp(..., k * dt)` sem `.min(1.0)`; `src/environment/particles/world_particles.rs:1404,1406` multiplica `wind_vec * 0.16 * dt` dentro de `(...) * dt` (`dt²`); `src/environment/foliage/particles.rs:408` mapeia `Voxel::YewLeaves` para `(9, 3, true)` (`PineLeaves`) em vez de `(45, 3, true)` e nunca mapeia `Redwood` (`39..42`).

- **[Confirmado no código / Suspeita — exige profiling] I/O síncrono de ~165 PNGs no `Startup`, mutação incondicional de assets e realocação de buffers por frame (`src/environment/`):**
  - **I/O síncrono na main thread no `Startup`:** `image::open` é executado sincronamente para 9 PNGs em `src/environment/celestial.rs:401-512`, `clouds.png` (+ 2 meshes iniciais) em `src/environment/clouds.rs:132-139,808-856`, 48 PNGs em `src/environment/foliage/particles.rs:303-332`, 54 PNGs em `src/environment/particles/world_particles.rs:300-364`, 27 PNGs em `src/environment/particles/fluid_splashes.rs:205-226`, 6 em `src/environment/particles/ambient_fish.rs:95-113` e 3 em cada um de `dragonflies.rs:82-100`, `fluid_bubbles.rs:81-96`, `shooting_stars.rs:84-99`, `water_godrays.rs:83-98`, `wind_streaks.rs:100-114`. Várias dessas texturas estáticas (`celestial.rs:439,501,530`, `stars.rs:253`, `ambient_fish.rs:124`, `dragonflies.rs:111`, `fluid_bubbles.rs:107`, `fluid_splashes.rs:237`, `shooting_stars.rs:110`, `water_godrays.rs:109`) usam `RenderAssetUsages::default()` (`MAIN_WORLD | RENDER_WORLD`), mantendo cópia desnecessária em RAM.
  - **Mutação de assets todo frame mesmo ocioso:** `sync_celestial_transforms` (`src/environment/celestial.rs:324-329`), `sync_starfield` (`src/environment/stars.rs:101-108`, inclusive de dia com `base_intensity == 0.0`) e `sync_weather_particle_mesh` (`src/environment/weather/particles/renderer.rs:74`, chamando `meshes.get_mut` antes do early-return de `active_count == 0`) marcam `StandardMaterial`/`Mesh` como dirty todo frame.
  - **Alocação de 5 `Vec`s por frame em 10 sistemas de partículas:** `foliage/particles.rs:531-535`, `ambient_fish.rs:288-292`, `dragonflies.rs:268-272`, `fluid_bubbles.rs:240-244`, `fluid_splashes.rs:308-312`, `shooting_stars.rs:223-227`, `water_godrays.rs:230-234`, `wind_streaks.rs:277-281` e `world_particles.rs:1327-1331` criam 5 `Vec::new()` sem `with_capacity` todo frame (e `weather/particles/renderer.rs:108-112` aloca 5 `Vec`s de até 49.152 vértices/frame) em vez de reutilizar buffers pré-alocados. *[Suspeita — exige profiling]*: pressão no alocador e uploads redundantes de vertex buffer.

#### Média — Environment

- **[Confirmado no código] Serialização artificial do schedule e arquivos/funções monolíticos (`src/environment/mod.rs`, `src/environment/particles/world_particles.rs`, `src/environment/clouds.rs`, `src/environment/post_process.rs`, `src/environment/weather/particles/emitters.rs`):**
  - `EnvironmentPlugin` (`src/environment/mod.rs:71-93`) encadeia 16 sistemas de `Update` com `.chain()`, incluindo todos os 8 sistemas independentes de partículas (`update_world_particles`, `update_wind_streaks`, `update_water_splashes_3d`, `update_fluid_bubbles`, `update_shooting_stars`, `update_water_godrays_3d`, `update_ambient_fish`, `update_dragonflies`), impedindo paralelismo no scheduler do Bevy.
  - `src/environment/particles/world_particles.rs` (1.683 linhas) concentra 11 tipos de partículas numa única função `update_world_particles` (~1.170 linhas, `:510-1682`) que mistura fila de bursts, varredura de `VoxelLightRegistry`, 6 emissores por voxel, física e geração de mesh.
  - `src/environment/clouds.rs` (875 linhas), `src/environment/post_process.rs` (768 linhas) e `src/environment/weather/particles/emitters.rs` (701 linhas, `emit_weather_particles` com ~625 linhas) acumulam múltiplas responsabilidades em funções extensas.

- **[Confirmado no código] Duplicação extensa em partículas, nuvens, atmosfera e estrelas:**
  - **Boilerplate repetido em 9 pools de partículas:** LCG 64-bit idêntico (`6364136223846793005` / `1442695040888963407`), montagem manual de atlas PNG, mesh dummy de 3 vértices, cálculo de `day_light` via `DayPhase::from_time` e emissão de quads/visibilidade repetidos em `foliage/particles.rs`, `ambient_fish.rs`, `dragonflies.rs`, `fluid_bubbles.rs`, `fluid_splashes.rs`, `shooting_stars.rs`, `water_godrays.rs`, `wind_streaks.rs` e `world_particles.rs` (além de LCG em `weather/particles/emitters.rs:41-49` e `stars.rs:126-129`).
  - **Greedy-merging repetido 4× em `src/environment/clouds.rs:623-793`:** 4 loops quase idênticos de paredes (`North`, `South`, `West`, `East`, ~170 linhas).
  - **Duplicação em `src/environment/atmosphere.rs` e `src/environment/stars.rs`:** `atmosphere.rs:222-229` e `:285-292` definem closures `lerp_rgba` idênticas embora `lerp_linear_rgba` já exista em `:551-558`; `update_atmosphere` (`:347-369`) e `sync_fog_distance` (`:410-507`) recalculam e suavizam em `Local` separados `biome_atmosphere_fog_profile(...).2`, `camera_fluid`, `is_underwater` e `depth_factor` (também repetido em `mod.rs:164`); `stars.rs:111-114` (`calculate_sun_elevation`) duplica `celestial::calculate_sun_direction(t).y` sem a normalização do tilt.

- **[Confirmado no código] Alocação de material por raio, sprites 2D em cena 3D e pausa/atalhos inconsistentes (`src/environment/weather/lightning.rs`, `src/environment/foliage/particles.rs`, `src/environment/time.rs`, `src/environment/weather/state.rs`, `src/environment/sky.rs`):**
  - `tick_lightning` (`src/environment/weather/lightning.rs:143-151`) cria um novo `StandardMaterial` via `materials.add(...)` a cada relâmpago (em vez de reutilizar um handle compartilhado) e gera meshes com `RenderAssetUsages::default()` (`:354`) e `AlphaMode::Blend` sem animar opacidade.
  - `spawn_wind_blade_particles` (`src/environment/foliage/particles.rs:76,94-110`) chama `asset_server.load(...)` a cada intervalo de spawn e instancia entidades `Sprite` (2D) em posições 3D (`cam_pos`).
  - `handle_environment_input` (`src/environment/time.rs:220-255`, `KeyCode::F6`) e `handle_weather_input` (`src/environment/weather/state.rs:205-231`, `KeyCode::F7`) ignoram `ControlSettings`; `advance_environment_clock` (`time.rs:267-272`) só pausa em `MenuState::Pause | MenuState::Settings` (sem checar `WorldSession`/outros menus), enquanto `advance_weather_simulation` (`weather/state.rs:355-427`) e `sync_sky_dome` (`sky.rs:343-359`) rodam mesmo pausados/no menu.

#### Baixa — Environment

- **[Confirmado no código] Código morto, campos não utilizados e pequenas redundâncias:**
  - `WindBladeParticleTimer` (`src/environment/foliage/particles.rs:29-32`) não é utilizado (`spawn_wind_blade_particles` usa `Local<f32>`).
  - `GRASS_PLANT_SHADER_PATH` (`src/environment/foliage/material.rs:15`) e `grainy_texture` (`:67,79`); `GrassStyle` (`src/environment/foliage/config.rs:5-9`) tem apenas uma variante (`Segmented`); `entity_pushers: [Vec4; 8]` (`src/environment/foliage/uniforms.rs:14`) só popula o slot `[0]` (`src/environment/foliage/trail.rs:173`).
  - `CloudLayerConfig::grid_radius` (`src/environment/clouds.rs:24-25`) tem `#[allow(dead_code)]`; `generate_star_directions` (`src/environment/stars.rs:219-224`) não possui chamadores internos.
  - `src/environment/foliage/uniforms.rs:58-63` calcula `length_squared()`, `length()` e `normalize_or_zero()` em sequência sobre o mesmo `dir`; `src/environment/foliage/generator.rs:124-125` usa `((x % 32.0 + 32.0) % 32.0)` em vez de `rem_euclid(32.0)`; `update_post_process_light_position` (`src/environment/post_process.rs:421-437`) executa até 28 chamadas `get_voxel` por frame submerso.

### Gameplay (`src/gameplay/`)

#### Alta — Gameplay

- **[Confirmado no código] Bugs de lógica, perda de itens e eventos duplicados na interação com blocos (`src/gameplay/interaction.rs`, `src/gameplay/crops.rs`, `src/gameplay/consumables.rs`, `src/gameplay/feedback.rs`):**
  - **`BlockPlaceEvent` disparado duas vezes e consumo indevido de item ao girar `Globe` (`src/gameplay/interaction.rs:352-401,468,518,618,1027-1058`):** vários ramos especiais (`Globe`, `ToolFireStarter`, `Bucket`, `ToolFlintHoe`, `ItemBoneMeal`) disparam `BlockPlaceEvent` internamente e, em seguida, o pós-processamento em `:1038` dispara `BlockPlaceEvent` novamente para a mesma ação. Além disso, clicar com RMB em um `Globe` segurando qualquer item não-ferramenta entra em `:1043` e consome 1 unidade do item segurado apenas por girar o globo.
  - **Quebra em cascata destrói blocos sem drops nem eventos (`src/gameplay/interaction.rs:1005-1026,1184-1418`):** `remove_block` remove blocos dependentes (tochas, bambu, kelp, cave vines, espeleotemas, cristais, plantas duplas), mas `edit_voxels` só dispara `BlockBreakEvent` para `target.hit_voxel`; todos os blocos derrubados em cascata desaparecem sem dropar itens em Survival nem emitir partículas/som.
  - **Chunks vizinhos sem remesh após frutificação/desconexão de cucurbitáceas (`src/gameplay/crops.rs:750-751`, `src/gameplay/interaction.rs:622,1132,1167`):** `update_crop_growth` e `ItemBoneMeal` só enfileiram `[pos, pos + Y]`, omitindo o bloco lateral (`±X`/`±Z`) onde melão/abóbora nasce; igualmente, `handle_cucurbit_fruit_harvest` (`interaction.rs:1132`) reverte stems vizinhos sem incluí-los na lista `removed` (e ainda é chamado em `place_voxel` em `:1167`).
  - **RNG com viés negativo e culturas arbóreas impossibilitadas de crescer (`src/gameplay/crops.rs:728-736,742-743`):** `((*rng >> 32) as i32 % 24) - 12` usa `%` em `i32` assinado, produzindo deslocamentos em `-35..=11` em vez de `-12..=11`; além disso, exigir `is_tilled_soil` abaixo de todo `is_crop_stage()` impede que `CropCocoaStage0/1` e `CropCoconutStage0/1` (tratados em `advance_crop`, `:240-279`) cresçam naturalmente.
  - **Conflito de RMB entre plantar e consumir, e espectador podendo comer (`src/gameplay/consumables.rs:870-909`, `src/gameplay/interaction.rs:626-680`):** cenoura, batata, beterraba, cebola, alho, repolho, alface, tomate e coco são simultaneamente consumíveis e plantáveis sem ordenação ou exclusão mútua entre `update_consumable_eating` e `edit_voxels`; `update_consumable_eating` também não bloqueia `GameMode::Spectator` / `FreeCamState`, e `inv.add_item(container)` (`consumables.rs:959`) descarta silenciosamente tigelas/frascos se o inventário estiver cheio.
  - **Overlay de quebra preso e colisão de cache de debris (`src/gameplay/feedback.rs:224-228,524-529,554-558`):** `update_block_break_overlay` retorna sem ocultar as entidades se o voxel virar `Air`/fluido no meio da quebra; além disso, `handle_block_break_feedback` (`0.040`) e `update_block_break_overlay` (`0.032`) compartilham o mesmo `mesh_cache.debris_meshes` com tamanhos diferentes.

- **[Confirmado no código / Suspeita — exige profiling] Startup síncrono pesado em `setup_block_icons`, I/O síncrono em gameplay e RAM retida em `MAIN_WORLD` (`src/gameplay/icon.rs`, `src/gameplay/item_drops.rs`, `src/gameplay/feedback.rs`):**
  - **Decodificação PNG redundante e rasterização CPU síncrona de todos os blocos no `Startup` (`src/gameplay/icon.rs:69-330,1139-1225`):** itera todos os ~500+ itens de `Voxel::ALL` na main thread sem cache de arquivos abertos, reabrindo repetidamente os mesmos PNGs base/overlay em `load_voxel_raw_16x16` (`:138,257`), overlay (`:144,226`) e `load_voxel_all_frames_16x16` (`:280,1144,1157,1204`), rasterizando `48×48×4` supersamples + `canvas.to_vec()` (`:836`) por ícone e criando todas as imagens com `RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD` (`:830`), retendo cópia permanente em RAM para todos os ícones estáticos. *[Suspeita — exige profiling]*: contribuição significativa ao tempo de boot e consumo de RAM.
  - **I/O síncrono na main thread durante gameplay (`src/gameplay/item_drops.rs:140-141,553-556`):** `create_extruded_item_mesh` abre e decodifica PNGs sincronamente via `image::open` na primeira vez que cada item 2D cai ou é segurado, além de criar meshes estáticas cacheadas com `MAIN_WORLD | RENDER_WORLD` (`item_drops.rs:250,423,493` e `feedback.rs:184`).
  - **Clonagem de buffers de ícones animados em `Update` (`src/gameplay/icon.rs:41-59`):** `update_animated_block_icons` clona `entry.frames[idx]` (`Vec<u8>`) e envia upload à GPU a 8 Hz para todos os ícones animados mesmo em pausa ou quando não estão visíveis na UI.

#### Média — Gameplay

- **[Confirmado no código] Alocações e mutações de recursos/componentes todo frame em HUDs e sistemas ociosos (`src/gameplay/target_hud.rs`, `src/gameplay/radial_menu.rs`, `src/gameplay/interaction.rs`, `src/gameplay/consumables.rs`, `src/gameplay/targeting.rs`):**
  - `update_target_hud` (`src/gameplay/target_hud.rs:256-299,344-358`) roda todo frame sem cache do alvo anterior: em mobs, chama `asset_server.load(...)` e `format!(...)` todo frame e muta `col.0` incondicionalmente; em blocos, aloca `String` via `format_target_hud_title` e muta `col.0` (`Color::srgb(0.42, 0.65, 0.96)`, divergente de `palette::TEXT_ACCENT` em `:212`) todo frame.
  - `update_radial_menu_ui` (`src/gameplay/radial_menu.rs:204-241`) muta `BackgroundColor`/`BorderColor` e aloca 2 `String`s todo frame enquanto aberto mesmo sem mudança em `selected_shape`.
  - `edit_voxels` (`src/gameplay/interaction.rs:218-225,295-301`) e `update_consumable_eating` (`src/gameplay/consumables.rs:874-908`) escrevem `None`/`0.0` em `ResMut<BlockBreakingState>` e `ResMut<ConsumingState>` todo frame ocioso, acionando change detection continuamente.
  - `update_current_target` (`src/gameplay/targeting.rs:47-100`) executa raycast todo frame mesmo com menus abertos (`MenuState != None`), e `raycast_world` (`:233-291`) refaz lookups de chunk em `world.get_voxel`/`get_shape`/`get_extra_slab` após já ter consultado `world.get_chunk`.

- **[Confirmado no código] Arquivos monolíticos e responsabilidades fora de lugar (`src/gameplay/interaction.rs`, `src/gameplay/icon.rs`, `src/gameplay/crops.rs`, `src/gameplay/consumables.rs`):**
  - `src/gameplay/interaction.rs` (1.454 linhas) concentra 16 regras específicas de colocação/interação dentro de uma única função `edit_voxels` (~895 linhas, `:193-1087`).
  - `src/gameplay/icon.rs` (1.225 linhas) mistura tabela de 225 caminhos de textura (`voxel_item_texture_path`, `:873-1100`), carregamento de disco, rasterização isométrica 2D/3D e animação em runtime.
  - `evaluate_crop_break_drops` (`src/gameplay/crops.rs:286-536`) extrapola agricultura e concentra a tabela de drops de todo o jogo (minérios brutos, gemas, cristais, argila, slime, kelp, neve, folhas, velas).
  - `src/gameplay/consumables.rs` (990 linhas) mistura catálogo de 60+ itens, formatação de UI do Journal, lógica de consumo e barra de progresso de HUD.

- **[Confirmado no código] Duplicação de geometria, rasterizadores, LCG e localização hardcoded:**
  - `ITEM_CUBE_FACES` e `create_voxel_item_mesh` (`src/gameplay/item_drops.rs:262-431`) duplicam `CUBE_FACES` e `create_cube_mesh` (`src/gameplay/feedback.rs:47-192`).
  - `render_isometric_slab_frame` (`src/gameplay/icon.rs:389-498`), `render_isometric_thin_frame` (`:539-656`) e `render_isometric_frame` (`:679-787`) duplicam ~330 linhas de rasterização 4× supersampled (com `apply_icon_tint` aplicado apenas no último); o loop de alpha-blend de overlay também é repetido 3 vezes (`:156-175`, `:230-252`, `:1163-1186`).
  - LCG 64-bit (`6364136223846793005 / 1442695040888963407`) copiado inline em `feedback.rs:234-262,560-569`, `crops.rs:291-294,725-746` e `item_drops.rs:537-540,623-630`.
  - Strings bilíngues hardcoded (bypassando `Localization`) em `consumables.rs:517-608`, `target_hud.rs:268-288` e texto fixo em inglês + teclas fixas `"Hold R ... Press T"` em `radial_menu.rs:136`.

#### Baixa — Gameplay

- **[Confirmado no código] Atalho hardcoded, código morto e pequenas redundâncias:**
  - `toggle_debug` (`src/gameplay/debug.rs:36-49`) hardcodeia `KeyCode::F2` sem consultar `ControlSettings` nem `MenuState`.
  - `setup_block_icons` (`src/gameplay/icon.rs:82,105,118,195,207,289,317`) contém 6 checagens inalcançáveis `if fallback_image.is_none()` após `fallback_image` já ter sido inicializado como `Some(...)`.
  - `consumables.rs:605` possui `if is_pt { "Buff: " } else { "Buff: " }` com ramos idênticos; `targeting.rs:183-185` (`block_origin_from_voxel`) é função identidade; `item_drops.rs:759,778` consulta `world.get_voxel(iv + IVec3::Y)` duas vezes ao entrar na água; `item_drops.rs:657-667` e `consumables.rs:820-830` enumeram variantes de `MenuState` manualmente em vez de helper centralizado.

### Audio (`src/audio/`)

#### Alta — Audio

- **[Confirmado no código] Áudio ambiente/climático toca fora de sessão (menus/pausa) e ignora submersão/subsolo (`src/audio/ambience.rs`, `src/audio/weather_audio.rs`, `src/audio/footsteps.rs`):**
  - `update_ambient_audio` (`src/audio/ambience.rs:199-330`), `update_underwater_loop` (`:168-197`), `update_weather_audio_loops` (`src/audio/weather_audio.rs:125-206`), `tick_thunder_queue` (`:224-287`) e `update_player_footstep_audio` (`src/audio/footsteps.rs:143-342`) não verificam `WorldSession::is_active` nem `MenuState`. Como os 5 loops persistentes são criados no `Startup` e `WindState::default()` inicia com vento ~2.77 m/s, o loop de vento e os sons de superfície tocam já no Menu Principal, Loading e Pause.
  - `update_weather_audio_loops` (`src/audio/weather_audio.rs:125-206`) não consulta `PlayerEnvironmentStatus` (`is_camera_in_water` ou `is_underground`), mantendo chuva, vento, neve e tempestade de areia em volume cheio mesmo debaixo d'água ou em cavernas (divergindo de `ambience.rs:224,246`).

- **[Confirmado no código] Corte prematuro de músicas, 8/12 clips de trovão inutilizados e áudio "espacial" sem espacialização 3D (`src/audio/music.rs`, `src/audio/weather_audio.rs`, `src/audio/sfx.rs`):**
  - `update_gameplay_music` (`src/audio/music.rs:273-296,326,330`) aplica fade-out e força `despawn()` com base em `track_estimated_duration` fixo (`180.0s` menu / `190.0s` jogo), cortando abruptamente qualquer faixa mais longa que 190s.
  - `tick_thunder_queue` (`src/audio/weather_audio.rs:246-247,262,272`) carrega 12 arquivos em 4 arrays de 3 variantes no `Startup` (`:63-85`), mas usa índices fixos `[0]`, `[0]`, `[1]` e `[0]` — 8 dos 12 clips carregados nunca são reproduzidos. Além disso, spawna `AudioPlayer` mesmo com `master <= 0.001` e ignora `PendingThunder::strike_pos` (`:26`).
  - `handle_play_spatial_sfx` (`src/audio/sfx.rs:92-127`) aplica apenas atenuação escalar linear por distância sem panning 3D (`SpatialListener` / `PlaybackSettings::with_spatial`), apesar do nome e documentação de SFX espacial 3D.

#### Média — Audio

- **[Confirmado no código / Suspeita — exige profiling] 5 loops Vorbis ativos permanentemente a volume 0 e mutação de `AudioSink` todo frame (`src/audio/weather_audio.rs`, `src/audio/ambience.rs`, `src/audio/music.rs`):**
  - `setup_weather_audio` (`src/audio/weather_audio.rs:98-121`) e `setup_ambient_audio` (`src/audio/ambience.rs:161-165`) mantêm 5 `AudioPlayer`s em `PlaybackSettings::LOOP` tocando continuamente mesmo quando inativos (volume `0.0`), e `update_weather_audio_loops` (`weather_audio.rs:191-205`), `update_underwater_loop` (`ambience.rs:194-196`) e `update_gameplay_music` (`music.rs:282`) chamam `sink.set_volume(...)` todo frame sem verificar mudança ou pausar sinks silenciosos. *[Suspeita — exige profiling]*: decodificação e mixagem contínuas desnecessárias na thread de áudio.
  - `setup_ambient_audio` (`src/audio/ambience.rs:72-160`) carrega todos os 41 arquivos `.ogg` de todos os biomas no `Startup` (incluindo `insect_long1.ogg` duplicado em `:110` e `:131`), enquanto `block_audio.rs` e `footsteps.rs` carregam sob demanda.

- **[Confirmado no código] Classificação frágil de `SoundMaterial` por substring e partículas visuais acopladas em `footsteps.rs` (`src/audio/material.rs`, `src/audio/footsteps.rs`, `src/audio/ui.rs`):**
  - `SoundMaterial::from_voxel` (`src/audio/material.rs:68-126`) classifica blocos por `voxel.label().contains(...)` (ex.: `"Sand"`, `"Ice"`, `"Ash"`, `"Dam"`, `"Glass"`), tornando a acústica dependente do texto de exibição em inglês e sujeita a colisões (ex.: blocos com `"Sand"` no nome como arenito caem em `Self::Sand` antes de `Self::Stone`).
  - `update_player_footstep_audio` (`src/audio/footsteps.rs:151,185-195,213-233,294-316`) emite partículas visuais de poeira e respingos 3D (`WorldParticleBurstQueue`), misturando VFX no módulo de áudio.
  - `handle_play_ui_sound` (`src/audio/ui.rs:39-48`) busca `ui_volume` em `crate::menu::GameSettings` em vez de centralizar em `AudioSettings`, fragmentando a configuração de volumes.

- **[Confirmado no código] Duplicação de PRNGs, playlists e constante de atenuação (`src/audio/`):**
  - LCG 64-bit (`6364136223846793005 / 1442695040888963407`) duplicado em `block_audio.rs:20-29`, `footsteps.rs:46-52` e `ambience.rs:53-59`; `music.rs` implementa um 4º PRNG (SplitMix64 em `:114-120`), mas usa `(time.elapsed_secs() * 37.0).fract()` em `:309,314`.
  - `shuffle_menu`/`shuffle_game` e `next_menu_track`/`next_game_track` (`src/audio/music.rs:130-180`) duplicam a mesma lógica de playlist embaralhada.
  - O multiplicador `0.50` de `SFX_MASTER_ATTENUATION` (`src/audio/sfx.rs:69`) é repetido como literal em `ambience.rs:176,209`, `music.rs:211` e `weather_audio.rs:166,236`.

#### Baixa — Audio

- **[Confirmado no código] Pequenas redundâncias e detalhes pontuais:**
  - `weather_audio.rs:172` recalcula `w.current_wind.length()` em vez de usar `w.current_speed`; `PendingThunder::strike_pos` (`:26`) nunca é lido.
  - `block_audio.rs:46` e `footsteps.rs:92` fazem uma segunda busca em `self.handles.get(...)` logo após `entry(...).or_insert_with(...)`.
  - `footsteps.rs:111-128` (`detect_floor_voxel`) retorna `Voxel::Grass` como fallback fixo quando não há bloco sólido abaixo; `material.rs:179-196` repete literais de `Dirt::break_sounds` e `Glass::hit_sounds` em `Mud`/`Glass::break_sounds`.
  - `sync_mute_on_unfocus` (`src/audio/mod.rs:66-80`) combina três mecanismos redundantes de mute (`GlobalVolume`, `unfocused_muted` e `sink.mute()`/`unmute()`), podendo reativar sinks propositalmente silenciados ao recuperar foco.

### Menu (`src/menu/`)

#### Alta — Menu

- **[Confirmado no código / Suspeita — exige profiling] Gargalos severos por frame, sistemas sem `.run_if(...)` travando paralelismo no gameplay e rebuilds completos de UI (`src/menu/creative_inventory.rs`, `src/menu/pause.rs`, `src/menu/diorama.rs`, `src/menu/menu_bar.rs`, `src/menu/journal.rs`, `src/menu/race_selection.rs`, `src/menu/mod.rs`):**
  - **Filtragem, alocação e ordenação de todos os blocos TODO FRAME no Inventário Criativo (`src/menu/creative_inventory.rs:410-458,3676-3677`):** `handle_inventory_scroll` chama `filtered_creative_blocks(...)` incondicionalmente em todo frame na aba Creative (mesmo sem input), percorrendo `Voxel::ALL`, alocando `String` (`normalize_search_key`) para cada bloco, 2 `Vec`s e executando `entries.sort_by(...)` a cada frame.
  - **Sistemas de menu sem `.run_if(...)` bloqueando paralelismo do gameplay (`src/menu/pause.rs:75-86,794-861`, `src/menu/diorama.rs:159-168,642-656,772-801,1012-1027`, `src/menu/menu_bar.rs:637-669`):** `PauseMenuPlugin` e `MenuDioramaPlugin` rodam em `Update` durante `MenuState::None` pedindo `ResMut` sobre ~20 recursos centrais (`VoxelWorld`, `ChunkMeshRegistry`, `Assets<Mesh>`, `LodMeshRegistry`, `ChunkStreamingState`, `ChunkStreamingQueues`, `WeatherManager`, `EnvironmentState`, `VoxelLightRegistry` — vários sequer usados em `pause.rs:817-823`). `update_menu_bar_clock` (`menu_bar.rs:637-669`) aloca `format!` e chama `asset_server.load` em **todo frame do jogo**, mesmo sem barra visível. *[Suspeita — exige profiling]*: serialização do scheduler e perda de throughput durante gameplay.
  - **Câmera 3D offscreen ativa na aba Creative + rebuild completo de centenas de entidades por tecla (`src/menu/creative_inventory.rs:1200-1205,3424-3442,3624-3650`, `src/menu/race_selection.rs:1828-1872`, `src/menu/screenshots.rs:191,224-240,815,833`, `src/menu/main_menu.rs:1775-1806`):** `sync_inventory_character_panel` mantém câmera 3D `256×400` + 2 luzes PBR + rig de 6 membros renderizando mesmo na aba Creative; cada tecla na busca do inventário (`creative_inventory.rs:3624`), cada tecla no nome em `race_selection.rs:1828` (além de um rebuild redundante já no 1º frame após `OnEnter`, `:195-199`), cada checkbox/thumbnail em `screenshots.rs:191,833` e cada troca de slot em `main_menu.rs:1775` destroem e recriam toda a árvore UI (perdendo scroll e refazendo dezenas de `asset_server.load`).
  - **I/O síncrono e trabalho pesado na main thread (`src/menu/diorama.rs:41-57,254-255,333-334,375-383,625-638`, `src/menu/screenshots.rs:155-156,847-892,935-948`, `src/menu/settings.rs:2500,2542,2808,3010`, `src/menu/pause.rs:988-1000`, `src/menu/main_menu.rs:1601-1609`):** `diorama.rs` lê/desserializa `menu_diorama.json` (alocando 2 `String`s + `serde_json::from_str` por bloco) e faz meshing síncrono de 96 chunks na main thread; `screenshots.rs` decodifica previews `1920×1080` via `image::open` sincronamente na main thread ao abrir/navegar o Lightbox; `settings.rs`/`controls.rs`/`pause.rs`/`main_menu.rs` gravam arquivos em disco sincronamente a cada clique; `pause.rs` (`Restart`) regenera/mesha todos os chunks modificados num único frame. *[Suspeita — exige profiling]*: hitches de boot e cliques de UI.
  - **Alocações e mutações ECS incondicionais por frame em múltiplos menus (`src/menu/journal.rs:3019-3116,3250-3316`, `src/menu/mod.rs:711-773`, `src/menu/settings.rs:3061-3112,3467-3474,3555-3574`, `src/menu/creative_inventory.rs:1046-1055,1263-1398,3786-3788,4325-4327,4628-4787`):** `update_journal_almanac` aloca 5+ `String`s e chama `asset_server.load` 2× todo frame; `update_custom_cursor` muta `Visibility`/`Node`/`ImageNode` todo frame (inclusive em gameplay); `update_settings_labels` / `update_audio_settings_labels` / `update_extended_settings_labels` iteram todos os `Text` do mundo sem filtro `With<...>` e reescrevem ~40+ labels por clique; `update_inventory_tooltip`, `handle_inventory_scroll`, `handle_pocket_crafting_selection`, `handle_inventory_slot_interaction` e `sync_inventory_character_panel` mutam componentes/resources e alocam `String`s todo frame mesmo ociosos.

- **[Confirmado no código] Bugs de lógica e estado em múltiplos menus (`src/menu/settings.rs`, `src/menu/race_selection.rs`, `src/menu/journal.rs`, `src/menu/creative_inventory.rs`, `src/menu/pause.rs`, `src/menu/controls.rs`, `src/menu/diorama.rs`):**
  - **Sobrescrita silenciosa de `gui_scale` e reset indevido de `preset` (`src/menu/settings.rs:2993,3006`):** `handle_settings_buttons` força `local_config.gui_scale = 3` em toda alteração com `sync_config == true` e sobrescreve `local_config.preset = Some(Custom)` mesmo ao alterar idioma, volume, FOV ou auto-save.
  - **`Enter`/`Escape` sai do criador de personagem no mesmo frame em que desfoca o input (`src/menu/race_selection.rs:155-165,2089-2127,2311,2329`):** `handle_creator_name_typing` limpa `focused = false` antes de `handle_race_selection_buttons`, que vê `!focused` no mesmo frame e fecha a tela ou abre o modal; além disso, `Key::Space` checa `len()` em bytes (`:2111`) enquanto `Key::Character` checa `chars().count()` (`:2117`), e o Randomize de pele usa `% 3` hardcoded (`:2510`).
  - **Contadores quebrados no Journal e `time_played_secs` sem pausa (`src/menu/journal.rs:348-365,1341-1344,1396-1399,2581-2582`):** Bestiary e Native Peoples exibem `"1 / {}"` hardcoded; `compendium_entries` omite `discovered_mobs.len()`; `track_journal_progress` incrementa `time_played_secs` mesmo em menus abertos.
  - **Hitbox de drop deslocada, direção fixa `-Z` e perda de inventário no editor de diorama (`src/menu/creative_inventory.rs:4337-4357`, `src/menu/diorama.rs:298,1152-1168`, `src/menu/pause.rs:952-956`):** drop fora do card ignora escala do `GlobalTransform` e dispara até 64 eventos na mesma posição/direção fixa `-Z`; `enter_diorama_edit_mode` limpa `Hotbar`/`PlayerInventory` sem restaurar ao sair, e `save_diorama_from_world` (`wy < 14 || wx < -45`) diverge de `build_default_campfire_diorama`; `Restart` em `pause.rs` não reseta `LodMeshRegistry` nem `PlayerVitals` (divergindo do teardown em `loading.rs:450-524`) e zera `motion.flying` mesmo em `Spectator`.
  - **Bugs de ordenação/estado visual (`src/menu/controls.rs:85-95,1133-1135`, `src/menu/pause.rs:118-127,613-639`):** `handle_controls_buttons` e `capture_rebind_input` rodam sem `.chain()`, tornando o guarda `rebind_state.is_changed()` dependente da ordem; `PauseBannerRightEdge` spawnado via `Commands` não existe ainda no frame em que `sync_world_session_panel` reage a `menu_state.is_changed()`.

#### Média — Menu

- **[Confirmado no código] Arquivos e funções monolíticas gigantes e responsabilidades fora de lugar (`src/menu/`):**
  - `src/menu/creative_inventory.rs` (4.788 linhas; `build_inventory_ui` com 1.852 linhas) mistura taxonomia de blocos, pocket crafting, cena 3D offscreen de personagem (duplicando `src/player/model.rs`), busca manual por `KeyCode::KeyA..KeyZ` (sem acentos/números), scrollbar manual, interação de slots e tooltips.
  - `src/menu/settings.rs` (3.726 linhas; `spawn_settings_menu` com 1.559 linhas; `handle_settings_buttons` com 682 linhas; 56 marker structs e 94 variantes em `SettingsAction`) e `GameSettings` (`src/menu/mod.rs:155-185`) duplicam `LocalConfig` como segunda fonte de verdade.
  - `src/menu/journal.rs` (3.339 linhas; `spawn_journal_menu` com 1.973 linhas) mistura tracking de gameplay/estatísticas, classificação de domínio de `Voxel`, HUD in-game de descoberta de bioma e 8 abas de UI spawnadas simultaneamente (com varreduras repetidas de `Voxel::ALL` e `BiomeType::ALL`).
  - `src/menu/race_selection.rs` (2.652 linhas; `spawn_three_columns` com 1.446 linhas), `src/menu/main_menu.rs` (1.974 linhas; `spawn_main_menu` com 1.163 linhas + criação de mundo inline), `src/menu/controls.rs` (1.341 linhas; `spawn_controls_menu` com 831 linhas), `src/menu/diorama.rs` (1.235 linhas misturando JSON, geração procedural, câmera e editor) e `src/menu/skills.rs` (1.228 linhas embutindo 54+ definições de skills de gameplay na UI).

- **[Confirmado no código] Duplicação massiva entre telas do menu (`src/menu/`):**
  - `DarkFantasyUiKit::load(&asset_server)` (`src/menu/theme.rs:154-200`, 24 `asset_server.load`) chamado em todo `spawn_*`/`rebuild_*` de 10+ arquivos em vez de `Resource` único no `Startup`; closure `make_font` duplicada em quase todos os arquivos.
  - Botões ribbon `FantasyButtonStyle` + `spawn_fantasy_ribbon_bg` repetidos em `pause.rs`, `controls.rs`, `main_menu.rs`, `race_selection.rs`, `screenshots.rs` e `quests.rs`; widget manual de texto (`KeyboardInput` + cursor `"|"`) duplicado em `race_selection.rs:2089-2127` e `journal.rs:2881-2974` (e 3ª implementação limitada em `creative_inventory.rs:3517-3651`).
  - Duplicações internas extensas: 7× loop de remesh global em `settings.rs:2487-2852`; Hotbar 9 slots (2×112 linhas), `SlotHoverHighlight` (7× spawn + 6× hover) e Off-Hand/Utility em `creative_inventory.rs`; 4× grades de swatches e 2× hover systems em `race_selection.rs`; cards/headers de compêndio e almanaque em `journal.rs`; 3× skills base por raça em `skills.rs`; teardown de sessão divergente entre `loading.rs:450-524` e `pause.rs:922-1021`.

- **[Confirmado no código] Mutações ECS incondicionais antes de guardas `is_changed()` e textos hardcoded fora de `Localization`:**
  - `settings.rs:3511-3515`, `controls.rs:1226-1232`, `main_menu.rs:1928-1934` e `journal.rs:2743-2745` escrevem `fantasy.active`/`style.active` todo frame **antes** da guarda `if !*.is_changed()`; o mesmo padrão sem guarda ocorre em `pause.rs:776-792`, `quests.rs:223-230`, `skills.rs:1188-1215`, `menu_bar.rs:576-635`, `race_selection.rs:2587-2651`, `diorama.rs:809-993,1125-1131` e `loading.rs:625-656`.
  - Strings sem `Localization` (ou `if is_pt` hardcoded) em `journal.rs:1599-1619,1695-1708`, `main_menu.rs:330-331,555,598,1080,1337-1421`, `loading.rs:187-195` (com versões conflitantes `"Alpha 0.1.0"` vs `"Alpha 0.3.0"` em `theme.rs:916` vs `"v0.3.0"` em `pause.rs:273`) e `settings.rs:837`.

#### Baixa — Menu

- **[Confirmado no código] Sistemas no-op, código morto, placeholders e pequenas redundâncias:**
  - Sistemas vazios agendados em `Update`: `update_settings_card_scale` (`src/menu/settings.rs:530,3536-3540`) e `update_controls_card_scale` (`src/menu/controls.rs:91,1272-1276`).
  - Ações/botões/branches mortos: `ThemedButton` consultado mas nunca spawnado em `settings.rs:2339-2387` e `controls.rs:1047-1073`; `DecPreset`/`IncPreset`, `CycleGrassStyle` e `ToggleSubtitles` sem UI em `settings.rs`; `CancelRebind` em `controls.rs:55`; `BackToActionMenu` em `main_menu.rs:76`; ramos inalcançáveis `is_editing` em `race_selection.rs:714-768`; `if left_clicked` redundante 9× em `menu_bar.rs:446-490`; tautologia `time_pause.is_some()` em `settings.rs:3447`.
  - Placeholders e detalhes menores: `quests.rs` (3 quests estáticas e painel direito vazio), `SaveWorld` no-op (`pause.rs:886`), `"Lv. 1"` hardcoded (`menu_bar.rs:355`, `skills.rs:721`), `CRAFT`/`X10`/`ALL`/`Lock` stubs (`creative_inventory.rs:2325-2462`), leitura de `std::env::var("USERNAME")` na UI (`skills.rs:600`, `creative_inventory.rs:1563`), e bloqueio fixo `SHADER_WARMUP_HOLD = 2.2s` no boot (`diorama.rs:218-228`).

### Map (`src/map/`)

#### Alta — Map

- **[Confirmado no código] Alocações de `String`, `sample_column` (ruído de terreno) e mutações ECS incondicionais todo frame no Minimap e World Map (`src/map/minimap.rs`, `src/map/world_map.rs`):**
  - `update_minimap_ui` (`src/map/minimap.rs:573-804`) roda em `Update` sem `.run_if(in_state(MenuState::None))` (mesmo nos menus) e, a cada frame, executa `generator.sample_column(vx, vz)` (`:673`, avaliando ruído completo de terreno em vez de ler `PlayerEnvironmentStatus.current_biome`) e aloca 7+ `String`s (`coords_str`, `biome_str`, `weather_str`, `time_str`, `season_name`, `season_display`, `time_full_str` em `:665-785`) apenas para comparar se o texto mudou.
  - `update_world_map_ui` (`src/map/world_map.rs:2451-2693`) muta incondicionalmente `Node.left`/`top`, `UiTransform`, `Visibility`, `Text` (com 6+ alocações `String` via `to_string()`/`format!`) e chama `g.laboratory_map.sample_biome(...)` + `asset_server.load(...)` (`:2606`, em modo placement) todo frame enquanto o mapa está aberto, inclusive para todos os pins de waypoints (`:2574-2589`) e marcador do jogador (`:2560-2571`) mesmo com o mapa parado.
  - `handle_world_map_sidebar_buttons` (`src/map/world_map.rs:1624-1704`) e `handle_context_menu_buttons` (`src/map/world_map.rs:1796-1863`) mutam incondicionalmente `BackgroundColor`, `BorderColor` e `Node.display` (inclusive `node.display = Display::None` todo frame com o menu fechado em `:1856`) e alocam `format!("X: {} Z: {}", ...)` (`:1861`) todo frame com o menu de contexto aberto.
- **[Confirmado no código] Bugs de lógica, configuração ignorada e dessincronização no Mapa Mundial (`src/map/world_map.rs`, `src/map/color.rs`):**
  - **`preload_full_world_map` ignorado (`src/map/world_map.rs:462-571,2168-2170,2228-2231,2387-2418`):** `sync_preloaded_world_map` spawna uma task pesada de `1024×1024` (~1.048.576 chamadas `sample_column` + `lod_surface_height_and_material`) em background sem verificar `GameSettings.preload_full_world_map`, e `sync_world_map_terrain` lê `preload_enabled` (`:2168-2170`) apenas para invalidar cache (`:2176`), mas nunca condiciona `preloaded_map.sample(...)` (`:2388,2405`) — o toggle de configuração não desliga o preload nem o sampling.
  - **Waypoints sem persistência e sem limpeza de sessão (`src/map/world_map.rs:118-139,394`):** `WorldWaypoints` nunca é salvo nem limpo em `OnEnter(MenuState::MainMenu)` / teardown de sessão, vazando waypoints entre sessões/mundos na mesma execução e perdendo-os ao fechar o jogo.
  - **Semente hardcoded `1337` nas cores do mapa (`src/map/color.rs:38-43`):** `voxel_map_color_at` passa `1337` fixo para `sample_blended_biome_color` em vez da seed real do mundo.
  - **Inconsistência de `safe_zoom` e pan por teclado dependente de FPS (`src/map/world_map.rs:1982,2029,2072,2209`):** clique esquerdo em placement usa `.max(0.02)`, clique direito do menu de contexto usa `.max(0.05)` (`:2029`) e `sync_world_map_terrain` usa `> 0.02` (`:2209`); além disso, `pan_dir * (4.0 / zoom)` (`:2072`) não multiplica por `dt`, tornando a velocidade de pan por teclado dependente do framerate.
  - **Conflito de `Escape`/`M` ao renomear waypoint (`src/map/world_map.rs:1889-1891` vs `src/menu/mod.rs:557-559`):** `handle_menu_key_inputs` em `src/menu/mod.rs` não verifica `WorldWaypoints::editing_id`, fazendo `Escape` ou `M` fechar o Mapa Mundial inteiro durante a renomeação de um waypoint.
  - **Camadas não persistidas e I/O síncrono na main thread (`src/map/world_map.rs:1722-1730`):** `layers.overlay_mode` nunca é persistido em `LocalConfig`, e `handle_world_map_sidebar_buttons` (`:1729`) chama `cfg.save()` sincronamente na main thread a cada clique de camada.

#### Média — Map

- **[Confirmado no código / Suspeita — exige profiling] Rasterização CPU de 396.000 pixels na main thread e gargalos em `MapCache` (`src/map/world_map.rs`, `src/map/cache.rs`, `src/map/minimap.rs`):**
  - `sync_world_map_terrain` (`src/map/world_map.rs:2253-2448`) rasteriza `900×440 = 396.000` pixels na main thread a cada frame durante pan/zoom (`center_dist >= 0.25`) e faz `images.get_mut` (upload GPU ~1,58 MB); no modo `Biomes`, `build_procedural_overlay_grid` (`:2236-2251,2697-2725`) aloca um `Vec<[u8; 3]>` de `112×55 = 6.160` células e chama `lab.sample_biome` 6.160 vezes na main thread a cada passo de pan/zoom. *[Suspeita — exige profiling]*: queda de FPS ao arrastar ou dar zoom no mapa mundial.
  - `MapCache::update_dirty_columns` (`src/map/cache.rs:105-115`) processa apenas `1` coluna por frame (alocando um `Vec<IVec2>` de 1 elemento por frame sujo) e `extract_column_surface` (`:276`) aloca um `Vec` de até 33 chunks; em teleporte ou streaming rápido, centenas de colunas sujas podem levar segundos para atualizar o minimapa.
  - `sync_minimap_terrain` (`src/map/minimap.rs:455-548`) e `sync_minimap_marker` (`:550-570`) rodam em `Update` sem `.run_if(in_state(MenuState::None))`, mantendo trabalho de atualização mesmo com o minimapa oculto nos menus.
- **[Confirmado no código] Arquivo monolítico `src/map/world_map.rs` (2.725 linhas) com responsabilidades misturadas:**
  - Concentra modelo de waypoints, task assíncrona de preload `1024×1024`, construção completa de UI (`spawn_world_map_ui`, 726 linhas em `:588-1314`), input de teclado/mouse/menu de contexto, rasterização CPU de mapa, overlay procedural de biomas e teleporte criativo.
- **[Confirmado no código] Duplicação de código em `src/map/` e com `src/menu/`:**
  - Conversão de coordenadas cursor -> viewport -> mundo (`inv`, `ui_cursor`, `vp_size`, `vp_pos`, `tex_x`, `tex_y`, `wx`, `wz`) repetida 3 vezes em `src/map/world_map.rs:1970-1988`, `:2017-2035` e `:2594-2634` (mais variante em `:2098-2110`).
  - Aplicação de `daylight_tint` + `show_chunk_grid` repetida 3 vezes em `src/map/world_map.rs:2373-2385`, `:2390-2400` e `:2407-2417`.
  - Formatação de relógio (`hours`/`hour`/`minute`) e seleção de ícones de horário/clima duplicadas entre `src/map/minimap.rs:696-796`, `src/menu/menu_bar.rs:646-662` e `src/menu/journal.rs:3063-3115` (além de `if is_pt { "Dia" } else { "Day" }` hardcoded em `minimap.rs:777-784`).
  - Input manual de texto (`KeyboardInput`) duplicado em `src/map/world_map.rs:1872-1931` (4ª cópia junto com `race_selection.rs`, `journal.rs` e `creative_inventory.rs`); `DarkFantasyUiKit::load(&asset_server)` recarregado em `world_map.rs:602`; `rebuild_waypoint_ui_if_dirty` (`:1316-1570`) destrói e recria todos os pins e toda a lista da sidebar a cada tecla digitada ao renomear um waypoint.
  - Loop de varredura de `MapChunk` + `apply_relief_shading` duplicado entre `src/map/minimap.rs:498-547` e `src/map/world_map.rs:2253-2448`; geração de pixel LOD (`sample_column` + `lod_surface_height_and_material` + `voxel_map_color_at`) duplicada entre `src/map/cache.rs:155-180` e `src/map/world_map.rs:518-541`.

#### Baixa — Map

- **[Confirmado no código] Redundâncias pontuais e detalhes menores (`src/map/minimap.rs`, `src/map/world_map.rs`):**
  - `src/map/minimap.rs:217-288` repete 4 chamadas `spawn_cardinal_badge` com `Node` quase idêntico; `minimap.rs:771` aloca `"06:00".to_string()` e `"Spring".to_string()` mesmo no caminho de fallback.
  - `src/map/world_map.rs:44-45` define `WORLD_MAP_VIEWPORT_WIDTH/HEIGHT` usados apenas como fallback (`:2531,2534`); `world_map.rs:1347,1421` chamam `asset_server.load(wp.kind.icon_path())` dentro de loops de rebuild para os mesmos 7 ícones.
  - `src/map/world_map.rs:2422-2426` aplica um 2º clareamento de grade de chunk (`saturating_add(5,6,8)`) quando `current_chunk.is_none()`, somando-se ao clareamento (`10,10,14`) já aplicado no ramo `preloaded_map.sample` (`:2412-2416`).
  - `src/map/world_map.rs:498-503` cria um `TerrainGenerator::default()` temporário e sobrescreve apenas `seed` e `laboratory_map` na task de preload, descartando eventuais outros campos customizados do `TerrainGenerator` ativo.

### Simulation (`src/simulation/`)

#### Alta — Simulation

- **[Confirmado no código] `FluidSimulationPlugin` não respeita pausa/menus e não limpa `FluidUpdateQueue` entre sessões (`src/simulation/fluid.rs:33-97`):**
  - `run_fluid_simulation` (`:74`) roda em `Update` sem `.run_if(in_state(MenuState::None))`, continuando a avançar o timer e processar fluidos mesmo com o jogo pausado ou no menu principal.
  - `FluidUpdateQueue` (`:33-54`) nunca é limpo ao voltar ao `MainMenu` ou trocar de mundo, podendo aplicar ticks pendentes de uma sessão anterior em um novo mundo carregado.
- **[Confirmado no código] Risco de panic em `sync_block_light`, luzes de lava dinâmicas ignoradas e possível colisão/vazamento de `PointLight` (`src/simulation/lighting.rs:84-116,135-196`):**
  - `sync_block_light` (`:149,190`) chama `commands.entity(existing.entity).despawn()` sem `get_entity(...)` (diferente de `remove_chunk_lights` em `:127`), podendo gerar erro/panic se a entidade já tiver sido removida por teardown de mundo/diorama.
  - `sync_voxel_light` (`:24-31`) filtra apenas `is_point_light_fixture()` (`:143`); quando `run_fluid_simulation` (`src/simulation/fluid.rs:156`) move ou drena lava (`Voxel::LiquidLava`), nenhuma luz de lava é criada, atualizada ou removida até um `sync_chunk_lights` completo.
  - Em `sync_chunk_lights` (`:85-109`), `pool_key = chunk_origin + IVec3::splat(CHUNK_SIZE / 2)` pode colidir com uma tocha/lanterna no centro do chunk, sobrescrevendo `registry.entries` e vazando a entidade `PointLight` anterior; além disso, `centroid` (`:85,98`) não é multiplicado por `VOXEL_SIZE` (ao contrário de `sync_block_light` em `:157`).

#### Média — Simulation

- **[Confirmado no código] `src/simulation/crops.rs` (268 linhas) é código morto/duplicado em paralelo com `src/gameplay/crops.rs`:**
  - `CropType`, `CropStage`, `SoilMoisture`, `CropGrowthConfig`, `CropHarvestResult` e `CropSimulator` (`src/simulation/crops.rs:1-268`) não possuem nenhuma referência fora de `src/simulation/crops.rs` em todo `src/`. Toda a simulação real de plantio/crescimento/colheita vive em `src/gameplay/crops.rs`, mantendo duas implementações divergentes.
- **[Confirmado no código] Inicialização deslocada de `VoxelLightRegistry` (`src/simulation/mod.rs:11-17` vs `src/world/streaming/manager.rs:115`):**
  - `VoxelLightRegistry` pertence a `src/simulation/lighting.rs:19` e é exigido por `FluidSimulationPlugin` (`src/simulation/fluid.rs:85`), mas não é inicializado em `SimulationPlugin`; depende implicitamente de `WorldPlugin` (`src/world/streaming/manager.rs:115`) ser registrado antes na `App`.
- **[Confirmado no código] Alocações por voxel em `process_fluid`/`check_infinite_source` e varredura sem early-exit em `sync_chunk_lights` (`src/simulation/fluid.rs:107-182,320-369`, `src/simulation/lighting.rs:58-79`):**
  - `process_fluid` (`:182`) e `check_infinite_source` (`:326`) alocam um `Vec<IVec3>` novo para cada um dos até 256 voxels processados por tick apenas para `edited_voxels.extend(...)`, em vez de reutilizar um `&mut Vec<IVec3>`; `run_fluid_simulation` (`:156`) também chama `sync_voxel_light` para todo voxel de água editado mesmo sem mudança de iluminação.
  - `sync_chunk_lights` (`src/simulation/lighting.rs:58-77`) varre todos os `CHUNK_SIZE³` voxels de chunks `Mixed` na main thread sem limitar a coleta de `torch_coords` ao atingir `MAX_TORCHES_PER_CHUNK`.

#### Baixa — Simulation

- **[Confirmado no código] Campos não utilizados, acoplamento de domínio e limite fixo de profundidade (`src/simulation/lighting.rs:15`, `src/simulation/fluid.rs:386,402-494`):**
  - `LightState::count` (`src/simulation/lighting.rs:15`) é sempre gravado como `1` (`:107,186`) e nunca utilizado.
  - `compute_fluid_corner_offsets` e `water_surface_height_offset` (`src/simulation/fluid.rs:402-494`) são funções de geometria/superfície usadas por meshing e física, mas vivem no módulo de simulação de ticks.
  - `is_supported_by_ground` (`src/simulation/fluid.rs:386`) interrompe a checagem após `32` blocos abaixo, tratando colunas d'água mais profundas como não suportadas.

### Main (`src/`)

#### Alta — Main

- **[Confirmado no código] `set_window_icons` quebra portabilidade de plataforma e pode dar panic fatal no boot (`src/main.rs:29,31-59,269`):**
  - `use winit::platform::windows::WindowExtWindows` (`:29`) e `window.set_taskbar_icon` (`:58`) não têm `#[cfg(target_os = "windows")]`, impedindo compilação fora do Windows.
  - `image::open("assets/icon.ico").expect(...)` (`:46-47`) faz I/O síncrono por caminho relativo ao CWD e encerra o app com panic se iniciado fora da raiz do projeto ou se o ícone faltar; além disso, roda com `run_once` (`:269`), falhando silenciosamente sem retry se `WinitWindows` não estiver disponível no 1º frame.
- **[Confirmado no código] Supressão global de diagnósticos ECS e lints arquiteturais (`src/main.rs:193-196`, `Cargo.toml:49-51`):**
  - `LogPlugin` usa `bevy_ecs::system::system=error` (`src/main.rs:194`), ocultando warnings importantes de sistemas ECS em runtime.
  - `Cargo.toml:49-51` desabilita globalmente `clippy::too_many_arguments` e `clippy::type_complexity` no projeto inteiro, normalizando sistemas monolíticos com 15-20+ parâmetros em vez de agrupá-los com `SystemParam`.

#### Média — Main

- **[Confirmado no código] Bootstrap manual de configurações em `main()` duplicando mapeamento de `LocalConfig` (`src/main.rs:61-190`):**
  - `main()` copia campo a campo `LocalConfig` para 5 recursos distintos (`ChunkStreamingSettings`, `WorldMapLayers`, `GameSettings`, `DynamicFpsSettings`, `ControlSettings`), incluindo parsing de `screen_mode` por string (`:72-82`) e fórmulas de budget de meshing (`:106-108`) que deveriam residir em métodos de `LocalConfig`/`ScreenMode`.
  - `gui_scale: 3` está hardcoded (`src/main.rs:164`), ignorando `local_config.gui_scale` (`src/core/config.rs:605`), e `overlay_mode: Default::default()` (`:117`) não restaura a camada de overlay do mapa.
- **[Confirmado no código] Registro plano de 23 plugins e ferramentas de debug sempre ativas em release (`src/main.rs:241-268`):**
  - `App::new()` encadeia 23 plugins sem `PluginGroup` nem contrato explícito de ordem/dependência (ex.: `SimulationPlugin` dependendo de `WorldPlugin`).
  - `EguiPlugin` (`:254`), `TerrainInspectorPlugin` (`:255`) e `DevStatsPlugin` (`:263`) são compilados e iniciados incondicionalmente mesmo em builds `--release`, sem feature flag de desenvolvimento.

#### Baixa — Main

- **[Confirmado no código] Testes unitários desabilitados no crate e detalhes menores (`Cargo.toml:7-16`, `src/main.rs:199,229`):**
  - `Cargo.toml:10,15` define `test = false` para `[lib]` e `[[bin]]`, impedindo testes unitários `#[cfg(test)]` dentro de `src/`.
  - `title: "Voxel Game"` (`src/main.rs:199`) é genérico; `max_texture_array_layers: 2048` (`:229`) não tem fallback caso o driver/GPU suporte limite menor.
  - `src/lib.rs` (12 linhas) está limpo e bem estruturado.

---

## Considerações Finais

A auditoria cobriu **todos os 13 módulos** do repositório (100% do checklist concluído). O projeto já apresenta uma base funcional ambiciosa em Bevy 0.20 — com streaming assíncrono de chunks, greedy meshing + LOD, biomas/clima/estações, áudio procedural, fauna/entidades, mapa mundial e UI temática completa — mas o crescimento rápido acumulou dívida técnica estrutural com padrões recorrentes claros:

### Padrões sistêmicos identificados

1. **Arquivos monolíticos e acúmulo de responsabilidades:** os maiores gargalos de manutenção estão concentrados em poucos arquivos gigantes (`creative_inventory.rs` ~4.788 linhas, `settings.rs` ~3.726, `journal.rs` ~3.339, `world_map.rs` ~2.725, `race_selection.rs` ~2.652, `survival_hud.rs` ~2.400+, `main_menu.rs` ~1.974, `block/props.rs` ~1.700+). Dividi-los por responsabilidade (estado/dados, construção de UI, input, renderização) reduzirá drasticamente o risco de regressões.
2. **Trabalho por frame sem guarda de estado/dirty-flag e alocações em hot paths:** múltiplos sistemas de UI, minimap, world map, HUD, áudio e partículas executam sem `.run_if(in_state(MenuState::None))`, mutam componentes Bevy (`Text`, `Node`, `BackgroundColor`, `Visibility`) incondicionalmente todo frame (quebrando change detection) e alocam `String`/`Vec` temporários a 60+ FPS.
3. **Ciclo de vida de sessão incompleto (teardown ao voltar ao Menu Principal):** recursos com estado de mundo (`WorldWaypoints`, `FluidUpdateQueue`, caches de mapa, entidades/luzes, partículas) não têm um ponto único e garantido de limpeza em `OnEnter(MenuState::MainMenu)` / troca de mundo, gerando vazamentos de estado entre sessões.
4. **Duplicação de infraestrutura de UI e lógica de domínio:** widgets de input de texto (`KeyboardInput`) foram reimplementados 4 vezes; formatação de relógio/clima/ícones se repete entre `minimap.rs`, `menu_bar.rs` e `journal.rs`; `src/simulation/crops.rs` duplica `src/gameplay/crops.rs` como código morto; e `LocalConfig` tem mapeamento manual espalhado entre `main.rs` e `settings.rs`.
5. **I/O síncrono e trabalho pesado na main thread:** chamadas de `cfg.save()` em cliques de UI, rasterização CPU de `900×440` pixels no mapa mundial, `image::open` com `.expect()` no boot e scans de chunks/luzes na main thread merecem atenção especial e validação com profiler (`tracy` / `bevy` diagnostics).

### Ordem sugerida de ação (maior retorno com menor risco)

1. **Correções rápidas de bugs confirmados (P0):** corrigir `preload_full_world_map` ignorado, `Escape`/`M` fechando o mapa ao renomear waypoint, `gui_scale` hardcoded em `main.rs`, `set_window_icons` com `#[cfg(target_os = "windows")]` + tratamento de erro sem panic, `commands.get_entity(...)` em `sync_block_light`, e guardas `.run_if(in_state(MenuState::None))` em sistemas de simulação/HUD/minimap.
2. **Limpeza de sessão e remoção de código morto (P1):** centralizar teardown de sessão ao sair para o menu principal (limpando filas, waypoints, caches e luzes) e remover ou unificar `src/simulation/crops.rs` com `src/gameplay/crops.rs`.
3. **Otimização guiada por profiling (P2):** eliminar alocações de `String`/`Vec` por frame e mutações incondicionais de UI/HUD; medir com profiler os suspeitos de CPU/GPU (rasterização do `world_map`, meshing/streaming sob movimento rápido, partículas/folhagem e áudio).
4. **Refatoração modular incremental (P3):** extrair componentes compartilhados de UI (input de texto, relógio/clima, tema/kit carregado como `Resource`), encapsular bootstrap de `LocalConfig` e fatiar gradualmente os arquivos monolíticos de `src/menu/` e `src/map/`.
