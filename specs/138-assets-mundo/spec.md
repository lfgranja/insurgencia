# Feature Specification: Aplicação dos modelos GLB de props do mundo (138)

**Feature Branch:** `feature/138-assets-mundo` · **Created:** 2026-12-23 · **Status:** Em andamento
**Input:** Props GLB versionados sem consumo pelo cliente (Nó, alavanca, ponto de coleta).

## User Scenarios & Testing

### User Story 1 - Ver os props dos assets (Priority: P1)

Um jogador vê Nó de Controle, alavanca e ponto de coleta como os modelos GLB versionados, não como primitivas.

**Independent Test:** `cargo nextest run -p insurgencia-cliente --lib -E 'test(modelo_mundo)'` + captura real.

**Acceptance Scenarios**:

1. **Given** os caminhos dos props, **Then** a lib expõe `MODELO_NO`, `MODELO_ALAVANCA` e `MODELO_PONTO` e `escala_modelo(altura_px, altura_modelo_m)` é genérica, tudo testado.
2. **Given** a cena, **Then** os três marcadores usam `WorldAssetRoot` dos GLB com base colorida.
3. **Given** `--captura`, **Then** o PNG versionado mostra os props.

## Requirements

### Functional Requirements

- **FR-138-001**: a lib do cliente DEVE expor os caminhos dos props e `escala_modelo` DEVE receber a altura real do modelo, puros e testados.
- **FR-138-002**: o cliente DEVE usar `WorldAssetRoot` para nó, alavanca e ponto de coleta.
- **FR-138-003**: rotação e cor semântica do Nó, e posição/visibilidade dos três marcadores, DEVEM ser preservadas.
- **FR-138-004**: nenhum comportamento do `sim` DEVE mudar (sem estado ou hash novo).
- **FR-138-005**: uma captura real com `--captura` DEVE registrar a diferença.

## Success Criteria

- **SC-138-001**: testes dos helpers verdes.
- **SC-138-002**: PNG real versionado em `docs/evidencias/ciclo-138-mundo/`.
- **SC-138-003**: `./verify.sh` verde no CI do ALVO.

## Assumptions

- Alturas reais dos props vêm da bbox dos GLB (nó 2,66 m; alavanca 0,86 m; ponto 0,74 m); a escala fina se ajusta pela captura.
