# 062 — VFX de sabotagem: faíscas balísticas com resfriamento + fumaça + óleo

> Briefing de asset — Insurgência. TODAS as seções (template `_TEMPLATE-briefing.md`).
> Base: síntese §4 + GDD §4.2/§13.4. **[EV]** visto ao vivo 12/12/2026 · **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 062__vfx-sabotagem-faiscas-fumaca |
| Asset (pt-BR) | VFX de sabotagem — faíscas de metal que caem e esfriam, fumaça, vazamento de óleo |
| Categoria | vfx |
| Onda de criação | bloco 055–066 |
| Prioridade | P1 |
| Depende de | máquina sabotável (040–051) · 055 (canalização) · spike 005 p/ fumaça GPU **[NV spike 005]** |
| Bloqueia | leitura da Greve (máquina parando) |
| Impacto no jogador | legibilidade de gameplay (máquina operando × sabotada × parada) + imersão |
| Esforço estimado | M — dois emissores (faísca-mesh curta + fumaça billboard) + estado de óleo estático |
| Estado no repo hoje | ausente **[EV local, síntese §0.2]** |

## 1. Objetivo e papel no jogo

Mostrar a máquina sendo danificada por ação manual: faíscas durante o trabalho, fumaça ao
descontrolar, óleo escorrendo quando para. Liga: no GDD, Sabotar Maquinário (tarefa da Greve, 8s)
e Sabotagem Estrutural R do Artesão (4s, 600 de dano, 8s inativa **[EV GDD §10.2]**); no sim
protótipo o comando é `vandalismo` **[EV sim `origin/dev`]** (NÃO "sabotagem" — reconciliar nome
na implementação). Sem isto: máquina para sem causa visível (síntese §3.2 exige os 3 estados).
Fallback: fumaça CPU + correia solta da malha, sem faíscas.

## 2. Direção

Faísca = cavaco de metal incandescente: nasce quente (brilho de corpo quente — fonte física),
voa em parábola com arrasto, **esfria e apaga** (branco→laranja→vermelho→escuro), pousa.
Fumaça = billboard cinza subindo do ponto danificado, depois rareando quando a máquina para.
Óleo = mancha escura brilhante (reflexo de sol/lâmpada, fonte física) sob a máquina.
LOCKS: brilho só da faísca quente; fumaça sem cor de poder. EXCLUDES: fonte de faíscas infinita,
raios, brilho em volta da máquina, "explosão" sem causa.

## 3. Entregáveis (lista fechada)

1. `vfx/sabotagem/faisca_balistica` — emissor de faíscas-mesh curtas (tracinho alongado) com resfriamento por cor.
2. `vfx/sabotagem/fumaca_ponto` — billboard de fumaça no ponto de dano (vida 1,5–3s).
3. `vfx/sabotagem/oleo_vazado` — mancha de óleo no chão (fade com a reparação **[NV]**).
4. `vfx/sabotagem/parada_seca` — quando para: faísca/fumaça cortam em ≤0,5s (loop de som → 0, síntese §5.1 **[EV como proposta]**).

## 4. Especificações técnicas

- Bevy 0.20.1 **[EV síntese §0.3]**; faísca = **malha curta instanciada** (alongada na velocidade);
  fumaça = **billboard** radial; óleo = malha plana no chão.
- Emissor faísca: ponto ferramenta↔metal, cone voltado à gravidade (chuva curta de cavacos);
  velocidade 2–8 m/s **[proposta, NV medição]**.
- Vida/movimento (faísca): voo 0,3–1,2s com gravidade + arrasto; cor por temperatura decrescente
  (física **[EV]**, §5: cavaco aquece por oxidação e depois esfria por convecção/radiação;
  partículas maiores viajam mais longe e brilham menos a jusante). Fumaça sobe 0,5–1,5 m/s e deriva.
- Orçamento: **faíscas ≤90 vivas + fumaça ≤120 billboards por máquina [proposta de arte, NV medição]**.
- Som diegético junto (metal/vapor) sempre com legenda equivalente (GDD §13.4 **[EV]**).

## 5. Caminho de produção

1. Faísca procedural (malha 2 triângulos alongados) + curva de cor por idade (sem textura).
2. Fumaça: textura radial de 055 reusada, emissor contínuo enquanto sabotando/parada quente.
3. Óleo: plano fino com cor escura + roughness baixa (reflexo) — material do cliente, sem download.

Fontes físicas **[EV, 12/12/2026]**:
- ScienceDirect (J. Materials Processing Technology): faíscas de retificação nascem de cavacos quentes
  que reagem com oxigênio; a temperatura sobe logo após sair da zona e depois cai; no estudo, queima
  detectada quando a faísca passou de 900°C —
  https://www.sciencedirect.com/science/article/abs/pii/S0924013698004087
- Bevy oficial **[EV]**: https://github.com/bevyengine/bevy/blob/main/examples/3d/transparency_3d.rs ·
  https://github.com/bevyengine/bevy/blob/main/examples/animation/animation_events.rs

## 6. Licença e proveniência

Original procedural → manifesto §11 síntese. Fumaça GPU via Hanabi (opcional): MIT OR Apache-2.0 **[EV]**
https://raw.githubusercontent.com/djeedai/bevy_hanabi/main/Cargo.toml — **adoção [NV spike 005]**.

## 7. Acessibilidade e localização

Legenda equivalente: `[máquina sabotada — faíscas]` / `[máquinas param]` (síntese §5.2 **[EV como modelo]**)
+ ícone de estado da máquina no HUD. Daltonismo: estado lido por faísca/fumaça/óleo (forma), não só por cor quente.
Reduzir movimento: faíscas viram pontos fixos com fade curto. Sem flash estroboscópico (taxa limitada na §4).
pt-BR: glossar "cavaco (fragmento de metal arrancado)" na 1ª ocorrência do material final.

## 8. QA — critérios de aceitação

- [ ] Faísca nasce quente e apaga ao pousar/esfriar — nunca some quente no ar sem pouso.
- [ ] Parada: faísca+fumaça cortam ≤0,5s após o fim da sabotagem no espelho.
- [ ] ≤90 faíscas + ≤120 billboards/máquina medidos em engine **[proposta, NV medição]**.
- [ ] Nenhuma faísca além de 3m do ponto (alcance visual) **[proposta, NV]**; nenhuma aura na máquina.
- [ ] `vandalismo` (sim) × Sabotagem (GDD): divergência de nome registrada no manifesto **[NV reconciliação]**.

## 9. Riscos, alternativas e pendências [NV]

- Nome do comando diverge sim×GDD **[NV]** → VFX lê "máquina em dano", não o nome da ação.
- Fumaça densa pode esconder o Artesão **[NV]** → teto de opacidade 0,55 **[proposta, NV]**.
- Hanabi × pin **[NV spike 005]** → fumaça CPU com metade da densidade.
