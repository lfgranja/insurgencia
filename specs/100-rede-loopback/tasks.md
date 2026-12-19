# Tasks — Rede em loopback (100)

- [ ] T001 `Snapshot` determinístico (tick, hash, ouro, jogadores em `BTreeMap`) com serialização e testes.
- [ ] T002 Servidor Lightyear em loopback: escuta `127.0.0.1:0`, publica endereço, loop de ticks de 30 Hz.
- [ ] T003 Validação autoritativa no servidor (`ValidacaoComandos` antes de `agendar_comando`) e teto por peer.
- [ ] T004 Cliente de teste com `Mundo` espelho, aplicação de snapshots e comparação de hash.
- [ ] T005 Testes de integração: 2 clientes, N snapshots, hash conferido, comandos forjados, divergência detectada.
- [ ] T006 Gate: `./verify.sh` verde com a nova dependência; `Cargo.lock` atualizado junto.
- [ ] T007 Artefatos SDD: assess, spec, plan, tasks, checklist, analyze, converge, validate, release + mídia do PR.
- [ ] T008 PR EN para `dev`; ACR ≤2 rodadas; tríade; pós-merge promoção escalada ao SWE.
