# Spec — PNJs extras dinâmicos no cliente (082)

- **Feature**: 082-pnj-dinamicos
- **Tipo**: IMPLEMENTAÇÃO (assess `pnj-dinamicos` com `Verdict: go`)
- **Base**: `origin/dev` @ `f0b6b04` (076–081 mergeados)
- **Preservado**: PNJs de boot (1–4) e todo o resto da cena idênticos; `sim` intocado.

## Requisitos

- **FR-082-1 — Decisão pura de reconciliação**: `marcadores_pnj_a_sincronizar(presentes, ativos)`
  na lib recebe os ids com malha dinâmica e os ids de PNJ ativos fora do
  conjunto de boot, e devolve `(a_spawn, a_remover)` ordenados e sem
  duplicatas: spawn = ativos − presentes; remover = presentes − ativos.
- **FR-082-2 — Reconciliação no cliente**: quarto mapa `pnjs` em
  `MarcadoresDinamicos`; `sincronizar_marcadores_dinamicos` spawna a malha
  cônica dos PNJs estáticos (mesma cor/raio/altura) para cada id de
  `a_spawn` (com `MarcadorPnj(id)`, para o sync estático posicionar/ocultar)
  e despawna os de `a_remover`. PNJs do conjunto de boot (1–4) seguem
  exclusivos do spawn estático.
- **FR-082-3 — Ciclo de vida dos extras**: malha presente ⟺ PNJ dinâmico
  ativo no espelho — aparece na ativação da penalidade (081) e some na
  captura/inativação; renasce se o `sim` reativar o id.
- **FR-082-4 — Prova visual**: captura headless sem janela (câmera 3D e UI
  compostas no render target da cópia descartável) com a penalidade ativa
  mostrando os cones extras junto às alavancas × antes invisíveis; se o
  venue 3D falhar, a limitação visual fica `[NV]` declarada e a prova é
  a decisão pura testada + a contagem do debug do 081.

## Fora de escopo

Molduras de bots, avatares de peers/CCs dinâmicos de outros tipos,
malhas para PNJs mortos, rede, `sim`/hash, dependências novas.

## Aceite

1. Testes da decisão pura verdes (spawn/despawn/vazio/preservação).
2. Captura headless antes/depois com penalidade ativa — ou `[NV]` visual
   declarado com justificativa no evidence; sem penalidade, cena idêntica.
3. `./verify.sh` verde local e CI verde no head exato; ACR ≤2 rodadas.
