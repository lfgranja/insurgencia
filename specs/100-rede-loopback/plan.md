# Plan — 100 Rede em loopback

**Base**: `origin/dev` `9ce5b26`; worktree `.specify/queue/worktrees/ciclo-100`.
**Insumos**: `.specify/assessments/rede-real/decision.md` (rodada 3, `go` condicional), `spike-rede-2026-12-18.md` (`[EV]`: Lightyear UDP loopback com 2 clientes e hash do `sim` conferido), ADR-004.
**Constituição**: v1.2.2; R1 satisfeito pelo `go`; R3 = 0; R6 N/A (BF-007).

## Abordagem

- **Transporte**: Lightyear 0.31 (`udp`, `raw_connection`; `default-features = false` + `std,client,server,udp,raw_connection`, como provado no spike) no crate `servidor`; o `sim` permanece sem dependência de rede.
- **Servidor** (`crates/servidor`): modo `--rede N` (N ticks) que sobe um `App` Lightyear, escuta `127.0.0.1:0`, publica o endereço, roda o `Mundo` por N ticks e responde snapshots; comandos recebidos passam por `ValidacaoComandos` e `agendar_comando`.
- **Cliente de teste** (`crates/servidor/tests/`): dois `App` cliente em threads, cada um com `Mundo` espelho, aplica comandos e snapshots e compara o hash.
- **Snapshot** (`crates/contratos` ou `servidor`): struct com `tick`, `hash`, `ouro` e jogadores em `BTreeMap`, serializada de forma determinística.
- **CL-7**: identidade do peer vem do `RemoteId`/endereço do transporte (nunca do payload), validação autoritativa no servidor, teto de comandos por peer por tick, sem join público.

## Superfície de mudança

- `crates/servidor/src/main.rs` (+ testes em `crates/servidor/tests/`).
- `crates/servidor/Cargo.toml` (dependência Lightyear) e `Cargo.lock` (com a dependência).
- Possivelmente `crates/contratos` para o `Snapshot` (revisar no implement).
- `crates/sim`, `crates/cliente`, GDD: sem mudança.

## Riscos

- Lightyear no workspace aumenta muito o tempo de build do gate (Bevy já está no cliente; servidor passaria a depender de lightyear) `[INF]`.
- Integração da API de mensagens do Lightyear não foi provada no spike (só o link cru) `[NV]`; o plan admite começar pelo link cru com payload próprio se a mensagem não drenar.
- Loopback não prova LAN/NAT; nada aqui alega rede pública.

## Testes previstos

- Servidor publica endereço loopback e nenhuma interface externa é aberta.
- Dois clientes conectam e recebem N snapshots com tick crescente.
- Hash do cliente igual ao do servidor ao fim de uma sequência determinística de comandos.
- Comandos forjados (peer não autorizado, seq repetido, ação inválida) recusados com código estável.
- Divergência de hash encerra o cliente com erro explícito.
