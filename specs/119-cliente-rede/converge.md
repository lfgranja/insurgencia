# Converge: 119-cliente-rede

Append-only.

## 2026-12-20 — implementação

- T001–T003: dependência `insurgencia-rede`, flag `--servidor` com `ModoRede`/`EspectadorRede`, sistema `sincronizar_rede` em `PreUpdate` e gate de `avancar_simulacao`.
- Build: `cargo build -p insurgencia-cliente` OK (após corrigir import e 1 lint `needless_pass_by_value`).
- Smoke: `timeout 6 ./target/debug/insurgencia-cliente --minimizado --servidor 127.0.0.1:1` → janela criada, sem panic (exit 124 esperado).
- T004: `./verify.sh` → `ALL STAGES OK`, 406/406 testes (2 lentos).
- Desvio: 2 falhas de compilação/lint corrigidas no ciclo. O resultado visual conectado é [NV].

## 2026-12-20 — ACR rodada 1 (PR 251) e correções

- ALTO: congelamento silencioso com servidor inalcançável. Correção: `RedeAtiva` - o espelho só assume o mundo após o primeiro tick recebido; até lá o jogo local segue.
- Médio: `argumento_servidor` avisa em valor ausente/inválido e aceita `--servidor=<endereco>`.
- Médio (teste automatizado): a lógica extraída? Não nesta fatia - smoke manual registrado; a unidade pura da derivação não se aplica aqui.
- Baixos/nits: tasks marcadas; mídia corrigida ("construtor falha" em vez de "conexão"); docstring do renderer; `plan.md` corrigido; limitações (clone por frame, igualdade de tick, avatar no PEER_ID 1) registradas na spec.
- Correção do médio: `argumento_servidor_de` extraído e coberto por 2 testes unitários no binário (formas válidas e inválidas) - `cargo nextest run -p insurgencia-cliente` → 41/41.
