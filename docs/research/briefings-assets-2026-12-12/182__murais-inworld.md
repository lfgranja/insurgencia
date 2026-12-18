# 182 — Murais in-world (×3)

| Campo | Valor |
|---|---|
| ID / arquivo | 182__murais-inworld |
| Asset (pt-BR) | Murais pintados em parede, 1 por rota (trabalho coletivo, sem líder) |
| Categoria | 2d |
| Onda de criação | bloco 178–189 |
| Prioridade | P1 |
| Depende de (IDs) | 001–002 (direção); **178/179** (idioma gráfico de parede); 170–177 (suporte/parede) |
| Bloqueia (IDs) | 184 (concepts referenciam os murais); 185 (closes) |
| Impacto no jogador | imersão / identidade — a parede conta o tema da rota sem cutscene |
| Esforço estimado | L — 3 murais encomendados (muralista pt-BR) + integração de parede |
| Estado no repo hoje | ausente |

## 1. Objetivo e papel no jogo

Três murais de parede (1/rota) como narrativa ambiental — "contada pelo estado das ilhas e pelos
objetos presentes, não por cutscenes" (GDD §5.4 [SUPOSIÇÃO]). Tema: trabalho coletivo concreto
da rota — Superior: restaurar o aqueduto (Floresta); Central: ocupar/sabotar-negociar na fábrica
(Greve); Inferior: rede de rotas do Delta (coleta+troca+ponte). Ligações: desafios de cada rota
(GDD §8.2–8.4); paletas §13.3. Sem mural: paredes mudas; fallback = cartazes 178/179 em série
(aceitável no MVP, perde a camada contemplativa).

## 2. Direção (visual/sonora/de conteúdo)

Baixa poligonalidade/pintura plana dessaturada p/ paleta por rota (síntese §8); gesto coletivo
como composição (mãos/tarefa, nunca rosto de líder — GDD §5.5/§13.5); figura recortada em
silhueta de facção/ função sem etnia/gênero/religião marcados. Lettering, se houver, é
**pintado à mão pelo muralista** (nunca por IA) e registrado nos campos de texto do encomenda.

**LOCKS:** tema por rota acima; ≥2 figuras ou 1 tarefa coletiva sem rosto heróico; paleta da
rota; parede real do mapa como suporte (medir antes de pintar).
**EXCLUDES:** texto gerado por IA; líder retratado/salvador único; marca real; referência a
artista vivo (pedir repertório próprio, não "estilo de X"); magia; estereótipo/pornografia da
pobreza (GDD §13.5).

### Prompt-brief completo — rascunho de composição SEM texto (pré-encomenda)

> **ROLE/PURPOSE:** thumbnail de composição p/ mural in-world da Rota Superior (idem às demais
> rotas trocando o SUBJECT).
> **SUBJECT:** grupo de trabalhadores restaurando aqueduto de madeira — bomba, filtro de carvão e
> roda d'água — gesto de içar e encaixar em conjunto.
> **VIEW:** frontal de parede, leve perspectiva de pedestre, mural ocupando 80% do quadro.
> **ART DIRECTION:** pintura plana low-poly dessaturada, verde-água/terracota/cinza-pedra,
> contorno limpo, textura de parede opaca.
> **GAME-SCALE READ:** tema legível a 10 m; gesto coletivo a 5 m.
> **TECHNICAL OUTPUT:** 2:1 horizontal.
> **LOCKS:** ≥3 figuras em tarefa, nenhum rosto em destaque, paleta da rota.
> **EXCLUDE:** **texto, letras, logo, marca d'água, assinatura**, líder central, auréola/magia,
> moldura de mockup, parede fotográfica concorrente.

## 3. Entregáveis (lista fechada)

Encomenda a muralista pt-BR (grupo/coletivo preferencial); entrega digital em camadas + negativo
p/ recorte na parede do mapa. Quantidade: **3 murais** (2048×1024 cada, síntese §8.3), parede
mapeada por UV simples (plane fino sobre a parede modelada).

| # | Mural | Parede-alvo | Export | `alt_text` |
|---|---|---|---|---|
| 1 | M-SUP "o aqueduto" | Floresta (parede de pedra/taipa junto ao aqueduto) | PNG 2048×1024 + .kra em camadas | "Mural na Floresta: grupo restaura em conjunto bomba, filtro de carvão e roda d'água de um aqueduto de madeira." |
| 2 | M-CEN "a greve" | Industrial (parede de galpão junto às máquinas) | PNG 2048×1024 + .kra | "Mural na fábrica: grupo sabota uma máquina, defende a barricada e negocia em roda — três tarefas ao mesmo tempo." |
| 3 | M-INF "a rede" | Delta-3 Barca (parede de palafita/trapiche) | PNG 2048×1024 + .kra | "Mural no Delta: grupo carrega canoa, estende ponte provisória e troca mercadorias numa balança de feira." |

Cada mural com desgaste leve do kit 178 em camada separada (umidade de base), para a parede
viver no mundo sem competir com o cartaz.

## 4. Especificações técnicas

PNG sRGB 2048×1024 (teto GDD §14.1); .kra/.psd-compatível arquivado **fora** do pacote (síntese
§11.1: fontes editáveis fora); apply em plane parede; versão de desgaste como camada alpha
separada. Sem texto de IA em nenhuma camada — lettering, se o muralista incluir, é pintura.

