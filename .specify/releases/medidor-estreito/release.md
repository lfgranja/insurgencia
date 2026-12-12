# Release R7 — medidor-estreito

**SemVer:** PATCH no changelog. A versão do workspace permanece `0.1.0`
(protótipo local); nenhum `Cargo.toml` é bumpado neste ciclo.
**Data:** 2026-12-12

## Changelog

- Medidor de sincronia encolhe ao vão livre entre painel principal e
  molduras de peers em janelas de 640–899px (helper puro testado, aplicação
  contínua por largura, trilho da barra em 100%): zero interseção
  medidor×painel e medidor×molduras até o piso de aceite de 640px.
  A 800px e a ≥900px a geometria é idêntica à dos ciclos 075/077.
- Fecha a limitação <786px registrada no ciclo 075 dentro do piso
  declarado; abaixo de 640px a limitação segue documentada.

## Rastreabilidade

- FR-078-1..4, T001–T007 (`specs/078-medidor-estreito/tasks.md`).
- Sem bug associado além do defeito geométrico do 075. R6 N/A (BF-007):
  sem adapter, nada simulado.

## Rollback

Reverter os commits do ciclo; nenhuma migração de dados. Abaixo de 640px
o comportamento volta a ser o do 075 (sobreposição possível, documentada).
