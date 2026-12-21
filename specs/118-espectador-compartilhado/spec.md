# Feature Specification: Espectador compartilhado (118)

**Feature Branch**: `118-espectador-compartilhado`
**Created**: 2026-12-20
**Status**: Concluído (2026-12-20)
**Input**: Fase 2 do plano `fatia-jogavel-rede`: o cliente Bevy precisa ler o espelho da rede sem bloquear o render.

## User Scenarios & Testing

### User Story 1 - Espelho publicado por thread (Priority: P1)

Uma thread constrói o cliente espectador (o `App` Bevy não é `Send`), aplica os snapshots e publica o `Mundo` espelhado sob lock; o chamador lê o espelho mais recente e encerra a thread.

**Independent Test**: `cargo nextest run -p insurgencia-servidor -p insurgencia-rede -E 'test(espectador_compartilhado)'`.

**Acceptance Scenarios**:

1. **Given** um servidor em loopback, **When** o espectador compartilhado roda, **Then** o espelho lido tem `tick == ticks_alvo`.
2. **Given** o encerramento, **Then** a thread é juntada (`encerrar`/`Drop`).

### Edge Cases

- Falha de bind é propagada pelo canal como `ErroRede` (a thread sinaliza e sai).
- O clone por leitura é O(estado); otimização fica para a integração como plugin.
- O caminho de erro propaga o `ErroRede` real pelo canal, mas não é forçável em teste com a API atual (o cliente não faz bind no endereço do servidor): coberto por revisão, não por teste.

## Requirements

### Functional Requirements

- **FR-118-001**: `insurgencia-rede` DEVE expor `EspectadorCompartilhado::novo(servidor, ticks_alvo) -> Result<Self, ErroRede>`.
- **FR-118-002**: DEVE expor `espelho() -> Option<Mundo>` (clone sob lock) e `encerrar()` (com `Drop`).
- **FR-118-003**: `Mundo` DEVE derivar `Clone` no `sim` (sem cascata).
- **FR-118-004**: O teste DEVE ler o espelho com o tick final correto.
- **FR-118-005**: Nenhum campo novo de protocolo; nenhuma regra do `sim` muda.

### Key Entities

- `EspectadorCompartilhado`, `Mundo` (Clone), `ClienteRede` (espectador).

## Out of Scope

- Integrar no cliente Bevy (`--servidor`) - próximo ciclo, com venue de captura.
- Plugin Bevy de rede dentro do app do cliente (arquitetura final).

## Success Criteria

### Measurable Outcomes

- **SC-118-001**: `cargo nextest run -p insurgencia-servidor -p insurgencia-rede` todo verde.
- **SC-118-002**: Espelho com `tick == TICKS` após a partida.
- **SC-118-003**: `./verify.sh` → `ALL STAGES OK`.
