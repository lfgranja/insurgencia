# Spike 004 — glTF/animation/rig no Bevy 0.20.1 (relatório)

> Briefing: `docs/research/briefings-assets-2026-12-12/004__spike-gltf-animacao-rig.md` (§§3/8).
> Escopo executado por subagente em 12/12/2026: projetos standalone em `tools/spike-gltf/`
> (fora do workspace; `crates/sim` e `crates/cliente` intocados; nada em `assets/` do jogo).
> Labels: **[EV]** = comando+saída nesta máquina; **[NV]** = não verificado.

## Ambiente [EV]

```text
command -v blender   -> (vazio, exit 1) AUSENTE
command -v inkscape  -> (vazio, exit 1) AUSENTE
ffmpeg 8.1.3; ffprobe presente; python3 com PIL 12.3.0 / numpy 2.4.2 / fontTools 4.61.1
cargo 1.99.1 / rustc 1.99.1; DISPLAY=:0 WAYLAND_DISPLAY=wayland-1 (presentes, nao usados p/ janela)
```

Consequência: **sem Blender não há skinning/rig RI-HUM-01 neste spike** — o boneco é
geometria fundida + animação de nós, nunca esqueleto. Veredito de skin fica [NV] (§8).

## Artefatos produzidos

| Artefato | Estado |
|---|---|
| `tools/spike-gltf/Cargo.toml` (bevy `=0.20.1`, features `["3d"]`, default-features ligado — decisão documentada no arquivo; `[workspace]` vazio p/ isolamento) | PRODUZIDO |
| `tools/spike-gltf/src/main.rs` (headless: SubApps+pump+poll, `WorldAssetRoot(Scene(0))`, `AnimationGraph::from_clip(Animation(0))`, observer `WorldInstanceReady`) | PRODUZIDO |
| `tools/spike-gltf/gen_boneco.py` + `boneco-teste.glb` (12.320 bytes, sha256 `ed10bf90…`) | PRODUZIDO |
| `tools/spike-gltf/assets/boneco-teste.glb` (cópia p/ raiz de assets do AssetServer; mesmo sha256) | PRODUZIDO |
| `tools/spike-gltf/validator-report.json` | PRODUZIDO (ver abaixo) |

### Geração do GLB [EV]

```bash
python3 -m pip install --user trimesh pygltflib
# -> Successfully installed trimesh-5.2.4 pygltflib-1.16.5 (+deps) [EV]
python3 tools/spike-gltf/gen_boneco.py boneco-teste.glb
# trimesh GLB base: 10052 bytes; nodes ['corpo','cabeca','braco']
# wrote boneco-teste.glb: 12320 bytes, animations=['idle_teste','walk_teste','hit_teste']
```

Geometria: caixa (corpo, 12 tris) + icosfera subdiv.2 (cabeça, 320 tris) + cilindro
10 seções (braço, 40 tris) = **372 tris** (teto GDD §14.1 ≤10k: folga ampla).
As 3 animações são canais de **nó** (rotação/translação, in-place, sem root motion)
injetados por reescrita manual dos chunks GLB no próprio script — trimesh não exporta
animação. **Nenhum skin/JOINTS/WEIGHTS**: deformação esquelética [NV].

### Validação Khronos [EV]

Download oficial (release `2.0.0-dev.3.10`, linux64) via `curl` de
`github.com/KhronosGroup/glTF-Validator/releases/download/2.0.0-dev.3.10/…tar.xz`
(2,0 MB). Observação: `releases/latest` da API retorna 404 (última release é
prerelease); a listagem `releases?per_page=5` foi usada.

```bash
/tmp/opencode/validator/gltf_validator boneco-teste.glb -o > validator-report.json
# Errors: 0, Warnings: 0, Infos: 0, Hints: 9  /  exit 0  [EV]
# os 9 hints: BUFFER_VIEW_TARGET_MISSING (sem severity de erro)
```

## Matriz de extensões (§4/§8) — verificado por CÓDIGO (fonte pinada), não por execução

