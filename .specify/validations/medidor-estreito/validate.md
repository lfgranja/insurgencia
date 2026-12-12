# Validate (R4) — medidor-estreito

**Estado: aprovado com ressalvas.** Aprovado para `release.md` e PR.

## Conferência contra a spec (FR-078-1..4)

- FR-078-1: `geometria_medidor_sincronia` puro com folga de 6px e piso de
  180px de layout; testes de fronteira verdes `[EV]`.
- FR-078-2: aplicação contínua por largura no `responsivo_escala`
  (`Node.width` + translação, sem pré-multiplicação pelo fator); spawn sem
  teto de 72%; trilho da barra em 100% `[EV]`.
- FR-078-3: zero interseção medidor×painel e medidor×molduras para
  larguras ≥640px — aritmética nos testes + capturas pareadas a 720/640px
  com sincronia aberta `[EV]`.
- FR-078-4: a 800px geometria exata `{300,−60}` travada por teste; a
  1280×720 captura visualmente equivalente à do 075 `[EV]`.

## Ressalvas (não bloqueiam R4)

1. Abaixo de 640px de largura o piso de 180px vence e a sobreposição com
   as molduras pode retornar — limitação declarada na spec, fora do aceite.
2. Colisões verticais a <540px de altura (slots×minimapa/painel) são
   pré-existentes e fora do escopo nominal deste ciclo.
3. A 640px a folga real é de ~6px por lado: o texto do medidor fica
   visualmente justo contra o painel — legibilidade preservada, sem folga
   para crescer (registrado para o ciclo seguinte, se houver).
4. O modelo físico pressupõe `target_scaling = 1` (capturas headless e
   default): em HiDPI, `Window::width` lógico e o percentual físico
   divergem — suposição pré-existente do 075, não introduzida aqui.
5. Custo ms/frame `[NV]` sem profiling. R6 não executável (BF-007).
