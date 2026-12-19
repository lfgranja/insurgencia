# Converge — 100 Rede em loopback

- Ciclo de especificação: nenhuma implementação de runtime nesta entrega.
- Sem achados de convergência; a implementação da fatia abrirá o próprio `converge.md` e `evidence.md` no ciclo seguinte.
- Implementação (2026-12-19): `crates/servidor` ganhou lib (`protocolo`, `rede`) sobre Lightyear UDP em loopback. Servidor autoritativo: identidade atribuída pelo link (nunca pelo payload), validação por `ValidacaoComandos`, teto de 4 comandos por peer por tick, ordem determinística por `(peer_id, seq)`, snapshot por tick. Cliente de teste: espelho do `Mundo`, aplica os comandos replicados, compara `hash_estado()` por tick e registra divergência.
- `Snapshot` determinístico (tick, hash, Ouro, jogadores em `BTreeMap`) e protocolo JSON versionado (`VERSAO_REDE = 1`).
- Testes: 2 de integração (2 clientes convergem em 60 ticks; comando forjado não é replicado) + 3 unitários do protocolo.
- Gate: `./verify.sh` ALL STAGES OK; 6 gates Python PASS.
