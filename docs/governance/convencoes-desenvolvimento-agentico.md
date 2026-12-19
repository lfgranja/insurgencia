# Convenções de desenvolvimento agêntico

- **Origem**: `.specify/assessments/praticas-agenticas-video/decision.md` (`go` condicional; PR #186). Evidência por eixo em `sources/*.md` do mesmo assess.
- **Escopo**: como agentes e operador conduzem trabalho neste repositório (contexto, verificação, escopo, handover, instruções persistentes). Não toca regras canônicas do GDD, gates de CI nem stack.
- **Status**: convenções adotadas; os itens marcados `DEFER` **não** são adotados e só voltam com o gatilho nomeado.

## Adotadas

1. **Checkpoint Git antes de experimento ou fan-out.** Commit (ou branch descartável) antes de disparar subagentes ou experimentos arriscados; o estado funcional nunca depende de um prompt poder destruí-lo. *Evidência: prática clássica de VCS (Pro Git); mecanismo documentado nas docs de subagentes/worktrees.*
2. **Concluir só com sinal executável.** "Pronto" exige comando + saída observada no head exato (teste, compilador, hash, captura), nunca impressão de que funciona. *Evidência: Self-Debug, Reflexion, CRITIC, SWE-agent; autocorreção sem sinal externo não melhora.*
3. **Prova de fluxo de UI quando houver superfície de UI.** Abrir a aplicação (sempre `--minimizado` para agentes), percorrer o fluxo e capturar a prova headless; sem superfície de usuário, declarar `N/A — sem superfície de usuário`. *Evidência: fluxo de UI ponta a ponta é `[NV]`; a parte de código tem evidência `[EV]`.*
4. **Orçamento de contexto e notas estruturadas.** Sessão curta, notas no ledger/`STATE.md`, retomada relida do disco — nunca "continuar da memória". *Evidência: context rot medido (Lost in the Middle, RULER, NoLiMa).*
5. **Exit handover ao 2º loop (PILOTO, com métrica).** Ao entrar em loop pela segunda vez, encerrar a sessão com uma nota curta (o que mudou · o que falhou · qual teste valida a correção) e recomeçar limpo. É heurística **não medida**: registrar retrabalho por sessão antes/depois do piloto. *Evidência: direta `[NV]`; adjacente favorável (multi-turno, memória/compactação).*
6. **Subagente com fronteira e fan-out curto.** Todo spawn declara paths permitidos/proibidos, artefato único de saída e retorno resumido; escrita paralela só em worktree isolada; "poucos subagentes" é heurística, não ótimo medido. *Evidência: docs de subagentes/worktrees; custo multi-agente ~15× tokens.*
7. **Prompt com informação não inferível, não jargão inflado.** Declarar I/O, casos de borda, domínio e restrições; pedir "sênior" ou "10x" sem conteúdo não substitui especificação. *Evidência: especificidade ajuda de forma não monotônica; persona de especialista não melhora acurácia.*
8. **`AGENTS.md` curto e aditivo; regra determinística vira hook/script.** Prosa é diretriz não determinística; o que não pode falhar entra em gate/script. *Evidência: boas práticas de fornecedor (diretriz explícita, hooks para o determinístico).*

## Não adotadas (`DEFER`, com gatilho)

| Prática | Gatilho para reabrir |
|---|---|
| "Delusional prompting" (10x) como regra | A/B controlado mostrando ganho sem aumento de reward hacking |
| Tradutor de jargão como skill permanente | Avaliação held-out comparando pedido cru vs traduzido |
| Prompting multimodal por vídeo/voz | Necessidade demonstrada e ferramenta de captura disponível |
| Assinatura fixa como regra universal | Breakeven assinatura×API medido (decisão do operador, não do repo) |

## Reavaliação

Reabrir este documento quando um gatilho da tabela vencer, quando o assess for atualizado, ou a cada revisão maior de processo. Mudanças aqui seguem PR para `dev` com a tríade normal.
