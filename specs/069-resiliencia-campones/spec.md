# Especificação 069 — Resiliência do Camponês (E)

**ID do feature:** `069-resiliencia-campones`
**Backlog:** BF-002 (elenco GDD §10) — Camponês E, GDD §10.5.
**Âncora SDD:** `069-resiliencia-campones` em `.specify/feature.json`; R1 `go` em `.specify/assessments/resiliencia-campones/decision.md`.
**Clarify (R3):** 0 esclarecimentos; defaults: gate por nível ≥3 (precedente do protótipo, sem gate por `Funcao`), recurso natural = ponto de coleta, escopo base×aura decidido no `analyze.md` por evidência da suíte.

## 1. Intentos (FR/T)

- **FR-069-1 (T001):** jogador vivo de nível ≥ 3 recupera vida passivamente: +1 a cada 15 ticks (2%/s) em qualquer lugar e +1 a cada 6 ticks (5%/s) a até 4 m de um ponto de coleta, até `VIDA_MAXIMA = 100`. (Se o `analyze.md` provar quebra em massa com a base, o corte reduz para só-aura e este FR é emendado com o desvio registrado.)
- **FR-069-2 (T002):** exposição ao gás lacrimogêneo suspende o acúmulo (espelha a suspensão da regeneração de Fôlego); continua ativa durante coleta/canalização.
- **FR-069-3 (T003):** acumulador (`resiliencia_ticks`) serializado no `hash_estado`; zera em vida cheia (sem cura em burst após dano) — comportamento determinístico.
- **FR-069-4 (T004):** sem token novo, sem mudança de cliente/servidor: a HUD existente (`Vida:`) reflete a recuperação no espelho local.

## 2. Regras

- Valores `[HIPÓTESE]`/protótipo como constantes: `VIDA_MAXIMA`, `TICKS_RESILIENCIA_BASE = 15`, `TICKS_RESILIENCIA_AURA = 6`, `ALCANCE_RECURSO_NATURAL_M = 4.0`.
- Nível < 3 ou morto: acumulador não avança (e zera ao morrer? — morto não acumula; ao reviver não há reviver no núcleo).
- Dano no mesmo tick: a regeneração roda em `fase_finish` (depois do dano de `fase_skills`/`fase_ataque_pnjs`); ordem fixa dentro do tick, sem aleatoriedade.

## 3. Critérios de aceitação

- Nível 3 ferido longe de ponto: +1 hp a cada 15 ticks; junto ao ponto (≤4 m): +1 a cada 6.
- Nível 2: nenhuma recuperação. Com gás ativo: nenhuma.
- Vida cheia: acumulador permanece 0; após dano, a cura recomeça do zero (sem burst).
- Determinismo: duas instâncias iguais produzem o mesmo hash com o campo novo.

## 4. Fronteiras

- Sem `Funcao` como gate, sem token/comando, sem cura acima do máximo, sem mudança em dano/gás/Fôlego.
- Sem mudança no cliente (HUD já exibe vida).

## 5. Verificação

- Testes de integração do sim para os critérios; suíte completa verde (escopo final registrado no `analyze.md`); 5 gates Python PASS.
