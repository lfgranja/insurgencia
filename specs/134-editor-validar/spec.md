# Feature Specification: Editor validar (134)

**Feature Branch:** `134-editor-validar` · **Created:** 2026-12-22 · **Status:** Concluído (2026-12-22)
**Input:** Área do editor autorizada (2026-12-22); ACR do #280 pediu validação read-only e teste de exit codes.

## User Scenarios & Testing

### User Story 1 - Verificar um Módulo sem gravar (Priority: P1)

Um revisor roda `insurgencia-modulo validar modulos/exemplo` e recebe sucesso ou o motivo da recusa, sem que nenhum arquivo mude.

**Independent Test:** `cargo nextest run -p insurgencia-modulo-cli`.

**Acceptance Scenarios**:

1. **Given** Módulo selado, **When** `validar`, **Then** exit 0 e `valido() == true`.
2. **Given** hash divergente, **Then** `valido() == false`, `erro` preenchido e exit 1.
3. **Given** `--json`, **Then** stdout traz `valid`, `module_id`, `content_hash`, `rules_hash` e `error`.
4. **Given** uso incorreto, **Then** exit 2.
5. **Then** nenhum arquivo do Módulo muda.

## Requirements

### Functional Requirements

- **FR-134-001**: `validar <DIR>` DEVE conferir o manifesto pelo contrato e o hash recalculado, sem escrever.
- **FR-134-002**: O resultado DEVE expor id, hash declarado, hash recalculado, erro e `valido()`.
- **FR-134-003**: `--json` DEVE imprimir um objeto JSON em stdout.
- **FR-134-004**: Exit codes DEVEM ser 0 (válido), 1 (conteúdo inválido) e 2 (uso/IO), com teste na linha de comando.
- **FR-134-005**: Erros DEVEM ser tipados (`ErroModulo::Invalido` incluso).

## Success Criteria

- **SC-134-001**: 7 testes da crate verdes (inclui exit codes reais do binário).
- **SC-134-002**: `./verify.sh` verde no CI do ALVO.
