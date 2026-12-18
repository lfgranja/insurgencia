# 001 — Brief de direção de arte (trava fundadora)

> Briefing de asset do Insurgência — template `_TEMPLATE-briefing.md`, 12/12/2026.
> Base local: síntese `docs/research/2026-12-12-assets-insurgencia.md` §§0, 8 e GDD
> (`docs/GDD - Insurgência.md`) §§5, 13. Web verificada ao vivo em 12/12/2026 em fontes
> primárias: **[EV]** = visto na fonte (URL citada) · **[NV]** = não verificado (nunca
> usar como fato).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 001__brief-direcao-de-arte |
| Asset (pt-BR) | Brief de direção de arte (documento-tra trava visual/sonora do projeto) |
| Categoria | fundação |
| Onda de criação | bloco 001–002 |
| Prioridade | P0 |
| Depende de | — (nenhum ID; depende fora dos IDs da reconciliação da âncora da síntese §0.1 — ver §9) |
| Bloqueia | 002__logo-marca-lockups · 008__favicon-conjunto · 009__icone-app-janela · todos os briefings visuais das faixas 010 em diante (aprovação do brief precede qualquer produção) |
| Impacto no jogador | legibilidade de gameplay + identidade (paleta por rota e silhueta decidem se uma ilha é reconhecível sem letreiro) |
| Esforço estimado | M — documento único + tabelas de paleta/forma e folha interna de referências; sem produção de asset final |
| Estado no repo hoje | ausente — só existe como proposta na síntese §8 ("travar em `assets/art-direction-brief.md`", caminho ainda não criado); o cliente atual é 100% procedural (`crates/cliente/src/main.rs`, `StandardMaterial` sem textura, grep 12/12/2026) **[EV local]** |

## 1. Objetivo e papel no jogo

O brief é a trava que impede cada asset futuro de inventar uma estética própria. Ele
fixa, antes de qualquer modelo/píxel: linguagem de forma, paleta por rota/ilha,
materiais, luz, e os limites de representação. O jogador percebe o brief indiretamente
em tudo — é ele que faz Floresta, Cidade/Industrial, Delta e Ilha Central se lerem à
primeira vista e que sustenta, visualmente, a fantasia do GDD §5: organizador de uma
Comuna autônoma em construção coletiva, **não** campeão/herói solitário (§5.1), com
agência coletiva e confiança (§5.2) e tom materialista sem heroísmo fantástico (§5.3).

Ligação mecânica direta: GDD §13.2 exige ilha "reconhecível apenas por silhueta e cor,
sem depender de letreiro" **[HIPÓTESE do GDD]** e um modelo carregando em ≤2 s a 5 Mbps
**[HIPÓTESE]** — logo, o brief é também um contrato de legibilidade e de orçamento.

Se ausente: cada briefing seguinte (010+) decide paleta/forma isoladamente; o resultado
é o estado atual — cores de protótipo sem relação com o GDD (ver §2, "estado atual") e
ícone-padrão do Godot na raiz sendo confundido com marca (§0.2 da síntese). Fallback:
greybox já existente (primitivas sem textura) continua válido como placeholder, mas não
vira direção.

## 2. Direção (visual/sonora/de conteúdo)

### 2.1 O que o GDD já travou (não renegociar neste brief)

- **Recusa de Paragon (GDD §13.1):** os assets AAA de fantasia tecnológica/fantasia
  épica do pacote Paragon **não são a base visual**; uso residual só como esqueleto/
  colisão em teste interno, removido antes do MVP; nenhum modelo Paragon em captura do
  MVP (§13.2). Razão registrada no GDD: estética incompatível com o tom materialista e
  decolonial, risco de "colonizar" a ideia de um jogo sobre Camponeses e Artesãos.
- **Identidade ancorada nas ilhas, não em elenco carismático (GDD §5.4):** Superior =
  floresta/montanha densas ("solidão vigiada"); Central = fábrica/cidade industrial
  ("tensão coletiva"); Inferior/Delta = rede de ilhas pequenas, logística e
  interceptação; Ilha Central = ponto de chegada/decisão, "não ruína sagrada nem trono".
- **Baixa poligonalidade + greybox no MVP (GDD §13.2; síntese §0.3):** formas
  geométricas sem textura são o ponto de partida legítimo; textura final, quando
  houver, é apoio dessaturado (síntese §8).
