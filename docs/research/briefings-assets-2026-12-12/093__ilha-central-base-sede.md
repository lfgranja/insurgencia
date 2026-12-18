# 093 — Ilha Central: anel-base de gesso com 3 encaixes e prédio da Sede (fundo intacto)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 093__ilha-central-base-sede |
| Asset (pt-BR) | Base circular de gesso da Ilha Central com 3 encaixes p/ os Nós e prédio da Sede ao fundo (intacto) |
| Categoria | ambiente |
| Onda de criação | bloco 080–095 (ambiente) |
| Prioridade | P0 (anel-base) / P1 (Sede) |
| Depende de (IDs) | **049 (os 3 Nós: encaixes são o contrato)**; 087 (prédio estatal como gabarito da Sede) |
| Bloqueia (IDs) | vitória por autogestão (GDD §8.5) — leitura do centro depende desta base |
| Impacto no jogador | legibilidade de gameplay (onde ficam os 3 alvos da vitória) + identidade (o centro do arquipélago) |
| Esforço estimado | M — anel original simples; Sede é gabarito CC0 adaptado |
| Estado no repo hoje | ausente (cliente tem “4 ilhas topo/talude” procedurais, sem anel/Nós/Sede — síntese §0.2 [EV local]) |

## 1. Objetivo e papel no jogo

Ilha Central e vitória por **Autogestão na Ilha Central** (GDD §8.5), não por destruição: converter os **3 Nós de Controle** (produção, comunicação, segurança) reduz a Resistência Ideológica de 100 a 10 (−30 por Nó) e o pulso seguinte aplica os 10 finais. O **anel-base de gesso com 3 encaixes** é o suporte físico dessas conversões no centro; a **Sede ao fundo permanece intacta** — “vitória não destrói” (síntese §1.5). Sem este asset: os Nós flutuam sobre plataforma genérica e a Sede destruível/ausente contradiz a regra central do jogo.

> **Fora de escopo (cross-ref obrigatório):** os **3 Nós** (motor/silo+volante, torre treliça+antena+painel, blindado+painel+grade), seus mastros/bandeiras de tecido trocável por equipe e o painel de Resistência (10 blocos) são o briefing **049**. Aqui entra **só** o anel-base (os encaixes) e a Sede de fundo — nenhum Nó se desenha aqui, mas o encaixe precisa casar com o 049.

## 2. Direção (visual/sonora/de conteúdo)

Gesso claro e liso (material distinto de concreto/terra — síntese §8.1 lista “gesso Ilha Central” como textura própria), anel circular baixo e legível, 3 encaixes a 120° com **símbolo entalhado por tipo de Nó** (produção/comunicação/segurança — forma, não só cor). Sede: prédio estatal frio/ordenado ao fundo, fachada completa, **intacta em todos os estados**; nenhuma bandeira de equipe permanente na Sede (bandeiras vivem nos Nós, 049).

- **LOCKS:** 3 encaixes equiespaçados com diâmetro/altura-posicionamento compatíveis com o 049; Sede nunca danificada/destruída (nem variante “ruína”); anel legível como centro do mapa a distância de ilha (25 m).
- **EXCLUDES:** Nós/mastros/bandeiras (049), torre que dispara/destrói (GDD §9.1: não há torres), texto em fachada, dano visual na Sede, marca real.

## 3. Entregáveis (lista fechada)

1. `anel_base_gesso_ilha_central.glb` — base circular de gesso com degrau perimetral e piso liso.
2. `encaixe_no_producao.glb`; 3. `encaixe_no_comunicacao.glb`; 4. `encaixe_no_seguranca.glb` — soquetes dos 3 Nós a 120°, cada um com símbolo entalhado próprio (engrenagem/volante, antena/ondas, escudo/grade — **formato geométrico, sem texto**).
5. `degraus_acesso_anel_kit.glb` — degraus/rampas de acesso ao anel (bloqueios de leitura p/ as 3 rotas de entrada).
6. `sede_predio_fundo_intacto.glb` — prédio da Sede (estatal, fachadas acabadas, sem interior), posicionado ao fundo do anel, **sempre intacto**.

## 4. Especificações técnicas

