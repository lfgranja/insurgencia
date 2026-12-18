# 206 — Mapa completo (M, grafo em tela cheia sem pausar)

> Briefing de asset de UI do bloco 200–206. Base: `_TEMPLATE-briefing.md`, síntese
> §7 linhas 375/395/397, GDD §12.3 “Mapa de rotas não linear” linhas 990–997
> (“Pressionar M abre e fecha o mapa em até 0,3 s sem pausar a partida”
> **[EV local]**). Herda grafo+legenda de 202 — não redefine formas de nó.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 206__mapa-completo |
| Asset (pt-BR) | Mapa completo — grafo de rotas em tela cheia, aberto com M sem pausar |
| Categoria | ui |
| Onda de criação | bloco 200–206 |
| Prioridade | P1 |
| Depende de (IDs) | 010–024 (tokens, ícones de estado); 202 (grafo, 6 estados, arestas); 204 (feed não cobre o mapa) |
| Bloqueia (IDs) | 207–218 (telas de pausa/mapa em pilha); navegação solo sem minimapa |
| Impacto no jogador | legibilidade de gameplay (planejar rota) + acessibilidade (leitura focável do grafo) |
| Esforço estimado | M — reusa 202 em escala maior + foco por nó; sem arte nova de terreno |
| Estado no repo hoje | ausente — sem mapa/minimapa no cliente (síntese §7) **[EV local]** |

## 1. Objetivo e papel no jogo

Tela cheia (camada sobre o HUD, **sem pausar** — GDD linha 997 **[EV local]**)
com o mesmo grafo esquemático de 202 ampliado: nós de ilha nos 6 estados
(latente/preparado/ativo/contestado/convertido/reconvertido, GDD §9.1
**[EV local]**), arestas contínua/tracejada/pontilhada, anel duplo da Ilha
Central, marcador do jogador e legenda completa lateral. Diferença p/ 202:
escala de leitura/planejamento, nós **focáveis** (gamepad/teclado) com detalhe
do estado, e nome da ilha sob o nó em texto. Fechar com M (ou botão “voltar”)
devolve o foco ao jogo sem tocar na partida.

Se ausente: planejamento depende do minimapa compacto — aceitável como
fallback greybox (202 sozinho), mas a pergunta “qual rota libero a seguir?”
fica ilegível a 200% de escala.

## 2. Direção (visual/sonora/de conteúdo)

- **Mesma gramática de 202, escala ×~2,5** (fator de projeto, ver §4): nó maior,
  nome sob o nó, legenda lateral fixa (6 estados + 4 modificadores de 202).
- **LOCKS:** geometria do grafo idêntica à de 202 (só escala muda); abrir por M
  em ≤0,3 s sem pausar (GDD **[EV local]**); fechar devolve ao HUD sem som de
  “perdeu tempo”; todo nó anuncia estado em texto ao focar.
- **EXCLUDES:** screenshot 3D; zoom contínuo por gestos inventados; pausa
  disfarçada; cor como único código (formas herdadas de 202).

### Matriz foco/estado do nó (sobre as formas de 202)

| Situação | Forma adicional | Texto ao focar |
|---|---|---|
| Nó focado | **moldura dupla + miras de canto** ao redor da forma de 202 | nome + estado (“Ilha convertida”) |
| Nó do jogador | triângulo marcador (202) + moldura dupla | “Você está aqui — <estado>” |
| Nó com rota temporária | aresta pontilhada pulsante→estática (sem loop livre) | “Rota temporária — <habilidade>” |
| Nó bloqueado/cadeado | cantoneira de cadeado (010–024) | “Bloqueada — <motivo>” se houver dado |
| Aberto/fechando | tela visível/invisível (troca de camada, não animação longa) | foco restaurado ao HUD |

Estados de nó (6) = tabela de 202 §2 — **não repetir** aqui (link interno).

## 3. Entregáveis (lista fechada)

1. `mapa-container` — camada tela-cheia sobre o HUD (fundo translúcido de token; **não** modal de pausa).
2. `mapa-grafo-grande` — instância em escala do grafo de 202 (mesmas posições relativas).
3. `mapa-nomes-nos` — rótulo textual sob cada nó (texto nativo pt-BR).
4. `mapa-legenda-lateral` — legenda completa (6 estados + modificadores) herdade de 202 §2.
5. `mapa-detalhe-foco` — caixa de detalhe do nó focado (nome+estado+texto 2 linhas máx.).
6. `mapa-moldura-foco` — moldura dupla + miras (código/token; ≥3:1, ver §4).
7. `mapa-contact-sheet` — mapa fechado×aberto × 100%/200% (garantir foco visível).

Nenhum raster novo: reaproveita glifos/tokens de 202+010–024.

## 4. Especificações técnicas

