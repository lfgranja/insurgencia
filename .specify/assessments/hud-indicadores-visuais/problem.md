# Problem Definition: Testar o jogo sem indicadores espaciais legíveis

- **Slug**: hud-indicadores-visuais
- **Created**: 2026-12-11
- **Inputs used**: intake.md | research.md | user input (relato do operador)

## Problem Statement

Quem testa o jogo manualmente no cliente não consegue ver onde estão os elementos de jogo (PNJs, nós, alavancas, ponto de coleta, construções) nem o progresso espacial das ações, porque a cena só renderiza terreno/ilhas/avatar/alvo e o único painel é um bloco de texto corrido com valores crus — testar o loop exige decorar posições e ler dezenas de linhas de debug em vez de jogar. (Sem verbo de implementação: o problema é a ilegibilidade espacial da tela, não a ausência de um painel.)

## Affected Users & Stakeholders

- **Users**: operador/testador manual no cliente Bevy — não localiza alvos de interação, não lê progresso de canalização/sincronia nem orientação no mapa sem o texto corrido [EV research C2/C4].
- **Stakeholders**: SWE/orquestrador — decisões de aceite do MVP (GDD §16.4/§12) dependem de confirmação visual que hoje é [NV] recorrente (ciclos 029/036 registraram [NV]) [EV]; agente implementador — qualquer verificação visual futura herda a mesma cegueira.

## Goals

- O testador localiza, só pela tela, onde agir e interagir (alavancas, ponto, nós, PNJs, construções) sem decorar coordenadas.
- O testador lê o progresso das ações canalizadas e da sincronia sem caçar ticks no texto corrido.
- O estado essencial do jogador (vida, fôlego, recursos, timers) é legível num relance, separado do debug de determinismo (hash/limites/coordenadas).
- A confirmação visual deixa de ser [NV] por construção: há algo capturável para evidenciar.

## Non-Goals

- Rede, segunda câmera/mapa de produção completo, gamepad/toque (NC-3).
- Ícones/assets externos, sistema de visão/torres, ocultação de avatar.
- Substituir o painel numérico (ele continua sendo a fonte de valores exatos) ou o hash de determinismo.
- Mudar qualquer regra do núcleo/simulação.

## Success Metrics

- Um testador identifica na cena, sem abrir texto/debug: as 3 alavancas, o ponto de coleta, os PNJs ativos e os nós (e seus estados convertido/não) — baseline hoje: nenhum visível [EV código]; medição: captura de tela no roteiro de validação do ciclo seguinte (qualitativa, com captura).
- Progresso de canalização e janela de sincronia são legíveis como medidores, não como ticks crus — baseline: 0 medidores [EV].
- Sessão manual de teste do loop completa sem consultar o bloco de texto corrido para localização (relato do operador) — baseline: impossível hoje para localização [EV código].

## Cost of Inaction

Sem indicadores, o teste manual continua inviável e toda confirmação visual permanece [NV]: os critérios visuais do GDD §12 (barra circular, destaque de alavanca com ícone, mapa com M) e os avisos de §16.4 não têm como ser exercitados no cliente, e cada ciclo futuro paga o mesmo custo de “ler debug para jogar”.

## Open Questions

- [NEEDS CLARIFICATION NC-2: janela normal × minimizada na execução relatada — segue [NV] não-carregante (research); validar com captura na próxima fase]
- [NEEDS CLARIFICATION NC-3: gamepad/toque fora da base inicial? — para o specify]
- [NEEDS CLARIFICATION: custo/frame aceitável para indicadores reconstruídos por frame — medir na implementação; hoje [NV]]

## Constraints

- Constitucionais: determinismo (indicadores leem o espelho, nunca inventam estado), sem dependência proprietária/externa no caminho (assets procedurais; fonte OFL já embarcada).
- Locais: HUD hoje é um `Text` único reconstruído por frame no binário (lógica fora da lib testável); janela sem configuração (tamanho/título/resize); entrada só por teclado.
