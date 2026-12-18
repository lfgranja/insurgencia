# 095 — Dressing de ambiente geral (kit reutilizável entre ilhas)

> Briefing de asset — Insurgência, 2026-12-12. Base: síntese §1 (transversal) e bloco 080–095
> (`095` = dressing), GDD §§8, 13; cliente atual sem dressing. **[EV]** com URL; **[NV]** não verificado.
> Tris/tamanho por modelo dentro de zip = **[NV auditoria]** pós-download.
> **Fora (só cross-ref):** aqueduto e alavancas — 042/102–105. Pontos de coleta como sistema — 040–051.

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 095__dressing-ambiente-geral |
| Asset (pt-BR) | Kit de *dressing* (ambientação) genérico reutilizável em todas as ilhas: caixas, tambores, cercas genéricas e miudezas de trabalho |
| Categoria | ambiente |
| Onda de criação | bloco 080–095 |
| Prioridade | P1 |
| Depende de | 001 (direção de arte), 003 (manifesto/pipeline), 080 (platô), 081 (margens) |
| Bloqueia | 087–094 (compõem suas ilhas com estas peças); arranjos específicos ficam nos briefings de rota |
| Impacto no jogador | imersão + legibilidade: peças repetidas criam “uso anterior” do lugar sem virar ruído nem pista falsa de interatividade |
| Esforço estimado | M — curadoria de subconjunto grande mas simples (primitivas), maior parte reaproveitada de CC0 já auditado |
| Estado no repo hoje | ausente — nenhum prop de ambiente; só vegetação/rocha procedurais e avatar/alvo |

## 1. Objetivo e papel no jogo

*Dressing* é tudo que não é jogável mas faz a ilha parecer usada: caixas empilhadas junto a um ponto de coleta, tambores encostados no talude, cerca genérica que remenda um canto, pilha de tábuas de um canteiro velho. A síntese (§1) distribui esse papel por rota (Superior 086, Central/Delta 087–094, Ilha Central em seu briefing); este 095 é o **estoque comum** — peças sem dono de rota, para não multiplicar kits.

Regra de leitura (LOCK de design): dressing **nunca** imita prop interativo de gameplay (barricada, ponte, ponto de coleta, armadilha — 040–051). Caixa de dressing não é estoque de recurso; tambor de dressing não é objeto de sabotagem. Forma dessaturada/encostada e contexto (canto, parede, pilha) são o sinal “não-interagível”. Sem este asset, as ilhas são platô+vegetação nus e cada briefing de rota reinventaria caixa/cerca.

## 2. Direção

- **Silhueta (LOCK):** primitivas honestas e facetadas — caixa é caixa, tambor é tambor; desgaste por material/cor, não por malha quebrada na primeira versão.
- **Paleta (LOCK):** madeira envelhecida, metal fosco, lona desbotada recorrendo a todas as rotas; cor de equipe **nunca** em dressing (cor de facção é dos marcadores/bandeiras). O desgaste é condição material, não “pobreza decorativa” (GDD §13.5: sem pornografia da pobreza).
- **EXCLUDES:** sem marca real/logotipo em caixa/tambor, sem texto legível em rótulo, sem “lixo pitoresco” com estereótipo, sem item que pareça arma/símbolo de facção.

## 3. Entregáveis (lista fechada — enumerada, sem “vários props”)

Caixas e contentores:

1. `dressing/caixa_madeira_p.glb` — caixote pequeno fechado.
2. `dressing/caixa_madeira_m.glb` — caixote médio fechado.
3. `dressing/caixa_madeira_aberta.glb` — caixote aberto (vazio aparente).
4. `dressing/caixa_tambor_madeira.glb` — tonel/barril de madeira com aros.
5. `dressing/tambor_metal.glb` — tambor de metal fosco (sem rótulo).
6. `dressing/tambor_metal_caido.glb` — tambor de metal deitado.
7. `dressing/saco_fardos.glb` — sacos/fardos empilhados (lona desbotada).

Cercas e apoios genéricos:

