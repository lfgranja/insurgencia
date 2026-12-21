# Converge: 118-espectador-compartilhado

Append-only.

## 2026-12-20 — implementação

- T001: `Mundo` deriva `Clone` em `crates/sim/src/lib.rs` (sem cascata).
- T002: `EspectadorCompartilhado` em `crates/rede/src/espectador.rs` (thread constrói o cliente, publica sob Mutex, erro de bind por canal, `encerrar`/`Drop`).
- T003: `espectador_compartilhado_espelha_em_thread` em `crates/servidor/tests/rede.rs`.
- T004: `./verify.sh` → `ALL STAGES OK`, 406/406 testes (2 lentos) após 2 correções de lint (`match_same_arms`, `single_match_else`).
- Desvio: 2 falhas de lint no gate, corrigidas no ciclo. FR-118-001..005 cobertos.

## 2026-12-20 — ACR rodada 1 (PR 249) e correções

- ALTO: o erro real de bind era mascarado como `EnderecoAusente`; o canal agora transporta o `ErroRede` verdadeiro.
- Médio: teste usa `aguardar()` (join) em vez de `encerrar()` concorrente, sem corrida; tasks marcadas; evidência preenchida.
- Limitação registrada: o caminho de erro não é forçável em teste com a API atual (o cliente não faz bind no endereço do servidor).
