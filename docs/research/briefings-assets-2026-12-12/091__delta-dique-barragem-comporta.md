# 091 — Delta: dique/barragem com casa de controle, muro de contenção e comporta

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 091__delta-dique-barragem-comporta |
| Asset (pt-BR) | Barragem/dique de concreto com casa de controle, muro de contenção e comporta do Delta-4 (Ilha do Dique) |
| Categoria | ambiente |
| Onda de criação | bloco 080–095 (ambiente) |
| Prioridade | P0 (barragem/muro) / P1 (comporta operável) |
| Depende de (IDs) | 089 (margem/lama/água), 090 (trapiche/estacas) |
| Bloqueia (IDs) | 095 (dressing do Delta); interceptação em Delta-4 (GDD §8.4) depende da leitura deste cenário |
| Impacto no jogador | legibilidade de gameplay (ponto de estrangulamento do Delta) + identidade |
| Esforço estimado | M — barragem/muro CC0 declarados; comporta original simples com pivô |
| Estado no repo hoje | ausente (greybox procedural, sem GLB — síntese §0.2 [EV local]) |

## 1. Objetivo e papel no jogo

Delta-4 (Ilha do Dique, GDD §8.4): ponto de interceptação de caravanas e envenenamento de postos pelo Agitador (−5 Suprimentos/+2 Ouro, revelado no mapa por 6 s). O dique/barragem é a estrutura que estrangula o fluxo de água e de rotas no Delta; a comporta é o elemento operável interagível. Sem este asset: o “Dique” é só nome em HUD — o gargalo econômico do Delta perde o referente físico.

## 2. Direção (visual/sonora/de conteúdo)

Concreto liso e frio (Corporação/Estado: ordenado, serial), contrafortes legíveis, casa de controle pequena no coroamento com janelas lisas (sem texto), comporta de madeira/metal com roda/volante e calhas. Muro de contenção em módulo repetível (6 m) com junta visível. Água represada em código (lâmina transversal) — a barragem modela só a estrutura.

- **LOCKS:** barragem atravessa o canal de margem a margem (sem buraco lateral); casa de controle **integrada ou adjacente** legível como comando; comporta com estado aberto/fechado distinguível por forma (§3).
- **EXCLUDES:** hidrelétrica com turbinas como tema (isso é cenário de energia do kit-fonte, não o dique do Delta), texto de placa, personagens na casa de controle, efeito mágico de água.

## 3. Entregáveis (lista fechada)

1. `barragem_concreto_36m_casa_controle.glb` — barragem de concreto com casa de controle (peça hero do Delta-4).
2. `muro_contencao_modulo_6m.glb` — módulo de muro de contenção de pedra/concreto (repetível).
3. `comporta_placa_volante.glb` — comporta: placa/guillhotina em calhas + volante/caixa de engrenagem (pivô nomeado), **2 estados visuais** (fechada/aberta [malhas separadas trocadas por sistema]).
4. `calha_comporta_acessorios.glb` — calhas, guias e plataforma de operação da comporta (separado da placa p/ montar variantes).
5. `casa_controle_dique_avulsa.glb` — casa de controle avulsa (opcional p/ diques menores; mesma linguagem do item 1).

## 4. Especificações técnicas

| Item | Spec | Fonte |
|---|---|---|
| Formato | GLB sem Draco/meshopt; Y-up, frente +Z na fonte Scitizia (normalizar p/ padrão do projeto); origem na base/centro | síntese §0.3 [EV]; Scitizia [EV abaixo] |
| Barragem na fonte | **36 m de concreto com casa de controle** (1 das 7 peças de estrada/pontes/barragem) | **[EV]** https://kkyqr.itch.io/scitizia-nature-64 |
| Muro na fonte | **módulo de muro de contenção de 6 m** p/ pé de aterro | **[EV mesma URL]** |
| Tetos declarados da fonte | kit 57 GLB de 3,1 a 608,1 KB; **12 a 4.650 tris** (maioria <200, média 747); zip de modelos **832 kB** | **[EV mesma URL]** |
| Tris do arquivo exato da barragem | declarados em `catalogo.json` do kit — valor por modelo **[NV até download]**; teto Insurgência: C ≤2.500 / hero ≤4.000 (síntese §1) — se a barragem passar, simplificar ou dividir (corpo + casa) | síntese §1 [EV]; kit [EV URL] |
| Casa de controle alternativa na fonte | Cidade kkyqr: “centro de controle de perdas” 2×2, “estação elevatória”, caixa-d'água elevada (águ/energia 18+14) | **[EV]** https://kkyqr.itch.io/low-poly-city-kit |
| Hidrelétrica (não usar como dique) | Cidade kkyqr: hidrelétrica 3×3 sobre a água — tema de energia, fora do escopo-optar só se a direção mudar | **[EV mesma URL]** |
| Comporta | original: placa + calhas + volante c/ pivô `volante`/`placa`; estados = malhas separadas (convenção síntese §3) | projeto |
| Materiais da fonte | cor por vértice c/ sombreado assado + 8 texturas cinza 64×64 — conferir extensão “unlit” barrada na allowlist (§5.3) | **[EV]** Scitizia URL acima |

