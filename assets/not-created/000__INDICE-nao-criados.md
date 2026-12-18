# 000 — Índice: assets ainda não criados (auditoria 12/12/2026)

> ⚠️ **Foto desatualizada desde a noite de 12/12.** Revalidação de
> 13/12/2026 (8 subagentes, manifesto 267 PASS, 31 GLB greybox):
> [`000__INDICE-nao-criados-2026-12-13.md`](000__INDICE-nao-criados-2026-12-13.md).
> As listas por fatia abaixo seguem como base itemizada; aplicar os
> deltas do índice novo.

> Escopo: os 205 briefings de `docs/research/briefings-assets-2026-12-12/`
> (ordem `001–257`), auditados item a item contra o disco em 12/12/2026 por
> 11 subagentes executores (3 atingiram o limite free do modelo já com a fatia
> gravada em disco; a fatia `055–079` foi fechada pelo coordenador). Nenhum
> asset foi criado/baixado por esta auditoria — só este inventário.
> Status: `CRIADO-EMBARCADO` (em `assets/`), `FORA-DO-PACOTE` (só `tools/`/spike),
> `PARCIAL`, `PLANEJADO` (existe provisório), `NAO-CRIADO`, `BLOQUEADO` (motivo dado).

## Contagens por bloco (IDs = briefings cobertos)

| Fatia | IDs | Criado (embarcado) | Fora/parcial | Não-criado | Bloqueado | Arquivo |
|---|---:|---:|---:|---:|---:|---|
| 001–009 fundações/spikes | 9 (73 subitens) | 25 subit. | 11 fora + 14 parcial + 2 planejado | 15 subit. | 6 subit. | [001-009](001-009__nao-criados-fundacoes.md) |
| 010–024 fontes/UI núcleo | 15 (118 subitens) | 29 subit. | 37 | 31 | 21 | [010-024](010-024__nao-criados-ui-fontes.md) |
| 030–051 rig/props P0 | 18 (133 linhas) | 0 | 2 fora + 7 parcial | 78 | 46 | [030-051](030-051__nao-criados-rig-props.md) |
| 055–079 VFX/funções | 22 | 0 | 1 fora (spike gás) | 12 | 9 | [055-079](055-079__nao-criados-vfx-funcoes.md) |
| 080–110 ambiente/props P1 | 27 (211 entradas) | 0 | 5 parcial (só procedural atual) | 9 | 13 | [080-110](080-110__nao-criados-ambiente-props.md) |
| 120–131 variantes/PNJ/fauna | 12 (103 subitens) | 0 | 0 | 12 | 0* | [120-131](120-131__nao-criados-variantes-pnj-fauna.md) |
| 140–166 áudio/música | 25 (~176–182 arq. planejados) | 0 | 0 | ~176–182 | 161–163 por gate | [140-166](140-166__nao-criados-audio-musica.md) |
| 170–189 texturas/cartazes | 20 (23 subitens) | 0 | 0 | 9 IDs | 11 IDs | [170-189](170-189__nao-criados-texturas-cartazes.md) |
| 200–218 UI telas | 19 | 0 | 4 parcial (só texto HUD) | 10 | 5 | [200-218](200-218__nao-criados-ui-telas.md) |
| 220–239 vídeo | 20 | 0 | 0 (spike sem frames) | 2 (237, 238) | 18 | [220-239](220-239__nao-criados-video.md) |
| 240–257 distribuição | 18 | 0 | 3 | 1 (257) | 14 | [240-257](240-257__nao-criados-distribuicao-auditoria.md) |
| **Total** | **205** | **só Onda 0/1** | — | **maioria** | **maioria** | 2.090 linhas de auditoria |

\* 120–131 classificados NAO-CRIADO com bloqueadores jurídicos/técnicos detalhados por linha
(QAL, tier pago/Townsfolk, rig ausente) — ver fatia.

**O que JÁ existe (não está em falta):** fundações do `003` (manifesto inicial 1 entrada,
licenças integrais, validador, piloto), brief de arte `001` + tokens, marca `002`
(símbolo/lockups `planejado`), favicon `008`, ícone app `009` (arquivos), fontes
`010–012` (12 TTFs, raiz do cliente intocada), UI `013–024` (**parcial**: 63 ícones,
prompts Kenney CC0 curados, 28 painéis, atlas, tokens — mas matriz de controles,
shader cônico, anel paramétrico, testes cegos e spike no cliente pendentes).

