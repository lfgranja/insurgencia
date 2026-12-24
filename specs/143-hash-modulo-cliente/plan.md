# Plan (143) — `--hash-modulo` no cliente conectado

## Abordagem

1. `crates/rede/src/espectador.rs`: estender `com_fila` com `hash_modulo: Option<String>`; chamar `cliente.definir_hash_modulo(hash_modulo)` antes do loop; adicionar `novo_com_fila_hash`; `novo`/`novo_com_fila` passam `None`.
2. `crates/cliente/src/main.rs`: `argumento_hash_modulo`/`argumento_hash_modulo_de` no padrão de `argumento_servidor_de`; passar o valor a `EspectadorCompartilhado::novo_com_fila_hash`; teste `hash_modulo_aceita_as_duas_formas`.
3. `crates/servidor/tests/rede.rs`: `espectador_com_hash_de_modulo_dirige_servidor_que_exige` (servidor com `exigir_hash_modulo`, espectador com hash, `aguardar` tick alvo).

## Arquivos

- `crates/rede/src/espectador.rs`, `crates/cliente/src/main.rs`, `crates/servidor/tests/rede.rs`
