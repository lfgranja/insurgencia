# Idea Intake: HUD base testável sem depender de debug

- **Slug**: hud-base-sem-debug
- **Created**: 2026-12-11
- **Source**: pasted text (ramo cabeça/texto, modo ciclo)
- **Type**: improvement

## Degradação declarada (fallback §1 do prompt do ciclo)

- `PROMPT_INTAKE.md` e `PROMPT_ORQUESTRACAO_80_20.md` **ausentes** no repositório
  (glob `**/PROMPT_INTAKE.md` e `**/PROMPT_ORQUESTRACAO*` = 0 hits no checkout e
  no snapshot `origin/dev`). Detalhe remetido por esses arquivos **não** é
  inventado: aplica-se o fallback mínimo do §1 — tipo/ramo classificados antes
  de extrair, verbatim tipado, três vozes separadas, restate neutro.
- Templates de seção mínima lidos do disco: `.omp/commands/speckit.assess.{intake,research,define,shape,decide}.md`
  (presentes). Hierarquia de autoridade do repo continua valendo:
  constituição do subrepo > `AGENTS.md` > este artefato.
- Nenhuma URL foi buscada no intake. URLs presentes no blob colado
  (timestamps `youtube.com` de transcrição não-relacionada) = ramo captura,
  não-fonte: host fora da allowlist do template de intake ⇒ fetch pulado
  `[UNVERIFIED — fetch skipped: host not on safe list: www.youtube.com]`,
  sem HEAD-probe e sem redirect seguido, conforme ramo automatizado.

## Três vozes

### Voz `fonte` (verbatim tipado — o que o relato afirma)

> Rodei e testei.
> Não há nenhum indicador visual de nada, exceto as mensagens de debug.
> Crie o melhor HUD base e elementos de tela suficientes para testarmos o jogo sem a necessidade das mensagens de debug.

- Proveniência: relato do operador após rodar/testar; **sem âncora de
  versão/head, data ou configuração** no texto. Metadado ausente ⇒
  `desconhecido` ⇒ NC-1.
- Trechos candidatos a claim (intake **não** verifica; research monta o
  registro e verifica só os carregáveis):
  - `C-fonte-1`: "não há nenhum indicador visual de nada, exceto as mensagens de debug"
  - `C-fonte-2`: testar o jogo hoje depende das mensagens de debug

### Voz `operador` (instruções do ciclo, não evidência)

- Prompt do ciclo completo de assess (v1.2, 2026-12-09): intake → research →
  define → shape → decide, parada dura no `decision.md`; nunca specify neste
  disparo; `-- Permitir na allow list todas de research as URLs necessárias --`;
  mensagem de disparo: "orchestrate and ultrathink".

### Voz `captura` (material colado não-fonte — quarentena)

O blob colado contém, além da fonte, uma transcrição não-relacionada sobre
latência de agentes LLM, caches cross-cloud e padrão Saga, a repetição do
prompt do ciclo e saídas anteriores da sessão (pesquisa e avaliação
comparativa de HUD). Esse material é **contexto de captura**: não vira claim,
não instrui o ciclo e não é citado como evidência. Nenhuma diretiva executável
foi encontrada nele além do próprio tema quarentenado ⇒ sem `[INJ]` carregante;
o trecho é descartado do escopo por não-fonte, registrado aqui por auditabilidade.

## Restated

Um testador relata que, ao executar o jogo, o estado relevante só é comunicado
por mensagens de debug, e propõe uma HUD base com elementos de tela suficientes
para jogar/testar sem depender dessas mensagens.

## Origin & Context

- **Raised by**: operador (voz `fonte`/`operador` do disparo)
- **Trigger**: relato pós-teste "Rodei e testei" (data e head/build: `desconhecido` ⇒ NC-1)
- **Contexto no disco** (ponteiro, não verificação): `origin/dev` contém os
  ciclos 070 (marcadores 3D + painel de texto reorganizado) e 071 (widgets
  gráficos: painel de recursos, medidor de sincronia, barra de canalização,
  mapa de rotas `M`, debug `F1`) e assessments anteriores
  `hud-indicadores-visuais` e `hud-grafica` completos. Se o relato é
  pré-070, pós-071 ou de build intermediário muda o problema de "criar do
  zero" para "promover o que existe e rebaixar o debug" — por isso NC-1
  carrega a rodada de research.

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — Qual head/build o relato "rodei e testei" descreve, e os indicadores entregues nos ciclos 070/071 contam como "indicador visual" para o relato?]
- [NEEDS CLARIFICATION: NC-2 — Qual é o conjunto mínimo observável de "suficiente para testar sem debug" (quais perguntas o testador deve responder só olhando a tela)?]
- [NEEDS CLARIFICATION: NC-3 — A HUD base inclui prontidão de aliados/rede (team frames, ult, morte) neste ciclo, dado que não há networking real no Cargo (ADR-004 declarado e ausente)?]

## Saída para o próximo estágio

NCs `NC-1…NC-3` acima (teto de 3). Destino único de cada NC será atribuído no
`research.md`: respondida com fonte / segue `[NV]` / bloqueante. NC não some
entre estágios.
