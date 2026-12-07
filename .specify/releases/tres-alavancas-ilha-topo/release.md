# Release (R7) — 063-tres-alavancas-ilha-topo

**Data**: 2026-12-07 · **Versão**: `1.0.0-local` (SemVer, pré-release local) · **R4**: aprovado em
`.specify/validations/tres-alavancas-ilha-topo/validate.md` · **Branch**:
`feature/063-tres-alavancas-ilha-topo` · **Âncora**: `origin/dev = ca06491`.

## Changelog

### [1.0.0-local] — 2026-12-07

**Added**
- FR-001/FR-002 / T001, T002 — `Alavanca`, `DesafioAlavanca`, `Mundo.alavancas`,
  `Mundo.desafios_alavanca`, `adicionar_alavanca` (cria o desafio ao completar três alavancas na ilha)
  e `alavanca_mais_proxima` (alcance 2 m, desempate por menor `id`).
- FR-004 / T003 — `aplicar_sinalizar_alavanca`: ordem crescente de `id`, progresso, captura com sinal
  `ilha_convertida:<id>`, erro com `progresso = 0`, bloqueio de 60 ticks e sinal
  `alavanca_reiniciada:<id>`; monotônicos só avançam no aceite.
- FR-005 / T004, T006 — `avancar_desafios_alavanca` (janela de 240 ticks, orçamento de 1350 ticks)
  chamado antes de `fase_skills`; `fase_controle_ilhas` preserva ilha capturada por desafio.
- FR-006 / T007 — serialização de alavancas e desafios no `hash_estado`.
- FR-007 / T008, T009 — `POSICOES_ALAVANCAS_LOCAIS` semeado por `semear_espelho_local`; tecla `L`
  agenda `sinalizar_alavanca` sem destino; HUD exibe `Alavancas: n/3 (capturada)`.

**Changed**
- FR-003 / T005 — `CodigoRecusa` ganha `AlavancaForaDeAlcance` (15 variantes); a validação recusa a
  ação sem alavanca ao alcance antes de qualquer efeito.
- T010 — `desbloqueio_q_w_e_r` passa a semear alavancas antes de validar a ação (sem afrouxar a
  asserção).

**Notas**
- Todos os números (2 m, 8 s, 2 s, 45 s) são `[HIPÓTESE]` de GDD:917/1502; nenhuma regra canônica é
  promovida.
- R6/`taskstoissues` **N/A** pela constituição v1.2.2 (fora da sequência executável); nenhuma issue
  foi criada ou simulada.
- Promoção `dev → main` e deploy são exclusivos do SWE.

## Rastreabilidade

FR-001..FR-008 · SC-001..SC-005 · T001..T010 (`specs/063-tres-alavancas-ilha-topo/tasks.md`) · BF-015b ·
R1 `go` (768/3125, `.specify/assessments/tres-alavancas-ilha-topo/decision.md`) · roteiro
(`.specify/validations/tres-alavancas-ilha-topo/test-roadmap.md`) · R4 (`validate.md`) · R7
(`1.0.0-local`, este arquivo).

## Rollback

`git revert` do commit da feature na branch. Não reescrever histórico, não apagar artefatos de outros
ciclos, não reverter `converge.md` de ciclos anteriores.

## Não incluído

Guardas adicionais no erro (GDD:381), permutação visual da ordem, renderização das alavancas no
greybox, mapa de 12 ilhas, rede/5v5, Cargo, CI, `PROTOCOL_VERSION`, merge em `main` e deploy.
