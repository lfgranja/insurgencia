# Release R7 — vertical-baixa

**SemVer:** PATCH no changelog. A versão do workspace permanece `0.1.0`
(protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-12

## Changelog

- Geometria vertical responsiva: em janelas de 480–599px de altura o
  minimapa encolhe para 132px de layout, a fileira de slots ganha
  `bottom` derivado da sobreposição com o minimapa e o teto de altura
  do painel é calculado com folga de 8px — zero interseção entre painel,
  minimapa e slots (larguras ≥640px). A ≥600px tudo permanece como nos
  ciclos 075–078.
- Fecha o resíduo vertical documentado no ciclo 078 dentro do piso
  declarado de 480px.

## Rastreabilidade

- FR-079-1..4, T001–T007 (`specs/079-vertical-baixa/tasks.md`).
- Sem bug associado além das colisões verticais do 078. R6 N/A (BF-007):
  sem adapter, nada simulado.

## Rollback

Reverter os commits do ciclo; nenhuma migração de dados. Abaixo de
480px de altura o comportamento volta a ser o do 078 (cruzamentos
possíveis, documentados).
