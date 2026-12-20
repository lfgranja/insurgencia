# Feature Specification: Entrada pingada aplica gás na rede (109)

**Feature Branch**: `109-gas-escalonado-rede`
**Created**: 2026-12-20
**Status**: Concluído (2026-12-20)
**Input**: Critério do GDD §16.4: "Entrada pingada (acima de 5 s) aplica gás lacrimogêneo — 8 pontos de dano por segundo e expulsão após 3 s de exposição contínua — e não captura."

## User Scenarios & Testing

### User Story 1 - Entrada fora da janela não captura e arma o gás (Priority: P1)

Dois peers sinalizam dentro da janela de 150 ticks (menos que o necessário para iniciar). A janela expira e a tentativa vira escalonada. Uma terceira sinalização dentro da memória escalonada aplica gás: a vida dos sinalizadores cai (8/s) e eles são expulsos após 90 ticks de exposição.

**Acceptance Scenarios**:

1. **Given** 3 clientes na rede, **When** 2 sinalizam cedo e 1 sinaliza após a janela, **Then** `sincronias_iniciadas()` permanece 0.
2. **Then** `vida(peer) < VIDA_MAXIMA` para os três peers afetados.
3. **Then** todos os clientes convergem no hash do servidor.

### Edge Cases

- O timing da janela (5 s) e da memória escalonada (5 s) é do `sim`; o roteiro usa 5/10/200 ticks com folga.
- Expulsão após 90 ticks de exposição não é asserida em detalhe; a queda de vida é o sinal mensurável.

## Requirements

### Functional Requirements

- **FR-109-001**: `ServidorRede` DEVE expor `vida(peer_id)` somente-leitura.
- **FR-109-002**: A entrada fora da janela NÃO DEVE incrementar `sincronias_iniciadas`.
- **FR-109-003**: A sinalização dentro da memória escalonada DEVE aplicar gás (vida abaixo do máximo).
- **FR-109-004**: A convergência DEVE ser preservada; nenhum código de produção do `sim` muda.
- **FR-109-005**: Nenhum campo novo de protocolo.

### Key Entities

- `ServidorRede`, `Mundo.sinalizadores_escalonados`, `Jogador.vida`/`gas_lacrimogeneo_ticks`.

## Out of Scope

- Expulsão detalhada, escudo contra gás (tem testes no `sim`) e os demais critérios.
- Aceite em duas partidas; rede pública, lobby, contas (GDD §19).

## Success Criteria

### Measurable Outcomes

- **SC-109-001**: `cargo nextest run -p insurgencia-servidor --test rede` todo verde.
- **SC-109-002**: `sincronias_iniciadas() == 0` e vida abaixo do máximo nos três peers.
- **SC-109-003**: Todos os clientes `convergiu()`.
- **SC-109-004**: `./verify.sh` → `ALL STAGES OK`.
