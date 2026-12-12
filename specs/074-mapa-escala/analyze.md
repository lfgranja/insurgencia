# Analyze — Mapa M + escala (074) [read-only]

- Escopo é correção de defeitos nomeados na evidence do 073 (mapa `M`,
  800×600) + prova visual pendente (canalização): nenhum item novo de
  produto, nenhuma regra nova, sim intocado.
- Risco principal é diagnóstico errado do mapa `M` (venue vs código):
  a T001 captura o código atual em Xvfb (mesma venue das capturas do
  072, onde a UI renderizava) antes de qualquer fix — se renderizar lá,
  o defeito é de captura/apresentação e se documenta, sem tocar código
  por achismo.
- R6 (`taskstoissues`) não executável (BF-007): registrar, nunca simular.
- Teto de escopo: se o diagnóstico mostrar que o fix do mapa exige
  redesenho do painel (geometria assada 560×400), parar e escalar com
  o diagnóstico em vez de inflar o ciclo.
