# Research: LAN virtualizada (127)

1 eixo: como montar duas pilhas de rede isoladas e um segmento Ethernet virtual em uma máquina.

## Evidência primária

- `unshare -rn` nesta máquina (2026-12-22): cria veth pair e atribui IP sem privilégio (userns dá CAP_NET_ADMIN no netns).
- `ip netns add` precisa de /run/netns gravável: com `-m` (mount ns) no mesmo userns funciona.
- `iproute2` presente; `ping` presente; `/24` privado 10.213.0.0 escolhido (documentado, sem colisão conhecida).

## Conclusão

Um script `scripts/aceite/lan_virtual.sh` com `unshare -rmn`, dois netns (`lan-b`), servidor em 10.213.0.1 e cliente em 10.213.0.2 prova o caminho não-loopback de forma reproduzível e sem root.
