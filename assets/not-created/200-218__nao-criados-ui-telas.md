# 200–218 — Auditoria de assets/componentes/telas NÃO criados (UI e telas)

Data da auditoria: 2026-12-12. Escopo: briefings `200–218` em
`docs/research/briefings-assets-2026-12-12/`. **Nenhum código nem asset foi
criado por esta auditoria**; o único arquivo novo é este relatório.

## Resumo executivo

- **19 IDs auditados (200–218): 10 NAO-CRIADO, 5 BLOQUEADO, 4 PARCIAL,
  0 CRIADO** (como componente/tela específica do próprio ID).
  - `NAO-CRIADO` (10): 201, 202, 205, 206, 207, 208, 209, 210, 213, 216.
  - `BLOQUEADO` (5): 211, 214, 215, 217, 218 — pré-condição específica ausente
    (rede/conexão, lobby/ping, log de replay, decisão de portabilidade touch).
  - `PARCIAL` (4): 200, 203, 204, 212 — existe **substrato textual procedural**
    no HUD atual (dados já expostos como texto corrido), mas **0 componente
    visual/tela** do briefing. Nenhum asset solto específico do ID existe.
- **Cliente atual = só HUD de texto**: uma única entidade `Text` absoluta
  (`TextoEstado`, spaw.\ em `crates/cliente/src/main.rs:598-613`), alimentada
  por `texto_hud`/`coletar_dados_hud`/`DadosHud` (linhas 1498–1719) via
  polling a cada frame. Zero widgets `bevy_ui_widgets` (`Button`, `Slider`,
  `ListBox`, `TabList`, `Checkbox`, `Dialog`: **0 hits**; os 17 hits de
  `Button` no grep bruto são `ButtonInput<KeyCode>` — teclado, não botão UI).
- **Bloqueador transversal (vale p/ os 19 na coluna "bloqueador")**:
  `crates/sim/src/lib.rs` tem **5 linhas, só comentários de placeholder**
  («Placeholder: a implementação real será feita…») — nenhum item exportado.
  O cliente importa símbolos inexistentes desse crate
  (`use insurgencia_sim::{Comando, Funcao, Mundo, ResultadoPartida, …}`,
  `main.rs:26`) e usa `Mundo::new()`, `sim.jogadores`, `hash_estado()`
  (linhas 615+, 1540+): **não compila por construção** [EV local: leitura dos
  dois arquivos]. `cargo check --locked --workspace --all-targets` foi
  despachado nesta auditoria e **não concluiu** (lock do target disputado por
  sessões cargo concorrentes no mesmo worktree — conclusão **[NV]** nesta
  sessão); o erro é determinístico pela ausência dos símbolos, portanto a
  classificação não depende da saída do cargo. Restaurar o `sim` é pré-requisito
  de *implementação/verificação em runtime* de todos os 19 — a coluna de
  status abaixo separa criação-de-asset (NAO-CRIADO/PARCIAL) do bloqueio
  específico de cada ID; para runtime, os 19 estão bloqueados até o sim voltar.
- **Cross-ref 010–024 existe em disco — e NÃO conta como criado aqui**:
  fontes (`assets/fonts/noto-sans|oswald|noto-sans-mono|anton|
  atkinson-hyperlegible-next/`), paineis/botões/slots/canalização/legendas
  (`assets/core/ui/paineis/`), ícones de habilidade/recurso/estado/marcadores
  (`assets/core/ui/icones/`: `hab-*`, `rec-vida/rec-folego/rec-xp`, `ilha-*`,
  `marc-*`, `efeito-*`), prompts Kenney (`assets/core/ui/prompts/kenney/`),
  atlas (`assets/core/ui/atlas/`) e `assets/core/ui/tokens.json` estão
  presentes no worktree **[EV local: `ls`/`find`]** — porém **não rastreados**
  (`git status --short` = `?? assets/core/ui/`, `?? assets/fonts/…`) e são
  entregáveis dos IDs 010–024, não deste bloco. Os §9 dos briefings 200–206
  diziam «019–024 pendentes» — **stale**: hoje ícones/atlas/tokens existem.
  Única lacuna pontual no cross-ref: `assets/fonts/oswald/Oswald-Regular.ttf`
  ausente (presentes Bold/Medium/SemiBold).
