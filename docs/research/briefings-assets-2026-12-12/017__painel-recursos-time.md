# 017 — Painel de recursos do time

> Briefing de asset (Insurgência, 2026-12-12). Base: síntese §7.3 e GDD §12.3. **[EV]** com URL; **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 017__painel-recursos-time |
| Asset (pt-BR) | Painel de recursos: Ouro, Materiais, Suprimentos (reserva do time) |
| Categoria | ui (componente HUD) |
| Onda de criação | bloco 010–024 |
| Prioridade | P0 |
| Depende de (IDs) | 010, 012 (Mono tabular), 013 (tokens), 020 (ícones de recurso), 024 (cores) |
| Bloqueia (IDs) | — (componente terminal; Oficina/loja 207+ consome) |
| Impacto no jogador | legibilidade de gameplay (a economia material sempre visível — Pilar Materialismo) |
| Esforço estimado | S — 3 linhas ícone+número sobre token 013; flutuadores são o único movimento |
| Estado no repo hoje | parcial procedural — suprimentos/materiais aparecem como texto corrido na HUD única **[EV local]** |

## 1. Objetivo e papel no jogo

Três linhas fixas no canto inferior esquerdo — ícone, rótulo, número tabular — da **reserva do time** (não do personagem): Ouro, Materiais, Suprimentos (GDD §12.3 **[EV local]**). Atualiza em até 0,5 s após cada abate/coleta **[HIPÓTESE]** do GDD, mostra flutuadores `+N/−N` no ponto de coleta e pisca o número em âmbar por 0,5 s ao gastar. Ocupa no máximo 15% da largura e **nunca** cobre o anel de sincronia (015). Sem este componente, a economia — a base de toda construção do Artesão e de toda coleta do Camponês — é um log de texto ilegível disputando espaço com o debug. Fallback greybox: as 3 linhas em texto Noto (010) sem ícones Mono.

## 2. Direção (visual/sonora/de conteúdo)

- Painel vertical do 013 no canto inferior esquerdo; cada linha = ícone 020 (128 px) + rótulo Noto 600 + número Mono 700 (012) alinhado à direita dentro da linha (tabular: `0/9/99/100` não deslocam o rótulo).
- Título discreto "Reserva do time" no topo do painel (Noto 600, ≤1 linha) — deixa claro que o número é coletivo, não do jogador (Pilar Ação Coletiva).
- Gasto: número pisca em âmbar 0,5 s **e** um flutuador `−N` sobe da linha; ganho: flutuador `+N` sobe sem piscar. Forma (flutuador) acompanha a cor — nunca só cor.
- LOCKS: ordem fixa Ouro → Materiais → Suprimentos; largura do número reservada ao maior valor possível (sem pular); painel nunca sobrepõe 015/022.
- EXCLUDES: moeda de fantasia (Ouro é ficha de troca material, não moeda mágica — ícone é do 020); barra de progresso nos recursos (número é a informação); som embutido aqui (áudio é do bloco 140+, pareado por legenda do 022).

## 3. Entregáveis (lista fechada)

1. Painel (token 013) com título "Reserva do time" + 3 linhas (ícone+rótulo+número vivo).
2. Flutuador genérico `+N`/`−N` (texto vivo Mono + seta-imagem do 021; seta nunca como glifo de fonte).
3. Variante compacta (só ícone+número) para telas pequenas/200% — mesma ordem, título some.
4. Estado "custo não coberto" por linha (número riscado + cadeado pequeno do 020) usado pelos tooltips do 014.

### Estados / foco / alvos

| Estado | Leitura |
|---|---|
| Estável | ícone + rótulo + número Mono |
| Ganhou | flutuador `+N` sobe e some (≤0,9 s) |
| Gastou | número pisca 0,5 s + flutuador `−N` |
| Insuficiente (contexto) | número riscado + cadeado (só junto a tooltip/custo) |

Foco: painel **não focável** em partida (informativo puro); em telas de loja/Oficina (207+) as linhas viram custo focável lá, não aqui. Alvo: nenhum — área reservada ≤15% da largura (GDD), ≥ altura de 3 linhas × 44 lógicos.

