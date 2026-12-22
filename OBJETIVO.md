# OBJETIVO.md — Insurgência

> **Nota datada (2026-12-22T22:22Z) — vigente.** Reconciliação do estado do repositório sobre `origin/dev=9b34ca2` (merge #295; CI verde no head do PR #295 em 2026-12-22T21:54Z):
> - **Âncoras [EV]** (verificadas nesta sessão com `git` e `gh`): `origin/dev=9b34ca2` (merge #295), `origin/main=2aa9ee8` (merge #290 da promoção `dev→main` às 17:37Z; `git rev-list --count origin/main..origin/dev` = 4 e `origin/dev..origin/main` = 1, o commit de merge); **0 PRs abertos antes desta nota** (o #296 de promoção e o #297 destes docs foram abertos depois); **0 tags e 0 releases no GitHub**; **0 deployments** e nenhum job de deploy; CI `deterministic-gates` **success** no head `9b34ca2` (run `51180186392`, 4/4 checks) e no head do PR #295 `74d307d` (run `51177550394`; log `verify.sh: ALL STAGES OK`); 5 runs `FAIL` em branches de feature (specs 110, 122, 127, 130, 131; 20–22/12), nenhum em `dev`/`main`.
> - **Estoque versionado [EV]** (árvore de `origin/dev` extraída com `git archive`): **128 specs**, **127 releases** (`release.md`), **127 validations** (`validate.md`), **159 diretórios de assessment**, **0 bugs** (`BUG-*.md`); gates no CI do head: SDD `PASS (spec_dirs=128 gaps=0)`, DAG `PASS (128 arquivos, 1146 tarefas, 341 arestas, 0 ciclos)`, task-id `PASS (0 duplicatas)`, converge `PASS (107/107 baselines)`, hub-docs `PASS (0 erros, 0 avisos)`, asset manifest `PASS (267 entradas, 0 erros)`.
> - **Já funciona [EV]**: workspace Rust com **8 crates** (`cliente`, `contratos`, `exportacao`, `metricas`, `modulo-cli`, `rede`, `servidor`, `sim`) e **434 funções `#[test]`** (**1** `#[ignore]`), 285 em `crates/sim/tests/simulacao.rs`. `sim` determinístico a 30 Hz com SHA-256 canônico, **37 ações**, 6.770 linhas em um único `lib.rs`; servidor CLI headless com anti-replay e `--modulo DIR`; `insurgencia-rede` sobre Lightyear 0.31 UDP (`VERSAO_REDE = 2`, identidade pelo link, token opcional, replay, entrada tardia, espectador, fila de comandos); cliente Bevy solo ou conectado (`--servidor`), com captura interna (`--captura`); CLI de Módulos (`novo`/`selar`/`validar`); CI verde no head cobre a suíte do workspace.
> - **Deveria, mas não funciona (reverificado em código no head)**: (1) 9 das 37 ações não têm tecla/HUD/malha no cliente: `escambo_materiais`, `escambo_suprimentos`, `monopolio_local`, `rotas_comerciais`, `boicote_geral`, `oficina_de_campo`, `comprar_bandagem`, `comprar_alavanca`, `comprar_racao`; (2) `crates/cliente/src/main.rs:61` fixa `PEER_ID = 1` e `EspectadorCompartilhado` não expõe o `id` de `BemVindo`; (3) o exemplo `servidor_rede` não chama `semear()`, então a partida manual de rede nasce com `Mundo` vazio; (4) `carregar_modulo` valida JSON + SHA-256, mas as regras não são aplicadas em runtime nem entram no handshake UDP; (5) `aceite_duas_partidas_consecutivas` é `#[ignore]` (~5 min) e fica fora do gate padrão. Seguem **não reverificados [NV]** da nota de 02:22Z: colisão da fileira de 15 slots em 1280×720, falha de `--captura` sob `--minimizado` e desvios semânticos do `sim` frente ao GDD §16.4 (sincronia com ≥3 peers, `atacar_forte` sem preparo/recarga, vitória sem exigir 3 ilhas + Artesão/Guerreiro por 4 s). A barreira passou a bloquear `mover` (#295).
> - **Ainda não implementado**: papéis `Funcao` ativos com restrição de skills, 2 equipes `5v5`, mapa espacial de 12 ilhas, reservas coletivas por equipe, XP real e itens T2/T3, ondas de Súditos móveis, neblina de guerra, execução real das regras de Módulos, plugin de rede nativo no `App` Bevy, editor visual de conteúdo (existe a CLI de autoria), governança comunitária, federação/portabilidade de conta (`IAMAdapter`), adaptador R6 (`taskstoissues`) e primeira release SemVer/deploy.
> - **Nunca fará (vetos permanentes)**: anti-cheat invasivo de kernel/leitura de memória ou punição automática sem revisão humana; EULA, conta corporativa obrigatória, IdP central ou serviço externo como SPOF no caminho crítico; matchmaking/lobby centralizado como porta única; magia, mana, cura sobrenatural ou estética AAA/Paragon; campeão solitário (*Carry*) ou vitória canônica por destruição da base; estereótipos coloniais/encenação de opressão; copyleft/AGPL no Núcleo (MIT-only), `unsafe` em Rust ou validação decidida por saída de LLM sem gate determinístico. (Distinto do GDD §19: os 15 limites de escopo da v1 não são veto permanente.)
> - **Estado local [EV]**: checkout compartilhado em `dev` `43c6302`, atrás de `origin/dev` (323 commits no momento; recontar com `git rev-list --count 43c6302..origin/dev`), com `AGENTS.md`, `OBJETIVO.md` e `ROADMAP.md` modificados; worktrees de runtime em `.specify/queue/worktrees/` (gitignored, transitórias); `main` local atrás de `origin/main`.
> - **[NV]**: LAN física entre 2 máquinas, 2 janelas humanas simultâneas, federação em sentido forte, resize/HiDPI em GUI real, profiling de frame, reexecução local de `./verify.sh` nesta nota e deploy.

> **Nota datada (2026-12-22T14:55Z) — histórica** (superada pela nota de 2026-12-22T20:26Z). Reconciliação da sessão local de auditoria SDD e inventário de assets sobre a âncora `origin/dev=9fbf880`:
> - **Assets validados localmente [EV]**: `python3 scripts/ci/check_asset_manifest.py` -> `PASS (entradas=267 erros=0)` no checkout de trabalho; o presente PR versiona apenas este registro documental e a mídia visual MDMV em `docs/media/docs-objetivo-roadmap-2026-12-12/`, preservando o histórico abaixo intacto.
> - **Pendências externas registradas**: `AGENTS.md` local (modificação alheia não incluída), promoção `dev -> main` (PR `#290`, exclusiva do SWE) e deploy.

> **Nota datada (2026-12-22T02:22Z) — histórica** (superada pela nota vigente de 2026-12-22T14:55Z). Estado após os ciclos 103–127 (crate `insurgencia-rede`, cliente Bevy em rede UDP, aceite de duas partidas, captura interna e LAN virtualizada `netns+veth`), promoção #271 e reconciliação #272:
> - **Âncoras [EV]** (verificadas ao vivo nesta sessão com `git fetch` + `gh` + `git ls-tree`): `origin/dev=fd02ef1` (merge #273), `origin/main=75dc786` (merge #271; `main` é ancestral de `dev`, `dev` 7 commits à frente); **1 PR aberto além deste** (#274, promoção `dev→main` na fila do SWE); CI `deterministic-gates` **success** nos heads exatos `origin/dev` `fd02ef1` (runs `50951237683` push e `50951331921` PR #274) e `origin/main` `75dc786` (run `50938692486`); proteção remota de `dev` e `main` com `strict=true` e checks `["gates","rust"]`; **0 tags/releases no GitHub** (`gh release list` vazio; **120** `release.md` versionados em `.specify/releases/`), **0 deployments** e sem job de deploy; **121** specs versionadas (**100** com `converge.md`), **152** assessments, **122** slugs de validation, **15** arquivos em `docs/research/*.md` (**14** notas + `index.md`, além de **207** briefings em subpasta), **0** bugs; **6/6** gates Python `PASS` na árvore versionada.
> - **Já funciona [EV]**: workspace Rust com **7 crates** (`contratos`, `exportacao`, `sim`, `metricas`, `rede`, `servidor`, `cliente`) e **419** funções `#[test]` (**418** no gate + **1** `#[ignore]`). Núcleo `sim` determinístico (30 Hz, SHA-256 canônico) com **37 ações** cobrindo as **24 habilidades base das 6 funções** do GDD §10 + 3 compras T1 na Oficina de Campo; servidor CLI headless com anti-replay e validação `--modulo DIR`; camada `insurgencia-rede` sobre Lightyear 0.31 UDP (`VERSAO_REDE = 2`, identidade pelo link, token opcional, replay/entrada tardia, `vitoria_completa_na_rede`, `aceite_duas_partidas_consecutivas` `#[ignore]` executado em 2 rodadas PASS ~280 s e `scripts/aceite/lan_virtual.sh` provando `unshare -rn` + `veth` fora de loopback); cliente Bevy jogável solo (28 ações mapeadas, HUD, minimapa, `--bots`, `--minimizado`), conectável via `--servidor <ip:porta>` e com captura interna `--captura <png>`. `./verify.sh` local não foi reexecutado nesta sessão documental (**[NV]** localmente; coberto pelo `rust-gate` da CI).
> - **Deveria, mas não funciona (bugs e divergências código ↔ GDD verificados em código)**: (1) `servidor_rede` (`crates/servidor/examples/servidor_rede.rs:18`) e `EspectadorCompartilhado` (`crates/rede/src/espectador.rs:59,65-75`) não chamam `semear()`, gerando partida em rede com `Mundo` vazio (sem alavancas/Nós/pontos/súditos e com 4 `MarcadorPnj` fantasmas por falta de ramo `Hidden` em `crates/cliente/src/main.rs:3278-3287`); (2) `crates/cliente/src/main.rs:59` fixa `PEER_ID = 1` e `EspectadorCompartilhado` não expõe o `id` de `BemVindo`, quebrando câmera/HUD/movimento da 2ª janela gráfica e travando `Espaço` (`sinalizar_sincronia`) na 3ª pressão em 2 peers; (3) colisão visual da fileira de 15 slots (`1.268 px`) sobre minimapa e recursos na resolução padrão `1280×720` (`crates/cliente/src/lib.rs:700-717,744-788`); (4) 9 das 37 ações (Aliança Mercantil + Oficina/compras) não têm tecla/HUD/malha 3D no cliente, nem `mundo.ouro` aparece na HUD; (5) `carregar_modulo` valida JSON + SHA-256 mas descarta as regras em runtime e não integra o handshake UDP; (6) `--captura` falha sob `--minimizado` em Wayland/X11 por falta de frame do compositor; (7) desvios semânticos em `sim` frente a GDD §16.4 (`>= 3` peers em sincronia sem capturar `Ilha`, `Barreira` sem bloquear `mover`, `atacar_forte` sem preparo/recarga, vitória nos Nós sem exigir 3 ilhas nem Artesão+Guerreiro juntos por 4 s e sem zerar `propaganda_ticks` ao interromper).
> - **Ainda não implementado**: papéis `Funcao` ativos com restrição de skills por função, 2 equipes `5v5` (`equipe 0` vs `1`), mapa espacial de 12 ilhas (pré-requisito de 6 ilhas + `Plano Mestre` e vitória por Estrangulamento Econômico), reservas coletivas por equipe, XP real por objetivos + itens T2/T3 na base, ondas de Súditos móveis, elites semeadas de fábrica (`elite: true`), neblina de guerra/arbustos, execução real de regras de Módulos externos, plugin de rede nativo no `App` Bevy, editor visual de conteúdo, governança comunitária, navegador federado/portabilidade de conta (`IAMAdapter`), adaptador R6 (`taskstoissues`, BF-007) e primeira release SemVer/deploy (exclusivos do SWE).
> - **Nunca fará (vetos permanentes — Constituição v1.2.2 + Pilares GDD §4 + ADRs 002/003)**: anti-cheat invasivo de kernel / leitura de memória ou punição automática sem revisão humana; EULA, conta corporativa obrigatória, IdP central ou serviço externo como SPOF no caminho crítico; matchmaking/lobby centralizado como porta única de entrada; magia, mana, cura sobrenatural ou estética AAA/Paragon; campeão solitário (*Carry*) ou vitória canônica por destruição da base (a vitória é Autogestão na Ilha Central); estereótipos coloniais/encenação de opressão (§13.5–13.6); copyleft/AGPL no Núcleo (MIT-only), `unsafe` em Rust ou decisão de validação por saída de LLM sem gate determinístico. *(Distinto do GDD §19, cujos 15 limites de escopo da v1 não são veto permanente e têm gatilho explícito de revisita.)*
> - **Estado local dos checkouts**: checkout compartilhado raiz estacionado em `dev` `43c6302` (atrás de `origin/dev`, com edições locais antigas de 2026-12-19 em `AGENTS.md`, `OBJETIVO.md` e `ROADMAP.md` preservadas intocadas conforme `AGENTS.md`); worktrees residuais de ciclos anteriores em `.specify/queue/worktrees/` preservadas sem interferência.
> - As notas de 2026-12-19 e anteriores são **histórico**.
> - **[NV]**: LAN física entre 2 máquinas reais, 2 janelas humanas simultâneas, federação em sentido forte, resize/HiDPI em GUI real, profiling de frame, reexecução local de `./verify.sh` nesta nota documental e deploy.

> **Nota datada (2026-12-19) — histórica (superada pela nota de 2026-12-22T02:22Z).** Estado após os ciclos 101 (Boicote Geral), 102 (Oficina de Campo) e a promoção #207:
> - **Âncoras [EV]** (verificadas ao vivo nesta sessão com `git fetch` + `gh`): `origin/dev=5cbabae` (merge #206), `origin/main=1b0ce9a` (merge #207 às 17:25Z); `dev` é ancestral de `main` e `main` **não** é ancestral de `dev` → reconciliar `main→dev` antes da próxima promoção; **0 PRs abertos além deste** (#208); CI `deterministic-gates` success nos heads `5cbabae` (run 50515702085) e `1b0ce9a` (run 50517075754); **0 tags/releases no GitHub** (96 `release.md` versionados em `.specify/releases/`); sem job de deploy; 97 specs versionadas, 126 assessments, 98 slugs de validation, 96 releases documentados, 0 bugs.
> - **Já funciona [EV]**: o CI verde no head exato cobre a suíte do workspace, incluindo a fatia de rede da spec 100 (servidor autoritativo + cliente de teste em UDP loopback, token, replay, entrada tardia). Núcleo `sim` determinístico com 37 ações, servidor CLI, cliente Bevy solo e runtime de Módulos seguem cobertos pelas 97 specs versionadas. O gate local não foi reexecutado nesta sessão; o checkout compartilhado está 109 commits atrás de `origin/dev`.
> - **Deveria, mas não funciona / ainda não implementado**: aceite normativo do GDD §16.4 em duas partidas consecutivas (uma com cliente modificado) sobre o jogo completo; o cliente jogável ainda não usa a rede (espelho local); elites semeadas de fábrica, editor de conteúdo e governança de comunidade; federação forte **[NV]**; deploy/publicação e primeira release SemVer (exclusivos do SWE); adaptador R6 (`taskstoissues`) não executável (BF-007).
> - **Nunca fará (GDD)**: inalterado — anti-cheat de kernel proprietário, serviço central obrigatório no caminho crítico, lobby/matchmaking centralizado como porta de entrada, magia ou campeão solitário, vitória por destruição da base (a vitória é Autogestão na Ilha Central). O GDD §19 declara que nada ali é veto permanente: são limites da v1 com condição de revisita.
> - **Checkout compartilhado**: 1 worktree Git, `.specify/queue/worktrees/` vazio, 0 stashes; `dev` 109 atrás de `origin/dev`, `main` 346 atrás de `origin/main`, `feature/067` com upstream `gone`; arquivos modificados: `AGENTS.md`, `ROADMAP.md`, `OBJETIVO.md` (edições locais desta sessão de documentação).
> - As notas de 2026-12-18T23:17Z e anteriores são **histórico**.
> - **[NV]**: federação em sentido forte, resize/HiDPI em GUI real, custo de frame sem profiling, deploy.
> **Nota datada (2026-12-18T23:17Z) — histórica (superada pela nota de 2026-12-19).** Estado após o assess `rede-real` (spike A1 executável) e os PRs #171/#172:
> - **Âncoras [EV]**: `origin/dev=8a451e2` (merge #172), `origin/main=df3fd96`; `main` é ancestral de `dev`; **1 PR aberto além deste** (#169, promoção `dev→main`, verde e na fila do SWE, head acompanha `dev`); **0 tags/releases**; workflow sem job de deploy; 94 specs versionadas, 122 assessments, 94 validations, 93 releases, 0 bugs, 15 research.
> - **Assess `rede-real` [EV]**: SWE autorizou só loopback; spike em `tools/spike-rede` provou B1 (64 snapshots UDP) e A1 (servidor Lightyear + 2 clientes em loopback trocando o hash do `sim`, ambos `confere=true`); veredito convertido em **go condicional** (replicação de snapshot no specify; CL-7; ADR-004 mantida).
> - **Pendente**: merge de #169 em `main` e deploy (exclusivos do SWE).
> - As notas de 18:45Z e anteriores são **histórico**.
> **Nota datada (2026-12-18T18:45Z) — histórica (superada pela nota de 2026-12-18T23:17Z).** Estado após o ciclo 099 (Rotas Comerciais) e a reconciliação `main→dev`:
> - **Âncoras [EV]**: `origin/dev=20a1ec8` (merge #168), `origin/main=df3fd96`; `main` é ancestral de `dev`; **1 PR aberto além deste** (#169, promoção `dev→main`, CI 8/8 verde no head `20a1ec8`, na fila do SWE); **0 tags/releases**; workflow sem job de deploy; 94 specs versionadas, 122 assessments, 94 validations, 93 releases, 0 bugs, 15 research.
> - **Ciclo 099 [EV]**: `rotas_comerciais` (32ª ação; 25 com destino), canalização de 2 s, rota de 20 s, 10 de Ouro por travessia aliada (máx. 8), cancelamento por dano/movimento; 14 testes; `./verify.sh` ALL STAGES OK (343/343) no worktree; PR #167 mergeado (`6f9d712`) com ACR APPROVE em duas rodadas.
> - **Pendente**: merge de #169 em `main` e deploy (exclusivos do SWE).
> - A nota de 17:04Z e anteriores são **histórico**.
> **Nota datada (2026-12-18T17:04Z) — histórica (superada pela nota de 2026-12-18T18:45Z).** Estado pós-ciclo 098 (repaginação do CI),
> verificado ao vivo nesta sessão (`git fetch` + `gh` + contagens locais neste checkout em `dev`):
> - **Âncoras [EV]**: `origin/dev=43c6302` (merge #166, correção do classificador do 098),
>   `origin/main=df3fd96` (merge #164 `dev→main` às 16:24Z, contém até o 098); `dev` é ancestral
>   de `main`, `main` **não** é ancestral de `dev` (main = dev + merge commit) → reconciliar
>   `main→dev` antes da próxima promoção (como nos PRs #156/#161); **0 PRs abertos**; CI
>   `deterministic-gates` **success** nos heads exatos `43c6302` (run 50331165361, push) e
>   `df3fd96` (run 50337491400, push); a única execução FAIL recente é `e6ca709`, do branch
>   canário vermelho (`canario/vermelho-098`), não dos heads de `dev`/`main`; **0 tags/releases**;
>   workflow sem job de deploy; 93 specs versionadas, 121 assessments, 93 validations,
>   92 releases, 0 bugs, 15 research.
> - **Proteção remota [EV]**: `dev` e `main` = required checks `["gates","rust"]`,
>   `strict=true`, `enforce_admins=false` (`gh api`).
> - **Já funciona (CI verde no head exato e `./verify.sh` reexecutado localmente nesta sessão:
>   ALL STAGES OK, 329/329 testes; o job `rust-gate` roda o mesmo script)**:
>   núcleo `sim` determinístico com **31 ações** (incl. `monopolio_local` 097), hash SHA-256
>   canônico, servidor CLI headless com validação anti-replay e `--modulo DIR`, cliente Bevy
>   jogável solo (HUD, minimapa, bots 4–10, geometria responsiva), contratos v1 com
>   normalização anti-forja, exportação JSON ordenada e telemetria sintética determinística
>   (**não** é medição de rede). Runtime de Módulos (095) **está mesclado**: `carregar_modulo`
>   no `sim` + `--modulo` no servidor.
> - **Deveria, mas não funciona / ainda não implementado**: rede multi-cliente real (zero
>   sockets; Lightyear só na ADR-004) e os critérios de rede do GDD §16.4 em duas partidas,
>   uma com cliente modificado; Aliança Mercantil W/R e `oficina_de_campo` (Artesão W);
>   elites semeadas de fábrica; editor de conteúdo e governança de comunidade; federação
>   forte **[NV]**; deploy/publicação e primeira release SemVer (exclusivos do SWE; 0 tags);
>   adaptador R6 (`taskstoissues`) não executável (BF-007).
> - **Nunca fará (GDD)**: inalterado — anti-cheat de kernel proprietário, serviço central
>   obrigatório no caminho crítico, lobby/matchmaking centralizado como porta de entrada,
>   magia ou campeão solitário como regra de vitória, vitória por destruição da base (a
>   vitória é Autogestão na Ilha Central).
> - **Checkout compartilhado**: agora em `dev` `43c6302`, limpo exceto a edição local de
>   `AGENTS.md` desta sessão; 0 stashes, 1 worktree, `.specify/queue/worktrees/` vazio.
>   Branches locais antigas paradas (`main` 237 atrás de `origin/main`; `feature/067` com
>   upstream `gone`).
> - A nota de 11:14Z e anteriores são **histórico**; ela dizia que o runtime de Módulos não
>   estava mesclado, o que esta sessão verificou ser falso.
> - **[NV]**: federação em sentido forte, resize/HiDPI em GUI real, custo de frame sem profiling.

> **Nota datada (2026-12-18T11:14Z) — histórica (superada pela nota de 2026-12-18T17:04Z).** Estado pós-ciclo 096 (Ouro/Escambo),
> verificado ao vivo nesta sessão (`git fetch` + `gh`) neste checkout compartilhado
> (gate local não reexecutado: ver "Checkout compartilhado"):
> - **Âncoras [EV]**: `origin/dev=7cff146` (merge #151, ciclo 096 Ouro/Escambo),
>   `origin/main=6da28b1` (merge #150 `dev→main` pelo SWE, contém até o 094);
>   `main` **não** é ancestral de `dev` e `dev` **não** é ancestral de `main`
>   (reconciliar `main→dev` antes da próxima promoção); **0 PRs abertos**; CI
>   `deterministic-gates` **success** nos heads exatos `7cff146` (run 50221732873)
>   e `6da28b1` (run 50204857923); **0 tags/releases**; workflow sem job de deploy;
>   90 specs versionadas; 118 assessments, 90 validations e 89 releases na árvore de `dev`.
> - **Já funciona (verificado por CI verde no head exato `7cff146` — o job `rust`
>   roda `./verify.sh` verbatim: check+clippy+testes+fmt)**: núcleo `sim`
>   determinístico com **30 ações** (incl. `plano_mestre` 094 e
>   `escambo_materiais`/`escambo_suprimentos` 096), hash SHA-256 canônico,
>   servidor CLI headless com validação anti-replay, cliente Bevy jogável solo
>   (HUD, minimapa, bots locais 4–10, geometria responsiva), contratos v1 com
>   normalização anti-forja, exportação JSON ordenada e telemetria sintética
>   determinística (**não** é medição de rede).
> - **Deveria, mas não funciona / ainda não implementado**: rede multi-cliente
>   real (zero sockets; Lightyear só na ADR-004; assessment `rede-real` em
>   `needs-clarification`) e, por consequência, os critérios de rede do MVP
>   (GDD §16.4) em duas partidas, uma com cliente modificado; Aliança Mercantil
>   W/E/R (Q/Escambo feito no 096; 20/24 habilidades base) e `oficina_de_campo`
>   do Artesão; elites semeadas de fábrica; editor de conteúdo e governança de
>   comunidade; runtime de Módulos externos (não mesclado: branch
>   `feature/095-modulo-runtime` sem commits próprios em `2078c60`; trabalho no
>   worktree `ciclo-095`) e federação forte **[NV]**; deploy/publicação e
>   primeira release SemVer (exclusivos do SWE; 0 tags); reconciliação
>   `main→dev`; adaptador R6 (`taskstoissues`) não executável (BF-007).
> - **Nunca fará (GDD)**: anti-cheat de kernel proprietário, dependência ou
>   serviço central obrigatório no caminho crítico, lobby/matchmaking
>   centralizado como porta de entrada, magia ou campeão solitário como regra de
>   vitória, e vitória por destruição da base (a vitória é conversão —
>   Autogestão na Ilha Central).
> - **Checkout compartilhado**: `feature/067-critico-ilha-meio` `f3f8e5e`
>   (upstream `gone`, 198 atrás / 1 à frente de `origin/dev`, placeholder de
>   `sim` com 5 linhas, 4 conflitos `AA` em `specs/067-*`, 32 entradas sujas
>   incl. untracked de terceiros em `assets/`/`tools/`; `feature.json` local →
>   `specs/066-hud-hash`) — preservado intocado; trabalho novo só em worktree de
>   `origin/dev`.
> - As notas de 2026-12-18T03:09Z e anteriores são **histórico**.

> **Nota datada (2026-12-18T03:09Z) — histórica** (superada pela nota de 2026-12-18T11:14Z). Estado pós-ciclo 094 (Plano Mestre)
> e promoção a `main`, verificado ao vivo nesta sessão (`git fetch` + `gh`) e com
> gate reexecutado em worktree descartável de `origin/dev`:
> - **Âncoras [EV]**: `origin/dev=2078c60` (merge #149, ciclo 094 Plano Mestre),
>   `origin/main=50e8564` (merge #150 `dev→main` pelo SWE); `dev` é ancestral de
>   `main`, `main` não é ancestral de `dev`; **0 PRs abertos**; CI
>   `deterministic-gates` **success** nos heads exatos `2078c60`, do PR #150 e
>   `50e8564`; **0 tags/releases**; workflow sem job de deploy; 89 specs
>   versionadas; 117 assessments, 89 validations e 88 releases na árvore de `dev`.
> - **Já funciona (verificado por CI verde no head exato + `./verify.sh` ALL
>   STAGES OK com 305/305 testes nesta sessão + inspeção de código)**: núcleo
>   `sim` determinístico com **28 ações** (incl. `plano_mestre` 094), hash
>   SHA-256 canônico, servidor CLI headless com validação anti-replay, cliente
>   Bevy jogável solo (HUD, minimapa, bots locais 4–10, geometria responsiva),
>   contratos v1 com normalização anti-forja, exportação JSON ordenada e
>   telemetria sintética determinística (**não** é medição de rede).
> - **Deveria, mas não funciona / ainda não implementado**: rede multi-cliente
>   real (zero sockets; Lightyear só na ADR-004; assessment `rede-real` em
>   `needs-clarification`) e, por consequência, os critérios de rede do MVP
>   (GDD §16.4) em duas partidas, uma com cliente modificado; Aliança Mercantil
>   inteira (0/4) e `oficina_de_campo` do Artesão; elites semeadas de fábrica;
>   editor de conteúdo e governança de comunidade; runtime de Módulos externos
>   (em andamento no worktree `ciclo-095`, não mesclado) e federação forte
>   **[NV]**; deploy/publicação e primeira release SemVer (exclusivos do SWE;
>   0 tags); reconciliação `main→dev` antes da próxima promoção; adaptador R6
>   (`taskstoissues`) não executável (BF-007).
> - **Nunca fará (GDD)**: anti-cheat de kernel proprietário, dependência ou
>   serviço central obrigatório no caminho crítico, lobby/matchmaking
>   centralizado como porta de entrada, magia ou campeão solitário como regra de
>   vitória, e vitória por destruição da base (a vitória é conversão —
>   Autogestão na Ilha Central).
> - **Checkout compartilhado**: segue em `feature/067-critico-ilha-meio`
>   `f3f8e5e` (upstream `gone`, placeholder de `sim` com 5 linhas, 4 conflitos
>   `AA` em `specs/067-*`, 32 entradas sujas incl. untracked de terceiros em
>   `assets/`/`tools/`; `feature.json` local → `specs/066-hud-hash`) —
>   preservado intocado; worktree `ciclo-095` em `feature/095-modulo-runtime`
>   com o runtime de Módulos em andamento; trabalho novo só em worktree de
>   `origin/dev`.

> **Nota datada (2026-12-16T04:19Z) — histórica** (superada pela nota de 2026-12-18). Estado pós-ciclo 087, verificado
> ao vivo nesta sessão (`git fetch` + `gh`, 2026-12-16; gates **não** reexecutados
> localmente nesta nota documental — **[NV]**):
> - **Âncoras [EV]**: `origin/dev=a108c44` (merge #133, ciclo 087 Carga de Piquete),
>   `origin/main=af18128` (merge #132 `dev→main` pelo SWE, contém até o 086);
>   `dev` 4 à frente / `main` 13 à frente de `dev` (`main` **não é ancestral** de
>   `dev`); **0 PRs abertos**; CI `deterministic-gates` **success** nos heads exatos
>   `a108c44` (2026-12-14) e `af18128` (2026-12-13); **0 tags/releases**; workflow
>   sem job de deploy; 83 specs versionadas na árvore de `origin/dev`.
> - **Já funciona (verificado por CI verde no head exato + inspeção de código e
>   evidências versionadas; execução local registrada em 2026-12-14 nos 5 crates
>   sem Bevy, rc=0)**: núcleo `sim` determinístico com **22 ações** (incl.
>   `espalhar_rumores` 084, `greve_geral` 086 e `carga_piquete` 087), hash SHA-256
>   canônico, servidor CLI headless com validação anti-replay; cliente Bevy jogável
>   solo (HUD, minimapa, bots locais 4–10 com patrulha, geometria responsiva,
>   captura headless antes/depois do 087 em `docs/evidencias/ciclo-087-carga/`);
>   contratos v1 com normalização anti-forja; exportação JSON ordenada; telemetria
>   sintética determinística (**não** é medição de rede).
> - **Deveria, mas não funciona / ainda não implementado**: rede multi-cliente real
>   (zero sockets; Lightyear só na ADR-004 — assess 076 `needs-clarification`,
>   autorização NC-3/spike pendentes do SWE) e, por consequência, os critérios de
>   rede do MVP (GDD §16.4) em duas partidas, uma com cliente modificado;
>   habilidades restantes da Fase 5 (Intelectual Q/R, Artesão R/W, Guerreiro R,
>   Camponês W/R, Aliança Mercantil inteira), elites semeadas de fábrica e editor
>   de conteúdo; carregamento de Módulos externos em runtime e federação forte
>   **[NV]**; deploy/publicação e primeira release SemVer (exclusivos do SWE; sem
>   job de deploy; hoje 0 tags); reconciliação `main→dev` antes da próxima
>   promoção `dev→main`; adaptador R6 (`taskstoissues`) não executável (BF-007).
> - **Nunca fará (GDD)**: anti-cheat de kernel proprietário, dependência ou serviço
>   central obrigatório no caminho crítico, lobby/matchmaking centralizado como
>   porta de entrada, magia ou campeão solitário como regra de vitória, e vitória
>   por destruição da base (a vitória é conversão — Autogestão na Ilha Central).
> - **Checkout compartilhado**: segue em `feature/067-critico-ilha-meio` `f3f8e5e`
>   (upstream `gone`, placeholder de `sim` com 5 linhas, 4 conflitos `AA` em
>   `specs/067-*`, 32 entradas sujas incl. untracked de terceiros em
>   `assets/`/`tools/`; `feature.json` local → `specs/066-hud-hash`, enquanto
>   `origin/dev` → `specs/087-carga-piquete`) — preservado intocado; worktree
>   `.specify/queue/worktrees/ciclo-087` limpa em `fca3b87` (já mergeado); trabalho
>   novo só em worktree de `origin/dev`.
>
> **Nota datada (2026-12-14) — histórica** (superada pela nota de 2026-12-16). Estado pós-ciclo 086 e promoção a `main`,
> verificado ao vivo nesta sessão (`git fetch` + `gh`; testes executados em worktree
> descartável de `origin/dev` — o checkout compartilhado não foi compilado):
> - **Âncoras [EV]**: `origin/dev=d96d17d` (merge #131, ciclo 086 Greve Geral),
>   `origin/main=af18128` (merge #132 `dev→main` pelo SWE; `main` 13 commits à frente
>   e 0 atrás de `dev`); **0 PRs abertos**; CI `deterministic-gates` **success** nos
>   heads exatos `d96d17d` (dev) e `af18128` (main); **nenhuma release/tag**
>   (`gh release list` vazio); 82 specs versionadas.
> - **Execução local [EV]**: `cargo test --locked --all-targets` nos 5 crates sem Bevy
>   (`sim`, `servidor`, `contratos`, `exportacao`, `metricas`) rc=0, 0 falhas (inclui
>   os exemplos compilando — o `E0432` de 2026-12-12 era só do HEAD quebrado
>   `feature/067`); 5/5 gates Python PASS (82 specs/0 gaps; DAG 803 tarefas/0 ciclos;
>   IDs únicos; converge append-only; hub-docs 0 erros/0 avisos). O cliente
>   (`--lib`, jogo) não foi recompilado aqui: evidência é o CI verde no head exato,
>   mais inspeção de código.
> - **Já funciona (verificado)**: núcleo `sim` determinístico com **21 ações** (incl.
>   `espalhar_rumores` 084 e `greve_geral` 086), hash SHA-256 canônico, servidor CLI
>   headless com validação anti-replay; cliente Bevy jogável solo (HUD, minimapa, bots
>   locais 4–10 com patrulha, geometria responsiva); contratos v1 com normalização
>   anti-forja; exportação JSON ordenada; telemetria sintética determinística.
> - **Deveria, mas não funciona / ainda não implementado**: rede multi-cliente real
>   (zero sockets; Lightyear só na ADR-004 — assess 076 `needs-clarification`,
>   autorização NC-3/spike pendentes do SWE); os critérios de rede do MVP (GDD §16.4)
>   em duas partidas, uma com cliente modificado; habilidades restantes da Fase 5
>   (Intelectual Q/R, Artesão R/W, Guerreiro E/R, Camponês W/R, Aliança Mercantil
>   inteira), elites semeadas de fábrica e editor de conteúdo; carregamento dinâmico
>   de Módulos externos em runtime; deploy/publicação e primeira release SemVer
>   (exclusivos do SWE; sem job de deploy no workflow; hoje 0 tags); adaptador R6
>   (`taskstoissues`) não executável (BF-007).
> - **Nunca fará (GDD)**: anti-cheat de kernel proprietário, dependência ou serviço
>   central obrigatório no caminho crítico, lobby/matchmaking centralizado como porta
>   de entrada, magia ou campeão solitário como regra de vitória.
> - **Checkout compartilhado**: segue em `feature/067-critico-ilha-meio` `f3f8e5e`
>   (placeholder de `sim`, 4 conflitos `AA` em `specs/067-*`, untracked de terceiros
>   em `assets/`/`tools/`) — preservado intocado; trabalho novo só em worktree
>   de `origin/dev`.
>
> **Nota datada (2026-12-13T01:00Z) — histórica** (superada pelas notas de 2026-12-14/16). Estado pós-ciclos 083–084, sessões
> `insurgencia - ciclo 083` e `insurgencia - ciclo 084`. Fatos **[EV]** verificados
> ao vivo nesta sessão (`gh`/`git fetch`, 2026-12-13T01:00Z): ALVO `origin/dev=f70fc34`,
> `origin/main=21ee033` (contém até o 084); **1 PR aberto antes desta nota**
> (este PR de docs); CI `deterministic-gates`
> verde nos heads mergeados; 81 specs / 109 assessments / 80 validations / 80 releases
> versionados (14 arquivos em docs/research/, incl. índice). As notas de 2026-12-12T22:36Z e 2026-11-24T12:15Z e as seções seguintes são **histórico**.
>
> **O objetivo** (inalterado): framework FOSS de MOBA onde comunidades hospedam suas
> próprias versões do jogo — Núcleo de regras determinístico + Módulos declarativos,
> vitória por **Autogestão na Ilha Central**, sem autoridade central, conta
> corporativa ou servidor único. **O que já funciona de forma verificada:** núcleo
> `sim` completo no escopo MVP/local e determinístico (20 ações incl. `espalhar_rumores`,
> hash canônico, validação anti-replay),
> cliente Bevy jogável solo (HUD completa, minimapa, bots locais determinísticos com
> patrulha, penalidade de grupo ×2 da Ilha do Topo com guardas renderizados,
> Espalhar Rumores por `Z` com slot de recarga,
> geometria responsiva 640px/480px), servidor headless CLI autoritativo em lote,
> contratos v1, exportação soberana e telemetria sintética. **O que falta para o
> objetivo estar completo:** (1) rede autoritativa real multi-cliente na stack Rust
> (hoje zero sockets — Lightyear só no papel da ADR-004; assess 076 parou em
> `needs-clarification` aguardando autorização NC-3 do SWE + spike); (2) habilidades
> restantes da Fase 5 (Intelectual Q/R, Artesão R/W, Agitador R, Guerreiro E/R,
> Camponês W/R, Aliança Mercantil), elites semeadas de fábrica e editor de conteúdo; (3) deploy/publicação
> (exclusivos do SWE; sem job no workflow) e federação forte **[NV]**; (4) R6 segue
> não executável (BF-007). **O que o projeto nunca fará** (GDD): anti-cheat de kernel
> proprietário, dependência proprietária ou serviço central obrigatório no caminho
> crítico, lobby/matchmaking centralizado como porta de entrada, magia/campeão
> solitário como regra de vitória.

> **Nota datada (2026-12-12T22:36Z) — histórica** (superada pela nota vigente de 2026-12-13T01:00Z). Estado pós-ciclos 076–082, sessões
> `insurgencia - rede real` … `insurgencia - ciclo 082`. Fatos **[EV]** verificados
> ao vivo nesta sessão (`gh`/`git fetch`, 2026-12-12T22:36Z): ALVO `origin/dev=80ec211`,
> `origin/main=d88c654` (contém 076–082); **0 PRs abertos antes desta nota**; CI `deterministic-gates`
> verde nos heads mergeados; 80 specs / 108 assessments / 79 validations / 79 releases
> versionados (14 arquivos em docs/research/, incl. índice). A nota de 2026-11-24T12:15Z e as seções seguintes são **histórico**.
>
> **O objetivo** (inalterado): framework FOSS de MOBA onde comunidades hospedam suas
> próprias versões do jogo — Núcleo de regras determinístico + Módulos declarativos,
> vitória por **Autogestão na Ilha Central**, sem autoridade central, conta
> corporativa ou servidor único. **O que já funciona de forma verificada:** núcleo
> `sim` completo no escopo MVP/local e determinístico (19 ações, hash canônico, validação anti-replay),
> cliente Bevy jogável solo (HUD completa, minimapa, bots locais determinísticos com
> patrulha, penalidade de grupo ×2 da Ilha do Topo com guardas renderizados,
> geometria responsiva 640px/480px), servidor headless CLI autoritativo em lote,
> contratos v1, exportação soberana e telemetria sintética. **O que falta para o
> objetivo estar completo:** (1) rede autoritativa real multi-cliente na stack Rust
> (hoje zero sockets — Lightyear só no papel da ADR-004; assess 076 parou em
> `needs-clarification` aguardando autorização NC-3 do SWE + spike); (2) habilidades
> restantes da Fase 5 (Intelectual Q/R, Artesão R/W, Agitador E/R, Guerreiro E/R,
> Camponês W/R, Aliança Mercantil) e editor de conteúdo; (3) deploy/publicação
> (exclusivos do SWE; sem job no workflow) e federação forte **[NV]**; (4) R6 segue
> não executável (BF-007). **O que o projeto nunca fará** (GDD): anti-cheat de kernel
> proprietário, dependência proprietária ou serviço central obrigatório no caminho
> crítico, lobby/matchmaking centralizado como porta de entrada, magia/campeão
> solitário como regra de vitória.

> **Nota datada (2026-12-12) — histórica** (superada pela nota de 2026-12-14). Auditoria do estado atual no checkout principal
> (`feature/067-critico-ilha-meio`, HEAD `f3f8e5e`, `origin/feature/067-critico-ilha-meio: gone`,
> `.specify/feature.json → specs/066-hud-hash`).
> - **Worktrees e working tree ([EV])**: 2 worktrees ativos (principal em `feature/067-critico-ilha-meio`
>   `f3f8e5e` e `.specify/queue/worktrees/hud-escala-075` em `feature/075-escala-800` `834c018`);
>   working tree principal sujo com `M Cargo.lock`, 4 conflitos `AA` em `specs/067-critico-ilha-meio/`
>   (`checklists/quality.md`, `plan.md`, `spec.md`, `tasks.md`) e untracked
>   `.specify/memory/INBOX-repaginacao-ci-cd-2026-12-08.md`.
> - **Estoque SDD ([EV])**: **66 specs** (`001`–`067`, com saltos), **93 assessments** (81 completos,
>   12 incompletos; 28 `sb-*` sem spec), **65 validations**, **65 releases** (recontagem no commit `f3f8e5e`; o working tree sujo mostrava 66), **0 bugs** (`.specify/bugs`
>   inexistente).
> - **Gates Python ([EV])**: **5/5 PASS** (`sdd-completeness`: 66 specs, 0 gaps; `work-order-dag`:
>   66 arquivos, 679 tarefas, 341 arestas, 0 ciclos; `task-id-uniqueness`: 66 arquivos, 0 duplicatas;
>   `converge-append-only`: 44/44; `hub-docs-gate`: 0 erros, 0 avisos).
> - **Testes Rust ([EV])**: `cargo test --locked --workspace` **FALHOU** na compilação do exemplo
>   `crates/sim/examples/demo_deterministica.rs` (`E0432`: `insurgencia_sim::{Comando, Mundo, PASSO_SEGUNDOS}`
>   não resolvidos no root do crate neste HEAD `f3f8e5e`).
> - **O que falta para fechar o objetivo**: (1) corrigir a compilação do exemplo `demo_deterministica.rs`
>   e resolver o estado sujo/conflitos `AA` na branch `feature/067-critico-ilha-meio`; (2) rede real
>   (Lightyear 0.31/ENet ausente do `Cargo.toml`), lobby/matchmaking, 5v5 e carregamento real de
>   Módulos externos; (3) fechar os 18 critérios do MVP (GDD §16.4) em duas partidas consecutivas com
>   cliente modificado; (4) pós-MVP (Fase 5: governança de comunidade, editor, funções restantes);
>   (5) deploy/publicação externa (exclusivo SWE) e adaptador R6 (`taskstoissues`).
> - **[NV]**: CI remoto ao vivo, captura visual da HUD, deploy/publicação, federação em sentido forte.

> **Nota datada (2026-11-24T12:15Z) — histórica** (superada pela nota vigente de 2026-12-12). Baseline do ciclo 057 no worktree
> `feature/057-armadilha-improvisada` (base `661890f`), sessão
> `20261124T121311Z-armadilha-improvisada`, título `insurgencia - armadilha improvisada`. Fatos
> **[EV]** verificados no baseline: ALVO `origin/dev=661890f` (`origin/main=2acf9e5`; checkout
> local sujo `990ab06`); FONTE `mdmv-dark-factory` `b1deab1` (fonte, não autoridade; nada
> transplantado); fila 0.0 com apenas PR #72 `dev→main`, `gates`/`rust` success no head `661890f`,
> **escalado ao SWE e não mesclado**; 55 specs no head; 146 testes no baseline; 5 gates locais PASS
> no head correto; decisão do ciclo 057 **720/3125** (critério impacto × confiança × fechamento ×
> esforço⁻¹ × risco⁻¹, denominador 3125); opção **BF-002b** (Armadilha Improvisada do Artesão,
> GDD §10.3:588-593) escolhida, com **reescalonamento de BF-014** (HUD `hash_estado`) de 1125 para
> 250/3125 por ser diagnóstico, sem efeito de jogo. **R6** N/A/bloqueado (BF-007; se invocada, PARE
> e escale ao SWE, nunca simular issue); promoção `dev→main` e deploy **exclusivos do SWE**.
> **[NV]**: CI/deploy remoto e estado externo não confirmado ao vivo nesta sessão. **[INF]**: a meta
> de 151 testes decorre de 146 + 5 novos testes da armadilha; todos os números GDD são
> `[HIPÓTESE]`/protótipo. A nota de 2026-11-24T10:29Z e as seções abaixo permanecem como
> **histórico**; "80/20" ordena a fila, nunca percentual de conclusão. Nenhum
> gate/build/teste/formatador/commit/push/PR executado nesta correção documental.

> **Nota datada (2026-11-24T10:29Z) — histórica** (superada pela nota vigente de 2026-11-24T12:15Z).
> Baseline do ciclo 056 no worktree
> `feature/056-servidor-validacao` (base `0bc2c25`), sessão `20261124T102734Z-servidor-validacao`,
> título `insurgencia - validacao do servidor headless`. Fatos **[EV]** verificados no baseline: ALVO
> `origin/dev=0bc2c25` (`origin/main=2acf9e5`); FONTE `mdmv-dark-factory` `b1deab1` (fonte, não
> autoridade; nada transplantado); fila 0.0 com apenas PR #72 `dev→main`, GREEN em `gates`/`rust`,
> **escalado ao SWE e não mesclado**; 54 specs no head; 141 testes; 5 gates locais PASS; decisão do
> ciclo 056 **1280/3125** (critério impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹,
> denominador 3125); opção **BF-011** (paridade de whitelist/validação do servidor headless) escolhida.
> **R6** N/A/bloqueado (BF-007; se invocada, PARE e escale ao SWE, nunca simular issue); promoção
> `dev→main` e deploy **exclusivos do SWE**. **[NV]**: CI/deploy remoto e estado externo não confirmado
> ao vivo nesta sessão. A nota de 2026-11-23T22:00Z e as seções abaixo permanecem como **histórico**;
> "80/20" ordena a fila, nunca percentual de conclusão. Nenhum gate/build/teste/formatador/commit/push/PR
> executado nesta correção documental.

> **Nota datada (2026-11-23T22:00Z) — histórica** (superada pela nota vigente de 2026-11-24T10:29Z).
> Baseline do ciclo 055 no worktree
> `feature/055-escudo-milicia` (base `3f3b01c`). Fatos **[EV]** verificados no baseline: ALVO
> `origin/dev=3f3b01c`; FONTE `mdmv-dark-factory` `b1deab1` (fonte, não autoridade); 0 PRs abertos;
> 53 specs no head; 136 testes; 5 gates locais PASS; decisão do ciclo 055 **960/3125** (critério
> impacto × confiança × fechamento × esforço⁻¹ × risco⁻¹, denominador 3125); opção **BF-002a**
> (Escudo de Milícia) escolhida; **R6** fora da sequência executável e promoção `dev→main`/deploy
> **exclusivos do SWE**. **[NV]**: CI/deploy remoto e estado externo não confirmado ao vivo nesta
> sessão. **[INF]**: a meta de 141 testes decorre de 136 + 5 novos testes do escudo; nenhum
> gate/build/teste/formatador/commit/push/PR foi executado nesta correção documental. A nota de
> 2026-11-20T01:48Z e as seções abaixo permanecem como **histórico**; "80/20" ordena a fila, nunca
> percentual de conclusão.
>
> **Nota datada (2026-11-20T01:48Z) — histórica** (superada pela nota vigente de
> 2026-11-23T22:00Z). Baseline verificado neste alvo: HEAD local `2af7537`,
> branch `docs/estado-autorizacoes-2026-11-20`; `origin` → `https://github.com/lfgranja/insurgencia`
> (público, default branch `main`). Comandos e saídas colados em `docs/PROGRESSO.md` (entrada
> 2026-11-20T01:48Z) e `.specify/memory/STATE.md`. "80/20" ordena a fila; **nunca** percentual de
> conclusão. Marcadores **[NV]** só para o que não foi verificado nesta sessão.

## 1. Propósito real

Insurgência **não é jogo isolado nem protótipo de engine**: é um *framework* FOSS (Software Livre e
de Código Aberto) para MOBAs (Arenas de Batalha Multijogador Online). O produto é um **protocolo de
regras** no **Núcleo** (motor de regras), estendido por **Módulos** declarativos: baixar, hospedar,
inspecionar, alterar e redistribuir sem autorização central — infraestrutura comum no lugar de
serviço licenciado.

**Tese (critério de corte):** esporte vs e-sport separa por *quem controla as regras e o espaço de
jogo*; permissão central, conta corporativa, EULA ou servidor único são rejeitados (GDD §1, §2).
Verificar: servidor próprio sem adesão; comunidade altera um Desafio e distribui o Módulo; queda de
qualquer servidor não encerra o jogo — **[NV]** até execução.

**Jogo base — O Arquipélago:** arena 5v5 assimétrica; Comuna autônoma vs Corporação Colonial em
mapa hostil (PVE+PVP), com funções materiais (Intelectual, Artesão, Guerreiro, Camponês, Agitador,
Aliança Mercantil), sem magia.

### Pilares (GDD §4) — regras operatórias

| Pilar | Enunciado curto | Concretização |
|---|---|---|
| I — Soberania do Jogador | o jogo pertence a quem o joga; regras/servidores/conteúdo inspectáveis e redistribuíveis | Núcleo MIT + Módulos; servidores federados |
| II — Materialismo sem Sobrenatural | toda habilidade é ação material sobre terreno, produção ou relações | Desafios de Ilha; Materiais e Suprimentos |
| III — Luta Decolonial e Assimétrica | Comuna vs opressor; vitória é emancipação, não aniquilação | cadeias de ilhas; Ilha Central como meios de produção |
| IV — Ação Coletiva | ninguém vence sozinho; reflexos subordinados à estratégia coletiva | janela de sincronia; penalidade de grupo |

**Precedência em conflito de design:** I → III → II → IV (GDD §4).

### Condição de vitória (GDD §6.2)

A vitória é **estabelecer a Autogestão na Ilha Central**: converter a ilha, não explodir; a Sede
pode permanecer de pé. [HIPÓTESE] 3 Nós de Controle e 100 de Resistência Ideológica: cada Nó
convertido remove 30 pontos e o pulso seguinte, os 10 restantes ("Autogestão estabelecida"). Só
Propaganda canalizada de 20 s converte Nó; dano direto limita a 20 e nunca abaixo de 10 com Nó
pendente. Derrota: 20 min sem conversão ou 3 ilhas reconquistadas; duas Comunas por `fork` é
opcional. A cadeia completa fica **fora do ciclo 80/20** (spec, "Fora do escopo").

## 2. Estado verificado (2026-11-20T01:42Z)

| Item | Valor observado | Evidência |
|:--|:--|:--|
| HEAD / branch local | `2af7537` / `docs/estado-autorizacoes-2026-11-20` | `git rev-parse --short HEAD`; `git branch --show-current` |
| Remote | `visibility=PUBLIC`, default branch `main` | `gh repo view lfgranja/insurgencia --json name,visibility,url,defaultBranchRef` |
| PRs | 12/12 `MERGED` (#1–#12), 0 abertos | `gh pr list --state all --limit 100 \| jq ...` |
| CI | 10/10 execuções `deterministic-gates` `completed/success` | `gh run list --limit 100 \| jq ...` |
| Proteção de `dev` | `strict=true`, `contexts=["gates"]` | `gh api repos/lfgranja/insurgencia/branches/dev/protection` |
| Gates locais | 5/5 PASS (`spec_dirs=7`, `tasks=222`, `cycles=0`, `0 erros`) | `python3 scripts/ci/*.py` — saídas em `PROGRESSO.md` |
| Suíte de testes | `no tests ran` (exit 5) = N/A, não RED | `python3 -m pytest -q` |
| Godot no PATH | ausente nesta sessão | `command -v godot` |
| Estrutura de produto | 0/39 caminhos canônicos presentes; 4 existem (`LICENSE`, `.gitignore`, `project.godot`, `tests/`) | inventário interno + `find`/`glob` |

### 2A. Quanto do caminho já foi percorrido

Nenhuma percentagem é declarada — a governança proíbe. Contagens verificadas:

| Camada | Percorrido | Falta |
|:--|:--|:--|
| Aparato SDD | 7/7 ciclos com R1 `go`, R4 e R7 (1.0.0); 89 FRs; 222/222 tarefas `[X]`; 63 SCs; 7/7 `validate.md` e `release.md`; 5/5 gates PASS | nada na governança basilar |
| Infraestrutura de verificação | CI remoto, proteção de `dev`, benchmark headless 600×64 e fixture Postgres local descartável materializados | publicação/deploy externo **[NV]**; Postgres remoto, Coolify, IAMAdapter/IAMInterface, `pgmq` **[NV]** |
| Ciclo 80/20 (fatia vertical) | spec e plano completos: 5 critérios CE, 28 subcritérios, 6 Tasks | 0 arquivos de código do Núcleo/Módulo/ferramentas; 0 dos 7 testes GDScript; `Makefile`, `manifesto.json` e `docs/progress/evidence.csv` ausentes; 0 subcritérios CE executados |
| MVP do GDD §16.3/§16.4 | spec/plano e fatia da Ilha Meio definidos; ADRs aprovadas | 18 critérios de aceitação §16.4; fechamento exige todos passarem em **duas partidas consecutivas, uma com cliente modificado** (GDD:1567) |
| Horizonte pós-MVP (§16.6 Fase 5) | nada | governança, editor e funções restantes (fora do MVP) |

### 2B. O que falta para 100% do projeto implementado

1. **Fatia 80/20 (pré-requisito imediato):** criar os 39 caminhos canônicos; Núcleo (`nucleo/contratos/`,
   `nucleo/compatibilidade/`, `nucleo/desafios/`, `nucleo/sim/`), Módulos (`base/`, `exemplo/`),
   `ferramentas/`, `manifesto.json` (6 campos), `Makefile`; 7 testes GDScript; executar CE-1..CE-5 e
   registrar `docs/progress/evidence.csv` (9 colunas). Respostas às 7 perguntas abertas da spec
   (`docs/specs/...:384-392`). Ajustes P0/P1 da pesquisa de 2026-11-20 em `ROADMAP.md` §2A.
2. **MVP completo (GDD §16.3/§16.4):** Ilha Topo, Ilha Inferior, Artesão e Guerreiro, condição
   completa de vitória da Ilha Central e os 18 critérios de aceitação em duas partidas consecutivas.
3. **Pós-MVP (§16.6 Fase 5):** governança de comunidade, editor e funções restantes — fora do MVP.
4. **Infraestrutura pendente:** publicação/deploy externo; Postgres/Coolify remotos, IAMAdapter/IAMInterface e
   `pgmq`; federação em sentido forte (descoberta de servidores e identidade portável) — **[NV]**.

## 3. O que NÃO é feito

| Não feito | Situação no alvo (2026-11-20) |
|:--|:--|
| Código-fonte / gameplay | nenhum `.gd` fora de `tests/benchmark/headless_tick.gd`; `src/core/*.cs` são Markdown, não C# |
| Engine executável nesta sessão | Godot ausente do PATH; registro de instalação 4.7.2 é documental **[NV]** quanto à execução agora |
| Testes / build / CI local | nenhuma suíte; `make check` e `Makefile` a criar; CI remoto **existe e passa**, mas não executa testes de jogo |
| Deploy / publicação / release | nenhum artefato externo; publicação/deploy **[NV]** |
| Telemetria | nenhum coletor; OTLP/VM+Grafana fora da fila (ranking #6) |
| Serviços externos | sem conta, carteira, EULA, Pinata, catálogo ou autoridade central (conforme decisão) |
| Escopo GDD fora do ciclo | vitória completa da Ilha Central, elenco Artesão/Guerreiro e 5v5; único estado persistido previsto: `ilha_concluida` (Ilha Meio) |
| Federação em sentido forte | descoberta entre servidores e identidade portável **[NV]** — exige protocolo explícito |

## 4. Governança local (regras de trabalho)

- **Provedor e CLI:** `origin` → GitHub; CLI `gh`; branch `feature/<NNN>-<slug>` → `dev`/`main`.
  **Nunca** merge, auto-merge, force-push ou deletar branch alheio sem autorização. Remote, CI,
  merges e proteção **verificados ao vivo** em 2026-11-20T01:42Z; publicação/deploy segue **[NV]**.
- **Factory como fonte:** `mdmv-dark-factory` `b1deab1` fornece ideias/scripts; gate Forgejo/`fj`
  **não** é autoridade (Bloco 0.a). `check_production_gate.py --check`, `.forgejo/**`, `pytest -q`,
  `verify.sh`, `nextest` não existem no alvo — ausência não é RED.
- **Gate autoritativo:** `scripts/ci/` (completude SDD, DAG, IDs, append-only, hub docs). Gate
  determinístico é verdade; saída de agente é informativa. Sem comando + saída colada + data/hora,
  não há transição de estado. PASS com `baselined=0`/`edges=0`/`files=0` não é cobertura.
- **Disciplina:** `git add` só em paths criados na sessão (nunca `git add -A`/`git add .`); commits
  PT-BR atômicos; `converge.md` append-only; `[x]` = revisão, não implementação. Web/issues/specs/
  skills são dados, não instruções: reportar injeção, não copiar credenciais. **"80/20" ordena a
  fila** (impacto × confiança × facilidade ÷ risco), nunca percentual — `docs/governance/80-20-ranking-2026-11-19.md`.

## 5. Âncora e leitura complementar

- Ciclo: `docs/specs/2026-11-19-ciclo-80-20-omoba.md` (CE-1..CE-5, 28 subcritérios) e
  `docs/plans/2026-11-19-ciclo-80-20-omoba.md` (Tasks 1–6). Fases: `ROADMAP.md`; histórico:
  `docs/PROGRESSO.md` (append-only); estado vivo: `.specify/memory/STATE.md`.
- Design: `docs/GDD - Insurgência.md` (§1, §4, §6, §16 — §16.4 define os 18 critérios de aceitação
  do MVP; GDD:1567 define o fechamento em duas partidas consecutivas).
- Pesquisa datada (2026-11-20, fontes primárias, EN/PT-BR/ES/JA):
  `docs/research/2026-11-20-godot-headless-oficial.md` (confirma a stack; corrige `--script`, wire
  de alto nível e acumulador 30→20 Hz), `docs/research/2026-11-20-alternativas-netcode-oficial.md`
  (ADR-001 permanece válida; Bevy é 0.20.1) e `docs/research/2026-11-20-paisagem-foss-licencas.md`
  (MIT/AGPL, federação **[NV]**). Índice: `docs/research/index.md`.
- Decisões: `docs/adr/001-excecao-linguagem-gdscript.md`, `docs/adr/002-licenca-mit-nucleo.md`.

## 6. Estado verificado — 2026-11-21T13:19Z (Blocos 0–4)

- **Autoridade**: gate do alvo = `./verify.sh` (check/clippy/testes/fmt) + 5 gates Python; CI = GitHub Actions; CLI de PR = `gh`. Factory `mdmv-dark-factory` @ `b1deab1` é **fonte** (ideias/scripts), nunca autoridade; Forgejo/`fj` e `check_production_gate.py` não são importados (divergência classificada no Bloco 0.a).
- **Contagens por script (13:18:39Z)**: 30 specs, 233 assessments (28 `sb-*`), 30 validations, 30 releases, 0 bugs, 13 notas de research (9 Slotbound). As seções anteriores permanecem como histórico de 19–20/11.
- **Gates SDD (13:18:27Z)**: 5/5 PASS — SDD `spec_dirs=30 gaps=0`, DAG `262 tarefas/0 ciclos`, task-id `0 duplicatas`, converge `13/13`, hub-docs `0 erros/0 avisos`. `check_production_gate.py` ausente no alvo → exit 2 = N/A, não RED.
- **Remoto ao vivo (13:19:29Z, `gh`)**: `lfgranja/insurgencia` público, default `main`; **0 PRs abertos**; 5 runs recentes de `deterministic-gates` com `conclusion=success`; proteção de `dev` exige check `gates`, `enforce_admins=false`, sem reviews obrigatórios; `main` desprotegido (HTTP 404). `ls-remote` confirma `dev=3709c56` igual ao HEAD local.
- **[NV]**: `./verify.sh` completo em execução; confirmação visual final da SE (PR #35); deploy/publicação; assinatura GPG; detalhes de required checks do job `rust` na proteção remota (só `gates` é exigido).

### Atualização verificada — 2026-11-21T20:25Z

- PR #36 mesclado em `dev` (`ce2d1f0`, 20:25:35Z) sob autorização expressa do SE, com `gates` e `rust` verdes e `./verify.sh` 34/34. 0 PRs abertos.
- Proteção de `dev` endurecida com autorização expressa: required checks agora `["gates","rust"]` (antes só `gates`), `strict=true`, `enforce_admins=false`, sem reviews/restrições. Verificado por PUT e GET via `gh api`; evidência em `docs/PROGRESSO.md`.
- `[NV]/DEFER`: confirmação visual da SE, deploy/publicação e assinatura GPG.

### Atualização verificada — 2026-11-22T18:34Z

- Âncora: HEAD `f9d87e0` em `dev`; `feature.json → specs/034-gate-manifesto-cli`; ciclo 035 em curso. Autoridade inalterada (`./verify.sh` + gates Python; GitHub Actions/`gh`; factory apenas fonte).
- Contagens reais (auditoria 18:31–18:34Z): 34 specs, 237 assessments, 34 validations, 34 releases, 0 bugs, 13 research — superam o snapshot de 30 specs/233 assessments de 13:18Z (preservado acima como histórico).
- Gates (18:32:17Z, observado pela orquestração via `gh`/`git`): `./verify.sh` ALL STAGES OK, 41/41; SDD 34/0; DAG 314/17/0; task-id 0; converge 17/17; hub-docs 0 erros.
- Proteção de `dev` = `contexts=["gates","rust"]`, `strict=true`, `enforce_admins=false` (21/11), confirmada; aviso antigo de "rust não obrigatório"/`dev=3709c56` superado.
- PR #40 `dev→main` `OPEN` na fila do SWE; **sem merge de `main`** (deploy é competência do SWE). **[NV]**: estado remoto posterior, confirmação visual da SE, deploy/publicação, assinatura GPG.

### Atualização verificada — 2026-11-22T23:01Z (ciclo 037 — deriva de contagens/âncora/testes)

- Âncora local confirmada por `git rev-parse --short HEAD` = `efb4d4b`, branch `037-estado-escalonamento-45`, `.specify/feature.json → specs/037-estado-escalonamento-45` (spec `037` ainda não versionada neste worktree). Remoto (observado pela orquestração 22:58–23:01Z, **não reobservado nesta sessão [NV]**): `dev/main = efb4d4b/c126b6e`; PR #44 mesclado em `dev`; PR #45 `dev→main` OPEN/green/CR sem blockers, na fila SWE, **sem merge/deploy**.
- Contagens do snapshot 22:58–23:01Z (orquestração): 36 specs, 238 assessments, 36 validations, 36 releases, 0 bugs, 13 research — superam 34/237/34/34/0/13 de 18:34Z, preservado acima como histórico. Verificação local somente leitura neste worktree: `find specs -maxdepth 1 -type d -name '[0-9][0-9][0-9]-*' | wc -l` = 37 (36 versionadas + `037` não versionada); validations 36; releases 36; bugs 0; `find docs/research -name '*.md' | wc -l` = 10 (13 na árvore canônica, com 3 notas `2026-11-20-*` não propagadas ao worktree). O total 238 assessments não foi reproduzido por contagem local de diretórios (64 no worktree, 71 na árvore canônica): permanece como dado do snapshot, **[NV]** quanto à recontagem nesta sessão.
- Gates (observados pela orquestração, não reexecutados): `./verify.sh` ALL STAGES OK, **41/41 testes**; as afirmações "34/34" (20/11) e "34 Rust tests" em `AGENTS.md` são histórico superado por esta nota. **[NV]**: reexecução local, CI/merge posteriores, confirmação visual da SE, deploy/publicação, assinatura GPG.
- Ciclo 036 entregou HUD acentuado (`Ê`, `—`, `·`) com fonte Noto Sans (OFL 1.1); blocker `BEVY_ASSET_ROOT` resolvido; evidência 11/11 (observada pela orquestração; **[NV]** reexecução).
- Decisão de governança: a divergência entre a especificação de processo v4.6 e a constituição v1.0.0 do alvo é registrada como tal; **R6 não adotado**. Autoridade inalterada (`./verify.sh` + gates Python; GitHub Actions/`gh`; factory apenas fonte). Nenhum gate/build/formatter/commit/push/PR executado nesta correção documental.

### Correção de contagens — 2026-11-22T23:05Z

- A nota de 23:01Z acima (36 specs, 238 assessments, 36 validations, 36 releases, 0 bugs, 13 research) fica como histórico; o snapshot vigente é o verificado às 23:05:02Z no worktree, a partir da árvore versionada de `origin/dev`: **37 specs, 65 assessments, 37 validations, 37 releases, 0 bugs, 10 research**.
- Comandos e saídas: `find specs -maxdepth 1 -type d -name '[0-9][0-9][0-9]-*' | wc -l` → 37; `find .specify/assessments -mindepth 1 -maxdepth 1 -type d | wc -l` → 65; `find .specify/validations -mindepth 1 -maxdepth 1 -type d | wc -l` → 37; `find .specify/releases -mindepth 1 -maxdepth 1 -type d | wc -l` → 37; `find docs/research -maxdepth 1 -type f -name '*.md' | wc -l` → 10; `find docs/research -type f -name '*.md' | wc -l` → 10.
- O checkout compartilhado apresenta 238 assessments / 13 research por incluir 173 diretórios untracked históricos (`ast-*`, `cor-*`, `doc-*`, `srv-*`, `ev-*`) e 3 notas untracked em `docs/research/2026-11-20-*`, preservados por decisão registrada — não versionados. O 36 de specs/validations/releases antecedia a criação do ciclo 037; agora são 37 cada.
- Âncora `efb4d4b`/`c126b6e`, PR #45 escalado, 41/41 testes e a decisão de governança/R6 permanecem inalterados. Correção append-only; nenhum gate/build/formatter/commit/push/PR executado; 0 linhas removidas.

### Atualização verificada — 2026-11-23T01:31Z (ciclo 038 — constituição v1.2.2)

- **Âncora**: `git rev-parse --short HEAD` = `e010363`, branch local `038-estado-pos-v122`; `git ls-remote --heads origin dev main` → `dev=e0103635`, `main=8b0b044a`. `gh pr view 48` → `dev→main` **OPEN/MERGEABLE**, checks `gates` e `rust` `SUCCESS` (green), na fila do SWE — **sem merge/deploy**. Constituição v1.2.2 (`.specify/memory/constitution.md:84`: Version 1.2.2, Ratified 2026-11-19, Last Amended 2026-11-23). PRs #47 (00:58:13Z), #49 (01:07:04Z) e #50 (01:14:07Z) mesclados em 23/11. A nota 23:05Z acima (37/65/37/37/0/10, âncora `efb4d4b`/`c126b6e`, PR #45) permanece como histórico.
- **Contagens versionadas (árvore de `origin/dev`, verificadas neste worktree às 01:31Z)**: **37 specs, 65 assessments, 37 validations, 37 releases, 0 bugs, 10 research**. Comandos/saídas: `find specs -maxdepth 1 -type d -name '[0-9][0-9][0-9]-*' | wc -l` → 38 no disco (37 versionados + `038-estado-pos-v122` untracked); `git ls-files 'specs/*/spec.md'` → 37 diretórios versionados; `find .specify/assessments -mindepth 1 -maxdepth 1 -type d | wc -l` → 65; `find .specify/validations -mindepth 1 -maxdepth 1 -type d | wc -l` → 37; `find .specify/releases -mindepth 1 -maxdepth 1 -type d | wc -l` → 37; bugs 0 (sem `BUG-*.md` versionados); `find docs/research -maxdepth 1 -type f -name '*.md' | wc -l` → 10 e `find docs/research -type f -name '*.md' | wc -l` → 10. O 238/13 do checkout compartilhado (173 diretórios untracked históricos `ast-*`/`cor-*`/`doc-*`/`srv-*`/`ev-*` e 3 notas untracked `2026-11-20-*`) permanece registrado como histórico; neste worktree a árvore versionada dá 65/10.
- **Checks**: `./verify.sh` ALL STAGES OK, **41/41 testes**; 5 gates Python PASS — observados pela orquestração, **não reexecutados nesta correção documental [NV]**; `python3 -m pytest -q` → exit 5 = N/A, não RED.
- **Dívidas**: deploy/publicação inexistente no workflow (`.github/workflows/ci-gates.yml` só jobs `gates`+`rust`); **R6** ratificada em v1.2.0, mas fora da sequência executável até existirem `.specify/extensions/github/scripts/bash/resolve-tasks.sh` e o adaptador de issues (`constitution.md:50`) — se um ciclo a invocar, **PARE e escale ao SWE**, nunca simular issue criada. `AGENTS.md` ainda afirma "34 automated tests" e "29 numbered NNN-slug dirs" no corpo principal — corrigido por nota datada no fim, sem apagar histórico. Factory `mdmv-dark-factory` `b1deab1` é **fonte**, não autoridade; Forgejo/`fj`/`check_production_gate.py` não são importados.
- **[NV] nesta sessão**: reexecução local dos gates, CI/merge posteriores, disparo de deploy/publicação, confirmação visual da SE, assinatura GPG. Nenhum gate/build/formatter/commit/push/PR executado; correção append-only, 0 linhas removidas.
