# Research — PEER_ID dinâmico

## Eixo 1 — código atual

- `crates/cliente/src/main.rs`: `const PEER_ID: u64 = 1;` usado em 73 pontos/43 funções (sistemas Bevy e helpers puros): comandos, câmera/HUD, `mover`, fila de rede e molduras de peers.
- `crates/rede/src/rede.rs`: `ClienteRede` mantém `EstadoCliente.id: Option<u64>`; não expõe leitura pública dessa identidade.
- `crates/rede/src/espectador.rs`: `EspectadorCompartilhado` roda `ClienteRede` em thread e publica somente o `Mundo` espelhado.
- `crates/cliente/src/main.rs::sincronizar_rede` copia `espelho.tick > simulacao.tick` e sincroniza `seq`/`request_id` do jogador local; usa `PEER_ID` fixo.

## Conclusão

A correção é: expor a identidade atribuída pelo servidor (`ClienteRede::id` → `EspectadorCompartilhado::id`), guardar a identidade local num recurso Bevy (`PeerLocal`) atualizado em `sincronizar_rede`, e trocar os usos de `PEER_ID` por esse recurso (sistemas) ou parâmetro `peer_id` (helpers puros).
