# 251 — Materiais de ligas e servidores (cartaz, certificado, one-pager, resultados)

| Campo | Valor |
|---|---|
| ID / arquivo | 251__materiais-ligas-servidores |
| Asset (pt-BR) | Cartaz de torneio, certificado, one-pager de servidor e template de resultado |
| Categoria | distribuição |
| Onda de criação | bloco 240–254 (§10 da síntese) |
| Prioridade | P2 (P1 com primeira liga/servidor público) |
| Depende de | 002 (logo), 183 (key art), 240 (masters), 243 (override/evento Steam), 246/249 (canais) |
| Bloqueia | 254 |
| Impacto no jogador | identidade/imersão (eventos competitivos da comunidade) |
| Esforço estimado | M — 4 peças reutilizáveis com dados variáveis por edição |
| Estado no repo hoje | ausente |

## 1. Objetivo e papel no jogo

Kit repetível para torneios/ligas oficiais e servidores parceiros: cartaz anuncia,
certificado premia, one-pager explica o servidor, template de resultado fecha a edição
com os mesmos fatos. Sem rede/lobby implementados (síntese §0/AGENTS: não há
matchmaking real), materiais são de evento/comunidade, não de feature de jogo.

## 2. Direção (visual/sonora/de conteúdo)

- **LOCKS:** logo de 002 + key art de 183; campos variáveis (data, servidor, colocação)
  sempre como texto vivo, nunca pixelado por IA.
- **EXCLUDES:** publicar data/preço de premiação sem decisão [NV]; imagem de jogador
  real sem cessão; texto de IA; layout que impeça trocar PT/EN.

## 3. Entregáveis (lista fechada)

1. `ligas/cartaz-torneio.svg` (mestre A4 retrato) + `cartaz-torneio-A4.pdf` + `cartaz-torneio-2480.png` (300 dpi) — campos: nome, data [NV], formato, canal.
2. `ligas/certificado.svg` + `certificado-A4.pdf` — campos: jogador, colocação, edição, assinatura/config. (sem nome de pessoa até haver responsável).
3. `ligas/one-pager-servidor.pdf` + `.png` — 1 pág. PT (o que é, como entrar [NV até rede existir], regras de conduta, créditos) + versão EN.
4. `ligas/post-resultado-template.md` + imagem-modelo 1920×1080 (de 240) com vitória = Autogestão (nunca destruição de base inimiga).

## 4. Especificações técnicas

| Item | Especificação | Fonte |
|---|---|---|
| Cartaz/certificado | mestre SVG; PDF p/ impressão A4 (≈2480×3508 @300 dpi) | projeto (§10); A4/mm é padrão aberto, sem plataforma |
| One-pager | PDF + PNG 1 pág. | projeto (§10) |
| Post de resultado | imagem 1920×1080 (alvo do projeto) | projeto; canais em 246/249/243 |
| Dimensões por canal | ver canal correspondente | 243 [EV] Steam events/overrides; demais [NV] painel |

## 5. Caminho de produção

1. Montar em Inkscape (texto vivo `<text>`) sobre 183+002; exportar PDF/PNG.
2. Campos variáveis em dicionário editável (`ligas/dados-edicao.json` placeholder [NV] valores).
3. Imprimir-testar 1 cartaz (CMYK não é gating: RGB de referência + nota de gráfica).
4. Post: Markdown com texto completo + imagem; publicar via 246/249.

## 6. Licença e proveniência (ação obrigatória)

Manifesto §11; cessão FOSS de 183; certificados com nome de jogador só com
consentimento registrado. Snapshot das regras de canal usados (243/246/249).

## 7. Acessibilidade e localização

- Cartaz com QR/link curto não é única via: URL/ texto legível emoldurado.
- Contraste texto×fundo ≥4,5:1 (impresso e tela); fontes OFL (síntese §7.1).
- One-pager PT + EN; glossário MOBA na 1ª ocorrência.

## 8. QA — critérios de aceitação (checáveis)

- [ ] SVG abre com texto editável; PDF 1 pág. A4; PNG 300 dpi sem interpolação grosseira.
- [ ] Nenhum campo [NV] (data/prêmio/URL de servidor) preenchido com valor inventado.
- [ ] Post de resultado diz "Autogestão na Ilha Central" (nunca "base destruída").
- [ ] Teste de impressão/PDF em escala real conferido.

## 9. Riscos, alternativas e pendências [NV]

- Rede/servidor público ainda não existe no produto: one-pager "como entrar" = [NV].
- Datasheet de premiação/datas: [NV] decisão do projeto.
- Sem liga marcada: kit pronto, nada publicado.
