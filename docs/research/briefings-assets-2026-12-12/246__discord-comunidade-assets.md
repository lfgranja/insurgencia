# 246 — Discord: ícone, banner e imagem de convite do servidor-comunidade

| Campo | Valor |
|---|---|
| ID / arquivo | 246__discord-comunidade-assets |
| Asset (pt-BR) | Ícone do servidor, banner (boost), imagem de convite/onboarding |
| Categoria | distribuição |
| Onda de criação | bloco 240–254 (§10 da síntese) |
| Prioridade | P2 (P1 só com servidor aberto ao público) |
| Depende de | 002 (logo), 183 (key art), 240 (masters) |
| Bloqueia | 251 (materiais de ligas anunciados no servidor), 254 |
| Impacto no jogador | identidade/imersão (casa da comunidade) |
| Esforço estimado | S — derivados de 240; condicionado à abertura do servidor |
| Estado no repo hoje | ausente; servidor = [NV] |

## 1. Objetivo e papel no jogo

Identidade visual do servidor de comunidade (devlog, ligas, suporte). Sem servidor
público, este briefing fica pronto-para-publicar, não publicado.

## 2. Direção (visual/sonora/de conteúdo)

- **LOCKS:** símbolo de 002 no ícone (legível a 32 px); banner com key art de 183 sem texto essencial nos 48 px superiores.
- **EXCLUDES:** texto miúdo no banner (recortado pela UI); emoji como marca (símbolo é imagem própria, §7.1 da síntese); GIF piscante (acessibilidade de movimento).

## 3. Entregáveis (lista fechada)

1. `discord-icon-512x512.png` — ícone do servidor (alvo do projeto; px oficial [NV]).
2. `discord-banner-1920x1080.png` — banner 16:9 (≥960×540 oficial; topo 48 px simples).
3. `discord-invite-1920x1080.png` — imagem de convite/onboarding do Server Profile (alvo §10; px [NV] painel).

## 4. Especificações técnicas

| Item | Especificação | Fonte |
|---|---|---|
| Banner do servidor | imagem ou GIF ≥960×540, 16:9; 1920×1080 aceito com resize automático; manter topo 48 px simples/livre de ruído (título sobrepõe) | [EV] https://support.discord.com/hc/en-us/articles/360028716472-Server-Banners |
| Ícone | corpo do artigo Server Profile não publica px na verificação | [NV] painel — alvo 512×512 (§10) |
| Server Profile (convite) | artigo oficial existe; dimensões de ícone/imagem não publicadas no corpo lido | [NV] https://support.discord.com/hc/en-us/articles/30715364399511-Server-Profile |
| Banner exige boost? | gating por nível não confirmado na doc lida | [NV] painel |

## 5. Caminho de produção

1. Ícone: símbolo de 240 centrado em fundo sólido, teste 32 px.
2. Banner: recorte 16:9 de 183 com respiro no topo (48 px oficiais livres).
3. Convite: composição 1920×1080 de 183+002 (texto vetorial, não IA).

## 6. Licença e proveniência (ação obrigatória)

Manifesto §11; cessão FOSS de 183. Snapshot datado dos dois artigos oficiais em
`docs/evidencias/`.

## 7. Acessibilidade e localização

- Ícone distintivo por forma (não só cor); banner sem informação só-visual essencial (texto duplicado no canal de anúncios).
- PT-BR no servidor; termos MOBA/chat glossados na 1ª ocorrência nos textos afixados.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Banner ≥960×540 16:9, topo 48 px limpo; título do servidor não cobre conteúdo crítico.
- [ ] Ícone legível a 32 px; convite confere no preview mobile.
- [ ] Nenhum asset anime/estático com flash (respeitar reduzir-movimento na escolha do GIF, se houver).

## 9. Riscos, alternativas e pendências [NV]

- Ícone/convite/boost: [NV] painel Discord (doc não publica px/gating confirmados).
- Sem servidor público: manter pacote em `docs/masters/`, não abrir servidor por abrir.
- Corte por nível de boost pode mudar: revalidar na abertura.
