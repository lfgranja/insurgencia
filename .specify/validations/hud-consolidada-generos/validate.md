# Validate (R4) — hud-consolidada-generos

**Estado: aprovado com ressalvas.** Aprovado para seguir a `release.md` e ao
PR; as ressalvas são visuais/de escala registradas, não defeitos ocultos.

## Conferência contra a spec (FR-073-1..10)

- FR-073-1 (latch same-tick): `deve_armar_latch_falha(!aberta, !escalonada,
  soma↑)` puro + fiação no recurso compartilhado; testes dos casos
  (remotos, same-tick, expiração natural, aberta/escalonada) verdes `[EV]`;
  visual do latch presetado em `depois-falha.png` `[EV]`.
- FR-073-2 (higiene 072): erratas append-only no converge do 072 +
  redações corrigidas em analyze/plan/validate do 072; tasks do 072
  marcadas; baseline do converge atualizado pelo gate `[EV]`.
- FR-073-3 (contraste): rótulos do mapa `M` voltaram ao texto escuro lido
  sobre fill com fator 0,62 (nominal ≥4,5:1 nos dois estados por cálculo
  das constantes); debug na cor clara única sobre fundo α0,78. Ressalva:
  na captura foreground do mapa `M`, fill/rótulos dos nós não renderizaram
  (`[NV]` causa; minimapa persistente renderiza nós+rótulos — ver P8).
- FR-073-4 (sem truncamento a 720p): painel com `max_height` percentual +
  dica curta primária (completa no debug); captura inicial sem corte e sem
  colisão textual com minimapa/medidor (caixas se sobrepõem ~10px, sem
  colisão de texto) `[EV]`.
- FR-073-5 (minimapa persistente): schematic sempre visível com nós de
  ilha (rótulo+cor por controle), self-dot, peers, objetivo (losango) e
  ponto; sync por frame do espelho `[EV]` captura inicial.
- FR-073-6 (vitória primária): linha `Ilhas/Nós/Alavancas` no bloco Estado
  sempre visível `[EV]` capturas.
- FR-073-7 (feed): cursor read-only sobre `sinais` (sim intocado; suíte do
  sim verde no gate); rótulos puros dos 7 tipos testados; captura
  `Evento: Ilha convertida` `[EV]`.
- FR-073-8 (slots): seis ações com tecla+nome+barra de recarga+ticks;
  captura mostra todas prontas `[EV]`; recarga parcial coberta pelo
  helper puro testado (visual de recarga em curso `[NV]`).
- FR-073-9 (molduras rotuladas): P1/P2/P3 com Vida em barra+número e
  status (Fôlego/gás/imobilizado/silêncio) em texto `[EV]` capturas.
- FR-073-10 (evidência): par antes/depois + sincronia/escalonada/falha/
  feed/mapa/canal/800 versionados com sha256 e limitações declaradas;
  venue com consentimento registrado.

## Ressalvas (não bloqueiam R4)

1. Mapa `M`: fill/rótulos dos nós não renderizam na captura foreground —
   defeito residual pré-existente de renderização daquela superfície,
   coberto funcionalmente pelo minimapa persistente; investigar fora
   deste ciclo.
2. Canalização ativa/interrompida visual `[NV]` (comando presetado
   recusado pelo sim); helper/roteamento testados.
3. 800×600 com sobreposições — limitação conhecida, fora do aceite
   (viewport default 1280×720 provado).
4. Custo ms/frame `[NV]` sem profiling; gate determinístico é o critério.
5. R6 não executável (BF-007), registrado no `analyze.md` — sem simulação.
