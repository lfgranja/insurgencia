# Feature Specification: Repaginação path-aware do CI/CD (098)

**Feature Branch**: `098-ci-repaginacao`

**Created**: 2026-12-18

**Status**: Draft

**Input**: INBOX obrigatório do SWE (`.specify/memory/INBOX-repaginação-ci-cd-2026-12-08.md`) + assess `ci-repaginacao` (`Veredito: go`).

## User Scenarios & Testing

### User Story 1 - PR só de documentação não paga o gate Rust (Priority: P1)

Um PR que só muda `docs/**`, `specs/**`, `.specify/**`, mídia ou markdown roda `gates` e o agregador `rust` fica verde com o job pesado pulado.

**Independent Test**: canário docs-only observado no PR (checks `gates` e `rust` success; `rust-gate` skipped).

### User Story 2 - Arquivo compartilhado ou domínio Rust roda o gate completo (Priority: P1)

Um PR que toca `crates/**`, `Cargo.toml`/`Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `verify.sh`, `.github/**`, `scripts/ci/**` ou um arquivo não classificado executa `./verify.sh` integralmente.

**Independent Test**: o próprio PR do ciclo (mexe em `.github/**`) e o push pós-merge.

### User Story 3 - Vermelho plantado não passa pelo agregador (Priority: P1)

Um PR com teste Rust quebrado falha em `rust-gate` e o agregador `rust` **falha** (nunca falso-verde).

**Independent Test**: canário de vermelho plantado, fechado sem merge.

## Requirements

- **FR-098-1**: o workflow continua disparando em todo `pull_request`/`push` para `dev`/`main` (sem `paths:` no trigger) e agora também por `schedule` (nightly).
- **FR-098-2**: o job `changes` calcula os domínios a partir da lista real de arquivos do evento; conjunto shared (`Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `clippy.toml`, `verify.sh`, `.github/**`, `scripts/ci/**`) ⇒ completo; arquivo não classificado ⇒ completo; `push`/`schedule` ⇒ completo.
- **FR-098-3**: `rust-gate` (pesado, `./verify.sh`) roda condicionalmente; o job `rust` permanece como **agregador** `if: always()` com o nome protegido, verde somente se `changes` teve sucesso e `rust-gate` terminou `success` ou `skipped`; `failure`/`cancelled` ⇒ vermelho.
- **FR-098-4**: o job `gates` (gates Python) permanece sempre executado com o mesmo nome.
- **FR-098-5**: cache de dependências por pool de confiança: restore em PR, save apenas em `push`; nenhum `target/` cacheado; schedule/push sem cache de save.
- **FR-098-6**: provas por canário registradas com run IDs: docs-only (pulado/verde), shared (completo), vermelho plantado (agregador vermelho).
- **FR-098-7**: nomes de contexto required, proteção de branch, secrets e deploy permanecem inalterados (Tier 4 intocado).

## Out of Scope

- Merge-queue, auto-merge, deploy, alteração de proteção/contextos.
- Seleção fina por teste (replay shadow é pré-requisito futuro).
- Migração de provider ou de runner.

## Success Criteria

- Canários FR-098-6 observados ao vivo com run IDs.
- `gates` e `rust` continuam os únicos contextos obrigatórios, verdes no head do PR.
- Baseline documentada (p50 5,1 min/PR em 2026-12-18) e estimativa de economia para PRs docs-only.
