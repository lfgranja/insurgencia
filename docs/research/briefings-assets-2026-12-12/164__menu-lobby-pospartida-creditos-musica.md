# 164 — Menu, lobby, pós-partida e créditos: camada musical opcional (pós-MVP)

| Campo | Valor |
|---|---|
| ID / arquivo | 164__menu-lobby-pospartida-creditos-musica |
| Asset (pt-BR) | Temas e stings musicais de menu/lobby/pós-partida + cauda musical dos créditos (módulo opcional desligável) |
| Categoria | música |
| Onda de criação | bloco 160–166 |
| Prioridade | P2 |
| Depende de (IDs) | 160 (matriz); 165 (encomendas, se houver tema); 166 (créditos por faixa); telas 207–218 |
| Bloqueia (IDs) | — (módulo opcional; não bloqueia MVP) |
| Impacto no jogador | identidade (assinatura fora da partida) |
| Esforço estimado | M — seleção/encomenda de 3 peças curtas + tela de créditos sonoros |
| Estado no repo hoje | ausente — sem menu musical, sem lobby (rede não existe, síntese §0.3/§0.4), sem áudio no cliente |

> Termos: **sting** (frase musical curta de transição) · **módulo opcional**
> (pacote fora do MVP, desligável — síntese §11) · **lobby** (sala pré-partida).

## 1. Objetivo e papel no jogo

Fora da partida, o silêncio diegético não serve: menu precisa de assinatura
breve e os créditos precisam listar quem tocou o quê. A síntese (§6) classifica
"temas melódicos, sting de vitória/derrota, créditos musicais" como **P2 —
desvio pós-MVP, módulo opcional**. Este ID define esse módulo: tema de título
(curto, instrumental), sting de entrada de lobby, sting de pós-partida (vitória
**e** derrota sem triunfalismo), e a cauda que toca sob os créditos. No MVP, o
critério do GDD §13.4 permanece intocado: **nenhum arquivo de música orquestral
carregado**. Se o módulo estiver desligado/ausente, menu e créditos funcionam com UI sonora de cliques (camada C, ID 160).

Atenção de escopo: **lobby federado não existe** (sem rede/matchmaking hoje,
síntese §0.4). O sting de lobby é especificado para quando a tela existir
(ID 207s) — não implementa rede, não promete lobby.

## 2. Direção (visual/sonora/de conteúdo)

Assinatura enxuta e material: poucos instrumentos reais, motivo rítmico do
trabalho (eco do pulso, se o GATE do 161 existir), **sem** orquestra épica — o
P2 não reintroduz pela porta dos fundos a fantasia que o §13.4 recusa.

LOCKS:
- Peças curtas e de cauda fácil: título 60–90 s em loop-sobreposição; lobby sting ≤10 s; pós-partida ≤20 s; créditos = cauda do tema de título, sem tema novo.
- Vitória e derrota compartilham a mesma paleta (sem fanfarra vs. marcha fúnebre): derrota = versão esparsa do material do título.
- Volume sob voz/UI, com fade-out para retorno ao silêncio do jogo.
- Módulo desligável por padrão no build que incluir o pacote base; nada deste ID entra no hash/`sim`.

EXCLUDES: tema orquestral/coral · jingle de marca · música com letra em língua
estrangeira como "neutra" · qualquer faixa sem crédito público na tela de
créditos sonoros (ID 166) · streaming de áudio de terceiros no cliente.

## 3. Entregáveis (lista fechada)

1. `audio/menu_titulo.ogg` — tema de título, 60–90 s, loopável por fade, instrumental.
2. `audio/lobby_sting.ogg` — sting de entrada na sala, ≤10 s (só quando a tela de lobby existir).
3. `audio/pospartida_vitoria.ogg` — ≤20 s, paleta do título, sem fanfarra.
4. `audio/pospartida_derrota.ogg` — ≤20 s, versão esparsa do mesmo material.
5. `audio/creditos_cauda.ogg` — cauda sob créditos (pode ser trecho do item 1; se for, registrar como derivado interno).
6. Tela "Créditos sonoros" (texto vivo, pt-BR): por faixa — título, intérprete/compositor, fonte, licença com link — gerada a partir do manifesto (ID 166), nunca digitada à mão.
7. Interruptor "Música de menu" (on/off, memória entre sessões) casado ao módulo opcional.

## 4. Especificações técnicas

