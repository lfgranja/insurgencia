# Decisão enxuta — pnj-dinamicos (feature)

- **Slug**: pnj-dinamicos
- **Decided**: 2026-12-12
- Verdict: go

**Roteamento (80/20 §4 + Anexo F)**: IMPLEMENTAÇÃO com consumidor
nomeado (jogador/testador solo: guardas que hoje atacam invisíveis passam
a existir na cena). Placar do diagnóstico 082: impacto 5 × confiança 5 ×
fechamento 4 × esforço-inverso 4 × risco-inverso 5 = 2000 — fecha a
superfície incompleta do 081, só no cliente, reusando o reconciliador
spawn/despawn já provado para barreiras/pontes/armadilhas. À frente do
Agitador E (576, próxima fatia de sim já desenhada). R6 não executável
(BF-007).

**Escopo**: decisão pura `marcadores_pnj_a_sincronizar(presentes, ativos)`
na lib + quarto mapa `pnjs` em `MarcadoresDinamicos` com spawn/despawn da
malha cônica existente (mesma cor/raio dos estáticos) para PNJs ativos
fora do conjunto de boot (1–4). `sim` intocado; estáticos intocados.
Fora: malhas/molduras para bots, avatares de peers, rede.

**Sucesso**: testes da decisão pura (spawn/despawn/interseções); captura
headless com câmera 3D no render target (cópia descartável) mostrando os
cones extras junto às alavancas com a penalidade ativa × antes invisíveis
— ou `[NV]` visual declarado se o venue 3D falhar, com a prova restante
(decisão pura + contagem do debug do 081); sem `--bots`/sem penalidade,
cena idêntica à do 081; `./verify.sh` e CI verdes; ACR ≤2 rodadas.
Spec em `specs/082-pnj-dinamicos/spec.md` (FR-082-1..4).
