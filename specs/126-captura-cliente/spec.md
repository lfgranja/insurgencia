# Feature Specification: Captura interna do cliente (126)

**Feature Branch**: `126-captura-cliente`
**Created**: 2026-12-21
**Status**: Concluído (2026-12-21)
**Input**: A prova visual do cliente conectado não pode depender de captura externa do servidor gráfico.

## User Scenarios & Testing

### User Story 1 - Capturar o quadro renderizado (Priority: P1)

Um operador (ou agente) roda o cliente com `--captura tela.png` e recebe, ao fim de N quadros, um PNG do quadro renderizado da janela (cena + HUD), e o processo encerra sozinho.

**Independent Test**: `cargo nextest run -p insurgencia-cliente --lib -E 'test(captura)'` e uma execução real com o servidor em loopback.

**Acceptance Scenarios**:

1. **Given** `--captura tela.png`, **Then** o arquivo é gravado no quadro alvo e o app sai com sucesso.
2. **Given** `--captura-quadro 90`, **Then** a captura acontece no quadro 90 (em qualquer ordem com `--captura`).
3. **Given** `--captura-quadro abc`, `--captura` sem valor ou `--captura-quadro` sem `--captura`, **Then** mensagem de erro e código de saída 2.
4. **Given** ausência de `--captura`, **Then** nada muda no comportamento atual.

## Requirements

### Functional Requirements

- **FR-126-001**: O cliente DEVE aceitar `--captura <arquivo>` e `--captura-quadro N` (padrão 240), em qualquer ordem.
- **FR-126-002**: Ao atingir o quadro, DEVE gravar a imagem do render target da janela e encerrar com `AppExit::Success`.
- **FR-126-003**: Sem gravação dentro de `LIMITE_ESPERA_CAPTURA` quadros, DEVE abortar com `AppExit::error()` e mensagem (nunca pendurar).
- **FR-126-004**: Opções inválidas DEVEM ser recusadas com mensagem e código de saída 2.
- **FR-126-005**: Sem `--captura`, o comportamento DEVE ser idêntico ao atual (espelho determinístico preservado).

### Key Entities

- `CapturaQuadro` (lib): caminho do arquivo + quadro alvo.
- `CapturaJanela` (main): recurso com o pedido opcional.

## Success Criteria

- **SC-126-001**: PNG real do cliente conectado produzido (conteúdo não-preto, HUD visível).
- **SC-126-002**: Os testes de unidade de `parse_captura` passam.
- **SC-126-003**: `./verify.sh` verde no CI do ALVO.

## Assumptions

- O Bevy 0.20.1 já inclui `ScreenshotPlugin` em `DefaultPlugins` (via `WindowRenderPlugin`).
