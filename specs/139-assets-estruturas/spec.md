# Feature Specification: Modelos GLB de estruturas por estado (139)

**Feature Branch:** `feature/139-assets-estruturas` · **Created:** 2026-12-23 · **Status:** Em andamento
**Input:** Barreira e ponte desenhadas como cilindros, embora os GLB de cada estado existam.

## User Scenarios & Testing

### User Story 1 - Ver o estado das estruturas (Priority: P1)

Um jogador vê a barreira danificada e a ponte em construção mudarem de modelo conforme o PV.

**Independent Test:** `cargo nextest run -p insurgencia-cliente --lib -E 'test(modelo_estrutura)'` + captura real.

**Acceptance Scenarios**:

1. **Given** PV cheio, **Then** barreira intacta e ponte pronta.
2. **Given** PV intermediário, **Then** modelos danificados/terços.
3. **Given** estado mudou, **Then** a raiz é recriada com o novo modelo no frame seguinte.

## Requirements

### Functional Requirements

- **FR-139-001**: a lib DEVE expor `modelo_barreira(pv)` e `modelo_ponte(pv)` puros, com limiares documentados como `[HIPÓTESE]` visual, e testados.
- **FR-139-002**: o cliente DEVE usar `WorldAssetRoot` dos GLB e trocar o modelo quando o estado mudar.
- **FR-139-003**: posição, visibilidade e despawn dos marcadores DEVEM ser preservados.
- **FR-139-004**: nenhum comportamento do `sim` DEVE mudar.
- **FR-139-005**: uma captura real DEVE registrar a diferença.

## Success Criteria

- **SC-139-001**: testes dos helpers verdes.
- **SC-139-002**: PNG real versionado em `docs/evidencias/ciclo-139-estruturas/`.
- **SC-139-003**: `./verify.sh` verde no CI do ALVO.

## Assumptions

- Os limiares de PV são visuais (fração do PV máximo), não regra canônica.
