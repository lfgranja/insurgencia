# 126 — Negociante Neutro (posto comercial)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 126__negociante-neutro |
| Asset (pt-BR) | Negociante Neutro (balança de bancada + livro de contas) |
| Categoria | personagem |
| Onda de criação | bloco 120–131 |
| Prioridade | P1 |
| Depende de (IDs) | 001 (direção de arte), 030 (RI-HUM-01), 031 (biblioteca de animações) |
| Bloqueia (IDs) | — (apoia visivelmente o Escambo/Monopólio Local da Aliança Mercantil, GDD §10.7) |
| Impacto no jogador | identidade + legibilidade (ponto neutro de troca reconhecível) |
| Esforço estimado | M — modelo por ofício + bancada/balança próprias + 3 clipes |
| Estado no repo hoje | ausente (pontos neutros têm PNJs neutros só como regra — GDD §9.1 Latente [EV local]) |

## 1. Objetivo e papel no jogo

PNJ (personagem não-jogador) neutro dos postos/pontos de coleta (§9.3: 18 pontos neutros [HIPÓTESE], renda +2 Materiais ou +3 Suprimentos por pulso): ilha Latente mostra "névoa, PNJs neutros" (§9.1). É com este corpo que o jogador lê "aqui se troca" — Escambo da Aliança Mercantil (§10.7 Q: 20 Ouro → 15 Materiais/Suprimentos em posto neutro). Fallback greybox: Trabalhador de Negociação (124) atrás de bancada provisória.

## 2. Direção (visual/sonora/de conteúdo)

Ofício mercantil **neutro** (não é Aliança Mercantil jogável nem Corporação): avental de feira limpo, balança de bancada com pratos fixos e livro de contas como props-assinatura (síntese §2.4). Postura de banca: em pé atrás da bancada ou sentado pesando. LOCKS: RI-HUM-01, paleta neutra quente de feira, faixa geométrica neutra. EXCLUDES: marca/loja real **[NV revisão de marcas]**, estereótipo de "mercador" por etnia/gênero/religião (caricatura proibida, GDD §13.5), texto legível em IA, magia.

## 3. Entregáveis (lista fechada)

- Corpo+roupa do Negociante Neutro (RI-HUM-01, avental de feira) — LOD0 ≤4.000 tris / LOD1 simplificado
- Balança de bancada com pratos fixos (prop separada, socket do posto ou `Back`) — ≤600 tris
- Livro de contas fechado/aberto (prop separada, socket `Tool_L`) — ≤300 tris, sem texto legível
- Bancada simples de feira (prop de cenário acoplada ao posto) — ≤800 tris
- Faixa geométrica neutra (peça física; não troca com conversão)
- Clipe `negotiate_trade` reaproveitado da família Aliança Mercantil (031/070–075), retarget registrado
- Clipe original `weigh_goods` (coloca peso no prato, observa, ajusta)
- Clipe `sit` retargetado de 031 (sentado atrás da bancada)
- Clipe `idle` retargetado de 031

## 4. Especificações técnicas

- `.glb` único por peça, sem Draco/meshopt; PNG embutido (síntese §0.3 [EV]).
- Teto ≤4.000 tris corpo (síntese §2.4); bancada ≤800 tris; textura ≤2048²; origem nos pés (bancada: origem no chão do posto).
- `sit` exige altura de assento compatível com a bancada — altura exata **[NV]** até o passe com 030; registrar no manifesto (Townsfolk documenta `Sit` em assento ~0,42 m no seu kit [EV] — https://leftitrunning.itch.io/animated-townsfolk ; valor é referência deles, não do Insurgência).

## 5. Caminho de produção

1. Original no Blender sobre RI-HUM-01 (030): balança/bancada/livro como geometria própria; referência de leitura de ofício mercantil no Townsfolk (shopkeeper com sacola, props separados [EV URL do §4]) — **não embarcar o modelo** (decisão editorial do 123).
2. Clipes `idle`/`sit` retargetados da KayKit Character Animations (CC0 [EV] — https://kaylousberg.itch.io/kaykit-character-animations ); `negotiate_trade` vem da família da Aliança Mercantil (070–075) se existir em 031, senão vira original; `weigh_goods` original (síntese §2.1 lista `negotiate_trade` entre os originais obrigatórios).
3. Kenney Mini Shop / feira como referência de bancada (página da série Mini [EV] — https://kenney.nl/assets/mini-characters ; suporte CC0 [EV] — https://kenney.nl/support ) — geometria final refeita, não cópia.
4. Greybox provisório: 124 + bancada primitiva.

## 6. Licença e proveniência (ação obrigatória)

- Modelo/props/`weigh_goods`: obra original do projeto, manifesto §11 da síntese.
- KayKit retarget: CC0-1.0 [EV URL do §5]; snapshot datado em `LICENSES/`.
- Kenney/Townsfolk: só referência; qualquer incorporação futura exige CC0 snapshot [EV URLs do §5] + (Townsfolk) decisão editorial IA **[NV]** (ver 123).
- **[NV]** revisão de marcas: bancada/balança/livro sem logo de loja/fabricante real.

## 7. Acessibilidade e localização

- Papel lido por bancada+balança (forma), nunca só cor (daltonismo).
- Ícone de negociante (balança, síntese §2.6) forma+número, escala 200%.
- Negociação em pt-BR com legendas (140–157); livro de contas sem texto legível no modelo.

## 8. QA — critérios de aceitação (checáveis)

- [ ] ≤4.000 tris corpo; bancada/balança dentro dos tetos; glTF-Validator limpo.
- [ ] Leitura "posto neutro de troca" em screenshot nativo sem UI (bancada+balança visíveis a 12 m).
- [ ] `weigh_goods` sem interpenetração mão/prato; `sit` com pés no chão e sem atravessar a bancada.
- [ ] Distinguível da Aliança Mercantil jogável (070–075) e do Trabalhador de Negociação (124).
- [ ] Manifesto + snapshots de licença arquivados.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** altura de assento/bancada e pivôs do posto dependem do módulo de pontos neutros (18 pontos, GDD §9.3 [HIPÓTESE]) — validar no spike de escala 003.
- Risco: confundir com a Aliança Mercantil jogador — mitigar com bancada fixa (a Aliança carrega balança implantável, §2.2 da síntese).
- Alternativa: negociante sentado permanente (só `sit`/`weigh_goods`) se o custo de locomoção não se justificar.
