# 179 — Cartazes da Corporação: templates e estados

| Campo | Valor |
|---|---|
| ID / arquivo | 179__cartazes-corporacao-templates-estados |
| Asset (pt-BR) | Templates de avisos oficiais da Corporação/Estado em 3 estados |
| Categoria | 2d |
| Onda de criação | bloco 178–189 |
| Prioridade | P0 |
| Depende de (IDs) | 001–002 (direção de arte); fontes OFL bloco 010–024; **178** (kit de desgaste único); 170–177 |
| Bloqueia (IDs) | 180 (placas reutilizam protocolo visual); 185 (close de cartaz) |
| Impacto no jogador | legibilidade de gameplay / identidade — o aviso oficial marca território hostil e regras da ilha |
| Esforço estimado | M — 1 template-mestre × formatos × 3 estados; desgaste herdado do 178 |
| Estado no repo hoje | ausente (nenhum cartaz em arquivo; cliente procedural) |

## 1. Objetivo e papel no jogo

Avisos oficiais da Sede da Corporação Colonial / Palácio do Governo Opressor (GDD §6.1):
protocolos, horários de produção, avisos de acesso restrito e ordens de despejo de área. São o
contraste diegético dos cartazes da Comuna (178): frio/ordenado/serial × quente/manual. Ligações:
estados de ilha Latente→Convertido (síntese §3.6 — placa-obelisco usa o mesmo vocabulário);
GDD §8.3 (Cidade/Industrial: alto-falantes, placas de sincronia, alarme). Sem este asset: os
painéis de propaganda/polícia ficam mudos e a ilha não comunica regra nem dono — fallback
greybox = placa cinza sem texto, aceitável no MVP (§13.2) mas sem leitura de estado.

## 2. Direção (visual/sonora/de conteúdo)

Síntese §8.2: CORP-1 "aviso oficial" (protocolos/caixa-alta); síntese §8: Corporação = frio/
ordenado/serial. Lettering em **Oswald 500/600/700** (display institucional), apoio Archivo.
Grade rígida: cabeçalho com faixa grafite + listra (GDD/síntese §3.6: bandeira Corporação =
grafite+listra), número de protocolo, corpo em caixa-alta curta, rodapé com setor emissor fictício
**genérico** (nunca marca real). Tom burocrático — o humor permitido é o da burocracia/logística
(GDD §5.3), nunca caricatura de grupo real.

**LOCKS:** ids `campo_*` estáveis; grid/caixa-alta; paleta fria grafite+listra; desgaste = mesmo
kit do 178 (não inventar segundo kit).
**EXCLUDES:** texto/logo por IA; marca/insígnia real identificável (síntese §2.3: sem marcas
reais **[NV revisão por asset]**); referência a artista vivo; magia; estereótipo; fascismo
estético como "legal/loiro" — o opressor é sistêmico (GDD §6.1), desenhado como sistema
(protocolo, carimbo, formulário), não como vilão-personagem.

### Prompt-brief completo — rascunho de imagem SEM texto

> **ROLE/PURPOSE:** rascunho de textura de parede/painel institucional de apoio ao aviso CORP-1.
> **SUBJECT:** parede de concreto de cidade industrial com painel metálico vazio e faixa grafite,
> ambiente urbano vazio ao redor.
> **VIEW:** frontal ortográfica do painel, altura de pedestre, leve três-quartos.
> **ART DIRECTION:** low-poly facetado dessaturado, grafite/concreto/ocre frio (GDD §13.3 Cidade/
> Industrial), luz dura de meio-dia, superfícies limpas e seriais.
> **GAME-SCALE READ:** painel legível como "aviso oficial" a 5 m pela faixa e moldura, sem texto.
> **TECHNICAL OUTPUT:** 4:3, fundo/parede completos, sem mockup.
> **LOCKS:** paleta fria, moldura metálica, ausência total de pessoas em foco.
> **EXCLUDE:** **texto, letras, números, logo, insígnia, marca d'água, assinatura**, pessoas em
> destaque, arco luminoso/magia, moldura de apresentação.

Todo o protocolo, número e instrução entram depois, digitados à mão nos campos do SVG.

## 3. Entregáveis (lista fechada)

SVG Inkscape (texto vivo) + PNG 2× + `alt_text`. Estados: **E1 intacta** (oficial, recém-colado) ·
**E2 disputada** (vinco/umidade/rasgo/fita do kit 178) · **E3 sobreposta pela Comuna** (cartaz
COM-1/2 do 178 colado por cima ocupando ≥½ da folha + resto visível do aviso por baixo).

| # | Peça (id) | Formato físico | Export | Campos `campo_*` | Estados |
|---|---|---|---|---|---|
| 1 | CORP-1 aviso oficial | lambe A3/A2 | PNG 1024×1448 | `campo_corp_cabecalho`, `campo_corp_protocolo`, `campo_corp_titulo`, `campo_corp_corpo_1..3`, `campo_corp_setor`, `campo_corp_rodape` | E1, E2, E3 |
| 2 | CORP-2 aviso-carta | A4 (carta interna) | PNG 1024×1448 | `campo_carta_destinatario`, `campo_carta_corpo_1..4`, `campo_carta_assinatura_cargo` (cargo genérico, sem nome de pessoa real) | E1, E2 |
| 3 | CORP-P quadro de horários | lambe A2 horizontal pautado | PNG 1448×1024 | `campo_quadro_turnos_1..3`, `campo_quadro_data` | E1, E2 |

