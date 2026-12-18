# 064 — VFX de vapor de máquinas (jato cônico + vão transparente junto ao bocal)

> Briefing de asset — Insurgência. TODAS as seções (template `_TEMPLATE-briefing.md`).
> Base: síntese §4 + GDD §4.2/§13.4. **[EV]** visto ao vivo 12/12/2026 · **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 064__vfx-vapor-maquinas |
| Asset (pt-BR) | VFX de vapor — pluma de condensado cônica com vão invisível junto ao bocal |
| Categoria | vfx |
| Onda de criação | bloco 055–066 |
| Prioridade | P1 |
| Depende de | máquina operando/parada (040–051) · caldeira/válvula (100–110) · spike 005 p/ densidade **[NV spike 005]** |
| Bloqueia | ambiente Industrial vivo (máquina "respirando") sem virar poluição visual |
| Impacto no jogador | imersão + legibilidade de estado (operando × parada) |
| Esforço estimado | M — emissor cônico parametrizado + vão por distância ao bocal |
| Estado no repo hoje | ausente **[EV local, síntese §0.2]** |

## 1. Objetivo e papel no jogo

Ambiente material: máquina quente exala vapor que **só vira nuvem branca depois de se afastar
do bocal** (o trecho inicial é vapor invisível). Liga: máquina operando (§3.2 síntese **[EV]**),
Industrial §13.3 do GDD (máquinas em ciclo, vapor **[EV GDD]**) e o corte de vapor na sabotagem
(062). Sem isto: fábrica morta e, pior, nuvem colada no bocal (física errada).
Fallback: cones billboard procedurais CPU com vão fixo.

## 2. Direção

Pluma **cônica** saindo do bocal, branca e densa a 0,3–1,5m, rareando e subindo depois;
**vão transparente de ~0,15m junto ao bocal** (assinatura física §5). Sem halo, sem brilho.
LOCKS: vão sempre presente; cor = branco de condensado sobre fundo, sem tintura de facção.
EXCLUDES: feixe de gelo, nuvem mágica, vapor colorido, "fumaça de desenho" saindo da chaminé como névoa contínua igual.

## 3. Entregáveis (lista fechada)

1. `vfx/vapor/pluma_conica` — emissor billboard cônico (leque 12–20°) do bocal.
2. `vfx/vapor/vao_bocal` — zona sem partícula nos primeiros ~0,15m (máscara de emissão por distância).
3. `vfx/vapor/deriva_subida` — após 1,5m: deriva de vento + subida lenta, vida total 2–4s.
4. `vfx/vapor/corte_sabotagem` — pluma some em ≤0,5s quando a máquina para (liga 062).

## 4. Especificações técnicas

- Bevy 0.20.1 **[EV síntese §0.3]**; vapor = **billboard** radial (textura de 055, variante mais suave).
- Emissor: bocal nomeado da máquina (socket), direção do eixo do bocal; velocidade axial 2–5 m/s decaindo.
- Vida/movimento: partícula **nasce invisível** (alpha 0) e ganha alpha ao entrar na zona de condensação,
  depois perde — modela o vão. Vida 2–4s; arrasto alto (pluma perde momento rápido).
- Orçamento: **≤140 billboards vivos/bocal; ≤4 bocais simultâneos = 560 [proposta de arte, NV medição]**.
- Física **[EV]** (§5): a nuvem branca é feita de gotículas de vapor condensado; entre o bocal e a
  nuvem há vapor supersaturado transparente; a forma da pluma varia (cônica/elíptica) com fluxo/temperatura.

## 5. Caminho de produção

1. Emissor procedural com alpha por distância ao bocal (vão) — sem shader novo no MVP se possível **[NV]**.
2. Máquina greybox (040–051) fornece o bocal; calibragem visual em engine.
3. Corte de vapor ligado ao estado operando/parada do espelho (reusa 062 §4).

Fontes físicas **[EV, 12/12/2026]**:
- IOPscience (J. Physics Conf. Series): plumas de jato de vapor sônico observadas em formas cônica e
  elíptica, controladas por fluxo de massa e temperatura —
  https://iopscience.iop.org/article/10.1088/1742-6596/147/1/012079
- IOPSpark (Institute of Physics, demo "Jet of steam from a boiling flask"): a nuvem branca são
  gotículas; o vão transparente junto ao jato é vapor supersaturado que ainda não condensou —
  https://spark.iop.org/jet-steam-boiling-flask
- DE (DLR, dissertação sobre condensação): condensação e crescimento de gotículas a partir de vapor —
  https://elib.dlr.de/196244/1/ELIB-Eintrag-2024-NiehausK-196244-Dissertation.pdf
- Bevy oficial **[EV]**: https://github.com/bevyengine/bevy/blob/main/examples/3d/transparency_3d.rs

## 6. Licença e proveniência

Original procedural → manifesto §11 síntese. Hanabi (se a pluma migrar p/ GPU):
MIT OR Apache-2.0 **[EV]** https://raw.githubusercontent.com/djeedai/bevy_hanabi/main/Cargo.toml — **[NV spike 005]**.

## 7. Acessibilidade e localização

Legenda equivalente: nenhuma informação só no vapor — estado da máquina está no HUD/ícone (062).
Vapor nunca esconde o alvo: teto de opacidade 0,6 **[proposta, NV]** e vão livre no bocal.
Reduzir movimento: deriva desligada (pluma curta). Daltonismo: n/a (branco neutro).
pt-BR: glossar "condensado (gotículas formadas do vapor ao esfriar)" na 1ª ocorrência, se for ao material final.

## 8. QA — critérios de aceitação

- [ ] Vão transparente visível junto ao bocal em captura nativa (§2 LOCK).
- [ ] Pluma cônica, não cilindro/nuvem esférica colada.
- [ ] ≤140 billboards/bocal medidos em engine **[proposta, NV medição]**.
- [ ] Corte ≤0,5s quando a máquina para (062); nenhum vapor com máquina fria **[NV até 040–051]**.
- [ ] Nenhum brilho/aura; opacidade nunca tampa a silhueta do Artesão em sabotagem.

## 9. Riscos, alternativas e pendências [NV]

- Alpha por distância pode exigir shader **[NV]** → fallback: emitir já afastado (vão geométrico).
- Vento ambiente não existe no sim **[NV]** → deriva procedural do cliente apenas.
- Bocais pequenos demais (<5cm) somem à distância **[NV]** → escala mínima visual do emissor **[proposta, NV]**.
