# Feature Specification: Vitória completa na rede (117)

**Feature Branch**: `117-vitoria-rede`
**Created**: 2026-12-20
**Status**: Concluído (2026-12-20)
**Input**: GDD §6.2/§16.4: 3 Nós convertidos + pulso final = Autogestão estabelecida (vitória declarada pelo servidor).

## User Scenarios & Testing

### User Story 1 - Três Nós convertidos declaram a vitória (Priority: P1)

Um cliente vai ao Nó 1, sobe ao nível 3, canaliza; move ao Nó 2 e canaliza; move ao Nó 3 e canaliza. No pulso seguinte o servidor zera a Resistência e declara vitória.

**Independent Test**: `cargo nextest run -p insurgencia-servidor --test rede -E 'test(vitoria_completa)'`.

**Acceptance Scenarios**:

1. **Given** os 3 Nós semeados, **When** os três canais de 20 s completam, **Then** `vitoria()` é verdadeiro e `resistencia_ideologica() == 0`.
2. **Then** os Nós aparecem convertidos em `nos_estado()`.
3. **Given** a vitória declarada, **Then** os clientes convergem (o servidor só encerra no `ticks_alvo`).

### Edge Cases

- Movers entre canais só depois da conversão do Nó anterior (mover limpa o alvo e pausa a canalização; margem de ~70 ticks).
- Teste longo (~130 s); o limite de passos derivado (112) o viabiliza.

## Requirements

### Functional Requirements

- **FR-117-001**: `ServidorRede` DEVE expor `vitoria()` somente-leitura.
- **FR-117-002**: O teste DEVE converter os 3 Nós em sequência.
- **FR-117-003**: Ao fim, `vitoria()` verdadeiro e Resistência 0.
- **FR-117-004**: Nenhum cliente DEVE divergir; nenhum código de produção do `sim` muda.
- **FR-117-005**: Nenhum campo novo de protocolo.

### Key Entities

- `ServidorRede`, `Mundo.resultado`/`resistencia_ideologica`/`nos`.

## Out of Scope

- Aceite dos 18 critérios em duas partidas consecutivas.
- Jogabilidade no cliente Bevy.

## Success Criteria

### Measurable Outcomes

- **SC-117-001**: `cargo nextest run -p insurgencia-servidor --test rede` todo verde.
- **SC-117-002**: `vitoria()` verdadeiro e `resistencia_ideologica() == 0`.
- **SC-117-003**: `./verify.sh` → `ALL STAGES OK`.
