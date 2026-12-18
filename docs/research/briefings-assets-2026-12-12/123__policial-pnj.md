# 123 — Policial PNJ (referência Townsfolk, insígnia refeita)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 123__policial-pnj |
| Asset (pt-BR) | Policial PNJ (autoridade de ilha, uniforme funcional genérico) |
| Categoria | personagem |
| Onda de criação | bloco 120–131 |
| Prioridade | P1 |
| Depende de (IDs) | 001 (direção de arte), 003 (spike animação glTF no Bevy), 030 (RI-HUM-01 — comparação de rig), 120 (padronização Corporação) |
| Bloqueia (IDs) | — |
| Impacto no jogador | legibilidade de gameplay + identidade (autoridade da ocupação legível sem copiar corporação real) |
| Esforço estimado | M — contingente à decisão editorial sobre Townsfolk e ao spike no Bevy |
| Estado no repo hoje | ausente (guardas/PNJ sem representação visual — síntese §0.2 [EV local]) |

## 1. Objetivo e papel no jogo

PNJ (personagem não-jogador, GDD §10.1) de autoridade nas ilhas ocupadas (GDD §9.1: ilha Latente tem "PNJs neutros"; guardas da ilha 4→8 são P0/P1 na síntese §2.4, este briefing é o Policial nomeado da tabela). Função de presença/patrulha e contraste visual com os Súditos da Comuna. Sem modelo próprio, cai-se no guarda genérico de 070–079 — aceitável como greybox. Sistema ligado: Desafios de Ilha (§9.1) e Espalhar Rumores do Agitador (§10.4 E, confunde defensores comuns por 4 s).

## 2. Direção (visual/sonora/de conteúdo)

**Uniforme funcional genérico, sem insígnia real**: farda de peça única padronizada, boné/viseira genéricos, rádio de ombro como prop-assinatura, apito — **nenhum distintivo, brasão, patente visível ou cor de força real**; revisão de marcas **[NV]** por asset. Silhueta vertical padronizada (família Corporação de 120), distinta do Guerreiro-milícia por não carregar escudo. LOCKS: proporção de adulto ~1,5–1,85 m, paleta sóbria de ocupação. EXCLUDES: insígnia real (explícito), arma de fogo em destaque (o jogo é corpo a corpo material, GDD §10), estereótipo de "policial violento" como essência (GDD §13.5), texto legível de IA.

## 3. Entregáveis (lista fechada)

- Corpo+uniforme do Policial PNJ — alvo 2.900–4.200 tris [EV Townsfolk, ver §5] / teto do projeto ≤4.500 tris (síntese §2.4)
- Boné/viseira genérico (prop separada, socket `Headwear`, sem insígnia)
- Rádio de ombro com antena curta (prop separada, socket `Tool_L`/`Belt`) — reutiliza a ideia do prop "Radio" do Townsfolk [EV §5]
- Apito no cordão (prop separada, socket `Belt_R`)
- Faixa geométrica de autoridade (peça física padronizada, família 120)
- Clipe `patrol_walk` (retarget ou original a partir de `walk`)
- Clipe `radio_call` original (mão ao rádio, loop curto)
- Clipe `alarm_gesture` original (gesto de alerta, sem root motion)
- Clipe `idle_orchestrado` — `idle` + `block` reaproveitados de 031, sem escudo

## 4. Especificações técnicas

- `.glb` sem Draco/meshopt, PNG embutido (síntese §0.3 [EV]); fonte Townsfolk declara GLB com clipes e textura embutida [EV §5].
- Townsfolk: rig de 23 ossos com nomes estilo Mixamo, 1 malha por personagem ~2.900–4.200 tris, adultos ~1,5 m [EV §5] — confrontar com RI-HUM-01 (21–25 ossos, síntese §2.1) no spike 003.
- Teto de tris do projeto para guardas/policial: ≤4.500 (síntese §2.4); textura ≤2048².

## 5. Caminho de produção

1. **Decisão editorial pendente [NV]**: o Townsfolk verificado é feito por IA (a página declara: meshes/rigs/animações gerados por Claude via código Blender, divulgação "AI Assisted" [EV] — https://leftitrunning.itch.io/animated-townsfolk ). A síntese §13.6 registra "provas de IA em pacotes recentes (Townsfolk…) = decisão editorial do projeto". Sem GO explícito, Townsfolk vira **só referência de proporção/prop**, e o Policial é modelado original sobre RI-HUM-01.
2. Se GO: baixar o tier que contém o Police Officer (a página declara o policial com rádio entre os 12 personagens e o tier Full pago [EV URL acima]) — **preço/licença de download [NV]** até snapshot da página de compra; **testar no Bevy 0.20.1 [NV]** (a página declara teste em Godot 4.7, não em Bevy [EV]).
3. Refazer insígnia: remover qualquer distintivo do modelo-fonte e modelar boné/faixa genéricos (§2) — nunca embarcar textura com brasão.
4. Clipes `radio_call`/`alarm_gesture` sempre originais (não existem no set Townsfolk de 7 clipes [EV]).
5. Alternativa de clipes: KayKit Character Animations (CC0 [EV] — https://kaylousberg.itch.io/kaykit-character-animations ).

## 6. Licença e proveniência (ação obrigatória)

- Townsfolk declara "Licence: CC0. Public domain… No credit needed" e selo Creative Commons Zero na página [EV] — https://leftitrunning.itch.io/animated-townsfolk . Mesmo assim, snapshot datado da página + arquivo de licença do download são obrigatórios antes de qualquer cópia (§11 da síntese).
- **[NV]** tier pago vs. starter gratuito: o starter gratuito declarado é Postman/Baker/Kid — o Policial consta no Full pago [EV §5]; custo e termos de aquisição **[NV]** até snapshot.
- **[NV]** revisão de marcas no modelo-fonte (insígnia, cores de força real) — refeita conforme §2 antes do embarque.
- Se a decisão editorial for NÃO usar IA: proveniência = obra original do projeto (Blender sobre RI-HUM-01), manifesto sem fonte externa de modelo.

## 7. Acessibilidade e localização

- Autoridade lida por silhueta (boné + rádio + faixa), nunca só cor do uniforme (daltonismo).
- Ícone de guarda (escudo+apito, síntese §2.6) — reaproveitar a família; escala 200%.
- Sem texto no modelo; rótulos de estado em pt-BR no HUD.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Decisão editorial (GO/NÃO-GO Townsfolk) registrada por escrito no manifesto.
- [ ] **Spike no Bevy 0.20.1 executado e registrado [NV→EV]**: importação do GLB, clipes tocando, escala em metros conferida.
- [ ] Nenhuma insígnia/marca real visível em zoom de inspeção (screenshot 3/4 + costas).
- [ ] Tris ≤4.500; glTF-Validator limpo; textura ≤2048².
- [ ] Distinguível do Guarda da ilha (070–079) e do Guerreiro (070–075) a 12 m.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** compatibilidade Townsfolk × Bevy 0.20.1 e custo/licença do tier Full.
- **[NV]** custo jurídico/reputacional de asset feito por IA em pacote FOSS (decisão editorial, síntese §13.6).
- Alternativa default (recomendada enquanto [NV]): Policial **original** sobre RI-HUM-01 usando Townsfolk apenas como referência de prop (rádio) e proporção — Townsfolk §5 [EV] documenta o prop Radio e a faixa de tris, sem embarcar o modelo.