## 4. Especificações técnicas

- Layout: contêiner ancorado canto inferior esquerdo (`bevy_ui` Flexbox, 0.20.1) **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/ ; referência 1920×1080 *expand* (013).
- Números: Noto Sans Mono 400/700 (012) via `bevy_text` **[EV]** — https://docs.rs/bevy_text/0.20.1/bevy_text/ ; largura de dígito constante é requisito do 012 §4.3 — se a auditoria reprovar a constância, o painel usa largura reservada ao maior dígito e registra a limitação.
- Ícones via `ImageNode` (128 px da família 020) **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/widget/struct.ImageNode.html .
- Atualização por evento (mudança de estoque do espelho local), nunca polling por quadro; flutuadores são entidades temporárias com vida ≤0,9 s, limitadas a 6 simultâneas (fila descarta as mais antigas).
- Valores: vêm do espelho local (reserva do time); divergência GDD×sim nos pontos de coleta (síntese §3.5) **não** afeta este componente — ele só exibe o número que o espelho publicar.

## 5. Caminho de produção

1. Montar as 3 linhas sobre o token 013 com ícones 020 provisórios (interinos conferidos ou originais).
2. Ligar aos eventos de estoque (ganho/gasto/insuficiência) e aos flutuadores com teto de 6.
3. Provar âncora: painel some/encolhe (variante compacta) antes de invadir a zona central do 015 a 200% de escala.
4. Greybox: 3 linhas de texto Mono sem ícones até o 020 final.

## 6. Licença e proveniência (ação obrigatória)

- Painel/flutuadores: originais sobre o 013 (cessão FOSS no manifesto).
- Ícones: licença do briefing 020 por glifo (interino Game-Icons.net CC BY 3.0 **[EV]** — https://game-icons.net/about.html , ou original) — crédito herdado por linha.
- Fontes Mono/OFL arquivadas no 012; referenciar, não duplicar.

## 7. Acessibilidade e localização

- Números sempre com rótulo (nunca só ícone) e nunca só cor: flutuador carrega `+`/`−` e o valor (XAG 103 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-103-additional-cues ; WCAG 1.4.1 **[EV]** — https://www.w3.org/TR/WCAG22/ ).
- Pisos do XAG 101 para rótulo e número (18/26 px, 200% **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display ); a 200% o painel usa a variante compacta em vez de cortar número.
- Contraste ≥4,5:1 sobre o painel (WCAG 1.4.3 **[EV]**); o piscar de gasto respeita reduzir-movimento (sem piscar: número apenas muda e o flutuador fica 1,2 s).
- Nomes dos recursos em pt-BR (`Ouro`, `Materiais`, `Suprimentos`) e DE na auditoria de glifos do 010/012.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 3 linhas em ordem fixa com ícone+rótulo+número; `0→9→99→100` sem deslocar layout (capturas sobrepostas).
- [ ] Flutuadores `+N/−N` em ganho e gasto; teto de 6 simultâneos em enxurrada de eventos.
- [ ] Painel ≤15% da largura a 1080p e nunca cobre o anel (015) nem legendas (022) a 100%/200%.
- [ ] Com filtro de daltonismo, ganho × gasto distinguíveis por `+`/`−` e direção do flutuador.
- [ ] Título "Reserva do time" visível na variante padrão (clareza coletivo × pessoal).

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** Largura constante de dígitos do Mono (auditoria do 012 §4.3) — fallback de largura reservada registrado no §4.
- **[HIPÓTESE]** Latência de 0,5 s do GDD §12.3 — é do espelho local; o componente indica recebimento, não inventa atraso.
- Risco: flutuadores virarem ruído em coleta contínua — teto e coalescência (somar ganhos do mesmo recurso em 0,5 s num só flutuador) são a mitigação especificada.
- Alternativa recusada: números no slot de habilidade (014) — mistura estoque do time com custo pessoal e estoura a fileira.
