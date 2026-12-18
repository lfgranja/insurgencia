# 208 — Tela de embarque: escolha entre as seis funções (tela completa)

> Briefing de asset — Insurgência, 2026-12-12. Verificação web ao vivo em fontes
> primárias; **[EV]** = visto na fonte (com URL) · **[NV]** = não verificado.
> Base: síntese `docs/research/2026-12-12-assets-insurgencia.md` (§7.1–§7.3) +
> GDD `docs/GDD - Insurgência.md` (§10, §12, §12.5).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 208__tela-embarque-funcoes |
| Asset (pt-BR) | Tela de embarque: seis cartas de função (Intelectual, Artesão, Agitador, Camponês, Guerreiro, Mercantil) |
| Categoria | ui |
| Onda de criação | bloco 207–218 (telas completas) |
| Prioridade | P0 |
| Depende de (IDs) | bloco 010–024 (fontes/tokens/prompts) · bloco 070–079 (silhuetas das seis funções) · ícones de habilidade do §7.2 da síntese · bloco 200–206 |
| Bloqueia (IDs) | partida (HUD de slots Q/W/E/R nasce da função escolhida) · 211 (carregamento recebe a função) |
| Impacto no jogador | legibilidade de gameplay / identidade |
| Esforço estimado | M — seis cartas de um molde único; o trabalho é o conteúdo legível por carta, não seis artes distintas |
| Estado no repo hoje | ausente — cliente entra direto na cena; função existe no sim (`Funcao`) sem tela de escolha |

## 1. Objetivo e papel no jogo

