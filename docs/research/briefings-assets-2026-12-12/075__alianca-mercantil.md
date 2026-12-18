# 075 — Aliança Mercantil: modelo, roupa, ferramenta e clipes

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 075__alianca-mercantil |
| Asset (pt-BR) | Aliança Mercantil sobre RI-HUM-01 |
| Categoria | personagem |
| Onda de criação | bloco 070–079 |
| Prioridade | P0 |
| Depende de (IDs) | 030, 031, 033 |
| Bloqueia (IDs) | 079 |
| Impacto no jogador | legibilidade de gameplay (troca/rota/monopólio lidos no corpo e na balança) + identidade |
| Esforço estimado | M — silhueta geométrica + 3 props; clipes de negociação/rota próprios |
| Estado no espelho hoje | ausente (nenhum modelo; economia existe no sim sem corpo comerciante) |

## 1. Objetivo e papel no jogo

Logística/suporte de rotas (GDD §10.7; conjunto é proposta `[HIPÓTESE]`, só a frase "Estabelecer Rotas Comerciais" vem das fontes): Q Escambo (0,5 s, 20 Ouro→15 Materiais/Suprimentos), W Estabelecer Rotas Comerciais (canalização 2 s, passagem 20 s), E Monopólio Local (1 s, ponto por 8 s), R Boicote Geral (1,5 s, rotas inimigas congeladas 10 s). O corpo vende conferência e acordo: pesar, anotar rota, erguer o marco, fechar acordo de mãos. Fallback sem o modelo: trocas sem balança/agente — a economia fica invisível.

## 2. Direção

- **Silhueta:** geométrica (síntese §2.2) — volumes em blocos limpos (bolsa transversal diagonal cria a diagonal contra a vertical dos outros), altura média-alta da faixa.
- **Roupa de trabalho:** roupa de trabalho de viagem/feira (camisa/lona, colete com bolsos para livro/peças), sem terno de banqueiro, sem turbante/figuras exóticas de "mercador oriental".
- **Ferramenta-assinatura:** bolsa transversal com livro de rotas (`Belt_R`/`Tool_L`) + balança de prato implantável (banca dobrável que abre em `Tool_R`).
- LOCKS: diagonal da bolsa + balança como leitura nº 1; livro de rotas sempre visível na cintura.
- EXCLUDES: sem estereótipo do mercador ganancioso/barbudinho de moedas (§13.5 — função material é logística, não ganância encarnada); sem símbolos de corporação real; sem ouro brilhante mágico (moedas são material, VFX contido).

## 3. Entregáveis (lista fechada)

- `alianca_mercantil.glb` — corpo+roupa sobre RI-HUM-01 (LOD0/LOD1);
- props: `bolsa_livro_rotas.glb` (Belt_R), `balanca_implantavel.glb` (Tool_R, aberta/fechada por troca), `marco_rota.glb` (pequeno marco implantável da W — mundo no bloco 040–051);
- clipes ASCII: `negotiate_trade` (Q/E acordo, de 033), `weigh_goods` (pesar com balança), `route_channel` (W, 2 s, implantar marco), `post_monopoly` (E, fincar placa no ponto, 1 s), `boycott_gesture` (R, 1,5 s, gesto de fechar a rota ao coletivo);
- retrato/ícone: ícone 019 (`balança+livro`) + retrato 186.

## 4. Especificações técnicas

- Orçamento (síntese §2.2): corpo+roupa 4.000–6.500 tris, props ≤800 cada, LOD1 ≤2.500; teto ≤10 mil tris (GDD §14.1).
- GLB/skin ≤4 influências **[EV]** https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html (§3.7.3.3); sockets 030 (`Tool_R`, `Belt_R`).
- Gestos base: KayKit simulation/interaction (interacting) CC0 **[EV]** https://kaylousberg.itch.io/kaykit-character-animations ; `negotiate_trade` autoral em 033. Runtime **[EV]** https://docs.rs/bevy/0.20.1/bevy/animation/struct.AnimationPlayer.html .

## 5. Caminho de produção

1. Silhueta geométrica sobre 030 (folha 079), bolsa diagonal modelada; 2. balança facetada em dois estados de malha (fechada/aberta); 3. autorar `weigh_goods`, `route_channel`, `post_monopoly`, `boycott_gesture` sobre base de interação KayKit; 4. validar balança sem atravessar o corpo ao andar (`holding_tool` de 031 com balança fechada). Blender + Bevy minimizado.

## 6. Licença e proveniência

Original do projeto **[NV]** até manifesto (síntese §11); gestos base KayKit CC0 **[EV]** https://kaylousberg.itch.io/kaykit-character-animations (snapshot+hash). Sem marcas/moedas de referência real como textura. Quaternius fora sem parecer **[NV jurídico]** (QAL https://quaternius.com/license.html ); Mixamo/Unity excluídos (síntese §§0.4, 2.1).

## 7. Acessibilidade e localização

Balança+livro identificam a função sem cor (daltonismo); boicote lê-se por gesto ao grupo + legenda de evento, nunca só por ícone piscando.

## 8. QA — aceitação

- [ ] tris/LOD no orçamento medidos;
- [ ] balança aberta não atravessa o corpo em `weigh_goods` nas 3 escalas (034);
- [ ] diagonal da bolsa visível em silhueta 3/4 (folha 079);
- [ ] nenhum traço de estereótipo ganancioso/exótico (§13.5 registrado);
- [ ] ícone 019 `balança+livro` legível a 16 px; retrato 186 coerente;
- [ ] `route_channel` segura os 2 s de canalização sem o marco flutuar.

## 9. Riscos, alternativas e pendências [NV]

- **[HIPÓTESE]** conjunto de habilidades é proposta do GDD (fontes só citam a função) — proporções da balança/marco são deste briefing **[NV]** até playtest.
- **[NV]** LOD automático na 0.20.1 (síntese §13.2) — fallback manual.
- Negociante neutro PNJ (síntese §2.4) é variante em 120–131, não este arquivo; balança de bancada padronizada idem (§2.3).
