# 124 — Trabalhador de Negociação PNJ (Greve)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 124__trabalhador-negociacao-pnj |
| Asset (pt-BR) | Trabalhador de Negociação (PNJ da Greve, por ofício) |
| Categoria | personagem |
| Onda de criação | bloco 120–131 |
| Prioridade | P1 |
| Depende de (IDs) | 001 (direção de arte), 030 (RI-HUM-01), 031 (biblioteca de animações — clipes originais de conversa) |
| Bloqueia (IDs) | — (habilita a tarefa de negociação do desafio da Greve, GDD §§8.5, 13.6) |
| Impacto no jogador | identidade + legibilidade (quem negociar, por que este corpo está na fábrica) |
| Esforço estimado | M — modelo original por ofício + 4 clipes de conversa |
| Estado no repo hoje | ausente (negociação da Greve sem representação — síntese §0.2 [EV local]) |

## 1. Objetivo e papel no jogo

PNJ (personagem não-jogador) trabalhador com quem se negocia durante o desafio "A Greve" (Rota Central, GDD §8.5): a vitória exige sabotagem (8 s), barricada (10 s) e **negociação (3 perguntas)** ativas no mesmo intervalo (critério de aceite, GDD §13.6). O modelo precisa ler "trabalhador desta fábrica, com ofício" — não guarda, não Súdito genérico. Sem ele, a negociação é UI órfã de corpo. Fallback greybox: Súdito-trabalhador (070–079) parado em `talk_loop` provisório.

## 2. Direção (visual/sonora/de conteúdo)

Original **por ofício**: roupa de trabalho gasta mas digna (precariedade como condição a transformar, nunca cenário exótico — GDD §13.5), ferramenta do ofício na mão ou no cinto, postura de conversa (não de ameaça). LOCKS: RI-HUM-01, paleta neutra de trabalho fabril, faixa geométrica neutra. EXCLUDES: uniforme/insígnia de empresa real **[NV revisão de marcas]**, estereótipo de "operário" por etnia/gênero/religião, heroificação isolada (câmera não elege salvador — §13.5), texto legível, magia.

## 3. Entregáveis (lista fechada)

- Corpo+roupa do Trabalhador de Negociação (RI-HUM-01, ofício fabril genérico) — LOD0 ≤4.000 tris / LOD1 simplificado
- Ferramenta de ofício (chave de boca genérica, prop separada, socket `Tool_R`) — ≤300 tris
- Maleta/estojo de_ofício ao pé (prop separada, socket `Belt_L` ou chão) — ≤400 tris
- Faixa geométrica neutra (peça física; sem troca de equipe — é PNJ neutro)
- Clipe original `talk_loop` (fala para o interlocutor, loop in-place)
- Clipe original `listen_nod` (escuta com gesto de assentimento, loop curto)
- Clipe `point_*` originais: `point_left`, `point_right`, `point_forward` (3 clipes curtos)
- Clipe `idle` retargetado de 031

## 4. Especificações técnicas

- `.glb` único, sem Draco/meshopt; PNG embutido (síntese §0.3 [EV]).
- Teto ≤4.000 tris corpo+roupa (síntese §2.4); textura ≤2048²; origem nos pés; sockets RI-HUM-01 (030).
- Clipes in-place e sem root motion: o `Mundo` posiciona; loops fecham no mesmo frame (padrão da biblioteca 031).

## 5. Caminho de produção

1. Modelo original no Blender sobre RI-HUM-01 (030): roupa de ofício a partir de formas próprias; referência de ferramentas de bancada KayKit RPG Tools (a página de animações KayKit indica o pacote de ferramentas como companion [EV] — https://kaylousberg.itch.io/kaykit-character-animations ), mas a ferramenta final é geometria própria.
2. Clipes de conversa **originais** (`talk_loop`, `listen_nod`, `point_*`) — a síntese §2.1 lista `talk_loop` entre os originais obrigatórios; não há clipe de negociação em fonte CC0 verificada **[NV]**.
3. `idle` retargetado da KayKit (CC0 [EV URL acima]).
4. Referência de silhueta trabalhadora: Townsfolk declara personagens por ofício (baker/shopkeeper/gardener…) com props separados por botão [EV] — https://leftitrunning.itch.io/animated-townsfolk ; usar só como referência de leitura de ofício, sem embarcar o modelo (ver decisão editorial no 123).
5. Greybox provisório: Súdito-trabalhador de 070–079.

## 6. Licença e proveniência (ação obrigatória)

- Modelo/props/clipes originais: cessão FOSS do projeto, manifesto §11 da síntese.
- KayKit (só `idle` retargetado e referência): CC0-1.0 [EV URL do §5]; snapshot datado em `LICENSES/`.
- **[NV]** revisão de marcas: ferramenta/estojo/roupa sem logo de fabricante real — checklist por asset.
- Townsfolk: **não embarcar** neste briefing (só referência); se um dia embarcar, CC0 declarado na página [EV §5] com snapshot + decisão editorial (ver 123).

## 7. Acessibilidade e localização

- Papel lido por ferramenta + postura de conversa, nunca só cor (daltonismo).
- Diálogo/negociação em pt-BR com legendas (bloco de áudio/legendas 140–157); escala 200% no texto da negociação (tarefa da Greve).
- Sem texto embutido no modelo; termos de ofício glossados no material final se estrangeiros.

## 8. QA — critérios de aceitação (checáveis)

- [ ] ≤4.000 tris; glTF-Validator limpo; sem extensões proibidas.
- [ ] Leitura de ofício sem texto: em teste cego de screenshot, jogadores identificam "trabalhador para negociar" (não guarda/Súdito soldado).
- [ ] `talk_loop`/`listen_nod` sem deslizamento e sem interpenetração com a ferramenta no cinto.
- [ ] Nenhuma marca real visível (inspeção frontal/costas).
- [ ] Manifesto + proveniência registrados (original vs. retarget KayKit).

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** duração/ritmo dos loops de conversa casa com o sistema de diálogo da Greve (3 perguntas) — depende do módulo de desafios, validar com o spike de animação 003.
- Risco: cair em caricatura de "operário genérico" — mitigação: revisão OFELAS/protocolo de representação (ver 131) antes do passe final.
- Alternativa: reaproveitar o corpo do Súdito-trabalhador com roupa-modelada nova (menos custo, mesma rede de clipes).
