# 100 — Oficina de Campo do Artesão

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 100__oficina-de-campo |
| Asset (pt-BR) | Oficina de Campo (banca de trabalho de campo do Artesão) |
| Categoria | prop |
| Onda de criação | bloco 100–110 (props P1 completos) |
| Prioridade | P1 |
| Depende de (IDs) | bloco 070–079 (rig/função Artesão e animação de trabalho) · bloco 003–007 (pipeline/manifesto/QA) |
| Bloqueia (IDs) | testes de compra tier 1 fora da Comuna em "A Ocupação da Fábrica" (GDD §8.3) |
| Impacto no jogador | legibilidade de gameplay (ponto de compra/reabastecimento legível a distância) |
| Esforço estimado | M — banca+toldo+caixotes simples, 3 estados, sem partes articuladas além do toldo |
| Estado no repo hoje | ausente — nenhum visual no cliente procedural; só `assets/fonts/` existe em `assets/` **[EV local]** |

## 1. Objetivo e papel no jogo

O jogador (equipe) vê uma banca de campo montada pelo Artesão (W — Oficina de Campo,
GDD §10.3: 35 Fôlego + 20 Materiais **[HIPÓTESE no custo]**, canalização 2 s, raio de
atendimento 5 m, duração 45 s **[HIPÓTESE]**, vende itens tier 1 com Ouro/Materiais da
reserva do time). Sistema ligado: loja de campo/oportunidade (síntese §3.2: raio 5 m,
45 s) durante "A Ocupação da Fábrica" (GDD §8.3), onde voltar à Comuna custa a janela
de sincronia. Se ausente: fallback greybox — caixa+plano procedural sem toldo nem
estado de montagem, indistinguível de caixote comum (perde-se a leitura de "loja aqui").

## 2. Direção (visual/sonora/de conteúdo)

Silhueta: bancada larga de tábuas sobre cavaletes, toldo de lona tesado em 2 varais,
3–4 caixotes empilhados ao lado, pilha pequena de tábuas e ferramentas sobre a banca
(sem texto legível). Paleta: madeira quente dessaturada + lona bege; faixa de equipe
só na borda do toldo (geometria/cor redundante, nunca pele/aura — síntese §2.3).
Material: madeira fosca, lona com leve desgaste; luz difusa, sem brilho emissivo.
LOCKS: proporção banca 2,2 m × 0,9 m × 1,05 m; toldo sempre presente nos 3 estados;
origem no chão sob o centro da banca. EXCLUDES: texto em IA/placa com nome real,
marca real, efeito mágico/energia (sem anel de luz sobre a banca), bancada industrial
padronizada da Corporação (a de campo é manual/sobreposta — síntese §8).

## 3. Entregáveis (lista fechada)

1. `oficina_campo_montando.glb` — bancada+varais sem lona, caixotes fechados (canalização 2 s).
2. `oficina_campo_pronta.glb` — banca montada, toldo tesado, ferramentas visíveis, caixotes abertos.
3. `oficina_campo_expirando.glb` — toldo caído de um lado, caixotes amarrados, banca desmontando (fim dos 45 s).
4. `oficina_campo_colisao.glb` — proxy de colisão simples (caixa 2,2 × 1,1 × 0,9 m), fora do pacote jogável final se o cliente usar collider de código.
5. Textura embutida PNG ≤512² (tábua + lona) nos 3 GLBs, sem UV de texto **[NV]** até autoria.

## 4. Especificações técnicas

