# 205 — Loja/Oficina (grade focável, débito na reserva, cadeado tier 2/3)

> Briefing de asset de UI do bloco 200–206. Base: `_TEMPLATE-briefing.md`, síntese
> §7 linhas 374 e 397 (“grade focável, cadeado tier 2/3 fora da Comuna”), GDD
> §10.3 “W — Oficina de Campo” linhas 581–586 **[EV local]**:
> “banca ativa por 45 s que vende itens de nível 1 … Cada compra debita Ouro e
> Materiais da reserva do time” / “Itens de nível 2 e 3 não aparecem na Oficina
> de Campo”. Tokens de grade/botão e ícones de item: cross-ref 010–024.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 205__loja-oficina-ui |
| Asset (pt-BR) | Loja/Oficina — grade de itens compráveis com custo na reserva do time e cadeado de tier |
| Categoria | ui |
| Onda de criação | bloco 200–206 |
| Prioridade | P0 |
| Depende de (IDs) | 010–024 (tokens botão/slider/scrollbar, ícones item tier 1–3, painel de recursos); 200 (Fôlego p/ custo da banca c/ 204) |
| Bloqueia (IDs) | 207–218 (telas de compra completa); economia do sim (contrato de débito) |
| Impacto no jogador | legibilidade de gameplay (o que posso comprar, com que reserva) + acessibilidade (grade só por gamepad) |
| Esforço estimado | L — grade focável + 3 estados de compra + cadeado contextual; reusar ListBox/botão headless |
| Estado no repo hoje | ausente — sem loja no cliente; economia do sim tem Materiais/Suprimentos em comandos de teste **[EV local]** AGENTS do repo; UI de compra não existe |

## 1. Objetivo e papel no jogo

Painel que abre **dentro da Oficina de Campo** (banca do Artesão, raio 5 m,
45 s — GDD **[EV local]**) ou **na Comuna** (banca permanente): grade de itens
com ícone (010–024), nome pt-BR, **custo debitado da reserva do time** (Ouro +
Materiais compartilhados — nunca saldo pessoal nesta tela), e botão Comprar.
Fora da Comuna, itens **tier 2/3 aparecem com cadeado** (ou não aparecem na
Oficina de Campo — GDD diz “não aparecem”; síntese §7.3 diz “cadeado tier 2/3
fora da Comuna” — reconciliação §9: na Oficina de Campo = **ausentes**; na
Comuna com tier travado por progressão = **cadeado visível**. Não misturar).

Se ausente: compra vira comando de debug sem leitura de custo — o jogador não
sabe que está gastando a reserva **do time** (quebra o pilar Materialismo
Histórico/ação coletiva do painel de recursos, GDD §12.3).

## 2. Direção (visual/sonora/de conteúdo)

- **Grade** de células (ícone grande + nome + custo “12 Ouro · 4 Materiais —
  Reserva do time”) em contêiner rolável; célula selecionada = **moldura
  dupla + mira nos cantos** (forma), não só brilho; comprado = selo losango;
  sem reserva = custo riscado **em forma** (X sobre o custo) + moldura tracejada.
- **Cadeado tier 2/3:** cadeado de 010–024 **sobre o ícone** + pips de tier
  “T2/T3” em **triângulos** (1/2/3 triângulos = tier, nunca só número-cor);
  texto “Só na Comuna” sob o nome quando cadeado por lugar.
- **LOCKS:** débito sempre da reserva do time (cópia visível no cabeçalho:
  “Reserva do time: Ouro N · Materiais N”, espelhando o painel de recursos de
  010–024); sem saldo pessoal nesta tela; confirmação só com botão focado.
- **EXCLUDES:** moeda pessoal inventada; magia/“loot”; texto em imagem;
  cadeado só por cor; compra por clique-herdado sem foco visível.

### Matriz estado da célula × forma

| Estado | Moldura/forma | Ícone | Custo | Ação |
|---|---|---|---|---|
| Disponível | contínua | ícone cheio | número tabular | Comprar focável |
| Focado (gamepad/teclado) | **moldura dupla + miras de canto** | idem | sublinhado | Enter/A confirma |
| Comprado (posse) | selo losango no canto | ícone c/ marca de posse | “—” | desabilitado c/ rótulo |
| Sem reserva | **tracejada + X sobre o custo** | ícone dessaturado | X vermelho redundante | desabilitado |
| Cadeado tier 2/3 (fora da Comuna) | cadeado sobre ícone + triângulos T2/T3 | ícone sob cadeado | custo oculto (“?”) | não focável p/ compra; focável p/ leitura do motivo |
| Ausente (Oficina de Campo) | **célula inexistente** (grade menor) | — | — | tier 2/3 (§9) |

