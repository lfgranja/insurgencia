# Concept: HUD base e indicadores visuais

- **Slug**: hud-indicadores-visuais
- **Created**: 2026-12-11
- **Recommended option**: A — Indicadores espaciais mínimos + painel legível

## Options

### Option A — Indicadores espaciais mínimos + painel legível
- **Sketch**: Na cena, cada elemento de jogo ganha presença visual procedural simples reutilizando os builders existentes (malhas cones/cilindros/caixas sem textura): PNJs, súditos, nós (com cor/estado convertido), alavancas, ponto de coleta, barreiras/pontes/armadilhas do espelho. Ao aproximar-se de um elemento interagível, um prompt contextual nomeia a tecla/ação (padrão GDD §12.3). Uma seta/indicador de borda aponta o objetivo interagível mais próximo com distância. O painel vira blocos legíveis (vida/fôlego/recursos como barras textuais-widget simples; progresso de canalização e janela de sincronia como medidores), mantendo o bloco numérico de debug recolhível/secundário. Lógica de apresentação (o que mostrar, limiares, formatação) mora na lib pura com testes, como `hash_curto`.
- **Appetite**: small (budget: dias de tela, sem asset externo novo)
- **Trade-offs**: resolve localização + progresso (os dois bloqueios [EV]) com o pipeline procedural atual; sacrifica mapa completo e polimento visual. Risco: custo/frame se reconstruir widgets ingênuo — mitigado por padrão de atualização só quando o estado exibido muda (a validar) e pela lib testável.
- **Rabbit holes**: sistema de câmera que segue o avatar (hoje fixa — pode virar escopo); colisão/legibilidade com muitas entidades sobrepostas; ícones dedicados por elemento.

### Option B — Mapa de rotas dedicado (tecla M, estilo GDD §12.3)
- **Sketch**: além da opção A, um mapa/malha de rotas sobreposto (canvas 2D na UI) com ilhas, estado capturada/tracejado, posição do jogador e pontos de interesse, abrindo/fecha com M sem pausar.
- **Appetite**: medium (budget: semanas de tela)
- **Trade-offs**: resolve também orientação global (segundo bloqueio parcial); porém a câmera fixa já mostra o arquipélago inteiro no espelho atual, reduzindo o ganho marginal agora. Rabbit holes: escala/projeção mundo↔mapa, camadas do mapa, interação com a janela sem tamanho configurado.

### Option C — Do-nothing (manter o painel de texto corrido)
- **Sketch**: nenhuma mudança de tela; teste manual continua por texto/debug.
- **Appetite**: small (zero)
- **Trade-offs**: zero custo e zero risco; mantém o bloqueio integral de teste visual e o [NV] recorrente de confirmação visual. Considerada e rejeitada como insuficiente para os goals (não entrega nenhum).

## Recommendation

**Option A.** É a menor que entrega os três goals espaciais (localizar, ler progresso, estado num relance) reusando o pipeline procedural e a disciplina lib-testável já existentes; B fica como evolução natural pós-base (DEFER no decide) e C não resolve o problema. A trava de valor: sem A, nenhum critério visual do GDD §12/§16.4 é exercitável no cliente.

## Out of Scope (for the recommended option)

- Minimapa/mapa de rotas com M (Option B), câmera que segue o avatar, ícones/sprites externos, gamepad/toque, ocultação de avatar em Fuga, sistema de visão/torres, rede.

## Assumptions to Validate

- Malhas procedurais simples bastam para distinguir os elementos em tela (validar com captura em janela real — hoje [NV]).
- Prompts contextuais podem derivar das validações já existentes no espelho (alcance/interagível) sem novo estado no núcleo.
- Widgets/barras simples em nós de UI não degradam o custo/frame a ponto de inviabilizar (medir; hoje só o texto monolítico existe).
- A janela sem tamanho configurado continua legível com os blocos novos (validar wrap/legibilidade com captura).
