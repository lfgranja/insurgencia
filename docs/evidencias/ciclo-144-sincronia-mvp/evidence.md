# Evidência de captura — ciclo 144 (SINCRONIA 3/3 → 2/2)

**Data**: 2026-12-25 (UTC) · **Worktree**: `.specify/queue/worktrees/ciclo-144` · **Base**: `origin/dev = fa9d10e` · **Branch**: `feature/144-sincronia-mvp`.
**Venue**: cópia descartável headless fora do repositório (`~/.cache/cap144/antes` e `~/.cache/cap144/depois`), sem janela e sem Winit, executada com `env -u DISPLAY -u WAYLAND_DISPLAY` — nenhuma janela é criada na tela do operador. A cópia descartável não é versionada; apenas os PNGs e este registro.

## Montagem (idêntica nas duas cópias, exceto o código da feature)

- `crates/cliente/src/main.rs` da cópia recebeu harness descartável: `DefaultPlugins.build().set(WindowPlugin { primary_window: None, exit_condition: DontExit, .. }).disable::<WinitPlugin>()` + `ScheduleRunnerPlugin::run_loop(1/60 s)`; `Camera2d` com `RenderTarget::Image` 1400×900 + `IsDefaultUiCamera`; `Screenshot::image(alvo).observe(save_to_disk(path))` com `AppExit` no `ScreenshotCaptured`; cenário `sincronia` valida e enfileira comandos reais `sinalizar_sincronia` (`ValidacaoComandos::validar` + `agendar_comando`) e mantém o latch de sucesso visível após o desafio iniciar.
- **Antes** (`~/.cache/cap144/antes`, base `fa9d10e`): `CAPTURE_PEERS=1,2,3` (limiar antigo de 3 peers; scaffold P3 existia). Comando:
  `env -u DISPLAY -u WAYLAND_DISPLAY CAPTURE_SCENARIO=sincronia CAPTURE_PEERS=1,2,3 CAPTURE_FRAME=120 CAPTURE_W=1400 CAPTURE_H=900 CAPTURE_PATH=/home/luis/.cache/cap144/antes.png CARGO_TARGET_DIR=/home/luis/.cache/cap144/target cargo run --locked -p insurgencia-cliente`
- **Depois** (`~/.cache/cap144/depois`, árvore da branch 144): `CAPTURE_PEERS=1,2` (2 peers; P3 removido). Mesmo comando com `CAPTURE_PEERS=1,2` e `CAPTURE_PATH=/home/luis/.cache/cap144/depois.png` (fontes tocadas para forçar recompilação; o primeiro build reutilizou o binário antigo por mtime e foi descartado).

Logs observados nas duas execuções: `JANELA minimizada=true focada=false`, `CAPTURA_HEADLESS <path> quadro=120`, `Screenshot saved to <path>`, adaptador `AMD Radeon Vega 10 Graphics (RADV RAVEN)`, Vulkan/Mesa (sem Winit).

## Resultado visual (PNGs versionados)

| Arquivo | Dimensões | sha256 | O que mostra |
|---|---|---|---|
| `hud-antes.png` | 1400×900 RGB | `cf8a2113368587d76a9986495cf92fdba98021d0c5ac565754cee8204cdf5dad` | HUD real: medidor `SINCRONIA 3/3`, 3 pips verdes, barra cheia, `Sincronia: concluida (3/3)` no painel de debug, painéis `P1 · você`, `P2 · peer`, `P3 · peer` (scaffold de sinal presente). |
| `hud-depois.png` | 1400×900 RGB | `4daaf30d7ca584367f6560e8cfdc741a049b5e78424a463d12dc3fe68d22dad7` | HUD real: medidor `SINCRONIA 2/2`, 2 pips verdes, barra cheia, `Sincronia: concluida (2/2)`, painéis `P1 · você`, `P2 · peer` (P3 removido). |

O estado capturado nas duas imagens é o **latch de sucesso após o desafio iniciado por comandos reais** (`sincronizar_medidor_sincronia` deriva `concluida && !aberta` e os pips/barra do estado do `Mundo`): 3 sinais na base (limiar 3) e 2 sinais na branch 144 (limiar 2).

## Limitações honestas

- A captura headless prova os widgets reais da HUD (medidor, pips, painel de debug e molduras de peers) num render target offscreen; a cena 3D não é desenhada nesse alvo (venue UI-only, precedente dos ciclos 073–094). O caminho `insurgencia-cliente --captura` com janela minimizada não foi usado para evitar abrir janela na tela do operador.
- O harness, os cenários e os binários das cópias descartáveis vivem fora do git (`~/.cache/cap144`); só os PNGs e este `evidence.md` são versionados.
- `[NV]` remanescente: LAN física entre 2 máquinas reais, 2 janelas humanas simultâneas, resize/HiDPI em GUI real e profiling de frame.
