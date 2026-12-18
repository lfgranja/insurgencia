# 128 — Fauna Ambiente: Capivara e Ave (espécies [HIPÓTESE-DESIGN])

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 128__fauna-capivara-ave-ambiente |
| Asset (pt-BR) | Capivara de margem + ave ao longe (fauna ambiente) |
| Categoria | personagem (animal) |
| Onda de criação | bloco 120–131 |
| Prioridade | P2 |
| Depende de (IDs) | 001 (direção de arte), 032 (rig quadrúpede próprio), 127 (família fade/rig — referência compartilhada) |
| Bloqueia (IDs) | — |
| Impacto no jogador | imersão (margem e céu vivos no Delta) |
| Esforço estimado | M — 2 espécies simples sobre rig 032; voo da ave é o custo dominante |
| Estado no repo hoje | ausente (síntese §0.2 [EV local]) |

## 1. Objetivo e papel no jogo

**[HIPÓTESE-DESIGN]** Capivara de margem e ave ao longe (P2, síntese §2.5): fauna passiva do Delta do Comércio (§8.4 do GDD — mangue/foz/barca) e do céu da Superior. O GDD **não nomeia** nenhuma espécie (síntese §2.5 [EV local]); registrar como proposta no manifesto. Papel é ambiente puro: reforçam "ilha produtiva/viva" sem interagir com recursos (§9.3 é de pontos de coleta, não de fauna). Sem elas, o Delta perde margem — fallback greybox aceitável em P2.

## 2. Direção (visual/sonora/de conteúdo)

Capivara: corpo baixo e pesado, cabeça larga, sem caricatura. Ave: silhueta de voo distante (asas longas), detalhe mínimo — lida a >30 m, nunca em close. LOCKS: rig 032 (capivara), fade de sumiço compartilhado com 127. EXCLUDES: espécie como cânone, mascote/comercialização da fauna, gore (morte = fuga/fade), marca real, magia.

## 3. Entregáveis (lista fechada)

- Corpo da capivara de margem (rig 032, malha única) — alvo 800–2.000 tris
- Corpo da ave ao longe (malha única de voo) — alvo 300–800 tris
- Clipe `idle_graze_quad` da capivara (pastar/ciscar na margem, loop in-place)
- Clipe `walk_quad` da capivara (in-place, reaproveita família de 127 com amplitude própria)
- Clipe `idle_alert_quad` da capivara (cabeça erguida, loop curto)
- Clipe `swim_paddle` da capivara (reme na água rasa, in-place — uso só em lâmina d'água do Delta)
- Clipe `flap_glide` da ave (bater + planar, loop in-place)
- Clipe `perch_idle` da ave (poleiro, loop) — opcional se o custo de pouso estourar
- Comportamento `despawn_fade` compartilhado (127): fade-out + remoção, sem corpo

## 4. Especificações técnicas

- `.glb` sem Draco/meshopt; PNG embutido (síntese §0.3 [EV]).
- Capivara 800–2.000 tris; ave 300–800 tris (alvos de engenharia da síntese §2.5); textura ≤2048²; metros, origem no chão/centro conforme rig 032.
- Ave **não** usa retarget humanoide nem rig quadrúpede: asa é deformação própria mínima documentada no manifesto **[NV]** até o passe de 032 definir o rig de voo.

## 5. Caminho de produção

1. Originais low-poly no Blender sobre 032 (capivara) e malha de voo própria (ave) — caminho default.
2. Quaternius Ultimate Animated Animal Pack: página exibe CC0/12 animais [EV] — https://quaternius.com/packs/ultimateanimatedanimals.html , mas a licença vigente do detentor é **QAL v1.0** com veto à redistribuição de assets [EV] — https://quaternius.com/license.html . Discrepância = **[NV jurídico por kit]**; tratar como QAL, nunca embarcar GLB no pacote FOSS (síntese §0.4). Bases ~13k tris excedem o teto mesmo se decimadas sem decisão jurídica (síntese §2.1).
3. Kenney CC0 só como referência de estilo após inventário pós-download **[NV]** — suporte CC0 [EV] — https://kenney.nl/support .
4. Buscas em PT-BR/ES sobre fauna/representação executadas em 12/12/2026; licenças só valem na página do detentor.

## 6. Licença e proveniência (ação obrigatória)

- Default: obra original do projeto, manifesto §11 com etiqueta **[HIPÓTESE-DESIGN]** (GDD não nomeia as espécies).
- Quaternius: fora do pacote enquanto QAL **[NV]** não for resolvida por kit com decisão jurídica escrita; snapshots datados (pack + licença) arquivados.
- Kenney (se algo for incorporado): CC0-1.0 com snapshot [EV URL do §5].

## 7. Acessibilidade e localização

- Fauna ambiente nunca é o único sinal de estado (alerta/fuga por postura+movimento, nunca só cor).
- Sem texto no modelo; glossário pt-BR no material final para termos técnicos (ex.: "despawn" = sumiço programado) na 1ª ocorrência.
- Voo da ave sem piscadas/estrobos (limiares de flash WCAG **[NV]**, síntese §13.9).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Etiqueta **[HIPÓTESE-DESIGN]** no manifesto para as duas espécies.
- [ ] Tris dentro dos alvos; glTF-Validator limpo; sem extensões proibidas.
- [ ] Capivara legível como animal de margem a 15 m; ave legível só como silhueta distante (não projetada para close).
- [ ] `swim_paddle` sem atravessar a lâmina d'água do Delta em cena de referência.
- [ ] Nenhum arquivo Quaternius no pacote.

## 9. Riscos, alternativas e pendências [NV]

- **[NV jurídico]** QAL × CC0-por-kit Quaternius (ver §5/§6) — bloqueia qualquer uso direto.
- **[NV]** rig de voo da ave não existe em 032 (quadrúpede) — definir deformação mínima ou cortar `perch_idle`.
- Alternativa P2 honesta: ave só como impostor distante (130) e capivara como único modelo 3D completo.
