# 033 — Clipes originais comuns (gás, coleta, panfleto, fala, troca)

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 033__clipes-originais-comuns |
| Asset (pt-BR) | Clipes originais que nenhuma biblioteca CC0 cobre |
| Categoria | personagem (animação original) |
| Onda de criação | bloco 030–035 |
| Prioridade | P0 |
| Depende de (IDs) | 030, 031 |
| Bloqueia (IDs) | 070–076 |
| Impacto no jogador | legibilidade de gameplay (expulsão por gás, canalização de coleta e conversão leem-se no corpo) |
| Esforço estimado | L — 7 clipes autorados sobre RI-HUM-01, com eventos de impacto |
| Estado no repo hoje | ausente (gás/coleta/propaganda existem só como estado na sim/HUD-texto, sem corpo animado) |

## 1. Objetivo e papel no jogo

Clipes obrigatoriamente originais (síntese §2.1), disparados por eventos do `Mundo`/espelho local: `cough_recoil` + `stumble_back` na expulsão por gás lacrimogêneo (sincronia falhada, 3 s de dano contínuo e expulsão); `collect_channel` na coleta (estado `coletando`); `leaflet_throw`/`leaflet_distribute` na Propaganda/conversão de Súdito; `talk_loop`/`negotiate_trade` em negociação. Sem eles, o jogador vê o avatar parado recebendo efeito invisível — falha de legibilidade dos desafios P0. Fallback *greybox*: pictograma de estado na HUD sobre o avatar estático.

## 2. Direção

Corpo de trabalho sob pressão real: tosse é recuo curto com mão ao rosto (sem careta cômica), tropeço é perda de equilíbrio para trás. LOCKS: *in-place*, nomes ASCII abaixo, eventos de animação no quadro de contato (arremesso, agarrar material). EXCLUDES: sem gore, sem "poder" visual; gás é aerossol baixo material (VFX 055–066), o corpo só recua/tosse — §13.5 sem heroificação (ninguém é punido em close cômico).

## 3. Entregáveis (lista fechada)

Arquivo `anim_originais_ri_hum_01.glb`, um clipe por linha:

- `cough_recoil` — tosse com recuo, loop curto 3× (cobre os 3 s do gás);
- `stumble_back` — tropeço para trás + recuperação (one-shot da expulsão);
- `collect_channel` — canalização de coleta ajoelhado/inclinado, loop;
- `leaflet_throw` — arremesso de panfletos (um gesto, one-shot);
- `leaflet_distribute` — distribuir de mão em mão, loop (Súdito convertido);
- `talk_loop` — conversa gestual neutra, loop;
- `negotiate_trade` — gesto de troca/peso na mão, loop curto.

## 4. Especificações técnicas

- Mesmo contrato GLB/Bevy de 031: clipes nomeados acessíveis por `AnimationGraph::from_clips` + `named_animations` **[EV]** https://docs.rs/crate/bevy/latest/source/examples/animation/animated_mesh_control.rs ; eventos por alvo/tempo no clipe **[EV]** https://docs.rs/crate/bevy/latest/source/examples/animation/animated_mesh_events.rs (exemplo oficial 0.20.1: `add_event_to_target` com tempo) — uso para o quadro do arremesso/tosse: **[NV]** confirmar comportamento na 0.20.1 pinada no spike 003.
- Autoria/exportação: ações separadas por trilha NLA → um clipe glTF cada **[EV]** https://docs.blender.org/manual/en/latest/addons/scene_gltf2.html (pt-BR **[EV]** https://docs.blender.org/manual/pt/5.1/addons/import_export/scene_gltf2.html ; fr-FR **[EV]** https://docs.blender.org/manual/fr/5.0/addons/import_export/scene_gltf2.html ).
- Durações-alvo (proposta de arte, **[NV]** medição): `leaflet_throw` ≈ 0,5 s (execução da Propaganda, GDD §10.2-W); `cough_recoil` cobre 3 s em repetição; `collect_channel` loop enquanto `coletando`.

## 5. Caminho de produção

1. Bloquear poses-chave no Blender sobre RI-HUM-01 (030); 2. refinar com o manequim de 030; 3. exportar `anim_originais_ri_hum_01.glb` (deform bones only, influências = 4 **[EV]** manual acima); 4. ligar eventos de clipe no cliente (quadro de contato). Nada de retarget aqui: é autoria sobre o esqueleto canônico. *Greybox*: poses estáticas via `interact` (031); *final*: os 7 clipes.

## 6. Licença e proveniência

Originais do projeto (autoria registrada no manifesto, síntese §11): **[NV]** até linha com autor/data/hash; cessão FOSS escrita se houver encomenda. Referências de movimento (vídeo de tosse real, gestos de coleta) são estudo interno, nunca incorporadas como arquivo. KayKit/Kenney não cobrem estes gestos — por isso não há fonte CC0 a arquivar neste ID (fontes CC0 vivem em 031). Quaternius/Mixamo/Unity: fora (§6 de 031).

## 7. Acessibilidade e localização

Sinais corporais redundantes com legenda/HUD (síntese §5.2: `[gás lacrimogêneo — tossindo]`): desligar som/animação não remove a informação. `stumble_back` não pode ser a única leitura da expulsão — marcador de estado acompanha.

## 8. QA — aceitação

- [ ] 7 nomes ASCII exatos; loops sem salto; raiz sem translação (`stumble_back` recua por pose, posição segue do `Mundo`);
- [ ] evento de clipe no quadro de contato de `leaflet_throw` (queda de papel sincroniza com VFX de propaganda, bloco 055–066);
- [ ] `cough_recoil` legível em silhueta a distância de câmera de jogo (teste visual em escala nativa);
- [ ] sem interpenetração mão–rosto em `cough_recoil` nas escalas 1,55–1,85 m (034);
- [ ] validador Khronos limpo.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** eventos de animação na 0.20.1 pinada (síntese §13.2) — se falharem, o contato é disparado por tempo de estado no espelho local.
- Risco de `collect_channel` colidir com `dig_work` (031) visualmente: diferenciar pela ferramenta/silhueta (agachar + saco) e validar em 034; fallback é usar `dig_work`+VFX.
- Âncora (§0.1 da síntese) trava constantes de sincronia/gás definitivas — durações finais só após reconciliação.
