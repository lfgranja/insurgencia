# Roteiro de testes — 068-fuga-pelas-sombras

**ID do feature:** `068-fuga-pelas-sombras` · **Backlog:** BF-002 (Agitador W, GDD §10.4)
**Escopo:** invisibilidade cronometrada com bônus junto a barricada, recusas tipadas, decaimento e quebra; cliente por tecla `I` + HUD.

## Pré-condições

- Branch `feature/068-fuga-pelas-sombras` em worktree própria, base `origin/dev` (`08c4cc6`).
- Superfícies: testes de integração do `sim`, CLI do servidor, lib do cliente. Captura visual da HUD: **[NV]** (venue headless; passo marcado parcial).

## Passos

1. **Whitelist/contagem:** 19 tokens; `fuga_pelas_sombras` presente e sem exigir destino. Automatizável: sim.
2. **Válida base:** nível 2, partida em curso → 90 ticks, débito de 25, recarga 360, hash diverge; decaimento de 1/tick. Automatizável: sim.
3. **Válida com estrutura:** barricada a ≤3 m → 150 ticks. Automatizável: sim.
4. **Recusas:** Fôlego < 25 (`FolegoInsuficiente`), recarga > 0 (`FugaEmRecarga`), silenciado/encerrada/nível 1 (`AcaoBloqueada`) — sem débito nem monotônicos, também via tick. Automatizável: sim.
5. **Quebra:** `atacar_forte` aplicado e outra habilidade instantânea (crítico) zeram a invisibilidade; `mover` não quebra. Automatizável: sim.
6. **Determinismo:** duas instâncias com o mesmo roteiro produzem o mesmo hash. Automatizável: sim.
7. **Gate completo:** `./verify.sh` verde. Automatizável: sim.
8. **CLI:** token conhecido deriva as recusas do validador (nível, destino) com exit 2/stdout vazia. Automatizável: sim.
9. **Cliente:** tecla `I` agenda validado; HUD exibe `Invisível:`. Automatizável: parcial (check + lib; visual **[NV]**).
10. **Gates Python:** 5/5 PASS. Automatizável: sim.

**Rollback:** reverter o commit de feature do ciclo (nenhum estado persistido).
