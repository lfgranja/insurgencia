# 087 — Cidade: praça, prédios baixos/2–4 pavimentos, telhados, ruas, calçadas e mobiliário urbano

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 087__cidade-praca-predios-ruas |
| Asset (pt-BR) | Ambiente urbano da Ilha da Cidade: praça de calçamento, prédios de fachada, telhados, ruas, calçadas/meio-fio e mobiliário de rua |
| Categoria | ambiente |
| Onda de criação | bloco 080–095 (ambiente) |
| Prioridade | P0 |
| Depende de (IDs) | 001 (direção de arte travada); plataforma/talude transversais (080–086) |
| Bloqueia (IDs) | 088 (grade urbana do Industrial); 095 (dressing); painel de propaganda em branco (props 040–051) |
| Impacto no jogador | legibilidade de gameplay (praça é onde ocorre Organizar Célula) + identidade |
| Esforço estimado | M — subconjunto CC0 existente, normalização escalar/material é o trabalho, não modelagem nova |
| Estado no repo hoje | ausente (greybox procedural no cliente Bevy, sem GLB/textura — síntese §0.2 [EV local]) |

## 1. Objetivo e papel no jogo

A Ilha 1 da Rota Central (Ilha da Cidade, GDD §8.3): praça patrulhada onde o Agitador/Intelectual canaliza **Organizar Célula por 6 s** (interrompível; −25% de defesa das ilhas seguintes por 45 s). O jogador lê a praça como espaço aberto de exposição, as saídas que o Artesão bloqueia com barricadas e as fachadas que delimitam rotas de patrulha (3 policiais em ciclo de 20 s, GDD §8.5). Sem este asset, cai-se no fallback greybox: terreno plano 16×10 + primitivas do cliente atual, sem leitura de “cidade”, sem telhado nem sombra de fachada — a patrulha perde referência espacial.

## 2. Direção (visual/sonora/de conteúdo)

Low-poly facetado, cor chapada por material (um PBR por cor, rugosidade alta), sem textura fotográfica. Paleta da Rota Central: quente/manual nos elementos da Comuna × frio/ordenado/serial na fachada institucional (delegacia, banco). Fachadas **sem interior** (ver §4): acabamento na frente e no lado direito (câmera em ângulo), verso simples. Telhados legíveis por silhueta: cerâmica (quatro águas), fibrocimento (duas águas baixas), shed/dente-de-serra só no Industrial (088) — aqui apenas como variante de telhado de prédio baixo, sem repetir o galpão.

- **LOCKS:** escala métrica única pós-normalização (§4); grid de lotes/lojas; paleta por material; nenhum texto/marca em fachada (placas lisas).
- **EXCLUDES:** marcas reais, texto em modelo, interior mobilado, arranha-céus de vidro espelhado como padrão (só 1 torre comercial como marco, se entrar), estereótipo de “favela” como textura — casas autoconstruídas do kit são geometria, não carimbo social.

## 3. Entregáveis (lista fechada)

1. `praca_calçamento_2x2.glb` — tile de praça (calçamento, meio-fio, canteiro central simples).
2. `predio_terreo_fachada.glb` — casa térrea de fachada (telha de barro, muro/portão simplificados).
3. `predio_sobrado_2pav.glb` — sobrado de 2 pavimentos.
4. `predio_3pav.glb`; 5. `predio_4pav.glb` — prédios 3 e 4 pavimentos (fachadas s/ interior).
6. `predio_comercial_agencia.glb` — agência/prédio comercial de esquina (banco genérico, sem marca).
7. `telhado_ceramica.glb`; 8. `telhado_fibrocimento.glb` — coberturas destacáveis p/ troca de silhueta.
9. `rua_reta_2x2.glb`; 10. `rua_curva_2x2.glb`; 11. `rua_cruzamento_2x2.glb`; 12. `rua_t_2x2.glb` — tiles modulares asfalto c/ faixa central.
13. `calcada_meiofio_2x2.glb` — calçada + meio-fio (topo ~0,07 m no kit-fonte, ver §4).
14. `delegacia_landmark.glb` — delegacia/base policial (marco da Ilha 1).
15. `mobiliario_rua_kit.glb` — subconjunto: poste de iluminação, hidrante, lixeira de calçada, orelhão (telefone público), ponto de ônibus, banco de praça, quiosque.

## 4. Especificações técnicas

| Item | Spec | Fonte |
|---|---|---|
| Formato | GLB (glTF binário 2.0), sem Draco/meshopt/extensões de textura; Y-up, frente −Z, origem no chão/centro do lote | síntese §0.3 [EV]; kkyqr City Kit [EV] |
| Tris/tamanho teto Insurgência | C-Modular ≤2.500 tris (categoria C, síntese §1) — abaixo do teto do kit-fonte | síntese §1 [EV] |
| Tris/tamanho declarados do kit-fonte | ≤1.500 tris e ≤150 KB **por modelo**; 207 modelos; 1 lote = 2×2 unidades | kkyqr City Kit, página do pacote **[EV]** https://kkyqr.itch.io/low-poly-city-kit |
| Escala | Fonte em “unidades de lote” (toy scale, casa ~1,3 un.) — **não são metros**: normalizar ×N até 1 unidade = 1 m e conferir pé-direito 2,7–3,2 m/pavimento | kkyqr City Kit [EV mesma URL]; fator de conversão **[NV]** até a normalização |
| Materiais | 1 PBR por cor (base only, roughness 0,85), sem UV/textura na fonte; converter p/ cor de vértice ou material único por peça no Blender | kkyqr City Kit [EV mesma URL] |
| Interior | nenhum: fachada + lateral direita acabada (padrão isométrico do kit-fonte) | Brazil Buildings Kit [EV] https://kkyqr.itch.io/low-poly-brazil-buildings-kit |
| Tiles de rua 2×2 | 21 peças de rua/ferrovia modulares; calçada topo y≈0,07, meio-fio 0,075 (unidades da fonte) | kkyqr City Kit [EV mesma URL] |
| Kenney Roads (alternativa/complemento) | City Kit (Roads): 90 assets, CC0, atualiz. 2.2 (10/out/2026) | **[EV]** https://kenney.nl/assets/city-kit-roads |
| Kenney Commercial (alternativa torre/agência) | City Kit (Commercial): 50 assets, CC0 | **[EV]** https://kenney.nl/assets/city-kit-commercial |
| Tris por arquivo Kenney | não declarados na página — auditar pós-download (`catalogo`/importação) | **[NV]** |

