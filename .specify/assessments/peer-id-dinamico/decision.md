# Decision — PEER_ID dinâmico no cliente conectado

- **Verdict**: go
- **Go scope**: full para a fatia declarada (`peer_id` do cliente conectado)
- **Conditions**: nenhuma

## Handoff

- **Problema**: `crates/cliente` fixa `PEER_ID = 1`; o servidor atribui o id pelo link.
- **Conceito recomendado**: Opção A — expor id do link (`ClienteRede::id`/`EspectadorCompartilhado::id`) e usar recurso Bevy `PeerLocal` em todos os sistemas/helpers.
- **Dentro**: `crates/rede/src/{rede,espectador}.rs`, `crates/cliente/src/main.rs`, teste do espectador em `crates/servidor/tests/rede.rs`.
- **Fora**: `sim`, contratos, protocolo, GDD, ADRs, stack/CI, HUD de molduras além da troca de id.
- **Sucesso**: dois clientes em rede mantêm identidades distintas; cliente conectado usa o id do link; `PeerLocal` default 1 no solo; `./verify.sh` verde.
- **Unknowns carregados**: LAN física em 2 máquinas e 2 janelas humanas permanecem `[NV]`.
