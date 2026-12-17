# Validate (R4) — discurso-inspirador

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.
Ressalvas: adaptações declaradas da spec (sem velocidade de ataque;
panfletar = propaganda acelerada; aura decidida no tick do cast), a cena
3D não composta nas capturas e a fileira de 13 slots seguir cortada
abaixo de 640px (limitação herdada, medida nos ciclos 088–091).

## Conferência contra a spec (FR-092-1..6)

- FR-092-1: token `discurso_inspirador` (25→26), sem destino (6ª
  exceção), custo 25, recarga 240t, nível 1, silêncio bloqueia, recusas
  `DiscursoEmRecarga`/`FolegoInsuficiente` `[EV]` (testes de guardas).
- FR-092-2: moral atribuído ao conjurador e aliados ≤8 m, nunca a outra
  equipe nem fora de alcance; Súditos na aura também; atribuição (não
  soma) `[EV]`.
- FR-092-3: `mover` ×1,2 sob moral, composto com lentidão (0,85×1,2),
  expirando após 120 ticks `[EV]`.
- FR-092-4: Súdito sob moral avança propaganda 1/tick extra e converte no
  limiar existente; fora da aura não avança `[EV]`.
- FR-092-5: `Digit3`, 13º slot, fileira recalibrada (compacto 56/4/792 =
  617,8px físicos; normal 1100) e fonte compacta 13px `[EV]` (lib +
  capturas).
- FR-092-6: recarga e morais (jogador e Súdito) no hash, isolados por
  mutação `[EV]`; servidor sem diff em produção, contagens 26/20 `[EV]`.

## Gates desta rodada

- `./verify.sh`: **ALL STAGES OK** (check, clippy `-D warnings`,
  nextest 296 testes, fmt) `[EV local, worktree do ciclo]`.
- 5/5 gates Python PASS com baseline de converge atualizado `[EV]`.
- Capturas headless versionadas em `docs/evidencias/ciclo-092-discurso/` `[EV]`.
- CI remoto no head exato do PR é a perna (i) da tríade de merge.
