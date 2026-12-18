# 015 — Contador de sincronia (janela de 5 s)

> Briefing de asset (Insurgência, 2026-12-12). Base: síntese §7.3 e GDD §12.3/§12.4. **[EV]** com URL; **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 015__contador-sincronia-5s |
| Asset (pt-BR) | Contador de sincronia: anel de 3 segmentos + `N/3` + contagem regressiva |
| Categoria | ui (componente HUD) |
| Onda de criação | bloco 010–024 |
| Prioridade | P0 |
| Depende de (IDs) | 011 (Oswald), 013 (tokens), 019 (ícone de sincronia), 024 (cores/temas) |
| Bloqueia (IDs) | — (componente terminal; placas de sincronia do mundo são dos briefings 040+) |
| Impacto no jogador | legibilidade de gameplay crítica (a regra dos 5 s é o coração do loop) |
| Esforço estimado | S — 3 estados + anel paramétrico; o risco é de regra (5 s fixos), não de desenho |
| Estado no repo hoje | ausente — sincronia existe só no sim/telemetria de texto **[EV local]** |

## 1. Objetivo e papel no jogo

Anel circular **no centro** da tela que aparece no primeiro sinal de presença, esvazia linearmente em **exatamente 5,0 s**, mostra `0/3 → 3/3` e muda de forma ao fechar (GDD §12.3 **[EV local]**): verde + desafio inicia ao atingir `3/3` antes de 5,0 s; se não atingir, vermelho, gás lacrimogêneo (8 HP/s por 3 s) e expulsão — a ilha não é capturada. A janela **nunca** é estendida por acessibilidade (GDD §12.4, decisão explícita): a mitigação é antecipação visual, não prazo maior. Sem o componente, a regra mais importante do jogo é invisível — é o estado atual. Fallback greybox: barra linear com `N/3` em texto (013), só para o protótipo de placas pisadas citado na nota do GDD §12.3.

## 2. Direção (visual/sonora/de conteúdo)

- Anel grosso (≥10 px lógicos) em 3 segmentos iguais separados por cortes de 6°: cada sinal **preenche um segmento inteiro** (forma), o tempo esvazia o arco externo, o número `N/3` em Oswald 700 fica no centro. Três canais simultâneos — cor, forma, número (GDD §12.4).
- LOCKS: centro da tela, nunca coberto pelo painel de recursos (017) nem pela barra de legendas (022); os três jogadores veem o mesmo estado (tolerância de rede 0,2 s **[HIPÓTESE]** do GDD); contagem em vírgula pt-BR (`5,0`).
- EXCLUDES: anel que pulsa sozinho (fulgor sem informação), número >3 (o contador é de sincronia, não de presença — presença é outro elemento, GDD §12.3), seta girando como "relógio" (confunde com recarga do 014).

## 3. Entregáveis (lista fechada)

1. Anel base vazio (trilho dos 3 segmentos) — PNG 512² + máscaras de preenchimento por segmento (3 arquivos, um por segmento, para ligar por estado sem shader).
2. Arco de tempo (esvaziamento linear 5,0 s) — 61 máscaras de 1,5° ou shader angular (decisão do spike, §4); entregar o conjunto escolhido + fonte.
3. `N/3` em texto vivo Oswald 700 (não imagem) + contagem `X,Xs` em texto vivo.
4. Estado **pronta**: anel completo + selo de confirmação (forma: triângulo interno) por 0,8 s.
5. Estado **falha**: anel estilhaçado em 3 arcos desmontados + ícone de gás (019/020) por 1,2 s, depois some.
6. Legenda pareada `[sincronia — N participantes]` (texto do 022, forma especificada aqui).

### Estados / foco / alvos

| Estado | Leitura (forma + número + cor) |
|---|---|
| Ocioso | invisível |
| Janela aberta (`0/3`, `1/3`, `2/3`) | segmentos preenchidos = N; arco de tempo diminuindo |
| Pronta (`3/3`) | anel fechado + selo triangular + cor de sucesso |
| Falha (tempo esgotado) | arcos desmontados + ícone de gás + cor de erro |

Foco: componente **não focável** (informativo; foco preso aqui roubaria Q/W/E/R). Alvo: nenhum (não interativo) — mas a área central reservada tem raio mínimo de 120 lógicos para não ser invadida por outros painéis. Contraste do `N/3` sobre o mundo: disco sólido atrás do número (013).

## 4. Especificações técnicas

