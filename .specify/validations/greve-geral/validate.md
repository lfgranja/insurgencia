# Validate (R4) — greve-geral

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.

## Conferência contra a spec (FR-086-1..5)

- FR-086-1: token `greve_geral` (20→21), custo 45, destino ≤25m, recarga
  3600, nível 6, silêncio bloqueia, recusas tipadas + `GreveEmRecarga`
  `[EV]`. Execução instantânea declarada (adaptação).
- FR-086-2: `inoperante_ticks=180` atribuído a PNJs ativos/armadilhas;
  cadência de PNJ congela (inclusive parcial) e arme/duração/gatilho de
  armadilha congelam; retomam ao expirar `[EV]` (testes dos dois subsistemas).
- FR-086-3: efeito global declarado (sem `ilha_id`); Central intocada por
  construção (nós/desafios/sincronia/alavancas fora da ação) `[EV]` por
  construção + suíte verde.
- FR-086-4: `revelado_ticks=240` + sinal `greve_geral:<peer>`; rótulo
  próprio na lib; minimapa esconde remoto invisível não revelado (helper
  puro testado) `[EV]`.
- FR-086-5: campos no hash ao fim dos registros; tecla `U`, 8º slot,
  fileira 680px com âncora e testes de geometria verdes `[EV]`.

## Ressalvas (não bloqueiam R4)

1. “Ilha alvo” vira efeito global — limitação estrutural do protótipo,
   declarada; com `ilha_id` futuro, o escopo vira filtro por ilha.
2. Texto do feed não aparece na captura (consumido antes do frame); o
   rótulo é provado por teste unitário.
3. A greve roda como sistema Bevy separado (aridade máxima do `chain()`
   atingida com 21 solicitações) — ordem entre teclas no mesmo frame é a
   do executor para sistemas em conflito, sem efeito nos monotônicos.
4. R6 não executável (BF-007).
