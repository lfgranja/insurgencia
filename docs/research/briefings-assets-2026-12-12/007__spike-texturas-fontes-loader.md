# 007 — Spike: loaders de textura (PNG embutido × KTX2) e de fonte no Bevy 0.20.1

> Base: síntese §§0.3, 7.1, 8.1, 11–13 + GDD §14.1 (textura ≤2048²). Verificação web ao vivo em 12/12/2026, só primárias (docs.rs Bevy 0.20.1, Khronos): **[EV]** com URL; **[NV]** quando o fetch não confirmou.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 007__spike-texturas-fontes-loader |
| Asset (pt-BR) | Spike dos loaders de runtime: textura PNG embutida no GLB × KTX2 externo, e fonte `.ttf/.otf` estática × variável/TTC — travam o formato de entrada dos IDs de fonte (010–024) e textura (170–177) |
| Categoria | fundação |
| Onda de criação | bloco 003–007 |
| Prioridade | P0 |
| Depende de (IDs) | 003 |
| Bloqueia (IDs) | 010–024 (fontes/tokens/UI rasterizada); 170–177 (texturas/decals); integração de textura dos GLBs de 030+ |
| Impacto no jogador | legibilidade: fonte que falha em pt-BR (INSURGÊNCIA, Ç, Ê) e textura com cor errada (normal ≠ sRGB) quebram HUD e superfícies P0 |
| Esforço estimado | M — cubo-teste diff/nor/rough + 2 fontes de teste + matriz; vira L se KTX2 exigir encoder externo sem build reproduzível |
| Estado no repo hoje | parcial: 1 fonte estática (`NotoSans-Regular.ttf` + `OFL.txt`) **[EV local]**; textura em runtime inexistente (sem UV/textura — síntese §0.2) |

## 1. Objetivo e papel no jogo

Fixar, no pin `=0.20.1` **[EV local — `crates/cliente/Cargo.toml:8`]**, duas decisões de formato que condicionam dezenas de briefings:

1. **Textura:** PNG de autoria embutido no GLB (decisão base da síntese §0.3) × KTX2 externo (otimização posterior). O spike mede tamanho/tempo de carga nas duas vias e confirma espaço de cor por canal (diffuse sRGB × normal/roughness linear).
2. **Fonte:** estáticas `.ttf/.otf` completas (síntese §7.1: completar Noto 600/700/800, Oswald, etc.) — confirmar loader, fallback de glifos pt-BR/DE e o que **não** dá para prometer (variável, TTC, subset).

Sem este spike, 010 compraria fonte variável que não carrega e 170 empacotaria normal map com cor trocada.

## 2. Direção (visual/sonora/de conteúdo)

- **LOCKS (textura):** atlas/superfície 512–1024² no embarque, tile 3×3 sem costura visível (síntese §§8.1, 12); teto GDD 2048² **[EV local §14.1]**; normal map em convenção GL (`nor_gl`), roughness linear — provar na bancada, não decorar de cabeça.
- **LOCKS (fonte):** estáticas completas; emoji nunca é fonte (§7.1 síntese — símbolo vira ícone-imagem); texto OFL e copyright junto ao binário.
- **EXCLUDES:** KTX2 via extensão glTF (`KHR_texture_basisu` ❌ — 004 §4); subsetting de fonte sem provar fallback; fonte variável como requisito silencioso.

## 3. Entregáveis (lista fechada)

| # | Artefato | Conteúdo |
|---|---|---|
| 1 | Relatório do spike em `docs/research/` | Matrizes textura/fonte com vereditos e números |
| 2 | Cubo-teste texturizado (fora do pacote) | Concreto CC0 de teste com diff+nor+rough (512² e 1024²) |
| 3 | Mesma textura como KTX2 externo | Arquivo gerado pelo encoder escolhido **[NV encoder]** + tabela bytes×tempo |
| 4 | Fonte de teste pt-BR/DE | String “INSURGÊNCIA · CANALIZAÇÃO · MONOPÓLIO · ÁÀÂÃÉÊÍÓÔÕÚÇ ªº ßẞ –—‘’“”•×↑↓←→” renderizada em 3 tamanhos |
| 5 | Registro de features ligadas | Quais formatos `ImageFormat` respondem no binário de teste (ver §4) |

Nada disto é asset final: evidência para 010–024 e 170–177.

## 4. Especificações técnicas

### Textura

| Tema | Fato | Evidência |
|---|---|---|
| Formatos declarados | `ImageFormat` 0.20.1 lista variantes incl. `Png, Jpeg, Ktx2, Basis, Dds, WebP…`; `from_extension`/`from_mime_type` retornam `None` se a feature do formato estiver desligada | **[EV]** https://docs.rs/bevy_image/0.20.1/bevy_image/enum.ImageFormat.html |
| KTX2 no engine | `bevy_image` expõe `ktx2_buffer_to_image` e afins (conversão KTX2→`Image` conforme suporte do device) | **[EV]** https://docs.rs/bevy_image/0.20.1/bevy_image/ |
| KTX2 **dentro** do glTF | Extensão `KHR_texture_basisu` ❌ na 0.20.1 (formato sim, sintaxe não) | **[EV]** https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/ |
| Encoder BasisU/`toktx` p/ gerar KTX2 | Disponibilidade, nome do binário, licença do encoder | **[NV]** — não confirmado por fetch primário neste ciclo; spike deve registrar fonte/licença antes de adotar |
| Sampler/repeat (wrap) na 0.20.1 | API exata por textura/material | **[NV]** (síntese §13.2) — provar com tile 3×3 na bancada |
| Normal em GL ≠ sRGB | Convenção/base do projeto; canal a canal a confirmar em render | síntese §8.1 (proposta) — **[NV medição]** até a bancada |

