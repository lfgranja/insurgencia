# 180 — Placas ILHA-1 e estêncil de estado

| Campo | Valor |
|---|---|
| ID / arquivo | 180__placas-ilha-e-estencil |
| Asset (pt-BR) | Placa física ILHA-1 (×12 ilhas) + estêncil 1:1 de marcação de estado |
| Categoria | 2d |
| Onda de criação | bloco 178–189 |
| Prioridade | P0 |
| Depende de (IDs) | 001–002 (direção/marca); **178/179** (campos + desgaste); placa-obelisco 3D do bloco 040–051 |
| Bloqueia (IDs) | 184 (concepts usam a placa como marco); telas de mapa (200–206) reutilizam o símbolo |
| Impacto no jogador | legibilidade de gameplay — estado da ilha lido no mundo, sem abrir menu |
| Esforço estimado | M — 1 bitola × 12 instâncias nomeadas × 6 estados; estêncil é 1 família |
| Estado no repo hoje | ausente (placas só como cubos greybox no cliente procedural) |

## 1. Objetivo e papel no jogo

A placa ILHA-1 é o marco físico de chegada a cada ilha do arquipélago (12 ilhas: 3 Superior +
3 Central + 5 Delta + Ilha Central — síntese §3.5/§8.2, GDD §8.1 [HIPÓTESE de topologia]):
nome da ilha, rota, símbolo de estado e número. O estêncil 1:1 é a marca de chão/parede que
sinaliza o estado sem placa montada. Ligações: placa-obelisco de estado da ilha
(Latente→Reconvertido, barra segmentada — síntese §3.6) e ícones de estado de ilha (§7.2,
forma+rótulo); GDD §5.4 (identidade ancorada nas ilhas) e §13.2/HIPÓTESE "cada ilha reconhecível
por silhueta e cor" — a placa complementa, nunca substitui, a silhueta. Sem este asset: o estado
só existe no HUD de texto puro atual (anti-exemplo da síntese §7).

## 2. Direção (visual/sonora/de conteúdo)

Placa esmaltada/chapa pintada por rota com paleta do GDD §13.3 [HIPÓTESE]: Superior verde-água/
terracota/cinza-pedra; Central cinza-concreto/ocre/faixa vermelha (Cidade) e ferrugem/grafite/
amarelo de segurança (Industrial); Delta verde-pântano/barro/azul de água rasa; Ilha Central
gesso neutro (proposta [HIPÓTESE] do GDD §13.3 nota). Lettering Oswald (nome da ilha) + Archivo
(rota/estado). Desgaste do kit único (178): ferrugem de borda, vinco de chapa, pichação por cima
no estado disputado.

**LOCKS:** bitola ILHA-1 única; símbolo de estado = **forma + número** (nunca só cor — síntese
§3.6); os 12 nomes/IDs de campo fixos; desgaste herdado.
**EXCLUDES:** texto/logo por IA; marca real; magia/brilho de "escolhido" (GDD §13.5); símbolo
religioso/astrológico como atalho visual.

### Prompt-brief completo — rascunho SEM texto

> **ROLE/PURPOSE:** rascunho de textura de chapa/placa de ilha (material) p/ ILHA-1.
> **SUBJECT:** chapa metálica pintada vazia, parafusos nos cantos, suporte de poste, desgaste de
> borda e ferrugem leve — **superfície em branco**.
> **VIEW:** frontal ortográfica da chapa, fundo neutro de ateliê.
> **ART DIRECTION:** low-poly facetado, metal pintado dessaturado, tinta fosca, luz difusa.
> **GAME-SCALE READ:** chapa legível como "placa de lugar" a 8 m pela moldura e poste.
> **TECHNICAL OUTPUT:** 3:2, opaco, textura completa da face.
> **LOCKS:** moldura/parafusos, área central livre p/ lettering posterior.
> **EXCLUDE:** **texto, letras, números, símbolos, logo, marca d'água**, pessoas, cenário,
> moldura de mockup.

## 3. Entregáveis (lista fechada)

Bitola **ILHA-1**: placa 0,60×0,40 m [HIPÓTESE de engenharia a validar em engine] sobre poste
1,1 m; export PNG 1536×1024 (2,5×) + SVG-fonte. Instâncias (12): Superior — Floresta, Montanha,
Vale; Central — Cidade, Industrial-Ocupação, Industrial-Greve; Delta-1 Mangue, Delta-2 Foz,
Delta-3 Barca, Delta-4 Dique, Delta-5 Confluência; Ilha Central. Estados da ilha (6): Latente,
Preparado, Ativo, Contestado, Convertido, Reconvertido (síntese §7.2) — símbolo+número trocados
por estado, nome/rota fixos.

| # | Peça | Export | Campos `campo_*` | `alt_text` (por estado, modelo) |
|---|---|---|---|---|
| 1 | ILHA-1 face (×12 nomes) | PNG 1536×1024 ×12 | `campo_ilha_nome`, `campo_ilha_rota`, `campo_ilha_estado_simbolo`, `campo_ilha_estado_numero` (1–6), `campo_ilha_indice` | "Placa ILHA-1: ilha «Floresta», rota Superior, estado 1 de 6 — Latente (símbolo: círculo vazio)." |
| 2 | ILHA-1 verso | PNG 1536×1024 | (vazio, só desgaste) | "Verso da placa da ilha, chapa grafite sem texto, com ferrugem de borda." |
| 3 | Estêncil de estado 1:1 | PNG 1024×1024 ×6 símbolos | `campo_estencil_numero` (só o dígito; símbolo é forma) | "Estêncil de chão «3 de 6 — Ativo»: losango com três barras." |
| 4 | Estêncil de rota | PNG 1024×1024 ×4 (Superior/Central/Delta/Central-Ilha) | `campo_estencil_rota_letra` | "Estêncil de rota Superior: três ilhas ligadas por ponte, letra S no centro." |

