# 090 — Delta: palafitas, trapiche e embarcações pequenas (canoa de pesca, barco de pesca)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 090__delta-palafitas-trapiche-embarcacoes |
| Asset (pt-BR) | Moradias sobre palafita, trapiche/píer de madeira e embarcações pequenas de pesca do Delta |
| Categoria | ambiente |
| Onda de criação | bloco 080–095 (ambiente) |
| Prioridade | P0 (trapiche/canoa) / P1 (palafitas/barco) |
| Depende de (IDs) | 089 (margem/mangue e nível da lama/água) |
| Bloqueia (IDs) | 095 (dressing do Delta); **107 é a barca de carga/travessia — fora daqui** (cross-ref) |
| Impacto no jogador | legibilidade de gameplay (embarque/coleta no Delta-1/2) + identidade |
| Esforço estimado | M — peças CC0 existentes p/ canoa/trapiche/palafita; rede/estacas são originais simples |
| Estado no repo hoje | ausente (greybox procedural, sem GLB — síntese §0.2 [EV local]) |

## 1. Objetivo e papel no jogo

Margens habitadas e de embarque do Delta do Comércio (GDD §8.4): Delta-1 (coleta no posto neutro) e Delta-2 (comércio com ilha neutra, rota temporária de 60 s). Palafitas marcam moradia sobre a água/lama (fora do caminho de coleta), trapiche é o ponto de embarque legível, canoa/barco de pesca são cenário navegável e referência de escala. Sem este asset: margem pelada em código — embarque e moradia não se distinguem, e o posto neutro perde ancoragem física.

> **Fora de escopo (explícito):** a **barca de carga/travessia com toldo** (Delta-3) é o briefing **107** (original sobre casco Kenney, síntese §1.4). Aqui entram **só** canoa de pesca, barco de pesca pequeno e trapiche — nenhuma embarcação de carga/travessia de jogadores aqui.

## 2. Direção (visual/sonora/de conteúdo)

Madeira weathered (tábuas, estacas), palafita alta o bastante p/ ficar acima da lama/cheia ordinária, telha simples ou palha discreta (sem estereótipo: geometria de moradia ribeirinha genérica, sem texto/marca). Canoa: casco escavado alongado, remo simples. Barco de pesca: casco com proa, pequeno convés, sem tema pirata (síntese §3.6 manda evitar tema pirata). Rede de pesca estendida como plano semi-transparente sóbrio (não é VFX).

- **LOCKS:** estacas entram na lama/água (nunca flutuando); trapiche com tábuas+estacas legível como “anda-se até a ponta”; nenhuma embarcação de carga aqui (107).
- **EXCLUDES:** barca de carga (107), navio/pirata, vela decorativa, texto em casco, pessoa modelada dentro da canoa (personagem é 070–079).

## 3. Entregáveis (lista fechada)

1. `palafita_moradia_A.glb` — casa sobre palafita (plataforma+estacas+paredes+telhado 2 águas).
2. `palafita_moradia_B.glb` — variante (maior, alpendre de tábuas).
3. `trapiche_pier_madeira.glb` — píer/trapiche curto de madeira (tábuas, estacas, sem ponte — é embarque, não travessia; travessia é 092/107).
4. `canoa_pesca_madeira.glb` — canoa de pesca de madeira (casco+remo como peça separada nomeada).
5. `barco_pesca_motor_pequeno.glb` — barco de pesca pequeno a motor (casco+convés+casota baixa, **sem carga**).
6. `boia_monitoramento.glb` — boia de rio (sinalização de canal/coleta).
7. `estacas_margem_kit.glb` — conjunto de estacas de amarração/grade de margem (peças repetíveis).
8. `rede_pesca_estendida.glb` — rede em quadro de madeira (plano texturizado simples ou malha de linhas, §4).

## 4. Especificações técnicas

| Item | Spec | Fonte |
|---|---|---|
| Formato | GLB sem Draco/meshopt; Y-up; origem: palafita/trapiche no centro sobre y=0 (nível da lama); embarcações na linha d'água (origem no convés/casco conforme §5) | síntese §0.3/§1 [EV] |
| Tetos Insurgência | C-Modular ≤2.500 (palafita/trapiche); A-Veg/prop ≤800 (canoa/boia/estacas); barco ≤2.500bitola C | síntese §1/§3 [EV] |
| Palafita na fonte | kkyqr City: “stilt houses over water” na categoria residencial 27 | **[EV]** https://kkyqr.itch.io/low-poly-city-kit |
| Trapiche/canoa/barco/boia na fonte | categoria Beira-rio (6): barco de pesca pequeno a motor, **canoa de pesca de madeira**, boia de monitoramento, **trapiche (píer curto de madeira)** | **[EV mesma URL]** |
| Tetos declarados da fonte | ≤1.500 tris e ≤150 KB/modelo; 207 modelos; Y-up frente −Z; sem UV/textura, 1 PBR/cor rug. 0,85 | **[EV mesma URL]** |
| Scitizia (complemento) | “stilt lookout post” (posto avançado sobre palafita) entre os 12 de vilarejo/mata | **[EV]** https://kkyqr.itch.io/scitizia-nature-64 |
| Kenney Watercraft (alternativa de casco) | Watercraft Kit: 45 assets, CC0 (tags boat/ship) — usar só cascos simples sem tema assumido | **[EV]** https://kenney.nl/assets/watercraft-kit |
| Tris/tamanho Kenney por modelo | não declarado na página | **[NV]** pós-download |
| Dimensões | canoa ~4–5 m **[HIPÓTESE]**; trapiche curto ~6–8 m **[HIPÓTESE]**; palafita ~5×4 m, piso 1,2–1,8 m sobre a lama **[HIPÓTESE]** — GDD não fixa | GDD §8.4 **[NV canon]** |
| Escala da fonte | unidades de lote (toy) → normalizar p/ metros (como 087) | **[NV fator]** |

