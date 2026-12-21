# Feature Specification: Cliente espectador na rede (116)

**Feature Branch**: `116-espectador-rede`
**Created**: 2026-12-20
**Status**: Concluído (2026-12-20)
**Input**: Fase 2 do assess `fatia-jogavel-rede`: o cliente jogável precisa conectar, espelhar e renderizar; a peça de rede é um cliente somente-recepção com espelho acessível.

## User Scenarios & Testing

### User Story 1 - Espectador conecta e espelha sem enviar comandos (Priority: P1)

Um cliente conecta ao servidor autoritativo em modo somente-recepção, aplica os snapshots em um `Mundo` espelhado, confere o hash por tick e expõe o espelho para leitura.

**Independent Test**: `cargo nextest run -p insurgencia-servidor -p insurgencia-rede -E 'test(espectador)'`.

**Acceptance Scenarios**:

1. **Given** o servidor em loopback com 1 jogador esperado, **When** o espectador conecta, **Then** ele aplica todos os ticks e converge.
2. **Then** `comandos_aplicados == 0` (nada foi enviado por ele).
3. **Then** `mundo().tick == ticks_alvo` ao fim.

### Edge Cases

- Variante com token do espectador fica para o próximo ciclo (não existe nesta fatia).
- O espelho não expõe mutação: `mundo()` devolve `&Mundo`.

## Requirements

### Functional Requirements

- **FR-116-001**: `ClienteRede` DEVE ter um construtor de espectador que suprime todo envio de comandos.
- **FR-116-002**: `ClienteRede::mundo()` DEVE expor o espelho somente-leitura.
- **FR-116-003**: O espectador NÃO DEVE enviar comandos (0 replicados).
- **FR-116-004**: A convergência de hash DEVE ser preservada; nenhum código do `sim` muda.
- **FR-116-005**: Nenhum campo novo de protocolo.

### Key Entities

- `ClienteRede` (`sem_comandos`, `mundo()`), `Mundo` espelhado.

## Out of Scope

- Integrar no cliente Bevy e renderizar (próximo ciclo; venue de captura [NV] nesta sessão).
- Aceite em duas partidas; rede pública, lobby, contas (GDD §19).

## Success Criteria

### Measurable Outcomes

- **SC-116-001**: `cargo nextest run -p insurgencia-servidor -p insurgencia-rede` todo verde.
- **SC-116-002**: Espectador converge com 0 comandos aplicados.
- **SC-116-003**: `./verify.sh` → `ALL STAGES OK`.
