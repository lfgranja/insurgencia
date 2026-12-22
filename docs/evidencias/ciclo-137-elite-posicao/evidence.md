# Evidence - posição própria do guarda elite (137)

**Data**: 2026-12-22 · **Worktree**: `.specify/queue/worktrees/posicao-elite-137` · **Base**: `9fbf880` (origin/dev)
**Venue**: janela Bevy em background (X11 via XWayland), nunca em primeiro plano; captura interna `--captura`.

## Par antes/depois (mesmo comando, quadro 240)

- Comando (idêntico nas duas): `WAYLAND_DISPLAY= insurgencia-cliente --captura <png> --captura-quadro 240`
- **antes** (código original): `antes.png` - a elite nasce sobre o avatar e não se distingue.
- **depois** (com a mudança): `depois-original.png` (cru) e `depois.png` (anotado por `docs/media/posicao-elite-137/anotar.py`: círculo no cone da elite na Ilha Central, seta e rótulo).
- O `antes.png` coincide byte-a-byte com a captura já versionada do head original (`54ec0de2…`), confirmando a determinismo do venue.

## Hashes

```
54ec0de299af518f795ce0459d5d37260a6ebd06fe10a7f31ccb265497142095  docs/evidencias/ciclo-137-elite-posicao/antes.png
6ddceb87e60d3c78d7cac3be5b197aa98cf173bdd222179aa661e7ad8ac6dca4  docs/evidencias/ciclo-137-elite-posicao/depois-original.png
7fb37a7d3cf982d796bd6cd86e598f168949e31a9f50172f85d31d896cb0b1ba  docs/evidencias/ciclo-137-elite-posicao/depois.png
```

## Testes

1. `cargo nextest run -p insurgencia-cliente --lib -E 'test(guarda_elite)'`
   -> `PASS insurgencia-cliente testes::guarda_elite_nasce_longe_do_spawn_e_comuns_junto`; `Summary 1 test run: 1 passed, 49 skipped`.
2. Gate completo (`./verify.sh`): [NV] até o CI do ALVO rodar no head do PR.

## Observações

- PNJs não se movem no `sim`: a elite permanece na posição semeada, por isso o quadro 240 serve.
- Quadro 5 é preto (render ainda não desenhou a cena): descartado, não versionado.
