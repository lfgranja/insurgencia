# 083 — Céu, neblina e luz procedurais

> Briefing de asset — Insurgência, 2026-12-12. Base: síntese §1.1 (transversal), GDD §§8, 9.1, 13;
> cliente atual (luz ambiente + sol, sem céu/neblina). **[EV]** com URL; **[NV]** não verificado.

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 083__ceu-neblina-luz-procedural |
| Asset (pt-BR) | Céu procedural (`Atmosphere`), neblina de distância/volume (`DistanceFog`/`VolumetricFog`) e luz (sol + ambiente), presets por ilha/estado |
| Categoria | ambiente |
| Onda de criação | bloco 080–095 |
| Prioridade | P0 |
| Depende de | 001 (direção de arte), 003 (spikes Bevy 0.20.1) |
| Bloqueia | 084–086, 095 (leitura final de todos os assets depende destes presets); 087–094 |
| Impacto no jogador | legibilidade + imersão: neblina da Montanha/latente comunica estado e distância; luz separa platô de talude |
| Esforço estimado | S–M — tudo em código com componentes prontos da Bevy; esforço é tunar presets por ilha e validar legibilidade |
| Estado no repo hoje | parcial — `AmbientLight` azulada (brightness 55) + `DirectionalLight` quente (9500 lux, sombras) em `configurar` (`main.rs`); sem céu, sem neblina, cor de fundo padrão |

## 1. Objetivo e papel no jogo

Três papéis: (a) **céu** — o fundo das ilhas flutuantes; (b) **neblina** — a Montanha tem “minério, isolamento, neblina” como temática (GDD §8.2) e a ilha Latente é sinalizada por névoa (GDD §9.1: feedback visível “névoa, PNJs neutros”); (c) **luz** — sol com sombras e ambiente que mantêm o flat-shaded legível (GDD §13.2: sem ruído visual).

A neblina aqui é **apresentação do cliente**: ela sugere estado (Latente) e distância, mas quem decide o estado é a simulação; o cliente só traduz. Se ausente, vale o par luz atual sobre fundo padrão — funcional, mas sem Montanha-neblina nem leitura de ilha Latente.

## 2. Direção

- **Céu (LOCK):** procedural da Bevy (`Atmosphere`), sem foto de HDRI no MVP; horizonte claro, sem pôr-do-sol épico (tom sóbrio, GDD §5.3/§13.1). Nuvens low-poly (ver entregáveis) são forma, não fotografia.
- **Neblina (LOCK):** Montanha = neblina de distância visível sobre o platô/vale; ilha Latente = véu baixo local que se dissipa na conversão (a síntese §3.6 coloca o anel de névoa Latente como P1, reusando parâmetros de gás VFX dos briefings 055–066 — aqui ficam só os presets de câmera).
- **Luz (LOCK):** um sol quente com sombras + ambiente frio suave, como já está no cliente; grupo ≥2 em cena de tomada sem “herói” isolado por luz (GDD §13.5) — luz nunca cria aura de personagem.
- **EXCLUDES:** sem céu fantástico/roxo, sem “god rays” como efeito de poder (neblina volumétrica é clima, não magia — Pilar II), sem flare decorativo sobre objetivos.

## 3. Entregáveis (lista fechada)

1. `ceu/preset_floresta` — céu claro de manhã + neblina de distância leve (parâmetros `DistanceFog`).
2. `ceu/preset_montanha` — céu mais fechado + neblina densa (visibilidade curta) para a ilha da Montanha (GDD §8.2).
3. `ceu/preset_vale` — céu aberto com vento visual só por nuvens (sem partícula de vento neste asset).
4. `ceu/preset_latente` — véu de neblina para ilha não alcançada (estado Latente, GDD §9.1), aplicado por ilha/módulo de cena, não pela câmera global — mecanismo exato **[NV]** até spike.
5. `ceu/sol_e_ambiente` — par de luz reaproveitando os valores atuais do cliente, com cascatas de sombra dimensionadas à escala final do mapa (a escala em km dos exemplos oficiais não se aplica **[EV]** exemplo `atmospheric_fog` alerta que os defaults são grandes demais para unidades pequenas).
6. `ceu/nuvem_baixa.glb`, `ceu/nuvem_media.glb`, `ceu/nuvem_alta.glb` — 3 nuvens low-poly facetadas (arquétipo A, ≤800 tris; orçadas P1 na síntese §1.1) **[NV]** fonte por modelo (ver §5).
7. `ceu/skybox_hdri_1024` — **opcional P2**: imagem de ambiente pré-filtrada ≤1024² derivados de HDRI CC0; o asset HDRI específico é **[NV]** (nenhum selecionado nesta pesquisa).

## 4. Especificações técnicas

