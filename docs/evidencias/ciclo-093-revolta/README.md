# Ciclo 093 — capturas antes/depois (A Revolta)

Par obrigatório de PR de UI/UX (`AGENTS.md`). Venue: **headless sem
janela** (cópia descartável, Winit desabilitado, `ScheduleRunnerPlugin`,
`Screenshot::image` sobre render target da UI; `DISPLAY`/`WAYLAND_DISPLAY`
removidos), viewport 1280×720, frame 90, `--bots`, tick fixo (1/frame);
antes = árvore de `origin/dev` (`76da230`), depois = binário deste ciclo;
cenário força nível 6, Suprimentos 20 e agenda `a_revolta` no frame 10
(só na cópia).

| Arquivo | O que mostra | sha256 |
|---|---|---|
| `antes-1280.png` | 13 slots (fileira de 1100px, pós-092) | `0da217b3d1d412dda37c46dbbc69b524be545eae559095823aa8fc920fda29c2` |
| `depois-1280.png` | 14 slots: `4 Revolta 3220t` visível e evento "A Revolta: paramilitares convocados" no feed | `76fef778de5f05a3bfcc239f850bdea6c24073337cfca61d5ecbc0cc3e131275` |

## Notas honestas

- A captura comprova o 14º slot e o sinal no feed por inspeção direta da
  imagem; medições automáticas de barras são ruidosas (preenchimentos
  parciais variam por tick), então não são citadas como prova.
- Os paramilitares (força paramilitar, guarda civil, grupo armado, exército irregular) invocados são entidades de mundo (sem malha 3D no
  protótipo) e **não aparecem** na captura: o alvo headless compõe só a
  UI, e não há marcador de paramilitar no cliente neste ciclo (declarado).
  O ataque e a expiração são provados pelos testes do `sim`.
- A 640px de largura a fileira de 14 slots (796px de layout) cabe
  (620,9px físicos ≤ 640) pela recalibração 52/4, mas com margem pequena;
  rótulos compostos continuam quebrando em linhas no compacto (herdado).
- Originais descartáveis em `/tmp/opencode/cap093/` (fora do git).
