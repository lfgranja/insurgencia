# Validate (R4) — vertical-baixa

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.

## Conferência contra a spec (FR-079-1..4)

- FR-079-1: `geometria_vertical_janela` puro (minimapa 188/132 por altura,
  slots derivado da sobreposição horizontal, teto do painel calculado só
  para H<600) com testes de fronteira verdes `[EV]`.
- FR-079-2: aplicação contínua por (largura, altura) no
  `responsivo_escala` — `Node.height` do minimapa (`RaizMinimapa`),
  `Node.bottom` dos slots, `Node.max_height` do painel; sem
  pré-multiplicação pelo fator `[EV]`.
- FR-079-3: zero interseção painel×minimapa×slots para 480≤H<600, W≥640 —
  aritmética nos testes + capturas pareadas a 720×540/640×480 `[EV]`.
- FR-079-4: H≥600 idêntico ao 078 — regressões exatas nos testes
  (1280×720, 800×600, 900×720) e 720p byte-idêntico ao 075 `[EV]`.

## Ressalvas (não bloqueiam R4)

1. Abaixo de 480px de altura as caixas podem voltar a se cruzar —
   limitação declarada na spec, fora do aceite.
2. A 640×480 o conteúdo do painel continua clipado pelo teto calculado
   (~55,4% naquela geometria; pré-existente); o aceite cobre caixas, não
   o conteúdo — dica completa no debug, como no 075.
3. A altura da fileira de slots foi medida nas capturas (~75px físicos a
   0,78 ≈ 96px de layout, com rótulos de duas linhas) e a constante do
   helper reflete a medida — a folga real a 640×480 é de ~8px (borda do
   painel em y276, slots em y285, medido por pixel); resize em GUI real
   segue `[NV]`.
4. O modelo físico pressupõe `target_scaling = 1` (suposição pré-existente
   do 075, registrada no 078). R6 não executável (BF-007).
