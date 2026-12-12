# Converge — 072-hud-base-sem-debug (append-only)

## 2026-12-12 — 1ª entrada (implementação da Opção A)

- Assess completo `hud-base-sem-debug` herdado por cherry-pick (`e476a1c` →
  `50195ff`): `Verdict: go`, Opção A (promoção mínima), appetite medium.
- Cliente: debug nasce recolhido e sincronizado (`DebugAberto(false)` +
  spawn `Hidden` + fundo); painel principal com fundo, largura percentual
  e padding; recursos sem duplicação no texto; sincronia com fonte única
  (`linha_sincronia_hud` pura + `EstadoHudSincronia` recurso com latch de
  falha armado pela subida do gás do jogador local); convertido com forma
  além da cor (escala do súdito, rotação do Nó); interrupção de canalização
  com rótulo textual; fontes primárias ≥18px; hash só com debug aberto.
- Sim/servidor/contratos/exportação/métricas intocados; nenhuma dependência
  nova; `Cargo.lock` intocado.
- Evidência visual: antes/depois + sincronia aberta + escalonada + mapa
  versionados em `docs/evidencias/ciclo-072-hud/`; falha aplicada,
  canalização e 800×600 `[NV]` (frames descartados; nenhuma recaptura após
  a ordem do operador — ver README da evidência).
- R6 (`taskstoissues`) não executável neste alvo (BF-007): registrado no
  `analyze.md`, sem simulação de issue. `T###` rastreados nas tasks e no PR.
- Baseline append-only: entrada de `specs/072-hud-base-sem-debug/converge.md`
  adicionada ao `converge-append-only-baseline.json` (+1).
