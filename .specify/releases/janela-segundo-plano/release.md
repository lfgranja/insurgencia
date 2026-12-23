# Release R7 - janela-segundo-plano

**SemVer:** PATCH (comportamento do cliente). Pacotes permanecem `0.1.0`.

**Data:** 2026-12-23

## Changelog

- `cliente`: a janela abre minimizada, sem foco e `AlwaysOnBottom` por padrão; `--primeiro-plano` é o único caminho para foco, e `--minimizado` sempre vence. Capturas continuam funcionando no modo segundo plano.

## Rastreabilidade

- FR-137-001..005, T001-T006. R6: não executada (ratificada, não executável sem adaptador).

## Rollback

Reverter o commit (sem estado persistido).

## Comunicação

- Nota no PR do ciclo.
