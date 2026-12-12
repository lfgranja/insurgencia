# Intake: rede real (ADR-004) — caminho até partida multi-jogador autoritativa

- **Slug**: rede-real
- **Created**: 2026-12-12
- **Source**: seleção do operador na abertura do ciclo 80/20 (2026-12-12) + `docs/adr/004-migracao-bevy-lightyear.md`
- **Type**: feature

## Idea (as captured)

Diagnosticar prospectivamente a rede real do Insurgência: o que a ADR-004
exige, qual é o gap do estado atual (sim determinístico + cliente espelho +
servidor CLI) até uma partida multi-jogador autoritativa, e quais fatias
mínimas demonstráveis existem — produzindo um `decision.md` fundamentado
(`go`/`needs-clarification`/`kill`), sem implementar networking neste disparo.

## Restated

Avaliar, com fontes primárias e inventário do código atual, se e como sair
do modo local (espelho em processo) para rede autoritativa com múltiplos
clientes reais, preservando determinismo, soberania do jogador e o gate do
alvo.

## Origin & Context

- **Raised by**: operador, ao escolher a direção "Assess rede real (ADR-004)"
  na questão de abertura (demais DEFERs sem consumidor executável hoje;
  rede é a capacidade que daria consumidor a eles).
- **Trigger**: fechamento do ciclo 075 (`origin/dev = e56161f`); PR #111
  (`dev → main`) OPEN/CLEAN na fila do SWE, drenado na abertura.
- **Contexto no disco** (ponteiro, não verificação): ADR-004 adotou Bevy
  0.20.1 + Lightyear 0.31.0, mas nenhum `Cargo.toml` depende de Lightyear;
  `crates/servidor` é CLI headless sobre stdin; `crates/cliente` roda um
  `Mundo` espelho local; `crates/contratos` define `PROTOCOL_VERSION = 1` e
  tipos de pacote sem transporte.

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — Lightyear 0.31.x é compatível com Bevy 0.20.1/toolchain 1.99.1 atuais, ou a versão pinada na ADR-004 já envelheceu?]
- [NEEDS CLARIFICATION: NC-2 — Qual é o escopo mínimo demonstrável (loopback/LAN com N clientes? internet com NAT?) e quem hospeda o servidor?]
- [NEEDS CLARIFICATION: NC-3 — Há autorização explícita do SWE para networking (non-goal atual do `AGENTS.md` sem autorização), ou o `go` deste assess fica condicionado a ela?]
- [NEEDS CLARIFICATION: NC-4 — Identidade de peer e anti-forja: o contrato atual (`peer_id` declarado pelo cliente) basta para a primeira fatia?]

## Saída para o próximo estágio

NCs `NC-1…NC-4` seguem ao `research.md`, cada uma com destino único
(respondida com fonte / segue `[NV]` / bloqueante). Este assess para no
`decision.md`; specify só com gatilho novo citando R1.
