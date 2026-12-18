# 055 — VFX de canalização genérica (ferramenta no alvo + poeira em pulsos + anel de giz)

> Briefing de asset — Insurgência. Preencher TODAS as seções (template `_TEMPLATE-briefing.md`).
> Base: síntese `docs/research/2026-12-12-assets-insurgencia.md` §4 + GDD §4.2/§13.4.
> Marcação: **[EV]** = visto na fonte ao vivo em 12/12/2026 (URL) · **[NV]** = não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 055__vfx-canalizacao |
| Asset (pt-BR) | VFX de canalização genérica — efeito material de trabalho contínuo (não é "cast" mágico) |
| Categoria | vfx |
| Onda de criação | bloco 055–066 (VFX materiais) |
| Prioridade | P0 |
| Depende de | spike 005 partículas (`bevy_hanabi` × CPU **[NV spike 005]**) · spike de eventos de animação · biblioteca de clipes de trabalho (030–035) · shader/anel diegético de progresso **[NV]** |
| Bloqueia | legibilidade de toda canalização (056, 057, 062) e barra HUD de canalização (010–024) |
| Impacto no jogador | legibilidade de gameplay (estado "trabalhandoagora/interrompido") + imersão materialista |
| Esforço estimado | M — 1 emissor reaproveitável + anel de giz + 2 estados (contínuo/interrompido), sem textura nova além da radial |
| Estado no repo hoje | ausente — categorias animação/partículas vazias no cliente procedural **[EV local, síntese §0.2]** |

## 1. Objetivo e papel no jogo

Feedback visual de QUE um jogador está executando uma ação material contínua sobre um alvo,
QUANTO falta e SE foi interrompido. Liga em TODAS as canalizações do sim (`origin/dev`):
`coletar_materiais` (180t), `coletar_ponto`, `construir_barreira`/`construir_ponte`,
`propaganda`/`propaganda_no` (conversão 120t), `escudo` (0,3s GDD — quase sem canalização),
`analise_materialista`, `vandalismo` (protótipo) e, no GDD: Organizar Célula 6s **[EV GDD §8.x]**,
Sabotar Maquinário 8s / Sabotagem Estrutural 4s, Plano Mestre 3s, construir barricada 1,5s.
Sem isto: canalização só existe na barra de HUD; o mundo não mostra trabalho em curso.
Fallback greybox: anel de giz procedural em código (malha) + pulsos de poeira como esferas
`Mesh3d` CPU, sem Hanabi.

## 2. Direção (visual/sonora/de conteúdo)

Silhueta: ferramenta do papel encostada no alvo (martelo/enxada/prancheta) + poeira cinza-clara
saindo do ponto de contato em pulsos ritmados pelo trabalho. Paleta: poeira = cor do material
trabalhado (madeira/terra/concreto), dessaturada; anel de giz branco-quebrado no chão Ø1,6m
(síntese §4) como "relógio diegético" — o arco do anel se fecha com o progresso.
Brilho só com fonte física (metal quente/lâmpada/sol).
LOCKS: causa visível (ferramenta↔alvo), progresso legível sem texto, interrupção = efeito some
em ≤0,8s (síntese §7.3). EXCLUDES: aura, anel de energia, feixe, partículas subindo em espiral
mágica, cor de "poder" por função, texto em textura.

## 3. Entregáveis (lista fechada)

1. `vfx/canalizacao/emissor_poeira_trabalho` — emissor billboard (textura radial original) em pulsos.
2. `vfx/canalizacao/anel_giz` — malha anel Ø1,6m com arco de progresso por material (plano fino).
3. `vfx/canalizacao/estado_continuo` — loop enquanto `Mundo` reporta canalização ativa.
4. `vfx/canalizacao/estado_interrompido` — poeira cessa + anel apaga em ≤0,8s + estalo sonoro 0,3s (GDD §13.4) **[EV]**.
5. `vfx/canalizacao/anel_giz_simples` — variante greybox procedural (sem textura) p/ spike.

## 4. Especificações técnicas

- Formato Bevy 0.20.1 **[EV síntese §0.3]**: partículas GPU via `bevy_hanabi` 0.20 (MIT OR Apache-2.0 **[EV]**,
  ver §6) **ou** CPU `Mesh3d`; textura radial PNG original embutida (sem Draco/meshopt — não se aplica a sprite).
- Emissor: ponto de contato ferramenta↔alvo (socket `Tool_R/L` do rig RI-HUM-01), cone ±25°.
- Partículas: **billboard** (sprite sempre voltado à câmera — termo glossado) p/ poeira; **malha (mesh)**
  p/ anel de giz (é geometria no chão). Poeira nunca como malha (custo).
- Vida/movimento: vida 0,4–0,9s/partícula **[proposta, NV medição]**; velocidade inicial 0,3–0,8 m/s
  para fora do contato + deriva de vento local; gravidade leve (poeira fina decanta devagar — afirmação
  física na Hilti PT **[EV]**: partículas <10µm são poeira fina e as menores levam dias p/ assentar;
  URL na §5). Pulso: 1 burst a cada golpe da animação de trabalho (evento de clipe de animação **[EV Bevy]**).
