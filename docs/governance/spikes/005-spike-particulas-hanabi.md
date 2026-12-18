# Spike 005 — partículas `bevy_hanabi` × CPU no Bevy 0.20.1 (relatório)

> Briefing: `docs/research/briefings-assets-2026-12-12/005__spike-particulas-hanabi.md` (§§3/8).
> Escopo executado por subagente em 12/12/2026: projeto standalone `tools/spike-hanabi/`
> (fora do workspace). **Hanabi NÃO foi adicionado ao Cargo do jogo.** `crates/sim`/
> `crates/cliente` intocados. Labels: **[EV]** comando+saída; **[NV]** não verificado.

## Ambiente [EV]

```text
command -v blender -> (vazio, exit 1) AUSENTE; command -v inkscape -> AUSENTE
ffmpeg 8.1.3 / ffprobe presentes; PIL 12.3.0, numpy 2.4.2, fontTools 4.61.1
cargo/rustc 1.99.1; cliente do jogo: bevy = "=0.20.1" features ["3d","ui"] (crates/cliente/Cargo.toml:8)
```

## Fonte primária (pesquisa) [EV]

- crates.io API `GET /crates/bevy_hanabi/0.20.0`:
  `"license": "MIT OR Apache-2.0"`, `"num": "0.20.0"`,
  `"updated_at": "2026-11-01T18:51:27Z"`, `rust_version: 1.97.1`, não-yanked.
- GitHub `djeedai/bevy_hanabi` tag `v0.20.0` `Cargo.toml` (raw):
  `license = "MIT OR Apache-2.0"`, dependências incluindo `anyhow = "1.0"`,
  `wgpu = "30"`, `bevy = "0.20"` com `default-features = false`; features
  `default = ["2d","3d","gpu_tests"]`. **Atrito `anyhow` confirmado na fonte** —
  conflita com a convenção do repo (erros tipados `thiserror`); adotar a crate
  exigiria exceção consciente (decisão do orquestrador/SWE, não deste spike).
- Formato de asset: fonte `src/plugin.rs:227` registra `EffectAssetLoader`;
  `src/asset.rs:1126-1127` `extensions() -> &["effect"]`, erro de RON tipado
  (`EffectAssetLoaderError::Ron`) → **`.effect` é RON, confirmado na fonte [EV]**.
- Exemplo-base: `examples/demo/billboard.rs` + `examples/effects/billboard/billboard.effect`
  da tag v0.20.0 (tarball oficial do GitHub baixado via curl, 20,6 MB).

## Artefatos produzidos

| Artefato | Estado |
|---|---|
| `tools/spike-hanabi/Cargo.toml` (`bevy = "=0.20.1"`, `bevy_hanabi = "=0.20.0"` features `["3d"]`; `[workspace]` vazio) | PRODUZIDO |
| `tools/spike-hanabi/src/main.rs` (EffectAsset de aerossol em código: billboards `FaceCameraPosition`, vida 3 s, rate 32/s, capacidade 512, baixo y=0,15 raio 2 m, `ParticleTextureModifier`+`OrientModifier`+`SizeOverLifetimeModifier`, `AlphaMode::Mask` animado; spawna código + `.effect`) | PRODUZIDO |
| `tools/spike-hanabi/assets/gas-aerossol.effect` (RON derivado do `billboard.effect` oficial com **4 literais alterados**: nome, capacity 32768→512, spawner 64→32, lifetime 5.0→3.0; demais bytes idênticos — conferido com `cmp` após as mesmas 4 substituições) | PRODUZIDO |
| `tools/spike-hanabi/assets/gas-aerossol.params.json` (parâmetros legíveis do mesmo efeito) | PRODUZIDO |
| `tools/spike-hanabi/assets/radial.png` (64×64, gradiente radial branco→transparente via PIL, original descartável) | PRODUZIDO |

Nota de honestidade: como o formato **confirmou** na fonte, o `.effect` é o
entregável; o JSON é redundância legível, não substituto. O carregamento em
runtime do `.effect` **não foi executado** neste spike (o `main.rs` o carrega,
mas nenhum run com janela/GPU foi feito p/ o 005) → [NV] runtime do asset.

## Veredito por pergunta do §8 (QA do briefing 005)

- [ ] `cargo check` contra `bevy = "=0.20.1"` com `bevy_hanabi 0.20` — **PENDENTE-DE-EXECUÇÃO** (preencher com saída literal)
- [ ] Burst de poeira: tempo de CPU do frame GPU×CPU — [NV] (não medido; nenhum emissor CPU de folhas foi montado neste recorte)
- [ ] Aerossol de gás 3 s legível a ~8 m em captura — [NV] (efeito definido em código/asset; sem screenshot executado)
- [ ] 60 folhas CPU pousando sem atravessar o chão — [NV] (emissor CPU fora do recorte executado)
- [ ] Sem queda < piso GDD §14.1 em 10 min de carga — [NV] (não executado)
- [x] Atrito `anyhow` registrado com evidência — **[EV]** `anyhow = "1.0"` no `Cargo.toml` upstream v0.20.0 lido da fonte; decisão (exceção × não adotar) é do orquestrador
- [ ] Tabela final por efeito (GPU/CPU/híbrido) — PARCIAL: só o aerossol (GPU/hanabi) tem protótipo compilável definido; poeira/folhas/faíscas [NV]. Sem meio-termo escondido: os demais efeitos continuam **indecididos**.

## O que falta p/ fechar o 005

1. Saída literal do `cargo check` (passa/reprova binário contra o pin exato).
2. Run visual do aerossol (janela ou headless de captura do 006 acoplado) +
   screenshot a ~8 m; medição de frame CPU GPU×CPU.
3. Emissor CPU `Mesh3d` de folhas (33–60) com pouso — não montado aqui; sem ele
   a tabela GPU×CPU do briefing §8 fica incompleta por construção.
4. Decisão sobre `anyhow` transitivo e sobre o build falho do docs.rs 0.20.0
   (registrado no briefing §4 como [EV docs.rs]; aqui a API foi lida da fonte).

## Comandos executados (síntese)

```bash
curl -s -A spike-research https://crates.io/api/v1/crates/bevy_hanabi/0.20.0
curl -s https://raw.githubusercontent.com/djeedai/bevy_hanabi/main/Cargo.toml
curl -sL https://github.com/djeedai/bevy_hanabi/archive/refs/tags/v0.20.0.tar.gz
# derivados: gas-aerossol.effect (4 literais), radial.png (PIL)
# cargo check: PENDENTE (preencher)
```
