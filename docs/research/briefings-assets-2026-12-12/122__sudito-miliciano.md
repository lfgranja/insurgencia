# 122 — Súdito Miliciano

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 122__sudito-miliciano |
| Asset (pt-BR) | Súdito Miliciano (escudo-piquete menor) |
| Categoria | personagem |
| Onda de criação | bloco 120–131 |
| Prioridade | P1 |
| Depende de (IDs) | 001 (direção de arte), 030 (RI-HUM-01), 031 (biblioteca de animações), 070–075 (base Guerreiro Comuna) |
| Bloqueia (IDs) | — (habilita o visual da milícia de "A Revolta", GDD §10.5 R, e do pulso extra da Rota Central, GDD §9.2) |
| Impacto no jogador | legibilidade de gameplay (linha de defesa que avança pelas rotas) |
| Esforço estimado | M — corpo de base existente + escudo menor + 3 clipes (1 original) |
| Estado no repo hoje | ausente (milicianos/revolta só na simulação — síntese §0.2 [EV local]) |

## 1. Objetivo e papel no jogo

Súdito de linha de frente: ilhas da Rota Central liberam 1 miliciano adicional por pulso de 30 s (GDD §9.2 [HIPÓTESE]); a Ultimate "A Revolta" do Camponês (GDD §10.5 R) invoca três milicianos com 200 de vida que seguem e atacam por 12 s, contando como Súditos para Discurso Inspirador e Propaganda. O jogador precisa ler "este Súdito protege a linha" à distância. Fallback greybox: Guerreiro Comuna (070–075) em escala reduzida com escudo menor provisório.

## 2. Direção (visual/sonora/de conteúdo)

RI-HUM-01 de base Guerreiro, silhueta bloco-vertical reduzida com **escudo-piquete menor** (síntese §2.4) — tábuas justapostas da Comuna (§2.2), nunca o escudo compósito liso da Corporação (120) nem escudo medieval. Faixa geométrica de equipe física; sem aura (GDD §13.5). LOCKS: mesma família de clipes de bloqueio do Guerreiro; paleta neutra de trabalho + faixa. EXCLUDES: elmo/espada medieval, marca real, estereótipo de violência natural a grupo (GDD §13.5: nenhum grupo é "naturalmente violento"), magia.

## 3. Entregáveis (lista fechada)

- Corpo+roupa do Súdito Miliciano (RI-HUM-01 reduzido) — LOD0 ≤2.800 tris / LOD1 simplificado
- Escudo-piquete menor de tábuas (prop separada, socket `Tool_L`) — ≤500 tris
- Faixas geométricas neutra / Comuna / Corporação (3 peças, espelham a conversão do 121)
- Clipe `guard_idle` original (vigília com escudo baixo, loop in-place)
- Clipe `block` retargetado de 031 (bloqueio com escudo menor)
- Clipe `push` original (empurrão curto de linha, sem root motion)
- Clipe `walk` retargetado de 031

## 4. Especificações técnicas

- `.glb` único por corpo/prop, sem Draco/meshopt; PNG embutido (síntese §0.3 [EV]).
- Teto ≤2.800 tris (síntese §2.4); escudo ≤500 tris; textura ≤2048²; origem nos pés.
- Escala do escudo: retangular, menor que o do Guerreiro jogador (§2.2 da síntese) — dimensão exata em metros **[NV]** até o passe de escala com 030; registrar no manifesto.

## 5. Caminho de produção

1. Derivar de RI-HUM-01 (030) com proporções do Súdito-trabalhador; escudo modelado no Blender como geometria própria de tábuas.
2. `block`/`walk` retargetados da KayKit Character Animations — set de combate corpo a corpo inclui blocking [EV] — https://kaylousberg.itch.io/kaykit-character-animations (CC0).
3. `guard_idle`/`push` originais no Blender (não há clipe de vigília com escudo-piquete em fonte CC0 verificada **[NV]**).
4. Referência de proporção/acessório: Kenney Blocky Characters (CC0 [EV] — https://kenney.nl/assets/blocky-characters ); suporte CC0 [EV] — https://kenney.nl/support .
5. Greybox provisório: Guerreiro Comuna escalado, assinalado no manifesto.

## 6. Licença e proveniência (ação obrigatória)

- Corpo/escudo/clipes originais: obra do projeto, manifesto §11 da síntese.
- Clipes retargetados KayKit: CC0-1.0 [EV URL do §5]; snapshot datado em `LICENSES/`; não redistribuir zip-fonte.
- Kenney: só referência (se algum acessório for incorporado: CC0-1.0 [EV URL do §5], crédito opcional).
- **[NV]** revisão de marcas: escudo sem brasão/símbolo de força real — checklist por asset antes do embarque.

## 7. Acessibilidade e localização

- Papel lido por forma do escudo + gesto de bloqueio, nunca só cor da faixa (daltonismo).
- Ícone "miliciano (escudo menor)" (síntese §2.6) forma+número, escala 200%.
- Textos de estado em pt-BR no HUD; termos do GDD (Súdito, miliciano) já são pt-BR canônicos.

## 8. QA — critérios de aceitação (checáveis)

- [ ] ≤2.800 tris corpo / ≤500 tris escudo; glTF-Validator limpo.
- [ ] Silhueta distinguível do Súdito-trabalhador e do propagandista (121) a 12 m em escala de cinza.
- [ ] `block` sem interpenetração escudo/corpo; `push` sem root motion (posição continua do `Mundo`).
- [ ] Encenação dos 3 milicianos de "A Revolta" (GDD §10.5 R) em screenshot nativo: nenhum é "escolhido" por luz/aura (GDD §13.5).
- [ ] Manifesto + snapshot de licença registrados.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** retarget do `block` KayKit para RI-HUM-01 com escudo menor no Bevy 0.20.1 (spike 003).
- Risco: escudo menor ler-se como "Guerreiro quebrado" — mitigar com teste lado a lado contra 070–075 no QA.
- Alternativa: reaproveitar o escudo do Guerreiro Comuna com escala 0,8 via socket se o prazo P1 exigir (registrar desvio no manifesto).
