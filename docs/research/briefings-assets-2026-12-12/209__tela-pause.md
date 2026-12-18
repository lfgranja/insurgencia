# 209 — Tela de pausa (pause sobre a partida) (tela completa)

> Briefing de asset — Insurgência, 2026-12-12. Verificação web ao vivo em fontes
> primárias; **[EV]** = visto na fonte (com URL) · **[NV]** = não verificado.
> Base: síntese `docs/research/2026-12-12-assets-insurgencia.md` (§7.3) +
> GDD `docs/GDD - Insurgência.md` (§12, §12.4).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 209__tela-pause |
| Asset (pt-BR) | Tela de pausa: continuar, configurações, abandonar partida |
| Categoria | ui |
| Onda de criação | bloco 207–218 (telas completas) |
| Prioridade | P0 |
| Depende de (IDs) | bloco 010–024 (fontes/tokens/prompts) · bloco 200–206 (modal, botões) · 210 (configurações) |
| Bloqueia (IDs) | retorno à partida (pop) · 212 (pós-partida via abandonar) |
| Impacto no jogador | legibilidade de gameplay / acessibilidade |
| Esforço estimado | S — modal sobre a partida com 3 ações; custo está na regra de foco-trap e confirmação |
| Estado no repo hoje | ausente — nenhuma pausa no cliente atual |

## 1. Objetivo e papel no jogo

