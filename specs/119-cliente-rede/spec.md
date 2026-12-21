# Feature Specification: Cliente conecta ao servidor (119)

**Feature Branch**: `119-cliente-rede`
**Created**: 2026-12-20
**Status**: Draft
**Input**: Fase 2 do plano `fatia-jogavel-rede`: o cliente conecta (`--servidor`), espelha snapshots e renderiza.

## User Scenarios & Testing

### User Story 1 - Modo conectado no cliente (Priority: P1)

Com `--servidor <endereco>`, o cliente Bevy inicia um espectador compartilhado e, a cada frame, substitui o mundo renderizado pelo espelho autoritativo quando o tick avança; o avanço local é desligado. Sem a flag, o jogo solo permanece idêntico.

**Independent Test**: `cargo run -p insurgencia-cliente -- --minimizado --servidor 127.0.0.1:1` inicia sem panic (timeout esperado); `./verify.sh` verde.

**Acceptance Scenarios**:

1. **Given** `--servidor`, **When** o cliente inicia, **Then** o recurso `ModoRede` está ativo e `avancar_simulacao` não avança o mundo local.
2. **Given** o espelho com tick novo, **Then** `sincronizar_rede` substitui `Simulacao(Mundo)`.
3. **Given** a ausência da flag, **Then** o comportamento solo é idêntico (`ModoRede(None)`).

### Edge Cases

- Falha ao criar o espectador: imprime o erro e encerra limpo (`return`, sem panic).
- O resultado visual conectado é [NV] sem venue de captura nesta sessão.

## Requirements

### Functional Requirements

- **FR-119-001**: O cliente DEVE aceitar `--servidor <endereco>`.
- **FR-119-002**: Em rede, DEVE iniciar `EspectadorCompartilhado` e desligar o avanço local.
- **FR-119-003**: Em rede, DEVE aplicar o espelho ao mundo renderizado quando o tick avança.
- **FR-119-004**: Sem a flag, o comportamento DEVE ser idêntico ao atual.
- **FR-119-005**: Nenhuma regra do `sim` muda; nenhum campo novo de protocolo.

### Key Entities

- `ModoRede`, `EspectadorRede`, `Simulacao(Mundo)`, `avancar_simulacao`, `sincronizar_rede`.

## Out of Scope

- Entrada do jogador na rede (fase 3) e LAN/multi-máquina (fase 4).
- Captura visual do modo conectado (venue [NV] nesta sessão).

## Success Criteria

### Measurable Outcomes

- **SC-119-001**: `./verify.sh` → `ALL STAGES OK`.
- **SC-119-002**: O binário compila e inicia em modo conectado sem panic (smoke com timeout observado).
- **SC-119-003**: Nenhum teste do solo muda.
