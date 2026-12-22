# ROADMAP.md — Insurgência

> **Nota datada (2026-12-22T22:22Z) — vigente.** Estado sobre `origin/dev=9b34ca2` (merge #295; CI success no head, run `51180186392`):
> - **Âncoras [EV]**: `origin/dev=9b34ca2`, `origin/main=e4bff42` (merge #296, promoção `dev→main` às 22:17Z; `dev` contido em `main`); **0 PRs abertos no head anterior**; o #297 (estes docs) segue aberto; **0 tags/releases no GitHub**; **0 deployments** e sem job de deploy.
> - **Camada 1 (80/20 — CE-1..CE-5)**: equivalentes Rust presentes e verdes em CI contínuo (contratos v1, `sim` determinístico a 30 Hz + SHA-256, servidor CLI headless com `--modulo`, manifesto de Módulo + 6 gates Python, `verify.sh`).
> - **Camada 2 (MVP GDD §16.4)**: avançou até a spec 135 — `crates/rede` (Lightyear 0.31 UDP, `VERSAO_REDE = 2`), cliente Bevy conectado, aceite headless de duas partidas (`#[ignore]`), LAN virtual, espectador, fila de comandos, elites. Faltam os 18 critérios do §16.4 sobre o jogo completo: 5v5 em 2 equipes, 12 ilhas, funções ativas, reservas, XP/itens, neblina, regras de Módulos em runtime.
> - **Camada 3 (pós-MVP / Fase 5)**: `sim` com 37 ações; 9 delas ainda sem tecla/HUD no cliente. Faltam editor visual, governança comunitária, federação e release/deploy.
> - **Quanto do caminho já foi percorrido** (sem percentual — a governança proíbe): Camada 1 consolidada; Camada 2 parcial (rede jogável e aceite headless, sem o jogo completo); Camada 3 no início. O detalhe por item está na nota vigente de `OBJETIVO.md` (2026-12-22T22:22Z).
> - **Falta para estar completa e definitivamente implementada**: (a) fechar as lacunas de integração cliente-rede (`PEER_ID` dinâmico, `semear()` nos exemplos, 9 ações sem tecla/HUD) e as regras de Módulos em runtime; (b) cumprir os 18 critérios do GDD §16.4 em duas partidas consecutivas, uma com cliente modificado; (c) Fase 5 (governança, editor, funções restantes); (d) infraestrutura externa (deploy/publicação, federação, portabilidade de conta) e primeira release SemVer, exclusivas do SWE.
> - **[NV]**: aceite visual humano, LAN física, deploy, federação, reexecução local de `./verify.sh`.

> **Nota datada (2026-12-22T14:55Z) — histórica** (superada pela nota de 2026-12-22T22:22Z). Reconciliação da sessão local de auditoria SDD e inventário de assets sobre a âncora `origin/dev=9fbf880`:
> - **Assets validados localmente [EV]**: `python3 scripts/ci/check_asset_manifest.py` -> `PASS (entradas=267 erros=0)` no checkout de trabalho; sem alteração de regras, código Rust ou CI.
> - **Próximo passo operacional**: acompanhar CI e escalar o PR `#290` (`dev -> main`, exclusivo do SWE).

> **Nota datada (2026-12-22T02:22Z) — histórica** (superada pela nota vigente de 2026-12-22T14:55Z). Pós-ciclos 103–127 (extração de `crates/rede`, cliente Bevy conectado por UDP, aceite formal de duas partidas, captura interna e LAN virtualizada `netns+veth`), promoção #271 e reconciliação #272.
> Fatos **[EV]** verificados ao vivo nesta sessão (`git fetch` + `gh` + `git ls-tree`, 2026-12-22Z): `origin/dev=fd02ef1` (merge #273, ciclo 127), `origin/main=75dc786` (merge #271; `main` é ancestral de `dev`, `dev` 7 commits à frente); **1 PR aberto além deste** (#274, promoção `dev→main` na fila do SWE); runs `deterministic-gates` **success** nos heads exatos `origin/dev` `fd02ef1` (runs `50951237683` push e `50951331921` PR #274) e `origin/main` `75dc786` (run `50938692486`); proteção remota de `dev` e `main` com `strict=true` e checks obrigatórios `["gates","rust"]`; **0 tags/releases no GitHub** (`gh release list` vazio; **120** `release.md` versionados em `.specify/releases/`), **0 deployments** e workflow sem job de deploy; **121** specs versionadas (**100** com `converge.md`), **152** assessments, **122** slugs de validation, **15** arquivos em `docs/research/*.md` (**14** notas + `index.md`, além de **207** briefings em subpasta), **0** bugs; **6/6** gates Python `PASS` na árvore versionada; workspace com **7 crates** (`contratos`, `exportacao`, `sim`, `metricas`, `rede`, `servidor`, `cliente`), **37 ações** em `ACOES_PERMITIDAS` e **419** funções `#[test]` (**418** ativas no gate + **1** `#[ignore]`).
> - **Camada 1 (80/20 — CE-1..CE-5)**: equivalentes Rust presentes e verdes em CI contínuo (contratos v1, `sim` determinístico a 30 Hz + SHA-256, servidor CLI headless com `--modulo`, manifesto + 6 gates Python, evidência auditável por PR).
> - **Camada 2 (MVP GDD §16.4)**: avançou dos ciclos 103 ao 127 — crate `insurgencia-rede` (Lightyear 0.31 UDP, `VERSAO_REDE = 2`), cliente Bevy conectado via `--servidor <ip:porta>` encaminhando 28 ações pela rede (`119`–`122`), 2 clientes headless simultâneos (`123`), teste `#[ignore]` `aceite_duas_partidas_consecutivas` executado em 2 rodadas registradas (`124`, ~280 s), roteiro de operador (`125`), captura interna `--captura` (`126`) e prova de LAN virtualizada `unshare -rn` + `veth` fora de loopback (`127`). **Segue não fechado sem ressalvas normativas**: (i) `servidor_rede` e `EspectadorCompartilhado` ainda não chamam `semear()` (partida binária em rede nasce com `Mundo` vazio e `MarcadorPnj` fantasma); (ii) `crates/cliente` fixa `PEER_ID = 1` (quebrando câmera/HUD/movimento da 2ª janela gráfica e travando `Espaço`/sincronia na 3ª pressão em 2 peers) e sobrepõe a barra de 15 slots em `1280×720`; (iii) o aceite `124` é headless e exercita só a conversão dos 3 Nós por 1 jogador + 2ª partida com cliente modificado enviando `sinalizar_alavanca` do spawn sem captura, enquanto `sim` ainda diverge da letra de §16.4 em sincronia (`>= 3` peers hardcoded e sem capturar `Ilha`), barricada (`Barreira` não bloqueia `mover`), `atacar_forte` (0 ticks de preparo e 0 recarga), vitória na Ilha Central (sem exigir 3 ilhas nem Artesão+Guerreiro juntos por 4 s, e sem zerar `propaganda_ticks` ao interromper) e handshake UDP sem hash de Módulo; (iv) LAN física entre 2 máquinas reais permanece **[NV]**.
> - **Camada 3 (Pós-MVP / Fase 5)**: **24/24 habilidades base das 6 funções + 3 compras T1** estão no `sim` (37 ações, `oficina_de_campo` com Bandagem/Alavanca/Ração). Faltam: mapear no `crates/cliente` as **9 ações** da Aliança Mercantil/Oficina + HUD de `ouro` + malhas 3D de `rotas`/`oficinas`/`paramilitares`; execução real das regras declarativas de Módulos externos (hoje `carregar_modulo` só valida contrato + SHA-256); `Funcao` ativa com trava por classe e 2 equipes `5v5` (hoje `Funcao` é cosmética e todo peer nasce `equipe: 0`); mapa espacial completo de 12 ilhas (6 ilhas + `Plano Mestre` e vitória por Estrangulamento Econômico), reservas por equipe, XP real + itens T2/T3, ondas de Súditos móveis, elites semeadas de fábrica (`elite: true`), neblina de guerra/arbustos, editor visual de conteúdo, governança de comunidade e federação forte **[NV]**.
> - As notas de 2026-12-19 e anteriores são **histórico**.
>
> **Quanto do caminho já foi percorrido** (sem percentual — governança proíbe): Camada 1 consolidada em Rust; Camada 2 conectou cliente, servidor, aceite headless de duas partidas e LAN virtualizada por `netns+veth`, mas depende de sanear a semeadura/`PEER_ID` no cliente conectado, alinhar as divergências semânticas com os 18 critérios do GDD §16.4 e validar LAN física; Camada 3 fechou todas as 24 habilidades base no `sim` (37 ações), restando binding das 9 ações finais no cliente, motor declarativo de regras de Módulo, sistemas 5v5/12 ilhas/elites/neblina, editor e governança.
>
> **Falta para estar completa e definitivamente implementada:** (a) fechar as lacunas de integração cliente-rede (`semear()`, `PEER_ID` dinâmico, `Espaço`, barra de 15 slots em `1280×720`) e alinhar os 18 critérios normativos do §16.4 em duas partidas completas + LAN física **[NV]**; (b) expor as 9 ações restantes + `ouro` + malhas 3D no cliente Bevy e executar regras de Módulos em runtime/handshake; (c) sistemas completos de *O Arquipélago* (5v5, papéis ativos, 12 ilhas, XP/itens T2–T3, Súditos móveis, elites de fábrica, neblina/arbustos), editor de conteúdo, governança comunitária e federação forte **[NV]**; (d) promoção `dev→main`, primeira release/tag SemVer e deploy (exclusivos do SWE; 0 tags); (e) adaptador executável de R6 (`taskstoissues`, BF-007). **[NV]**: LAN física em 2 máquinas, 2 janelas humanas simultâneas, resize/HiDPI em GUI real, profiling de custo de frame e reexecução local de `./verify.sh` nesta sessão documental.

> **Nota datada (2026-12-19) — histórica (superada pela nota de 2026-12-22T02:22Z).** Pós-ciclos 101 (Boicote Geral) e 102 (Oficina de Campo) e promoção #207.
> Fatos **[EV]** verificados ao vivo nesta sessão (`git fetch` + `gh`, 2026-12-19): `origin/dev=5cbabae`
> (merge #206), `origin/main=1b0ce9a` (merge #207, promoção `dev→main` às 17:25Z); agora `dev` é ancestral
> de `main` e `main` **não** é ancestral de `dev` (main = dev + merge commit) → reconciliar `main→dev` antes
> da próxima promoção; **0 PRs abertos além deste** (#208); runs `deterministic-gates` **success** nos heads `5cbabae`
> (run 50515702085, push) e `1b0ce9a` (run 50517075754, push); **0 tags/releases no GitHub** (`gh release list` vazio; 96 `release.md` versionados em `.specify/releases/`);
> workflow sem job de deploy; 97 specs versionadas.
> - **Camada 1 (80/20)**: equivalentes Rust verdes em CI contínuo.
> - **Camada 2 (MVP §16.4)**: a fatia de rede (spec 100) está mesclada — servidor autoritativo + cliente de
>   teste em UDP loopback, protocolo v2 com token, replay, entrada tardia e teste de duas partidas com
>   cliente modificado em loopback. O aceite normativo dos 18 critérios em duas partidas consecutivas
>   sobre o jogo completo segue **não registrado como fechado**.
> - **Camada 3 (Fase 5)**: as lacunas de habilidade da nota anterior (Aliança R, Artesão W) foram fechadas
>   nos ciclos 101 (`boicote_geral`) e 102 (`oficina_de_campo`); o registro tem **37 ações**. Faltam elites
>   semeadas de fábrica, editor de conteúdo e governança de comunidade; federação forte **[NV]**.
> - As notas de 2026-12-18T23:17Z e anteriores são **histórico**.
>
> **Quanto do caminho já foi percorrido** (sem percentual — governança proíbe): a estrutura das três camadas
> não mudou; a camada 2 avançou na rede (loopback mesclado) e a camada 3 fechou as duas últimas habilidades
> base nomeadas. O aceite de duas partidas do §16.4 é o marco pendente da camada 2.
>
> **Falta para estar completa e definitivamente implementada:** (a) aceite §16.4 em duas partidas
> consecutivas (uma com cliente modificado) sobre o jogo completo; (b) elites, editor e governança da Fase 5;
> (c) federação forte em sentido amplo **[NV]**; (d) reconciliação `main→dev` antes da próxima promoção;
> (e) deploy/publicação e primeira release SemVer (exclusivos do SWE; 0 tags); (f) R6 executável (BF-007).
> **[NV]**: resize/HiDPI em GUI real, custo de frame sem profiling.

> **Nota datada (2026-12-18T23:17Z) — histórica (superada pela nota de 2026-12-19).** Pós-assess `rede-real` (spike A1 executável) e PRs #171/#172.
> `origin/dev=8a451e2`, `origin/main=df3fd96`, `main` ancestral de `dev`; **1 PR aberto além deste** (#169, promoção `dev→main`, verde, fila do SWE); 94 specs versionadas; 0 tags/releases; sem job de deploy.
> - **Camada 1 (80/20)**: equivalentes Rust verdes em CI contínuo.
> - **Camada 2 (MVP §16.4)**: decisão de rede desbloqueada no transporte (A1 executável em loopback, go condicional); os critérios de rede do MVP seguem não fechados até a replicação de snapshot.
> - **Camada 3 (Fase 5)**: 22/24 habilidades base (32 ações); faltam Aliança R, Artesão W, elites, editor e governança.
> - As notas de 18:45Z e anteriores são **histórico**.
> **Nota datada (2026-12-18T18:45Z) — histórica (superada pela nota de 2026-12-18T23:17Z).** Pós-ciclo 099 (Rotas Comerciais) e reconciliação `main→dev`.
> `origin/dev=20a1ec8`, `origin/main=df3fd96`, `main` ancestral de `dev`; **1 PR aberto além deste** (#169, promoção `dev→main`, CI 8/8 verde em `20a1ec8`, fila do SWE); 94 specs versionadas; 0 tags/releases; sem job de deploy.
> - **Camada 1 (80/20)**: equivalentes Rust verdes em CI contínuo.
> - **Camada 2 (MVP §16.4)**: mecânicas locais e cliente solo; rede real não fechada.
> - **Camada 3 (Fase 5)**: **22/24 habilidades base** (32 ações) após o 099 (Aliança W); faltam Aliança R (Boicote Geral), Artesão W (Oficina de Campo), elites, editor e governança.
> - As notas de 17:04Z e anteriores são **histórico**.
> **Nota datada (2026-12-18T17:04Z) — histórica (superada pela nota de 2026-12-18T18:45Z).** Pós-ciclo 098 (repaginação do CI).
> Fatos **[EV]** verificados ao vivo nesta sessão (`git fetch` + `gh`, 2026-12-18):
> `origin/dev=43c6302`, `origin/main=df3fd96` (promoção #164 às 16:24Z, contém até o 098);
> `main` **não** é ancestral de `dev` (main = dev + merge commit) → reconciliar `main→dev`
> antes da próxima promoção; **0 PRs abertos**; runs `deterministic-gates` **success** nos
> heads exatos `43c6302` e `df3fd96`; 93 specs versionadas; **0 tags/releases**; workflow
> sem job de deploy. As notas de 11:14Z e anteriores são **histórico**. "80/20" ordena a
> fila, nunca percentual de conclusão. Gate local reexecutado em `dev` `43c6302`:
> `./verify.sh` → **ALL STAGES OK, 329/329 testes**.
>
> **Quanto do caminho já foi percorrido** (sem percentual — governança proíbe):
> - **Camada 1 (ciclo 80/20 CE-1..CE-5):** equivalentes Rust presentes e verdes em CI
>   contínuo (contratos v1, `sim` determinístico, servidor CLI headless, manifesto+gates
>   Python, evidência por PR).
> - **Camada 2 (MVP GDD §16.4):** mecânicas locais implementadas e testadas no `sim` solo
>   (ilhas, combate/barricada/escudo, vitória por Autogestão) mais cliente solo jogável.
>   **Não fechado:** os critérios de rede exigem duas partidas consecutivas (uma com
>   cliente modificado) sobre rede real — inexistente na stack Rust (Lightyear só na
>   ADR-004; assessment `rede-real` em `needs-clarification`).
> - **Camada 3 (pós-MVP/Fase 5):** avançou até o 097. **21/24 habilidades base** no
>   registro (31 ações): faltam Aliança Mercantil W (Rotas Comerciais) e R (Boicote Geral)
>   e Artesão W (Oficina de Campo). Faltam também elites semeadas de fábrica, editor de
>   conteúdo e governança de comunidade; federação forte **[NV]**. O runtime de Módulos
>   (095) **está mesclado** (`carregar_modulo` no `sim`, `--modulo` no servidor) — a nota
>   de 11:14Z estava desatualizada nesse ponto.
>
> **Falta para estar completa e definitivamente implementada:** (a) rede autoritativa
> multi-cliente + aceite §16.4 em duas partidas; (b) habilidades/elites/editor/governança
> restantes da Fase 5; (c) federação forte em sentido amplo **[NV]**; (d) reconciliação
> `main→dev` antes da próxima promoção; (e) deploy/publicação e primeira release SemVer
> (exclusivos do SWE; 0 tags); (f) R6 executável (BF-007: não simular issue, escalar ao SWE).
> **[NV]**: resize/HiDPI em GUI real, custo de frame sem profiling.

> **Nota datada (2026-12-18T11:14Z) — histórica (superada pela nota de 2026-12-18T17:04Z).** Pós-ciclo 096 (Ouro/Escambo).
> Fatos **[EV]** verificados ao vivo nesta sessão (`git fetch` + `gh`, 2026-12-18):
> `origin/dev=7cff146` (merge #151 do ciclo 096), `origin/main=6da28b1` (merge #150
> `dev→main` pelo SWE, contém até o 094); `main` **não** é ancestral de `dev` nem
> `dev` de `main` (reconciliar `main→dev` antes da próxima promoção); **0 PRs
> abertos**; runs `deterministic-gates` **success** nos heads exatos `7cff146` e
> `6da28b1`; 90 specs versionadas; **0 tags/releases**; workflow sem job de
> deploy. Gate: o job `rust` da CI roda `./verify.sh` verbatim no head de `dev`
> (verde); não reexecutado localmente nesta sessão (checkout compartilhado com
> `sim` placeholder). As notas de 2026-12-18T03:09Z e anteriores são
> **histórico**. "80/20" ordena a fila, nunca percentual de conclusão.
>
> **Quanto do caminho já foi percorrido** (sem percentual — governança proíbe):
> - **Camada 1 (ciclo 80/20 CE-1..CE-5):** equivalentes Rust presentes e verdes em
>   CI contínuo (contratos v1, `sim` determinístico, servidor CLI headless,
>   manifesto+5 gates Python, evidência por PR).
> - **Camada 2 (MVP GDD §16.4):** mecânicas locais implementadas e testadas no
>   `sim` solo (Ilha Meio, Ilha Topo, Ilha Inferior, combate/barricada/escudo,
>   vitória por Autogestão) mais cliente solo jogável. **Não fechado:** os
>   critérios de rede exigem duas partidas consecutivas (uma com cliente
>   modificado) sobre rede real — inexistente na stack Rust (Lightyear só na
>   ADR-004; assessment `rede-real` em `needs-clarification`).
> - **Camada 3 (pós-MVP/Fase 5):** avançou até o 096. Das 24 habilidades base do
>   GDD §10, **20 estão no registro** (30 ações): Intelectual 4/4 (092, 094),
>   Agitador 4/4 (084, 086), Camponês 4/4 (088, 093, E passiva), Guerreiro 4/4
>   (087, 090), Artesão 3/4 (089; falta W Oficina de Campo), **Aliança Mercantil
>   1/4** (096: Q Escambo; faltam W/E/R). Faltam também elites semeadas de
>   fábrica (o campo `elite` existe, mas as seeds são comuns), editor de conteúdo
>   e governança de comunidade. Runtime de Módulos não mesclado (branch
>   `feature/095-modulo-runtime` sem commits próprios em `2078c60`; trabalho no
>   worktree `ciclo-095`).
>
> **Falta para estar completa e definitivamente implementada:** (a) rede
> autoritativa multi-cliente + aceite §16.4 em duas partidas; (b) habilidades/
> elites/editor restantes da Fase 5; (c) runtime de Módulos externos mesclado e
> federação forte **[NV]**; (d) reconciliação `main→dev` antes da próxima
> promoção; (e) deploy/publicação e primeira release SemVer (exclusivos do SWE;
> 0 tags); (f) R6 executável (BF-007: não simular issue, escalar ao SWE).
> **[NV]**: resize/HiDPI em GUI real, custo de frame sem profiling, federação em
> sentido forte.

> **Nota datada (2026-12-18T03:09Z) — histórica** (superada pela nota de 2026-12-18T11:14Z). Pós-ciclo 094 (Plano Mestre) e
> promoção a `main`. Fatos **[EV]** verificados ao vivo nesta sessão (`git fetch` +
> `gh`, 2026-12-18): `origin/dev=2078c60` (merge #149 do ciclo 094),
> `origin/main=50e8564` (merge #150 `dev→main` pelo SWE, contém até o 094);
> `dev` é ancestral de `main`, `main` não é ancestral de `dev` (reconciliar
> `main→dev` antes da próxima promoção); **0 PRs abertos**; runs
> `deterministic-gates` **success** nos heads exatos `2078c60`, do PR #150 e
> `50e8564`; 89 specs versionadas; **0 tags/releases**; workflow sem job de
> deploy. Gate reexecutado nesta sessão em worktree descartável de `origin/dev`:
> `./verify.sh` → **ALL STAGES OK, 305/305 testes**; **5/5 gates Python PASS**
> (`sdd-completeness`: 89 specs, 0 gaps). As notas de 2026-12-16 e anteriores são
> **histórico**. "80/20" ordena a fila, nunca percentual de conclusão.
>
> **Quanto do caminho já foi percorrido** (sem percentual — governança proíbe):
> - **Camada 1 (ciclo 80/20 CE-1..CE-5):** equivalentes Rust presentes e verdes em
>   CI contínuo (contratos v1, `sim` determinístico, servidor CLI headless,
>   manifesto+5 gates Python, evidência por PR).
> - **Camada 2 (MVP GDD §16.4):** mecânicas locais implementadas e testadas no
>   `sim` solo (Ilha Meio, Ilha Topo, Ilha Inferior, combate/barricada/escudo,
>   vitória por Autogestão) mais cliente solo jogável. **Não fechado:** os
>   critérios de rede exigem duas partidas consecutivas (uma com cliente
>   modificado) sobre rede real — inexistente na stack Rust (Lightyear só na
>   ADR-004; assessment `rede-real` em `needs-clarification`).
> - **Camada 3 (pós-MVP/Fase 5):** avançou até o 094. Das 24 habilidades base do
>   GDD §10, **19 estão no registro** (28 ações): Intelectual 4/4 (092, 094),
>   Agitador 4/4 (084, 086), Camponês 4/4 (088, 093, E passiva), Guerreiro 4/4
>   (087, 090), Artesão 3/4 (089; falta W Oficina de Campo), **Aliança Mercantil
>   0/4**. Faltam também elites semeadas de fábrica (o campo `elite` existe, mas
>   as seeds são comuns), editor de conteúdo e governança de comunidade. Runtime
>   de Módulos em andamento no worktree `ciclo-095` (não mesclado).
>
> **Falta para estar completa e definitivamente implementada:** (a) rede
> autoritativa multi-cliente + aceite §16.4 em duas partidas; (b) habilidades/
> elites/editor restantes da Fase 5; (c) runtime de Módulos externos mesclado e
> federação forte **[NV]**; (d) reconciliação `main→dev` antes da próxima
> promoção; (e) deploy/publicação e primeira release SemVer (exclusivos do SWE;
> 0 tags); (f) R6 executável (BF-007: não simular issue, escalar ao SWE).
> **[NV]**: resize/HiDPI em GUI real, custo de frame sem profiling, federação em
> sentido forte.

> **Nota datada (2026-12-16T04:19Z) — histórica** (superada pela nota de 2026-12-18). Pós-ciclo 087 (Carga de Piquete).
> Fatos **[EV]** verificados ao vivo nesta sessão (`git fetch` + `gh`, 2026-12-16):
> `origin/dev=a108c44` (merge #133 do ciclo 087), `origin/main=af18128` (merge #132
> `dev→main` pelo SWE, contém até o 086); `dev` 4 à frente / `main` 13 à frente de
> `dev` — `main` **não é ancestral** de `dev`; **0 PRs abertos**; runs
> `deterministic-gates` **success** nos heads exatos `a108c44` (2026-12-14) e
> `af18128` (2026-12-13); 83 specs versionadas; **0 tags/releases**; workflow sem
> job de deploy. As notas de 2026-12-14 e anteriores são **histórico**. "80/20"
> ordena a fila, nunca percentual de conclusão.
>
> **Quanto do caminho já foi percorrido** (sem percentual — governança proíbe):
> - **Camada 1 (ciclo 80/20 CE-1..CE-5):** equivalentes Rust presentes e verdes em
>   CI contínuo (contratos v1, `sim` determinístico, servidor CLI headless,
>   manifesto+5 gates Python, evidência por PR). As provas originais da era Godot
>   (UDP/`make check`) foram aposentadas com a stack, não reexecutadas.
> - **Camada 2 (MVP GDD §16.4):** mecânicas locais implementadas e testadas no
>   `sim` solo (Ilha Meio sincronia+gás, Ilha Topo 3 alavancas, Ilha Inferior
>   coleta, barricada/ataque/escudo, vitória por Autogestão 3 Nós+pulo) mais
>   cliente solo jogável (HUD/minimapa/bots determinísticos, geometria responsiva).
>   **Não fechado:** os critérios de rede exigem duas partidas consecutivas (uma
>   com cliente modificado) sobre rede real — inexistente na stack Rust (Lightyear
>   só na ADR-004; assess 076 `needs-clarification`, NC-3/spike pendentes do SWE).
> - **Camada 3 (pós-MVP/Fase 5):** começada — penalidade de grupo ×2 (081),
>   guardas/PNJs dinâmicos (082), `espalhar_rumores` Agitador E (084),
>   `greve_geral` Agitador R (086) e `carga_piquete` Guerreiro E (087, 22ª ação).
>   Restam: Intelectual Q/R, Artesão R/W, Guerreiro R, Camponês W/R, Aliança
>   Mercantil inteira, elites semeadas de fábrica, editor de conteúdo e
>   governança de comunidade.
>
> **Falta para estar completa e definitivamente implementada:** (a) rede
> autoritativa multi-cliente + aceite §16.4 em duas partidas; (b) habilidades/
> elites/editor restantes da Fase 5; (c) Módulos externos carregáveis em runtime
> e federação forte **[NV]**; (d) reconciliação `main→dev` dos 13 commits de
> promoção em `main` antes da próxima promoção (hoje `main` não é ancestral de
> `dev`); (e) deploy/publicação e primeira release SemVer (exclusivos do SWE;
> sem job de deploy; hoje 0 tags); (f) R6 executável (hoje BF-007: não simular
> issue, escalar ao SWE). **[NV]**: reexecução local de gates nesta nota
> documental (evidência vigente = CI verde no head exato + execução registrada
> em 2026-12-14 nos 5 crates sem Bevy, rc=0), resize/HiDPI em GUI real, custo
> de frame sem profiling, barra 3D de canalização.
>
> **Nota datada (2026-12-14) — histórica** (superada pela nota de 2026-12-16). Pós-ciclo 086 + promoção #132. Fatos **[EV]**
> verificados ao vivo nesta sessão (`git fetch` + `gh`, 2026-12-14T03:08Z):
> `origin/dev=d96d17d` (merge #131), `origin/main=af18128` (merge #132 `dev→main`
> pelo SWE; `main` 13 à frente / 0 atrás de `dev`); **0 PRs abertos**; runs
> `deterministic-gates` **success** em `d96d17d` e em `af18128`; 82 specs
> versionadas; **0 tags/releases**. Execução local em worktree descartável de
> `origin/dev`: `cargo test --locked --all-targets` (5 crates sem Bevy) rc=0;
> 5/5 gates Python PASS. As notas anteriores são **histórico**. "80/20" ordena a
> fila, nunca percentual de conclusão.
>
> **Quanto do caminho já foi percorrido** (sem percentual — governança proíbe):
> - **Camada 1 (ciclo 80/20 CE-1..CE-5):** equivalentes Rust presentes e verdes em
>   CI contínuo (contratos v1, `sim` determinístico, servidor CLI headless,
>   manifesto+5 gates Python, evidência por PR). As provas originais da era Godot
>   (UDP/`make check`) foram aposentadas com a stack, não reexecutadas.
> - **Camada 2 (MVP GDD §16.4, 18 critérios):** mecânicas locais implementadas e
>   testadas no `sim` solo (Ilha Meio sincronia+gás, Ilha Topo 3 alavancas, Ilha
>   Inferior coleta, barricada/ataque/escudo, vitória por Autogestão 3 Nós+pulo)
>   mais cliente solo completo (HUD/minimapa/bots, 075–082). **Não fechado:** os
>   3 critérios de rede exigem duas partidas consecutivas (uma com cliente
>   modificado) sobre rede real — inexistente na stack Rust (Lightyear só na
>   ADR-004; assess 076 `needs-clarification`, NC-3/spike pendentes do SWE).
> - **Camada 3 (pós-MVP/Fase 5):** começada — penalidade de grupo ×2 (081),
>   guardas/PNJs dinâmicos (082), `espalhar_rumores` (084) e `greve_geral` (086,
>   merge #131 em `dev`, #132 em `main`). Restam as demais habilidades do elenco
>   (Intelectual Q/R, Artesão R/W, Guerreiro E/R, Camponês W/R, Aliança Mercantil
>   inteira), elites semeadas de fábrica e editor de conteúdo.
>
> **Falta para estar completa e definitivamente implementado:** (a) rede
> autoritativa multi-cliente + aceite §16.4 em duas partidas; (b) habilidades/
> elites/editor restantes da Fase 5; (c) Módulos externos carregáveis em runtime
> e federação forte **[NV]**; (d) deploy/publicação e primeira release SemVer
> (exclusivos do SWE; sem job de deploy; hoje 0 tags); (e) reconciliação
> `main→dev` dos 13 commits de promoção em `main` antes da próxima promoção
> (verificar ancestralidade; hoje `main` não é ancestral de `dev`); (f) R6
> executável (hoje BF-007: não simular issue, escalar ao SWE). **[NV]** restantes:
> resize/HiDPI em GUI real, custo de frame sem profiling, barra 3D de canalização.
>
> **Nota datada (2026-12-13T01:00Z) — histórica** (superada pelas notas de 2026-12-14/16). Ciclos 083–084, sessões
> `insurgencia - ciclo 083` (docs) e `insurgencia - ciclo 084`. Fatos **[EV]** verificados
> ao vivo nesta sessão (`gh`/`git fetch`, 2026-12-13T01:00Z): ALVO `origin/dev=f70fc34`,
> `origin/main=21ee033` (contém até o 084 via merges do SWE dos PRs #126/#128);
> **1 PR aberto antes desta nota** (este PR de docs); runs `deterministic-gates` recentes `success` nos heads mergeados;
> 81 specs / 109 assessments / 80 validations / 80 releases / 14 arquivos em docs/research/ (incl. índice) versionados
> (`git ls-tree` na árvore de `origin/dev`). As notas de 2026-12-12T22:36Z e 2026-11-24T12:15Z e as seções
> seguintes são **histórico**. "80/20" ordena a fila, nunca percentual de conclusão.
>
> **Quanto do caminho já foi percorrido** (sem percentual — governança proíbe):
> - **Camada 1 (ciclo 80/20 CE-1..CE-5):** com equivalentes presentes na stack Rust vigente
>   (ADR-004): contratos versionados, `sim` determinístico, servidor headless CLI,
>   manifesto+gate de compatibilidade e evidência auditável (PRs + CI verdes contínuos);
>   as provas originais CE-2/CE-5 (UDP/`make check`) eram da era Godot e não foram
>   reexecutadas nesta stack.
> - **Camada 2 (MVP GDD §16.4):** as mecânicas do MVP estão implementadas e testadas
>   no `sim` solo — Ilha Meio (sincronia+gás), Ilha Topo (3 alavancas), Ilha Inferior
>   (coleta), Artesão/Guerreiro (barricada/ataque/escudo) e vitória por Autogestão
>   (3 Nós + pulso) — mais HUD completa, bots locais determinísticos com patrulha
>   (077/080), penalidade de grupo ×2 (081), guardas extras renderizados (082) e
>   **Espalhar Rumores do Agitador (084)**: PNJs confusos atacam entre si, nunca jogadores.
>   **Não está fechado** no sentido do GDD: faltam os critérios de rede aceitos em
>   duas partidas consecutivas (uma com cliente modificado) — na stack Rust não há
>   rede alguma (Lightyear só na ADR-004); os critérios 1514/1515 foram provados na
>   stack Godot aposentada (ciclo 017) e **não** reexecutados na stack Rust.
> - **Camada 3 (pós-MVP/Fase 5):** começada pela penalidade de grupo (081) e pelo
>   Agitador E (084). Restam as habilidades restantes do elenco (Intelectual Q/R,
>   Artesão R/W, Agitador R, Guerreiro E/R, Camponês W/R, Aliança Mercantil inteira),
>   defensores de elite semeados (hoje só o campo `elite` do 084), o editor de conteúdo
>   (capacidade/UI nova) e a governança de comunidade.
>
> **Falta para a implementação completa:** (a) rede autoritativa real (assess 076 = `needs-clarification`:
> NC-3 autorização do SWE + spike A1×B1 pendentes; Lightyear ausente do Cargo);
> (b) habilidades restantes da Fase 5 acima; (c) editor; (d) deploy/publicação
> (exclusivos do SWE; nenhum job de deploy no workflow) e federação forte **[NV]**;
> (e) R6/`taskstoissues` não executável (BF-007). **[NV]** restantes: resize em GUI
> real, HiDPI `target_scaling≠1`, custo de frame sem profiling, barra 3D de
> canalização (só texto/log provados em 074) e cena 3D composta nas capturas do 084.

> **Nota datada (2026-12-12T22:36Z) — histórica** (superada pela nota vigente de 2026-12-13T01:00Z). Ciclos 076–082, sessões
> `insurgencia - rede real` … `insurgencia - ciclo 082`. Fatos **[EV]** verificados
> ao vivo nesta sessão (`gh`/`git fetch`, 2026-12-12T22:36Z): ALVO `origin/dev=80ec211`,
> `origin/main=d88c654` (contém 076–082 via merges do SWE #116/#118/#120/#122/#124);
> **0 PRs abertos antes desta nota**; runs `deterministic-gates` recentes `success` nos heads mergeados;
> 80 specs / 108 assessments / 79 validations / 79 releases / 14 arquivos em docs/research/ (incl. índice) versionados
> (`git ls-tree` na árvore de `origin/dev`). A nota de 2026-11-24T12:15Z e as seções
> seguintes são **histórico**. "80/20" ordena a fila, nunca percentual de conclusão.
>
> **Quanto do caminho já foi percorrido** (sem percentual — governança proíbe):
> - **Camada 1 (ciclo 80/20 CE-1..CE-5):** com equivalentes presentes na stack Rust vigente
>   (ADR-004): contratos versionados, `sim` determinístico, servidor headless CLI,
>   manifesto+gate de compatibilidade e evidência auditável (PRs + CI verdes contínuos);
>   as provas originais CE-2/CE-5 (UDP/`make check`) eram da era Godot e não foram
>   reexecutadas nesta stack.
>   A Fatia GDScript original foi aposentada como registro histórico.
> - **Camada 2 (MVP GDD §16.4):** as mecânicas do MVP estão implementadas e testadas
>   no `sim` solo — Ilha Meio (sincronia+gás), Ilha Topo (3 alavancas), Ilha Inferior
>   (coleta), Artesão/Guerreiro (barricada/ataque/escudo) e vitória por Autogestão
>   (3 Nós + pulso) — mais HUD completa, bots locais determinísticos com patrulha
>   (077/080), penalidade de grupo ×2 (081) e guardas extras renderizados (082).
>   **Não está fechado** no sentido do GDD: faltam os critérios de rede aceitos em
>   duas partidas consecutivas (uma com cliente modificado) — na stack Rust não há
>   rede alguma (Lightyear só na ADR-004); os critérios 1514/1515 foram provados na
>   stack Godot aposentada (ciclo 017) e **não** reprovados em Rust.
> - **Camada 3 (pós-MVP/Fase 5):** começada pela penalidade de grupo (081). Restam as
>   habilidades restantes do elenco (Intelectual Q/R, Artesão R/W, Agitador E/R,
>   Guerreiro E/R, Camponês W/R, Aliança Mercantil inteira), o editor de conteúdo
>   (capacidade/UI nova) e a governança de comunidade.
>
> **Falta para a implementação completa:** (a) rede autoritativa real (assess 076 = `needs-clarification`:
> NC-3 autorização do SWE + spike A1×B1 pendentes; Lightyear ausente do Cargo);
> (b) habilidades restantes da Fase 5 acima; (c) editor; (d) deploy/publicação
> (exclusivos do SWE; nenhum job de deploy no workflow) e federação forte **[NV]**;
> (e) R6/`taskstoissues` não executável (BF-007). **[NV]** restantes: resize em GUI
> real, HiDPI `target_scaling≠1`, custo de frame sem profiling, barra 3D de
> canalização (só texto/log provados em 074).

> **Nota datada (2026-12-12) — histórica** (superada pela nota de 2026-12-14). Atualização de percurso no checkout principal
> (`feature/067-critico-ilha-meio`, HEAD `f3f8e5e`, `.specify/feature.json → specs/066-hud-hash`).
> - **Caminho percorrido desde o ciclo 057 ([EV])**: migração para Rust/Bevy consolidada em 6 crates
>   (`contratos`, `sim`, `metricas`, `exportacao`, `servidor`, `cliente`); núcleo determinístico `sim`
>   (30 Hz, SHA-256 canônico, coleta, barricada, ponte, propaganda, ataque forte, 3 alavancas da Ilha
>   Topo, sincronia/gás lacrimogêneo da Ilha Meio, crítico da Ilha Industrial); servidor CLI headless
>   (`insurgencia-servidor`); cliente Bevy low-poly com HUD/hash (`insurgencia-cliente --minimizado`);
>   **66 specs**, **65 validations**, **65 releases** (recontagem no commit `f3f8e5e`; o working tree sujo mostrava 66), **5/5 gates Python PASS**.
> - **Bloqueio imediato observado ([EV])**: `cargo test --locked --workspace` falhou em
>   `crates/sim/examples/demo_deterministica.rs` (`E0432`), e o working tree tem `M Cargo.lock` + 4
>   conflitos `AA` em `specs/067-critico-ilha-meio/`.
> - **O que falta nas 3 camadas**: (1) **Núcleo/Rede**: rede real (Lightyear 0.31 ausente do `Cargo.toml`),
>   lobby/matchmaking, 5v5 e carregamento real de Módulos externos; (2) **MVP (GDD §16.4)**: 18 critérios
>   de aceitação em duas partidas consecutivas com cliente modificado; (3) **Pós-MVP (Fase 5)**:
>   governança de comunidade, editor e funções restantes, além de deploy/publicação (SWE) e R6.
> - **[NV]**: CI remoto ao vivo, captura visual da HUD, deploy/publicação. Percentual numérico não é
>   declarado por regra de governança.

> **Nota datada (2026-11-24T12:15Z) — histórica** (superada pela nota vigente de 2026-12-12). Ciclo 057, worktree
> `feature/057-armadilha-improvisada` (base `661890f`), sessão
> `20261124T121311Z-armadilha-improvisada`. Fatos **[EV]** do baseline: ALVO `origin/dev=661890f`
> (`origin/main=2acf9e5`), FONTE `b1deab1` (fonte, não autoridade); fila 0.0: apenas PR #72
> `dev→main`, `gates`/`rust` success no head `661890f`, escalado ao SWE, **sem merge/deploy**;
> 55 specs no head; 146 testes; 5 gates locais PASS no head correto; decisão 057 **720/3125**;
> opção **BF-002b** (Armadilha Improvisada do Artesão — GDD §10.3:588-593) escolhida, com
> **reescalonamento de BF-014** (HUD `hash_estado`) de 1125 para 250/3125 (diagnóstico, sem efeito
> de jogo); **R6** N/A/bloqueado (BF-007; se invocada, PARE e escale ao SWE, nunca simular issue) e
> promoção `dev→main`/deploy **exclusivos do SWE**. **[NV]**: CI/deploy remoto. **[INF]**: as fases
> 80/20 e o horizonte GDD §16.6 abaixo seguem como plano; a nota de 2026-11-24T10:29Z e as seções
> seguintes são **histórico**. "80/20" ordena a fila, nunca percentual de conclusão.

> **Nota datada (2026-11-24T10:29Z) — histórica** (superada pela nota vigente de 2026-11-24T12:15Z).
> Ciclo 056, worktree
> `feature/056-servidor-validacao` (base `0bc2c25`), sessão `20261124T102734Z-servidor-validacao`.
> Fatos **[EV]** do baseline: ALVO `origin/dev=0bc2c25` (`origin/main=2acf9e5`), FONTE `b1deab1`
> (fonte, não autoridade); fila 0.0: apenas PR #72 `dev→main`, GREEN em `gates`/`rust`, escalado ao SWE,
> **sem merge/deploy**; 54 specs no head; 141 testes; 5 gates locais PASS; decisão 056 **1280/3125**;
> opção **BF-011** (paridade de whitelist/validação do servidor headless) escolhida; **R6**
> N/A/bloqueado (BF-007; se invocada, PARE e escale ao SWE, nunca simular issue) e promoção `dev→main`/
> deploy **exclusivos do SWE**. **[NV]**: CI/deploy remoto. **[INF]**: as fases 80/20 e o horizonte GDD
> §16.6 abaixo seguem como plano; a nota de 2026-11-23T22:00Z e as seções seguintes são **histórico**.
> "80/20" ordena a fila, nunca percentual de conclusão.

> **Nota datada (2026-11-23T22:00Z) — histórica** (superada pela nota vigente de 2026-11-24T10:29Z).
> Ciclo 055, worktree
> `feature/055-escudo-milicia`. Fatos **[EV]** do baseline: ALVO `origin/dev=3f3b01c`; FONTE
> `b1deab1` (fonte, não autoridade); 0 PRs abertos; 53 specs no head; 136 testes; 5 gates locais
> PASS; decisão 055 **960/3125**; opção **BF-002a** (Escudo de Milícia) escolhida; **R6** fora da
> sequência executável e promoção `dev→main`/deploy **exclusivos do SWE**. **[NV]**: CI/deploy
> remoto. **[INF]**: as fases 80/20 e o horizonte GDD §16.6 abaixo seguem como plano; a nota de
> 2026-11-20T01:48Z e as seções seguintes são **histórico**. "80/20" ordena a fila, nunca percentual
> de conclusão.
>
> **Nota datada (2026-11-20T01:48Z) — histórica** (superada pela nota vigente de
> 2026-11-23T22:00Z). Baseline: HEAD local `2af7537`; `origin` público, 12 PRs
> `MERGED`, 10 execuções CI `success`, proteção de `dev` com `gates`; 7 specs, 222 tarefas `[X]`,
> 5/5 gates PASS. **Nenhum código do ciclo 80/20 existe.** "80/20" ordena a fila; nunca percentual
> de conclusão. Evidências: `docs/PROGRESSO.md`, `.specify/memory/STATE.md`, `docs/research/`.

## 1. Princípios de sequenciamento

1. Gate determinístico local é verdade; saída de agente é informativa. Transição exige comando
   executado + saída colada + data/hora; PASS em baseline vazia não é cobertura.
2. Spec e plano do ciclo **já existem**; este roadmap só os ordena. `[x]` = revisão de requisitos,
   não implementação — não move fase. Cada fase fecha com evidência (fonte, comando, resultado,
   confiança, não verificado), nunca com "passou" sem comando no build atual.
3. Factory (`b1deab1`) é fonte, não autoridade; gate do alvo = `scripts/ci/`. Sem merge,
   auto-merge, force-push ou publicação — **[NV]**.

## 2. Fases do ciclo 80/20 (spec CE-1..CE-5 / plano Tasks 1–6)

| Fase | Entrega | Âncora | Marco verificável | Estado em 2026-11-20 |
|---|---|---|---|---|
| **F0 — Abertura** (ranking #1) | ADR de exceção de linguagem (GDScript) + resolução N3 (MIT/AGPL); decidir no SDD | `docs/governance/80-20-ranking-2026-11-19.md` #1 | `decision.md` com `go` (R1), 7 desvios endereçados; entregável documental | **concluída** — ciclos 001/002; ADRs 001/002 aprovadas |
| **F1 — Núcleo e contrato** | Estrutura canônica (`nucleo/`, `modulos/`, `manifesto.json`), `module.json` (11 campos, 10 obrigatórios), Módulo de exemplo | CE-1 / Task 1 | `OK_CAMINHOS`; 11/11 campos; 3/3 recusas de tipo; `git diff --stat -- nucleo/` vazio | **não iniciada** — 0/39 caminhos presentes |
| **F2 — Servidor e validação** | Servidor *headless*, *handshake* com valores padrão, validação autoritativa (sequência, `seq`, janela) | CE-2 / Tasks 2–3 | 2/2 `join_accept` em `127.0.0.1:7777` ≤ 2 s; 3/3 estados prontos recusados; 20/20 *snapshots* com 5 campos | **não iniciada** — 0 testes; Godot ausente do PATH nesta sessão |
| **F3 — Ilha Meio** | Sincronia de 2 placas em 5 s; único estado persistido `ilha_concluida`; gás 8/amostra (24 em 3 s) | CE-3 / Task 4 | 2/2 capturas em 4,9 s; 2/2 falhas em 5,3 s; 0 capturas por 1 jogador; 1 sinal por ilha | **não iniciada** — regra de produção 3/5 s permanece só no Módulo base |
| **F4 — Manifesto e gate local** | `manifesto.json` (6 campos), SHA-256 de 32 bytes, 4 códigos de recusa | CE-4 / Task 5 | `make check-compat`: 4/4 códigos exatos em 12 execuções; 0 aceitações indevidas | **não iniciada** — `Makefile` e `manifesto.json` ausentes |
| **F5 — Evidência e reavaliação** | `docs/progress/evidence.csv` (9 colunas), arquivo datado, `make check` | CE-5 / Task 6 | 5/5 critérios com ≥ 1 linha; 0 `PASS` com `unverified` não vazio; **reavaliar** Ilha Central/elenco/5v5 | **não iniciada** — `docs/progress/` não existe |

### 2A. Correções obrigatórias vindas da pesquisa de 2026-11-20

Fontes primárias em `docs/research/2026-11-20-godot-headless-oficial.md`. Não são novas decisões
normativas, mas ajustes de implementação a aplicar antes/durante F2–F5:

| P | Ajuste | Por quê |
|:--|:--|:--|
| P0 | Todo script executado por `--script` deve declarar `extends SceneTree` (ou `MainLoop`); se `main_server.gd` precisar ser `Node`, criar launcher | Doc CLI 4.7: "The script must inherit from `SceneTree` or `MainLoop`" |
| P0 | Distinguir `DisplayServer.get_name() == "headless"` (editor/testes) de `OS.has_feature("dedicated_server")` (PCK exportado) | A tag `dedicated_server` não aparece rodando pelo editor |
| P0 | Definir **envelope próprio** (magic + versão + tipo + tamanho + payload) e registrar o modo de compressão ENet no handshake | `SceneMultiplayer`: wire de alto nível é "implementation detail … may change without notice" |
| P1 | `Engine.physics_ticks_per_second = 30`, `physics_jitter_fix = 0`, acumulador para snapshots 30→20 Hz (padrão 2,1,2,1 ticks) | 30/20 não é divisor inteiro; jitter fix padrão 0,5 é desaconselhado em rede |
| P1 | `FileAccess.get_sha256()` sobre **bytes crus**; arquivos de Módulo em modo **Keep File** na exportação | JSON do Godot não é canonicalizador estrito; PCK pode alterar/remover arquivos |
| P1 | Usar `auth_timeout` (não `auth_timout`, typo do tutorial 4.7); incluir `--check-only` no gate local de sintaxe | Doc de classe vs tutorial |
| P2 | Fixar links de documentação em `/en/4.7/` (não `latest`/`4.x`); 4.8-beta já existe | `latest` é a branch master, instável |
| P2 | **Não abrir nova ADR**: ADR-001 permanece válida (Bevy é 0.20.1; netcode no Bevy é de terceiros) | `docs/research/2026-11-20-alternativas-netcode-oficial.md` |

**Portas SDD:** constituição → intake → research → define → shape → decide → specify → clarify →
plan → checklist → analyze → tasks → implement → converge → validate (R4) → release (R7). R3 ≤ 3
esclarecimentos, um por vez; R4 antes de R7; R7 exige SemVer + changelog com IDs FR/T/bug + rollback;
`converge.md` append-only.

## 3. Fila após o ciclo (candidatos 3–6 — só gatilhos)

| # | Candidato | Score | Gatilho | Status em 2026-11-20 |
|---:|---|---:|---|---|
| 3 | Godot 4.7.2 + suíte headless | 10,0 | artefato confirmado; F1–F2 escritos | versão **confirmada por fonte primária** (18/08/2026, commit `ed1daf0`); engine ausente do PATH nesta sessão; suíte ainda não existe |
| 4 | Gate CI remoto (GitHub Actions) | 16,0 | autorização remota + F5 evidenciado | **concluído** — 10/10 execuções `success` e check `gates` exigido em `dev` (verificado ao vivo) |
| 5 | Adaptador PostgreSQL + `sqlx` | 8,0 | runtime + medição de capacidade | validação local descartável concluída (ciclo 007); remoto/Coolify/IAMAdapter **[NV]** |
| 6 | OTLP/Collector/VM+Grafana | 4,5 | runtime e telemetria justificados | DEFER — sem runtime |

Nenhum item é "quase pronto" por si: telemetria, publicação e deploy seguem sem verificação ao vivo.

## 4. Horizonte do GDD §16.6 (fora do ciclo 80/20)

| Fase GDD | Semanas [HIPÓTESE] | Entrega | Marco |
|---|---|---|---|
| 0 — Fundação | 1–2 | Núcleo Godot dedicado; conexão direta; validação de inputs | 2 clientes conectam; nenhum estado pronto aceito |
| 1 — Ilha Topo | 3–4 | *Greyboxing*; 3 alavancas em ordem | sequência correta captura; errada não |
| 2 — Ilhas Meio e Inferior | 5–7 | janela de 5 s; ponto de coleta | 2 jogadores em 5 s capturam; coleta creditada |
| 3 — Funções | 8–9 | Artesão (Barricada) e Guerreiro (Ataque Forte) | custo/bloqueio e recarga respeitados |
| 4 — Fechamento do MVP | 10–12 | Ilha Central; vitória por Autogestão; Módulo externo | 3 ilhas + Artesão e Guerreiro vivos, 4 s de canalização → servidor declara vitória; sem Módulo não entra |
| 5 — Pós-MVP | além da 12 | governança, editor, funções restantes | fora da seção 16 (GDD item 19) |

**Escopo MVP (GDD §16.3/§16.4):** 2–4 jogadores, 3 ilhas + Ilha Central em *greyboxing*, sem
lobby/pareamento; vitória completa (6 ilhas, 20 s de Propaganda, 3 Nós), elenco e 5v5 pertencem a
este horizonte, não ao ciclo. Durações são hipóteses, não prazo.

**"100% do projeto" tem três camadas documentais, não um percentual:** (1) ciclo 80/20 = CE-1..CE-5,
28 subcritérios, 6 Tasks; (2) MVP = 18 critérios de aceitação do GDD §16.4, fechados quando todos
passarem em duas partidas consecutivas, uma com cliente modificado (GDD:1567); (3) pós-MVP = Fase 5
(governança, editor, funções restantes), fora da seção 16. Hoje: camada (1) planejada, não executada;
(2) e (3) não iniciadas. Detalhamento em `OBJETIVO.md` §§2A–2B.

## 5. [NV] — não verificado

- Publicação/release/deploy externo e qualquer estado de produção: **[NV]** — não autorizado.
- Postgres/Coolify remotos, IAMAdapter/IAMInterface e `pgmq`: **[NV]** — credenciais/instância fora do alvo.
- Comandos "a validar" da spec (Godot no PATH, suíte headless, `make check`, `make check-compat`):
  **[NV]** nesta sessão; a existência remota do Godot 4.7.2 está confirmada por fonte primária.
- Determinismo bit-a-bit do Núcleo GDScript, registro IANA da porta 7777 e federação em sentido
  forte: **[NV]** — ver `docs/research/`.
- Gates de produção da factory no alvo: não materializados; ausência não é RED.

## 6. Estado verificado — 2026-11-21T13:19Z (Blocos 0–4)

- Âncora: HEAD `3709c56` em `dev`, igual a `refs/heads/dev` remoto (`git ls-remote`, 13:19Z); `feature.json` → `specs/030-demo-deterministica-headless`. Factory fonte `b1deab1`, nada transplantado.
- Estoque real: 30 specs / 233 assessments / 30 validations / 30 releases / 0 bugs / 13 research; 5/5 gates SDD PASS às 13:18:27Z. Seção 5 acima conserva os **[NV]** históricos de 20/11.
- Remoto verificado ao vivo às 13:19:29Z: 0 PRs abertos; 5 runs `deterministic-gates` `success`; `dev` protegido com check obrigatório `gates` (sem approver, `enforce_admins=false`); `main` sem proteção. **Risco de confiança**: o job `rust` (`./verify.sh`) não é check obrigatório na proteção — endurecê-lo exige mutação remota e autorização explícita da SE, fora deste ciclo.
- **[NV]** remanescentes: `./verify.sh` completo; confirmação visual da SE; deploy e publicação; assinatura GPG.

### Atualização verificada — 2026-11-21T20:25Z

- O risco registrado na seção 6 ("job `rust` não obrigatório") foi **corrigido**: required checks de `dev` = `["gates","rust"]`, confirmado por `gh api` PUT + GET. `enforce_admins=false`, `reviews=null`, `restrictions=null` preservados.
- PR #36 mesclado em `dev` (`ce2d1f0`) com CI verde; 0 PRs abertos. Ciclo 032 registra o endurecimento como mudança de governança remota autorizada.
- `[NV]/DEFER`: confirmação visual da SE, deploy/publicação, assinatura GPG.

### Atualização verificada — 2026-11-22T18:34Z

- Âncora: HEAD `f9d87e0` em `dev`; `feature.json → specs/034-gate-manifesto-cli`; ciclo 035 em curso. A seção 6 (30 specs, `dev=3709c56`, "job `rust` não obrigatório") permanece como histórico de 21/11.
- Estoque real (auditoria 18:31–18:34Z): 34 specs / 237 assessments / 34 validations / 34 releases / 0 bugs / 13 research. Gates (18:32:17Z, observado pela orquestração via `gh`/`git`): `verify.sh` 41/41, SDD 34/0, DAG 314/17/0, task-id 0, converge 17/17, hub-docs 0 erros.
- Proteção de `dev` = `contexts=["gates","rust"]`, `strict=true`, `enforce_admins=false`: risco de confiança da seção 6 corrigido em 21/11. PR #40 `dev→main` `OPEN` na fila do SWE; **sem merge de `main`** (deploy é competência do SWE).
- **[NV]** remanescentes: estado remoto posterior, deploy/publicação, confirmação visual da SE, assinatura GPG.

### Atualização verificada — 2026-11-22T23:01Z (ciclo 037)

- Âncora: HEAD local `efb4d4b` (confirmado por `git rev-parse --short HEAD`); `feature.json → specs/037-estado-escalonamento-45`. Remoto **[NV]** nesta sessão (dados da orquestração 22:58–23:01Z): `dev=efb4d4b`, `main=c126b6e`, PR #44 mesclado em `dev`, PR #45 `dev→main` OPEN/green/CR sem blockers na fila SWE — sem merge/deploy; proteção de `dev` = `contexts=["gates","rust"]`, `strict=true`, `enforce_admins=false`; `main` desprotegido (observação anterior, **[NV]**).
- Estoque vigente (snapshot 22:58–23:01Z): 36 specs / 238 assessments / 36 validations / 36 releases / 0 bugs / 13 research; 34/237/34/34/0/13 de 18:34Z permanece como histórico. Verificação local read-only no worktree: specs versionadas 36 (37 diretórios com `037` não versionado), validations 36, releases 36, bugs 0, research 10 (13 na árvore canônica); contagem de 238 assessments não reproduzida localmente (**[NV]**).
- Gate: `./verify.sh` ALL STAGES OK, **41/41 testes** (observado pela orquestração, não reexecutado — **[NV]**). Deriva corrigida: a seção 6 e a nota de 18:34Z (34 specs, 34/34, `dev=3709c56`, "rust não obrigatório") ficam como histórico; o risco de confiança foi corrigido em 21/11.
- Ciclo 036: HUD com acento e fonte Noto OFL 1.1, blocker `BEVY_ASSET_ROOT` resolvido, evidência 11/11. Decisão de governança: divergência v4.6 vs constituição v1.0.0 registrada, sem adotar R6; nada importado da factory. **[NV]**: CI/merge posteriores, deploy, confirmação visual da SE, assinatura GPG; nenhum gate/build/formatter/commit/push/PR nesta nota.

### Correção de estoque — 2026-11-22T23:05Z

- O estoque de 23:01Z (36 specs / 238 assessments / 36 validations / 36 releases / 0 bugs / 13 research) é histórico; vigente é o verificado às 23:05:02Z no worktree a partir da árvore versionada de `origin/dev`: **37 specs / 65 assessments / 37 validations / 37 releases / 0 bugs / 10 research**.
- Comandos e saídas: `find specs -maxdepth 1 -type d -name '[0-9][0-9][0-9]-*' | wc -l` → 37; `find .specify/assessments -mindepth 1 -maxdepth 1 -type d | wc -l` → 65; `find .specify/validations -mindepth 1 -maxdepth 1 -type d | wc -l` → 37; `find .specify/releases -mindepth 1 -maxdepth 1 -type d | wc -l` → 37; `find docs/research -maxdepth 1 -type f -name '*.md' | wc -l` → 10; `find docs/research -type f -name '*.md' | wc -l` → 10.
- O checkout compartilhado apresenta 238 assessments / 13 research por incluir 173 diretórios untracked históricos (`ast-*`, `cor-*`, `doc-*`, `srv-*`, `ev-*`) e 3 notas untracked em `docs/research/2026-11-20-*`, preservados por decisão registrada — não versionados. O 36 de specs/validations/releases era o pré-037; agora são 37 cada.
- Âncora `efb4d4b`/`c126b6e`, PR #45 escalado, 41/41 testes e R6/divergência de governança inalterados. Correção append-only; nenhum gate/build/formatter/commit/push/PR executado; 0 linhas removidas.

### Atualização verificada — 2026-11-23T01:31Z (ciclo 038 — constituição v1.2.2)

- **Âncora**: `git rev-parse --short HEAD` = `e010363`, branch local `038-estado-pos-v122`; `git ls-remote --heads origin dev main` → `dev=e0103635`, `main=8b0b044a`. `gh pr view 48` → `dev→main` **OPEN/MERGEABLE**, `gates` e `rust` `SUCCESS` (green), na fila do SWE — **sem merge de `main`/deploy** (deploy é competência do SWE). Constituição v1.2.2 (`.specify/memory/constitution.md:84`: Version 1.2.2, Ratified 2026-11-19, Last Amended 2026-11-23). PRs #47 (00:58:13Z), #49 (01:07:04Z), #50 (01:14:07Z) mesclados em 23/11. Notas 18:34Z/23:01Z/23:05Z acima (`f9d87e0`, `efb4d4b`/`c126b6e`, PR #40/#45) permanecem como histórico; as fases e a fila 80/20 não mudam.
- **Estoque versionado (árvore de `origin/dev`, verificado neste worktree às 01:31Z)**: **37 specs / 65 assessments / 37 validations / 37 releases / 0 bugs / 10 research**. Comandos/saídas: `find specs -maxdepth 1 -type d -name '[0-9][0-9][0-9]-*' | wc -l` → 38 no disco (37 versionados + `038-estado-pos-v122` untracked); `git ls-files 'specs/*/spec.md'` → 37; `find .specify/assessments -mindepth 1 -maxdepth 1 -type d | wc -l` → 65; `find .specify/validations -mindepth 1 -maxdepth 1 -type d | wc -l` → 37; `find .specify/releases -mindepth 1 -maxdepth 1 -type d | wc -l` → 37; bugs 0; `find docs/research -maxdepth 1 -type f -name '*.md' | wc -l` → 10 (e `-type f` recursivo → 10). O 238/13 do checkout compartilhado (173 diretórios untracked históricos + 3 notas `2026-11-20-*`) fica como histórico; neste worktree a árvore versionada dá 65/10.
- **Checks**: `./verify.sh` ALL STAGES OK, **41/41 testes**; 5 gates Python PASS — observados pela orquestração, **não reexecutados nesta correção [NV]**; `python3 -m pytest -q` → exit 5 = N/A, não RED. A proteção de `dev` = `contexts=["gates","rust"]`, `strict=true`, `enforce_admins=false` (21/11) permanece; `main` desprotegido (observação anterior, **[NV]**).
- **Dívidas/sequenciamento**: deploy/publicação inexistente no workflow (`.github/workflows/ci-gates.yml` só `gates`+`rust`) — fora da sequência executável; **R6** ratificada em v1.2.0 mas **fora da sequência executável** até `resolve-tasks.sh` e o adaptador de issues existirem (`constitution.md:50`) — se um ciclo a invocar, **PARE e escale ao SWE**; nunca simular issue. `AGENTS.md` ainda diz "34 automated tests"/"29 numbered NNN-slug dirs" no corpo — corrigido por nota datada no fim, sem apagar histórico. Factory `b1deab1` é fonte, não autoridade; nada importado.
- **[NV] nesta sessão**: reexecução local dos gates, CI/merge posteriores, disparo de deploy, confirmação visual da SE, assinatura GPG. Nenhum gate/build/formatter/commit/push/PR executado; correção append-only, 0 linhas removidas.
