# 215 — Tela de replay (UI de reprodução por log determinístico) (P2 — futuro) (tela completa)

> Briefing de asset — Insurgência, 2026-12-12. Verificação web ao vivo em fontes
> primárias; **[EV]** = visto na fonte (com URL) · **[NV]** = não verificado.
> Base: síntese `docs/research/2026-12-12-assets-insurgencia.md` (§7.3, §12.8) +
> GDD `docs/GDD - Insurgência.md` (§14, determinismo do sim).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 215__tela-replay-ui |
| Asset (pt-BR) | Replay (futuro): reproduzir partida re-simulando o log de comandos, com scrub por tick |
| Categoria | ui |
| Onda de criação | bloco 207–218 (telas completas) |
| Prioridade | **P2** |
| Depende de (IDs) | **pré-condição: formato de log versionado** (comandos+tick+hash) · sim determinístico 30 Hz · 212 (porta de entrada) |
| Bloqueia (IDs) | nada crítico (replay não bloqueia partida/HUD) |
| Impacto no jogador | identidade / legibilidade (rever a tomada coletiva) |
| Esforço estimado | L — a UI é M; o L é o formato de log, a seek arbitrária e a verificação de divergência |
| Estado no repo hoje | ausente — o servidor já imprime `<tick>\t<hash>` por tick ao re-simular comandos de stdin (CLI), mas não há arquivo de replay nem UI |

## 1. Objetivo e papel no jogo

Rever a partida (síntese §7.3: "Replay", P2 no §12.8 "quando a rede existir").
**Abordagem escolhida: replay por log determinístico.** Não se grava vídeo nem
frames: grava-se a sequência de comandos com seus ticks (o mesmo formato que o
CLI do servidor consome: `peer_id ação seq request_id [x y]`) e reproduz-se
re-executando o `Mundo` determinístico (30 Hz, `hash_estado` SHA-256 canônico).
Seek = re-simular do início até o tick alvo (ou de checkpoints, se o spike de
desempenho justificar) — nunca interpolação de gravação.

**Pré-condições explícitas — bloqueantes:**
1. Formato de log **versionado** (versão do protocolo/sim no cabeçalho) — replay
   de log de outra versão de regras é **[NV]** até provar igualdade de hash.
2. Hash por tick registrado/derivado para detectar divergência (se o hash
   reproduzido divergir do gravado, a UI deve dizer "log divergiu", não fingir
   fidelidade).
3. Custo de seek medido (re-simular minutos de partida a 30 Hz) **[NV]** até spike.

**Wireframe textual (contêineres ancorados — nunca pixel absoluto):**

```text
Raiz = HUD de replay sobre a cena (âncora: tela inteira; cena atrás)
├─ Contêiner CENTRO-INFERIOR (âncora: borda inferior-centro, coluna)
│  ├─ Linha de transporte (linha): ⏮ início · ▶/⏸ · ⏭ fim · velocidade 1×/2×/4×
│  ├─ Trilha de scrub (Slider horizontal): tick atual / tick total (texto tabular ao lado)
│  └─ Texto vivo: "tick 12.450 de 36.000 · hash a1b2… · [reproduzindo log v1]"
├─ Contêiner CANTO-SUPERIOR-ESQUERDO: selo "REPLAY" (forma+texto, não focável)
└─ Contêiner RODAPÉ (inferior): prompts do dispositivo ativo (sair do replay)
```

Slider de scrub usa `Slider` + `SliderValue/Range/Step` **[EV]**
https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.Slider.html —
sliders são um alvo espacial único para a WCAG 2.5.8 (nota 1) **[EV]**
https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum .

**Foco inicial e vizinhos.** Foco inicial no botão **Reproduzir/Pausar**.
Tab/←→ percorrem transporte (início, play/pause, fim, velocidade); ↓ entra na
trilha de scrub (←/→ movem 1 tick — ou passo maior com Shift **[NV]** de
binding); Esc/B sai do replay (`pop` para Pós-partida-212, que abriu esta tela).
Arrastar a trilha com mouse e soltar faz seek ao soltar (não a cada pixel —
seek contínuo é caro, pré-condição 3).

**Prompts do dispositivo ativo (rodapé).** Último dispositivo; no scrub o
rodapé nomeia "mover · soltar para ir ao tick" em vez de "confirmar" genérico.

**Pilha (push/pop).** `[Pós-partida-212] → push(Replay) → pop → Pós-partida`.
Replay não é partida: nenhum input de jogo atravessa (a cena é leitura); sair
descarta o estado de reprodução sem tocar no save/log.

