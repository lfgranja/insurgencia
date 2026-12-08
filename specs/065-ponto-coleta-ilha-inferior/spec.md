# Spec — Ponto de coleta da Ilha Inferior (`coletar_ponto`)

## Contexto

Implementa a ação `coletar_ponto` (17º token de `ACOES_PERMITIDAS`), fechando o
critério GDD §16.4 da Ilha Inferior: ponto fixo em `POSICAO_PONTO_COLETA = (-4.0, 4.0)`
com estoque de `CICLOS_ESTOQUE_PONTO = 3` ciclos, cada ciclo valendo
`MATERIAIS_POR_CICLO_PONTO = 5` materiais em `TICKS_CICLO_PONTO_COLETA = 90` ticks,
recarga de `TICKS_RECARGA_PONTO_COLETA = 600` ticks e alcance `ALCANCE_PONTO_COLETA_M = 1.0`.

## Comportamento

- Comando `coletar_ponto` exige destino igual ao ponto fixo e jogador dentro do alcance.
- Ao agendar, abre canalização de 90 ticks; ao completar, credita 5 materiais e decrementa o estoque.
- Estoque esgotado → recusa `PontoDeColetaEsgotado` e inicia recarga de 600 ticks.
- Recarga decrementa em `avancar_pontos_coleta`; ao zerar, repõe o estoque.
- Sair do alcance cancela a canalização e zera o ciclo (não o estoque).
- Hash de estado inclui `pontos_coleta`.

## Consumidor

Cliente Bevy (tecla `J`), servidor headless (`coletar_ponto`), espelho local.
