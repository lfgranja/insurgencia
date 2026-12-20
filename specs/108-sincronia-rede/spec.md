# Feature Specification: Sincronia da Ilha Meio na rede (108)

**Feature Branch**: `108-sincronia-rede`
**Created**: 2026-12-20
**Status**: Concluído (2026-12-20)
**Input**: Critérios do GDD §16.4 (Ilha Meio): a janela de 5 s trava as placas com jogadores distintos; um único jogador ocupando as duas não captura.

## User Scenarios & Testing

### User Story 1 - Três peers distintos iniciam a sincronia (Priority: P1)

Três clientes enviam `sinalizar_sincronia` dentro da janela de 150 ticks e o servidor registra uma sincronia iniciada.

**Acceptance Scenarios**:

1. **Given** 3 clientes conectados, **When** cada um sinaliza uma vez, **Then** `sincronias_iniciadas() == 1` e todos convergem.

### User Story 2 - Um único peer repetindo não inicia (Priority: P1)

Um cliente envia `sinalizar_sincronia` três vezes na mesma janela; o conjunto de sinalizadores é por peer distinto, então nada inicia (um contador cego chegaria a 3).

**Acceptance Scenarios**:

1. **Given** 1 cliente, **When** ele sinaliza duas vezes dentro da janela, **Then** `sincronias_iniciadas() == 0` e ele converge.

### Edge Cases

- O `sim` não modela placas posicionais; a regra observável é a contagem de peers distintos (regra de produção). Isto é registrado, não mudado.
- Sinalização após a janela expirar entra na tentativa escalonada (gás); fora desta fatia.

## Requirements

### Functional Requirements

- **FR-108-001**: `ServidorRede` DEVE expor `sincronias_iniciadas()` somente-leitura.
- **FR-108-002**: Com 3 peers distintos sinalizando, a sincronia DEVE iniciar exatamente uma vez.
- **FR-108-003**: Com 1 peer sinalizando três vezes, a sincronia NÃO DEVE iniciar (contador cego chegaria a 3).
- **FR-108-004**: A convergência dos clientes DEVE ser preservada; nenhum código de produção do `sim` muda.
- **FR-108-005**: Nenhum campo novo de protocolo.

### Key Entities

- `ServidorRede`, `Mundo.sincronias_iniciadas`/`sinalizadores_sincronia`.

## Out of Scope

- Placas posicionais (não existem no `sim` Rust) e gás da entrada escalonada (já tem testes próprios no sim).
- Os demais critérios; aceite em duas partidas; rede pública, lobby, contas (GDD §19).

## Success Criteria

### Measurable Outcomes

- **SC-108-001**: `cargo nextest run -p insurgencia-servidor --test rede` todo verde.
- **SC-108-002**: 3 peers → 1; 1 peer repetindo → 0.
- **SC-108-003**: Ambos os cenários com clientes `convergiu()`.
- **SC-108-004**: `./verify.sh` → `ALL STAGES OK`.
