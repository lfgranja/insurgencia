# Validate (R4) — hud-base-sem-debug

**Estado: aprovado com ressalvas.** Aprovado para seguir a `release.md` e ao
PR; as ressalvas são visuais `[NV]` registradas, não defeitos de código
conhecidos.

## Conferência contra a spec (FR-072-1..7)

- FR-072-1 (debug recolhido): recurso `DebugAberto(false)` + spawn
  `Visibility::Hidden` + fundo no painel de debug; captura `depois.png`
  sem bloco Debug ao abrir vs `antes.png` com debug ligado `[EV]`.
- FR-072-2 (painel delimitado, sem duplicação): `TextoEstado` com fundo
  translúcido, largura percentual e padding; linhas de
  Vida/Fôlego/Materiais/Suprimentos removidas do texto (campos mortos de
  `DadosHud` eliminados) `[EV]` por captura + inspeção.
- FR-072-3 (sincronia fonte única): `linha_sincronia_hud` pura com precedência
  escalonada > falha > sucesso > aberta > descanso; recurso
  `EstadoHudSincronia` compartilhado medidor/texto; latch de falha de
  45 ticks armado na transição escalonada→gás aplicado (soma de todos os
  peers; errata 073) — visual: aberta e
  escalonada capturadas concordando `[EV]`; falha aplicada `[NV]` visual
  (teste puro verde).
- FR-072-4 (não-cor): súdito convertido achatado (`escala_sudito_convertido`),
  Nó convertido rotacionado π (`rotacao_no_convertido`), interrupção com
  rótulo `· INTERROMPIDA` (`rotulo_canal_interrompido` + recurso
  `CanalInterrompido`) — helpers puros testados `[EV]`; visual do mundo 3D
  `[NV]` nestas capturas (cena sob llvmpipe).
- FR-072-5 (piso ≥18px): todos os `FontSize::Px` primários em 18px
  (recursos/presença/debug 16→18; mapa 14→18); texto principal/debug com
  fundo `[EV]` por inspeção+captura. Viewport 800×600 `[NV]`.
- FR-072-6 (hash sob demanda): `hash_estado()` só quando
  `ApresentacaoHud.debug_aberto` `[EV]` por inspeção; custo ms/frame
  permanece `[NV]` (sem profiling neste ciclo).
- FR-072-7 (evidência): par antes/depois + sincronia + escalonada + mapa
  versionados com sha256 e limitações declaradas em
  `docs/evidencias/ciclo-072-hud/README.md`.

## Ressalvas (não bloqueiam R4)

1. Estados visuais P5 (falha aplicada), P6 (canalização) e P8 (800×600)
   `[NV]` — recapturas suspensas por ordem expressa do operador (venue);
   cobertura por testes puros + código. Próxima oportunidade: captura por
   readback headless sem janela.
2. Custo de frame em ms `[NV]`; o gate determinístico é o critério (P9/P10).
3. R6 não executável (BF-007), registrado no `analyze.md` — sem simulação.
