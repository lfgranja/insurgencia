# 040 — Barricada (estados)

| Campo | Valor |
|---|---|
| ID / arquivo | 040__barricada-estados |
| Asset (pt-BR) | Barricada construível do Artesão — malhas por estado de dano |
| Categoria | prop |
| Onda de criação | bloco 040–051 |
| Prioridade | P0 |
| Depende de (IDs) | 001, 003 |
| Bloqueia (IDs) | 088 (Greve/Industrial), 049 (defesa da Ilha Central — visual) |
| Impacto no jogador | legibilidade de gameplay (estado de dano PV lido à distância) |
| Esforço estimado | M — 3 malhas separadas + canalização, geometria simples de tábuas |
| Estado no repo hoje | existe procedural (placeholder no cliente de `origin/dev`) |

## 1. Objetivo e papel no jogo

Barricada do Artesão (Q, GDD §10.3:574): parede destrutível 3 m × 2 m `[HIPÓTESE]`,
200 PV, 12 s, custo 20 Materiais (canônico) + 30 Fôlego `[HIPÓTESE]`, canalização
1,5 s, bloqueia passagem e projéteis; viabiliza "Defender Barricada" (10 s) na Greve
(GDD §8.3, §8.5). No sim de `origin/dev` [EV local]: `CUSTO_BARREIRA_MATERIAIS=20`,
`TICKS_CONSTRUCAO_BARREIRA=45` (1,5 s a 30 Hz), `PV_BARREIRA=200`,
`TICKS_DURACAO_BARREIRA=360` (12 s), `MAX_BARREIRAS_POR_JOGADOR=2`; entidade
`Barreira{id,dono,posicao,pv,ticks_restantes,defesa_ticks}`; `pv<=0` destrói.
Divergência menor: o sim cobra só Materiais; os 30 de Fôlego do GDD são
`[HIPÓTESE]` e não aparecem no custo aplicado [EV local `origin/dev`].
Ausente o asset, resta o cilindro placeholder atual e o jogador não lê dano nem
duração — fallback greybox do §13.2 do GDD (cubos/cilindros sem textura).

## 2. Direção (visual/sonora/de conteúdo)

Parede improvisada de canteiro: tábuas horizontais sobre dois montantes, travessas
diagonais reaproveitadas, paleta neutra de madeira crua + metal enferrujado
(GDD §13.3 Industrial `[HIPÓTESE]`: ferrugem, grafite, amarelo de segurança — usar
só um filete gasto de amarelo, sem logo). Luz difusa de sol; sem brilho emissivo.
**LOCKS:** largura 3 m e altura 2 m constantes entre estados; mesma silhueta-base
(intacta reconhecível sob dano); origem na base, face de frente +Z.
**EXCLUDES:** texto/letreiro em textura, marca real, energia/magia (Pilar II,
GDD §13.1/§13.5), tema pirata/militar decorativo, referência a artista vivo.

## 3. Entregáveis (lista fechada)

Estados são **malhas separadas** trocadas por sistema (não morph) — síntese §3 [EV local]:

- `barricada_intacta.glb` — parede completa, 3,0 × 2,0 m
- `barricada_danificada.glb` — 1 tábua caída à frente, 1 rachada (malha própria)
- `barricada_destruida.glb` — pilha de destroços baixa (malha própria; ver §9: o sim despawna em `pv<=0`, logo esta é efêmera/cliente)
- `barricada_andaimedeapoio` NÃO entra (é o 100–110, andaime de canteiro P2 da síntese §3.1)
- variante procedural em código (primitivas) espelhando as 3 malhas, para o MVP greybox §13.2

## 4. Especificações técnicas

