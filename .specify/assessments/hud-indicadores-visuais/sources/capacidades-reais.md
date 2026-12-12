# Capacidades reais — o que o cliente Bevy renderiza hoje (eixo: capacidades-reais)

- **Snapshot inspecionado:** `/tmp/opencode/hud-dev` (código de `origin/dev`).
- **Arquivos lidos integralmente:** `crates/cliente/src/main.rs` (1820 linhas) e `crates/cliente/src/lib.rs` (368 linhas). Citações abaixo são `main.rs:<linha>` / `lib.rs:<linha>` nesse snapshot.
- **Método:** leitura integral dos dois arquivos + buscas por `Mesh3d`/`spawn(`/`Sprite`/`Text2d`/`Button`/`Gizmo`/`minimap`/`marker`/`gauge`/`off-screen` em `crates/cliente/src/`. O cliente **não foi executado**: enquadramento em tela, quebra de linha (wrap) e oclusão em runtime são **[NV]** (ver §5). Tudo o mais é afirmação sobre o código, selo **[EV]**.
- **Componentes marcadores existentes no binário:** apenas `Avatar`, `AlvoTreino` e `TextoEstado` (`main.rs:100-110`). Nenhum outro componente de entidade de cena é definido.

## (a) Cena 3D — o que tem mesh/marcador e o que é invisível

### Com representação 3D (spawn no startup)

| # | Finding | Evidência |
|---|---|---|
| A1 | **Câmera 3D fixa** em `(0, 760, 540)` olhando para a origem (`Vec3::ZERO`, `Dir3::NEG_Z`), spawnada uma única vez com `Camera3d` + `AmbientLight`; nenhum sistema do `Update` move a câmera — a cadeia é entrada → `avancar_simulacao`, `sincronizar_sim`, `sincronizar_avatar`, `atualizar_texto` (`main.rs:121-155`). Luz direcional com sombras em `(-360, 820, 280)` (`main.rs:581-589`). | confiança **high** [EV] |
| A2 | **Terreno irregular**: grade 16×10 (`COLUNAS_TERRENO`/`LINHAS_TERRENO`, `main.rs:60-62`), altura determinística entre −28 e −16 (`main.rs:225-229`), três tons de verde-oliva (`main.rs:70-71`), gerado como 3 malhas não-indexadas facetadas (`main.rs:253-296`), chamado em `configurar` (`main.rs:592`). | confiança **high** [EV] |
| A3 | **Quatro ilhas** do greybox (`lib.rs:123-158`): Topo `(0, 236)` azul, Meio `(−320, 36)` verde, Inferior `(322, −178)` laranja, Central `(0, −6)` roxa em losango. Cada uma vira topo triangulado + talude até a base (`main.rs:392-466`), com a cor da ilha no topo e versão 0,55× no talude (`main.rs:437-457`); loop de criação em `main.rs:593-596`. | confiança **high** [EV] |
| A4 | **Decoração por ilha**: 3 árvores (tronco cilíndrico de 5 lados + copa cônica de 6 lados, `main.rs:298-318`) e 2 rochas (cone de 5 lados, `main.rs:320-335`), distribuídas por `decorar_ilha` nos vértices 1/3/6 e 0/5 do contorno (`main.rs:337-390`). | confiança **high** [EV] |
| A5 | **Avatar do jogador local** (`PEER_ID = 1`, `main.rs:31-32`): base cilíndrica de 6 lados, corpo cônico e cabeça esférica icosaédrica, branca/pele (`main.rs:475-515`), entidade `Avatar` sincronizada em x/z a cada tick a partir de `JogadorLocal` (`main.rs:1472-1485`). Único `criar_avatar` chamado (`main.rs:597`). | confiança **high** [EV] |
| A6 | **Alvo de treino**: cone vermelho de 4 lados (`main.rs:518-549`), spawnado em `ALVO_TREINO_POSICAO = (2.0, 0.0)` (`main.rs:37-38`, `main.rs:538`), chamado em `main.rs:598`; é scaffolding declarado não-canônico (`main.rs:34-35`). **Não há sistema que atualize sua `Transform`**: a cadeia de sync (`main.rs:146-152`) só contém `sincronizar_avatar` (entidade `Avatar`) e `sincronizar_sim` (copia só `PEER_ID`, `main.rs:1492-1497`); a posição do alvo no espelho é fixada uma vez no setup (`main.rs:632-634`). | confiança **high** [EV] |

