# Analyze — Geometria vertical em janelas baixas (079) [read-only]

- Cobertura: FR-079-1→T002 · FR-079-2→T003 · FR-079-3→T002/T004 ·
  FR-079-4→T002/T004. Sem FR órfã.
- Constituição I (determinismo): helper puro sobre constantes de layout
  existentes; nenhuma aleatoriedade/relógio; sim intocado.
- Modelo de Percent (incidente do 078): toda largura física usa
  `min(layout·fator, pct·dimensão)`; os testes travam regressões numéricas
  independentes em vez de replicar só a fórmula do helper.
- Regressão: H≥600 devolve exatamente os valores atuais (minimapa 188,
  slots 210 compacto/14 amplo, tetos 58%/92%) — o teto calculado só atua
  em H<600, evitando clipar o painel a 720p.
- Risco: altura real da fileira de slots >56px de layout (rótulos de duas
  linhas) reduziria a folga nominal de 8px — validar nas capturas; se
  estourar, o aceite cai para a folga medida, declarado no evidence.
- Abaixo de 480px de altura: limitação documentada, nunca verde fabricado.
- R6 não executável (BF-007): registrar, nunca simular.
- Sem inconsistência bloqueante; seguir para implement.
