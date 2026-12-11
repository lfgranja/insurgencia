# Evidência de validação — 070-hud-indicadores-visuais

**Data:** 2026-12-11 (sessão `20261211T224404Z-ciclo-070-hud`)
**Âncora:** branch `feature/070-hud-indicadores-visuais`, base `origin/dev = fa7d06b`; código em `622d22a` + correções `4a35b9c` (ParamSet) e seguintes.

## Tabela de passos

| # | Ação | Saída observada | Resultado |
|---|---|---|---|
| 1–4 | Helpers da lib (objetivo, direção, prompt, barra) | 4 testes unitários novos PASS dentro dos 15 da lib do cliente (`cargo test -p insurgencia-cliente --lib`) | PASS |
| 5 | Marcadores na cena | Captura `passo-depois.png` (screenshot API do Bevy, display virtual Xvfb `:99`, sha256 `e2d5952ef0fd95328bf7e89de016ac6eac984de1cae3e4e21ca8df42e2b563a5`, 632475 bytes): nós visíveis como cones sobre a ilha, alavancas/pomo visíveis, avatar e ilhas renderizados; PNJs semeados fora do enquadramento pela escala pré-existente (limitação registrada no analyze) | PASS parcial (observado) |
| 6 | Painel em blocos | Na mesma captura: `Objetivo: Alavanca a 2 m (O)`, `Interação: L - acionar alavanca`, barras de Vida/Fôlego legíveis. **Defeito observado na captura:** cabeçalho `[Debug]` inserido no meio do bloco de estado — corrigido por reordenação dos segmentos (verificação por leitura de código + testes da lib; **recaptura bloqueada por instrução de venue do operador** → ordem final [NV] visual) | PASS com ressalva registrada |
| 7 | Captura antes/depois pareada | Depois: obtida sob Xvfb via screenshot API (acima). Antes (base): **não capturada** — execução com outra janela foi suspensa por instrução expressa do operador (sem janelas no display dele); tentativas sob Xvfb puro apresentaram tela preta (Vulkan sem apresentação) e backend GL sem adapter | **Bloqueado por venue do operador** (§7a) |
| 8 | Gate completo | `./verify.sh` (ver commit de validação para a contagem final do head) + 5 gates Python PASS | PASS |

## Incidente de venue (transparência)

Uma execução de captura inicial partiu sem `DISPLAY` virtual e abriu janela no display do operador; o operador instruiu explicitamente que nenhuma janela seja aberta na tela dele. Todas as execuções seguintes foram sob Xvfb `:99` próprio (ou encerradas), e **nenhuma execução gráfica nova será feita** neste ciclo: o passo 7 fica bloqueado por essa instrução, registrado aqui e no converge como oportunidade/escalonamento §7(a) — nunca como PASS visual.

## Não verificado

- Ordem final dos blocos após a correção (§6) e captura do antes (§7): **[NV]** por venue do operador.
- CI remoto no head exato do PR (**[NV]** até observação ao vivo).
- ACR independente (etapa própria do PR).
