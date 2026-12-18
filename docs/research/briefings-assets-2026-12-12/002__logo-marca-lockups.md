# 002 — Logo e marca (símbolo geométrico + lockups)

> Briefing de asset do Insurgência — template `_TEMPLATE-briefing.md`, 12/12/2026.
> Base local: síntese `docs/research/2026-12-12-assets-insurgencia.md` §§0, 8 (em
> especial §8.4) e GDD §§5, 13. Web verificada ao vivo em 12/12/2026: **[EV]** =
> visto na fonte (URL citada) · **[NV]** = não verificado (nunca usar como fato).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 002__logo-marca-lockups |
| Asset (pt-BR) | Marca vetorial do jogo — símbolo geométrico + composições símbolo/nome ("lockup" = composição travada de símbolo+nome) |
| Categoria | fundação |
| Onda de criação | bloco 001–002 |
| Prioridade | P0 |
| Depende de | 001__brief-direcao-de-arte |
| Bloqueia | 008__favicon-conjunto · 009__icone-app-janela (exports do mestre) · masters de distribuição (faixa 240–254) |
| Impacto no jogador | identidade (primeiro reconhecimento do jogo em site, janela, loja e resultados de busca) |
| Esforço estimado | L — três direções vetoriais completas com teste a 16 px/monocromático, escolha registrada e família de lockups exportada |
| Estado no repo hoje | ausente/legado — `icon.svg` da raiz é o ícone-padrão do **Godot** (robô, 128×128), não é logo do jogo; deve ser aposentado (síntese §0.2) **[EV local: leitura de `icon.svg` em 12/12/2026]**; nenhum outro arquivo de marca no repo (glob `assets/**` = só fontes) **[EV local]** |

## 1. Objetivo e papel no jogo

A marca é a assinatura reconhecível do Insurgência fora e dentro do cliente: ícone
de janela, favicon do site (ícone de favoritos exibido na aba e nos resultados de
busca), press kit e loja. O conteúdo jogável não depende dela (o jogo roda sem
logo), mas a **identidade pública** depende: hoje qualquer pessoa que abra a raiz
do repo vê o robô do Godot e conclui que é um projeto-modelo daquela engine.

O símbolo deve contar, em geometria mínima, a tese do GDD §5–§6: **três rotas de
ilhas convergindo para a Ilha Central onde se estabelece a autogestão** — tomada
coletiva (grupos, §13.5), não herói solitário. Se a marca estiver ausente, o
fallback é o ícone padrão do sistema/da janela (sem identidade) e, no site, o
ícone genérico do navegador.

## 2. Direção (visual/sonora/de conteúdo)

### 2.1 Candidatas geométricas (desenhar as três; escolher por teste, não por gosto)

Todas nascem de primitivas retas/circulares nomeáveis em coordenadas, sem
ilustração, sem texto dentro do símbolo, sem gradiente obrigatório.

**Candidata A — "Arquipélago convergente" (recomendada para abrir a rodada).**
Três formas preenchidas irregulares-poligonais (as três rotas/arquipélagos) dispostas
em triângulo, ligadas por três barras grossas ("pontes") a um elemento central
pequeno — círculo ou losango (o losango ecoa a Ilha Central do protótipo,
`crates/cliente/src/lib.rs:155`) **[EV local]**. Leitura: rotas distintas que só
fazem sentido convergindo. Risco: em 16 px as pontes finas somem — a variante
pequena (§2.3) engrossa pontes e reduz as ilhas a manchas.
Sintaxe da síntese §8.4: "3 ilhas+pontes→centro; testar 16 px/mono" **[EV da síntese]**.

**Candidata B — "Losango central + 3 barras radiais".**
Um losango central sólido e três barras curtas radiais (N/O/L ou 120° entre si),
evocando a entrada sincronizada de três aliados (§8.3 do GDD, via síntese §3.4) e a
Ilha Central com seus 3 Nós (produção/comunicação/segurança — síntese §1.5).
Máxima legibilidade a 16 px e perfeita em monocromático, porque são só 4 formas.
Risco: abstração genérica (pode ler como "estrela/bússola"); mitigação = proporção
do losango e cor dos tokens do 001, nunca clipart.

**Candidata C — "Ponte sobre o vão".**
Um tabuleiro horizontal sustentado por três pilares sobre espaço negativo ondulado
(água do Delta), com um marco central curto sobre o tabuleiro. Leitura:
infraestrutura construída coletivamente (ponte construível é mecânica-assinatura,
síntese §3.1). Risco: pilares se fundem em tamanhos pequenos e o conjunto pode ler
como "arquitetura/logotipo de construtora"; por isso é candidata de contraste, não
favorita.

