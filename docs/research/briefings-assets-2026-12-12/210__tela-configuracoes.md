# 210 — Tela de configurações (abas, sliders, remapeamento) (tela completa)

> Briefing de asset — Insurgência, 2026-12-12. Verificação web ao vivo em fontes
> primárias; **[EV]** = visto na fonte (com URL) · **[NV]** = não verificado.
> Base: síntese `docs/research/2026-12-12-assets-insurgencia.md` (§7, §7.3) +
> GDD `docs/GDD - Insurgência.md` (§12.2, §12.4).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 210__tela-configuracoes |
| Asset (pt-BR) | Tela de configurações: Vídeo · Áudio · Controles · Acessibilidade · (Jogo) |
| Categoria | ui |
| Onda de criação | bloco 207–218 (telas completas) |
| Prioridade | P0 |
| Depende de (IDs) | bloco 010–024 (fontes/tokens/prompts) · bloco 200–206 (TabList, Slider, Checkbox, RadioGroup) · 207/209 (quem empilha) |
| Bloqueia (IDs) | remapeamento (§12.4) · escala de texto/acessibilidade da partida inteira |
| Impacto no jogador | acessibilidade / legibilidade de gameplay |
| Esforço estimado | L — cinco abas com widgets distintos e persistência; é a tela mais larga do conjunto |
| Estado no repo hoje | ausente — nenhuma configuração persistida no cliente atual |

## 1. Objetivo e papel no jogo

