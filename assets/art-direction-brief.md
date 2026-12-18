# Insurgência — Brief de direção de arte (001)

> Documento-tra trava visual/sonora do projeto, produzido a partir do briefing 001
> (`docs/research/briefings-assets-2026-12-12/001__brief-direcao-de-arte.md`, §§2–3)
> e da síntese `docs/research/2026-12-12-assets-insurgencia.md` §§0, 8.
> Rótulos: **[EV]** = verificado na fonte · **[NV]** = não verificado (nunca usar
> como fato) · **[HIPÓTESE]** = proposta do GDD, não cânone.
> Obra original do projeto, licença MIT (raiz do repo) **[EV local]**.

## 1. Papel deste brief

Trava que impede cada asset futuro de inventar estética própria. Fixa linguagem de
forma, paleta por rota/ilha, materiais, luz e limites de representação antes de
qualquer modelo/píxel. O jogador percebe o brief indiretamente: é ele que faz
Floresta, Cidade/Industrial, Delta e Ilha Central se lerem à primeira vista, sem
letreiro (GDD §13.2 **[HIPÓTESE]**), e sustenta a fantasia do GDD §5: organizador de
uma Comuna autônoma em construção coletiva — não campeão/herói solitário (§5.1),
agência coletiva e confiança (§5.2), tom materialista sem heroísmo fantástico (§5.3).

Locks do 002 em diante: nenhum briefing visual (010+) aprova paleta/forma antes
deste brief.

## 2. O que o GDD já travou (não renegociar)

- **Recusa de Paragon (GDD §13.1):** assets AAA de fantasia tecnológica/épica do
  pacote Paragon não são base visual; uso residual só como esqueleto/colisão em
  teste interno, removido antes do MVP; nenhum modelo Paragon em captura do MVP.
- **Identidade ancorada nas ilhas, não em elenco carismático (GDD §5.4):**
  Superior = floresta/montanha densas ("solidão vigiada"); Central =
  fábrica/cidade industrial ("tensão coletiva"); Inferior/Delta = rede de ilhas
  pequenas, logística e interceptação; Ilha Central = chegada/decisão, "não ruína
  sagrada nem trono".
- **Baixa poligonalidade + greybox no MVP (GDD §13.2):** primitivas facetadas sem
  textura são ponto de partida legítimo; textura final, quando houver, é apoio
  dessaturado para a paleta (§3 abaixo).
- **Representação (GDD §13.5) e cooperação (§13.6):** personagens definidos pela
  função material (Artesão, Camponês, Guerreiro, Intelectual, Agitador, Aliança
  Mercantil), nunca por etnia, gênero ou religião; sem "pobreza como cenário"; sem
  herói isolado — tomada de ilha enquadra pelo menos dois aliados **[HIPÓTESE]**;
  nenhuma função recebe aura/brilho de "escolhido". Quebra bloqueia o Módulo.
- **Som (GDD §13.4):** sem trilha épica; som diegético. Detalhamento é dos IDs
  140–166; aqui só o lock.
- **Oposição de facções (síntese §3.6):** bandeira Comuna em **terracota** ×
  Corporação em **grafite com listra** — quente/manual/sobreposto ×
  frio/ordenado/serial. Cor de equipe em partida: **[NV]** (ver §9).

## 3. Tokens de paleta (passe de produção 001)

