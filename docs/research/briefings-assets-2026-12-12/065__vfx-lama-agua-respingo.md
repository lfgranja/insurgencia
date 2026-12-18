# 065 — VFX de lama e água: anéis no passo + respingo balístico curto

> Briefing de asset — Insurgência. TODAS as seções (template `_TEMPLATE-briefing.md`).
> Base: síntese §4 + GDD §4.2/§13.4. **[EV]** visto ao vivo 12/12/2026 · **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 065__vfx-lama-agua-respingo |
| Asset (pt-BR) | VFX de lama/água — anéis concêntricos no passo, gotas que voam e caem, lama que gruda |
| Categoria | vfx |
| Onda de criação | bloco 055–066 |
| Prioridade | P1 |
| Depende de | tiles lama/poça/rio (080–095) · roda d'água c/ respingos (síntese §3.3) · spike 005 **[NV spike 005]** |
| Bloqueia | leitura de terreno molhado no Delta (**mover** com custo/estado) |
| Impacto no jogador | legibilidade de gameplay (terreno pisável × água × lama) + imersão |
| Esforço estimado | M — emissor de pé (anel+gotas) reaproveitável em roda d'água e pouso de ponte |
| Estado no repo hoje | ausente **[EV local, síntese §0.2]** |

## 1. Objetivo e papel no jogo

O pé confirma o terreno: em água rasa, anéis + gotas; em lama, puxão curto e respingo escuro;
na roda d'água, esguicho periódico. Liga: `mover` sobre tiles do Delta (síntese §1.4 **[EV]**),
roda d'água do aqueduto (Ø1,9m, 8 pás, "respingos" — síntese §3.3 **[EV como spec da síntese]**)
e pouso de lascas de ponte na água (056). Sem isto: andar na água = andar no seco (ilegiível).
Fallback: anéis procedurais em malha sem gotas.

## 2. Direção

Água: anéis claros finos que nascem no pé e expandem até apagar; gotas claras em arco curto.
Lama: respingo marrom **menor e mais grosso**, sem anel de água. Paleta por terreno (§13.3 Delta:
verde-pântano, barro, azul de água rasa **[HIPÓTESE GDD]**).
LOCKS: gotas obedecem gravidade e somem na superfície; anel nunca em lama seca.
EXCLUDES: auréola no pé, anel de energia, respingo que sobe em espiral mágica.

## 3. Entregáveis (lista fechada)

1. `vfx/lama_agua/anel_passo` — anel plano expansivo (0,1→0,5m, 0,6s) por passo em água.
2. `vfx/lama_agua/gotas_arco` — 4–10 gotas billboard/mesh curta em arco (≤0,5s de voo).
3. `vfx/lama_agua/respingo_lama` — 3–6 partículas escuras sem anel, por passo em lama.
4. `vfx/lama_agua/esguicho_roda` — pulso periódico na roda d'água (reusa gotas_arco, cadência da roda).

## 4. Especificações técnicas

- Bevy 0.20.1 **[EV síntese §0.3]**; anel = **malha** plana (expansão por escala); gotas = **billboard**
  (gotas grandes na roda: malha esférica instanciada **[proposta, NV]**).
- Emissor: ponto do pé no contato com a superfície (evento do clipe de passo **[NV até 030–035]**,
  fallback timer de passada).
- Vida/movimento: anel 0,6s; gota = projétil com gravidade, voo ≤0,5s, raio ≤0,6m;
  lama = projétil curto e pesado (1–2m/s) **[proposta de arte, NV medição]**.
- Orçamento: **por passo ≤1 anel + ≤10 gotas; 10 personagens = ≤110/intervalo de passada [proposta, NV medição]**.
- Física **[EV]** (§5): impacto de gota em líquido gera coroa (crown) e gotas secundárias em ms;
  escala do jogo é caricatural (passo, não chuva de alta energia) — direção, não simulação.

## 5. Caminho de produção

1. Anéis/gotas procedurais (malha+sprite radial) disparados pelo contato do pé no espelho.
2. Tile de terreno (080–095) fornece o tipo de superfície; sem tile = sem VFX (**[NV]** até lá).
3. Roda d'água: pulso por volta da roda (pivô nomeado, síntese §3.3).

Fontes físicas **[EV, 12/12/2026]**:
- J. Fluid Mechanics (drop impact): impacto gera coroa, ligamentos e gotas secundárias; gravidade e
  tensão superficial governam fases distintas — https://doi.org/10.1017/jfm.2023.701
- Bevy oficial **[EV]**: eventos de animação (contato do pé) —
  https://github.com/bevyengine/bevy/blob/main/examples/animation/animation_events.rs ·
  transparência (fade do anel) — https://github.com/bevyengine/bevy/blob/main/examples/3d/transparency_3d.rs

## 6. Licença e proveniência

Original procedural → manifesto §11 síntese. Hanabi (se gotas forem GPU):
MIT OR Apache-2.0 **[EV]** https://raw.githubusercontent.com/djeedai/bevy_hanabi/main/Cargo.toml — **[NV spike 005]**.

## 7. Acessibilidade e localização

Legenda equivalente: o **terreno** já é informação do minimapa/HUD; VFX nunca é a única fonte
(ícone de superficie no HUD ao entrar em água/lama **[NV até 200–206]**).
Reduzir movimento: anel vira marca estática breve, gotas desligadas. Daltonismo: água×lama por
anel×respingo (forma) + cor redundante. Escala 200%: anéis não cobrem o avatar vizinho.
pt-BR: nenhum termo novo no material final.

## 8. QA — critérios de aceitação

- [ ] Anel só em passo sobre água; respingo escuro só em lama (capturas pareadas).
- [ ] Gotas pousam na superfície (sem atravessar o plano da água) e somem por fade.
- [ ] ≤11 efeitos/passo contados em engine **[proposta, NV medição]**.
- [ ] Roda d'água esguicha em cadência visível da rotação (sem jato contínuo).
- [ ] Nenhum anel luminoso/aura no pé (§2).

## 9. Riscos, alternativas e pendências [NV]

- Tiles finais de lama/poça **[NV]** (080–095) → nasce sobre greybox de cor por tile.
- Superfície inclinada (talude molhado) pode flutuar o anel **[NV]** → projetar no plano local ou suprimir >20°.
- Hanabi × pin **[NV spike 005]** → CPU basta (orçamento pequeno).
