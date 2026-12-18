# 072 — Agitador (Sabotador): modelo, roupa, ferramenta e clipes

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 072__agitador-sabotador |
| Asset (pt-BR) | Agitador (Sabotador) sobre RI-HUM-01 |
| Categoria | personagem |
| Onda de criação | bloco 070–079 |
| Prioridade | P0 |
| Depende de (IDs) | 030, 031, 033 |
| Bloqueia (IDs) | 079 |
| Impacto no jogador | legibilidade de gameplay (infiltração/agachar lidos sem estereótipo de "ninja") + identidade |
| Esforço estimado | M — silhueta inclinada + 2 props; clipes de agachar/rumor/sinal próprios |
| Estado no repo hoje | ausente (`vandalismo` existe no espelho/cliente como comando, sem corpo de Agitador) |

## 1. Objetivo e papel no jogo

Infiltrador (GDD §10.4): Q Ato de Vandalismo (0,2 s, 2 m, silencia 1,5 s), W Fuga pelas Sombras (3 s invisível, 5 s junto a estrutura), E Espalhar Rumores (0,5 s, 10 m/área 5 m) — também a 2ª forma de *Organizar Célula* —, R Greve Geral (0,5 s, ilha a 25 m, **não** afeta a Ilha Central). O corpo vende proximidade e discrição: agachar, sussurrar ao ouvido alheio, sinalizar a greve para o coletivo. Fallback sem o modelo: invisibilidade sem corpo agachado — o jogador não lê por que sumiu.

## 2. Direção

- **Silhueta:** inclinada/triangular (síntese §2.2) — tronco levemente curvado, centro de massa baixo, altura média da faixa; passos curtos.
- **Roupa de trabalho:** roupa de trabalho comum escura dessaturada (lona/camisa), **capuz-ofício dobrado sobre os ombros** (peça caída, nunca vestida sobre a cabeça); calça de trabalho, calçado macio de canteiro.
- **Ferramenta-assinatura:** alicate na mão dominante (`Tool_R`) + rolo de cartazes nas costas (`Back`).
- LOCKS: agachar é a leitura nº 1 (postura, não cor); capuz dobrado é invariante (se subir à cabeça, quebra o brief e vira estereótipo).
- EXCLUDES: sem máscara/cartoon-thief, sem roupa de "assassino", sem pose de herói solitário (§13.5 — o sinal de greve é para o grupo); sem marcas reais.

## 3. Entregáveis (lista fechada)

- `agitador.glb` — corpo+roupa sobre RI-HUM-01 (LOD0/LOD1);
- props: `alicate.glb` (Tool_R), `rolo_cartazes.glb` (Back);
- clipes ASCII: `crouch_walk` (de 031, variante própria mais baixa), `sabotage_strike` (Q, golpe curto 0,2 s), `whisper_rumor` (E, inclinar ao ouvido, 0,5 s), `signal_greve` (R, braço erguido ao coletivo, 0,5 s), `lockpick_panel` (ajustar painel — gesto de KayKit tool lockpicking retargetado), `cell_channel` (canalização de 6 s de Organizar Célula, loop de trabalho baixo);
- retrato/ícone: ícone 019 (`alicate+apito`, síntese §2.6) + retrato 186.

## 4. Especificações técnicas

- Orçamento (síntese §2.2): corpo+roupa 4.000–6.500 tris, props ≤800 cada, LOD1 ≤2.500; teto ≤10 mil tris/personagem (GDD §14.1).
- GLB/skin ≤4 influências **[EV]** https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html (§3.7.3.3); sockets 030.
- Gestos: KayKit *tool animations* incluem lockpicking e sneaking/crouching **[EV]** https://kaylousberg.itch.io/kaykit-character-animations ; `crouch_walk` base vem de 031. Runtime **[EV]** https://docs.rs/bevy/0.20.1/bevy/animation/struct.AnimationPlayer.html .
- Invisibilidade (W) é material/alpha e sombra (VFX bloco 055–066), não clipe: o clipe é só `crouch_idle_low` implícito no agachar contínuo — **[NV]** se alpha de máscara exige material próprio na 0.20.1 (spike de transparência, síntese §13.2).

## 5. Caminho de produção

1. Silhueta inclinada sobre 030 (folha 079) com capuz dobrado modelado como peça skinned dos ombros; 2. retargetar `lockpick_panel`/sneak do KayKit; autorar `whisper_rumor`, `signal_greve`, `cell_channel`; 3. validar agachar junto a muro/estrutura (W 5 s) sem atravessar geometria; 4. LOD1 conferido. Blender + Bevy 0.20.1 minimizado.

## 6. Licença e proveniência

Original do projeto **[NV]** até manifesto (autor/data/hash, síntese §11); gestos KayKit CC0 **[EV]** https://kaylousberg.itch.io/kaykit-character-animations (snapshot+hash). Quaternius fora sem parecer **[NV jurídico]** (QAL **[EV]** https://quaternius.com/license.html ); Mixamo/Unity excluídos (síntese §§0.4, 2.1).

## 7. Acessibilidade e localização

Identidade por postura inclinada+alicate, não por cor/treva (daltonismo): agachar-se lê-se em silhueta. Greve Geral tem legenda de evento (síntese §5.2) — sinal corporal não é a única informação.

## 8. QA — aceitação

- [ ] tris/LOD no orçamento medidos no GLB;
- [ ] capuz **dobrado** em todos os clipes (nenhum quadro com capuz na cabeça) — critério §13.5 registrado;
- [ ] `crouch_walk` não interpenetra muros de 1 m a 3 m (teste em cena);
- [ ] `signal_greve` é gesto ao grupo (perfil 3/4), não pose de palco isolado;
- [ ] ícone 019 `alicate+apito` legível a 16 px; retrato 186 coerente;
- [ ] nenhum estereótipo de ladrão/assassino (revisão §13.5 com checklist).

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** alpha de invisibilidade + sombra desligada na 0.20.1 (VFX) — fallback: corpo agachado estático + legenda (o clipe não depende disto).
- Diferença `cell_channel` (6 s, prepara ilha) × `whisper_rumor` (0,5 s, confunde NPCs): gestos distintos obrigatoriamente (trabalho baixo vs. inclinar ao ouvido) — validado em 034; nomes não se fundem.
- Âncora §0.1 trava a janela final de Greve Geral/sincronia — clipes não casam com números novos até reconciliar.
