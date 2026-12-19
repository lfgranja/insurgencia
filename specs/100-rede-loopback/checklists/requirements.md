# Requirements checklist — 100

- [x] Spec descreve comportamento e critérios de aceitação, não implementação.
- [x] Cada FR tem cenário de teste previsto no plano.
- [x] Recusas nomeadas com códigos estáveis (`CodigoRecusa` do `sim`).
- [x] Fora de escopo explícito (LAN, NAT, hosting, deploy, contas, lobby, 5v5, cliente gráfico).
- [x] Determinismo: nenhum relógio/aleatoriedade novo no `sim`.
- [x] Regra canônica: o GDD não muda; a fatia é autorizada pelo SWE (loopback) e pelo assess `go`.
- [x] Consumidor nomeado: dois clientes em loopback e o operador que roda o servidor.
- [x] Nenhum item depende de R6 (não executável, BF-007).
- [x] Fronteira de segurança CL-7 declarada no desenho.
