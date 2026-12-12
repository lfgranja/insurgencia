# Plan — PNJs extras dinâmicos no cliente (082)

Assess enxuto com `go` em `.specify/assessments/pnj-dinamicos/decision.md`;
diagnóstico do ciclo 082 (ranking 2000).

1. **Lib**: `marcadores_pnj_a_sincronizar(presentes: &BTreeSet<u64>, ativos: &BTreeSet<u64>) -> (Vec<u64>, Vec<u64>)`
   — diferenças de conjuntos ordenadas (BTreeMap/BTreeSet já ordenam).
   Testes: spawn novo, despawn, ambos vazios, idempotência.
2. **Cliente**: campo `pnjs` em `MarcadoresDinamicos`; no
   `sincronizar_marcadores_dinamicos`, coletar presentes (chaves do mapa) e
   ativos dinâmicos (`sim.pnjs` ativos com id fora de `PNJS_INICIAIS`),
   aplicar a decisão: spawn via `spawnear_marcador` (cone 9×30×6, cor dos
   estáticos, altura 12) com `MarcadorPnj(id)`; despawn via
   `comandos.entity(...).despawn()` como barreiras/pontes/armadilhas.
3. **Venue**: na cópia descartável de captura, redirecionar também a
   câmera 3D ao render target (ordem −1, UI por cima sem limpar) para
   provar as malhas; debug aberto pelo cenário do 081.
4. **Docs**: roadmap/evidence/validate/release/converge + baseline; STATE 082.
