# 060 — VFX de impacto corpo-a-corpo (`atacar_forte`): recuo + poeira/lasca no contato

> Briefing de asset — Insurgência. TODAS as seções (template `_TEMPLATE-briefing.md`).
> Base: síntese §4 + GDD §4.2/§13.4. **[EV]** visto ao vivo 12/12/2026 · **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 060__vfx-impacto-corpo-a-corpo |
| Asset (pt-BR) | VFX de impacto corpo-a-corpo — recuo seco, poeira/lasca no ponto de contato, sem arco luminoso |
| Categoria | vfx |
| Onda de criação | bloco 055–066 |
| Prioridade | P0 |
| Depende de | clipe `hit`/ataque forte (030–035) · spike de eventos de animação · 056 (poeira/lasca) |
| Bloqueia | leitura de combate corpo-a-corpo (ajuda 058/062) |
| Impacto no jogador | legibilidade de gameplay (acerto/erro/alcance) |
| Esforço estimado | S — recuo procedural + burst curto reaproveitado de 056; sem textura nova |
| Estado no repo hoje | ausente **[EV local, síntese §0.2]** |

## 1. Objetivo e papel no jogo

Ler em 1 frame se o golpe conectou: recuo do alvo na direção do golpe + poeira/lasca no contato,
disparados pelo **evento de animação** no frame de contato (não pelo swing). Liga: `atacar_forte`
(30 Fôlego, 10 de dano, 2m, combate 90t **[EV síntese §4/sim]** — valores [HIPÓTESE] de protótipo)
e GDD §10.5 **[EV]**. Sem isto: golpe erra/acerta sem feedback (demo de combate ilegível).
Fallback: recuo procedural do avatar + burst de 056 no ponto do alvo.

## 2. Direção

Contato físico: poeira do chão/roda do alvo + lasca se o alvo é material; corpo recua e gira leve.
Paleta = material do alvo, dessaturada. LOCK: nenhum arco luminoso, nenhuma trilha de arma,
nenhum "slash" de energia. EXCLUDES: sangue/gore (queda/dano sem gore — convenção síntese §2.1),
número flutuante sobre a cabeça como VFX principal (HUD pode ter, VFX não).

## 3. Entregáveis (lista fechada)

1. `vfx/impacto/contato_poeira` — burst billboard no ponto de contato (≤18 partículas).
2. `vfx/impacto/lasca_contato` — 2–5 lascas-mesh na direção do golpe (alvo material).
3. `vfx/impacto/recuo_corpo` — deslocamento procedural 0,12m + torção, decaimento 180ms.
4. `vfx/impacto/erro_whiff` — deslocamento de ar mínimo no erro (≤4 billboards, sem lasca).

## 4. Especificações técnicas

- Bevy 0.20.1 **[EV síntese §0.3]**; evento de clipe (`AnimationEvent`) dispara no contato **[EV Bevy]**;
  API exata na 0.20.1 pinada **[NV até spike]** — fallback timer do clipe.
- Emissor: ponto de contato = alvo a 2m do atacante, altura do tronco.
- Partículas: poeira **billboard** (textura radial de 055/056); lasca = **malha** instanciada.
- Vida/movimento: poeira 0,25–0,5s; lasca balística curta (pousa/ some em ≤0,6s);
  recuo sem overshoot elástico de desenho (amortecido).
- Orçamento: **≤23 partículas por golpe; 10 golpes/s simultâneos = 230 [proposta de arte, NV medição]**.
- Afirmação física: nenhuma externa além do contato/recuo observáveis — sem URL física própria;
  o disparo por evento é **[EV]** no exemplo oficial (URL §5).

## 5. Caminho de produção

1. Spike de evento de animação (clipe de golpe 030–035) → emitir burst/recuo no contato.
2. Reusar emissor de poeira de 056 parametrizado por material do alvo.
3. Recuo como sistema do cliente sobre o espelho (nunca no `sim`/hash — síntese §6).

Bevy oficial **[EV]**: eventos de animação —
https://github.com/bevyengine/bevy/blob/main/examples/animation/animation_events.rs ·
transparência p/ fade do burst — https://github.com/bevyengine/bevy/blob/main/examples/3d/transparency_3d.rs

## 6. Licença e proveniência

Original procedural (textura radial de 055) → manifesto §11 síntese. Hanabi não é necessário aqui
(burst CPU basta) — se migrar: MIT OR Apache-2.0 **[EV]** https://raw.githubusercontent.com/djeedai/bevy_hanabi/main/Cargo.toml — **[NV spike 005]**.

## 7. Acessibilidade e localização

Legenda equivalente: `[impacto — golpe conectado]` / `[impacto — errou]` no log de combate (opcional,
configurável); informação principal (PV) já está no HUD. Daltonismo: recuo é forma/movimento, não cor.
Reduzir movimento: recuo ≤0,04m, burst vira fade. Sem flash (fotossensibilidade).
pt-BR: nenhum termo estrangeiro no material final além do glossado em 055, se usado.

## 8. QA — critérios de aceitação

- [ ] Burst/recuo só no frame de contato (evento), nunca no início do swing — captura em câmera lenta.
- [ ] ≤23 partículas/golpe medido em engine **[proposta, NV medição]**.
- [ ] Nenhum arco/trilha luminoso em nenhuma captura (checklist §2).
- [ ] Erro ≤2m não gera lasca; acerto com escudo (058) gera poeira no escudo, não no corpo.
- [ ] Zero alteração no hash do `sim` (VFX só no cliente).

## 9. Riscos, alternativas e pendências [NV]

- Evento de clipe na 0.20.1 **[NV]** → fallback por proximidade no tick do espelho (2m, mesma janela do sim).
- Alvo em escada/declive: recuo pode atravessar geometria **[NV]** → clamp por altura do terreno.
- Taxa de golpes alta (multidão) estoura orçamento **[proposta, NV]** → LOD: acima de 4 impactos/frame, só recuo.
