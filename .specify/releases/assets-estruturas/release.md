# Release R7 - assets-estruturas

**SemVer:** PATCH (apresentação do cliente). Pacotes permanecem `0.1.0`.

**Data:** 2026-12-23

## Changelog

- `cliente`: barreira e ponte passam a usar os GLB de `mapas/` conforme o PV (`modelo_barreira`/`modelo_ponte`), com respawn da raiz quando o estado muda. Props estáticos (Nó, alavanca, ponto) passam a usar `escala_prop` (1 unidade do GLB = 1 unidade do mundo), corrigindo a redução de 100× que os tornava invisíveis.

## Rastreabilidade

- FR-139-001..005, T001-T006. R6: não executada (ratificada, não executável sem adaptador).

## Rollback

Reverter o commit (só apresentação).

## Comunicação

- Nota no PR do ciclo.
