# STATE.md — Insurgência

## Consolidação documental pós-ciclo 127 (2026-12-22T02:22Z)

- **Fase / Âncora**: pós-ciclo 127 (`origin/dev = fd02ef1`, `origin/main = 75dc786`; `main` ancestral de `dev`, `dev` 7 commits à frente); **121** specs versionadas (**100** com `converge.md`), **152** assessments, **122** slugs de validation, **120** `release.md` versionados (**0** tags/releases no GitHub), **7** crates, **37** ações, **419** testes (`418` no gate + `1` `#[ignore]`).
- **Decisões**: atualização datada append-top de `ROADMAP.md` e `OBJETIVO.md` registrando os avanços dos ciclos 103–127 (`insurgencia-rede`, `--servidor`, aceite formal de duas partidas `#[ignore]`, captura interna `--captura`, LAN virtualizada `netns+veth`) e documentando com transparência (Princípio VI) os bugs de integração cliente↔rede e as divergências semânticas remanescentes frente ao GDD §16.4.
- **Bloqueios**: (1) promoção `dev → main` (PR #274) e release/deploy são Tier 4 (exclusivos do SWE); (2) R6 (`taskstoissues`) permanece fora da sequência executável (BF-007); (3) partida binária `servidor_rede` + `insurgencia-cliente --servidor` requer `semear()` em ambos os lados e remoção de `PEER_ID = 1` hardcoded.
- **Próximo passo**: corrigir `semear()` + `PEER_ID` dinâmico no cliente conectado / `EspectadorCompartilhado` e a colisão da barra de 15 slots em `1280×720` antes de validar 2 janelas gráficas humanas e LAN física em 2 máquinas.

## Aplicação do assess 186 — convenções de desenvolvimento agêntico (2026-12-19)

- **Sessão**: `ses_d73a9e51dffdaKi02O4HOSrtRL` · branch `docs/convencoes-desenvolvimento-agentico` · base `origin/dev = 7020f7e`.
- **Delta verificável**: `docs/governance/convencoes-desenvolvimento-agentico.md` (8 convenções adotadas, 4 `DEFER` com gatilho) + ponteiro em `AGENTS.md`.
- **Origem**: `.specify/assessments/praticas-agenticas-video/decision.md` (`go` condicional, PR #186).
- **Prova**: 6 gates Python exit 0 no head; CI remoto `[NV]` até observado ao vivo.

## Assess rede-real — spike A1 e decisão condicional (2026-12-18) — sessão `Insurgência - assess rede-real (spike loopback)`

- **Sessão**: `ses_d75ea34a2ffeXfIXpxBGIlW2hV` (a mesma do bloco 099 abaixo: unidades distintas na mesma sessão).
- **Autorização do SWE**: só loopback; spike A1×B1 antes da via; ADR de transporte só com evidência.
- **Evidência [EV]**: `tools/spike-rede` (crate standalone): B1 com 64 snapshots UDP; A1 com servidor Lightyear + 2 clientes em loopback trocando `Mundo::new().hash_estado()` (`4a791a69…`), ambos `confere=true` (64 bytes/cliente; servidor com 2 mensagens/128 bytes); build incremental ~2 min; `cargo check` sem warnings e clippy pedantic limpo (saídas da sessão, não versionadas).
- **Decisão**: `decision.md` convertido para `go` condicional (loopback, CL-7, ADR-004 mantida) e `concept.md` com `Recommended option: A` (reavaliação datada).
- **ACR**: #171 APPROVE (1 médio corrigido); #172 BLOCK na rodada 1 (1 alto, 1 médio, baixos) → APPROVE na rodada 2 após correções. (Registro da sessão: os PRs não têm reviews públicas; os commits `d28c29c`/`225cce8` corroboram as correções, as contagens de severidade são `[NV]`.)
- **Merges**: #171 (`5c4c7d9`) e #172 (`8a451e2`) em `dev`; promoção #169 escalada ao SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 099 — Aliança Mercantil W: Rotas Comerciais (2026-12-18) — sessão `Insurgência - ciclo 099 rotas comerciais`

- **Sessão**: `ses_d75ea34a2ffeXfIXpxBGIlW2hV`. Branch `feature/099-rotas-comerciais`, worktree `ciclo-099`, base `origin/dev = 43c6302`.
- **DoD (Anexo F)**: ação `rotas_comerciais` com consumidor jogador da Aliança; prova = 14 testes + gate; backlog fechado = Aliança W (Fase 5).
- **Decisão 80/20**: IMPLEMENTAÇÃO (Rotas 60, Boicote 32, Oficina 12 no placar registrado no decision do 097). Ciclo anterior: 098 GOVERNANÇA (CI); este é IMPLEMENTAÇÃO.
- **Implementação**: token `rotas_comerciais` (32ª ação; 25 com destino), destino ≤12 m, 35 Fôlego + recarga 750t no início, canalização de 60 ticks cancelável por dano/movimento, `Rota` (segmento origem→destino, 600 ticks), 10 de Ouro por travessia aliada (máx. 8), hash canônico; servidor herda a whitelist; cliente sem tecla/HUD (declarado).
- **ACR independente**: rodada 1 APPROVE (2 médios e 9 baixos; médios corrigidos), rodada 2 APPROVE sem regressões; par autor→revisor mesmo modelo com contexto independente.
- **Prova ([EV])**: `./verify.sh` ALL STAGES OK (343/343 testes); 6 gates Python PASS; PR #167 CI 4/4 verde em `23e63fd`, merge `6f9d712`.
- **R4/R7**: `validate.md` aprovado; `release.md` MINOR local; `converge.md` 1 entrada + baseline.
- **Merge/topologia**: #167 em `dev`; reconciliação #168 (`20a1ec8`) restaurou `main` como ancestral de `dev`; promoção #169 `dev → main` aberta com CI 8/8 verde e escalada ao SWE (nunca mesclada pelo agente). Promoção/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 098 — Repaginação path-aware do CI/CD (2026-12-18) — sessão `Insurgência - ciclo 098 repaginação CI`

- **Sessão**: `ses_d772d7da2ffezFlaAYgoJ7C3EK`. Branch `feature/098-ci-repaginacao`, worktree `ciclo-098`, base `origin/dev = c0339c6`.
- **DoD (Anexo F)**: workflow path-aware com agregador único preservando `gates`/`rust`; consumidor = todo PR; prova = canários; backlog fechado = repaginação CI/CD (INBOX obrigatório do SWE de 2026-12-08).
- **Decisão 80/20**: GOVERNANÇA (1 a cada 5; último foi IMPLEMENTAÇÃO no 097). Baseline medida: p50 5,1 min/PR (40 runs verdes).
- **Implementação**: job `changes` + `scripts/ci/classificar_dominios.py` (self-test 18 casos; shared⇒full, desconhecido⇒full), `rust-gate` condicional, `rust` agregador `if: always()` com o nome protegido, cache de cargo por pool de confiança (save só em push, sem `target/`), `schedule` nightly.
- **Prova ([EV])**: self-test 18 PASS; fixtures docs-only=false/shared=true/desconhecido=true; YAML parseado (jobs e condições); (gate completo: preencher).
- **R4/R7**: `validate.md` aprovado com ressalvas (canários docs-only e vermelho plantado pós-merge, T009); `release.md` MINOR local.
- **Merge**: PR para `dev` com a tríade; após o merge, canários e PR `dev → main` escalado ao SWE. Promoção/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 095 — Módulos externos em runtime (2026-12-18) — sessão `Insurgência - ciclo 095 Módulos em runtime (herança)`

- **Sessão**: `ses_d772d7da2ffezFlaAYgoJ7C3EK`. Branch `feature/095-modulo-runtime`, worktree `ciclo-095`; unidade herdada de `20261218T020000Z-heranca-095` (heartbeat expirado > 60 min, sem processo dono revalidado). Base `origin/dev = 2078c60` (094) mesclada com `origin/dev = 7cff146` (096).
- **Implementação**: contrato tipado `ModuloExterno`/`validar_modulo`/`conferir_modulo` (`rules` restrito a nome de arquivo), `sim::carregar_modulo` (I/O por closure, ordem de recusa da spec 011), `ErroModulo` + código literal estável, servidor `--ticks N [--modulo DIR]` com contenção canônica do diretório.
- **ACR independente**: 0 blockers; 1 major (path traversal em `rules`) e 9 minors (F1–F10) tratados antes do PR.
- **Prova ([EV])**: `./verify.sh` ALL STAGES OK (320/320 testes); 5/5 gates Python PASS.
- **R4/R7**: `validate.md` aprovado com ressalvas; `release.md` MINOR local; `converge.md` 1 entrada + baseline.
- **Merge**: PR para `dev` com a tríade; após o merge, reconciliação `main→dev` e PR de promoção `dev → main` (escalonamento ao SWE). Promoção/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 094 — Intelectual R: Plano Mestre (2026-12-17) — sessão `insurgencia - ciclo 094 plano mestre`

- **Sessão**: `20261217T233823Z-ciclo-094-plano-mestre`. Branch `feature/094-plano-mestre`, base `origin/dev = 1b1b3b0` (093; promoção #148 mergeada pelo SWE). Abertura `[EV]`: 0 PRs abertos; ledger sem unidade ativa; checkout compartilhado sujo de terceiros preservado intocável.
- **Diagnóstico 80/20**: Plano Mestre do GDD §10.2 (288 no placar: canalização e estado por Nó existentes; confiança 2 por revelação sem névoa e debuff por ilha sem associação PNJ↔ilha). Anti-loop: ciclo anterior IMPLEMENTAÇÃO (093); este também. Filtrados: Intelectual W (sem visão), Artesão W e Aliança Mercantil (sem Ouro), rede real (`needs-clarification`).
- **Implementação ([EV])**: `sim` — token `plano_mestre` (28), destino no Nó ≤25 m, 40 de Fôlego em duas metades, recarga 2700t, nível 6, silêncio bloqueia; canalização de 90 ticks com cancelamentos (sem devolver a metade); completion satura `enfraquecimento` em 3 e reduz o dano de PNJ em 10% por acúmulo (maior entre Nós). Cliente — `Digit5`, 15º slot, `TOTAL_SLOTS_HUD` como fonte única de contagem (fecha a classe de deriva apontada nas ACRs anteriores), fileira 48/4/792 compacta e 76/8/1268 normal, fonte 11px, rótulo do feed. Servidor diff zero (28 ações / 21 com destino).
- **Prova ([EV])**: 5 testes novos no `sim` + suíte 218; lib 39; servidor 20; `./verify.sh` ALL STAGES OK (**305 testes**); 5/5 gates Python PASS (baseline de converge +1); capturas headless 14→15 slots. Nenhuma janela aberta no display do operador.
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (MINOR local); `converge.md` 1 entrada + baseline +1.
- **Merge**: PR para `dev` com tríade completa; após o merge, promoção `dev → main` e escalonamento ao SWE. Promoção/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 093 — Camponês R: A Revolta (2026-12-17) — sessão `insurgencia - ciclo 093 a revolta`

- **Sessão**: `20261217T220232Z-ciclo-093-revolta`. Branch `feature/093-a-revolta`, base `origin/dev = 76da230` (092; promoção #146 mergeada pelo SWE). Abertura `[EV]`: 0 PRs abertos; ledger sem unidade ativa; checkout compartilhado sujo de terceiros preservado intocável.
- **Diagnóstico 80/20**: A Revolta do GDD §10.5 (324 no placar: equipe, cadência de PNJ e rota única de dano existentes). Anti-loop: ciclo anterior IMPLEMENTAÇÃO (092); este também. Filtrados: Plano Mestre (revelar sem névoa; debuff por ilha sem associação), Intelectual W/Artesão W (visão/Ouro inexistentes). R6 não executável (BF-007). Rede real segue bloqueada (`rede-real` `needs-clarification`).
- **Implementação ([EV])**: `sim` — token `a_revolta` (27), sem destino (7ª exceção), 45 Fôlego + 20 Suprimentos, recarga 3300t, nível 6, silêncio bloqueia; `Paramilitar` (3 por cast, 200 PV, equipe do dono, 12 s) que ataca o inimigo mais próximo a ≤2 m na cadência de PNJ; hash cobre recarga e paramilitares. Cliente — tecla `Digit4`, 14º slot `4 Revolta`, fileira recalibrada (compacto 52/4/796 → 620,9px ≤ 640; normal 1184), fonte compacta 12px, rótulo do feed. Servidor diff zero (27 ações / 20 com destino).
- **Prova ([EV])**: 4 testes novos no `sim` + suíte 213; lib 39; servidor 20; `./verify.sh` ALL STAGES OK (**300 testes**); 5/5 gates Python PASS (baseline de converge +1); capturas headless sem janela 1280×720 (13→14 slots; `4 Revolta 3220t` e evento no feed). Nenhuma janela aberta no display do operador.
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (MINOR local); `converge.md` 1 entrada + baseline +1.
- **Merge**: PR para `dev` com tríade completa; após o merge, promoção `dev → main` e escalonamento ao SWE. Promoção/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 092 — Intelectual Q: Discurso Inspirador (2026-12-17) — sessão `insurgencia - ciclo 092 discurso`

- **Sessão**: `20261217T000000Z-ciclo-092-discurso`. Branch `feature/092-discurso-inspirador`, base `origin/dev = 3487783` (091; promoção #144 mergeada pelo SWE, `main=10c11d0`). Abertura `[EV]`: 0 PRs abertos; ledger sem unidade ativa; checkout compartilhado sujo de terceiros preservado intocável.
- **Diagnóstico 80/20**: Discurso Inspirador do GDD §10.2 (432 no placar: buff de movimento reusa `mover` do 088/091; Súditos e equipes existem). Anti-loop: ciclo anterior foi CORREÇÃO (091); este é IMPLEMENTAÇÃO. Filtrados: Oficina/Mercantil (sem Ouro), Propaganda W (sem visão), elites (sem semeadura), rede real (`needs-clarification`). R6 não executável (BF-007).
- **Implementação ([EV])**: `sim` — token `discurso_inspirador` (26), sem destino (6ª exceção), custo 25, recarga 240t, nível 1, silêncio bloqueia; `moral_ticks` de 120 atribuído ao conjurador, aliados da mesma equipe e Súditos a ≤8 m; `mover` ×1,2 sob moral; Súdito com moral avança propaganda +1/tick; hash cobre recarga e morais. Cliente — tecla `Digit3`, 13º slot `3 Discurso`, fileira recalibrada (compacto 56/4/792 → 617,8px ≤ 640; normal 1100), fonte compacta 13px, rótulo do feed. Servidor diff zero (26 ações / 20 com destino).
- **Prova ([EV])**: 5 testes novos no `sim` + suíte 209; lib 39; servidor 20; `./verify.sh` ALL STAGES OK (**296 testes**); 5/5 gates Python PASS (baseline de converge +1); capturas headless sem janela 1280×720 (12→13 slots; 1ª barra 140→98) e 640×480 (cabe). Nenhuma janela aberta no display do operador.
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (MINOR local); `converge.md` 1 entrada + baseline +1.
- **Merge**: PR para `dev` com tríade completa; após o merge, promoção `dev → main` e escalonamento ao SWE. Promoção/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Correção 091 — fileira de slots em janelas estreitas (2026-12-16) — sessão `insurgencia - fileira estreita`

- **Sessão**: `20261216T172000Z-ciclo-091-fileira`. Branch `fix/091-fileira-estreita`, base `origin/dev = 5a07a9a` (090 + mídia). Rota §4: fix direto (sem assess/spec nova; classe CORREÇÃO) de um defeito medido nas evidências 088–090.
- **Diagnóstico 80/20**: as habilidades restantes do GDD só mapeiam com adaptações fortes (Ouro, visão, velocidade de ataque, seguidores com equipe inexistentes); o melhor 80/20 elegível é o corte horizontal da fileira, um defeito medido repetido nas capturas.
- **Implementação ([EV])**: `dimensoes_fileira_slots` na lib (compacto: slot 60/gap 4 → 780px de layout ≈ 608px físicos; normal inalterado 76/8/1016); `geometria_vertical_janela` passa a usá-la; `responsivo_escala` aplica largura dos slots (`SlotLargura`) e gap da fileira continuamente.
- **Prova ([EV])**: lib 39 testes (novo `fileira_de_slots_cabe_na_janela_minima`); `./verify.sh` ALL STAGES OK (291 testes); captura headless 640×480 medida por pixel: rótulos 39–639 (corta) → 23–613 (cabe; par comparável com tick fixo). Nenhuma janela aberta no display do operador.
- **Governança**: R6 não executável (BF-007); promoção `dev → main` e deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 090 — Guerreiro R: Linha de Defesa (2026-12-16) — sessão `insurgencia - ciclo 090 linha de defesa`

- **Sessão**: `20261216T150931Z-ciclo-090-linha-defesa`. Branch `feature/090-linha-defesa`, base `origin/dev = 19fe212` (089; promoção #139 mergeada pelo SWE, `main=8bc460b` contém `dev`). Abertura `[EV]`: 0 PRs abertos; ledger sem unidade ativa; checkout compartilhado sujo de terceiros preservado intocável.
- **Diagnóstico 80/20**: Linha de Defesa do GDD §10.6 (324 no placar: molde `Barreira`, rota única de dano e geometria de segmento do 087 já existentes). Anti-loop: ciclo anterior IMPLEMENTAÇÃO (089); este também. Filtrados: Plano Mestre (revelar sem névoa; debuff por ilha sem associação PNJ↔ilha), A Revolta (seguidores), Discurso (sem velocidade de ataque). R6 não executável (BF-007). Rede real segue bloqueada (`rede-real` `needs-clarification`).
- **Implementação ([EV])**: `sim` — token `linha_defesa` (25), destino ≤8 m, 45 Fôlego + 15 Materiais, recarga 3150t, nível 6, silêncio bloqueia; `LinhaDefesa` com duração de 240 ticks, `mover` cruzando recusa `CaminhoBloqueado` (`segmentos_se_cruzam`), resistência de 20% na rota de dano (equipe + lado protegido −1 + raio 8 m), hash. Cliente — tecla `Digit2`, 12º slot `2 Linha`, fileira 1016px, marcador fino da linha no mundo (fora do alvo de UI), rótulo do feed. Servidor diff zero (25 ações / 20 com destino).
- **Prova ([EV])**: 4 testes novos no `sim` + suíte 204; lib 38; servidor 20; `./verify.sh` ALL STAGES OK (290 testes); 5/5 gates Python PASS (baseline de converge +1); capturas headless sem janela antes/depois (11→12 grupos verdes medidos por pixel). Nenhuma janela aberta no display do operador.
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (MINOR local); `converge.md` 1 entrada + baseline +1.
- **Merge**: PR para `dev` com tríade completa; após o merge, atualizar a promoção `dev → main` e escalonar. Promoção/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 089 — Artesão R: Sabotagem Estrutural (2026-12-16) — sessão `insurgencia - ciclo 089 sabotagem`

- **Sessão**: `20261216T132109Z-ciclo-089-sabotagem`. Branch `feature/089-sabotagem-estrutural`, base `origin/dev = f62a854` (088 mergeado; promoção #137 aberta, verde, escalada ao SWE). Abertura `[EV]`: 0 PRs para `dev`; ledger sem unidade ativa; checkout compartilhado sujo de terceiros preservado intocável.
- **Diagnóstico 80/20**: Sabotagem Estrutural do GDD §10.3 (432 no placar: molde de canalização + `NoControle.inativo_ticks` já existentes). Anti-loop: ciclo anterior foi IMPLEMENTAÇÃO (088); este também. Filtrados: Plano Mestre (revelar sem névoa; debuff por ilha sem associação PNJ↔ilha), Linha de Defesa (geometria+aura a inventar), A Revolta (ciclo de vida de seguidores), Discurso (sem velocidade de ataque). R6 não executável (BF-007). Rede real segue bloqueada (assess `rede-real` `needs-clarification`).
- **Implementação ([EV])**: `sim` — token `sabotagem_estrutural` (24), destino no Nó a ≤5 m, 45 Fôlego + 30 Materiais (só no completion), recarga 3000t, nível 6, silêncio bloqueia; canalização de 120 ticks com cancelamento por mover/dano/silêncio/alvo convertido/morte/alcance; completion aplica dano §6.2 (helper `dano_direto_ao_no` compartilhado com `atacar_no`), inoperância de 8 s e sinal. Cliente — tecla `Digit1`, 11º slot `1 Sabot.` com canalização no rótulo (`rotulo_canalizacao_sabotagem` na lib), fileira 924px, rótulo do feed. Servidor diff zero (24 ações / 19 com destino).
- **Prova ([EV])**: 4 testes novos no `sim` + suíte 200; lib 38; servidor 20; `./verify.sh` ALL STAGES OK (286 testes); 5/5 gates Python PASS (baseline de converge +1); capturas headless sem janela antes/depois (10→11 grupos verdes medidos por pixel). Nenhuma janela aberta no display do operador.
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (MINOR local); `converge.md` 1 entrada + baseline +1.
- **Merge**: PR para `dev` com tríade completa; após o merge, comentário de atualização no PR `dev→main` #137 e escalonamento ao SWE. Promoção/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 088 — Camponês W: Ferramentas Agrícolas (2026-12-16) — sessão `insurgencia - ciclo 088 ferramentas`

- **Sessão**: `20261216T104622Z-ciclo-088-ferramentas`. Branch `feature/088-ferramentas-agricolas`, base `origin/dev = 198ee8d` (087 + consolidação; promoção #135 mergeada pelo SWE às 10:48Z). Abertura `[EV]`: 0 PRs para `dev`; ledger sem unidade ativa; checkout compartilhado sujo de terceiros preservado intocável.
- **Diagnóstico 80/20**: Camponês W do GDD §10.5 (324 no placar: lentidão do 087 + cadência de PNJ + proximidade a ponto de coleta do 069 já existentes). Anti-loop: ciclo anterior foi GOVERNANÇA/docs → este é IMPLEMENTAÇÃO. Filtrados por sistema inexistente: Oficina de Campo e Aliança Mercantil (sem Ouro), Propaganda do Intelectual (sem visão), elites de fábrica (GDD sem semântica de semeadura). R6 não executável (BF-007). Rede real segue bloqueada (assess `rede-real` `needs-clarification`).
- **Implementação ([EV])**: `sim` — token `ferramentas_agricolas` (23), custo 10/nível 2/recarga 90t/sem destino (5ª exceção)/não bloqueada por silêncio; `PosturaAgricola` alternando, sinal sufixado; Enxada = lentidão 60t em jogador (`atacar_forte`) e PNJ (`atacar_pnj`), cadência de PNJ lenta em 4/5 ticks por salto `(tick+id)%5`; Familiaridade no Delta (≤15 m de Ponto de Coleta): `mover` ×1,25 e fator 0,865 sob lentidão; hash cobre postura/recarga/lentidão de PNJ. Cliente — tecla `O` (única letra livre), 10º slot com postura dinâmica (`nome_postura_agricola` na lib), fileira 848px, rótulo do feed. Servidor diff zero (contagens 23/18).
- **Prova ([EV])**: 6 testes novos no `sim` + suíte 196; lib 37; servidor 20; `./verify.sh` ALL STAGES OK (281 testes); 5/5 gates Python PASS (baseline de converge +1); capturas headless sem janela antes/depois (9→10 grupos verdes medidos por pixel) e 640×480 documentando corte da fileira (limitação medida). Nenhuma janela aberta no display do operador.
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (MINOR local); `converge.md` 2 entradas + baseline +1.
- **ACR**: 1 blocker de governança (baseline) + 2 médios + lows; baseline atualizado, captura produzida, overflow a 640px documentado, lows corrigidos.
- **Merge**: PR para `dev` com tríade completa (CI verde no head exato + roteiro evidenciado + ACR); após o merge, atualização do PR `dev→main` e escalonamento ao SWE. Promoção/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Estado pós-087 — consolidação documental (2026-12-16) — sessão `insurgencia - estado pós-087`

- **Sessão**: `20261216T042407Z-estado-pos-087`. Branch `docs/estado-pos-087`, base `origin/dev = a108c44` (merge #133 do ciclo 087). Abertura `[EV]` (2026-12-16T04:24Z): 0 PRs abertos; proteção de `dev` = `[gates, rust]` strict; stash vazio; ledger sem heartbeat <60 min (ciclo-087 revalidado mergeado); checkout compartilhado sujo de terceiros preservado intocado.
- **Delta**: `AGENTS.md`/`ROADMAP.md`/`OBJETIVO.md` atualizados ao estado pós-087 diretamente na árvore (22 ações, CI verde nos heads `a108c44`/`af18128`, `main` não ancestral de `dev`, 0 tags/releases) + roteiro/evidência em `.specify/validations/estado-pos-087/`. Nenhuma regra nova de produto — só estado verificado.
- **Prova ([EV])**: 5/5 gates Python PASS; `./verify.sh` → `ALL STAGES OK` (274 testes). ACR independente e CI do PR: **[NV]** até observação ao vivo.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 087 — Guerreiro E: Carga de Piquete (2026-12-14) — sessão `insurgencia - ciclo 087 carga-piquete`

- **Sessão**: `20261214T032651Z-ciclo-087-carga-piquete`. Branch `feature/087-carga-piquete`, base `origin/dev = d96d17d`. Abertura `[EV]` (2026-12-14T03:26Z): 0 PRs abertos (promoção #132 já mergeada pelo SWE; `main=af18128` contém o 086); ledger sem unidade ativa; checkout compartilhado sujo de terceiros preservado intocável (branch `feature/067` `f3f8e5e` segue `preserved-unmerged`, superada pelo 067 mergeado).
- **Diagnóstico 80/20**: Guerreiro E do GDD §10.6 (432 no placar declarado do assess; Sabotagem 216, Linha de Defesa 162, Revolta/Discurso 144, Escambo 48). Anti-loop do Anexo F: ciclo anterior (086) foi IMPLEMENTAÇÃO mergeada em `dev` (#131) e promovida (#132); este é IMPLEMENTAÇÃO. Demais fatias exigem Ouro/itens, visão, posturas ou ciclo de vida de PNJs. R6 não executável (BF-007). Rede real segue bloqueada em assess (`rede-real` `needs-clarification`, NC-3 do SWE).
- **Implementação ([EV])**: `sim` — token `carga_piquete` (22), custo 25/alcance 6m/recarga 360t/nível 3/silêncio bloqueia; deslocamento ao destino, empurrão de 2 m a jogadores ≤1,5 m do segmento, `lentidao_ticks=60` com `mover` ×0,85, sinal no feed; hash cobre recarga/lentidão. Cliente — tecla `X` (direção pressionada normalizada via helper puro), 9º slot (fileira 764px; âncoras de geometria recalculadas em 1280×540), sistema fora da tupla `chain()`. Servidor diff zero (contagens 22/18).
- **Prova ([EV])**: 5 testes novos no `sim` + suíte 190; lib 36; servidor 20; `./verify.sh` ALL STAGES OK (274 testes); 5/5 gates Python PASS; capturas headless sem janela antes/depois (`X Carga 160t` + evento no feed no depois; cena 3D não composta). Nenhuma janela aberta no display do operador neste ciclo.
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (MINOR local); `converge.md` 1ª entrada + baseline +1.
- **Merge**: PR para `dev` com tríade completa (CI verde no head exato + roteiro evidenciado + ACR); nova promoção `dev→main` aberta pós-merge e escalada ao SWE. Promoção/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 086 — Agitador R: Greve Geral (2026-12-13) — sessão `insurgencia - ciclo 086`

- **Sessão**: `20261213T011543Z-ciclo-086`. Branch `feature/086-greve-geral`, base `origin/dev = 4478bf7`. Abertura `[EV]` (2026-12-13T01:15Z): PR #130 (`dev→main`, ciclo 085 docs) OPEN/CLEAN na fila do SWE, drenado sem merge por agente; ledger sem unidade ativa; checkout compartilhado sujo de terceiros preservado intocável.
- **Diagnóstico 80/20**: Agitador R do GDD §10.4 (576) — última peça do kit do Agitador; anti-loop do Anexo F exigia IMPLEMENTAÇÃO após o ciclo-docs 085. Demais habilidades do elenco exigem Ouro/itens, visão, attack speed ou posturas/movimento (sistemas inexistentes). R6 não executável (BF-007).
- **Implementação ([EV])**: `sim` — token `greve_geral` (21), custo 45/alcance 25m/recarga 3600t/nível 6/silêncio bloqueia; `inoperante_ticks=180` em PNJs/armadilhas (efeito global declarado, sem `ilha_id`; Central intocada por construção) congelando cadência/arme/duração/gatilho; `revelado_ticks=240` + sinal no feed; hash nos três registros. Cliente — tecla `U`, 8º slot (fileira 680px), sistema fora da tupla `chain()` (aridade Bevy), rótulo do feed e minimapa com helper puro (invisível não revelado some). Servidor diff zero (21/17).
- **Prova ([EV])**: 6 testes novos no `sim` (freeze dos dois subsistemas com retomada) + lib 35; capturas headless sem janela antes/depois (`U Greve 3277t` no depois; texto do feed não aparece nos frames — rótulo provado por teste unitário). Nenhuma janela aberta no display do operador neste ciclo.
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (MINOR local); `converge.md` 1ª entrada + baseline +1.
- **Merge**: PR para `dev` com tríade completa (CI verde no head exato + roteiro evidenciado + ACR); a promoção #130 aberta passa a seguir o novo head de `dev`. Promoção `dev→main`/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 084 — Agitador E: Espalhar Rumores (2026-12-13) — sessão `insurgencia - ciclo 084`

- **Sessão**: `20261212T230111Z-ciclo-084`. Branch `feature/084-espalhar-rumores`, base `origin/dev = c450406`. Abertura `[EV]` (2026-12-12T23:01Z): PR #126 (`dev→main`, ciclo 083 docs) OPEN/CLEAN na fila do SWE, drenado sem merge por agente; ledger sem unidade ativa; checkout compartilhado sujo de terceiros preservado intocável.
- **Diagnóstico 80/20**: Agitador E do GDD §10.4, fatia nº2 (576) do diagnóstico do ciclo 082 — menor fatia da Fase 5 restante (molde integral da Análise, sem entidade/geometria/cadência nova). R6 não executável (BF-007).
- **Implementação ([EV])**: `sim` — token `espalhar_rumores` (20), `aplicar_espalhar_rumores` (custo 30, alcance 10m, raio 5m, recarga 480t, nível 3), `confuso_ticks` atribuído 120/elite 60 (campo novo `elite` default false), ramo confuso em `fase_ataque_pnjs` (vizinho PNJ ≤2m, nunca jogador), hash cobre recarga/confuso/elite. Cliente — tecla `Z` (helper generalizado com alcance) + 7º slot; fileira 596px na geometria. Servidor diff zero (contagens 20/16 nos testes).
- **Prova ([EV])**: 10 testes novos no `sim` + regressões (alavancas/bots/lib 34); `./verify.sh` ALL STAGES OK (259 testes); 5/5 gates Python PASS; capturas headless sem janela antes/depois (`Z Rumores 186t` no depois, cena 3D não composta — confusão sem marca visual nos cones). Nenhuma janela aberta no display do operador neste ciclo.
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (MINOR local); `converge.md` 1ª entrada + baseline +1.
- **Merge**: PR para `dev` com tríade completa (CI verde no head exato + roteiro evidenciado + ACR). Promoção `dev→main`/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 082 — PNJs extras dinâmicos no cliente (2026-12-12) — sessão `insurgencia - ciclo 082`

- **Sessão**: `20261212T213157Z-ciclo-082`. Branch `feature/082-pnj-dinamicos`, base `origin/dev = f0b6b04`. Abertura `[EV]` (2026-12-12T21:31Z): 0 PRs abertos (#122 mergeado pelo SWE às 21:31Z; `main` contém 076–081); ledger sem unidade ativa; checkout compartilhado sujo de terceiros preservado intocável.
- **Diagnóstico 80/20**: renderização dinâmica dos extras nº1 (2000) — guardas que atacam invisíveis desde o 081; Agitador E nº2 (576, próxima fatia de sim já desenhada); molduras de líderes/pausa inelegíveis e canal 3D só-evidência (filtro de consumidor). R6 não executável (BF-007).
- **Implementação ([EV])**: só cliente — decisão pura `marcadores_pnj_a_sincronizar` na lib + quarto mapa `pnjs` no reconciliador dinâmico (molde barreiras): malha presente ⟺ PNJ dinâmico ativo no espelho; estáticos 1–4 intocados. `sim`/`servidor` intocados.
- **Prova ([EV])**: teste da decisão pura verde; capturas headless sem janela com câmera 3D composta no render target da cópia descartável (extras visíveis junto às alavancas no depois, invisíveis no antes — recortes versionados); 5/5 gates Python PASS. Nenhuma janela aberta no display do operador neste ciclo.
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (MINOR local); `converge.md` 1ª entrada + baseline +1.
- **Merge**: PR para `dev` com tríade completa (CI verde no head exato + roteiro evidenciado + ACR). Promoção `dev→main`/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 081 — Penalidade de grupo ×2 da Ilha do Topo (2026-12-12) — sessão `insurgencia - ciclo 081`

- **Sessão**: `20261212T200611Z-ciclo-081`. Branch `feature/081-penalidade-topo`, base `origin/dev = 70df576`. Abertura `[EV]` (2026-12-12T20:06Z): 0 PRs abertos (#120 mergeado pelo SWE às 20:04Z; `main` contém 076–080); ledger sem unidade ativa; checkout compartilhado sujo de terceiros preservado intocável.
- **Diagnóstico 80/20**: residuais de HUD reprovados no filtro de consumidor (molduras de líderes, pausa, canal 3D só-evidência, <640/<480 sem demanda, HiDPI sem premissa demonstrada); a mineração do backlog formal achou a Fase 5 do GDD com condição de revisão satisfeita — penalidade ×2 escolhida como menor fatia (sem ação nova, sem mecânica inexistente). R6 não executável (BF-007).
- **Implementação ([EV])**: `sim` — latch `penalidade_ativa` no `DesafioAlavanca` (serializado no hash): ≥2 vivos da mesma equipe a ≤4m das alavancas inserem os guardas reservados 101–104 uma única vez + sinal `penalidade_topo:<ilha>`; captura desativa os extras. Cliente: rótulo no feed. Nenhuma ação nova; servidor/contratos intocados.
- **Prova ([EV])**: 3 testes novos de integração (dobra/equipe/latch/captura) + regressões das alavancas verdes; capturas headless sem janela com debug aberto (`PNJs: 8` depois × 4 antes, com e sem `--bots`); 5/5 gates Python PASS. Nenhuma janela aberta no display do operador neste ciclo.
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (MINOR local); `converge.md` 1ª entrada + baseline +1.
- **Merge**: PR para `dev` com tríade completa (CI verde no head exato + roteiro evidenciado + ACR). Promoção `dev→main`/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 080 — Patrulha dos bots locais (2026-12-12) — sessão `insurgencia - ciclo 080`

- **Sessão**: `20261212T191128Z-ciclo-080`. Branch `feature/080-patrulha-bots`, base `origin/dev = 9038dc0`. Abertura `[EV]` (2026-12-12T19:11Z): 0 PRs abertos (#118 mergeado pelo SWE às 19:09Z; `main` contém 076–079); ledger sem unidade ativa; checkout compartilhado sujo de terceiros preservado intocável.
- **Diagnóstico 80/20**: patrulha de bots nº2 do ciclo anterior (432) promovida a nº1 — colisões verticais haviam sido entregues no 079; molduras de líderes/pausa/ocultar-molduras inelegíveis (filtro de consumidor). Quarto ciclo de implementação consecutivo (077–080). R6 não executável (BF-007).
- **Implementação ([EV])**: só cliente — ramo estrito `peer>=7` em `comandos_bots` (mover stateless rumo a cantos (±120,±90)m ciclando por tick, passo de 0,9m pré-validado, guardas de imobilizado/enfileirado; líderes intocados) + marcadores 7–10 no minimapa (ocultos sem a flag). Sim intocado.
- **Prova ([EV])**: lib com testes novos (guardas, lote sem vazamento, contenção 20 ticks, vitória do harness de 077 intacta); capturas headless sem janela com `--bots` (marcadores medidos por pixel: 64px de cor cada; antes 0px) e sem flag byte-idêntica ao 720p do 075; 5/5 gates Python PASS. Nenhuma janela aberta no display do operador neste ciclo.
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (MINOR local); `converge.md` 1ª entrada + baseline +1.
- **Merge**: PR para `dev` com tríade completa (CI verde no head exato + roteiro evidenciado + ACR). Promoção `dev→main`/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 079 — Geometria vertical em janelas baixas (2026-12-12) — sessão `insurgencia - ciclo 079`

- **Sessão**: `20261212T174326Z-ciclo-079`. Branch `feature/079-vertical-baixa`, base `origin/dev = 96ecf7d`. Abertura `[EV]` (2026-12-12T17:43Z): 0 PRs abertos (#116 mergeado pelo SWE às 17:09Z; `main` contém 076–078); nenhum PR para `dev`; ledger sem unidade ativa; checkout compartilhado sujo de terceiros preservado intocável.
- **Diagnóstico 80/20**: colisões verticais <600px nº1 (576) à frente de patrulha de bots (432; invisível sem marcadores — desenho pronto p/ ciclo seguinte); molduras de líderes, pausa e ocultar molduras inelegíveis pelo filtro de consumidor. 076 docs → 077/078 implementação → este ciclo entrega em `dev/`. R6 não executável (BF-007).
- **Implementação ([EV])**: só cliente — helper puro `geometria_vertical_janela(largura, altura)` (minimapa 132px layout se H<600; slots com bottom derivado da sobreposição horizontal; teto do painel calculado só para H<600 com folga de 8px) + aplicação contínua por (W,H) no `responsivo_escala` com marcador `RaizMinimapa`. H≥600 idêntico ao 078. Sim intocado.
- **Prova ([EV])**: testes de geometria verdes (regressões exatas 1280×720/800×600/900×720 + faixa 480≤H<600 sem interseções); capturas headless sem janela antes/depois a 720×540 e 640×480 (depois sem cruzamentos painel×minimapa×slots); regressões 800×600 e 1280×720 (720p byte-idêntico ao 075); 5/5 gates Python PASS. Resize em GUI real `[NV]`. Nenhuma janela aberta no display do operador neste ciclo.
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (PATCH local); `converge.md` 1ª entrada + baseline +1.
- **Merge**: PR para `dev` com tríade completa (CI verde no head exato + roteiro evidenciado + ACR). Promoção `dev→main`/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 078 — Medidor em janelas estreitas (2026-12-12) — sessão `insurgencia - ciclo 078`

- **Sessão**: `20261212T155207Z-ciclo-078`. Branch `feature/078-medidor-estreito`, base `origin/dev = 0e100d1`. Abertura `[EV]` (2026-12-12T15:52Z): PR #113 (`dev→main`, carrega 076+077) OPEN/CLEAN na fila do SWE (drenado, sem merge por agente); nenhum PR para `dev`; ledger sem unidade ativa; checkout compartilhado sujo de terceiros preservado intocável.
- **Diagnóstico 80/20**: correção <786px nº1 (576) à frente de patrulha de bots (432, invisível hoje sem marcadores novos), molduras de líderes (288) e pausa (144, instrumento); canal 3D inelegível como ciclo (zero incremento). Anti-loop: 076 foi docs, 077 implementação — este ciclo entrega incremento em `dev/`. R6 não executável (BF-007).
- **Implementação ([EV])**: só cliente — helper puro `geometria_medidor_sincronia` (folga 6px, piso 180px layout; ≥900px e 800px idênticos ao 075) + aplicação contínua por largura no `responsivo_escala` + trilho da barra em 100%. Aceite formal ≥640px; abaixo disso limitação documentada. Sim intocado.
- **Prova ([EV])**: testes de geometria verdes (800 exato, vão 640–899, piso a 600); capturas headless sem janela antes/depois a 720×540 e 640×480 com sincronia aberta (depois sem interseção medidor×painel/molduras); regressões 800×600 e 1280×720 (720p visualmente equivalente ao 075); 5/5 gates Python PASS. Nenhuma janela aberta no display do operador neste ciclo.
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (PATCH local); `converge.md` 1ª entrada + baseline +1.
- **Merge**: PR para `dev` com tríade completa (CI verde no head exato + roteiro evidenciado + ACR). Promoção `dev→main`/deploy exclusivos do SWE (PR #113 aberto acompanha a `dev`).
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 077 — Bots locais determinísticos (2026-12-12) — sessão `insurgencia - diagnostico 077`

- **Sessão**: `20261212T130449Z-ciclo-077-diagnostico`. Branch `feature/077-bots-locais`, base `origin/dev = 4c22a02`. Abertura `[EV]` (2026-12-12T13:04Z): PR #113 (`dev→main`) OPEN/CLEAN na fila do SWE (drenado, sem merge por agente); nenhum PR para `dev`; ledger sem unidade ativa; checkout compartilhado sujo de terceiros preservado intocável.
- **Diagnóstico 80/20**: rede/spike inelegíveis (NC-3 do assess 076 pendente de decisão do SWE); bots locais (opção C) elegíveis com consumidor nomeado (testador solo) — placar 768 refeito no diagnóstico (correção <786px rebaixada: geometricamente impossível satisfazer painel+medidor+molduras <786,24px sem encolher/ocultar superfície, confiança refeita). R6 não executável (BF-007).
- **Implementação ([EV])**: só cliente — policy pura `comandos_bots` na lib (1 `propaganda_no` pré-validado/líder: Nó exato, nível ≥3, 1× via `no_alvo`) + flag opt-in `--bots` (peers 4..=10, system antes de `avancar_simulacao`) + rótulo permanente `Bots locais: 7 (espelho, sem rede)`. Sem a flag, comportamento do 075 intacto. `sim`/`servidor`/`contratos` intocados; sem dependência nova.
- **Prova ([EV])**: lib 27/27 PASS incl. harness tick-a-tick até `Vitoria` <4000 ticks com `hash_estado()` idêntico em 2 execuções; capturas headless sem janela 1280×720 sem/com bots (rótulo visível, layout íntegro) em `docs/evidencias/ciclo-077-bots/`; 5/5 gates Python PASS. Custo de frame em GUI `[NV]`. Nenhuma janela aberta no display do operador neste ciclo.
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (MINOR local); `converge.md` 1ª entrada + baseline +1.
- **Merge**: PR para `dev` com tríade completa (CI verde no head exato + roteiro evidenciado + ACR). Promoção `dev→main`/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Assess 076 — Rede real (ADR-004), prospectivo (2026-12-12) — sessão `insurgencia - rede real`

- **Sessão**: `20261212T122805Z-ciclo-076-rede-real`. Branch `assess/076-rede-real`, base `origin/dev = e56161f`. Abertura (snapshot `[EV]` via `gh`/`git fetch` em 2026-12-12T12:28Z): PR #111 (`dev→main`) OPEN/CLEAN na fila do SWE (drenado, sem merge por agente); checkout compartilhado sujo de terceiros preservado intocável. Pós-abertura `[EV]` (observado via `gh` em 2026-12-12): #111 mergeado pelo SWE às 12:31:19Z (`origin/main = 0546545`). Escopo deste disparo: **só o assess** — nenhuma implementação de rede, nenhum spec novo.
- **Diagnóstico 80/20**: candidatos DEFER sem consumidor executável hoje (customização, pausa/velocidade, lentes) inelegíveis pelo filtro de consumidor (Anexo F); rede é a capacidade que daria consumidor a eles, mas é salto de infraestrutura — por isso assess prospectivo, não implementação direta. R6 não executável (BF-007).
- **Evidência**: `[EV]` inventário read-only prova 0 sockets/sessões/snapshots (servidor = CLI `stdin`; cliente = espelho local) com núcleo reutilizável (tick 30 Hz, fila ordenada, anti-replay, `hash_estado`) e 5/5 gates Python PASS no worktree; `[EV-ext]` Lightyear 0.31.0 × Bevy 0.20 viável-com-ressalvas por primárias (sem lobby/matchmaking/NAT; churn pré-1.0; docs.rs falho) e condições de segurança p/ servidor exposto (CL-7); `[INF]` alternativas ranqueiam bots-locais > UDP fino > Lightyear integral (esforços relativos do autor da nota). Detalhe: `.specify/assessments/rede-real/` + `docs/research/2026-12-12-rede-real-*.md`.
- **Decisão**: `Verdict: needs-clarification` — trava do `go` não satisfeita: NC-3 (autorização explícita do SWE p/ networking, hoje non-goal; divergência da ADR-004 se UDP próprio) + spike A1/B1 não executado (`[NV]` carregante). Clarificações numeradas no `decision.md` (autorização → spike → operador do token). Specify só com gatilho novo citando R1 + NC-3 decidida.
- **Merge**: PR do assess para `dev` com tríade (CI verde no head exato + gates evidenciados + ACR independente). Promoção `dev→main`/deploy exclusivos do SWE. Nenhuma janela aberta neste ciclo.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 075 — Escala responsiva 800px (2026-12-12) — sessão `insurgencia - escala 800`

- **Sessão**: `20261212T111210Z-ciclo-075-escala-800`. Branch `feature/075-escala-800`, base `origin/dev = c603a3b`. Abertura: 0 PRs abertos (#109 mergeado pelo SWE em `main` às 11:06Z, verificado ao vivo); paths desconhecidos do checkout compartilhado preservados intocados.
- **Decisão 80/20 (diagnóstico)**: candidato “escala 800” com consumidor nomeado (testador em janela pequena/minimizada), placar 324 contra customização persistente e pausa/velocidade (sem infraestrutura/consumidor imediato); escopo = limitação conhecida do 074. R6 não executável (BF-007).
- **Implementação ([EV])**: só cliente — `fator_escala_responsiva` puro (<900px → 0,78) + sistema `responsivo_escala` (`UiScale` + translações Px do medidor/mapa; modo compacto oculta o feed, eleva os slots e limita o painel a 58%). Sim intocado.
- **Visual ([EV]/[NV])**: capturas **headless sem janela** (render target + `Screenshot::image`) — 800×600 sem interseção entre caixas primárias no modo compacto; 1280×720 inalterado. Texto efetivo ~14px a <900px (trade-off proporcional documentado). Nenhuma janela aberta no display do operador neste ciclo.
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (PATCH local); `converge.md` 1ª entrada + baseline +1.
- **Merge**: PR para `dev` com tríade completa (CI verde no head exato + roteiro evidenciado + ACR). Promoção `dev→main`/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 074 — Mapa M legível + escala 800px (2026-12-12) — sessão `insurgencia - mapa e escala`

- **Sessão**: `20261212T053346Z-ciclo-074-mapa-escala`. Branch `feature/074-mapa-escala`, base `origin/dev = aa4f929`. Abertura: 0 PRs abertos (#103 mergeado pelo SWE em `main` às 05:32Z, verificado ao vivo); paths desconhecidos do checkout compartilhado preservados intocados.
- **Decisão 80/20 (diagnóstico, sem novo assess)**: candidato “mapa M + escala 800 + canal provado” com consumidor nomeado (testador a 800px/leitor do mapa `M`), placar 576 contra customização persistente (144) e pausa/velocidade (216); escopo = ressalvas da evidence do 073. R6 não executável (BF-007).
- **Implementação ([EV])**: só cliente — `alternar_paineis` alterna a visibilidade de nós/arestas/segmentos/anel junto com a raiz do mapa de rotas (causa-raiz isolada por bisect com contagem de pixels: filhos nascidos sob raiz `Hidden` mantinham visibilidade herdada oculta ao abrir; só segmentos com `Visible` explícito renderizavam); clamps de escala (painel `px(430)`/`max 55%`, minimapa `max 30%`, slots 76px). Sim intocado.
- **Visual ([EV]/[NV])**: capturas **headless sem janela** (render target + `Screenshot::image`, Winit desabilitado) — mapa `M` corrigido com fill/rótulos/arestas/anel provados por pixel; 800×600 com sobreposições residuais (limitação conhecida); canalização engajada e concluída em 45 ticks com comando legítimo (log `construcao=Some` + texto `2/45`; barra 3D segue `[NV]`). Nenhuma janela aberta no display do operador neste ciclo.
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (PATCH local); `converge.md` 1ª entrada + baseline +1.
- **Merge**: PR para `dev` com tríade completa (CI verde no head exato + roteiro evidenciado + ACR). Promoção `dev→main`/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 073 — HUD consolidada dos gêneros (2026-12-12) — sessão `insurgencia - hud consolidada`

- **Sessão**: `20261212T021841Z-ciclo-073-hud-consolidada`. Branch `feature/073-hud-consolidada-generos`, base `origin/dev = cd7d06d`. Abertura: PR #103 GREEN na fila do SWE, recheck ao vivo sem ação; paths desconhecidos do checkout compartilhado preservados intocados.
- **Decisão**: assess completo `hud-consolidada-generos` (5 eixos, `Verdict: go`, Opção B consolidada fatiada, appetite large) após rejeição repetida do operador à HUD 072. R6 não executável (BF-007) — registrado, sem simulação.
- **Implementação ([EV])**: só cliente — latch de sincronia sem ponto cego same-tick (soma de gás de todos os peers, helper puro), minimapa schematic persistente do espelho (self-dot, peers, objetivo, nós, ponto), vitória sempre visível no Estado, feed de `sinais` por cursor read-only, slots de ação com recarga em barra, molduras rotuladas dos peers do espelho, contraste do mapa/debug fechado por construção, painel sem truncamento a 720p (dica curta; completa no debug), higiene de docs do 072 (erratas append-only). Sim intocado (hash preservado). `./verify.sh` verde local (237 testes) e CI remoto verde no head exato do PR.
- **Visual ([EV]/[NV])**: antes/depois + sincronia/escalonada/falha/feed/mapa/canal/800 versionados em `docs/evidencias/ciclo-073-hud/` via Screenshot API com consentimento expresso do operador (foreground, computador sem uso). Canalização ativa `[NV]` (comando presetado recusado); fill/rótulos do mapa `M` não renderizaram na captura (`[NV]` causa; minimapa cobre); 800×600 com sobreposições = limitação conhecida fora do aceite.
- **ACR**: independente, 2 rodadas (ver PR). **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (PATCH local); `converge.md` 1ª entrada + baseline +1.
- **Merge**: PR para `dev` com tríade completa (CI verde no head exato + roteiro evidenciado + ACR). Promoção `dev→main`/deploy exclusivos do SWE — PR #103 reescalonado com pacote Anexo D.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 072 — HUD base sem depender de debug (2026-12-12) — sessão `insurgencia - hud base sem debug`

- **Sessão**: `20261212T021841Z-ciclo-072-hud-base`. Branch `feature/072-hud-base-sem-debug`, base `origin/dev = 1bb578f`. Abertura: PR #103 (promoção) GREEN na fila do SWE, recheck ao vivo sem ação; paths desconhecidos do checkout compartilhado preservados intocados.
- **Decisão**: assess completo `hud-base-sem-debug` (intake→research 5 eixos→define→shape→decide, `Verdict: go`, Opção A appetite medium). R6 não executável (BF-007) — registrado, sem simulação.
- **Implementação ([EV])**: só cliente — debug nasce recolhido e sincronizado; painel principal delimitado (fundo/largura percentual) sem duplicar recursos; sincronia com fonte única (`linha_sincronia_hud` pura + recurso com latch de falha armado pela soma do gás de todos os peers); convertido com forma além da cor; interrupção de canal com rótulo roteado por tipo; piso de fontes ≥18px; hash só com debug aberto. `./verify.sh` verde local (234 testes) e CI remoto verde no head exato do PR #105.
- **Visual ([EV]/[NV])**: antes/depois + sincronia aberta + escalonada + mapa versionados em `docs/evidencias/ciclo-072-hud/` (Screenshot API, display virtual). Falha aplicada, canalização ativa/interrompida e viewport 800×600 **[NV]** visuais (bug de present-mode sob Xvfb/X11 + ordem do operador de não abrir janelas; cobertura por testes puros). Nenhuma captura nova após a ordem expressa do operador neste ciclo.
- **ACR**: 2 rodadas independentes — rodada 1 achou blocker crítico (latch só armava com gás local; corrigido com helper puro + teste da sequência de rotação), rodada 2 sem blockers (advisories de roteamento corrigidas).
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (PATCH local); `converge.md` 1ª entrada + baseline +1.
- **Merge**: PR #105 mergeado em `dev` (`d19dc58`) com tríade completa (CI verde no head `fdd3231` + roteiro evidenciado + ACR). Promoção `dev→main`/deploy exclusivos do SWE — PR #103 reescalonado com pacote Anexo D.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 071 — HUD gráfica, widgets GDD §12 (2026-12-12) — sessão `insurgencia - hud grafica`

- **Sessão**: `20261212T002150Z-ciclo-071-hud`. Branch `feature/071-hud-grafica`, base `origin/dev = 29b5b6b`. Abertura: 0 PRs abertos (#99 mergeado e revertido pelo SWE via #100); paths desconhecidos do checkout compartilhado preservados intocados.
- **Decisão**: feedback do operador (“070 entregou texto, ZERO HUD”) + desenho-alvo GDD §12 → assess enxuto Option A widgets (`hud-grafica/decision.md`, go). R6 N/A (BF-007).
- **Implementação ([EV])**: só cliente — painel de recursos com barras gráficas e flash de gasto, medidor central de sincronia (pips/barra/contador), barra de canalização sobre o avatar com flash, contador de presença, mapa de rotas M, debug F1; helpers puros na lib com testes; sementes já em metros desde o ciclo 070 (sem mudança de semente neste ciclo). `./verify.sh` verde no head de código.
- **Visual ([EV]/[NV])**: antes via readback headless (sem janela, `DISPLAY` removido); depois via screenshot API sob Xvfb próprio dedicado — marcadores/painel/barras evidenciados. Medidor/barra/mapa abertos **[NV]** (ocultos em idle por desenho). Nenhuma janela aberta no display do operador neste ciclo após sua instrução de venue.
- **R4/R7**: `validate.md` aprovado com ressalvas antes de `release.md` (PATCH local); `converge.md` 1ª entrada + baseline +1.
- **[NV]**: CI remoto no head do PR, ACR independente, capturas dos estados interativos. Promoção `dev→main`/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 070 — HUD base e indicadores visuais (2026-12-11) — sessão `insurgencia - hud indicadores visuais`

- **Sessão**: `20261211T224404Z-ciclo-070-hud`. Branch `feature/070-hud-indicadores-visuais`, base `origin/dev = fa7d06b`; assess `hud-indicadores-visuais` herdado (Option A, `Verdict: go`) copiado da sessão anterior.
- **Implementação ([EV])**: só cliente — helpers puros na lib (objetivo/direção/prompt/barra) com 4 testes novos; marcadores procedurais sincronizados do espelho (estáticos + dinâmicos reconciliados por id); painel em [Estado]/[Progresso]/[Debug] com medidores. Núcleo/servidor intactos. `./verify.sh` → `ALL STAGES OK`, **229 testes**.
- **Visual (com ressalva)**: captura via screenshot API sob Xvfb próprio evidenciou marcadores/objetivo/prompt/barras; ordenação dos blocos foi corrigida após a captura (verificação por código/testes). Recaptura e captura do antes **bloqueadas por instrução expressa do operador** (nenhuma janela no display dele — uma execução inicial sem display virtual abriu janela e foi encerrada; registrado na evidence §7a). Painel final: **[NV]** visual.
- **R4/R7**: `validate.md` aprovado com ressalva antes de `release.md` (PATCH local); `converge.md` 1ª entrada + baseline +1. R6 N/A (BF-007).
- **[NV]**: CI remoto no head do PR, ACR independente, recaptura pós-correção. Promoção `dev→main`/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 069 — Resiliência do Camponês (2026-12-11) — sessão `insurgencia - resiliencia do campones`

- **Sessão**: `20261211T214841Z-ciclo-069-resiliencia`. Branch `feature/069-resiliencia-campones`, base `origin/dev = 40ac672`. Abertura: PR #95 GREEN na fila do SWE (sem ação); paths desconhecidos do checkout compartilhado preservados intocados.
- **Decisão 80/20 (R1 `go`, 162/3125)**: **BF-002 Camponês E** — Resiliência passiva (GDD §10.5). Alternativas: BF-004 (150), Discurso/Rumores/Carga (144), Escambo (108), Sabotagem (96); BF-013 eliminado pelo filtro de consumidor.
- **DoD**: nível ≥3 recupera 1 hp/15 ticks (base) e 1/6 junto a ponto de coleta (≤4 m), gás congela, teto 100 sem burst, acumulador no hash; sem token novo, cliente/servidor sem mudança (HUD `Vida:` existente).
- **Implementação ([EV])**: `avancar_resiliencia` em `fase_finish` espelhando `regenerar_folego`; escopo integral mantido porque a suíte pré-existente passou **161/161** já com base+aura (0 falhas atribuíveis; fallback só-aura não disparado). `./verify.sh` → `ALL STAGES OK`, **224 testes**.
- **R4/R7**: `validate.md` aprovado antes de `release.md` (PATCH local); `converge.md` 1ª entrada + baseline +1. R6 N/A (BF-007).
- **[NV]**: CI remoto no head do PR, ACR independente, captura visual da HUD. Promoção `dev→main`/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 068 — Fuga pelas Sombras do Agitador (2026-12-11) — sessão `insurgencia - fuga pelas sombras`

- **Sessão**: `20261211T211151Z-ciclo-068-fuga-sombras`. Branch `feature/068-fuga-pelas-sombras`, base `origin/dev = 08c4cc6`. Abertura: 0 PRs abertos; promoção #93 já mergeada pelo SWE em `main`; checkout compartilhado preservado (paths desconhecidos intocados).
- **Decisão 80/20 (R1 `go`, 324/3125)**: **BF-002 Agitador W** — Fuga pelas Sombras (GDD §10.4). Alternativas: Resiliência (162), BF-004 (150), Discurso Inspirador/Carga de Piquete (144), Sabotagem Estrutural (96); BF-013 eliminado pelo filtro de consumidor; BF-001/003b/006/009/010 inelegíveis por autorização/decisão canônica.
- **DoD**: invisibilidade 90/150 ticks (barricada ≤3 m), custo 25, recarga 360, quebra ao atacar/usar habilidade instantânea, recusas tipadas sem débito/monotônicos; consumidor = jogador no cliente (tecla `I` + HUD) e CLI headless derivado do validador.
- **Implementação ([EV])**: token 19 no núcleo (campos serializados no hash), tecla/HUD no cliente, 5 testes novos. `./verify.sh` → `ALL STAGES OK`, **220 testes**; sondas CLI de recusa por nível/destino coladas em `evidence.md`.
- **R4/R7**: `validate.md` aprovado antes de `release.md` (PATCH local); `converge.md` criado (1ª entrada) com baseline regenerado (+1 entrada 068). R6 N/A (BF-007).
- **[NV]**: CI remoto no head do PR, ACR independente, captura visual da HUD. Promoção `dev→main`/deploy exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 067 (herança) — Crítico da Ilha Meio (2026-12-11) — sessão `insurgencia - critico da Ilha Meio (heranca)`

- **Sessão/herança**: `20261211T121658Z-ciclo-067-heranca`, herdando a sessão órfã `20261208T120000Z-ciclo-067-critico-ilha-meio` (heartbeat 2026-12-08T12:48Z, sem worktree/stash). Drenagem do PR #91 (https://github.com/lfgranja/insurgencia/pull/91): VERMELHO (`gates` FAIL/`rust` PASS no head `909116e`, diff só de spec) corrigido em branch própria `feature/067-critico-ilha-meio-heranca` a partir desse head. O commit local não enviado `f3f8e5e` (que truncava `crates/sim/src/lib.rs`) fica preservado-unmerged, sem reutilização de código.
- **Decisão**: R1 `go` registrado como adendo em `.specify/assessments/critico-ilha-meio/decision.md`; `analyze.md` reconcilia FR-067-3 (sem enum `Fase` no núcleo) para pré-condições observáveis (`AcaoBloqueada`/`FolegoInsuficiente`). R6 N/A/bloqueado (constituição v1.2.2, BF-007).
- **Implementação ([EV])**: token 18 `intentar_critico_ilha_meio`, campo `critico_ilha_meio: Option<i64>` serializado no hash, custo 5 de Fôlego, tecla `N` + linha de HUD no cliente; 5 testes novos (4 sim + 1 CLI). `./verify.sh` → `ALL STAGES OK`, **211 testes** na worktree própria.
- **R4/R7**: `validate.md` aprovado (R4) antes de `release.md` refeito (R7, PATCH `1.0.0-local`); `converge.md` criado (1ª entrada) com baseline regenerado (+1 entrada 067).
- **[NV]**: CI remoto no head exato do PR, ACR independente do PR, captura visual da HUD (venue headless). Promoção `dev→main`/deploy seguem exclusivos do SWE.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 066 — Hash canônico na HUD do cliente (2026-12-08) — sessão `insurgencia - hash canonico na HUD`

- **Sessão**: `session_title=insurgencia - hash canonico na HUD`; `session_id=20261208T120000Z-ciclo-066-hud-hash`. Worktree `.specify/queue/worktrees/cycle-066`, branch `feature/066-hud-hash`, base `origin/dev = 7289c54`.
- **Gate de abertura (0.b, [EV])**: **0 PRs abertos** (`gh pr list --state open` → vazio); `origin/dev=7289c54`, `origin/main=548112a` (PR #88 `dev → main` mesclado externamente pelo SWE). Nenhum stash/worktree de outra sessão nesta worktree; 3 branches `preserved-unmerged` intocadas.
- **Decisão 80/20 (R1 `go`)**: **1125/3125** (`3×5×3×5×5`) para **BF-014** — hash canônico na HUD. Alternativas implementáveis restantes (BF-003 mapa/rotas e demais habilidades BF-002) exigem primitivas/topologia ausentes ou decisão de escopo SWE; BF-001/006/007/009/010 seguem bloqueados por autorização/capacidade.
- **DoD**: a HUD exibe `Hash: <12 hex>` derivado de `Mundo::hash_estado` do espelho local; `hash_curto` é puro e testado; item **BF-014** passa a `fechado`.
- **Implementação ([EV])**: `hash_curto` em `crates/cliente/src/lib.rs` (recorte `chars().take(12)`) + teste; campo `hash` em `DadosHud`, coleta via `hash_curto(&simulacao.0.hash_estado())` e linha `Hash:` em `texto_hud` em `crates/cliente/src/main.rs`. Sem mudança no formato do hash nem em simulação/servidor.
- **Verificação local ([EV])**: `cargo fmt --all -- --check` exit 0; `cargo test -p insurgencia-cliente --lib` → **11 passed**; `cargo check -p insurgencia-cliente --all-targets` exit 0; `cargo clippy -p insurgencia-cliente --all-targets -- -D warnings` exit 0; 5 gates Python PASS. Detalhes em `.specify/validations/hud-hash/evidence.md`.
- **R4/R7**: `validate.md` e `release.md` materializados (`hud-hash`).
- **Governança**: R6 N/A (constituição v1.2.2). Promoção `dev → main` e deploy são exclusivos do SWE. Nenhum auto-merge, force-push ou alteração de proteção.
- **[NV]**: CI remoto no head do PR, ACR independente, captura visual da HUD (ambiente headless; justificada em `evidence.md`).
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Ciclo 064 — Gás lacrimogêneo na entrada escalonada (2026-12-07) — sessão `insurgencia - gas lacrimogeneo na entrada escalonada`

- **Sessão**: `session_title=insurgencia - gas lacrimogeneo na entrada escalonada`; `session_id=20261207T223000Z-ciclo-064`. Worktree `.specify/queue/worktrees/cycle-064`, branch `feature/064-gas-lacrimogeneo-ilha-meio`, base `origin/dev = 7652a4a`.
- **Gate de abertura (0.b, [EV])**: **0 PRs abertos**; PR #83 (`dev → main`, ciclo 063) foi **mesclado externamente pelo SWE** em `2026-12-07T22:28:28Z` (merge `4c2f184`), e `origin/main` avançou para `4c2f184`; `dev` está integralmente contido em `main` (`git rev-list --left-right --count origin/dev...origin/main` → `0 2`). Checkout compartilhado segue sujo com 276 paths de trabalho **desconhecido** sem dono no ledger: preservado, sem checkout/stash/clean. 0 stashes; 3 branches não mergeadas preservadas.
- **Decisão 80/20 (R1 `go`)**: **960/3125** (`4×4×5×3×4`) para o critério da Ilha Meio em GDD §16.4 — entrada escalonada aplica gás e não captura. Alternativas: BF-002d..v (216), BF-003 (216), BF-014 (250, diagnóstico), BF-013 (100) e BF-001 (inelegível por autorização).
- **DoD**: entrada escalonada em até 5 s após tentativa incompleta aplica 24 de dano (20 com escudo), suspende regeneração de Fôlego por 3 s e expulsa para `POSICAO_EXPULSAO_SINCRONIA`, sem iniciar o desafio; consome `RESISTENCIA_CONTINUA_ESCUDO_PERCENT`, antes reservada. Itens fechados: critério da Ilha Meio (§16.4) e resistência contínua do escudo (§10.6:691).
- **Implementação ([EV])**: constantes de gás, `sinalizadores_escalonados`/`escalonada_ticks_restantes`, `gas_lacrimogeneo_ticks`/`gas_lacrimogeneo_decimos`, `aplicar_gas_lacrimogeneo`, `avancar_gas`, memória em `avancar_sincronias`/`registrar_sinalizacao_sincronia`, suspensão em `regenerar_folego`, hash e HUD `Gás lacrimogêneo`.
- **Verificação local ([EV], após liberar `/tmp`)**: `cargo check --locked --workspace --all-targets` exit 0; `cargo test -p insurgencia-sim --test simulacao` → **136 passed**; `cargo test -p insurgencia-servidor --test cli` → **12 passed**; `cargo test -p insurgencia-cliente --lib` → **10 passed**; `cargo clippy --workspace --all-targets --all-features -- -D warnings` exit 0; `cargo fmt --all -- --check` exit 0; `./verify.sh` → `ALL STAGES OK` com **192 testes**; 5 gates Python PASS (baseline de `converge` regenerado, +1 entrada); sonda CLI com três sinais na janela → hashes por tick. Total estático: **192 testes**.
- **Agentic Code Review (0.4)**: `omp -p` em contexto limpo (autor→revisor) devolveu `MINOR`; corrigidos off-by-one da memória (150 ticks a partir da expiração), id retido em `sinalizadores_escalonados` após `remover_jogador`, guarda de peer sem vida em `registrar_sinalizacao_sincronia`; semântica da resistência do escudo documentada; testes de borda e de hash por campo adicionados.
- **Bloqueio de ambiente (superado)**: entre a implementação e o gate o broker de terminal falhou com `/tmp` cheio, travando `clippy`, `fmt`, `verify.sh` e os gates. O espaço foi liberado pelo operador e todo o gate rodou; `validate.md` e `release.md` estão **aprovados** (R4/R7).
- **Governança**: R6 N/A (constituição v1.2.2; nenhuma issue simulada). Promoção `dev → main` e deploy são exclusivos do SWE.
- **Fechamento ([EV])**: PR #84 (https://github.com/lfgranja/insurgencia/pull/84) com `gates`/`rust` `SUCCESS` no head `584ef40`, mesclado em `dev` com `--match-head-commit` em `2026-12-08T00:23:37Z` → merge `806cab3`. Worktree `cycle-064` removida, branch local e remota apagadas. PR de promoção #85 (https://github.com/lfgranja/insurgencia/pull/85) aberto de `dev` (`806cab3`) para `main`, em babysitting read-only e escalado ao SWE; nenhum merge em `main` nem deploy foram executados.
- **Dívida registrada**: `.github/workflows/ci-gates.yml` é o único workflow e não há job de deploy; o protótipo não tem alvo de hospedagem, então um merge em `main` não publica nada. Configurar deploy é competência do SWE (0.a/0.7).
- **Histórico**: as notas abaixo permanecem imutáveis.

## Ciclo 063 — Desafio das Três Alavancas da Ilha Topo (2026-12-07) — sessão `insurgencia - desafio das três alavancas`

- **Sessão**: `session_title=insurgencia - desafio das três alavancas`; `session_id=20261207T120000Z-tres-alavancas`. Worktree `.specify/queue/worktrees/cycle-063`, branch `feature/063-tres-alavancas-ilha-topo`, base `origin/dev = ca06491`.
- **Gate de abertura (0.b, [EV])**: 0 PRs abertos (`gh pr list --state open` → `[]`); `origin/dev=ca06491`, `origin/main=0ece298`; 1 worktree compartilhada (HEAD `990ab06`, 44 commits atrás), 0 stashes, 38 branches remotas já mergeadas em `dev`. O checkout compartilhado está **sujo** com 200 paths untracked e 76 arquivos modificados (`AGENTS.md` reescrito, `decision.md` em outro esquema, `specs/061..085` de outro ciclo) **sem entrada no ledger**: classificado como **desconhecido → preservado, não herdado**. Nenhuma escrita, checkout, stash ou clean nele.
- **Fonte**: `mdmv-dark-factory` apenas como referência; gate do ALVO = `./verify.sh` + 5 gates Python; CI GitHub Actions (`gates`, `rust`); CLI `gh`. Superfície de teste: CLI/Cargo; cliente Bevy exige display → captura visual `[NV]`.
- **Decisão 80/20 (R1 `go`)**: **768/3125** (`4×4×4×3×4`), candidato **BF-015b** — `sinalizar_alavanca` era aceito e sem efeito. Escolhido frente a BF-002d..v (habilidades restantes), BF-014 (HUD de hash, diagnóstico) e BF-001 (rede, bloqueado por autorização).
- **DoD**: a ação aciona a alavanca mais próxima a até 2 m, percorre a sequência de três com janela de 240 ticks, reinicia em erro (60 ticks) e no limite (1350 ticks), captura a ilha de forma persistente, entra no `hash_estado` e tem consumidor no cliente (tecla `L`) e na HUD. Item fechado: **BF-015b**.
- **Implementação ([EV])**: `Alavanca`, `DesafioAlavanca`, `Mundo.alavancas`/`desafios_alavanca`, `adicionar_alavanca`, `alavanca_mais_proxima`, `avancar_desafios_alavanca`, `aplicar_sinalizar_alavanca`, `CodigoRecusa::AlavancaForaDeAlcance`, serialização no hash, `POSICOES_ALAVANCAS_LOCAIS`, tecla `L` e linha `Alavancas` na HUD.
- **Verificação local ([EV])**: `cargo test -p insurgencia-sim --test simulacao` → **127 passed**; `clippy -D warnings` limpo; `fmt` aplicado; `cargo check -p insurgencia-cliente --all-targets` → Finished; 5 gates Python PASS. `cargo test --locked --workspace` em background para consolidar; saída em `/tmp/cycle063-tests.log`. Total estático: **183 testes**.
- **Governança**: **R6 N/A** pela constituição v1.2.2 (fora da sequência executável; nenhuma issue simulada). Promoção `dev → main` e deploy são exclusivos do SWE. Nenhum auto-merge, force-push ou alteração de proteção.
- **[NV]**: CI remoto no head do PR, ACR independente, APROVAÇÃO visual da HUD, promoção `dev → main` e deploy. Nenhuma captura de tela foi produzida — superfície sem display; justificativa em `evidence.md`.
- **Histórico**: as notas abaixo permanecem imutáveis; esta é a vigente.

## Correção de contagens — 2026-11-22T23:05Z (snapshot 22:58–23:01Z superado)

- **Motivo**: o snapshot 22:58–23:01Z (36 specs, 238 assessments, 36 validations, 36 releases, 0 bugs, 13 research) misturou a árvore versionada do worktree com untracked históricos do checkout compartilhado. A nota imediatamente abaixo permanece como histórico, não apagada.
- **Contagens VERIFICADAS (2026-11-22T23:05:02Z, árvore versionada a partir de `origin/dev`)**: **37 specs, 65 assessments, 37 validations, 37 releases, 0 bugs, 10 research**.
- **Comandos (saídas verificadas)**: `find specs -maxdepth 1 -type d -name '[0-9][0-9][0-9]-*' | wc -l` → 37; `find .specify/assessments -mindepth 1 -maxdepth 1 -type d | wc -l` → 65; `find .specify/validations -mindepth 1 -maxdepth 1 -type d | wc -l` → 37; `find .specify/releases -mindepth 1 -maxdepth 1 -type d | wc -l` → 37; `find docs/research -maxdepth 1 -type f -name '*.md' | wc -l` → 10; `find docs/research -type f -name '*.md' | wc -l` → 10.
- **Por que o checkout compartilhado apresenta 238/13**: ele inclui 173 diretórios untracked históricos (`ast-*`, `cor-*`, `doc-*`, `srv-*`, `ev-*`) e 3 notas untracked em `docs/research/2026-11-20-*`, preservados por decisão registrada — não são versionados. O 36 de specs/validations/releases era o estado antes da criação do ciclo 037; agora são 37 cada (incluindo o ciclo 037 em curso).
- **Inalterado**: âncora `efb4d4b`/`c126b6e`, PR #45 escalado ao SWE, `./verify.sh` 41/41, escalonamento e decisão de governança/R6. Nota append-only; nenhum gate/build/format/commit/push/PR/deploy executado; 0 linhas removidas.

## Escalonamento ao SWE — 2026-11-22T23:01Z (sessão "insurgencia - estado verificado e escalonamento 45")

- **Sessão/pedido**: `insurgencia - estado verificado e escalonamento 45`; `session_id=20261122T225813Z-estado-escalonamento`. Escalonamento didático do estado verificado ao SWE — nada executado além destas notas append-only.
- **Âncora (Bloco 0.a)**: HEAD/`dev` `efb4d4b`; `main=c126b6e`. PR #44 mesclado em `dev` às 21:44:38Z, merge commit `efb4d4b`. Autoridade do alvo = `./verify.sh` + 5 gates Python; CI GitHub Actions; CLI `gh`; factory apenas fonte. Divergência v4.6 (prompt pede constituição v1.2.0/tasks antes de analyze/R6; alvo adota v1.0.0/analyze antes de tasks, sem R6, e `resolve-tasks.sh` ausente) registrada como **decisão de governança do alvo**, não como dívida executada (Bloco 0.a).
- **80/20 registrado**: critério interno impacto × confiança × facilidade × segurança ÷ 625 = **375/625** — documentação/escalonamento (375) sobre execução (250). Nenhuma mudança de código.
- **Checks/roteiro/evidência (observados pela orquestração, não reexecutados nesta nota)**: `./verify.sh` `41/41` (`ALL STAGES OK`); 5 gates Python PASS; contagens reais da auditoria **36 specs, 238 assessments, 36 validations, 36 releases, 0 bugs, 13 research**. Roteiro de 11 passos **11/11 PASS** do ciclo 036, evidência em `.specify/validations/hud-acento-fonte-livre/evidence.md`.
- **PRs**: #44 `dev` — **mesclado** 21:44:38Z (`efb4d4b`). #45 `dev → main` — **OPEN**, head `efb4d4b`, `mergeable`, `autoMergeRequest=null`, checks `gates`/`rust` success (runs `45073795205`/`45073823941`), ACR sem blockers (comentário `7086327685`); escalado ao SWE em https://github.com/lfgranja/insurgencia/pull/45. **Não mesclar `main`**: promoção/deploy é competência exclusiva do SWE.
- **Dívidas/gaps em aberto**: (1) deploy em `main` ainda sem job no workflow `ci-gates.yml` — gap previamente escalado, segue aberto; (2) R6 não ratificado no alvo (divergência v4.6, governança registrada, não executada).
- **[NV] remanescentes**: decisão do SWE sobre o PR #45, estado remoto após esta nota, deploy/publicação, efeitos em produção e assinatura GPG. Nota append-only; nenhum gate/build/format/commit/push/PR/deploy executado.

## HUD com acento e fonte livre — 2026-11-22T21:17Z (ciclo 036 em curso)

- **Sessão/pedido**: `insurgencia - HUD com acento e fonte livre`; `session_id=20261122T211548Z-hud-acento-fonte`. Pedido explícito do SWE: restaurar `Ê`, `—` e `·` no HUD.
- **Âncora/80-20**: ciclo **036** em curso, branch `036-hud-acento-fonte-livre`, base `7c5c0f3`. 80/20 registrado — a escolha do usuário tem prioridade; critério interno impacto 5 × confiança 4 × facilidade 3 × segurança 4 ÷ 625 = **240/625**.
- **Superação**: o paliativo ASCII do ciclo 029 (`INSURGENCIA - low-poly`, `/` no lugar de `·`) é superado por esta mudança. O histórico do ciclo 029 permanece intacto (append-only).
- **Fonte**: Noto Sans Regular, 621572 bytes, OFL 1.1, cobertura de U+00CA/U+2014/U+00B7 confirmada por `fc-match`; licença e proveniência em `assets/fonts/OFL.txt` e `docs/governance/font-provenance.md` (escritos pelo agente de código).
- **PR #40 mesclado pelo SWE** às 20:52:35Z, merge commit `c126b6e`; `origin/main=c126b6e`. Isso **encerra o [NV]** de promoção `dev → main` das sessões anteriores — registrado como fato observado, não como pendência.
- **Evidência visual**: captura anterior (ASCII, sem tofu) em `docs/evidencias/hud-confirmacao-visual-2026-11-22.png`; a nova captura com acento será executada pelo orquestrador em Xvfb isolado, sem janela no desktop.
- **[NV] remanescentes**: CI/merge do ciclo 036, deploy, assinatura GPG e qualquer efeito de produção. Nota append-only; nenhum gate/build/format/commit/push/PR executado.

## Escalonamento ao SWE — 2026-11-22T19:06Z (sessão "insurgencia - fechamento de advisories ACR e rastreabilidade")

- **Contexto**: o ciclo 80/20 de fechamento de advisories de ACR e deriva documental terminou com o merge do PR #42 em `dev` (`87c8099`, 19:05:43Z). A promoção `dev → main` é a continuação normativa do ciclo (Bloco 7b), mas a decisão final e o deploy pertencem exclusivamente ao SWE — nenhum agente mesclou `main`.
- **Evidência**: PR #42 — `gates pass` (6s, run `45058283735`) e `rust pass` (4m37s, mesmo run), ACR sem blockers (comentário `7084068822`), roteiro 10/10 PASS com capturas em `/tmp/tmp.FAhaahvF3D/capturas/` e tabela em `.specify/validations/advisories-acr-rastreabilidade/evidence.md`. `./verify.sh` no worktree: `ALL STAGES OK`, 41/41; gates Python: SDD `35/0`, DAG `332/34/0`, task-id `0`, converge `18/18`, hub-docs `0`. PR #40 (`dev → main`) permanece `OPEN`; seu head será reobservado no SHA final antes do escalonamento.
- **O que resta ao SWE**: decidir a promoção de `dev` para `main` no PR #40 e, se aprovada, disparar o deploy em produção conforme a configuração de release do repositório. O agente não executa nenhum desses passos, não habilita auto-merge e não altera proteções.
- **Riscos, limitações e rollback**: blast radius limitado à promoção documental/canônica já validada; rollback do ciclo 035 é por reversão do merge commit `87c8099` em `dev` (ou do merge da promoção em `main`, se ela ocorrer). **[NV]**: estado final do PR #40, deploy, efeitos em produção, confirmação visual da SE (PR #35) e assinatura GPG.
- **Issues relacionadas**: Refs #39, #40, #41, #011; PRs #42 (mergeado em `dev`) e #40 (escalado).

## Estado verificado — 2026-11-22T18:34Z (sessão "insurgencia - fechamento de advisories ACR e rastreabilidade"; ciclo 035 em curso)

- **Sessão**: `session_title=insurgencia - fechamento de advisories ACR e rastreabilidade`; `session_id=20261122T183153Z-acr-advisories-trace`. Decisão 80/20 (impacto × confiança × facilidade × segurança ÷ 625) = fechar advisories ACR + corrigir deriva documental, **400/625**.
- **Âncora**: HEAD `f9d87e0` em `dev`; `.specify/feature.json → specs/034-gate-manifesto-cli`. Ciclo **035** (`035-advisories-acr-rastreabilidade`, base `f9d87e0`) em curso neste worktree isolado. Autoridade do alvo = `./verify.sh` + gates Python; CI GitHub Actions; CLI `gh`; factory apenas fonte (Bloco 0.a). **[NV]**: estado remoto após esta nota.
- **Contagens reais (auditoria 18:31–18:34Z)**: **34 specs, 237 assessments, 34 validations, 34 releases, 0 bugs, 13 research**. A nota de 16:59Z imediatamente abaixo (33/236/33/33, âncora `specs/033`) é **snapshot pré-034** — preservada como histórico e **superada** por esta.
- **Gates (18:32:17Z)**: `./verify.sh` → `ALL STAGES OK`, `41 tests run: 41 passed`; SDD `34/0`; DAG `314/17/0`; task-id `0 duplicatas`; converge `17/17`; hub-docs `0 erros`. Observado pela orquestração via `gh`/`git`; não reexecutado nesta nota.
- **Proteção de `dev`**: `contexts=["gates","rust"]`, `strict=true`, `enforce_admins=false` (verificado 21/11, `docs/PROGRESSO.md`). Avisos antigos ("rust não obrigatório", `dev=3709c56`) estão superados.
- **PR #40 (`dev→main`, head `f9d87e0`)**: `OPEN` na fila do SWE; checks `gates pass` (run `45050452465`) e `rust pass` (run `45050458892`). **Sem merge de `main`** nesta sessão — deploy/publicação é competência do SWE, não autorizada a agente. Estado do PR após esta nota: **[NV]**.
- **Dívidas documentais corrigidas nesta nota**: contagens, âncora e proteção em `STATE.md`, `docs/PROGRESSO.md`, `OBJETIVO.md`, `ROADMAP.md` e `docs/research/index.md` — notas datadas, append-only; nenhum gate/build/format/commit/push/PR executado.
- **[NV]/DEFER remanescentes**: confirmação visual final da SE, deploy/publicação e assinatura GPG.

## Estado verificado — 2026-11-22T16:59Z (sessão "insurgencia - gate CLI de manifesto")

- **Autoridade (Bloco 0.a)**: gate do alvo = `./verify.sh` + 5 gates Python; CI GitHub Actions; CLI `gh`; contexts obrigatórios em `dev` = `gates` + `rust` (`enforce_admins=false`, sem approvers). Factory `b1deab1` (origin/dev `d5d796f` capturado ao vivo) é apenas fonte: Forgejo/`fj`/`check_production_gate.py` **não** são importados. Superfície de teste = CLI/HTTP (sem UI de produto utilizável para `browser-use` nesta sessão — capturas do cliente **[NV]**).
- **Drenagem (0.0)**: 0 PRs abertos para `dev`/`main`; 1 worktree, 0 stashes, 193 paths untracked alheios preservados; ledger criado nesta sessão (`.specify/queue/concurrency.jsonl`, agora gitignorado). Nada a herdar.
- **Gates (16:54:17Z)**: `./verify.sh` → `ALL STAGES OK`, `41 tests run: 41 passed`, `VERIFY_EXIT=0`; 5 gates PASS (SDD `33/0`, DAG `296/0`, task-id `0 duplicatas`, converge `16/16`, hub-docs `0 erros`). Tentativa anterior estourou 900 s por `cargo` concorrente — **não** foi RED. CI remota no head exato `7329c53`: run `44952738240` `success`.
- **Contagens**: 33 specs, 236 assessments, 33 validations, 33 releases, 0 bugs, 13 research. Scripts de docs atualizados em 21/11; nota de 22/11 registrada em `docs/PROGRESSO.md`.
- **80/20 escolhido (Bloco 5)**: critério `impacto × confiança × facilidade × segurança / 625`, escala 1–5. A = **gate CLI de manifesto** 4×5×4×4 = **320/625 = 0,512**; B = proveniência de assets 2×4×5×5 = 200/625 = 0,320; C = `avancar_tick` no cliente 5×3×3×2 = 90/625 = 0,144. Escolhido A: converte o validador de biblioteca do ciclo 033 em consumidor executável determinístico, sem dependências novas.
- **Gap escalado (0.7)**: workflow `ci-gates.yml` não tem job de deploy em push `main` — configuração de deploy é competência do SWE; registrado, não alterado.

## Estado vivo — 2026-11-21T21:31Z (ciclo 033: manifesto de compatibilidade em Rust)

- **80/20 escolhido**: portar para Rust o contrato de manifesto **já existente** (`manifesto.json` 6 campos, `specs/011` FR-001..FR-006, ordem formato→versão→módulo→64 hex→regras→hash), não criar segundo esquema. GDD §1/§14.2 fundamenta a camada de framework; `contratos` só tinha constantes e `REJEICAO_MANIFESTO`, sem validador.
- **Entrega**: `crates/contratos/src/manifesto.rs` (`ManifestoCompatibilidade`, `ErroCompatibilidade` com `codigo()`, `validar_formato`, `conferir` sem I/O), `pub mod manifesto;` em `lib.rs`, `crates/contratos/tests/manifesto.rs` com 7 testes espelhando `tests/test_manifesto.gd`. Sem dependências novas, sem `unsafe`/`unwrap`/`expect`.
- **Correções reais registradas no converge (append-only)**: `clippy::double_must_use` (atributos redundantes removidos) e rustfmt aplicado (`cargo fmt --all`). Nenhum `allow` adicionado.
- **Verificação (21:31:15Z)**: `./verify.sh` → `ALL STAGES OK`, `41 tests run: 41 passed` (antes 34), `VERIFY_EXIT=0`; 5 gates PASS — SDD `33/0`, DAG `296/0`, task-id `0 duplicatas`, converge `16/16`, hub-docs `0 erros`. Baseline de converge reatualizado por bootstrap.
- Factory fonte `b1deab1`, nada transplantado; 194 paths untracked alheios preservados. **[NV]**: CI/merge do ciclo 033, confirmação visual da SE, deploy/GPG (DEFER).

## Estado vivo — 2026-11-21T20:25Z (PR #36 mesclado, proteção de `dev` endurecida)

- **Merge autorizado**: `gh pr merge 36 --merge` às 20:25:32Z → `MERGED` em `2026-11-21T20:25:35Z`, merge commit `ce2d1f0`; `git ls-remote origin refs/heads/dev` = `ce2d1f0`; 0 PRs abertos. Precedido de `gh pr checks 36`: `gates pass 9s`, `rust pass 3m48s` e `./verify.sh ALL STAGES OK (34/34)` às 20:25:17Z, mais 5/5 gates Python PASS.
- **Endurecimento autorizado e verificado (20:25:48Z)**: proteção de `dev` passou de `contexts=["gates"]` para `contexts=["gates","rust"]`, preservando `strict=true`, `enforce_admins=false`, `reviews=null`, `restrictions=null`. PUT + GET via `gh api` com respostas coladas em `docs/PROGRESSO.md`. Risco de confiança corrigido.
- **Ciclo 032 em curso** (`032-endurecimento-check-rust`, base `ce2d1f0`, `feature.json → specs/032-endurecimento-check-rust`): artefatos SDD registram a mutação remota, R4/R7 `1.0.0` com rollback documentado.
- **[NV]/DEFER**: confirmação visual final da SE; deploy/publicação e assinatura GPG (DEFER, sem autorização); nenhum outro status remoto afirmado sem comando executado. Factory lida como fonte em `b1deab1`, nada transplantado.

## Estado vivo — 2026-11-21T13:28Z (ciclo 031, PR #36 aberto, gates verdes)

- **Âncora**: branch `031-fechamento-rastreabilidade`, HEAD `887e042`, `.specify/feature.json` → `specs/031-fechamento-rastreabilidade`; factory lida como fonte em `b1deab1`, nada transplantado. Gate autoritativo do alvo = `./verify.sh` + 5 gates Python; CI GitHub Actions; CLI `gh`. Bloco 0.a: divergência de provider/CLI/gate da factory classificada como decisão de governança do alvo; `check_production_gate.py` ausente → exit 2 = N/A, não RED.
- **80/20 escolhido (I×C×F÷R = 2×3×3÷1 = 18)**: fechar exatidão documental e tarefas herdadas. Ciclo 031 completo: assess `go` → spec/plan/tasks T001–T012/checklist/analyze READ-ONLY/converge append-only → R4 → R7 `1.0.0`. Fechadas `028-T011` e `029-T004..T008` com notas datadas; errata de `verify.sh --all-targets` corrigida em 8 artefatos; `AGENTS.md` esclarece Lightyear (ADR-004, ausente das manifestações).
- **Entrega**: commit `887e042` (DCO OK), push e **PR #36 aberto** para `dev` às 13:27:18Z (`state=OPEN`, `mergeable=MERGEABLE`). Sem merge, sem auto-merge, sem deleção de branches. 194 paths untracked alheios (`ast-*`, `cor-*`, `doc-*`, `srv-*`, `ev-*`) preservados e não staged.
- **Verificação final (13:28:34Z)**: `./verify.sh` → `ALL STAGES OK`, `34 tests run: 34 passed`, `VERIFY_EXIT=0`; `pytest -q` → `no tests ran` (exit 5 = N/A); 5 gates PASS — hub-docs `0 erros`, SDD `spec_dirs=31 gaps=0`, converge `14/14`, task-id `0 duplicatas`, DAG `274 tarefas/0 ciclos`.
- **Remoto ao vivo (13:19:29Z, `gh`)**: repo público, default `main`; 5 runs `deterministic-gates` `success`; proteção de `dev` exige **somente** o check `gates` (job `rust` não obrigatório), `enforce_admins=false`, sem approvers; `main` desprotegido (404). Endurecer `rust` exige mutação remota e autorização explícita da SE — escalado, não executado.
- **CI do PR #36 verificado ao vivo (13:35Z)**: run `44909322956` — `gates` **pass** (7s) e `rust` **pass** (3m30s); `state=OPEN`, `mergeable=MERGEABLE`. **Sem merge**: Bloco 7 exige aprovador distinto e revisão deliberada de `docs/governance/**` (baseline de converge alterado) — não disponível nesta sessão. **[NV] remanescentes**: merge, confirmação visual final da SE, deploy/publicação, assinatura GPG.

## Estado vivo — 2026-11-21T13:09Z (assess Slotbound 28/28 + ciclo 80/20 demo headless)

- **Assess concluído**: 28 propostas do vídeo `Z4ayMTXnkoQ` com `intake.md`/`research.md`/`problem.md`/`concept.md`/`decision.md` em `.specify/assessments/sb-*`. Vereditos: 3 ADOPT · 19 ADAPT · 4 DEFER · 2 AVOID · 0 REJECT integral (`sb-26` tem subparte REJECT). Síntese e 9 notas em `docs/research/slotbound-2026-11-21-*.md`.
- **Correções factuais**: o salto de wishlists veio da **demo**, não do Next Fest; Valve documenta que wishlists "mostly aren't a factor"; voz/stills IA e o suposto "walk-back" são inferências do youtuber, não evidência primária; percentuais regionais `[NV]`, 79% global confirmado (1.598 reviews em 21/11).
- **Ciclo 80/20 executado (`sb-16`)**: novo `crates/sim/examples/demo_deterministica.rs` — 30 ticks, 2 jogadores, `hash_estado` por tick, sem Bevy/janela/rede; `./verify.sh` (que executa `--all-targets` internamente) cobre o exemplo automaticamente. Verificado: `rustc --edition 2021 -D warnings` PASS; `clippy-driver -D warnings -W clippy::pedantic` `CLIPPY_EXIT=0`; duas execuções idênticas (`DETERMINISTIC_OK`), `hash_final=6fcc2f9e…`, `segundos=1`.
- **[NV]**: `verify.sh` completo e CI/merge remotos — duas tentativas estouraram 180 s e 600 s por processos `cargo` concorrentes de outros repositórios na máquina. Nenhum verde afirmado sem saída observada (constituição VI).
- 14 subagentes em segundo plano; 5 skills lidas via `npx skills use` (research, competitive-brief, novelty-assessment, research-intake, kickstart-assess), nenhuma instalada. Trabalho alheio untracked (`ast-*`, `cor-*`, `doc-*`, `srv-*`, `ev-*`) preservado.
- **Ciclo 030 fechado**: `specs/030-demo-deterministica-headless/` (spec, plan, tasks T001–T011, checklist, converge), validação R4 e release R7 `1.0.0`, assessment equivalente em `.specify/assessments/demo-deterministica-headless/`; `.specify/feature.json` aponta para o ciclo 030. **5/5 gates Python PASS**: SDD `spec_dirs=30 gaps=0`, converge `13/13` (baseline atualizado), DAG `262 tarefas/0 ciclos`, task-id `0 duplicatas`, hub-docs `0 erros`.

## Estado vivo — 2026-11-21T05:12Z (HUD ASCII e AGENTS sintetizado, PR #35 mesclado)

- **PR #35 mesclado** (ciclo 029, merge `970af4e`, 05:11:50Z): total 35 PRs, 0 abertos. HUD com ASCII seguro (`INSURGENCIA - low-poly`, `/`), eliminando "tofu" da fonte padrão do Bevy (imagem da SE 04:33Z); 2 inserções/2 remoções, verificador isolado PASS. `AGENTS.md` sintetizado de 4 pesquisas paralelas (core src, tests, configs/build, scripts/docs) — corrige afirmação obsoleta sobre `Makefile`, reforça regra da janela. CI `gates` + `rust` SUCCESS (run `44869231266`, 05:11Z). Inspeção visual final **[NV]** até SE.
- **PR #34 mesclado** (ciclo 028, merge `d2b23e4`, 04:57:38Z): total 34 PRs, 0 abertos. CI `ci-gates.yml` agora tem job `rust` (`./verify.sh`) além de `gates`; toolchain 1.99.1 explícita e libs de sistema (Wayland/ALSA/X11/GL) instaladas no runner. Check `rust` SUCCESS observado ao vivo (run `44868073016`, 04:56:22Z) após 3 iterações de correção (C6/C7/C8). `AGENTS.md` reescrito com realidade Rust; `verify.sh:2` e GDD:1627 corrigidos. 5/5 gates + verify.sh PASS.
- **PR #33 mesclado** (ciclo 027), total 33 PRs, 0 abertos. Correção do report da SE ("continua greybox"). `main.rs` reescrito com terreno irregular (320 triângulos), ilhas com 32 triângulos cada, 3 árvores + 2 rochas por ilha e avatar com corpo/cabeça icosaédrica. `lib.rs` intacto (5 testes preservados).
- **Correção B0004**: `Visibility::default()` no pai do avatar — sem isso os filhos ficavam invisíveis conforme doc oficial Bevy. `Transform::IDENTITY` nos spawns sem transform.
- **Inspeção visual da SE confirmada (2026-11-21T04:33Z)**: imagem anexada mostra terreno irregular triangulado, 4 ilhas com taludos/cores, árvores/rochas e avatar low-poly com HUD. Resolve o `[NV]` de visual do ciclo 027 (SC-005). Captura de agente via `spectacle -b -n -f` funciona em Wayland (não mais "imagem preta" via Xwayland).
- **Regra da janela reforçada pela SE (2026-11-21T04:33Z)**: agente SEMPRE usa `--minimizado` em dev/debug/teste/validação/segundo plano. **NUNCA** abrir janela normal enquanto a SE trabalha no notebook; janela normal só sob pedido explícito e momentâneo. Registrada em `AGENTS.md` §Development Commands/§Testing & QA.

## Anteriores — 2026-11-21T01:26Z (4 itens da SE entregues)

- **Ciclos 023–025 mesclados** (PRs #29, #30, #31). Stack Bevy 0.20.1 + Lightyear 0.31 (ADR-004), Rust 1.99.1, 5 crates. Total 31 PRs mesclados, 0 abertos.
- **Item 1** — cliente greybox jogável: `Camera2d`, avatar WASD, 4 ilhas geométricas, painel de texto; janela inicia **minizada** por pedido da SE. Binário executado 8s com GPU Vulkan e sem erro; inspeção visual do conteúdo **[NV]** (Wayland/KDE, captura da ponte Xwayland preta).
- **Item 2** — duas partidas consecutivas com cliente modificado (GDD:1567) no corredor determinístico, com 3 divergências registradas no Núcleo.
- **Item 3** — instrumentação no Núcleo + 20 partidas com métricas da §17; relatório em `docs/evidencias/metricas-20-partidas-2026-11-21.md`. Números de simulação determinística, não de partidas humanas.
- **Item 4** — exportação versionada, `COPYRIGHT.txt` MIT e DCO (`Signed-off-by`) no commit. **Assinatura GPG [NV]**: não há chave no ambiente; gerar exige autorização da SE.
- **DEFER (itens 5/6)** — dois servidores com Módulos diferentes/queda do servidor de referência e servidores comunitários/forks publicados.


**Validação visual confirmada pela SE (2026-11-21T01:57Z):** o cliente greybox abre, movimenta e, ao passar sobre as ilhas, identifica a região no painel. Observação direta da SE — não reexecutada nem inferida por agente. Resolve o `[NV]` anterior sobre inspeção visual do greybox (capturas de agente via ponte Xwayland continuam limitations técnicas, não do jogo).
**Regra operacional da janela (SE, 2026-11-21):** rodar o cliente **normal** (sem flag) somente quando a SE solicitar; durante inspecao, debug, testes e validacao de agente, iniciar com `--minimizado`. Registrada em `AGENTS.md` §Development Commands e §Testing & QA.
- **Verificação:** 5/5 gates do alvo PASS, `verify.sh` ALL STAGES OK, 34 testes nextest, 31 CI `success` (verificado em 01:26Z).

## Anteriores — 2026-11-21T00:22Z (prioridade da SE redefinida)

- **Alvo agora:** MVP jogável **single-player** que prove a tese: (1) cliente greybox jogável (main scene, câmera, ilhas geométricas); (2) duas partidas consecutivas, uma com cliente modificado (GDD:1567); (3) instrumentação no Núcleo + 20 partidas com as métricas da §17; (4) exportação de conta/personagem, `COPYRIGHT.txt` e commits assinados (GDD §15.9).
- **DEFER explícito:** (5) dois servidores com Módulos diferentes e teste de queda do servidor de referência (GDD:50–53); (6) servidores comunitários e forks publicados — dependem de outras pessoas, não de código.
- **Reorientação:** o ciclo 023 anterior (servidor Lightyear) foi cancelado antes do commit; seus artefatos untracked foram removidos. Gates restaurados: 5/5 PASS e `verify.sh` ALL STAGES OK. Histórico Git preservado até o ciclo 022 (PR #28).
- **Stack mantida:** Bevy 0.20.1 + Lightyear 0.31 (ADR-004); rust-toolchain 1.99.1; crates `contratos` e `sim` mesclados. Cliente greybox entra como próximo ciclo, não servidor isolado.

## Anteriores — 2026-11-20T23:52Z (ciclo 020 mesclado; PR #26)

- **Âncora:** `.specify/feature.json` → `specs/020-engines-rust`; branch `feature/020-engines-rust`; PR #26 `MERGED` em `dev` às 23:52:56Z, check `gates` SUCCESS observado ao vivo. Total 26 PRs mesclados, 0 abertos.
- **Entrega:** `docs/AVALIACAO-ENGINES-RUST.md` (10 opções, 10 critérios C1–C10 com Σ=100%, matriz Score/Fase 0, 32 linhas de evidência, spikes A/B/C) e 5 relatórios em `docs/avaliacao-engines/pesquisa/`. Godot 82,6 ADOPT inalterado; Bevy+Lightyear 77,1 ADAPT só como padrões em GDScript; Fyrox/macroquad/ggez/Rapier REJECT; Ambient/gdext DEFER. ADR-001 não reaberta.
- **Protocolo:** factory HEAD `b1deab15` lido como fonte; specs 019/040; hosts restritos à allowlist (github.com); cobertura idiomática real = inglês; `[UNVERIFIED — fetch skipped]` para sites externos. Correções registradas no converge: Fyrox 65,2 vs 62,6, O10 derivada, C6 proxy, cobertura linguística.
- **Verificação:** 5/5 gates PASS (`spec_dirs=20`, `files=20`, `converge files=3 baselined=3` via bootstrap do próprio gate); `make check` e `make test-rede-e2e` permanecem exit 0 (estado técnico prévio, sem alteração de código).
- **[NV] remanescentes:** benchmark pareado Godot vs Bevy+Lightyear, reconexão Rust, migração de toolchain, sites fora da allowlist, conexão UDP externa/NAT, lobby, 5v5, deploy e serviços remotos.

## Anteriores — 2026-11-20T11:52Z (ciclo 019 mesclado; MVP fechado)

- **Âncora:** `.specify/feature.json` → `specs/019-tela-resultado`; branch `feature/019-tela-resultado`; PR #25 `MERGED` em `dev` às 11:52:26Z, check `gates` SUCCESS observado ao vivo. Total 25 PRs mesclados, 0 abertos.
- **Entrega:** `nucleo/apresentacao/tela_resultado.gd` — componente `Control` programático, sem `.tscn` e sem `main scene`; estado inicial `AGUARDANDO` e `VITORIA` somente se `evento="vitoria_ilha_central"` e `declarada_por="servidor"`. `tests/test_tela_resultado.gd` com 19 `PASS`.
- **Ciclo completo:** intake → research → problem → concept → decision (`go`) → specify (4 clarifications) → plan → checklist → tasks → analyze READ-ONLY → implement → converge append-only → R4 → R7 `1.0.0`, sem fase pulada. Três corretivas registradas no converge.
- **[NV] IANA resolvido:** CSV oficial consultado em 2026-11-20T11:38:06Z; nenhuma entrada `7777/tcp` ou `7777/udp`. Porta livre no registro — marcador informativo fechado, sem afirmar disponibilidade em rede.
- **Verificação:** 19 `PASS` tela + 167 `PASS` em 12 suítes, 0 `FAIL`; `make check` exit 0; 5/5 gates PASS (`spec_dirs=19`, `converge files=2 baselined=2`); bootstrap do baseline executado pelo próprio gate.
- **[NV] restantes:** NAT/Internet, lobby, 5v5/escala de produção, renderização visual inspecionada, deploy, Postgres/Coolify remotos, `pgmq`, federação, IAM remoto, chaves do jogador e aprovador humano (não exigido pela regra atual).

## Anteriores — 2026-11-20T11:34Z (ciclo 018 mesclado; PR #24)

- **Âncora:** `.specify/feature.json` → `specs/018-iam-adapter-local`; branch `feature/018-iam-adapter-local`; PR #24 `MERGED` em `dev` às 11:34:04Z, check `gates` SUCCESS observado ao vivo. Total 24 PRs mesclados, 0 abertos.
- **Entrega:** `nucleo/iam/iam_interface.gd` (4 métodos) e `nucleo/iam/iam_adapter_local.gd` (determinístico, em processo, sem servidor/segredo/credencial) + `tests/test_iam_adapter_local.gd` com 36 `PASS`. ADR-003 e contrato de arquitetura inalterados.
- **Ciclo completo:** intake → research → problem → concept → decision (`go`) → specify (4 clarifications) → plan → checklist → tasks → analyze READ-ONLY → implement → converge append-only → R4 → R7 `1.0.0`. Nenhuma fase pulada.
- **Verificação:** 36 `PASS` IAM + 131 `PASS` em regressão, 0 `FAIL`; `make check` exit 0; 5/5 gates PASS (`spec_dirs=18`, `files=18`, `converge files=1 baselined=1`). Bootstrap do baseline de converge executado pelo próprio gate (`--bootstrap`).
- **[NV] restantes:** IAM remoto, login obrigatório, chaves do jogador, NAT/Internet, lobby, 5v5, escala de produção, UI de resultado, deploy, Postgres/Coolify remotos, `pgmq`, federação e aprovador humano (não mais necessário para merge sob a nova regra).

## Anteriores — 2026-11-20T10:58Z (diretrizes da SE)

- **Governança:** check CI/CD verde observado autoriza merge autônomo em `dev`/`main` via `gh`, **sem aprovação humana** (`.specify/memory/constitution.md:22`, `AGENTS.md:60`). PRs #13–#22 aprovados retroativamente pela autorização da SE. Se o CI não inspirar confiança, o próximo 80/20 **imediato** é reforçá-lo.
- **Identidade:** Zitadel substituído por **IAMAdapter / IAMInterface** (ADR-003 + contrato em `docs/architecture/iam-interface.md`). Nenhum SDK concreto no domínio; adaptador local para solo; provedor real remoto **[NV]**.
- **Escopo:** **solo/single** confirmado pela SE — sem 5v5, sem lobby e sem NAT/Internet nesta fase. Validação do MVP pela SE com `docs/ROTEIRO-TESTE-SOLO.md` e `tests/roteiro_solo.sh`.
- **Técnico (10:05:42Z):** 39/39 caminhos, 18/18 critérios MVP, 5 gates PASS, `make check` e `make test-rede-e2e` exit 0, 131 `PASS`, 22 PRs mesclados, 15 CI `success`.
- **[NV] restantes:** NAT/clientes externos, lobby, 5v5/escala de produção, UI de resultado, deploy, Postgres/Coolify remotos, IAMAdapter remoto, `pgmq`, federação forte e registro IANA da porta 7777 (informativo).

## Anteriores — 2026-11-20T10:05Z (MVP completo; 22 PRs mesclados)

- **Ciclos:** 017/017 com R1 `go`, R4 aprovado, R7 `1.0.0`. PRs #13–#22 mesclados em `dev`; total 22 PRs `MERGED`, 0 abertos; 15/15 execuções CI `success` (verificado ao vivo via `gh`).
- **Critérios MVP §16.4:** 18/18 marcados no GDD `16.7`, incluindo UDP real entre dois processos (ciclo 017). 39/39 caminhos canônicos presentes.
- **Verificação final (10:05:42Z):** 5/5 gates PASS (`spec_dirs=17`, `tasks=222`, `cycles=0`); `make check GODOT=<binário>` exit 0 (5 `OK` + `COMPAT_OK`); `make test-rede-e2e` exit 0 (`SERVIDOR_PRONTO`, `join_accept`/`COMANDO_ACEITO` para 2 clientes); 131 `PASS` em 11 suítes, 0 `FAIL`.
- **Evidência:** `docs/progress/evidence.csv` — `EV-20261120-008` UDP real agora `PASS`; `EV-20261120-009` mantém **[NV]** de NAT/clientes externos.
- **[NV] remanescentes:** NAT traversal e clientes na Internet pública; lobby/matchmaking; partidas 5v5 e escala de produção (6 ilhas/20 s); cena de UI de resultado; deploy/publicação; Postgres/Coolify remotos, Zitadel e `pgmq`; federação forte; aprovador humano distinto.

## Anteriores — 2026-11-20T03:21Z (fatia 80/20 CE-1..CE-5 concluída)

- **Ciclos:** 012/012 com R1 `go`, R4 aprovado e R7 `1.0.0`. PRs #13 (008), #14 (009), #15 (010), #16 (011) e #17 (012) `MERGED` em `dev`; total 17 PRs mesclados, 0 abertos; 12/12 execuções CI `success` (verificado ao vivo via `gh`).
- **Entrega da fatia:** contrato versionado, servidor headless com snapshots e validação, Ilha Meio, gate de compatibilidade e `make check` com evidência auditável. `make check GODOT=<binário real>` exit 0: 5 `OK` + `COMPAT_OK`, 0 `FAIL`.
- **Gates (03:21:31Z):** 5/5 PASS (`spec_dirs=12`, `tasks=222`, `cycles=0`, `0 erros`). Inventário: 12 specs, 12 validations, 12 releases, 47 docs Markdown.
- **Evidência:** `docs/progress/evidence.csv` com 9 colunas, 8 linhas (7 `PASS` + 1 `NAO_VERIFICADO` para UDP real); registro datado em `docs/progress/2026-11-19-ciclo-80-20.md`.
- **GDD:** `### 16.7 Checklist de implementação` com CE-1..CE-5 marcados; critérios MVP restantes (Ilha Topo/Inferior, funções, vitória Central) permanecem `[ ]`.
- **[NV] remanescentes:** conexão UDP real entre clientes; Ilha Topo/Inferior, Artesão/Guerreiro e vitória da Ilha Central; deploy/publicação; Postgres/Coolify remotos, Zitadel, `pgmq`; federação forte; aprovação humana distinta. Instalação/execução do Godot e status remoto/CI/merge **não são mais [NV]** — verificados ao vivo.

## Anteriores — 2026-11-20T03:09:54Z (ciclo 009 mesclado; PR #14)

- **Âncora:** `.specify/feature.json` → `specs/009-servidor-validacao` (pré-merge); branch `feature/009-servidor-validacao`; commit `b918515` (20 arquivos, 579 inserções), PR #14 `MERGED` em `dev` às 03:09:54Z, check `gates` SUCCESS observado ao vivo.
- **Entrega:** `Mundo` 30 Hz, `ServidorAutoritativo` ENet/UDP com handshake, snapshots 20 Hz, `ValidacaoComandos`, `handle_command`, `hash_estado`; 4 suites Godot = 39 `PASS`, 0 `FAIL`; `SERVIDOR_PRONTO porta=7777`.
- **Correções reais ao plano:** `sha256_string()` inexistente → `HashingContext`; acumulador 30→20 com deriva → tolerância; arranque headless → `Engine.get_main_loop().get_multiplayer()`. Registradas no R4.
- **Gates (03:08:52Z):** 5/5 PASS (`spec_dirs=9`, `tasks=222`, `cycles=0`); `pytest -q` = exit 5 (N/A); `check_production_gate.py` N/A por 0.a.
- **GDD:** `### 16.7 Checklist de implementação` inserida após 16.6, com marcação conservadora (CE-1 concluído; CE-2 parcial — conexão UDP real **[NV]**; CE-3..CE-5 não implementados).
- **Dívidas:** 20/39 caminhos canônicos presentes; Ilha Meio, manifesto, `Makefile`, `evidence.csv` pendentes; deploy/serviços remotos/federação **[NV]**.

## Anteriores — 2026-11-20T02:02Z (ciclo 008 concluído, PR #13 aberto)

- **Âncora:** `.specify/feature.json` → `specs/008-nucleo-contrato`; branch `feature/008-nucleo-contrato`; HEAD `f5d9634` (commit `feat(nucleo): cria contrato versionado e Modulo de exemplo`, 20 arquivos, 489 inserções).
- **Entrega:** Núcleo (`Protocolo`, `CarregadorModulo`), Módulo de exemplo (11 campos, hash `b2c11e6d…d746`, 218 bytes) e `tests/test_contrato.gd` — 16 `PASS`, `OK test_contrato`, exit 0 com Godot `4.7.2.stable.official.ed1daf0bf` executado localmente.
- **R1/R4/R7:** `go` em `.specify/assessments/nucleo-contrato/decision.md`; R4 aprovado; R7 `1.0.0`. Analyze READ-ONLY corrigiu 3 divergências de escopo (39→14 caminhos) na fonte.
- **Gates (02:02:49Z):** 5/5 PASS (`spec_dirs=8`, `tasks=222`, `cycles=0`, `0 erros`); `pytest -q` = exit 5 (N/A); `check_production_gate.py` N/A por Bloco 0.a.
- **Remoto verificado ao vivo:** PR #13 `OPEN` para `dev`, check `gates` `SUCCESS` (`44657956734`, 02:02:53Z). **Merge não realizado** — exige aprovador distinto e revisão deliberada (Bloco 7). PRs #1–#12 permanecem `MERGED`.
- **Dívidas:** 25/39 caminhos canônicos pendentes das Tasks 2–6 (`make check`, `manifesto.json`, servidor, Ilha, `evidence.csv`); deploy/serviços remotos/federação **[NV]**.

## Anteriores — 2026-11-20T01:42Z (auditoria com verificação remota ao vivo)

- **Atualizado em**: 2026-11-20T01:42Z — `date -u` no início da sessão; HEAD local `2af7537`, branch `docs/estado-autorizacoes-2026-11-20`.
- **Remoto verificado ao vivo (`gh`, somente leitura)**: `visibility=PUBLIC`, default branch `main`; 12 PRs `MERGED` (#1–#12), 0 abertos; 10/10 execuções `deterministic-gates` `completed/success`; proteção de `dev` com `strict=true`, `contexts=["gates"]`.
- **Gates locais reexecutados**: 5/5 PASS (`spec_dirs=7`, `tasks=222`, `cycles=0`, `0 erros`); `pytest -q` = `no tests ran` (exit 5, N/A); `command -v godot` = AUSENTE no PATH nesta sessão (instalação registrada em ciclo 006 permanece documental **[NV]** quanto à execução agora).
- **Progresso apurado**: 7/7 ciclos com R4/R7; 89 FRs; 222/222 tarefas `[X]`; 63 SCs; ciclo 80/20 com 0/39 caminhos canônicos, 0 testes, 0 `Makefile`/`manifesto.json`/`evidence.csv`. Nenhum percentual de conclusão é declarado (portaria 80/20).
- **Pesquisa externa datada**: três notas com fontes primárias em `docs/research/` (Godot 4.7.2 confirmado por fonte oficial; ADR-001 mantida; envelope de fio próprio; correções P0/P1 registradas em `ROADMAP.md` §2A).
- **Bloqueios remanescentes**: publicação/deploy externo não autorizado; Postgres/Coolify remotos, Zitadel e `pgmq` **[NV]**; federação forte **[NV]**. Ver `OBJETIVO.md` §§2A–2B e `ROADMAP.md` §5.

## Anteriores — 2026-11-20T01:14:03Z (autorizações executadas até o limite seguro)

- **Atualizado em**: 2026-11-20T01:14:03Z — PRs #1–#11 mesclados em `dev`; HEAD remoto `05d38b8`. Âncora: `.specify/feature.json` → `specs/007-postgres-local-validacao`.
- **Repositório**: `visibility=PUBLIC` (00:26:47Z); CI `.github/workflows/ci-gates.yml` com execuções `success` e check `gates`; proteção de `dev` aplicada (`required_checks=["gates"]`, `strict=true`, sem force-push/deleção).
- **Godot 4.7.2**: instalada da release oficial com SHA512 de 128 hex idêntico ao `SHA512-SUMS.txt` (`CHECKSUM_OK`, 00:43:52Z); binário `4.7.2.stable.official.ed1daf0bf`. Benchmark headless sintético 600 ticks × 64 entidades: mediana 37,48 µs/tick em 7 amostras (mín 22,71; máx 42,95) — carga sintética, **não** 5v5 real.
- **Postgres**: validado localmente em container descartável `postgres:16-alpine` → 16.15; JSONB/GIN e privilégio mínimo provados; UPDATE negado ao papel da aplicação; container removido (0 remanescentes). Remote/Coolify/Zitadel/`pgmq` permanecem **[NV]**.
- **Ciclos concluídos**: 001, 002, NV, 003, 004, 005 (CI/proteção), 006 (Godot/benchmark), 007 (Postgres local) — todos com R1 go, R4 aprovado, R7 1.0.0 e PR mesclado.
- **Gates locais**: `sdd-completeness PASS (7/0/0)`, `work_order_dag PASS (222 tarefas/7 features)`, `task-id-uniqueness PASS`, `converge-append-only PASS`, `hub_docs_gate PASS`. `pytest`/`check_production_gate` N/A por Bloco 0.a.

### [NV] remanescentes — bloqueio real

- **Publicação/deploy externo**: não autorizado nesta rodada — permanece **[NV]**.
- **Postgres/Coolify remotos e Zitadel**: autorizados, mas credenciais e instância ficam fora do alvo (`MDMV/.tokens/` e topologia do Gru). Nenhuma credencial foi lida/copiada nesta sessão; sem acesso remoto verificável no alvo. **[NV]** — exige intervenção/fornecimento de credencial no escopo do projeto.
- **`pgmq`**: extensão não verificada no ambiente local; permanece **[NV]**.

### Próximo 80/20 (vivo)

1. ~~Corrigir documentalmente o GDD (N3 e contradição CI)~~ — **CONCLUÍDO no ciclo 002**.
2. Instalar Godot 4.7.2 e validar a suíte headless — exige download e autorização de dependência (não executado).
3. Gate CI remoto (GitHub Actions) — nenhum check reportado nos PRs #1–#3; exige configuração e verificação ao vivo.

## Anteriores — registros pré-resolução (Ciclos 001 e 002, até 2026-11-19T22:38:57Z)

- **Atualizado em**: 2026-11-19T22:38:57Z — Ciclo 002 (`emenda-gdd-adrs`) concluído; branch `feature/002-emenda-gdd-adrs`, HEADbase `723ef49` (PR #2 ainda aberto, sem merge).
- **Âncora atual**: `.specify/feature.json` → `specs/002-emenda-gdd-adrs`. Ciclo 001 permanece fechado e rastreável.
- **Data original do registro**: 2026-11-19T21:46:45Z
- **Âncora anterior**: `specs/001-excecao-linguagem-licenca-nucleo`
- **Ciclo anterior**: 001 — exceção de linguagem e licença MIT-only do Núcleo (R1 `go`, R4 aprovado, R7 1.0.0)
- **Branch anterior**: `feature/001-excecao-linguagem-licenca-nucleo` (sem merge)
- **HEAD base original**: `6e25758` (`main`); factory HEAD como fonte: `b1deab15f482dd85871cd6c6a857ad710b89e2a6`
- **Gate autoritativo do alvo**: `scripts/ci/` local; `check_production_gate.py --check` é N/A por decisão de governança do Bloco 0.a (factory é fonte, não autoridade)

## Gates locais (execução final)

| Comando | Saída |
|---|---|
| `python3 scripts/ci/check_sdd_completeness.py` | PASS (spec_dirs=1, gaps=0, baselined=0) |
| `python3 scripts/ci/check_work_order_dag.py` | PASS (files=1, tasks=35, cycles=0) |
| `python3 scripts/ci/check_task_id_uniqueness.py` | PASS (duplicates=0) |
| `python3 scripts/ci/check_converge_append_only.py` | PASS (files=0) |
| `python3 scripts/ci/hub_docs_gate.py` | PASS (0 erros, 0 avisos) |
| `python3 -m pytest -q` | N/A — `no tests ran` (exit 5); sem suíte no alvo |
| `python3 scripts/ci/check_production_gate.py --check` | N/A — arquivo ausente por decisão 0.a (exit 2 ≠ RED) |

## Dívidas / pendências

1. `docs/governance/sdd-completeness-baseline.json` não materializado (evitar chaves de specs da factory).
2. Aprovação humana dos ADR-001/ADR-002 pendente; estado dos ADRs é `Pendente de aprovação`.
3. `docs/specs/2026-11-19-ciclo-80-20-omoba.md` e `docs/plans/...` permanecem como ciclo de produto; o ciclo 001 é de governança e não os altera.
4. `docs/GDD - Insurgência.md` ainda registra N3 (MIT vs AGPL) e "CI desde o dia 1"; ADR-001/002 decidem localmente, mas a correção documental do GDD fica para ciclo posterior.
5. `checklists/adr-quality.md` tem 40 itens `[ ]` sob revisão humana de requisitos (não bloqueia a implementação conforme portaria reconciliada).
6. Nenhuma engine, código, CI, telemetria ou banco materializado neste ciclo — por escopo, não por omissão.

## [NV] — não verificado ao vivo

- PR #2 **observado ao vivo** via `gh pr view` em 2026-11-19T21:48:26Z: `state=OPEN`, `base=dev`, `head=feature/001-excecao-linguagem-licenca-nucleo`, `mergeable=MERGEABLE`, `isDraft=false`, `statusCheckRollup=[]` (nenhum check reportado). URL: https://github.com/lfgranja/insurgencia/pull/2. Nenhum merge realizado.
- PR #3 **observado ao vivo** via `gh pr view` em 2026-11-19T22:41:43Z: `state=OPEN`, `base=feature/001-excecao-linguagem-licenca-nucleo` (empilhado; redirecionar para `dev` após o merge do PR #2), `head=feature/002-emenda-gdd-adrs`, `mergeable=MERGEABLE`, `statusCheckRollup=[]`. URL: https://github.com/lfgranja/insurgencia/pull/3. Nenhum merge realizado.
- CI checks remotos, merge, proteções de branch e aprovações no GitHub: **[NV]** — nenhuma verificação ao vivo além do estado do PR acima.
- Estado da árvore de trabalho da factory (registrada apenas como fonte, nunca modificada).

## Próximo 80/20 (fora deste ciclo)

1. ~~Corrigir documentalmente o GDD (N3 e contradição CI) com base nos ADRs~~ — **CONCLUÍDO no ciclo 002** (7 passagens emendadas); mantido como histórico.
2. Instalar Godot 4.7.2 e validar a suíte headless — exige download e autorização de dependência.
3. Gate CI remoto (GitHub Actions) — exige autorização e verificação ao vivo.

## 2026-11-23T02:45Z — decisão 80/20 do ciclo 040 (antes da implementação)

**Sessão**: `20261123T024300Z-barricada-deterministica` · **Título**: `insurgencia - barricada deterministica de materiais`. Critério `impacto × confiança × facilidade ÷ risco`, escala 1–5, denominador **625**.

| Candidato | I | C | F | R | Pontuação |
|:--|--:|--:|--:|--:|--:|
| Construir barricada (custo 20, 45 ticks, 200 PV, 360 ticks, máx 2) | 5 | 5 | 4 | 4 | **400/625** |
| Ponte provisória | 3 | 3 | 3 | 4 | 108/625 |
| Combate/Fôlego (valores `[HIPÓTESE]`) | 4 | 2 | 2 | 3 | 48/625 |
| Servidor + Lightyear (dep ausente, docs.rs 0.31 falha) | 5 | 2 | 1 | 1 | 10/625 |

**Escolha**: `construir_barreira`. É o primeiro destino canônico dos Materiais introduzidos no ciclo 039, tem valores tabelados no GDD (§9.3, §10.3), não exige protocolo/Cargo novo e produz efeito verificável no core determinístico e no HUD. Netcode fica habilitado, mas não é o nº 1. R6 permanece **N/A** por constituição v1.2.2 (dívida de automação registrada).

## 2026-11-23T03:54Z — decisão 80/20 do ciclo 041 (antes da implementação)

**Sessão**: `20261123T035400Z-coleta-jogavel` · **Título**: `insurgencia - coleta jogavel no cliente`. Critério `impacto × confiança × facilidade ÷ risco`, escala 1–5, denominador **625**.

| Candidato | I | C | F | R | Pontuação |
|:--|--:|--:|--:|--:|--:|
| Coleta jogável no cliente (tecla C + auto-avanço) | 5 | 5 | 5 | 4 | **500/625** |
| Corrigir comentário de `Comando.destino` | 2 | 5 | 5 | 5 | 250/625 |
| Ponte provisória | 3 | 3 | 3 | 4 | 108/625 |
| Servidor + Lightyear | 5 | 2 | 1 | 1 | 10/625 |

**Escolha**: `coleta-jogavel`. O ciclo 040 entregou barricada e HUD, mas o espelho local começa com 0 Materiais e não tem como coletar: a cadeia jogável está incompleta. A correção do comentário de `destino` entra no mesmo ciclo por ser trivial e adjacente. R6 continua **N/A** por constituição v1.2.2.

## 2026-11-23T04:30Z — decisão 80/20 do ciclo 042 (antes da implementação)

**Sessão**: `20261123T043000Z-servidor-headless` · **Título**: `insurgencia - servidor headless deterministico`. Critério `impacto × confiança × facilidade ÷ risco`, escala 1–5, denominador **625**.

| Candidato | I | C | F | R | Pontuação |
|:--|--:|--:|--:|--:|--:|
| Servidor headless determinístico (stdin → ticks → hash) | 4 | 4 | 4 | 4 | **256/625** |
| Dívida documental restante | 2 | 5 | 5 | 5 | 250/625 |
| Combate/Fôlego (`[HIPÓTESE]`) | 4 | 2 | 2 | 3 | 48/625 |
| Rede com Lightyear (dep ausente) | 5 | 2 | 1 | 1 | 10/625 |

**Escolha**: `servidor-headless`. É o maior ganho de autoridade sem dependência externa: um binário que possui `Mundo`, consome comandos de entrada determinística e emite hash por tick. Prepara o caminho para rede sem introduzir Lightyear, async ou sockets neste ciclo. R6 permanece **N/A** por constituição v1.2.2.

## 2026-11-23T05:47Z — decisão 80/20 do ciclo 044 (antes da implementação)

**Sessão**: `20261123T054700Z-defesa-barricada` · **Título**: `insurgencia - defesa de barricada`. Critério `impacto × confiança × facilidade ÷ risco`, escala 1–5, denominador **625**.

| Candidato | I | C | F | R | Pontuação |
|:--|--:|--:|--:|--:|--:|
| Defesa de barricada → +1 autogestão/10 s | 4 | 4 | 4 | 4 | **256/625** |
| Súditos/Propaganda (maioria `[HIPÓTESE]`) | 4 | 2 | 2 | 3 | 48/625 |
| Ponte provisória | 3 | 3 | 3 | 4 | 108/625 |
| Rede (bloqueada por ADR-004 até decisão da SE) | 5 | 2 | 1 | 1 | 10/625 |

**Escolha**: `defesa-barricada`. GDD §7.1:306 dá recompensa canônica de +1 ponto de autogestão a cada 10 s de barricada intacta, e o ciclo 040 já entregou a barricada. Nenhuma mudança de stack, dependência ou protocolo. Protótipo usa o dono da barricada como defensor no mesmo ponto; papéis Guerreiro/Artesão ficam registrados como simplificação escopo. R6 permanece **N/A** por constituição v1.2.2.

## 2026-11-23T06:25Z — decisão 80/20 do ciclo 045 (antes da implementação)

**Sessão**: `20261123T062500Z-ponte-provisoria` · **Título**: `insurgencia - ponte provisoria deterministica`. Critério `impacto × confiança × facilidade ÷ risco`, escala 1–5, denominador **625**.

| Candidato | I | C | F | R | Pontuação |
|:--|--:|--:|--:|--:|--:|
| Ponte provisória (15 Materiais, 60 PV, 45 s) | 3 | 3 | 3 | 4 | **108/625** |
| Súditos/Propaganda | 4 | 2 | 2 | 3 | 48/625 |
| Combate/Fôlego | 4 | 2 | 2 | 3 | 48/625 |
| Rede (bloqueada por ADR-004) | 5 | 2 | 1 | 1 | 10/625 |

**Escolha**: `ponte-provisoria`. É o próximo recurso canônico implementável sem nova stack: GDD §9.3:475,483 fixa custo 15 Materiais e §8.4:407 fixa 60 PV e 45 s de duração; o atalho de 8 s depende de mapa/ilhas e fica fora de escopo, registrado como limitação. R6 continua **N/A**.

## 2026-11-23T06:58Z — decisão 80/20 do ciclo 046 (antes da implementação)

**Sessão**: `20261123T065800Z-suditos` · **Título**: `insurgencia - suditos e propaganda`. Critério `impacto × confiança × facilidade ÷ risco`, escala 1–5, denominador **625**.

| Candidato | I | C | F | R | Pontuação |
|:--|--:|--:|--:|--:|--:|
| Súditos/Propaganda (4 s de exposição, 3 s de reversão) | 4 | 2 | 2 | 3 | **48/625** |
| Combate/Fôlego | 4 | 2 | 2 | 3 | 48/625 |
| Rede (bloqueada por ADR-004) | 5 | 2 | 1 | 1 | 10/625 |

**Escolha**: `suditos`. A regra de aceitação GDD §9.2:464 (4 s de Propaganda interrompe ataque a estruturas; dano de jogador reverte em 3 s) é verificável mesmo com spawn/controle de ilha ainda `[HIPÓTESE]`. Valores de spawn, raio e função do Súdito ficam fora de escopo e registrados como hipóteses. R6 continua **N/A**.

## 2026-11-23T07:35Z — decisão 80/20 do ciclo 047 (antes da implementação)

**Sessão**: `20261123T073500Z-combate-folego` · **Título**: `insurgencia - combate e folego`. Critério `impacto × confiança × facilidade ÷ risco`, escala 1–5, denominador **625**.

| Candidato | I | C | F | R | Pontuação |
|:--|--:|--:|--:|--:|--:|
| Combate/Fôlego (`atacar_forte`) | 4 | 2 | 2 | 3 | **48/625** |
| Rede (bloqueada por ADR-004) | 5 | 2 | 1 | 1 | 10/625 |

**Escolha**: `combate-folego`. Única frente de produto restante sem mudança de stack: GDD §10.1 define Fôlego 100, regeneração 10/s fora de combate e 5/s em combate, todos rotulados `[HIPÓTESE]`; a spec deve registrá-los como escolhas de protótipo, não dogmas canônicos. Dano e alcance também hipotéticos. R6 permanece **N/A**.

## 2026-11-23T08:18Z — decisão 80/20 do ciclo 048 (antes da implementação)

**Sessão**: `20261123T081800Z-alvo-treino` · **Título**: `insurgencia - alvo de treino jogavel`. Critério `impacto × confiança × facilidade ÷ risco`, escala 1–5, denominador **625**.

| Candidato | I | C | F | R | Pontuação |
|:--|--:|--:|--:|--:|--:|
| Alvo de treino no cliente standalone | 3 | 4 | 4 | 5 | **240/625** |
| Ilhas/condição de vitória | 4 | 2 | 2 | 3 | 48/625 |
| Rede (bloqueada por ADR-004) | 5 | 2 | 1 | 1 | 10/625 |

**Escolha**: `alvo-treino`. A ACR do ciclo 047 apontou que a tecla `Q` gera um comando válido no core, mas o cliente standalone só tem `PEER_ID=1` e nenhum alvo, deixando o ataque inerte e a dica enganosa. Um alvo de treino determinístico resolve o achado sem mudar stack, protocolo ou regra canônica; é scaffolding de protótipo, explicitamente não-canônico. R6 permanece **N/A**.

## 2026-11-23T11:15Z — decisão 80/20 do ciclo 049 (antes da implementação)

**Sessão**: `20261123T111200Z-controle-ilha` · **Título**: `insurgencia - controle de ilha por sudito`. Critério `impacto × confiança × facilidade ÷ risco`, escala 1–5, denominador **625**.

| Candidato | I | C | F | R | Pontuação |
|:--|--:|--:|--:|--:|--:|
| Controle de ilha por Súdito (10 s contínuos) | 4 | 3 | 3 | 3 | **108/625** |
| Nós de Controle + vitória completa | 4 | 2 | 2 | 3 | 48/625 |
| Papéis W/E/R + níveis | 4 | 2 | 2 | 3 | 48/625 |
| Rede (bloqueada por ADR-004) | 5 | 2 | 1 | 1 | 10/625 |

**Escolha**: `ilhas-vitoria` — subset **controle de ilha**: GDD §9.4:489,501 fixa 10 s contínuos de Súdito da Comuna e sinal `ilha_perdida` quando falta; sem mapa/rede, o protótipo trata Súditos convertidos como presentes globalmente e registra a simplificação. Nós de Controle e Resistência Ideológica ficam para o próximo ciclo. O refresh de `AGENTS.md` solicitado pelo usuário entra neste mesmo commit. R6 permanece **N/A**.

## 2026-11-23T12:50Z — decisão 80/20 do ciclo 050 (antes da implementação)

**Sessão**: `20261123T125000Z-nos-vitoria` · **Título**: `insurgencia - nos de controle e vitoria`. Critério `impacto × confiança × facilidade ÷ risco`, escala 1–5, denominador **625**.

| Candidato | I | C | F | R | Pontuação |
|:--|--:|--:|--:|--:|--:|
| Nós de Controle + Resistência + vitória | 5 | 2 | 2 | 3 | **60/625** |
| Papéis W/E/R + níveis | 4 | 2 | 2 | 3 | 48/625 |
| PVE/PNJs | 4 | 2 | 2 | 3 | 48/625 |
| Rede (bloqueada por ADR-004) | 5 | 2 | 1 | 1 | 10/625 |

**Escolha**: `nos-vitoria`. É a condição de vitória do GDD, agora factível após controle de ilha e Súditos. Todos os números (3 Nós, 100 Resistência, −30/Nó, pulso final −10, dano cap −20, 20 s por Nó) são `[HIPÓTESE]` no GDD e devem ser rotulados como protótipo. R6 permanece **N/A**.

## 2026-11-23T14:25Z — decisão 80/20 do ciclo 051 (antes da implementação)

**Sessão**: `20261123T142500Z-derrota` · **Título**: `insurgencia - derrota por timeout e reconquista`. Critério `impacto × confiança × facilidade ÷ risco`, escala 1–5, denominador **625**.

| Candidato | I | C | F | R | Pontuação |
|:--|--:|--:|--:|--:|--:|
| Derrota por timeout/reconquista | 4 | 3 | 4 | 4 | **192/625** |
| Papéis W/E/R + níveis | 4 | 2 | 2 | 3 | 48/625 |
| PVE/PNJs | 4 | 2 | 2 | 3 | 48/625 |
| Rede (bloqueada por ADR-004) | 5 | 2 | 1 | 1 | 10/625 |

**Escolha**: `derrota`. GDD §6.2:277 define derrota por relógio de 20 min ou 3 reconquistas; §9.4:489,501 já fornece perda de ilha e sinal `ilha_perdida`. A implementação reusa esses sinais e o contador de ilhas, sem mapa/rede. Números permanecem `[HIPÓTESE]`/protótipo. R6 permanece **N/A**.

## 2026-11-23T15:08Z — decisão 80/20 do ciclo 052 (antes da implementação)

**Sessão**: `20261123T150800Z-papeis-niveis` · **Título**: `insurgencia - papeis e niveis`. Critério `impacto × confiança × facilidade ÷ risco`, escala 1–5, denominador **625**.

| Candidato | I | C | F | R | Pontuação |
|:--|--:|--:|--:|--:|--:|
| Papéis + níveis + desbloqueio Q/W/E/R | 4 | 2 | 2 | 3 | **48/625** |
| PVE/PNJs | 4 | 2 | 2 | 3 | 48/625 |
| Rede (bloqueada por ADR-004) | 5 | 2 | 1 | 1 | 10/625 |

**Escolha**: `papeis-niveis`. GDD §10.1 fixa papéis materiais, nível 1–12 e desbloqueio Q no 1, W no 2, E no 3, R no 6 — todos rotulados `[HIPÓTESE]`. Implementação mínima: campo `funcao`, nível por pulso, desbloqueio de ações existentes por nível e HUD; novas habilidades W/E/R ficam para ciclo posterior. R6 permanece **N/A**.

## 2026-11-23T15:53Z — decisão 80/20 do ciclo 053 (antes da implementação)

**Sessão**: `20261123T155300Z-pnj-defensores` · **Título**: `insurgencia - pnjs defensores`. Critério `impacto × confiança × facilidade ÷ risco`, escala 1–5, denominador **625**.

| Candidato | I | C | F | R | Pontuação |
|:--|--:|--:|--:|--:|--:|
| PNJs defensores (PV + dano determinístico) | 4 | 2 | 2 | 3 | **48/625** |
| Novas habilidades W/E/R | 4 | 2 | 2 | 3 | 48/625 |
| Rede (bloqueada por ADR-004) | 5 | 2 | 1 | 1 | 10/625 |

**Escolha**: `pnj-defensores`. GDD §8.4/§8.5 descreve guardas/patrulhas com dano e PV como `[HIPÓTESE]`; o ciclo implementa entidades determinísticas com PV, ataque em alcance e reação a dano do jogador, sem mapa/rede. Novas habilidades W/E/R ficam para o próximo ciclo. R6 permanece **N/A**.

## 2026-11-23T16:11Z — fechamento do ciclo 053

**Sessão**: `20261123T155300Z-pnj-defensores` · **Título**: `insurgencia - pnjs defensores`. Roteiro **10/10 PASS** (`.specify/validations/pnj-defensores/evidence.md`); `./verify.sh` **ALL STAGES OK**, **128 testes run: 128 passed, 0 skipped**, `VERIFY_EXIT=0`; cinco gates locais PASS após bootstrap do baseline de `specs/053-pnj-defensores/converge.md` (`files=35 baselined=35`). Implementação: `Pnj`/`Mundo.pnjs`/`adicionar_pnj`/`aplicar_dano_a_pnj` com piso zero/`atacar_pnj` nível 1/`fase_ataque_pnjs` 8 dmg a cada 90 ticks em 2 m/hash/HUD `PNJs: N`/tecla `T`. Três RED corrigidos na fonte (não em expectativa): `texto_hud` <100 linhas, piso zero do dano e asserção da transição letal. R4 PASS, R7 `1.0.0-local` pronto, R6 N/A. CI/merge/promoção pendentes nesta entrada; captura visual real **[NV]**.

## 2026-11-23T16:55Z — decisão 80/20 do ciclo 054 (antes da implementação)

**Sessão**: `20261123T165500Z-analise-materialista` · **Título**: `insurgencia - análise materialista`. Critério `impacto × confiança × facilidade ÷ risco`, escala 1–5, denominador **625**.

| Candidato | I | C | F | R | Pontuação |
|:--|--:|--:|--:|--:|--:|
| Análise Materialista (E do Intelectual, marca em PNJ) | 4 | 2 | 2 | 3 | **48/625** |
| Demais W/E/R (Escudo, Carga, Oficina, Fuga etc.) | 4 | 2 | 1 | 3 | 24/625 |
| Rede (bloqueada por ADR-004) | 5 | 2 | 1 | 1 | 10/625 |

**Escolha**: `analise-materialista`. GDD §10.2:554-559 fixa E do Intelectual com nível 3, 20 Fôlego, 12 m, -25% de resistência por 5 s e não-acumulação; o corte implementa apenas a marca determinística em PNJs vivos, reaproveitando `atacar_pnj`, `DANO_ATAQUE`, `BTreeMap` e o relógio por tick, sem magia, RNG, canalização, visibilidade, mapa, protocolo ou rede. Todos os números são `[HIPÓTESE]`/protótipo. Novas habilidades W/R e as demais E ficam para ciclos posteriores. R6 permanece **N/A**.

## 2026-11-23T17:20Z — fechamento do ciclo 054

**Sessão**: `20261123T165500Z-analise-materialista` · **Título**: `insurgencia - análise materialista`. Roteiro **10/10 PASS** (`.specify/validations/analise-materialista/evidence.md`); `./verify.sh` **ALL STAGES OK**, **136 testes run: 136 passed, 0 skipped**, `VERIFY_EXIT=0`; cinco gates locais PASS após bootstrap do baseline (`files=36 baselined=36`). Implementação: `marca_ticks`/`analise_recarga_ticks`, cinco constantes `[HIPÓTESE]`, ação nível 3 com 20 Fôlego/12 m/150 ticks/450 ticks, bônus 10→12, hash, HUD `Análise: N` e tecla `E`. Três RED corrigidos na fonte (hash, helpers de validação e gate R6). R4 PASS, R7 `1.0.0-local`, R6 N/A. CI/merge/promoção pendentes nesta entrada; captura visual real **[NV]**.

## 2026-11-23T21:58Z — auditoria da realidade e backlog de fechamento (ciclo 055)

**Sessão**: `20261123T215500Z-escudo-milicia` · **Título**: `insurgencia - escudo de milicia`. **FONTE_FACTORY** `b1deab1` (`origin/dev` `1791705` [NV] capturado via `.git`; 31 paths sujos na factory — nada transplantado). **ALVO** `origin/dev=3f3b01c`, `origin/main=2acf9e5`, `HEAD` local sujo `990ab06` preservado. Worktree nova `feature/055-escudo-milicia` a partir de `origin/dev`.

**[EV] Autoridade**: `AGENTS.md:42,60,71` e constituição v1.2.2 `:66-68` fixam `./verify.sh` como gate, GitHub Actions (`gates`/`rust`, `strict=true`) como CI, `gh` como CLI e merge autônomo apenas em `dev`; promoção `dev→main` e deploy são SWE-exclusivos. Sem job de deploy em `.github/workflows/ci-gates.yml`. Superfície CLI/headless; UI Bevy sempre `--minimizado`. `check_production_gate.py`/Forgejo/`fj` da factory são N/A no ALVO.

**[EV] Fila 0.0**: `gh pr list --state open` → 0 PRs abertos; nenhum PR para `dev`/`main` a drenar ou babysitar. Worktrees/branches dos ciclos 053/054 estavam mergeados (PRs #65/#66/#68/#69 MERGED via `gh pr view`) e foram removidos com manifesto no ledger às 21:56Z. Stashes: 0. Ledger sem `active` alheio; único trabalho preservado é o checkout compartilhado sujo (31 paths não versionados/alterados), intocável.

**[EV] Gates locais no baseline** (21:58Z, HEAD `3f3b01c`): SDD completeness PASS (`spec_dirs=53 gaps=0`), DAG PASS (`files=53 tasks=576 edges=260 cycles=0`), task-id PASS (`tasks_files=53 duplicates=0`), converge PASS (`files=36 baselined=36`), hub docs PASS (`0 errors, 0 warnings`). Matriz SDD: 53 specs, 38/38 spec/plan/tasks/checklist no checkout antigo; 53 validations no head vigente; `analyze` 13, `converge` 21; `evidence.md` só nos ciclos finais. `feature.json` corrente aponta `specs/055-escudo-milicia`.

### backlog_de_fechamento (baseline único do ciclo 055)

| ID | Descrição | Tipo | Evidência | Próximo passo |
|:--|:--|:--|:--|:--|
| BF-001 | Rede autoritativa real (Lightyear ou emenda de ADR-004); sem isso não há partida entre clientes | autorização | ADR-004; sem `lightyear` em Cargo; ledger ciclo 043 `blocked` | SWE decide stack; este agente não implementa |
| BF-002a | Escudo de Milícia (W do Guerreiro): absorção determinística de 250 por 5 s, custo 25, alcance 3 m, nível 2 | implementação | GDD §10.6:687-692; nenhuma ação `escudo_milicia` em `ACOES_PERMITIDAS` | Implementar no Núcleo + cliente + 5 testes neste ciclo |
| BF-002b..v | Demais habilidades Q/W/E/R ainda não nomeadas (21 restantes) | implementação | GDD §10.2–§10.8; apenas Q, Propaganda e E da Intelectual existem | Ciclos dedicados sequenciais |
| BF-003 | PVE com mapa/rotas e spawn por ilha (hoje 4 PNJs em posições fixas) | implementação | specs/053 `Out of scope` | Módulo de mapa/rotas determinístico |
| BF-004 | Duas partidas consecutivas na stack Rust, uma com cliente modificado | capacidade | GDD §16.6; evidência só Godot legada [NV] | Orquestrador/SWE executar roteiro ao vivo |
| BF-005 | Recalibrar métricas com 20 partidas reais (as atuais são sintéticas) | implementação | `docs/evidencias/metricas-20-partidas-2026-11-21.md` | Coletar eventos reais e revisar metas |
| BF-006 | Deploy/publicação configurado e disparado por `main` | capacidade+autorização | CI sem job de deploy; SWE-exclusivo | SWE configura infra e dispara |
| BF-007 | R6 executável (adaptador/resolve-tasks) | capacidade | constituição v1.2.2 R6 fora da sequência | Criar adaptador e ratificar emenda; PARE se invocada antes |
| BF-008 | Rastreabilidade 053/054 fechada (tasks marcadas, release promovida) | implementação | ledger PRs #65/#66/#69/#70 merged | Já corrigido em `d7f4103`; manter como fechado |
| BF-009 | Infra remota/federação (Postgres/Coolify/IAM/pgmq) | autorização | OBJETIVO/ROADMAP; credenciais [NV] | SWE fornece topologia e credenciais |
| BF-010 | Assinatura GPG e Fase 5 pós-MVP | autorização+implementação | PROGRESSO; GDD §16.6 | SWE autoriza chave; ciclo documental depois |

**[NV]**: CI remoto em tempo real, deploy, credenciais, partidas jogadas, captura visual real. **[INF]**: consequências de 5v5/lobby/NAT e contagem exata das 21 habilidades restantes deduzidas do GDD.

## 2026-11-23T22:00Z — decisão 80/20 e DoD do ciclo 055 (antes da implementação)

**Sessão**: `20261123T215500Z-escudo-milicia` · **Título**: `insurgencia - escudo de milicia`. Critério normativo: `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, escala 1–5, denominador **3125**. Filtro eliminatório: comportamento observável + consumidor fora dos artefatos do ciclo.

| Candidato | I | C | Fch | E⁻¹ | R⁻¹ | Pontuação | Consumidor |
|:--|--:|--:|--:|--:|--:|--:|:--|
| `escudo-milicia` (BF-002a) | 4 | 4 | 5 | 3 | 4 | **960/3125** | jogador humano no cliente + sim determinístico |
| Mapa/rotas de PVE (BF-003) | 4 | 3 | 3 | 2 | 3 | 216/3125 | jogador/servidor |
| Rede real (BF-001) | 5 | 2 | 5 | 1 | 1 | 50/3125 — **inelegível** (autorização ADR-004) | SWE decide |
| Rastreabilidade 053/054 (BF-008) | 2 | 5 | 0 | 5 | 5 | 0 — **inelegível** (já fechado; governança) | nenhum |

**Escolha**: `escudo-milicia`. Âncora GDD §10.6:687-692 (W do Guerreiro, `[HIPÓTESE]`): 25 Fôlego, 3 m, 250 de absorção por 5 s (150 ticks), recarga 14 s (420 ticks), um alvo. O consumidor é o jogador do cliente standalone, que passa a ver `Escudo: N` e a sobreviver ao dano de PNJ/PvP de forma observável; o segundo consumidor é o próprio Núcleo determinístico, que passa a ter uma rota única de dano ao jogador com absorção. Nenhuma mudança de stack, protocolo, CI ou rede.

**DoD (0.9)**: (1) comportamento final — ação `escudo` nível 2, custo 25 Fôlego, alcance 3 m, absorção de até 250 em PvP e dano de PNJ por 150 ticks, recarga 420 ticks, sem acumulação em dois alvos, campos no hash e linha `Escudo:` no HUD; (2) consumidores nomeados — cliente Bevy (`--minimizado`) e testes de integração da sim; (3) comandos que provam — `./verify.sh` (esperado **141 testes**), cinco gates locais, roteiro 10/10 em `.specify/validations/escudo-milicia/`, CI `gates`+`rust` no head do PR; (4) backlog — **BF-002a passa a `fechado`** com evidência, sem reabrir sem regressão provada.

**R6**: `taskstoissues` permanece **N/A/bloqueado** pela constituição v1.2.2 (sem `resolve-tasks.sh`/adaptador). Não será invocado, simulado nem improvisado com `gh`; registrado como BF-007 e entregue ao SWE. **Promoção `dev→main` e deploy também são SWE-exclusivos**; este ciclo termina no escalonamento, não em merge em `main`.

## 2026-11-24T10:29Z — auditoria, backlog e decisão 80/20 do ciclo 056

**Sessão**: `20261124T102734Z-servidor-validacao` · **Título**: `insurgencia - validacao do servidor headless`. **FONTE_FACTORY** `b1deab1` (`origin/dev` `6bd3978` [EV]); ALVO `origin/dev=0bc2c25`, `origin/main=2acf9e5`. Fila 0.0: apenas PR #72 → `main`, GREEN em `gates`/`rust` no head `0bc2c25`, **não mesclado**; babysitter marcado `orphaned` por TTL vencido, escalonamento já entregue ao SWE. Worktrees 2 (compartilhada suja + esta), stashes 0; trabalho alheio untracked preservado. Gate autoritativo `./verify.sh`; CI GitHub Actions `gates`+`rust`/`strict=true`; CLI `gh`; superfície CLI/headless, sem browser-use.

**[EV] Auditoria**: 6 crates, 141 testes ancorados em `0bc2c25`. Núcleo com 13 ações em `ACOES_PERMITIDAS` (`sim:188-202`, constante privada), `ValidacaoComandos::validar` em `sim:2087` não chamada por nenhum binário, mapa de níveis em `sim:212-220`. Servidor headless (`servidor/src/main.rs:16-24`) com whitelist própria de 6 ações, parser aridade 4/6 e `exige_destino` hardcoded para 3 ações (`:83-116`), sem `ValidacaoComandos`; emite `<tick>\t<sha256>` antes de avançar (`:169-175`). `ACOES_PERMITIDAS` privada impede reuso direto. Riscos de compatibilidade mapeados: fixture `cli.rs:19` usa `coletar_materiais 1 1 0.5 0.5` inválido para o Núcleo; `mover` para `(3.5,-4)` excede 1 m; `ultima_recusa` entra no hash, então validação na fronteira não pode mutar estado.

### backlog_de_fechamento (baseline único do ciclo 056)

| ID | Descrição | Tipo | Evidência | Próximo passo |
|:--|:--|:--|:--|:--|
| BF-001 | Rede autoritativa real (ADR-004/Lightyear ausente) | autorização | ADR-004; sem `lightyear` em Cargo | SWE decide stack |
| BF-002a | Escudo de Milícia | implementação | PR #71 merged em `dev` | **fechado** |
| BF-002b..v | Demais habilidades Q/W/E/R | implementação | GDD §10.2–§10.8 | ciclos dedicados |
| BF-003 | Mapa/rotas e spawn por ilha | implementação | specs/053 `Out of scope` | módulo determinístico |
| BF-004 | Duas partidas consecutivas na stack Rust | capacidade | GDD §16.6 | executar roteiro ao vivo |
| BF-005 | Calibração com 20 partidas reais | implementação | métricas sintéticas atuais | coletar eventos reais |
| BF-006 | Deploy/publicação | capacidade+autorização | CI sem job de deploy | SWE configura |
| BF-007 | R6 executável | capacidade | constituição v1.2.2 | adaptador + emenda |
| BF-008 | Rastreabilidade 053/054 | implementação | PRs #65/#66/#69/#70 | **fechado** |
| BF-009 | Infra remota/federação | autorização | OBJETIVO/ROADMAP | SWE fornece topologia |
| BF-010 | GPG e Fase 5 | autorização+implementação | PROGRESSO/GDD §16.6 | SWE autoriza |
| **BF-011** | **Paridade de whitelist/validação do servidor headless** | **implementação/correção** | whitelist 6 vs 13; validador não chamado | **escolhido neste ciclo** |
| BF-012 | Cliente agenda `mover` em vez de injetar posição | implementação/correção | `sincronizar_sim` bypass | ciclo posterior (unit mismatch) |
| BF-013 | `contratos` consumido por binários | implementação | módulo desconectado | ciclo posterior |
| BF-014 | HUD republica `hash_estado` | implementação | cliente não chama hash | ciclo posterior |
| BF-015 | `sinalizar_*` com efeito em `fase_skills` | implementação | aceitos sem ramo | ciclo posterior |

### Decisão 80/20 — 2026-11-24T10:29Z

Critério `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**. Filtro eliminatório: comportamento observável + consumidor fora dos artefatos do ciclo.

| Candidato | I | C | Fch | E⁻¹ | R⁻¹ | Pontuação | Consumidor |
|:--|--:|--:|--:|--:|--:|--:|:--|
| `servidor-validacao` (BF-011) | 4 | 5 | 4 | 4 | 4 | **1280/3125** | usuário/automação do CLI headless |
| HUD `hash_estado` (BF-014) | 3 | 5 | 3 | 5 | 5 | 1125/3125 | jogador no cliente |
| Cliente `mover` (BF-012) | 5 | 3 | 4 | 2 | 2 | 240/3125 | jogador no cliente |
| Contratos consumidos (BF-013) | 5 | 2 | 5 | 1 | 2 | 100/3125 | protocolo/servidor |
| Rede (BF-001) | 5 | 2 | 5 | 1 | 1 | 50/3125 — **inelegível** (autorização) | SWE decide |

**Escolha**: `servidor-validacao`. O CLI headless passa a aceitar as 13 ações canônicas, deriva a exigência de `destino` do Núcleo e chama `ValidacaoComandos::validar` antes de agendar, com recusa determinística sem mutar `ultima_recusa`. Nenhuma mudança de protocolo, Cargo, CI, stack ou rede.

**DoD (0.9)**: (1) comportamento final — whitelist única derivada de `ACOES_PERMITIDAS`, `acao_exige_destino` pública no sim, validação no servidor antes do agendamento, recusa `linha N: <CodigoRecusa>` com exit 2/stdout vazia, formato `<tick>\t<sha256>` e hash inicial preservados; (2) consumidores nomeados — usuário/automação do CLI `insurgencia-servidor` e testes `crates/servidor/tests/cli.rs`; (3) comandos que provam — `cargo test -p insurgencia-servidor --test cli`, sondas `printf ... | cargo run -p insurgencia-servidor -- --ticks N`, `./verify.sh` remoto `gates`+`rust`; (4) backlog — **BF-011 passa a `fechado`**.

**R6**: N/A/bloqueado (BF-007); não será invocada, simulada nem improvisada com `gh`. Promoção `dev→main` e deploy permanecem SWE-exclusivos.

## 2026-11-24T10:49Z — fechamento do ciclo 056

**Sessão**: `20261124T102734Z-servidor-validacao` · **Título**: `insurgencia - validacao do servidor headless`. Roteiro **10/10 PASS** (`.specify/validations/servidor-validacao/evidence.md`); `cargo fmt --all` OK, `cargo check -p insurgencia-sim --tests` EXIT 0, `cargo test -p insurgencia-sim --test simulacao` **97/97**, `cargo check -p insurgencia-servidor --tests` EXIT 0, `cargo test -p insurgencia-servidor --test cli` **10/10**, inventário **146**. Cinco gates locais PASS; converge `files=38 baselined=38`. Implementação: `ACOES_PERMITIDAS` pública e `acao_exige_destino` no sim; servidor com whitelist derivada, parser por 11/2, validação antes de agendar, recusa `linha N: <CodigoRecusa>` exit 2/stdout vazia, formato tick/hash preservado. Dois placeholders corrigidos e dois artefatos históricos restaurados byte a byte. R4 PASS, R7 `1.0.0-local`, R6 N/A/bloqueado. CI/merge em `dev` e promoção/deploy **[NV]**; promoção/deploy SWE-exclusivos.

## 2026-11-24T12:15Z — auditoria, backlog e decisão 80/20 do ciclo 057

**Sessão**: `20261124T121311Z-armadilha-improvisada` · **Título**: `insurgencia - armadilha improvisada`. **FONTE_FACTORY** `b1deab1` (`origin/dev` `daa21eb` [EV]); ALVO `origin/dev=661890f`, `origin/main=2acf9e5`, checkout local sujo `990ab06`. Fila 0.0: apenas PR #72 → `main`, `gates`/`rust` success no head `661890f`, **não mesclado**; babysitter anterior marcado `orphaned` por TTL. Worktrees 2 (compartilhada + esta), stashes 0. Gate `./verify.sh`, CI GitHub Actions `gates`/`rust`/`strict=true`, CLI `gh`, superfície CLI/headless. R6 bloqueada; promoção/deploy SWE-exclusivos.

**[EV] Auditoria**: 6 crates, 146 testes. Núcleo com 13 ações, 11 com destino, hash SHA-256 canônico e validação isolada no sim; servidor valida antes de agendar; cliente não chama validador e não agenda `mover`. Backlog vigente: BF-002a/BF-008/BF-011 fechados; BF-001/BF-006/BF-007/BF-009/BF-010 inelegíveis por autorização/capacidade; BF-004 depende de execução externa. BF-014 (HUD hash) teve scoring anterior 1125/3125, mas é diagnóstico, não muda comportamento de jogo; BF-012 (mover) tem risco de unidade e é correção de plumbing; BF-003 (mapa/rotas) é amplo. BF-002b é o primeiro incremento nomeado do elenco de habilidades com âncora canônica em GDD §10.3:588-593.

### Decisão 80/20 — 2026-11-24T12:15Z

Critério `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador **3125**. Filtro: comportamento observável + consumidor fora dos artefatos do ciclo.

| Candidato | I | C | Fch | E⁻¹ | R⁻¹ | Pontuação | Consumidor |
|:--|--:|--:|--:|--:|--:|--:|:--|
| **BF-002b `armadilha-improvisada`** | 5 | 4 | 4 | 3 | 3 | **720/3125** | jogador do cliente Bevy (Artesão) |
| BF-003 mapa/rotas | 5 | 3 | 3 | 2 | 3 | 270/3125 | jogador/servidor |
| BF-014 HUD `hash_estado` | 2 | 5 | 1 | 5 | 5 | 250/3125 | jogador (diagnóstico) |
| BF-012 cliente `mover` | 4 | 3 | 3 | 2 | 2 | 144/3125 | jogador (correção de plumbing) |
| BF-013 contratos consumidos | 5 | 2 | 5 | 1 | 2 | 100/3125 | protocolo/servidor |
| BF-001 rede | 5 | 2 | 5 | 1 | 1 | 50/3125 — **inelegível** | SWE decide |

**Escolha**: `armadilha-improvisada`. Reescalonamento de BF-014 de 1125 para 250 reflete que exibir hash não muda o jogo; BF-002b entrega habilidade material de controle de área, com efeito visível no cliente e consumidor jogador. Nenhuma mudança de stack, contrato, Cargo, CI, rede ou GDD canônico.

**DoD (0.9)**: (1) comportamento final — ação `armadilha` nível 3, custo 25 Fôlego + 5 Materiais, alcance 3 m, arme 30 ticks, raio 1 m, imobilização 60 ticks, duração 1800 ticks, máximo 3 por jogador, aliados imunes por `equipe`, hash cobrindo campos/estado, HUD `Armadilhas: N`, tecla `E` com despacho por `funcao` e bloqueio de movimento local enquanto imobilizado; (2) consumidor — jogador do Artesão no cliente Bevy e testes de integração da sim; (3) comandos que provam — `cargo test -p insurgencia-sim --test simulacao`, `cargo test -p insurgencia-cliente --lib`, `./verify.sh` remoto `gates`+`rust`, roteiro 10/10; (4) backlog — **BF-002b passa a `fechado`**.

**R6**: N/A/bloqueado (BF-007); não será invocada, simulada nem improvisada com `gh`. Promoção `dev→main` e deploy permanecem SWE-exclusivos.

## 2026-11-24T12:55Z — fechamento do ciclo 057

**Sessão**: `20261124T121311Z-armadilha-improvisada` · **Título**: `insurgencia - armadilha improvisada`. Roteiro **10/10 PASS** (`.specify/validations/armadilha-improvisada/evidence.md`); `cargo fmt --all` OK, `cargo check -p insurgencia-sim --tests` EXIT 0, `cargo test -p insurgencia-sim --test simulacao` **102/102**, `cargo check -p insurgencia-cliente` EXIT 0, inventário **151**. Cinco gates locais PASS; converge `files=39 baselined=39`. Implementação: 9 constantes, `Armadilha`, `Mundo.armadilhas`, `Jogador.equipe/recarga/imobilização`, ação `armadilha` nível 3, validação, cota de 3, arme 30, imobilização 60, duração 1800, bloqueio de `mover`, hash e HUD `Armadilhas: N` com `E` por `funcao`. Três RED corrigidos na fonte (hash, import e tipo do helper). R4 PASS, R7 `1.0.0-local`, R6 N/A/bloqueado. CI/merge em `dev` e promoção/deploy **[NV]**; promoção/deploy SWE-exclusivos.

## 2026-11-24 — ciclo 058 (mirror vitoria local): implementação e evidência

- **Sessão/escopo**: `insurgencia - mirror vitoria local`, BF-003a. Worktree `.specify/queue/worktrees/impl-058-mirror-vitoria/`, branch `feature/058-mirror-vitoria-local`, âncora `HEAD = origin/dev = 1855e5c`, constituição **v1.2.2**, R1 `go`. Nota **append-only**: nenhuma seção anterior reescrita, renumerada ou removida.
- **Decisão 80/20**: **270/3125** (`5×3×3×2×3`, impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹, denominador 5⁵) para o espelho local BF-003a, contra 120/3125 (semente duplicada no cliente) e 75/3125 (HUD/`hash_estado` sem semear). Consumidores: jogador do cliente Bevy e testes de integração da sim. GDD:275 permanece **`[HIPÓTESE]`** (3 nós, 100, −30, −10, `TICKS_PROPAGANDA_NO = 600`); nenhuma regra canônica promovida ou reescrita.
- **DoD-1..DoD-4**: (1) espelho com **4 ilhas (ids 1..=4)**, **1 súdito (id 1 em `(0.0, 236.0)`)** e **3 nós**; (2) vitória local por conversão dos 3 nós via `propaganda_no`, pela rota de `tres_nos_geram_vitoria`; (3) `hash_estado()` muda ao semear e é determinístico; (4) **BF-003a fechado** e **BF-003b (mapa completo de 12 ilhas, topologia/spawning/rotas) aberto**.
- **Arquivos implementados (4)**: `crates/sim/src/lib.rs:567-585` (`POSICOES_NOS_LOCAIS`, `semear_espelho_local`), `crates/cliente/src/main.rs:597` (chamada única em `configurar` antes de `insert_resource(Simulacao(sim))`), `crates/sim/tests/simulacao.rs:4233` (`espelho_local_seed_viabiliza_vitoria_e_reflete_hash`; `tres_nos_geram_vitoria` em `:2558` preservado) e `.specify/feature.json`. Nenhuma mudança em contratos, `PROTOCOL_VERSION`, Cargo, GDD, CI, stack ou rede.
- **Comandos/saídas observados pelo orquestrador (verbatim)**: `cargo test --locked -p insurgencia-sim --test simulacao` → **`103 passed (1 suite, 0.28s)`**; `cargo test --locked -p insurgencia-servidor --test cli` → **`10 passed (1 suite, 0.11s)`**; `cargo check --locked -p insurgencia-sim --tests` → **`Finished dev profile ... in 14.09s`**; gates `work-order-dag PASS (57 files, 622 tasks, 302 edges, 0 cycles)`, `task-id PASS (57, 0 duplicates)`, `converge PASS (39 baselined/39)`, `hub-docs PASS (0 errors, 0 warnings)`. `check_sdd_completeness` falhava apenas pela ausência de `.specify/releases/mirror-vitoria-local/release.md`, agora escrito. `cargo fmt --all` executado pelo orquestrador; `--check` pendente de reexecução.
- **Artefatos do ciclo**: roteiro de **14 passos** em `.specify/validations/mirror-vitoria-local/test-roadmap.md`, saídas em `.specify/validations/mirror-vitoria-local/evidence.md`, **R4 aprovado condicionado** em `.specify/validations/mirror-vitoria-local/validate.md` (**antes** de R7), release local `1.0.0-local` em `.specify/releases/mirror-vitoria-local/release.md` e `specs/058-mirror-vitoria-local/converge.md` como **1ª entrada append-only** (0 `missing`/`contradicts`/`unrequested`; 2 `partial` de evidência). Rastreabilidade FR-001..FR-004 ↔ SC-001..SC-004 ↔ T001..T010 (cadeia canônica de `tasks.md`), `tasks` T008 antes de `analyze` T009 (READ-ONLY).
- **Governança**: **R6/taskstoissues N/A** sob v1.2.2 — PARE se invocada, nenhuma issue simulada, nenhum `gh` improvisado. **PR #76 pertence a outro owner e não foi tocado**. Nenhum merge `dev→main`, promoção a `1.0.0` ou deploy realizado; rollback documentado = revert do único commit de feature, devolvendo HEAD a `1855e5c`, **não executado** por este agente.
- **[NV] remanescentes**: jobs remotos `gates`/`rust` no head do PR (somente o SWE confirma SHA/run; não afirmar verde sem leitura remota); `./verify.sh` completo e `cargo fmt --all -- --check`; recheck do SDD e inclusão do novo `converge.md` no baseline do gate; captura visual do HUD Bevy (build excedeu **900 s/15 min** e não há janela gráfica automatizável — SWE deve capturar em X11/GPU e anexar screenshot + carimbo a `evidence.md`); execução do rollback. Nenhum teste, gate, formatador, build, commit, push, PR, merge ou deploy executado por este agente de documentação.

## 2026-11-25T00:38:55Z — decisão 80/20 do ciclo 059 (mover validado no cliente)

**Sessão/título**: `insurgencia - mover validado no cliente`. Âncora [EV]: `origin/dev = 737b876` (PR #77 mesclado em `dev`), worktree limpa `.specify/queue/worktrees/cycle-059`, cinco gates PASS (`sdd 57/0`, `dag 57/622/302/0`, `task-id 0 dup`, `converge 40/40`, `hub 0 erros`). Fila `base=dev` vazia; único PR aberto é #76 (`dev→main`), de outro dono com babysitter ativo — intocável. FONTE_FACTORY capturada em `18be3fb3`; factory é fonte de ideias, não autoridade.

**Critério**: `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador 3125; filtro eliminatório exige comportamento observável e consumidor fora dos artefatos do ciclo. Ranking: **BF-012 144/3125** (`4×3×3×2×2`) — elegível, consumidor jogador/validação; BF-003b — o 270/3125 registrado incluía o BF-003a já fechado, e o restante depende de decisão canônica de topologia no GDD, portanto não elegível neste ciclo sem autorização; BF-013 100/3125 — **diagnóstico**, sem comportamento observável, eliminado; BF-014 250/3125 — eliminado por "exibir hash não muda o jogo".

**Escolha**: **BF-012 — WASD passa a gerar comandos `mover` validados no espelho `Simulacao(Mundo)`**, com conversão explícita pixels↔metros (`PIXELS_POR_METRO = 100`, protótipo `[HIPÓTESE]`, nenhuma regra canônica alterada). `ValidacaoComandos::validar` decide aceite antes de `agendar_comando`; `seq`/`request_id` avançam somente no aceite; `sincronizar_sim` passa a derivar a posição local do espelho, não injetar posição. Escala 260 px/s ÷ 100 = 2,6 m/s ≈ 0,087 m/tick, abaixo de `LIMITE_MOVIMENTO_M = 1.0`.

**DoD (0.9)**: (1) comportamento — avatar/HUD só avançam quando o núcleo aceita `mover`; recusa preserva posição e monotônicos; imobilização bloqueia movimento autoritativo; (2) consumidor — jogador do cliente Bevy e validação da sim/CLI; (3) comandos que provam — `cargo test --locked -p insurgencia-cliente --lib`, `cargo test --locked -p insurgencia-sim --test simulacao`, `cargo test --locked -p insurgencia-servidor --test cli`, `cargo check --locked -p insurgencia-cliente --all-targets`, `./verify.sh` remoto (`gates`/`rust`); (4) backlog — **BF-012 passa a `fechado`**; BF-003b e BF-013 permanecem abertos.

**Governança/R6**: constituição v1.2.2 mantém R6 fora da sequência executável até existir adaptador; nenhuma issue será simulada. PR #76 e deploy são SWE-exclusivos. Captura visual Bevy permanece **[NV]** (sem janela automatizável); venue para compilação pesada é GitHub Actions.

## 2026-11-25T02:23:23Z — decisão 80/20 do ciclo 060 (sincronia cooperativa)

**Sessão/título**: `insurgencia - sincronia cooperativa`. Âncora [EV]: `origin/dev = e0e8f38` (PR #78 mesclado), worktree limpa `.specify/queue/worktrees/cycle-060`, cinco gates PASS (`sdd 58/0`, `dag 58/632/311/0`, `task-id 0 dup`, `converge 41/41`, `hub 0 erros`). PR #76 (`dev→main`) está `OPEN`, `mergeable=false/dirty`, checks `gates`/`rust` pass no run `45525589489`; é SWE-exclusivo e de outro dono — intocável.

**Critério**: `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador 3125; nenhum dos três candidatos tinha score registrado, então os valores abaixo são atribuídos agora com base em evidência de código/GDD. Ranking: **BF-015a `sinalizar_sincronia` 360/3125** (`5×4×3×2×3`); BF-002c `Ato de Vandalismo` 288/3125 (`4×4×2×3×3`); BF-015b `sinalizar_alavanca` 144/3125 (`4×3×3×2×2`). Rejeitados: BF-003b (depende de topologia canônica no GDD), BF-001/006/007/009/010 (autorização), BF-004/005 (execução externa), BF-013/014 (diagnóstico).

**Escolha**: **BF-015a — dar efeito observável a `sinalizar_sincronia`**. O action já é whitelistado, não exige `destino` e passa no nível 1, mas `fase_skills` não tem ramo para ele: o comando só avança monotônicos. Implementar janela determinística de 150 ticks (5 s × 30 Hz), três peers distintos sinalizando dentro da janela → `sincronias_iniciadas += 1`, signal `sincronia_iniciada`, HUD `Sinais`/`Sincronias` e hash cobrindo o novo estado. Valores vêm de GDD §8.1/§8.3/§12.2; nenhum número é promovido a cânone e nenhuma topologia de 12 ilhas é decidida.

**DoD (0.9)**: (1) comportamento — primeiro sinal abre janela de 150 ticks; terceiro peer distinto dentro da janela increments `sincronias_iniciadas` e emite signal; sinal fora da janela não conta e não corrompe estado; `hash_estado` muda; (2) consumidor — jogador no cliente Bevy (tecla `Espaço`) e automação via CLI `insurgencia-servidor`; (3) comandos que provam — `cargo test --locked -p insurgencia-sim --test simulacao`, `cargo test --locked -p insurgencia-servidor --test cli`, `cargo test --locked -p insurgencia-cliente --lib`, `cargo check --locked -p insurgencia-cliente --all-targets`, `./verify.sh` remoto (`gates`/`rust`); (4) backlog — **BF-015a passa a `fechado`**; BF-015b e BF-002c permanecem abertos.

**Governança/R6**: R6 fora da sequência executável; nenhuma issue simulada. PR #76, promoção e deploy permanecem SWE-exclusivos. Venue para compilação pesada: GitHub Actions; captura visual HUD **[NV]**.

## 2026-11-25T05:10:03Z — decisão 80/20 do ciclo 061 (Ato de Vandalismo do Agitador)

**Sessão/título**: `insurgencia - Ato de Vandalismo do Agitador`. Âncora [EV]: `origin/dev = 52138c3` (PR #79 mesclado em `dev`), worktree limpa `.specify/queue/worktrees/cycle-061-vandalismo`, branch `feature/061-vandalismo`, `.specify/feature.json → specs/061-vandalismo-agitador`. FONTE_FACTORY capturada em `18be3fb3` (`origin/dev = c0a7e1d8`); factory é fonte de ideias, não autoridade. Único PR aberto é #76 (`dev→main`), green em `gates`/`rust`, de outro dono e SWE-exclusivo — intocável.

**Critério**: `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador 3125; filtro eliminatório exige comportamento observável e consumidor fora dos artefatos do ciclo. Ranking: **BF-002c `Ato de Vandalismo` 288/3125** (`4×4×2×3×3`); BF-015b `sinalizar_alavanca` 144/3125 (`4×3×3×2×2`); BF-003b eliminado (depende de topologia canônica no GDD); BF-001/006/007/009/010 (autorização), BF-004/005 (execução externa), BF-013/014 (diagnóstico) eliminados.

**Escolha**: **BF-002c — implementar o Ato de Vandalismo do Agitador** no núcleo determinístico, na CLI e no cliente Bevy. Novo token `vandalismo` em `ACOES_PERMITIDAS` (15º, com destino), validação de alcance/fôlego/recarga, ramo em `fase_skills` aplicando 120 de dano e 45 ticks de silêncio ao alvo (1,5 s × 30 Hz), custo 20 de Fôlego, alcance 2 m, recarga 210 ticks (7 s) — todos rotulados `[HIPÓTESE]`, sem promoção a cânone e sem inventar regra nova. Tecla protótipo `H` no cliente (Q já pertence a `atacar_forte`), com dica na HUD. Nenhuma mudança de stack, CI, contrato de rede ou GDD.

**DoD (0.9)**: (1) comportamento — comando `vandalismo` aceito pela validação; alvo sofre dano e fica silenciado por 45 ticks; canalização em curso é cancelada; recusa fora de alcance/sem fôlego/em recarga preserva estado e monotônicos; `hash_estado` cobre o novo estado; (2) consumidor — jogador do cliente Bevy (Função Agitadora) e automação via `insurgencia-servidor`; (3) comandos que provam — `cargo test --locked -p insurgencia-sim --test simulacao`, `cargo test --locked -p insurgencia-servidor --test cli`, `cargo test --locked -p insurgencia-cliente --lib`, `cargo check --locked -p insurgencia-cliente --all-targets`, `./verify.sh` remoto (`gates`/`rust`); (4) backlog — **BF-002c passa a `fechado`**; BF-015b permanece aberto.

**Governança/R6**: R6 fora da sequência executável sob v1.2.2; nenhuma issue será simulada. PR #76, promoção `dev→main` e deploy permanecem SWE-exclusivos. Venue para compilação pesada: GitHub Actions; captura visual HUD permanece **[NV]**.

## 2026-11-25T06:04:01Z — ciclo 061: analyze, correções e verificação local

**Analyze (READ-ONLY)** executado antes do `implement`: 2 achados HIGH (A1: HUD sem silêncio/recarga; A2: `solicitar_vandalismo` agendava sem validar), 1 MÉDIO (A3: `analyze` sem registro explícito no plano) e 4 BAIXOS (A4 referência inexistente na spec; A5 comentário 12→13; A6 sem teste de vandalismo bloqueado por silêncio; A7 sem fronteira 2,01 m). Nenhum CRITICAL. Todos os achados foram corrigidos em arquivos próprios: `crates/cliente/src/main.rs`, `crates/sim/src/lib.rs`, `crates/sim/tests/simulacao.rs`, `specs/061-vandalismo-agitador/spec.md`. A3 fica registrado nesta nota: o analyze foi executado em modo somente leitura e seus achados, corrigidos antes do commit.

**Verificação local [EV]** (2026-11-25T06:04:01Z): `cargo test --offline --locked -p insurgencia-sim --test simulacao` → **114/114**; CLI → **11/11**; `rustfmt --check` 4 `.rs` → `FMT_OK`; `cargo check -p insurgencia-cliente --all-targets` → Finished; 5/5 gates Python PASS. R4 aprovado e R7 `1.0.0-local` materializados. **[NV]**: CI remoto `gates`/`rust`, `verify.sh` completo, captura visual da HUD. PR #76 (`dev→main`) permanece SWE-exclusivo e intocável; R6 N/A; nenhum deploy/promoção/auto-merge/force-push executado.


## 2026-11-25T06:40:58Z — decisão 80/20 do ciclo 062 (Coleta Eficiente do Camponês)

**Sessão/título**: `insurgencia - Coleta Eficiente do Camponês`. Âncora [EV]: `origin/dev = d3be560` (PR #80 mesclado em `dev`), worktree limpa `.specify/queue/worktrees/cycle-062-coleta-eficiente`, branch `feature/062-coleta-eficiente`, `.specify/feature.json → specs/062-coleta-eficiente`. Único PR aberto é #76 (`dev→main`), verde mas `CONFLICTING`, SWE-exclusivo e de outro dono — intocável.

**Critério**: `impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹`, denominador 3125; filtro eliminatório exige comportamento observável e consumidor fora dos artefatos do ciclo. Ranking: **BF-002k `Coleta Eficiente` (recorte ativo) 1024/3125** (`4×4×4×4×4`); BF-002n 216/3125; BF-015b 144/3125 — **inelegível** (ordem/topologia canônica não definida em `GDD:376,381,1502`); BF-003b 100/3125 — inelegível (topologia); BF-014 250/3125 — diagnóstico; BF-001/006/007/009/010 — autorização/capacidade SWE; BF-004/005 — execução externa. BF-002d..j/l..t dependem de primitivas ausentes (invisibilidade, torres, canalização genérica, Ouro, topologia) ou decisão canônica.

**Escolha**: **BF-002k — dar efeito ao ativo de Coleta Eficiente** no núcleo determinístico, CLI e cliente. Novo token `coleta_eficiente` (whitelist com 16 tokens), com destino, nível 1, custo 15 Fôlego, buff de 150 ticks (5 s × 30 Hz) que dobra a taxa de coleta (conclusão em 90 em vez de 180 ticks) e recarga de 300 ticks (10 s); sem acumulação. Números vêm de `GDD:646` e permanecem `[HIPÓTESE]`; a passiva de Ouro/XP fica **fora de escopo** por não haver primitiva de Ouro/XP no núcleo. Tecla protótipo `K` no cliente (livre), com HUD derivada do espelho. Nenhuma mudança de stack, CI, contrato de rede, GDD ou topologia.

**DoD (0.9)**: (1) comportamento — comando aceito só com destino igual à posição do próprio jogador, Fôlego suficiente e sem buff/recarga ativos; aceite consome 15 Fôlego, marca 150 ticks de buff e 300 de recarga, e a coleta conclui em 90 ticks com buff contra 180 sem buff; recusa preserva Fôlego/IDs/hash; novos campos entram em `serializar_jogadores`/`hash_estado`; decrescentes uma vez por tick; (2) consumidor — jogador do cliente Bevy (tecla `K`) e automação via `insurgencia-servidor`; (3) comandos que provam — `cargo test --locked -p insurgencia-sim --test simulacao`, `cargo test --locked -p insurgencia-servidor --test cli`, `cargo check --locked -p insurgencia-cliente --all-targets`, `./verify.sh` remoto (`gates`/`rust`); (4) backlog — **BF-002k passa a `fechado`**; os demais permanecem abertos.

**Governança/R6**: R6 fora da sequência executável; nenhuma issue simulada. PR #76, promoção `dev→main` e deploy permanecem SWE-exclusivos. Venue para compilação pesada: GitHub Actions; captura visual HUD **[NV]**.

## 2026-12-22T21:57Z — barricada bloqueia passagem (fluxo de bug)

**Sessão/título**: `INSURGENCIA - barricada bloqueia passagem`. Âncoras [EV] (verificadas com `git`/`gh` em 2026-12-22): `origin/dev=9b34ca2` (merge do PR #295) e `origin/main=e4bff42` (merge #296 da promoção `dev→main` às 22:17Z); checkout compartilhado em `dev` `43c6302` (323 commits atrás de `9b34ca2` no momento da nota; recontar, preservado intocado, 3 arquivos modificados); worktree `.specify/queue/worktrees/barreira-bloqueia-passagem`, branch `fix/barreira-bloqueia-passagem` (já mesclada e apagada). PR #296 (`dev→main`) verde no head `9b34ca2` (run 51180186392) e mesclado em `main` pelo SWE às 22:17Z (`e4bff42`).

**Escolha (80/20)**: item derivado da nota de auditoria de 2026-12-22 em `OBJETIVO.md` — `Barreira` não bloqueava `mover`, embora o GDD §10.3/§16 (linha 1534) diga que a barricada de 3 m bloqueia passagem por 12 s. Impacto no jogador, confiança em código, fechamento de um desvio semântico, esforço médio, risco baixo.

**DoD provada**: `mover` recusa (`CaminhoBloqueado`) entrar, cruzar ou raspar o raio de 1,5 m de barreira ativa; sair de dentro é permitido e reentrar é recusado. `LARGURA_BARREIRA_M = 3.0` documentado como `[HIPÓTESE]` (barreira é ponto com PV, sem orientação de parede).

**Verificação [EV]** (2026-12-22): `cargo test -p insurgencia-sim` → 285 passed; `cargo clippy -p insurgencia-sim --all-targets -- -D warnings` → No issues found; `./verify.sh` na worktree → ALL STAGES OK (433 tests run: 433 passed, 1 skipped; check 18 s, clippy 33 s, testes 1445 s, fmt 4 s); CI do PR #295 → 4/4 checks SUCCESS no head `74d307d` (run 51177550394); ACR independente → APPROVE; merge em `dev` → `9b34ca2`. Artefatos: `.specify/bugs/barreira-bloqueia-passagem/{assessment,fix,test}.md`, `docs/media/barreira-bloqueia-passagem/`.

**[NV]**: merge de #296 em `main`, deploy e tag SemVer (SWE); LAN física entre duas máquinas; duas janelas humanas simultâneas.

