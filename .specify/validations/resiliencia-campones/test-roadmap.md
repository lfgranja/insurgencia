# Roteiro de testes — 069-resiliencia-campones

**ID:** `069-resiliencia-campones` · **Backlog:** BF-002 (Camponês E, GDD §10.5)
**Escopo:** passiva de recuperação de vida (base 1/15 ticks, aura 1/6 junto a ponto ≤4 m), suspensa por gás, teto sem burst, serializada no hash.

## Pré-condições

- Branch `feature/069-resiliencia-campones` em worktree própria, base `origin/dev` (`40ac672`).
- Superfícies: testes de integração do sim; cliente/servidor sem mudança (HUD `Vida:` existente; sem token novo).

## Passos

1. **Base:** nível 3 ferido longe de ponto → +1 hp a cada 15 ticks; acumulador conta e zera no limiar. Automatizável: sim.
2. **Aura:** junto a ponto (≤4 m, inclusive exatamente 4 m) → +1 a cada 6; a 4,5 m volta à base. Automatizável: sim.
3. **Guardas:** nível 2, morto → sem acúmulo; gás → sem acúmulo (mas o dano do gás incide); vida cheia → acumulador 0 e sem burst após dano. Automatizável: sim.
4. **Durante coleta:** canalização ativa não suspende. Automatizável: sim.
5. **Determinismo/hash:** acumulador serializado (isolamento); duas instâncias iguais, mesmo hash. Automatizável: sim.
6. **Escopo por evidência:** suíte pré-existente verde com base+aura (0 falhas atribuíveis na primeira execução) — fallback só-aura não disparado. Automatizável: sim.
7. **Gate completo + gates Python:** `./verify.sh` e 5/5 PASS. Automatizável: sim.

**Rollback:** reverter o commit de feature do ciclo.
