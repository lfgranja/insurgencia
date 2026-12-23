# Evidence - modelos de personagem (136)

**Data**: 2026-12-23 · **Worktree**: `.specify/queue/worktrees/assets-personagens-136` · **Base**: `origin/dev` `4ef90c6` (merge do #299)

**Venue**: sessão Wayland/XWayland (`DISPLAY=:0`); a janela abre minimizada e sem foco por padrão desde a spec 137 (`JANELA minimizada=true focada=false`); captura interna `--captura --captura-quadro 240`.

## Par antes/depois (mesmo comando, quadro 240)

- Comando idêntico nas duas: `WAYLAND_DISPLAY= insurgencia-cliente --captura <png> --captura-quadro 240`
- `antes.png`: código de `origin/dev` (avatar cone+esfera, PNJ cone, súdito esfera).
- `depois.png`: branch 136 (avatar/PNJ/súdito com os GLB regenerados, rig `RI-HUM-01` com PBR).
- Limitação visual: no ângulo top-down o avatar lê como silhueta curta; as 3 animações dos GLB não são reproduzidas (follow-up). Ajuste de escala é follow-up.

## Testes e gate [EV]

```text
verify.sh: stage 1/4 — cargo check
verify.sh: stage 1 ok (5s)
verify.sh: stage 2/4 — cargo clippy
verify.sh: stage 2 ok (1s)
verify.sh: stage 3/4 — cargo nextest run --workspace
verify.sh: stage 3 ok (237s)
verify.sh: stage 4/4 — cargo fmt --all -- --check
verify.sh: stage 4 ok (1s)
verify.sh: ALL STAGES OK
Summary [ 217.602s] 435 tests run: 435 passed (2 slow), 1 skipped
```

- `cargo test -p insurgencia-cliente --lib caminho_personagem` → 1 passed.
- `python3 scripts/ci/check_asset_manifest.py` → `PASS (entradas=267 erros=0)`.
- `./verify.sh` → `ALL STAGES OK` (435 passed, 1 skipped) em 2026-12-23.
- Gates Python na árvore: 6/6 PASS após registrar o `converge.md` da 136 no baseline (109 entradas, sem afrouxar o ratchet).

## Assets

Os 31 GLB regenerados (Blender, PBR) e o `assets/manifest.json` foram copiados do checkout do operador sem tocá-lo: lá seguem como mudanças não commitadas dele, byte a byte iguais às versionadas aqui (32/32 sha256). Os geradores (`tools/originals/gen_rig_hum01.py` modificado e `gen_props_p0_p1.py` não versionado) são trabalho não commitado do operador e não foram absorvidos por este PR: a reprodução dos GLB fica limitada até que eles sejam versionados.
