# 244 — itch.io: assets da página do projeto

| Campo | Valor |
|---|---|
| ID / arquivo | 244__itch-pagina-assets |
| Asset (pt-BR) | Capa, screenshots e embed de trailer da página itch.io |
| Categoria | distribuição |
| Onda de criação | bloco 240–254 (§10 da síntese) |
| Prioridade | P1 |
| Depende de | 002 (logo), 183 (key art), 220 (capturas), 240 (masters) |
| Bloqueia | 254 (publicação itch) |
| Impacto no jogador | identidade/legibilidade de gameplay na vitrine pública fora do Steam |
| Esforço estimado | S — 1 capa + seleção de screenshots já rotulados em 240 |
| Estado no repo hoje | ausente |

## 1. Objetivo e papel no jogo

Vitrine pública gratuita (build/porta de entrada do FOSS): capa em listings, galeria
de screenshots e trailer embutido. Não substitui Steam; é o canal aberto do projeto.

## 2. Direção (visual/sonora/de conteúdo)

- **LOCKS:** mesma key art de 183 e logo de 002 (240); screenshots = gameplay real de 220.
- **EXCLUDES:** screenshots com UI de debug/hash; texto em IA; concept art no lugar de screenshot; capa sem nome legível.

## 3. Entregáveis (lista fechada)

1. `itch-cover-630x500.png` — capa (315:250; entregar 630×500, o dobro do mínimo).
2. `itch-screenshots/shot-01..05.png` — 3 a 5 screenshots (recomendado oficial) com legenda em `rotulos.json`.
3. `itch-trailer-embed.md` — URL do trailer hospedado (mestre = 247/Steam) + instrução de embed e poster (frame sem texto, de 220/240).

## 4. Especificações técnicas

| Item | Especificação | Fonte |
|---|---|---|
| Capa | proporção 315:250; mínimo 315×250; recomendado 630×500 | [EV] https://itch.io/docs/creators/getting-started |
| Screenshots | qualquer tamanho; recomendado subir 3–5 | [EV] mesma URL |
| Trailer | embed por URL externa (YouTube/Vimeo) — mestre único em 247 | alvo do projeto (§10); suporte exato por provedor na página em 12/12/2026 = [NV] revalidar no painel |
| Banner de perfil/página | dimensão não publicada na doc de creators | [NV] — revalidar no painel, não copiar de blog (§10/§13.10 da síntese) |
| Avatar da conta | dimensão | [NV] painel |

## 5. Caminho de produção

1. Capa: composição Krita de 183+002 no template 315:250 (entrega 630×500).
2. Screenshots: cópia rotulada de 240/220 (sem novo corte que viole gameplay real).
3. Trailer: publicar mestre em 247 primeiro; colar embed; poster = frame de 220 com logo de 002 em overlay vetorial.

## 6. Licença e proveniência (ação obrigatória)

Manifesto §11; cessão FOSS de 183; captura própria do cliente. Snapshot datado de
https://itch.io/docs/creators/getting-started em `docs/evidencias/` na publicação.

## 7. Acessibilidade e localização

- Legendas dos screenshots em PT (e EN no `rotulos.json` de 240).
- Capa: nome do jogo em lettering de 002 (glifo Ê), não texto rasterizado por IA.
- Trailer embutido com legendas: regra no briefing mestre do trailer (220–239); aqui só conferir embed.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Capa exatamente 630×500 (ou múltiplo inteiro de 315:250 ≥ mínimo).
- [ ] 3–5 screenshots gameplay real, sem debug.
- [ ] Embed toca e poster sem texto embutido.
- [ ] Preview da página em desktop+mobile conferido (print em `docs/evidencias/`).

## 9. Riscos, alternativas e pendências [NV]

- Banner/avatar itch: [NV] painel (doc não publica).
- Regras de embed mudam por provedor: revalidar no dia.
- Sem trailer mestre (247), publicar só capa+screenshots e marcar página incompleta.
