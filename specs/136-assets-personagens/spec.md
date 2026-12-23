# Feature Specification: Aplicação dos modelos de personagem (136)

**Feature Branch:** `feature/136-assets-personagens` · **Created:** 2026-12-22 · **Status:** Concluído (2026-12-23)
**Input:** Assets GLB de personagem versionados sem consumo pelo cliente.

## User Scenarios & Testing

### User Story 1 - Ver os personagens dos assets (Priority: P1)

Um jogador abre o cliente e vê o avatar, os PNJs e os Súditos como os humanoides dos GLB versionados, não como cone/esfera.

**Independent Test:** `cargo nextest run -p insurgencia-cliente --lib -E 'test(caminho_personagem)'` + captura real.

**Acceptance Scenarios**:

1. **Given** `Funcao::Artesao`, **When** `caminho_personagem`, **Then** termina em `artesao.glb#Scene0` (idem para as outras quatro funções).
2. **Given** o cliente em cena, **Then** avatar, PNJ (comum/elite) e súdito usam `WorldAssetRoot` dos GLB, com base colorida preservando a semântica visual.
3. **Given** `--captura <png>`, **Then** o PNG versionado mostra os modelos na cena.

## Requirements

### Functional Requirements

- **FR-136-001**: a lib do cliente DEVE expor `caminho_personagem(funcao)`, `MODELO_PNJ` e `MODELO_SUDITO`, puros e testados.
- **FR-136-002**: o cliente DEVE usar `WorldAssetRoot` dos GLB para avatar, PNJ (comum e elite) e súdito.
- **FR-136-003**: a escala DEVE derivar da altura do modelo (1,85 m) e da conversão 100 px/m.
- **FR-136-004**: nenhum comportamento do `sim` DEVE mudar (sem estado ou hash novo).
- **FR-136-005**: uma captura real com `--captura` DEVE registrar a diferença.

## Success Criteria

- **SC-136-001**: teste dos helpers verde.
- **SC-136-002**: PNG real versionado em `docs/evidencias/ciclo-136-assets/`.
- **SC-136-003**: `./verify.sh` verde no CI do ALVO.

## Assumptions

- O rig `RI-HUM-01` tem ~1,85 m de altura; a escala fina se ajusta pela captura.
- Os GLB regenerados (2026-12-23) trazem materiais PBR próprios e animações; a base colorida permanece como reforço semântico de time/elite/convertido.
