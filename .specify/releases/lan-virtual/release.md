# Release R7 - lan-virtual

**SemVer:** PATCH (ferramenta de aceite e documentação; pacotes permanecem `0.1.0`).

**Data:** 2026-12-22

## Changelog

- `scripts/aceite/lan_virtual.sh`: prova a LAN entre dois netns (veth) sem root.
- `docs/ROTEIRO-TESTE-REDE.md`: cenário 3b (LAN virtual), distinto do 3 (física).

## Rastreabilidade

- FR-127-001..006, T001-T005. R6: não executada (ratificada, mas não executável sem adaptador).

## Rollback

Reverter o commit: script e documentação somem; nenhum comportamento do jogo muda.

## Comunicação

- Nota no PR do ciclo.
