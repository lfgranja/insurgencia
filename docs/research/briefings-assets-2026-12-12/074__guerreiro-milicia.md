# 074 — Guerreiro (Milícia): modelo, roupa, ferramenta e clipes

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 074__guerreiro-milicia |
| Asset (pt-BR) | Guerreiro (Milícia) sobre RI-HUM-01 |
| Categoria | personagem |
| Onda de criação | bloco 070–079 |
| Prioridade | P0 |
| Depende de (IDs) | 030, 031, 033 |
| Bloqueia (IDs) | 079 |
| Impacto no jogador | legibilidade de gameplay (escudo/linha de defesa lidos como piquete, não fantasia) |
| Esforço estimado | M — bloco vertical + escudo grande; 4 clipes de contenção/carga |
| Estado no repo hoje | ausente (`atacar_forte`/`escudo` existem no sim/cliente; avatar sem escudo) |

## 1. Objetivo e papel no jogo

Defesa de ponto/escolta (GDD §10.6; só o nome do Q é canônico, o resto é proposta `[HIPÓTESE]`): Q Ataque Forte (0,4 s de preparação, 2,5 m), W Escudo de Milícia (250 de absorção/5 s, −15% dano contínuo), E Carga de Piquete (desloca 6 m, empurra 2 m), R Linha de Defesa (barreira 8 m/8 s). O corpo vende contenção coletiva: escudo erguido à frente, linha formada — nunca duelo de herói. Fallback sem o modelo: golpe/carga sem escudo (perde-se toda a leitura de piquete).

## 2. Direção

- **Silhueta:** bloco vertical (síntese §2.2) — tronco reto e largo, ombros alinhados, altura alta da faixa; base plantada.
- **Roupa de trabalho:** roupa de trabalho reforçada (lona grossa/camisa) com colete utilitário simples; sem farda, sem armadura.
- **Ferramenta-assinatura:** **escudo-piquete retangular** de tábuas/composto (1,4×0,6 m propostos **[HIPÓTESE]**) na mão não-dominante (`Tool_L`), faixa de equipe como peça geométrica pintada (troca de material, nunca pele/aura — síntese §2.3).
- LOCKS: retângulo vertical + fileira = piquete; escudo é físico (VFX de trinca por absorção, bloco 055–066).
- EXCLUDES: escudo **não** medieval (sem brasão, ponta, cruz ou torreão), sem espada/lança de fantasia (o golpe é punho/ombro de piquete), sem pose de campeão (§13.5).

## 3. Entregáveis (lista fechada)

- `guerreiro.glb` — corpo+roupa sobre RI-HUM-01 (LOD0/LOD1);
- prop: `escudo_piquete.glb` (Tool_L; estados intacto/`escudo_trincado` por troca de malha conforme absorção);
- clipes ASCII: `strong_blow` (Q, 0,4 s de preparação + golpe), `raise_shield_ally` (W, erguer para si/aliado), `shield_bash` (empurrão curto de contenção), `charge_pike` (E, avanço de 6 m em linha reta — raiz do `Mundo`, corpo inclinado), `plant_line` (R, plantar escudo e firmar, 1 s);
- retrato/ícone: ícone 019 (`escudo-piquete`) + retrato 186.

## 4. Especificações técnicas

- Orçamento (síntese §2.2): corpo+roupa 4.000–6.500 tris, escudo ≤800 tris, LOD1 ≤2.500; teto ≤10 mil tris (GDD §14.1).
- GLB/skin ≤4 influências **[EV]** https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html (§3.7.3.3); objetivo: ferramenta como subgrafo de junta **[EV]** (§3.7.3.2).
- Gestos: KayKit melee/blocking (blocking, one/two-handed) CC0 como base de contenção **[EV]** https://kaylousberg.itch.io/kaykit-character-animations ; runtime **[EV]** https://docs.rs/bevy/0.20.1/bevy/animation/struct.AnimationPlayer.html .
- Deslocamento da carga é do `Mundo` (clipe *in-place* inclinado): **[NV]** blending de `charge_pike` com `run` na troca de estado — testar em 034.

## 5. Caminho de produção

1. Bloco vertical sobre 030 (folha 079); 2. escudo facetado em 2 estados; 3. retargetar base de bloqueio do KayKit; autorar golpe/carga/linha; 4. validar `charge_pike` parando em parede/barricada (6 m exatos, GDD §10.6-E) e `plant_line` em fileira de 2+ (critério §13.5 de grupo). Blender + Bevy minimizado.

## 6. Licença e proveniência

Original do projeto **[NV]** até manifesto (síntese §11); base KayKit CC0 **[EV]** https://kaylousberg.itch.io/kaykit-character-animations (snapshot+hash). Nenhum escudo histórico/fotográfico incorporado como textura. Quaternius fora sem parecer **[NV jurídico]** (QAL https://quaternius.com/license.html ); Mixamo/Unity excluídos (síntese §§0.4, 2.1).

## 7. Acessibilidade e localização

Escudo retangular vertical é a leitura — cor da faixa é redundância, nunca o canal único (daltonismo). Linha de Defesa lê-se por fileira de escudos (8 m), não por efeito de energia.

## 8. QA — aceitação

- [ ] tris/LOD no orçamento; escudo ≤800 tris;
- [ ] escudo retangular sem qualquer elemento medieval/heráldico (revisão §13.5);
- [ ] `strong_blow` mostra preparação de 0,4 s legível antes do contato (telegraphy justa);
- [ ] `charge_pike` não atravessa barricada/parede no teste em cena;
- [ ] `plant_line` em fileira com ≥2 escudos lê como barreira única;
- [ ] ícone 019 `escudo-piquete` legível a 16 px; retrato 186 coerente.

## 9. Riscos, alternativas e pendências [NV]

- **[HIPÓTESE]** riscos: conjunto completo menos o nome do Q é proposta do GDD — proporções (escudo 1,4×0,6 m) são deste briefing, não cânone **[NV]** até validação em jogo.
- **[NV]** LOD/`VisibilityRange` 0.20.1 (síntese §13.2) — fallback manual.
- Variante Corporação (composto liso, síntese §2.3) é geometria própria em 120–131.
