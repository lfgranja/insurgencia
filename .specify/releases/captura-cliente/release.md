# Release R7 - captura-cliente

**SemVer:** MINOR (nova flag do cliente). As versões dos pacotes permanecem `0.1.0`.

**Data:** 2026-12-21

## Changelog

- `insurgencia-cliente`: novas opções `--captura <arquivo>` e `--captura-quadro N` gravam o quadro renderizado da janela em PNG e encerram o processo (com timeout de segurança).

## Rastreabilidade

- FR-126-001..005, T001-T004. R6: não executada (ratificada, mas não executável sem adaptador).

## Rollback

Reverter o commit: as flags desaparecem e o cliente volta ao comportamento anterior.

## Comunicação

- Nota no PR do ciclo e no `docs/ROTEIRO-TESTE-REDE.md` (seção da prova visual) quando mesclado.
