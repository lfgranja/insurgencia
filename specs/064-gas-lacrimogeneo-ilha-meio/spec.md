# Spec 064 — Gás lacrimogêneo na entrada escalonada da Ilha Meio

- **Feature**: `gas-lacrimogeneo-ilha-meio` · **Sessão**: `20261207T223000Z-ciclo-064`
- **Base**: `origin/dev = 7652a4a` · **R1**: `go` (`960/3125`)

## Contexto

A Ilha Meio (Rota Central) usa o Desafio de Sincronia: peers distintos sinalizam
dentro de uma janela de 5 s. O GDD fixa a punição para entrada escalonada
(§7:311, §16.4): gás lacrimogêneo de 8 pontos por segundo, expulsão após 3 s e
nenhum progresso. O Núcleo aceitava o sinal tardio como abertura de nova janela e
não tinha dano contínuo — a constante de resistência contínua do escudo estava
reservada sem consumidor.

## Requisitos funcionais

- **FR-064-1**: uma tentativa expirada com 1–2 sinalizadores fica memorizada por
  5 s (`TICKS_MEMORIA_ESCALONADA`).
- **FR-064-2**: um sinal dentro da memória aplica gás a todos os participantes e
  ao retardatário, sem abrir janela e sem incrementar `sincronias_iniciadas`.
- **FR-064-3**: o gás dura 3 s e causa 8 pontos por segundo pela rota única de
  dano.
- **FR-064-4**: com escudo ativo, o gás causa 20 pontos no total (resistência
  contínua de 15%).
- **FR-064-5**: durante o gás a regeneração de Fôlego fica suspensa.
- **FR-064-6**: ao fim do gás o jogador é expulso para
  `POSICAO_EXPULSAO_SINCRONIA` e o sinal `expulsao:<peer>:<tick>` é emitido.
- **FR-064-7**: memória, gás e décimos entram no hash canônico.
- **FR-064-8**: a HUD do cliente exibe os ticks restantes de gás.

## Requisitos não funcionais

- Determinismo: `BTreeSet`/`BTreeMap`, aritmética inteira, nenhum relógio.
- Sem `unwrap`/`panic` em produção, `forbid(unsafe_code)`, `deny(pedantic)`.
- Compatibilidade: nenhuma ação nova em `ACOES_PERMITIDAS`.

## Fora de escopo

Nuvem de gás no mapa, gás na Ilha Central, morte por gás, empurrão direcional,
rede real e topologia de rotas.

## Cenários de aceitação

1. Três peers sinalizam dentro da janela → desafio inicia, sem gás.
2. Um peer sinaliza, a janela expira e outro chega em ≤5 s → gás, sem desafio.
3. Passados 5 s da expiração, um sinal abre janela normalmente.
4. Exposto 3 s sem escudo → 24 de dano e posição de expulsão.
5. Exposto 3 s com escudo → 20 de dano.
6. O hash muda quando o gás muda.