- Orçamento: **máx. 220 partículas vivas/canalização; 4 canalizações simultâneas = 880** **[proposta de arte, NV medição]**
  (síntese §4: "contagens são proposta, NV medição"). Textura radial 128² PNG RGBA.
- Eventos: início/fim/interrupção disparam legenda + som diegético (GDD §13.4 **[EV]**: canalização
  interrompida = estalo mecânico 0,3s, sem alerta musical).

## 5. Caminho de produção

1. Spike 005: compilar `bevy_hanabi = "0.20"` contra pin `bevy = "=0.20.1"` **[NV spike 005]**; comparar CPU `Mesh3d`.
2. Textura radial original (Krita) 128², alpha real conferido por raster-QA.
3. Emissor procedural em código (Bevy) parametrizado por material trabalhado.
4. Anel de giz: malha procedural (anel plano) + shader/material com arco por progresso do espelho local.
5. Greybox = item 5 da §3; final só após spike aprovado em engine à escala nativa.

Fontes físicas **[EV, 12/12/2026]**: Hilti Brasil (poeira de construção: retificação/corte/perfuração/quebra
criam poeira; <10µm = poeira fina; 0,1µm pode levar >12 dias p/ assentar de 1m) —
https://www.hilti.com.br/content/hilti/W2/BR/pt/business/business/safety/dust.html
Exemplos oficiais Bevy **[EV]**: transparência 3D (`AlphaMode`) —
https://github.com/bevyengine/bevy/blob/main/examples/3d/transparency_3d.rs ·
eventos de animação (`AnimationEvent`) —
https://github.com/bevyengine/bevy/blob/main/examples/animation/animation_events.rs

## 6. Licença e proveniência (ação obrigatória)

- Arte: **original** (procedural/Krita) → sem crédito a terceiro; registrar no manifesto (§11 síntese:
  `id, caminho, tipo, estado, licenca_spdx, fonte_url, autor, data_aquisicao, sha256, bytes, restricoes, tecnico, verificacao`).
- `bevy_hanabi`: **MIT OR Apache-2.0 [EV]** — Cargo.toml declara `license = "MIT OR Apache-2.0"`, versão 0.20.0,
  dependência `bevy = "0.20"`: https://raw.githubusercontent.com/djeedai/bevy_hanabi/main/Cargo.toml ·
  repo: https://github.com/djeedai/bevy_hanabi · badge crates.io no README **[EV]**.
  **Adoção no cliente: [NV spike 005]** — não embarcar antes do spike contra `=0.20.1`.
- Pendência: snapshot datado da licença Hanabi em `LICENSES/` antes de qualquer `Cargo.toml` tocar o cliente.

## 7. Acessibilidade e localização

- Legenda visual equivalente (obrigatória, sempre que o VFX aparecer): barra HUD de canalização
  (nome, %, segmentos) + linha de log `[canalizando — coleta 62%]` / `[interrompido — coleta cancelada]`.
  Desligar som/VFX nunca remove a informação (GDD §13.4 exige som diegético + legenda por evento **[EV]**).
- Daltonismo: progresso por **arco+fração numérica**, nunca só cor; anel tem entalhes por quarto.
- Escala 200% (RemSize) sem cobrir o alvo; modo "reduzir movimento": pulsos viram fade lento do anel.
- pt-BR: material final glossa "billboard (sprite voltado à câmera)" e "socket (ponto de encaixe da ferramenta)" na 1ª ocorrência.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Emissor dispara só com canalização ativa no espelho do `Mundo`; interrompida → some ≤0,8s.
- [ ] Arco do anel bate com % do sim (tolerância ±1 segmento) em captura à resolução nativa.
- [ ] ≤220 partículas vivas/canalização contadas em engine **[proposta, NV medição — medir no spike]**.
- [ ] Pau/resistência: nenhuma partícula com emissividade/cor de aura; revisão visual contra §2 EXCLUDES.
- [ ] Licença Hanabi (se adotado) arquivada com data + hash no manifesto; senão, CPU `Mesh3d` registrado.
- [ ] Legenda `[canalizando/interrompido]` presente com som desligado (teste de acessibilidade sonora §12.4 GDD).

## 9. Riscos, alternativas e pendências [NV]

- Hanabi × pin `=0.20.1` pode não compilar → fallback CPU `Mesh3d` (orçamento cai p/ 120/canalização **[proposta, NV]**).
- Eventos de clipe na 0.20.1 pinada divergem de "latest" **[NV, síntese §13]** → spike dedicado; fallback pulso por timer do clipe.
- Anel de giz sobre terrenos inclinados (talude) pode flutuar → projetar no chão do alvo ou esconder em declive >20° **[NV]**.
