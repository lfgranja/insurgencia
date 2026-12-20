# Feature Specification: Mundo-semente do protótipo na fatia de rede (104)

**Feature Branch**: `104-mundo-semeado-rede`
**Created**: 2026-12-20
**Status**: Draft
**Input**: Limitação registrada no ciclo 103: o mundo da fatia de rede é `Mundo::new()` sem ilhas, então critérios do §16.4 ligados a ilhas não são exercitáveis de forma não vazia.

## User Scenarios & Testing

### User Story 1 - A rede roda o mundo-semente do protótipo (Priority: P1)

O servidor autoritativo e o espelho do cliente de teste podem ser semeados com `sim::semear_espelho_local` (4 ilhas, 1 Súdito, 3 Nós, 3 alavancas da Ilha Topo, 1 ponto de coleta) antes do primeiro tick, e continuam convergindo no hash a cada tick.

**Independent Test**: `cargo nextest run -p insurgencia-servidor --test rede -E 'test(mundo_semeado)'` e observar convergência.

**Acceptance Scenarios**:

1. **Given** servidor e dois clientes semeados antes do primeiro tick, **When** a partida roda, **Then** todos os clientes convergem no hash do servidor.
2. **Given** os testes existentes, **When** a semeadura é opcional e não usada, **Then** os 12 testes continuam verdes, sem mudança de comportamento.

### User Story 2 - Captura forjada sobre ilha real não captura (Priority: P1)

Com o mundo semeado, um cliente modificado forja `sinalizar_alavanca` no spawn (a 1,5 m da alavanca 2, dentro do alcance, fora da ordem esperada). O servidor processa a tentativa, mas a sequência da Ilha Topo não avança nem captura.

**Acceptance Scenarios**:

1. **Given** a Ilha Topo semeada e neutra, **When** o cliente modificado forja a captura, **Then** `progresso` da ilha 1 permanece 0 e nenhuma ilha está capturada ao fim.
2. **Given** a mesma partida, **Then** os dois clientes convergem (o espelho reflete o mundo semeado).
3. **Given** o cenário do 103 (mundo vazio), **Then** o teste existente permanece inalterado e verde.

## Requirements

### Functional Requirements

- **FR-104-001**: `ServidorRede` e `ClienteRede` DEVEM expor semeadura opt-in do mundo-semente (`semear`), aplicada antes do primeiro tick.
- **FR-104-002**: A convergência de hash por tick DEVE ser preservada com o mundo semeado.
- **FR-104-003**: `ServidorRede` DEVE expor o progresso das sequências de alavanca por ilha para asserção.
- **FR-104-004**: Nenhum campo novo de protocolo: a semeadura é local e determinística nas duas pontas.
- **FR-104-005**: Os testes existentes NÃO DEVEM mudar de comportamento.

### Key Entities

- `ServidorRede`/`ClienteRede`: ganham `semear()`; servidor ganha leitura de progresso.
- `Mundo`: mundo-semente determinístico via `sim::semear_espelho_local`.

## Out of Scope

- Transportar estado de ilha no snapshot (protocolo v3) - desnecessário enquanto a semeadura local for idêntica nas pontas.
- Demais critérios do §16.4 em duas partidas.
- Rede pública, lobby, contas (GDD §19).

## Success Criteria

### Measurable Outcomes

- **SC-104-001**: `cargo nextest run -p insurgencia-servidor --test rede` → todos os testes verdes, incluindo o novo.
- **SC-104-002**: No teste novo, `progresso` da ilha 1 = 0 ao fim e `ilhas_capturadas()` vazio.
- **SC-104-003**: `./verify.sh` → `ALL STAGES OK`.
