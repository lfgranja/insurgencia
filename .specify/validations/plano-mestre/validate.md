# Validate (R4) — plano-mestre

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.
Ressalvas: adaptações declaradas (sem revelação de layout; redução de dano
de PNJ global pelo maior acúmulo, sem associação PNJ↔ilha), a cena 3D não
composta nas capturas e a fileira de 15 slots seguir cortada abaixo de
640px (limitação herdada).

## Conferência contra a spec (FR-094-1..5)

- FR-094-1: token `plano_mestre` (27→28), destino no Nó a ≤25 m, 40 de
  Fôlego em metades, recarga 2700t, nível 6, silêncio bloqueia,
  `PlanoEmRecarga`/`AcaoBloqueada` (morto) `[EV]`.
- FR-094-2: canalização de 90 ticks, cancelamentos por mover/dano/
  silêncio/convertido/alcance, sem devolução da metade `[EV]`.
- FR-094-3: completion debita a segunda metade, satura em 3 acúmulos e
  sinaliza; dano de PNJ efetivo reduzido `[EV]`.
- FR-094-4: `Digit5`, 15º slot, `TOTAL_SLOTS_HUD` como fonte única,
  fileira 792/1268, fonte 11px, rótulo do feed `[EV]` (lib + captura).
- FR-094-5: recarga/plano no jogador e `enfraquecimento` no Nó no hash,
  isolados por mutação `[EV]`; contagens 28/21 `[EV]`.

## Gates desta rodada

- `./verify.sh`: **ALL STAGES OK** (check, clippy `-D warnings`,
  nextest 305 testes, fmt) `[EV local, worktree do ciclo]`.
- 5/5 gates Python PASS com baseline de converge atualizado `[EV]`.
- Captura headless versionada em `docs/evidencias/ciclo-094-plano/` `[EV]`.
- CI remoto no head exato do PR é a perna (i) da tríade de merge.