Hexadecimais **novos**, derivados dos papéis nomeados no GDD §13.3 e ajustados por
medição de contraste (script `tools/originals/arte-001/contraste.py`, somente
stdlib; critérios WCAG 2.2 **[EV](https://www.w3.org/TR/WCAG22/)**: texto ≥4,5:1 —
SC 1.4.3; gráfico essencial ≥3:1 — SC 1.4.11; cor nunca único meio — SC 1.4.1).
Cores de protótipo substituídas em 001: `ILHAS[].cor` em
`crates/cliente/src/lib.rs:132,141,150,156` e `CORES_TERRENO` + materiais em
`crates/cliente/src/main.rs:71,345,350,355` — nenhuma é perpetuada como token.

Ajustes registrados pelo passe: (i) `cinza-concreto-cidade` escurecido de `#6B6F72`
(4,35:1 sobre gesso — reprovado p/ texto) para `#62666A` (4,96:1); (ii)
`amarelo-seguranca` só aceita texto escuro sobre si (branco sobre ele = 2,26:1,
reprovado); (iii) cores principais **proibidas sobre grafite** (2,37–2,97:1 <
3:1 p/ gráfico) — sobre fundo escuro usam-se os tokens `*-reverso`; (iv)
`gesso-central` proibido sobre branco (1,17:1).

| Token | Papel (rota/ilha — GDD §13.3) | Hex final | Cor de protótipo substituída em 001 | Pares permitidos (texto) | Razões medidas (texto/gráfico) |
|---|---|---|---|---|---|
| verde-agua-floresta | Floresta (Superior) — principal | `#1F6B5A` | `ILHAS[Topo]` `#339EEB` (0.20,0.62,0.92) | sobre gesso; branco sobre ele | texto 5,44 / 6,35; gráfico s/ gesso 5,44 |
| terracota-comuna | Floresta (acento) + bandeira Comuna | `#B34A28` | `ILHAS[Inferior]` `#F06B47` (família quente) + tronco `#5C3B21` | sobre gesso; branco sobre ela | texto 4,58 / 5,35; gráfico s/ gesso 4,58 |
| cinza-pedra | Floresta — pedra/caminho | `#5A625E` | pedra `#707578` (0.44,0.46,0.47) | sobre gesso; branco sobre ele | texto 5,38 / 6,28 |
| cinza-concreto-cidade | Cidade (Central) — construção | `#62666A` | `ILHAS[Meio]` `#4CD17A` (0.30,0.82,0.48) | sobre gesso; branco sobre ele | texto 4,96 / 5,79 |
| ocre-cidade | Cidade — acento quente | `#8A5A12` | `CORES_TERRENO[1]` `#5C6338` (0.36,0.39,0.22) | sobre gesso; branco sobre ele | texto 5,07 / 5,91; gráfico s/ gesso 5,07 |
| vermelho-sinalizacao | Cidade — faixa de sinalização | `#B4231A` | alvo `#DB3D2E` (0.86,0.24,0.18) | sobre gesso; branco sobre ele | texto 5,63 / 6,57 |
| ferrugem-industrial | Industrial (Central/Ocupação) | `#8C3B1B` | tronco `#5C3B21` (sem ilha Industrial no protótipo — token novo) | sobre gesso; branco sobre ela | texto 6,53 / 7,62 |
| grafite-corporacao | Industrial + Corporação + fundo escuro | `#23272B` | sem correspondente de protótipo (novo fundo-base; retira `ILHAS[Central]` `#C78FF5` como base) | sobre gesso; branco sobre ele | texto 12,89 / 15,04 |
| amarelo-seguranca | Industrial — marca de segurança | `#E3A008` | sem correspondente (novo; não reutiliza luz `#FFF5DB`) | **só texto escuro sobre ele** (`texto-sobre-claro`/`preto-mono`) | texto 7,42 / 8,36; gráfico s/ grafite 6,66 |
| verde-pantano-delta | Delta do Comércio (Inferior) — vegetação | `#4A6B2F` | `CORES_TERRENO[1]` `#5C6338` + `ILHAS[Inferior]` `#F06B47` (rota) | sobre gesso; branco sobre ele | texto 5,24 / 6,11 |
| barro-delta | Delta — lama/margem | `#7A5230` | `CORES_TERRENO[0]` `#4A542E` (0.29,0.33,0.18) | sobre gesso; branco sobre ele | texto 5,85 / 6,82 |
| azul-agua-rasa | Delta — água rasa | `#2B6B8A` | `CORES_TERRENO[2]` `#3D4A29` (0.24,0.29,0.16) (mancha de chão da rota inferior) | sobre gesso; branco sobre ele | texto 5,04 / 5,88; gráfico s/ gesso 5,04 |
| gesso-central | Ilha Central — neutra **[HIPÓTESE GDD]**; cor de equipe **[NV]** | `#F2EDE3` | `ILHAS[Central]` `#C78FF5` (0.78,0.56,0.96) — roxa **substituída** | fundo claro com `texto-sobre-claro` | texto 14,37; gráfico s/ grafite 12,89 |
| texto-sobre-claro | texto UI sobre fundos claros | `#1A1E22` | HUD `#EBF0FF` apenas sobre escuro (mantido p/ fundo escuro) | sobre gesso/branco; sobre amarelo | 14,37 / 16,76 / 7,42 |
| preto-mono / branco-mono | marca monocromática (002) | `#111111` / `#FFFFFF` | — (tintas de marca, não cor de protótipo) | um sobre o outro | 18,88 |
| verde-agua-reverso | Floresta sobre fundo escuro (marca/ícones) | `#5FB8A5` | clareamento de `verde-agua-floresta` p/ grafite | gráfico s/ grafite (não usar como texto) | gráfico 6,36 |
| ocre-reverso | Cidade sobre fundo escuro | `#C99A3C` | clareamento de `ocre-cidade` | gráfico s/ grafite | gráfico 5,85 |
| terracota-reverso | Comuna/centro sobre fundo escuro | `#E07A52` | clareamento de `terracota-comuna` | gráfico s/ grafite | gráfico 5,07 |
| azul-agua-reverso | Delta sobre fundo escuro | `#6AA9C4` | clareamento de `azul-agua-rasa` | gráfico s/ grafite | gráfico 5,79 |

Reprodução: `python3 tools/originals/arte-001/contraste.py` → 38 pares, 0 falhas
(saída completa no retorno do passe 001; razões acima extraídas dessa saída).
Profundidades de protótipo restantes não viram token: copa `#1C5229`, avatar
`#F0F2FF`, ambiente `#ADBDDB`, sol `#FFF5DB` são valores de cena/luz do greybox,
não papéis de paleta — luz é intenção (§4), não hex travado aqui.

## 4. Folha de linguagem de forma (sem arte final)

Diagramas são esquemas de caixas/setas em texto — regra visual, não desenho.

```
silhueta:  [ilha irregular] --ponte grossa--> [losango central]
           forma primeiro; cor depois (§13.2: reconhecível sem letreiro)
grupo:     [pessoa A + ferramenta] + [pessoa B + ferramenta] -> tomada
material:  difusa dessaturada -> normal GL (nor_gl) -> rugosidade
```

**Silhueta (4 regras)**
1. Cada ilha/estrutura reconhecível por contorno facetado sozinho (faces visíveis,
   normal por triângulo — já é o caminho do cliente, `main.rs:7–9` citado no briefing).
2. Forma segue função material: silhueta de ferramenta real simplificada
   (enxada, martelo, escudo-piquete, aqueduto); proibido "eletrodoméstico de fantasia"
   (armadura brilhante, armas de energia, runas, aura/anel de energia — síntese §4).
3. Cenas de tomada/conversão com ≥2 personagens; luz/câmera não isolam "escolhido".
4. Detalhe fino nas bordas é proibido em ícone/marca: conteúdo primário centrado,
   traço mínimo de 1/8 do lado a 16 px na variante pequena (002 §2.3).

**Material e luz (4 regras)**
1. Textura só de apoio, dessaturada para os tokens da §3; sem textura = `StandardMaterial`
   liso atual (caminho MVP).
2. Quando final: difusa/normal/rugosidade com normal em espaço tangente GL
   (`nor_gl`, linear, ≠sRGB — síntese §8.1).
3. Luz de trabalho: sol direcional + ambiente com fontes físicas; brilho só com fonte
   física (lâmpada, metal quente, sol). Valores finais são passe de produção com captura.
4. Nenhum parceiro de material além do `StandardMaterial` em uso é prometido aqui;
   sampler/repeat e `VisibilityRange` na 0.20.1 pinada = **[NV]** (spikes 003–007).

## 5. LOCKS e EXCLUDES

**LOCKS** — 1) paleta por rota derivada dos papéis GDD §13.3 (§3); troca de papel =
emenda ao brief. 2) Recusa Paragon/AAA fantástico-épico como base visual. 3) Função
material define personagem; grupo ≥2; sem aura de escolhido. 4) Texto nunca gerado
por modelo de imagem; **logo nunca por IA**. 5) Marca geométrica do arquipélago
(3 rotas → Ilha Central) — conceito aqui, desenho no 002.

