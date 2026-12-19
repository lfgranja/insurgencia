# Validate (R4) — rede-loopback

**Estado: aprovado.** Aprovado para `release.md` e PR.

## Conferência contra a spec (FR-100-1..8)

- FR-100-1: fronteira loopback explícita (`127.0.0.1`, endereço efêmero) na spec e no plan.
- FR-100-2: `Snapshot` mínimo e determinístico definido no plan (T001).
- FR-100-3: servidor contínuo e validação autoritativa mapeados (T002/T003).
- FR-100-4: cliente de teste com espelho e comparação de hash (T004).
- FR-100-5: divergência de hash encerra com erro explícito (T004/T005).
- FR-100-6: condições CL-7 declaradas como requisitos de desenho.
- FR-100-7: nenhum relógio/aleatoriedade novo no `sim`.
- FR-100-8: transporte Lightyear UDP (ADR-004) com a configuração de features provada no spike.

## Gates desta rodada

- 6 gates Python: PASS (ver `evidence.md`).
- Execução dos testes de aceitação: pertence ao ciclo de implementação (não há código de produto nesta entrega).