- Formato: `.glb` glTF 2.0, Y-up, origem no chão, **sem** Draco/meshopt/quantização/extensões de textura (loader `bevy_gltf` 0.20.1) **[EV — síntese §0.3]**.
- Malhas separadas por estado trocadas por sistema (não morph) **[EV — síntese §3 convenções]**.
- Orçamento: ≤500 tris por estado (prop simples) **[EV — síntese §3]**; alvo interno ≤350 tris.
- Dimensões: banca 2,2 × 0,9 m, altura total c/ toldo ≈2,1 m; raio de atendimento do sim 5 m é lógica, não geometria **[NV]** reconciliar com `origin/dev` (síntese §0.1).
- Pivô nomeado `EIXO_OFICINA` no centro da banca; socket opcional `socket_ferramentas` sobre a bancada.
- Textura: PNG autoria ≤512² embutida no GLB **[EV — síntese §0.3]**; KTX2 só externo pós-spike **[NV]**.

## 5. Caminho de produção

1. Original simples em Blender (primitivas tábua/lona/caixote), export GLB desligando compressões.
2. Referência de composição (não embarcar sem auditoria): Kenney Factory Kit — 140 assets CC0 com tags *conveyor/belt/industrial/warehouse/factory*, v3.0 de 01/05/2026 **[EV — https://kenney.nl/assets/factory-kit]**; itens internos do zip (nomes de bancas/caixotes) **[NV]** até download+audit arquivo a arquivo.
3. kkyqr City lista "oficina mecânica" e "canteiro de obras" como lotes 2×2 **[EV — https://kkyqr.itch.io/low-poly-city-kit]**, mas são prédios em escala de lote, **não** a banca de campo: referência de paleta apenas; arquivo interno **[NV]**.
4. Greybox imediato: caixas procedurais no cliente; final: GLB acima após aprovação em escala nativa.

## 6. Licença e proveniência (ação obrigatória)

Produção original do projeto (Blender, sem fonte de terceiros) → sem licença de terceiro;
registrar no manifesto (síntese §11): `id, caminho, tipo, estado, licenca_spdx (original/cessão FOSS), fonte_url (n/a), autor, data_aquisicao, sha256, bytes, restricoes, tecnico{triangulos, textura_max, alpha, loudness}, verificacao{glTF-Validator, raster-QA, em-engine, aprovado_por}`.
Se algum dia importar peça Kenney/kkyqr: CC0-1.0 conferido na página do detentor
(**[EV]** https://kenney.nl/assets/factory-kit e https://kkyqr.itch.io/low-poly-city-kit),
snapshot datado em `LICENSES/`, campos do manifesto preenchidos; QAL/BY-SA/NC/ND = fora do pacote.

## 7. Acessibilidade e localização

Estado lido por forma (toldo erguido × caído × ausente), nunca só por cor;
ícone de HUD/loja acompanha com texto pt-BR "Oficina de Campo — tier 1" (glifos
ÁÀÂÃÉÊÍÓÔÕÚÇ…ªº conferidos no lote de fontes **[NV]** até auditoria §7.1 da síntese);
escala de UI 200% não altera a banca (é mundo), mas o prompt contextual a ≤5 m
precisa de alvo ≥44 px e legenda equivalente "[oficina de campo ativa]".

## 8. QA — critérios de aceitação (checáveis)

- [ ] glTF-Validator (Khronos) sem erros nos 3 GLBs; allowlist de extensões vazia (sem Draco/meshopt/basisu/webp).
- [ ] ≤500 tris/estado medido no GLB; textura embutida ≤512², sem perfil ICC.
- [ ] Screenshot em resolução nativa no cliente `--minimizado`: toldo legível a 15 m sem texto.
- [ ] Manifesto (§11) com sha256/bytes por arquivo + snapshot de licença datado arquivado.
- [ ] Troca montando→pronta→expirando por sistema confirmada em engine (não morph).

## 9. Riscos, alternativas e pendências [NV]

- Constantes W do Artesão são **[HIPÓTESE]** no GDD (custo 35/20, 45 s) — malha não depende delas; reconciliar âncora sim antes de casar raio/duração (síntese §0.1) **[NV]**.
- Alternativa: montar oficina a partir de peças Kenney Factory Kit auditadas — nomes internos **[NV]**, só após download.
- Spike de textura KTX2×PNG embutido pendente (síntese §13) **[NV]**.
