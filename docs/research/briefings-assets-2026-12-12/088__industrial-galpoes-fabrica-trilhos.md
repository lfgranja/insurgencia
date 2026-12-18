# 088 — Industrial: galpões, fábrica hero, chaminés, silos, tanques, contêineres e trilhos

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 088__industrial-galpoes-fabrica-trilhos |
| Asset (pt-BR) | Ambiente industrial: galpão/armazém com docas, fábrica hero, chaminés, silos, tanques, torre “taça”, contêineres, trilhos e estaçãozinha |
| Categoria | ambiente |
| Onda de criação | bloco 080–095 (ambiente) |
| Prioridade | P0 |
| Depende de (IDs) | 087 (grade, escala e ruas); 001 (direção de arte) |
| Bloqueia (IDs) | 101 (maquinário da Greve, que se apoia nesta base); 095 (dressing industrial) |
| Impacto no jogador | legibilidade de gameplay (Ilha 2, Ocupação da Fábrica) + identidade |
| Esforço estimado | L — fábrica hero é composição original delicada; resto é subconjunto CC0 |
| Estado no repo hoje | ausente (greybox procedural, sem GLB — síntese §0.2 [EV local]) |

## 1. Objetivo e papel no jogo

Ilha 2 da Rota Central (Industrial — A Ocupação da Fábrica, GDD §8.3): três aliados entram em janela de 5 s e capturam **2 postos de produção**; recompensa +8 Materiais/min de produção operária. A fábrica hero e os galpões são o marco visual da ilha e o cenário dos postos; trilhos/doca dão a leitura de “planta industrial” e de logística. Sem este asset: greybox sem telhado shed, sem chaminé (referência do vapor de 101) — a Ocupação perde o referente “fábrica tomada”.

> **Fora de escopo (cross-ref obrigatório):** o **maquinário da Greve** (motor sabotável, esteira, caldeira, painel) é o **101** — aqui entra só a arquitetura industrial (galpão, fábrica, chaminés, trilhos). Não desenhar máquina operável neste briefing.

## 2. Direção (visual/sonora/de conteúdo)

Industrial frio/serial × Comuna quente/manual: chapa ondulada, concreto, ferrugem contida (sem textura fotográfica; cor chapada), telhado **dente-de-serra (shed)** como silhueta-assinatura, chaminé alta como marco vertical. Docas de carga com portas lisas (sem texto/marca). Contêineres em cores chapadas (laranja/azul/verde genéricos, sem logo).

- **LOCKS:** mesma escala/grid de lotes do 087; shed + chaminé como silhueta não-negociável da fábrica hero; bitola/escala de trilho única (§4).
- **EXCLUDES:** maquinário da Greve (101), marcas reais e texto em modelo, canos com vapor animado aqui (vapor é VFX 055–066 + máquina 101), logotipo em contêiner.

## 3. Entregáveis (lista fechada)

1. `galpao_armazem_docas.glb` — armazém comprido c/ 3 docas de carga.
2. `galpao_fibrocimento.glb` — galpão longo de fibrocimento (2 águas baixas).
3. `galpao_curvo_pequeno.glb` — galpão pequeno de telhado curvo.
4. `fabrica_hero_shed.glb` — **fábrica hero**: bloco shed dente-de-serra + torreão/chaminé integrada (composição original sobre gabaritos CC0; partes móveis nomeadas se houver — ver §4).
5. `chamine_tijolo.glb`; 6. `chamine_metalica.glb` — chaminé de tijolo grosso e chaminé fina metálica listrada (forma, sem marca).
7. `silos_graos_2un.glb` — par de silos metálicos c/ passarela (categoria agro do kit-fonte).
8. `tanque_horizontal.glb`; 9. `tanques_verticais_passerela.glb` — tanque de combustível/etanol horizontal e par vertical c/ escada/passarela.
10. `torre_taca_caixa_dagua.glb` — caixa-d'água “taça” de concreto elevada.
11. `conteiner_20pes_3cores.glb` — contêineres 20 pés (laranja, azul, verde) como peças separadas empilháveis.
12. `trilho_reto_modulo.glb`; 13. `trilho_curva_modulo.glb` — trilhos modulares (lastro+dormentes+trilhos).
14. `passagem_nivel.glb` — cruzamento trilho×rua c/ sinal (semaforos lisos, luz vermelha só por emissivo de material).
15. `estacaozinha_doca.glb` — estaçãzinha/doca de embarque junto aos trilhos.

## 4. Especificações técnicas

| Item | Spec | Fonte |
|---|---|---|
| Formato | GLB sem Draco/meshopt; Y-up; origem no chão (centro do lote ou eixo do trilho) | síntese §0.3/§1 [EV] |
| Tetos Insurgência | C-Modular ≤2.500 tris; fábrica hero D-Herói ≤4.000 c/ partes nomeadas | síntese §1 [EV] |
| Kit-fonte teto declarado | ≤1.500 tris e ≤150 KB/modelo (Cidade kkyqr); 207 modelos, Y-up frente −Z, 1 lote=2×2 | **[EV]** https://kkyqr.itch.io/low-poly-city-kit |
| Indústria no kit-fonte | 14 modelos: fábrica 2×2, galpão/armazém, galpão de chapa, porto 2×2 s/ água, serraria 2×2, olaria, pavilhões… | **[EV mesma URL]** |
| Água/energia no kit-fonte | caixa-d'água elevada, estação de filtros/bomba, hidrelétrica 3×3… (relevante ao 091; aqui só a torre) | **[EV mesma URL]** |
| Kenney Industrial | City Kit (Industrial): 40 assets, CC0, tags factory/warehouse (25/jun/2025; atualiz. 2.0, 31/ago/2026) | **[EV]** https://kenney.nl/assets/city-kit-industrial |
| Kenney Train | Train Kit: 100 assets, CC0 (trilho, ferrovia, bonde) | **[EV]** https://kenney.nl/assets/train-kit |
| Tris/tamanho Kenney por modelo | não declarado na página | **[NV]** |
| Scitizia trilho | módulo reto 6,2 m encadeável, bitola 1,6 m, dormentes madeira/concreto; sinal de passagem de nível c/ cruzeta e 2 luzes vermelhas/lado | **[EV]** https://kkyqr.itch.io/scitizia-nature-64 |
| Brazil Buildings (shed/taça/contêineres) | fábrica c/ telhado shed + chaminé alta, armazém c/ 3 docas, caixa-d'água taça, contêineres 20 pés, tanques: prédios 700–1.460 tris, detalhes 78–540, <100 KB | **[EV descrição]** https://kkyqr.itch.io/low-poly-brazil-buildings-kit — **download indisponível [NV uso]** (ver §5) |
| Escala | fonte em unidades de lote (“toy scale”) → normalizar p/ metros como no 087 | **[NV fator]** até normalização |

