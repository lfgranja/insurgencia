# Demanda observada + prior-art interno — HUD / indicadores visuais

- **Eixo:** `demanda-observada + prior-art` (somente evidência; nenhuma decisão ou proposta neste arquivo).
- **Fonte primária:** snapshot local `/tmp/opencode/hud-dev` (código, `docs/GDD - Insurgência.md`, `docs/ROTEIRO-TESTE-SOLO.md`, `specs/029-hud-glyphs`, `specs/036-hud-acento-fonte-livre`, `specs/066-hud-hash`). Nenhuma fonte web foi usada.
- **Data da inspeção:** 2026-12-11. Método: leitura/grep somente-leitura no snapshot; nenhum build, jogo ou captura visual foi executado nesta tarefa.
- **Legenda:** `[EV]` = fato confirmado por inspeção direta do arquivo citado no snapshot; `[NV]` = não verificado nesta tarefa (ex.: execução visual real, percepção do operador). Confiança indicada por item.

---

## 1. Reconciliação da fala do operador com o código do cliente

**Fala relatada (entrada da tarefa, não localizada no snapshot):** “Não há nenhum indicador visual de nada, exceto as mensagens de debug.” Confiança: **baixa/[NV]** quanto à redação exata e ao contexto de execução — busca por `nenhum indicador visual|mensagens de debug` em `/tmp/opencode/hud-dev` não retornou matches `[EV]`. A fala é tratada abaixo apenas como demanda relatada a reconciliar.

**Veredito de reconciliação: parcialmente verdadeira — literalmente imprecisa quanto à existência de HUD, substancialmente verdadeira quanto a indicadores espaciais/ancorados no mundo.** Confiança: **alta/[EV]** para o código; **[NV]** para o que o operador viu em tela numa execução concreta (janela, fonte carregada, tamanho) **[NV]**.

### 1.1 O que existe: um único painel de texto (HUD textual), não “debug” apenas no terminal

| Fato | Evidência |
|---|---|
| Há exatamente um painel textual de HUD spawnado no canto superior esquerdo (`top: 14px, left: 14px`), com fonte TTF externa carregada via `AssetServer` | `crates/cliente/src/main.rs:569` (`fontes.load("fonts/NotoSans-Regular.ttf")`), `:600-615` (`Text::new("INSURGÊNCIA — low-poly")`, `TextoEstado`) `[EV]` |
| O painel é atualizado todo frame a partir do espelho da simulação, em cadeia de sistemas `Update` que inclui `atualizar_texto` | `crates/cliente/src/main.rs:146-152` (cadeia `avancar_simulacao → sincronizar_sim → sincronizar_avatar → atualizar_texto`), `:1806-1820` (`atualizar_texto` grava o resultado de `texto_hud` no `Text`) `[EV]` |
| `texto_hud` monta ~20 linhas de estado: posição, ilha, função, nível, limites, suprimentos, materiais, fôlego, escudo, recargas, gás, vida, alvo, PNJs, análise, autogestão, barreiras, pontes, armadilhas, alavancas, súditos, resistência, nós, ilhas, sinais, sincronias, hash, crítico, invisível, resultado, construção/coleta/ponto e dica de teclas | `crates/cliente/src/main.rs:1739-1804` (`texto_hud`), em especial o `format!` `:1741-1761` `[EV]` |
| Os dados vêm de `DadosHud`/`coletar_dados_hud`, que lê o espelho autoritativo local (`Simulacao(Mundo)`) | `crates/cliente/src/main.rs:1577-1616` (struct `DadosHud`), `:1618-1692` (`coletar_dados_hud`) `[EV]` |
| A “dica de teclas” final do painel enumera comandos por tecla (B, P, C, G, R, F, Q, L, H, K, J, T, E, Y, V, Espaço, N, I) | `crates/cliente/src/main.rs:1724-1735` (`DICA_TECLAS`) `[EV]` |

