# Concept — opções

## Opção A (recomendada) — identidade do link exposta ao cliente

- `ClienteRede::id() -> Option<u64>` lê `EstadoCliente.id`; `EspectadorCompartilhado` mantém `AtomicU64` atualizado na thread e expõe `id() -> u64` (zero antes do `BemVindo`).
- Cliente ganha o recurso `PeerLocal(u64)` (default `PEER_ID_PADRAO = 1` no solo); `sincronizar_rede` grava o id do servidor quando > 0.
- Sistemas Bevy recebem `peer: Res<PeerLocal>` (ou `ResMut` em `sincronizar_rede`); helpers puros ganham `peer_id: u64`.
- `PEER_ID_PADRAO` permanece como identidade do espelho solo/semeadura (P1/P2/P3 de scaffold).

## Opção B — flag `--peer-id N` na linha de comando

O operador informa o id; não reflete a atribuição real do servidor (ordem de conexão), podendo divergir do link. Descartada.

## Opção C — ler o id de dentro do `Mundo` espelhado

Não há campo de "jogador local" no `Mundo`; pediria mudar o `sim` (contrato/determinismo) para um dado de cliente. Descartada.
