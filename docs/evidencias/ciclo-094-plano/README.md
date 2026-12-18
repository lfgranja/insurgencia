# Ciclo 094 — capturas antes/depois (Plano Mestre)

Par obrigatório de PR de UI/UX (`AGENTS.md`). Venue: **headless sem
janela** (cópia descartável, Winit desabilitado, `ScheduleRunnerPlugin`,
`Screenshot::image` sobre render target da UI; `DISPLAY`/`WAYLAND_DISPLAY`
removidos), viewport 1280×720, frame 90, `--bots`, tick fixo (1/frame);
antes = `origin/dev` (`1b1b3b0`, pós-093), depois = este ciclo; cenário
força nível 6 e agenda `plano_mestre` no frame 10 (só na cópia).

| Arquivo | O que mostra | sha256 |
|---|---|---|
| `antes-1280.png` | 14 slots (fileira de 1184px) | `c25608e1bacf5ceb6e6ca8afc35e6464307eca0d5cfd7e412e13d9ca5f2fd293` |
| `depois-1280.png` | 15 slots: `5 Plano` visível na fileira de 1268px | `7177be10dda41c6a892951baa03b21eec960b6a97b3b37778c058261f49ece61` |

## Notas honestas

- A captura comprova o 15º slot por inspeção direta da imagem; a
  primeira barra longa medida desloca-se para a esquerda (fileira mais
  larga centrada), e as barras parciais variam por tick, então medições
  automáticas de barras não são citadas como prova isolada.
- Nenhum marcador 3D do enfraquecimento existe no cliente: o efeito é
  provado pelos testes do `sim`; a captura prova a HUD.
- Com 15 slots a fileira compacta (48/4/792 → 617,8px) segue cabendo em
  640px, mas com margem pequena; rótulos compostos continuam quebrando em
  linhas no compacto (herdado dos ciclos 091–093).
- Originais descartáveis em `/tmp/opencode/cap094/` (fora do git).
