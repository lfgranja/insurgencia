# Tasks — Rede em loopback (100)

- [x] T001 `Snapshot` determinístico (tick, hash, ouro, jogadores em `BTreeMap`) com serialização e testes.
- [x] T002 Servidor Lightyear em loopback: escuta `127.0.0.1:0`, publica endereço, loop de ticks de 30 Hz.
- [x] T003 Validação autoritativa no servidor (`ValidacaoComandos` antes de `agendar_comando`) e teto por peer.
- [x] T004 Cliente de teste com `Mundo` espelho, aplicação de snapshots e comparação de hash.
- [x] T005 Testes de integração: 2 clientes, N snapshots, hash conferido, comandos forjados, divergência detectada.
- [x] T006 Gate: `./verify.sh` verde com a nova dependência; `Cargo.lock` atualizado junto.
- [x] T007 Artefatos SDD: assess, spec, plan, tasks, checklist, analyze, converge, validate, release + mídia do PR.
- [ ] T008 PR EN para `dev`; ACR ≤2 rodadas; tríade; pós-merge promoção escalada ao SWE. (em execução)
- [x] T009 Histórico de ticks no servidor (janela de 300) para reenvio.
- [x] T010 `PedirReplay` no protocolo e reenvio do histórico ao cliente.
- [x] T011 Buffer fora de ordem no cliente + pedido de replay com folga.
- [x] T012 Teste de perda simulada com recuperação e gate.
- [x] T013 Parcela de rede do aceite MVP §16.4 em loopback: duas partidas consecutivas, uma com cliente modificado (teste de integração herdado e completado).
- [x] T014 Bind configurável (`ServidorRede::novo_em`), com loopback como padrão.
- [x] T015 Teste de tráfego pela interface não-loopback (clientes no IP da LAN).
- [x] T016 Documentar a autorização LAN, limites (rede confiável, duas máquinas `[NV]`) e evidência.
- [x] T017 Prova "duas máquinas" via dois network namespaces independentes + veth, com script reproduzível.
- [x] T018 Cliente liga `0.0.0.0:0` quando o servidor não é loopback (antes forçava 127.0.0.1).