- **Assets específicos 200–218: zero.** Busca por nome em `assets/`:
  `*minimapa*`, `*loja*`, `*pause*/*pausa*`, `*settings*/*config*`,
  `*lobby*`, `*replay*`, `*cursor-*`, `*chat*`, `*vitais*`, `*equipe-anel*`,
  `*banner-objetivo*`, `*feed-toast*`, `*titulo-fundo*`, `*embarque*`,
  `*carregamento*`, `*pos-partida*`, `*credito*` = **vazio**. Falsos positivos
  descartados: `apple-touch-icon.png` (favicon 008, não touch 218),
  `rec-equipe.png`/`marc-*.png` (ícones 020/021, não painel 201/minimapa 202),
  `assets/modulos/insurgencia-vanilla/mapas/` (só `README.md` de módulo).
- **Rede ausente (bloqueia 211/214/217 e 218 por decisão)**: grep
  `lightyear|socket|TcpListener|UdpSocket` em `crates/*/src`+`Cargo.toml` = 0;
  `crates/cliente/Cargo.toml` declara só `bevy =0.20.1 [3d, ui]`. O servidor é
  CLI por stdin, sem transporte (AGENTS do repo) — coerente c/ ADR-004 não
  implementado.
- **Web**: não reaberta — as URLs `docs.rs/bevy_ui_widgets/0.20.1/…` já citadas
  nos briefings são **[NV] nesta auditoria** (uso conforme instrução do escopo).

## Critérios de classificação

| Status | Critério usado nesta auditoria |
|---|---|
| `NAO-CRIADO` | Nenhum código (sistema/componente/tela) nem arquivo de asset específico do ID; a criação do asset/componente é executável após o conserto transversal do sim, sem pré-condição específica impeditiva além de itens `[NV]` de design registrados na linha. |
| `BLOQUEADO` | Entregável fiel impossível mesmo como asset/tela montada sem a pré-condição específica do briefing: rede real/conexão (211, 214, 217), formato de log versionado + sim determinístico restaurado (215), decisão de portabilidade + seção GDD touch (218). |
| `PARCIAL` | Substrato específico do ID já existe como **texto procedural na HUD** (números/linhas em `texto_hud`), mas componente visual/tela e qualquer asset próprio = não criados. Cross-ref 010–024 não conta p/ este status. |
| `CRIADO` | Nenhum ID 200–218. |

## Método e evidência reproduzível

```bash
# 1) Código do cliente — componentes/telas novos (esperado: só HUD texto)
grep -RniE 'minimapa|loja|pausa|pause|settings|lobby|replay|cursor|chat|ping|touch|Escape|KeyM|banner|feed|toast|vitais|equipe|embarque|titulo|creditos' crates/cliente/src
# resultado (regex com \b): 0 hits em main.rs e lib.rs p/ \bping\b \btouch\b Touches chat cursor
#   CursorIcon set_cursor bevy_ui Slider ListBox TabList Checkbox Dialog, banner feed toast
#   minimapa \bloja\b lobby replay embarque titulo vitais equipe — todos 0.
# falsos positivos do grep bruto, descartados:
#   'chat' ⊂ achatar() (8×, malhas procedurais); 'mapa' = "plano do mapa" em comentários;
#   'configurar' (main.rs:553) = fn Startup que monta a CENA, não tela de settings;
#   'Button' (17×) = ButtonInput<KeyCode> (teclado); keys presentes: WASD/setas B C J K P G
#   Q H R F T E L Y V Space — sem Escape (pause), sem M (mapa 206).

# 2) Arquivos de asset por nome
find assets \( -iname '*minimapa*' -o -iname '*loja*' -o -iname '*shop*' -o -iname '*pause*' \
  -o -iname '*pausa*' -o -iname '*lobby*' -o -iname '*replay*' -o -iname '*cursor*' \
  -o -iname '*chat*' -o -iname '*vitais*' -o -iname '*banner*' -o -iname '*embarque*' \
  -o -iname '*credito*' -o -iname '*carregamento*' \)
# resultado: vazio (únicos matches da busca ampla: apple-touch-icon.png [favicon 008],
#   rec-equipe.png [ícone 020], prompts/kenney/ [018], mapas/ [só README])

# 3) HUD atual (única UI existente)
grep -nE 'TextoEstado|DadosHud|coletar_dados_hud|texto_hud|texto_resultado|DICA_TECLAS' crates/cliente/src/main.rs
# main.rs:110 TextoEstado · 598-613 spawn Text absoluto · 1439-1445 texto_resultado
# 1498 DadosHud · 1538 coletar_dados_hud · 1627 DICA_TECLAS · 1640 texto_hud · 1710 atualizar_texto

# 4) Sim placeholder × imports do cliente · rede · log do servidor
sed -n '1,5p' crates/sim/src/lib.rs        # 5 linhas, só comentários "Placeholder…"
grep -n 'insurgencia_sim::' crates/cliente/src/main.rs   # :26 imports + :615 Mundo::new() …
grep -RniE 'lightyear|socket|TcpListener|UdpSocket' crates/*/src crates/*/Cargo.toml   # 0 hits
grep -n 'hash_estado\|agendar_comando' crates/servidor/src/main.rs  # :201 agendar · :213 writeln "{tick}\t{hash}"

# 5) Cross-ref 010–024 em disco (não duplicar como criado 200–218)
ls assets/core/ui/paineis assets/core/ui/icones assets/core/ui/tokens.json assets/fonts/oswald
git status --short -- assets/core/ui assets/fonts   # ?? (presente no worktree, não rastreado)
```

