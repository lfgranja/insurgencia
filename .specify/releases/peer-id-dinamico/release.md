# Release R7 - peer-id-dinamico

**SemVer:** PATCH (integração cliente-rede). Pacotes permanecem `0.1.0`.

**Data:** 2026-12-24

## Changelog

- `rede`: `ClienteRede::id()` e `EspectadorCompartilhado::id()` expõem o `peer_id` atribuído pelo servidor ao link.
- `cliente`: o jogador local passa a usar o recurso `PeerLocal` (default 1 no solo), atualizado pelo `BemVindo` no modo conectado; comandos, `mover`, HUD, canalização e fila de rede usam `peer.0` em vez do `PEER_ID = 1` fixo.

## Rastreabilidade

- FR-141-001..005, T001-T006, SC-141-001..003. R6: não executada.

## Rollback

Reverter o commit da feature; nenhum estado persistido.

## Comunicação

- PR para `dev` com mídia MDMV em `docs/media/peer-id-dinamico/`.
