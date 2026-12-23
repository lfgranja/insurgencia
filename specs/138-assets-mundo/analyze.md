# Analyze (138) - read-only

- **A1 [BAIXO]**: `spawnear_marcador` ficou sem uso após converter os três marcadores; removida junto com imports (`SphereKind`, `SphereMeshBuilder`).
- **A2 [MÉDIO]**: os props têm materiais PBR próprios (sem texturas); a base colorida permanece como marcador semântico. Override de material é follow-up.
- **A3 [BAIXO]**: `escala_modelo` passou a exigir a altura real do modelo; os três chamadores de personagem passam `ALTURA_MODELO_M` e os props passam a bbox de `mapas/`.
- **A4 [BAIXO]**: `Barreira`/`Ponte` seguem primitivas - próxima fatia, com mapeamento de estado por PV a decidir.
- Nenhum CRITICAL/HIGH.
