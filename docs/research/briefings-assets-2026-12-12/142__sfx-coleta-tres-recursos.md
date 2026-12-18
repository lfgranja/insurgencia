# 142 — SFX de coleta: três recursos e o “fechou” seco

| Campo | Valor |
|---|---|
| ID / arquivo | 142__sfx-coleta-tres-recursos |
| Asset (pt-BR) | Efeitos sonoros de coleta (Materiais, Suprimentos, Ouro) + fecho |
| Categoria | áudio |
| Onda de criação | bloco 140 |
| Prioridade | P0 |
| Depende de (IDs) | 140 |
| Bloqueia (IDs) | 144 (arquétipo de coleta nas habilidades) |
| Impacto no jogador | legibilidade de gameplay (qual recurso entrou) |
| Esforço estimado | S — 4 timbres curtos compostos de foley simples |
| Estado no repo hoje | ausente — coleta existe no sim, sem som (síntese §0.2) **[EV local]** |

## 1. Objetivo e papel no jogo

Ao concluir a coleta, o jogador precisa **ouvir qual recurso ganhou**, sem olhar p/ o painel: Materiais = metal batendo, Suprimentos = couro/saco, Ouro = moedas na mão (síntese §5.1), mais um fecho seco “fechou” que marca o fim do ciclo. Liga aos comandos `coletar_materiais`/`coletar_ponto`/`coleta_eficiente` do sim `origin/dev` **[EV]** e aos tempos: coleta de materiais 180 ticks = 6 s; ciclo do ponto 90 ticks = 3 s (+5 Materiais/ciclo, estoque 3 ciclos, recarga 600 ticks) **[EV sim]**. Divergência GDD×sim registrada na síntese §3.5 — o som segue o **evento**, não o número exato. Ausente: coleta muda silenciosa; fallback = só o contador visual +N.

## 2. Direção

- **Timbre por recurso (material, não moeda eletrônica):** Materiais metálico-oco; Suprimentos couro/tecido com grão; Ouro chocalho curto de moedas **na mão** (sem jingle de cassino/vitória).
- **LOCKS:** um timbre por recurso, reutilizado em 144 (Escambo/Monopólio) — nunca dois sons p/ o mesmo recurso.
- **EXCLUDES:** “cha-ching” de caixa registradora digital, sparkle mágico, pickup de moeda de plataforma 8-bit, sino de conclusão.

## 3. Entregáveis (lista fechada)

| # | Arquivo (proposto) | Duração alvo | Tipo |
|---|---|---|---|
| 1 | `coleta_materiais_01..03.ogg` | 0,25–0,45 s cada | one-shot mono |
| 2 | `coleta_suprimentos_01..03.ogg` | 0,25–0,45 s cada | one-shot mono |
| 3 | `coleta_ouro_01..03.ogg` | 0,30–0,50 s cada | one-shot mono |
| 4 | `coleta_fechou.ogg` | 0,12–0,20 s | one-shot mono (camada seca sobre o timbre) |
| 5 | `coleta_esgotado.ogg` | 0,30–0,50 s | one-shot mono (ponto vazio/rende menos) |

Total: 11 arquivos. O “fechou” é camada composta reutilizável, não um 4º timbre.

## 4. Especificações técnicas

- **Formato:** OGG Vorbis mono 96–128 kbps; master WAV fora do pacote (síntese §5). `.ogg` é o caminho padrão do `AudioLoader` 0.20.1 **[EV]** https://docs.rs/bevy_audio/0.20.1/bevy_audio/struct.AudioLoader.html .
- **Loop:** nenhum. **Duração:** §3 (coleta é evento de conclusão, não canalização — o loop de trabalho, se houver, pertence a 144).
- **Loudness:** pico ≤ −1 dBTP; os três timbres equiparados em loudness percebido (nenhum “grita” sobre os outros).
- **Legenda:** `[+Materiais]`, `[+Suprimentos]`, `[+Ouro]` sincronizadas ao flutuador +N do HUD (síntese §7.3).

## 5. Caminho de produção

1. **Ouro/moedas — Kenney Casino Audio [EV]:** 50 assets CC0, tags `chip/card/dice/foley` — https://kenney.nl/assets/casino-audio . Fatiar chocalho curto; evitar sons de mesa de cassino reconhecíveis (EXCLUDE §2).
2. **Materiais/Suprimentos — Kenney Impact/RPG [EV]:** Impact Sounds (130 assets, CC0) https://kenney.nl/assets/impact-sounds e RPG Audio https://kenney.nl/assets/rpg-audio p/ metal/couro de base, quando o fatiamento confirmar timbre seco.
3. **Composto próprio:** “fechou” e `coleta_esgotado` montados de foley gravado (estalo de madeira/couro) — gravação própria c/ cessão FOSS no manifesto.
4. **BBC fora**; 99Sounds/Sonniss só referência de timbre (redistribuição vedada) **[EV]** — ver 140 §6.
5. Greybox: silêncio + flutuador visual até o pool passar no QA.

## 6. Licença e proveniência (ação obrigatória)

- Kenney Casino/Impact/RPG: CC0 confirmado nas páginas reabertas **[EV]**; suporte declara CC0 p/ todos os assets e dispensa atribuição — https://kenney.nl/support .
- Cada pool fatiado ganha linha própria no manifesto (140) com URL da página do pacote, hash do derivado e descrição da edição — CC0 de pacote não dispensa auditoria arquivo a arquivo (síntese §11.2).
- Composto gravado: cessão FOSS registrada. Nenhum item Freesound é citado como fonte deste briefing **[NV item]** — se um pool vier de lá, abrir a página e confirmar o badge CC0/BY antes do download.

## 7. Acessibilidade e localização

- Legendas `[+Materiais]`/`[+Suprimentos]`/`[+Ouro]` em pt-BR, ≤2 linhas, junto ao painel de recursos (sintese §7.3) — a informação econômica nunca depende só do timbre.
- Daltonismo seguro por construção: recurso identificado por **palavra+ícone+número** no HUD; o som é redundância, não o canal único (GDD §12.4).
- Termos estrangeiros glossados na 1ª ocorrência no material final.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Teste cego: ouvinte identifica os 3 recursos em ≥9/10 sem olhar p/ a tela.
- [ ] “Fechou” audível como fecho seco (não como sino/jingle) sobre qualquer timbre.
- [ ] `coleta_esgotado` distinto dos três ganhos (não confundir vazio com prêmio).
- [ ] Mono, −1 dBTP, duração §3 conferidos; manifesto completo (140).
- [ ] Legenda +N sincroniza com o evento do sim (sem adiantar o crédito).

## 9. Riscos, alternativas e pendências [NV]

- Casas de cassino têm timbre “sala de jogo” — se o fatiamento vazar ambiência, regravam-se moedas na mão (preferível) **[NV pool exato]**.
- Limiar “esgotado” depende da reconciliação GDD×sim do ponto de coleta (síntese §3.5) — som dispara pelo estado, não pelo número.
