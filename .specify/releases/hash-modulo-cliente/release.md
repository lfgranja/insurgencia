# Release R7 - hash-modulo-cliente

**SemVer:** MINOR (opção de linha de comando aditiva no cliente). Pacotes permanecem `0.1.0`.

**Data:** 2026-12-24

## Changelog

- `cliente`: aceita `--hash-modulo <valor>` / `--hash-modulo=<valor>` e o repassa ao `EspectadorCompartilhado::novo_com_fila_hash`, que o apresenta na `Ola` do handshake (spec 142) via `ClienteRede::definir_hash_modulo`.
- `rede`: `EspectadorCompartilhado::novo_com_fila_hash`; construtores antigos preservados com `hash_modulo = None`.

## Rastreabilidade

- FR-143-001..005, T001-T006, SC-143-001..002. R6: não executada.

## Rollback

Reverter o commit da feature; sem estado persistido.

## Comunicação

- PR para `dev` com mídia MDMV em `docs/media/hash-modulo-cliente/`.
