# Ciclo 081 — screenshots antes/depois (penalidade ×2 da Ilha do Topo)

Par obrigatório de PR de UI/UX (`AGENTS.md`). Venue: **headless sem
janela** — cópia descartável com Winit desabilitado, `ScheduleRunnerPlugin`,
câmera 2D para render target e `Screenshot::image`; `DISPLAY`/`WAYLAND_DISPLAY`
removidos. O painel de debug é aberto por um cenário da própria cópia
(cenário de captura não versionado, só na cópia descartável). Parâmetros
pareados: 1280×720, frame 120, debug aberto.

| Arquivo | O que mostra | sha256 |
|---|---|---|
| `antes-4.png` | Binário do ciclo 080 com `--bots`: debug mostra `PNJs: 4` | `d2b004d97212a096a4605e4b49cd00a467c4cdff10b9c56a4127e1eb81b8c556` |
| `depois-8.png` | Binário deste ciclo com `--bots`: `PNJs: 8` e `Sinais: 1` (a penalidade disparou no 1º tick — líderes estão a ≤4m das alavancas) | `acb50260c7474eda83b997685874374dad53598e0b1ed7f3002a7cda3d93ba2c` |
| `depois-sem-bots.png` | Mesmo binário sem a flag: `PNJs: 8` também — o par local + dummy-alvo já são 2 aliados na vizinhança (a regra não depende da flag) | `32d7ad0ff0869d9450293486eea6dbafcd72c7d09a8ea82a374ad56d70b7b44e` |

## Notas honestas

- Os guardas extras não têm malha própria no cliente (só os 4 iniciais são
  renderizados como PNJs estáticos); sua existência observável na GUI é a
  contagem do debug e os ataques que aplicam no `sim` (provados nos testes
  de integração). Renderizar PNJs dinâmicos é trabalho futuro nomeado.
- O feed de eventos mostra `Evento: —` nas duas capturas: o sinal
  `penalidade_topo:1` foi consumido pelo cursor do feed antes do frame;
  `Sinais: 1` no debug é o recibo restante.
- Originais descartáveis em `~/.cache/cap074/out/hl081-*.png`; esta pasta é
  a cópia versionada.
