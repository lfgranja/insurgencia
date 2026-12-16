# Validate (R4) — linha-defesa

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.
Ressalvas: adaptações declaradas da spec (lado protegido por convenção,
raio de 8 m `[HIPÓTESE]`, bloqueio por interseção de segmento, sem
colisão 3D/projéteis, sem sobreposição de Desafio de Ilha), a cena 3D não
composta nas capturas (marcador da linha) e a limitação de corte
horizontal da fileira em janelas estreitas (herdada, piorada).

## Conferência contra a spec (FR-090-1..6)

- FR-090-1: token `linha_defesa` (24→25), destino ≤8 m e ≠origem, 45
  Fôlego + 15 Materiais, recarga 3150t, nível 6, silêncio bloqueia,
  recusa `LinhaDefesaEmRecarga` `[EV]`.
- FR-090-2: `LinhaDefesa` com id monotônico, lado protegido −1, 240
  ticks de duração, expiração e hash `[EV]`.
- FR-090-3: `mover` cruzando a linha recusa `CaminhoBloqueado`; sem
  cruzar é aceito; após expirar, libera `[EV]` (inclui bordas do helper).
- FR-090-4: resistência de 20% só para a equipe do dono, no lado
  protegido e a ≤8 m; fora disso, integral `[EV]`.
- FR-090-5: `Digit2`, 12º slot, fileira 1016px, rótulo do feed `[EV]`
  (lib + captura); o marcador 3D é implementado mas não aparece no alvo
  headless (só UI) — `[NV]` visual.
- FR-090-6: recarga e linhas no hash, isolados por restauração `[EV]`;
  servidor sem diff em produção, contagem 25/20 `[EV]`.

## Gates desta rodada

- `./verify.sh`: **ALL STAGES OK** (check, clippy `-D warnings`,
  nextest 290 testes, fmt) `[EV local, worktree do ciclo]`.
- 5/5 gates Python PASS, incluindo baseline de converge atualizado `[EV]`.
- Capturas headless antes/depois em `docs/evidencias/ciclo-090-linha-defesa/`
  `[EV]` (venue no README).
- CI remoto no head exato do PR é a perna (i) da tríade de merge —
  verde local não a substitui.
