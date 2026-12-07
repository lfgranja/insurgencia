# Tasks — 063-tres-alavancas-ilha-topo

**Âncora**: `origin/dev = ca06491` · **Data**: 2026-12-07 · Rastreabilidade FR-001..FR-008 / SC-001..SC-005.

## Fase 1 — Estado e regra

- [x] **T001** (FR-001) — acrescentar `Alavanca` e `DesafioAlavanca` e os campos `alavancas` /
  `desafios_alavanca` em `Mundo`, incluindo `Mundo::new`.
- [x] **T002** (FR-001, FR-002) — `adicionar_alavanca` (cria o desafio ao completar três alavancas na
  ilha) e `alavanca_mais_proxima` (2 m, desempate por menor `id`).
- [x] **T003** (FR-004) — `aplicar_sinalizar_alavanca`: ordem, progresso, captura, erro e sinais;
  retorno `true` só quando o estado muda.
- [x] **T004** (FR-005) — `avancar_desafios_alavanca` (janela 240, bloqueio 60, orçamento 1350) e
  chamada em `avancar_tick` antes de `fase_skills`; ramo da ação em `fase_skills`.

## Fase 2 — Contrato e determinismo

- [x] **T005** (FR-003) — `CodigoRecusa::AlavancaForaDeAlcance` e ramo de validação em
  `ValidacaoComandos::validar`.
- [x] **T006** (FR-005) — `fase_controle_ilhas` preserva ilha com desafio capturado.
- [x] **T007** (FR-006) — `serializar_alavancas` / `serializar_desafios_alavanca` no `hash_estado`.

## Fase 3 — Consumidor

- [x] **T008** (FR-007) — `POSICOES_ALAVANCAS_LOCAIS` e seed em `semear_espelho_local`.
- [x] **T009** (FR-007) — `solicitar_sinalizar_alavanca` (tecla `L`) e linha `Alavancas` na HUD.

## Fase 4 — Verificação

- [x] **T010** (SC-001..SC-005) — seis testes novos na sim, ajuste de `desbloqueio_q_w_e_r`, testes da
  sim, `clippy -D warnings`, `fmt --check`, `check` do cliente e os cinco gates Python.

## Cobertura de requisitos

| FR | Tasks |
|---|---|
| FR-001 | T001, T002 |
| FR-002 | T002 |
| FR-003 | T005 |
| FR-004 | T003 |
| FR-005 | T004, T006 |
| FR-006 | T007 |
| FR-007 | T008, T009 |
| FR-008 | T001–T009 (nenhuma alteração de contrato/Cargo/rede) |
