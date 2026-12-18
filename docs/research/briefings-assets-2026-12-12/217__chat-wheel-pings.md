# 217 — Chat-wheel e pings contextuais (P2 — futuro) (tela completa)

> Briefing de asset — Insurgência, 2026-12-12. Verificação web ao vivo em fontes
> primárias; **[EV]** = visto na fonte (com URL) · **[NV]** = não verificado.
> Base: síntese `docs/research/2026-12-12-assets-insurgencia.md` (§7.3) +
> GDD `docs/GDD - Insurgência.md` (§12.1 retorno sem conversa verbal obrigatória).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 217__chat-wheel-pings |
| Asset (pt-BR) | Roda de comunicação (pings) + chat escrito (futuros): marcar sem depender de voz |
| Categoria | ui |
| Onda de criação | bloco 207–218 (telas completas) |
| Prioridade | **P2** |
| Depende de (IDs) | **pré-condição: rede real** (214) · HUD por eventos · 211 (conexão) |
| Bloqueia (IDs) | nada crítico hoje (partida local não depende disto) |
| Impacto no jogador | legibilidade de gameplay (coordenação) / acessibilidade |
| Esforço estimado | L — a roda é M; chat com moderação/segurança é o que torna o conjunto L (e é futuro) |
| Estado no repo hoje | ausente — zero chat/ping no sim e no cliente (jogadores remotos nem existem como rede) |

## 1. Objetivo e papel no jogo

Coordenação sem voz obrigatória: o GDD §12.1 exige que a sincronia seja legível
"sem depender de contagem verbal entre jogadores". Daí duas peças **futuras**:
1. **Pings contextuais (roda):** marcar lugar/intenção ("aqui", "avançar",
   "perigo", "construir") com um gesto rápido — a roda aparece sobre a cena,
   o gesto escolhe, o ping nasce no mundo como marcador com forma+texto temporário.
2. **Chat escrito (futuro):** canal de texto do time — só com rede real e
   decisão de moderação; **não** é escopo de implementação deste briefing.

**Pré-condições explícitas (todas ausentes hoje):**
1. **Rede real** — ping/chat são mensagens entre jogadores; sem transporte (214)
   não há o que desenhar como funcional. Ping hoje é **[NV]** inclusive como
   conceito medido: sem transporte não há emissor/receptor nem latência — o
   ping deste briefing é **marcador de intenção**, não medição de rede.
2. Modelo de abuso do canal escrito (spam/fala tóxica) definido por governança
   (GDD §15) — fora deste briefing de assets, bloqueante para o chat.
3. Persistência/escopo do marcador no mundo (quem vê, por quanto tempo) —
   regra de jogo, **[NV]** até decisão de design.

**Wireframe textual (contêineres ancorados — nunca pixel absoluto):**

```text
Roda de pings (sobre a cena, âncora: centro do anel no ponto de mira/pressão)
└─ Anel radial (contêiner anel; fatias por token de ângulo — nunca px absoluto)
   ├─ Fatia ×N: "Aqui" · "Avançar" · "Coletando" · "Perigo" · "Construir" (forma+texto)
   └─ Centro: cancelar (soltar/sem escolher)
Marcador no mundo (após escolher): glifo+rótulo curto sobre o ponto, some por tempo [NV]
Aba de conversa (futuro, dentro do Pause/HUD): lista rolável de linhas + campo de texto
Contêiner RODAPÉ (inferior): prompts do dispositivo ativo (abrir roda · cancelar)
```

**Foco inicial e vizinhos.** Pings não são menu de tela cheia: abrir a roda
(manter botão/tecla **[NV]** de binding) captura a direção do gesto; ←/→ ou
analógico escolhem a fatia; soltar confirma; Esc/cancelar fecha sem ping. No
teclado alternativo, setas percorrem as fatias em ordem circular e Enter
confirma — a fatia inicial é sempre "Aqui" (a mais segura). O chat futuro é
`ListBox` rolável + `TextInput`; foco inicial no campo ao abrir a aba, vizinhos
↑/↓ entre linhas lidas e campo (uma parada de Tab por região, padrão do crate)
**[EV]** https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.ListBox.html .

**Prompts do dispositivo ativo (rodapé/HUD).** Fora da roda, o HUD só mostra o
prompt de abrir a roda no dispositivo ativo; com a roda aberta, o rodapé vira
"escolher · soltar confirma · cancelar" — binding final **[NV]** (não está na
tabela do GDD §12.2).

**Pilha (push/pop).** A roda é **camada efêmera sobre a partida** (não entra na
pilha de telas): abrir/fechar não pausa nem rouba o topo. O chat futuro, se
aberto como aba, é `push` leve sobre a partida (volta com Esc devolvendo foco
ao HUD) — decidido só com a rede (214).

