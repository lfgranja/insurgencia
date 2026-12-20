# Converge: 103-aceite-captura-forjada

Append-only. Entradas em ordem cronológica; nunca renumerar, apagar ou reordenar.

## 2026-12-20 — implementação

- T001/T002: `ClienteRede` com forja parametrizável (`forjado: Option<(String, Option<(f64, f64)>)>`; `novo(..., forjado: bool)` mantém `nao_existe`); `ServidorRede::ilhas_capturadas()` adicionado.
- T003: teste `captura_forjada_recusada_e_ilha_neutra` em `crates/servidor/tests/rede.rs`.
- T004: `cargo nextest run -p insurgencia-servidor --test rede` → 12 testes, 12 passaram, 0 pulados (inclui o novo, 2,323 s).
- Desvio: nenhum. FR-103-001..005 cobertos.

## 2026-12-20 — ACR rodada 1 (PR 210) e correções

- Achado alto: a asserção de ilha neutra é vazia (mundo da fatia sem ilhas) e a recusa de alcance só ocorre por ausência de alavancas. Correção: alegações rebaixadas em `spec.md` (limitação explícita), comentário no teste e `Out of Scope` com o motivo (snapshot não transporta estado de ilha). O teste mantém a guarda estrutural.
- Achado médio: contador de replicação casava só o nome da ação. Correção: casa `peer_id` + `seq` do comando forjado (`forjado_seq`).
- Achado baixo: `novo_com_acao_forjada` agora envia o destino exato (inclusive ausente); o destino padrão só existe no caminho normal de `mover`.
- Achados baixos restantes: tasks marcadas; evidência repinada ao head final.
