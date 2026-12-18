# 224 — Sequência sincronia: sucesso + falha com gás (Insurgência, 2026-12-12)

> Premissa (220–239): Bevy 0.20.1 **sem playback de vídeo** **[EV]**
> https://docs.rs/bevy/0.20.1/bevy/ · https://docs.rs/crate/bevy/0.20.1/features .
> Sequências = câmeras in-engine por evento, **um sistema só**, puláveis,
> reduzir-movimento; externo de captura (220). `bevy_cutscene 0.1.0` ∝ `^0.19`
> **[EV]** https://crates.io/api/v1/crates/bevy_cutscene/0.1.0/dependencies — 0.20.1 **[NV]**.
> GDD §§5.4/12.4–12.5: tensão coletiva vivida (janela 5 s), estados por cor+número+
> forma, janela **nunca** estendida por acessibilidade, sem cutscene longa.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 224__sequencia-sincronia-falha-gas |
| Asset (pt-BR) | Sequência de sincronia — variante sucesso e variante falha/expulsão por gás |
| Categoria | vídeo |
| Onda de criação | bloco 220 |
| Prioridade | P0 (é o clipe-assinatura da Rota Central) |
| Depende de (IDs) | 221, molde 223, placa de sincronia 040–051, VFX gás 055–066, clipes `cough_recoil`/`stumble_back` 030–035 |
| Bloqueia (IDs) | 220 (clipes sucesso/falha), trailer 229+ |
| Impacto no jogador | legibilidade de gameplay (janela 5 s, contagem, consequência) |
| Esforço estimado | M — 2 trilhas + VFX/clipes já briefados; risco é timing, não volume |
| Estado no repo hoje | ausente — sincronia existe só na sim/HUD-texto (síntese §0.2) |

## 1. Objetivo e papel no jogo

