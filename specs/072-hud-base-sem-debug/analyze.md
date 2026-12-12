# Analyze — HUD base sem depender de debug (072) [read-only]

Revisão cruzada spec/plan/tasks × assess (`hud-base-sem-debug`) × GDD §12 ×
código atual em `origin/dev`. Escrita somente em `.specify/`; nenhuma fonte
foi alterada por este artefato.

## Consistência

- Toda FR-072-1..7 mapeia para tasks T002–T010 e para os critérios de
  aceite da spec; nenhum item do decide (1–5, 10 `ADOPT`) ficou sem tarefa,
  e os itens `DEFER`/`REJECT` (6–9) estão fora de escopo na spec — sem
  contradição.
- `plan.md` respeita as restrições: diff mínimo em `crates/cliente/`, sim
  intocado (hash determinístico preservado), lib pura para a lógica nova,
  nenhuma dependência nova, nenhum `UiScale` global (rejeitado com motivo).
- R1: assess com `Verdict: go` presente no histórico da branch (cherry-pick
  de `e476a1c`) antes do specify. R3: nenhum esclarecimento novo necessário
  — as três NCs do intake já têm destino no `research.md` do assess.
- Tamanho do PR: código + lib + testes + docs/evidência; se o diff de
  código+venda passar de ~600 LOC revisáveis úteis, dividir a evidência
  (capturas) do código em commit separado na mesma branch, sem reescrever
  histórico.

## Riscos e lacunas carregadas

- **R6 não executável (BF-007)**: `taskstoissues` não roda neste alvo até o
  adaptador existir. Registrado aqui como bloqueio; **nenhuma** issue será
  simulada e nenhum `gh` improvisado — as `T###` ficam rastreadas em
  `tasks.md` e nos commits/PR. Escalar ao SWE somente se a governança exigir
  o adapter antes do merge (precedente dos ciclos 070/071: seguir com o
  bloqueio registrado).
- Legibilidade em janela real/minimizada e custo ms/frame: `[NV]` até as
  capturas pareadas (T010) — aceite definido na spec, não premissa.
- Geometria px-fixa do mapa (560×400) fora do corte mínimo: em 800×600 cabe;
  abaixo disso é item 6 `DEFER` do assess, não regressão deste ciclo.
- O latch de falha é armado pela subida da **soma do gás de todos os
  peers** (corrigido na ACR rodada 1 do 072, commit `86f8f1d`; redação
  original desta linha dizia “jogador local”) — se o sim mudar a
  semântica do gás escalonado, o helper continua puro, mas o gatilho no
  cliente deve ser revisto junto. (Errata registrada no ciclo 073.)

## Veredito do analyze

Sem inconsistência bloqueante. Seguir para implement (já em curso no mesmo
ciclo, diff mínimo), converge append-only, validate aprovado antes de
release, e tríade de merge em `dev/` (CI verde no head exato + roteiro
evidenciado + ACR independente).
