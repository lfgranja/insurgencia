# Plano 067 — Crítico da Ilha Meio

**ID do feature:** `067-critico-ilha-meio` · **Backlog:** BF-009a · **Decisão de escopo:** hash no `Mundo::hash_estado` (campo em `Jogador` + inclusão em `serializar_jogadores` + token em `ACOES_PERMITIDAS`).

## 0. Sequência

1. Escopo e decisão (já definidos em `.specify/assessments/critico-ilha-meio/decision.md`).
2. Especificação e tasks (FR-067-1..4, T001..T004) — **já prontos** (`specs/067-critico-ilha-meio/`).
3. Implementação: novo campo em `Jogador` + inclusão em `serializar_jogadores` + token em `ACOES_PERMITIDAS` (ou justificativa) + validação/agendamento com pré-condição de fase + sistema cliente de exibição do estado de crítico (complementar ao hash).
4. Testes: casos no `sim` (válido, rejeitado por fase/monotônico/destino/nível), ausência de mudança em winner/loot/pessoas, **hash divergence quando aplicado**, hash convergence/ausência de efeito colateral; atualizar golden hashes existentes junto (o campo novo muda a serialização de jogadores).
5. R4: `validate.md` aprovado antes de R7; R7: `release.md` com SemVer + changelog ligando FR/T + rollback.

## 1. Entregáveis

- `crates/sim/src/lib.rs`: campo em `Jogador`, inclusão em `serializar_jogadores`, token em `ACOES_PERMITIDAS`, ação `intentar_critico_ilha_meio`, validação/agendamento, pré-condição de fase.
- `crates/cliente/src/main.rs` (e `src/lib.rs` se necessário): exibição do estado de crítico no cliente (complementar ao hash já exibido).
- `crates/sim/tests/simulacao.rs`: testes de hash divergence + ausência de efeito em winner/loot/pessoas + rejeições.
- `.specify/validations/067-critico-ilha-meio/{test-roadmap.md, evidence.md}`: roteiro + evidência.
- `.specify/releases/067-critico-ilha-meio/{release.md}`: SemVer + changelog.

## 2. Fronteiras e riscos

- Inserção de campo em `Jogador` muda os hashes de todos os testes que verificam hash canônico — **atualizar golden hashes junto** com a entrega (o teste de hash é a prova de que o estado novo é determinístico).
- Risco de goldens quebrados: mitigado com teste de hash divergence/convergence dirigido ao comportamento e ao não-comportamento.
- Scope: sem efeito sobre winner/loot/pessoas (vitoria, loot, súditos, PNJs, fotos de vitória) — exatamente o que BF-009a exige.
