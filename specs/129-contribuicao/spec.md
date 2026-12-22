# Feature Specification: Guia de contribuição (129)

**Feature Branch**: `129-contribuicao`
**Created**: 2026-12-22
**Status**: Concluído (2026-12-22)
**Input**: A Fase 5 nomeia governança de comunidade; um contribuidor externo não tem guia do processo real.

## User Scenarios & Testing

### User Story 1 - Contribuidor externo segue o processo (Priority: P1)

Um contribuidor abre o repositório, lê `CONTRIBUTING.md` e consegue: escolher a branch certa, seguir o SDD, rodar o gate, commitar com DCO e abrir o PR no formato exigido.

**Independent Test**: os comandos citados no documento existem no repositório (`./verify.sh`, `scripts/dco-check.sh`, `specs/`, `modulos/exemplo`).

**Acceptance Scenarios**:

1. **Given** o documento, **Then** ele cobre branch, SDD, gate, commits, PR e idioma.
2. **Then** cada comando citado existe no head.
3. **Then** o documento não inventa política (remete ao GDD §15).

## Requirements

### Functional Requirements

- **FR-129-001**: `CONTRIBUTING.md` DEVE descrever branch de integração `dev`, PR contra `dev` e a topologia com `main`.
- **FR-129-002**: DEVE descrever o fluxo SDD (`specs/NNN-slug/`, analyze read-only, converge append-only, R1).
- **FR-129-003**: DEVE descrever o gate (`./verify.sh`, ordem, proibição de relaxar checks) e a disciplina de evidência.
- **FR-129-004**: DEVE descrever DCO (`git commit -s`, `scripts/dco-check.sh`), Conventional Commits em pt-BR e idioma de PR/issue em inglês.
- **FR-129-005**: DEVE descrever o formato do PR (5 headings) e a mídia de UI/UX.
- **FR-129-006**: DEVE remeter a conduta/governança ao GDD §15 sem inventar sanções, e a Módulos ao §14.2.
- **FR-129-007**: Os comandos e caminhos citados DEVEM existir no head.

## Success Criteria

- **SC-129-001**: Todos os FRs verificáveis por leitura + checagem de existência dos comandos.
- **SC-129-002**: Nenhum código muda.
- **SC-129-003**: `./verify.sh` verde no CI do ALVO.

## Assumptions

- O processo vigente (SDD, DCO, gate) não muda com este documento.
