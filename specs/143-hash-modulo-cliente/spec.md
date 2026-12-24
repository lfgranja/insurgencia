# Feature Specification: cliente conectado com `--hash-modulo` (143)

**Branch**: `feature/143-hash-modulo-cliente` (base `origin/dev = 9850e15`) · **Created**: 2026-12-24 · **Status**: Draft · **R1**: `go` · **Sessão**: `insurgencia - hash modulo cliente`

**Rastreabilidade**: fecha a fronteira declarada fora do escopo na spec 142 (handshake UDP com hash de Módulo) do lado do cliente Bevy. R6 N/A sob a constituição v1.2.2.

## User Scenarios

### US1 — Cliente conectado apresenta o hash de Módulo (P1)
Com `--hash-modulo <hash>` (ou `--hash-modulo=<hash>`), o cliente Bevy conectado (`--servidor`) passa o valor a `EspectadorCompartilhado`, que chama `ClienteRede::definir_hash_modulo` antes do primeiro `passo`; a `Ola` leva o hash e o servidor que o exige aceita o link.

### US2 — Sem a flag, comportamento inalterado (P1)
`novo` e `novo_com_fila` passam `None`; `--hash-modulo` ausente, vazio ou com valor iniciado por `--` é tratado como ausente com aviso em stderr, sem quebrar o modo solo.

## Functional Requirements

- **FR-143-001**: `EspectadorCompartilhado::novo_com_fila_hash(servidor, ticks_alvo, fila, hash_modulo: Option<String>)`.
- **FR-143-002**: `com_fila` chama `cliente.definir_hash_modulo(hash_modulo)` antes do laço de `passo`.
- **FR-143-003**: `main` lê `--hash-modulo <valor>` e `--hash-modulo=<valor>`; rejeita valor vazio/ausente/iniciado por `--` com aviso (retorna `None`).
- **FR-143-004**: `novo` e `novo_com_fila` preservam a assinatura e passam `None`.
- **FR-143-005**: cobertura de teste no parse (`main.rs`) e no espectador (`rede.rs`) com servidor que exige hash.

## Success Criteria

- **SC-143-001**: `./verify.sh` ALL STAGES OK.
- **SC-143-002**: CI do ALVO verde no head exato do PR.
