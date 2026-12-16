# Validate (R4) — ferramentas-agricolas

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.
Ressalvas: adaptações declaradas da spec (−15% da Enxada em jogador,
cadência como "velocidade" de PNJ, Delta por proximidade a Ponto de
Coleta, sem bloqueio por silêncio), a cena 3D não composta nas
capturas e a limitação de 640px da fileira de 10 slots.

## Conferência contra a spec (FR-088-1..6)

- FR-088-1: token `ferramentas_agricolas` (22→23), custo 10, sem
  destino (5ª exceção), recarga 90t, nível 2, não bloqueada por
  silêncio, recusas `FerramentasEmRecarga`/`FolegoInsuficiente` `[EV]`
  (testes de guardas).
- FR-088-2: alternância None→Enxada→Familiaridade→Enxada com sinal
  sufixado e postura preservada em comando recusado `[EV]`.
- FR-088-3: Enxada aplica 60 ticks de lentidão em jogador (via
  `atacar_forte`) e em PNJ (via `atacar_pnj`), com cadência 4/5 e
  retorno a 1/tick após expirar `[EV]`; sem postura, sem lentidão `[EV]`.
- FR-088-4: Familiaridade no Delta: limite ×1,25 e fator 0,865 sob
  lentidão, fronteira de 15 m inclusa, fora do Delta sem bônus `[EV]`;
  âncoras independentes das constantes no teste.
- FR-088-5: tecla `O` (única livre), 10º slot com postura dinâmica,
  fileira 848px, rótulo do feed com sufixo `[EV]` (lib + captura).
- FR-088-6: `postura`/`ferramentas_recarga_ticks`/`lentidao` de PNJ no
  hash, isolados por restauração no teste de hash `[EV]`; servidor sem
  diff em produção, contagens 23/18 `[EV]`.

## Gates desta rodada

- `./verify.sh`: **ALL STAGES OK** (check, clippy `-D warnings`,
  nextest 281 testes, fmt) `[EV local, worktree do ciclo]`.
- 5/5 gates Python PASS, incluindo baseline de converge atualizado `[EV]`.
- Capturas headless antes/depois em `docs/evidencias/ciclo-088-ferramentas/`
  `[EV]` (venue no README; 640px documentado como limitação).
- CI remoto no head exato do PR é a perna (i) da tríade de merge —
  verde local não a substitui.
