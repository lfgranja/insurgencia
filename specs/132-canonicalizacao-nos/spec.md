# Feature Specification: Canonicalização por Nós (132)

**Feature Branch**: `132-canonicalizacao`
**Created**: 2026-12-22
**Status**: Concluído (2026-12-22)
**Input**: O SWE autorizou canonicalizar a evolução por Nós em 2026-12-22.

## User Scenarios & Testing

### User Story 1 - Saber qual modelo é vigente (Priority: P1)

Um leitor do GDD encontra a nota de evolução logo após os critérios do §16.4 e sabe que a vitória vigente é a Autogestão por Nós, com o MVP Godot preservado como histórico.

**Independent Test**: `grep -n 'Nota de evolução' 'docs/GDD - Insurgência.md'` e a nota cita `fase_vitoria` e o teste de aceite.

**Acceptance Scenarios**:

1. **Given** o GDD, **Then** a nota existe, é datada e diz "vale esta nota" em caso de divergência.
2. **Then** os critérios antigos não foram apagados nem reescritos.
3. **Then** os demais itens do §16.4 seguem declarados normativos.

## Requirements

### Functional Requirements

- **FR-132-001**: O GDD DEVE ganhar uma nota datada declarando a vitória por Nós (Autogestão na Ilha Central) vigente.
- **FR-132-002**: A nota DEVE marcar os critérios antigos de vitória do MVP como histórico não normativo, sem apagá-los.
- **FR-132-003**: A nota DEVE declarar que os demais itens do §16.4 seguem normativos.
- **FR-132-004**: A nota DEVE remeter ao código (`fase_vitoria`), ao aceite de duas partidas e à evidência da spec.
- **FR-132-005**: Nenhum código DEVE mudar.

## Success Criteria

- **SC-132-001**: A nota é localizável e contém data, modelo vigente e cláusula de precedência.
- **SC-132-002**: Gate de docs e agregado Rust verdes no CI do ALVO.

## Assumptions

- O texto antigo é registro histórico útil e permanece.
