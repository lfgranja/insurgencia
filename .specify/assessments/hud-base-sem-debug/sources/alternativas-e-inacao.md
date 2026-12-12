# Source axis: alternativas-e-inação (substrato de evidência — não é decisão)

Subagente de research, somente leitura. `[EV]`=lido no código,
`[INF]`=inferência, `[NV]`=não medido. Fonte local:
`/tmp/opencode/hud071-dev/crates/cliente/src/main.rs`,
`docs/GDD - Insurgência.md:900-1010`, `Cargo.toml` do snapshot.

| Alt. | O que compra | Custo / quem paga | Bloqueio/limite | Conf. |
|---|---|---|---|---|
| **A — Não fazer nada** (debug+texto como interface de teste) | Zero alteração; tudo observável já: hash/contadores crus no bloco debug (`main.rs:3274-3301`), estado+progresso+`DICA_TECLAS` no painel principal (`:3227-3273,:3211-3221`), debug alternável F1 (`:2833-2842`). | Tester/jogador solo paga: painel principal `TextoEstado` sem largura/fundo (`:1277-1292`) convive com widgets com fundo (`:692-704,:847`); vida/fôlego/materiais/suprimentos aparecem **duplicados** em texto (`:3231-3232`) e gráfico (`:2412-2466`) — duas superfícies a conferir. Contradiz GDD §12.1 "interface não ensina por texto longo" e §12.3 (painel de recursos ≤15% largura, `:979`) `[EV/INF]`. Teste continua dependente de ler parede de texto/debug. | Nenhum técnico imediato; custo é recorrente por sessão de teste. | Alta `[EV]` |
| **B — Mínima viável** (debug recolhido por padrão, painel principal limitado/com fundo, widgets existentes primários, corrigir sincronia) | Mecanismos já existem: promover painel de recursos (`:691-830`, sync `:2403-2524`), medidor de sincronia (`:833-906`, sync `:2539-2617`), barra de canalização sobre avatar (`:652-682`, sync `:2732-2805`) e mapa M (`:913-1046`, sync `:2625-2678`) — reutiliza 070/071, não constrói HUD nova. F1 já alterna debug por `Visibility` (`:2813-2842`). | Trocar só `DebugAberto(true)→false` (`:1333`) **não basta**: spawn de `TextoDebug` não nasce `Hidden` (`:1294-1310`), visibilidade inicial precisa sincronizar `[EV]`. Ocultar hash/ticks atrás de F1 taxa quem testa pelo debug. Exige screenshots antes/depois versionados (`hud071-dev/AGENTS.md:49` — ausente no `AGENTS.md` da raiz atual verificada) `[EV]`. | Contradição de sincronia hoje concreta: medidor gráfico mantém latch verde "3/3" por 45 ticks (`:2549-2560,:2607-2608`) enquanto a linha textual no painel principal volta a "Sincronia: —" ao fechar (`:3175-3177,:3264`) `[EV]`. | Alta mecanismos `[EV]`; custo de regressão `[NV]` |
| **C — HUD completa de gênero** (minimapa persistente, frames de aliados, feed de alertas, customização) | Responderia persistentemente às 3 perguntas do GDD §12.1 (`:904`: aliados na ilha, tempo de sincronia, canalização). Superfície esquemática reaproveitável: nós/arestas do mapa M já derivam de `ILHAS` (`:914-1045`). Referência externa: minimapa/timers persistentes com modo básico padrão-limpo + detalhe sob demanda e escala em settings — Riot, patch 25.17 (pub. 2025-08-26, acesso 2026-12-11) https://www.leagueoflegends.com/en-us/news/game-updates/patch-25-17-notes `[EV-ext]` | Maior escopo: nova superfície persistente (hoje `sincronizar_mapa` retorna cedo se mapa fechado, `:2634-2636`), frames/feed/customização sem fonte de dados nem persistência de settings no cliente `[INF/NV]`. Excede o enumerado no GDD §12.3 — mapa é toggle M sem pausar (`:997`), sem minimapa persistente, frames de aliados ou feed `[EV]`. | **NC-3 abaixo**: sem rede, frames/feed seriam fictícios ou vazios hoje. | Média `[INF]` |

## NC-3 (prontidão aliado/rede) — `[EV]` alta

Nenhum `Cargo.toml` declara rede (cliente=`bevy+sim`, servidor=`sim`,
contratos=`thiserror+serde_json`; grep `lightyear|tokio|socket|quinn|renet`
= vazio). Cliente tem **um** `Avatar` local (`:110,:628,:2851-2858`); peers
2/3 são scaffolding não-canônico fixo (`:42-52,:1317-1329`) e são
**excluídos** do contador de presença (`:2505`). Um único `Space` rotaciona
1→2→3 (`:2079-2083`), logo "3/3" local é simulável por um jogador — frames
de aliados/feed de rede em C não teriam dado real antes de networking
existir. Opinião externa sobre toggle de visibilidade em Bevy:
https://bevy.org/examples/ui-user-interface/display-and-visibility/
(acesso 2026-12-11) `[EV-ext]`.