| Item | Spec | Fonte |
|---|---|---|
| Formato | GLB sem Draco/meshopt; Y-up, origem no centro do anel sobre y=0; metros | síntese §0.3/§1 [EV] |
| Tetos Insurgência | anel/encaixes C ≤2.500; Sede como prédio C ≤2.500 (não é hero interativo) | síntese §1 [EV] |
| Dimensões do anel/encaixes | Ø anel, Ø do encaixe e altura do soquete **[NV]** até casar com o 049 — propor Ø12 m **[HIPÓTESE]** só p/ prototipar (1 encaixe a cada 120°); **não canonizar antes do 049** | GDD §8.5 não fixa medidas **[NV]** |
| Sede gabarito | Kenney City (Commercial) CC0 (50 assets) **[EV]** https://kenney.nl/assets/city-kit-commercial; ou kkyqr City: prefeitura 2×2 / prédio de agência (serviços públicos/comercial), ≤1.500 tris e ≤150 KB declarado **[EV]** https://kkyqr.itch.io/low-poly-city-kit | **[EV]** |
| Brazil Buildings estatal | base policial/escola “sem pessoas, letras ou marcas” **[EV descrição]** — download indisponível **[NV uso]** | https://kkyqr.itch.io/low-poly-brazil-buildings-kit |
| Textura de gesso | material/textura de apoio é 170–177 (síntese §8.1 “gesso Ilha Central” P1); aqui: cor sólida PBR | síntese §8.1 [EV] |
| Estados | nenhum estado de dano: o anel e a Sede não mudam com conversão; quem muda de estado/cor é o Nó (049) e suas bandeiras | GDD §8.5/§9.1 [EV local] |

## 5. Caminho de produção

1. **Anel + encaixes: original** no Blender (lathe/extrusão circular, soquetes entalhados por símbolo) — nenhum pacote cobre base circular c/ 3 encaixes p/ Nós (síntese §1.5 declara anel e Nós como gerar original **[EV síntese]**). Alinhar Ø/altura do encaixe com o briefing **049 antes** de fechar a malha (dependência dura).
2. **Sede:** adaptar gabarito CC0 — Kenney Commercial **[EV §4]** ou kkyqr prefeitura 2×2 **[EV §4]** — retirar marca/texto, fachada completa, escala p/ metros.
3. Normalizar (Y-up, centro do anel na origem, pivôs dos encaixes nomeados `encaixe_producao|comunicacao|seguranca` p/ o 049 montar os Nós por sistema); Validator/allowlist.
4. Greybox = cilindro procedural do cliente atual até o GLB (não confundir com “plataforma de ilha” transversal).

## 6. Licença e proveniência (ação obrigatória)

- Anel/encaixes/degraus: **originais do projeto** (Blender) — autoria no manifesto, sem licença de terceiro.
- Sede via Kenney Commercial: CC0, sem atribuição exigida **[EV]** https://kenney.nl/support (+ selo **[EV]** §4). Via kkyqr: CC0 1.0 **[EV §4]** + AI disclosure **[EV]** — decisão editorial **[NV]**.
- Brazil Buildings só como referência visual enquanto o download estiver indisponível **[EV status §4]**.
- Snapshot datado + hash por arquivo; nenhum elemento dos Nós (049) embarcado aqui — conferência cruzada de manifesto entre 049/093.

## 7. Acessibilidade e localização

- Os 3 encaixes distinguíveis **por símbolo entalhado + posição (120°)** e nunca só por cor (daltonismo): produção ≠ comunicação ≠ segurança também em escala 200% e a 25 m.
- Anel como referência de orientação do mapa inteiro (centro legível mesmo sem minimapa).
- Sede intacta também é acessibilidade de leitura: jogador não pode interpretar “destruir a sede” como objetivo (reforçar com HUD, 200–206).
- pt-BR; glossar *Nó de Controle* (estrutura convertível da Ilha Central) na 1ª ocorrência do material final — termo canônico GDD §8.5.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Encaixes a 120° com Ø/altura aceitos pelo 049 (montagem real em cena: Nó de cada tipo assenta sem folga/flutuar) — teste cruzado registrado.
- [ ] Sede e anel ≤2.500 tris cada; Validator verde; sem extensões proibidas.
- [ ] Símbolos dos 3 encaixes reconhecíveis em screenshot a 25 m em preto-e-branco (teste forma > cor).
- [ ] Nenhuma malha/estado “danificado/destruído” neste pacote; Sede intacta em todos os saves/estados.
- [ ] Manifesto sem nenhuma peça do 049.

## 9. Riscos, alternativas e pendências [NV]

- Medidas do anel/encaixes **[NV]** travadas pelo 049: desenhar o anel antes dos Nós congela o contrato errado — ordem de produção: 049 define pegada, 093 fecha o soquete.
- Ø12 m é **[HIPÓTESE]** de protótipo: a Ilha Central precisa caber anel + Sede de fundo + chegada das 3 rotas (2 ilhas/rota, GDD §8.5) sem apertar o raio de canalização de Propaganda dos Nós.
- Se o gabarito da Sede trouxer torre de vidro/identidade comercial (Kenney Commercial tem arranha-céus) **[EV tags skyscraper §4]**, preferir o bloco estatal baixo do kkyqr à torre.
- Textura de gesso fina (170–177) pode pedir UV que o anel original deve gerar desde a autoria — prever UV simples já no Blender **[NV necessidade confirmada só no spike 170]**.
