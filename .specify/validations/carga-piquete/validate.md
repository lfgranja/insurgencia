# Validate (R4) — carga-piquete

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.
Ressalvas são as adaptações declaradas da spec (instantânea, só
jogadores, sem colisão) e a cena 3D não composta nas capturas.

## Conferência contra a spec (FR-087-1..5)

- FR-087-1: token `carga_piquete` (21→22), custo 25, destino ≤6 m e
  ≠origem, recarga 360t, nível 3, silêncio bloqueia, recusas tipadas +
  `CargaEmRecarga`; NaN recusa `[EV]` (testes de guardas).
- FR-087-2: conjurador ao destino; jogadores a ≤1,5 m do segmento
  (fronteira inclusiva testada) empurrados 2 m no vetor com lentidão
  atribuída; fora do corredor e atrás da origem intactos `[EV]`.
- FR-087-3: `mover` sob lentidão recusa acima de LIMITE×0,85 com
  `MovimentoForaDoLimite`, aceita abaixo, e volta ao limite cheio ao
  expirar (60 ticks) `[EV]` (teste dedicado).
- FR-087-4: tecla X com destino = posição + direção pressionada
  normalizada ×6 m (helper puro testado), slot `X Carga` com fração
  de recarga e rótulo do feed próprios `[EV]` (lib + captura).
- FR-087-5: `carga_recarga_ticks`/`lentidao_ticks` no hash ao fim do
  registro (isolados por restauração no teste de hash); servidor sem
  diff em produção, contagens 22/18 `[EV]`.

## Gates desta rodada

- `./verify.sh`: **ALL STAGES OK** (check, clippy `-D warnings`,
  nextest 274 testes, fmt) `[EV local, worktree do ciclo]`.
- Capturas headless antes/depois em
  `docs/evidencias/ciclo-087-carga/` `[EV]` (venue no README).
- CI remoto no head exato do PR é a perna (i) da tríade de merge —
  verde local não a substitui.
