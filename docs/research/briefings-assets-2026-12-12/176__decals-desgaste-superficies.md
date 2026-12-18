# 176 — Decals de desgaste de superfícies (produção própria, Krita)

> Briefing executável. Termos glossados na 1ª ocorrência: **decal** (adesivo gráfico: imagem com transparência colada sobre uma superfície), **alpha** (canal de transparência), **padding** (margem vazia de proteção na borda da imagem), **tile** (repetição), **seam** (emenda).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 176__decals-desgaste-superficies |
| Asset (pt-BR) | 8 decals de desgaste com alpha p/ superfícies (arranhão, ferrugem escorrida, umidade, rachadura, tinta, fuligem, respingo, marca de fricção) |
| Categoria | ambiente |
| Onda de criação | bloco 170–177 (texturas e decals) |
| Prioridade | P1 (§8.1 da síntese: “decals de desgaste (6–8 alpha)”) |
| Depende de (IDs) | 170/171 (superfícies que recebem o decal); spike de textura/blend Bevy 0.20.1 (bloco 003–007; ID específico [NV]) |
| Bloqueia (IDs) | ambiente 080–095 (dressing); props 040–051/100–110 (envelhecimento visual) |
| Impacto no jogador | imersão + legibilidade (desgaste lê “velho”, nunca “interativo” — §1) |
| Esforço estimado | M — 8 peças originais em Krita, mas cada uma é uma mancha simples; semenda nem mapas derivados |
| Estado no repo hoje | ausente — nenhum decal embarcado; superfícies chapadas procedurais (`crates/cliente/src/main.rs:6`) |

## 1. Objetivo e papel no jogo

Envelhecimento visual das superfícies dos conjuntos 170–175 e dos props: ferrugem escorrendo da chapa (171), umidade na base da parede de concreto (170), arranhão em tábua de barricada (172). É **dressing**, não interface: o jogador lê “esta superfície viveu”, sem que o decal vire botão, pista ou objetivo.

Se um decal for confundido com sinal de gameplay (ex.: rachadura parecida com “quebrável”), ele **sai** — legibilidade manda.

Ausente: superfícies novas demais p/ o mundo materialista; fallback = material limpo (aceitável).

## 2. Direção (visual/sonora/de conteúdo)

- **Paleta [HIPÓTESE]:** herda a da superfície hospedeira (GDD §13.3 por rota), sempre dessaturada — o decal escurece/desbota, não adiciona cor nova de rota.
- **LOCKS:** cada decal é **uma** mancha de desgaste, legível a 0,6–1,2 m; alpha real nas bordas (nada de “caixa” visível); sem texto, símbolo, bandeira, logo ou marca real desenhado; sem rosto/figura.
- **EXCLUDES:** texto em IA (produção manual em Krita, §5 — nenhuma geração), marca real, referência a artista vivo, fantasia (fuligem roxa mágica, rachadura com brilho), “sujeira de pobreza” como espetáculo (GDD §13.5): desgaste é condição material de uso, não decoração de miséria.

## 3. Entregáveis (lista fechada)

Oito PNGs RGBA, todos **512×512²**, arte com **padding ≥32 px de alpha 0 em todas as bordas** (§4):

1. `decals/arranhao-fino.png` — arranhões paralelos (metal/madeira).
2. `decals/ferrugem-escorrida.png` — escorrido vertical de ferrugem (chapa 171).
3. `decals/mancha-umidade.png` — mancha de umidade de base de parede (concreto 170).
4. `decals/rachadura-superficial.png` — rachadura fina em teia curta (concreto/pedra).
5. `decals/tinta-descascada.png` — tinta descascando em placas (chapa/madeira pintada).
6. `decals/fuligem.png` — fuligem suave de topo de máquina (171/props).
7. `decals/respingo-lama.png` — respingos irregulares (Delta 174/tábuas 172).
8. `decals/marca-friccao.png` — marca de fricção/raspa larga e clara (metal/pedra).

Cada decal: 1 tamanho físico de referência declarado no manifesto (§4) — rotação/escala de uso são do material de cena, não arquivos novos. Masters `.kra` fora do pacote (§5). **Nenhum** mapa de normais/rugosidade p/ decals no MVP (síntese §8.1: decal = alpha; ver §9).

## 4. Especificações técnicas

