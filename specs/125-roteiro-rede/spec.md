# Feature Specification: Roteiro de teste em rede (125)

**Feature Branch**: `125-roteiro-rede`
**Created**: 2026-12-21
**Status**: Concluído (2026-12-21)
**Input**: Os lados humano da fatia jogável (visual, 2 jogadores, LAN) e o aceite formal precisam de um roteiro atual da stack Rust.

## User Scenarios & Testing

### User Story 1 - Operador executa e registra (Priority: P1)

Um operador segue `docs/ROTEIRO-TESTE-REDE.md`: sobe o servidor de exemplo, conecta 1 e 2 clientes, testa LAN, roda o aceite de duas partidas e registra evidência.

**Independent Test**: `test -f docs/ROTEIRO-TESTE-REDE.md` e os comandos citados existem no código.

**Acceptance Scenarios**:

1. **Given** o documento, **Then** cada cenário tem comando exato, resultado esperado e o que registrar.
2. **Then** o roteiro não duplica o histórico Godot.
3. **Then** o gate segue verde sem mudança de código.

## Requirements

### Functional Requirements

- **FR-125-001**: O roteiro DEVE cobrir loopback 1 jogador, 2 jogadores, LAN e o aceite de duas partidas.
- **FR-125-002**: Cada cenário DEVE ter comando, esperado e registro de evidência.
- **FR-125-003**: O documento DEVE se declarar distinto do roteiro Godot histórico.
- **FR-125-004**: Nenhum código de produção muda.
- **FR-125-005**: Os comandos citados DEVEM existir no head (flags e exemplos).

## Out of Scope

- Implementar captura visual automatizada; lobby/contas.

## Success Criteria

### Measurable Outcomes

- **SC-125-001**: Documento presente com os quatro cenários.
- **SC-125-002**: `./verify.sh` → `ALL STAGES OK` (sem mudança de código).
