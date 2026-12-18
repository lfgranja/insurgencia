# 108 — Marco de rota temporária (Aliança Mercantil)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 108__marco-rota-temporaria |
| Asset (pt-BR) | Marco de rota temporária (sinalizador físico de passagem aberta) |
| Categoria | prop |
| Onda de criação | bloco 100–110 (props P1 completos) |
| Prioridade | P1 |
| Depende de (IDs) | bloco 087–094 (ambiente Delta: ilhas neutras/água) · bloco 010–024 (ícones/HUD de rota, quando existir) · bloco 003–007 (pipeline/manifesto/QA) |
| Bloqueia (IDs) | feedback visual de Estabelecer Rotas Comerciais (Delta-2) e do pulso de Confluência (Delta-5) |
| Impacto no jogador | legibilidade de gameplay (rota aberta×expirada legível no mundo, sem depender só do minimapa) |
| Esforço estimado | S — poste+placa+flâmula com 3 estados por malha; sem articulação além da flâmula |
| Estado no repo hoje | ausente — nenhum visual no cliente procedural; só `assets/fonts/` existe em `assets/` **[EV local]** |

## 1. Objetivo e papel no jogo

A Aliança Mercantil **Estabelece Rotas Comerciais** (GDD §10.7 W): abre passagem
temporária entre ilhas neutras (na tabela do Delta, GDD §8.4 Delta-2: nova rota por
60 s, expira se ninguém pagar 2 Ouro; ao expirar, a ponte de Delta-3 cai junto).
O marco é o sinal físico plantado na margem: fincado quando a rota abre, murchando
quando expira. Síntese §3.6 lista "marco de rota temporária" em P1/P2
("sem animal modelado" vale p/ o conjunto de mobilidade). Se ausente: greybox =
poste sem placa — o jogador não sabe se a rota está aberta nem quanto falta.

## 2. Direção (visual/sonora/de conteúdo)

Silhueta: poste de madeira de 1,8 m com placa entalhada (setas duplas de travessia),
flâmula de pano no topo, base de pedra; estado aberto = flâmula estendida + placa
virada p/ o canal; expirando = flâmula caída e placa inclinada. Paleta Delta/neutra
(sem cor de facção — rota é da Aliança, mas o marco sinaliza caminho, não território).
LOCKs: forma da placa (setas opostas) constante nos estados; flâmula nunca é bandeira
de facção. EXCLUDES: placa com texto em IA/nome real de empresa, poste de sinalização
urbana moderna, energia/brilho mágico, símbolo pirata.

## 3. Entregáveis (lista fechada)

1. `marco_rota_aberta.glb` — poste fincado, placa nivelada c/ setas entalhadas, flâmula estendida.
2. `marco_rota_expirando.glb` — flâmula murcha, placa inclinada ≈15° **[NV proposta]** (últimos segundos da rota).
3. `marco_rota_fechada.glb` — poste tombado/placa abaixada, flâmula enrolada (rota expirada, caminho fechado).
4. `marco_rota_flamula.glb` — só o pano (nó `flamula` com pivô p/ onda procedural) ou embutido nomeado **[NV]** decidir na modelagem.
5. Colisão: poste fino — dispensar proxy de malha; colider de código **[NV]**.

## 4. Especificações técnicas

- `.glb` glTF 2.0, Y-up, origem na base do poste; sem Draco/meshopt/quantização/extensões de textura **[EV — síntese §0.3]**.
- ≤300 tris/estado (prop simples) **[EV referência — síntese §3 <500]**.
- Dimensões **[NV proposta]**: poste 1,8 m, placa 0,7 × 0,35 m; setas entalhadas como geometria (baixo-relevo), não textura com texto.
- Onda da flâmula por código/6 segmentos c/ pivô se reusar o mastro de bandeiras (síntese §3.6) **[NV]** — ou estática nos 3 estados (plano A, mais barato).
- Materiais PBR cor chapada; sem textura necessária **[NV]**.

## 5. Caminho de produção

1. **Original em Blender** — nenhum pacote verificado cobre "marco de rota temporária" do Delta **[NV]**; é prop-contexto nosso (síntese §3.6), não peça de catálogo.
2. Referência de linguagem apenas: kkyqr lista "placa educativa de beira de rio" e "cerca de madeira" **[EV — https://kkyqr.itch.io/low-poly-city-kit]** — mobiliário de margem em outro idioma visual (cidade); arquivo interno **[NV]**, não embarcar.
3. Greybox: poste+caixa procedural com os 3 estados já trocáveis por sistema.

## 6. Licença e proveniência (ação obrigatória)

Original do projeto → manifesto síntese §11 completo antes de `assets/`
(`id … verificacao{...}`). Sem embarque de terceiros neste briefing; se um dia
houver peça kkyqr/Kenney: CC0 na página do detentor **[EV — https://kkyqr.itch.io/low-poly-city-kit
/ https://kenney.nl/support]** + snapshot datado + linha no manifesto; interno **[NV]**.
QAL/BY-SA/NC/ND = fora do pacote.

## 7. Acessibilidade e localização

Estado por **forma** (flâmula estendida×murcha×enrolada; placa nivelada×inclinada×
tombada) — nunca só por cor; contador regressivo vai no HUD (texto pt-BR + número),
não na placa. Setas entalhadas dispensam leitura. Glifos do HUD **[NV]** até
auditoria de fontes; escala 200% mantida no HUD/mapa (forma+rótulo, síntese §7.2).

## 8. QA — critérios de aceitação (checáveis)

- [ ] glTF-Validator limpo nos 3 estados; ≤300 tris medido/estado.
- [ ] Teste cego de silhueta: 3 estados distinguíveis a 15 m sem HUD (captura nativa `--minimizado`).
- [ ] Troca aberta→expirando→fechada sincronizada ao timer do sim (não ao relógio da malha).
- [ ] Manifesto + proveniência original arquivados.

## 9. Riscos, alternativas e pendências [NV]

- **Duração divergente nas fontes:** GDD §8.4 fala em rota de **60 s** (2 Ouro p/ renovar) **[EV — GDD §8.4]**; a habilidade W (§10.7) **[HIPÓTESE]** fala em 20 s/10 Ouro por travessia — reconciliar antes de casar o estado "expirando" (faixa final) ao timer **[NV decisão de design]**.
- Âncora do sim (`origin/dev` × checkout — síntese §0.1) pode já ter constante própria **[NV]**.
- Flâmula animada (onda) só se o sistema de bandeiras (outro ID) estiver pronto; plano A é estático.
