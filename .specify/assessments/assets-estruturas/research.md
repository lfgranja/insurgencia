# Research - estruturas 3D com estado

## Fontes (locais, primárias)

- `assets/modulos/insurgencia-vanilla/mapas/barricada_{intacta,danificada,destruida}.glb` e `ponte_{pronta,danificada,terco_2,terco_1,esqueleto,destruida_flutuante}.glb` - props estáticos com PBR próprio, cena única `Scene0`.
- `crates/sim/src/lib.rs` - `Barreira { pv, ticks_restantes }`, `Ponte { pv, ticks_restantes }`, `PV_BARREIRA = 200`, `PV_PONTE = 60`.
- `crates/cliente/src/main.rs` - `sincronizar_marcadores_dinamicos` cria/atualiza/despawna por id; `WorldAssetRoot` já usado nas specs 136/138.

## Evidência lida

- O estado visual depende de PV; a barreira é removida quando `pv <= 0` (o modelo destruído é transitório).
- A ponte tem `pv` e `ticks_restantes`; o PV expressa o quanto está pronta.
- A raiz é sincronizada a cada frame; para trocar o modelo basta despawnar e respawnar a raiz quando o estado muda (objeto pequeno, custo desprezível), mantendo o padrão de cena filha escalada.

## O que muda

- Mapeamento PV → modelo (limiares em fração do PV máximo, `[HIPÓTESE]` visual, não cânone).
- Troca de modelo por respawn quando o estado muda.

## O que não muda

- Regras do `sim`, hash, rede, posição/visibilidade dos marcadores e captura.
