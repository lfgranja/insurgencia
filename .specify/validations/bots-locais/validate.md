# Validate (R4) — bots-locais

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.

## Conferência contra a spec (FR-077-1..5)

- FR-077-1: `comandos_bots` puro emite no máximo 1 `propaganda_no`
  pré-validado por líder (Nó exato, nível ≥3, `no_alvo.is_none()`) `[EV]`.
- FR-077-2: `--bots` semeia peers 4..=10 (líderes nos Nós exatos) e agenda
  via system antes de `avancar_simulacao`; sem a flag, nada roda `[EV]`.
- FR-077-3: rótulo `Bots locais: 7 (espelho, sem rede)` permanente com a
  flag; molduras seguem `(espelho)` `[EV]` (capturas).
- FR-077-4: harness vence <4000 ticks com hash reproduzível em 2 runs `[EV]`.
- FR-077-5: diff só em `cliente` (+docs); `sim`/`servidor`/`contratos`
  intocados, sem dependência nova `[EV]`.

## Ressalvas (não bloqueiam R4)

1. Bots locais **não** provam rede/5v5 real: 10 peers no mesmo processo
   nunca exercitam perda/ordem/atraso — declarado na spec, no rótulo e no PR.
2. Paridade com o servidor CLI deliberadamente fora (lote pré-validado a
   nível 1 recusaria `propaganda_no`); o oráculo é o harness da lib.
3. Molduras continuam só p/ peers 1–3; bots 4..=10 sem moldura individual.
4. Custo ms/frame em GUI `[NV]` (policy ≤7 decisões/frame; sem profiling).
   R6 não executável (BF-007).
