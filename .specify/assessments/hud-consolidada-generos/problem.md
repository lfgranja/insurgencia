# Problem Definition: jogar/testar lendo a tela, não o debug

- **Slug**: hud-consolidada-generos
- **Created**: 2026-12-12
- **Inputs used**: intake.md | research.md | input do usuário (relato + comparativo colado)

## Problem Statement

Quem roda e testa o Insurgência hoje não consegue responder só pela tela
primária onde estão jogador/objetivos, quem está pronto para agir, qual é o
progresso da vitória e o que acabou de acontecer no mundo — essas respostas
exigem abrir o debug recolhido, o mapa sob tecla ou ler uma parede de texto
que trunca a 720p; e, na borda temporal mais fina, até a falha da sincronia
pode passar sem nenhum sinal visível concordante entre texto e medidor.

## Affected Users & Stakeholders

- **Users**: operador/testador em sessão local (único jogador real hoje, no
  espelho local) — rejeitou a HUD entregue em dois ciclos seguidos por não
  enxergar o jogo nela `[EV, média-alta]`; paga o custo por sessão lendo
  texto/debug em vez de jogar.
- **Stakeholders**: operador (aceite por captura e por leitura do jogo;
  proibiu janelas no seu display) e o projeto (GDD §12 como contrato de
  interface; gate determinístico e screenshots obrigatórios em PR de UI).

## Goals

- Espaço legível sem tecla: posição do jogador, ilhas/objetivos e eventos
  recentes respondíveis de relance, sem abrir mapa nem debug.
- Vitória e prontidão visíveis: progresso (ilhas/nós/alavancas) e recargas
  das ações disponíveis legíveis na tela primária, sem F1.
- Integridade em toda transição: sincronia, canalização e feedback de
  gasto nunca contradizem o sim — inclusive quando criação e consumo da
  memória escalonada caem no mesmo tick.
- Piso visual honesto em 1280×720 e 800×600: nada primário cortado,
  sobreposto ou abaixo de contraste mínimo (rótulos do mapa incluídos).
- Evidência reproduzível: cada estado novo provado por captura pareada em
  venue sem janela ou marcado `[NV]` com o motivo — sem teatro de captura.

## Non-Goals

- Networking real, matchmaking, lobby, 5v5 ou prontidão de aliados
  **remotos** (sem rede no Cargo; frames, se houver, são do espelho local
  rotulados como tal).
- Customização persistente completa (posições livres, presets, temas),
  narração completa, remapeamento total e alto-contraste configurável —
  além do piso de legibilidade.
- Pausa/velocidade como feature de jogo (são no máximo instrumentos de
  teste, e só se o specify provar custo zero de determinismo).
- HUD nova do zero com assets/câmera extra; regras canônicas novas; tocar
  o sim/hash além do necessário para ler estado já público.
- Lentes de mapa de gênero (política/apelo/religião) sem decisão de regra.

## Success Metrics

- As três perguntas do GDD §12.1 respondíveis sem F1 **e** sem `M`
  (baseline hoje: sincronia/canalização sim; espaço/vitória não).
- Zero contradição texto×medidor nos 4 estados da sincronia **e** no
  gatilho same-tick (baseline hoje: borda alcançável sem latch `[EV]`).
- Zero rótulo primário <4,5:1 por cálculo nominal (baseline hoje: mapa
  não-controlado 1,38–1,69:1; debug-sobre-Meio 4,29:1 segundo auditoria
  anterior, ≥8,18:1 na recomputação do eixo de restrições — divergência a
  fechar com medição única no specify, sempre ≥4,5:1 por construção).
- Zero conteúdo primário cortado/sobreposto a 1280×720 e 800×600
  (baseline hoje: dica de teclas truncada a 720p; sobreposições por
  aritmética a 800px).
- Eventos do sim (`sinais`) visíveis como feed transitório na tela
  primária (baseline hoje: 0 consumidores gráficos; só contador no debug).
- Capturas pareadas de **todos** os estados interativos novos, ou `[NV]`
  justificado por estado com o caminho headless nomeado.
- `./verify.sh` verde local + CI verde no head exato do PR; ACR em ≤2
  rodadas sem blockers.

## Cost of Inaction

Cada sessão de teste continua exigindo debug/texto para espaço, vitória e
eventos; a rejeição do operador já se repetiu em dois ciclos e tende a se
repetir enquanto a superfície primária for a mesma arquitetura de texto —
com o agravante de que os defeitos P0 (latch same-tick, contraste do mapa,
truncamento) são baratos de corrigir e caros de explicar de novo.

## Open Questions

Herdadas do intake com destino único já dado no `research.md` (não ganham
segundo destino aqui): NC-1 resolvida por âncoras do GDD (minimapa/feed
como critério novo é decisão do decide); NC-2 resolvida como espelho
rotulado vs remoto `[NV]`; NC-3 resolvida como evidência de appetite por
opção (síntese no shape/decide).

- [NEEDS CLARIFICATION: custo ms/frame e legibilidade visual dos estados novos em janela real — validar no specify via readback headless pareado e medição; não bloqueia o decide.]
- [NEEDS CLARIFICATION: frequência real do gatilho same-tick em jogo manual — se zero na prática, o item permanece como robustez barata; validar por teste de integração no specify.]

## Restrições nomeadas

Constituição do subrepo (SDD, R1/R4/R7, R6 BF-007 não executável);
`AGENTS.md` (pt-BR, determinismo/hash, pedantic, gate `--locked`, venue sem
janela, screenshots obrigatórios); GDD §12 (três perguntas, ≥4,5:1,
cor+número+forma); Bevy 0.20.1 pinado; sim intocado no hash (`sinais` lido
por cursor, nunca drenado); teto prático ~600 LOC revisáveis por PR.