- Motor: `bevy_ui` 0.20.1 (Flexbox/Grid, ancoragem central) **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/ ; imagem/atlas via `ImageNode` **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/widget/struct.ImageNode.html .
- Fonte do número: Oswald 700 (011) via `bevy_text`/`FontLoader` **[EV]** — https://docs.rs/bevy_text/0.20.1/bevy_text/ ; auditoria de glifos `0123456789/,` no briefing 011 §4.3.
- Sincronismo: valores vêm do espelho local por evento (sinal recebido, tick da janela); a interpolação visual do arco é apresentação — **nunca** entra no `sim`/hash (síntese §6: áudio/apresentação fora do núcleo determinístico, mesmo princípio para a interpolação).
- Desenho do arco: shader angular **[NV]** na 0.20.1 pinada (mesmo risco do véu cônico do 014) ou máscaras pré-renderizadas — spike único para os dois IDs, decisão registrada nos dois.
- Ícone de gás do estado falha: glifo da família 020 (estado/efeito), não emoji.

## 5. Caminho de produção

1. Desenhar o anel no SVG mestre (512², silhueta 1–2 cores, legível a 120 px) com os 3 segmentos como camadas nomeadas.
2. Exportar máscaras por segmento + conjunto do arco (escolhido no spike); montar os 4 estados sobre o token 013.
3. Ligar aos eventos do espelho (primeiro sinal abre, cada sinal preenche, `3/3` fecha, expiração falha) — fiação de código do cliente.
4. Greybox: círculo de `BackgroundColor` + texto `N/3` até as máscaras entrarem.
5. Provar com filtro de daltonismo: os 3 estados distinguíveis por forma/número sem cor (critério do GDD §12.4).

## 6. Licença e proveniência (ação obrigatória)

- Anel/máscaras: originais deste ID (Inkscape), cessão FOSS no manifesto.
- Ícone de gás herdado do 020 com a licença dele (interino Game-Icons.net CC BY 3.0 por ícone **[EV]** — https://game-icons.net/about.html , ou original).
- Oswald OFL arquivada no 011 — referenciar, não duplicar arquivo.

## 7. Acessibilidade e localização

- A janela de 5 s **não se estende** (GDD §12.4 **[EV local]**; WCAG 2.2.1 admite exceção de tempo essencial/tempo-real **[EV]** — https://www.w3.org/TR/WCAG22/ ). Mitigações obrigatórias: (a) aparecimento no **primeiro** sinal com o arco já legível; (b) segmentos que preenchem na hora; (c) legenda pareada (022); (d) nunca escondido atrás de painel/toast.
- Daltonismo: estados distinguíveis por forma (segmentos/arcos desmontados) + número — XAG 103 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-103-additional-cues ; WCAG 1.4.1 **[EV]** — https://www.w3.org/TR/WCAG22/ .
- Escala 200%: o anel cresce pela escala de texto (`RemSize` **[EV]** — https://docs.rs/bevy_text/0.20.1/bevy_text/ ) sem invadir os slots 014 (zona central protegida no layout-mestre 013/024).
- `5,0` com vírgula (pt-BR) e `1 / 3` com espaços nos extremos para não borrar no Oswald condensado; em DE o separador continua `/`.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 4 estados demonstrados em sequência gravada (abrir → 1/3 → 2/3 → 3/3; abrir → expirar → falha).
- [ ] Cronômetro do arco confere 5,0 s no espelho local (tolerância visual ≤0,1 s; rede 0,2 s **[HIPÓTESE]** do GDD).
- [ ] Com filtro de daltonismo e com áudio desligado, os estados são distinguíveis só por forma+número (GDD §12.4).
- [ ] Painel de recursos (017) e legendas (022) nunca cobrem o anel em nenhuma resolução testada.
- [ ] Nenhuma extensão do prazo por nenhuma configuração (teste: ligar tudo que é acessível e cronometrar).

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** Shader angular × máscaras na 0.20.1 — spike compartilhado com o 014.
- **[HIPÓTESE]** Tolerância de rede 0,2 s e a versão de escopo (3 aliados em 5 s × 2 placas pisadas, nota do GDD §12.3) — o componente suporta `N/3` parametrizável; o denominador é dado, não desenho fixo, até a §16 decidir.
- Risco: jogador daltônico + sol no mundo 3D apagar o arco — disco de fundo sólido obrigatório (013), testado sobre o fundo mais claro do mapa.
- Alternativa recusada: barra linear no lugar do anel — perde a leitura "3 segmentos = 3 pessoas" que é a forma do conceito.