Fonte: `bevy_gltf-0.20.1/src/lib.rs` no registry local (mesmo conteúdo de
https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/ , seção *Supported KHR Extensions*).

| Extensão | 0.20.1 (fonte) | Reproduzido em runtime neste spike? |
|---|---|---|
| `KHR_draco_mesh_compression` | ❌ | [NV] — nenhum GLB Draco gerado/executado |
| `EXT_meshopt_compression` | ❌ | [NV] |
| `KHR_mesh_quantization` | ❌ | [NV] |
| `KHR_texture_basisu` | ❌* (KTX2 sim; sintaxe da extensão não — issue #19104) | [NV] |
| `EXT_texture_webp` | ❌* idem | [NV] |
| `EXT_mesh_gpu_instancing` | ❌ | [NV] |
| `KHR_materials_variants` | ❌ | [NV] |
| `KHR_texture_transform` | ✅** só em `base_color_texture` (issue #15310) | [NV] |

Conclusão da matriz: as consequências do briefing §4 estão **confirmadas na fonte
pinada** (código), mas o critério §8 "cada extensão ❌ reproduzida/rejeitada" NÃO foi
executado — fica [NV] com o artefato de teste negativo como pendência (ver abaixo).

## Veredito por pergunta do §8 (QA do briefing 004)

- [ ] GLB carrega via `GltfAssetLabel::Scene(0)` e `::Animation(i)` no pin — **PENDENTE-DE-EXECUÇÃO** (preencher após cargo check/run)
- [ ] `idle→walk` com blend visível, sem salto de raiz — [NV] (headless sem captura visual; clipes são de nó, não esqueléticos)
- [ ] Evento de `hit_teste` no frame de contato — [NV] (sem `AnimationEvent` de dentro do GLB; API de evento só por código, não provada aqui)
- [ ] Cada extensão ❌ reproduzida/rejeitada — PARCIAL: tabela confirmada na fonte pinada; rejeição em runtime [NV]
- [x] glTF-Validator exit 0 + relatório arquivado **[EV]** (`tools/spike-gltf/validator-report.json`, 0 erros)
- [ ] Tris medidos ≤ tetos; tempo de carga registrado — tris [EV] 372 (§acima); tempo de carga = saída do run (preencher)
- [x] Nenhum arquivo do spike em `assets/` do pacote — verificado por listagem (`tools/` é o único local; `crates/cliente/assets` intocado)

## Comandos executados (síntese; saídas literais nas seções)

```bash
command -v blender; command -v inkscape; ffmpeg -version | head -1
python3 -m pip install --user trimesh pygltflib
python3 tools/spike-gltf/gen_boneco.py boneco-teste.glb
curl -sL <release Khronos 2.0.0-dev.3.10 linux64> -o validator.tar.xz
gltf_validator boneco-teste.glb -o > tools/spike-gltf/validator-report.json
# cargo check / cargo run headless: PENDENTE (preencher)
```

## O que falta p/ fechar o 004

1. Saída literal do `cargo check` + run headless (veredito Scene/Animation/Player).
2. Skinning real (≥15 ossos) e evento de animação no contato: exige Blender (ausente)
   ou GLB skinned sintético manual — decisão do orquestrador; bloqueia 030–035 só no
   trecho esquelético, não na carga de cena/clipe.
3. Teste negativo runtime das extensões ❌ (GLB com Draco/meshopt) e medição de
   carga a frio/FPS com 10+40 entidades (briefing §5.6) — não executados aqui.

## Incidente de ambiente registrado [EV]

Primeira tentativa de `cargo check` com `CARGO_TARGET_DIR=/tmp/opencode/spike-target`
falhou com `No space left on device` porque `/tmp` é tmpfs de 4 GB (100% cheio).
Target movido p/ `~/.cache/insurgencia-spikes-target` (disco real) com
`CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0`; a reprodução nos relatórios usa esse
target. Nenhum artefato do jogo depende desse caminho.
