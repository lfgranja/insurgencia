# Requirements checklist — 101

- [x] Spec descreve comportamento e critérios de aceitação, não implementação.
- [x] Cada FR tem cenário de teste correspondente no plano.
- [x] Recusas nomeadas com códigos estáveis (sem "erro genérico").
- [x] Fora de escopo explícito (Oficina, ouro por equipe, cliente, rede).
- [x] Determinismo: todo estado novo é coberto pelo hash canônico.
- [x] Regra canônica: números do GDD citados; adaptações de protótipo marcadas `[HIPÓTESE]`.
- [x] Consumidor nomeado: jogador da Aliança no `sim`/CLI.
- [x] Nenhum item depende de R6 (não executável, BF-007).
- [x] Sem dependência de relógio, rede ou aleatoriedade.
