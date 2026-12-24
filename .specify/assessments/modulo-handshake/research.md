# Research — hash de Módulo no handshake

## Eixo 1 — código atual

- `crates/rede/src/protocolo.rs`: `MensagemCliente::Ola { versao: u8 }` (sem hash); `VERSAO_REDE = 2`.
- `crates/rede/src/rede.rs`: `EstadoServidor` sem campo de hash; `Ola` valida versão, depois token (Desafio) e `atribuir_peer`; `EstadoCliente` sem hash; `passo_cliente` envia `Ola { versao: VERSAO_REDE }`.
- `EspectadorCompartilhado`/cliente Bevy não têm flag de Módulo; `--modulo DIR` existe apenas no servidor CLI headless (`crates/servidor/main.rs`), fora do caminho UDP.
- Testes de rede vivem em `crates/servidor/tests/rede.rs` (threads + UDP loopback real).

## Conclusão

Mudança local a `protocolo.rs`/`rede.rs`: campo opcional `hash_modulo` na `Ola` (serde default para compatibilidade), campo esperado em `EstadoServidor` com setter `exigir_hash_modulo`, recusa estável `"modulo divergente"` antes de identidade/token, e `definir_hash_modulo` no `ClienteRede` antes do primeiro passo. Testes novos em `rede.rs`.