Suspender a sessão local sem sair da partida (síntese §7.3: "Pause/Settings em
pilha c/ foco inicial"). É a porta para configurações (210) e para abandonar —
abandonar pede confirmação porque encerra sem Autogestão na Ilha Central
(GDD §6). A pausa é local: em rede real futura ela **[NV]** não pausa os pares
— este briefing vale para o espelho local atual e deve ser revisitado quando a
rede existir (ver 214).

**Wireframe textual (contêineres ancorados — nunca pixel absoluto):**

```text
Raiz = contêiner tela-inteira (âncora: 4 bordas)
├─ Barreira (âncora: tela inteira, dim parcial — a partida continua visível atrás)
└─ Painel MODAL centrado (âncora: centro; contêiner coluna, largura por token)
   ├─ Título "Pausado" (Oswald)
   ├─ Resumo da partida em 1 linha (tempo · ilhas capturadas) — texto vivo, não focável
   ├─ Coluna de ações (Button ×3): Continuar · Configurações · Abandonar partida
   └─ (confirmação de abandonar = Dialog modal aninhado, ver pilha)
Contêiner RODAPÉ (âncora: inferior, linha): prompts do dispositivo ativo
```

**Foco inicial e vizinhos.** Foco inicial em **Continuar** (ação segura).
↑/↓ entre as 3 ações com wrap; Esc/botão B faz a mesma coisa que Continuar
(`pop`). Configurações abre por cima (ver pilha): ao voltar, foco retorna a
Configurações. O foco fica **preso no modal** enquanto aberto: com
`ModalDialog`, o `Dialog` prende o foco e é sustentado por `ModalDialogBarrier`
**[EV]** https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.Dialog.html
— a partida atrás nunca recebe foco nem inputs de jogo.

**Prompts do dispositivo ativo (rodapé).** Último dispositivo: confirmar /
voltar (Esc ou B). Em controle, "voltar" nunca pode ser o mesmo botão que
confirma Continuar sem rótulo distinto no rodapé.

**Pilha (push/pop).** `[Partida] → push(Pause) → push(Config-210) → pop → Pause → pop → Partida`.
Pedir pausa de novo com Pause já no topo é no-op (não empilhar duas).
Abandonar: `push(Confirmação modal)` — `RequestClose` vem de clique na
barreira, Esc ou botão fechar **[EV]**
https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/
— confirmar faz `pop` de tudo e segue para Pós-partida (212) como abandono;
cancelar devolve foco a Abandonar.

**Estados.** *Vazio*: não se aplica. *Carregando*: não se aplica (tela síncrona).
*Erro*: se o resumo da partida não puder ser lido, a linha some — as ações
continuam (erro de leitura nunca trava a pausa).

## 2. Direção (visual/sonora/de conteúdo)

Painel de papelão prensado/lona encerada sobre suporte de madeira — material de
obra, não vidro flutuante. Barreira escurece sem apagar a partida (o jogador
mantém a noção da ilha). LOCK: mesmos tokens/painel 9-slice do bloco 200–206;
título em Oswald. EXCLUDES: blur pesado, animação fantástica de abertura, cor
de "alerta" neon no Abandonar (vermelho aparece só na confirmação, com forma+
texto). Tom: "Continuar", "Configurações", "Abandonar partida".

## 3. Entregáveis (lista fechada)

1. Painel modal 9-slice (token do bloco 200–206; aqui só a montagem da tela).
2. Barreira/dim (cor+alpha por token; 1 entrada de tema).
3. Diálogo de confirmação de abandono (montagem: título, 1 frase ≤2 linhas, botões Manter jogando/Abandonar).
4. Linha-resumo da partida (texto vivo; nenhum arquivo).
5. Rodapé de prompts ×3 dispositivos.

## 4. Especificações técnicas

- `Dialog` + `ModalDialog`: prende foco, barreira dedicada; sem `ModalDialog`
  vira janela flutuante não-bloqueante **[EV]**
  https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.Dialog.html
- `RequestClose` por barreira/Esc/fechar **[EV]** (índice do crate)
  https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/
- Foco visível (WCAG 2.4.7 AA) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-visible ; foco não
  obscurecido (2.4.11 AA) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum
- Alvos ≥44 px; mínimo WCAG 2.5.8 = 24×24 CSS px **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum
- HUD dirigido por eventos: abrir Pause não faz polling do espelho (síntese §7).
- Prompts Kenney CC0 **[EV]** https://kenney.nl/assets/input-prompts

## 5. Caminho de produção

1. Montar sobre tokens/modal do bloco 200–206 (não desenhar painel novo aqui).
2. Ligar ações ao estado da pilha de telas (push/pop com devolução de foco).
3. Greybox = painel cru com botões de texto; final só troca o tema.

## 6. Licença e proveniência (ação obrigatória)

- Nenhum asset novo além de tokens/prompts já licenciados nos blocos de origem.
- Se o painel 9-slice vier de Kenney UI Pack (andaime CC0, síntese §7.2): snapshot + hash no manifesto §11.
- Registro por arquivo-participante conforme §11.1 da síntese.

## 7. Acessibilidade e localização

- Foco preso no modal é acessibilidade, não só estética: teclado/controle não
  vazam para a partida atrás (2.4.11, modal bem-construído passa) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum
- Confirmação de abandonar anuncia consequência em texto (não só ícone).
- Escala 200% sem perder as 3 ações; pt-BR glifos completos.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Pausar abre com foco em Continuar; Esc volta à partida por qualquer dispositivo.
- [ ] Com Pause aberta, nenhum input de jogo (Q/W/E/R, mover) atravessa a barreira.
- [ ] Configurações por cima volta com foco restaurado em Configurações.
- [ ] Abandonar exige confirmação; cancelar devolve à partida sem efeito colateral.
- [ ] Abrir Pause duas vezes não empilha duplicatas.
- [ ] Foco visível e não-obscurecido a 200% de escala.

## 9. Riscos, alternativas e pendências [NV]

- Semântica de "pausa" em rede real **[NV]** — com rede, Pause vira "menu local" e o briefing precisa de revisão (não pausar pares).
- Tecla/botão de pausa não está na tabela do GDD §12.2 **[NV]** — Esc é o candidato; decisão de design pendente (registrar no GDD antes de cravar prompt).
- `Dialog` arrastável existe no crate **[EV]** — não usar arrastar aqui (modal de pausa é fixo).
