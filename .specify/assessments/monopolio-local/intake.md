# Intake — monopolio-local (Aliança Mercantil E)

- **Slug**: monopolio-local
- **Data**: 2026-12-18
- **Origem da ideia**: GDD §10.7, habilidade **E — Monopólio Local** da Aliança Mercantil; backlog do ROADMAP ("habilidades restantes da Fase 5").
- **Pedido**: materializar no `sim` o E da Aliança: por 8 s, ninguém além da Aliança coleta no ponto e a reserva do time rende 5 de Ouro por segundo.
- **Contexto já implementado**: Ouro de time (`Mundo::ouro`, ciclo 096), pontos de coleta com estoque/recarga/canalização (`PontoDeColeta`), validação central por ação (`ValidacaoComandos::validar`) e hash canônico cobrindo pontos de coleta e Ouro.
- **Fora de escopo**: W (Rotas Comerciais) e R (Boicote Geral) da Aliança; itens e Oficina de Campo; classes/funções por jogador (o protótipo não as modela).
