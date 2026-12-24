# Converge (143) - append-only

- FR-143-001 → `EspectadorCompartilhado::novo_com_fila_hash` adicionado.
- FR-143-002 → `com_fila` chama `cliente.definir_hash_modulo(hash_modulo)` antes de `pronto.send(Ok(()))` e do loop.
- FR-143-003 → `argumento_hash_modulo_de` parseia as duas formas; teste `hash_modulo_aceita_as_duas_formas`.
- FR-143-004 → `novo`/`novo_com_fila` chamam `com_fila(..., None)`.
- FR-143-005 → teste `espectador_com_hash_de_modulo_dirige_servidor_que_exige` em `crates/servidor/tests/rede.rs`.
