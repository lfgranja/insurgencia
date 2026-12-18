# 120 — Variantes Corporação das seis funções (geometria própria por função)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 120__variantes-corporacao-seis-funcoes |
| Asset (pt-BR) | Variantes Corporação/Estado das seis funções (matriz assimétrica) |
| Categoria | personagem |
| Onda de criação | bloco 120–131 |
| Prioridade | P1 |
| Depende de (IDs) | 001 (direção de arte travada), 030 (rig RI-HUM-01), 031 (biblioteca de animações), 070–075 (seis funções Comuna) |
| Bloqueia (IDs) | 123 (Policial PNJ — referência de padronização), 125 (Defensor de elite — silhueta ampliada derivada) |
| Impacto no jogador | legibilidade de gameplay (Comuna × Corporação lida em silhueta, não em cor) |
| Esforço estimado | L — seis geometrias de corpo/roupa/prop distintas sobre o mesmo rig |
| Estado no repo hoje | ausente (cliente 100% procedural, avatar facetado sem rig — síntese §0.2 [EV local]) |

## 1. Objetivo e papel no jogo

Versão Corporação/Estado de cada uma das seis funções do GDD §10 (Intelectual, Artesão, Agitador, Camponês, Guerreiro, Aliança Mercantil), para o time opressor jogável/PNJ nas mesmas funções. Prova visual da assimetria fundante (GDD §6.1, §10.8): mesma situação de trabalho, outro modo de organizar o trabalho. Sem isto, o time Corporação é recolor da Comuna — legibilidade e tese quebram. Fallback greybox: silhueta Comuna + faixa geométrica trocada, assinalado como provisório no manifesto.

## 2. Direção (visual/sonora/de conteúdo)

Mesmo `RI-HUM-01` e biblioteca de trabalho; **geometria própria por função (matriz abaixo), nunca recolor**. Cor de equipe = faixa/peça geométrica, nunca pele/aura (síntese §2.3). Nenhuma marca real identificável **[NV revisão por asset]**.

| Função (GDD §10) | Comuna (070–075, referência) | Corporação — geometria própria |
|---|---|---|
| Intelectual (§10.2) | prancheta + pilha de panfletos, mapa enrolado nas costas | prancheta rígida padronizada com presilha metálica, pasta rígida de documentos nas costas, pilha uniforme de formulários sem texto legível |
| Artesão (§10.3) | avental gasto, martelo, bigorna-maleta de campo implantável | macacão padronizado de peça única, furadeira elétrica de mesma silhueta alongada do martelo, caixa de ferramentas rígida com rodas e alça telescópica |
| Agitador (§10.4) | capuz-ofício dobrado, alicate, rolo de cartazes | viseira/boné padronizado de agente patrimonial genérico, alicate de mesma silhueta em acabamento liso, estojo rígido de tubos de papel |
| Camponês (§10.5) | enxada ao ombro, alforje/saco de pano | roçadeira motorizada de mesma silhueta alongada da enxada, caixa plástica rígida padronizada ao ombro |
| Guerreiro (§10.6) | escudo-piquete retangular de tábuas | escudo compósito liso retangular com borda reforçada e empunhadura central — mesma silhueta retangular, outra construção |
| Aliança Mercantil (§10.7) | bolsa transversal, livro de rotas, balança de feira | maleta transversal rígida, pasta rígida de rotas, balança de bancada padronizada com pratos fixos |

LOCKS: rig, proporções-base da função, biblioteca de clipes reaproveitada, paleta de materiais por rota. EXCLUDES: texto legível em prop, marca real, insígnia de corporação/força real, magia/efeito fantástico, referência a artista vivo, aura de "escolhido" (GDD §13.5).

## 3. Entregáveis (lista fechada)

- Corpo+roupa Corporação do Intelectual — LOD0 ≤6.500 tris / LOD1 ≤2.500
- Corpo+roupa Corporação do Artesão — LOD0 / LOD1 idem
- Corpo+roupa Corporação do Agitador — LOD0 / LOD1 idem
- Corpo+roupa Corporação do Camponês — LOD0 / LOD1 idem
- Corpo+roupa Corporação do Guerreiro — LOD0 / LOD1 idem
- Corpo+roupa Corporação da Aliança Mercantil — LOD0 / LOD1 idem
- Prop-assinatura Corporação do Intelectual (prancheta rígida + pasta) — ≤800 tris
- Prop-assinatura Corporação do Artesão (furadeira + caixa com rodas) — ≤800 tris
- Prop-assinatura Corporação do Agitador (estojo rígido) — ≤800 tris
- Prop-assinatura Corporação do Camponês (roçadeira + caixa rígida) — ≤800 tris
- Prop-assinatura Corporação do Guerreiro (escudo compósito liso) — ≤800 tris
- Prop-assinatura Corporação da Aliança Mercantil (pasta rígida + balança de bancada) — ≤800 tris
- 6 faixas geométricas de equipe Corporação (peça de roupa física, uma por função)
- Tabela-matriz Comuna × Corporação em turnarounds 3/4 (PNG de revisão, fora do pacote)

