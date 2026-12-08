# Tasks 064 — Gás lacrimogêneo na entrada escalonada da Ilha Meio

- [x] **T001** — Adicionar constantes de gás, memória escalonada e ponto de
  expulsão em `crates/sim/src/lib.rs` (FR-064-1, FR-064-3, FR-064-6).
- [x] **T002** — Adicionar `sinalizadores_escalonados` e
  `escalonada_ticks_restantes` ao `Mundo` e inicializá-los em `Mundo::new`
  (FR-064-1).
- [x] **T003** — Adicionar `gas_lacrimogeneo_ticks` e `gas_lacrimogeneo_decimos`
  ao `Jogador` e inicializá-los em `adicionar_jogador` (FR-064-3, FR-064-4).
- [x] **T004** — Memorizar a tentativa incompleta em `avancar_sincronias` e
  expirá-la após `TICKS_MEMORIA_ESCALONADA` (FR-064-1).
- [x] **T005** — Detectar entrada escalonada em
  `registrar_sinalizacao_sincronia` e disparar `aplicar_gas_lacrimogeneo`
  (FR-064-2).
- [x] **T006** — Implementar `avancar_gas` com dano em décimos pela rota única,
  resistência do escudo, expulsão e sinais (FR-064-3, FR-064-4, FR-064-6).
- [x] **T007** — Suspender a regeneração de Fôlego durante o gás (FR-064-5).
- [x] **T008** — Incluir gás e memória escalonada no `hash_estado` (FR-064-7).
- [x] **T009** — Exibir `Gás lacrimogêneo` na HUD do cliente (FR-064-8).
- [x] **T010** — Escrever os seis testes de aceitação e atualizar
  `sinal_apos_janela_expirada_nao_inicia` (critérios de `define.md`).
- [x] **T011** — Atualizar `AGENTS.md`, `docs/PROGRESSO.md`,
  `.specify/memory/STATE.md` e `.specify/feature.json`.
- [x] **T012** — Rodar gate local (`./verify.sh`), gates Python e publicar PR.