**EXCLUDES** — magia/efeito fantástico; armadura heróica brilhante; herói solitário
em destaque; estereótipo étnico/regional/de gênero/religioso como atalho de
silhueta; pobreza como decoração; referência a artista vivo pelo nome ("no estilo
de X" proibido — descrever forma/paleta/material); marca real de terceiro; asset
Paragon/Unreal-only; texto/letras em imagem gerada; símbolo de marca por IA.

## 6. Especificações herdadas

- Engine-alvo: Bevy `=0.20.1` (`3d`, `ui`) **[EV local]**; SVG é fonte de autoria,
  runtime = PNG rasterizado offline (sem loader SVG na pinada — síntese §0.3).
- Ícone simples e centrado (Apple HIG) **[EV](https://developer.apple.com/design/human-interface-guidelines/app-icons.md)**:
  detalhe fino se perde em tamanho pequeno; texto em ícone só quando essencial.
- Tetos (proposta GDD §14.1 via síntese): cliente ≤100 MB; módulo ≤25 MB; textura
  ≤2048²; personagem ≤10k tris. Tamanhos de plataforma são dos IDs 008/009.

## 7. Referências (moodboard não embarcado)

Folha interna em `tools/originals/arte-001/moodboard-referencias.md`: só URLs de
licença verificadas (Poly Haven CC0 e ambientCG CC0, páginas dos detentores
verificadas em 12/12/2026) **ou** descrições textuais — nenhuma imagem copiada,
nada em `assets/` de distribuição.

## 8. Acessibilidade e localização (locks)

Cor nunca é o único portador: estado/marca/função também por forma, posição ou
texto (WCAG SC 1.4.1). Tokens nascem pareados forma+cor; daltonismo troca paleta,
não remove forma. Nomes de token/rota em pt-BR; estrangeiro glossado na 1ª
ocorrência. Todo evento sonoro tem legenda + redundância visual (IDs 140–157).

## 9. Decisões pendentes [NV] (dono entre parênteses)

1. **Âncora divergente — DECISÃO PENDENTE.** Síntese §0.1 **[EV à época]**: checkout
   local divergente de `origin/dev` (sim de 5 linhas × 3.764 linhas lidas pelos
   subagentes). Este brief trava papéis/princípios, não constantes numéricas do sim;
   reconciliar a árvore (`git`) é pré-requisito antes de casar qualquer token visual
   a constante (dano, raio, tempo). **Revalidar no checkout atual antes de travar
   constantes — decisão pendente, não resolvida por este documento.** (dono: ciclo
   de reconciliação da âncora; bloqueia IDs que casam arte a número)
2. **Cor de equipe da Ilha Central [NV]:** GDD §13.3 propõe gesso + cor da equipe no
   último segundo como [HIPÓTESE]; a fonte não define a cor. Não inventar aqui.
   (dono: desenho de partida/UI — faixa 010–024)
3. **Fonte display do wordmark [NV]:** Anton × Oswald × outra — auditoria de glifos
   pt-BR e licença por família pendentes; escolha final é do 002 + faixa 010–024.
4. **API de sampler/repeat e `VisibilityRange` na 0.20.1 [NV]:** spikes 003–007.

## 10. Entregáveis deste passe

`assets/art-direction-brief.md` (este arquivo) · tabela de tokens §3 ·
`tools/originals/arte-001/contraste.py` (38 pares, 0 falhas) ·
`tools/originals/arte-001/moodboard-referencias.md`. Fora daqui: logo/marca (002),
fontes/UI (010–024), texturas finais (170–177), cartazes (178+).
