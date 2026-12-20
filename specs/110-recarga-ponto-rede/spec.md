# Feature Specification: Esgotamento e recarga do ponto na rede (110)

**Feature Branch**: `110-recarga-ponto-rede`
**Created**: 2026-12-20
**Status**: Draft
**Input**: Critério do GDD §16.4 (Ilha Inferior): "o ponto esgota após 3 ciclos e recarrega em 20 s".

## User Scenarios & Testing

### User Story 1 - Quatro ciclos provam recarga (Priority: P1)

O coletor percorre a rota até o ponto, coleta (3 ciclos = 15 Materiais), o ponto esgota e recarrega em 600 ticks; uma nova coleta após a recarga credita mais 5. Materiais ≥ 20 no fim é impossível sem recarga.

**Independent Test**: `cargo nextest run -p insurgencia-servidor --test rede -E 'test(ponto_esgota)'`.

**Acceptance Scenarios**:

1. **Given** o ponto semeado com estoque 3, **When** o coletor coleta continuamente, **Then** recebe no máximo 15 Materiais antes da recarga.
2. **Given** a recarga de 600 ticks, **When** ele coleta de novo, **Then** `materiais(coletor) >= 20`.
3. **Then** os clientes convergem no hash do servidor.

### Edge Cases

- A coleta recusada durante a recarga não credita (já provado no 105 para destino; aqui o fluxo é esgotamento).
- O segundo `coletar_ponto` em tick 1000 ocorre após a recarga (~952).

## Requirements

### Functional Requirements

- **FR-110-001**: O teste DEVE coletar até esgotar o estoque inicial.
- **FR-110-002**: O teste DEVE coletar novamente após a recarga.
- **FR-110-003**: `materiais(coletor)` DEVE ser ≥ 20 ao fim, com o outro peer em 0.
- **FR-110-004**: A convergência DEVE ser preservada; nenhum código de produção muda.
- **FR-110-005**: Nenhum campo novo de protocolo.

### Key Entities

- `ServidorRede::materiais`, `Mundo.pontos_coleta`.

## Out of Scope

- Asserção explícita do código `PontoDeColetaEsgotado` (não observável no fim da partida).
- Os demais critérios; aceite em duas partidas; rede pública, lobby, contas (GDD §19).

## Success Criteria

### Measurable Outcomes

- **SC-110-001**: `cargo nextest run -p insurgencia-servidor --test rede` todo verde.
- **SC-110-002**: `materiais(coletor) >= 20` e `materiais(outro) == 0`.
- **SC-110-003**: Ambos os clientes `convergiu()`.
- **SC-110-004**: `./verify.sh` → `ALL STAGES OK`.
