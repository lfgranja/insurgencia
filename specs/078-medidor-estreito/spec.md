# Spec — Medidor em janelas estreitas (078)

- **Feature**: 078-medidor-estreito
- **Tipo**: CORREÇÃO (limitação conhecida do 075)
- **Base**: `origin/dev` @ `0e100d1` (076+077 mergeados)
- **Preservado**: ≥900px e 800px com geometria idêntica à atual; sim/hash intocados; nenhuma superfície oculta.

## Requisitos

- **FR-078-1 — Geometria pura do medidor**: `geometria_medidor_sincronia(largura)`
  na lib do cliente devolve `{largura_px, translacao_x_px}` em px de layout
  (pré-`UiScale`): `W ≥ 900 → {300, −150}`; no compacto, caixa física
  contida entre `painel_direita + 6px` e `molduras_esquerda − 6px`, com
  larguras físicas derivadas das constantes dos spawns (painel
  `14px/min(430·f, 43%·W)` no compacto, molduras
  `right 14px/min(238·f, 42%·W)`, deslocamento compacto atual de 60px) e
  piso de largura de 180px de layout. Testes de fronteira em
  1280/900/800/720/640/600.
- **FR-078-2 — Aplicação contínua**: o sistema responsivo aplica a
  geometria a cada mudança de largura da janela primária (não só ao cruzar
  900px), via `Node.width` + `UiTransform.translation.x` da raiz do medidor,
  sem pré-multiplicar pelo fator (`Val::Px` já escala na resolução — lição
  do 075). O teto `max_width 72%` do spawn é aposentado (quem manda é o
  helper); o trilho da barra passa a `Percent(100)`. No modo compacto o
  painel principal ganha teto de largura de 43% (contra 55% do spawn),
  que abre o vão do medidor a 640px sem mudar a caixa do painel a 800px.
- **FR-078-3 — Aceite ≥640px**: para `640 ≤ W < 900`, zero interseção entre
  a caixa do medidor e as caixas do painel principal e das molduras
  (aritmética dos testes + capturas headless com sincronia aberta a 720px e
  640px). Abaixo de 640px a largura mínima de 180px pode sobrepor as
  molduras — limitação documentada, nunca alegada como corrigida.
- **FR-078-4 — Regressão zero**: a 800px a geometria devolve exatamente
  `{300, −60}` (caixa ≈353–587); a 1280×720 layout idêntico ao 077.

## Fora de escopo

Ocultar molduras/feed/slots em qualquer largura; redesenho de layout;
colisões verticais em alturas <540px (slots×minimapa pré-existentes);
customização/pausa/lentes; rede; sim/hash; novas dependências.

## Aceite

1. Testes da geometria verdes (800 exato; 720/640 com caixa dentro do vão;
   600 no piso de 180px).
2. Capturas headless sem janela: antes/depois a 720×540 e 640×480 com
   sincronia aberta (medidor sem tocar painel/molduras no depois);
   regressão 800×600 sincronia e 1280×720 inicial equivalentes.
3. `./verify.sh` verde local e CI verde no head exato; ACR ≤2 rodadas.
