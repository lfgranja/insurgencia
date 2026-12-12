# Validate (R4) — penalidade-topo

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.

## Conferência contra a spec (FR-081-1..4)

- FR-081-1: latch `penalidade_ativa` serializado no hash; ativação com
  ≥2 vivos da mesma equipe a ≤4m das alavancas, sinal único `[EV]`.
- FR-081-2: guardas reservados 101–104 inseridos ativos em posições
  derivadas das alavancas; sem segundo dobramento `[EV]`.
- FR-081-3: captura desativa os extras e libera o latch no tick seguinte
  `[EV]`.
- FR-081-4: rótulo do feed nomeado e contagem `PNJs: 8` no debug das
  capturas (antes: 4) `[EV]`.

## Ressalvas (não bloqueiam R4)

1. Raio de presença de 4,0m e posições dos extras são decisões
   `[HIPÓTESE]` de protótipo (o GDD fala em “entrar na ilha”/120m de mapa
   completo) — registradas como tal, nunca como cânone.
2. Os guardas extras não têm malha 3D no cliente (só os 4 iniciais são
   renderizados); existem como entidades do `sim` (atacam, contam no
   hash/debug). Renderização dinâmica de PNJs é trabalho futuro nomeado.
3. Com `--bots` (e mesmo sem, pelo par local+dummy) a penalidade dispara
   no primeiro tick do espelho — comportamento desenhado, visível no debug.
4. O campo novo muda o `hash_estado` de mundos com desafio de alavancas
   (esperado; mundos sem desafio — CLI — têm serialização vazia inalterada).
   R6 não executável (BF-007).