## 5. Caminho de produção

1. **Scitizia Nature 64 (CC0)** **[EV]** https://kkyqr.itch.io/scitizia-nature-64: baixar `scitizia-natureza-64-modelos.zip` (832 kB **[EV mesma URL]**), selecionar barragem 36 m + muro 6 m; ler `catalogo.json` (tris/medidas por modelo) antes de aceitar.
2. **kkyqr City Kit (CC0)** **[EV]** https://kkyqr.itch.io/low-poly-city-kit — só como reserva p/ casa de controle avulsa (centro de controle 2×2): tetos declarados ≤1.500 tris/≤150 KB **[EV mesma URL]**.
3. Comporta **original** no Blender: placa em calhas, volante com pivô, dois estados (malhas separadas); plataforma de calha como peça própria.
4. Normalizar (frente +Z→padrão, escala metros — fonte já declara metros/Y-up/origem no chão **[EV Scitizia]**), remover material unlit se a allowlist do Bevy barrar (síntese §11.2 passo 6) e **revalidar**.
5. Greybox = muro procedural do cliente até o GLB; água represada continua código transversal.

## 6. Licença e proveniência (ação obrigatória)

- Scitizia Nature 64 + City Kit: CC0 1.0, comercial liberado, crédito opcional **[EV URLs §4]**; AI disclosure nas páginas do kkyqr **[EV]** — decisão editorial **[NV]**.
- Comporta: original do projeto (manifesto, autoria).
- Snapshot datado CC0 em `assets/LICENSES/` + hash por arquivo (origem/pós-normalização) e `tecnico{triangulos,bytes}` — barragem é a peça de maior risco de teto, auditar primeiro.
- Nenhum BY-SA/NC/ND/QAL (síntese §0.4).

## 7. Acessibilidade e localização

- Comporta aberta/fechada por **posição da placa** (forma), nunca só por cor/luz; volante com raios em cruz legível em contraluz.
- Casa de controle vs. moradia de palafita (090): proporções e material (concreto frio × madeira) distinguem sem depender de matiz.
- Escala 200%: junta do muro e calhas da comporta não somem no tile repetido.
- pt-BR; glossar *comporta* (estrutura que abre/fecha a passagem da água) e *dique* (barreira artificial) na 1ª ocorrência no material final.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Barragem: tris do arquivo real ≤ teto hero (4.000) ou dividida em corpo+casa ≤2.500/4.000 — número no manifesto, não promessa.
- [ ] Muro módulo encaixa em repetição (junta contínua, sem fenda) em teste de fila ×5.
- [ ] Comporta: dois estados trocados por malha, volante gira sobre pivô sem deslocar a placa além das calhas.
- [ ] Validator verde; extensão unlit da fonte removida/substituída se barrada ( registrar a troca).
- [ ] Screenshot do gargalo do Delta-4 com o canal represado legível.

## 9. Riscos, alternativas e pendências [NV]

- Tris/medidas exatas da barragem 36 m **[NV]** até abrir `catalogo.json` do zip — maior risco deste briefing.
- Ponte/barragem da fonte “vêm sem o piso” em algumas peças **[EV declaração geral]** — conferir se a barragem inclui coroamento/pista ou só o corpo.
- Se o 36 m não couber no canal do Delta-4, escalar quebra a escala métrica: preferir trecho modular (muro + comporta) a encolher a peça hero.
- Estado operável da comporta é **visual** aqui: regra de sim (abrir/fechar) não está no GDD §8.4 — não inventar mecânica, só malha/estado.