Ou seja: a afirmação “nenhum indicador visual de **nada**” é **literalmente falsa** se “indicador visual” incluir o painel de texto em tela `[EV]` (`crates/cliente/src/main.rs:600-615`, `:1739-1804`). É plausível lê-la como “exceto as mensagens de debug” referindo-se a esse painel textual — que de fato se apresenta como bloco único de texto corrido, sem ícones, barras ou cores por estado: a única cor definida está no spawn inicial (`TextColor(Color::srgb(0.92, 0.94, 1.0))`, `:607`) e `atualizar_texto` só troca o conteúdo da string (`:1811-1820`) `[EV]`. Se a fala do operador descreve a percepção ao jogar, essa leitura é **[NV]** (não houve execução/captura nesta tarefa).

### 1.2 O que não existe no snapshot: indicadores espaciais ancorados no mundo (exceto avatar e alvo de treino)

| Fato | Evidência |
|---|---|
| Em `configurar`, os únicos objetos de mundo criados são terreno, ilhas (com árvores/rochas decorativas), avatar e alvo de treino | `crates/cliente/src/main.rs:591-598` (`criar_terreno`, `criar_ilha`, `criar_avatar`, `criar_alvo_treino`) `[EV]` |
| Busca por `Mesh3d` na crate cliente retorna apenas malhas de terreno, árvores, rochas, ilhas, avatar e o cone do alvo de treino — nenhum mesh para PNJs, Nós, súditos, alavancas, ponto de coleta, barreiras, pontes ou armadilhas | `crates/cliente/src/main.rs:291,309,314,330` (terreno/árvore/rocha), `:449,454` (ilha), `:501,506,511` (avatar), `:544` (alvo) `[EV]` |
| O avatar do jogador local é o único ator sincronizado visualmente (`sincronizar_avatar` move só a entidade `Avatar`) | `crates/cliente/src/main.rs:1472-1485` `[EV]` |
| O alvo de treino é um cone vermelho estático e não-canônico em posição fixa `(2.0, 0.0)` — é o único “marcador espacial” de um alvo além do avatar | `crates/cliente/src/main.rs:34-38` (`ALVO_TREINO_POSICAO`), `:518-549` (`criar_alvo_treino`, “marcador estático”) `[EV]` |
| PNJs existem na simulação em posições fixas no protótipo, mas sem representação visual correspondente no cliente | posições `crates/cliente/src/main.rs:49-55` (`PNJS_INICIAIS`, y ≈ −232…−240), semeadura `:627-629`; nenhum spawn de mesh associado na busca de `Mesh3d` acima `[EV]` |
| Barreiras, pontes, armadilhas, súditos, nós e alavancas aparecem apenas como **contadores/progressos textuais** no painel, nunca como objetos no mundo | contadores em `crates/cliente/src/main.rs:1649-1660` (barreiras/pontes), `:1661-1666` (armadilhas), `:1667` (alavancas via `texto_desafio_alavanca`), `:1668-1673` (súditos), `:1681` (nós); renderizados como texto em `:1751-1755` `[EV]` |
| Não há minimapa nem tecla de mapa: busca por `minimapa|KeyM` em `crates/cliente/src/main.rs` não retornou matches; `DICA_TECLAS` tampouco menciona mapa | `crates/cliente/src/main.rs:1724-1735`; grep sem matches `[EV]` |
| Várias ações ao teclado têm alvo resolvido invisivelmente (“Nó/PNJ mais próximo”, com correção de posição automática), sem marcador prévio do alvo | `crates/cliente/src/main.rs:972-989` (`posicao_no_mais_proximo`), `:991-1048` (`solicitar_propaganda_no` ancora o jogador), `:1109-1125` (`posicao_pnj_mais_proximo`), `:1127-1149` (`posicao_analise_materialista`, alcance 12 m), `:1151-1179` (`solicitar_atacar_pnj`) `[EV]` |
| A câmera é fixa/obliqua sobre a origem; não há sistema de câmera que siga o avatar nem indicadores de borda de tela | `crates/cliente/src/main.rs:189-195` (`transformar_camera`: `(0.0, 760.0, 540.0)` olhando para `ZERO`) `[EV]` |

