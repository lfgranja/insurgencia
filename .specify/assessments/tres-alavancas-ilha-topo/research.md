# Research — Desafio das Três Alavancas da Ilha Topo

**Data**: 2026-12-07 · **Âncora**: `origin/dev = ca06491` · **Fontes**: GDD canônico (leitura local) e código do ALVO.

## Pergunta decisória

Como implementar o Desafio das Três Alavancas sem inventar mapa, sem destino no comando
(`sinalizar_alavanca` não o carrega) e sem criar segunda fonte de verdade fora do núcleo?

## Evidência local (código)

| Fonte | Achado |
|---|---|
| `crates/sim/src/lib.rs:245,284` | `sinalizar_alavanca` está na whitelist e dispensa destino; o contrato já decidiu que a interação é por proximidade. |
| `crates/sim/src/lib.rs:1007-1088` | `fase_skills` não trata a ação: hoje o comando é aceito e descartado. |
| `crates/sim/src/lib.rs:480-487` | `Ilha` só tem `id`, `controlada` e `controle_ticks`: não há noção de desafio por ilha. |
| `crates/sim/src/lib.rs:1564-1590` | `fase_controle_ilhas` limpa `controlada` sem presença de Súdito convertido — uma captura por desafio precisa sobreviver a essa limpeza. |
| `crates/sim/src/lib.rs:2394-2418` | `hash_estado` cobre estruturas, ilhas, Nós, sinais; estado novo precisa entrar para provar determinismo. |
| `crates/sim/src/lib.rs:626-634` | `semear_espelho_local` é o único seed do cliente; é o lugar natural das alavancas do protótipo. |

## Evidência documental (GDD)

| GDD | Regra |
|---|---|
| `:917` | Interagir com Desafio de Ilha: até 2 m; "a proximidade é a permissão: não há menu de contexto"; alternativa por teclado `F` no jogo final. |
| `:1502` | Ilha Topo: ativar 3 alavancas na ordem correta; 8 s por alavanca; erro reinicia em 2 s; limite de 45 s. |
| `:1519-1521` | Critério de aceitação: sequência correta captura e emite evento; fora de ordem reinicia em 2 s sem captura; erro reinicia só a ilha. |
| `:376,381` | Erro na ordem reinicia as 3 alavancas e atrai guardas — a parte de guardas fica fora deste ciclo (sem primitiva). |

## Decisão de pesquisa

1. **Sem destino**: o núcleo resolve a alavanca mais próxima do jogador dentro de 2 m, com
   desempate pelo menor `id`. Isso respeita o contrato existente e o GDD:917.
2. **Ordem fixa por partida**: no protótipo, a ordem é a crescente de `id` das três alavancas da
   ilha. É determinística e documentada como `[HIPÓTESE]`; uma permutação por `match_id` fica para
   quando houver apresentação visual que permita ao jogador deduzir a ordem.
3. **Estado no núcleo**: `Alavanca` (id, ilha, posição) e `DesafioAlavanca` (ordem, progresso,
   janela, bloqueio, orçamento, capturada) em `Mundo`, serializados no hash.
4. **Captura persistente**: `fase_controle_ilhas` ignora ilhas cujo desafio está `capturada`, para
   que a captura não seja desfeita no tick seguinte.

## Cobertura idiomática

Fontes primárias apenas em português (GDD do próprio projeto) e leitura do código Rust local.
Nenhuma fonte externa foi necessária: a decisão não depende de padrão de terceiros.