WCAG 1.4.1: cor nunca é o único meio **[EV]**
https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html

## 3. Entregáveis (lista fechada)

1. `loja-container` — painel rolável (9-slice 010–024) com cabeçalho da reserva.
2. `loja-cabecalho-reserva` — “Reserva do time” + Ouro/Materiais tabulares (espelho do painel 010–024, sem redesenhar ícones).
3. `loja-celula-molde` — célula = ícone+nome+custo+estado (grade `ListBox`, ver §4).
4. `loja-cadeado-tier` — cadeado sobre ícone + triângulos T1/T2/T3 (cadeado de 010–024; triângulos em código).
5. `loja-selo-posse` — selo losango “comprado” (SVG → PNG 64 px).
6. `loja-sem-reserva` — X sobre o custo + moldura tracejada (código).
7. `loja-confirmacao` — linha de confirmação focável (“Comprar por 12 Ouro · 4 Materiais da reserva?”) com `Button` headless.
8. `loja-contact-sheet` — grade nos 6 estados × 100%/200% (incl. grade reduzida de Oficina de Campo).

Ícones dos 5 itens (Bandagem de Lona, Alavanca-item, Ração, Capacete de
Milícia, Bigorna Portátil — síntese §7.2 **[EV local]**) vêm de 010–024.

## 4. Especificações técnicas

- **Bevy 0.20.1:** grade como `ListBox`+`ListItem` (foco em “active row” via
  `ActiveDescendant` p/ não tabular por célula) **[EV]**
  https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/
  Compra via `Button` headless: emite `Activate` ao soltar o clique **[EV]**
  https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/struct.Button.html
  e nunca antes — observer de `Activate` valida reserva **no ato** e debita no
  espelho do sim; sem `Activate`, nenhuma mudança de reserva. Lista longa usa
  `Scrollbar` headless do mesmo crate **[EV]** URL do crate em §4.
  `Val::Em/Rem` p/ escala **[EV]**
  https://docs.rs/bevy_ui/0.20.1/bevy_ui/enum.Val.html
- **Alvos/escala:** células ≥44×44 CSS px (alvo WCAG 2.5.8 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html ;
  44 é o Enhanced 2.5.5 citado nessa página **[EV]** mesma URL — o mínimo
  normativo é 24×24, este briefing adota 44 por ser tela de compra em TV);
  espaçamento impede círculos de 24 px se intersectarem (regra de *spacing*
  da 2.5.8 **[EV]** mesma URL). Texto ≥18 px PC / ≥26 px TV @1080p **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/101
  Contraste texto ≥4.5:1 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html ;
  moldura de foco/cadeado ≥3:1 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html
  Escala 200% sem perda, rolagem em 1 eixo **[EV]** XAG 101 (URL acima).
