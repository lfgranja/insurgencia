# Feature Specification: hash de Módulo no handshake UDP (142)

**Branch**: `feature/142-modulo-handshake` (base `origin/dev = 39785bd`) · **Created**: 2026-12-24 · **Status**: Draft · **R1**: `go` · **Sessão**: `insurgencia - modulo handshake`

**Rastreabilidade**: ROADMAP 2026-12-22, ressalva (iii) (handshake UDP sem hash de Módulo); contrato de Módulo em `crates/contratos` (`content_hash`). `VERSAO_REDE` permanece `2`; `SYNC` de regras fica no `sim`.

## User Scenarios

### US1 — Servidor exige o hash do Módulo (P1)
`ServidorRede::exigir_hash_modulo(Some(hash))` faz a `Ola` do cliente ser aceita somente se `hash_modulo` apresentado for igual; `None` mantém a rede aberta como hoje.

### US2 — Cliente apresenta o hash (P1)
`ClienteRede::definir_hash_modulo(Some(hash))` (antes do primeiro `passo`) faz a `Ola` levar o hash; sem chamada (ou `None`) a `Ola` leva `hash_modulo: None`.

### US3 — Recusa estável e terminação do cliente (P2)
Quando esperado ≠ apresentado (ou apresentado ausente), o servidor responde `Recusa { codigo: "modulo divergente" }`, marca o link como recusado (sem `BemVindo`, sem ticks) e o cliente registra a recusa em `recusas` e termina.

## Functional Requirements

- **FR-142-001**: `MensagemCliente::Ola` ganha `hash_modulo: Option<String>` com `#[serde(default)]`; `VERSAO_REDE` fica em 2.
- **FR-142-002**: `EstadoServidor.hash_modulo` + `ServidorRede::exigir_hash_modulo(Option<String>)`; `None` aceita qualquer hash/ausência.
- **FR-142-003**: divergência/ausência com exigência ativa ⇒ `RECUSA_MODULO_DIVERGENTE = "modulo divergente"`, link em `recusados`, sem `BemVindo`, `ticks_enviados == 0`.
- **FR-142-004**: `EstadoCliente.hash_modulo` + `ClienteRede::definir_hash_modulo(Option<String>)`; `Ola` envia o hash; recusa `"modulo divergente"` encerra o cliente (`terminou = true`) e aparece em `recusas`.
- **FR-142-005**: sem `exigir_hash_modulo`, o handshake e os testes existentes permanecem idênticos (compatibilidade).

## Success Criteria

- **SC-142-001**: `cargo test --locked -p insurgencia-servidor --test rede` verde (inclui `handshake_de_modulo_aceita_hash_igual` e `handshake_de_modulo_recusa_hash_divergente_ou_ausente`).
- **SC-142-002**: `./verify.sh` ALL STAGES OK.
- **SC-142-003**: CI do ALVO verde no head exato do PR.
