# Test - modelos 3D em bind pose

- **Slug**: animacao-idle-modelos
- **Data**: 2026-12-23
- **Resultado**: verified

## Reprodução (pré-fix)

Captura com quadro 240 mostrava os personagens em T-pose: o loader cria `AnimationPlayer` + `AnimationTarget`, mas nenhum clipe era tocado.

## Verificação (pós-fix, comandos executados na worktree)

| Check | Comando | Resultado |
|---|---|---|
| Build | `cargo build -p insurgencia-cliente` | ok (1 crate) |
| Captura | `WAYLAND_DISPLAY= insurgencia-cliente --captura docs/evidencias/ciclo-138-idle/idle.png --captura-quadro 240` | `JANELA minimizada=true focada=false` + `Screenshot saved` |
| Diff T-pose × idle | PIL, `ImageChops.difference` | bbox `(277,77)-(1089,204)`, 291 px com diferença > 8 (região dos PNJs) |
| Gate completo | `./verify.sh` | ALL STAGES OK (ver relatório) |

## Leitura

- A mudança de pose é observável nos PNJs; o avatar não muda de forma perceptível porque a câmera top-down projeta cabeça e ombros como uma silhueta curta - limitação de câmera registrada, não do asset.
- Nenhum erro de asset no log após a correção do sufixo (`#Scene0#Animation1` → `#Animation1`).

## Não coberto

- `walk_teste` e `hit_teste` (next cycles); avatar com câmera mais lateral seria outro incremento.
