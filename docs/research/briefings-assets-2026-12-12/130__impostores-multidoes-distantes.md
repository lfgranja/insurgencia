# 130 — Impostores de Multidões Distantes (LOD distante P2)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 130__impostores-multidoes-distantes |
| Asset (pt-BR) | Impostores distantes para multidões (cartões billboard LOD2) |
| Categoria | personagem |
| Onda de criação | bloco 120–131 |
| Prioridade | P2 |
| Depende de (IDs) | 003 (spikes textura/VisibilityRange), 030 (RI-HUM-01), 031 (biblioteca de animações), 120–128 (modelos-fonte dos impostores) |
| Bloqueia (IDs) | — |
| Impacto no jogador | imersão/performance (multidão legível ao longe sem custo de malha) |
| Esforço estimado | L — pipeline de captura determinística + atlas + troca de LOD no Bevy |
| Estado no repo hoje | ausente (nenhum LOD/impostor; só primitivas procedurais — síntese §0.2 [EV local]) |

## 1. Objetivo e papel no jogo

Cartões-impostor (billboard texturizado, sempre voltado à câmera) para Súditos/PNJs distantes: a síntese §2.1 reserva "impostor só p/ multidões distantes P2" e §2.4 dá Súditos reduzidos por papel. Gatilho de design: pulsos de Súditos (§9.2 do GDD: 2–3 por ilha convertida [HIPÓTESE]) somados a PNJs de várias ilhas visíveis — densidades onde LOD0 de 121–126 estoura o orçamento de pacotes (§11.3 da síntese [EV local]). Sem impostor, o fallback é reduzir contagem visível (corta imersão) ou aceitar custo de tris.

## 2. Direção (visual/sonora/de conteúdo)

Impostor = fotografia renderizada do **próprio modelo final** (121–126, 127–128) em 4–8 ângulos, em atlas com alfa real. Silhueta e faixa geométrica da função devem sobreviver ao downscale — se não sobrevivem, o impostor está errado (refazer captura, não remendar com cor). LOCKS: mesma paleta/luz do jogo, alfa recortado no contorno. EXCLUDES: textura de banco de imagem/IA de terceiros sem licença, texto nos cartões, aura.

## 3. Entregáveis (lista fechada)

- Atlas de impostores dos Súditos (trabalhador/propagandista/miliciano) — 8 ângulos × ≥3 poses (idle/walk)
- Atlas de impostores dos PNJs (policial/guarda, trabalhador de negociação, defensor de elite, negociante neutro) — 8 ângulos × ≥2 poses
- Atlas de impostores da fauna de 127/128 (veado, capivara) — 8 ângulos × ≥2 poses
- Malha billboard-quádrupla por atlas (geometria mínima, pivô nos pés)
- Tabela de transição LOD0→LOD1→impostor por papel (distâncias em metros, parametrizável)
- Ferramenta de captura determinística (mesma cena ⇒ mesmos pixels; script fora do pacote, `tools/originals/`)

## 4. Especificações técnicas

- Cartão: `.glb` com quádrupla(s) e atlas PNG embutido, sem Draco/meshopt (síntese §0.3 [EV]); alfa testado no shader do projeto **[NV]** até o spike 003.
- Ou KTX2 externo via encoder BasisU (Apache-2.0) como opção posterior — decisão registrada no spike de textura (bloco 003–007) **[NV]**.
- Teto de pacote: personagens+mapas ≤10 MB no pacote de módulo (síntese §11.3 [EV local]) — atlas entram nessa conta; textura ≤2048² por atlas.
- Troca por `VisibilityRange` manual do Bevy (síntese §2.1) — API exata na 0.20.1 pinada **[NV]** (síntese §13.2).

## 5. Caminho de produção

1. Exportar os modelos finais de 120–128 em cena de captura com luz/paleta travadas (001) — mesmo rig, fundo transparente.
2. Capturar ângulos/poses com a ferramenta determinística item 6; montar atlas com sangria (padding) anti-sangramento de mip.
3. Importar no Bevy 0.20.1 (spike 003): validar troca LOD, alfa, ordenação transparente **[NV]**.
4. Publicar atlas como derivados dos modelos do projeto (proveniência = modelo-fonte + ferramenta); nenhuma imagem externa entra no atlas.
5. Greybox provisório: LOD1 de 030 sem impostor, com contagem de Súditos limitada em cena.

## 6. Licença e proveniência (ação obrigatória)

- Impostores derivam dos modelos originais do projeto (120–128): mesmo manifesto §11, campo `deriv_de` apontando o modelo-fonte + sha256 de cada atlas.
- Nenhuma fonte externa de imagem nos cartões (sem Townsfolk/KayKit renderizados como textura **[NV]** até decisão editorial/licença permitir — ver 123).
- Snapshot de licença das fontes de modelo arquivado em `LICENSES/` (síntese §11.2 ordem fail-closed).
- **[NV]** licença de qualquer textura-base reutilizável (ex.: Kenney CC0 [EV] — https://kenney.nl/support ) se entrar como fundo de captura — default: fundo transparente próprio, sem textura externa.

## 7. Acessibilidade e localização

- Transição LOD nunca é o único sinal de papel: impostor mantém forma+faixa do papel (daltonismo).
- Sem texto nos cartões; HUD sinaliza papel por ícone (síntese §2.6), não por leitura de multidão distante.
- Evitar cintilação de troca (histerese na tabela de transição) — conforto visual; limiares finos de flash **[NV]** (síntese §13.9).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Screenshot comparativo LOD0 × impostor à distância de transição: papel identificável nos dois.
- [ ] Sem popping visível em travessia lenta da fronteira (captura em vídeo curto de revisão, fora do pacote).
- [ ] Alfa real (nenhum pixel opaco fora da silhueta) — raster-QA registrado (síntese §11.2 etapa 8).
- [ ] Σ bytes de atlas dentro do orçamento §11.3; textura ≤2048² sem ICC.
- [ ] Troca de LOD validada no cliente minimizado em resolução nativa.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** suporte a `VisibilityRange`/transparência em cena glTF na 0.20.1 (síntese §13.2) — bloqueia o desenho final da transição.
- Risco: atlas virar peso morto se multidões nunca passarem de ~20 agentes visíveis — só produzir atlas para papéis com contagem real em telemetria de cena.
- Alternativa: adiar impostores e limitar raio de simulados distantes (fade de multidão), registando a decisão no manifesto.