Cada símbolo de estado tem forma própria (círculo vazio, meio-círculo, losango, losango triplo,
círculo cheio com ponte, círculo com seta de retorno) — desenho vetorial original no SVG, teste
de leitura a 16 px (síntese §7.2).

## 4. Especificações técnicas

SVG-fonte Inkscape (`<text>` vivo nos `campo_*`; símbolos como paths próprios) → PNG offline
(0.20.1 sem SVG em runtime — síntese §0.3) [EV local: síntese]; face 1536×1024, estêncil
1024×1024; plane/colisão no bloco 040–051; textura ≤2048² (GDD §14.1). A troca de estado é
troca de textura/símbolo por sistema, não morph (convenção da síntese §3). Nomes ASCII
`placa_ilha_floresta_latente.png` etc.

## 5. Caminho de produção

1. Chapa em branco: rascunho por IA (§2, sem texto) → repintura Krita (ferrugem/vinco do kit 178).
2. ILHA-1 no Inkscape: moldura + 4 campos + 6 símbolos de estado em camadas nomeadas.
3. Gerar 12×6 faces por script de export (trocar `<text>`), conferindo cada PNG em escala nativa.
4. Estêncil: vetorial 1:1, testar máscara (ilhas do símbolo fechadas p/ spray físico plausível).
5. Manifesto (72 faces + 10 estênceis) antes do commit; smoke minimizado a 3/8/15 m.
Greybox: chapa cinza com número pintado à mão no editor (sem IA).

## 6. Licença e proveniência (ação obrigatória)

- **Inkscape**: arquivos são do criador; licença da obra por ele escolhida **[EV]**
  https://inkscape.org/about/license/ · pt-BR https://inkscape.org/pt-br/sobre/licenciamento/ .
- **Krita**: GPLv3 **[EV]** https://invent.kde.org/graphics/krita/-/raw/master/COPYING · free
  software **[EV]** https://www.krita.org/en/features/ .
- **Oswald OFL** **[EV]** https://raw.githubusercontent.com/google/fonts/main/ofl/oswald/METADATA.pb ·
  **Archivo OFL** **[EV]** https://raw.githubusercontent.com/google/fonts/main/ofl/archivo/METADATA.pb ·
  **Anton OFL** **[EV]** https://raw.githubusercontent.com/google/fonts/main/ofl/anton/METADATA.pb
  (Anton só se o nome da ilha pedir display pesado — decisão no 001) · FAQ **[EV]**
  https://fonts.google.com/faq · Bebas OFL **[EV]**
  https://raw.githubusercontent.com/google/fonts/main/ofl/bebasneue/METADATA.pb (reserva; glifos [NV]).
- **WPA só moodboard** (referência de lettering de placa histórica): categoria PD por arquivo
  **[EV]** https://commons.wikimedia.org/wiki/Category:Works_Progress_Administration ; regras
  PD federal **[EV]**
  https://commons.wikimedia.org/wiki/Commons:Copyright_rules_by_territory/United_States ·
  https://commons.wikimedia.org/wiki/Template:PD-USGov ; licença na página do arquivo **[EV]**
  https://commons.wikimedia.org/wiki/Commons:Licensing .
- Manifesto §11 da síntese; cada face = linha própria (hash/bytes mudam por nome/estado).

## 7. Acessibilidade e localização

- Estado por **forma + número + rótulo** no `alt_text` e no HUD; nunca só cor (daltonismo) —
  síntese §3.6/§7.3. Símbolo legível a 16 px e a 15 m in-world (teste §8).
- Contraste nome/fundo ≥4,5:1; nome da ilha também no minimapa/mapa completo (200–206).
- Nomes de ilha pt-BR definitivos (GDD §8.1 nota: Delta-1..5 são rótulos funcionais) — trocar
  nome = regenerar face, **não** renomear campo.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 12 nomes × 6 estados gerados a partir dos mesmos `campo_*`; conferência visual por amostragem
      100% das faces (nome/número/símbolo casam com o manifesto).
- [ ] Leitura do estado a 16 px (ícone) e a 15 m (placa) por 3 revisores — registro no QA.
- [ ] Zero texto/símbolo de IA nas chapas (rascunho é só material em branco).
- [ ] Oswald/Archivo vendorizados + OFL.txt; auditoria pt-BR (nomes com ã/ç/é) [NV→executar].
- [ ] Screenshot minimizado nas 3 rotas com paleta §13.3 aplicada.

## 9. Riscos, alternativas e pendências [NV]

- Topologia/nomes de ilha são [HIPÓTESE] (GDD §8.1) — módulo de mapa pode renomear; custo =
  regeneração das faces (barato por script, caro se manual).
- Bitola 0,60×0,40 m e altura do poste: **[NV]** até teste em engine c/ câmera real.
- Se o símbolo de estado divergir do bloco 040–051 (obalisco 3D), este ID é a fonte do símbolo
  **2D**; o 3D entalha a mesma forma — divergir quebra o LOCK.
