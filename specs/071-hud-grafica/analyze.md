# Análise 071 — HUD gráfica (pré-implementação, read-only)

**Modo:** análise read-only (11). Nenhum código alterado por esta análise.

## Matriz fase → presente/ausente → desbloqueante

| Fase | Artefato | Estado |
|---|---|---|
| assess enxuto (decision Option A) | `.specify/assessments/hud-grafica/decision.md` | presente (`Veredito: go` no corpo) |
| 06 specify / 07 clarify / 08 plan / 09 checklist / 10 tasks | `spec.md`, `plan.md`, `checklists/quality.md`, `tasks.md` | presente |
| 11 analyze | este arquivo | presente |
| 11b R6 | — | **não executável** (sem adaptador; BF-007), nunca simulado |
| 12 implement | — | próxima fase |
| 13 converge / 27 validate / 26 release | ausentes até a evidência (capturas antes/depois sob venue virtual) | — |

## Consistência spec × código (lido do disco, base `fa7d06b`+070)

- **UI hoje:** uma única entidade `Text` monolítica (`main.rs:600-615` na base 070), sem nenhum widget (`Node` com fundo/barra): busca por `Sprite|ImageNode|Button|BackgroundColor` = zero na base. A feature `ui` do Bevy já está habilitada (`Cargo.toml: features = ["3d","ui"]`) — widgets `Node`/`Style`/`Val::Percent`/`BackgroundColor` não exigem dependência nova.
- **Sprite3d indisponível:** não há crate `bevy_sprite3d` no grafo (verificado no registro local) e habilitar feature nova mudaria `Cargo.lock` — fora do menor corte. A barra sobre o avatar usa malhas cilíndricas (builders já usados no cliente) como filhas da entidade `Avatar`, herdando o sync existente; câmera é fixa, dispensando billboard.
- **Fonte disponível no spawn:** o handle da fonte Noto é local em `configurar` — todos os widgets nascem ali, reusando o mesmo handle (único asset externo, ciclo 036).
- **Sincronia (espelho):** `sincronia_ticks_restantes` (u64), `sinalizadores_sincronia` (BTreeSet), `sinalizadores_escalonados`, `sincronias_iniciadas` — suficientes para pips/barra/contador e estado de falha (escalonados não vazio).
- **Canalização (jogador local):** construção (`construcao_ponto`/`construcao_ticks`), coleta (`coleta_*`), ponto (`pontos_coleta[].coletor`/`ciclo_ticks`), propaganda em nó (`no_alvo` → `nos[id].propaganda_ticks`) — quatro fontes, prioridade nessa ordem; interrupção = transição canalizando→não canalizando com fração anterior < 1 (flash vermelho 24 frames ≈ 0,8 s, GDD §12.3).
- **Presença:** `ilha_em` da lib opera em pixels; posições dos jogadores do espelho (metros) convertem-se com `metros_para_pixels` — contagem por ilha greybox na lib pura.
- **Mapa:** ilhas do espelho `1..=4` na ordem da semente; greybox `ILHAS` na ordem Topo/Meio/Inferior/Central — índice+1 mapeia direto. Layout schematic deriva dos centros de `ILHAS` (percentuais do painel), arestas com rotação de UI calculada no spawn.

## Desenho final

- **Lib:** `fracao(atual:i64,total:i64)->f32` (clamp 0..=1; total≤0 → 0) e `contar_presentes(posicoes_px, ilha)` + testes (fronteiras 0/total/>total; contagem com posições em 2 ilhas e fora de todas).
- **Widgets (binário):** painel de recursos (Vida/Fôlego barras % + números; Materiais/Suprimentos com flash âmbar ao gastar), medidor central de sincronia (3 pips + barra + contador, visível só com janela/falha), presença na ilha, mapa M (nós+arestas, preenchimento por `controlada`, borda dupla na Central), debug `F1`, barra de canalização sobre o avatar (fundo+fill cilíndricos filhos do avatar, flash vermelho).
- **Sistemas:** `sincronizar_widgets`, `sincronizar_medidor_sincronia`, `sincronizar_mapa`, `alternar_paineis` (M/F1) e extensão de `sincronizar_avatar` para a barra — todos lendo só o espelho; núcleo/servidor intactos.

## Riscos

- **Captura:** antes/depois via screenshot API sob Xvfb próprio (display dedicado ≠ `:0`, verificado por PID/socket antes de rodar) ou headless; screenshot de janela em display do operador está proibido por instrução vigente. Se a venue virtual falhar, o passo visual fica [NV] registrado (§7a), nunca simulado.
- **Custo/frame:** syncs são O(jogadores+entidades pequenas); sem reconstruir texto além do painel debug existente.
- **Legibilidade real** (contraste, wrap, enquadramento) só se prova nas capturas do roteiro.
