# Feature Specification: Ouro do time e Escambo

**Feature Branch**: `feature/096-ouro-escambo`
**Created**: 2026-12-18
**Status**: Implementado no protótipo
**Input**: GDD §10.7 (Aliança Mercantil Q) e §11; backlog do ROADMAP.

## User Scenarios & Testing

### User Story 1 - Trocar Ouro por recursos no posto neutro (P1)

Como jogador da Aliança Mercantil, quero trocar 20 de Ouro do time por 15 Materiais ou
15 Suprimentos junto a um posto neutro, para abastecer a Comuna sem voltar à base.

**Why this priority**: é a única forma de gastar Ouro e o primeiro loop econômico do Delta.

**Independent Test**: em um mundo com Ouro e um ponto de coleta, `escambo_materiais`
credita 15 Materiais e debita 20 de Ouro; `escambo_suprimentos` faz o mesmo com Suprimentos.

**Acceptance Scenarios**:
1. **Given** 20 de Ouro e um ponto de coleta a ≤3 m, **When** `escambo_materiais`, **Then** Ouro=0, Materiais+15 e recarga=240 ticks.
2. **Given** 19 de Ouro, **When** `escambo_materiais`, **Then** recusa `SaldoInsuficiente` e nada muda.
3. **Given** recarga ativa, **When** novo `escambo`, **Then** recusa `EscamboEmRecarga`.
4. **Given** destino sem ponto de coleta ou jogador a >3 m, **Then** recusa `DestinoInvalido`.

### User Story 2 - Ganhar Ouro ao abater PNJ (P2)

Como jogador, quero que abater um defensor renda Ouro ao time, para alimentar o Escambo.

**Acceptance Scenarios**:
1. **Given** um PNJ com 1 de vida, **When** `atacar_pnj` o abate, **Then** Ouro+12 uma única vez.
2. Danos que não abatem não creditam Ouro.

### Edge Cases
- Troca exatamente no limite de 3 m é aceita; acima é recusada.
- Um escambo por jogador por tick (conjunto do tick).
- Ouro nunca fica negativo (o débito só ocorre após validação).

## Requirements

### Functional Requirements
- **FR-096-1**: `Mundo` expõe `ouro: i64` (reserva do time) e o hash cobre o valor.
- **FR-096-2**: `atacar_pnj` credita `OURO_POR_ABATE_PNJ` (12) ao time quando o PNJ é abatido.
- **FR-096-3**: `escambo_materiais`/`escambo_suprimentos` exigem destino em ponto de coleta a ≤3 m do jogador, 10 de Fôlego, 20 de Ouro e recarga zerada.
- **FR-096-4**: A troca debita 20 de Ouro do time, credita 15 do recurso escolhido e inicia recarga de 240 ticks; recusada, não altera nada.
- **FR-096-5**: Recusas são tipadas (`DestinoInvalido`, `FolegoInsuficiente`, `SaldoInsuficiente`, `EscamboEmRecarga`) e o servidor herda a validação de `ACOES_PERMITIDAS`/`validar_comando`.
- **FR-096-6**: Determinismo preservado: nenhuma ordem de `HashMap`, nenhum relógio/aleatoriedade.

### Key Entities
- **Mundo.ouro**: reserva de Ouro do time, `i64`, serializada no hash.
- **Jogador.escambo_recarga_ticks**: recarga da skill, `i64`, serializada no hash do jogador.
- **PontoColeta**: posto neutro já existente; o destino do Escambo precisa coincidir com um.

## Success Criteria
- SC-096-1: `./verify.sh` ALL STAGES OK com a suíte completa verde.
- SC-096-2: Dois mundos idênticos que diferem só em `ouro` têm hashes diferentes.
- SC-096-3: 30 ações em `ACOES_PERMITIDAS`, 23 exigindo destino.

## Assumptions
- Abate de PNJ ≙ Súdito inimigo (12 de Ouro) `[HIPÓTESE]`; reserva única de time no protótipo.
- Execução de 0,5 s do GDD é adaptada para aplicação instantânea no tick `[HIPÓTESE]`/protótipo.
