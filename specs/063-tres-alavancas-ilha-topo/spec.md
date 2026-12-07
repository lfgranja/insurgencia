# Feature Specification: Desafio das Três Alavancas da Ilha Topo — BF-015b (ciclo 063)

**Feature ID**: 063 · **Status**: Especificado · **Branch**: `feature/063-tres-alavancas-ilha-topo` · **Created**: 2026-12-07 · **Âncora**: `origin/dev = ca06491` · **R1**: `go` (`.specify/assessments/tres-alavancas-ilha-topo/decision.md`) · **Score**: 768/3125 (`4×4×4×3×4`).

**Input**: decisão 80/20 acima. Consumidor nomeado: jogador do cliente Bevy (tecla provisória `L`) e a
suíte determinística `crates/sim/tests/simulacao.rs`.

Todos os números — alcance 2 m, janela 8 s, reinício 2 s, limite 45 s, três alavancas — são
**`[HIPÓTESE]`/protótipo** de GDD:917/1502, lido e nunca reescrito. Nenhuma regra canônica nova.

## User Scenarios

### US1 — A alavanca ao alcance é acionada (P1)

Um jogador a até 2 m de uma alavanca envia `sinalizar_alavanca` (sem destino). O núcleo resolve a
alavanca mais próxima, desempatando pelo menor `id`, e aplica a regra da sequência.

**Independent Test**: `alavanca_mais_proxima` devolve `Some((id, ilha))` para posição sobre a
alavanca e `None` a 5 m; `ValidacaoComandos::validar` devolve `AlavancaForaDeAlcance` no segundo caso.

### US2 — Sequência correta captura a ilha (P1)

Acionar as três alavancas na ordem `ordem` avança `progresso` de 0 a 3 e, no último passo, marca
`capturada`, deixa a ilha `controlada` com `controle_ticks = TICKS_CONTROLE_ILHA` e emite
`ilha_convertida:<ilha>`.

**Independent Test**: percorrer as três posições, um `avancar_tick` por sinal, conferindo
`progresso == 1..3`, `capturada`, `ilhas[&1].controlada`, o sinal na fila e hash diferente do inicial;
em seguida, cinco ticks sem Súdito convertido e a ilha continua controlada.

### US3 — Erro, janela e limite reiniciam a sequência (P1)

- Alavanca fora de ordem: `progresso = 0`, `bloqueado_ticks = 60`, sinal `alavanca_reiniciada:<ilha>`,
  sem captura.
- Mais de 240 ticks entre duas ativações válidas: `progresso = 0`.
- Orçamento de 1350 ticks esgotado: `progresso = 0` e `ticks_restantes` recarregado.

**Independent Test**: um teste por regra em `crates/sim/tests/simulacao.rs`.

### US4 — Consumidor no cliente e HUD (P2)

O cliente Bevy agenda `sinalizar_alavanca` com `destino: None` ao pressionar `L`, com `seq` e
`request_id` monotônicos, e a HUD exibe `Alavancas: n/3 (capturada)` a partir do espelho autoritativo.
`semear_espelho_local` passa a semear três alavancas da ilha 1 em `POSICOES_ALAVANCAS_LOCAIS`.

**Independent Test**: inspeção do código e compilação `cargo check --locked -p insurgencia-cliente
--all-targets`; sem UI real observada nesta sessão.

## Requirements

- **FR-001**: `Mundo` expõe `alavancas: BTreeMap<u64, Alavanca>` e
  `desafios_alavanca: BTreeMap<u64, DesafioAlavanca>`; `adicionar_alavanca(id, ilha_id, posicao)` cria
  o desafio ao completar `TOTAL_ALAVANCAS` na ilha, sem reiniciar desafio existente.
- **FR-002**: `alavanca_mais_proxima(posicao)` é pública, determinística (`total_cmp` + menor `id`) e
  limitada por `ALCANCE_ALAVANCA_M`.
- **FR-003**: `ValidacaoComandos::validar` recusa `sinalizar_alavanca` sem alavanca ao alcance com
  `CodigoRecusa::AlavancaForaDeAlcance`, antes de qualquer efeito.
- **FR-004**: `fase_skills` trata a ação por `aplicar_sinalizar_alavanca`, que só devolve `true`
  quando altera estado; `seq`/`request_id` avançam apenas no aceite.
- **FR-005**: `avancar_desafios_alavanca` roda antes de `fase_skills` e aplica janela, bloqueio e
  orçamento; `fase_controle_ilhas` preserva ilha com desafio `capturada`.
- **FR-006**: `hash_estado` serializa alavancas e desafios de forma canônica.
- **FR-007**: `semear_espelho_local` semeia as três alavancas locais; o cliente as usa por `L` e a HUD
  mostra o progresso.
- **FR-008**: nenhuma mudança em `ACOES_PERMITIDAS` (16 tokens), `acao_exige_destino`, Cargo,
  `PROTOCOL_VERSION`, CI, rede ou GDD.

## Success Criteria

- **SC-001**: dois mundos com a mesma sequência de sinais têm hashes iguais; um mundo com progresso
  difere da baseline.
- **SC-002**: `cargo test -p insurgencia-sim --test simulacao` passa com 127 testes (121 + 6 novos).
- **SC-003**: `cargo clippy --locked -p insurgencia-sim -p insurgencia-cliente --all-targets -- -D
  warnings` e `cargo fmt --all -- --check` limpos.
- **SC-004**: `cargo check --locked -p insurgencia-cliente --all-targets` compila.
- **SC-005**: os cinco gates Python do ALVO passam.

## Key Entities

`Alavanca`, `DesafioAlavanca`, `Mundo.alavancas`, `Mundo.desafios_alavanca`,
`CodigoRecusa::AlavancaForaDeAlcance`, `POSICOES_ALAVANCAS_LOCAIS`.

## Assumptions

- O GDD é a fonte dos números citados; `[HIPÓTESE]` marca que não são cânone promovido.
- O jogador só interage por proximidade; não há menu de contexto (GDD:917).
- A ordem crescente de `id` é suficiente para o protótipo; a permutação visual fica para depois.
