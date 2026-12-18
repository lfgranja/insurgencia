# 008 — Conjunto favicon (ícone de favoritos do site)

> Briefing de asset do Insurgência — template `_TEMPLATE-briefing.md`, 12/12/2026.
> Base local: síntese `docs/research/2026-12-12-assets-insurgencia.md` §8.4
> ("favicon conjunto (ico 16/32/48, SVG any, touch 180, manifest 192/512)").
> Web ao vivo em 12/12/2026 em fontes primárias (Google Search Central, MDN
> EN/FR/PT-BR, Apple, web.dev): **[EV]** = visto na fonte (URL) · **[NV]** = não
> verificado. Nenhum tamanho abaixo é afirmado sem fonte oficial ao lado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 008__favicon-conjunto |
| Asset (pt-BR) | Conjunto favicon: `favicon.ico` multi-tamanho, `favicon.svg`, `apple-touch-icon` (180 e variantes), ícones `manifest` 192/512 (+maskable) |
| Categoria | 2d |
| Onda de criação | bloco 008–009 |
| Prioridade | P0 (site — síntese §8.4) |
| Depende de | 001__brief-direcao-de-arte · 002__logo-marca-lockups (exporta o símbolo e a variante pequena) |
| Bloqueia | Publicação do site/docs do projeto (faixa 240–254 — site/docs) |
| Impacto no jogador | identidade (reconhecimento na aba do navegador, nos marcadores (bookmarks) e nos resultados de busca) |
| Esforço estimado | S — exports determinísticos do mestre aprovado do 002 + bloco HTML de ligação; sem desenho novo |
| Estado no repo hoje | ausente — nenhum `favicon*`, `apple-touch-icon*`, `manifest*.webmanifest` ou `.ico` (glob 12/12/2026, zero resultados) **[EV local]**; o único ícone na raiz é o `icon.svg` do Godot, que não é favicon do jogo (síntese §0.2) **[EV local]** |

## 1. Objetivo e papel no jogo

Favicon é o ícone que identifica o site na aba, no histórico, nos favoritos e —
se elegível — nos resultados de busca. Para o Insurgência, ele é a primeira
superfície pública da marca do 002: quem recebe o link do site do projeto (docs,
press kit, fórum da liga) reconhece o símbolo do arquipélago a 16 px.

