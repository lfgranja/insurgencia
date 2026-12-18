# Validate (R4) — rotas-comerciais

**Estado: aprovado.** Aprovado para `release.md` e PR.

## Conferência contra a spec (FR-099-1..8)

- FR-099-1: token no registro (32), nível 2, bloqueio por silêncio e destino obrigatório `[EV]` (whitelist/contagem em `sim`/`servidor`; recusa por silêncio e cancelamento da canalização no teste `rotas_silenciado_e_recusado_e_cancela_canalizacao`).
- FR-099-2: recusas exatas `FolegoInsuficiente`, `DestinoInvalido` (fora de 12 m, mesmo ponto, sem destino) e `AcaoBloqueada` (recarga, silêncio, partida encerrada) `[EV]`; alcance inclusivo em 12 m exato `[EV]`.
- FR-099-3: débito de 35 de Fôlego e recarga de 750 ticks no início; 60 ticks de canalização; cancelamento por dano (`aplicar_dano_a_jogador`) e por `mover`, sem devolução `[EV]`.
- FR-099-4: rota criada com dono, equipe, início (posição na conclusão), fim (destino), 600 ticks e 0 travessias `[EV]`.
- FR-099-5: travessia aliada credita 10 de Ouro; limite de 8; inimigo não credita `[EV]`.
- FR-099-6: expiração após a duração `[EV]`.
- FR-099-7: o hash muda para cada campo do jogador (`rota_ticks`, `rota_destino`, `rota_recarga_ticks`) e da rota (`ticks_restantes`, `travessias`) `[EV]`.
- FR-099-8: uma ativação por jogador por tick (`BTreeSet`, padrão das demais ações) `[EV]` por inspeção + teste de criação única.

## Gates desta rodada

- `./verify.sh` na worktree: `ALL STAGES OK` (341/341 testes) `[EV]` 2026-12-18.
- 6 gates Python: PASS (94 specs, 0 gaps; DAG 94/910/341/0; IDs 0 duplicados; converge 73 baselined; hub-docs 0/0; assets 267/0) `[EV]` 2026-12-18.
- CI remoto no head exato do PR é a perna (i) da tríade de merge.

## Observações

- O baseline `converge-append-only` ganhou a entrada do novo `converge.md` (mecanismo previsto do ratchet, não afrouxamento).
- Cliente sem tecla/HUD: declarado, como em 096/097.
