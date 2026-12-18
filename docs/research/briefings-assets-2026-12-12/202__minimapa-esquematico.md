# 202 — Minimapa esquemático (grafo de nós, legenda dos 6 estados)

> Briefing de asset de UI do bloco 200–206. Base: `_TEMPLATE-briefing.md`, síntese
> §7 linhas 375 e 395 (“minimapa esquemático por nós (não screenshot), legenda dos
> 6 estados”), GDD §9.1 (tabela de estados, linhas 441–448) e §12.3 “Mapa de
> rotas não linear” (linhas 990–997). Forma do nó/legenda/tokens: cross-ref
> 010–024; este briefing define o **componente** e o **grafo**, não os tokens.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 202__minimapa-esquematico |
| Asset (pt-BR) | Minimapa esquemático — grafo de nós de ilhas com legenda dos 6 estados de ilha |
| Categoria | ui |
| Onda de criação | bloco 200–206 |
| Prioridade | P1 (síntese §7.3 marca “P0/P1”; mapa completo vai a §12 passo 7/P1) |
| Depende de (IDs) | 010–024 (tokens, ícones de estado de ilha, fonte); 206 (mesmo grafo em tela cheia); dados do grafo de ilhas (design — ver §9) |
| Bloqueia (IDs) | 206__mapa-completo (reusa grafo+legenda) |
| Impacto no jogador | legibilidade de gameplay (para onde ir / o que já caiu) + acessibilidade |
| Esforço estimado | M — nós/arestas em código + legenda com 6 formas; sem arte de terreno |
| Estado no repo hoje | ausente — nenhum minimapa no cliente (HUD texto/polling, síntese §7) **[EV local]** |

## 1. Objetivo e papel no jogo

Caixa compacta ancorada (canto superior, posição de 010–024) com o arquipélago
como **grafo esquemático**: cada ilha = 1 nó geométrico; rotas = arestas entre
nós; **nunca** screenshot/câmera 3D do mundo. O jogador lê: (a) onde estou
(marcador), (b) quais ilhas já converti, (c) qual é a próxima preparada/ativa.
GDD §12.3: “o mapa desenha as três rotas como cadeias de ilhas e o Delta do
Comércio como uma malha de pelo menos 5 nós” **[EV local]** GDD linha 994;
ilhas não capturadas têm contorno tracejado, capturadas preenchido, Ilha Central
com destaque duplo (linha 995) **[EV local]**.

Se ausente: navegação vira tentativa — o jogador não vê a rede não-linear nem o
avanço (loop do GDD §7) sem andar até cada ponte. Fallback greybox: lista textual
de ilhas por estado (a legenda abaixo já serve como fallback textual).

## 2. Direção (visual/sonora/de conteúdo)

- **Nó = forma geométrica** (losango/círculo/hexágono por estado, ver legenda);
  **aresta = linha** contínua (rota aberta), tracejada (rota não alcançada),
  pontilhada (rota temporária de “Estabelecer Rotas Comerciais”/“Ponte
  Provisória”, GDD linha 996 **[EV local]**).
- **LOCKS:** posições relativas das rotas (Superior/Central/Delta) estáveis entre
  partidas (mesmo grafo, só os estados mudam); Ilha Central sempre no centro com
  anel duplo; marcador do jogador = triângulo orientado; legenda fixa com os 6
  estados + modificadores, em linguagem pt-BR.
- **EXCLUDES:** screenshot/render 3D do terreno; textura de mapa real; cor como
  único código de estado; “bússola fantástica”/magia; minimapa girando com a
  câmera (norte fixo — orientação é decisão de leitura, não física).

### Legenda dos 6 estados (GDD §9.1) — FORMA distinta por estado

| # | Estado (GDD §9.1) | Forma do nó | Preenchimento | Rótulo na legenda | Sinal do sim |
|---|---|---|---|---|---|
| 1 | Latente — não alcançada | losango **vazio tracejado** | nenhum | “Latente” | `ilha_bloqueada` |
| 2 | Preparado — canalização 6 s feita | círculo **tracejado espesso** + bandeirinha | parcial (hachura) | “Preparado” | `terreno_preparado` |
| 3 | Ativo — desafio em curso | hexágono **preenchido** c/ ponta para cima | cheio | “Ativo” | `desafio_iniciado` |
| 4 | Contestado — interrupção | losango c/ **X interno** | cheio furado | “Contestado” | `contestacao` |
| 5 | Convertido — objetivo cumprido | círculo **preenchido** (borda contínua grossa) | cheio | “Convertido” | `ilha_convertida` |
| 6 | Reconvertido — retomada pela Corporação | hexágono **invertido** preenchido | cheio | “Reconvertido” | `ilha_perdida` |