## 5. Caminho de produção

1. **kkyqr City Kit (CC0)** **[EV]** https://kkyqr.itch.io/low-poly-city-kit — categoria Beira-rio (6) + palafitas (residencial): selecionar, nunca o zip inteiro.
2. **Scitizia Nature 64 (CC0)** **[EV]** https://kkyqr.itch.io/scitizia-nature-64 — posto sobre palafita como referência/composição (zip modelos 832 kB **[EV mesma URL]**); tris do arquivo exato em `catalogo.json` **[NV até download]**.
3. **Kenney Watercraft (CC0)** **[EV]** https://kenney.nl/assets/watercraft-kit — só se o casco do barco de pesca precisar de alternativa; conteúdo modelo a modelo **[NV]**.
4. Originais simples no Blender: rede de pesca (quadro+plano), conjunto de estacas, remo separado da canoa (pivô nomeado `remo`).
5. Normalizar: escala metros, linha d'água marcada (a água em código assenta o casco), Validator + allowlist (síntese §11.2). Greybox = tablado procedural até o GLB.
6. **Não** desenhar a barca de carga aqui — casco de pesca não vira barca (107 decide toldo/carga).

## 6. Licença e proveniência (ação obrigatória)

- kkyqr City/Scitizia: CC0 1.0, comercial liberado, crédito opcional **[EV §4]**; AI disclosure nas páginas do kkyqr **[EV]** — registrar, decisão editorial **[NV]** (síntese §13.6).
- Kenney Watercraft: CC0, sem atribuição exigida **[EV]** https://kenney.nl/support (+ selo na página §4).
- Rede/estacas/remo originais: autoria do projeto no manifesto.
- Snapshot datado das licenças + SHA-256 por arquivo (origem e pós-normalização); nenhum BY-SA/NC/ND/QAL (síntese §0.4).

## 7. Acessibilidade e localização

- Trapiche/embarque legíveis por **forma** (extensão sobre a água, corrimão/estacas finais), nunca só por cor; palafita vs. casa de terra distinguidas por elevação sobre estacas.
- Embarcações nunca são o único marcador de objetivo (posto neutro tem totem/caixas próprios nos props 040–051).
- Escala 200%: tábuas/estacas do trapiche não viram ruído — espaçamento mínimo de tábuas no modelo simples.
- pt-BR; glossar *trapiche* na 1ª ocorrência fora do Delta (plataforma de madeira sobre a água p/ embarque).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Tris dentro dos tetos (§4) por arquivo; tamanhos somados no orçamento de mapas ≤10 MB/módulo (síntese §11.3).
- [ ] Canoa/barco assentados na linha d'água em cena (sem flutuar/afundar); trapiche/palafita com estacas enterradas na lama.
- [ ] Validator verde, sem extensões proibidas; frente/rotação conferidas (Scitizia é +Z **[EV]**, City é −Z **[EV]** — normalizar).
- [ ] Zero peça de barca de carga (107) neste pacote — conferência por manifesto.
- [ ] Screenshot do embarque do Delta-1 em resolução nativa reconhecível sem legenda.

## 9. Riscos, alternativas e pendências [NV]

- Medidas de canoa/trapiche/palafita **[HIPÓTESE]**: validar contra raio de coleta 4 m e caminho do Camponês (GDD §9.3) em cena.
- Rede texturizada vs. malha de linhas: custo/legibilidade **[NV]** — decidir no spike visual, não por preferência de autor.
- Kenney Watercraft pode trazer tema/visual não-ripsa (navios) — curadoria modelo a modelo **[NV até download]**; Pirate Kit (70 assets CC0 **[EV]** https://kenney.nl/assets/pirate-kit) está **excluído por tema** para este briefing.
- Nível de água/lama é transversal em código: se o nível oscilar, cascos/trapiche precisam de tolerância (flutuação simples x estático) — decisão de sistema **[NV]**.
