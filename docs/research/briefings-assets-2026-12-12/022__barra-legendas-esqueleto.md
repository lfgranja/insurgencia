# 022 — Barra de legendas (esqueleto)

> Briefing de asset (Insurgência, 2026-12-12). Base: síntese §5.2/§7.3 e GDD §12.4. **[EV]** com URL; **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 022__barra-legendas-esqueleto |
| Asset (pt-BR) | Esqueleto da barra de legendas (caixa inferior, fila, fundo configurável) |
| Categoria | ui (componente HUD) |
| Onda de criação | bloco 010–024 |
| Prioridade | P0 |
| Depende de (IDs) | 010 (Noto/Atkinson via 012), 013 (painel/fundo) |
| Bloqueia (IDs) | 140–157 (legendas de áudio consomem este esqueleto) |
| Impacto no jogador | acessibilidade (desligar o áudio não remove informação — GDD §12.4) |
| Esforço estimado | S — caixa + fila + 3 configurações; o conteúdo das legendas é do bloco de áudio |
| Estado no repo hoje | ausente — nenhum sistema de legendas no cliente **[EV local]** |

## 1. Objetivo e papel no jogo

Esqueleto visual da barra de legendas na base da tela: máximo **2 linhas**, caixa de frase mista, fundo sólido configurável (cor + opacidade 0–100%), direção/emissor quando aplicável — para todo evento sonoro do GDD (§13.4: cada evento de Desafio de Ilha tem som diegético **e** legenda) e das legendas-modelo da síntese §5.2 (`[alavanca — 1 de 3]`, `[sincronia — 2 participantes]`, `[gás lacrimogêneo — tossindo]`, `[estalo — habilidade interrompida]`, `[a multidão silencia por 2 s]`, `[máquinas param]`). Este ID entrega o **recipiente**; o catálogo de textos é do bloco de áudio (140–157). Sem o esqueleto, cada legenda futura inventa caixa e posição. Fallback greybox: faixa `BackgroundColor` do 013 com texto Noto.

## 2. Direção (visual/sonora/de conteúdo)

- Caixa na base, centrada, largura máxima de 40 caracteres por linha (XAG 104 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-104-subtitles-captions ); texto em caixa de frase (nunca caixa-alta corrida — XAG 104 **[EV]** — mesma URL).
- Pilha de até 2 eventos simultâneos (o mais novo embaixo); evento substituído some sem deslizar pela tela; direção por seta-imagem do 021 ou descritor entre parênteses (`(no rádio)`) quando fora da tela.
- LOCKS: a barra nunca cobre slots (014), painel de recursos (017), canalização (016) nem o anel (015) — a 200% ela empilha a partir da base e o layout-mestre (013) encolhe o mundo útil, não a legenda.
- EXCLUDES: legenda com cor de emissor como único canal (nome sempre presente na 1ª fala do emissor — XAG 104 **[EV]** — mesma URL); rolagem horizontal de texto; mais de 2 linhas (3 só em exceção documentada pela XAG).

## 3. Entregáveis (lista fechada)

1. Caixa de legenda (painel 013 variante inferior) com quebra manual de linha especificada (≤40 caracteres/linha, ≤2 linhas).
2. Slot de emissor-direção: prefixo nomeado (`[nome]`), seta-imagem (021) ou descritor — 3 formas de prefixo como peças do esqueleto.
3. Fundo configurável: 3 predefinições (opaco escuro, 60%, transparente com contorno) — a cor/opacidade fina são configuração do briefing 207+ (telas), aqui entregam-se as prefigurações da caixa.
4. Fila: exibição simultânea (máx. 2), substituição (o novo substitui o mais antigo do mesmo sistema), expiração por tempo do evento (sem timer inventado aqui — o tempo vem do produtor da legenda).
5. Amostras com as 6 legendas-modelo da síntese §5.2 renderizadas nos limites (40 caracteres, 2 linhas) em pt-BR e DE simulado (texto-alvo mais longo).

### Estados / foco / alvos

| Estado | Comportamento |
|---|---|
| Vazia | invisível (não reserva altura) |
| 1 evento | 1 linha, caixa ajustada à largura do texto |
| 2 eventos | 2 linhas empilhadas, mais novo embaixo |
| Sobrecarga (>2) | consolida: mantém o mais grave (falha/gás) e descarta o ambiental mais antigo — regra registrada, não empilha 3 |

