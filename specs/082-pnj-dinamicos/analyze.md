# Analyze — PNJs extras dinâmicos no cliente (082) [read-only]

- Cobertura: FR-082-1→T002 · FR-082-2→T003 · FR-082-3→T003 · FR-082-4→T004.
  Sem FR órfã.
- Constituição I (determinismo): decisão pura sobre conjuntos ordenados;
  nenhuma mudança no `sim`/hash — o cliente só espelha existência.
- Risco de captura: o venue provado (074–081) é UI-only no render target;
  mostrar malhas 3D exige compor as duas câmeras na cópia descartável —
  NC-D1 do intake. Se a composição falhar, o aceite visual cai para `[NV]`
  declarado (precedente da barra de canalização no 074), sem rebaixar a
  prova da decisão pura nem a contagem do debug do 081.
- Risco de spawn/despawn: churn limitado a 4 ids reservados; o sync
  estático (`MarcadorPnj`) já posiciona/oculta qualquer entidade com o
  componente — o dinâmico só decide existência.
- R6 não executável (BF-007): registrar, nunca simular.
- Sem inconsistência bloqueante; seguir para implement.