**Modificadores (não são estados, sobrepõem a forma):** Ilha Central = anel duplo
ao redor de qualquer forma; ilha bloqueada/cadeado = cantoneira de cadeado
(ícone 010–024) no canto do nó; jogador aqui = triângulo no centro do nó; rota
temporária = aresta pontilhada. ⚠️ Divergência registrada: a síntese §7.2 lista
também “bloqueada” e “Ilha Central” entre os estados de ícone **[EV local]**
síntese linha 375 — aqui tratadas como modificadores para manter **6 estados**
(GDD §9.1) sem inventar 7º/8º estado de regra (ver §9).

## 3. Entregáveis (lista fechada)

1. `minimapa-grafo` — contêiner + nós/arestas em código (posições de layout dos dados do grafo).
2. `minimapa-no-latente` — losango tracejado vazio (forma de token/borda).
3. `minimapa-no-preparado` — círculo tracejado + bandeirinha (SVG → PNG 64 px marcador).
4. `minimapa-no-ativo` — hexágono preenchido (token).
5. `minimapa-no-contestado` — losango + X interno (X: SVG → PNG 64 px).
6. `minimapa-no-convertido` — círculo preenchido borda grossa (token).
7. `minimapa-no-reconvertido` — hexágono invertido preenchido (token).
8. `minimapa-anel-central` — anel duplo (código).
9. `minimapa-marcador-jogador` — triângulo orientado (SVG → PNG 64 px).
10. `minimapa-arestas` — 3 estilos: contínua/tracejada/pontilhada (código).
11. `minimapa-legenda` — caixa com 6 formas + 4 modificadores + rótulos (texto nativo).
12. `minimapa-contact-sheet` — grafo em latente/convertido de referência × 100%/200%.

Nenhum PNG de terreno/screenshot; formas são primitivas de token + 3 glifos SVG.

## 4. Especificações técnicas

- **Bevy 0.20.1:** grafo montado com `Node` absolutos **dentro do contêiner do
  minimapa** (posições relativas ao grafo − exceção justificada abaixo; HUD
  geral é ancorado por contêineres, síntese §7 **[EV local]**). Widgets
  headless/estado externo **[EV]**
  https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/ ;
  `Val::Px/Percent/Em/Rem` **[EV]** https://docs.rs/bevy_ui/0.20.1/bevy_ui/enum.Val.html ;
  navegação automática `auto_directional_navigation` **[EV]**
  https://docs.rs/bevy_ui/0.20.1/bevy_ui/
  SVG só autoria → PNG offline (sem loader SVG 0.20.1) **[EV local]** síntese §0.3.
- **Alvos/escala:** minimapa **não interagível** (display); se 206 (mapa completo)
  tornar nós clicáveis, alvo mínimo 24×24 CSS px — e a própria WCAG reconhece
  exceção *Essential* p/ pinos de mapa na posição correta **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html
  (ver “Exceções”). Texto da legenda ≥18 px PC / ≥26 px TV @1080p **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/101
  Contraste: nós/arestas ≥3:1 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html ;
  texto ≥4.5:1 (grande ≥3:1) **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html
- **Foco gamepad:** minimapa fora da ordem (display). No mapa completo (206),
  nós focáveis entram via `auto_directional_navigation` com foco inicial no nó
  do jogador e anel ≥3:1 (1.4.11 acima), nunca totalmente oculto (WCAG 2.4.11 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/focus-not-obscured-minimum.html ).
- **Eventos que dirigem:** `Changed<EstadoIlha>` por nó + `Changed<PosicaoJogador>`
  (aresta/nó atual) + `Changed<RotaTemporaria>` — componentes-espelho locais
  escritos pela ponte sim→UI só na mudança; observer redesenha só o nó tocado.
  Sinais do sim da tabela §2 (GDD §9.1) são a fonte; cliente **não** infere estado.
- **Exceções contínuas justificadas:** (a) **marcador do jogador** move-se
  continuamente no grafo — justificativa: posição amostrada do mundo; redesenho
  só ao trocar de nó/aresta (`Changed<NoAtual>`), marcador parado dentro do nó.
  (b) **nós <24 px visuais** (se clicáveis em 206): exceção *Essential* de mapa
  da WCAG 2.5.8 **[EV]** URL acima — posição correta é essencial; mitigação:
  área de hit expandida invisível ≥24 px em 206, nunca no minimapa display.