**Síntese da reconciliação:** “nenhum indicador visual de nada” = **impreciso** para o painel de texto e para avatar/alvo/ilhas `[EV]`; **verdadeiro no essencial** se lido como “não há indicadores **espaciais** (marcadores no mundo, minimapa, ícones, barras sobre personagens) para PNJs, Nós, alavancas, ponto de coleta, construções, sincronia ou progresso de canalização” `[EV]` para o código do snapshot, **[NV]** para a experiência relatada.

---

## 2. Prior-art interno: o que já estava decidido/entregue sobre indicadores em tela

### 2.1 GDD — requisitos de interface (capítulo 12 e correlatos)

O GDD **não usa os termos “HUD” nem “minimapa”** (grep sem matches em `docs/GDD - Insurgência.md`) `[EV]`; ele especifica a interface por elementos nomeados no capítulo 12, “Controles, Interface e Experiência do Jogador” (`docs/GDD - Insurgência.md:900-908`) `[EV]`:

- **Princípio e três perguntas:** “A interface não ensina o jogo por texto longo; ela torna visível a regra que já está em ação” e o jogador deve responder sem explicação prévia: quantos aliados estão na ilha, quanto tempo resta para a sincronia e o que falta para a canalização terminar — `docs/GDD - Insurgência.md:904` `[EV]`.
- **Barra circular de sincronia (5 s):** aparece no centro da interface no primeiro sinal, esvazia em 5,0 s; contador `0/3`→`3/3` fica verde e inicia o desafio; não atingido → vermelha, gás 8 PV/s e expulsão após 3 s; os três jogadores veem o mesmo estado (tolerância 0,2 s) — `:943-950` `[EV]`. Nota de escopo: protótipo/MVP pode usar 2 placas em vez de 3 jogadores, a decidir na seção 16 — `:952` `[EV]`.
- **Indicador de “ilha preparada”:** ícone com borda tracejada no mapa e na barra lateral; preenchido + rótulo ao concluir 6 s de preparação, persiste 45 s; ao entrar, a interface mostra “defesas enfraquecidas”; visibilidade assimétrica para o inimigo é `[HIPÓTESE]` — `:954-961` `[EV]`.
- **Contador de presença na ilha:** `1` cinza → `2` vermelho com ícone de alerta piscando; ≥2 dobra a dificuldade (4→8 forças); decrementa em 1 s após a saída; é por ilha, nunca global — `:963-970` `[EV]`.
- **Painel de recursos:** três linhas fixas no canto inferior esquerdo (ícone, rótulo, número: Ouro, Materiais, Suprimentos), atualização em até 0,5 s, pisca em âmbar ao gastar; máximo 15% da largura e nunca cobre a barra circular — `:972-979` `[EV]`.
- **Retorno de canalização interrompida:** barra de progresso **acima do personagem** em 0,2 s; quebra em vermelho ao interromper e desaparece em 0,8 s; mensagem curta por 1,5 s; progresso perdido não é reembolsado — `:981-988` `[EV]`.
- **Mapa de rotas não-linear (não “minimapa”):** desenha 3 rotas + Delta como malha de ≥5 nós; não capturada = tracejada, capturada = preenchida, Ilha Central com destaque duplo; rota temporária = linha pontilhada; tecla **M** abre/fecha em até 0,3 s sem pausar — `:990-997` `[EV]`.
- **Acessibilidade:** contraste ≥4,5:1, “nenhum estado depende somente de cor”, estados distinguíveis por cor+ número+forma; critérios incluem janela de sincronia distinguível com filtro de daltonismo e funcionamento sem áudio — `:999-1010` `[EV]`.
- **Onboarding por destaque espacial:** ao aproximar-se, a alavanca é **destacada** e o ícone da tecla de interação aparece; critério: dica contextual com ícone de F aparece em até 1 s a ≤2 m da primeira alavanca — `:1012-1021`, em especial `:1014` e `:1019` `[EV]`.
- **Estados de ilha com feedback visível (seção 9.1):** tabela estado→feedback (névoa/PNJs neutros; bandeira da Comuna; barra de progresso; indicador piscando; cores da Comuna/Súditos panfletando; indicador da Corporação) — `:441-448` `[EV]`.
- **Marcadores por habilidade (seção 10):** estrutura marcada visível através do terreno por 10 s (`:554-558`); layout defensivo no mapa da equipe por 10 s (`:561-565`); invisibilidade **sem** marcador de interface (`:615-620`); revelação no mapa inimigo por 5–8 s em ultimates (`:629-636`, `:735-740`) `[EV]`.
- **Interação por proximidade com elemento destacado:** clicar elemento destacado (alavanca/placa/máquina) a até 2 m; “não há menu de contexto” — `:914-921`, linha da tabela `:917` `[EV]`.

