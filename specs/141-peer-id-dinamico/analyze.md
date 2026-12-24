# Analyze (141) - read-only

- **A1 [BAIXO]**: `PeerLocal` inicia em 1; no modo conectado, até o primeiro `BemVindo`, os sistemas usam 1 — mesmo comportamento anterior, sem regressão.
- **A2 [corrigido na ACR r1]**: as molduras P1/P2/P3 continuam scaffold de 3 peers, mas o rótulo `você`/`peer` segue `PeerLocal` (sistema `sincronizar_molduras`).
- **A3 [BAIXO]**: `PEER_ID_PADRAO` continua fixo na semeadura solo e na rotação de sinalização local.
- **A4 [MÉDIO]**: adicionar `Res<PeerLocal>` em sistemas sem `#[expect(clippy::needless_pass_by_value)]` pode exigir o `expect` (Bevy 0.20 SystemParam) — verificado no clippy.
- Nenhum CRITICAL/HIGH.