## Bloqueadores estruturais (ordem de ataque)

1. **Manifesto não mesclado** — `assets/manifest.json` tem 1 entrada; validador
   reprova com 165 órfãos. Fragmentos `001-002-008-009` (52), `003` (22),
   `007-010-012` (17), `013-024` (213) estão só em `tools/originals/manifest-fragments/`
   com schemas divergentes. **Próximo passo executável já:** mesclar + normalizar +
   recalcular `sha256_conteudo` (tarefa do integrador, não exige sim nem Blender).
2. **Branch não compila** — `crates/sim/src/lib.rs` tem 5 linhas (placeholder de outro
   fluxo; `origin/dev` tem 3.764) e `cargo check -p insurgencia-cliente` falha
   (imports `insurgencia_sim::*` não resolvidos) [EV]. Trava integração de UI/telas,
   VFX, captura de gameplay e qualquer loader novo.
3. **Blender e Inkscape ausentes** (`command -v` vazio) — travam rig skinned/retarget
   (030–035, 070–078) e contornos de texto dos lockups/cartazes. Contorno parcial
   provado: GLB por script Python (trimesh/pygltflib) p/ props estáticos e ambiente.
4. **Spikes 004–006 sem veredito arquivado** — código + glTF-Validator exit 0 existem;
   faltam run headless com `Scene(0)/Animation(0)`, `cargo check` do Hanabi e
   sequência ≥300 frames + MP4. Builds em andamento em `tools/spike-*/` (fora do pacote).
5. **Downloads CC0 não feitos** — Kenney (3D/áudio), KayKit, kkyqr, Poly Haven/
   ambientCG seguem disponíveis nas páginas dos detentores [EV], 0 zips no repo;
   Freesound p/ áudio exige conta do operador (`Login to download` [EV]).
6. **Gates jurídicos/de design** — Quaternius = QAL (redistribuição de assets vedada,
   incompatível com pacote FOSS aberto); Townsfolk policial = tier pago + IA declarada
   (decisão editorial pendente); pulso musical `161–163` exige emenda ao GDD §13.4;
   encomendas (key art, murais, percussão BR) impossíveis sem contrato/cessão escrita.
7. **Testes com jogador/cegos pendentes** (ícones 019–021, prompts 018, tokens 024 com
   tabelas C1≡C2 idênticas a corrigir na mesclagem).

## Arquivos desta auditoria

- [001-009__nao-criados-fundacoes.md](001-009__nao-criados-fundacoes.md)
- [010-024__nao-criados-ui-fontes.md](010-024__nao-criados-ui-fontes.md)
- [030-051__nao-criados-rig-props.md](030-051__nao-criados-rig-props.md)
- [055-079__nao-criados-vfx-funcoes.md](055-079__nao-criados-vfx-funcoes.md)
- [080-110__nao-criados-ambiente-props.md](080-110__nao-criados-ambiente-props.md)
- [120-131__nao-criados-variantes-pnj-fauna.md](120-131__nao-criados-variantes-pnj-fauna.md)
- [140-166__nao-criados-audio-musica.md](140-166__nao-criados-audio-musica.md)
- [170-189__nao-criados-texturas-cartazes.md](170-189__nao-criados-texturas-cartazes.md)
- [200-218__nao-criados-ui-telas.md](200-218__nao-criados-ui-telas.md)
- [220-239__nao-criados-video.md](220-239__nao-criados-video.md)
- [240-257__nao-criados-distribuicao-auditoria.md](240-257__nao-criados-distribuicao-auditoria.md)

*Critério anti-duplicidade: insumo criado numa faixa (ex.: ícones 019 p/ telas 207+,
marca 002 p/ distribuição 240+) conta uma única vez, na faixa de origem; cross-refs
não inflam as contagens. Snapshot de disco de 12/12/2026 — produtores dos spikes
004–006 ainda ativos fora do pacote podem alterar as fatias 001–009/220–239.*