8. `dressing/cerca_generica_reta.glb` — módulo de cerca de estacas repetível (base do arranjo do 086).
9. `dressing/cerca_generica_canto.glb` — canto da mesma cerca.
10. `dressing/estaca_solta.glb` — mourão/estaca individual (remendo, marco).
11. `dressing/cavalete_apoio.glb` — cavalete de tábuas (apoio de canteiro).
12. `dressing/escada_madeira.glb` — escada rústica genérica (encostos baixos; mirante do Vale é 086).
13. `dressing/andaime_simples.glb` — baia de andaime mínima (2 níveis) só como volume de encosto; andaime de canteiro jogável é 040–051/P2 da síntese §3.1 — aqui é cenário.

Miudezas de trabalho:

14. `dressing/pilha_tabuas.glb` — pilha de tábuas soltas.
15. `dressing/pilha_lenha.glb` — pilha de lenha/toros (diferente da pilha de troncos do 086 por ser miúda/genérica).
16. `dressing/balde.glb` — balde de metal fosco.
17. `dressing/rolo_corda.glb` — rolo de corda (torus achatado + pontas).
18. `dressing/lona_estendida.glb` — lona estendida no chão (plano abaulado simples).
19. `dressing/toldo_varas.glb` — toldo de lona sobre 4 varas (sem função de posto; posto de coleta/feira é 040–051/087–094).
20. `dressing/toco_banco.glb` — toco usado como assento/apoio (geometria irmã da vegetação do 084, aqui como móvel rústico **[NV]** se for a mesma peça reaproveitada).
21. `dressing/pedra_apoio.glb` — pedra achatada de apoio/calço (irmã do 085 em escala miúda).

Estados: cada peça nasce em **um** estado (íntegra ou gasta por material); estados destruído/abandonado são P1 **[NV]** via material/decals (170–177), não malhas novas no MVP.

## 4. Especificações técnicas

