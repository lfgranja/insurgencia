# Feature Specification: Crédito forjado no ponto de coleta (105)

**Feature Branch**: `105-ponto-coleta-forjado`
**Created**: 2026-12-20
**Status**: Draft
**Input**: Critério do GDD §16.4: "Um cliente que inventa Materiais sem passar pelo ponto tem o crédito recusado."

## User Scenarios & Testing

### User Story 1 - Coleta forjada é recusada e não credita Materiais (Priority: P1)

Um cliente modificado envia `coletar_ponto` com o destino exato do ponto de coleta, mas estando no spawn (5,66 m de distância; alcance 1,0 m). O servidor recusa com `DestinoInvalido` e nenhum Material é creditado, mesmo após tempo suficiente (120 ticks = 4 s) para um crédito legítimo de 3 s ter ocorrido.

**Independent Test**: `cargo nextest run -p insurgencia-servidor --test rede -E 'test(ponto_coleta_forjado)'`.

**Acceptance Scenarios**:

1. **Given** servidor semeado e dois clientes conectados, **When** o cliente modificado forja `coletar_ponto` no destino do ponto, **Then** recebe `destino ausente ou fora do ponto`.
2. **Given** a partida encerrada, **Then** `ServidorRede::materiais(peer)` do forjador é 0 e nenhum ciclo do ponto foi consumido.
3. **Given** a mesma partida, **Then** os dois clientes convergem no hash do servidor.

### Edge Cases

- O ponto semeado pode estar esgotado/em recarga? Não no início: `ciclos_restantes = CICLOS_ESTOQUE_PONTO`.
- 120 ticks (4 s) cobrem o ciclo de crédito de 3 s: a asserção de Materiais registra a ausência de crédito; o discriminante entre aceito e recusado é a recusa exata (a aplicação também recheca distância e ignoraria em silêncio).

## Requirements

### Functional Requirements

- **FR-105-001**: `ServidorRede` DEVE expor os Materiais de um peer, somente-leitura.
- **FR-105-002**: O servidor DEVE recusar `coletar_ponto` fora do alcance com `DestinoInvalido`, sem consumir ciclo do ponto.
- **FR-105-003**: Nenhum Material DEVE ser creditado ao forjador em 120 ticks.
- **FR-105-004**: A convergência dos clientes DEVE ser preservada.
- **FR-105-005**: Nenhum campo novo de protocolo.

### Key Entities

- `ServidorRede`: ganha `materiais(peer_id)`.
- `Mundo.pontos_coleta`/`Jogador.materiais`: observados, não alterados.

## Out of Scope

- A coleta legítima (exige o jogador chegar ao ponto; rota fora desta fatia).
- Os demais critérios do §16.4; rede pública, lobby, contas (GDD §19).

## Success Criteria

### Measurable Outcomes

- **SC-105-001**: O forjador recebe o código estável `destino ausente ou fora do ponto` (asserção por `contains`; é o único emissor no teste).
- **SC-105-002**: `materiais(peer)` = 0 para todos os peers ao fim.
- **SC-105-003**: Todos os clientes `convergiu()`.
- **SC-105-004**: `cargo nextest run -p insurgencia-servidor --test rede` todo verde.
- **SC-105-005**: `./verify.sh` → `ALL STAGES OK`.
