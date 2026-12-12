# Release R7 — hud-consolidada-generos

**SemVer:** PATCH no changelog. A versão do workspace permanece `0.1.0`
(protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-12

## Changelog

- HUD consolidada dos gêneros (opção B do assess `hud-consolidada-generos`):
  minimapa schematic persistente derivado do espelho (self-dot, peers,
  controle das ilhas, marcadores de objetivo/nós/ponto por forma+cor,
  rótulos nas ilhas); faixa de vitória sempre visível (ilhas/nós/alavancas); feed de
  eventos do sim (`sinais` por cursor read-only, sem tocar o hash) com
  rótulos pt-BR; fileira de slots de ação com barra de recarga para as
  seis ações com cooldown do jogador local; molduras dos peers do espelho
  rotuladas (Vida/Fôlego em barra+número, gás/imobilizado/silêncio em
  texto).
- Integridade da sincronia sem ponto cego: o latch de falha arma pelo
  salto da soma do gás de todos os peers, inclusive quando criação e
  consumo da memória escalonada caem no mesmo tick.
- Leitura: contraste dos rótulos do mapa e do debug fechado por
  construção (fill 0,62 nos não-controlados, cor clara única no debug);
  painel principal sem truncamento a 720p (dica curta na tela, completa
  no debug); Estado enxuto (status agora mora em slots/molduras).
- Higiene do ciclo 072: erratas append-only no converge, redações do
  latch corrigidas, tasks marcadas, contagens conferidas.
- Fora deste ciclo (DEFER): customização persistente, pausa/velocidade,
  lentes, narração/remapeamento; rede e aliados remotos (sem rede no Cargo).

## Rastreabilidade

- FR-073-1..10, T001–T015 (`specs/073-hud-consolidada-generos/tasks.md`).
- Assess: `.specify/assessments/hud-consolidada-generos/decision.md`
  (`Verdict: go`). Sem bug associado. R6 N/A (BF-007): sem adapter, nada
  simulado.

## Rollback

Reverter os commits do ciclo; nenhuma migração de dados, nenhum estado
remoto. Ressalvas visuais (mapa `M`, canalização, 800×600) registradas na
evidence e no README de evidências do ciclo.
