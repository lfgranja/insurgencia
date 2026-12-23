# Evidence - props do mundo (138)

**Data**: 2026-12-23 · **Worktree**: `.specify/queue/worktrees/assets-mundo-138` · **Base**: `origin/dev` `ef4f210`
**Venue**: sessão Wayland/XWayland (`DISPLAY=:0`), janela minimizada e sem foco (`JANELA minimizada=true focada=false`); captura interna `--captura --captura-quadro 240`.

## Par antes/depois (mesmo comando, quadro 240)

- Comando idêntico nas duas: `WAYLAND_DISPLAY= insurgencia-cliente --captura <png> --captura-quadro 240`
- `antes.png`: `origin/dev` (nó cone, alavanca haste+pomo, ponto cilindro).
- `depois.png`: branch 138 (`WorldAssetRoot` de `no_controle_central`, `alavanca_base` e `ponto_coleta_caixote`, com base colorida).
- Diff de pixels (PIL `ImageChops.difference`, luminância, limiar > 24, tiles de 40 px): 25 tiles, 2656 px (0,288% da tela), bbox `(326,90)-(1137,572)` - os props mudam na cena.

## Testes e gate [EV]

```text
cargo test -p insurgencia-cliente --lib modelo_mundo -> 1 passed
cargo clippy -p insurgencia-cliente --all-targets -- -D warnings -> No issues found
verify.sh: stage 1/4 — cargo check
verify.sh: stage 1 ok (10s)
verify.sh: stage 2/4 — cargo clippy
verify.sh: stage 2 ok (7s)
verify.sh: stage 3/4 — cargo nextest run --workspace
verify.sh: stage 3 ok (247s)
verify.sh: stage 4/4 — cargo fmt --all -- --check
verify.sh: stage 4 ok (3s)
verify.sh: ALL STAGES OK
Summary [ 224.294s] 436 tests run: 436 passed (2 slow), 1 skipped
```

## Limitações

- Os props têm materiais PBR próprios (sem texturas); a base colorida continua marcando time/estado.
- Estruturas com estado (`Barreira`/`Ponte`) permanecem primitivas: próxima fatia.
- `sim`, rede e hash intocados.
