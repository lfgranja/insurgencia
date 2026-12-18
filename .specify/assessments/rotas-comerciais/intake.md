# Intake — rotas-comerciais (Aliança Mercantil W)

- **Slug**: rotas-comerciais
- **Data**: 2026-12-18
- **Origem da ideia**: GDD §10.7, habilidade **W — Estabelecer Rotas Comerciais** da Aliança Mercantil; backlog da Fase 5 (`ROADMAP.md`, habilidades restantes após 097).
- **Pedido**: materializar no `sim` o W da Aliança: passagem temporária de 20 s entre dois pontos, 10 de Ouro ao time por travessia aliada (até 8), aberta após 2 s de canalização; dano cancela a canalização sem devolver o custo.
- **Fonte canônica**: `docs/GDD - Insurgência.md` §10.7 (W e critérios de aceitação) e §11 (Ouro do time).
- **Contexto já implementado**: Ouro do time (`Mundo::ouro`, ciclo 096); geometria de segmentos (`segmentos_se_cruzam`, Linha de Defesa 090); canalização cancelável por dano/movimento (`sabotagem_estrutural` 089, `plano_mestre` 094); hash canônico por estrutura.
- **Desvios**: rota curta declarada (autor único, sem fan-out): research restrito à leitura do GDD e do código do `sim`; define compacto; shape com 2 opções; decide integral.
- **Fora de escopo**: R (Boicote Geral) da Aliança; itens/Oficina de Campo (Artesão W); mapa posicional de ilhas; cliente (tecla/HUD), como nos ciclos 096/097; rede real.
- **[NEEDS CLARIFICATION]**: NC-1 como interpretar "entre ilhas" num sim sem mapa? NC-2 o que conta como uma travessia? NC-3 a recarga começa no início ou na conclusão da canalização?
