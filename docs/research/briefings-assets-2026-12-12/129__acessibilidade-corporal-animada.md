# 129 — Acessibilidade Corporal Animada (dispositivos e posturas)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 129__acessibilidade-corporal-animada |
| Asset (pt-BR) | Variantes corporais acessíveis animadas (cadeira de rodas, prótese, apoio) |
| Categoria | personagem |
| Onda de criação | bloco 120–131 |
| Prioridade | P1 |
| Depende de (IDs) | 001 (direção de arte), 030 (RI-HUM-01), 031 (biblioteca de animações), 131 (variantes corporais — base ortogonal) |
| Bloqueia (IDs) | — (habilita casting acessível nos retratos 178–189 sem mapear deficiência à função) |
| Impacto no jogador | acessibilidade + identidade (quem pode ser cada função, em cena animada) |
| Esforço estimado | L — dispositivos são geometria nova e exigem clipes/pivôs próprios sobre RI-HUM-01 |
| Estado no repo hoje | ausente (cliente procedural sem rig/dispositivos — síntese §0.2 [EV local]) |

## 1. Objetivo e papel no jogo

Permitir que corpos com deficiência apareçam **em qualquer função** (jogadores, Súditos e PNJs), animados trabalhando — variação corporal ortogonal à função, nunca mapeada a etnia/gênero/religião (GDD §13.5; síntese §2.2 [EV local]). Sem isto, o casting do jogo exclui por omissão. Ligado a: retratos por função (P1, síntese §2.2), Súditos/PNJ (121–126) e turnarounds (070–079).

## 2. Direção (visual/sonora/de conteúdo)

Dispositivos como **geometria funcional de trabalho**, não adereço: cadeira de rodas de armação simples com rodas raiadas, prótese de perna de trabalho, muleta de antebraço. Postura sentada de trabalho é posição digna de ação coletiva (ninguém é "ajudado" em cena — todo mundo trabalha). LOCKS: mesma família RI-HUM-01, mesma roupa-ferramenta da função (dispositivo não troca a função). EXCLUDES: deficiência como espetáculo/piedade (GDD §13.5 proíbe "pornografia da pobreza" e heroificação vazia), estereótipo, texto legível, marca real de fabricante **[NV revisão de marcas]**.

## 3. Entregáveis (lista fechada)

- Cadeira de rodas genérica (armação+2 rodas+apoios, prop separada vestível) — ≤1.200 tris
- Prótese de perna de trabalho (prop separada, socket `LowerLeg`) — ≤300 tris
- Muleta de antebraço (prop separada, socket `Tool_L/R`) — ≤200 tris
- Clipe original `seated_work` (trabalho sentado em bancada, loop in-place)
- Clipe original `seated_channel` (canalização sentado — ex.: completar tarefa dos 3 entrantes da Rota Central sem penalidade de postura)
- Clipe original `wheel_push` (propulsão de cadeira, loop in-place)
- Clipe original `crutch_walk` (marcha com muleta, in-place)
- Clipe original `prosthesis_gait` (marcha com prótese, in-place)
- Clipe `interact_seated` (interagir (ex.: coletar) a partir do assento, in-place)
- Registro de pivôs da cadeira (origem no eixo das rodas traseiras para o `Mundo`) no manifesto

## 4. Especificações técnicas

- `.glb` sem Draco/meshopt; PNG embutido (síntese §0.3 [EV]).
- Tetos: cadeira ≤1.200 tris (engenharia **[HIPÓTESE-DESIGN]**, registrar no manifesto), prótese ≤300, muleta ≤200; corpo segue RI-HUM-01 (030).
- Conflito de pivô **[NV]**: RI-HUM-01 tem origem nos pés (síntese §2.1); postura sentada exige origem no assento/eixo da cadeira — resolver no spike 030/003 e registrar; nunca dupla origem silenciosa.
- Escala normalizada 1,55–1,85 m refere-se ao corpo em pé; altura sentado é derivado geométrico, não nova escala.

## 5. Caminho de produção

1. Dispositivos modelados originais no Blender como props sobre RI-HUM-01 (030); clipes originais (não há fonte CC0 verificada com cadeira de rodas animada de trabalho **[NV]**).
2. Referência de inclusão corporal: Kenney Mini Characters — página declara CC0, 40 assets animados e tags `character/people/disability` [EV] — https://kenney.nl/assets/mini-characters ; suporte CC0 [EV] — https://kenney.nl/support . Kenney é referência de que o tema existe no catálogo CC0, **não** fonte de geometria final (proporção Mini ≠ RI-HUM-01) e inventário arquivo-a-arquivo é **[NV]** pós-download.
3. KayKit Character Animations (CC0 [EV] — https://kaylousberg.itch.io/kaykit-character-animations ) fornece base de marcha/`interact` para retarget de corpos sem dispositivo; clipes com dispositivo são todos originais.
4. Revisão de representação com protocolo OFELAS adaptado (ver §7 e 131) antes do passe final — modelo de protocolo em https://isfi.no/guidelines/ [EV].

## 6. Licença e proveniência (ação obrigatória)

- Dispositivos/clipes: obra original do projeto, manifesto §11.
- Kenney: CC0-1.0 [EV URLs do §5] se qualquer acessório inspirado for incorporado — snapshot datado + inventário **[NV]**.
- KayKit retarget (só corpos sem dispositivo): CC0-1.0 [EV URL do §5].
- **[NV]** marcas: cadeira/prótese/muleta sem logo de fabricante real — checklist por asset.

## 7. Acessibilidade e localização

- Dispositivo nunca é o único sinal de papel: ferramenta da função segue legível (daltonismo + baixa visão).
- Posturas validadas em escala 200% de UI e em câmera de jogo real (capturas no QA).
- Protocolo de representação (OFELAS/ISFI [EV] — https://isfi.no/guidelines/ ): as quatro perguntas — Responsabilidade, Reciprocidade, Consciência, Intenção ("Nada sobre nós sem nós") — aplicadas por analogia e com revisão de especialistas antes de aprovar qualquer Módulo que represente grupo (GDD §13.6 [EV local]); termos estrangeiros glossados em pt-BR no material final.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Cada dispositivo combina com ≥2 funções diferentes (prova de ortogonalidade: mesma cadeira no Artesão e no Intelectual, em cena).
- [ ] `seated_channel` completa a mesma tarefa que a versão em pé, sem penalidade visual de "incapacidade".
- [ ] Sem interpenetração roda/corpo/chão nos loops; pés/apoio de pé estáveis em `crutch_walk`.
- [ ] Pivô da cadeira registrado e consistente com o posicionamento do `Mundo` (spike 003).
- [ ] Revisão OFELAS registrada (perguntas + revisor) antes do embarque.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** pivôs/sockets sentados vs. origem-nos-pés de RI-HUM-01 (depende de 030/003) — maior risco técnico do briefing.
- **[NV]** inventário real do Kenney Mini Characters quanto a dispositivos (download necessário).
- Risco de representação: cair em piedade/espetáculo — mitigação §2/§7 (trabalho, não caridade) + revisão por especialistas.
- Alternativa reduzida: entregar cadeira de rodas + `seated_work`/`wheel_push` primeiro; prótese/muleta entram no ciclo seguinte.
