# Tasks — HUD base sem depender de debug (072)

Base: `origin/dev` @ `1bb578f` + assess cherry-pickado (`e476a1c`).
Ordem: assess → specify → clarify → plan → checklist → tasks → analyze →
implement → converge → validate → release. R6 (`taskstoissues`) **não
executável** neste alvo (BF-007): registrar o bloqueio, nunca simular issue.

- [ ] T001 Atualizar `.specify/feature.json` para `specs/072-hud-base-sem-debug`.
- [ ] T002 Lib pura (`crates/cliente/src/lib.rs`): `linha_sincronia_hud`
  (4 estados: aberta/escalonada/falha-recente/sucesso-recente/descanso) +
  helpers de forma do convertido (`forma_sudito_convertido`,
  `rotacao_no_convertido`) + rótulo de interrupção; testes unitários por estado.
- [ ] T003 Estado compartilhado de sincronia como recurso
  (`EstadoHudSincronia`: latch sucesso 45t, latch falha 45t armado por
  transição escalonada→gás no jogador local, prevs) consumido pelo medidor
  e pelo texto; medidor visível/vermelho também no latch de falha.
- [ ] T004 Debug recolhido por padrão: `DebugAberto(false)` + spawn do
  `TextoDebug` com `Visibility::Hidden` sincronizado.
- [ ] T005 Painel principal delimitado: fundo translúcido, largura
  percentual com quebra, padding; remover Vida/Fôlego/Materiais/Suprimentos
  do texto principal (e os campos mortos de `DadosHud`).
- [ ] T006 Hash sob demanda: `hash_estado()` só quando debug aberto.
- [ ] T007 Redundância não-cor: escala do súdito convertido e rotação do Nó
  convertido no sync de marcadores; rótulo "INTERROMPIDA" no progresso via
  recurso de canalização interrompida.
- [ ] T008 Piso de fontes: 16px→18px (recursos, presença, debug) e
  14px→18px (nomes do mapa); conferir encaixe dos nós do mapa a 18px.
- [ ] T009 Testes: suíte da lib verde com os novos helpers; teste de que o
  bloco Estado não contém as linhas de recursos duplicadas.
- [ ] T010 Capturas before/after (venue virtual/headless, Xvfb privado):
  inicial, sincronia aberta, escalonada/falha, canalização, mapa — em
  `docs/evidencias/ciclo-072-hud/` com README (venue, comando, SHA-256,
  pares antes/depois; estados não alcançáveis marcados `[NV]`).
- [ ] T011 Roteiro + evidência em `.specify/validations/hud-base-sem-debug/`
  (`test-roadmap.md`, `evidence.md`) e nota em `.specify/memory/STATE.md`.
- [ ] T012 `./verify.sh` verde no head; ACR independente (sem autoavaliação
  do autor) ≤2 rodadas; PR didático EN para `dev`; tríade §6 (CI verde no
  head exato + roteiro + ACR) antes do merge em `dev/`.
- [ ] T013 Pós-merge: PR `dev → main` + escalonamento ao SWE (nunca merge
  em `main` pelo agente); ledger fechado; worktrees/branches `done` removidas
  com manifesto.
