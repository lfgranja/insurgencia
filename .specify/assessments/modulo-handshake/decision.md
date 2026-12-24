# Decision — hash de Módulo no handshake UDP

- **Verdict**: go
- **Go scope**: full para a fatia declarada (handshake da camada de rede)
- **Conditions**: nenhuma

## Handoff

- **Problema**: a `Ola` UDP não carrega o hash do Módulo; servidor não recusa Módulo divergente como no CLI.
- **Conceito recomendado**: Opção A — `hash_modulo` opcional na `Ola`, `exigir_hash_modulo` no servidor, `definir_hash_modulo` no cliente, recusa estável `"modulo divergente"`.
- **Dentro**: `crates/rede/src/{protocolo,rede}.rs`, `crates/servidor/tests/rede.rs`.
- **Fora**: `sim`, `contratos`, `cliente` Bevy (flag de Módulo no cliente gráfico), GDD/ADR/CI, mudança de `VERSAO_REDE`.
- **Sucesso**: cliente com hash igual entra e converge; hash divergente ou ausente é recusado com `"modulo divergente"` e zero ticks; servidor sem `exigir_hash_modulo` mantém o comportamento atual; `./verify.sh` verde.
- **Unknowns carregados**: LAN física entre 2 máquinas permanece `[NV]`.
