# Research: fatia jogável na rede

**Pergunta decisória**: que evidência do código separa `go` de `defer` para uma fatia jogável em rede?

## Achados (eixo único: estado do cliente e da rede)

- `crates/cliente/Cargo.toml`: dependências `bevy =0.20.1` e `insurgencia-sim`; sem `lightyear` e sem `insurgencia-servidor`. `[EV]`.
- `crates/cliente/src/main.rs`: loop local com acumulador fixo sobre `Simulacao(Mundo)`, flags `--minimizado`/`--bots`; nenhum código de conexão. `[EV]`.
- `crates/servidor/src/rede.rs`: `ServidorRede`/`ClienteRede` (cliente de teste com rota automática), protocolo `VERSAO_REDE = 2` com autenticação por token opcional. `[EV]`.
- `crates/servidor/src/protocolo.rs`: `Snapshot { tick, hash, ouro, jogadores }` - o estado de ilhas/Nós/pontos não viaja; o cliente de teste (`rede.rs`) reconstrói chamando `sim::semear_espelho_local`. `[EV]`.
- O `sim` é dono das regras e roda igual nas duas pontas; o cliente jogável já é uma `Mundo` espelhada localmente. `[EV]`.

## Evidence Against

- Puxar `lightyear` para o cliente é decisão de stack (a forma documentada é `cliente: bevy + sim`); a opção B adia isso com uma extração.
- O aceite em duas partidas do §16.4 segue aberto: a fatia jogável não o fecha sozinha.
- Replicar entrada interativa exige mapear teclas→`Comando` sem inventar ações; hoje são 37 ações permitidas e muitas teclas locais.
- Esforço é hipótese (4 ciclos); não há medição de latência LAN.

## Síntese

Nada no cliente impede a fatia: a peça ausente é a integração cliente↔rede (conexão, entrada→comando, snapshot→render). O custo principal é decidir onde mora a camada de rede compartilhada. Sem números de desempenho; cobertura: código no head.
