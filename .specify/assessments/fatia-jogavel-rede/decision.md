# Decision: fatia jogável na rede

- **Slug**: fatia-jogavel-rede
- **Decided**: 2026-12-20
- **Veredito**: go
- **Go scope**: conditional
- **Conditions**:
  - C1: a fase 1 (extração de `crates/rede`) mantém o gate do `servidor` verde antes de qualquer mudança no cliente.
  - C2: a entrada do jogador usa apenas ações de `ACOES_PERMITIDAS`; nenhuma regra nova.
  - C3: o aceite da fatia exige 2 clientes conectados por endereço direto no mundo semeado, jogando.

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Cliente jogável e rede existem separados; não há multiplayer jogável. |
| Evidence strength | strong | Dependências, loop local, protocolo e cliente de teste lidos no head. |
| Value vs. inaction | strong | É a fatia que o operador pediu; valor visível. |
| Feasibility / appetite fit | adequate | 4 fases, cada uma um ciclo; a fase 1 é refatoração pura com gate. |
| Strategic fit | strong | Conecta o aceite §16.4 ao jogo de verdade. |
| Risk posture | adequate | Cliente puxar rede é decisão de stack; mitigada pela extração (B) e pelo gate. |

## Handoff

- Problema: não há jogador humano no servidor autoritativo.
- Conceito: B em 4 fases.
- Dentro: extração, conexão do cliente, entrada, LAN. Fora: lobby, contas, internet pública.
- Sucesso: 2 clientes jogável em LAN no mundo semeado.
- Unknowns: comportamento da renderização sob snapshots (fase 2), sensação de input (fase 3), latência LAN (fase 4).
