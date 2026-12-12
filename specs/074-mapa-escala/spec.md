# Spec — Mapa M legível + escala 800px + canal provado (ciclo 074)

- **Feature**: 074-mapa-escala
- **Tipo**: CORREÇÃO (fluxo de bug com comportamento preservado declarado abaixo)
- **Base**: `origin/dev` @ `aa4f929` (ciclos 070–073 entregues; promoção #103 mergeada pelo SWE em `main`)
- **Origem**: ressalvas da evidence/validação do 073 + screenshots do PR #107

## Comportamento preservado (declarado antes do fix)

Preservados: semântica do mapa `M` (toggle, esquema de ilhas/arestas,
fill por controle, segmentos tracejados, borda dupla da Central), sim e
hash intocados, layout a 1280×720 como está (só apertos de clamp que não
movam os elementos a 720p), e todos os demais comportamentos do 073.

## Defeitos a fechar

- **FR-074-1 — Mapa `M` renderiza fill e rótulos dos nós**: nas capturas
  foreground do 073, os nós de ilha do mapa de rotas aparecem vazios (só
  segmentos de borda visíveis; fill e texto ausentes), enquanto os nós do
  minimapa persistente renderizam. Diagnosticar a causa-raiz (código vs
  venue de captura), corrigir no código se for de código, e provar com
  captura pareada na mesma venue do defeito.
- **FR-074-2 — Escala a 800×600 mitigada e documentada**: clamps fluidos
  (larguras em Percent com teto px) em painel principal, minimapa, slots,
  feed e molduras; a 800×600 sobreposições residuais são limitação
  conhecida registrada (medição por constantes + captura); a 1280×720 sem
  regressão de layout. (Aceite emendado neste ciclo: eliminar todas as
  sobreposições a 800px exigiria redesenho de layout fora deste escopo.)
- **FR-074-3 — Canalização provada em tela**: cenário legítimo (comando
  real aceito pelo sim — destino igual à posição do jogador, nível e
  materiais dentro das guardas do sim) com a canalização ativa visível
  na HUD em captura; se o sim recusar, registrar a causa com evidência
  (`ultima_recusa`/estado) e manter o `[NV]` demonstrado.
- **FR-074-4 — Evidência reproduzível**: capturas antes/depois do 074 via
  Screenshot API em display virtual (Xvfb próprio, sem `WAYLAND_DISPLAY`)
  ou readback headless; frames pretos/vazios são descartados e declarados,
  nunca versionados como prova.

## Fora de escopo

Customização persistente, pausa/velocidade, lentes, narração/remapeamento,
rede/aliados remotos, segunda câmera, redesenho do mapa `M` além do fix.

## Aceite

1. Mapa `M` aberto mostra fill por controle + rótulos legíveis dos 4 nós
   (captura), sem mudar a semântica visual além da legibilidade.
2. A 800×600: sobreposições residuais documentadas como limitação
   conhecida (clamps mitigam; eliminar todas exigiria redesenho de
   layout fora deste ciclo); a 1280×720 sem colisões novas por aritmética
   das constantes + captura.
3. Canalização ativa capturada **ou** recusa do sim demonstrada com o
   comando/destino usados registrados na evidence.
4. `./verify.sh` verde local e CI verde no head exato; ACR ≤2 rodadas.