### Sem mesh/marcador (existem na simulação, invisíveis na cena)

Base da afirmação de ausência: em `configurar`, os únicos spawns de cena são câmera, luz, terreno, ilhas, avatar, alvo de treino e o texto da HUD (`main.rs:571-615`); todos os spawns com `Mesh3d` do arquivo são os listados em A2–A6 (terreno `main.rs:290-294`, árvores/rochas `main.rs:308-334`, ilhas `main.rs:448-457`, avatar `main.rs:500-514`, alvo `main.rs:543-547`).

| # | Finding | Evidência |
|---|---|---|
| A7 | **PNJs invisíveis**: 4 guardas semeados na simulação (`PNJS_INICIAIS`, `main.rs:49-55`; `adicionar_pnj` em `main.rs:627-629`), mas nenhum spawn/mesh de PNJ; aparecem apenas como contador "PNJs: {pnjs}" no texto (`main.rs:1646`, `main.rs:1750`) e como alvos das funções de ataque/análise (`main.rs:1109-1149`). | confiança **high** [EV] |
| A8 | **Súditos invisíveis**: semeados no espelho via `semear_espelho_local` (comentário "ilhas, súditos e nós tornam a vitória observável no cliente", `main.rs:630-631`), mas nenhum mesh; só contador de convertidos para a HUD (`main.rs:1668-1673`, exibido em `main.rs:1753`). | confiança **high** [EV] |
| A9 | **Nós invisíveis**: posições só usadas internamente para mira automática dos comandos R/F (`posicao_no_mais_proximo`, `main.rs:972-989`; uso em `main.rs:1005-1047` e `main.rs:1064-1106`); nenhum marcador no mundo. HUD mostra apenas "Nós: {n}/3" (`main.rs:1681`, `main.rs:1754`). | confiança **high** [EV] |
| A10 | **Alavancas invisíveis**: comando L enviado sem destino, resolvido pelo núcleo (`main.rs:1218-1244`); nenhum mesh de alavanca. HUD mostra só o texto de progresso do desafio (`main.rs:1708-1722`). | confiança **high** [EV] |
| A11 | **Barreiras invisíveis**: tecla B agenda `construir_barreira` (`main.rs:718-742`); a simulação as conta para a HUD (`main.rs:1649-1654`), mas não há spawn nem sync de mesh de barreira. | confiança **high** [EV] |
| A12 | **Pontes invisíveis**: tecla P agenda `construir_ponte` (`main.rs:852-876`); contagem para a HUD em `main.rs:1655-1660`; nenhum mesh. | confiança **high** [EV] |
| A13 | **Armadilhas invisíveis**: tecla E agenda `armadilha` (`main.rs:1190-1216`); contagem em `main.rs:1661-1666`; nenhum mesh. | confiança **high** [EV] |
| A14 | **Ponto de coleta invisível**: `POSICAO_PONTO_COLETA` é destino do comando J (`main.rs:770-810`) e o estoque/recarga só aparece como texto (`main.rs:1551-1564`); nenhum marcador/mesh no ponto. | confiança **high** [EV] |
| A15 | **Terceiro par sem representação**: `PEER_SINAL_3 = 3` em `(0.0, 4.0)` (`main.rs:40-44`) é adicionado ao espelho (`main.rs:623-626`) mas não tem mesh — só existe um `criar_avatar` (`main.rs:597`) e o cone estático do alvo (A6). | confiança **high** [EV] |
| A16 | **Estado das ilhas na simulação não altera as meshes**: as ilhas visuais nascem de `ILHAS` da lib greybox (`lib.rs:124-158`, loop em `main.rs:593-595`); o contador de ilhas controladas da simulação vai só para o texto (`main.rs:1674-1679`, `main.rs:1755`). Não há sistema que recolora/retilha meshes conforme controle. | confiança **high** [EV] |
| A17 | **Efeitos/estados sem representação visual**: escudo, invisibilidade, gás lacrimogêneo, silêncio etc. existem como campos do espelho lidos para a HUD (`main.rs:1633-1639`, `main.rs:1690`), sem entidades de efeito — os únicos `Visibility::default()` do arquivo são o pai do avatar e o do alvo (`main.rs:497`, `main.rs:540`). | confiança **high** [EV] |

