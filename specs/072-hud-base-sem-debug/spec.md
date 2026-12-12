# Spec — HUD base sem depender de debug (ciclo 072)

- **Feature**: 072-hud-base-sem-debug
- **Origem**: assess `hud-base-sem-debug` (`decision.md` = `Verdict: go`, Opção A, appetite medium)
- **Base**: `origin/dev` @ `1bb578f` (ciclos 070+071 entregues)

## Problema (resumo)

A tela primária do cliente é uma parede de texto sem fundo/largura, o debug
nasce ligado por padrão, recursos aparecem duplicados em texto e em widget,
a sincronia tem canais contraditórios (texto × medidor) e some no gatilho da
falha escalonada, e o estado convertido de súditos/Nós é cor-só — o jogo só
é plenamente testável lendo debug/texto.

## Requisitos

- **FR-072-1 — Debug recolhido por padrão**: no lançamento, o painel de
  debug nasce recolhido (recurso e spawn sincronizados em oculto); `F1`
  abre/fecha como hoje. Nenhum contador sai do debug por esta mudança.
- **FR-072-2 — Painel principal delimitado e sem duplicação**: o texto
  principal ganha fundo translúcido e largura limitada (com quebra de
  linha); Vida/Fôlego/Materiais/Suprimentos saem do texto principal — a
  fonte única desses recursos é o painel gráfico inferior-direito.
- **FR-072-3 — Sincronia com fonte única**: texto e medidor dizem o mesmo
  nos quatro estados (janela aberta, entrada escalonada, falha aplicada,
  sucesso recente). A falha escalonada tem latch visível por 45 ticks após
  o gás (espelho do latch de sucesso), incluindo o instante do gatilho.
  A lógica de linha é função pura testada na lib do cliente.
- **FR-072-4 — Redundância não-cor**: súdito convertido muda de forma além
  da cor (escala achatada distinta); Nó convertido inverte a silhueta
  (rotação de 180°) além da cor; canalização interrompida ganha rótulo
  textual na linha de progresso além do vermelho/ congelamento.
- **FR-072-5 — Piso de legibilidade**: nenhum rótulo primário abaixo de
  18px (painel de recursos, presença, debug, nomes do mapa); texto
  principal/debug sempre sobre fundo. Aceite visual em 1280×720 e 800×600
  sem overflow cortando conteúdo primário.
- **FR-072-6 — Custo sob demanda**: o hash de estado só é calculado quando
  o debug está aberto (hoje: todo frame, mesmo oculto).
- **FR-072-7 — Evidência**: capturas before/after versionadas em
  `docs/evidencias/ciclo-072-hud/` (venue virtual/headless, nunca o display
  do operador) cobrindo: estado inicial, sincronia aberta, entrada
  escalonada/falha, canalização ativa/interrompida (ou `[NV]` justificado
  por estado), mapa aberto conforme aplicável; roteiro e evidência em
  `.specify/validations/hud-base-sem-debug/`.

## Fora de escopo

Minimapa persistente; frames/feed de aliados remotos; rede/Lightyear;
customização plena de HUD; alto-contraste configurável/daltonismo/narração/
remapeamento (além do piso da FR-072-5); HUD nova do zero; regras novas.

## Critérios de aceite (espelho dos Success Metrics do assess)

1. Sem `F1`, as três perguntas do GDD §12.1 são respondíveis pela tela
   primária (presença, sincronia, canalização) — capturas + testes da lib.
2. Zero contradição texto × medidor nos 4 estados de sincronia (teste puro
   por estado + captura dos estados alcançáveis).
3. Zero duplicação de recursos no texto principal (inspeção testável do
   bloco Estado).
4. Zero estado primário cor-só entre convertido e interrupção (forma/
   rótulo além da cor, cobertos por testes dos helpers puros).
5. Zero rótulo primário <18px ou texto primário sem fundo (inspeção +
   capturas em 1280×720 e 800×600).
6. `./verify.sh` verde no head do PR; ACR independente sem blockers.

## Restrições

Constituição/AGENTS do alvo (pt-BR, determinismo, zero unwrap/expect em
produção, pedantic deny, gate `--locked`), GDD §12, Bevy 0.20.1 pinado,
venue sem janela no display do operador, R6 não executável neste alvo
(BF-007 — parar/escalar, nunca simular issue).