- **Foco gamepad (obrigatório — tela focável #1 do bloco):** foco inicial =
  primeira célula disponível; setas movem (`auto_directional_navigation`
  0.20.1 **[EV]** https://docs.rs/bevy_ui/0.20.1/bevy_ui/ ); anel de foco =
  moldura dupla + miras (forma, ≥3:1 1.4.11 acima) e **nunca totalmente
  oculto** (WCAG 2.4.11 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum.html ):
  célula focada rola p/ dentro (`ScrollIntoView` do crate **[EV]** URL §4)
  antes de aceitar entrada. Mouse e foco coexistem: hover **não** move o foco.
  Célula com cadeado é focável só p/ leitura (“Só na Comuna”) — não compra.
- **Eventos que dirigem:** `Changed<ReservaTime>` (cabeçalho+todos os custos),
  `Changed<PossuiItem>`, `Changed<LocalEhComuna>` (grade inteira troca
  ausente↔cadeado), `Changed<FocoCelula>` (via `ActiveDescendant`), e
  `On<Activate>` (botão Comprar) → comando-de-compra no espelho. Observer
  redesenha só a célula tocada. Sem polling de `Query` por frame.
- **Exceções contínuas justificadas:** (a) **contagem da banca 45 s** visível
  no cabeçalho da Oficina de Campo — contínua por natureza; número tabular por
  `Changed<SegundosBanca>`, forma muda no fim (painel fecha). (b) **scroll**
  — posição contínua do usuário; `Scrollbar` move o alvo diretamente **[EV]**
  URL do crate §4 (exceção documentada do próprio crate). Nenhuma outra
  animação livre: hover é estático.

## 5. Caminho de produção

1. Greybox: grade de quadrados+texto com `ListBox` real (foco já testável).
2. Ícones de item de 010–024; cadeado/triângulos/selo originais mínimos (SVG→PNG 64 px).
3. Ligar débito: observer `Activate` → validação de reserva → espelho do sim → `Changed<ReservaTime>` → feed 204 (“−12 Ouro (reserva)”). **Sem débito otimista na UI antes do `Changed`.**
4. Validar só-gamepad (desligar mouse) + minimizado 100%/200%.

## 6. Licença e proveniência (ação obrigatória)

- Código/grade originais; ícones de item/cadeado de 010–024 sob a licença
  **daquele** briefing **[EV local]** síntese §7.2 (CC BY 3.0 por ícone no
  interino → originais no final).
- Manifesto §11 (síntese linhas 531–534) + `LICENSES/` **[EV local]**;
  hashes **[NV]** até integração.

## 7. Acessibilidade e localização

- Estado por forma (matriz §2): WCAG 1.4.1 **[EV]** URL §2; XAG 103 (texto+
  símbolo+forma) **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/103
- Foco visível/não-obscurecido/submetido a 200%: XAG 101 **[EV]** URL §4;
  WCAG 2.4.11/1.4.11/2.5.8 **[EV]** URLs §4. Alto contraste ≥7:1 **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/102
  (XAG 102) mantendo cadeado/forma.
- Localização: nomes de item e “Reserva do time” pt-BR; custos com números
  tabulares (sem “mil” abreviado em PT — usar separador pt-BR); glossar
  “tier” (nível) na 1ª ocorrência. DE **[NV]** (sem WCAG 2.2 DE autorizada **[EV]**
  https://www.w3.org/WAI/standards-guidelines/wcag/translations/ ).
- Erro de compra (sem reserva) é **texto no feed 204 + X na célula**, nunca só
  som/cor: áudio desligado não apaga informação (GDD §12.4 **[EV local]**).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Só gamepad: abrir, focar 1ª célula, comprar tier 1 — reserva baixa exato do custo (teste com espelho; saldo pessoal inalterado).
- [ ] Fora da Comuna/Oficina: tier 2/3 ausentes (Oficina) ou cadeados com motivo legível (Comuna travada) — nunca compráveis.
- [ ] Foco nunca some atrás de scroll/toast (2.4.11) a 100% e 200%.
- [ ] `Activate` sem reserva não debita (log do espelho sem `Changed<ReservaTime>`).
- [ ] Manifesto+licenças; cliente minimizado; grade sem pixel absoluto de tela.

## 9. Riscos, alternativas e pendências [NV]

- **Cross-ref 010–024:** tokens (botão 5 estados, scrollbar, painel 9-slice),
  ícones de item tier 1–3 + cadeado, painel de recursos — definidos lá;
  bloco 010–018 já no disco em 12/12/2026; 019–024 pendentes **[EV local]**.
- **[NV] Reconciliação GDD×síntese:** GDD “Itens de nível 2 e 3 não aparecem
  na Oficina de Campo” **[EV local]** linha 586 vs. síntese “cadeado tier 2/3
  fora da Comuna” (linha 397) — este briefing: Oficina = **ausentes** (GDD,
  regra do Artesão); **cadeado** só p/ item presente mas travado na Comuna.
  Se design preferir cadeado também na Oficina, trocar §2/§5 e registrar em
  `docs/PROGRESSO.md` — não inventar regra aqui.
- **[NV]** Custos concretos (Ouro/Materiais por item) e catálogo final da
  Comuna: GDD §9.3/§10.3 dão valores parciais **[EV local]** — tabela completa
  pendente de balanceamento.
- **[NV]** Sem rede real: compra “do time” é espelho local; reconciliação
  servidor (autoridade) entra com Lightyear — UI já trata `Changed` como verdade.
- Alternativa rejeitada: débito pessoal com “empréstimo do time” — contradiz
  o GDD (“reserva compartilhada”) **[EV local]** linha 581.