**Critério de escolha (registrar a decisão no arquivo do mestre):**
1. Legível a 16×16 px (ver §8) — critério eliminatório.
2. Funciona em 1 cor (preto sobre transparente e branco sobre escuro) sem redesenho
   de composição — só troca de tinta.
3. Distinguível do robô do Godot e de símbolos de "ilha palmeira"/"ponte turística"
   de banco de ícones (teste de confusão, §8).
4. Geometria reproduzível à mão no Inkscape com nós contáveis (sem malha fina).

### 2.2 Lockups ("lockup" = composição símbolo+nome travada)

- **Símbolo isolado** — uso em favicon (008), ícone de app/janela (009), avatar.
- **Horizontal** — símbolo à esquerda + `INSURGÊNCIA` em caixa-alta, uma linha.
- **Empilhado** — símbolo acima, nome abaixo, centrado (capa de press kit, splash).
- Cada lockup em **4 tintas**: cor sobre claro · cor sobre grafite/escuro (reverso
  cromático) · monocromático preto · monocromático branco. Nome sempre como
  **texto tipográfico real** (fonte do bloco 010–024 convertida em contornos no
  arquivo-mestre, para o lockup não depender de fonte instalada) — nunca letras
  desenhadas em raster nem geradas por IA.
- Espaçamento mínimo (área livre) = altura do elemento central do símbolo em cada
  lado; tamanho mínimo do lockup horizontal = altura do nome ≥ 24 px na tela —
  **regra de projeto deste briefing [proposta]**, não especificação de plataforma.

### 2.3 Variante de tamanho pequeno (obrigatória)

O mesmo desenho encolhido não serve: desenhar uma **variante reduzida** do símbolo
escolhido (barras/pontes mais grossas, ilhas simplificadas a manchas, centro
maior) validada a 16 px; acima de 48 px usa-se o mestre completo. A variante
pequena é parte do entregável, não um corte automático.

### 2.4 LOCKS e EXCLUDES

**LOCKS**
1. **Logo NUNCA por IA.** Símbolo final é vetor desenhado à mão (Inkscape, SVG
   mestre). A síntese §8 trava "texto nunca em modelo de imagem; logo nunca por
   IA"; a skill `image` registra a mesma regra de produção (logos: geração por IA
   é inadequada — inconsistentes e não-vetoriais — desenhar ou encomendar).
   Proibido usar saída de gerador de imagem **inclusive como rascunho de forma**:
   a exploração é vetorial, com primitivas e nós.
