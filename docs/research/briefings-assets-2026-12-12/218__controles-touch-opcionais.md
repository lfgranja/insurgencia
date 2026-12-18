# 218 — Controles touch opcionais (P2 — futuro) (tela completa)

> Briefing de asset — Insurgência, 2026-12-12. Verificação web ao vivo em fontes
> primárias; **[EV]** = visto na fonte (com URL) · **[NV]** = não verificado.
> Base: síntese `docs/research/2026-12-12-assets-insurgencia.md` (§7.3) +
> GDD `docs/GDD - Insurgência.md` (§12.2 teclado/mouse + console **[SUPOSIÇÃO]**).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 218__controles-touch-opcionais |
| Asset (pt-BR) | Camada touch opcional (futura): botões de ação, alavanca virtual e gestos sobre a partida |
| Categoria | ui |
| Onda de criação | bloco 207–218 (telas completas) |
| Prioridade | **P2** |
| Depende de (IDs) | **pré-condição: decisão de portabilidade + seção de GDD para touch** · 010–024 (tokens/prompts touch) · 210 (liga/desliga) |
| Bloqueia (IDs) | nada hoje (canônico = teclado+mouse, GDD §12.2) |
| Impacto no jogador | acessibilidade (potencial) / legibilidade de gameplay |
| Esforço estimado | XL — a camada de sobreposição é M; mapear o esquema mouse-direito de §12.2 é redesign de input |
| Estado no repo hoje | ausente — cliente desktop; nenhum input touch, nenhuma camada sobreposta |

## 1. Objetivo e papel no jogo

Permitir jogar com toque **se e quando** o produto decidir suportar telas
touch. Hoje o esquema canônico é teclado+mouse (mover = botão direito/GDD §12.2)
e o console é **[SUPOSIÇÃO]** do GDD — touch **não aparece** no GDD §12.2.

**Pré-condições explícitas — bloqueantes:**
1. Decisão de plataforma/escopo registrada (touch vira requisito de produto, não
   "sobra de HUD"): nova subseção no GDD §12 com esquema touch aprovado.
2. Redesign do mover: o esquema atual é mouse-direito (clique no destino /
   manter repete o ponto). Equivalente touch (tocar no terreno = mover;
   arrastar ≠ mover) precisa de spike com jogadores — gesto de arrastar que
   vira deriva é o modo de falha clássico.
3. Orçamento de tela em retrato **[NV]**: HUD de §12.3 + botões touch competem
   pelo mesmo espaço; retrato pode exigir layout próprio (decisão na pré-condição 1).

**Wireframe textual (contêineres ancorados — nunca pixel absoluto):**

```text
Camada TOUCH (sobre a partida, só quando ligada no 210 — ÂNCORAS, sem px fixo)
├─ Contêiner CANTO-INFERIOR-ESQUERDO: alavanca virtual de mover (anel + manípulo)
├─ Contêiner CANTO-INFERIOR-DIREITO (grade 2×2 por token): Q · W / E · R (slots ≥ alvo touch)
├─ Contêiner BORDA-DIREITA-CENTRAL: Interagir/Canalizar (manter = canalizar, §12.2)
├─ Contêiner CANTO-SUPERIOR-DIREITO: Sinalizar sincronia (botão amplo; nunca cobre o contador 0/3)
└─ (País/Pause/Config: botões existentes ×44+ px servem sem redesenho — ver §4)
Prompts do dispositivo ativo: quando touch está ativo, rodapés mostram glifos touch
```

**Foco inicial e vizinhos.** Touch não usa foco por setas: tocar é o gesto. Mas
a regra das telas continua valendo — com touch ligado, Pause/Config (209/210)
recebem foco inicial normal e são operáveis por toque **e** por teclado/
controle ao mesmo tempo (dispositivos concorrentes, nunca excludentes).
Alavanca virtual é "focada" pelo primeiro dedo que pousa nela e liberada ao
soltar; segundo dedo simultâneo nos slots não pode roubar a alavanca.

