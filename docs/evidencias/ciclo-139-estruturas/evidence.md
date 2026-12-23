# Evidence - estruturas 3D por estado (139)

**Data**: 2026-12-23 · **Worktree**: `.specify/queue/worktrees/b1-139` · **Base**: `origin/dev` `60c7002`
**Venue**: sessão Wayland/XWayland (`DISPLAY=:0`), janela minimizada e sem foco (`JANELA minimizada=true focada=false`); captura interna `--captura --captura-quadro 240`.

## Gate [EV]

- `./verify.sh` na branch: `ALL STAGES OK` (437 tests run: 437 passed, 1 skipped).
- `cargo test -p insurgencia-cliente --lib modelo_estrutura` → 1 passed.
- `cargo clippy -p insurgencia-cliente --all-targets -- -D warnings` → No issues found.

## Prova visual [EV, cenário descartável]

- Captura `estruturas-visiveis.png`: mesma cena com estruturas injetadas de vida longa (`ticks_restantes = 100_000`) via harness descartável, no precedente dos ciclos 073-094 (o harness não é versionado; o PNG resultante é).
- **Correção da ACR (2026-12-23)**: a medição do PNG mostra apenas as **bases** dos marcadores (dois discos de ~19×15 px, material de `spawnear_modelo`), mais um elemento de HUD herdado. **Nenhum modelo GLB foi observado** - o `WorldAssetRoot` de uma cena instanciada em runtime não aparece, embora a base filha apareça.
- **Causa da ausência anterior**: a barreira dura `TICKS_DURACAO_BARREIRA = 360` ticks e a captura no quadro 240 chega a ~390 ticks de simulação (inferido, não medido), então ela expirava antes do screenshot. Isso explica a primeira ausência, mas **não** a ausência do modelo com vida longa: mesmo viva, só a base renderiza.
- **Conclusão**: há um bloqueio real de render de cenas instanciadas em runtime; a 139 não é mesclável até resolvê-lo.

## Limitações

- Captura com cenário descartável, não gameplay humano; o par "antes/depois" versionado (`antes.png`/`depois.png`) não contém estruturas por não haver gameplay com construção no boot.
- `AlwaysOnBottom`/foco: herdado da spec 137, inalterado.
- `sim`, rede e hash intocados.

## Correção (2026-12-23) - escala dos props

- A ausência visual era escala: `escala_modelo` divide por `PIXELS_POR_METRO`, mas a cena do prop não passa por skinning; 1 unidade do GLB = 1 unidade do mundo. Novo `escala_prop(altura_px, altura_modelo) = altura_px / altura_modelo`.
- `depois.png` re-capturado no head da correção: os 3 Nós, as 3 alavancas e o ponto de coleta aparecem na cena (diff de 6.299 px contra a base, 22 tiles).
- A captura `estruturas-visiveis.png` (só bases) fica como registro do estado pré-correção.
