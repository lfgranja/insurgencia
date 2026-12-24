# Plan (142) — hash de Módulo no handshake

## Abordagem

1. `crates/rede/src/protocolo.rs`: `Ola { versao, #[serde(default)] hash_modulo: Option<String> }`; doc do campo; `VERSAO_REDE = 2` inalterada.
2. `crates/rede/src/rede.rs`:
   - `RECUSA_MODULO_DIVERGENTE = "modulo divergente"`;
   - `EstadoServidor.hash_modulo: Option<String>` (init `None`) + `ServidorRede::exigir_hash_modulo`;
   - no ramo `Ola`: depois de validar versão e antes do token/identidade, comparar hash; divergência ⇒ insere em `recusados`, responde `Recusa { codigo }`, `continue`;
   - `EstadoCliente.hash_modulo: Option<String>` (init `None`) + `ClienteRede::definir_hash_modulo`;
   - `passo_cliente` envia `hash_modulo` na `Ola`; `Recusa` com `RECUSA_MODULO_DIVERGENTE` registra e marca `terminou`.
3. `crates/servidor/tests/rede.rs`: `cliente_com_hash_em_thread` + 2 testes (aceite com hash igual; recusa divergente e ausente com `id == 0`, `ticks == 0`, `ticks_enviados == 0`).

## Arquivos

- `crates/rede/src/protocolo.rs`, `crates/rede/src/rede.rs`
- `crates/servidor/tests/rede.rs`
