# Evidência de validação — 071-hud-grafica

**Data:** 2026-12-12 (sessão `20261212T002150Z-ciclo-071-hud`)
**Âncora:** branch `feature/071-hud-grafica`, base `origin/dev = 29b5b6b`.

## Tabela de passos

| # | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1–2 | Lib pura (`fracao`, `contar_presentes`) | Testes unitários novos PASS (suíte do cliente 18 testes) | PASS |
| 3 | Painel de recursos (widgets) | Na captura depois: painel inferior direito com barras coloridas e rótulos Materiais/Suprimentos visíveis (antes estavam sob o texto — posição corrigida no commit `fix(cliente)` de painel) | PASS (captura) |
| 4 | Medidor de sincronia | Oculto em idle por desenho (janela fechada); lógica de pips/barra/contador por leitura de código + fração testada na lib | PASS parcial / visual **[NV]** com janela aberta |
| 5 | Barra de canalização | Oculta em idle por desenho; flash de interrupção por código (Local de estado) — visual **[NV]** sem canalização ativa no frame capturado | PASS parcial / **[NV]** visual |
| 6 | Mapa M | Fechado por padrão (toggle M); estado inicial oculto por desenho | PASS parcial / **[NV]** aberto |
| 7 | Capturas antes/depois | Antes: headless readback sem janela (4020 cores únicas, cena sem marcadores). Depois: screenshot API sob Xvfb próprio (`passo-depois` do ciclo, ver sha256 abaixo) com marcadores/blocos/barras. Nenhuma janela no display do operador em nenhuma das duas | PASS com assimetria declarada |
| 8 | Gate completo | `./verify.sh` → `ALL STAGES OK` (contagem final no commit de validação) + 5 gates Python PASS | PASS |

## Capturas (versionadas em docs/evidencias/ciclo-071-hud/)

- `antes.png` — cena pré-071 sem marcadores (headless, câmera 3D apenas; a UI de texto antiga não entra no render target — assimetria declarada).
- `depois.png` — head do ciclo: marcadores (nós/alavancas), blocos [Estado]/[Progresso]/[Debug] ordenados, objetivo/prompt, painel de recursos no canto inferior direito.
- Venue: antes = `env -u DISPLAY` (nenhuma janela criada, log sem “Creating new window”); depois = screenshot API sob Xvfb dedicado (`:101`), nunca o display do operador.

## Não verificado

- Medidor de sincronia aberto, barra de canalização ativa e mapa M aberto em captura (**[NV]** — exigem interação/janela aberta; lógica coberta por código/testes).
- CI remoto no head exato do PR (**[NV]** até observação ao vivo).
- ACR independente (etapa própria do PR).

## Capturas finais (par antes/depois versionado)

- `docs/evidencias/ciclo-071-hud/antes.png` — base `29b5b6b`, readback headless sem janela (`DISPLAY` removido, Winit desabilitado na cópia descartável; warmup de 600 frames; sha256 `7284b76f…` completo no README da pasta).
- `docs/evidencias/ciclo-071-hud/depois.png` — head do ciclo, screenshot API sob Xvfb próprio `:101` (sha256 `a9ad9380…`): marcadores, blocos ordenados, objetivo/prompt e painel de recursos no canto inferior direito visíveis.
- Nenhuma das capturas abriu janela no display do operador; o Xvfb foi do processo foi encerrado ao fim (verificado por `pgrep`).

## Pós-ACR (rodada 1)

- Correções de prompt/canalização/medidor/debug/mapa/perf aplicadas e cobertas por testes da lib onde puras; suíte completa verde (231).
- A captura `depois.png` versionada é anterior às correções de prompt/debug/mapa (pré-data a separação do debug em entidade própria): layout final pós-correção **[NV] visual** por instrução de venue do operador (nenhuma janela aberta para recapturar).
