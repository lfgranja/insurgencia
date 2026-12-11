# Define — Fuga pelas Sombras

**Problema:** o Agitador tem só o Q (Vandalismo) entregue; falta o verbo de infiltração que o papel promete (GDD §10.4/§10.8).
**Comportamento-alvo (Estado → Estado):** jogador vivo, em partida em curso, com Fôlego ≥ 25, nível ≥ 2, sem silêncio e fora de recarga → `invisivel_ticks = 90` (3 s × 30 Hz) ou `150` (5 s) se houver barricada a até 3 m; recarga de 360 ticks (12 s); atacar ou aplicar outra habilidade zera `invisivel_ticks`; contagem decai 1/tick. Tudo serializado no hash.
**Não-objetivos:** sistema de visão/torres, ocultação do avatar no cliente (só estado na HUD), qualquer efeito sobre resultado/loot.