O Google exige que ele seja representativo da marca do site para ajudar as pessoas
a identificar o site ao varrer os resultados **[EV](https://developers.google.com/search/docs/appearance/favicon-in-search)** —
ou seja, o favicon não é enfeite: é instrumento de identificação, e só vale um por
hostname (subdomínio) **[EV](https://developers.google.com/search/docs/appearance/favicon-in-search)**.

Se ausente: o navegador usa o ícone genérico da página (e, no iOS, pode usar uma
captura da tela ao "adicionar à tela inicial" — web.dev registra esse
comportamento para `apple-touch-icon` não fornecido **[EV](https://web.dev/learn/pwa/installation/)**).
Fallback aceitável de curto prazo: nenhum (aba sem marca) — por isso P0 no site.

## 2. Direção (visual/sonora/de conteúdo)

- **Mesma marca do 002, nada redesenhado aqui.** O favicon é export do símbolo,
  usando a **variante pequena** desenhada no 002 para os tamanhos ≤48 px.
  `[EV]` MDN: navegadores pedem automaticamente `/favicon.ico` na raiz e a Apple
  pede `/apple-touch-icon-[tamanho].png` / `/apple-touch-icon.png`; o `<link>`
  explícito protege contra mudanças dessas convenções
  **[EV](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link)**
  (mesma página em francês, verificada via busca MDN FR:
  https://developer.mozilla.org/fr/docs/Web/HTML/Reference/Elements/link).
- **Silhueta acima de cor:** a 16 px, o desenho precisa ler em 1 cor (ver 002 §8 —
  teste eliminatório). Fundos: o símbolo sobre fundo sólido opaco **ou**
  transparente conforme o mestre do 002; nunca foto nem textura atrás.
- **Touch icon (tela inicial iOS) é tela cheia, quadrado sem máscara aplicada por
  nós:** a Apple aplica a máscara de cantos arredondados do sistema; fornecer
  camadas quadradas sem máscara prévia, com conteúdo primário centrado
  **[EV](https://developer.apple.com/design/human-interface-guidelines/app-icons.md)**.
- **Maskable (ícones adaptativos de launcher):** manter o conteúdo dentro da
  zona segura — a documentação MDN (FR, tutorial CycleTracker) registra a zona
  segura como os 80% internos da imagem, e o membro `purpose` aceita `maskable`
  para declarar essa intenção **[EV via MDN FR:
  https://developer.mozilla.org/fr/docs/Web/Progressive_web_apps/Tutorials/CycleTracker/Manifest_file
  + MDN EN](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest/Reference/icons)**.

**LOCKS** — símbolo = 002 (variante pequena ≤48 px; mestre >48 px); quadrado 1:1;
nenhum texto dentro do ícone; nome do jogo nunca rasterizado no favicon.
**EXCLUDES** — a versão "cortada" do robô do Godot, letras soltas ("I" inicial),
bordas decorativas, fundo fotográfico, qualquer tamanho inventado fora das
fontes do §4.

## 3. Entregáveis (lista fechada)

Exports do mestre do 002 (nomes finais na raiz do site), cada um com fonte ao lado:

| # | Arquivo | Tamanho/conteúdo | Fonte do tamanho/formato |
|---|---|---|---|
| 1 | `favicon.ico` | ICO multi-imagem com entradas de **16, 32 e 48 px** | Composição do projeto a partir de: síntese §8.4 ("ico 16/32/48") **[EV da síntese]**; ICO pode guardar vários tamanhos em um arquivo e tem a melhor compatibilidade entre navegadores **[EV MDN](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link)**; 16 px é o tamanho clássico do favicon de aba **[EV MDN FR, glossário](https://developer.mozilla.org/fr/docs/Glossary/Favicon)** |
| 2 | `favicon.svg` | vetor, `sizes="any"` | `any` = escalável por ser vetor (`image/svg+xml`) **[EV MDN](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link)** |
| 3 | `favicon-48x48.png` | PNG 48×48 | Google recomenda favicon **maior que 48×48** para ficar bom em várias superfícies (mínimo 8×8) **[EV Google](https://developers.google.com/search/docs/appearance/favicon-in-search)** — este PNG é o piso de busca; ver pendência §9 sobre o formato |
| 4 | `apple-touch-icon.png` | PNG **180×180**, na raiz, sem atributo `sizes` | Convenção da Apple: arquivo na raiz do site, nome exato; o exemplo oficial de tamanhos inclui 180×180 **[EV Apple, arquivo](https://developer.apple.com/library/archive/documentation/AppleApplications/Reference/SafariWebContent/ConfiguringWebApplications/ConfiguringWebApplications.html)**; o sistema de design do Estado francês (FR) anota o mesmo 180×180 **[EV via busca: https://www.systeme-de-design.gouv.fr/version-courante/fr/fondamentaux/icone-de-favori — acesso direto retornou 403 em 12/12/2026, ver §9]** |
| 5 | `apple-touch-icon-167x167.png` | PNG 167×167 | Exemplo oficial Apple/MDN (iPad Pro Retina) **[EV](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link)** |
| 6 | `apple-touch-icon-152x152.png` | PNG 152×152 | Exemplo oficial Apple/MDN (iPad/iPad mini) **[EV](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link)** |
| 7 | `icon-192x192.png` | PNG 192×192, `purpose: any` | Critério de instalação Chrome/web.dev: o manifesto **precisa incluir ícones de 192 px e 512 px** **[EV web.dev](https://web.dev/articles/install-criteria/)** |
| 8 | `icon-512x512.png` | PNG 512×512, `purpose: any` | Idem 192 **[EV web.dev](https://web.dev/articles/install-criteria/)** |
| 9 | `icon-maskable-512x512.png` | PNG 512×512, `purpose: maskable`, conteúdo nos 80% internos | `purpose`/`maskable` definidos no MDN; zona segura 80% **[EV MDN EN + FR, ver §2]** |
| 10 | Bloco HTML de ligação (texto) | `<link rel="icon" …>` (ico + svg `any`), `<link rel="apple-touch-icon">` (180/167/152) e `<link rel="manifest" href="/site.webmanifest">` | Sintaxe dos exemplos oficiais **[EV MDN](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link)**; a implementação no site é da faixa 240–254 (este ID entrega o bloco, não o site) |

Notas de escopo (para não inflar a lista):
- `purpose: monochrome` existe no MDN **[EV](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest/Reference/icons)**,
  mas **não** entra nesta lista: seria um quarto desenho (silhueta sólida) que
  depende de decisão de tema do site — pendência §9, não esquecimento.
- Tamanhos de `apple-touch-icon` além de 180/167/152 (ex.: o 120×120 do exemplo
  MDN para iPhone 2x antigo) ficam fora: se um dia entrarem, a fonte é o mesmo
  exemplo MDN **[EV](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link)** — hoje a decisão é não entregar.

## 4. Especificações técnicas

- **Google Search (busca orgânica):** 1 favicon por hostname; home page e o
  arquivo do favicon precisam ser rastreáveis (sem bloqueio em `robots.txt`);
  quadrado 1:1, **mínimo 8×8 px**, recomendação oficial **>48×48 px**; URL estável
  (não trocar o caminho com frequência); formatos aceitos na página atual:
  BMP, GIF, ICO, PNG, JPEG, PPM, TIFF. **SVG não está na lista atual do Google**
  — o `favicon.svg` serve aos navegadores (MDN), mas a elegibilidade na Busca
  depende do ICO/PNG
  **[EV](https://developers.google.com/search/docs/appearance/favicon-in-search)**.
- **HTML/MDN:** `rel="icon"` (+ `sizes="any"` p/ vetor; lista `WxH` deve existir
  dentro do recurso); ICO guarda vários tamanhos num arquivo só; fornecer uma
  imagem grande (ex.: 192) e deixar o navegador reduzir é aceitável, mas arquivos
  por tamanho economizam banda e preservam detalhe
  **[EV](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link)**.
  A página em pt-BR do MDN existe, mas é tradução comunitária desatualizada
  frente ao EN (ver §9) — a norma seguida é a EN, com a FR como conferência
  **[EV](https://developer.mozilla.org/pt-BR/docs/Web/HTML/Reference/Elements/link)**.
- **Apple (Web Clips/"adicionar à tela inicial"):** `apple-touch-icon.png` na
  raiz do documento serve o site inteiro; sem ícone correspondente, o sistema
  usa o menor ícone maior que o recomendado ou o maior disponível; os exemplos
  oficiais usam 152, 180 e 167 **[EV](https://developer.apple.com/library/archive/documentation/AppleApplications/Reference/SafariWebContent/ConfiguringWebApplications/ConfiguringWebApplications.html)**
  (documento de arquivo de 2016 — ver ressalva §9).
- **PWA/manifesto (web.dev):** para o Chrome disparar a promoção de instalação,
  o manifesto precisa de `name`/`short_name`, **`icons` com 192 e 512**,
  `start_url` e `display` válido; no iOS/iPadOS **não há** prompt de instalação
  do navegador — o ícone vem do `apple-touch-icon`, e sem ele o sistema usa
  captura da tela **[EV](https://web.dev/articles/install-criteria/) +
  [EV](https://web.dev/learn/pwa/installation/)**.
- **Manifesto (MDN):** para PNG declarar tamanhos exatos; para SVG, `any`;
  `src` relativo resolve a partir do manifesto; `type` (MIME) melhora a escolha
  do navegador **[EV](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest/Reference/icons)**.
- **CSP (política de segurança de conteúdo):** o manifesto/ícones estão sujeitos
  ao `img-src` da página — servir os ícones do mesmo origem evita o problema
  **[EV](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link)**.
- **O que NÃO é especificação deste ID:** tamanhos de ícone de app nativo iOS/
  Android e de janela desktop — são do 009, com fontes próprias; tamanhos de
  loja (Steam etc.) são da faixa 240–254. Este ID não afirma nenhum deles.

## 5. Caminho de produção

1. Confirmar 002 aprovado (símbolo + variante pequena + família completa de tintas).
2. Exportar do SVG-mestre, por ferramenta de rasterização de vetor (Inkscape CLI
   ou equivalente) — gerar deterministicamente, sem redesenhar: 16/32/48 px para
   o ICO; 48 px PNG; 180/167/152 PNG opacos sobre o fundo aprovado do 002
   (Apple renderiza sobre a própria máscara — quadrado cheio, sem transparência
   decorativa nas bordas **[EV Apple HIG](https://developer.apple.com/design/human-interface-guidelines/app-icons.md)**);
   192/512 + máscara 512 do manifesto (conteúdo nos 80% internos).
3. Montar o `site.webmanifest` apenas com os campos deste escopo
   (`icons` 192/512/maskable com `src`, `sizes`, `type: image/png`) — o restante
   do manifesto (nome, `start_url`, `display`) é do site (240–254); este ID não
   cria PWA do cliente de jogo **[EV web.dev: manifesto é o que define a
   instalabilidade web](https://web.dev/learn/pwa/installation/)**.
4. Escrever o bloco HTML de ligação (§3, item 10) e entregá-lo como texto anexo
   ao briefing/manifesto; publicação na raiz do site é ato da faixa 240–254.
5. Registrar cada arquivo no manifesto do pipeline (003–007) com hash — export
   novo = hash novo + nota de edição (síntese §11).
Greybox provisório = símbolo do 002 exportado em 512 px servido sozinho nos
`<link>` (navegador reduz); final = conjunto fechado do §3.

## 6. Licença e proveniência (ação obrigatória)

- **Fonte única:** símbolo/mestre do 002 (obra original, repo sob MIT — ver 002 §6)
  **[EV local: `LICENSE`]**; nenhum ícone de terceiro é copiado neste ID.
- **Ferramenta:** Inkscape — arquivos produzidos pertencem ao criador; o programa
  é GPL e não reclama a obra de saída **[EV](https://inkscape.org/about/license/)**.
- **Manifesto (síntese §11):** cada export entra com `id, caminho, tipo, estado,
  licenca_spdx, fonte_url="original (export do SVG-mestre 002)", autor,
  data_aquisicao, sha256, bytes, restricoes, tecnico, verificacao`.
- **Nenhum crédito externo** é devido enquanto todos os itens forem exports do
  mestre próprio. Se um dia for usada uma peça de banco de ícones como
  intermediária, ela precisa de licença compatível registrada item a item —
  política da síntese §0.4 (aceitar CC0/BY/OFL; rejeitar SA/NC/ND) — e este ID
  **não** prevê esse caminho.

## 7. Acessibilidade e localização

- Ícone nunca é a única identificação: a página sempre traz o título/nome do site
  ao lado do favicon (aba e resultados) — o sistema de design FR registra a regra
  "o favicon acompanha sempre o título da página e o nome do site"
  **[EV via busca MDN/DS FR, ver §9]**. Nome exibido = `INSURGÊNCIA` com glifo Ê
  (fonte do site, faixa 010–024).
- Contraste da silhueta contra abas claras/escuras do navegador: testar o ICO em
  claro e escuro (§8); símbolo mono do 002 cobre o caso "navegador tinge o ícone".
- Sem texto dentro do ícone (já é lock do 002) — nada a localizar aqui; o
  `short_name` localizado do manifesto é decisão do site (240–254) **[NV]**.
- Ampliação 200% do navegador: o `favicon.svg` (`any`) e os PNGs 192/512 cobrem
  o zoom sem pixelação relevante — propriedade dos formatos, não promessa nova
  **[EV MDN](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link)**.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Os 9 arquivos do §3 existem, são quadrados (1:1) e conferem pixel a pixel
  com o mestre/variante-pequena do 002 (conferência visual sobreposto + hash no
  manifesto).
- [ ] `favicon.ico` contém as 3 entradas 16/32/48 (inspeção do contêiner ICO,
  não só do nome do arquivo).
- [ ] Página de teste local com o bloco HTML do §3: aba mostra o símbolo a 16 px
  reconhecível (mesmo critério de revisores do 002 §8), sem 404 no console;
  `apple-touch-icon.png` 180×180 responde 200 na raiz.
- [ ] Manifesto JSON válido com `icons` 192 + 512 (+512 maskable): validador de
  manifesto ou console do navegador sem erro de ícone; conteúdo do maskable
  dentro dos 80% centrais (medição).
- [ ] Teste claro/escuro: símbolo legível em aba clara e escura (capturas
  anexadas ao registro de QA do bloco 003–007).
- [ ] Nenhum arquivo referencia o robô do Godot; `icon.svg` legado não é servido
  como favicon em nenhuma página de teste.

## 9. Riscos, alternativas e pendências [NV]

1. **SVG fora da lista atual do Google [EV da página, risco real]:** a página
   vigente do Search Central lista BMP/GIF/ICO/PNG/JPEG/PPM/TIFF — quem servir
   **só** SVG pode ficar inelegível na Busca. Mitigação já no §3 (ICO+PNG 48).
   **[EV](https://developers.google.com/search/docs/appearance/favicon-in-search)**
2. **Guia Apple de Web Clips é arquivo de 2016 [NV atualidade]:** tamanhos
   152/167/180 vêm de documento arquivado; o HIG vigente (1024 px quadrado para
   apps) é de **app nativo**, não de Web Clip — não misturar os dois. Revalidar
   na publicação do site; se a Apple tiver página nova, trocar a fonte e manter
   o 180 como piso (o sistema usa o maior disponível quando falta o exato)
   **[EV](https://developer.apple.com/library/archive/documentation/AppleApplications/Reference/SafariWebContent/ConfiguringWebApplications/ConfiguringWebApplications.html)**.
3. **DS do Estado francês — acesso direto 403 [NV]:** a página de favicon do
   Système de Design de l'État foi vista via resultado de busca (conteúdo:
   apple-touch-icon 180 anotado, favicon.ico 32, favicon.svg, manifesto), mas o
   acesso direto retornou HTTP 403 em 12/12/2026. Uso aqui é só corroborativo;
   nenhuma decisão depende dela sozinha.
4. **MDN pt-BR desatualizada [EV]:** a tradução pt-BR da página `<link>` é
   comunitária e antiga frente à EN/FR (campos como `fetchpriority` ausentes).
   A norma deste ID é EN (conferida em FR); pt-BR serve só ao leitor.
5. **`purpose: monochrome` [NV decisão de tema]:** definido na especificação
   via MDN, mas entregar ou não depende do tema do site futuro — se entrar,
   é export adicional do mestre mono do 002, sem desenho novo.
6. **Destino no repo [NV]:** não há site neste repositório hoje (só `assets/fonts/`
   e o `icon.svg` legado — glob 12/12/2026) **[EV local]**; publicar na raiz do
   site é responsabilidade da faixa 240–254, que pode escolher outro caminho —
   o bloco HTML do §3 usa caminhos relativos à raiz por convenção dos exemplos
   oficiais.
7. **"favicon.ico na raiz é pedido automaticamente"** vale para `favicon.ico`,
   não para os demais nomes — daí o `<link>` explícito ser obrigatório no §3
   **[EV MDN](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/link)**.
