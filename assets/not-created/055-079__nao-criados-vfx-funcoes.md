# 055–079 — Assets ainda não criados: VFX materiais e elenco jogável

> Auditoria de disco em 12/12/2026 (coordenador, após falha do subagente executor por
> limite de uso do modelo). Base: briefings `055–066` (VFX) e `070–079` (funções/elenco)
> em `docs/research/briefings-assets-2026-12-12/`. Evidência local: `find assets -iname
> '*.glb' -o -iname '*.effect' -o -iname '*vfx*'` = **0**; `grep -rn
> "hanabi|EffectAsset|SkinnedMesh|AnimationPlayer" crates/cliente/src/` = **0**;
> único avatar = procedural `criar_avatar` (`criar_avatar` ×1). Templates/efeitos existem
> FORA do pacote apenas no spike: `tools/spike-hanabi/assets/gas-aerossol.effect` +
> `radial.png` (1 de 12 efeitos; spike 005 sem `cargo check` arquivado até o fechamento) e
> `tools/spike-gltf/boneco-teste.glb` (sem skin/rig — não é RI-HUM-01, ver fatia 030–051).

## Resumo (22 IDs)

| Status | Qtd | IDs |
|---|---:|---|
| CRIADO (em `assets/`) | 0 | — |
| FORA-DO-PACOTE / PARCIAL-spike | 1 | 059 (só o aerossol do spike-hanabi) |
| NAO-CRIADO | 12 | 055–058, 060–066, 079 |
| BLOQUEADO | 9 | 070–078 (rig 030/032 + Blender ausente + spike 004 pendente de run) |

## Tabela

| ID | Entregável | Status | Evidência | Depende | Próximo passo | Bloqueador |
|---|---|---|---|---|---|---|
| 055 | VFX canalização (anel de giz + poeira) | NAO-CRIADO | 0 `.effect` em `assets/`; grep cliente = 0 | 005 (spike), 030–033 | implementar no spike-hanabi e promover 1 efeito-piloto | spike 005 sem check arquivado; cliente não compila (sim placeholder) |
| 056 | VFX construção/poeira + lascas | NAO-CRIADO | idem | 005, props 040/041 | idem | idem |
| 057 | VFX propaganda (folhas-mesh A4) | NAO-CRIADO | idem (nenhum mesh de folha em `assets/`) | 005, 070 (Intelectual) | idem | idem |
| 058 | VFX escudo físico (trinca T1–T3) | NAO-CRIADO | idem | 005, 074 (Guerreiro) | idem | idem |
| 059 | VFX gás lacrimogêneo (aerossol baixo + tosse visual) | PARCIAL-FORA | `tools/spike-hanabi/assets/gas-aerossol.effect` existe (FORA do pacote); tosse visual = clipe 033, ausente | 005, 033, 043 | check do spike 005 + promover `.effect` com hash no manifesto | spike sem `cargo check` arquivado; clipe de tosse depende do rig |
| 060 | VFX impacto corpo-a-corpo | NAO-CRIADO | 0 em `assets/`; grep = 0 | 005, 031/033 (evento de clipe, spike 004) | idem | API de eventos da 0.20.1 [NV] |
| 061 | VFX conversão de Súdito | NAO-CRIADO | idem | 005, 070, 076 | idem | idem |
| 062 | VFX sabotagem (faíscas/fumaça) | NAO-CRIADO | idem | 005, 101 (máquinas) | idem | idem |
| 063 | VFX invisibilidade-sombra (Mask 0,15) | NAO-CRIADO | idem | 005, 072 | testar `AlphaMode::Mask` no spike do cliente | cliente não compila |
| 064 | VFX vapor de máquinas | NAO-CRIADO | idem | 005, 101 | billboards no spike-hanabi | idem |
| 065 | VFX lama/água (anéis/respingo) | NAO-CRIADO | idem | 005, 082/089 | idem | idem |
| 066 | VFX pulso de autogestão (tick 900t) | NAO-CRIADO | idem | 005, 049/051 | idem | idem |
| 070 | Intelectual (modelo+prancheta+clipes) | BLOQUEADO | nenhum `.glb` de personagem em `assets/`; KayKit não baixado (0 zips) | 001, 030, 031, 033, 034 | baixar KayKit CC0 + modelar sobre RI-HUM-01 | rig 030 ausente; **Blender ausente** (skin/retarget); spike 004 sem run |
| 071 | Artesão (avental/martelo/bigorna) | BLOQUEADO | idem | 030, 031, 033 | idem | idem |
| 072 | Agitador (capuz dobrado/alicate) | BLOQUEADO | idem | 030, 031, 033 | idem | idem |
| 073 | Camponês (enxada/alforje) | BLOQUEADO | idem | 030, 031, 033 | idem | idem |
| 074 | Guerreiro (escudo-piquete) | BLOQUEADO | idem | 030, 031, 033 | idem | idem |
| 075 | Aliança Mercantil (bolsa/balança) | BLOQUEADO | idem | 030, 031, 033 | idem | idem |
| 076 | Súdito Trabalhador (≤2.500 tris) | BLOQUEADO | idem | 030, 031, 033 | idem | idem |
| 077 | Guarda da Ilha (PNJ Corp) | BLOQUEADO | idem | 030, 031 (+120 p/ variante final) | idem | idem + revisão de marcas [NV] |
| 078 | Animal-ameaça da Floresta | BLOQUEADO | idem (nenhum quadrúpede) | 032 (RI-QUA-01) | rig quadrúpede + modelo original/trimesh | rig 032 ausente; Blender ausente p/ skin |
| 079 | Turnarounds/folhas-modelo (11) | NAO-CRIADO | 0 folhas em `assets/docs` p/ este ID (folha de MARCA 002 é outro entregável, criado) | 030, 032, 070–078 | renderizar ortográficas após os modelos | depende do elenco inteiro |

## Bloqueadores deste bloco

1. **Rig 030/032 não criado** — sem esqueleto, nenhum clipe/modelo das funções pode ser
   validado; KayKit/Kenney **não baixados** (0 zips no repo fora `target/`).
2. **Blender ausente** (`command -v blender` vazio) — skinning/retarget/NLA/shape-keys
   sem ferramenta; trimesh gera malha estática (precedente do spike), não rig.
3. **Spike 004 sem run arquivado** (build exit 0 reportado; `Scene(0)/Animation(0)` e
   eventos de clipe pendentes) e **spike 005 sem `cargo check`** — VFX e animações
   dependem desses veredictos.
4. **Cliente não compila** nesta branch (sim placeholder de 5 linhas; imports
   `insurgencia_sim::*` não resolvidos [EV cargo check]) — integração impossível até
   reconciliar com `origin/dev`.
