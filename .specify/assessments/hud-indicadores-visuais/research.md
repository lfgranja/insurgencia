# Idea Research: HUD base e indicadores visuais

- **Slug**: hud-indicadores-visuais
- **Created**: 2026-12-11
- **Evidence confidence (overall)**: high

## Camada por eixo (pergunta + responsável + destino das NCs + selos)

| Eixo | Pergunta decisória | Responsável | Destino |
|---|---|---|---|
| capacidades-reais | O que a tela renderiza hoje e o que falta espacialmente? | subagente (somente-leitura, snapshot `origin/dev`) → `sources/capacidades-reais.md` | achados A1–C8 alimentam Users/Prior Art/Data; selos [EV] código, [NV] runtime |
| demanda-observada + prior-art | A fala do operador se sustenta? O que GDD/ciclos anteriores já decidiram? Quem está bloqueado? | subagente → `sources/demanda-prior-art.md` | NC-1 respondida com fonte (parcialmente verdadeira); NC-2 segue [NV] não-carregante; NC-3 segue [NV] para o specify |
| restrições-locais | O que limita uma HUD nova hoje (arquitetura, custo/frame, assets, determinismo)? | subagente → `sources/restricoes-locais.md` | achados (a)–(e) alimentam Data & Constraints |

Selos usados: `[EV]` verificado por inspeção direta do código/GDD citado · `[NV]` não verificado/inacessível · `[INF]` inferência-síntese do orquestrador. Pergunta decisória da rodada: *o código e o GDD sustentam que faltam indicadores espaciais legíveis para testar o jogo, a ponto de justificar ir ao articulation do problema?* Critério de parada: inventário completo da tela + reconciliação da fala + requisitos do GDD — atingido nos 3 eixos (saturação: nenhuma fonte nova mudaria a disposição).

**Registro de claims carregáveis** (verificadas; as não-carregáveis não geraram eixo):

| ID | Afirmação | Selo | Destino |
|---|---|---|---|
| C1 | Existe um único painel de texto corrido (36 linhas, valores crus em ticks/pixels, hash, dica fixa) — não há widgets/barras/ícones | [EV] `main.rs:600-615,1577-1820` | fato base do problema |
| C2 | PNJs, súditos, nós, alavancas, ponto de coleta, barreiras, pontes e armadilhas não têm mesh/marcador na cena — só contadores no texto | [EV] `main.rs:571-615,1646-1683` | idem |
| C3 | O GDD §12 já exige indicadores nomeados (barra circular de sincronia, barra sobre o personagem, painel de recursos, mapa com M, destaque de alavanca com ícone, contador de presença) e nenhum consta implementado | [EV] GDD `:900-1021`; ausência [EV] por busca no cliente | prior art normativa |
| C4 | O bloqueio é de teste manual/visual no cliente (localizar alavancas/ponto/PNJs/nós, ler progresso), não da lógica headless (roteiro solo declara HUD não exercitado e passa sem tela) | [EV] `ROTEIRO-TESTE-SOLO.md:110`; GDD §16.4 critérios mapeados à ausência | demanda |
| C5 | Toda a lógica de HUD vive no binário sem testes; a lib pura não cobre apresentação; custo/frame é reconstrução total do texto + varreduras + hash completo | [EV] `lib.rs:4-7,258-368`; `main.rs:146-152,1806-1820` | restrição |

## Users & Demand

- O operador (teste manual, primeira mão): “Não há nenhum indicador visual de nada, exceto as mensagens de debug” — reconciliação: **literalmente imprecisa** (há painel de texto em tela [EV] `main.rs:600-615,1739-1804`), **substancialmente verdadeira** quanto a indicadores espaciais/ancorados no mundo [EV] (`sources/capacidades-reais.md` A7–A17/C1–C8); a percepção em tela numa execução concreta é **[NV]** (confiança alta no código, baixa na percepção). — [source: demanda-prior-art.md §1] (confidence: high código / low percepção)
- Quem está bloqueado hoje é o teste manual/visual no cliente Bevy: ativar alavancas com aviso/destaque (GDD §16.4:1518-1521), sincronia com barra central (1518-1527 + §12:943-950), localizar ponto/PNJs/nós e ler canalização (1533-1541) — tudo sem feedback espacial [EV]. Não está bloqueado: roteiro solo headless (declara HUD não exercitado, `ROTEIRO:110`) nem a leitura numérica de estado (painel textual cobre valores). — [source: demanda-prior-art.md §3] (confidence: high)

## Prior Art

