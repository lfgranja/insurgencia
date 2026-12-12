# Analyze — Patrulha dos bots locais (080) [read-only]

- Cobertura: FR-080-1→T002/T003 · FR-080-2→T004/T005 · FR-080-3→T003 ·
  FR-080-4→T002–T004 (diff auditado no PR). Sem FR órfã.
- Constituição I (determinismo): destino_patrulha é função pura da posição
  exata, tick e peer; sem rand/estado paralelo. O hash muda (comandos
  novos) mas segue reproduzível — o teste do 077 exige igualdade entre
  runs, não um golden antigo.
- Risco principal (reverificado): `mover` em `fase_skills` zera
  `no_alvo`/canais do **próprio** peer — o ramo estrito `>=7` é load-bearing;
  teste de lote trava “nenhum mover de líder”.
- Passo clampado de 0,9m: a validação recusa `hypot > 1.0`; a margem
  sobre o limite evita recusas por arredondamento em f64.
- GUI decide 1×/frame e avança 0–4 ticks: a captura de frame 180 mostra
  marcadores deslocados, mas a prova é o harness tick-a-tick — gui ≠ oráculo
  (já documentado no 077).
- R6 não executável (BF-007): registrar, nunca simular.
- Sem inconsistência bloqueante; seguir para implement.
