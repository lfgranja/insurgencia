# Feature Specification: Editor de conteúdo mínimo (131)

**Feature Branch**: `131-editor`
**Created**: 2026-12-22
**Status**: Concluído (2026-12-22)
**Input**: O SWE autorizou o editor de conteúdo da Fase 5 em 2026-12-22.

## User Scenarios & Testing

### User Story 1 - Criar e selar um Módulo (Priority: P1)

Um autor roda `insurgencia-modulo novo modulos/meu --id org.meu` e recebe um Módulo válido e selado; depois edita `regras.cfg` e roda `insurgencia-modulo selar modulos/meu` para recalcular o selo.

**Independent Test**: `cargo nextest run -p insurgencia-modulo-cli`.

**Acceptance Scenarios**:

1. **Given** `novo <dir> --id x`, **Then** `module.json`, `regras.cfg`, `mapa.json` e `personagens.json` existem e `conferir_modulo` aprova.
2. **Given** `regras.cfg` alterado, **When** `selar`, **Then** `content_hash`/`content_bytes` refletem o novo arquivo.
3. **Given** manifesto inválido/ausente, **Then** erro tipado e exit 2.
4. **Given** `modulos/exemplo` copiado, **When** `selar`, **Then** o hash `b2c11e6d…` é preservado.
5. **Given** campos extras no manifesto, **Then** `selar` os preserva.

## Requirements

### Functional Requirements

- **FR-131-001**: `insurgencia-modulo novo <DIR> --id <module_id>` DEVE criar um Módulo mínimo válido e selado.
- **FR-131-002**: `insurgencia-modulo selar <DIR>` DEVE recalcular `content_hash`/`content_bytes` a partir do arquivo de regras e conferir pelo contrato antes de gravar.
- **FR-131-003**: `selar` DEVE preservar campos desconhecidos e gravar em ordem canônica de chaves.
- **FR-131-004**: Erros DEVEM ser tipados (`ErroModulo`) com exit 2 e mensagem em stderr.
- **FR-131-005**: A crate DEVE reusar `validar_modulo`/`conferir_modulo`/`PROTOCOL_VERSION` de `insurgencia-contratos`.
- **FR-131-006**: A crate NÃO DEVE tocar o `sim` nem duplicar constantes de regra.

## Success Criteria

- **SC-131-001**: `selar` no exemplo preserva `b2c11e6d84ac9db0…d4cd746`.
- **SC-131-002**: 5 testes de integração verdes.
- **SC-131-003**: `./verify.sh` verde no CI do ALVO.

## Assumptions

- O selo é digest (sem assinatura/PKI) nesta fatia; JCS e `validar --json` ficam para depois.
