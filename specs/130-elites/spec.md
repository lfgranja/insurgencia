# Feature Specification: Elites semeadas (130)

**Feature Branch**: `130-elites`
**Created**: 2026-12-22
**Status**: Concluído (2026-12-22)
**Input**: O ROADMAP pedia elites semeadas de fábrica; o SWE autorizou a composição em 2026-12-22.

## User Scenarios & Testing

### User Story 1 - Encontrar uma elite no espelho (Priority: P1)

Um jogador do espelho local encontra exatamente um defensor de elite entre os quatro guardas de boot; rumores sobre ele duram metade (60 ticks vs 120).

**Independent Test**: `cargo nextest run -p insurgencia-cliente --lib -E 'test(elite_inicial)'` e o teste de rumores no `sim`.

**Acceptance Scenarios**:

1. **Given** `elite_inicial(1)`, **Then** é verdadeiro; para 2, 3, 4 e 99, falso.
2. **Given** `adicionar_pnj_elite(2, p)`, **Then** `pnjs[&2].elite` é verdadeiro e rumores duram `TICKS_RUMORES_ELITE`.
3. **Given** `adicionar_pnj(id, p)`, **Then** `elite` continua falso (comportamento atual preservado).

## Requirements

### Functional Requirements

- **FR-130-001**: `sim` DEVE oferecer `adicionar_pnj_elite(id, posicao)` além de `adicionar_pnj`, reiniciando o estado como hoje.
- **FR-130-002**: A lib do cliente DEVE expor `elite_inicial(id)` com exactly one dos guardas de boot marcado (composição documentada como `[HIPÓTESE]`).
- **FR-130-003**: O cliente DEVE semear os `PNJS_INICIAIS` usando `elite_inicial`.
- **FR-130-004**: O comportamento sem elite DEVE permanecer idêntico (hash do espelho sem mudança de composição além da marca).
- **FR-130-005**: Testes DEVEM cobrir a composição (exatamente 1) e a duração reduzida.

## Success Criteria

- **SC-130-001**: `elite_inicial` marca exatamente 1 dos 4 guardas (teste de unidade).
- **SC-130-002**: Teste de rumores prova 60 vs 120 ticks via a API nova.
- **SC-130-003**: `./verify.sh` verde no CI do ALVO.

## Assumptions

- `elite` hoje afeta apenas a duração de rumores (GDD §10.4); stats multiplicados ficam fora até orçamento de poder definido.
