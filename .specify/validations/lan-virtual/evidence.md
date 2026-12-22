# Evidence - lan-virtual (127)

**Data**: 2026-12-22 · **Worktree**: `.specify/queue/worktrees/lan-127` · **Base**: `d232e21` (origin/dev, após #272)

## Comandos e saídas observadas

1. `sh scripts/aceite/lan_virtual.sh 300` (dois netns ligados por veth, sem root):
   ```
   --- rota do lado B:
   10.213.0.1 dev veth1 src 10.213.0.2 uid 0
   --- ping B -> A:
   SERVIDOR 10.213.0.1:7777
   2 pacotes transmitidos, 2 recebidos, 0% packet loss, time 1058ms
   FIM 300
   CLIENTE id=1 ticks=300 divergiu=None convergiu=true
   ```
   -> `ACEITE_EXIT=0`. O IP 10.213.0.1 não é loopback: o tráfego atravessa o par veth entre duas pilhas isoladas.
2. Captura visual do cliente jogável conectado pela veth:
   `WAYLAND_DISPLAY= insurgencia-cliente --servidor=10.213.0.1:7777 --captura docs/evidencias/ciclo-127-lan/cliente-lan.png --captura-quadro 240` (dentro do netns B, com `servidor_rede 900 1 10.213.0.1:7777` no lado A; janela em background, autorizada pelo SE)
   -> `CAPTURA ... quadro=240`, saída própria (exit 0), `PNG image data, 1280 x 720, 8-bit/color RGB, non-interlaced`, sha256 `4d23900743165c316cf415e5cd4e46af669307f158fc45dd5d85db1787ba40c0`
3. Conteúdo inspecionado: cena 3D + HUD com `P1 - você (espelho)` e peers espelhados.

## Observações

- LAN **virtualizada**: prova o caminho de rede entre pilhas isoladas numa máquina; a LAN física (duas máquinas) segue manual no roteiro (cenário 3).
- Exige `unshare -rn` permitido; o script falha com mensagem clara quando namespaces não estão disponíveis.
- `ip netns add` exige `/run/netns` gravável; por isso o script usa `unshare -n` aninhado + `ip link set ... netns <pid>`.

## 2026-12-22 - reexecução pós-ACR

Script ajustado (trap de limpeza sem `exec`, mensagem própria quando `unshare -rn` é negado,
kill do lado B se o servidor falhar, ping sem mascarar falha). Reexecução:
`sh scripts/aceite/lan_virtual.sh 300` -> rota `dev veth1`, `ok (2 pacotes pelo veth)`,
`CLIENTE id=1 ticks=300 divergiu=None convergiu=true`, `ACEITE_EXIT=0`.
