# Feature Specification: Crate de rede compartilhado (114)

**Feature Branch**: `114-rede-crate`
**Created**: 2026-12-20
**Status**: Concluído (2026-12-20)
**Input**: Fase 1 do assess `fatia-jogavel-rede`: extrair a camada de rede compartilhada; primeira fatia = `protocolo`.

## User Scenarios & Testing

### User Story 1 - Protocolo em um crate compartilhado (Priority: P1)

O `protocolo` da rede mora em `insurgencia-rede`, consumível pelo cliente jogável sem puxar o servidor de teste, e o `insurgencia-servidor` continua funcionando por reexportação.

**Independent Test**: `cargo nextest run -p insurgencia-servidor -p insurgencia-rede`.

**Acceptance Scenarios**:

1. **Given** o crate novo, **When** o workspace compila, **Then** `servidor` usa `insurgencia_rede::protocolo` e nada muda para os consumidores de `insurgencia_servidor::protocolo`.
2. **Given** os testes inline do protocolo, **Then** eles rodam no crate novo e passam.
3. **Then** `./verify.sh` imprime `ALL STAGES OK`.

### Edge Cases

- `Cargo.lock` muda ao adicionar o crate: atualizar no mesmo PR.
- O workspace já inclui `crates/*`; nenhum ajuste de membros.

## Requirements

### Functional Requirements

- **FR-114-001**: `crates/rede` DEVE existir como `insurgencia-rede`, com `protocolo` público.
- **FR-114-002**: `insurgencia-servidor` DEVE reexportar `protocolo` no root, preservando `insurgencia_servidor::protocolo` e `crate::protocolo`.
- **FR-114-003**: Nenhuma regra do `sim` muda; o protocolo não ganha campos.
- **FR-114-004**: `Cargo.lock` DEVE ser atualizado junto.
- **FR-114-005**: O gate completo DEVE ficar verde.

### Key Entities

- `insurgencia-rede` (novo crate), `insurgencia-servidor` (reexport).

## Out of Scope

- Mover `rede.rs`/`ClienteRede`/`ServidorRede` para o crate compartilhado (próximo ciclo).
- Fases 2–4 da fatia jogável.

## Success Criteria

### Measurable Outcomes

- **SC-114-001**: `cargo nextest run -p insurgencia-servidor -p insurgencia-rede` todo verde.
- **SC-114-002**: `./verify.sh` → `ALL STAGES OK`.
- **SC-114-003**: Nenhum campo novo no protocolo.