Definir vídeo, áudio, controles remapeáveis (GDD §12.4: "todas as ações podem
ser reatribuídas... remapear altera só a entrada, nunca a janela de 5 s") e
acessibilidade antes/depois da partida (síntese §7.3: Pause/Settings em pilha).
Widgets mapeados da `bevy_ui_widgets` 0.20.1 **[EV]**
https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/ : **TabList** (abas,
`SelectedTab` separado, `TabActivation` decide se seta já seleciona) **[EV]**
https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.TabList.html ;
**Slider** (`SliderValue`/`SliderRange`/`SliderStep`/`SliderPrecision`, e
`SetSliderValue` para controlar por gamepad) **[EV]**
https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.Slider.html ;
**ListBox** (lista de ações remapeáveis) **[EV]**
https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.ListBox.html .

**Wireframe textual (contêineres ancorados — nunca pixel absoluto):**

```text
Raiz = contêiner tela-inteira (safe-area manual)
└─ Painel centrado (coluna)
   ├─ Faixa de abas (TabList horizontal): Vídeo · Áudio · Controles · Acessibilidade
   ├─ Corpo da aba (contêiner coluna com rolagem própria — ScrollArea/Scrollbar)
   │  ├─ linha = rótulo + controle (Slider+valor · Checkbox · RadioGroup · tecla-em-branco)
   │  └─ ... (uma linha por ajuste; altura do alvo por token)
   └─ Barra de ações (linha): Restaurar padrões · (salvar é imediato por controle)
Contêiner RODAPÉ (inferior): prompts do dispositivo ativo
```

Abas mínimas: **Vídeo** (resolução/janela **[NV]** se a API da pinada expõe
troca sem reiniciar, escala de UI 100–200%, modo janela); **Áudio** (master,
música, efeitos — sliders); **Controles** (lista de ações do GDD §12.2 +
capturar nova tecla/botão); **Acessibilidade** (escala de texto, alto contraste,
filtro de daltonismo = só troca paleta, legenda ligada, redução de movimento
**[NV]** de existência no escopo). Aba "Jogo" só se houver ajuste real — não
inventar aba vazia.

**Foco inicial e vizinhos.** Abertura: foco na **aba ativa** da TabList.
←/→ trocam de aba (ativação imediata se `TabActivation` confirmar; senão Enter
confirma) **[EV]** https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.TabList.html .
↓ entra no corpo (primeira linha); dentro do corpo ↑/↓ percorrem linhas — em
`ListBox` a fileira ativa usa `ActiveDescendant` e uma única parada de Tab
**[EV]** https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.ListBox.html .
Slider focado: ←/→ ajustam pelo `SliderStep` (também via `SetSliderValue` por
gamepad) **[EV]** https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.Slider.html .
↑ na primeira linha volta à faixa de abas. Esc = voltar (pop), nunca
"capturar tecla" — captura tem Cancelar explícito.

**Prompts do dispositivo ativo (rodapé).** Último dispositivo; em captura de
remapeamento o rodapé troca para "pressione a nova tecla · [Esc] cancelar"
com glifo tecla-em-branco do dispositivo ativo.

**Pilha (push/pop).** `[Título|Pause] → push(Config) → pop` com foco devolvido
ao invocador. É tela (não modal-sobre-modal) exceto a captura de tecla, que é
um estado local com Cancelar — não empilha Dialog novo.

**Estados.** *Vazio*: aba sem ajustes reais some da faixa (nunca aba vazia).
*Carregando*: valores lidos de forma síncrona do arquivo local ao abrir
**[NV — formato de preferências ainda não existe]**; até lá, padrões em memória.
*Erro*: arquivo de prefs corrompido/ilegível → padrões + toast "configurações
restauradas" (uma linha), nunca tela travada; remapear para tecla já usada →
aviso com opção Trocar/Cancelar (não sobrescrever calado).

## 2. Direção (visual/sonora/de conteúdo)

Mesma linguagem de papelão/lona do 209, painel maior. Slider = trilho demarcado
com marcas de passo visíveis e valor numérico tabular ao lado (número nunca só
na posição do thumb). Checkbox/radio com forma distinta além da cor. LOCK:
tokens do bloco 200–206, tipografia Noto Sans (corpo) + Oswald (título).
EXCLUDES: slider sem número, ícone como único rótulo, texto minúsculo "avançado"
escondendo acessibilidade. Tom dos rótulos: verbo material ("Escala do texto",
"Alto contraste").

## 3. Entregáveis (lista fechada)

1. Faixa TabList (4 abas nomeadas acima) sobre tokens existentes — nenhum PNG novo salvo 9-slice já entregue no bloco 200–206.
2. Linha de slider (trilho/thumb/marcas) × reutilizável; valor textual tabular ao lado (vivo).
3. Linha de checkbox e linha de RadioGroup (ex.: filtro de daltonismo: desligado/protanopia/deuteranopia/tritanopia — conjunto final **[NV]** de escopo).
4. Célula de remapeamento: keycap tecla-em-branco + texto da tecla + botão "capturar"/"restaurar" por ação da tabela §12.2 (mover, interagir, canalizar, Q/W/E/R, sincronia, entrar/sair).
5. Scrollbar da lista de controles (widget do crate) — visual por token.
6. Rodapé de prompts ×3 dispositivos + variante de captura.

## 4. Especificações técnicas

- TabList: orientação por setas + política de ativação; seleção em
  `SelectedTab`, interação emite `ValueChange<Option<Entity>>` **[EV]**
  https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.TabList.html
- Slider: valor/faixa/passo/precisão separados; thumb não se limita sozinho —
  o estilista posiciona **[EV]**
  https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.Slider.html
- Foco visível/não-obscurecido (WCAG 2.4.7 / 2.4.11 AA) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-visible ·
  https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum
- Alvos de linha ≥44 px (mínimo WCAG 2.5.8 = 24 CSS px) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum ;
  sliders contam como um alvo espacial único (nota 1 da 2.5.8) **[EV]** mesma URL.
- Escala de texto 100–200% sem perda (WCAG 1.4.4 via síntese §7.3); contraste
  texto ≥4,5:1, alto-contraste configurável 7:1 (síntese §7.3).
- Prompts Kenney CC0 **[EV]** https://kenney.nl/assets/input-prompts ;
  tecla-em-branco específica **[NV]** até inventário do zip.
- Tradução autorizada pt-BR da WCAG 2.2 **[EV]**
  https://www.w3.org/WAI/standards-guidelines/wcag/translations/

## 5. Caminho de produção

1. Tokens/widgets do bloco 200–206 primeiro (esta tela só monta).
2. Persistência local simples (arquivo de preferências do usuário, fora do pacote do jogo) — formato **[NV]** até spike; nunca dentro de `assets/`.
3. Captura de remapeamento com Cancelar e restauração por ação + global.
4. Greybox: abas com sliders crus de texto; final troca tema sem mudar comportamento.

## 6. Licença e proveniência (ação obrigatória)

- Prompts/andaimes Kenney CC0 **[EV]** (URL no §4) — snapshot + hash no manifesto.
- Widgets são código (crate `bevy_ui_widgets` 0.20.1 **[EV]** índice do crate) — dependência de código, não asset; licenças de dependências seguem o `Cargo.lock`/proveniência do projeto, não este manifesto de assets.
- Nenhum asset raster novo além dos blocos de origem.

## 7. Acessibilidade e localização

Esta tela **é** a acessibilidade do jogo (GDD §12.4): escala de texto, alto
contraste, daltonismo (só paleta; formas intactas), legendas, remapeamento total.
Critérios do GDD: com daltonismo, sincronia segue distinguível por número/forma;
sem áudio, nenhuma informação necessária se perde; remapear sincronia mantém os
5 s. A janela de 5 s **nunca** se estende por aqui (decisão do GDD §12.4).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Trocar aba, linha e valor só por teclado e só por controle.
- [ ] Slider ajustável por setas/gamepad com número sempre visível e correto.
- [ ] Remapear cada ação da tabela §12.2, cancelar captura, restaurar padrão — tudo sem reiniciar.
- [ ] Conflito de tecla avisa antes de sobrescrever.
- [ ] Escala 200% e alto-contraste: nenhuma linha cortada, foco visível.
- [ ] Persistência sobrevive a fechar/reabrir (quando o arquivo de prefs existir).

## 9. Riscos, alternativas e pendências [NV]

- Troca de resolução/modo de janela em runtime na pinada **[NV]** — pode exigir aplicar no próximo boot com aviso honesto.
- Formato/local de preferências **[NV]** (decisão de implementação, fora deste briefing de assets).
- Conjunto de filtros de daltonismo e redução de movimento **[NV]** de escopo — definir com teste com jogadores antes de prometer no rótulo.
