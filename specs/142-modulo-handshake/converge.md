# Converge (142) - append-only

- FR-142-001 → `MensagemCliente::Ola { versao, #[serde(default)] hash_modulo }`; `VERSAO_REDE = 2` inalterado.
- FR-142-002 → `EstadoServidor.hash_modulo` + `ServidorRede::exigir_hash_modulo`; testes de aceite com hash igual.
- FR-142-003 → `RECUSA_MODULO_DIVERGENTE = "modulo divergente"`; `recusados.insert` e `Recusa` na `Ola`; teste divergente/ausente com `id == 0`, `ticks == 0`, `ticks_enviados == 0`.
- FR-142-004 → `EstadoCliente.hash_modulo` + `ClienteRede::definir_hash_modulo`; `passo_cliente` envia; `Recusa` módulo marca `terminou`.
- FR-142-005 → servidor sem exigência: testes existentes de rede passam sem alteração.
