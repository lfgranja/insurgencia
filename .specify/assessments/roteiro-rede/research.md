# Research: roteiro de teste em rede (125)

**Pergunta decisória**: que evidência separa `go` de `kill`? Um documento com comandos exatos e resultados esperados, executável pelo operador, cobrindo loopback, 2 jogadores, LAN e aceite.

## Achados

- `servidor_rede` recebe `[ticks] [jogadores] [endereco]`; `cliente_rede` recebe `<endereco> [ticks]`. `[EV]` (exemplos no crate).
- Cliente jogável: `--minimizado`, `--servidor <addr>`; `--bots` desaconselhado em rede (o filtro de peer impede o envio dos bots, 122). `[EV]`.
- LAN: `ServidorRede::novo_em` aceita `0.0.0.0:porta`; teste `dois_clientes_convergem_fora_do_loopback` cobre o socket. `[EV]`.
- Aceite: `cargo nextest run -p insurgencia-servidor -E 'test(aceite_duas_partidas)' --run-ignored only` (~5 min). `[EV]`.
- Documento histórico do Godot não deve ser reescrito (registro). `[EV]`.

## Síntese

Documento novo, sem mudança de código; consumidor é o operador. Cobertura: comandos lidos do código no head.