## Tabela 200–218

Legenda da coluna *bloqueador*: `SIM` = transversal (sim placeholder → cliente
não compila; vale p/ todos). Demais códigos: `REDE`, `LOG`, `GDD/DESIGN`, `NV`
(item `[NV]` do briefing §9, não verificado nesta auditoria).

| ID | tela/componente | status | evidência (grep/ls negativo) | depende | próximo passo | bloqueador |
|---|---|---|---|---|---|---|
| 200 | Vitais do jogador (PV+Fôlego+XP) | PARCIAL | Substrato texto: `DadosHud.vida/folego` (`main.rs:1506,1514`), `texto_hud` «Vida:/Fôlego:» (:1648-1651); `find *vitais*` vazio; grep `vitais`=0 e sem widget de barra (`Slider`=0) | 010–024 ✓ cross-ref (`rec-vida/rec-folego/rec-xp`, paineis); tabela de custos `[NV]` | Criar componente de barras segmentadas sobre tokens; remover números crus da HUD | SIM; `NV` custo mínimo/pips |
| 201 | Painel de equipe (5 membros + anel de ult) | NAO-CRIADO | grep `equipe`=0; `find *equipe-anel*` vazio (`rec-equipe.png` é ícone 020); HUD só lê `PEER_ID` local (:1540) | 010–024 ✓; 200 (gramática de barra) | Molde 1 membro ×5 + arco de ult em código após 200 | SIM; `NV` estados fora/eliminado dependem de protocolo futuro |
| 202 | Minimapa esquemático (grafo + legenda 6 estados) | NAO-CRIADO | grep `minimapa`=0; `find *minimapa*` vazio; ícones `ilha-*`/`marc-*` são 020/021 cross-ref, sem grafo em código | 010–024 ✓; 206; **dado do grafo** (12 ilhas/arestas) sem dono `[NV]` | Travar dado versionado do grafo; montar nós/arestas + legenda em código | SIM; `GDD/DESIGN` dado do grafo pendente (§9) |
| 203 | Prompt de interação contextual (F/canalizar) | PARCIAL | Substrato: `DICA_TECLAS` texto (:1627-1636) + handlers `KeyCode` B/C/P/G/Q… (:727+); prompt visual ausente: `find *prompt-*` vazio (Kenney 018 é cross-ref) | 010–024 ✓ (keycaps Kenney, barra canalização `barra-canalizacao*.png`) | Contêiner ancorado ao alvo ≤2 m c/ keycap do dispositivo ativo | SIM; `NV` projeção sobre alvo × centro inferior |
| 204 | Banner de objetivo + feed de eventos/toasts | PARCIAL | Substrato: linhas corridas em `texto_hud` (Resultado/Construindo/Coleta, :1658-1659); grep `\bfeed\b`/`toast`/`banner`=0; `find *banner*` vazio | 010–024 ✓ (`painel-alerta`, legendas 022); 203 | Banner topo-centro + pilha FIFO de toasts por evento, sem modal | SIM; `NV` durações/ordem em ultrawide+200% |
| 205 | Loja/Oficina (grade focável, cadeado tier 2/3) | NAO-CRIADO | grep `\bloja\b`/`shop`=0; `find *loja*` vazio; sem `ListBox` (0) nem tela de compra; economia do sim é só comando de teste (briefing §cabeçalho) | 010–024 ✓ (botões, `painel-recursos.png`, ícones item); 200 | Grade focável c/ débito na reserva do time; cadeado só fora da Oficina (GDD) | SIM; `NV` custos/catálogo final pendentes de balanceamento |
| 206 | Mapa completo (M, tela cheia sem pausar) | NAO-CRIADO | `KeyCode::KeyM`=0 (keys: WASD…Space, sem M); grep `minimapa`=0; `find *mapa*` só `mapas/README.md` de módulo | 010–024 ✓; **202** (grafo/legenda — também não criado); 204 | Herda o grafo de 202 em escala tela-cheia, foco por nó, sem pausar | SIM; `GDD/DESIGN` mesmo dado-grafo de 202 |
| 207 | Tela-título | NAO-CRIADO | Boot entra direto na cena: `Startup, configurar` (:120, fn :553) spawna terreno+`Text` (:598); grep `titulo`=0, `Button` UI=0; `find *titulo-fundo*` vazio | 001–002 ✓ (`assets/core/ui/marca/` lockups); 010–024 ✓; 200–206 | Tela-título sobre key-art/cena 3D (spike decide), menu c/ foco+rodapé | SIM; `NV` cena×key-art e foco direcional na pinada |
| 208 | Tela de embarque (6 funções) | NAO-CRIADO | grep `embarque`=0; função só como texto `j.funcao.nome()` (:1546); `find` retrato/carta vazio — `personagens/` tem só `README.md`; sem `ListBox` | 010–024 ✓; 070–079 (silhuetas — sem arquivo em disco); 200–206 | 6 cartas de molde único (retrato+4 ícones+acento), texto vivo por carta | SIM; retratos 070–079 não criados; `NV` ícones originais §7.2 |
| 209 | Tela de pausa | NAO-CRIADO | `KeyCode::Escape`=0; grep `pause/pausa`=0; `Dialog`/`Button` UI=0; `find *pause*` vazio (`fundo-modal.png` é token 013) | 010–024 ✓; 200–206 (modal/botões); 210 | Modal 3 ações + confirmação de abandono; foco-trap | SIM; `NV` tecla de pausa fora do GDD §12.2 (Esc = candidato) |
| 210 | Tela de configurações | NAO-CRIADO | `fn configurar` (:553) é Startup da cena, **não** settings; grep `bevy_ui`/`Slider`/`TabList`/`Checkbox`=0; 0 persistência de preferências | 010–024 ✓; 200–206 (TabList/Slider/Checkbox); 207/209 | 5 abas (Vídeo·Áudio·Controles·Acessibilidade·Jogo) + remapeamento persistido | SIM; `NV` formato de preferências e filtros de daltonismo |
| 211 | Tela de carregamento/conexão | BLOQUEADO | `find *carregamento*` vazio; cliente sobe direto na cena (:553); servidor = CLI stdin `agendar_comando`+`writeln tick/hash` (`servidor:201,213`), sem conexão; grep rede=0 | 010–024 ✓; 003–007 (spike loader); 208; **pré-condição: rede real** | Após spike de rede: etapas nomeadas+progresso honesto+erro recuperável | SIM; `REDE` (ping/handshake/timeout = desenho futuro, §9) |
| 212 | Tela pós-partida | PARCIAL | Substrato: `texto_resultado` (:1439-1445 «Autogestão estabelecida»/derrotas), `DadosHud.resultado` (:1529,1602), «Resultado:» na HUD (:1658); tela/carimbos: `find *pos-partida*` vazio | 010–024 ✓; 200–206; `ResultadoPartida` do sim | Painel de desfecho+resumo sobre tokens; 3 carimbos PNG próprios | SIM (resultado vem do sim placeholder); `NV` células métricas finais |
| 213 | Tela de créditos e licenças | NAO-CRIADO | grep `creditos`=0; `find *credito*` vazio; `assets/manifest.json` = 1 entrada (fonte Noto); `COPYRIGHT.txt` ainda diz «não há assets de terceiros» (stale); gerador manifesto→linhas inexistente | 000 (manifesto); `LICENSES/` (só textos genéricos CC0/CC-BY/MIT/OFL); 255–257 | Gerador manifesto→linhas + tela rolável; fallback OFL embutido | SIM; `GDD/DESIGN` manifesto incompleto = tela incompleta por construção (§9) |
| 214 | Tela de lobby (servidores federados) | BLOQUEADO | grep `lobby`=0; `find *lobby*` vazio; grep `lightyear\|socket` = 0 em `crates/`+Cargo; servidor stdin sem transporte; P2 | **Pré-condição: rede real** (ADR-004 ausente do Cargo); 211; 210 | Não implementar pela metade: aguardar spike de rede/Lightyear | SIM; `REDE` (RTT/descoberta de servidores `[NV]`) |
| 215 | Tela de replay (log determinístico) | BLOQUEADO | grep `replay`=0 no cliente; `find *replay*` vazio; único vestígio: servidor imprime `{tick}\t{hash}` em stdout (`servidor:213`) — sem arquivo de replay, sem seek | **Pré-condição: formato de log versionado** (comandos+tick+hash); 212; sim 30 Hz determinístico | Após formato de log: transporte+scrub por tick+detecção de divergência | SIM; `LOG` (sim placeholder invalida a cadeia determinística hoje) |
| 216 | Cursor próprio | NAO-CRIADO | grep `cursor`/`CursorIcon`/`set_cursor`=0; `find *cursor-*` vazio; cursor vigente = o do SO (briefing §cabeçalho) | 010–024 ✓ (tokens); spike 003–007 | 4 glifos (normal/pressionado/mover/desabilitado) c/ hotspot; fallback SO | SIM; `NV` troca dinâmica de cursor na pinada 0.20.1 (pode virar cursor único) |
| 217 | Chat-wheel e pings | BLOQUEADO | grep `\bping\b`=0, `\bchat\b`=0 (hits brutos = `achatar()`); `find *chat*` vazio; sem rede p/ pares remotos; P2 | **Pré-condição: rede real** (214); HUD por eventos; 211 | Após 214: roda marcar-sem-voz; chat escrito só c/ governança | SIM; `REDE` + governança de chat (§9) |
| 218 | Controles touch opcionais | BLOQUEADO | grep `touch`/`Touches`=0; `find *touch*` só `apple-touch-icon.png` (favicon 008, falso positivo); cliente desktop, sem camada sobreposta; P2/XL | **Pré-condição: decisão de portabilidade + seção GDD touch**; 010–024; 210 (liga/desliga) | Não entregar até decisão: alavanca virtual + botões Q/W/E/R ampliados | SIM; `GDD/DESIGN` (sem seção touch no GDD §12.2; suporte na pinada `[NV]`) |