### Fonte

| Tema | Fato | Evidência |
|---|---|---|
| Extensões aceitas | `FontLoader::extensions()` = `&["ttf", "otf"]` na 0.20.1 (código-fonte) | **[EV]** https://docs.rs/bevy_text/0.20.1/src/bevy_text/font_loader.rs.html (linhas 38–40) |
| API | `Font` carregada por `FontLoader` como asset; existem tipos de variação (`FontVariations`) para fontes variáveis | **[EV]** https://docs.rs/bevy_text/0.20.1/bevy_text/ |
| Suporte real a variável/TTC | Carregar `.ttf` variável ou collection como asset único | **[NV]** — presença do tipo não prova o loader; spike testa 1 variável e 1 TTC se houver candidato |
| Glifos pt-BR/DE | Cobertura glifo a glifo das famílias candidatas (síntese §7.1) | **[NV por família]** — auditoria item a item é dos IDs 010+; spike fixa o método (string-teste do §3) |
| Identificação lic-generica | `OFL-1.1` (+ variantes RFN) | **[EV]** https://spdx.org/licenses/OFL-1.1.html |
| Fonte atual | `NotoSans-Regular.ttf`, 621572 bytes, SHA-256 em `docs/governance/font-provenance.md`, OFL-1.1 | **[EV local]** |

## 5. Caminho de produção

1. Cubo Blender com 1 material, 3 mapas (diff/nor/rough) 512²; exportar GLB com PNG embutido.
2. Validar no glTF-Validator (exit 0 — 003/004) e carregar na bancada; foto em escala nativa com/sem normal.
3. Gerar o mesmo conjunto em KTX2 externo (**encoder [NV]** — primeiro passo é achar fonte primária do encoder e arquivar licença); comparar bytes e tempo de carga frio.
4. Tile 3×3: fotografar costura; registrar se repeat exigiu código além do GLB.
5. Fontes: carregar Noto atual + 1 candidata display (Oswald) estática; renderizar string-teste; testar variável/TTC só como sonda descartável.
6. Relatório com matriz final: formato aprovado por uso (embutido, externo, proibido) + features Cargo necessárias. Greybox = cubo/fonte de teste; finais são 010–024/170–177.

## 6. Licença e proveniência (ação obrigatória)

- Textura de bancada: CC0 verificada na página do detentor no dia do uso, com snapshot (003 §6); nunca preview de agregador.
- Encoder KTX2/BasisU, se adotado, é ferramenta: registrar licença na página do detentor (ex.: esquema Apache-2.0 citado na síntese §0.3 só vale com **[EV] da fonte primária** — **[NV]** neste ciclo).
- Fontes candidatas: OFL-1.1 com texto junto e conferência de *Reserved Font Name* (identificador certo **[EV]** SPDX); RFN/subset do Noto = pendência explícita (síntese §13.5) **[NV]**.
- Dependência Cargo nova (se qualquer): versão exata + licença na ficha do 003; sem preço inventado, sem “grátis” de memória.

## 7. Acessibilidade e localização

- Glifos faltantes são bug de legibilidade: string-teste pt-BR/DE (§3) é critério de aceite, com `INSURGÊNCIA`, `Ç`, `Ê`, travessão e setas.
- Ordem de fallback entre famílias iguais documentada no relatório (quem substitui quem) — nunca tofu (caixa vazia) silencioso na HUD.
- Textura: informação nunca só em cor dentro do mapa (daltonismo): desgaste/placa lêem-se por forma/contorno (síntese §3.6).

## 8. QA — critérios de aceitação (checáveis)

- [ ] GLB com PNG diff/nor/rough carrega no pin `=0.20.1`; normal gira na direção certa em foto comparativa (antes/depois).
- [ ] Tile 3×3 sem costura visível na foto; modo de repetição usado registrado.
- [ ] Tabela PNG×KTX2: bytes, tempo de carga frio (mediana de 5), veredito por tamanho (512/1024/2048 — teto 2048² **[EV local]**).
- [ ] Se KTX2 reprovado: motivo escrito (encoder/licença/build) — silêncio não vale como reprovação.
- [ ] String-teste renderiza completa em 3 tamanhos sem troca de fonte invisível; variável/TTC marcados pass/não-testado **[NV]** honestamente.
- [ ] Features Cargo do binário de teste listadas (qual `ImageFormat` responde) **[EV método §4]**.
- [ ] Nenhum arquivo de teste em `assets/` do pacote.

## 9. Riscos, alternativas e pendências [NV]

| Risco/pendência | Fallback |
|---|---|
| Encoder KTX2 sem build reproduzível/licença clara **[NV]** | PNG embutido no GLB (decisão base §0.3); KTX2 vira otimização futura com ficha própria |
| Sampler/repeat exige código por material **[NV]** | Helper único no cliente documentado pelo spike; texturas 170+ nascem com o parâmetro preenchido |
| Fonte variável não carrega **[NV]** | Estáticas completas por peso (síntese §7.1) — custo de bytes entra no orçamento 003 |
| Subset quebra glifo raro (ª º ß →) | Não subsetar (§7.1 síntese) até auditoria glifo a glifo dos 010+ |
| Normal/rough com espaço de cor trocado só aparece em cena final | Aceite exige foto comparativa na bancada; 170+ repete o teste por família de superfície |
