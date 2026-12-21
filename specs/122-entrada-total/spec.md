# Feature Specification: Toda a entrada do jogador na rede (122)

**Feature Branch**: `122-entrada-total`
**Created**: 2026-12-21
**Status**: Draft
**Input**: Fase 3 do plano `fatia-jogavel-rede`: as teclas do jogador viram `Comando` na rede (habilidades inclusive).

## User Scenarios & Testing

### User Story 1 - Comandos locais são encaminhados à fila (Priority: P1)

No modo conectado, um sistema em `PostUpdate` drena `Mundo.comandos_pendentes` (toda a entrada local: movimento, barreira, coleta, escudo, ...) para a `FilaComandos`, que o cliente de rede envia ao servidor autoritativo. Sem fila (solo), nada muda.

**Independent Test**: `cargo nextest run -p insurgencia-cliente --lib -E 'test(drenar_entrada)'`.

**Acceptance Scenarios**:

1. **Given** uma `Mundo` com 2 comandos pendentes e uma fila, **When** `drenar_entrada` roda, **Then** a fila contém os 2 na ordem e a fila local fica vazia.
2. **Given** o cliente conectado, **Then** o sistema `encaminhar_entrada` roda em `PostUpdate` (após os sistemas de entrada e antes da próxima sincronização).
3. **Given** o modo solo, **Then** `FilaJogador` é `None` e o caminho local é idêntico.

### Edge Cases

- O movimento tem o ramo próprio com throttle (121); os demais comandos passam pelo drenador.
- Ordem preservada por `VecDeque` → `FilaComandos`.

## Requirements

### Functional Requirements

- **FR-122-001**: `drenar_entrada(&mut VecDeque<Comando>, &FilaComandos) -> usize` DEVE existir na lib do cliente, pura e testada.
- **FR-122-002**: `encaminhar_entrada` DEVE rodar em `PostUpdate` e só agir com `FilaJogador(Some)`.
- **FR-122-003**: O comportamento solo NÃO DEVE mudar.
- **FR-122-004**: Nenhum código do `sim` muda; nenhum campo novo de protocolo.
- **FR-122-005**: A ordem dos comandos DEVE ser preservada.

### Key Entities

- `drenar_entrada`, `encaminhar_entrada`, `FilaJogador`, `Mundo.comandos_pendentes`.

## Out of Scope

- Confirmar visualmente as habilidades conectadas [NV].
- Fase 4 (LAN).

## Success Criteria

### Measurable Outcomes

- **SC-122-001**: `cargo nextest run -p insurgencia-cliente` todo verde.
- **SC-122-002**: `./verify.sh` → `ALL STAGES OK`.
- **SC-122-003**: O teste unitário cobre ordem, esvaziamento e fila.