Leitura de prior-art: o GDD já decidiu, em nível de requisito de desenho, um conjunto de indicadores **não-textuais e espaciais** (barra circular central, barra sobre o personagem, ícones/bordas no mapa, contador com cor/alerta, mapa com M, destaque de alavanca com ícone) `[EV]` (`docs/GDD - Insurgência.md:941-1021`). Nenhum desses elementos consta implementado no cliente do snapshot conforme a seção 1.2 acima `[EV]`; a correspondência requisito↔código é inferência desta inspeção, não uma decisão registrada no snapshot — confiança **média/[INF]**.

### 2.2 Ciclo 029 — `specs/029-hud-glyphs` (glifos ausentes → ASCII)

- **Escopo:** somente legibilidade tipográfica — remover `Ê`, `—`, `·` do título/limites para não exibirem `▯`; cenários e FRs tratam apenas dessas strings, sem qualquer indicador espacial, ícone ou minimapa — `specs/029-hud-glyphs/spec.md:6-16` `[EV]`.
- **Entregue no ciclo:** ASCII-only verificado por grep, `verify.sh` ALL STAGES OK e 5/5 gates — `specs/029-hud-glyphs/converge.md:5-9` `[EV]` (registro documental do ciclo).
- **Limite registrado:** confirmação visual pela SE ficou **[NV]** — `specs/029-hud-glyphs/spec.md:19` (SC-005) e `converge.md:12` `[EV]`.

### 2.3 Ciclo 036 — `specs/036-hud-acento-fonte-livre` (acento + fonte livre; supera o 029)

- **Escopo:** restaurar `INSURGÊNCIA — low-poly` e `Limites: X +/-580 · Y +/-310` com fonte livre embarcada (Noto Sans OFL), proveniência e hash registrados; declara explicitamente **superar** o paliativo ASCII do 029 sem apagar o histórico — `specs/036-hud-acento-fonte-livre/spec.md:5`, FR-001…FR-009 em `:54-62` `[EV]`.
- **Fora de escopo no ciclo:** alterações em simulação/manifesto/GDD/CI etc.; execução visual foi adiada ao orquestrador/SE — `:84-91` (Out of scope) e `:58-59` (confirmação visual **[NV]**) `[EV]`.
- **Entregue registrado:** após correções de caminho da fonte (`caminho_assets`, cf. snapshot `crates/cliente/src/main.rs:159-187`), captura Xvfb sem `▯` e sem `TextError::NoSuchFont`, `verify.sh` 41/41, evidência 11/11 PASS — `specs/036-hud-acento-fonte-livre/converge.md:16-33`, em especial `:30-33` `[EV]` (registro documental do ciclo; não reexecutado nesta tarefa — **[NV]** quanto à reexecução).
- Ou seja: 029+036 decidiram/entregaram **fidelidade de glifos/fonte do painel de texto existente**, não novos indicadores espaciais `[EV]`.

