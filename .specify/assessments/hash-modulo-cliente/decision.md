# Decision — cliente conectado com `--hash-modulo`

- **Verdict**: go
- **Go scope**: full para a fatia declarada (cliente Bevy + espectador)
- **Conditions**: nenhuma

## Handoff

- **Problema**: cliente conectado não apresenta hash de Módulo a servidor que o exige.
- **Conceito recomendado**: Opção A — `novo_com_fila_hash` + `--hash-modulo <valor>`.
- **Dentro**: `crates/rede/src/espectador.rs`, `crates/cliente/src/main.rs`, `crates/servidor/tests/rede.rs`.
- **Fora**: `sim`, `contratos`, protocolo, handshake do servidor (spec 142), GDD/ADR/CI.
- **Sucesso**: servidor com `exigir_hash_modulo` aceita cliente conectado via `--hash-modulo`; sem a flag tudo permanece como antes; `./verify.sh` verde.
- **Unknowns carregados**: LAN física em 2 máquinas permanece `[NV]`.