2. Sem texto dentro do símbolo isolado (Apple HIG: texto em ícone só quando
   essencial — aqui nunca é, pois o nome acompanha em lockup)
   **[EV](https://developer.apple.com/design/human-interface-guidelines/app-icons.md)**.
3. Forma pensada primeiro em silhueta de 1 cor; cor entra depois pelos tokens do
   001 (papéis do GDD §13.3) — cor nunca é o único portador do desenho
   (WCAG SC 1.4.1) **[EV](https://www.w3.org/TR/WCAG22/)**.
4. Conteúdo primário centrado e sem detalhe fino nas bordas (máscara arredondada
   dos sistemas não pode truncar a marca) **[EV](https://developer.apple.com/design/human-interface-guidelines/app-icons.md)**.

**EXCLUDES**
- Punho erguido, estrela, foice-e-martelo como ornamento revolucionário genérico, mapa real,
  palmeira/coco de praia, coroa, escudo heráldico, robô/mascote (a falha atual do
  repo), e qualquer referência a artista vivo pelo nome.
- Degradê fotográfico, sombra "3D", brilho épico (recusa §13.1 do GDD / 001).
- Marca de terceiros (Godot, Bevy, Kenney) embutida ou derivada.

## 3. Entregáveis (lista fechada)

Mestre editável (fora do pacote distribuído, em `assets/` de autoria ou pasta de
originais do bloco 003–007 — **[NV caminho final até o pipeline do 003]**):

1. `marca-simbolo.svg` — símbolo escolhido, camadas nomeadas: `fundo` (vazia/
   transparente), `ilhas-ou-barras`, `pontes-ou-radiais`, `centro`, `variante-16px`.
2. `marca-simbolo-pequeno.svg` — variante reduzida (§2.3).
3. Rodada de candidatas (não distribuída): `candidata-a.svg`, `candidata-b.svg`,
   `candidata-c.svg` + folha de teste 16 px/mono (§8) com o veredito registrado.

Distribuíveis (exportados do mestre, dentro do pacote):

4. Símbolo cor: `marca-simbolo-cor.svg` + `marca-simbolo-cor.png` (2048×2048,
   quadrado, fundo transparente; tamanho de exportação da síntese §8.4 —
   é decisão de projeto, não exigência de plataforma).
5. Símbolo monocromático preto: `.svg` + `.png` 2048×2048.
6. Símbolo monocromático branco (reverso): `.svg` + `.png` 2048×2048.
7. Lockup horizontal cor / mono-preto / mono-branco: `.svg` + `.png` (largura
   2048 px, altura proporcional à arte — não quadrado forçado).
8. Lockup empilhado cor / mono-preto / mono-branco: `.svg` + `.png` (2048×2048).
9. Folha de marca (1 página, PDF+PNG dentro de `docs/`): símbolo + 3 lockups,
   área livre, tamanhos mínimos, proibições (não esticar, não girar, não recolorir
   fora dos tokens do 001, não usar sobre foto sem área de respiro).

Fora daqui: favicon (008) e ícone de app/janela (009) são **exports** deste mestre;
não redesenhar símbolo neles.

## 4. Especificações técnicas

- **Formato-mestre:** SVG (vetor) — única fonte de verdade geométrica. No runtime
  do jogo, SVG não é carregado (Bevy 0.20.1 pinada sem loader SVG — síntese §0.3);
  uso em runtime é via PNG exportado (009) ou em material de UI rasterizado
  (faixa 010–024). SVG é autoria: licenças e proveniência no manifesto.
- **Por que vetorial p/ marca:** Apple ao projetar ícones de app recomenda vetor
  porque "escala graciosamente e fica nítido em qualquer tamanho" e manda
  converter texto em contornos nas camadas
  **[EV](https://developer.apple.com/design/human-interface-guidelines/app-icons.md)**.
- **Simplicidade como especificação:** ícones simples são os mais fáceis de
  entender/reconhecer; detalhe fino se perde em tamanho pequeno; evitar linhas
  extremamente finas e cantos muito vivos
  **[EV](https://developer.apple.com/design/human-interface-guidelines/app-icons.md)**
  — traduzido em critério de QA no §8 (traço mínimo = 1/8 do menor lado a 16 px,
  regra de projeto deste briefing).
- **Contraste:** símbolo como informação gráfica essencial ≥3:1 contra o fundo
  (WCAG SC 1.4.11); texto-nome é logotipo (isento em SC 1.4.3), mas o símbolo não
  se esconde atrás da isenção quando funciona como ícone de interface
  **[EV](https://www.w3.org/TR/WCAG22/)**.
- **Software de autoria:** Inkscape (vetor). A página oficial de licenças do
  Inkscape afirma que arquivos salvos/exportados por ele pertencem ao criador e
  que o programa é GPL — ou seja, a ferramenta não reclama a obra produzida
  **[EV](https://inkscape.org/about/license/)**.

## 5. Caminho de produção

1. Confirmar o brief 001 aprovado (tokens/papéis de cor e locks §13.5).
2. Desenhar à mão, no Inkscape, as **três candidatas** (§2.1) como vetores com
   primitivas (retângulo, losango, círculo, polígonos de até 8 lados) — sem
   gerador de imagem em nenhuma etapa.
3. Teste eliminatório a 16 px + mono (§8): montar folha com as 3 candidatas em
   16/24/32/48 px, cor e 1-cor, claro/escuro; eliminar quem falhar.
4. Escolher 1 candidata; desenhar a variante de tamanho pequeno (§2.3).
5. Montar lockups com a fonte display aprovada (faixa 010–024; Anton/Oswald são
   candidatas da síntese com auditoria de glifos **[NV]** até lá) e converter o
   nome em contornos nos mestres SVG.
6. Exportar a família de tintas formatos do §3 (SVG + PNG 2048), registrar cada
   arquivo no manifesto (bloco 003–007) com hash.
7. Aposentar o legado: remover/substituir `icon.svg` (Godot) **somente** quando o
   símbolo novo existir e os exports 008/009 estiverem apontando para ele — a
   troca de arquivo é ato de implementação, fora deste briefing.
Greybox provisório = candidatas A/B/C em traço puro; final = mestre escolhido +
variante pequena + lockups aprovados.

## 6. Licença e proveniência (ação obrigatória)

- **Obra original, licença do repo:** MIT (© 2025 Luís Felipe Mesquita Granja,
  `LICENSE` na raiz) **[EV local]**. Colaborador/encomenda só entra com cessão
  escrita compatível com FOSS/forks (síntese §0.4) — marca é o ativo mais
  copiado do projeto; cessão verbal não basta.
- **Ferramenta ≠ obra:** arquivos feitos no Inkscape pertencem ao criador/ou
  autores originais em caso de derivação, com responsabilidade de licenciar e
  rastrear derivações (página oficial do Inkscape) **[EV](https://inkscape.org/about/license/)**
  — registrar no manifesto: ferramenta, versão, autor, data, hash do SVG.
- **Campos do manifesto (§11 da síntese):** `id, caminho, tipo, estado,
  licenca_spdx, fonte_url, autor, data_aquisicao, sha256, bytes, restricoes,
  tecnico, verificacao` — para a marca, `fonte_url` = "original (Inkscape)" e
  `data_aquisicao` = data da cessão/criação.
- **Fontes do nome-marca:** somente famílias OFL-1.1 vendorizadas com o texto da
  licença junto (síntese §§0.4/7.1) **[NV qual família até a faixa 010–024]**.
- Nenhum crédito de terceiro é devido pelo símbolo enquanto ele for 100%
  original; se qualquer forma derivar de banco de ícones, esse item sai ou vira
  CC-BY com crédito por arquivo — decisão registrada, nunca silenciosa.

## 7. Acessibilidade e localização

- Símbolo legível sem cor: as 4 tintas (§2.2) são entregáveis, não opcionais;
  nenhuma informação veiculada só por matiz (WCAG SC 1.4.1)
  **[EV](https://www.w3.org/TR/WCAG22/)**.
- Nome da marca usa `INSURGÊNCIA` com Ê — a fonte do lockup precisa do glifo
  (auditoria da faixa 010–024); versão sem acento é proibida nos lockups.
- Texto alternativo da marca em documentos/press kit: frase curta em pt-BR
  descrevendo o símbolo (alt text), nunca o nome sozinho — modelo nos IDs
  240–254.
- Nome traduzido não existe: lockups em outras línguas mantêm o nome-marca
  intacto e trocam apenas o texto de apoio (faixa 240–254 decide).

## 8. QA — critérios de aceitação (checáveis)

- [ ] **Teste 16 px:** folha impressa/em tela em tamanho real (16×16, 24×24,
  32×32, 48×48 px, sem zoom) das 3 candidatas; a escolhida mantém silhueta
  reconhecível a 16 px por ≥3 revisores que não desenharam a peça (registro na
  folha, com nome/data — critério de projeto deste briefing).
- [ ] **Teste mono:** símbolo em preto-sólido e branco-sólido preserva o mesmo
  número de massas (3 rotas/radiais + centro na A/B; tabuleiro+pilares na C)
  sem fusão que destrua a leitura.
- [ ] **Teste de confusão:** nenhum revisor identifica a peça como ícone do
  Godot, "ponte turística" ou símbolo de energia/brilho (registrar respostas).
- [ ] Traço mínimo e contraformas sobrevivem a 16 px (medição no SVG: nenhum
  traço < 1/8 do lado a 16 px na variante pequena).
- [ ] Arquivos do §3 conferem com o mestre (hash registrado; PNGs gerados do SVG
  final, nunca o inverso).
- [ ] Áreas livres/tamanhos mínimos da folha de marca respeitados em 1 aplicação
  real (ex.: capa de press kit da faixa 240–254) antes do encerramento.
- [ ] Nenhuma etapa de IA no histórico do arquivo (registro no manifesto:
  "desenho vetorial manual, Inkscape, sem geração por IA").

## 9. Riscos, alternativas e pendências [NV]

1. **Fonte do wordmark [NV]:** Anton × Oswald × outra — auditoria de glifos
   pt-BR e licença por família são da faixa 010–024; o 002 pode desenhar o
   lockup com fonte provisória OFL já vendorizada (Noto Sans 400, único peso
   presente — síntese §0.2) e precisa trocar antes de travar a marca.
2. **Candidata A pode perder no 16 px:** pontes entre ilhas tendem a fundir;
   a variante pequena mitiga, mas se falhar, B é o plano B desenhado — por isso
   as três são desenhadas antes da escolha (custo aceito de propósito).
3. **Originalidade/busca de anterioridade [NV]:** nenhuma busca jurídica de
   marcas/símbolos similares foi feita por este briefing; antes de publicar a
   marca em loja, revisão de anterioridade é pendência (não inventar resultado).
4. **Caminho final dos mestres editáveis [NV]:** `assets/` de autoria × pasta
   de originais fora do pacote — decisão do pipeline (003–007); este briefing
   só exige que o editável **não** seja o único arquivo (exports no pacote).
5. **Cor final dos tokens [NV até 001]:** tintas da marca dependem da tabela do
   001 aprovada; redesenhar cor depois custa só reexportar — forma não muda.
