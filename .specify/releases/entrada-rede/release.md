# Release R7 — entrada-rede

**SemVer:** MINOR no changelog local deste release (nova API e mudança de comportamento do cliente conectado); não há arquivo de changelog versionado. As versões dos pacotes permanecem `0.1.0`.

**Data:** 2026-12-21

## Changelog

- `EspectadorCompartilhado::novo_com_fila`: variante que consome `FilaComandos` na thread.
- Cliente: `FilaJogador`/`UltimoEnvioMovimento`; no modo conectado `mover_jogador` enfileira `mover` a cada 0,5 m em vez de agendar localmente.
- Teste `espectador_compartilhado_com_fila_dirige_o_servidor`.

## Rastreabilidade

- FR-121-001..005, T001–T003. Fase 3 do assess `fatia-jogavel-rede`. R6: não executada (ratificada, mas não executável sem adaptador).

## Rollback

Reverter os commits: a variante e o ramo somem; o solo permanece.

## Limitação

O resultado visual do movimento conectado é [NV] sem venue de captura.
