# 059 — VFX de gás lacrimogêneo (aerossol baixo + tosse visual + expulsão)

> Briefing de asset — Insurgência. TODAS as seções (template `_TEMPLATE-briefing.md`).
> Base: síntese §4 + GDD §4.2/§13.4. **[EV]** visto ao vivo 12/12/2026 · **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 059__vfx-gas-lacrimogeneo |
| Asset (pt-BR) | VFX de gás lacrimogêneo — aerossol branco-cinzento baixo, tosse, expulsão por sincronia falha |
| Categoria | vfx |
| Onda de criação | bloco 055–066 |
| Prioridade | P0 |
| Depende de | placa de sincronia (040–051) · clipes `cough_recoil`/`stumble_back` (030–035) · núcleo de névoa de ilha Latente (síntese §3.6) · spike 005 **[NV spike 005]** |
| Bloqueia | leitura da falha de sincronia e do dano contínuo no jogo |
| Impacto no jogador | legibilidade de gameplay (zona de dano) + imersão + acessibilidade |
| Esforço estimado | M — emissor billboard baixo contínuo + 2 clipes de reação reaproveitados |
| Estado no repo hoje | ausente **[EV local, síntese §0.2]** |

## 1. Objetivo e papel no jogo

Tornar visível a punição material da entrada escalonada: aerossol que nasce nos bicos da placa,
fica **baixo** (0,3–1,2m), faz tossir e expulsa. Liga: `sinalizar_sincronia` com falha →
`aplicar_gas_lacrimogeneo` (90t = 3s, 8 HP/s, −15% com escudo ativo, expulsão) **[EV sim `origin/dev`]**
e GDD §8.3/§12.x (3 aliados/5s; escalonados: 8/s por 3s + expulsão **[EV GDD]**).
Sem isto: dano invisível (viola §13.4: dano do gás é válvula e tosse **[EV GDD]**).
Fallback: névoa procedural CPU + clipe de tosse, sem Hanabi.

## 2. Direção

Aerossol branco-cinzento **baixo e denso junto ao chão**, borda fina e irregular — **nunca verde**,
nunca nuvem tóxica de desenho animado. Nasce em jatos curtos dos bicos da placa, espalha em disco,
decanta. Alvo reage: tosse (`cough_recoil`), mãos ao rosto, cambaleio na expulsão (`stumble_back`).
LOCKS: cor = aerossol real (sólido disperso, ver §5), altura baixa, fonte sempre visível (bicos).
EXCLUDES: verde-limão, bolhas subindo, caveira/ilustração de perigo sobre a nuvem, feixe.

## 3. Entregáveis (lista fechada)

1. `vfx/gas/aerossol_baixo` — emissor contínuo billboard em disco Ø4m, altura 0,3–1,2m.
2. `vfx/gas/jato_bico` — pulso inicial de jato por bico da placa (3 bicos).
3. `vfx/gas/tosse_visual` — marcador corporal: dobra do tronco + mão ao rosto (via clipe, sem partícula nova).
4. `vfx/gas/dissipacao` — decaimento da nuvem em 1,5s após o fim dos 90t.
5. `vfx/gas/anel_zona_dano` — anel fino no chão marcando o raio de dano (forma, daltonismo-safe).

## 4. Especificações técnicas

- Bevy 0.20.1 **[EV síntese §0.3]**; aerossol = **billboard** (textura radial original 256²);
  anel de zona = malha fina no chão (reusa 055).
- Emissores: bicos da placa de sincronia (3 pontos, leques horizontais ±35°, velocidade 1–2 m/s).
- Vida/movimento: vida do aerossol 2–5s/partícula (nuvem persiste após o jato, decantando);
  deriva radial lenta + vento local; altura travada baixa (sem termal/diversão de desenho).
  **Orçamento: ≤380 billboards vivos por placa; ≤2 placas simultâneas = 760 [proposta de arte, NV medição].**
- Duração do efeito no jogo: 3s de dano (90t) + dissipação 1,5s **[EV sim/GDD]** — a persistência
  real do agente é muito maior (QNEsc: nuvem CS 5–10m por 10–15min **[EV fonte, §5]**); o jogo
  encurta deliberadamente — registrar como compressão de design, não como física.
- Transparência: fade `Blend` suave **[EV Bevy]**; sem piscar (acessibilidade fotossensível).

## 5. Caminho de produção

1. Emissor procedural (código) + textura radial original; calibrar altura/raio contra a placa greybox.
2. Clipes de tosse/expulsão 030–035 disparam no tick de exposição/expulsão do espelho.
3. Névoa de ilha Latente (síntese §3.6) reusa os mesmos parâmetros com outra cor/densidade.

Fontes físicas **[EV, 12/12/2026]**:
- MSD Manuals (pt-BR): "gás lacrimogêneo" não é gás — são sólidos disseminados como aerossóis/fumo;
  causam irritação quase imediata de olhos/mucosas/pele; inalação → tosse, espirros, sibilos —
  https://www.msdmanuals.com/pt/casa/les%C3%B5es-e-envenenamentos/armas-de-aniquila%C3%A7%C3%A3o/agentes-qu%C3%ADmicos-de-controle-de-tumulto
- QNEsc (Química Nova na Escola, SBQ): lacrimogêneos CN/CS/CR dispersos por aerossol; sintomas em
  10–30s (lacrimejamento, tosse, dificuldade respiratória); granada de CS forma nuvem de 5–10m
  que persiste 10–15min (contexto real, não regra do jogo) —
  http://qnesc.sbq.org.br/online/qnesc37_2/03-QS-39-14.pdf
- Bevy oficial **[EV]**: https://github.com/bevyengine/bevy/blob/main/examples/3d/transparency_3d.rs

## 6. Licença e proveniência

Textura/emissor originais → manifesto §11 síntese. Hanabi (se adotado p/ o aerossol):
MIT OR Apache-2.0 **[EV]** https://raw.githubusercontent.com/djeedai/bevy_hanabi/main/Cargo.toml —
**adoção [NV spike 005]**; snapshot datado antes de embarcar.

## 7. Acessibilidade e localização

Legenda visual equivalente (obrigatória): `[gás lacrimogêneo — tossindo]` + contador
`[gás — 2,1s restantes]` + borda do HUD quando o avatar está dentro (nunca só a nuvem).
Daltonismo: anel de zona com entalhes + ícone de máscara; cor da nuvem é neutra de propósito.
Fotossensibilidade/movimento: sem flash, sem pulso rápido; "reduzir movimento" congela a deriva.
Escala 200%: contador em RemSize grande. pt-BR: glossar "aerossol (gotículas/partículas sólidas finas no ar)" na 1ª ocorrência.

## 8. QA — critérios de aceitação

- [ ] Nuvem fica ≤1,2m de altura em captura nativa; fonte (bicos) sempre visível.
- [ ] Dano/expulsão do espelho batem com o `sim` (90t, −15% com escudo) **[EV sim]** — VFX só reflete.
- [ ] ≤380 billboards/placa medidos em engine **[proposta, NV medição]**.
- [ ] Nenhum tom verde na nuvem (amostra de cor em captura); nenhuma aura nos expelidos.
- [ ] Legenda `[gás lacrimogêneo — tossindo]` presente com áudio desligado.

## 9. Riscos, alternativas e pendências [NV]

- Hanabi × pin **[NV spike 005]** → fallback CPU billboard (densidade menor).
- Aerossol em terreno inclinado/escada pode vazar pela geometria **[NV]** → clamp de altura por célula do alvo.
- Névoa Latente reusa parâmetros **[NV]** até 080–095; se divergir, separar emissores.
