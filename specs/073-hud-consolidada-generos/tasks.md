# Tasks — HUD consolidada dos gêneros (073)

Base: `origin/dev` @ `cd7d06d` + assess cherry-pickado (`hud-consolidada-generos`).
Ordem: assess → specify → clarify → plan → checklist → tasks → analyze →
implement → converge → validate → release. R6 (`taskstoissues`) **não
executável** (BF-007): registrar o bloqueio, nunca simular issue.

- [ ] T001 Atualizar `.specify/feature.json` para `specs/073-hud-consolidada-generos`.
- [ ] T002 Lib: `deve_armar_latch_falha` por salto da soma de gás (same-tick incluso) + testes; wiring no medidor/texto via recurso compartilhado.
- [ ] T003 Docs 072: corrigir “gás local” em validate/converge/plan do 072, marcar tasks T001–T013 do 072, alinhar contagens da evidence.
- [ ] T004 Contraste: fundo nos rótulos do mapa + cor clara única no debug; conferir ≥4,5:1 nominal por cálculo registrado na doc do helper/cores.
- [ ] T005 Painel sem truncamento: `max_height` fluido no principal, dica curta primária (completa no debug), `max_width` percentual no medidor.
- [ ] T006 Lib: `posicao_minimapa(posicao_m) -> (f32, f32)` em % com clamp + `rotulo_evento_sinal(&str) -> String` (7 tipos + desconhecido) + testes.
- [ ] T007 Minimapa persistente: painel fluido com nós de ilha, self-dot, peers, objetivo atual e nós/ponto; sync por frame mutando nós existentes.
- [ ] T008 Linha de vitória no bloco Estado (ilhas/nós/alavancas sempre visíveis).
- [ ] T009 Feed de eventos: cursor read-only sobre `sinais`, último evento visível + recente anterior recolhido; nunca drenar o VecDeque do sim.
- [ ] T010 Slots de ação do jogador local (escudo, análise, vandalismo, armadilha, coleta eficiente, fuga): tecla+nome+barra de recarga+ticks.
- [ ] T011 Frames dos peers do espelho rotulados (nome, Vida/Fôlego barra+número, gás/imobilizado/silenciado em texto).
- [ ] T012 Capturas antes/depois (venue virtual/headless) em `docs/evidencias/ciclo-073-hud/` com README honesto (`[NV]` por estado quando aplicável).
- [ ] T013 Roteiro + evidence + validate (R4) + release (R7) + converge + baseline + nota STATE.
- [ ] T014 `./verify.sh` verde no head; ACR independente ≤2 rodadas; PR didático EN para `dev` com screenshots embutidos; tríade §6 antes do merge.
- [ ] T015 Pós-merge: reescalonar promoção `dev → main` (#103) ao SWE; ledger fechado; worktrees/branches `done` removidas com manifesto.
