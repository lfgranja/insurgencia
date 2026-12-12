# Source axis: demanda-observada (substrato de evidência — não é decisão)

Subagente de research, somente leitura, sem GUI/edição. Head verificado:
`cd7d06d` (cliente = merge 072 `d19dc58`/`fdd3231`, 2026-12-11).

## C-fonte-1 — “mesma HUD pela 2ª vez, quase nada mudou”

| Ciclo | Mudança material `[EV alta]` |
|---|---|
| 070 | Marcadores 3D + texto em blocos `[Estado]/[Progresso]/[Debug]`, objetivo/prompt, `barra_texto` ASCII (`622d22a`: +649/-18 em `cliente`). Registro do operador: “ZERO HUD” (`prior-art.md:19-26` do assess anterior). |
| 071 | Widgets: painel Vida/Fôlego (barras), Materiais/Suprimentos, medidor de sincronia (pips+barra), barra de canalização sobre avatar, mapa `M` (diff 070→071: +995/-84). Estados interativos visuais `[NV]` (ocultos em idle). |
| 072 | Correções, não redesenho: debug nasce recolhido, painel com fundo/largura 38% sem duplicar recursos, sincronia texto=medidor nos 4 estados + latch de falha 45 ticks, convertido por forma além da cor (súdito achatado, Nó invertido π), rótulo `INTERROMPIDA`, fontes 14/16→18px (título 20px), hash só com debug aberto (diff pré-072→072: +296/-80). |

**Precisão:** literalmente **falsa** quanto a delta de código/superfícies
entre ciclos `[EV alta]`. **Verdadeira em sentido estrito** `[INF
média-alta]`: continuidade de arquitetura/layout (painel de texto sup-esq,
mesmos marcadores/widgets, F1/`M` ocultos por padrão) — 072 foi
promoção/correção do existente, com minimapa explicitamente `DEFER`
(decide 072, item 6). Build/janela exata vista pelo operador: `[NV]`
(intake:31-33).

## C-fonte-2 — “avaliação comparativa não aplicada” (ordem temporal importa)

Documento comparativo pós-072 **não está no worktree** (só ponteiro no
intake:48-51,67-68) ⇒ seus escores exatos `[NV, confiança baixa]`; itens
abaixo conferidos contra o código em 072:

| Item | Já aplicado BY 072? |
|---|---|
| **P0 latch edge** | **Sim, em código**: `a4721a4` latch local → `86f8f1d` soma de gás de todos os peers via `deve_armar_latch_falha` (`lib.rs:470-477`, `main.rs:2592-2598`); expiração natural nunca arma. Resíduo: visual do latch aplicado `[NV]` (evidence P5, captura descartada). `[EV alta código / NV visual]` |
| **P0 contraste/escala** | **Parcial**: fontes ≥18px + fundos escuros (α .78/.82/.85) em 072. **Não**: zero `UiScale`, geometrias px fixas (210/300/560px, `main.rs:737,858,944`), 800×600 `[NV]` (evidence P8), razão ≥4,5:1 **não medida/registrada** `[NV]`. `[EV alta]` |
| **P1 minimap** | **Não**: só mapa schematic via toggle `M`; `sincronizar_mapa` retorna cedo se fechado (`main.rs:2686-2688`); spec 072 exclui minimapa persistente. `[EV alta]` |
| **P2 callouts** | **Não gráficos**: antecedentes textuais (objetivo com distância+rumo cardeal `main.rs:3198-3200`, prompt textual) + marcadores 3D no mundo; nenhum componente off-screen/callout no cliente. `[EV alta ausência / INF média equivalência]` |

Leitura: como afirmação genérica, **temporalmente impossível** para itens
que o comparativo pós-072 nomeou primeiro (latch/formas/fontes já estavam em
072 via assess próprio) `[EV alta]`; **verdadeira** quanto aos resíduos
P1/P2/escala-sistema persistirem não-implementados em `cd7d06d` `[EV alta]`.

## NC-1 — âncoras mensuráveis existentes (sem métrica inventada)

- **GDD §12.1** (`:904`): sem explicação prévia, responder das 3 perguntas
  (aliados na ilha; sincronia restante; canalização restante) com debug
  recolhido → métrica 072 já fixada: *0 dependência primária do debug*
  (`problem.md:54-56` do assess 072).
- **GDD §12.3**: sincronia drena em 5,0s, contador n/3 a cada sinal, mesma
  tela ≤0,2s `[HIPÓTESE]`; canalização aparece ≤0,2s, quebra/some 0,8s,
  mensagem 1,5s; painel ≤15% da largura, nunca cobre a sincronia, linha de
  **Ouro ausente hoje** `[EV]` (desvio já registrado); presença por ilha,
  decremento ≤1s.
- **GDD §12.4** (`:1001-1009`): contraste ≥4,5:1; estado por
  cor+**número+forma** simultâneos; com filtro de daltonismo distinguível
  por número/forma; áudio off sem perda.
- **Contagens 072** (`problem.md:57-68`): 0 contradições texto×medidor
  (4 estados), 0 duplicação de recursos, 0 cor-só, 0 rótulos <18px/sem
  fundo, capturas interativas pareadas. Escala externa WCAG 1.4.4
  (200%)/1.4.10 só é piso *soft* até adoção local (`research.md:98-101` do
  assess 072).
- **Minimapa persistente/callouts**: sem âncora no GDD §12 (mapa é toggle
  `M` ≤0,3s apenas) ⇒ critério não-derivável de §12.

## Destinos NC

- **NC-1 (critérios de “melhor possível”)**: respondida-com-fonte via âncoras
  acima → *specify* (aceite); scores do comparativo pós-072 seguem `[NV]` por
  ausência do documento → *research/decide* (recuperar ou re-derivar, não
  reusar P0/P1/P2 como score).
- **NC build exata relatada**: `[NV]`, proveniência em *research* (herdada do
  ciclo 072).
- **NC legibilidade real/minimizada/800×600 + latch/canal visuais**: `[NV]` →
  *specify* (capturas pareadas em venue virtual, regra existente).
- **NC minimapa/callouts/escala-sistema**: sem âncora GDD → *decide* (adoção
  de escopo/piso é decisão nova, não aceite herdado).

Síntese do eixo: rejeição repetida é comportamento observado (070 “ZERO HUD”
+ verbatim pós-072) `[EV média-alta]`; suas premissas literais estão
parcialmente refutadas/misordenadas e os resíduos `[NV]` acima são exatamente
o que separa as dispositions — sem veredito neste eixo.
