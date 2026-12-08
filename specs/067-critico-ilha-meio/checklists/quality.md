# Checklist de qualidade — 067-critico-ilha-meio

- [x] Story/FR mapeados para T001..T004.
- [x] Efeito sobre winner/loot/pessoas ausente por construção.
- [x] Rejeições com `CodigoRecusa` específicas e monotônicos preservados.
- [x] Sem dependência nova sem autorização; sem `unsafe`/`unwrap`/`expect`.
- [x] Hash `Mundo::hash_estado` muda quando o crítico é aplicado — com teste de hash divergence + atualização de golden hashes.
- [x] Sem alterar hash canônico dos casos já existentes sem análise e teste.
