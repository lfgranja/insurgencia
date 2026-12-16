# Release R7 — sabotagem-estrutural

**SemVer:** MINOR no changelog local. A versão do workspace permanece
`0.1.0` (protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-16

## Changelog

- Artesão R (Sabotagem Estrutural, GDD §10.3) implementado: canalização
  de 4 s interrompível contra um Nó a até 5 m (custo 45 de Fôlego + 30
  Materiais, recarga 100 s, nível 6), cancelável por mover, dano,
  silêncio, alvo convertido, morte ou saída de alcance; no completion,
  dano direto limitado pelo GDD §6.2, inoperância de 8 s no Nó e sinal.
  Sem o bônus de +25% da marca (a Análise do protótipo marca só PNJ,
  declarado). Cliente: tecla `1` + 11º slot `1 Sabot.` com o progresso da
  canalização no rótulo (fileira 924px).

## Rastreabilidade

- FR-089-1..5, T001–T009 (`specs/089-sabotagem-estrutural/tasks.md`).
- Assess com `go`: `.specify/assessments/sabotagem-estrutural/decision.md`.
  Sem bug associado. R6 N/A (BF-007): sem adapter, nada simulado.

## Rollback

Reverter os commits do ciclo; o token sai da whitelist, os campos
`sabotagem_*` somem do hash (goldens voltam), o helper de dano do §6.2
volta a viver só em `atacar_no`, os hooks de cancelamento somem e a
fileira volta a 10 slots/848px. Sem migração de dados.
