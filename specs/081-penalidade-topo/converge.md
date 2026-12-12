# Converge — 081-penalidade-topo (append-only)

## 2026-12-12 — 1ª entrada (penalidade de grupo ×2)

- `DesafioAlavanca` ganha `penalidade_ativa` (serializado no hash):
  em `avancar_desafios_alavanca`, ≥2 jogadores vivos da mesma equipe a
  ≤4,0m (`RAIO_PRESENCA_PENALIDADE_M`, `[HIPÓTESE]` de protótipo) de uma
  alavanca ativam uma única vez os guardas reservados 101–104 em posições
  derivadas das alavancas, com o sinal `penalidade_topo:<ilha>`.
- Na captura da ilha os extras são desativados (`ativo=false`, entradas
  preservadas) e o latch é liberado no tick seguinte. Nenhuma ação nova:
  `ACOES_PERMITIDAS`, servidor e contratos intocados.
- Cliente: rótulo do feed para `penalidade_topo`; a contagem de PNJs
  ativos no debug reflete os extras (capturas headless com debug aberto:
  4 antes → 8 depois, com e sem `--bots`).
- É a fatia Fase 5 de menor risco (diagnóstico do ciclo): as alternativas
  (Discurso Inspirador, Sabotagem Estrutural) exigiriam inventar cadência
  de ataque/integridade de estrutura inexistentes no protótipo.
- R6 (`taskstoissues`) não executável neste alvo (BF-007): registrado no
  `analyze.md`, sem simulação de issue.
- Baseline append-only: entrada de `specs/081-penalidade-topo/converge.md`
  adicionada ao `converge-append-only-baseline.json` (+1).
