# Plan — HUD base sem depender de debug (072)

## Arquitetura do corte (diff mínimo sobre 070/071)

Tudo em `crates/cliente/` (binário + lib pura); sim intocado.

1. **Lib pura** (`src/lib.rs`): novas funções puras testáveis —
   `linha_sincronia_hud(sincronia_ticks, escalonada_ticks, sinais,
   sucesso_recente, falha_recente, janela) -> String` (quatro estados +
   descanso, precedência escalonada > falha-recente > sucesso-recente >
   aberta); `escala_sudito_convertido(convertido) -> [f32; 3]`;
   `rotacao_no_convertido(convertido) -> f32` (0 ou π em X);
   `rotulo_canal_interrompido(interrompida) -> &'static str`.
2. **Recursos de estado de HUD** (`src/main.rs`, inseridos no startup):
   `EstadoHudSincronia { iniciadas_prev, sucesso_expira_tick,
   falha_expira_tick, escalonada_antes, gas_local_prev }` substitui o
   `Local<EstadoSincronia>` do medidor — mesma fonte para medidor e texto;
   falha arma quando a soma do gás de todos os peers sobe fora de janela
   aberta (errata 073: o desenho original era `escalonada_antes &&
   gas_local > gas_local_prev`; a ACR rodada 1 generalizou para a soma) e
   dura 45 ticks. `CanalInterrompido(bool)` atualizado pelo sync de canalização.
3. **Ordem de sistemas**: manter a cadeia atual; o sync do medidor roda
   antes de `atualizar_texto` (verificar na cadeia `Update` ao implementar),
   de modo que texto e medidor leem o mesmo estado do frame.
4. **Painéis**: `TextoEstado` ganha `BackgroundColor` translúcido escuro,
   `width: Val::Percent(38)` e padding; `TextoDebug` nasce
   `Visibility::Hidden` com fonte 18px; `DebugAberto(false)` no startup.
5. **Dados do texto**: `coletar_dados_hud` recebe
   `(debug_aberto, sucesso_recente, falha_recente, canal_interrompido)`;
   hash só se `debug_aberto`; campos de recursos duplicados removidos de
   `DadosHud` e do formato do bloco Estado; sincronia via helper puro.
6. **Marcadores**: no sync existente de súditos/Nós, além da cor, aplicar
   escala/rotação dos helpers puros (escrita guardada por comparação com
   o valor-alvo; o transform é reposto a cada frame por
   `posicao_marcador`, então a forma é reaplicada sobre ele).
7. **Fontes**: substituir `Px(16.0)`→`Px(18.0)` nos rótulos de recursos/
   presença/debug e `Px(14.0)`→`Px(18.0)` nos nomes do mapa.

## Alternativas rejeitadas no plan

- `UiScale` global: escala também painéis px-fixos (mapa 560px) e pode
  piorar overflow; o piso se resolve por fonte ≥18px + largura percentual
  do painel principal. Reavaliar só com evidência de captura.
- Minimapa com `ViewportNode`: fora do conceito A (DEFER pedigree item 6);
  custo de câmera extra `NV` e divergência do estado schematic atual.
- Latch de sincronia na lib do sim: mudaria o núcleo determinístico para
  problema de apresentação; a falha é observável no cliente via gás local.

## Verificação

- Unitários da lib por estado/helper (T002/T009).
- `./verify.sh` completo no head (check → clippy pedantic `-D warnings` →
  nextest → fmt por último).
- Capturas before/after headless (Xvfb privado) nos estados FR-072-7 +
  viewport 800×600 para FR-072-5; roteiro/evidência em
  `.specify/validations/hud-base-sem-debug/`.
- R6: não executável (BF-007) — registrar em `analyze.md`, nunca simular.
