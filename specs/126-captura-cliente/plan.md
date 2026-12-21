# Implementation Plan (126)

## Abordagem

Ler o quadro do próprio renderizador (readback) em vez de capturar o servidor gráfico.

## Arquivos

- `crates/cliente/src/lib.rs`: `CapturaQuadro`, `QUADRO_CAPTURA_PADRAO` e `parse_captura` (função pura, testada).
- `crates/cliente/src/main.rs`: recurso `CapturaJanela`, constante `LIMITE_ESPERA_CAPTURA` e sistema `capturar_quadro` (observadores de `ScreenshotCaptured`).

## Gate

`./verify.sh` (check -> clippy -> nextest -> fmt) no CI do ALVO.

## Venue de captura

Execução do cliente conectado com janela autorizada pelo SE (minimizada/background). Evidência em `docs/evidencias/ciclo-126-captura/`.
