# Assessment - modelos 3D em bind pose (T-pose)

- **Slug**: animacao-idle-modelos
- **Data**: 2026-12-23
- **Veredito**: valid (verificado em código)
- **Severidade**: medium - apresentação; não afeta regras
- **Paths afetados**: `crates/cliente/src/main.rs`

## Comportamento observado

Os GLB de personagem têm 3 animações (`hit_teste`, `idle_teste`, `walk_teste`) e o loader da Bevy 0.20 insere `AnimationPlayer` + `AnimationTarget` nas cenas
(`bevy_gltf-0.20.1/src/loader/mod.rs:1105-1110`), mas o cliente nunca reproduz um clipe: os modelos aparecem em bind pose (T-pose). No ângulo top-down isso lê como um blob, como se vê na captura do PR #300.

## Comportamento esperado

Cada modelo de personagem deve tocar `idle_teste` em loop ao ser spawnado, exibindo a pose de repouso em vez da T-pose.

## Comportamento preservado

- `sim`, rede, hash, posições, escalas, sincronização dos marcadores e captura.
- Nenhum clipe além do idle (`walk_teste`/`hit_teste` ficam para ciclos futuros).

## Reprodução

`insurgencia-cliente --captura <png> --captura-quadro 240` e observar os personagens em T-pose.

## Evidência

- `bevy_gltf-0.20.1/src/loader/mod.rs:1105-1110`: insere `AnimationPlayer::default()` na raiz de animação da cena.
- Os 7 GLB de `personagens/` têm `animations: [hit_teste, idle_teste, walk_teste]` (idle = índice 1, `#Animation1`).
- Capturas versionadas do ciclo 136 em `docs/evidencias/ciclo-136-assets/`.