## 5. Caminho de produção

1. **Kenney City (Industrial) CC0** **[EV]** https://kenney.nl/assets/city-kit-industrial + **Kenney Train Kit CC0** **[EV]** https://kenney.nl/assets/train-kit: selecionar galpões/fábrica/trilhos (subconjunto, nunca zip inteiro) — inventário modelo a modelo **[NV]** pós-download.
2. **kkyqr City Kit CC0** **[EV]** https://kkyqr.itch.io/low-poly-city-kit: fábrica 2×2, galpão de chapa, porto, silos (agro), estação de trem 2×2, trilhos retos/curva/pas­sa­gem de nível (categoria Transporte/Ruas), caixa-d'água elevada.
3. **Scitizia Nature 64 CC0** **[EV]** https://kkyqr.itch.io/scitizia-nature-64: módulo de trilho 6,2 m + sinal de passagem de nível (zip de modelos 832 kB **[EV mesma URL]**) — conferir tris do arquivo exato em `catalogo.json` **[NV por modelo até download]**.
4. **Brazil Buildings [NV]:** página declara os modelos ideais (shed, taça, 3 docas) **[EV descrição]**, mas o download está **indisponível** na página em 12/12/2026 **[EV mesma URL]** → tratar como referência visual; usar gabaritos City Kenney/kkyqr. Re-auditar quando voltar.
5. Fábrica hero: composição original no Blender (blocos shed + chaminé) reusando paleta/materiais dos gabaritos; greybox provisório = cubos shed do cliente até o GLB final.
6. Normalização idêntica à do 087 (§5.4 lá): escala metros, pivôs nomeados (ex.: `doca/porta_*` se houver porta móvel — **[NV** necessidade]), Validator + allowlist.

## 6. Licença e proveniência (ação obrigatória)

- Kenney Industrial/Train: CC0, uso comercial liberado, sem atribuição exigida **[EV]** https://kenney.nl/support + selos nas páginas (§4).
- kkyqr City/Scitizia: CC0 1.0, comercial liberado, crédito opcional **[EV URLs §4]**; ambas as páginas do kkyqr exibem AI disclosure (“AI Assisted”) **[EV]** — registrar e aguardar decisão editorial **[NV]** (síntese §13.6).
- Brazil Buildings: CC0 declarado na página **[EV descrição]**, mas aquisição **[NV]** enquanto o download estiver indisponível — nenhum arquivo entra sem snapshot + hash.
- Manifesto por arquivo (síntese §11.1) + snapshots datados em `assets/LICENSES/` antes de copiar p/ o repo (§11.2 passo 1–2). Fábrica hero original: autoria do projeto, declarar no manifesto.

## 7. Acessibilidade e localização

- Postos de produção legíveis por **posição nas docas/postos** e silhueta shed/chaminé, nunca só por cor de equipe; chaminé não pode virar “fumaça = dano” (fumaça é VFX do 101/055–066).
- Escala 200% sem perda: docas e sinal de passagem de nível distinguíveis por forma (cruzeta), luz vermelha é redundância, não o único sinal.
- pt-BR no material final; glossar na 1ª ocorrência: *shed* = telhado dente-de-serra; *bitola* = distância entre trilhos.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Galpões/detalhes ≤2.500 tris (C); fábrica hero ≤4.000 (D); tamanhos dentro do pacote ≤25 MB (síntese §11.3) somados ao 087.
- [ ] Trilhos reto/curva/passagem encaixam na mesma bitola e no grid 2×2 (teste em cena, screenshot).
- [ ] Validator verde, sem extensões proibidas; escala conferida vs. avatar em resolução nativa.
- [ ] Nenhuma peça do 101 (máquina/esteira/caldeira) neste pacote — conferência por manifesto.
- [ ] Licenças CC0 arquivadas; Brazil Buildings marcado **[NV]** no manifesto enquanto indisponível.

## 9. Riscos, alternativas e pendências [NV]

- Conteúdo exato dos zips Kenney Industrial/Train (nomes internos, tris) **[NV]** até download (síntese §3.6 já marcara nomes internos **[NV]**).
- Fábrica hero pode estourar o teto D se somar silos/tanques/chaminé num GLB só → separar em peças C + hero ≤4.000.
- Scitizia usa frente +Z ( ≠ −Z dos demais kits) **[EV]** — rotação de normalização obrigatória, conferir no QA.
- Voltar do Brazil Buildings muda o caminho da torre-taça/shed: reabrir este briefing (§5.4) quando o download retornar.
