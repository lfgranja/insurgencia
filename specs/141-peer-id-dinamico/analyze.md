# Analyze (141) - read-only

- **A1 [BAIXO]**: `PeerLocal` inicia em 1; no modo conectado, até o primeiro `BemVindo`, os sistemas usam 1 — mesmo comportamento anterior, sem regressão.
- **A2 [BAIXO]**: as molduras de peers (P1/P2/P3) permanecem scaffold; o id local no modo conectado aparece na moldura correspondente ao id atribuído.
- **A3 [BAIXO]**: `PEER_ID_PADRAO` continua fixo na semeadura solo e na rotação de sinalização local.
- **A4 [MÉDIO]**: adicionar `Res<PeerLocal>` em sistemas sem `#[expect(clippy::needless_pass_by_value)]` pode exigir o `expect` (Bevy 0.20 SystemParam) — verificado no clippy.
- Nenhum CRITICAL/HIGH.