**Estados.**
- *Vazio*: sem rede/nenhum par → a roda nem abre (ou abre só local rotulada
  "ping local" **[NV]** — decisão pendente; padrão honesto é não abrir).
- *Carregando*: não se aplica (gesto síncrono).
- *Erro*: envio falhou (rede caiu) → marcador local some + toast de 1 linha
  "ping não enviado" com forma+texto; nunca fingir entrega.
- *Chat (futuro)*: conexão perdida congela a lista ("desconectado") em vez de
  apagar o histórico lido.

## 2. Direção (visual/sonora/de conteúdo)

Papel picado/carimbo de sinalização de obra: fatia = etiqueta com ícone §7.2 +
verbo curto. LOCK: símbolos iguais aos do mapa/minimapa (mesma linguagem de
estado de ilha da síntese §7.2). EXCLUDES: emoji como fonte (símbolo vira
ícone-imagem — síntese §7.1), ping em forma de mira de FPS genérico, texto de
chat pré-escrito como "conteúdo" do jogo. Tom dos verbos: material e curto.

## 3. Entregáveis (lista fechada)

1. Fatias da roda ×N (N = decisões de design **[NV]**; candidatas: Aqui, Avançar, Coletando, Perigo, Construir) — ícone 128 px + verbo, por fatia.
2. Marcador de mundo por fatia (mesmo glifo + palca/rótulo curto) — variante de cena.
3. Molde do anel (fatia ativa≠só cor: escala+contorno) sobre tokens.
4. Toast "ping não enviado" (forma+texto) — montagem.
5. Chat escrito: **nenhum arquivo agora** — só molde futuro (lista+campo) descrito aqui; entrega depende das pré-condições.

## 4. Especificações técnicas

- Roda dirigida por gesto (direção analógica ou setas), não por Tab through fatias —
  tempos de gesto devem respeitar "nenhum estado depende de cronômetro curto"
  (espírito do GDD §12.4; a janela de 5 s é a exceção canônica e é de gameplay,
  não desta UI).
- Foco visível na fatia ativa (WCAG 2.4.7 AA) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-visible
- Fatias ≥44 px de alvo no diâmetro do anel (WCAG 2.5.8 mínimo 24 CSS px) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum
- Prompts Kenney CC0 **[EV]** https://kenney.nl/assets/input-prompts
- Sem transporte, qualquer "ping" é **[NV]**: medição de latência é outra peça (214).

## 5. Caminho de produção

1. Gate zero = rede real (214). Antes dela: só ícones/moldes como asset, sem função anunciada.
2. Decidir verbos de fatia + vidas úteis do marcador com teste de coordenação local (bots/loopback **[NV]**).
3. Chat escrito só após governança de moderação (GDD §15) — nunca antes "porque o widget existe".
4. Greybox: roda sobre cena local com marcador temporário rotulado local.

## 6. Licença e proveniência (ação obrigatória)

- Ícones de fatia: conjunto original §7.2 ou interinos CC BY 3.0 por item, snapshot+hash §11.
- Verbos/rótulos são texto do projeto. Prompts Kenney CC0 **[EV]** (URL acima).

## 7. Acessibilidade e localização

- Ping nunca é só cor/forma: glifo + verbo na fatia e no marcador.
- Roda operável por setas (sem variar o gesto com precisão de ponteiro) — caminho equivalente a mouse/analógico.
- Sem áudio, o marcador continua legível (GDD §12.4: desativar áudio não remove informação necessária).
- Escala 200%: anel cresce por token; verbos nunca cortados.

## 8. QA — critérios de aceitação (checáveis)

- [ ] **Pré-condição:** nada deste briefing marcado pronto antes da rede (214) existir.
- [ ] Abrir/fechar a roda não pausa a partida nem muda o topo da pilha.
- [ ] Fatia escolhida por setas e por gesto chega ao mesmo marcador.
- [ ] Falha de envio (simulada) → toast nomeado e marcador some.
- [ ] Nenhum rótulo exibido implica latência/ping de rede medido.

## 9. Riscos, alternativas e pendências [NV]

- **Ping [NV]**: ambiguidade propositalmente resolvida aqui — "ping" = marcador de intenção; latência é decisão do 214/spike de rede.
- Binding de abertura ausente do GDD §12.2 **[NV]** — decidir antes do prompt virar final (remapeável no 210).
- Chat sem governança é risco de produto, não de asset: pré-condição 2 bloqueia a entrega textual.
- Spam de pings (cooldown) é regra de jogo **[NV]**, não deste briefing.
