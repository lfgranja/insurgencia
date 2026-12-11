# Análise 069 — Resiliência do Camponês (pré-implementação, read-only)

**Modo:** análise read-only (11). Decisões de escopo abaixo são registradas antes da implementação; o fallback base×aura é procedimental (ver §3).

## Matriz fase → presente/ausente → desbloqueante

| Fase | Artefato | Estado |
|---|---|---|
| 00–05 assess | `.specify/assessments/resiliencia-campones/` (5 arquivos, R1 `go` 162/3125) | presente |
| 06 specify / 07 clarify | `spec.md` FR-069-1..4; R3 = 0 defaults registrados | presente |
| 08 plan / 09 checklist / 10 tasks | `plan.md`, `checklists/quality.md`, `tasks.md` (abertas) | presente |
| 11 analyze | este arquivo | presente |
| 11b R6 | — | **não executável** neste ALVO (sem adaptador; BF-007), nunca simulado |
| 12 implement | — | próxima fase |
| 13 converge / 27 validate / 26 release | ausentes até a evidência (R4 antes de R7) | — |

## Consistência spec × código (lido do disco)

- `regenerar_folego` (em `fase_finish`, após `avancar_niveis`) já faz guarda de gás + acumulador por período + teto — `avancar_resiliencia` a espelha para vida, chamada logo após, na mesma fase. Ordem no tick: dano (`fase_skills`/`fase_ataque_pnjs`) → `fase_finish` (regen) → `tick += 1`; sem aleatoriedade.
- `vida` é `i64` com init literal `100` e sem constante de máxima: criar `VIDA_MAXIMA = 100` e usá-la no init (mesmo valor, hash inalterado por isso).
- Recurso natural mensurável: `pontos_coleta` (`PontoDeColeta.posicao`, `BTreeMap`): coletar as posições em `Vec` antes do loop mutável de jogadores (dois empréstimos), `dentro_do_alcance` com `ALCANCE_RECURSO_NATURAL_M = 4.0`.
- Só 3 setups de teste fixam `nivel >= 3` diretamente; o restante da suíte sobe de nível por ticks longos. Superfície de quebra da regen base é, portanto, empiricamente desconhecida — daí o procedimento §3.
- Sem token: `ACOES_PERMITIDAS` (19), validadores e servidor intactos; só o campo novo entra na serialização (hashes absolutos de estados com jogadores feridos mudam — precedente 067/068).

## Desenho

- Constantes: `VIDA_MAXIMA = 100`, `TICKS_RESILIENCIA_BASE = 15`, `TICKS_RESILIENCIA_AURA = 6`, `ALCANCE_RECURSO_NATURAL_M = 4.0` (todos `[HIPÓTESE]`, GDD §10.5/§10.1).
- Campo `resiliencia_ticks: i64` ao fim de `Jogador` (+ init `0`, serialização ao fim de `serializar_jogadores`).
- `avancar_resiliencia`: por jogador — se `nivel < 3` ou `vida <= 0` ou `gas_lacrimogeneo_ticks > 0` ou `vida >= VIDA_MAXIMA` (neste último caso zera o acumulador): nada (acumulador congelado sob gás; zerado em vida cheia). Senão incrementa; limiar 6 se algum ponto a ≤4 m, senão 15; ao atingir, `vida += 1` (teto) e acumulador -= limiar. Continua durante coleta (nenhuma guarda de canalização — critério GDD §10.5).

## Procedimento de escopo (base × só-aura)

1. Implementar o desenho completo (base + aura) e rodar a suíte do sim.
2. Classificar falhas: (a) asserts de `vida` em jogador nível ≥3 ocioso após dano — comportamento novo correto: atualizar o assert com a regen esperada, registrando no commit; (b) qualquer falha que indique interação indevida (cura durante gás, acima do teto, burst, quebra de determinismo) — corrigir o desenho.
3. Se (a) passar de 10 testes ou tocar semântica de combate de terceiros, reduzir para **só-aura** (limiar base removido; FR-069-1 emendada com desvio) e re-rodar. A contagem observada e o escopo final vão para `evidence.md`/`converge.md`.

## Riscos

- Nível sobe por ticks também no cliente espelho — a passiva liga sozinha no nível 3 em qualquer superfície (intenção do protótipo, como as demais habilidades).
- `resistencia_ideologica`/derrota por tempo não interagem (vida não é recurso de vitória).
- R6 bloqueada (BF-007) não bloqueia a implementação pela constituição vigente.
