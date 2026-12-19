# Release R7 — rede-loopback

**SemVer:** MINOR no changelog local. A versão do workspace permanece `0.1.0`; nenhum `Cargo.toml` é bumpado neste ciclo.

**Data:** 2026-12-19

## Changelog

- Especificação da fatia mínima de rede autoritativa em loopback (`specs/100-rede-loopback/`): servidor contínuo Lightyear em `127.0.0.1`, snapshot determinístico, dois clientes com `Mundo` espelho, hash conferido, validação autoritativa e condições CL-7; sem LAN, hosting, contas, lobby ou deploy.

## Rastreabilidade

- FR-100-1..8, T001–T008 (`specs/100-rede-loopback/tasks.md`).
- Assess com `go`: `.specify/assessments/rede-loopback/decision.md` (herda `rede-real` rodada 3). Sem bug associado. R6 N/A (BF-007).

## Rollback

Reverter o commit: a spec e os artefatos SDD somem; nenhum runtime, dependência ou dado é afetado.

## Implementação (2026-12-19)

- `crates/servidor` ganhou a lib de rede em loopback (`protocolo` + `rede`) sobre Lightyear UDP: servidor autoritativo com snapshot por tick e cliente de teste com espelho e verificação de hash; comando forjado não é replicado. Sem LAN, hosting, contas ou deploy.
- Dependências: `lightyear =0.31.0` (UDP, raw connection, sem features padrão), `bevy`, `bevy_state`, `serde`, `serde_json`, `thiserror` no crate `servidor`; `Cargo.lock` atualizado junto.

## Resync (2026-12-19)

- Recuperação de perda na fatia loopback: histórico de 300 ticks no servidor, pedido de replay pelo cliente, buffer fora de ordem e aplicação em ordem estrita; divergência de hash continua encerrando o cliente. Sem retransmissão do lado do servidor fora do pedido e sem resync de estado completo.

## Extensão LAN (2026-12-19)

- Bind configurável no servidor de rede (`novo_em`), permitindo LAN (ex.: `0.0.0.0:0`) sem mudar o padrão loopback; teste de convergência por interface não-loopback. Rede confiável, sem token público; duas máquinas `[NV]`.

## Duas máquinas de rede (2026-12-19)

- Prova de LAN entre pilhas de rede independentes (dois network namespaces + veth) com script reproduzível; cliente com bind de origem adequado a servidores não-loopback. VMs (Firecracker) não são necessárias para a prova no mesmo kernel; dois hosts físicos seguem `[NV]`.

## Token de peer (2026-12-19)

- Autenticação opcional por token compartilhado na rede: desafio por nonce e prova SHA-256; identidade só após prova; recusa estável e link ignorado. Sem token, loopback segue aberto. Não substitui TLS nem identidade por jogador; é a base do CL-7 para exposição.

## Entrada tardia (2026-12-19)

- Servidor com limites de início/teto de jogadores e reenvio do histórico completo ao entrar no meio da partida; cliente reconstrói o espelho antes de enviar comandos. O resync é por replay determinístico de comandos (não há serialização integral do estado); o histórico é limitado ao teto de partida.
