# Evidence - modelos de personagem (136)

**Data**: 2026-12-23 · **Worktree**: `.specify/queue/worktrees/assets-personagens-136` · **Base**: `origin/dev` `1085949`
**Venue**: sessão Wayland/XWayland (`DISPLAY=:0`), janela minimizada; captura interna `--captura --captura-quadro 240`.

## Par antes/depois (mesmo comando, quadro 240)

- Comando (idêntico nas duas): `WAYLAND_DISPLAY= insurgencia-cliente --captura <png> --captura-quadro 240`
- **antes**: `antes.png` - avatar cone+esfera, PNJ cone, súdito esfera.
- **depois**: `depois.png` - avatar/PNJ/súdito com os modelos GLB `personagens/` (rig `RI-HUM-01`, PBR, 16 juntas).
- Limitação visual: no ângulo top-down da câmera o avatar lê como silhueta curta; os marcadores menores leem como humanoides. Ajuste fino de escala/rotação é follow-up.

## Testes e gate [EV]

- `cargo test -p insurgencia-cliente --lib caminho_personagem` → 1 passed.
- `python3 scripts/ci/check_asset_manifest.py` → `PASS (entradas=267 erros=0)` com os GLB regenerados.
- `./verify.sh` nesta worktree → `ALL STAGES OK` (434 tests run: 434 passed, 1 skipped; check 5 s, clippy 4 s, testes 259 s, fmt 1 s).

## Assets

Os 31 GLB regenerados (Blender, PBR) e o `assets/manifest.json` foram copiados do checkout do operador; o original permanece intocado lá.
