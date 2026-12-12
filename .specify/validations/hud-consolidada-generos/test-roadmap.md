# Test roadmap — hud-consolidada-generos (073)

Pré-condições: worktree da feature em `origin/dev` fresca; capturas só via
Screenshot API em display virtual ou com consentimento expresso registrado
(operador liberou primeiro plano com o computador sem uso em 2026-12-12);
nenhum mock.

| Passo | Ação | Resultado esperado | Automatizável? | Superfície |
|---|---|---|---|---|
| P1 | `cargo test -p insurgencia-cliente --lib` | Helpers novos verdes (latch same-tick, minimapa, rótulo de evento, fração de recarga) | sim | lib |
| P2 | Abrir o cliente (captura inicial) | Tela consolidada: debug recolhido, minimapa persistente, molduras, slots, vitória no Estado, sem duplicação | sim (captura) | UI |
| P3 | Sinalizar sincronia (2 pares) | Medidor + texto coerentes com ticks restantes | sim (preset) | UI |
| P4 | Entrada escalonada | Medidor vermelho + texto "entrada escalonada… atrai gás" | sim (preset) | UI |
| P5 | Aplicar falha (sinal no escalonado) | Latch visível: medidor/texto "gás aplicado" concordando no gatilho, inclusive same-tick (helper) | parcial (visual preset; same-tick via teste puro) | UI/lib |
| P6 | Canalizar e interromper | Barra sobre avatar + rótulo roteado na linha certa | parcial (visual `[NV]` se comando recusar) | UI/lib |
| P7 | Evento no sim (`sinais`) | Feed mostra o rótulo em pt-BR por ≤300 ticks, sem drenar `sinais` (hash intacto) | sim (preset) | UI/lib |
| P8 | Abrir mapa (`M`) | Schematic com controle/segmentos; minimapa continua | sim (captura) | UI |
| P9 | Viewport 800×600 | Sem corte primário a 720p; sobreposições a 800 documentadas | sim (captura) | UI |
| P10 | `./verify.sh` + CI no head do PR + ACR | `ALL STAGES OK` local; checks verdes observados; ACR sem blockers | sim | gate |

Rollback: reverter os commits do ciclo (nenhum estado persistido).
R6 (`taskstoissues`): não executável (BF-007) — sem issues simuladas;
rastreabilidade por `T###` nas tasks/commits/PR.
