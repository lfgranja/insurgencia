# Intake — Desafio das Três Alavancas da Ilha Topo (BF-015b, ciclo 063)

**Data**: 2026-12-07 · **Sessão**: `20261207T120000Z-tres-alavancas` · **Âncora**: `origin/dev = ca06491` · **ALVO**: `insurgência` (`/home/luis/development/MDMV/projetos/insurgencia`).

## Problema observado

`SinalizarAlavanca` existe como token de contrato desde a fixação da whitelist, mas o núcleo não tem
estado, efeito nem validação de alcance para ele:

- `ACOES_PERMITIDAS` contém `"sinalizar_alavanca"` (`crates/sim/src/lib.rs:245`).
- `acao_exige_destino("sinalizar_alavanca")` devolve `false` (`:284`), como manda o contrato: a
  proximidade é a permissão (GDD:917).
- `fase_skills` não tem ramo para a ação (`:1007-1088`): o comando é aceito e não faz nada.
- `Mundo` não possui alavancas nem progresso de desafio; `semear_espelho_local` semeia ilhas, súdito
  e Nós, mas nenhuma alavanca.

O GDD fixa o critério de aceitação do MVP: *"A sequência correta das três alavancas em até 45 s
captura a ilha e emite o evento ao servidor. Uma alavanca fora de ordem reinicia a sequência em
2 s, com aviso visual, sem captura."* (GDD:1519-1520; ver também GDD:1502 e GDD:376/381).

## Por que agora

- É `IMPLEMENTAÇÃO` com consumidor nomeado: jogador do cliente Bevy (cliente greybox) e automação
  determinística dos testes de simulação.
- O comportamento observável que muda é explícito e barato de provar: antes, `sinalizar_alavanca`
  era um no-op silencioso; depois, aciona alavanca ao alcance, avança sequência, reinicia em erro e
  captura a ilha.
- Não exige dependência nova, mudança de Cargo, protocolo, rede, CI ou GDD.

## Restrições

- Todos os números (2 m, 8 s, 2 s, 45 s) são `[HIPÓTESE]`/protótipo do GDD, não cânone.
- Nenhuma regra canônica é reescrita; o GDD é lido, nunca editado.
- Trabalho alheio no checkout compartilhado (200 paths untracked, 76 modificados, sem entrada no
  ledger) permanece intocado: é `desconhecido` e não é herdado.
