# Source axis: prior-art (substrato de evidência — não é decisão)

Subagente de research, somente leitura. Primárias externas acessadas em
2026-12-12. `[EV]` verificado no registro/código citado · `[NV]` não
verificado · `[INF]` síntese.

## Baseline local `[EV]`

- **070:** marcadores procedurais, prompt contextual por alcance,
  objetivo com direção cardeal+distância, barras de texto em painel
  `[Estado]/[Progresso]/[Debug]` — `specs/070.../spec.md:10-13`. Julgamento
  do operador registrado na origem do 071: “ciclo 070 entregou texto, ZERO
  HUD” — `specs/071-hud-grafica/spec.md:4`; `converge.md:7`.
- **071:** widgets gráficos — barras Vida/Fôlego+números no inferior
  direito, linhas Materiais/Suprimentos, medidor central de sincronia
  (pips+barra+contador), barra de canalização sobre o avatar, mapa de
  rotas schematic `M`, debug `F1` recolhível (visível por padrão) —
  `specs/071.../spec.md:10-14`.
- **072:** debug recolhido por padrão, painel principal delimitado
  translúcido, recursos deduplicados só no widget, sincronia texto=medidor
  em 4 estados + latch de falha 45 ticks, redundância não-cor
  (forma/rotação/rótulo), piso ≥18px, hash só com debug aberto —
  `specs/072.../spec.md:17-38`. Evidência visual parcial:
  falha-aplicada/canalização/800×600 `[NV]` —
  `docs/evidencias/ciclo-072-hud/README.md:26-31`. Minimapa persistente e
  frames remotos fora de escopo — `specs/072.../spec.md:48`.
- **Cliente atual:** helpers puros `objetivo_mais_proximo`, `direcao_caridal`,
  `prompt_interacao`, `fracao`, `contar_presentes`, `linha_sincronia_hud`
  em `crates/cliente/src/lib.rs:273-487`; widgets `MedidorSincroniaRaiz`,
  `BarraCanal*`, `DebugAberto(false)`, mapa `KeyM` em
  `crates/cliente/src/main.rs`. Sem minimapa persistente. Rejeição pós-072
  do operador: fornecida pelo prompt, **não corroborada nos docs locais
  buscados** `[NV]`.

## Elementos provados → prova → condição de transferência