- **GDD §12 (normativo, prévio à implementação):** “a interface torna visível a regra” — barra circular de sincronia 5 s com contador 0/3, barra de canalização sobre o personagem, painel de recursos (ícone+rótulo+número, ≤15% da largura), mapa de rotas/malha com tecla M, contador de presença por ilha, destaque de alavanca com ícone da tecla a ≤2 m, acessibilidade (contraste ≥4,5:1, estado nunca só por cor). Nenhum implementado no cliente [EV]. — [source: GDD `:900-1021`, via demanda-prior-art.md §2.1] (confidence: high)
- **Ciclos 029/036:** apenas glifos/fonte do painel existente (ASCII paliativo → Noto Sans OFL); confirmação visual registada [NV] nos dois. **Ciclo 066:** hash curto textual para conferência com a CLI. Nenhum criou indicadores espaciais [EV]. — [source: specs 029/036/066] (confidence: high)

## Market & Context

- Alternativa vigente para testar hoje: ler o painel de texto corrido (36 linhas com ticks/pixels/limites/hash) e decorar posições (ex.: ponto de coleta, PNJs iniciais fixos) — custo de não fazer: todo teste manual de loop (alavancas/sincronia/canalização) depende dessa leitura e de alvos invisíveis com mira automática, inviabilizando validar critérios visuais do GDD §12/§16.4 no cliente. Sem fonte externa: contexto é o próprio produto (protótipo solo, sem rede) [EV código/GDD]. (confidence: medium — custo de inação ancorado nos critérios mapeados, sem medição de tempo)

## Data & Constraints

- UI atual: entidade única de `Text` (20 px, NotoSans via AssetServer), sem botões/imagens/barras/sprites; janela sem tamanho/título/resize configurados (só `--minimizado`) [EV · Alta].
- Custo/frame: `atualizar_texto` reconstrói a string inteira todo frame + varreduras `filter().count()` sobre 7 mapas + `hash_estado()` completo por frame [EV · Alta]; magnitude em ms [NV].
- Testabilidade: lib pura (geometria/estado/conversões, 11 testes) não cobre apresentação; `main.rs` tem zero testes [EV · Alta].
- Assets: tudo procedural (malhas sem textura) + única fonte TTF; caminho de assets customizado/frágil [EV · Alta].
- Determinismo: HUD lê o espelho `Simulacao(Mundo)`; indicadores não podem inventar estado [EV · Alta].

## Evidence Against the Idea

- A fala motivadora é, na forma literal, falsa: há painel em tela com estado completo em texto [EV] — quem já lê o painel (dev) testa o numérico sem nada novo; o valor está só no espacial/legível, não em “criar uma HUD do zero”.
- O roteiro solo headless prova a lógica sem tela alguma [EV `ROTEIRO:110`] — a necessidade é de **teste manual/visual e de legibilidade de jogo**, não de validação funcional; se o objetivo fosse só provar regras, nada deveria ser construído.
- Há custo de frame já no texto monolítico [EV]; widgets/marcadores novos podem agravar se reconstruídos por frame sem disciplina — risco de performance/jank não medido [NV].
- A percepção relatada veio de execução sem captura registrada (enquadramento/wrap [NV]) — parte da queixa pode ser de tamanho/legibilidade da janela, não de ausência de elementos.

## Gaps & Open Questions

- NC-1 **respondida com fonte**: a ausência real é de indicadores espaciais e de legibilidade estruturada, não de um painel (C1/C2) [EV].
- NC-2 **segue [NV] não-carregante**: janela normal × minimizada na execução relatada é desconhecida; se estava minimizada, a cena 3D existente estava oculta — risco nomeado (“se minimizada, cai a parcela ‘cena invisível’ da queixa”), mas a ausência de marcadores/mapa no código independe disso.
- NC-3 **segue [NV] para o specify**: gamepad/toque (GDD §9) não foram inventariados neste ciclo; a base deve valer para teclado, sem prometer os demais.
- Magnitude real de custo/frame e legibilidade efetiva em tela (wrap/fonte em janela real): **[NV]** — validar com captura na fase seguinte.

## Sources

- `sources/capacidades-reais.md` — inventário da tela (snapshot `origin/dev`, leitura integral de `main.rs`/`lib.rs`) [EV]
- `sources/demanda-prior-art.md` — reconciliação da fala, GDD §12/§16.4, ciclos 029/036/066, ROTEIRO-TESTE-SOLO [EV]
- `sources/restricoes-locais.md` — arquitetura/custo/assets/determinismo do cliente [EV]
- Nenhuma URL externa foi buscada (hosts: nenhum; política: evidência local suficiente — operador havia permitido research URLs, não necessárias).