## 5. Caminho de produção

1. Baixar subconjunto (nunca o zip inteiro) do **Low Poly City Kit (kkyqr, CC0)**: residencial 27, comercial 13, serviços públicos 14 (delegacia, prefeitura), ruas 21, mobiliário urbano 21, praça — categorias enumeradas na página **[EV]** https://kkyqr.itch.io/low-poly-city-kit (zip completo 7,3 MB **[EV mesma URL]**).
2. Complemento opcional Kenney City (Roads) CC0 **[EV]** https://kenney.nl/assets/city-kit-roads e City (Commercial) **[EV]** https://kenney.nl/assets/city-kit-commercial para tiles que faltem — tris **[NV]** por modelo.
3. Brazil Buildings Kit (45 modelos BR, ≤1.500 tris, <100 KB **[EV]** https://kkyqr.itch.io/low-poly-brazil-buildings-kit): **download atualmente indisponível na página** (“This asset pack is currently unavailable” **[EV mesma URL]**, 12/12/2026) → uso **[NV]** até voltar; não bloquear 087 por ele.
4. Normalizar no Blender: escala p/ metros, Y-up, origem no centro do lote no chão, aplicar transforms, materiais por cor, colisão simples separada; exportar GLB sem extensões proibidas (síntese §0.3/§11.2).
5. Greybox provisório já existe (procedural no cliente); final = GLBs acima sob manifesto (§6).

## 6. Licença e proveniência (ação obrigatória)

- kkyqr City Kit: **CC0 1.0**, comercial liberado, crédito opcional **[EV]** https://kkyqr.itch.io/low-poly-city-kit. Página divulga **“AI Assisted”** (código/gráficos/texto) **[EV mesma URL]** — registrar no manifesto e submeter à decisão editorial do projeto (síntese §13.6) **[NV decisão]**.
- Kenney (Roads/Commercial): CC0; support declara uso comercial liberado e atribuição **não exigida** **[EV]** https://kenney.nl/support e selos CC0 nas páginas **[EV URLs §4]**.
- Ação obrigatória: snapshot datado das duas licenças em `assets/LICENSES/`, linha por arquivo no `manifest.json` (campos síntese §11.1: `id, caminho, tipo, estado, licenca_spdx, fonte_url, autor, data_aquisicao, sha256, bytes, restricoes, tecnico{}, verificacao{}`), hash de origem e hash pós-normalização diferenciados. Nenhum CC BY-SA/NC/ND/QAL entra (síntese §0.4).

## 7. Acessibilidade e localização

- Legibilidade por **forma** (telhado/pavimentos), nunca só por cor de fachada ou de equipe; caminho da patrulha e saídas da praça legíveis em escala 200% e em daltonismo (protan/deutan/tritan) — paleta-troca não pode apagar meio-fio/degrau.
- Material final em pt-BR no HUD; termos do kit glossados na 1ª ocorrência (ex.: *tile* = peça modular de piso; *low poly* = baixo polígono). Placas em fachada são **lisas** (sem texto): texto de jogo vive em UI/cartazes (178–189), nunca embutido na malha.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Cada GLB: ≤2.500 tris (teto C) e ≤150 KB (teto declarado da fonte) — medido por importação, registrado no manifesto.
- [ ] glTF Validator verde; zero extensões Draco/meshopt/basisu/webp (allowlist síntese §11.2).
- [ ] Escala conferida em engine: pé-direito/pavimento e largura de rua compatíveis com avatar 1,55–1,85 m (RI-HUM-01, síntese §2.1).
- [ ] Screenshot da praça em resolução nativa com o marcador de Organizar Célula visível sem depender de cor.
- [ ] Snapshot CC0 arquivado + hash por arquivo; Brazil Buildings só entra quando o download voltar e for re-auditado.

## 9. Riscos, alternativas e pendências [NV]

- Fator de escala fonte→metros **[NV]** e altura real de cada modelo: kit declara medidas em `catalogo.json`/`alvos.json` **[EV]**, mas a conferência é por arquivo pós-download.
- Sem UV/textura na fonte: se a direção exigir textura de apoio (170–177), isso é retrabalho, não está no CC0 entregue.
- Kenney por modelo: conteúdo exato dos zips (Roads 90/Commercial 50) **[NV]** até download.
- Âncora do sim divergente (síntese §0.1): constantes numéricas de patrulha/raio só casam com a arte após reconciliar a árvore.
