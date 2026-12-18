# 228 — Telas animadas de vitória/derrota (Insurgência, 2026-12-12)

> Premissa (220–239): Bevy 0.20.1 **sem playback de vídeo** **[EV]**
> https://docs.rs/bevy/0.20.1/bevy/ · https://docs.rs/crate/bevy/0.20.1/features .
> “Animado” aqui = **transição de UI ≤300 ms + loop in-engine de fundo**
> (221/227), nunca arquivo de vídeo. Um sistema de sequências só, pulável,
> reduzir-movimento. `bevy_cutscene 0.1.0` ∝ `^0.19` **[EV]**
> https://crates.io/api/v1/crates/bevy_cutscene/0.1.0/dependencies — 0.20.1 **[NV]**.
> GDD §6.2 **[HIPÓTESE]**: vitória “Autogestão estabelecida”; derrota “Comuna
> dissolvida” (relógio 20 min ou 3 reconquistas). §5.4: sem cutscene longa.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 228__telas-vitoria-derrota-animadas |
| Asset (pt-BR) | Telas finais animadas (vitória e derrota): UI + fundo in-engine em loop |
| Categoria | vídeo |
| Onda de criação | bloco 220 |
| Prioridade | P0 (telas) / P1 (loop rico de fundo) |
| Depende de (IDs) | 221 (loop), 227 (cauda da vitória), telas completas 207–218, tokens/foco 010–024 |
| Bloqueia (IDs) | 220 (stills p/ press-kit), créditos pós-partida |
| Impacto no jogador | legibilidade do desfecho + acessibilidade (texto puro sempre presente) |
| Esforço estimado | M — 2 telas sobre tokens existentes; animação é fade/escala de UI |
| Estado no repo hoje | ausente — fim de partida é texto de HUD no cliente procedural |

## 1. Objetivo e papel no jogo

Fechar a partida dizendo, sem ambiguidade e sem depender de som/cor, o que
aconteceu e o que a equipe fez — depois deixar o jogador sair no seu ritmo.

- **Gatilho (evento terminal da sim):** vitória = pulso com Resistência 0
  (ver 227); derrota = relógio esgotado sem conversão **ou** Corporação
  reconquista 3 ilhas libertadas (GDD §6.2 [HIPÓTESE]) **[NV nome do evento;
  reconciliar âncora, síntese §0.1]**.
- **Plano(s):** fundo = loop de 221 (derrota: ilha latente/reconquistada, sem
  loop de vitória) ou cauda congelada de 227 (vitória); painel de UI entra por
  fade+deslize ≤300 ms (motion de UI, síntese §9): título, frase do log,
  placar/resumo da equipe, botões focáveis (Revanche/Menu/Créditos).
- **Duração-alvo:** entrada **≤300 ms**; fundo em loop até input (sem timeout,
  sem autoplay de áudio >3 s sem pausa/controle — WCAG 1.4.2).
- **Captions de evento do log:** `[autogestão estabelecida]` /
  `[comuna dissolvida — tempo esgotado]` / `[comuna dissolvida — 3 reconquistas]`
  + linhas-resumo por ilha/Nó vindas do log (mesma fonte das captions de 227).
- **Fallback:** reduzir-movimento/pular = telas estáticas (sem fade/loop);
  texto final idêntico. Se a animação falhar, resta a tela 207–218 estática.

## 2. Direção (visual/sonora/de conteúdo)

**LOCKS:** frase terminal legível a ≥4,5:1 (GDD §12.4), foco visível não
obscurecido, grupo ≥2 no fundo-vivo. **EXCLUDES:** “DERROTA” em vermelho-
sangue/áudio de derrota épico (GDD §13.4: dano do gás é válvula/tosse, sem
música de derrota), explosão da Sede, coroa/troféu de campeão único (§5.1:
não é herói solitário), marca real. Tom: nomeia ações e consequências (§5.3).

## 3. Entregáveis (lista fechada)

1. `tela_vitoria` (UI animada ≤300 ms + fundo cauda-227 em loop suave).
2. `tela_derrota_tempo` e `tela_derrota_reconquistas` (UI + fundo 221 latente).
3. Variante estática (reduzir-movimento) das 3 — mesmo layout/texto.
4. Captions-modelo das 3 frases terminais + resumo por ilha (pt-BR, do log).
5. stills 220 das 3 telas a 1080p (sem animação em execução) p/ press-kit.

## 4. Especificações técnicas

- UI Bevy 0.20.1 por nós ancorados (não HUD absoluto/polling do cliente atual —
  síntese §7); transições ≤300 ms são **proposta da síntese §9**, não API.
- Sem vídeo embarcado **[EV]** https://docs.rs/crate/bevy/0.20.1/features ;
  stills via `Screenshot` **[EV]**
  https://docs.rs/bevy_render/0.20.1/bevy_render/view/window/screenshot/struct.Screenshot.html
- Foco inicial em botão primário; alvos ≥44 px lógicos (síntese §7.3) **[NV
  validar em engine]**; escala 200% via tokens (207–218).

## 5. Caminho de produção

1. Montar telas sobre tokens 010–024 com dados do log terminal (mock primeiro).
2. Ligar gatilhos vitória/2 derrotas; testar foco de teclado/controle até “Menu”.
3. Capturar stills 220; revisar contraste/escala 200%/daltonismo (síntese §7).
4. Greybox = painel chapado + loop 221; final = fundo 222/227 capturado ao vivo.

## 6. Licença e proveniência (ação obrigatória)

UI/trilhas próprias (fontes OFL por 010–024, síntese §7.1); fundo segue 220 §6
(manifesto §11.1 + snapshot datado; SA/NC/ND/QAL-pacote fora, §0.4). Nada de
asset de terceiro novo neste briefing.

## 7. Acessibilidade e localização

WCAG 2.2 SC 1.2.2 **[EV]** EN https://www.w3.org/TR/WCAG22/#captions-prerecorded ·
PT-BR https://www.w3.org/Translations/WCAG22-pt-BR/ · FR
https://www.w3.org/Translations/WCAG22-fr/ (se houver áudio no fundo, legenda
do log o substitui por texto). Desfecho em 3 canais: frase de texto, ícone de
forma por ilha/Nó e fundo — cor nunca soleira (GDD §12.4). Reduzir-movimento
desliga fade/loop; áudio desligado mantém toda a informação.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Entrada ≤300 ms; pular/reduzir-movimento = estática idêntica em texto.
- [ ] 3 desfechos (vitória, tempo, reconquistas) com frase terminal distinta do log.
- [ ] Foco inicial visível, ordem de tab lógica, saída por teclado sem mouse.
- [ ] Contraste ≥4,5:1 medido; legível a 200% sem corte de botões.
- [ ] Nenhum autoplay audível sem controle; loop não altera `hash_estado()` **[NV até 221]**.

## 9. Riscos, alternativas e pendências [NV]

- Regras de derrota são **[HIPÓTESE]** do GDD (§6.2) — telas parametrizadas pela
  frase do evento, não por constante hardcoded.
- Evento terminal do espelho **[NV nome]**; reconciliar âncora (síntese §0.1).
- Replay/lobby futuro (síntese §12.8) pode reusar as telas — manter resumo em dados, não em pixels.
