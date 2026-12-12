# Release R7 — mapa-escala

**SemVer:** PATCH no changelog. A versão do workspace permanece `0.1.0`
(protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-12

## Changelog

- Correção do mapa de rotas (`M`): nós de ilha agora renderizam fill por
  controle + rótulos legíveis ao abrir o mapa. Causa-raiz: filhos nascidos
  sob a raiz `Hidden` mantinham a visibilidade herdada oculta após a
  abertura (só os segmentos de borda, com `Visible` explícito, apareciam);
  o toggle do mapa agora alterna nós/arestas/segmentos/anel junto com a raiz.
- Escala: clamps fluidos no painel principal (`px(430)`/`max 55%`), no
  minimapa (`max 30%`) e nos slots (76px) — a 720p o layout permanece sem
  colisões; a 800×600 persistem sobreposições conhecidas e documentadas.
- Evidência headless reproduzível: capturas do ciclo via render target
  sem janela (Winit desabilitado), método registrado no README de evidências.

## Rastreabilidade

- FR-074-1..4, T001–T008 (`specs/074-mapa-escala/tasks.md`).
- Sem bug associado além dos defeitos nomeados na evidence do 073.
  R6 N/A (BF-007): sem adapter, nada simulado.

## Rollback

Reverter os commits do ciclo; nenhuma migração de dados. Ressalvas
(barra de canalização 3D `[NV]` com engajamento/conclusão provados, 800×600) na evidence.
