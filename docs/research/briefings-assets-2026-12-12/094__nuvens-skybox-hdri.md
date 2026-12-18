# 094 — Céu: nuvens low-poly ×3, skybox pré-filtrado de HDRI ≤1024² derivado (Poly Haven CC0)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 094__nuvens-skybox-hdri |
| Asset (pt-BR) | Nuvens low-poly facetadas (×3) e céu/skybox derivado de HDRI fotográfico CC0 rebaixado p/ ≤1024² |
| Categoria | ambiente |
| Onda de criação | bloco 080–095 (ambiente) |
| Prioridade | P1 (nuvens) / P2 (skybox HDRI) — fallback Atmosphere em código é P0 transversal |
| Depende de (IDs) | 001 (direção de arte); spike Bevy céu/ambiente (003–007, API **[NV]**) |
| Bloqueia (IDs) | 095 (dressing aéreo fino); key art/concepts derivados (178–189 usam o céu como referência) |
| Impacto no jogador | identidade + imersão (céu legível sem custo de pacote) |
| Esforço estimado | S — nuvens originais simples + pipeline de rebaixamento documentado de 1 HDRI |
| Estado no repo hoje | ausente (céu/luz procedurais do cliente Bevy; sem mesh de nuvem nem skybox em arquivo — síntese §0.2 [EV local]) |

## 1. Objetivo e papel no jogo

Céu visível sobre todo o arquipélago: nuvens facetadas dão escala e movimento lento sobre as ilhas; o skybox derivado dá gradiente/luz ambiente coerente sem custo de download em runtime. **Não é portador de mecânica** (nenhum comando do sim depende disto) — por isso P1/P2: o fallback P0 é o céu procedural da Bevy (`Atmosphere` + fog, zero MB — síntese §1.1). Sem este asset cai-se nesse fallback, que é aceitável no slice e é o plano B permanente.

## 2. Direção (visual/sonora/de conteúdo)

Nuvens = volumes facetados brancos/mate (agrupamentos de prismas arredondados low-poly), sombreados por cor de vértice/material, sem textura fotográfica. Skybox derivado = céu puro (*pure sky*, sem chão/paisagem na imagem) em tom dessaturado p/ casar com a paleta `[HIPÓTESE]` do low-poly (síntese §8: textura só de apoio, dessaturada). Três climas de nuvem (raro-alto, comum, denso-baixo) e no máximo 3 céus derivados (manhã limpa, nublado, entardecer) — o resto é `Atmosphere`/fog em código.

- **LOCKS:** malha de nuvem facetada sempre (nada de billboard fotográfico); skybox entregue ≤1024² por face/equiretangular conforme o spike; nenhum elemento de paisagem/marca na imagem de céu.
- **EXCLUDES:** HDRI com horizonte habitado/edifícios (a imagem de fundo não pode parecer uma ilha do jogo), texto/logotipo, estrela/brilho fantástico, download do EXR original dentro do pacote (70,72 MB a 4K — ver §4).

## 3. Entregáveis (lista fechada)

1. `nuvem_lowpoly_rara_alta.glb`; 2. `nuvem_lowpoly_comum.glb`; 3. `nuvem_lowpoly_densa_baixa.glb` — 3 nuvens facetadas (origem no centro do volume, Y-up).
2. `ceu_manha_limpa_1024.exr` **ou** `.hdr` (formato final conforme spike §5 — um dos dois, não os dois) — skybox derivado ≤1024².
3. `ceu_nublado_1024.exr/.hdr` — idem.
4. `ceu_entardecer_1024.exr/.hdr` — idem.
5. `LEIA-ME-ceu-derivacao.md` **fora do pacote de jogo** (`tools/originals/`, padrão síntese §11.1): URL-fonte, autor, data, resolução original, comando de rebaixamento e hash — a derivação é o ativo auditável, o EXR é gerado dele.

## 4. Especificações técnicas

| Item | Spec | Fonte |
|---|---|---|
| Nuvens | GLB facetado ≤800 tris (A-Veg análogo, síntese §1); material mate, cor por vértice ou material único por tom | projeto/direção §2 |
| Skybox fonte | Poly Haven HDRIs categoria **Pure Skies**: “sky-only HDRIs with the ground removed” (sem lugar, só céu/tempo) | **[EV]** https://polyhaven.com/hdris |
| Licença da fonte | **todos os assets CC0**: uso comercial, sem crédito exigido, redistribuição liberada | **[EV]** https://polyhaven.com/license |
| Exemplo medido (não entregar) | *Citrus Orchard Road (Pure Sky)*: opções 1K–20K; **4K EXR = 70,72 MB** — comprova que o original nunca embarca; rebaixar p/ ≤1024² é obrigatório | **[EV]** https://polyhaven.com/a/citrus_orchard_road_puresky |
| Teto Insurgência | textura ≤2048² (GDD §14.1 via síntese §0.3) e skybox de síntese §1.1 “≤1024²”; pacote total ≤25 MB (síntese §11.3) | síntese §0.3/§1.1/§11.3 [EV] |
| API p/ metadados | `https://api.polyhaven.com/assets?type=hdris` (50+ gravações/JSON — link declarado na página) | **[EV]** https://polyhaven.com/hdris |
| Formato/carregamento na Bevy 0.20.1 | equirect/HDR como environment do pin **[NV]** — spike 003–007 decide EXR/HDR/2.0 LDR pré-filtrado; não assumir loader | síntese §13.2 **[NV]** |
| Alternativa zero-MB | `Atmosphere`+`DistanceFog`/`VolumetricFog` Bevy 0.20 (código) | síntese §1.1 [EV síntese] |

