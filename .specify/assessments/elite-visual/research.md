# Research: marcador visual da elite (135)

Não há eixo web: a decisão não depende de fonte externa.

- Regra de acessibilidade do ALVO: nunca informação só por cor (`AGENTS.md`, `DESIGN/DESIGN.md`).
- Evidência local: `docs/evidencias/ciclo-127-lan/cliente-lan.png` e `docs/evidencias/ciclo-126-captura/cliente-conectado.png` mostram o cone do PNJ na cena e a HUD; a captura interna funciona com `--captura`.
- Código: `criar_marcadores_estaticos` usa cone 9/30 e cor `srgb(0.80, 0.30, 0.22)` para todos; `dimensoes_fileira_slots` já é o padrão de helper puro testado na lib.

## Conclusão

Diferenciar por **tamanho do cone** (helper puro testado) **e** cor (âmbar), sem tocar o `sim`.
