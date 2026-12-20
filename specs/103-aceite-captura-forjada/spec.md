# Feature Specification: Aceite §16.4 — captura forjada recusada e ilha neutra (103)

**Feature Branch**: `103-aceite-captura-forjada`
**Created**: 2026-12-20
**Status**: Draft
**Input**: Critério do aceite MVP do GDD §16.4: "Um cliente modificado que solicita 'capturar ilha' sem condição prévia recebe recusa, e a ilha permanece neutra."

## User Scenarios & Testing

### User Story 1 - Cliente modificado tenta capturar ilha sem pré-condição (Priority: P1)

Um cliente adulterado envia ao servidor autoritativo a ação real de captura
(`sinalizar_alavanca`) estando longe de qualquer alavanca. O servidor recusa com
o código estável `alavanca fora de alcance`, nada replica, e a ilha permanece
neutra ao fim da partida.

**Why this priority**: é o critério do §16.4 que distingue uma ação *inexistente*
(já coberta) de uma ação *existente porém injustificada* — a forja que importa.

**Independent Test**: rodar `cargo nextest run -p insurgencia-servidor --test rede -E 'test(captura_forjada)'` e observar recusa, zero replicação e zero ilhas capturadas.

**Acceptance Scenarios**:

1. **Given** dois clientes conectados e a Ilha Topo neutra, **When** o cliente modificado envia `sinalizar_alavanca` fora do alcance de alavanca, **Then** recebe `alavanca fora de alcance` e o comando não é replicado.
2. **Given** a partida encerrada, **When** o servidor é inspecionado, **Then** nenhuma ilha de alavanca está capturada. **Limitação**: o mundo da fatia de rede é `Mundo::new()` sem ilhas semeadas; esta asserção é uma guarda estrutural, não prova de que uma captura possível foi impedida (o snapshot da rede não transporta estado de ilha).
3. **Given** o mesmo cenário sem a forja, **When** os clientes normais jogam, **Then** ambos convergem no hash do servidor sem divergência.

### Edge Cases

- O cliente forjado ainda precisa convergir no hash (a recusa não o derruba).
- O construtor histórico `ClienteRede::novo(..., forjado: bool)` continua enviando a ação inexistente `nao_existe` (compatibilidade dos testes existentes).

## Requirements

### Functional Requirements

- **FR-103-001**: `ClienteRede` DEVE aceitar um comando forjado configurável (ação + destino opcional), mantendo `novo(..., forjado: bool)` como atalho para `nao_existe`.
- **FR-103-002**: `ServidorRede` DEVE expor somente-leitura o conjunto de ilhas de alavanca capturadas (`Mundo.desafios_alavanca`).
- **FR-103-003**: O servidor DEVE recusar `sinalizar_alavanca` sem alavanca ao alcance com o código estável `AlavancaForaDeAlcance` e NÃO replicar o comando.
- **FR-103-004**: A recusa NÃO pode alterar o mundo. Enquanto o snapshot da rede não carregar estado de ilha (o mundo da fatia é vazio), a neutralidade é uma guarda estrutural registrada como limitação, não uma prova de captura impedida.
- **FR-103-005**: Os clientes normais e o forjado DEVEM convergir no hash do servidor (sem divergência).

### Key Entities

- `ClienteRede`: cliente de teste em loopback; agora com forja parametrizável.
- `ServidorRede`: servidor autoritativo; agora com leitura das ilhas capturadas.
- `ResultadoCliente`: recusas estáveis, replicação de forjados, convergência.

## Out of Scope

- O aceite completo dos 18 critérios do §16.4 em duas partidas consecutivas (este é um critério).
- Prova de neutralidade de ilha *povoada*: o protocolo da rede não transporta estado de ilha e o mundo da fatia é `Mundo::new()`; reabrir quando o snapshot carregar ilhas.
- Captura de ilha pela via legítima (alavancas em ordem) no cenário de aceite.
- Exposição pública, lobby, contas, matchmaking (GDD §19).

## Success Criteria

### Measurable Outcomes

- **SC-103-001**: O cliente modificado recebe exatamente `alavanca fora de alcance` em `recusas`.
- **SC-103-002**: `forjados_replicados == 0` no cliente modificado.
- **SC-103-003**: `servidor.ilhas_capturadas()` vazio ao fim da partida (guarda estrutural; ver limitação).
- **SC-103-004**: Todos os clientes com `convergiu() == true`.
- **SC-103-005**: `./verify.sh` imprime `ALL STAGES OK` no head do PR.