## 5. Caminho de produção

1. Escolher por API/metadados na categoria Pure Skies **[EV §4]** 3 HDRIs (manhã limpa / nublado / entardecer), registrando id, autor (campo *Authors* da página, ex. fotografia/processamento **[EV asset-exemplo]**), licença CC0 e URL.
2. **Spike Bevy (003–007):** confirmar como a 0.20.1 pinada carrega skybox/environment equirectangular **[NV]**; só então travar extensão/resolução do derivado.
3. Rebaixar no Blender/ImageMagick (ferramenta local, sem embarcar): para ≤1024², dessaturar levemente p/ paleta §13.3 `[HIPÓTESE]` (síntese §8), gerar o derivado, guardar comando+hash no LEIA-ME fora do pacote. O EXR/HDR original (dezenas de MB) **fica fora do repo/pacote** (masters fora, síntese §5/§11.1 análogo).
4. Nuvens: modelar facetadas no Blender (prismas fundidos, cor por vértice), 3 densidades; testar em cena a distância de câmera do jogo.
5. Fallback permanente: se o spike de skybox falhar, entregar **só as nuvens** + `Atmosphere` em código (o P0 já existente), marcando skybox HDRI como adiado.

## 6. Licença e proveniência (ação obrigatória)

- HDRI derivado: **CC0** Poly Haven — uso/modificação/redistribuição livres, crédito não exigido mas autores registrados no LEIA-ME/manifesto por cortesia e rastreabilidade **[EV §4]**.
- Nuvens: originais do projeto (Blender).
- Snapshot datado da licença Poly Haven + linha por arquivo no `manifest.json` (síntese §11.1) com `fonte_url` do asset exato, `data_aquisicao`, hash do **derivado** e referência ao original (nunca o original no pacote; orçamento §11.3 conta só o derivado ≤1024²).
- Atenção ToS do site (não da licença do asset): scraping proibido nos termos **[EV mesma URL da licença]** — aquisição é download manual/API pública declarada, sem raspagem.

## 7. Acessibilidade e localização

- Céu não carrega informação de gameplay sozinho: conversão/gás/estado de ilha nunca dependem de “cor do céu” (daltonismo/contraste preservados).
- Nuvens densas não podem virar névoa de gameplay: névoa de ilha Latente é sistema próprio (props, síntese §3.6) — nuvem visual não substitui sinal.
- Reduzir movimento: migração lenta das nuvens é animação ambiental — deve respeitar a preferência de reduzir movimento do cliente (vídeo/motion síntese §9, mesma política).
- Sem texto na imagem; nomes pt-BR nos arquivos; glossar *skybox* (imagem de fundo do céu) e *HDRI* (imagem de alto alcance dinâmico) na 1ª ocorrência do material final.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Cada céu derivado ≤1024² (medido no arquivo) e dessaturação conferida lado a lado com as nuvens facetadas.
- [ ] Nuvens ≤800 tris cada; legíveis como “nuvem” a 100+ m sem virar ruído (screenshot em resolução nativa).
- [ ] Soma do pacote: 3 céus ≤1024² + 3 nuvens dentro da margem de mapas/texturas (síntese §11.3) — bytes no manifesto.
- [ ] Nenhum EXR/HDR original (>10 MB) dentro de `assets/` — conferência por `find`/manifesto.
- [ ] Spike registado: formato do skybox abre na Bevy 0.20.1 pinada **ou** briefing rebaixado p/ “só nuvens + Atmosphere”.

## 9. Riscos, alternativas e pendências [NV]

- Loader de environment/HDRI na 0.20.1 **[NV]** (síntese §13.2): maior risco — pode forçar LDR pré-filtrado ou abandonar o HDRI pelo `Atmosphere`.
- Escolha dos 3 assets exatos **[NV]** até auditar metadados/API (id/autor/resolução) — o exemplo citado é só medição de tamanho, não seleção aprovada.
- Pure Sky ainda pode trazer horizonte/elementos residuais — curadoria visual por asset antes de derivar.
- Poly Pizza p/ nuvens por modelo (síntese §1.1) é caminho alternativo **[NV por modelo]**; o plano aqui é nuvem original facetada, dispensa agregador.
