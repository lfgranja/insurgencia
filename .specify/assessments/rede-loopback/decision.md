# Decisão enxuta — rede-loopback

- **Slug**: rede-loopback
- **Decided**: 2026-12-19
- Veredito: go

**Herda**: `.specify/assessments/rede-real/decision.md` rodada 3 (`Go scope: conditional`) e o spike `[EV]` de 2026-12-18 (`tools/spike-rede`: Lightyear UDP loopback, 2 clientes, hash do `sim` conferido).

**Conditions** (da fatia especificada em `specs/100-rede-loopback/spec.md`):

1. Restrito a loopback (`127.0.0.1`); LAN, hosting, contas e deploy fora.
2. CL-7 desde o desenho: identidade do transporte, validação autoritativa, teto por peer, replicação mínima.
3. ADR-004 mantida (Lightyear); a dependência entra no workspace só nesta fatia e é revista no plan.
4. R6 N/A (BF-007); R4 antes de R7.

**Ramos**: specify/go. **Cliente**: fatia headless; sem tecla/HUD.
