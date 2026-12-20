# Feature Specification: Roteiro determinístico no cliente de teste (106)

**Feature Branch**: `106-roteiro-cliente-rede`
**Created**: 2026-12-20
**Status**: Draft
**Input**: O aceite do §16.4 exige posicionar jogadores e agir no tempo certo; o cliente de teste só oscila em x. Sem roteiro, a coleta legítima (e os critérios de ilha seguintes) não são exercitáveis na rede.

## User Scenarios & Testing

### User Story 1 - Roteiro determinístico no cliente de teste (Priority: P1)

O cliente de teste aceita um roteiro ordenado de passos `(tick, ação, destino)`; cada passo é enviado uma única vez quando o espelho alcança o tick, e o mover padrão é desativado enquanto há roteiro.

**Independent Test**: `cargo nextest run -p insurgencia-servidor --test rede -E 'test(coleta_legitima)'`.

**Acceptance Scenarios**:

1. **Given** um roteiro de 6 waypoints e um `coletar_ponto`, **When** a partida roda, **Then** cada passo é enviado na ordem e uma só vez.
2. **Given** o roteiro terminado, **Then** o cliente não volta a se mover sozinho.

### User Story 2 - Coleta legítima credita Materiais (Priority: P1)

Percorrendo a rota até o ponto e coletando, o servidor credita 5 Materiais ao coletor após o ciclo de 3 s; o outro peer permanece com 0.

**Acceptance Scenarios**:

1. **Given** o coletor no ponto com coleta iniciada, **When** 90 ticks passam, **Then** `materiais(coletor) >= 5`.
2. **Given** o outro cliente, **Then** `materiais(outro) == 0`.
3. **Given** a partida, **Then** os dois clientes convergem no hash do servidor.

## Requirements

### Functional Requirements

- **FR-106-001**: `ClienteRede` DEVE aceitar um roteiro opcional de `PassoRoteiro { tick, acao, destino }`.
- **FR-106-002**: Com roteiro, o mover padrão DEVE ser desativado e cada passo enviado uma única vez, em ordem, quando o tick do espelho o alcança.
- **FR-106-003**: O teste de aceite DEVE chegar ao ponto de coleta e coletar legitimamente.
- **FR-106-004**: `materiais(coletor)` DEVE ser ≥ 5 e `materiais(outro)` = 0.
- **FR-106-005**: A convergência de hash DEVE ser preservada; nenhum campo novo de protocolo.

### Key Entities

- `PassoRoteiro`/`ClienteRede`: roteiro e envio.
- `ServidorRede::materiais`: observação do crédito.

## Out of Scope

- Os demais critérios do §16.4 (placas, vitória) e o aceite em duas partidas.
- Rede pública, lobby, contas (GDD §19).

## Success Criteria

### Measurable Outcomes

- **SC-106-001**: Todos os testes de rede verdes, incluindo `coleta_legitima_por_roteiro_credita_materiais`.
- **SC-106-002**: `materiais(coletor) >= 5` e `materiais(outro) == 0`.
- **SC-106-003**: Ambos os clientes `convergiu()`.
- **SC-106-004**: `./verify.sh` → `ALL STAGES OK`.
