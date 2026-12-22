# Feature Specification: LAN virtualizada (127)

**Feature Branch**: `127-lan-virtual`
**Created**: 2026-12-22
**Status**: Concluído (2026-12-22)
**Input**: Provar o caminho de rede do modo conectado fora do loopback sem duas máquinas físicas.

## User Scenarios & Testing

### User Story 1 - Provar a LAN numa máquina (Priority: P1)

Um operador (ou agente) roda `scripts/aceite/lan_virtual.sh` e observa servidor e cliente em pilhas de rede separadas ligadas por um segmento Ethernet virtual, com o cliente convergindo para o servidor por 10.213.0.1 (não loopback).

**Independent Test**: `scripts/aceite/lan_virtual.sh` numa máquina com `unshare -rmn` permitido.

**Acceptance Scenarios**:

1. **Given** os binários de exemplo, **When** o script roda, **Then** o lado B mostra a rota por `veth1` e o cliente imprime `convergiu=true`.
2. **Given** o cliente não converge, **Then** o script sai != 0.
3. **Given** falta um binário, **Then** o script explica o build e sai 2.
4. **Given** a captura visual do cliente jogável pela veth, **Then** o PNG mostra o mundo conectado com HUD.

## Requirements

### Functional Requirements

- **FR-127-001**: O script DEVE montar dois netns ligados por veth sem privilégio (`unshare -rmn`) e rodar servidor num lado e cliente no outro.
- **FR-127-002**: O cliente DEVE conectar ao IP 10.213.0.1 (não loopback) e convergir.
- **FR-127-003**: O script DEVE propagar falha do cliente no código de saída.
- **FR-127-004**: `docs/ROTEIRO-TESTE-REDE.md` DEVE documentar a LAN virtual e declará-la distinta da LAN física.
- **FR-127-005**: A evidência DEVE registrar a rota do lado B, a saída do cliente e a captura do cliente conectado pela veth.
- **FR-127-006**: O script DEVE falhar com mensagem clara quando o ambiente não permitir namespaces.

## Success Criteria

- **SC-127-001**: `CLIENTE ... convergiu=true` com ticks > 0 conectado a 10.213.0.1.
- **SC-127-002**: `ip route get 10.213.0.1` no lado B mostra `dev veth1`.
- **SC-127-003**: `./verify.sh` verde no CI do ALVO.

## Assumptions

- `unshare -rmn` é permitido nesta máquina (verificado em 2026-12-22); kernels restritos falham com mensagem clara.
