# Define — Desafio das Três Alavancas da Ilha Topo

**Data**: 2026-12-07 · **Âncora**: `origin/dev = ca06491`.

## Problema

`sinalizar_alavanca` é um token aceito e sem efeito: a ação não altera estado, não é validada por
alcance e não tem campo no hash. O MVP da Ilha Topo (3 alavancas em ordem, 8 s por passo, erro
reinicia em 2 s, limite de 45 s) não existe no núcleo.

## Objetivo

Fazer a ação ter efeito material e determinístico, com consumidor real (cliente Bevy e testes de
simulação), sem sair do contrato existente (sem destino) e sem tocar em regra canônica.

## Fora de escopo

- Guardas adicionais no erro (GDD:381): não há primitiva de spawn de guardas por ilha.
- Permutação da ordem por `match_id` e apresentação visual das alavancas.
- Mapa de 12 ilhas, rotas, 5v5, rede, lobby, Cargo, CI, `PROTOCOL_VERSION`.
- R6/`taskstoissues`: fora da sequência executável da constituição v1.2.2; se invocada, PARE e
  escale ao SWE, nunca simule issue.

## Critérios de sucesso

- SC-001: `Mundo` tem `alavancas` e `desafios_alavanca`; `adicionar_alavanca` cria o desafio ao
  completar três alavancas na mesma ilha.
- SC-002: `ValidacaoComandos::validar` recusa `sinalizar_alavanca` sem alavanca a até 2 m com
  `CodigoRecusa::AlavancaForaDeAlcance`, sem alterar estado.
- SC-003: acionar a alavanca esperada avança o progresso; acionar fora de ordem zera o progresso e
  aplica 60 ticks de bloqueio; a janela de 240 ticks e o orçamento de 1350 ticks reiniciam o desafio.
- SC-004: completar as três na ordem marca `capturada`, controla a ilha, emite
  `ilha_convertida:<id>` e mantém a ilha controlada mesmo sem Súdito convertido.
- SC-005: `hash_estado` cobre alavancas e desafios; replays equivalentes coincidem e um estado com
  progresso difere da baseline.
- SC-006: cliente Bevy agenda `sinalizar_alavanca` com `L`, sem destino, e a HUD mostra o progresso.

## Atores

- Jogador do cliente greybox (tecla provisória `L`).
- Suíte determinística `crates/sim/tests/simulacao.rs`.
- Automação headless que enfileira comandos pelo caminho único `agendar_comando`.