## 5. Caminho de produção

1. Greybox: nós/arestas como retângulos/linhas de token, legenda em texto.
2. Glifos (bandeirinha, X, triângulo) originais em Inkscape → PNG 64 px offline.
3. Formas de nó por borda/preenchimento de token (010–024) — sem raster por estado além dos glifos.
4. Dados do grafo (quais nós, quais arestas) como dado de módulo (JSON versionado) — **não** desenho à mão por partida.
5. Validar minimizado; conferir que nenhum screenshot 3D entra no pacote (orçamento UI síntese §11.3 **[EV local]**).

## 6. Licença e proveniência (ação obrigatória)

- Grafo, formas e glifos originais do projeto; ícones cadeado/bandeira de
  010–024 seguem a licença daquele briefing **[EV local]** síntese §7.2.
- Manifesto §11 (síntese linhas 531–534) + `LICENSES/` antes da cópia **[EV local]**.
- Se um dia for usada base de mapa de terceiros: proibido sem verificação
  kit a kit (síntese §0.4; QAL/Quaternius como pacote público = fora) **[EV local]**.
  Estado: nenhum asset externo planejado aqui; proveniência = “original”.

## 7. Acessibilidade e localização

- 6 estados por **forma** (losango/círculo/hexágono/X/invertido) + rótulo na
  legenda: WCAG 1.4.1 **[EV]**
  https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html ; XAG 103
  (símbolos+texto, cor nunca sozinha) **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/103
- Contrastes §4; alto contraste ≥7:1 troca paleta mantendo formas **[EV]**
  https://learn.microsoft.com/en-us/xbox/accessibility/xbox-accessibility-guidelines/102
- Escala 200% (XAG 101 **[EV]** URL §4): legenda e minimapa crescem por `Rem`
  sem cortar nós (política *expand* síntese §7 **[EV local]**).
- Localização: rótulos pt-BR da tabela §2 (glossar “latente/contestado” na 1ª
  ocorrência se o onboarding os mostrar); nomes de ilhas são nomes próprios.
  DE: vocabulário **[NV]** (sem WCAG 2.2 autorizada em DE localizada **[EV]**
  https://www.w3.org/WAI/standards-guidelines/wcag/translations/ ).
- Equivalente não-visual: mesma informação existe em banner/feed (204) e no
  mapa completo (206) com nós focáveis/leitor de tela futuro — áudio desligado
  não remove informação (GDD §12.4) **[EV local]**.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Nenhum screenshot 3D no minimapa (inspeção visual + palette de assets sem textura de terreno).
- [ ] 6 estados distinguíveis em P&B/filtro daltonismo, só pela forma (contato §3.12).
- [ ] Aresta pontilhada aparece/some com rota temporária (teste com habilidade forçada no espelho).
- [ ] Redesenho só em `Changed` (log de trocas = transições de estado do sim).
- [ ] Legenda legível a 18 px PC/26 px TV e a 200% sem sobrepor nós.
- [ ] Manifesto+licenças (§6); `cargo`/cliente minimizado sem erro.

## 9. Riscos, alternativas e pendências [NV]

- **Cross-ref 010–024:** tokens de nó/borda, ícones de estado de ilha
  (Latente…Reconvertido + bloqueada + Ilha Central — síntese linha 375) e fonte
  definidos lá; bloco 010–018 já no disco em 12/12/2026; 019–024 pendentes **[EV local]**.
- **[NV] Dado do grafo:** quem é dono da lista “12 ilhas, arestas Superior/Central/
  Delta(≥5 nós)” como dado versionado — síntese §1 desenha o arquipélago, GDD
  §12.3 fixa só o Delta ≥5 nós **[EV local]**; até travar, posições são *layout*
  deste componente, não regra canônica nova.
- **[NV] 6 vs. 8:** se 010–024 tratar bloqueada/Central como estados plenos,
  legenda vira 8 formas; este briefing recomenda modificadores (mantém 6 do GDD
  §9.1) — decisão final é de design, registrar em `docs/PROGRESSO.md`.
- **[NV] Sem rede real** no repo hoje: estados de nó para o *outro* time
  (informação assimétrica, GDD §12.3 linha 961 **[HIPÓTESE]**) ficam p/ Lightyear futuro.
- Alternativa rejeitada: minimapa por textura/screenshot — viola a síntese
  (“não screenshot”), pesa no orçamento e esconde estados atrás de relevo 3D.