Tornar **visível** a mecânica mais tensa do jogo sem estender 1 tick da janela:
3 sinais distintos em 150t (5 s) abrem o desafio; falhar (1–2 sinais, ou entrada
tardia/*staged entry* por sinal anterior lembrado 150t) = gás + expulsão, sem
iniciar o desafio (síntese §3.4; AGENTS: 8 HP/s×3 s, −15% c/ escudo, Fôlego suspenso).

- **Gatilho (evento/comando):** `sinalizar_sincronia` no espelho →
  sucesso = 3º peer distinto dentro da janela; falha = expiração com 1–2 ou
  sinal tardio. **[NV nome do evento até 221; valores de `origin/dev`, §0.1]**
- **Plano(s):**
  - *Sucesso (2–3 s):* plano médio da placa (laje 1×1 m) — segmentos 1→2→3 +
    cancela abre; volta ao grupo já no desafio (reusa final de 223).
  - *Falha/gás (4–6 s):* A placa vermelha por **forma** (segmentos piscando em
    padrão + “N/3”); B jatos baixos dos bicos (aerossol branco-cinzento, **não
    verde** — síntese §4); C recuo/tosse dos participantes e expulsão p/
    `POSICAO_EXPULSAO_SINCRONIA` em tracking curto; D retorno ao controle.
- **Duração-alvo:** sucesso **2–3 s**; falha **4–6 s** (gás diegético 3 s dentro).
- **Captions de evento do log:** `[sincronia — 1 participante]`,
  `[sincronia — 2 participantes]`, `[sincronia — 3 de 3: desafio aberto]`,
  `[gás lacrimogêneo — tossindo]`, `[expulsão — recuando]` (modelo síntese §5.2).
- **Fallback:** reduzir-movimento = placa fixa + contador HUD + captions, sem
  tracking/recuo; pular = fim imediato (estado final já aplicado pela sim).

## 2. Direção (visual/sonora/de conteúdo)

**LOCKS:** janela 150t e contagem `N/3` legíveis o tempo todo; gás baixo/claro;
participantes = grupo (ninguém sozinho em close heroico).
**EXCLUDES:** nuvem verde tóxica de fantasia, aura/magia, slow-motion dramático
que atrase leitura, texto de tutorial >3 linhas (§12.5 — isto é consequência,
não aula). Som: cliques 1/2/3 + confirmação, *hiss*+tosse+baque (§5.1 síntese).

## 3. Entregáveis (lista fechada)

1. `seq_sincronia_sucesso` 2–3 s (+ variante reduzir-movimento).
2. `seq_sincronia_falha_gas` 4–6 s (+ variante reduzir-movimento).
3. Captions-modelo das 5 linhas do §1 (pt-BR; log completo no arquivo do clipe).
4. Captura 220 de ambas (horizontal+vertical nativos, HUD desligado, contador
   `N/3` **só na versão com HUD** — clipe limpo exclui o contador da tela).

## 4. Especificações técnicas

- Câmera do sistema 221; VFX gás e clipes `cough_recoil`/`stumble_back` são
  dependências 055–066/030–035 (não rebriefados aqui). Partículas: spike
  `bevy_hanabi`×CPU segue **[NV]** (síntese §0.3) — erupção pode ser mesh-CPU.
- Sem vídeo embarcado **[EV]** https://docs.rs/crate/bevy/0.20.1/features ;
  still `Screenshot` **[EV]**
  https://docs.rs/bevy_render/0.20.1/bevy_render/view/window/screenshot/struct.Screenshot.html
- Âncora de valores (150t, 8 HP/s, expulsão) = síntese §3.4/AGENTS via
  `origin/dev` **[NV reconciliar]**; a trilha só lê estado, não recalcula regra.

## 5. Caminho de produção

1. Greybox: placa de cubos + contador HUD; validar leitura de `N/3` a 2–8 m.
2. Ligar gatilhos sucesso/falha ao espelho; VFX/clipes finais entram por ponte.
3. Testar staged-entry (sinal tardio após expiração) e pular no meio do gás.
4. Capturar via 220 (2 clipes limpos + 1 com HUD p/ QA). Sem tutorial embutido.

## 6. Licença e proveniência (ação obrigatória)

Trilhas/VFX/clipes próprios ou CC0/CC-BY c/ manifesto síntese §11.1 + snapshot
datado (§0.4: SA/NC/ND/QAL fora). Gás/tosse gravados/CC0 seguem 140–157.

## 7. Acessibilidade e localização

WCAG 2.2 SC 1.2.2 **[EV]** EN https://www.w3.org/TR/WCAG22/#captions-prerecorded ·
PT-BR https://www.w3.org/Translations/WCAG22-pt-BR/ · FR
https://www.w3.org/Translations/WCAG22-fr/ (inclui sons não-fala: *hiss*, tosse).
Critérios GDD §12.4: pendente/pronta/falha distinguíveis por cor+número+forma
com filtro de daltonismo; áudio desligado não remove informação; **janela de
5 s nunca estendida** — mitigar com antecipação visual, não com tempo extra.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Sucesso 2–3 s e falha 4–6 s medidos; pular devolve controle sem reverter estado.
- [ ] Contador `N/3` + 3 segmentos legíveis a 1080p e 360p, sem depender de cor.
- [ ] Captions conferem 1:1 com eventos do log (sucesso, expiração 1–2, staged).
- [ ] Gás branco-cinzento baixo; nenhum frame esverdeado/fantástico.
- [ ] Reduzir-movimento: zero tracking; `hash_estado()` igual c/ e s/ trilha **[NV até 221]**.

## 9. Riscos, alternativas e pendências [NV]

- Expulsão teletransporta na sim → tracking pode “pular”; fallback = corte p/
  destino + fade ≤300 ms, nunca perseguição impossível.
- Clipes de tosse/recuo atrasarem → greybox procedural (recuo por sistema) marcado.
- Nome/estado do evento de sincronia no espelho **[NV]**; constantes **[NV reconciliar]**.
