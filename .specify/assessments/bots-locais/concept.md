# Concept: bots locais determinísticos

- **Slug**: bots-locais
- **Created**: 2026-12-12
- Recommended option: A — Policy pura na lib + flag opt-in no cliente

## Options

### Option A — Policy pura + flag `--bots` (recomendada)

- **Sketch**: `comandos_bots` puro em `crates/cliente/src/lib.rs` decide por
  `BTreeMap` ascendente: os 3 primeiros bots (1/Nó) emitem `propaganda_no`
  1× ao atingir nível 3 já posicionados no Nó (spawn determinístico); demais
  bots idle. O binário ganha `--bots`: semeia peers extras (4..=10), roda a
  policy antes de `avancar_simulacao` e rotula a HUD. Sem mover/coletar/
  construir/atacar.
- **Appetite**: small/medium (budget) — ≈200–250 LOC com testes pelo
  diagnóstico de viabilidade; `sim` zero mudança.
- **Trade-offs**: vitória provável e hash reproduzível prováveis em harness
  tick-a-tick fora da GUI; custo real é a sincronização visual de molduras
  (mantidas em 3) e o risco de leitura teatral — mitigado pelo rótulo.
- **Rabbit holes**: transformar bots em IA de jogo balanceada; molduras
  p/ 10 peers; fingir paridade CLI (o lote pré-validado a nível 1 recusa
  `propaganda_no` — fora de escopo declarado).

### Option B — Só harness/teste, sem flag no cliente

- **Sketch**: policy pura + teste de vitória no `cliente --lib`, nenhum
  comportamento novo no binário jogável.
- **Appetite**: small.
- **Trade-offs**: prova de determinismo barata, mas o jogador solo não
  vê/joga a escala nova — entrega de laboratório, não de produto.
- **Rabbit holes**: harness virar framework de simulação paralelo ao CLI.

### Option C — Bots com repertório completo (mover/coletar/construir)

- **Sketch**: bots executam loop de jogo completo (ir ao ponto, coletar,
  construir, defender) como jogadores críveis.
- **Appetite**: large.
- **Trade-offs**: partida local convincente, mas cada ação nova multiplica
  estados de validação (destinos exatos, níveis, custos) e o risco de
  dessincronia GUI×harness — desproporcional ao objetivo (escala+vitória).
- **Rabbit holes**: balanceamento de IA; determinismo multi-tick/frame.

### Do-nothing

Solo com fixtures passivas: zero custo, mas molduras/vitória em grupo
seguem sem exercício e o caminho p/ NC-3 continua sem pré-condição local.

## Recommendation

**Opção A**, appetite small/medium: é a menor fatia que entrega
comportamento observável (partida 10-peer até vitória provável, rótulo na
HUD) com prova fora da GUI e zero toque no `sim`. B entra inteira como
teste da A; C vira ciclo próprio se A for aceita e a rede avançar.

## Out of Scope

- Rede/lobby/matchmaking/NAT; equipes/funções por bot; molduras 4..=10.
- Paridade de hash com o servidor CLI (lote pré-validado — ver research).
- Qualquer ação além de `propaganda_no` 1×/líder (+ spawn determinístico).

## Assumptions to Validate

- A1: líderes spawnados exatamente em `POSICOES_NOS_LOCAIS` passam na
  validação estrita (`ponto_igual`/`total_cmp`) — validar no teste da lib.
- A2: `no_alvo.is_some()` é sinal suficiente de “já agiu” p/ emitir 1× —
  validar por asserção de contagem no harness.
- A3: o rótulo cabe a 720p sem estourar o painel clipado — validar por captura.