Escolher a função com que o jogador embarca na partida (síntese §7.3: "Embarque
(6 cartas)"). Cada carta é um `ListItem` dentro de um `ListBox` **[EV]**
https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.ListBox.html :
contém vários `ListItem`, implementa navegação por Tab e atalhos de teclado e
emite `ValueChange` com a entidade selecionada — o padrão serve exatamente para
"escolher um entre seis". A função escolhida define os conjuntos Q/W/E/R do
GDD §10 (ex.: Intelectual — Discurso Inspirador, Propaganda, Análise
Materialista, Plano Mestre). Nada aqui é tutorial: no máximo 3 linhas por carta
de descrição objetiva (GDD §12.5 proíbe texto longo nos primeiros 2 minutos).

**Wireframe textual (contêineres ancorados — nunca pixel absoluto):**

```text
Raiz = contêiner tela-inteira (safe-area manual)
├─ Cabeçalho (âncora: topo-centro, coluna)
│  ├─ Título "Embarque" (Oswald)
│  └─ Subtítulo ≤1 linha: "Escolha sua função na Comuna"
├─ Grade de cartas (âncora: centro; contêiner grade 3×2 que flui)
│  └─ Carta ×6 (contêiner coluna): retrato/silhueta · nome da função ·
│     papel em 1 frase · 4 mini-ícones Q/W/E/R · selo "já escolhida" (se houver)
├─ Painel de detalhe (âncora: centro-direita ou abaixo da grade, muda por evento)
│  └─ Nome + 4 habilidades com custo/recarga (dados do GDD §10, texto vivo)
└─ Contêiner RODAPÉ (âncora: inferior, linha)
   └─ Prompts do dispositivo ativo: confirmar · navegar · voltar
```

**Foco inicial e vizinhos.** Foco inicial na carta **Intelectual** (primeira).
Dentro do `ListBox`: ←/→ ciclam entre cartas da mesma fileira, ↑/↓ entre
fileiras (3×2), com wrap-around; a linha ativa usa `ActiveDescendant` (a fileira
não vira dezenas de paradas de Tab) **[EV]**
https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.ListBox.html .
Enter/clique confirma a carta focada → detalhe ganha foco nos botões
Embarcar/Voltar. Vizinhos explícitos: Embarcar ↓ do detalhe; Voltar ← e rodapé.

**Prompts do dispositivo ativo (rodapé).** Troca com o último input, como no
207: teclado+mouse / Xbox / PlayStation genérico (mapa de console do GDD §12.2
é **[SUPOSIÇÃO]**). No controle, confirmar = botão superior direito + D-pad
para escolher habilidade conforme GDD §12.2 — aqui só a escolha de função.

**Pilha (push/pop).** `[Título] → push(Embarque) → push(Carregamento-211)`.
Voltar faz `pop` para Título devolvendo foco a Jogar. Confirmar função é
transição de fluxo (não modal): a pilha é substituída por Carregamento.

**Estados.** *Vazio*: nenhuma função liberada (não deve ocorrer no base; se
ocorrer, carta única "Embarque indisponível" + Voltar focado).
*Carregando*: retratos ainda não carregaram → silhueta greybox + nome primeiro
(o nome nunca depende da imagem). *Erro*: dados de habilidade ausentes → carta
mostra só nome/papel e Embarcar continua habilitado (erro de dado ≠ bloqueio).

## 2. Direção (visual/sonora/de conteúdo)

Carta = cartaz de convocação colado: silhueta do bloco 070–079, faixa com o
nome em Oswald, papel em Noto Sans. Uma cor-acento por função (material da
ferramenta de trabalho de cada papel), sempre com forma+texto redundantes —
nunca só cor. LOCK: moldura de carta, posição dos 4 mini-ícones Q/W/E/R e
tipografia iguais nas seis. EXCLUDES: aura mágica, pose de super-herói solitário
(o tom é coletiva — ninguém vence sozinho, GDD §12.1/P4), marca real, texto em
IA dentro do retrato. Tom: imperativo curto e material ("Organiza e revela",
"Constrói e repara") derivado das descrições do GDD §10.

## 3. Entregáveis (lista fechada)

Por função (×6: Intelectual, Artesão, Agitador, Camponês, Guerreiro, Mercantil):
1. Retrato/silhueta da carta (PNG RGBA 512 px de autoria → rasterizado; vem do bloco 070–079, aqui só o recorte de carta).
2. 4 mini-ícones de habilidade embutidos na carta (do conjunto §7.2 da síntese; interinos Game-Icons.net CC BY 3.0 curados → originais).
3. Acento de cor da função (token — não é arquivo; 1 entrada no tema ×6).
Comuns:
4. Moldura de carta 9-slice (selected/focused/disabled por token, foco ≠ só cor).
5. Selo "escolhida" (forma + texto, PNG 128 px).
6. Rodapé de prompts ×3 dispositivos (como no 207).

## 4. Especificações técnicas

- `ListBox`/`ListItem`: exclusão mútua, navegação Tab/teclado e `ValueChange`
  **[EV]** https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.ListBox.html
- Estado externo: o widget emite proposta; o app atualiza modelo e widget
  (MVC do crate) **[EV]** https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/
- Foco visível (WCAG 2.4.7 AA) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-visible ; foco não
  obscurecido pelo painel de detalhe (2.4.11 AA) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum
- Carta inteira é o alvo (≥44 px lógicos; mínimo WCAG 2.5.8 = 24×24 CSS px)
  **[EV]** https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum
- Ícones de habilidade: PNG RGBA 256 px (síntese §7.2), legíveis a 24 px.
- Textos de habilidade são dados vivos (mudam sem novo asset).

## 5. Caminho de produção

1. Silhuetas/retratos do bloco 070–079 aprovados em escala de carta.
2. Ícones interinos curados (Game-Icons.net CC BY 3.0, atribuição por ícone) enquanto o conjunto original §7.2 não fecha.
3. Montar molde de carta uma vez; instanciar ×6 trocando retrato/acentos/dados.
4. Greybox provisório: cartas só com nome+papel (sem retrato) — jogável antes da arte final.

## 6. Licença e proveniência (ação obrigatória)

- Interinos: Game-Icons.net **CC BY 3.0** com crédito **por ícone** no manifesto
  e na tela de créditos (213); curadoria anti-fantasia (síntese §7.2).
- Silhuetas/retratos: originais do projeto. Prompts Kenney CC0 **[EV]**
  https://kenney.nl/assets/input-prompts
- Manifesto por arquivo conforme §11.1 da síntese (hash, SPDX, fonte_url, autor).
- Vedado: CC BY-SA/-NC/-ND no pacote distribuído (síntese §0.4).

## 7. Acessibilidade e localização

- Cada carta anuncia função + papel por texto (não depende de retrato/cor).
- Foco ≠ só cor: moldura deslocada + selo; estados distinguíveis com filtro de daltonismo (GDD §12.4).
- Escala 200%: grade 3×2 vira 2×3 ou 1×6 por reflow do contêiner (sem scroll horizontal obrigatório).
- Descrições ≤3 linhas (GDD §12.5); pt-BR com glifos completos; "ultimate" glossado na 1ª ocorrência do material final se usado.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Escolher as 6 funções só por teclado e só por controle, com foco visível o tempo todo.
- [ ] Detalhe troca por evento de seleção (nunca polling por frame).
- [ ] Trocar de dispositivo atualiza o rodapé de prompts.
- [ ] Sem retrato carregado, a carta continua identificável (nome+papel+ícones).
- [ ] 200% de escala: nenhuma carta cortada; foco nunca coberto pelo detalhe.
- [ ] Créditos dos interinos CC BY registrados por ícone no manifesto.

## 9. Riscos, alternativas e pendências [NV]

- Ícones originais §7.2 ainda não existem: interino CC BY pode ficar meses — risco de crédito esquecido; mitigar com o passo 6 antes do 1º build público.
- Nomes/custos de habilidades podem mudar no GDD §10: por isso são texto vivo, nunca baked na carta.
- `ActiveDescendant` em gamepad na pinada 0.20.1: comportamento de ←/→ entre fileiras **[NV]** até spike no cliente minimizado.
