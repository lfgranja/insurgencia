# Intake — Gás lacrimogêneo na entrada escalonada da Ilha Meio

- **Sessão**: `20261207T223000Z-ciclo-064` · **Título**: `insurgencia - gas lacrimogeneo na entrada escalonada`
- **ALVO**: `insurgência` · **Base**: `origin/dev = 7652a4a` (worktree `.specify/queue/worktrees/cycle-064`)
- **Data do baseline**: 2026-12-07T23:03Z

## Problema observado (`[EV]`)

O GDD aceita como critério de MVP da Ilha Meio (GDD §16.4, "Ilha Meio") que
"entrada pingada (acima de 5 s) aplica gás lacrimogêneo — 8 pontos de dano por
segundo e expulsão após 3 s de exposição contínua — e não captura". O GDD §7:311
reafirma: "entrando em 5,2 s, todos são repelidos por gás lacrimogêneo e nenhum
progresso é registrado".

No código (`crates/sim/src/lib.rs`):

- `registrar_sinalizacao_sincronia` trata qualquer sinal com a janela zerada como
  abertura de uma nova janela e **descarta** os sinais anteriores; não há punição.
- A constante `RESISTENCIA_CONTINUA_ESCUDO_PERCENT` (15%) existe, mas está
  documentada como reservada: "o Núcleo não possui dano contínuo, portanto este
  percentual não é aplicado neste corte".
- Não existe rota de dano contínuo, nem expulsão por gás.

## Consumidor nomeado

Jogador do cliente Bevy (HUD e posição autoritativa) e automação do
`insurgencia-servidor`; o Núcleo determinístico passa a ter dano contínuo.

## Fronteira

Entram: detecção de entrada escalonada, gás de 3 s com 8/s, resistência de 15%
do escudo, suspensão da regeneração de Fôlego, expulsão determinística e estado
no hash. Não entram: nuvem de gás persistente no mapa, gás na Ilha Central,
morte por gás e topologia de rotas.
