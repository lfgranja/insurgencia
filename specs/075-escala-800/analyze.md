# Analyze — Escala responsiva (075) [read-only]

- Escopo é a limitação conhecida do 074 (sobreposições a 800×600),
  nomeada na spec do 073/074 como fora do aceite — este ciclo a fecha
  com escala proporcional em vez de redesenho de layout.
- Trade-off declarado: a 800px o texto efetivo vai a ~14px (18×0,78),
  abaixo do piso de 18px válido a 1080p — proporcional a como jogos
  escalam HUD; a 900px+ o piso volta integralmente.
- Risco: `UiScale` também escala offsets/translações Px de centragem;
  o sistema responsivo corrige as duas raízes grandes (medidor/mapa).
  Demais translações pequenas (±6px) ficam como resíduo documentado.
- R6 não executável (BF-007): registrar, nunca simular.
- Sem inconsistência bloqueante; seguir para implement.
