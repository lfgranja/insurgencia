# Feature Specification: Fila de comandos externa no cliente de rede (120)

**Feature Branch**: `120-fila-comandos`
**Created**: 2026-12-21
**Status**: Concluído (2026-12-21)
**Input**: Fase 3 do plano `fatia-jogavel-rede`: a entrada do jogador precisa entregar comandos à thread de rede.

## User Scenarios & Testing

### User Story 1 - Comando da fila é aplicado pelo servidor (Priority: P1)

Uma `FilaComandos` compartilhável recebe `(acao, destino)` de fora da thread; o cliente de rede a consome um comando por frame (substituindo o mover padrão) e o servidor autoritativo aplica.

**Independent Test**: `cargo nextest run -p insurgencia-servidor -p insurgencia-rede -E 'test(fila_de_comandos)'`.

**Acceptance Scenarios**:

1. **Given** um cliente com fila, **When** a fila recebe `mover (0.5, 0.3)`, **Then** a posição final do espelho é `(0.5, 0.3)` (o mover padrão oscilaria em x).
2. **Then** o cliente converge no hash do servidor.
3. **Given** fila vazia presente, **Then** o mover padrão fica desativado.

### Edge Cases

- Fila ausente: comportamento atual idêntico.
- Fila com vários comandos: um por frame, em ordem.

## Requirements

### Functional Requirements

- **FR-120-001**: `insurgencia-rede` DEVE expor `FilaComandos` (`Send + Sync`, clonável) com `enviar` e `proximo`.
- **FR-120-002**: `ClienteRede::novo_com_fila` DEVE consumir a fila quando presente, um comando por frame.
- **FR-120-003**: Com fila presente, o mover padrão NÃO DEVE rodar.
- **FR-120-004**: O teste DEVE provar aplicação pela posição final distinta.
- **FR-120-005**: Nenhuma regra do `sim` muda; nenhum campo novo de protocolo.

### Key Entities

- `FilaComandos`, `ClienteRede`, `EstadoCliente`.

## Out of Scope

- Ligar o teclado do cliente Bevy à fila (próximo ciclo).
- LAN e os demais critérios.

## Success Criteria

### Measurable Outcomes

- **SC-120-001**: `cargo nextest run -p insurgencia-servidor -p insurgencia-rede` todo verde.
- **SC-120-002**: Posição final do espelho = destino da fila.
- **SC-120-003**: `./verify.sh` → `ALL STAGES OK`.
