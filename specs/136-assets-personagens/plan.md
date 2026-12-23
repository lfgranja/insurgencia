# Plan (136)

**Base**: `origin/dev` `1085949` · **Worktree**: `.specify/queue/worktrees/assets-personagens-136`

## Abordagem

1. Helpers puros na lib do cliente (`caminho_personagem`, `MODELO_PNJ`, `MODELO_SUDITO`) com testes inline.
2. No `main.rs`: constante de altura do rig (1,85 m), `escala_modelo(altura_px)` e o helper `spawnear_modelo` (raiz sincronizada + cena GLB filha + base colorida).
3. Trocar as primitivas do avatar, PNJ (estático e dinâmico) e súdito por `spawnear_modelo`/`WorldAssetRoot`; mover a criação do avatar para depois da semeadura do `Mundo`, para ler a `Funcao`.
4. Evidência: `cargo nextest -p insurgencia-cliente --lib`, `./verify.sh`, captura real `--captura`.

## Arquivos

- `crates/cliente/src/lib.rs` (+~30 linhas, 1 teste)
- `crates/cliente/src/main.rs` (+~80/-~40 linhas)
- `assets/modulos/insurgencia-vanilla/{personagens,mapas}/*.glb` + `assets/manifest.json` (31 GLB regenerados com PBR e o manifesto re-hashado)
- `specs/136-assets-personagens/`, `.specify/assessments/assets-personagens/`, `.specify/validations/assets-personagens/`, `.specify/releases/assets-personagens/`
- `docs/evidencias/ciclo-136-assets/`, `docs/media/ciclo-136-assets/`

## Riscos

- Escala do rig: validada pela captura.
- Material do corpo: os GLB regenerados já têm PBR; override deixa de ser follow-up.
- `despawn` de raiz com filhos: a Bevy 0.20 remove descendentes pela hierarquia.

## Rollback

Reverter o commit; nenhum estado persistido, migração ou contrato muda.