**Prompts do dispositivo ativo (rodapé).** Com a camada ligada, prompts viram
glifos touch (Kenney Input Prompts lista "Touch gestures" **[EV]**
https://kenney.nl/assets/input-prompts ); desligada, voltam ao último
dispositivo físico. Alternância é manual no 210 (nunca inferir só do 1º toque
em partida — tocar pode ser gesto de jogo, não troca de dispositivo).

**Pilha (push/pop).** Camada transversal sobre a partida (como o cursor do
216): some sob Pause/Config (a pilha manda) e volta no `pop`. Ligar/desligar
no 210 não empilha nada (é preferência, §210).

**Estados.** *Vazio*: camada desligada = invisível (padrão hoje e até as
pré-condições serem cumpridas). *Carregando*: não se aplica. *Erro*: toque
não reconhecido pela janela **[NV pinada]** → fallback total para mouse/teclado
sem camada meio-ligada. *Conflito*: gesto de mover em cima de botão de slot →
o botão vence (alvo explícito > terreno) — regra a escrever em QA de toque.

## 2. Direção (visual/sonora/de conteúdo)

Botões de lona encerada com pictograma + keycap Q/W/E/R em texto (o slot touch
mostra a mesma habilidade do HUD, nunca um segundo vocabulário). LOCK: mesmos
tokens/ícones do HUD (§7.2); alavanca é anel de corda com manípulo de madeira.
EXCLUDES: botões translúcidos gigantes cobrindo o contador de sincronia (o
contador é o centro protegido do §12.3), joystick de mira de FPS (o jogo não
mira assim — mover é por destino).

## 3. Entregáveis (lista fechada)

1. Base da alavanca virtual (anel + manípulo) 2 arquivos (repouso/pressionado), por token de cor.
2. Botões de slot touch ×4 (Q/W/E/R) — montagem sobre o componente de slot do bloco 200–206, alvo ampliado por token touch.
3. Botão Interagir/Canalizar (manter) + botão Sinalizar sincronia ×2 montagens.
4. Glifos touch de rodapé (do pacote Kenney: gestos) + variante "desligado" (nenhum arquivo).
5. Layout retrato: **nenhum arquivo até a pré-condição 3 decidir** — desenhar retrato agora é inventar escopo.

## 4. Especificações técnicas

- Alvos touch mirando a faixa ≥44 CSS px (WCAG 2.5.5 Enhanced) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum (a página
  registra que a 2.5.5 usa 44×44) — o mínimo 2.5.8 (24×24) **[EV]** mesma URL é
  piso legal, não meta de toque.
- Gestos de ponteiro único e canceláveis (espírito WCAG 2.5.1/2.5.2 — sem exigir
  gesto multiponto para ação crítica) **[EV]** via Recomendação
  https://www.w3.org/TR/WCAG22/
- Kenney Input Prompts CC0 inclui **touch gestures** entre os glyph sets **[EV]**
  https://kenney.nl/assets/input-prompts
- Safe-area manual reforçada: notch recorta botão de canto (Bevy 0.20.1 sem
  safe-area API — síntese §7) **[EV via síntese]**.
- Widgets/foco das telas sob a camada seguem 209/210 e o padrão headless do
  crate **[EV]** https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/

## 5. Caminho de produção

1. **Gate zero:** decisão de produto + GDD §12 (touch) aprovados. Sem isso, este arquivo fica dormente.
2. Spike de mover por toque (tap-to-move vs alavanca) com jogadores não-técnicos.
3. Montar camada sobre tokens existentes; testar com retrato/pausa abertos.
4. Greybox = camada desligada (estado atual). Final só com as três pré-condições cumpridas.

## 6. Licença e proveniência (ação obrigatória)

- Glifos touch Kenney CC0 **[EV]** (URL acima) — snapshot+hash §11.
- Base de alavanca/botões originais ou tokens existentes; interinos CC BY 3.0 por item se houver (síntese §7.2).

## 7. Acessibilidade e localização

- Touch é **adicional**, nunca substituto: remapeamento (§12.4) e teclado/controle continuam completos.
- Botões com rótulo texto sob o pictograma (slot mostra Q/W/E/R + nome da habilidade ativa).
- Canalizar por manter continua cancelável ao soltar (GDD §12.2) — gesto touch não pode prender a ação.

## 8. QA — critérios de aceitação (checáveis)

- [ ] **Pré-condição:** camada permanece desligada/ausente até a decisão de produto + GDD touch existirem.
- [ ] Com camada ligada: mover, Q/W/E/R, interagir/canalizar e sincronia executáveis só por toque.
- [ ] Contador de sincronia e canalização legíveis com a camada ligada (nada coberto).
- [ ] Desligar no 210 some com a camada na hora (sem reiniciar).
- [ ] Emulador/janela touch na pinada 0.20.1 **[NV]** — teste em hardware real quando a pré-condição 1 passar.

## 9. Riscos, alternativas e pendências [NV]

- Suporte a eventos touch na pinada 0.20.1 e no cliente desktop atual **[NV]** — pode ser o bloqueador nº 1 do spike.
- Tap-to-move toca o terreno onde o jogador também quer sinalizar sincronia — colisão de gestos a resolver no spike, não no asset.
- Retrato presumido inviável para o HUD do §12.3 sem redesenho **[NV]** — retrato fora de escopo até decisão contrária.
- Alternativa honesta: nunca entregar touch. Este briefing existe para o custo ficar visível antes de prometerem touch.
