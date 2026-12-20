# Research: fatia jogável na rede

**Pergunta decisória**: que evidência do código separa `go` de `defer` para uma fatia jogável em rede?

## Achados (eixo único: estado do cliente e da rede)

- `crates/cliente/Cargo.toml`: dependências `bevy =0.20.1` e `insurgencia-sim`; sem `lightyear` e sem `insurgencia-servidor`. `[EV]`.
- `crates/cliente/src/main.rs`: loop local com acumulador fixo sobre `Simulacao(Mundo)`, flags `--minimizado`/`--bots`; nenhum código de conexão. `[EV]`.
- `crates/servidor/src/rede.rs`: `ServidorRede`/`ClienteRede` (cliente de teste com rota automática), protocolo `VERSAO_REDE = 2` com autenticação por token opcional. `[EV]`.
- `crates/servidor/src/protocolo.rs`: `Snapshot { tick, hash, jogadores }` - o estado de ilhas/Nós/pontos não viaja; o espelho de teste o reconstrói semeando localmente (`semear_espelho_local`). `[EV]`.
- O `sim` é dono das regras e roda igual nas duas pontas; o cliente jogável já é uma `Mundo` espelhada localmente. `[EV]`.

## Síntese

Nada no cliente impede a fatia: a peça ausente é a integração cliente↔rede (conexão, entrada→comando, snapshot→render). O custo principal é decidir onde mora a camada de rede compartilhada. Sem números de desempenho; cobertura: código no head.
