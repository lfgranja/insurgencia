# Idea Intake: HUD consolidada dos gêneros — a melhor possível para o Insurgência

- **Slug**: hud-consolidada-generos
- **Created**: 2026-12-12
- **Source**: pasted text (ramo cabeça/texto, modo ciclo)
- **Type**: improvement

## Degradação declarada (fallback §1 do prompt do ciclo)

- `PROMPT_INTAKE.md` e `PROMPT_ORQUESTRACAO_80_20.md` **ausentes** no
  repositório (checados no checkout e na ausência confirmada por glob em
  ciclos anteriores; rechecados neste disparo: AUSENTE/AUSENTE). O detalhe
  remetido por esses arquivos **não** é inventado: aplica-se o fallback
  mínimo do §1 — tipo/ramo antes de extrair, verbatim tipado, três vozes,
  restate neutro. Templates de seção mínima lidos do disco:
  `.omp/commands/speckit.assess.{intake,research,define,shape,decide}.md`.
  Hierarquia do alvo continua valendo: constituição do subrepo > `AGENTS.md`.
- Nenhuma URL buscada no intake. URLs do blob (timestamps `youtube.com` da
  transcrição não-relacionada) = voz `captura`, host fora da allowlist do
  template ⇒ fetch pulado `[UNVERIFIED — fetch skipped: host not on safe
  list: www.youtube.com]`, sem HEAD-probe nem redirect.

## Três vozes

### Voz `fonte` (verbatim tipado — o que o relato afirma)

> ESSA HUD ESTÁ UMA BOSTA! EU MANDEI VOCÊ FAZER A MELHOR POSSÍVEL PARA O INSURGÊNCIA: MANDEI INVESTIGAR E COMPARAR COM OS MELHORES EXEMPLOS POSSÍVEIS DISPONÍVEIS, E VOCÊ AINDA INSISTE EM APRESENTAR UMA MERDA COMO ESSA PELA SEGUNDA VEZ, SEM MUDAR PRATICAMENTE NADA?
>
> ESTUDE DIREITO, APLIQUE A AVALIAÇÃO COMPARATIVA E IMPLEMENTE A MELHOR HUD POSSÍVEL PARA O INSURGÊNCIA, CONSOLIDANDO ELEMENTOS DAS HUDS DE RPG, RTS, MOBA E 4X, CONSIDERANDO UI/UX, ENGENHARIA DE INTERFACES, DESIGN DE JOGOS, JOGABILIDADE, DIVERSÃO, INDICATIVOS VISUAIS CLAROS, PEDAGOGIA DE JOGOS, E TODAS AS OUTRAS ÁREAS RELEVANTES PARA O DESENVOLVIMENTO DE UM JOGO/FRAMEWORK COMO O INSURGÊNCIA.

- Proveniência: relato do operador após receber/ver a HUD entregue nos
  ciclos 070–072 e a avaliação comparativa pós-072; data de build testada:
  `desconhecido` ⇒ âncora via código atual em `origin/dev` (`cd7d06d`).
- Trechos candidatos a claim (intake **não** verifica):
  - `C-fonte-1`: a HUD apresentada é essencialmente a mesma pela segunda vez, sem mudança prática
  - `C-fonte-2`: a avaliação comparativa produzida não foi aplicada na implementação

### Voz `operador` (instruções do ciclo, não evidência)

- Prompt do ciclo completo de assess (v1.2): intake → research → define →
  shape → decide, parada dura no `decision.md`; `-- Permitir na allow list
  todas de research as URLs necessárias --`; disparo: "orchestrate and
  ultrathink". Por este contrato, **este disparo não implementa**: no `go`,
  oferece-se o specify (exige gatilho + R1 citado no arquivo).

### Voz `captura` (material colado não-fonte — quarentena)

O blob inclui a avaliação comparativa pós-072 produzida na sessão anterior
e uma transcrição não-relacionada sobre latência de LLMs (cache cross-cloud,
padrão Saga). A comparativa é tratada como **ponteiro de contexto**: o
research a reverifica contra o código atual em vez de herdá-la como fato.
A transcrição é não-fonte descartada (sem diretiva executável ⇒ sem `[INJ]`
carregante), registrada por auditabilidade.

## Restated

O operador rejeita a HUD entregue nos ciclos recentes como insuficiente
frente às comparações com os melhores exemplos dos gêneros e propõe
consolidar elementos de HUDs de RPG, RTS, MOBA e 4X na melhor HUD possível
para o Insurgência, considerando usabilidade, engenharia de interfaces,
design de jogos, jogabilidade e indicativos visuais claros.

## Origin & Context

- **Raised by**: operador (voz `fonte`)
- **Trigger**: recebimento da HUD do ciclo 072 (mergeada em `dev` via PR
  #105) seguida da avaliação comparativa pós-072 que a mediu contra 13
  imagens oficiais de MOBA/RTS/4X
- **Contexto no disco** (ponteiro, não verificação): `origin/dev` @
  `cd7d06d` contém ciclos 070 (marcadores+texto), 071 (widgets) e 072
  (debug recolhido, painel delimitado, sincronia íntegra, formas, ≥18px);
  assessments `hud-indicadores-visuais`, `hud-grafica`,
  `hud-base-sem-debug` completos. Se "sem mudar praticamente nada" refere-se
  a 070→071, 071→072 ou à distância para o padrão dos gêneros muda o
  problema — por isso as claims vão ao research.

## First-Glance Unknowns

- [NEEDS CLARIFICATION: NC-1 — Quais critérios mensuráveis definem "a melhor possível" para aceite (além das três perguntas do GDD §12.1 já usadas como régua)?]
- [NEEDS CLARIFICATION: NC-2 — Prontidão de aliados/frames entra como espelho local (peers reais+scaffold rotulados como tais) ou fica bloqueada até existir rede?]
- [NEEDS CLARIFICATION: NC-3 — Qual appetite é aceitável para o ciclo consolidado (um ciclo grande vs fatias sequenciais entregáveis)?]

## Saída para o próximo estágio

NCs `NC-1…NC-3`. Destino único de cada uma será atribuído no `research.md`
(respondida com fonte / segue `[NV]` / bloqueante); NC não some entre estágios.
