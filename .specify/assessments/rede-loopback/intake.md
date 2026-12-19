# Intake — rede-loopback

- **Slug**: rede-loopback
- **Data**: 2026-12-19
- **Origem da ideia**: assess `rede-real` rodada 3 (`go` condicional) + autorização do SWE para loopback (2026-12-18).
- **Pedido**: especificar a fatia mínima de rede autoritativa em loopback: servidor contínuo, snapshot serializável, 2 clientes e hash conferido.
- **Contexto já implementado**: `sim` determinístico com `hash_estado`, servidor CLI headless, `contratos` v1; spike `[EV]` de Lightyear UDP em loopback com 2 clientes e hash do `sim` conferido (`tools/spike-rede`).
- **Desvios**: rota curta herdada — o funil completo (intake → research → problem → concept → decision) vive em `.specify/assessments/rede-real/`; aqui se registra a filiação e o veredito, sem novo ciclo de pesquisa.
- **Fora de escopo**: LAN, NAT, hosting público, deploy, contas, lobby, matchmaking, 5v5 público, cliente gráfico.
- **[NEEDS CLARIFICATION]**: nenhuma (as NCs foram resolvidas nas rodadas 2–3 do `rede-real`).
