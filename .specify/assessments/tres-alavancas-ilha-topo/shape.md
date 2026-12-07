# Shape — Desafio das Três Alavancas da Ilha Topo

**Data**: 2026-12-07 · **Âncora**: `origin/dev = ca06491`.

## Opções consideradas

### Opção A — Alavanca mais próxima, estado no núcleo (escolhida)

- `Alavanca { id, ilha_id, posicao }` em `Mundo.alavancas`.
- `DesafioAlavanca { ilha_id, ordem, progresso, ticks_janela, bloqueado_ticks, ticks_restantes,
  capturada }` em `Mundo.desafios_alavanca`.
- `adicionar_alavanca` cria o desafio ao completar `TOTAL_ALAVANCAS` na ilha, com ordem crescente de
  `id`.
- `sinalizar_alavanca` resolve a alavanca mais próxima dentro de 2 m e aplica a regra.
- `avancar_desafios_alavanca` roda antes de `fase_skills` no tick e cuida de janela, bloqueio e
  orçamento.
- `fase_controle_ilhas` preserva ilhas capturadas por desafio.
- `hash_estado` serializa alavancas e desafios.

**Vantagens**: usa o contrato existente (sem destino), não cria segunda verdade, é testável sem UI e
não depende de mapa. **Custos**: mais dois mapas no estado e quatro campos novos no hash.

### Opção B — Exigir destino e codificar o índice da alavanca

Mudaria `acao_exige_destino` e o parser de 4/6 tokens, quebrando o contrato fixado e os testes de
aridade. Rejeitada: maior blast radius sem ganho de fidelidade.

### Opção C — Desafio puramente temporal (sem posição)

Seria mais simples, mas contraria o GDD:917 ("a proximidade é a permissão") e não permitiria ao
jogador escolher a ordem, esvaziando o critério "fora de ordem reinicia".

## Desenho escolhido (A)

- Constantes: `TOTAL_ALAVANCAS=3`, `ALCANCE_ALAVANCA_M=2.0`, `TICKS_JANELA_ALAVANCA=240`,
  `TICKS_REINICIO_ALAVANCA=60`, `TICKS_LIMITE_ALAVANCA=1350` — todas `[HIPÓTESE]` de GDD:917/1502.
- Recusa nova: `CodigoRecusa::AlavancaForaDeAlcance`, aplicada na validação antes do efeito.
- Monotônicos avançam apenas quando o sinal altera o estado (`true`), como em `escudo`/`armadilha`.
- Sinais emitidos: `ilha_convertida:<id>` (captura) e `alavanca_reiniciada:<id>` (erro).
- Seed: `POSICOES_ALAVANCAS_LOCAIS` perto do ponto de partida do cliente, com mais de 2 m entre si.
- Cliente: tecla `L` agenda a ação sem destino; HUD mostra `Alavancas: n/3 (capturada)`.

## Riscos

| Risco | Mitigação |
|---|---|
| Captura desfeita no tick seguinte | `fase_controle_ilhas` ignora ilhas com desafio capturado (teste cobre 5 ticks). |
| Duas alavancas ao alcance simultâneo | Desempate determinístico por distância e depois por menor `id`. |
| Hash muda e quebra baselines | Nenhum literal de hash do sim existe nos testes; testes comparam mundos equivalentes. |
| Ação vira no-op de novo | Teste de progresso, captura, erro, janela e orçamento. |