Foco: **nunca focável**, nunca rouba foco. Alvo configurável em telas (207+): tamanho do texto (XAG 104: ≥200% do mínimo **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-104-subtitles-captions ).

## 4. Especificações técnicas

- Layout: contêiner ancorado na base (`bevy_ui` 0.20.1 Flexbox) **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/ ; texto Noto 010 — com o toggle Atkinson do 012 quando ativo (a troca de fonte preserva tamanhos/escala).
- Limites normativos incorporados **[EV]**: ≤40 caracteres/linha; ≤2 linhas (3 excepcional); escala ≥200% do mínimo do XAG 101; fundo sólido configurável com opacidade 0–100%; caixa mista; pelo menos uma opção sem serifa — XAG 104 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-104-subtitles-captions ; pisos de tamanho do XAG 101 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display (PT-BR **[EV]** — https://docs.xbox.com/pt-BR/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display ; DE **[EV]** — https://learn.microsoft.com/de-de/xbox/accessibility/xbox-accessibility-guidelines/101 ).
- Contraste texto×fundo da caixa ≥4,5:1 nas 3 prefigurações (WCAG 1.4.3 **[EV]** — https://www.w3.org/TR/WCAG22/ ; XAG 102 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-102-contrast ).
- O esqueleto não gera texto: recebe cadeias prontas do produtor (áudio/eventos do sim via espelho local por evento, sem polling).

## 5. Caminho de produção

1. Montar a caixa sobre o token 013 com quebra manual nas amostras-modelo; provar 200% sem cobrir 014–017.
2. Implementar a fila (máx. 2 + regra de consolidação) como comportamento do componente — código do cliente consome as formas daqui.
3. Greybox: faixa fixa do 013 com as 6 frases-modelo alternando, até a fila existir.
4. Entregar ao bloco 140–157 a lista fechada de gatilhos (`[alavanca — N de 3]` etc.) como contrato de texto.

## 6. Licença e proveniência (ação obrigatória)

- Esqueleto/setas: originais deste ID + seta do 021 (licença de lá); fontes OFL dos briefings 010/012 referenciadas.
- Manifesto: 1 linha por peça (caixa, 3 prefixos, 3 prefigurações contam como parâmetros, não arquivos novos).

## 7. Acessibilidade e localização

- É o artefato central de acessibilidade auditiva do GDD §12.4: com todo o áudio desligado, nenhum Desafio de Ilha perde informação **[EV local]**.
- Emissor nomeado na troca de falante e após pausa longa; cor de emissor só como reforço (XAG 104 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-104-subtitles-captions ).
- pt-BR primário; DE como prova de estouro (≤40×2 com tradução simulada mais longa); quebras manuais editoriais, nunca quebra automática no meio da frase-modelo.
- Pré-visualização da configuração (tamanho/fundo) em contexto realista é exigência da XAG 104 **[EV]** — mesma URL — especificada para as telas 207+; este esqueleto entrega a caixa que a prévia usa.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 6 legendas-modelo renderizadas cabendo em ≤40×2 em pt-BR; versão DE simulada sem corte.
- [ ] Com áudio desligado, alavanca/sincronia/gás/interrupção são compreensíveis só pela barra (teste roteirizado).
- [ ] A 200% e nas 3 prefigurações, nenhum elemento de 014–017 coberto (capturas nas 3 resoluções).
- [ ] Sobrecarga de 3 eventos simultâneos consolida pela regra (gás/falha vence ambiental) — sequência gravada.
- [ ] Contrastes das 3 prefigurações medidos ≥4,5:1.

## 9. Riscos, alternativas e pendências [NV]

- Risco: produtor de legendas (áudio) inundar a fila em combate — mitigação: consolidação do §3 + teto de 2; catálogo final é dos briefings 140–157.
- **[NV]** Texto DE real das legendas (tradução) — fora do escopo: este ID prova o recipiente com texto-alvo alongado.
- Alternativa recusada: legenda como texto de log lateral rolante — some da atenção e viola o limite espacial da XAG 104.
