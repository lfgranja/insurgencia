# Validate (R4) — boicote-geral

**Estado: aprovado.** Aprovado para `release.md` e PR.

## Conferência contra a spec (FR-101-1..8)

- FR-101-1: token no registro (33), nível 6, bloqueio por silêncio e destino obrigatório `[EV]` (whitelist e tripwires em `sim`/`servidor`).
- FR-101-2: recusas exatas `FolegoInsuficiente`, `DestinoInvalido` (fora do Delta, sem destino) e `AcaoBloqueada` (recarga, silêncio, nível, partida encerrada) `[EV]`.
- FR-101-3: 45 de Fôlego e recarga de 3600 no início; 45 ticks de canalização; cancelamento por dano e por `mover` sem devolução `[EV]`.
- FR-101-4: janela de 300 ticks e equipe do conjurador; `revelado_ticks = 150` `[EV]`.
- FR-101-5: monopólio inimigo sem crédito (aliado rendendo), rota inimiga fechada (aliada creditando), coleta de coletor inimigo congelada `[EV]`.
- FR-101-6: fontes retomam ao fim da janela sem perda de progresso `[EV]`.
- FR-101-7: hash sensível aos campos do jogador e à janela do mundo `[EV]`.
- FR-101-8: uma ativação por jogador por tick `[EV]`.

## Gates desta rodada

- `./verify.sh` na worktree: `ALL STAGES OK` `[EV]` 2026-12-19.
- 6 gates Python: PASS `[EV]` 2026-12-19.
