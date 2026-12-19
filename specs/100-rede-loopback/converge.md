# Converge — 100 Rede em loopback

- Ciclo de especificação: nenhuma implementação de runtime nesta entrega.
- Sem achados de convergência; a implementação da fatia abrirá o próprio `converge.md` e `evidence.md` no ciclo seguinte.
- Implementação (2026-12-19): `crates/servidor` ganhou lib (`protocolo`, `rede`) sobre Lightyear UDP em loopback. Servidor autoritativo: identidade atribuída pelo link (nunca pelo payload), validação por `ValidacaoComandos`, teto de 4 comandos por peer por tick, ordem determinística por `(peer_id, seq)`, snapshot por tick. Cliente de teste: espelho do `Mundo`, aplica os comandos replicados, compara `hash_estado()` por tick e registra divergência.
- `Snapshot` determinístico (tick, hash, Ouro, jogadores em `BTreeMap`) e protocolo JSON versionado (`VERSAO_REDE = 1`).
- Testes: 2 de integração (2 clientes convergem em 60 ticks; comando forjado não é replicado) + 3 unitários do protocolo.
- Gate: `./verify.sh` ALL STAGES OK; 6 gates Python PASS.
- ACR rodada 1 (PR #180): APPROVE com 5 médios; corrigidos: janela de replay intra-tick (lote monotônico por peer), cadência real de 30 Hz no servidor, testes que não passam vazios (comandos aplicados e deslocamento), forja determinística com recusa estável (`Recusa` no protocolo) e divergência encerra o cliente. Baixos aceitos: atribuição de id por ordem de conexão, sem retransmissão/resync, sem remoção de peer desconectado. O modo `--rede N` do CLI citado no plan não foi entregue: a superfície da fatia é a lib.
- Resync (2026-12-19): o servidor guarda os últimos 300 ticks (snapshot + comandos) e reenvia sob `PedirReplay { de }`; o cliente bufferiza ticks fora de ordem em `BTreeMap`, aplica em ordem estrita, pede replay do primeiro tick ausente e encerra em divergência de hash.
- Teste de perda simulada: um cliente descarta o primeiro tick 5 e recupera por replay, convergindo com o servidor e o outro cliente.
- ACR rodada 1 (PR #183): BLOCK por bug real no dreno do buffer (aplicava um tick por mensagem); corrigido recalculando o próximo tick dentro do laço. Também: recusa de replay fora da janela compara `de` com o tick mais antigo (helper `replay_cobre` com teste), `ResultadoCliente.completo` impede falso `convergiu`, o histórico reaproveita o snapshot já enviado, `VERSAO_REDE = 2` por causa do novo variant e o pedido de replay usa só o próprio link.
