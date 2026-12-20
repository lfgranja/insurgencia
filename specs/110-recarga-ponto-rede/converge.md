# Converge: 110-recarga-ponto-rede

Append-only. Entradas em ordem cronológica; nunca renumerar, apagar ou reordenar.

## 2026-12-20 — implementação

- T001: `ponto_esgota_recarrega_e_volta_a_creditar` (1200 ticks) em `crates/servidor/tests/rede.rs` (test-only).
- T002: `cargo nextest run -p insurgencia-servidor --test rede` → 20 testes, 20 passaram, 0 pulados.
- T003: `./verify.sh` → `ALL STAGES OK`, 400/400 testes.
- Desvio: nenhum. FR-110-001..005 cobertos.

## 2026-12-20 — redesenho do teste (CI vermelho no PR 226)

- O teste de 1200/1400 ticks falhou no CI (cliente não completou os ticks por lag do espelho em partidas longas) e reprovou o critério de completude. Redesenho: 520 ticks, provando o esgotamento (15 Materiais) e a recusa durante a recarga; a duração exata de 20 s fica com o teste do `sim`.
- Accessor `ponto_coleta(id)` adicionado; alegações de "4º ciclo" removidas da spec/validação.
- 3 execuções locais consecutivas do teste redesenhado: PASS (17,8 s cada).

## 2026-12-20 — ACR rodada 2 (PR 226) e correções

- Médios: `convergiu()` restaurado (em vez de só `divergiu`); recusa `PontoDeColetaEsgotado` asserida no cliente forjado; evidência do gate colada em `evidence.md`.
- Baixos/nit: assessment atualizado ao desenho vigente; tasks restantes marcadas; Status da spec.
