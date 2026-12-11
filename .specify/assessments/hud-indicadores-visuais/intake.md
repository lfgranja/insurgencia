# Idea Intake: HUD base e indicadores visuais para testar o jogo

- **Slug**: hud-indicadores-visuais
- **Created**: 2026-12-11
- **Source**: pasted text (operador, primeira mão — executou e testou o jogo nesta sessão)
- **Type**: improvement

## Idea (as captured)

> Rodei e testei.
> Não há nenhum indicador visual de nada, exceto as mensagens de debug.
> Crie o melhor HUD base e elementos de tela suficientes para testarmos o jogo sem a necessidade das mensagens de debug.

Nota de captura: a mensagem colada continha ainda, após o pedido, uma transcrição longa e duplicada de vídeo sobre infraestrutura de agentes (latência, cache, sagas) sem relação com o pedido — material estranho/ambiente, **descartado sem extração de claims** (não é a fonte desta ideia; nenhum trecho foi usado).

## Restated

Após executar o jogo, o operador relata que a tela não oferece indicadores visuais além de mensagens de debug, e pede uma base de HUD/elementos de tela que permita testar o loop de jogo sem depender dessas mensagens.

## Origin & Context

- **Raised by**: operador (voz fonte = voz operador: relato de teste próprio executado nesta sessão, logo após a execução do cliente na sessão anterior)
- **Trigger**: execução do cliente Bevy nesta sessão (janela aberta brevemente pelo agente a pedido do operador) seguida de teste pelo próprio operador
- **Voz de captura**: agente orquestrador (este intake); nenhuma fonte externa foi buscada nesta fase

## First-Glance Unknowns

- [NEEDS CLARIFICATION NC-1: o relato “nenhum indicador visual” é literal ou refere-se à ausência de indicadores espaciais/de estado legíveis para testar o loop (o cliente já tem um painel de texto extenso)? Quais elementos faltantes bloqueiam o teste: direção/objetivo, marcadores de pontos de interesse, estado do jogador legível, timers?]
- [NEEDS CLARIFICATION NC-2: a execução relatada foi com janela normal ou minimizada (`--minimizado`), e em que tamanho/resolução? (afeta se a ausência percebida inclui a cena 3D)]
- [NEEDS CLARIFICATION NC-3: a base deve cobrir apenas teclado/mouse (estado atual) ou já prever gamepad/toque previstos no GDD §9?]
