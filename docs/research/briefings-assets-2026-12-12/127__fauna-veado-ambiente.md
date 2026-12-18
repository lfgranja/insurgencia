# 127 — Fauna Ambiente: Veado (espécie [HIPÓTESE-DESIGN])

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 127__fauna-veado-ambiente |
| Asset (pt-BR) | Veado ambiente (quadrúpede de floresta/margem) |
| Categoria | personagem (animal) |
| Onda de criação | bloco 120–131 |
| Prioridade | P1 |
| Depende de (IDs) | 001 (direção de arte), 032 (rig quadrúpede próprio) |
| Bloqueia (IDs) | 128 (compartilha rig/fade — só como referência de família, não bloqueia entrega) |
| Impacto no jogador | identidade/imersão (ilha viva além dos Súditos) |
| Esforço estimado | M — 1 espécie sobre rig pronto (032) + 5 clipes |
| Estado no repo hoje | ausente (nenhum animal no cliente procedural — síntese §0.2 [EV local]) |

## 1. Objetivo e papel no jogo

**[HIPÓTESE-DESIGN]** Espécie "veado/cervo ambiente" (P1 na síntese §2.5): fauna de fundo das rotas Superior/Delta que pasta, alerta e foge — sinaliza ilha "viva" sem ser ameaça (o porco-do-mato do Aqueduto é outro asset, bloco 070–079). O GDD **não nomeia** espécie alguma (síntese §2.5 [EV local]); portanto "veado" é proposta de design, não cânone, e deve ser registrada como tal no manifesto. Sem fauna, fallback é ilha só com Súditos — aceitável no MVP greybox.

## 2. Direção (visual/sonora/de conteúdo)

Quadrúpede low-poly original sobre o rig de 032; silhueta de cervo genérico (pescoço longo, orelhas, sem chifres imponentes de troféu) em paleta terrosa por rota. LOCKS: rig 032, escala em metros do animal adulto genérico, fade de sumiço. EXCLUDES: espécie nomeada como cânone do GDD, troféu/caçada como recompensa (morte = fuga/despawn/fade, sem gore — síntese §2.5), marca real, magia/fantasia.

## 3. Entregáveis (lista fechada)

- Corpo do veado ambiente (rig 032, malha única) — alvo 800–2.500 tris (síntese §2.5)
- Variação de pelagem por textura 1 (genérico)
- Variação de pelagem por textura 2 (mais avermelhada — troca de material, mesma geometria)
- Clipe `idle_graze` (pastar, loop in-place)
- Clipe `idle_alert` (cabeça erguida, loop curto)
- Clipe `walk_quad` (marcha quadrúpede, in-place)
- Clipe `flee_gallop` (galope de fuga, in-place, sem root motion)
- Clipe `despawn_fade` (comportamento de cena: fade-out + remoção — não é clipe de esqueleto)
- Pivôs/sockets do rig 032 validados para esta malha (registro no manifesto, sem novo rig)

## 4. Especificações técnicas

- `.glb` sem Draco/meshopt; PNG embutido (síntese §0.3 [EV]); rig quadrúpede **próprio** de 032 — nunca retarget humanoide (síntese §2.5 [EV local]).
- Tris 800–2.500 (origem low-poly preferida, síntese §2.5); textura ≤2048²; unidade metros, origem no chão sob o corpo.
- Clipes in-place: velocidade é do `Mundo`/cena, não do clipe.

## 5. Caminho de produção

1. **Original low-poly no Blender sobre o rig 032** (caminho default da síntese §2.5).
2. Referência proibida-como-fonte-direta: Quaternius Ultimate Animated Animal Pack — a página do pack exibe selo CC0 e declara 12 animais animados em FBX/OBJ/glTF/Blend [EV] — https://quaternius.com/packs/ultimateanimatedanimals.html ; porém a licença vigente publicada pelo detentor é a **QAL v1.0** (uso incorporado livre, **vetada redistribuição dos assets como assets** [EV] — https://quaternius.com/license.html ). **Discrepância página-de-pack × licença-vigente = [NV jurídico por kit]**: tratar o kit como sob QAL até snapshot jurídico provar o contrário; nunca redistribuir GLB Quaternius no pacote FOSS (síntese §0.4).
3. Se um dia for usado sob decisão jurídica escrita: decimar para ≤2.500 tris (bases Quaternius ~13k excedem o teto — síntese §2.1 [EV local]) e revalidar no Bevy (spike 003) **[NV]**.
4. Kenney (natureza/fauna genérica CC0) só como referência de estilo se inventário pós-download confirmar **[NV]** — suporte CC0 [EV] — https://kenney.nl/support .

## 6. Licença e proveniência (ação obrigatória)

- Default: obra original do projeto (Blender + rig 032), cessão FOSS, manifesto §11 com etiqueta **[HIPÓTESE-DESIGN]** para a espécie (GDD não nomeia).
- Quaternius: **fora do pacote distribuído** enquanto QAL não for resolvida por kit **[NV]** (síntese §0.4 [EV local]); snapshot datado das duas páginas (pack + licença) arquivado como evidência da pendência.
- Kenney (se incorporado algo): CC0-1.0 com snapshot [EV URL do §5].

## 7. Acessibilidade e localização

- Animal ambiente não pode sinalizar perigo só por cor: fuga/alerta lidos por postura+movimento (daltonismo).
- Sem texto no modelo; eventual rótulo de bestiário/ajuda em pt-BR com glossário ("despawn" = sumiço programado, glossado na 1ª ocorrência no material final).
- Movimento de fuga sem flashes estroboscópicos (critérios WCAG de flash — síntese §13.9 [NV] limiares finos).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Etiqueta **[HIPÓTESE-DESIGN]** registrada no manifesto e na ficha do asset (espécie não é cânone).
- [ ] Rig 032 reaproveitado sem rig novo; ≤2.500 tris; glTF-Validator limpo.
- [ ] `idle_graze`/`walk_quad` sem deslizamento de casco; `flee_gallop` legível a 25 m sem virar borrão.
- [ ] Morte/remoção = fuga+fade, sem corpo/gore (captura de referência arquivada).
- [ ] Nenhum arquivo Quaternius no pacote; snapshot QAL arquivado como pendência.

## 9. Riscos, alternativas e pendências [NV]

- **[NV jurídico]** CC0 (página do pack 2021) × QAL vigente por kit — decisão jurídica escrita é pré-requisito para qualquer uso; default é original.
- **[NV]** comportamento de fuga/fade casa com a simulação (sem sistema de fauna no `Mundo` hoje) — depende de spike de cena 003.
- Alternativa: fauna só como cartões/impostores distantes (ver 130) se o custo de rig 032 atrasar o P0 do porco-do-mato (070–079).
