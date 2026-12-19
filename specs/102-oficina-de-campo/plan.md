# Plan — 102 Oficina de Campo

**Base**: `origin/dev` `7020f7e`; worktree `.specify/queue/worktrees/oficina-102`.
**Regra canônica**: GDD §10.3 (W) e §11.5.
**Constituição**: v1.2.2; R1 = `decision.md` `go`; R3 = 0; R6 N/A (BF-007).

## Superfície de código

- `crates/sim/src/lib.rs`: constantes; 4 tokens no registro; níveis e silêncio; `Oficina` em `Mundo::oficinas`; campos `oficina_ticks/oficina_destino/oficina_recarga_ticks` e `alavanca_ticks/racao_ticks` no `Jogador`; `iniciar_oficina`, `avancar_oficinas`, compras; bônus no `atacar_no`; limiar de resiliência; hash.
- `crates/sim/tests/simulacao.rs` e `crates/servidor/tests/cli.rs`: cenários e tripwires (37 ações; 30 com destino).
- Sem mudança de cliente.

## Contrato

- `oficina_de_campo`: destino ≤3 m; 35 Fôlego + 20 Materiais; canalização 60; recarga 600; banca de 1350 ticks.
- Compras: destino na banca (≤5 m); banca ativa e aliada; preços do GDD; efeitos imediatos/buff.
- Buffs: 1800 ticks; Alavanca +10% em dano de Nó; Ração limiar 5/6.

## Testes (T-)

- T-1 whitelist/destino/nível/silêncio das 4 ações
- T-2 canalização cria banca e expira
- T-3 recusas da Oficina (saldo, 3 m, recarga, sem destino)
- T-4 dano/mover cancelam a canalização
- T-5 Bandagem debita e cura com cap
- T-6 Alavanca debita e aplica +10% no Nó
- T-7 Ração debita e acelera a resiliência
- T-8 compras exigem banca aliada e ≤5 m; banca expirada recusa
- T-9 recusas de saldo nas compras
- T-10 hash cobre bancas e buffs
- T-11 uma compra/ativação por jogador por tick

## Riscos

- "Estrutura de desafio" e "+20% de regeneração" são adaptações `[HIPÓTESE]` documentadas.
- Sem inventário: compras repetidas renovam buffs (decisão de protótipo).

## Fora de mudança

- GDD, contratos, cliente, servidor.