## (b) Painel HUD — `texto_hud`/`DadosHud`

### Estrutura

| # | Finding | Evidência |
|---|---|---|
| B1 | **Uma única entidade de texto** para toda a HUD: `Text::new("INSURGÊNCIA — low-poly")`, fonte NotoSans 20px (`main.rs:569`), `Node` absoluto em `top: 14, left: 14` (`main.rs:600-615`), marcada `TextoEstado`. É o único spawn de UI do arquivo (busca por `Sprite`/`Text2d`/`ImageNode`: zero ocorrências; `Button` só como `ButtonInput<KeyCode>` de teclado). | confiança **high** [EV] |
| B2 | A cada frame, `atualizar_texto` substitui **o texto inteiro** por `texto_hud(...)` via `clone_from` (`main.rs:1811-1820`), montado por um único `format!` com strings separadas por `\n` (`main.rs:1739-1804`) a partir de `DadosHud` (`main.rs:1577-1616`), preenchido em `coletar_dados_hud` (`main.rs:1618-1692`). | confiança **high** [EV] |
| B3 | **Forma de texto corrido de depuração**: um bloco só, sem nós/widgets separados por campo; valores crus de ticks/recarga, coordenadas em pixels, constantes de limite e hash curto aparecem como numerais no texto (detalhes em B4). Os rótulos literais incluem valores-sentinela `"nao"`, `"ausente"` e `"nao registrado"` vindos dos helpers (`main.rs:1540`, `main.rs:1546`, `main.rs:1555`, `main.rs:1703`). | confiança **high** para a estrutura; o rótulo "debug-style" é descrição dessa forma, sem juízo [EV] |

### B4 — Todas as linhas exibidas (36 linhas lógicas, `main.rs:1743-1760`)

