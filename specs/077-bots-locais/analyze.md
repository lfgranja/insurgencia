# Analyze — Bots locais determinísticos (077) [read-only]

- Cobertura: FR-077-1→T002/T003 · FR-077-2→T005 · FR-077-3→T002/T005/T006 ·
  FR-077-4→T004 · FR-077-5→T002–T005 (diff auditado no PR). Sem FR órfã.
- Constituição I (determinismo): policy pura sem relógio/rand/`HashMap`;
  `no_alvo` como registro de disparo elimina estado paralelo divergente.
- Constituição II (portas): nenhuma integração externa — bots são peers no
  mesmo `Mundo`; `sim` intocado, zero dependência nova.
- Risco principal: GUI 1 decisão/frame × até 4 ticks/frame — nunca alegar
  hash da GUI; o oráculo é o harness tick-a-tick (T004). Rótulo anti-teatro
  é FR, não cosmética (T002/T006).
- Paridade CLI deliberadamente fora: lote pré-validado a nível 1 recusaria
  `propaganda_no`; registrado na spec p/ a ACR não cobrar o impossível.
- R6 não executável (BF-007): registrar, nunca simular.
- Sem inconsistência bloqueante; seguir para implement.