**Estados.**
- *Carregando*: "preparando reprodução…" enquanto o log é validado/carregado;
  seek em andamento usa o mesmo molde ("voltando ao tick N…") sem barra fingida.
- *Vazio*: nenhum log → "nenhum replay gravado" + Voltar focado (botão Replay
  do 212 só aparece quando há log — ausência honesta, não botão mudo).
- *Erro*: log corrompido/versão incompatível/divergência de hash → motivo em
  1–2 linhas + Voltar focado; nunca reproduzir divergente em silêncio.

## 2. Direção (visual/sonora/de conteúdo)

Fita de ata com carimbos de tick: transporte mínimo em tokens existentes, selo
REPLAY como carimbo (forma+texto). LOCK: a cena reproduzida é idêntica à da
partida (mesmo renderer/HUD de leitura) — replay não ganha visual novo.
EXCLUDES: câmera cinematográfica automática, slow-motion sonoro, texto de
"highlight" gerado. Tom: "tick N de M", "log v1", "hash confere".

## 3. Entregáveis (lista fechada)

1. Barra de transporte (botões início/play-pause/fim/velocidade) sobre tokens — ícones ▶/⏸/⏮/⏭ ×4 (128 px, forma distinta por ícone).
2. Trilha de scrub (Slider montado: trilho/thumb/marcas) — visual por token.
3. Selo REPLAY (PNG 256 px, forma+texto).
4. Ícone de divergência de hash (erro) 128 px + molde de erro (reusa 211).
5. Rodapé de prompts ×3 dispositivos + variante de scrub.

## 4. Especificações técnicas

- `Slider` headless (valor/faixa/passo; posição do thumb é do estilista) **[EV]**
  https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.Slider.html ;
  controle remoto por `SetSliderValue` (gamepad) **[EV]** mesma URL.
- Seek por re-simulação determinística do `Mundo` (30 Hz; hash canônico) —
  formato do log é a peça **[NV]** (pré-condição 1).
- Foco visível/não-obscurecido (2.4.7/2.4.11 AA) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-visible ·
  https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum
- Botões de transporte ≥44 px (2.5.8 mínimo 24 CSS px) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum
- Prompts Kenney CC0 **[EV]** https://kenney.nl/assets/input-prompts

## 5. Caminho de produção

1. Spike: medir re-simulação (custo/tick de seek) e decidir seek-do-início vs checkpoints.
2. Definir cabeçalho versionado do log (protocolo/sim/módulo hash) — sem isso não há UI honesta.
3. Montar transporte/scrub sobre tokens; ligar a eventos de tick reproduzido.
4. Greybox: play/pause + contador de tick sem scrub; scrub só após o spike aprovar custo.

## 6. Licença e proveniência (ação obrigatória)

- Ícones/selo originais do projeto ou interinos CC BY 3.0 por item (síntese §7.2), snapshot+hash §11.
- O **log de replay** é dado do jogador (não vai no pacote de assets; sem licença de asset envolvida).
- Prompts Kenney CC0 **[EV]** (URL acima).

## 7. Acessibilidade e localização

- Tick traduzido por texto ("tick N de M · minuto X"), não só posição na trilha.
- Transporte operável sem ponteiro (foco + atalhos nomeados no rodapé).
- Divergência/erro por texto; escala 200% sem perder transporte nem scrub.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Reproduzir o log de uma partida conhecida reproduz o hash final gravado.
- [ ] Seek para tick arbitrário confere hash do tick (teste com log-fixture).
- [ ] Log adulterado/versão velha → erro nomeado, nunca reprodução silenciosa.
- [ ] Transporte completo só por teclado e só por controle.
- [ ] Sem log, a entrada Replay não aparece no 212 (ausência honesta).

## 9. Riscos, alternativas e pendências [NV]

- **Determinismo entre máquinas/versões [NV]** — mesma versão de sim é pré-condição; divergência por plataforma quebraria a promessa do replay (o hash existe justamente para detectar).
- Custo de seek em partidas longas **[NV]** até o spike (checkpoints podem virar requisito).
- Vídeo pré-renderizado foi **rejeitado** como abordagem: revive custo de codec/decisão de vídeo fora do cliente (síntese §0.3 — sem playback na 0.20.1) e não permite inspeção por tick.
- Velocidades 2×/4× = saltar ticks de exibição (não acelerar o sim) — semântica a confirmar no spike **[NV]**.
