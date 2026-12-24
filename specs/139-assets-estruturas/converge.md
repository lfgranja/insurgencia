# Converge (139) - append-only

- FR-139-001 → `modelo_barreira`/`modelo_ponte` + teste `modelo_estrutura_muda_com_o_pv` (verde).
- FR-139-002 → `EstadoModelo` + respawn em `sincronizar_marcadores_dinamicos`; spawn confirmado por log: `DEBUG spawn barreira 99 em Vec3(200.0, 29.0, -0.0)`.
- FR-139-003 → posição/visibilidade/despawn preservados por construção; não verificado visualmente.
- FR-139-004 → diff sem `sim`/`rede`.
- FR-139-005 → **NÃO CUMPRIDO**: a cena inicial não tem barreira/ponte, e as tentativas de injeção temporária (barreira grande, até 300 px; cubo vermelho de 50 px no mesmo sistema) **não apareceram na captura**. Evidência visual `[NV]`; hipótese de problema pré-existente no render de marcadores dinâmicos, a investigar em ciclo próprio.
- Ciclo **preservado** (`preserved-unmerged`): não mergeado por falta de prova visual; branch `feature/139-assets-estruturas` empurrada. Gate local: `ALL STAGES OK` (437 passed, 1 skipped).
- Retomada (2026-12-23): B1 investigado - a estrutura injetada de vida longa aparece no quadro 240 (`estruturas-visiveis.png`); a ausência anterior era expiração por ticks (360 < ~390), não bug de render. FR-139-005 cumprido com cenário descartável documentado; ciclo volta a ativo para PR.
- Correção da ACR (2026-12-23): o PNG `estruturas-visiveis.png` mostra só as bases dos marcadores (discos de ~19×15 px), não os modelos GLB; `WorldAssetRoot` instanciado em runtime não rende. A conclusão anterior ("não é bug de render") está refutada. PR #309 fechado, branch preserved-unmerged.
- Correção (2026-12-23): a escala dos props era 100× pequena (`escala_modelo` divide por `PIXELS_POR_METRO`; sem skinning não há fator oculto). Novo `escala_prop` e re-captura real: props visíveis. FR-139-005 cumprido com captura real.
- Correção da ACR rodada 1 (2026-12-23): `estruturas-corrigidas.png` captura barricada (65×35 px) e ponte (48×29 px) renderizando os GLB com `escala_prop`; constantes de altura alinhadas à bbox (barricada 2,03 m, ponte 1,77 m); teste de saturação pv<0/>máx; FR-139-005 provado por `estruturas-corrigidas.png`.
