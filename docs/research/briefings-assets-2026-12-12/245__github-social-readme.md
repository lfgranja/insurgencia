# 245 — GitHub: social preview, avatar e hero do README

| Campo | Valor |
|---|---|
| ID / arquivo | 245__github-social-readme |
| Asset (pt-BR) | Social preview do repo, avatar da org/conta e imagem hero do README |
| Categoria | distribuição |
| Onda de criação | bloco 240–254 (§10 da síntese) |
| Prioridade | P1 |
| Depende de | 002 (logo), 183 (key art), 188 (masters sociais), 240 (masters) |
| Bloqueia | 253 (badges visuais no README), 254 |
| Impacto no jogador | identidade (cartão de compartilhamento + primeira dobra do repo) |
| Esforço estimado | S — derivados diretos de 240 |
| Estado no repo hoje | ausente (repo sem social preview configurado) |

## 1. Objetivo e papel no jogo

O repo FOSS é a casa pública do projeto: preview aparece em todo link compartilhado;
hero do README é a primeira imagem de quem chega. Sem eles, link colado vira card vazio
e o README abre em texto seco.

## 2. Direção (visual/sonora/de conteúdo)

- **LOCKS:** key art de 183 + logo de 002 com nome legível em miniatura (compartilhamento é visto pequeno).
- **EXCLUDES:** screenshot de terminal/debug como preview; texto miúdo (< leitura em 640×320); marca de terceiro/implícita (selo de plataforma não é endosso).

## 3. Entregáveis (lista fechada)

1. `github-social-preview-1280x640.png` — social preview (<1 MB).
2. `github-avatar-500x500.png` — avatar (símbolo de 240 recortado quadrado; dimensão oficial = [NV], alvo do projeto).
3. `github-readme-hero.png` — hero do README (≤10 MB, alvo §10; limite oficial do README = [NV] nesta doc) + variante WebM/GIF curto opcional de 220–239 com alt-text adjacente.

## 4. Especificações técnicas

| Item | Especificação | Fonte |
|---|---|---|
| Social preview | PNG/JPG/GIF <1 MB; mínimo recomendado 640×320; melhor exibição 1280×640; só de repo público | [EV] https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/customizing-your-repositorys-social-media-preview |
| Avatar | painel não publica px na doc consultada | [NV] — entregar 500×500 (alvo §10) e revalidar no painel |
| Hero README | sem limite publicado nessa doc | [NV] — teto do projeto ≤10 MB (§10/síntese §9 GIF/WebM docs) |

## 5. Caminho de produção

1. Preview: composição 1280×640 (Krita) de 183+002; exportar reduzido e conferir <1 MB.
2. Avatar: símbolo 240 em quadrado com fundo sólido testado a 32 px.
3. Hero: frame/key art + logo; se animado, fonte = captura de 220–239 (nunca IA).

## 6. Licença e proveniência (ação obrigatória)

Manifesto §11; cessão FOSS de 183; autoria 002. Snapshot datado da doc GitHub acima em
`docs/evidencias/` (12/12/2026: PNG/JPG/GIF <1 MB, 1280×640 best).

## 7. Acessibilidade e localização

- Alt-text adjacente ao hero no README (Markdown `![alt](...)`), descrevendo conteúdo não-textual.
- Nome do jogo legível sem depender de cor; preview com versão mono se fundo claro for cortado em tema escuro — testar nos dois temas do GitHub.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Preview 1280×640, <1 MB, PNG/JPG/GIF; card renderiza em URL de teste (debug de sharing).
- [ ] Avatar legível a 32 px; hero ≤10 MB com alt-text.
- [ ] Nenhum texto essencial só na imagem (README mantém texto equivalente).

## 9. Riscos, alternativas e pendências [NV]

- Dimensões oficiais de avatar do GitHub: [NV] (doc consultada não publica px).
- Cache de preview antigo: trocar nome/URL do arquivo ao atualizar (prática geral de OG, ver 252).
- Tema claro/escuro do GitHub corta fundos: manter logo em versão com contraste nos dois.
