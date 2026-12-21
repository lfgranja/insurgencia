# Feature Specification: Movimento do jogador na rede (121)

**Feature Branch**: `121-entrada-rede`
**Created**: 2026-12-21
**Status**: Draft
**Input**: Fase 3 do plano `fatia-jogavel-rede`: a entrada do jogador vira `Comando` na rede.

## User Scenarios & Testing

### User Story 1 - WASD no modo conectado envia movimento (Priority: P1)

No modo conectado, `mover_jogador` não muta o mundo local: acumula a intenção e enfileira `mover` na `FilaComandos` a cada 0,5 m de deslocamento; o cliente de rede envia ao servidor autoritativo, que valida e aplica. O espelho exibe o resultado.

**Independent Test**: `cargo nextest run -p insurgencia-servidor -p insurgencia-rede -E 'test(espectador_compartilhado_fila)'` + smoke do cliente.

**Acceptance Scenarios**:

1. **Given** um cliente conectado com fila, **When** o jogador pressiona uma tecla de movimento, **Then** a fila recebe no máximo 1 `mover` a cada 6 ticks do espelho, com destino a 0,4 m da posição autoritativa.
2. **Given** o servidor, **Then** o comando é validado e aplicado (teste no crate `rede`).
3. **Given** o modo solo, **Then** `mover_jogador` não muda de comportamento (fila `None`).

### Edge Cases

- Fila ausente (solo): caminho atual intacto.
- Destino inválido: validado pelo servidor (o cliente não valida localmente no modo conectado).

## Requirements

### Functional Requirements

- **FR-121-001**: `EspectadorCompartilhado` DEVE ter variante com `FilaComandos` (`novo_com_fila`).
- **FR-121-002**: No modo conectado, `mover_jogador` DEVE enfileirar `mover` em vez de agendar localmente.
- **FR-121-003**: O envio DEVE ser limitado a um comando a cada 6 ticks do espelho, de 0,4 m, com base na posição autoritativa do espelho (nunca na intenção local em pixels).
- **FR-121-004**: Sem fila, o comportamento DEVE ser idêntico ao atual.
- **FR-121-005**: Nenhuma regra do `sim` muda; nenhum campo novo de protocolo.

### Key Entities

- `FilaJogador`, `UltimoEnvioMovimento`, `EspectadorCompartilhado`, `mover_jogador`.

## Out of Scope

- Habilidades na fila (barreira, coleta, escudo, ...).
- LAN (fase 4) e o aceite visual [NV].

## Success Criteria

### Measurable Outcomes

- **SC-121-001**: `./verify.sh` → `ALL STAGES OK`.
- **SC-121-002**: Teste no crate `rede` prova que o espectador com fila aplica o comando no servidor.
- **SC-121-003**: Smoke do cliente conectado sem panic.
