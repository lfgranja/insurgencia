# Roteiro de teste em rede (operador)

> Roteiro atual para a stack Rust (o `docs/ROTEIRO-TESTE-SOLO.md` é registro histórico do período Godot e não se aplica aqui). Ele cobre o que o agente não consegue provar sozinho: o **resultado visual** do cliente conectado, **dois jogadores** e a **LAN física**. Registre cada execução com data e saída (o formato de evidência do repositório: comando + saída + data/hora).

## Pré-requisitos

- Linux com display (o cliente abre janela; use `--minimizado` para não roubar foco).
- Toolchain do repositório (`rust-toolchain.toml`, 1.99.1) e `cargo`.
- Diretório do repositório como cwd.
- Porta UDP livre (ex.: 7777). Em LAN, a máquina servidora precisa aceitar UDP nessa porta no firewall.

Conceitos rápidos:

- `insurgencia-servidor` é o servidor autoritativo headless (exemplo `servidor_rede`: `[ticks] [jogadores] [endereco]`).
- `insurgencia-cliente` é o cliente Bevy jogável; `--servidor <endereco>` (ou `--servidor=<endereco>`) conecta ao servidor e renderiza o espelho.
- `--bots` é para o modo solo (espelho local). Em rede ele não envia comandos dos bots (o cliente só encaminha o peer local), mas não é necessário.

## Cenário 1 - Loopback, 1 jogador (prova visual)

Terminal A:

```bash
cargo run -p insurgencia-servidor --example servidor_rede -- 300 1 127.0.0.1:7777
```

Terminal B:

```bash
cargo run -p insurgencia-cliente -- --minimizado --servidor=127.0.0.1:7777
```

Esperado:

- Terminal A imprime `SERVIDOR 127.0.0.1:7777` e, após ~10 s (300 ticks a 30 Hz), `FIM 300`.
- O cliente abre (minimizado), conecta e passa a exibir o mundo do servidor; ao fim da partida o servidor encerra e o cliente para de receber ticks.
- **Registrar**: captura de tela do cliente conectado + o texto do terminal A.

> [NV] até ser executado por um humano: este é exatamente o passo visual que o agente não pode observar.

Dica de captura: sob Wayland/XWayland a captura externa (`import`/`x11grab`) sai preta. Rode o cliente com `--captura cliente.png --captura-quadro 240`: ele grava o quadro renderizado (cena + HUD) e encerra sozinho. Com a janela minimizada a captura pode não acontecer (o cliente aborta após o timeout); para capturar, deixe a janela em background sem `--minimizado`.

## Cenário 2 - Dois jogadores no mesmo servidor

Terminal A:

```bash
cargo run -p insurgencia-servidor --example servidor_rede -- 300 2 127.0.0.1:7777
```

Terminais B e C (dois clientes):

```bash
cargo run -p insurgencia-cliente -- --minimizado --servidor=127.0.0.1:7777
```

Esperado: os dois clientes no mesmo mundo; `WASD`/setas movem cada um; comandos do outro jogador aparecem no espelho.

## Cenário 3 - LAN (duas máquinas)

Máquina servidora:

```bash
cargo run -p insurgencia-servidor --example servidor_rede -- 300 2 0.0.0.0:7777
ip route get 1.1.1.1   # mostra o IP da LAN (~ src 192.168.x.y)
```

Cada cliente (nas duas máquinas):

```bash
cargo run -p insurgencia-cliente -- --minimizado --servidor=<IP-da-servidora>:7777
```

Esperado: os dois clientes convergem com o servidor pela LAN real. O nível de socket já é coberto pelo teste `dois_clientes_convergem_fora_do_loopback`; este cenário prova a rede física.

## Cenário 3b - LAN virtualizada (uma máquina)

Enquanto não há duas máquinas, `scripts/aceite/lan_virtual.sh` cria duas pilhas de rede isoladas (`netns`) ligadas por um segmento Ethernet virtual (`veth`) e roda servidor de um lado e cliente do outro - o cliente conecta a `10.213.0.1`, que **não** é loopback:

```bash
cargo build -p insurgencia-servidor --example servidor_rede --example cliente_rede
scripts/aceite/lan_virtual.sh
```

Esperado: o lado B mostra a rota por `veth1`, o ping atravessa o veth e o cliente imprime `CLIENTE ... convergiu=true`.

Isto **não** substitui o cenário 3: prova o caminho de rede entre pilhas isoladas numa máquina, não a NIC física. Requer `unshare -rmn` permitido (user+mount+net namespaces); em kernels restritos o script falha com mensagem clara.

## Cenário 4 - Aceite formal (duas partidas, cliente modificado)

```bash
cargo nextest run -p insurgencia-servidor -E 'test(aceite_duas_partidas)' --run-ignored only
```

Esperado: `PASS` em ~5 min. É o teste do GDD §16.6 (duas partidas consecutivas, a segunda com cliente modificado); fica fora do gate padrão pelo custo. Registre a saída no relatório do ciclo.

## Gate automatizado equivalente

```bash
./verify.sh
```

## O que este roteiro NÃO cobre

- Lobby, contas, matchmaking e internet pública (GDD §19 - fora de escopo).
- Balanceamento ou apreciação subjetiva de jogo.
- Captura visual automatizada (venue headless ainda não implementada no cliente conectado).