### 2.4 Ciclo 066 — `specs/066-hud-hash` (hash canônico na HUD)

- **Escopo:** exibir prefixo de 12 caracteres hex de `Mundo::hash_estado()` do espelho local na HUD, para compará-lo visualmente com a CLI headless — `specs/066-hud-hash/spec.md:5-15`, FR-066.1…3 em `:19-22`, critérios CA-066.1…3 em `:26-30` `[EV]`.
- **Fora de escopo declarado:** hash completo, copiar/exportar, servidor/simulação — `:32-36` `[EV]`.
- **Estado no snapshot:** implementado — helper `hash_curto` (`crates/cliente/src/lib.rs:237`), campo `hash` em `DadosHud` (`crates/cliente/src/main.rs:1610`), coleta (`:1685`) e linha `Hash:` no texto (`:1756`); tarefas marcadas concluídas em `specs/066-hud-hash/tasks.md:3-6` e plano em `plan.md:5-11` `[EV]`.
- Leitura: o ciclo reforça o padrão “painel de texto como superfície de conferência” (desta vez de determinismo), sem marcadores espaciais `[EV]` (`spec.md:13-15`).

### 2.5 `docs/ROTEIRO-TESTE-SOLO.md` — teste solo **sem** interface visual

- O roteiro (nota datada 2026-11-20) valida o MVP Godot **headless**, “sem janela gráfica”, reproduzindo as evidências do checklist 16.7 do GDD — `docs/ROTEIRO-TESTE-SOLO.md:3`, `:7` `[EV]`.
- Cobertura solo declarada: contrato, servidor/validação, ilhas, funções/vitória, manifesto e rede local com 2 processos UDP — `:22-31`; regras multiagente cobertas por segundo `peer_id`/processo simulado — `:33-42` `[EV]`.
- **Limite explícito:** “Sem UI gráfica: toda a validação é headless (`--headless --script`). HUD, câmera e input de tela não são exercitados — a tela apenas exibiria o resultado que o Núcleo já persistiu.” — `:108-113`, linha `:110` `[EV]`.
- Passo 5 do roteiro manda conferir o checklist 16.7/GDD §16.4 — `:70` `[EV]`.

Leitura de prior-art: o roteiro solo **nunca** prometeu exercitar indicadores de tela; foi desenhado para dispensá-los via testes determinísticos `[EV]` (`ROTEIRO-TESTE-SOLO.md:24`, `:110`).

---

## 3. Quem está bloqueado de testar o quê, hoje, por causa disso

Distinção necessária: **lógica determinística ≠ confirmação visual/manual**. Os testes headless registram critérios §16.4 como `[x]` no checklist GDD datado de 2026-11-20 (Ilha Topo `:1590`, Ilha Meio `:1591`, Ilha Inferior `:1592`, funções `:1593`, Ilha Central/vitória `:1594`, sob o cabeçalho `:1571`) `[EV]` como registro documental, **[NV]** quanto a reexecução nesta tarefa. O bloqueio abaixo é, portanto, de **teste manual/visual no cliente Bevy do snapshot**, não dos gates headless já registrados.

### 3.1 Operador/SE em jogo manual no cliente Bevy — ações concretas sem feedback espacial

