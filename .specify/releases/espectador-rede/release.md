# Release R7 — espectador-rede

**SemVer:** MINOR no changelog local deste release (nova API pública no crate compartilhado); não há arquivo de changelog versionado. As versões dos pacotes permanecem `0.1.0`.

**Data:** 2026-12-20

## Changelog

- `ClienteRede::novo_espectador(servidor, ticks_alvo)`: cliente somente-recepção (flag `sem_comandos`) que conecta e espelha sem enviar comandos.
- `ClienteRede::mundo()`: acesso somente-leitura ao `Mundo` espelhado.
- Teste `espectador_espelha_sem_enviar_comandos`: convergência com 0 comandos aplicados.

## Rastreabilidade

- FR-116-001..005, T001–T003. Fase 2 do assess `fatia-jogavel-rede`. R6: não executada (ratificada, mas não executável sem adaptador).

## Rollback

Reverter o commit: a API e o teste somem. Nenhum dado ou migração.
