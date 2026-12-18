# 131 — Variantes Corporais e Diversidade (ortogonais à função)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 131__variantes-corporais-diversidade |
| Asset (pt-BR) | Variantes corporais ortogonais (altura, compleição, tons, cabelo) |
| Categoria | personagem |
| Onda de criação | bloco 120–131 |
| Prioridade | P1 |
| Depende de (IDs) | 001 (direção de arte), 030 (RI-HUM-01) |
| Bloqueia (IDs) | 129 (acessibilidade corporal animada — base de variantes), 070–075 (retratos/casting das funções) |
| Impacto no jogador | identidade + acessibilidade (representação sem estereótipo) |
| Esforço estimado | M — sistema paramétrico sobre RI-HUM-01 + paleta de tons/cabelos, sem novos rigs |
| Estado no repo hoje | ausente (avatar único facetado sem variação — síntese §0.2 [EV local]) |

## 1. Objetivo e papel no jogo

Sistema de variação corporal sobre RI-HUM-01 aplicado a jogadores, Súditos e PNJs: alturas 1,55–1,85 m, compleições (vertical/larga/bloco — já previstas por função na síntese §2.2, aqui **descorrelacionadas**), tons de pele, cabelos e fenótipos diversos — **nunca** mapeados a função, facção, etnia, gênero ou religião (GDD §13.5 [EV local]; síntese §2.2: "variação corporal ortogonal à função"). Sem este sistema, todo o elenco é o mesmo corpo trocando de roupa.

## 2. Direção (visual/sonora/de conteúdo)

Variação por **parâmetros de malha/textura**, não por personagens novos: escala de altura, largura de ombros/quadril, textura de pele/cabelo em colunas de atlas (modelo das "palette swaps" do Townsfolk: 1 textura 256×64 por personagem com colunas trocáveis [EV] — https://leftitrunning.itch.io/animated-townsfolk ; Kenney Blocky declara personagens com skins em formatos GLB/FBX/OBJ na página do detentor via OpenGameArt [EV-secundária — conferir no download **[NV]**] — página primária CC0: https://kenney.nl/assets/blocky-characters ). LOCKS: mesma rede RI-HUM-01, mesma roupa/ferramenta por função. EXCLUDES: rótulos de gênero/etnia/religião como nomes de variante, estereótipo, "pele" como sinal de equipe/facção (cor de equipe é faixa geométrica — 120), marca real.

## 3. Entregáveis (lista fechada)

- Parâmetros de altura (faixa 1,55–1,85 m) validados sobre RI-HUM-01 — presets discretos registrados no manifesto
- Parâmetros de compleição (3 níveis de largura, ortogonais à função) — presets registrados
- Atlas de tons de pele/cabelo (colunas trocáveis, ≥12 combinações) — textura ≤2048²
- Conjunto de cabelos geométricos (≥6 estilos modelados, sem textura de marca) — ≤300 tris cada
- Tabela de casting ortogonal (combinações proibidas/permitidas função×corpo — nenhuma combinação é “a” cara da função)
- Validação de deformação: pesos de RI-HUM-01 íntegros em todos os presets (relatório de pesos)
- Guia pt-BR de nomenclatura das variantes (sem rótulos étnico-religiosos) — documento de produção, fora do pacote

## 4. Especificações técnicas

- `.glb` sem Draco/meshopt; PNG embutido em atlas (síntese §0.3 [EV]); textura ≤2048².
- Variação por escala não-uniforme sobre a mesma malha: teto de tris inalterado por variante (mesma topologia) — orçamento de 030/070–075 vale para o conjunto.
- Determinismo: presets são parâmetros inteiros enumerados (sem float solto em estado de sim) — coerente com a exigência de determinismo do projeto (AGENTS.md do repo [EV local]).

## 5. Caminho de produção

1. Implementar os presets como alvos de forma (shape keys) + colunas de atlas sobre RI-HUM-01 (030), no Blender.
2. Referência de sistema (não de arte final): Townsfolk — "3 palette swaps (36 looks)", 1 textura 256×64 por personagem com colunas de pele/cabelo/roupa [EV] — https://leftitrunning.itch.io/animated-townsfolk ; Kenney Blocky/Mini (CC0, suporte [EV] — https://kenney.nl/support ; páginas [EV] — https://kenney.nl/assets/blocky-characters e https://kenney.nl/assets/mini-characters ) como referência de catálogo de corpos/skins. **Não embarcar** malhas/texturas dessas fontes neste sistema (arte final original; decisão editorial Townsfolk no 123).
3. KayKit Adventurers (CC0, atlas gradiente único 1024² [EV] — https://kaylousberg.itch.io/kaykit-adventurers ) só como referência de atlas único econômico.
4. Revisão de representação (OFELAS) antes de travar presets — §7.

## 6. Licença e proveniência (ação obrigatória)

- Sistema/presets/atlas: obra original do projeto, manifesto §11.
- Fontes externas são **referência de sistema**, sem binário incorporado; se um dia incorporar (Kenney CC0 [EV §5] ou KayKit CC0 [EV §5]): snapshot datado da licença + inventário arquivo-a-arquivo **[NV]** antes da cópia.
- **[NV]** inventário pós-download Kenney/KayKit (nº de skins/modelos exatos) — afirmar contagens só após o download.
- Revisão de marcas nos cabelos/roupas: nenhum estilo é cópia de personagem/marca protegida — checklist por asset.

## 7. Acessibilidade e localização

- Papel/facção nunca codificados por corpo/pele: função lê-se por roupa/ferramenta/faixa (daltonismo + GDD §13.5).
- **Protocolo OFELAS/ISFI** [EV] — https://isfi.no/guidelines/ : "Nada sobre nós sem nós"; quatro perguntas — Responsabilidade, Reciprocidade, Consciência, Intenção — e revisão por especialistas do grupo representado antes da aprovação de qualquer Módulo (GDD §13.6 [EV local]). Aplicar por analogia a toda variante que represente grupo identificável; registrar respostas no manifesto.
- Nomenclatura final em pt-BR sem rótulos étnico-religiosos; termos estrangeiros glossados na 1ª ocorrência (ex.: "skin" (aparência) só se aparecer em material de jogador — preferir "aparência").

## 8. QA — critérios de aceitação (checáveis)

- [ ] Nenhuma combinação função×corpo apresenta-se como “a” identidade da função (tabela de casting conferida).
- [ ] Deformação íntegra nos presets extremos (altura mín/máx × compleição mín/máx): sem inversão de peso, sem interpenetração visível em `idle`/`walk`/`work` de 031.
- [ ] Tons distinguíveis sem depender de cor de equipe (teste em escala de cinza) e facção nunca inferível pelo corpo.
- [ ] Revisão OFELAS registrada com revisor nomeado antes do embarque.
- [ ] Tris inalterados por variante (mesma topologia); atlas ≤2048²; glTF-Validator limpo.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** custo de validação de deformação em 12+ presets × clipes de 031 — mitigar validando extremos, não a grade inteira.
- **[NV]** contagens exatas de skins/modelos Kenney/KayKit/Townsfolk arquivo-a-arquivo (síntese §13.4) — não canonizar números de página secundária.
- Risco de representação: presets virarem catálogo de estereótipos — mitigação §2/§7 (ortogonalidade + revisão especializada obrigatória, GDD §13.5/§13.6).
- Alternativa: lançar com 3 alturas × 2 compleições × atlas de tons, expandindo por presets versionados no manifesto.
