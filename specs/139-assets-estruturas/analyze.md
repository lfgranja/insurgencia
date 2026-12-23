# Analyze (139) - read-only

- **A1 [BAIXO]**: a rotação de 90° do cilindro da ponte foi removida; o GLB `ponte_*` já é horizontal. O marcador continua no ponto do `sim`.
- **A2 [MÉDIO]**: troca de estado = despawn + respawn no frame seguinte (caminho vacante). Há um frame sem o marcador na transição; custo desprezível e documentado.
- **A3 [BAIXO]**: limiares de PV são visuais (`[HIPÓTESE]`), derivados de `PV_BARREIRA`/`PV_PONTE` do `sim`; não são regra canônica.
- **A4 [BAIXO]**: `spawnear_modelo` adiciona `ModeloAnimado` também a props; sem `AnimationPlayer` na cena é inócuo. Renomear o componente é follow-up.
- Nenhum CRITICAL/HIGH.
