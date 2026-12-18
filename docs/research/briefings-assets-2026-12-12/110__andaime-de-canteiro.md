# 110 — Andaime de canteiro (baia de apoio)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 110__andaime-de-canteiro |
| Asset (pt-BR) | Andaime de canteiro: baia tubular/de madeira para construção e reparo |
| Categoria | prop |
| Onda de criação | bloco 100–110 (props P1 completos) |
| Prioridade | P2 |
| Depende de (IDs) | bloco 087–094 ou 080–086 (ambiente do canteiro onde for plantado) · bloco 003–007 (pipeline/manifesto/QA) |
| Bloqueia (IDs) | nada crítico — dressing de apoio a construção/reparos (barricada/ponte) em cenas de canteiro |
| Impacto no jogador | imersão/identidade (canteiro vivo) — sem função de gameplay direta **[EV — síntese §3.1 P2]** |
| Esforço estimado | S — baia procedural repetível (montantes+pranchas), sem estados nem pivôs |
| Estado no repo hoje | ausente — nenhum visual no cliente procedural; só `assets/fonts/` existe em `assets/` **[EV local]** |

## 1. Objetivo e papel no jogo

Apoio visual de canteiro: andaime de **baia 2,5 m procedural** (síntese §3.1, P2)
para vestir construção/reparo — a oficina que monta barricada/ponte, o reparo de
ponto de coleta, palafitas do Delta. Não tem sistema próprio: é cenário que explica
"aqui se constrói" e dá escala humana às obras do Artesão (GDD §10.3). Se ausente:
greybox = amarração de caixas (suficiente p/ P2) — nenhum sistema quebra.

## 2. Direção (visual/sonora/de conteúdo)

Silhueta: 4 montantes (tubo ou madeira), travessas em X, 2 níveis de pranchas, escada
simples lateral (tábuas c/ degraus entalhados), corda de amarração; sem carga colocada
(baia limpa). Paleta por rota: madeira/tubo fosco, prancha clara. LOCKs: baia-padrão
2,5 m de frente × 2,0 m de altura útil por nível **[NV proposta — síntese só dá a baia 2,5 m]**;
repetível lado a lado sem emenda visível. EXCLUDES: andaime de prédio alto urbano com
rede de proteção moderna, grua/torre (é outro asset de cenário), texto/marca, magia.

## 3. Entregáveis (lista fechada)

1. `andaime_baia_simples.glb` — baia 1 nível (2,0 m), pranchas, escada lateral.
2. `andaime_baia_dupla.glb` — baia 2 níveis (≈4,0 m) p/ muros/palafitas altos.
3. `andaime_amarracao.glb` — nó/array de cordas+pranchas soltas reutilizável como dressing (vem embutido nomeado ou arquivo próprio **[NV]** decidir na modelagem).
4. Colisão: dispensável (prop vazado) — código só nos montantes **[NV]**.

## 4. Especificações técnicas

- `.glb` glTF 2.0, Y-up, origem no canto do montante 1; módulo de 2,5 m encaixa por repetição em X.
- ≤500 tris/baia (prop simples) **[EV referência — síntese §3]**; tubos como cilindros de 8 lados.
- Sem Draco/meshopt/quantização/extensões de textura **[EV — síntese §0.3]**; materiais PBR cor chapada; PNG ≤512² opcional **[NV]**.
- Sem pivôs animados; sem estados.

## 5. Caminho de produção

1. **Procedural/original em Blender** (síntese §3.1: "baia 2,5 m procedural") — montar 1 baia e repetir; é o caminho principal **[EV — síntese]**.
2. Referência de entorno (não embarcar): kkyqr City lista "canteiro de obras" e "canteiro de obras grande c/ guindaste de torre" em Indústria **[EV — https://kkyqr.itch.io/low-poly-city-kit]** — lotes 2×2 de cenário, escala errada p/ esta baia; arquivo interno **[NV]**. O guindaste pertence ao cenário/bloco de ambiente, não a este prop.
3. Greybox permanente aceitável em P2: tubos/caixas procedurais no cliente até o passe final.

## 6. Licença e proveniência (ação obrigatória)

Original/procedural do projeto → manifesto síntese §11 antes de `assets/` (mesmo em P2:
todo arquivo embarcado tem linha). Sem terceiros neste briefing; pacote CC0 de
canteiro, se um dia for auditado, exige snapshot+manifesto (QAL/BY-SA/NC/ND = fora).

## 7. Acessibilidade e localização

Sem código por cor (é dressing); não bloqueia rotas de leitura (vazado, não é parede).
Nenhum texto na malha. Escala de UI não se aplica; se o canteiro tiver prompt
("construir aqui"), o texto é do sistema de construção (outro bloco), com glifos
pt-BR **[NV]** até auditoria de fontes.

## 8. QA — critérios de aceitação (checáveis)

- [ ] glTF-Validator limpo; ≤500 tris/baia medido.
- [ ] Repetição 3× lado a lado sem buraco/emenda visível (screenshot nativo `--minimizado`).
- [ ] Escada lateral legível como escada a 10 m.
- [ ] Manifesto + proveniência arquivados (mesmo sendo dressing).

## 9. Riscos, alternativas e pendências [NV]

- Risco principal: virar "cenário permanente" e atrasar P0/P1 — por isso P2 e esforço S; se faltar janela, manter greybox procedural indefinidamente (sem prejuízo de gameplay).
- Altura útil/alinhamento com palafitas e muros **[NV]** — fechar ao plantar a primeira baia no Delta (bloco 087–094).
- Se tubulação de andaime real (sistema tubo-junta) for exigida por direção de arte depois, a baia de madeira continua válida como variante rústica **[NV decisão]**.
