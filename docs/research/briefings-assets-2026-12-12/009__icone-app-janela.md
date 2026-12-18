# 009 — Ícone de app e de janela do cliente Bevy

> Briefing de asset do Insurgência — template `_TEMPLATE-briefing.md`, 12/12/2026.
> Base local: síntese `docs/research/2026-12-12-assets-insurgencia.md` §8.4
> ("Ícone app/janela Bevy PNG 256/512 · P1 · export da marca"). Web ao vivo em
> 12/12/2026 (Apple HIG, docs.rs do `bevy_window` 0.20.1): **[EV]** = visto na
> fonte (URL) · **[NV]** = não verificado. **Nenhum tamanho de plataforma é
> afirmado sem fonte oficial; onde ela não foi lida, está [NV] e vira spike.**

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 009__icone-app-janela |
| Asset (pt-BR) | Ícone de aplicativo/janela do cliente desktop (mestre quadrado opaco + PNG-fonte p/ janela e para futuros pacotes de SO) |
| Categoria | 2d |
| Onda de criação | bloco 008–009 |
| Prioridade | P1 |
| Depende de | 001__brief-direcao-de-arte · 002__logo-marca-lockups (exporta o símbolo; **não** redesenha) |
| Bloqueia | Decisão do spike de janela/empacotamento (faixa 003–007) quanto ao mecanismo de ícone · distribuição desktop (faixa 240–254) |
| Impacto no jogador | identidade (reconhecimento na barra de tarefas/dock, no alternador de janelas e na busca do SO) |
| Esforço estimado | M — mestre opaco exportado do 002 + spike obrigatório do mecanismo de ícone na 0.20.1 e dois testes em SO real |
| Estado no repo hoje | ausente — janela Bevy sem ícone customizado no código (nenhum campo/uso de ícone em `crates/cliente/src/main.rs`; a estrutura `Window` 0.20.1 não tem campo de ícone — ver §4) **[EV local + EV docs.rs]**; o `icon.svg` da raiz é o ícone do Godot, não serve ao cliente **[EV local]** |

## 1. Objetivo e papel no jogo

O ícone de app/janela é como o cliente desktop aparece fora da própria janela:
barra de tarefas/dock, alternador de programas, resultados de busca do sistema,
atalhos. Para um jogo cuja partida se lê por ilhas, o ícone é a promessa em
miniatura — no alternador, o jogador encontra "Insurgência" pelo símbolo do
arquipélago (002), não por uma janela genérica do runtime.

O cliente não precisa do ícone para rodar (fallback: o ícone padrão que o
SO/runtime aplicar), mas a **distribuição** precisa: sem ícone próprio, toda
captura de tela do sistema (ex.: a do alternador) mostra um símbolo alheio, e o
`.desktop`/atalho perde a identidade. Prioridade P1 porque o jogo em si não
depende dele — dependem a legibilidade pública e os pacotes da faixa 240–254.

## 2. Direção (visual/sonora/de conteúdo)

- **É o símbolo do 002 em versão "selo":** quadrado cheio e opaco (fundo sólido
  dos tokens do 001), símbolo centrado com área de respiro, variante do 002
  escolhida por tamanho de exibição (a pequena para o ícone de janela em
  tamanhos de barra; a completa para o mestre grande). **Nenhum desenho novo.**
