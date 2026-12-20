# Feature Specification: Esgotamento e recusa na recarga do ponto (110)

**Feature Branch**: `110-recarga-ponto-rede`
**Created**: 2026-12-20
**Status**: Concluído (2026-12-20)
**Input**: Critério do GDD §16.4 (Ilha Inferior): o ponto esgota após 3 ciclos e recarrega em 20 s.

## User Scenarios & Testing

### User Story 1 - Esgotamento após três ciclos e recusa durante a recarga (Priority: P1)

O coletor chega ao ponto e coleta continuamente: recebe 15 Materiais (3 ciclos), o ponto esgota e entra em recarga; uma nova tentativa de coleta durante a recarga é recusada e não credita.

**Independent Test**: `cargo nextest run -p insurgencia-servidor --test rede -E 'test(ponto_esgota)'`.

**Acceptance Scenarios**:

1. **Given** o ponto semeado com estoque 3, **When** o coletor coleta continuamente, **Then** `materiais(coletor)` = 15.
2. **Given** o estoque esgotado, **Then** `ponto_coleta(1)` = `(0, recarga > 0)`.
3. **Given** uma tentativa após esgotar, **Then** nenhum Material extra é creditado.
4. **Then** nenhum cliente diverge (hash conferido por tick).

### Edge Cases

- A duração exata de 20 s da recarga é provada por `crates/sim/tests/simulacao.rs`; aqui só o esgotamento e a recusa são observados na rede.
- O 4º ciclo após a recarga fica fora desta fatia (lag de espelho em partidas longas tornava a espera frágil).

## Requirements

### Functional Requirements

- **FR-110-001**: `ServidorRede` DEVE expor `ponto_coleta(id) -> Option<(ciclos_restantes, recarga_ticks)>`.
- **FR-110-002**: Após 3 ciclos, o estoque DEVE ser 0 e a recarga DEVE estar ativa.
- **FR-110-003**: A coleta durante a recarga NÃO DEVE creditar Materiais.
- **FR-110-004**: Nenhum cliente DEVE divergir; nenhum código de produção do `sim` muda.
- **FR-110-005**: Nenhum campo novo de protocolo.

### Key Entities

- `ServidorRede`, `Mundo.pontos_coleta`.

## Out of Scope

- Duração exata da recarga (teste do `sim`) e o 4º ciclo pós-recarga.
- Os demais critérios; aceite em duas partidas; rede pública, lobby, contas (GDD §19).

## Success Criteria

### Measurable Outcomes

- **SC-110-001**: `cargo nextest run -p insurgencia-servidor --test rede` todo verde.
- **SC-110-002**: `materiais(coletor) == 15`, `ponto_coleta(1)` com estoque 0 e recarga > 0.
- **SC-110-003**: `divergiu.is_none()` nos dois clientes.
- **SC-110-004**: `./verify.sh` → `ALL STAGES OK`.
