# Feature Specification: Marcador visual da elite (135)

**Feature Branch:** `135-elite-visual` · **Created:** 2026-12-22 · **Status:** Concluído (2026-12-22)
**Input:** Elite autorizada (130/133) sem distinção visual.

## User Scenarios & Testing

### User Story 1 - Enxergar a elite (Priority: P1)

Um jogador olha a cena e vê o defensor de elite maior e âmbar em relação aos guardas comuns.

**Independent Test:** `cargo nextest run -p insurgencia-cliente --lib -E 'test(dimensoes_marcador)'` + captura real.

**Acceptance Scenarios**:

1. **Given** `dimensoes_marcador_pnj(true)`, **Then** raio e altura maiores que os do comum.
2. **Given** a cena, **Then** o cone da elite é âmbar e maior (nunca só cor).
3. **Given** PNJs comuns, **Then** o marcador permanece idêntico ao anterior.

## Requirements

### Functional Requirements

- **FR-135-001**: A lib DEVE expor `dimensoes_marcador_pnj(elite)` pura e testada.
- **FR-135-002**: O cliente DEVE usar o helper e diferenciar a cor da elite (âmbar vs vermelho).
- **FR-135-003**: Nenhum comportamento do `sim` DEVE mudar.
- **FR-135-004**: Uma captura real do cliente DEVE registrar a diferença.

## Success Criteria

- **SC-135-001**: Teste do helper verde.
- **SC-135-002**: PNG real versionado em `docs/evidencias/ciclo-135-elite/`.
- **SC-135-003**: `./verify.sh` verde no CI do ALVO.

## Assumptions

- A cena inicial contém a elite em posição visível; se não, a captura usa `--bots`/movimento até ela.