| Ação de teste manual | Critério/necessidade de feedback | Estado no cliente do snapshot | Evidência |
|---|---|---|---|
| Ativar as 3 alavancas da Ilha Topo em até 45 s; erro em 2 s “com aviso visual”; ver destaque da alavanca + ícone F a ≤2 m em até 1 s | GDD §16.4 Ilha Topo: `:1518-1521` (aviso visual `:1520`); onboarding `:1014`, `:1019` | Tecla `L` resolve a alavanca a ≤2 m sem destino visível; alavancas só aparecem como texto `Alavancas: x/3` | `crates/cliente/src/main.rs:1218-1244` (comando `L`), `:1708-1722` (`texto_desafio_alavanca`), `:1752` `[EV]` |
| Sincronia da Ilha Meio: 2 placas em 5 s (MVP) / 3 em 5 s (produção), barra circular central, contador `0/3`, gás/expulsão se falhar | GDD §16.4 `:1523-1527`; §12.3 `:943-950` | Espaço rotaciona sinais entre peers invisíveis; só contadores textuais `Sinais:`/`Sincronias:`; sem barra circular, sem placas/peers visíveis (só avatar + alvo estático) | `crates/cliente/src/main.rs:1352-1392` (rotação de peers), `:40-44` (peer 3 sem mesh), `:1682-1683`, `:1755` `[EV]` |
| Localizar/usar o ponto de coleta da Ilha Inferior e ler ciclos/recarga no mundo | GDD §16.4 `:1529-1531` | `J` valida contra a posição fixa `POSICAO_PONTO_COLETA`; ponto só aparece como texto `Ponto: n/3 · recarga …`; sem mesh/marcador | `crates/cliente/src/main.rs:770-810` (`solicitar_coleta_ponto`), `:1551-1564` (`texto_ponto_coleta`), `:1758` `[EV]` |
| Confirmar barricada (20 Materiais, bloqueia passagem por 12 s), ponte provisória e armadilha no terreno | GDD §16.4 `:1533-1535` (barricada `:1534`); §10.3 critérios `:576-579`, `:590-593` | `B`/`P`/`E` agendam na própria posição; objetos só contam como texto (`Barreiras:`/`Pontes:`/`Armadilhas:`) — sem mesh para ver posição, bloqueio, dano ou expiração | `crates/cliente/src/main.rs:718-742` (`B`), `:852-876` (`P`), `:1190-1216` (`E`), `:1649-1666`, `:1751-1752` `[EV]` |
| Atacar/analisar o PNJ mais próximo (`T`/`Y`/`E` contextual) e ver a marca de Análise Materialista | GDD §10.2: estrutura/alvo marcado visível por 10 s além da LOS — `:554-558` | `T`/`Y` miram o PNJ ativo mais próximo (12 m p/ análise) sem nenhum marcador no alvo; PNJs sem mesh; análise vira contador textual | `crates/cliente/src/main.rs:1127-1179`, `:1246-1281`, `:1566-1575` (`contar_pnjs_analisados`), `:1646-1647`, `:1750-1751` `[EV]` |
| Canalizar Ilha Central (Artesão+Guerreiro, 4 s) observando progresso/interrupção e a tela de resultado | GDD §16.4 `:1537-1541` (“tela de resultado” `:1539`, zera ao interromper `:1541`); §12.3 barra sobre o personagem `:985-988` | Resultado/barras só como texto (`Resultado: …`, `Construindo:`/`Coleta:` com ticks no painel); sem barra sobre o avatar, sem tela de resultado separada, sem meshes de funções presentes | `crates/cliente/src/main.rs:1519-1530` (`texto_resultado`), `:1534-1549` (`texto_progresso`), `:1756-1758` `[EV]` |
| Ler o mapa de rotas/manter orientação: ilha preparada, contador de presença, barreiras tracejado/preenchido, tecla M | GDD §12.3 `:954-997` (mapa `:990-997`; preparada `:958-961`; contador `:967-970`) | Sem minimapa ent./ `KeyM` (grep sem matches); orientação manual depende de ler `Posicao: (x, y)` e `Ilha:` no texto corrido. **Exceção parcial:** posição/ilhas são legíveis numericamente | `crates/cliente/src/main.rs:1743-1744` (`Posicao`/`Ilha` no texto); grep `KeyM|minimapa` sem matches `[EV]` |
| Propaganda em Nó (`R`) / ataque a Nó (`F`) sabendo **onde** está o Nó e se está convertido | GDD §12.2 interação em elemento destacado a ≤2 m — `:917`; §9.1 feedback de estado — `:441-448` | `R`/`F` buscam o Nó mais próximo e **ancoram/teleportam** logicamente o jogador a ≤1 m, sem marcador do Nó nem do alvo; conversão só no contador `Nós: n/3` | `crates/cliente/src/main.rs:972-1048` (`R`), `:1050-1107` (`F`), `:978-989` (busca), `:1681`, `:1754` `[EV]` |