- OGG Vorbis; temas estéreo 128–160 kbps; pico ≤ −1 dBTP; masters WAV fora do pacote [EV — síntese §0.3/§5].
- Loop do título por fade de 2 s (ID 160), sem emenda audível em 3 repetições.
- Fora do `sim`/hash [EV — síntese §6]. Dentro do teto de áudio do pacote-módulo (≤25 MB) e do cliente (≤100 MB) [EV — síntese §11.3].
- Créditos legíveis a 200% de escala (WCAG, síntese §7) — ver §7.

## 5. Caminho de produção

1. Decidir fontes por peça (ordem): encomenda com cessão CC0/CC BY (ID 165) · Incompetech CC BY 4.0 com crédito exato na tela de créditos · FMA/Freesound/Commons só CC0/CC BY por faixa.
2. **Fora do pacote FOSS**: Jamendo Licensing e Incompetech Standard (pagos, não transferem ao fork — síntese §0.4/§6). Preços **[NV]** sem captura primária datada; mesmo com preço, a não-transferência os desqualifica para o pacote público.
3. Edição das peças curtas + caudas; derivação derrota = esparser do título (registrar no manifesto como edição).
4. Implementar interruptor e tela de créditos a partir do manifesto (ID 166).
5. Greybox MVP: nenhum arquivo musical — cliques UI da camada C bastam (fallback permanente).

## 6. Licença e proveniência (ação obrigatória)

- Incompetech (via CC BY): crédito exato por faixa — título, "Kevin MacLeod (incompetech.com)", licença CC BY 4.0 com URL — e, para jogos, crédito em tela de créditos acessível ("credits screen found in the settings menu"; em stream, avisar/whitelist) [EV — https://www.incompetech.com/music/royalty-free/faq.html ; https://www.incompetech.com/music/royalty-free/twitchFAQ.html]. Standard License (sem crédito) é paga e **não transfere ao fork** (síntese §0.4) → não usar no pacote público; preço **[NV]** (página https://incompetech.com/music/royalty-free/licenses/ não expôs valor no fetch de 12/12/2026).
- FMA por faixa; Limited/NC/ND fora; BY-SA fora do pacote (CompartilhaIgual) [EV — https://freemusicarchive.org/License_Guide]. Freesound CC0/CC BY por som [EV — https://freesound.org/help/faq/]. Commons livre irrevogável [EV — https://commons.wikimedia.org/wiki/Commons:Licensing/pt-br].
- Deeds: BY [EV — https://creativecommons.org/licenses/by/4.0/deed.pt-br]; CC0 [EV — https://creativecommons.org/publicdomain/zero/1.0/deed.pt-br]; BY-SA [EV — https://creativecommons.org/licenses/by-sa/4.0/deed.pt-br].
- Encomenda: cessão escrita 4 camadas (ID 165; Lei 9.610 arts. 29/49/50 [EV — https://planalto.gov.br/ccivil_03/leis/l9610.htm]).
- Jamendo: página primária https://licensing.jamendo.com/en/pricing existe, mas valores não renderizaram no fetch direto (12/12/2026) → preços **[NV]**, não orçar; e licença por projeto não transfere ao fork (síntese §0.4) → fora.
- OGA **[NV]** (403). Snapshot datado + manifesto por faixa antes do git (síntese §11; kit do ID 166).

## 7. Acessibilidade e localização

- Créditos sonoros: texto ≥4,5:1, legível a 200% (RemSize, síntese §7); cada faixa também anunciada por nome na descrição accessível da tela (leitores de tela).
- Interruptor de música com foco visível e rótulo pt-BR; desligar módulo não bloqueia nenhuma tela.
- Títulos de faixa estrangeiros glossados na 1ª ocorrência nos créditos (nome original + tradução entre colchetes quando houver).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Build MVP (sem módulo) carrega **zero** arquivo musical e passa no critério §13.4 ("nenhum arquivo de música orquestral").
- [ ] Tela de créditos gerada do manifesto: 1 linha por faixa embarcada, com licença+link conferíveis.
- [ ] Loop do título sem emenda audível (3 repetições); fades de 2 s; pico ≤ −1 dBTP.
- [ ] Interruptor on/off persiste e silencia em <1 s; nenhum áudio vaza para a partida.
- [ ] Audição cega: vitória/derrota não lidas como "triunfo/marcha fúnebre" (2 revisores).

## 9. Riscos, alternativas e pendências [NV]

- **Lobby não existe** (rede pendente): sting especificado "para quando existir" — não criar tela falsa.
- **[NV]** Preços/escopo Jamendo/Incompetech Standard sem captura primária: não citar valores; decisão de exclusão independe de preço (não-transferência).
- Custo de encomenda de tema (ID 165): **[NV]** sem proposta escrita.
- Risco de deriva épica no P2: LOCKs + audição cega; módulo pode ser adiado sem custo ao MVP.
