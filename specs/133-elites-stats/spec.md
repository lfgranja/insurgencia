# Feature Specification: Stats de elite (133)

**Feature Branch:** `133-elites-stats` · **Created:** 2026-12-22 · **Status:** Concluído (2026-12-22)
**Input:** Elite autorizada (130) sem diferenciação de PV/dano.

## User Scenarios & Testing

### User Story 1 - Enfrentar uma elite mais forte (Priority: P1)

Um jogador que enfrenta o defensor de elite observa mais PV no alvo e mais dano recebido do que de um guarda comum.

**Independent Test:** `cargo nextest run -p insurgencia-sim -E 'test(elite_tem_pv_dobrado_e_causa_dano_dobrado)'`.

**Acceptance Scenarios**:

1. **Given** `adicionar_pnj_elite`, **Then** `pv == PV_PNJ_ELITE` (2x); `adicionar_pnj` mantém `PV_PNJ`.
2. **Given** um ataque da elite no jogador, **Then** o dano é 2x o do comum.
3. **Given** o hash, **Then** nenhum campo novo é serializado (marca `elite` já existia).

## Requirements

### Functional Requirements

- **FR-133-001**: O seed de elite DEVE usar `PV_PNJ_ELITE`.
- **FR-133-002**: O ataque de um PNJ elite DEVE multiplicar o dano por `MULTIPLICADOR_DANO_ELITE`.
- **FR-133-003**: O comportamento de PNJs comuns DEVE permanecer idêntico.
- **FR-133-004**: Testes DEVEM provar PV e dano dobrados.

## Success Criteria

- **SC-133-001**: Teste comparando dois mundos (comum vs elite) verde.
- **SC-133-002**: `./verify.sh` verde no CI do ALVO.

## Assumptions

- Os multiplicadores são `[HIPÓTESE]` de protótipo e serão recalibrados com métricas (§17).
