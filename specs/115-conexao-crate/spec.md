# Feature Specification: Conexão no crate compartilhado (115)

**Feature Branch**: `115-conexao-crate`
**Created**: 2026-12-20
**Status**: Concluído (2026-12-20)
**Input**: Fase 1 do assess `fatia-jogavel-rede` (segunda fatia): mover a conexão (`rede.rs`) para `insurgencia-rede`.

## User Scenarios & Testing

### User Story 1 - Conexão autoritativa no crate compartilhado (Priority: P1)

`ServidorRede`/`ClienteRede` e o protocolo moram em `insurgencia-rede`; `insurgencia-servidor` reexporta ambos e vira um CLI fino (só `sim` + `rede`).

**Independent Test**: `cargo nextest run -p insurgencia-servidor -p insurgencia-rede`.

**Acceptance Scenarios**:

1. **Given** o crate compartilhado, **When** o workspace compila, **Then** `insurgencia_servidor::rede` e `insurgencia_servidor::protocolo` continuam resolvendo.
2. **Given** os 51 testes, **Then** todos passam no novo arranjo.
3. **Then** `./verify.sh` imprime `ALL STAGES OK`.

### Edge Cases

- `Cargo.lock` muda (dependências migram de crate): atualizar no mesmo PR.
- Exemplos e testes do servidor usam o reexport; nenhum path público muda.

## Requirements

### Functional Requirements

- **FR-115-001**: `insurgencia-rede` DEVE conter `protocolo` e `rede`.
- **FR-115-002**: `insurgencia-servidor` DEVE reexportar ambos e manter `--ticks N [--modulo DIR]` funcionando.
- **FR-115-003**: Nenhuma regra do `sim` muda; nenhum campo novo de protocolo.
- **FR-115-004**: `Cargo.lock` DEVE ser atualizado junto.
- **FR-115-005**: O gate completo DEVE ficar verde.

### Key Entities

- `insurgencia-rede` (protocolo + conexão), `insurgencia-servidor` (reexport + CLI).

## Out of Scope

- Dividir a API do cliente de teste (o cliente jogável pode precisar de outra entrada).
- Fases 2–4 da fatia jogável.

## Success Criteria

### Measurable Outcomes

- **SC-115-001**: `cargo nextest run -p insurgencia-servidor -p insurgencia-rede` todo verde.
- **SC-115-002**: `./verify.sh` → `ALL STAGES OK`.
- **SC-115-003**: `cargo run -p insurgencia-servidor -- --ticks 3` funciona (stdin vazio).