- **Arquétipos da síntese:** `B` ≤400 tris para peças miúdas (balde, rolo, estaca, pedra-apoio); `C-Mod` ≤2.500 tris para o conjunto maior (andaime, toldo, cerca-canto); caixas/tambores miram a faixa B por simplicidade, conferida no arquivo final.
- **Formato Bevy 0.20.1:** GLB Y-up, origem no chão, metros; sem Draco/meshopt/quantização/extensões de textura glTF **[EV]** https://docs.rs/bevy_gltf/latest/bevy_gltf/ (revalidar no pin **[NV]**). Materiais flat/vertex color primeiro; rótulo = nenhum.
- **Reuso (LOCK):** a mesma peça aparece nas 12 ilhas com rotação/escala/contexto variados; escala de variação **[NV]** tuning (referência de instancing do Scitizia: 0,8–1,3 **[EV]** https://kkyqr.itch.io/scitizia-nature-64 , mecanismo na engine **[NV]** spike).
- **Orçamento:** kit inteiro entra no subteto “personagens+mapas GLB” da síntese §11.3; conferência por Σ bytes no manifesto.

## 5. Caminho de produção

1. **Kenney Nature Kit** — CC0, 330 assets, tags nature/rock/foliage **[EV]** https://kenney.nl/assets/nature-kit ; a mesma página lista kits irmãos como **Survival Kit** **[EV]** (mesma URL, seção de relacionados) — peças de sobrevivência/campismo são a fonte natural de caixas/tambores/cercas genéricas. Licença é **por kit**: confirmar CC0 na página do kit específico antes de baixar (**[NV]** página do Survival Kit não aberta nesta pesquisa).
2. **KayKit Forest FREE** — CC0 (FREE), `.FBX/.GLTF/.OBJ` **[EV]** https://kaylousberg.itch.io/kaykit-forest ; útil para cercas/rochas de apoio se existirem no FREE (**[NV auditoria]** inventário). Não usar EXTRA/Source pagos sem compra registrada.
3. **Scitizia Nature 64** — grupo “farm and roadside” com 12 modelos (celeiro, caixa-d’água, porteira aberta, poste, silos, moinho) **[EV]** https://kkyqr.itch.io/scitizia-nature-64 ; CC0 1.0 **[EV]**; GitHub **[EV]** https://github.com/kayquer/scitizia-natureza-64 . Fonte boa de poste/porteira genérica; nomes/tris por arquivo = **[NV auditoria]**.
4. **Poly Pizza por modelo** — lacunas com badge na página **[EV]** https://poly.pizza/m/QN3Ru02ayU ; termos sem scraping/treino **[EV]** https://poly.pizza/docs/tos .
5. **Originais simples** em Blender/procedural para o que faltar (caixa aberta, rolo de corda, lona): primitivas facetadas no mesmo material do kit.
6. Normalização única: escala em metros, pivô no chão, transforms aplicados, material flat comum.

Pesquisa EN+PT-BR+ES: Scitizia EN/PT/ES na página **[EV]** https://kkyqr.itch.io/scitizia-nature-64 ; Kenney/KayKit primárias EN; Poly Pizza EN (termos/página).

## 6. Licença e proveniência

- Kenney por kit: Nature Kit CC0 **[EV]** https://kenney.nl/assets/nature-kit ; Survival/campismo só com CC0 confirmado na página do kit (**[NV]** até abrir).
- KayKit somente FREE CC0 **[EV]** https://kaylousberg.itch.io/kaykit-forest ; Scitizia CC0 1.0 **[EV]** https://kkyqr.itch.io/scitizia-nature-64 .
- Poly Pizza: badge por modelo **[EV]** https://poly.pizza/m/QN3Ru02ayU ; CC-BY com crédito no manifesto; **BY-SA/NC/ND e qualquer “pack” sem licença por item = fora do pacote** (síntese §0.4).
- Por arquivo no manifesto (§11 da síntese): `id, caminho, licenca_spdx, fonte_url, autor, data_aquisicao, sha256, bytes, restricoes, tecnico{triangulos}` + snapshot datado em `LICENSES/`. Peça sem linha = não entra.

## 7. Acessibilidade e localização

- Dressing nunca carrega informação sozinho: se uma caixa marca um recurso, ela está errada — o sinal é o ponto de coleta interativo (040–051) com forma+ícone próprios. Esta separação é o requisito de legibilidade deste kit.
- Sem texto/rótulo nas peças (nada para traduzir); nenhuma peça depende de cor de equipe para ser lida.
- Contraste: peças claras (lona, saco) não podem brigar com a faixa de margem clara do 081 a ponto de apagar a borda da ilha.

## 8. QA — critérios de aceitação

- [ ] Lista fechada do §3 entregue item a item (21 peças) ou item marcado `planejado` no manifesto com motivo — nada de “kit parcial” silencioso.
- [ ] Tetos B/C medidos nos GLBs finais; glTF-Validator limpo; pivôs no chão.
- [ ] Teste de confusão: captura com dressing + props interativos lado a lado — revisor consegue separar “cenário × jogável” sem legenda.
- [ ] Nenhum rótulo/marca real visível em nenhuma peça (inspeção visual peça a peça).
- [ ] Manifesto completo por arquivo com licença arquivada; Σ bytes do kit dentro do subteto de mapas da síntese §11.3.

## 9. Riscos, alternativas e pendências [NV]

- **[NV auditoria]** inventário real dos zips (quais dos 21 itens já existem CC0 vs. precisam nascer originais) e a licença específica do Survival Kit da Kenney.
- **[NV]** copyright de marcas em caixas/tambores de pacotes: mesmo CC0, um rótulo com marca real pode existir embutido (“sem marcas reais” é regra da síntese §2.3 por analogia) — inspecionar cada peça; alternativa é retexturizar flat sem rótulo.
- Risco de falsa pista: pilha de tábuas/caixotes perto de ponto de coleta pode ler como estoque — mitigação no §1/§7 e na colocação (briefings de rota), revisada em captura.
- Sobreposição declarada com 086 (cerca/porteira do Vale e pilhas): 095 é o estoque, 086 é o arranjo nomeado — se a auditoria fundir os dois, registrar a fusão nos dois briefings em vez de duplicar arquivo.
