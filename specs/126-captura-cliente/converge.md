# Converge: 126-captura-cliente

Append-only.

## 2026-12-21 - implementação

- T001: `parse_captura` aceita as opções em qualquer ordem, últimos vencem, erros explícitos; 6 testes de unidade.
- T002: `capturar_quadro` dispara `Screenshot::primary_window()`, grava com `save_to_disk` e encerra; timeout de 600 quadros.
- T003: execução conectada com captura (ver evidence.md).
- T004: mídia do PR e gates.
- Desvio: nenhum. FR-126-001..005 cobertos.

## 2026-12-21 - retificação (ACR do PR 267)

- T001 tem 5 testes de unidade (não 6), como registrado na evidência e no corpo do PR.
