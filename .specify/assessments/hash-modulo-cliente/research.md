# Research — flag `--hash-modulo` no cliente

## Eixo 1 — código

- `EspectadorCompartilhado::novo_com_fila` chama `com_fila(servidor, ticks_alvo, Some(fila))`; a thread cria `ClienteRede::novo_com_fila` e chama `passo()` sem nunca chamar `definir_hash_modulo`.
- `ClienteRede::definir_hash_modulo` (spec 142) deve ser chamado antes do primeiro `passo`; a `Ola` envia `estado.hash_modulo`.
- `crates/cliente/src/main.rs` já tem `argumento_servidor`/`argumento_servidor_de` como padrão de parse (`--servidor <valor>` e `--servidor=<valor>` com `eprintln!` em erro).
- Testes de cliente vivem no `mod testes` de `main.rs` (padrão `argumento_servidor_de`); testes de espectador em `crates/servidor/tests/rede.rs`.

## Conclusão

Adicionar `EspectadorCompartilhado::novo_com_fila_hash`, parse `--hash-modulo` no `main`, passar o valor ao espectador e cobertura nos dois testes.
