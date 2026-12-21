# Release R7 — fila-comandos

**SemVer:** MINOR no changelog local deste release (nova API pública no crate compartilhado); não há arquivo de changelog versionado. As versões dos pacotes permanecem `0.1.0`.

**Data:** 2026-12-21

## Changelog

- `insurgencia_rede::rede::FilaComandos`: fila `Send + Sync` e clonável de comandos `(acao, destino)` com `nova`, `enviar` e `proximo`.
- `ClienteRede::novo_com_fila`: consome um comando por frame e desativa o mover padrão enquanto a fila existe.
- Teste `fila_de_comandos_dirige_a_rede`.

## Rastreabilidade

- FR-120-001..005, T001–T003. Fase 3 do assess `fatia-jogavel-rede`. R6: não executada (ratificada, mas não executável sem adaptador).

## Rollback

Reverter os commits: a fila e o teste somem; o comportamento atual permanece. Nenhum dado ou migração.