- **Bevy 0.20.1:** camada = `Node` tela-cheia com `Visibility` alternada;
  nós focáveis via componentes de foco de `bevy_ui` 0.20.1 e navegação
  automática `auto_directional_navigation` **[EV]**
  https://docs.rs/bevy_ui/0.20.1/bevy_ui/ ;
  detalhe do nó por observer de mudança de foco (`InputFocus` **[EV]**
  https://docs.rs/bevy_input_focus/0.20.1/bevy_input_focus/struct.InputFocus.html ).
  Widgets são headless/estado externo — mapa é display+foco, sem `Button`
  de compra **[EV]** https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/
  `Val::Em/Rem` p/ escala — nós/legendas em `Rem`, nunca px absoluto de tela **[EV]**
  https://docs.rs/bevy_ui/0.20.1/bevy_ui/enum.Val.html
  SVG só autoria → PNG offline **[EV local]** síntese §0.3.
- **Alvos/escala:** nós focáveis ≥24×24 CSS px **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html
  — **exceção *Essential* de mapa** reconhecida pela própria WCAG p/ pinos na
  posição correta **[EV]** mesma URL; neste componente a mitigação é nó visual
  maior + hit ≥24 garantido por desenho (a escala tela-cheia existe p/ isso).
  Texto (nomes/detalhe/legenda) ≥18 px PC / ≥26 px TV @1080p **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/101
  ; 200% sem perder conteúdo, rolagem em 1 eixo **[EV]** mesma URL (XAG 101).
  Contraste texto ≥4.5:1 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html ;
  moldura de foco/nós ≥3:1 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html
- **Foco gamepad:** ao abrir, foco inicial = **nó do jogador**; setas navegam
  pelo grafo (`auto_directional_navigation` acima); nó focado nunca totalmente
  obscurecido (WCAG 2.4.11 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum.html )
  — legenda lateral e feed 204 não cobrem nós em nenhuma escala testada.
  Fechar (M/B) restaura foco anterior; como **não pausa**, ESC/M não pode
  prender o jogador: toda abertura tem saída de 1 botão.
- **Eventos que dirigem:** `Changed<EstadoIlha>` (todos os nós), `Changed<NoAtual>`,
  `Changed<FocoNo>` (detalhe), `Changed<MapaAberto>` (visibilidade da camada).
  Observer redesenha só o nó tocado; abrir/fechar é troca de `Visibility`, sem
  framework de animação. Padrão de estado externo **[EV]** URL widgets acima.
- **Exceções contínuas justificadas:** (a) **abertura ≤0,3 s** (GDD **[EV local]**)
  — transição curta e única, proibido loop; (b) **aresta temporária** com
  pontilhado estático (sem marquee contínuo) — forma já diz “temporária”;
  qualquer pulso seria contínuo injustificado e é **excluído** por §2.
  Nenhum outro elemento contínuo: partida segue atrás, mas o *mapa* não anima.

## 5. Caminho de produção

1. Greybox: reutilizar o grafo de 202 em contêiner tela-cheia + legenda+detalhe em texto.
2. Foco por nó só-gamepad antes de qualquer polimento (tecla M liga/desliga).
3. Escala 200%: validar que legenda lateral não sobrepõe nós (reflow por contêiner, skill game-ui-ux: âncoras+containers).
4. Sem importar textura/screenshot; conferência final no cliente minimizado.

## 6. Licença e proveniência (ação obrigatória)

- Mapa/código originais; glifos/tokens de 202 e 010–024 sob as licenças **daqueles**
  briefings **[EV local]** síntese §7.2.
- Manifesto §11 + `LICENSES/` antes da cópia **[EV local]** síntese §11.2;
  hashes **[NV]** até integração. Nenhum asset externo novo planejado.

## 7. Acessibilidade e localização

- 6 estados por forma+texto (202 §2): WCAG 1.4.1 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html ; XAG 103
  (símbolo+rótulo, cor nunca sozinha) **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/103
- Foco visível ≥3:1, não-obscurecido, alvo ≥24, texto/escala §4
  **[EV]** URLs 1.4.11/2.4.11/2.5.8/XAG 101 em §4. Alto contraste ≥7:1 **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/102
  troca paleta mantendo formas. Detalhe ≤2 linhas (XAG 104 **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/104 ).
- Leitura não-visual: nó focado anuncia nome+estado em texto (detalhe §3.5);
  com áudio desligado, nada se perde (GDD §12.4 **[EV local]**).
- Localização: nomes de ilha (próprios) + estados pt-BR glossados na 1ª
  ocorrência; DE **[NV]** (sem WCAG 2.2 DE autorizada **[EV]**
  https://www.w3.org/WAI/standards-guidelines/wcag/translations/ ).

## 8. QA — critérios de aceitação (checáveis)

- [ ] M abre em ≤0,3 s e **não pausa** (tick do sim continua; cronômetro/teste registrado).
- [ ] Só gamepad: abrir → nó do jogador focado → navegar 3 nós → fechar com foco restaurado.
- [ ] 6 estados + modificadores legíveis na legenda a 100%/200% (contato §3.7).
- [ ] Nenhum redesenho sem `Changed` (log da ponte); sem animação contínua no mapa.
- [ ] Manifesto+licenças; cliente minimizado a 1080p e 200% sem sobreposição foco×legenda.

## 9. Riscos, alternativas e pendências [NV]

- **Cross-ref:** formas de nó/legenda são de **202**; tokens/ícones de **010–024**
  (bloco 010–018 já no disco em 12/12/2026; 019–024 pendentes **[EV local]**). Se 202 mudar
  uma forma, este arquivo herda automaticamente — não divergir aqui.
- **[NV]** Dado do grafo (nós/arestas/nomes) — mesmo dono pendente de 202 §9;
  mapa completo não pode travar posições antes dessa decisão.
- **[NV]** Prioridade P1×P0/P1 da síntese: minimapa (202) + mapa (206) ora P1 —
  se o planejamento de rotas virar P0 no slice jogável, promover ambos e registrar.
- **[NV]** Informação assimétrica por time (GDD §12.3 **[HIPÓTESE]**) e rede real:
  fora de escopo até Lightyear; mapa já lê só `Changed<EstadoIlha>` do espelho.
- Alternativa rejeitada: mapa-como-pausa (congela a partida) — viola o GDD
  (“sem pausar”) e puniria quem consulta a rota sob pressão.
