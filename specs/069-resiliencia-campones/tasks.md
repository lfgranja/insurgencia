# Tasks 069 — Resiliência do Camponês

- [ ] T001 Implementar a passiva no núcleo: `VIDA_MAXIMA`, taxas base/aura como constantes, campo `resiliencia_ticks` serializado, `avancar_resiliencia` em `fase_finish` com suspensão por gás e teto sem burst.
- [ ] T002 Testes de aceitação: base 1/15, aura 1/6 nos limiares (≤4 m / >4 m), nível 2/morto/gás sem acúmulo, teto 100, durante coleta, determinismo e isolamento do campo no hash; suíte completa verde no escopo decidido pelo `analyze.md`.
- [ ] T003 Confirmar cliente/servidor sem mudança necessária (HUD `Vida:` existente reflete; nenhum token novo) e registrar na evidência.
- [ ] T004 Rodar `./verify.sh` + 5 gates Python; evidência, `converge.md`, R4 antes de R7.
