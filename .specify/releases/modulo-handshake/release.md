# Release R7 - modulo-handshake

**SemVer:** MINOR (handshake de rede com campo opcional compatível). Pacotes permanecem `0.1.0`.

**Data:** 2026-12-24

## Changelog

- `rede`: `MensagemCliente::Ola` passa a carregar `hash_modulo: Option<String>` (serde default); `ServidorRede::exigir_hash_modulo` recusa links com hash divergente/ausente usando `RECUSA_MODULO_DIVERGENTE = "modulo divergente"`; `ClienteRede::definir_hash_modulo` configura o hash apresentado e o cliente encerra ao receber a recusa.

## Rastreabilidade

- FR-142-001..005, T001-T007, SC-142-001..003. R6: não executada.

## Rollback

Reverter o commit da feature; nenhum estado persistido.

## Comunicação

- PR para `dev` com mídia MDMV em `docs/media/modulo-handshake/`.
