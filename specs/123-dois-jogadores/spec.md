# Feature Specification: Dois jogadores agindo na rede (123)

**Feature Branch**: `123-dois-jogadores`
**Created**: 2026-12-21
**Status**: Draft
**Input**: GDD §16.4: dois clientes na mesma partida, com o servidor validando as intenções de ambos.

## User Scenarios & Testing

### User Story 1 - Comandos simultâneos de dois peers (Priority: P1)

Dois clientes conectados seguem rotas distintas no mesmo mundo autoritativo; cada comando é aplicado ao peer que o enviou, sem interferência, e cada espelho converge.

**Independent Test**: `cargo nextest run -p insurgencia-servidor -p insurgencia-rede -E 'test(dois_jogadores_agem_na_rede)'`.

**Acceptance Scenarios**:

1. **Given** dois clientes conectados, **When** cada um move para um destino diferente por volta do mesmo tick do espelho, **Then** o espelho de A termina em (0.5, 0) e o de B em (0, 0.5) (sem barreira; a não interferência não depende do tick exato).
2. **Then** ambos convergem no hash do servidor.
3. **Given** um comando aplicado ao peer errado, **Then** as posições estariam trocadas e o teste falharia.

### Edge Cases

- A ordem de conexão varia; as rotas são por peer e a asserção é por posição, não por id.

## Requirements

### Functional Requirements

- **FR-123-001**: O teste DEVE usar dois clientes com rotas distintas.
- **FR-123-002**: Cada espelho DEVE terminar na posição da própria rota.
- **FR-123-003**: Ambos DEVEM convergir.
- **FR-123-004**: Nenhum código de produção muda; nenhum campo novo de protocolo.

### Key Entities

- `ClienteRede` (roteiro), `ServidorRede`, `ResultadoCliente.posicao_final`.

## Out of Scope

- LAN física (2 máquinas) e interação de habilidades entre jogadores.
- Aceite em duas partidas; rede pública, lobby, contas (GDD §19).

## Success Criteria

### Measurable Outcomes

- **SC-123-001**: `cargo nextest run -p insurgencia-servidor -p insurgencia-rede` todo verde.
- **SC-123-002**: Posições finais (0.5, 0) e (0, 0.5), distintas.
- **SC-123-003**: `./verify.sh` → `ALL STAGES OK`.