`alt_text` por peça:

- CORP-1 E1: "Aviso oficial da Corporação em papel branco pautado, cabeçalho grafite com número
  de protocolo e título em letras maiúsculas." E2 acrescenta o desgaste; E3: "…parcialmente
  coberto por cartaz da Comuna colado por cima."
- CORP-2: "Carta-aviso interna da Corporação em folha A4, com destinatário-setor e corpo em
  três parágrafos curtos."
- CORP-P: "Quadro de horários da Corporação com três turnos listados e data de vigência."

## 4. Especificações técnicas

Idem 178 §4: SVG-fonte Inkscape, runtime = PNG rasterizado offline (0.20.1 sem loader SVG —
síntese §0.3) [EV local: síntese]; 1024×1448 (A3/A2/A4, razão 1:√2) e 1448×1024 no quadro;
plane fino; textura ≤2048² (GDD §14.1); Oswald estático 500/600/700 vendorizado (síntese §7.1,
variável → instanciar pesos estáticos, [NV] suporte a variável no `FontLoader` — síntese §0.3).

## 5. Caminho de produção

1. Auditoria de glifos Oswald/Archivo pt-BR [NV até executar] (mesma string-teste do 178 §5).
2. Rascunho de parede/painel por IA sem texto (§2) → repintura Krita/normalização.
3. Template CORP-1 no Inkscape reusando camadas de desgaste do 178 (importar o kit, não copiar
   arquivos soltos).
4. Redação dos protocolos por revisor de texto pt-BR sob o tom do GDD §5.3/§5.5 (burocracia,
   nunca caricatura) — **nenhum texto nasce de IA**.
5. Export PNG 2×, manifesto antes do commit, smoke minimizado. Greybox: placa grafite vazia.

## 6. Licença e proveniência (ação obrigatória)

- **Inkscape**: obra pertence ao criador, licença da obra é escolha do autor **[EV]**
  https://inkscape.org/about/license/ · pt-BR https://inkscape.org/pt-br/sobre/licenciamento/ .
- **Krita**: GPLv3 **[EV]** https://invent.kde.org/graphics/krita/-/raw/master/COPYING ; "free
  software" **[EV]** https://www.krita.org/en/features/ .
- **Oswald OFL** **[EV 12/12/2026]** https://raw.githubusercontent.com/google/fonts/main/ofl/oswald/METADATA.pb
  (`license: "OFL"`, pesos 200–700) · **Archivo OFL** **[EV]**
  https://raw.githubusercontent.com/google/fonts/main/ofl/archivo/METADATA.pb . FAQ Google Fonts
  (OFL é a licença mais comum; uso comercial permitido) **[EV]** https://fonts.google.com/faq .
  Bebas Neue OFL verificada **[EV]**
  https://raw.githubusercontent.com/google/fonts/main/ofl/bebasneue/METADATA.pb — **não** usar
  Bebas como voz da Corporação (LOCKS acima: Oswald); fica reserva p/ título (187).
- **WPA/Commons só moodboard**: categoria `PD US WPA`/`PD-Art (PD-USGov-WPA)` **[EV]**
  https://commons.wikimedia.org/wiki/Category:Works_Progress_Administration ; PD federal c/
  ressalva de contratados **[EV]**
  https://commons.wikimedia.org/wiki/Commons:Copyright_rules_by_territory/United_States ·
  https://commons.wikimedia.org/wiki/Template:PD-USGov ; licença por arquivo **[EV]**
  https://commons.wikimedia.org/wiki/Commons:Licensing . Nunca embutir como textura (síntese §8.2).
- Manifesto §11 da síntese + snapshot datado; rejeitar BY-SA/NC/ND no pacote (§0.4).

## 7. Acessibilidade e localização

- `alt_text` por peça (acima) replicado no log/HUD ao focar (≤2 m); aviso nunca é a única fonte
  da regra — a regra mecânica vive no HUD/tutorial (síntese §7.3).
- Caixa-alta do protocolo com contraste ≥4,5:1; corpo Oswald 500 ≥ tamanho mínimo a 200% de
  escala; estado E1/E2/E3 por forma (cobertura), nunca só cor.
- pt-BR auditado; glossário na 1ª ocorrência p/ termo institucional inventado do jogo.

## 8. QA — critérios de aceitação (checáveis)

- [ ] `campo_*` do CORP-1/2/P vivos no SVG; zero texto em path/raster/IA.
- [ ] Nenhuma marca real, insígnia reconhecível ou nome de pessoa real nos 3 templates.
- [ ] Dimensões §4; Oswald estático vendorizado c/ OFL.txt; glifos pt-BR auditados ou [NV] aberto.
- [ ] E3 prova a sobre-colagem com o 178 sem z-fighting (teste in-engine, screenshot referência).
- [ ] `alt_text` + mesma frase no HUD/log em smoke minimizado.

## 9. Riscos, alternativas e pendências [NV]

- Oswald variável → estáticos: instanciar pesos pode falhar a auditoria de glifos **[NV]**.
- Revisão jurídica de "insígnia genérica" vs. marca registrada real: revisão por asset
  **[NV]** (síntese §2.3).
- Se o 178 atrasar, este ID não bloqueia: CORP-1 pode sair com desgaste simplificado próprio
  e o kit é unificado depois (registrar a dívida no manifesto).