## 4. Especificações técnicas

- Formato: `.glb` único por corpo/prop, sem Draco/meshopt/quantização/extensões de textura glTF; textura PNG embutida no GLB (Bevy 0.20.1 [EV] — https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/ via síntese §0.3).
- Escala-padrão RI-HUM-01: 1,55–1,85 m normalizada, origem nos pés, sockets `Tool_L/R, Back, Belt_L/R, Headwear`, 4 influências/vértice (síntese §2.1) [EV local].
- Tetos: corpo+roupa 4.000–6.500 tris LOD0, prop ≤800 tris, personagem ≤10.000 tris (GDD §14.1); textura ≤2048².
- Clipes: reaproveita a biblioteca comum de 031 retargetada; nomes ASCII estáveis, in-place (posição é do `Mundo`).

## 5. Caminho de produção

1. Original no Blender sobre RI-HUM-01 (030), modelando a geometria da coluna 3 da matriz — não é filtro de cor sobre 070–075.
2. Referência de estilo/retarget: KayKit Character Animations (161 clipes humanoide, Rig_Medium/Rig_Large, CC0, GLTF/FBX [EV] — https://kaylousberg.itch.io/kaykit-character-animations); corpos Kenney só como referência de diversidade (Blocked/Mini abaixo), nunca com silhueta final pronta.
3. Kenney Blocky Characters: CC0, animado [EV] — https://kenney.nl/assets/blocky-characters ; Kenney Mini Characters: CC0, animado, tags incluem `disability` [EV] — https://kenney.nl/assets/mini-characters . Kenney declara: todos os assets em domínio público (CC0), atribuição não exigida [EV] — https://kenney.nl/support .
4. Greybox provisório = silhueta Comuna com faixa trocada, até as 6 geometrias passarem no QA. Buscas PT-BR/ES executadas (2026-12-12); licença só vale na página do detentor.

## 6. Licença e proveniência (ação obrigatória)

- Original sobre RI-HUM-01: obra do projeto, cessão FOSS registrada no manifesto (campos do §11 da síntese: id, caminho, licença SPDX, fonte_url, autor, data, sha256, tris, verificações).
- KayKit usado só como fonte de clipes retargetados: CC0-1.0 [EV na URL do §5]; snapshot datado da licença em `LICENSES/` antes do download.
- Kenney: CC0-1.0 [EV URLs do §5]; crédito opcional.
- **[NV]** revisão de marcas por asset: nenhum logo/brasão/uniforme reconhecível de empresa ou força real — checklist visual arquivado por arquivo antes do embarque.

## 7. Acessibilidade e localização

- Distinção Comuna × Corporação por forma (geometria da matriz) + faixa física, nunca só cor — legível para daltonismo.
- HUD/ícone associado (ver §2.6 da síntese) com escala 200% e forma+número; material em pt-BR com glossário de termos estrangeiros na 1ª ocorrência (ex.: LOD = nível de detalhe).
- Variação corporal ortogonal à função: nunca mapear etnia/gênero/religião a função (GDD §13.5 [EV local]).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Matriz conferida: cada linha Comuna×Corporação tem delta geométrico nomeado (não só material/cor).
- [ ] glTF-Validator sem erros; allowlist de extensões (sem Draco/meshopt).
- [ ] Tris dentro dos tetos do §4; textura ≤2048² sem ICC.
- [ ] Screenshot em resolução nativa, lado a lado Comuna×Corporação por função: silhueta distinguível a 12 m sem usar a cor de equipe.
- [ ] Snapshot de licença arquivado; manifesto atualizado antes do `git add` do binário.
- [ ] Smoke no cliente minimizado (`--minimizado`) com os 6 corpos em cena.

## 9. Riscos, alternativas e pendências [NV]

- Risco: custo de 6 geometrias próprias virar recolor disfarçado sob prazo — mitigação: matriz travada no §2 é o critério de aceite §8.
- **[NV]** inventário arquivo-a-arquivo dos zips KayKit/Kenney (tris/clipes exatos) pós-download (síntese §13.4).
- **[NV]** API `VisibilityRange`/LOD em cena glTF na 0.20.1 pinada (síntese §13.2) — depende do spike 003.
- Alternativa se L estourar: entregar Guerreiro + Artesão Corporação primeiro (maior legibilidade em combate/construção) e marcar os demais greybox.
