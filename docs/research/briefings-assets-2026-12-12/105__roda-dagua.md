# 105 — Roda d'água (peça 3 do Aqueduto)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 105__roda-dagua |
| Asset (pt-BR) | Roda d'água do Aqueduto (peça solta → instalada, 3ª da ordem) |
| Categoria | prop |
| Onda de criação | bloco 100–110 (props P1 completos) |
| Prioridade | P1 |
| Depende de (IDs) | 102__aqueduto-canal-elevado (`socket_roda`, eixo em X) · 104__filtro-de-carvao (ordem bomba→filtro→roda) · bloco 003–007 (pipeline/manifesto/QA) |
| Bloqueia (IDs) | conclusão do desafio da Floresta (recompensa +4 Materiais/+3 Suprimentos/1 ponto de coleta, GDD §8.2) |
| Impacto no jogador | legibilidade de gameplay (fechamento visual do desafio; roda girando = "aqueduto restaurado") |
| Esforço estimado | M — roda Ø1,9 m/8 pás com pivô de eixo + suporte; referência CC0 ajuda proporção |
| Estado no repo hoje | ausente — nenhum visual no cliente procedural; só `assets/fonts/` existe em `assets/` **[EV local]** |

## 1. Objetivo e papel no jogo

Peça 3 (final) do **Restaurar o Aqueduto** (Floresta, GDD §8.2/§8.5): roda d'água
espalhada no raio de 120 m, instalada **por último** (ordem bomba→filtro→roda),
sob ataque animal; ao encaixar, o canal do 102 passa a correr água e o desafio
emite a recompensa. A roda (Ø1,9 m, 8 pás, eixo com pivô, respingos — síntese §3.3)
é o único elemento móvel grande do conjunto. Se ausente: greybox = disco sem pás —
não lê "roda d'água" nem "funcionando".

## 2. Direção (visual/sonora/de conteúdo)

Silhueta: roda de madeira úmida com 2 aros, 8 pás retas entre eles, eixo central de
madeira/ferro fosco apoiado em forquilha dupla; respingos só quando instalada+girando
(VFX do bloco 055–066, gatilho nomeado aqui). Paleta Floresta úmida. LOCKs: Ø1,9 m e
8 pás (síntese §3.3 **[EV — síntese]**); eixo horizontal em X no `socket_roda`;
mesma malha solta/instalada. EXCLUDES: roda de moinho medieval com casa de moinho,
pás metálicas modernas, magia/brilho na água, texto/marca real.

## 3. Entregáveis (lista fechada)

1. `roda_agua_solta.glb` — roda deitada/apoiada no ponto de spawn, eixo junto (peça transportável), pás secas.
2. `roda_agua_instalada.glb` — roda montada na forquilha do 102, eixo no pivô, pás úmidas.
3. `roda_agua_eixo.glb` — eixo+rolamentos como nó separado `eixo_roda` (pode vir embutido nomeado **[NV]** decidir na modelagem) p/ rotação por código.
4. Colisão: proxy do suporte (roda em si não colide; jogador não atravessa a forquilha) — código ou GLB.

Gatilho VFX (não é este asset): `vfx_respingo_roda` — anéis/respingo de lama d'água
(síntese §4) quando instalada e girando.

## 4. Especificações técnicas

- `.glb` glTF 2.0, Y-up, origem no centro do eixo p/ a roda; origem no solo p/ suporte **[NV]** unificar na modelagem e documentar no manifesto.
- ≤800 tris alvo (roda+suporte; parte móvel nomeada — síntese §3 alvo <2.000 p/ máquina, aqui menos) **[EV — síntese §3]**.
- Dimensões canônicas de arte: Ø1,9 m, 8 pás **[EV — síntese §3.3]**; largura entre aros ≈0,45 m **[NV proposta]**.
- Rotação procedural por código em torno de `eixo_roda`; sem clipe glTF até spike **[NV — síntese §13]**.
- Materiais PBR cor chapada; PNG ≤512² embutido opcional **[NV]**.

## 5. Caminho de produção

1. **Original em Blender** a partir da referência medida: modelo Kenney "Wooden Waterwheel" — GLB CC0 1.0, 600 tris, bbox 0,898 × 1,9 × 1,9 m, 40 KB, 1 malha/1 material/1 textura, **estático** (sem rig) **[EV — https://mint.gg/free-3d-models/wooden-waterwheel]** (página de espelho com fatos medidos do GLB e crédito "Model by Kenney"; fonte primária do pacote é kenney.nl — ver passo 3).
2. Referência OGA de mecanismo: "Medieval Waterpowered Sawmill" (Daniel Andersson) — CC0, `.blend`, roda com rig simples **[EV via índice — https://opengameart.org/content/medieval-waterpowered-sawmill]**; só proporção vão/eixo, tema serraria medieval é EXCLUDE.
3. Pacote primário Kenney (família à qual a roda pertence): página do kit/família em kenney.nl é a fonte de licença — **o arquivo específico "waterwheel" dentro do zip [NV]** nesta sessão (não baixar/auditar foi escopo); confirmar kit exato e nome interno antes de qualquer embarque, ou remodelar (caminho preferido).
4. Síntese manda gerar original (nenhum pacote cobre o conjunto do aqueduto, §1.2) **[EV — síntese]**: usar 600 tris/Ø1,9 m como régua de proporção, modelar próprio com forquilha+eixo brasileiros de campo.
5. Greybox: torus+8 caixas procedurais com pivô nomeado.

## 6. Licença e proveniência (ação obrigatória)

Se a malha Kenney for **embarcada** um dia: CC0-1.0 na fonte primária (kenney.nl/support:
"all game assets … are public domain licensed (CC0)", atribuição não requerida
**[EV — https://kenney.nl/support]**), snapshot datado da licença do **kit exato**
em `LICENSES/`, manifesto §11 completo por arquivo. Se for **remodelagem original**
(caminho deste briefing): registrar `licenca_spdx` própria e anotar referências
como consulta não-embarcada. OGA: CC0 **[EV — URL §5]** mas fetch 403 → snapshot
**[NV]**; nada OGA embarca sem canal permitido + auditoria. QAL/BY-SA/NC/ND = fora.

## 7. Acessibilidade e localização

Roda girando×parada é leitura por **movimento**, redundante com HUD pt-BR
"3 — roda d'água" + prompt de instalação. Respingo não é o único sinal (roda pode
girar sem partícula em máquina fraca — fallback §9). Escala 200% só UI; texto
nenhum na roda; glifos **[NV]** até auditoria de fontes.

## 8. QA — critérios de aceitação (checáveis)

- [ ] glTF-Validator limpo; Ø medido 1,9 m (±2 cm) e 8 pás contáveis em screenshot.
- [ ] ≤800 tris medido; pivô `eixo_roda` gira sem deslocar a forquilha (teste em engine).
- [ ] Encaixe no `socket_roda` do 102 sem interseção; folga do eixo ≤2 cm.
- [ ] Solta×instalada×girando distinguíveis a 15 m sem HUD.
- [ ] Manifesto + (snapshot CC0 do kit exato **ou** registro de remodelagem original) arquivados.

## 9. Riscos, alternativas e pendências [NV]

- Kit Kenney exato da roda + nome interno do arquivo **[NV]** — se a auditoria falhar, manter remodelagem original (já é o plano A).
- Rotação por código vs clipe **[NV]** até spike Bevy 0.20.1; fallback: rotação lenta contínua do nó `eixo_roda`.
- Se 600 tris da referência estourar com forquilha, cortar pás internas (8→8 visíveis, reduzir segmentos do aro) antes de subir o teto.
