# Fix - modelos 3D em bind pose

- **Slug**: animacao-idle-modelos
- **Data**: 2026-12-23
- **Status**: applied

## Mudança

Em `crates/cliente/src/main.rs`:

1. Componente `ModeloAnimado(&'static str)` na raiz de cada marcador (avatar, PNJ, súdito) com o caminho do GLB.
2. Sistema `tocar_idle`: ao surgir `AnimationPlayer` (o loader do glTF o insere), sobe a hierarquia por `ChildOf` até a raiz com `ModeloAnimado`, cria um `AnimationGraph` com o clipe `#Animation1` (`idle_teste`, mesma ordem nos 7 GLB), insere `AnimationGraphHandle` no player e toca em loop.
3. O sufixo `#Scene0` é removido antes de anexar `#Animation1` (senão o caminho fica `#Scene0#Animation1` e o loader não acha o asset - erro observado e corrigido no debug).

## O que não muda

- `sim`, rede, hash, posições, escalas, sincronização dos marcadores e captura.
- Nenhum clipe além do idle (`walk_teste`/`hit_teste` ficam para ciclos futuros).
