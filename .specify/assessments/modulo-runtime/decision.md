# Decisão enxuta — modulo-runtime (feature)

- **Slug**: modulo-runtime
- **Decided**: 2026-12-18
- Veredito: go

**Roteamento (80/20 §4 + Anexo F)**: IMPLEMENTAÇÃO do item de backlog
"Módulos externos em runtime", herdada de sessão anterior (posse
confirmada pelo SWE em 2026-12-18). Consumidor nomeado: servidor CLI e
`sim` como biblioteca. Trabalho já compila; faltavam testes, artefatos SDD
e acabamento (clippy pedantic), produzidos neste ciclo.

**Escopo**: contrato tipado do Módulo e conferência (contratos);
`ErroModulo`/`carregar_modulo`/`codigo_erro_modulo` (sim); `--modulo DIR`
e relatório estável (servidor); testes das três camadas; SDD completo.

**Adaptações declaradas**: o `sim` não faz I/O (closure vinda do
chamador); as regras do Módulo são validadas por hash mas não executadas
pelo motor neste ciclo.

**Sucesso**: `./verify.sh` verde; PR com mídia visual e declaração de
ausência de mudança visível; ACR ≤2 rodadas; merge em `dev` e promoção
escalada. R6 não executável (BF-007).
