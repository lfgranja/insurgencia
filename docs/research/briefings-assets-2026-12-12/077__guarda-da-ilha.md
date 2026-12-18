# 077 — Guarda da Ilha (PNJ padronizado)

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 077__guarda-da-ilha |
| Asset (pt-BR) | Guarda da Ilha sobre RI-HUM-01 (PNJ) |
| Categoria | personagem (PNJ) |
| Onda de criação | bloco 070–079 |
| Prioridade | P0 |
| Depende de (IDs) | 030, 031 |
| Bloqueia (IDs) | 079 |
| Impacto no jogador | legibilidade de gameplay (defesa da ilha reconhecível; patrulha/alarme lidos) |
| Esforço estimado | M — corpo padronizado + escudo institucional + rádio; 4 clipes próprios sobre base comum |
| Estado no repo hoje | ausente como modelo (4 PNJs semeados no espelho do cliente em `PNJS_INICIAIS`, sem corpo) |

## 1. Objetivo e papel no jogo

Defensor PNJ das ilhas (4→8 por ilha, síntese §2.4; o cliente já semeia 4 posições provisórias): patrulha, dá alarme e bloqueia — é a pressão que Discurso/Propaganda converte e que a sincronia precisa evitar. Fallback sem o modelo: PNJs invisíveis que atacam do nada (injusto e ilegível).

## 2. Direção

- **Silhueta:** corpo padronizado de corporação/Estado (síntese §2.3): postura ereta e uniforme, equipamento simétrico; **não** é o Guerreiro (074) — sem escudo-piquete de tábuas.
- **Roupa de trabalho:** uniforme de trabalho institucional dessaturado frio (referência de função, sem insígnia real), colete padronizado liso, calça/botina de serviço.
- **Ferramenta-assinatura:** escudo composto liso (contraparte do escudo de tábuas 074 — *"escudo de tábuas×composto liso"*, síntese §2.3) + rádio no ombro (`Belt`/ombro) e apito no peito (ícone).
- LOCKS: geometria própria vs. Comuna (nunca só recolor); nenhuma marca real identificável.
- EXCLUDES: sem brasão/bandeira/polícia real, sem capacete de riot reconhecível de corporação específica, sem "vilão de bigode" (§13.5: antagonista é a estrutura, desenhada como ofício padronizado).

## 3. Entregáveis (lista fechada)

- `guarda_ilha.glb` — corpo+uniforme sobre RI-HUM-01 (LOD0/LOD1);
- props: `escudo_composto.glb` (Tool_L, liso), `radio_ombro.glb` (ombro), `apito.glb` (peito, só leitura de ícone);
- clipes ASCII: `patrol_walk` (variante de `walk` de 031, passo marcado), `guard_idle` (parado vigilante), `alarm_gesture` (apito/braço erguido), `radio_call` (mão ao rádio), `block` (de 031, com escudo composto);
- retrato/ícone: ícone 019 (`guarda (escudo+apito)`, síntese §2.6); retrato 186 apenas como tipo (não individual).

## 4. Especificações técnicas

- Orçamento (síntese §2.4): ≤4.500 tris corpo+props; LOD1 ≤2.500 (proposta desta faixa, coerente com §2.2); teto ≤10 mil tris/personagem (GDD §14.1).
- GLB/skin ≤4 influências **[EV]** https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html (§3.7.3.3); sockets 030.
- Clipes: base 031 (`walk`, `block_pose`→`block`) + específicos acima; runtime **[EV]** https://docs.rs/bevy/0.20.1/bevy/animation/struct.AnimationPlayer.html .
- Policial específico (réf. Townsfolk CC0, 2.900–4.200 tris, síntese §2.4): **[NV]** testar no Bevy — item separado P1, não substitui este guarda genérico.

## 5. Caminho de produção

1. Corpo padronizado sobre 030 (folha 079) com escudo liso facetado; 2. autorar `patrol_walk`, `guard_idle`, `alarm_gesture`, `radio_call` sobre base 031; 3. revisão de marcas (§2) com zoom em insígnia/emblema — refazer qualquer forma reconhecível; 4. validar patrulha em circuito de ilha do cliente minimizado. Blender + Bevy 0.20.1.

## 6. Licença e proveniência

Original do projeto **[NV]** até manifesto (síntese §11). Townsfolk CC0, se usado como estudo/policial P1: verificar licença **por modelo** na página do detentor (síntese §13.6) — **[NV]** nesta sessão. Quaternius fora sem parecer **[NV jurídico]** (QAL **[EV]** https://quaternius.com/license.html ); Mixamo/Unity excluídos (síntese §§0.4, 2.1). Nenhuma textura com marca real.

## 7. Acessibilidade e localização

Guarda lê-se por uniforme+escudo liso+postura ereta, sem depender de cor de facção sozinha (daltonismo). Alarme tem redundância sonora/visual (legenda `[alarme]` síntese §5.2) — este briefing cobre só o gesto.

## 8. QA — aceitação

- [ ] ≤4.500 tris medidos; LOD1 dentro do alvo proposto;
- [ ] teste cego: guarda ≠ Guerreiro (074) em silhueta (liso×tábuas, ereto×bloco);
- [ ] zero marcas/brasões reais reconhecíveis (revisão por zoom registrada — síntese §2.3 **[NV revisão por asset]** vira checklist cumprido);
- [ ] `alarm_gesture`/`radio_call` legíveis em perfil a distância de patrulha;
- [ ] ícone 019 `guarda (escudo+apito)` legível a 16 px;
- [ ] §13.5: antagonismo é estrutural (uniforme/ofício), sem etnia/gênero/religião atrelados.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** semelhança acidental com forças reais ao desenhar o uniforme — mitigar com formas abstratas e revisão externa antes de fechar (síntese §2.3).
- **[NV]** LOD automático na 0.20.1 (síntese §13.2) — fallback manual.
- Defensor de elite (silhueta ampliada, ≤8.000 tris, síntese §2.4) é P1 separado (120–131); este arquivo não o bloqueia além do corpo base.
