# Validate (R4) — a-revolta

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.
Ressalvas: adaptações declaradas (paramilitares estáticos sem "seguir",
não alvo de ataque, sem velocidade de ataque), a cena 3D não composta nas
capturas (sem marcador dos paramilitares no alvo de UI) e a fileira de 14
slots seguir cortada abaixo de 640px (limitação herdada).

## Conferência contra a spec (FR-093-1..6)

- FR-093-1: token `a_revolta` (26→27), sem destino (7ª exceção), 45
  Fôlego + 20 Suprimentos, recarga 3300t, nível 6, silêncio bloqueia,
  recusa `RevoltaEmRecarga` `[EV]`.
- FR-093-2: 3 paramilitares invocados com 200 PV, equipe do dono, 12 s de
  duração e remoção ao expirar `[EV]`.
- FR-093-3: paramilitar ataca o jogador inimigo mais próximo a ≤2 m na
  cadência de PNJ, sem ferir aliados `[EV]`.
- FR-093-4: `Digit4`, 14º slot, fileira 1184/796 recalibrada, fonte
  compacta 12px, rótulo do feed `[EV]` (lib).
- FR-093-5: recarga e paramilitares no hash, isolados por mutação `[EV]`;
  servidor sem diff em produção, contagens 27/20 `[EV]`.

## Gates desta rodada

- `./verify.sh`: **ALL STAGES OK** (check, clippy `-D warnings`,
  nextest 300 testes, fmt) `[EV local, worktree do ciclo]`.
- 5/5 gates Python PASS com baseline de converge atualizado `[EV]`.
- CI remoto no head exato do PR é a perna (i) da tríade de merge.
