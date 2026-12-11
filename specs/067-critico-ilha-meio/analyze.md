# Análise 067 — Crítico da Ilha Meio (pré-implementação, read-only)

**Modo:** análise read-only (11). Nenhum artefato de spec/plan/tasks é alterado por esta análise; correções vão para o roadmap de validação, que é artefato desta herança. **Herança:** sessão `20261211T121658Z-ciclo-067-heranca`, a partir do head do PR #91 (`909116e`), que drena a sessão órfã `20261208T120000Z-ciclo-067-critico-ilha-meio`.

## Matriz fase → presente/ausente → desbloqueante

| Fase | Artefato | Estado |
|---|---|---|
| 00 constituição | `.specify/memory/constitution.md` v1.2.2 | presente |
| 01–04 intake/research/define/shape | `.specify/assessments/critico-ilha-meio/` | parcial: só `decision.md` (formato decision-only dos ciclos recentes; problema/pesquisa condensados na própria decisão) |
| 05 decide (R1) | `decision.md` = “hash no `Mundo::hash_estado`” | parcial: decide escopo, sem o `go` literal → adendo R1 registrado nesta herança |
| 06 specify | `specs/067-critico-ilha-meio/spec.md` (FR-067-1..4) | presente |
| 07 clarify (R3) | sem arquivo próprio (padrão do repo) | R3 = 0 clarificações; pré-condições explicitadas no desenho abaixo |
| 08 plan | `plan.md` | presente (typo de path `validations/067-…` corrigido no plano de implementação: slug é `critico-ilha-meio`) |
| 09 checklist | `checklists/quality.md` | presente |
| 10 tasks | `tasks.md` (T001..T004) | presente, mas `[x]` prematuro (nada implementado na base); será normalizado durante a implementação |
| 11 analyze | este arquivo | presente |
| 11b R6 taskstoissues | — | **não executável neste ALVO**: `resolve-tasks.sh`/adaptador ausentes (constituição v1.2.2); registrado como BF-007. Nunca simulado |
| 12 implement | — | próxima fase |
| 13 converge | `converge.md` | ausente (criar na implementação, append-only) |
| 27 validate (R4) | `.specify/validations/critico-ilha-meio/` | parcial: `test-roadmap.md` + `evidence.md` herdados; `validate.md` ausente até a evidência real |
| 26 release (R7) | `.specify/releases/critico-ilha-meio/release.md` | presente mas **prematuro** (anterior ao R4); será refeito após o R4 |

## Inconsistências encontradas e resolução

1. **FR-067-3 (“só no Deadline/Mark/Assertion”) × código real.** O `sim` **não tem** enum `Fase` (`grep "enum Fase"`, `Fase::` e `AcaoForaDeFase` = 0 ocorrências); `fase_prepare/fase_skills/…` são subetapas internas de um tick, não fases visíveis ao jogador. Criar um sistema de fases de partida só para esta ação viola o menor corte da spec §4. **Resolução:** pré-condição observável equivalente sobre o estado autoritativo — partida em curso (`resultado.is_none()`), jogador vivo (`vida > 0`) e ainda não criticou — recusada com `CodigoRecusa::AcaoBloqueada`; fôlego insuficiente com `FolegoInsuficiente`. O roadmap herdado (passos 2–4) foi corrigido para esta semântica.
2. **Campo do crítico.** O roadmap herdado esperava `Option<(tick, peer)>`. Adotado `Option<i64>` (tick da aplicação): “quem” é o dono do campo em `Jogador` e “onde” (Ilha Meio) está no nome da ação — menor serialização, mesma rastreabilidade exigida por FR-067-2.
3. **Golden hashes.** Acrescentar campo a `serializar_jogadores` muda o hash de qualquer estado com jogadores; asserts absolutos (testes de CLI/sim) serão atualizados **somente onde a falha observada provar**, com os valores produzidos pela execução.
4. **Servidor sem código novo.** O token entra em `ACOES_PERMITIDAS` (18º) e em `acao_exige_destino` como exceção sem destino; `ValidacaoComandos::validar` ganha o ramo da ação — o CLI herda whitelist, monotônicos sem avanço em recusa e `CodigoRecusa` idênticos (FR-067-4).

## Desenho (menor corte que cumpre FR-067-1..4)

- `crates/sim/src/lib.rs`: constante `CUSTO_CRITICO_FOLEGO = 5` (`[HIPÓTESE]`); campo `critico_ilha_meio: Option<i64>` em `Jogador` (+ inicialização `None`); token `"intentar_critico_ilha_meio"`; exceção em `acao_exige_destino`; `validar_critico_ilha_meio` (resultado/vida/já-criticou → `AcaoBloqueada`; fôlego → `FolegoInsuficiente`) chamado por `validar`; `aplicar_critico_ilha_meio` no padrão de `aplicar_coleta_eficiente` (conjunto por tick, débito só no sucesso, `Some(self.tick)`); ramo em `fase_skills`; campo ao fim de `serializar_jogadores` (`{critico_ilha_meio:?}`).
- `crates/cliente/src/main.rs`: tecla `N` (livre no mapa atual) agenda a ação validada no espelho (padrão de `solicitar_sincronia`: sem destino, monotônicos só avançam no aceite); linha `Crítico Ilha Meio:` na HUD via `DadosHud`; dica de tecla documentada em `DICA_TECLAS`.
- Testes: sim (válido com hash divergence + tick registrado; recusas por já-criticou/fôlego/partida encerrada/morto; sem efeito em resultado/lifes/loot; determinismo em duas instâncias), servidor CLI (token aceito produces hash; recusa sem avanço), contagem da whitelist atualizada onde houver assert absoluto.

## Riscos

- Hashes absolutos de CLI/testes mudam (esperado, plano §4): mitigado executando a suíte e colando os valores reais.
- HUD do cliente sem teste unitário (padrão existente: `main.rs` sem testes; verificação por `cargo check` + lib tests).
- R6 permanece bloqueada (BF-007) — não bloqueia esta implementação pela constituição vigente do ALVO.