- **Sem máscara prévia nas bordas:** fornecer o quadrado inteiro, sem cantos
  arredondados "pré-cortados" e sem texto dentro do símbolo — os sistemas
  aplicam a própria máscara e o nome do app aparece ao lado do ícone na busca
  **[EV Apple HIG](https://developer.apple.com/design/human-interface-guidelines/app-icons.md)**:
  "forneça camadas quadradas para o sistema aplicar os cantos arredondados";
  "mantenha o conteúdo primário centrado para evitar truncamento"; "inclua texto
  só quando essencial (texto não apoia acessibilidade nem localização)".
- **Simplicidade premiada pelo próprio guia:** ícone com feições finas "pode
  parecer poluído" e detalhe se perde em tamanho pequeno; prefira fundo simples
  (cor sólida) com ênfase no desenho principal
  **[EV](https://developer.apple.com/design/human-interface-guidelines/app-icons.md)**
  — é exatamente o desenho-conceito do 002, por isso o export é direto.
- **Consistência entre plataformas quando existirem:** mesmo desenho em todos os
  SOs suportados, para não parecer vários apps diferentes
  **[EV Apple HIG](https://developer.apple.com/design/human-interface-guidelines/app-icons.md)**
  (aqui lido como princípio de marca; a obrigação formal é da plataforma).

**LOCKS** — símbolo idêntico ao 002 (camadas do SVG-mestre); fundo opaco cheio
(sem "cantos transparentes decorativos"); centro do símbolo no centro do
quadrado; sem texto/moldura/brilho.
**EXCLUDES** — screenshot do jogo como ícone (Apple: prefira ilustração a foto e
não replique componentes de UI/capturas de tela) **[EV](https://developer.apple.com/design/human-interface-guidelines/app-icons.md)**;
robô do Godot; logo de engine; versão "comemorativa" separada da marca.

## 3. Entregáveis (lista fechada)

| # | Arquivo | O que é | Fonte do tamanho |
|---|---|---|---|
| 1 | `icone-app-mestre.png` | PNG quadrado opaco, fundo sólido dos tokens do 001, símbolo completo centrado | Export do 002 — **decisão de projeto**: é o maior quadrado que a síntese §8.4 usa como base ("PNG 256/512"); aqui o mestre é gerado em **1024×1024 se e somente se** for publicado em plataforma Apple (ver item 3); nos demais casos basta o 512 do item 2 **[EV síntese §8.4 para 256/512; EV Apple p/ 1024]** |
| 2 | `icone-janela-512.png` | PNG 512×512 — fonte única do ícone de janela (fallback de qualquer mecanismo) | Síntese §8.4: "Ícone app/janela Bevy PNG 256/512" **[EV da síntese]** (proposta interna — **não** é tamanho oficial de Windows/Linux, ver §9) |
| 3 | `icone-app-apple-1024.png` | PNG 1024×1024 opaco — **condicional**: só entra se o projeto publicar em iOS/iPadOS/macOS pela via descrita na fonte | Apple HIG, tabela de especificações: layout quadrado 1024×1024 px para iOS/iPadOS/macOS, com máscara de cantos arredondados aplicada pelo sistema **[EV](https://developer.apple.com/design/human-interface-guidelines/app-icons.md)** |
| 4 | `icone-janela-256.png` | PNG 256×256 — mesma arte do item 2 em tamanho de exibição de barra/dock | Síntese §8.4 (256/512) **[EV da síntese]**; valor de projeto, não norma de SO |
| 5 | Registro do mecanismo de janela | texto curto no manifesto/QA: qual mecanismo foi usado (ver §4/§5) + plataformas testadas com captura | É a prova exigida pelo §8 — **nenhum mecanismo é prometido neste briefing** (spike [NV]) |

**Não entregar sem fonte oficial lida antes:** `.ico` (Windows), `.icns` (macOS),
conjunto de tamanhos Linux/desktop-entry/Flatpak/AppImage, ícone de loja
(Steam/itch). Quando a faixa 240–254 (distribuição) for planejada, cada um desses
entra com a sua fonte primária — este ID não inventa a lista de tamanhos de
nenhum SO além do que está citado acima.

## 4. Especificações técnicas

- **Cliente-alvo:** Bevy **0.20.1** pinada (`crates/cliente/Cargo.toml:8`,
  features `3d`, `ui`) **[EV local]**. A janela primária é configurada em
  `configurar(...)` de `crates/cliente/src/main.rs` (`Query<&mut Window,
  With<PrimaryWindow>>`, uso atual: só minimizar com `--minimizado`)
  **[EV local]**.
- **A estrutura `Window` 0.20.1 não tem campo de ícone.** A documentação do
  `bevy_window 0.20.1` lista os campos públicos de `Window` (título, modo,
  resolução, decorações, tema, gestos etc.) e **nenhum** campo de ícone/imagem
  da janela **[EV](https://docs.rs/bevy_window/0.20.1/bevy_window/struct.Window.html)**.
  Consequência honesta: **não** afirmar que "basta setar `window.icon = …`" na
  0.20.1. Ícone de janela, se existir caminho suportado, passa por camada fora
  desse componente (builder da janela do SO via winit, recurso embutido no
  executável, ou arquivo de desktop do instalador) — **mecanismo [NV]** até o
  spike do item 5 abaixo ler a doc/fonte da versão pinada.
- **Apple (só se publicar lá):** quadrado 1024×1024, camadas sem máscara, sistema
  arredonda; o sistema escala para variantes menores (Configurações, notificações)
  **[EV](https://developer.apple.com/design/human-interface-guidelines/app-icons.md)**.
  Espaços de cor aceitos: sRGB, Gray Gamma 2.2, Display P3 (só plataformas Apple)
  **[EV](https://developer.apple.com/design/human-interface-guidelines/app-icons.md)**.
- **SVG não roda no cliente:** na 0.20.1 pinada não há loader SVG em runtime
  (síntese §0.3) — o ícone de janela, qualquer que seja o mecanismo, nasce de
  PNG exportado, nunca do SVG direto **[EV da síntese §0.3]**.
- **Retina/escala:** nada declarado aqui sobre fatores de escala de SO — o PNG
  512 do item 2 é a fonte; a redução/composição por tamanho é do mecanismo
  escolhido no spike. Afirmar outra coisa seria inventar especificação **[NV]**.

## 5. Caminho de produção

1. Confirmar 002 aprovado (símbolo + variante pequena) e 001 (token de fundo).
2. Exportar os PNGs do §3 a partir do SVG-mestre (fundo sólido cheio; símbolo
   centrado; variante pequena como fonte dos tamanhos de exibição de barra).
3. **Spike do mecanismo (bloqueante p/ item 5 do §3):** na árvore pinada
   `bevy =0.20.1`, verificar na fonte/docs da **versão pinada** (não em "latest")
   como uma janela ganha ícone: (a) builder do winit exposto pelo Bevy?
   (b) recurso do SO no empacotamento? (c) não suportado → ícone só no pacote
   (`.desktop`/atalho), janela fica com padrão do SO. Registrar a resposta com
   URL/trecho da fonte lida — sem resposta, o mecanismo fica **[NV]** e só os
   PNGs são entregues.
4. Aplicar o mecanismo vencedor em código/empacotamento **em ID próprio de
   implementação** (este briefing não edita código): janela com `--minimizado`
   (modo obrigatório de agente) + janela normal em teste manual.
5. Testar em ao menos um SO real disponível (captura da barra/dock e do
   alternador) e anexar ao registro de QA; segundo SO = pendência declarada.
6. Registrar cada PNG no manifesto (003–007) com hash e "export do SVG-mestre
   002" como fonte. Greybox = ícone padrão do SO (comportamento atual); final =
   PNGs + mecanismo provado em captura.

## 6. Licença e proveniência (ação obrigatória)

- **Mesma origem do 002:** símbolo original sob a licença MIT do repo
  (© 2025 Luís Felipe Mesquita Granja, `LICENSE`) **[EV local]**; cessão escrita
  para qualquer colaborador/encomenda (síntese §0.4) é pré-requisito herdado do
  002 — sem ela, este ID não exporta.
- **Ferramenta:** Inkscape produz a saída que pertence ao criador (programa GPL,
  obra de saída alheia à licença do programa) **[EV](https://inkscape.org/about/license/)**.
- **Manifesto (síntese §11):** por arquivo — `id, caminho, tipo, estado,
  licenca_spdx, fonte_url` ("original — export do SVG-mestre do 002"),
  `autor, data_aquisicao, sha256, bytes, restricoes, tecnico{alpha=false
  (opaco), textura_max}, verificacao{em-engine/janela, aprovado_por}`.
- **Nenhum crédito de terceiro** enquanto for export puro do mestre próprio.
  Ícone do Godot ou de qualquer engine é proibido como fonte (síntese §0.2).

## 7. Acessibilidade e localização

- O ícone não carrega texto (lock do §2): nada localizada nele; o nome do app ao
  lado do ícone (busca/barra) é texto do SO, fora do nosso controle — a marca
  deve ser reconhecível **sem** depender de ler o nome
  **[EV Apple HIG: texto no ícone não apoia acessibilidade/localização](https://developer.apple.com/design/human-interface-guidelines/app-icons.md)**.
- Silhueta legível em escala de barra (16–32 px de exibição): usar a variante
  pequena do 002 como fonte do ícone de janela e validar com o mesmo teste do
  002 §8 em tamanho real de barra/dock (captura, não zoom de editor).
- Contraste símbolo×fundo-sólido ≥3:1 para a parte essencial do desenho
  (WCAG SC 1.4.11) **[EV](https://www.w3.org/TR/WCAG22/)** — o par é token do 001
  × fundo do selo; medir e registrar.
- Daltonismo: nenhuma informação só por cor (o desenho é geométrico — 002 §7);
  tema claro/escuro do SO não muda o fundo opaco do selo (decisão deste
  briefing; variantes por tema são **[NV]** até haver regra de plataforma lida).

## 8. QA — critérios de aceitação (checáveis)

- [ ] PNGs do §3 conferem com o mestre do 002 (sobreposição visual + hash no
  manifesto); fundo 100% opaco nos cantos (amostragem de pixel), símbolo centrado
  (medição do centro de massa da arte ≈ centro do quadrado, tolerância de projeto
  registrada no QA).
- [ ] Registro do mecanismo (§3 item 5) preenchido com fonte lida da versão
  pinada (URL/trecho) **ou** declarado **[NV]** com apenas os PNGs entregues —
  proibido marcar como provado um caminho não testado.
- [ ] Captura em SO real: barra de tarefas/dock e alternador mostram o símbolo
  (arquivo de captura anexado ao QA do bloco 003–007), janela em modo normal e
  com `--minimizado` (padrão de agente) sem regressão de inicialização.
- [ ] Legibilidade a 16 px de exibição de barra: mesmo critério de ≥3 revisores
  do 002 §8 (registrado, com variante pequena usada como fonte).
- [ ] Nenhum tamanho de Windows/macOS/Linux é afirmado no registro sem a fonte
  oficial correspondente lida na implementação **[NV enquanto não lida]**.

## 9. Riscos, alternativas e pendências [NV]

1. **Mecanismo de ícone de janela na 0.20.1 [NV — risco principal]:** provado
   apenas o negativo (a struct `Window` 0.20.1 não expõe campo de ícone)
   **[EV](https://docs.rs/bevy_window/0.20.1/bevy_window/struct.Window.html)**.
   Se o spike concluir "sem suporte no runtime", o entregável final é só o
   conjunto PNG + ícone aplicado pelo empacotamento (faixa 240–254) — e o item 5
   do §3 registra isso em vez de simular sucesso.
2. **Tamanhos oficiais Windows (`.ico`), macOS (`.icns`/catálogo), Linux
   (desktop entry/freedesktop) [NV]:** não lidos em fonte oficial nesta
   pesquisa por decisão de escopo (não inventar tamanho). Entram quando a
   distribuição (240–254) trouxer a fonte de cada SO — o PNG 512/256 e o 1024
   Apple já entregues são as fontes-mestre para essas derivações.
3. **Publicar em plataforma Apple é opcional hoje:** o 1024 do item 3 só existe
   sob a condição declarada; o HIG vigente fala de camadas/Icon Composer para
   apps — reaproveitar o PNG opaco é o caminho mínimo, camadas são refinamento
   **[NV até haver alvo Apple definido]**.
4. **Wayland/X11 no Linux podem ignorar ícone de janela em runtime [NV]:**
   comportamento de compositor varia; por isso o QA exige captura em SO real e
   não aceita "funciona no meu editor" como prova.
5. **Ícone na janela minimizada/`--minimizado`:** o modo padrão de agente inicia
   minimizado (`main.rs:561–565`) **[EV local]** — o ícone precisa estar correto
   justamente nesse estado (barra/dock), que é também onde o jogador o vê.
