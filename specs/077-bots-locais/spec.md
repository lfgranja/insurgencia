# Spec — Bots locais determinísticos (077)

- **Feature**: 077-bots-locais
- **Tipo**: IMPLEMENTAÇÃO (assess `bots-locais` com `Verdict: go`)
- **Base**: `origin/dev` @ `4c22a02` (076 mergeado; assess `rede-real` com `needs-clarification` — NC-3 não invocada)
- **Preservado**: sem `--bots`, cliente/sim/servidor idênticos ao 075/076 (default off); `sim`/hash intocados.

## Requisitos

- **FR-077-1 — Policy pura na lib**: `comandos_bots(&Mundo, &[u64]) -> Vec<Comando>`
  em `crates/cliente/src/lib.rs`, determinística (iteração ascendente dos
  peers, sem relógio/rand/`HashMap`): para cada bot posicionado exatamente
  num Nó de Controle (`POSICOES_NOS_LOCAIS`), com `nivel >= 3` e ainda sem
  alvo (`no_alvo.is_none()`), emite **um** `propaganda_no` com destino =
  posição exata do Nó, pré-validado por `ValidacaoComandos::validar` com
  `seq/request_id = jogador.seq/request_id + 1`. Fora dessas condições,
  nada é emitido.
- **FR-077-2 — Flag opt-in `--bots`**: o binário aceita `--bots`; semeia os
  peers 4..=10 (líderes 4,5,6 exatamente nos 3 Nós; 7..10 em posições
  determinísticas fora dos Nós), executa a policy antes de
  `avancar_simulacao` e agenda os comandos na mesma fila do humano.
  Sem a flag, nenhum peer extra e nenhuma policy rodam.
- **FR-077-3 — Rótulo anti-teatro na HUD**: com bots ativos, o texto
  principal exibe permanentemente `Bots locais: 7 (espelho, sem rede)`;
  as molduras existentes seguem rotuladas `(espelho)`.
- **FR-077-4 — Harness de vitória**: teste na lib roda o loop
  policy→`agendar_comando`→`avancar_tick` (1 decisão/tick) com 10 peers
  semeados como na FR-077-2 até `ResultadoPartida::Vitoria` em <4000 ticks,
  e a segunda execução produz o **mesmo** `hash_estado()` final.
- **FR-077-5 — Zero toque no núcleo**: nenhuma mudança em `crates/sim`,
  `crates/servidor` ou `crates/contratos`; nenhuma dependência nova.

## Fora de escopo

Rede/lobby/matchmaking/NAT (NC-3 do assess `rede-real`), bots com repertório
de jogo (mover/coletar/construir/atacar), molduras individuais p/ bots
4..=10, equipes/funções reais 5v5, paridade de hash com o servidor CLI,
regras canônicas novas, deploy/promoção (SWE).

## Aceite

1. Harness (FR-077-4) verde: vitória <4000 ticks + hashes iguais em 2 runs.
2. Testes unitários da policy: nada antes do nível 3; nada fora do Nó;
   nada ao segundo disparo (`no_alvo`); comando emitido passa em
   `ValidacaoComandos::validar`.
3. Capturas headless sem janela 1280×720 antes/sem-bots × depois/com-bots
   mostrando o rótulo; sem a flag, layout idêntico ao 075.
4. `./verify.sh` verde local e CI verde no head exato; ACR ≤2 rodadas;
   diff sem `crates/sim|servidor|contratos`.