Confiança desta tabela: **alta/[EV]** para código↔requisito confrontados; **média/[INF]** para a formulação “bloqueado”, pois o snapshot não registra uma sessão manual do operador — apenas a fala relatada (seção 1) e a ausência dos elementos no código `[EV]`.

### 3.2 Quem **não** está bloqueado pelo mesmo motivo (para não superestimar o bloqueio)

- **Desenvolvedor solo seguindo `ROTEIRO-TESTE-SOLO.md`:** não bloqueado para lógica determinística; o roteiro é explicitamente headless e declara HUD/câmera/input fora de exercício — `docs/ROTEIRO-TESTE-SOLO.md:7`, `:24`, `:110` `[EV]`.
- **Testes §16.4 via simulação/headless:** o checklist GDD registra os critérios de Topo/Meio/Inferior/funções/vitória como validados por suítes com `PASS` — `docs/GDD - Insurgência.md:1587-1594` `[EV]` como registro datado (`:1571`), **[NV]** sem reexecução nesta tarefa.
- **Ataque ao alvo de treino (`Q`):** possui marcador espacial visível (cone vermelho estático), sendo a exceção — `crates/cliente/src/main.rs:34-38`, `:518-549`, `:904-930` `[EV]`. Vida do alvo é legível no texto (`Alvo:` `:1641-1645`, `:1750`) `[EV]`.
- **Conferência de determinismo cliente×CLI:** não bloqueada pelo ciclo 066 — hash curto está no painel — `crates/cliente/src/main.rs:1685`, `:1756`; `specs/066-hud-hash/spec.md:13-15` `[EV]`.
- **Leitura de estado geral (recursos, vida, fôlego, recargas, resultado):** disponível como texto no painel — `crates/cliente/src/main.rs:1741-1761` `[EV]`. O bloqueio registrado é de **localização espacial, progresso visual e estados por cor/forma/ícone**, não de valores numéricos `[EV]`.

### 3.3 Bloqueio histórico recorrente de confirmação visual (contexto, sem nova decisão)

- Ciclo 029: “confirmação visual da SE **[NV]** até observação” — `specs/029-hud-glyphs/spec.md:19`; convergência repete SC-005 **[NV]** — `converge.md:12` `[EV]`.
- Ciclo 036: confirmação visual final da SE permanece **[NV]** nos critérios (SC-005) e no fora-de-escopo, com verificações apenas em Xvfb isolado — `specs/036-hud-acento-fonte-livre/spec.md:58-59`, `:81`, `:90-91` `[EV]`; a captura registrada no ciclo cobriu título/limites sem `▯` — `converge.md:30-33` `[EV]` (registro documental, não reexecutado).
- Roteiro solo: substitui a “segunda pessoa” e a tela por simulação/processos — `docs/ROTEIRO-TESTE-SOLO.md:35-42`, `:110` `[EV]`.

---

## 4. Lacunas desta evidência (o que permanece [NV])

- Nenhuma execução do cliente, captura de tela ou observação do operador foi feita nesta tarefa; percepção real em tela (fonte, recorte do painel, câmera) permanece **[NV]**.
- O snapshot não contém `.git` acessível nesta inspeção (`git -C /tmp/opencode/hud-dev rev-parse` falhou por não ser repositório), logo o HEAD exato do snapshot é **[NV]**; as citações referem-se aos arquivos presentes em `/tmp/opencode/hud-dev`.
- A correspondência “elemento do GDD §12 ↔ ausência no cliente Bevy” é confronto documental/código desta inspeção (confiança média/[INF] onde indicada), não um artefato de rastreabilidade preexistente no snapshot `[EV]` para os arquivos citados.

*Nenhuma solução é decidida ou proposta neste documento.*