| Linha | Texto/campo | Fonte do valor |
|---|---|---|
| 1 | `INSURGÊNCIA — low-poly` (título, idêntico ao inicial de B1) | literal, `main.rs:1743` |
| 2 | `Posicao: ({x:.0}, {y:.0})` — coordenadas em pixels, arredondadas | `dados.x/y` de `JogadorLocal` (`main.rs:1621`) |
| 3 | `Ilha: {ilha}` — nome da ilha greybox ou `"nenhuma"` | `ilha_em` (`lib.rs:195-201`), `main.rs:1627` |
| 4 | `Função: {funcao}` | `funcao.nome()` ou padrão `"Artesão"` (`main.rs:1628`) |
| 5 | `Nível: {nivel}/{NIVEL_MAXIMO}` | `main.rs:1629`, `main.rs:1744` |
| 6 | `Limites: X +/-{LIMITE_X:.0} · Y +/-{LIMITE_Y:.0}` — constantes ±580/±310 da lib | `lib.rs:11-15`, `main.rs:1745` |
| 7 | `Suprimentos: {suprimentos}` | `main.rs:1630` |
| 8 | `Materiais: {materiais}` | `main.rs:1631` |
| 9 | `Fôlego: {folego}` | `main.rs:1632` |
| 10 | `Escudo: {escudo_pv} ({escudo_ticks})` — PV e ticks crus entre parênteses | `main.rs:1633-1634`, `main.rs:1747` |
| 11 | `Vandalismo: recarga {recarga} · silêncio {silencio}` — ticks crus | `main.rs:1635-1636`, `main.rs:1748` |
| 12 | `Gás lacrimogêneo: {gas} ticks` | `main.rs:1639`, `main.rs:1749` |
| 13 | `Vida: {vida}` — número cru, sem máximo | `main.rs:1640` |
| 14 | `Alvo: {vida_alvo}` — vida do alvo de treino, número cru | `main.rs:1641-1645` |
| 15 | `PNJs: {pnjs}` — contagem de PNJs ativos | `main.rs:1646` |
| 16 | `Análise: {analise}` — contagem de PNJs ativos e marcados | `main.rs:1566-1575`, `main.rs:1647` |
| 17 | `Autogestão: {autogestao}` | `main.rs:1648` |
| 18 | `Barreiras: {barreiras}` — contagem do dono local (não PV) | `main.rs:1649-1654` |
| 19 | `Pontes: {pontes}` | `main.rs:1655-1660` |
| 20 | `Armadilhas: {armadilhas}` | `main.rs:1661-1666` |
| 21 | `Alavancas: {alavancas}` — `"{progresso}/{total}"`, `"{total}/{total} (capturada)"` ou `"0/0"` | `texto_desafio_alavanca`, `main.rs:1667`, `main.rs:1708-1722` |
| 22 | `Súditos: {suditos}` — contagem de convertidos | `main.rs:1668-1673` |
| 23 | `Resistência: {resistencia}` | `main.rs:1680` |
| 24 | `Nós: {nos_convertidos}/3` — denominador 3 literal no formato | `main.rs:1681`, `main.rs:1754` |
| 25 | `Ilhas: {ilhas_controladas}` | `main.rs:1674-1679` |
| 26 | `Sinais: {sinais}` | `main.rs:1682` |
| 27 | `Sincronias: {sincronias}` | `main.rs:1683` |
| 28 | `Hash: {hash}` — 12 primeiros caracteres hex do hash canônico (`hash_curto`, `lib.rs:231-239`) | `main.rs:1685` |
| 29 | `Crítico Ilha Meio: {critico}` — `"nao registrado"` ou `"registrado no tick {tick}"` | `main.rs:1689`, `main.rs:1694-1706` |
| 30 | `Invisível: {invisivel} ticks` | `main.rs:1690`, `main.rs:1756` |
| 31 | `Resultado: {resultado}` — `"Autogestão estabelecida"` / `"Comuna dissolvida — tempo esgotado"` / `"Comuna dissolvida — {MAX_RECONQUISTAS} reconquistas"` / `"em curso"` | `texto_resultado`, `main.rs:1521-1530`, `main.rs:1684` |
| 32 | `Construindo: {construindo}` — `"{construcao_ticks}/{TICKS_CONSTRUCAO_BARREIRA}"` ou `"nao"` | `texto_progresso`, `main.rs:1534-1541` |
| 33 | `Coleta: {coletando}` — `"{coleta_ticks}/{TICKS_COLETA}"` ou `"nao"` | `main.rs:1542-1547` |
| 34 | `Ponto: {ponto_coleta}` — `"{ciclos}/{CICLOS_ESTOQUE_PONTO}"` (+ `" · recarga {recarga_ticks}"`), ou `"ausente"` | `texto_ponto_coleta`, `main.rs:1551-1564`, `main.rs:1688` |
| 35 | `Coleta eficiente: {buff} (recarga {rec})` — ticks crus e recarga | `main.rs:1637-1638`, `main.rs:1759` |
| 36 | `{dica}` = `DICA_TECLAS`: rodapé único e incondicional listando todas as teclas — WASD/setas, B barreira, P ponte, C coletar, G propaganda, R propaganda no Nó, F atacar o Nó, "Aproxime-se do alvo e use Q para atacar", L alavanca, H vandalismo, K coleta eficiente, J ponto da Ilha Inferior, T atacar PNJ, E armadilha/analisar, Y analisar, V escudo, Espaço sincronia, N Ilha Meio, I Fuga pelas Sombras | `main.rs:1724-1735`, `main.rs:1760`, `main.rs:1802` |

Todos os 36 campos de `DadosHud` (`main.rs:1578-1616`) são consumidos no formato (`main.rs:1762-1803`); não há campo de HUD fora dessa lista no binário. confiança **high** [EV] para B4.

