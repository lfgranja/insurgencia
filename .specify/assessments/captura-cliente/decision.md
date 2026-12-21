# Decision: captura interna do cliente (126)

- **Slug**: captura-cliente
- **Decided**: 2026-12-21
- **Veredito**: go
- **Go scope**: unconditional

## Scorecard

| Critério | Nota | Justificativa (1 linha) |
|---|---|---|
| Problem validity | strong | Prova visual bloqueada por limitação de venue documentada. |
| Evidence strength | strong | API lida do bevy_render 0.20.1 local; venue falho documentado no AGENTS.md. |
| Value vs. inaction | strong | Fecha 8.2/8.3 com imagem real e reproduzível. |
| Feasibility / appetite fit | strong | Uma flag e um sistema; sem dependência nova. |
| Strategic fit | strong | Evidência do modo conectado sem janela foreground. |
| Risk posture | medium | Janela minimizada pode não renderizar; o timeout aborta e o operador roda sem `--minimizado`. |

## Handoff

- Problema: sem prova visual versionável do cliente conectado.
- Conceito recomendado: opção C (Screenshot interno).
- Dentro de escopo: `--captura`, `--captura-quadro`, timeout, testes de parse.
- Fora: captura de áudio, vídeo e do servidor.
- Sucesso: PNG real do cliente conectado com HUD.
- Unknowns: comportamento da captura com a janela minimizada (coberto pelo timeout).
