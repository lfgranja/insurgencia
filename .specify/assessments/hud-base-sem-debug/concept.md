# Concept: HUD base sem depender de debug

- **Slug**: hud-base-sem-debug
- **Created**: 2026-12-11
- Recommended option: A — Promoção mínima com correções

## Options

### Option A — Promoção mínima com correções (recomendada)

- **Sketch**: o jogador/testador abre o jogo e vê a tela primária já em
  ordem de jogo: recursos no painel gráfico como fonte única, estado
  essencial em painel delimitado com fundo (sem duplicar os recursos),
  sincronia com texto e medidor dizendo a mesma coisa — inclusive a falha
  escalonada, que permanece visível no instante da punição — e convertidos/
  interrupções reconhecíveis por forma ou rótulo, não só por cor. O debug
  continua a um toque (`F1`), mas nasce recolhido e sincronizado; nada da
  auditoria some, só deixa de ser a superfície primária. Rótulos primários
  sobem ao piso de leitura e a tela escala sem transbordar.
- **Appetite**: medium (budget, não estimativa) — reaproveita todos os
  mecanismos existentes (toggle `F1`, widgets 070/071, `UiScale` sem uso,
  helpers puros testados); o trabalho é promoção, delimitação, correção de
  contradição e redundância, não construção nova.
- **Trade-offs**: ganha testabilidade imediata sem debug e elimina os
  defeitos já presentes (contradição de sincronia, duplicação, cor-só,
  overflow) `[EV]`. Sacrifica: quem testa pelo debug paga um toque a mais
  (`F1`) e perde hash/ticks no primeiro olhar `[EV]`; não entrega superfície
  espacial persistente nem prontidão de aliados (ver Opção B).
- **Rabbit holes**: sincronizar a visibilidade inicial do debug com o
  estado recolhido (spawn hoje não nasce oculto) `[EV]`; reflow/escala em
  janelas pequenas pode puxar redesenho de geometria px-fixa; custo por
  frame do texto (hash/rebuild) pode exigir gate de custo no specify.

### Option B — Superfície espacial persistente completa

- **Sketch**: além de tudo na Opção A, a tela ganha um minimapa schematic
  sempre visível com posição do jogador, controle das ilhas e marcadores
  dos objetivos atuais, mais um rastro enxuto de eventos recentes — o teste
  passa a responder "onde" sem abrir mapa nem ler texto.
- **Appetite**: large (budget, não estimativa).
- **Trade-offs**: responde persistentemente às três perguntas do GDD no
  espaço, no padrão convergente do gênero `[EV-ext]`; reaproveita nós/
  arestas do mapa `M` derivados de `ILHAS` `[EV]`. Sacrifica: nova superfície
  persistente com sincronização contínua (hoje o mapa nem sincroniza
  fechado), geometria de arestas hoje assada no spawn, e colisão de escala
  com painel/debug em janelas estreitas `[EV/INF]`. Frames/feed de aliados
  continuariam fictícios sem rede (NC-3) — a parte mais cara da opção é
  justamente a sem fonte de dados.
- **Rabbit holes**: minimapa persistente virar segunda HUD inteira;
  sincronização por frame de entidades; decisão de lentes/overlays sem
  evidência de uso real.

### Option C — Não fazer nada (manter debug+texto como interface de teste)

- **Sketch**: nenhuma mudança; testar segue exigindo ler o painel de texto
  e abrir/manter o debug como fonte primária de estado.
- **Appetite**: small (zero construção).
- **Trade-offs**: zero custo imediato e zero risco de regressão visual.
  Sacrifica tudo o que o problema mede: dependência recorrente de debug por
  sessão, duplicação texto×gráfico, contradição de sincronia no momento
  decisório e cor-só no loop central de conversão `[EV, high]`. Contradiz o
  princípio do GDD §12.1 de a interface não ensinar por texto longo `[EV]`.

## Recommendation

Recomendo a **Opção A** com appetite **medium**. Ela ataca exatamente os
defeitos presentes-evidenciados (superfície primária texto/debug-bound,
contradição de sincronia, duplicação, cor-só, overflow) reutilizando os
widgets já entregues em 071 — o menor corte que torna o jogo testável sem
debug, sem fingir rede que não existe. A Opção B é registrada como evolução
natural (superfície espacial persistente), mas seu custo concentra-se no
que hoje não tem dado (aliados/feed) e em sincronização contínua sem prova
de necessidade em teste real; fica `DEFER` no decide até a Opção A ser
provada por capturas pareadas. A Opção C é rejeitada: custo recorrente por
sessão e contradição com o GDD §12.1 sem nenhum ganho novo.

## Out of Scope (for the recommended option)

- Minimapa/superfície espacial persistente (Opção B, `DEFER`).
- Frames de aliados remotos, feed de alertas de rede, matchmaking/lobby/
  5v5 e qualquer dependência de rede (NC-3; sem rede no Cargo).
- Customização plena de HUD (posições livres, presets, temas), modo
  alto-contraste configurável, paleta de daltonismo, narração completa e
  remapeamento total de teclas — só o piso mínimo entra (item 5 do decide).
- HUD nova do zero substituindo os widgets 070/071; assets/sprites externos;
  troca de stack de UI.
- Regras canônicas novas e valores além do `[HIPÓTESE]` vigente.

## Assumptions to Validate

- A1: recolher o debug por padrão (com spawn sincronizado) não quebra o
  fluxo de quem testa pelo hash/debug — validar no specify com captura
  before/after e, se preciso, atalho/documentação na tela.
- A2: as três perguntas do GDD §12.1 são respondíveis pela tela primária
  pós-promoção em janela real e minimizada — validar com capturas pareadas
  headless nos estados interativos (hoje `[NV]`).
- A3: o piso de legibilidade (≥18px primários, fundo no texto principal,
  escala mínima sem overflow a 360/490px) é atingível sem redesenho total
  da geometria px-fixa — validar com medições/capturas em tamanhos estreitos.
- A4: custo por frame da promoção não regressa o gate — medir; se o rebuild
  de texto+hash por frame pesar, o specify deve tratar gate/cache como
  parte do escopo, não como otimização posterior silenciosa.
