# 106 — Caravana: carroça de carga e carrinho de mão

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 106__caravana-carroca |
| Asset (pt-BR) | Caravana do Delta: carroça de carga (rodas por distância) + carrinho de mão |
| Categoria | prop |
| Onda de criação | bloco 100–110 (props P1 completos) |
| Prioridade | P1 (carroça) / P2 (carrinho de mão) — síntese §3.6 |
| Depende de (IDs) | bloco 087–094 (ambiente Delta) · bloco 003–007 (pipeline/manifesto/QA) |
| Bloqueia (IDs) | testes de interceptação de caravana (Delta-4) e manutenção de caravana (GDD §8.4/§9.3) **[NV subsistema de tração — ver §9]** |
| Impacto no jogador | legibilidade de gameplay (alvo móvel da interceptação legível como "carga em trânsito") |
| Esforço estimado | L — carroça articulada (2 rodas por distância + carga substituível) + carrinho simples |
| Estado no repo hoje | ausente — nenhum visual no cliente procedural; só `assets/fonts/` existe em `assets/` **[EV local]** |

## 1. Objetivo e papel no jogo

No Delta do Comércio (GDD §8.4): o Agitador **Intercepta caravana** em Delta-4
(−5 Suprimentos inimigos, +2 Ouro, revelado no mapa por 6 s) e a economia paga
**manutenção de caravana** com Suprimentos (GDD §9.3). A carroça é o veículo-alvo
dessa interceptação/escolta (Guerreiro escolta em Delta-5); o carrinho de mão é o
irmão menor de posto/coleta. Síntese §3.6: "carroça de carga (rodas por distância),
carrinho de mão … sem animal modelado **[NV subsistema]**". Se ausente: greybox =
caixa sobre rodas sem rotação — não lê velocidade nem "carregada × vazia".

## 2. Direção (visual/sonora/de conteúdo)

Silhueta: carroça de madeira de 2 rodas grandes raiadas + varal duplo (tração por
pessoa/animal **fora de quadro** neste asset), caçamba de tábuas com carga visível
(sacos/fardos substituíveis Comuna×neutro), lona enrolada; carrinho de mão de 1 roda
com caçamba rasa. Paleta Delta (madeira úmida, lona, lama). LOCKs: rodas giram por
distância percorrida (não por tempo); carga troca sem trocar a carroça; **sem animal
modelado** — varal termina vazio **[EV — síntese §3.6]**. EXCLUDES: carroça de faroeste/
postas com cavalo, rodas de trem/vapor, texto/marca real, fantasia.

## 3. Entregáveis (lista fechada)

1. `carroca_carga_vazia.glb` — caçamba vazia, lona enrolada, varal armado.
2. `carroca_carga_cheia.glb` — mesma carroça com pilha de sacos+fardos (Suprimentos) amarrada.
3. `carroca_roda_esquerda.glb` / `carroca_roda_direita.glb` — rodas separadas com pivô `eixo_roda_esq/dir` (ou nós nomeados embutidos **[NV]** decidir na modelagem), raios contáveis.
4. `carrinho_mao_vazio.glb` — carrinho de mão sem carga, punhos e perna de apoio.
5. `carrinho_mao_cheio.glb` — idem com sacos.
6. Colisões: proxies (carroça 2,6 × 1,5 m; carrinho 1,4 × 0,7 m **[NV proposta]**) — código ou GLB.

Tração (pessoa empurrando / animal) é subsistema separado **[NV]** — este briefing
entrega só o veículo parado/carregado; gatilhos nomeados: `girar_roda(distância)`, `trocar_carga(estado)`.

## 4. Especificações técnicas

- `.glb` glTF 2.0, Y-up, origem no solo sob o centro; frente -Z→ajustar p/ convenção do projeto **[NV]** (kkyqr usa -Z **[EV]**, mas a convenção final é do cliente Bevy).
- Tris: carroça ≤1.200 (c/ rodas separadas), carrinho ≤400 **[EV referência — síntese §3 <2.000 máquina/§1 D ≤4.000]**; registrar medido.
- Rodas: rotação = distância ÷ raio, por código; sem clipe até spike **[NV — síntese §13]**.
- Dimensões **[NV proposta]**: roda Ø1,1 m; caçamba 2,0 × 1,2 × 0,55 m.
- Materiais PBR cor chapada; textura PNG ≤512² embutida opcional **[NV]**.

## 5. Caminho de produção

1. **Original em Blender** — nenhum pacote verificado ao vivo nesta sessão traz carroça de carga com rodas por distância p/ o Delta **[NV]** (síntese §3.6 prefere original; subsistema de tração indefinido).
2. Referência negativa útil: kkyqr City lista veículos — bicicleta, caminhões, ônibus, táxi, carros **[EV — https://kkyqr.itch.io/low-poly-city-kit]** — **não há carroça** na lista da página; arquivo interno de qualquer candidato **[NV]**. Kenney Watercraft/veículos não verificados ao vivo nesta sessão **[NV]** — não afirmar cobertura sem auditar kenney.nl.
3. Linguagem de tábua/saco pode reusar o inventário de caixotes do posto de coleta (outro ID) — composição, não cópia de malha alheia.
4. Greybox: caixa+2 cilindros procedurais com pivô já nomeado.

## 6. Licença e proveniência (ação obrigatória)

Original do projeto → manifesto síntese §11 completo antes de `assets/`.
Se um candidato CC0 externo aparecer na auditoria futura: licença na página do
detentor + snapshot datado em `LICENSES/` + linha no manifesto; até lá, **não**
declarar fonte CC0 para este asset. QAL/BY-SA/NC/ND = fora do pacote.

## 7. Acessibilidade e localização

Carga×vazia e em-movimento×parada lidos por forma+rotação, sem depender de cor de
carga; HUD pt-BR "[caravana interceptada]" / som de rodas redundante (bloco áudio).
Nenhum texto na carroça; glifos pt-BR do HUD **[NV]** até auditoria de fontes.
Escala 200% de UI não muda a malha; marcador no mapa (forma+rótulo) fora deste asset.

## 8. QA — critérios de aceitação (checáveis)

- [ ] glTF-Validator limpo nos 4 GLBs de veículo; zero extensões proibidas.
- [ ] Tris dentro dos tetos (medido); pivôs das rodas conferidos em engine (giro exato por distância, sem deslizamento visível a 5 m/s **[NV]** velocidade de referência).
- [ ] Troca vazia↔cheia sem pop de escala (screenshot nativo `--minimizado`).
- [ ] Varal termina sem animal — conferência visual registrada.
- [ ] Manifesto + proveniência original arquivados.

## 9. Riscos, alternativas e pendências [NV]

- **Subsistema de tração indefinido** (quem puxa? PNJ? automático?) — síntese marca **[NV subsistema]**; este asset foi desenhado p/ não depender da resposta (varal vazio), mas Delta-4/Delta-5 podem exigir condutor depois (bloqueio parcial).
- Carrinho pode ser cortado p/ P2 sem bloquear o Delta (carroça é o alvo de gameplay).
- Se rodas por distância patinarem em teste, fallback: rotação por velocidade do nó (erro pequeno em câmera de jogo) **[NV]**.
