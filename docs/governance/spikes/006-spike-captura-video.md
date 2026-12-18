# Spike 006 — captura de frames p/ vídeo: screenshot × headless (relatório)

> Briefing: `docs/research/briefings-assets-2026-12-12/006__spike-captura-video-frames.md` (§§3/8).
> Escopo executado por subagente em 12/12/2026 (recorte do orquestrador): projeto
> standalone `tools/spike-captura/`, caminho **headless** do exemplo oficial,
> 1 take curto + encode de prova de 1 frame. `crates/sim`/`crates/cliente` intocados.
> Labels: **[EV]** comando+saída; **[NV]** não verificado.

## Ambiente [EV]

```text
command -v blender/inkscape -> AUSENTES (exit 1)
ffmpeg 8.1.3, ffprobe presentes [EV]
DISPLAY=:0 e WAYLAND_DISPLAY=wayland-1 presentes nesta maquina, mas o spike IMPEDE
janela de proposito (WinitPlugin desabilitado, primary_window: None) [EV por codigo]
```

## Método (adaptação, não cópia cega)

Base: exemplo oficial 0.20.1 `externally_driven_headless_renderer` (registry local
`bevy-0.20.1/examples/app/…`) + `examples/window/screenshot.rs` — APIs conferidas na
fonte local pinada: `Screenshot::image(RenderTarget)`, observer `save_to_disk(path)`
(`bevy_render-0.20.1/src/view/window/screenshot.rs`),
`Image::new_target_texture(…, Rgba8UnormSrgb)`, `RenderAssetUsages::RENDER_WORLD`,
`ExitCondition::DontExit`, `poll(PollType::Wait)` no `RenderDevice`.

Desvios deliberados em relação ao exemplo: render target **1920×1080** (exemplo usa
500×500; o briefing pede custo a 1080p), cena própria (chão circular + boneco de
3 caixas + luz pontual), câmera orbital por `FrameCount`, N=5 frames numerados
(`frame-000.png…frame-004.png`) + cópia `frame.png`, tempo de pump por frame impresso.

## Artefatos

| Artefato | Estado |
|---|---|
| `tools/spike-captura/Cargo.toml` (bevy `=0.20.1`, `["3d"]`, default ligado; `[workspace]` vazio) | PRODUZIDO |
| `tools/spike-captura/src/main.rs` (headless como acima) | PRODUZIDO |
| `tools/spike-captura/frame.png` + `frame-000…004.png` | PENDENTE-DE-EXECUÇÃO |
| `tools/spike-captura/frame.mp4` (ffmpeg, 1 frame) + ffprobe | PENDENTE-DE-EXECUÇÃO |

## Veredito por pergunta do §8 (QA do briefing 006)

- [ ] Janela: N pedidos ⇒ N PNGs contíguos, zero duplicados — [NV] (caminho de janela não executado; este spike só fez headless, por desenho do recorte)
- [ ] Headless: mesma contagem sem janela; log sem erro de GPU/readback — **PENDENTE-DE-EXECUÇÃO**
- [ ] Determinismo take1 = take2 ≥99% (SHA-256) — [NV] (take único curto executado; repetição não feita)
- [ ] Custo ms/frame e disco em 1920×1080@30 extrapolado p/ 30 s — PARCIAL/PENDENTE: ms/frame do pump sai no run; extrapolação p/ 1080p@30 de 30 s = tabela a preencher (900 frames × ms medido)
- [ ] Encode de prova abre sem frame preto inicial/final — PENDENTE (ffprobe do mp4 de 1 frame; "sem frame preto" só vale p/ sequência, ver limitação abaixo)
- [x] Nenhum artefato em `assets/` do pacote; cliente intocado — [EV] por escopo/listagem

Limitações declaradas do recorte: (1) encode de **1 frame** prova só o caminho
PNG→MP4, não a sequência de 300 frames do briefing §3 item 2; (2) determinismo
exige 2º take com hash comparativo — pendência; (3) tempo de pump ≠ tempo total
de parede do processo (inclui init de GPU na primeira sessão de cargo run).

## Comandos (a preencher com saída literal)

```bash
# cargo check / cargo run headless (timeout): PENDENTE
# ffmpeg -y -framerate 1 -i frame.png -c:v libx264 -pix_fmt yuv420p frame.mp4  (plano)
# ffprobe frame.mp4  (plano)
```

## O que falta p/ fechar o 006

1. Run headless com saída literal (ou bloqueio nomeado por camada: Winit/GPU/readback).
2. Sequência ≥300 frames 1080p30 + contagem/hash amostral (briefing §3.2) e 2º take
   p/ determinismo §8.3.
3. Tabela de custo completa (ms/frame captura+readback+disco, GB/take 30 s) e
   comportamento com `--minimizado` do cliente (não tocado aqui).
4. Decisão `EasyScreenshotPlugin`/`screenrecording` (x264 embarcado) × PNG+FFmpeg
   externo — este spike implementa à mão (caminho FFmpeg externo), sem adotar plugin.
