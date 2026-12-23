# Feature Specification: Janela nunca em primeiro plano (137)

**Feature Branch:** `feature/137-janela-segundo-plano` · **Created:** 2026-12-23 · **Status:** Em andamento
**Input:** Exigência do SWE: proibir deterministicamente janela em primeiro plano; abrir sempre minimizada/background/headless, exceto ordem expressa.

## User Scenarios & Testing

### User Story 1 - Trabalhar sem a janela roubar foco (Priority: P1)

O SWE trabalha no computador e qualquer execução do cliente abre em segundo plano; só uma ordem expressa (`--primeiro-plano`) traz a janela para frente.

**Independent Test:** `cargo nextest run -p insurgencia-cliente --lib -E 'test(janela_so_abre)'` + execução real com log `JANELA`.

**Acceptance Scenarios**:

1. **Given** nenhum argumento, **When** o cliente inicia, **Then** imprime `JANELA minimizada=true focada=false`.
2. **Given** `--minimizado`, **Then** o foco continua desabilitado mesmo com `--primeiro-plano`.
3. **Given** `--primeiro-plano` sozinho, **Then** (e só então) a janela pede foco normal.
4. **Given** `--captura <png>`, **Then** a captura é gravada mesmo no modo segundo plano.

## Requirements

### Functional Requirements

- **FR-137-001**: a lib do cliente DEVE expor `configuracao_janela(args)` pura e testada; foco só com `--primeiro-plano` e nunca com `--minimizado`.
- **FR-137-002**: o cliente DEVE abrir minimizado, sem foco e `AlwaysOnBottom` por padrão.
- **FR-137-003**: `--primeiro-plano` DEVE ser o único caminho para primeiro plano, mediante ordem expressa do SWE.
- **FR-137-004**: `--captura` DEVE continuar funcionando no modo segundo plano.
- **FR-137-005**: nenhum comportamento do `sim`/rede DEVE mudar.

## Success Criteria

- **SC-137-001**: teste do helper verde.
- **SC-137-002**: execução real com `JANELA minimizada=true focada=false` e captura gravada em `docs/evidencias/ciclo-137-janela/`.
- **SC-137-003**: `./verify.sh` verde no CI do ALVO.

## Assumptions

- O winit pode ignorar `focused=false` em X11/Wayland (doc da `bevy_window`); minimizar + `AlwaysOnBottom` cobre o restante.
