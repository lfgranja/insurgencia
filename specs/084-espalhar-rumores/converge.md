# Converge — 084-espalhar-rumores (append-only)

## 2026-12-13 — 1ª entrada (Agitador E: Espalhar Rumores)

- Token `espalhar_rumores` no `sim` (molde `analise_materialista`):
  constantes 30/10m/5m/480t/120t/60t-elite, nível 3, recusa
  `RumoresEmRecarga`; `aplicar_espalhar_rumores` atribui `confuso_ticks`
  (120 comum / 60 elite, campo novo `elite` default false) aos PNJs
  ativos na área; decay junto a marcas/recargas antes de `fase_skills`.
- `fase_ataque_pnjs`: confuso ataca o outro PNJ ativo mais próximo ≤2m
  (dano 8, desempate distância→id) e nunca um jogador — sem PNJ em
  alcance, não causa dano; expirada a confusão, volta ao alvo-jogador.
- Hash canônico cobre `rumores_recarga_ticks`, `confuso_ticks` e `elite`
  ao fim dos registros de jogador/PNJ (goldens mudam de formato, esperado).
- Cliente: tecla `Z` (PNJ ativo mais próximo ≤10m, helper generalizado
  com alcance) + 7º slot `Z Rumores`; geometria vertical com fileira de
  596px de layout. Servidor: diff zero (token pela lista única; contagens
  20/16 atualizadas nos testes).
- Prova: 8 testes novos de integração + regressões (alavancas, bots,
  lib 34); `./verify.sh` ALL STAGES OK (259 testes); capturas headless
  sem janela antes/depois (`Z Rumores 186t` no depois).
- R6 (`taskstoissues`) não executável neste alvo (BF-007): registrado no
  `analyze.md`, sem simulação de issue.
- Baseline append-only: entrada de `specs/084-espalhar-rumores/converge.md`
  adicionada ao `converge-append-only-baseline.json` (+1).