## 5. Caminho de produção

1. Medir as 3 paredes no mapa (UV/metro) e fotografar/referenciar em captura minimizada.
2. Thumbnail por IA (§2) **só p/ aprovar composição** com o coordenador — descartada depois.
3. Encomenda com cessão escrita FOSS (§6) a muralista pt-BR; esboço digital aprovado antes da
   versão final em camadas.
4. Aplicação: recorte por UV, desgaste do kit 178, smoke nas 3 rotas.
5. Manifesto com `licenca_spdx` da cessão; créditos ao coletivo/autor na tela de créditos (207–218).

## 6. Licença e proveniência (ação obrigatória) — cessão escrita FOSS (cláusulas mínimas)

Contrato/termo assinado **antes** da entrega final (preço/anexo comercial = [NV] até orçamento;
não estimar valor aqui). Cláusulas mínimas obrigatórias:

1. **Identificação**: obra(s), autor(es)/coletivo, data, suportes digitais entregues (.kra em
   camadas + PNG final).
2. **Cessão patrimonial**: direitos de reprodução, distribuição, adaptação, recorte, tradução de
   formato e incorporação ao jogo e a derivados/forks, no mundo todo, perpétua, irrevogável,
   gratuita (royalty-free), transferível e sublicenciável.
3. **Licença pública final**: a obra entra no pacote sob **CC0-1.0 ou CC BY 4.0** (escolher uma
   no ato; vedado BY-SA/-NC/-ND — síntese §0.4); texto integral arquivado em `LICENSES/`.
4. **Direitos morais**: crédito na forma acordada (nome/coletivo em Créditos), integridade —
   cortes técnicos de UV/resolução não são mutilação; nenhuma menção a pessoa real retratada
   (não há retratados — LOCK §2).
5. **Originalidade e garantias**: obra original do autor; fontes/materiais de terceiros só OFL/
   CC0/CC BY declarados; **divulgação de uso de IA** pelo autor (se houver) e proibição de
   texto/logo gerado por IA sem repintura declarada.
6. **Fontes editáveis**: entrega das camadas-fonte e direito de a comunidade editar o .kra.
7. **Não revogação** exceto por descumprimento material não sanado em prazo certo; rescisão não
   retira cópias já distribuídas sob a licença pública.
8. **Assinaturas**, foro/lei aplicável e valor/anexo — [NV] até minuta aprovada (revisão jurídica
   fora do escopo deste briefing; este texto é lista de cláusulas, não parecer).

Ferramentas: Krita GPLv3 **[EV]** https://invent.kde.org/graphics/krita/-/raw/master/COPYING
(free software **[EV]** https://www.krita.org/en/features/ ); Inkscape (lettering de apoio)
**[EV]** https://inkscape.org/about/license/ . Lettering tipográfico, se usado, só família OFL:
Anton/Oswald/Archivo **[EV]** https://raw.githubusercontent.com/google/fonts/main/ofl/anton/METADATA.pb ·
https://raw.githubusercontent.com/google/fonts/main/ofl/oswald/METADATA.pb ·
https://raw.githubusercontent.com/google/fonts/main/ofl/archivo/METADATA.pb ; Bebas OFL **[EV]**
https://raw.githubusercontent.com/google/fonts/main/ofl/bebasneue/METADATA.pb .
WPA/Commons **não** é fonte p/ mural (moodboard interno, PD por arquivo **[EV]**
https://commons.wikimedia.org/wiki/Category:Works_Progress_Administration ·
https://commons.wikimedia.org/wiki/Commons:Licensing) — nenhuma imagem WPA embutida sem camada
de contexto, que este ID não pede.
Manifesto §11 da síntese por arquivo (licença da cessão, autor, hash, `restricoes`).

## 7. Acessibilidade e localização

- `alt_text` por mural (acima) exposto em modo de inspeção/acessibilidade (§12.4 GDD/síntese
  §5.2) — mural nunca é a única fonte de regra.
- Contraste figura/fundo na parede ≥3:1 (gráfico essencial); tema também legível pela silhueta
  em escala reduzida (teste §8).
- Sem texto obrigatório no mural (se houver lettering, auditoria de glifos pt-BR do 178 vale).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Cessão assinada arquivada **antes** de qualquer PNG entrar em `assets/` (gate §11.2 síntese).
- [ ] 3 murais 2048×1024, camadas-fonte entregues, paleta por rota conferida em captura.
- [ ] Nenhum líder retratado, nenhuma marca real, zero texto de IA (auditoria visual).
- [ ] `alt_text` publicado; mural legível (tema) a 10 m em smoke minimizado nas 3 rotas.

## 9. Riscos, alternativas e pendências [NV]

- Mapeamento de parede (UV real) pode exigir redesenho de proporção — **[NV]** até medir.
- Disponibilidade/valor de muralista pt-BR: **[NV]** (orçamento fora deste briefing).
- Alternativa P1→P2: mural como decal temporário sobre parede CC0 (bloco 170–177) até a encomenda.
- Rodízio/revisão OFELAŠ (GDD §13.6): mural que represente grupo real exige revisão de
  especialistas do grupo antes da aprovação — temas aqui são tarefas, não culturas.
