# Feature Specification: Captura legítima da Ilha Topo pela rede (107)

**Feature Branch**: `107-captura-topo-rede`
**Created**: 2026-12-20
**Status**: Concluído (2026-12-20)
**Input**: Critério do GDD §16.4: "A sequência correta das três alavancas em até 45 s captura a ilha e emite o evento ao servidor."

## User Scenarios & Testing

### User Story 1 - Sequência correta das alavancas captura a Ilha Topo (Priority: P1)

Um cliente segue um roteiro de 7 waypoints (≤ 0,9 m, respeitando `LIMITE_MOVIMENTO_M = 1.0`) até perto de cada alavanca da Ilha Topo e envia `sinalizar_alavanca` na ordem 1→2→3; o servidor autoritativo marca a ilha como capturada.

**Independent Test**: `cargo nextest run -p insurgencia-servidor --test rede -E 'test(captura_legitima_da_ilha_topo)'`.

**Acceptance Scenarios**:

1. **Given** o mundo semeado e o cliente no alcance (≤ 2,0 m) da alavanca esperada, **When** envia `sinalizar_alavanca`, **Then** o progresso da ilha avança.
2. **Given** as três ativações em ordem dentro das janelas (240 ticks por ativação, 1350 no total), **Then** `ilhas_capturadas()` contém a ilha 1.
3. **Given** a mesma partida, **Then** os dois clientes convergem no hash do servidor.

### Edge Cases

- O cliente de teste para em pontos cuja alavanca mais próxima é inequívoca nos pontos escolhidos (0,36 m da alvo; a não-alvo mais próxima a 1,58 m).
- O outro cliente nunca envia `sinalizar_alavanca`; não interfere.

## Requirements

### Functional Requirements

- **FR-107-001**: O teste DEVE percorrer as três alavancas em ordem via roteiro e sinalizá-las no alcance.
- **FR-107-002**: `ServidorRede::ilhas_capturadas()` DEVE conter a ilha 1 ao fim.
- **FR-107-003**: `progresso_alavancas()` DEVE registrar `(1, 3)`.
- **FR-107-004**: A convergência DEVE ser preservada e nenhum código de produção DEVE mudar.
- **FR-107-005**: As ativações DEVEM respeitar as janelas do `sim` (240/1350 ticks).

### Key Entities

- `ServidorRede`/`ClienteRede` (roteiro, 106) e `Mundo.desafios_alavanca`.

## Out of Scope

- Captura das demais ilhas e condição de vitória na rede.
- Aceite em duas partidas; rede pública, lobby, contas (GDD §19).

## Success Criteria

### Measurable Outcomes

- **SC-107-001**: Todos os testes de rede verdes, incluindo `captura_legitima_da_ilha_topo_pela_rede`.
- **SC-107-002**: `ilhas_capturadas()` contém 1 e `progresso_alavancas()` contém `(1, 3)`.
- **SC-107-003**: Ambos os clientes `convergiu()`.
- **SC-107-004**: `./verify.sh` → `ALL STAGES OK`.