## Leitura por bloco

- **200–206 (componentes)**: nenhum componente visual existe — nem barras
  (200), fileiras (201), grafo (202/206), prompt ancorado (203), banner/feed
  (204) nem grade de loja (205). O que há é o anti-exemplo único: um `Text`
  absoluto com ~30 linhas de estado (inclusive vida/fôlego/resultado, daí os
  PARCIAL 200/203/204). Os tokens/ícones para montá-los (010–024) já estão em
  disco — o próximo passo é *montagem em código* dos componentes, não arte nova
  de base (exceto selos/glifos pontuais listados nos §3 dos briefings, todos
  com `find` vazio).
- **207–213 (telas)**: pilha inteira ausente — o cliente não tem máquina de
  telas: `Startup` direto na cena, sem `Escape`, sem menu, sem persistência.
  212 é o único PARCIAL (desfecho já descrito em texto). Atenção ao falso
  amigo `configurar` (:553 = montar cena ≠ configurações 210).
- **214–218 (futuro P2)**: corretamente dormentes — lobby (214), replay (215),
  chat-wheel/pings (217) e touch (218) são `BLOQUEADO` por pré-condição
  explícita do briefing (rede/log/decisão), além do `SIM`. Cursor (216) é o
  único P2 *criável como asset já* (4 PNGs independem de rede/log) — segue
  NAO-CRIADO.

## Ordem de destravamento sugerida (próximo passo macro)

1. **Restaurar `crates/sim` real** (dono da sessão do sim) → `cargo check`
   verde confirma o fim do bloqueador transversal `SIM` (hoje: placeholder).
2. Montar 200 → 201 → 203 → 204 (HUD por componentes, substituindo o `Text`
   único) e 205/207–210 (telas P0) sobre os tokens 010–024 já em disco.
3. Grafo versionado (202/206) e manifesto de licenças (213) como decisões de
   design/dado próprias — não inventar regra nos componentes.
4. 214/215/217/218 só após spike de rede (Lightyear), formato de log e decisão
   de portabilidade, respectivamente — especificações dormentes, sem dados
   simulados rotulados como reais.
