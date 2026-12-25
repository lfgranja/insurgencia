# Feature Specification: sincronia cooperativa do MVP com 2 peers (144)

**Branch**: `feature/144-sincronia-mvp` (base `origin/dev = fa9d10e`) · **Created**: 2026-12-25 · **Status**: Draft · **R1**: `go` (`decision.md`) · **Sessão**: `insurgencia - sincronia MVP 2 peers`

**Rastreabilidade**: GDD §16.3 (`:1494,1503`) e §16.4 (`:1524-1527`), preservadas pela nota vigente de 2026-12-22 (`:1543`) que só substitui a condição de vitória. Produção permanece 3 em `modulos/base/regras.cfg` (não executado pelo motor). R6 N/A sob a constituição v1.2.2.

## User Scenarios

### US1 — Dois jogadores distintos iniciam a sincronia em 5 s (P1)
Dois peers distintos sinalizam dentro de `TICKS_JANELA_SINCRONIA` (5 s a 30 Hz); o desafio inicia na segunda sinalização distinta, emite `sincronia_iniciada`, zera a janela e limpa os sinalizadores.

### US2 — Um jogador repetindo ou um terceiro excedente não iniciam desafio (P1)
O mesmo peer sinalizando várias vezes na janela conta uma vez e não inicia. Depois do desafio iniciado, um terceiro peer sinalizando abre apenas uma nova janela sozinho, sem segundo desafio.

### US3 — Entrada escalonada continua punida com gás (P1)
Uma janela que expira com menos de `SINALIZADORES_SINCRONIA` sinais guarda a tentativa em memória; a sinalização tardia (até `TICKS_MEMORIA_ESCALONADA`) aplica gás lacrimogêneo a todos os participantes e ao retardatário, sem iniciar desafio.

### US4 — HUD, medidor e espelho solo refletem 2 peers (P1)
O HUD mostra `SINCRONIA x/2` com 2 pips (sucesso `2/2`, falha inalterada); o rodízio solo sinaliza alternando peers 1↔2; o terceiro scaffold P3 (criado só para os 3 sinalizadores) deixa de existir; `linha_sincronia_hud` mostra `2/2`.

### US5 — Regra de produção permanece no Módulo base (P1)
`modulos/base/regras.cfg` mantém `required_players = 3` sem alteração; o motor continua sem executar regras de Módulo (só valida/hasheia).

## Functional Requirements

- **FR-144-001**: `crates/sim/src/lib.rs` declara `pub const SINALIZADORES_SINCRONIA: usize = 2;` e `registrar_sinalizacao_sincronia` compara `sinalizadores_sincronia.len() >= SINALIZADORES_SINCRONIA`.
- **FR-144-002**: docs/comentários do `sim` citam GDD §16.3/§16.4, o MVP=2 e produção=3 no Módulo base não executado; `TICKS_JANELA_SINCRONIA` permanece 150.
- **FR-144-003**: testes do `sim` cobrem 2 sinais iniciam, peer repetido não inicia, sinais espaçados dentro da janela iniciam, terceiro peer após início não cria segundo desafio, silenciado não sinaliza e entrada escalonada continua punindo.
- **FR-144-004**: testes de rede cobrem 2 peers distintos iniciam (`sincronias_iniciadas == 1`), terceiro peer não inicia segundo desafio, 1 peer repetindo não inicia e entrada pingada aplica gás com 2 clientes (ticks 5 e 200).
- **FR-144-005**: `crates/cliente/src/lib.rs` (`linha_sincronia_hud`) e `crates/cliente/src/main.rs` (medidor, pips, rótulo, rodízio solo) usam `SINALIZADORES_SINCRONIA`; HUD `x/2`, 2 pips; scaffold P3 removido; modo conectado inalterado.
- **FR-144-006**: capturas reais antes/depois do HUD em venue headless descartável (sem abrir janela), versionadas em `docs/evidencias/ciclo-144-sincronia-mvp/` com `evidence.md`; mídia didática MDMV em `docs/media/sincronia-mvp/`; `./verify.sh` ALL STAGES OK e 6 gates Python PASS.

## Success Criteria

- **SC-144-001**: `./verify.sh` ALL STAGES OK no worktree (check → clippy → nextest → fmt).
- **SC-144-002**: 6/6 gates Python PASS (SDD, DAG, task-id, converge, hub-docs, asset manifest).
- **SC-144-003**: CI do ALVO verde no head exato do PR (changes/gates/rust/rust-gate).
- **SC-144-004**: capturas antes/depois e mídias versionadas com URLs raw HTTP 200; sem superfície não capturada.