- **Produção própria (sem fonte CC0):** a síntese registra decal ambientCG como **[NV item]** (§8.1) — **não** buscar decal de terceiro neste bloco; os 8 são autoria própria (§5/§6).
- **Formato:** PNG RGBA 512×512², sRGB, **sem ICC** no embarque (síntese §11.2); alpha verdadeiro (0 fora da mancha; 0<alpha<255 no miolo é permitido, mas a **borda externa dos 32 px de padding é alpha 0 puro**).
- **Padding anti-vazamento:** ≥32 px (≈6,25% da largura) de transparência total em volta da arte — evita sangramento de borda e linha de corte ao rotacionar/escalar (Raster QA da skill create-game-assets: “`--require-alpha` falha RGBA todo-opaco” — aqui o inverso também falha: arte tocando a borda).
- **Tamanhos físicos de referência (plano fino, §5):** arranhão 0,8 m; ferrugem escorrida 1,0 m (altura); umidade 1,2 m; rachadura 0,6 m; tinta 0,8 m; fuligem 1,0 m; respingo 1,2 m; fricção 0,8 m. Fora dessa faixa, escalar estica a mancha — registrar no manifesto se o cenário exigir.
- **Bevy 0.20.1** [EV: `https://docs.rs/bevy_pbr/0.20.1/bevy_pbr/struct.StandardMaterial.html`]: a textura vai em `base_color_texture` (cor final = `base_color × textura`) [EV]; transparência via campo `alpha_mode` do mesmo `StandardMaterial` [EV campo presente] com o modo de mistura por alpha — o nome exato do enum/variante e o `depth_bias` (campo existente [EV]) p/ afastar o plano da superfície são **[NV]** até o spike (a síntese §8.1 manda plane fino, não `ForwardDecal` no MVP — esse é o caminho). Sem `normal_map_texture` nos decals do MVP.
- **Dessaturação p/ paleta [HIPÓTESE]:** pintar já dessaturado (§2); nenhum decal chama atenção por saturação sobre a superfície hospedeira.

## 5. Caminho de produção

1. Krita (ferramenta e versão no manifesto): canvas 512×512² RGBA sRGB; pintar cada mancha só na camada de arte, mantendo os 32 px de padding (§4). Pincéis: padrão do Krita ou pincéis próprios — se entrar pacote de pincéis de terceiros, registrar fonte/licença de **cada** pincel usado ou trocar por padrão **[NV — bundles de pincéis não verificados neste bloco]**.
2. Conferir o alpha (canal separado): nada fora do padding; bordas suaves o bastante p/ não serrilhar em escala nativa.
3. Exportar PNG RGBA (master `.kra` fora do pacote, ex.: `tools/originals/decals/`).
4. Raster-QA (§8: `--require-alpha`, padding medido, contact-sheet sobre xadrez — receita da skill create-game-assets).
5. Teste no cliente (§8) sobre cubo + superfície hospedeira real. Greybox: sem decal.

## 6. Licença e proveniência (ação obrigatória)

- **Licença:** autoria própria do projeto (original, §5) — registrar `licenca_spdx` conforme a política do repositório **[NV até a política de assets do repo ser apontada no manifesto]**; autor e data por arquivo.
- **Manifesto** (§11.1 da síntese) por decal: `id, caminho, tipo=decal, estado, licenca_spdx, fonte_url: n/a (produção própria em Krita), autor, data_aquisicao (data de produção), sha256, bytes, restricoes, tecnico{textura_max:512, alpha:true, padding_px:32, tile_m: referência §4}, verificacao{raster-QA, em-engine, aprovado_por}` + ferramenta/versão do Krita e dos pincéis.
- Nenhum snapshot de licença de terceiro (nada de terceiro embarca); se algum pincel de terceiro for usado, o snapshot dele entra em `LICENSES/` **antes** do commit (síntese §11.2) — ou o pincel sai.
- **Pendências [NV]:** política SPDX de assets próprios do repo; licença de pincéis extras (evitar).

## 7. Acessibilidade e localização

- Decal nunca é o único sinal de nada (nem de rota, nem de interativo — §1); daltonismo não é afetado (manchas dessaturadas, forma legível).
- Contraste: mancha clara (fricção) não pode apagar a leitura de jogador/prop por cima — conferir no screenshot (§8), ≥3:1 p/ elementos gráficos (síntese §7.3).
- Escala 200% de UI não se aplica; pt-BR nos nomes; glossário na 1ª ocorrência (cabeçalho).

## 8. QA — critérios de aceitação (checáveis)

- [ ] 8 PNGs RGBA 512×512² do §3, sem ICC; bytes no manifesto.
- [ ] Raster-QA `--expect-size 512x512 --require-alpha`: alpha real presente **e** padding ≥32 px de alpha 0 medido nas 4 bordas (rejeitar arte tocando a borda); contact-sheet sobre fundo xadrez conferida.
- [ ] **Teste no cliente minimizado** (`cargo run -p insurgencia-cliente -- --minimizado`): cada decal sobre a superfície hospedeira (170/171/172/174 conforme §3) em plano fino — sem caixa visível, sem z-fighting cintilante ao mover a câmera, sem confundir com prompt de gameplay.
- [ ] Nenhum texto/símbolo/marca em nenhuma peça (revisão visual registrada).
- [ ] Manifesto (§6) completo antes do commit; masters `.kra` fora do pacote referenciados.

## 9. Riscos, alternativas e pendências [NV]

- **Risco:** caixa/flicke visível por `depth_bias`/modo de blend errados → **[NV]** do spike (003–007); mitigação provisória: afastar o plano 1–2 cm da superfície (valor de cena, registrar).
- **Risco:** decal ler como “objeto interativo” → critério de saída do §1 (remover/ redesenhar a peça, nunca “explicar” no HUD).
- **Pendência [NV]:** `ambientCG decal` da síntese §8.1 — explicitamente **fora** deste bloco; se um dia entrar, exige verificação de item+licença própria.
- Fallback: nenhum decal (superfície limpa) — nunca importar decal sem proveniência registrada.
