# Converge — 079-vertical-baixa (append-only)

## 2026-12-12 — 1ª entrada (geometria vertical responsiva)

- Helper puro `geometria_vertical_janela(largura, altura)` na lib do
  cliente: minimapa com 132px de layout quando H<600 (188 caso contrário);
  `bottom` dos slots derivado da sobreposição horizontal com o minimapa
  (210px a 800×600 preservados por construção: 14+188+8 no compacto,
  14px quando não há cruzamento ou fora do compacto a H≥600); teto de
  altura do painel calculado só para H<600 — maior valor com ≥8px físicos
  ao obstáculo (minimapa/slots), clamp [28%, teto atual].
- `responsivo_escala` lê também `Window::height` e reaplica a geometria
  vertical a cada mudança de dimensão ou de fator (marcador novo
  `RaizMinimapa`); as atribuições de slots/painel saíram do bloco de
  fator para não sobrescreverem o valor vertical no mesmo frame.
- Aceite formal 480≤H<600 (W≥640): capturas headless sem janela
  antes/depois a 720×540 e 640×480 com sincronia aberta; regressões
  800×600 (geometria idêntica) e 1280×720 (byte-idêntico ao 075).
- Abaixo de 480px de altura: limitação documentada. Conteúdo clipado do
  painel a 640×480 é pré-existente e fora do aceite (caixas, não conteúdo).
- `sim`/`servidor`/`contratos` intocados; nenhuma dependência nova.
- R6 (`taskstoissues`) não executável neste alvo (BF-007): registrado no
  `analyze.md`, sem simulação de issue.
- Baseline append-only: entrada de `specs/079-vertical-baixa/converge.md`
  adicionada ao `converge-append-only-baseline.json` (+1).

## Errata registrada pela ACR rodada 1 (2026-12-12, append-only)

- Onde a 1ª entrada diz “`bottom` dos slots derivado…”, leia-se: a altura
  ocupada da fileira de slots é de **96px de layout** (medida nas capturas:
  ~75px físicos a fator 0,78, com rótulos de duas linhas), não 56px — a
  constante inicial subestimava o obstáculo e deixava ~4px de interseção
  painel×slots a 640×480 (medido por pixel pela ACR). Com a medida, o teto
  do painel a 640×480 cai para ~55,6% e a folga real medida é de ~16px
  (painel termina em y269; slots começam em y285). As asserções do teste
  de faixa também foram reescritas em coordenadas corretas (a forma
  anterior media o fundo do painel a partir da base).

## Errata registrada pela ACR rodada 2 (2026-12-12, append-only)

- Onde a errata da rodada 1 diz “folga real medida é de ~16px (painel
  termina em y269)”, leia-se: a borda da caixa do painel termina em
  y276 (transição para o fundo da cena); y269 era o último run escuro
  antes dos glifos clipados. A folga real painel×slots a 640×480 é de
  ~8px (slots em y285), conforme a fórmula — sem interseção. O teto
  exato a 640×480 é 55,433%.