| Elemento | Prova (≥2 primárias independentes onde carregável) | Condição de transferência / bagagem |
|---|---|---|
| **Minimapa persistente como superfície de objetivos** `[EV]` high | Dota 2 (Valve): top-bar+minimap, minimapa escalável, fundo simplificado — dota2.com/700/hud. AoE2 DE tutorial (World's Edge): minimapa em tempo real, clique move a vista, filtros/modos — ageofempires.com/learn-to-play/control-resources-aoe2. Guias SC2 (Blizzard): ping/fila no minimapa. | **Sem rede/turnos** — precisa só do estado do espelho (ilhas, alavancas, pontos). Camada de visão/fog inventaria regra que o Insurgência não tem. |
| **Cast/channel bar no ator, com estado de interrupção** `[EV]` med-high | Dota Spring Cleaning (Valve): overlay de progresso no ícone — dota2.com/springcleaning2018. Redesign LoL (Riot/Tencent ZH): info tática agrupada front-center — lol.qq.com/act/a20150617hud. Corroboração: LoL 5.15 “re-added casting bars” (wiki, secundária). | **Transferível** à canalização existente (construir/coletar/propaganda): precisa só de ticks locais. Já presente em 071; interrupção não-cor (rótulo 072). |
| **Command card de slots fixos com hotkey impressa** `[EV]` high | SC2 (Blizzard): hover mostra hotkey entre colchetes; “Display Hotkeys on Command Card” permanente — news.blizzard.com/en-us/article/4552955 + 19913940. AoE2 DE: grade mapeia hotkeys à posição do grid — learn-to-play/match-goals-aoe2. | **Transferível sem seleção/multi-unidade:** slots fixos + tecla no slot; o prompt contextual (070) é a forma degenerada. Slots de habilidade/loja = bagagem. |
| **Minimapa-como-comando** `[EV]` high no gênero | SC2: comandos por clique no minimapa — article/4552955. AoE2 DE: clique no minimapa move a vista na hora. Dota 2 (Liquipedia, secundária): botão direito move, cast ground-target no minimapa. Civ VI manual (2K): clique no minimapa recentraliza. | **Parcialmente bagagem:** câmera/vista do Insurgência é fixa (arena inteira); minimapa→câmera é inútil. Minimapa→destino exige caminho de mouse que o cliente de teclado não tem `[INF]` med. |
| **Alerta → salto/ciclo de eventos recentes (≤8)** `[EV]` med | SC2 Special Control: Espaço centra a última transmissão, repetições ciclam “up to 8 transmissions” — article/4552955; Simplified Controls: Espaço cicla notificações — article/6640645 (mesma editora, duas primárias). AoE DE: Backspace vai ao evento recente (ciclo). | **Bagagem de câmera:** precisa de câmera roaming + eventos. No cliente de vista fixa o resíduo transferível é alerta→indicador de objetivo, não salto `[INF]` med. |
| **Recuperação de ociosos (F1)** `[EV]` med | SC2: ícone de trabalhador ocioso sobre o minimapa, F1 seleciona/cicla, Ctrl+F1 todos — article/4552955; patch 2.0.8 glow. | **Bagagem:** pressupõe unidades/trabalhadores comandáveis. Espelho single-avatar não tem pool ocioso; análogo é o prompt de direção ao objetivo (070). |
| **Team frames c/ vida, timer de morte, prontidão de ult** `[EV]` high no gênero, **não-transferível agora** | LoL: frames mostram ícone/vida/recurso/timer de morte/ult (wiki Settings, secundária); página HUD Riot/Tencent: frames agrupados no minimapa como “centro de comando”. Dota 7.00: ALT nos retratos mostra vida/mana/buyback. | **Precisa de peers de rede + estado de ult/cooldown — ambos ausentes.** Resíduo transferível = contagens de presença/vida do espelho (já `contar_presentes`, 071). Frame de ult = bagagem. |
| **Ledger de recursos top-bar c/ breakdown por hover** `[EV]` med-high | Stellaris Wiki oficial: top bar estoque+ganho mensal, hover revela breakdown, clique abre a tela — stellaris.paradoxwikis.com/Main_interface. Manual Civ VI (2K): Information Bar no topo com yields/turno — manual EN+ES. | **Bagagem de turnos/fluxo mensal:** a parte transferível é a linha de ledger = estoque+valor numérico (widget 071). Hover breakdown só transfere com fontes/sumidouros no sim; não há renda por turno. |
| **Outliner / lista de escaneamento** `[EV]` med | Stellaris Wiki: outliner lateral com abas, toggle `O`, duplo-clique centra. WoW (suporte Blizzard): quest tracker sob o minimapa, auto-adicionado no pickup/objetivo — us.support.blizzard.com/en/article/26704. | **Transferível como lista-varredura do espelho** (4 ilhas, ordem atual de alavancas, interagível mais próximo). Duplo-clique-centrar = bagagem de câmera. |
| **Triagem de notificações: toast transitório vs alerta persistente dispensável, por urgência** `[EV]` med-high | Stellaris Wiki: alertas quadrados persistem até resolver/dispensar, redondos transitórios; cor = urgência; desabilitar por tipo. Patches oficiais Civ VII: notificação "District Under Attack", fixes de animação/velocidade — support.civilization.com mar/nov 2025. | **Sem turnos/rede** — precisa só de fila de eventos no cliente (falha de sincronia, canal interrompido). O caso de falha abaixo mostra que triagem é estrutural, não decoração. |
| **Lentes / modos de mapa (camadas toggle)** `[EV]` med-high | Manual Civ VI: lentes por hotkey (Appeal/Continent/Political/Religion/Settler…), lente de placement mostra tiles válidos — manual EN/ES. Stellaris Wiki: map modes recolorem a galáxia. | **Transferível:** toggle de overlay no mapa de rotas (controle/presença/objetivo próximo) precisa só do espelho. Lentes political/appeal/religion = bagagem. |
| **Quest tracker de RPG + filtro de tracking no minimapa** `[EV]` high | Suporte WoW: quest tracker sob o minimapa, binóculos de tracking filtram o minimapa, marcadores no mapa `M` — article/12497; auto-track/toggle — article/26704. Riot/Tencent: respostas estratégicas agrupadas no minimapa. | **Transferível:** tracker = interagível mais próximo + distância/direção (070 já tem). Filtro de tracking precisa que as camadas existam. Party frames/action-bar/spellbook (wiki Edit Mode WoW, comunidade `[NV]`-strength) = bagagem: precisa de party/rede e habilidades aprendidas. |

## Casos de falha se copiado às cegas `[EV]`

| Caso | Evidência | Modo de falha |
|---|---|---|
| **Civ VII: info escondida / legibilidade do mapa** | Mensagem oficial Firaxis (2025-06-10): melhorias de UI = prioridade máxima, incl. “improving map readability” — civilization.2k.com/civ-vii/news/message-from-firaxis-games. Reportes de usuários: tiles de fog distraem, dificuldade daltônica, minimapa mais fácil que o mapa principal — discussões Steam fev 2025 `[EV]`-med (usuário, não dev). | Minimapa/fog com clutter **esconde** estado. Insurgência não tem regra de fog/visão; minimapa com info escondida inventaria uma. Mínimo provado = legibilidade do estado explorado, não estética de fog. |
| **Abandono do rebuild de HUD do SMITE** | Página oficial Season of Hope (Hi-Rez): “major overhaul… minimizing disruption to muscle memory” — smitegame.com/season-of-hope. Declaração Hi-Rez via Perfectly Nintendo (agregador secundário citando patch notes): HUD nova desabilitada por problemas técnicos/performance, clássica restaurada, time “discussing if… remain on classic” — perfectly-nintendo.com, notas Ver. 10.3. | Rebuild acoplado a loja+editor desativado em dias apesar da intenção anti-disrupção. Lição `[INF]` high: rebuild acoplado a outros sistemas falha por performance/memória muscular, independente da qualidade visual. |
| **Legibilidade do zoom do minimapa no AoE IV** | World's Edge oficial: zoom Normal/125%/150% — ageofempires.com/news/ageiv_seasonfour_update_60878 (2023-02-09). Feedback PUP no fórum oficial: só florestas ampliam, pontos/ícones de unidade não escalam proporcionalmente, zoom “not worth it” — forums.ageofempires.com/t/january-pup-feedback-2023/222782 + /225532 (posts de usuários em fórum dev). Contra-post: escalar ícones reclutteriza team games. | Escalar o container sem os glifos = ilegível; escalar os glifos = oclusão. A restrição provada é orçamento de legibilidade por glifo, não percentual de zoom. |

**Resumo de bagagem (precisa do que o Insurgência não tem):** team/party frames + timers de ult/morte (peers de rede, habilidades), slots de habilidade/loja do command card (sem loja, conjunto de ações fixo), alertas de salto de câmera e minimapa-câmera (sem câmera roaming), recuperação de ocioso (sem pool de unidades), fluxo por turno do ledger e maioria das lentes (sem turnos), minimapa com fog-of-war (sem regra de visão).