- **Paleta por ilha = proposta [HIPÓTESE], não cânone (GDD §13.3):** a tabela abaixo
  reproduz nomes de cor do GDD **sem inventar valores hexadecimais** — o brief aprova
  os *papéis* de cor; os hexadecimais serão fixados token a token na produção (§3) e
  só viram verdade após aprovação + checagem de contraste (§8):

  | Ilha/rota (GDD §13.3) | Papéis de cor nomeados no GDD — **[HIPÓTESE]** |
  |---|---|
  | Floresta (Superior) | verde-água · terracota · cinza-pedra |
  | Cidade (Central) | cinza-concreto · ocre · faixa vermelha de sinalização |
  | Industrial (Central/Ocupação) | ferrugem · grafite · amarelo de segurança |
  | Delta do Comércio (Inferior) | verde-pântano · barro · azul de água rasa |
  | Ilha Central | neutra de gesso, com a cor da equipe dominante no último segundo **[HIPÓTESE** — nota ao designer, GDD §13.3; a cor "da equipe" não está definida nas fontes] |

  Complemento da síntese (§3.6): bandeira Comuna em **terracota** × Corporação em
  **grafite com listra** — oposição quente/manual × frio/ordenado/serial que a síntese
  §8 resume como direção única ("Corporation = frio/ordenado/serial × Comuna =
  quente/manual/sobreposto"; na versão final, termos em pt-BR: Corporação × Comuna).
  **[NV]** qual é a "cor da equipe" da Comuna/Corporação em partida — pendente de
  decisão de design (ver §9).
- **Representação (GDD §13.5) e cooperação (GDD §13.6):** personagens definidos pela
  função material (Artesão, Camponês, Guerreiro, Intelectual, Agitador, Aliança
  Mercantil), nunca por etnia, gênero ou religião; sem "pobreza como cenário"; sem
  herói isolado — tomada de ilha enquadra **pelo menos dois aliados [HIPÓTESE]**;
  nenhuma função recebe aura/brilho de "escolhido". Quebra de princípio bloqueia a
  aprovação do Módulo (GDD §13.5).
- **Som (GDD §13.4; síntese §§5–6):** sem trilha épica; som diegético (máquinas,
  multidão, passos, papel, gás). Este brief só registra o lock; detalhamento é dos
  IDs 140–166.

### 2.2 Estado atual do cliente (evidência do que NÃO é direção)

O cliente declara-se "100% procedural... sem texturas" (`crates/cliente/src/main.rs:6`
— "Toda a geometria é procedural e gerada em tempo de execução, sem texturas")
**[EV local]**. Os materiais são `StandardMaterial` com `base_color: Color::srgb(...)`
e `perceptual_roughness` (grep: 18 ocorrências de `StandardMaterial`; exemplos:
tronco `srgb(0.36, 0.23, 0.13)`, copa `srgb(0.11, 0.32, 0.16)`, pedra
`srgb(0.44, 0.46, 0.47)`, avatar `srgb(0.94, 0.95, 1.0)`, alvo
`srgb(0.86, 0.24, 0.18)` — `crates/cliente/src/main.rs:283–286, 344–358, 473–482,
526–530`) **[EV local]**. As quatro ilhas do protótipo têm cores
`ILHAS[].cor` = Topo `(0.20, 0.62, 0.92)`, Meio `(0.30, 0.82, 0.48)`,
Inferior `(0.94, 0.42, 0.28)`, Central `(0.78, 0.56, 0.96)` — conversão aritmética
×255 ≈ `#339EEB`, `#4DD17A`, `#F06B47`, `#C78FF5` (`crates/cliente/src/lib.rs:124–158`)
**[EV local]**. **Decisão deste brief: essas cores são dado de protótipo, não paleta
de marca** — divergem dos papéis do GDD §13.3 (ex.: Central roxa × "gesso" proposto;
Topo azul-total × "verde-água/terracota") e não devem ser perpetuadas como tokens.

### 2.3 Linguagem de forma, materiais, luz (a travar)

- **Silhueta primeiro:** cada ilha/estrutura reconhecível por contorno (GDD §13.2);
  primitivas facetadas com faces visíveis (o cliente já gera malhas não-indexadas com
  normal por triângulo para isso — `main.rs:7–9`) **[EV local]**.
- **Forma por função material:** objetos de trabalho (enxada, martelo, escudo-piquete,
  aqueduto) com silhueta de ferramenta real simplificada; proibido "eletrodoméstico
  de fantasia" (armadura brilhante, armas de energia, runas) — coerente com a recusa
  de Paragon (§13.1) e com a síntese §4 ("sem magia — Pilar II": nada de aura/anel de
  energia/feixe; brilho só com fonte física).
- **Grupo ≥2:** cenas de tomada/conversão mostram ≥2 personagens (GDD §13.5);
  a câmera/luz não isola um "escolhido".
- **Materiais:** textura só de apoio, dessaturada para a paleta (síntese §8, §8.1);
  quando final, pares difusa/normal/rugosidade com normal em espaço tangente GL
  (`nor_gl`, linear, ≠sRGB — síntese §8.1); no MVP o caminho é `StandardMaterial`
  liso atual.
- **Luz:** sol direcional + ambiente (já em código: `AmbientLight` e
  `DirectionalLight` com sombra — `main.rs:572–587`) **[EV local]**; o brief fixa a
  *intenção* (luz de trabalho, fontes físicas), não valores — valores finais são
  passe de produção com captura de referência.

### 2.4 LOCKS (não mudam entre variantes) e EXCLUDES (proibido)

**LOCKS**
1. Paleta por rota/ilha derivada dos papéis do GDD §13.3 (nomes acima) — troca de
   papel exige emenda ao brief, não decisão por asset.
2. Recusa Paragon/AAA fantástico-epico (GDD §13.1–13.2) como base visual.
3. Função material define personagem; grupo ≥2 em tomadas; sem aura de escolhido
   (GDD §13.5).
4. Texto nunca gerado por modelo de imagem; **logo nunca por IA** (síntese §8) —
   vale para todo o pacote, com força máxima no 002.
5. Marca geométrica derivada do arquipélago (3 rotas → Ilha Central) — candidatos no
   002; o brief reserva o conceito, o 002 desenha.

**EXCLUDES**
- Magia/efeito fantástico, armadura heróica brilhante, herói solitário em destaque.
- Estereótipo étnico/regional/de gênero/religioso como atalho de silhueta; pobreza
  como decoração (GDD §13.5).
- Referência a artista vivo pelo nome ("no estilo de X" proibido — descrever forma,
  paleta, material; regra da skill `create-game-assets`).
- Marca real identificável, logotipo de terceiro, e qualquer asset Paragon/Unreal-only
  (síntese §0.4 — fora do pacote FOSS).
- Texto/letras em imagem gerada por IA; símbolo de marca desenhado por IA (002).

## 3. Entregáveis (lista fechada)

1. `assets/art-direction-brief.md` — este brief aprovado (o documento em si é o
   entregável; texto em pt-BR, termos estrangeiros glossados na 1ª ocorrência).
2. Tabela de tokens de paleta **dentro do mesmo arquivo**, uma linha por papel:
   nome em pt-BR · papel (ex.: "terracota — Comuna/bandeira/topo Floresta") · valor
   hexadecimal final · par(es) de fundo permitidos · resultado da checagem de
   contraste (§8). Os hexadecimais são preenchidos no passe de produção a partir
   dos papéis do GDD §13.3 — **nenhum hex é fixado por este briefing** (seria
   canonizar [HIPÓTESE] sem medição).
3. Folha de linguagem de forma (1 página dentro do brief): 4 regras de silhueta,
   4 regras de material/luz, com mini-diagramas vetoriais simples (caixas/setas,
   sem arte final).
4. Folha interna de referências (moodboard) **não embarcada no pacote**: imagens
   externas só com URL+licença registradas por item (§6); item sem licença
   verificada entra como descrição textual, nunca como arquivo copiado.
5. Registro de decisões [NV] herdadas (§9) com dono (ID futuro) de cada uma.

Fora desta lista (ids próprios, não duplicar aqui): logo/marca (002), fontes e
tokens de UI (faixa 010–024), texturas finais (170–177), cartazes (178+).

## 4. Especificações técnicas

- **Documento:** Markdown UTF-8, mesmo padrão dos demais briefings; caminho
  proposto `assets/art-direction-brief.md` (síntese §8) **[proposta da síntese —
  não existe hoje; `assets/` contém só `fonts/` (glob 12/12/2026) [EV local]]**.
- **Engine-alvo do brief:** Bevy `=0.20.1` com features `3d`, `ui`
  (`crates/cliente/Cargo.toml:8`) **[EV local]**; materiais atuais por
  `StandardMaterial`/`Color::srgb`/`perceptual_roughness` conforme §2.2. SVG em
  runtime **não** é suportado na 0.20.1 pinada — SVG é fonte de autoria, runtime =
  PNG rasterizado offline (síntese §0.3) **[EV da síntese]**.
- **Contraste (fonte primária):** WCAG 2.2, Recomendação W3C de 12/12/2024 —
  gráficos/informação não-textual essencial ≥3:1 contra cores adjacentes
  (SC 1.4.11 Non-text Contrast), "cor não é o único meio" (SC 1.4.1 Use of Color);
  ressalva: texto que é parte de logotipo/marca é isento do mínimo de texto
  (SC 1.4.3) — a isenção cobre o nome-marca, **não** dispensa legibilidade do
  símbolo quando ele carrega informação de interface (SC 1.4.11, "partes de
  gráficos requeridas para entender o conteúdo")
  **[EV](https://www.w3.org/TR/WCAG22/)**.
- **Princípio de ícone simples e centrado (referência de marca):** Apple HIG —
  "ícones simples tendem a ser os mais fáceis de entender e reconhecer"; detalhe
  fino se perde em tamanhos pequenos; conteúdo primário centrado para não truncar
  sob máscara do sistema; texto no ícone só quando essencial
  **[EV](https://developer.apple.com/design/human-interface-guidelines/app-icons.md)**
  (página `.md` oficial do HIG, verificada 12/12/2026).
- **Tetos que o brief herda (proposta de engenharia, GDD §14.1 via síntese §0.3/§11):**
  cliente ≤100 MB; pacote de módulo ≤25 MB; textura ≤2048²; personagem ≤10k tris.
  São tetos de pacote, não tamanhos de plataforma — este briefing não afirma
  nenhum tamanho oficial de loja/SO (isso é dos IDs 008/009 e 240–254, com fonte
  oficial por afirmação).

## 5. Caminho de produção

1. **Reconciliar a âncora antes de casar constantes** (síntese §0.1): o checkout
   local diverge de `origin/dev` (sim de 5 linhas × 3.764 linhas lidas pelos
   subagentes) — **[EV da síntese §0.1, 12/12/2026; estado do checkout pode ter
   mudado — revalidar com `git` na implementação]**. O brief não depende de
   constantes numéricas do sim, mas nenhum token visual derivado de constante
   (dano, raio, tempo) é travado antes dessa reconciliação.
2. Redigir `assets/art-direction-brief.md` a partir deste briefing (§§2–3 acima),
   preenchendo os hexadecimais da tabela de tokens a partir dos papéis do GDD §13.3
   e registrando, por token, a cor de protótipo substituída (ILHAS/CORES_TERRENO)
   como "substituída em 001".
3. Montar a folha interna de referências: **somente** itens com licença verificada
   na página do detentor (CC0/BY declaradas caso a caso — política da síntese §0.4)
   ou descrições textuais; moodboard é ferramenta interna e **não** entra em
   `assets/` de distribuição.
4. Revisão cruzada de representação (§13.5/§13.6 do GDD): nenhum item da folha
   pode violar os princípios; dúvida = item fora da folha.
5. Aprovar e versionar o brief; abrir o 002 (símbolo) já sob os locks dele.
   Greybox provisório = primitivas atuais em código (sem arquivo); final = brief
   aprovado + tokens aplicados nos briefings seguintes.

## 6. Licença e proveniência (ação obrigatória)

- **Este brief é obra original do projeto**, sob a licença do repositório: MIT,
  copyright © 2025 Luís Felipe Mesquita Granja (`LICENSE` na raiz, verificado
  12/12/2026) **[EV local]**. Contribuições externas ao brief/marca entram somente
  com cessão escrita compatível com FOSS/forks (síntese §0.4); sem cessão, não
  mergeia.
- **Manifesto (§11 da síntese)** — campos mínimos por asset, a preencher pelo
  comando de inventário do bloco 003–007 quando o primeiro arquivo entrar:
  `id, caminho, tipo, estado (greybox/final/planejado), licenca_spdx, fonte_url,
  autor, data_aquisicao, sha256, bytes, restricoes, tecnico{triangulos,
  textura_max, alpha, loudness}, verificacao{glTF-Validator, raster-QA,
  em-engine, aprovado_por}`. Para 001 (só documento), aplicam-se `id, caminho,
  tipo, estado=final, licenca_spdx, autor, data_aquisicao, sha256`.
- **Referências externas (moodboard):** snapshot datado da licença de cada item
  na página do detentor (nunca blog/memória) + hash; **rejeitar** CC BY-SA, -NC,
  -ND, FMA-Limited e assinaturas que não transferem a forks (síntese §0.4).
  Estado da folha hoje: **vazia** — nenhum item foi coletado por este briefing.
- **Pendência herdada:** `COPYRIGHT.txt` afirma "não há assets de terceiros",
  desatualizado frente à fonte OFL existente (síntese §0.2) — correção é ação de
  implementação, fora do escopo deste arquivo (este briefing não edita código).

## 7. Acessibilidade e localização

- Toda informação de cor é redundante: estado/marca/função também por **forma,
  posição ou texto** (SC 1.4.1 do WCAG **[EV](https://www.w3.org/TR/WCAG22/)**);
  daltonismo troca paleta, nunca remove a forma — tokens de paleta nascem já
  pareados forma+cor.
- Paleta/direção devem sobreviver a ampliação de 200% e a modo de alto contraste
  sem depender de matiz (síntese §7.3: texto ≥4,5:1, gráficos ≥3:1, alto contraste
  7:1 configurável — critérios de UI detalhados nos IDs 010–024; aqui são lock).
- pt-BR primeiro: nomes de token e de rota em português; termo estrangeiro
  glossado na 1ª ocorrência no material final (padrão do repo).
- O brief não cria mídia com fala; legendas e acessibilidade sonora são dos
  IDs 140–157 (lock registrado: todo evento tem assinatura sonora + legenda +
  redundância visual — síntese §5.2).

## 8. QA — critérios de aceitação (checáveis)

- [ ] `assets/art-direction-brief.md` existe, contém tabela de paleta com
  hexadecimal + papel por linha (nenhum hex herdado das cores de protótipo de
  `ILHAS`/`CORES_TERRENO` sem marcação de substituição).
- [ ] Cada papel de cor do GDD §13.3 aparece exatamente uma vez como **proposta
  [HIPÓTESE] → token aprovado/aprovado-com-ressalva**; Ilha Central registra a
  pendência "cor de equipe **[NV]**" em vez de inventar cor.
- [ ] Pares cor/fundo dos tokens medidos: texto ≥4,5:1 e gráficos essenciais
  ≥3:1 (WCAG 2.2 SC 1.4.3/1.4.11) **[EV](https://www.w3.org/TR/WCAG22/)**, com os
  valores medidos anotados na tabela (logotipo isento por SC 1.4.3 não é usado
  como desculpa para símbolo ilegível em UI).
- [ ] Revisão §13.5: nenhum exemplo da folha interna associa função a
  etnia/gênero/religião, isola "salvador único" ou usa estética de pobreza.
- [ ] Folha de referências: 100% dos itens com URL da fonte + licença verificada
  na página do detentor + data do snapshot; item sem isso = descrição textual.
- [ ] Nenhum asset Paragon/AAA fantástico-epico citado como referência visual
  positiva (só como contraste registrado, se citado).
- [ ] 002 só abre com este brief aprovado (bloqueio declarado no cabeçalho).

## 9. Riscos, alternativas e pendências [NV]

1. **Âncora divergente [NV até revalidar]:** checkout × `origin/dev` (síntese §0.1).
   Risco: brief casado a constantes erradas. Mitigação: o brief trava papéis e
   princípios, não constantes; reconciliação é pré-requisito dos IDs que casam
   arte a número (coleta, barricada, ponte).
2. **"Cor da equipe" da Ilha Central [NV]:** GDD §13.3 propõe gesso + cor da equipe
   no último segundo como [HIPÓTESE]; fonte não define. Decisão pertence ao
   desenho de partida (IDs de UI/mapa), não a este brief.
3. **Hexadecimais de marca [NV até o passe]:** qualquer tabela com hex pronta
   agora canonizaria [HIPÓTESE]. Alternativa rejeitada: copiar as cores de
   `ILHAS` do protótipo como tokens (divergem do GDD §13.3).
4. **API de sampler/repeat de textura e `VisibilityRange` na 0.20.1 pinada [NV]**
   (síntese §13, item 2): o brief não promete recursos de material além do
   `StandardMaterial` já em uso; spikes são dos IDs 003–007.
5. **Fonte display do wordmark (nome-marca):** Anton/Oswald são candidatas da
   síntese §§7.1/8.2 com auditoria de glifos pt-BR pendente **[NV]** — a escolha
   final é do 002 + faixa de fontes (010–024), não deste brief.
