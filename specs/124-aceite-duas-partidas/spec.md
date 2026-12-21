# Feature Specification: Aceite em duas partidas consecutivas (124)

**Feature Branch**: `124-aceite-duas-partidas`
**Created**: 2026-12-21
**Status**: Concluído (2026-12-21)
**Input**: GDD §16.6/§16.4: o MVP fecha com todos os critérios em duas partidas consecutivas, uma com cliente modificado.

## User Scenarios & Testing

### User Story 1 - Duas partidas de vitória, a segunda com cliente modificado (Priority: P1)

Um teste ignorado por padrão executa a partida de vitória duas vezes; na segunda, o outro cliente é modificado e forja uma captura de alavanca. Ambas terminam em vitória, sem divergência.

**Independent Test**: `cargo nextest run -p insurgencia-servidor -E 'test(aceite_duas_partidas)' --run-ignored only`.

**Acceptance Scenarios**:

1. **Given** duas partidas consecutivas, **When** a segunda usa cliente modificado, **Then** ambas terminam com `vitoria()`.
2. **Then** nenhum cliente diverge em nenhuma partida.
3. **Given** o gate padrão, **Then** o teste não roda (ignorado) e o custo não entra no CI.

### Edge Cases

- O comando documentado no doc comment é o contrato de execução manual.
- A forja na segunda partida não pode capturar a ilha (o servidor recusa).

## Requirements

### Functional Requirements

- **FR-124-001**: O teste DEVE reusar a rota canônica da vitória (helper).
- **FR-124-002**: A segunda partida DEVE usar cliente modificado (forja real).
- **FR-124-003**: Ambas DEVEM terminar em vitória e sem divergência.
- **FR-124-004**: O teste DEVE ser `#[ignore]` com comando documentado.
- **FR-124-005**: Nenhum código de produção muda; nenhum campo novo de protocolo.

### Key Entities

- `ServidorRede`, `ClienteRede`, `PassoRoteiro`, `vitoria()`.

## Out of Scope

- Rodar o aceite no gate padrão de CI (custo).
- Prova visual no cliente Bevy.

## Success Criteria

### Measurable Outcomes

- **SC-124-001**: O teste ignorado passa uma vez (`--run-ignored only`).
- **SC-124-002**: O gate padrão segue verde sem ele.
- **SC-124-003**: `./verify.sh` → `ALL STAGES OK`.