## (c) Indicadores espaciais/gameplay ausentes

Base das ausências: leitura integral dos dois arquivos + buscas (`minimap`, `marker`, `indicator`, `gauge`, `off-screen`, `beacon`, `prompt`, `distancia`/`distance`) sem ocorrências no cliente — os únicos hits de "seta/arrow" são as teclas de direção (`main.rs:668-677`) e a dica (`main.rs:1726`).

| # | Finding | Evidência |
|---|---|---|
| C1 | **Sem minimapa**: nenhum componente/sistema/nome `minimap`, nenhuma segunda câmera ou viewport — um único `Camera3d` spawnado (`main.rs:571-579`) e um único nó de UI (`main.rs:600-615`). | confiança **high** [EV] |
| C2 | **Sem direção/distância ao objetivo**: `DadosHud` não tem campo de distância/direção (`main.rs:1578-1616`); o painel mostra só `Posicao` em pixels e `Ilha` por nome (`main.rs:1743`). As funções de "mais próximo" (`main.rs:978-989`, `main.rs:1113-1149`) servem apenas para montar comandos, sem saída visual (seta, linha, farol ou número de distância). | confiança **high** [EV] |
| C3 | **Sem prompts de interação por alcance**: a dica de teclas é fixa e incondicional (sempre anexada, `main.rs:1760`); validações fora de alcance apenas retornam sem agendar comando e sem mudar o texto (ex.: coleta no ponto `main.rs:788-799`; análise sem alvo em 12 m, `main.rs:1267-1271`). Não há entidade de prompt condicional no `Update` (`main.rs:121-155`). | confiança **high** [EV] |
| C4 | **Sem marcadores fora da tela (off-screen)**: não há marcadores de borda/setas direcionais; PNJs, nós, alavancas, barreiras, pontes, ponto de coleta e o terceiro par nem têm marcador na tela (A7–A15). | confiança **high** [EV] |
| C5 | **Sem marcadores de inimigo nem barras de vida sobre entidades**: PNJs são invisíveis (A7); a vida do alvo de treino aparece só como número na linha 14 do painel (`main.rs:1750`). Sem `Text2d`/barras sobre o mundo (busca zero ocorrências). | confiança **high** [EV] |
| C6 | **Sem timers/medidores como gauges**: todos os temporizadores são numerais crus ou frações textuais — escudo em ticks (`main.rs:1747`), recargas (`main.rs:1748`, `main.rs:1759`), gás/invisível em ticks (`main.rs:1749`, `main.rs:1756`), construindo/coletando como `x/y` (`main.rs:1758`), ponto como ciclos+recarga (`main.rs:1758`). Vida, fôlego, suprimentos e materiais idem, sem barras (`main.rs:1746-1750`). | confiança **high** [EV] |
| C7 | **Sem rótulos no mundo, círculos de alcance ou destaque de alvo**: nenhum `Text2d`, gizmo ou anel — os únicos componentes são `Avatar`/`AlvoTreino`/`TextoEstado` (`main.rs:100-110`) e o único texto é o painel (B1). Sem bússola/direção cardeal. | confiança **high** [EV] |
| C8 | **Sem feedback visual 3D de conversão/controle**: nós convertidos, súditos convertidos e ilhas controladas existem só como contadores do painel (linhas 22/24/25); as meshes das ilhas são estáticas desde o startup (A16). | confiança **high** [EV] |

## 5. Limites desta evidência

- **Não executado:** nenhum claim sobre o enquadramento efetivo da câmera fixa (`main.rs:191-195`), wrap do rodapé de 36 linhas, ou oclusão em runtime — **[NV]**, confiança **low** para qualquer afirmação desse tipo.
- **Escopo:** apenas `crates/cliente/src/main.rs` e `crates/cliente/src/lib.rs` do snapshot `/tmp/opencode/hud-dev`, conforme a tarefa; comportamento de outras crates é citado só onde o cliente as lê (ex.: `semear_espelho_local`, `main.rs:631`).