- **Arquétipos:** céu/neblina/luz = código (0 MB de pacote); nuvens = `A` (A-Veg ≤800 tris por analogia de teto da síntese); HDRI opcional ≤1024² (síntese §1.1).
- **`Atmosphere` (Bevy 0.20):** o exemplo oficial `atmosphere.rs` da 0.20.1 usa `ScatteringMedium::earth`, `AtmosphereSettings` (lookup texture/raymarched), `Exposure`, `Tonemapping` e `VolumetricFog` na câmera **[EV]** https://docs.rs/crate/bevy/0.20.1/source/examples/3d/atmosphere.rs . Presets Terra são ponto de partida; valores finais por ilha são tuning **[NV]**.
- **`DistanceFog`:** componente de câmera com `color`, `directional_light_color/exponent` e `falloff` (`Linear`/`Exponential`/`ExponentialSquared`/`Atmospheric`) **[EV]** https://docs.rs/crate/bevy/0.20.1/source/examples/3d/fog.rs e https://docs.rs/crate/bevy/0.20.1/source/examples/3d/atmospheric_fog.rs (este usa `FogFalloff::from_visibility_colors(15.0, …)` ⇒ distância de visibilidade em unidades de mundo).
- **`VolumetricFog`:** existe na 0.20.1 com exemplo próprio **[EV]** https://docs.rs/crate/bevy/0.20.1/source/examples/3d/volumetric_fog.rs — custo/performance na cena do Insurgência = **[NV]** até spike; não prometer volumétrico no P0.
- **Escala [NV]:** visibilidade da neblina é em unidades de mundo do cliente, que hoje não são metros da simulação (ver 080) — nenhum valor numérico de preset é canonizado aqui.
- **Sombras:** `shadow_maps_enabled` já ligado no cliente **[EV local]**; tamanho de mapa de sombras/cascatas finais = **[NV]** tuning (exemplo oficial usa `CascadeShadowConfigBuilder` com bounds pequenos justamente por escala **[EV]** atmospheric_fog, URL acima).

## 5. Caminho de produção

1. P0: presets em código sobre `Atmosphere` + `DistanceFog` (zero asset binário), reaproveitando sol/ambiente atuais.
2. Nuvens: **originais facetadas** (esferas/cones achatados fundidos, flat) OU **Poly Pizza por modelo** — licença por modelo na página do download **[EV]** https://poly.pizza/m/QN3Ru02ayU (exemplo “Public Domain (CC0)”) e termos https://poly.pizza/docs/tos **[EV]**; sem badge CC0/CC-BY na página = fora; sem scraping **[EV]** termos. Tris/tamanho do modelo escolhido = **[NV auditoria]** pós-download.
3. HDRI (P2, opcional): mesmo cuidado — fonte CC0 com snapshot; até lá, `Atmosphere` procedural cobre o céu.
4. Referência de linguagem: exemplos oficiais são EN; a pesquisa também cobriu PT-BR/ES via páginas de pacotes com seções nesses idiomas (ex.: Scitizia “English · Português · Español”) **[EV]** https://kkyqr.itch.io/scitizia-nature-64 — nenhum efeito de neblina foi copiado de blog.

## 6. Licença e proveniência

- Céu/neblina/luz em código: obra original do repo (componentes da engine sob sua licença própria, não embarcada como asset).
- Nuvens de terceiros: snapshot datado da página do modelo + licença do download no manifesto; CC-BY exige crédito preservado; CC BY-SA/NC/ND = fora do pacote (síntese §0.4). Modelo específico = **[NV]**.
- HDRI derivado: **[NV]** até selecionar fonte com licença arquivada; não usar preview de agregador.

## 7. Acessibilidade e localização

- **Teto de neblina (LOCK):** a densidade máxima (Montanha/Latente) não pode apagar alvos de gameplay (PNJ, ponto de coleta, entrada de ponte) a ponto de sumirem na distância normal de câmera — validar por captura nos presets aprovados.
- Daltonismo: neblina comunica por **valor/contraste** (véu claro lavando o fundo), não por matiz; presets não podem depender de “azul × verde” para distinguir Latente de Ativo.
- Sem texto neste asset; estado da ilha continua redundante em HUD/marcador (forma+rótulo).
- Reduzir efeitos: opção de desligar neblina volumétrica/atmosfera densa é **[NV]** de UI (briefings 207–218) — este asset deve entregar presets que admitam um modo “neblina mínima”.

## 8. QA — critérios de aceitação

- [ ] Os 3 presets Superior + Latente produzem capturas distinguíveis por intensidade de véu (não só por cor), sem apagar o platô da ilha em foco.
- [ ] Sol com sombras legível sobre platô e talude; nenhuma sombra “vazando” por cascata mal dimensionada na escala final **[NV]** até a escala do 080 fechar.
- [ ] Nuvens dentro do teto A (≤800 tris) se forem GLB; zero bytes de pacote nos presets de código.
- [ ] Performance: preset Montanha (mais denso) sem queda abaixo do alvo do GDD §14.1 em hardware de referência **[NV]** medição — spike decide volumétrico × distância.
- [ ] Manifesto: linhas só para nuvens/HDRI se existirem; presets de código registrados como `estado: final` sem binário.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** divergência docs “latest” × pin `=0.20.1` para `Atmosphere`/`VolumetricFog` (síntese §13.2) — conferir assinatura de API no pin antes de escrever o preset.
- **[NV]** neblina **por ilha** (Latente) com componente de câmera global: exige volume local (`FogVolume`) ou truque de material — spike decide; *fallback* P0 é neblina global por preset de câmera da ilha ativa.
- **[NV]** HDRI ≤1024² fonte específica e custo de pré-filtro; alternativa permanente: só `Atmosphere` procedural (recomendada para o MVP).
- Risco de tom: neblina volumétrica bonita demais vira “efeito fantástico” — o review de direção (001) é o gate.
