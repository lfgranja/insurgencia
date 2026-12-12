# Evidências do ciclo 077 — bots locais

Capturas do cliente em desenvolvimento, venue **headless sem janela**
(render target + `Screenshot::image`, Winit desabilitado, cópia descartável
de `crates/cliente` com patch de captura — nenhuma janela aberta no display
do operador). Par pareado: mesmos 1280×720, frame 120, cenário inicial;
única diferença é a flag `--bots`. A vida do avatar difere entre as duas
imagens por tempo real de execução até o frame (PNJs em patrulha no
espelho) — não é efeito da flag.

| Arquivo | O que mostra | sha256 |
|---|---|---|
| `antes-sem-bots-720.png` | 1280×720 sem `--bots`: layout do 075, sem linha de bots | `58746d44546f667572d0f781b6ad6ec7c49361700f616f5255b8153d2677c882` |
| `depois-com-bots-720.png` | 1280×720 com `--bots`: linha permanente `Bots locais: 7 (espelho, sem rede)` no painel principal | `f53bf99d57d9159bf6a521f29097dbd8c2fc2b1d7bd5aa0394270dbd01b7d527` |

Limitações honestas: a captura prova o rótulo e a ausência de regressão de
layout; **não** prova a partida em GUI (a prova é o harness tick-a-tick da
lib, `bots_vencem_a_partida_local_com_hash_reproduzivel`) nem qualquer rede
— bots são peers no mesmo processo, rotulados `(espelho)` nas molduras.
Custo de frame em GUI real: `[NV]`.
