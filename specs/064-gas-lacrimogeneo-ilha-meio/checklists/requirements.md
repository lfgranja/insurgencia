# Checklist de requisitos — 064 gás lacrimogêneo

Revisão de qualidade dos requisitos (não é prova de implementação).

- [x] Cada requisito tem comportamento observável e consumidor nomeado.
- [x] Os valores vêm de fonte canônica do GDD (§7:311, §16.4, §10.5:664,
      §10.6:687-692) e as simplificações estão marcadas `[HIPÓTESE]`.
- [x] Nenhum requisito depende de topologia, rede ou decisão canônica nova.
- [x] Fora de escopo explícito (nuvem de gás, morte por gás, Ilha Central).
- [x] Critérios de aceitação mapeados para testes nomeados (`analyze.md`).
- [x] Determinismo preservado: sem ponto flutuante no dano, sem relógio.
- [x] Nenhuma ação nova em `ACOES_PERMITIDAS` e nenhum código de recusa novo.
- [x] Hash canônico cobre o estado novo.
- [x] Documentação afetada identificada (`AGENTS.md`, `PROGRESSO`, `STATE`).
- [x] Rollback descrito no release (reverter o commit restaura o contrato
      anterior, incluindo o teste de janela nova).