- Formato: GLB único Y-up, metros, origem no centro da base; **sem** Draco/meshopt/quantização/textura glTF externa — o loader `bevy_gltf` 0.20.1 marca `KHR_draco_mesh_compression`, `EXT_meshopt_compression` e `KHR_mesh_quantization` como não suportados [EV](https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/).
- Limiares visuais de dano — **proposta [NV sim]** (o sim só expõe `pv` inteiro; nenhum corte é canônico): intacta `pv ≥ 134` (≥67% de 200), danificada `67 ≤ pv ≤ 133`, muito danificada não entregue (fundir em danificada); `pv ≤ 0` → entidade removida pelo sim (malha destruída só se o cliente adotar linger, ver §9).
- Tris: ≤ 500 por estado (alvo da síntese §3 para props simples) [EV local]; textura: nenhuma no MVP (cor por vértice/material), PNG futuro ≤ 2048² (teto do GDD §14.1 via síntese §0.3) [EV local].
- Pivôs nomeados: `pivo_base` (origem), `pivo_tapa_topo`; vazio `socket_hit` opcional p/ VFX de impacto (055–066) [NV integração].
- Opaco: `AlphaMode::Opaque` default; transparência não se aplica [EV](https://docs.rs/bevy_material/0.20.1/bevy_material/enum.AlphaMode.html).

## 5. Caminho de produção

1. **Original procedural (caminho preferido**, coerente com o cliente atual 100% procedural [EV local síntese §0.2]): montar tábuas/montantes em Blender ou em código Bevy (primitivas), exportar GLB desligando Draco/meshopt/quantização [EV](https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/).
2. Referência CC0 opcional, sem copiar tema: OGA "Low Poly Crates And Barrels" (CC0, inclui versões *breakable*) [EV](https://opengameart.org/content/low-poly-crates-and-barrels) — página via índice de busca; fetch direto do OGA retorna 403 [EV 12/12/2026], download e nomes internos do zip **[NV]** até auditoria.
3. Kenney como referência de linguagem low-poly apenas: série City é CC0 ("all game assets … public domain (CC0)") [EV](https://kenney.nl/support); kit específico de barricada **[NV]** (a listagem ao vivo da série City só mostra Commercial/Industrial/Roads/Suburban [EV](https://kenney.nl/assets/series:City)).
4. Greybox final do MVP = primitivas em código; GLB entra depois do spike de importação (003–007) [NV pipeline].

## 6. Licença e proveniência (ação obrigatória)

- Preferência: obra original do projeto (sem terceiros) → nenhum crédito devido; registrar no manifesto da síntese §11.1: `id, caminho, tipo, estado, licenca_spdx, fonte_url, autor, data_aquisicao, sha256, bytes, restricoes, tecnico{...}, verificacao{...}` [EV local].
- Referência OGA CC0: snapshot datado da licença em `LICENSES/` antes de qualquer cópia (§11.2, fail-closed) [EV local]. **Rejeitar** OGA "Barricade" (Sullivan): página lista CC-BY-SA 3.0/GPL — SA é fora do pacote FOSS na política da síntese §0.4 [EV](https://opengameart.org/content/barricade). OGA "Stone and Wood Barricade" é CC-BY 3.0 [EV](https://opengameart.org/content/stone-and-wood-barricade) — aceitável com crédito, mas não preferido frente ao original.
- Nomes internos de zip/página de download: **[NV]** (403 direto) — nunca inventar.

## 7. Acessibilidade e localização

- Legenda equivalente: HUD já anuncia construção/dano por texto (055–066/VFX e HUD 010–024); o asset não carrega texto.
- Daltonismo: estado lido por **forma** (tábua caída, pilha baixa), nunca só cor; PV numérico permanece na HUD.
- Escala 200%: silhueta 3×2 m legível a 16 px de minimapa por cor de material (não de estado) [NV teste].
- pt-BR: nenhum glifo no material final; glossário do projeto cobre "greybox (protótipo sem textura)" na 1ª ocorrência em docs.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 3 GLBs abrem no glTF-Validator sem extensões rejeitadas (§11.2 passo 5–6) [EV local].
- [ ] Tris ≤ 500/estado contados em Blender; bounding-box 3,0 × 2,0 m ±0,01 m; pivôs `pivo_base/pivo_tapa_topo` presentes.
- [ ] No cliente minimizado (`--minimizado` obrigatório [EV local AGENTS]), trocar `pv` 200→133→67→0 mostra intacta→danificada→despawn, sem morph.
- [ ] Licença/snapshot arquivado ou obra original registrada no manifesto com hash (§11.1).

## 9. Riscos, alternativas e pendências [NV]

- **[NV sim]** Malha "destruída": o sim remove a entidade em `pv<=0` [EV local]; persistir destroços exige decisão de cliente (linger temporário) ou mudança de sim — fora deste briefing.
- **[NV sim]** Limiares 67%/33% são proposta de arte; se o sim passar a emitir faixa de dano, realinhar.
- Alternativa: se GLB atrasar, primitivas procedurais espelhadas mantêm o slice jogável (GDD §13.2).
- Bloqueio suave: orientação de construção (rotação da parede) não está no `Barreira` do sim [NV] — arte entrega peça com frente +Z; yaw final é do cliente.
