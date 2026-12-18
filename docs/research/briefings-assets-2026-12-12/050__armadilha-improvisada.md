# 050 — Armadilha Improvisada

| Campo | Valor |
|---|---|
| ID / arquivo | 050__armadilha-improvisada |
| Asset (pt-BR) | Armadilha improvisada do Artesão (E) — armada, em arme e disparada |
| Categoria | prop |
| Onda de criação | bloco 040–051 |
| Prioridade | P0 |
| Depende de (IDs) | 001, 003 |
| Bloqueia (IDs) | 089, 090 (Delta — proteção de pontos de coleta) |
| Impacto no jogador | legibilidade de gameplay (ameaça invisível precisa ler-se como "armada" sem entregar tudo) |
| Esforço estimado | S — mandíbulas+prato+disco de camuflagem, 3 estados por pivôs/malhas |
| Estado no repo hoje | existe procedural (cone cinza no cliente de `origin/dev`) |

## 1. Objetivo e papel no jogo

Armadilha Improvisada do Artesão (E, GDD §10.3:588): artefato terrestre de 1 m de
raio, imobiliza 2 s, dura 60 s, máximo 3 ativas, custo 25 Fôlego + 5 Materiais,
alcance 3 m, recarga 14 s `[HIPÓTESE]`; aliados não ativam; protege pontos de
coleta e intercepta rotas no Delta. No sim de `origin/dev` [EV local]:
`CUSTO_ARMADILHA_FOLEGO=25`, `CUSTO_ARMADILHA_MATERIAIS=5`, `ALCANCE_ARMADILHA_M=3.0`,
`TICKS_ARMAR_ARMADILHA=30` (1 s), `RAIO_ARMADILHA_M=1.0`,
`TICKS_IMOBILIZACAO_ARMADILHA=60` (2 s), `TICKS_DURACAO_ARMADILHA=1800` (60 s),
`MAX_ARMADILHAS_POR_JOGADOR=3`, `RECARGA_ARMADILHA_TICKS=420` (14 s); entidade
`Armadilha{id,dono,posicao,ticks_armar,ticks_restantes}`. Ao disparar ou expirar,
a entidade é **removida** (one-shot) [EV local] — "disparada" é transitório de
cliente, não estado persistente do sim **[NV sim]**.

## 2. Direção (visual/sonora/de conteúdo)

Armadilha de mola improvisada com madeira/metal reaproveitados: duas mandíbulas
dentadas baixas, prato central, disco de camuflagem (terra/folhas) Ø2 m que esconde
o miolo sem esconder o aviso — o jogador aliado lê o contorno; o inimigo lê
"tividade suspeita", nunca texto. Paleta de terra por rota. **LOCKS:** footprint
Ø2 m de camuflagem com raio de disparo de 1 m (anel interno) constantes.
**EXCLUDES:** armadilha de urso realista/gore, espinhos mágicos, mina explosiva
(sem dano — só imobiliza, GDD §10.3), texto/marca, brilho.

## 3. Entregáveis (lista fechada)

- `armadilha_base.glb` — armação + prato + mola (comum)
- `armadilha_mandibula.glb` — peça de mandíbula (×2 espelhadas, `pivo_mandibula_*`)
- `armadilha_camuflagem.glb` — disco Ø2 m de terra/folhas (malha separada; some ao disparar)
- estados por pivôs/malha trocada:
  - em arme (`ticks_armar>0`): mandíbulas semiabertas subindo — **[proposta]** de cliente
  - armada: mandíbulas abertas rente ao chão + camuflagem posta
  - disparada: mandíbulas fechadas (snap ~0,08 s **[proposta da síntese §3.2]** [EV local], não do sim) — transitória antes do despawn
- espelho procedural greybox §13.2 (cone atual → disco + duas caixas)

## 4. Especificações técnicas

- GLB Y-up, metros, origem no centro do prato; sem Draco/meshopt/quantização [EV](https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/).
- Pivôs: `pivo_prato`, `pivo_mandibula_a`, `pivo_mandibula_b`, `socket_camuflagem`.
- Tris ≤ 400; sem textura no MVP; camuflagem opaca (sem alpha-to-coverage de folhas — caro [NV]) [EV](https://docs.rs/bevy_material/0.20.1/bevy_material/enum.AlphaMode.html).
- **Mapeamento ↔ sim:** `ticks_armar` 30→0 = em arme→armada [EV local]; disparo/expiração = remoção — malha "disparada" só com linger de cliente **[NV sim]**. Dano visual: **não há PV** na armadilha — nenhum limiar de dano se aplica (diferente de 040/041); expiração por tempo (1800) é lida por murchamento da camuflagem **[proposta]**.
- Aliado não dispara [EV local]: camuflagem pode ganhar reforço de cor p/ aliados só por material de cliente **[NV]** — a malha é a mesma.

## 5. Caminho de produção

1. **Original procedural (preferido):** mandíbulas como caixas chanfradas + dentes em cunha, em Blender/primitivas; camuflagem como disco irregular. GLB limpo.
2. Referências CC0 de forma: OGA "Modular Dungeon 2 — 3D Models" (CC0; inclui coleção de armadilhas básicas e caixotes, modelos sem textura) [EV](https://opengameart.org/content/modular-dungeon-2-3d-models). Fetch OGA 403 [EV]; internos **[NV]**. Kenney (série City) CC0 só p/ mobiliário vizinho [EV](https://kenney.nl/assets/series:City).
3. Buscas PT ("armadilha de mola 3D CC0")/DE ("Falle Bärenfalle 3D Modell CC0") ao vivo → primárias EN OGA/Kenney [EV 12/12/2026]; nenhuma armadilha de mola rústica pronta localizada — produção original justificada **[NV cobertura]**.
4. Greybox: disco + mandíbulas de caixa já no cliente, com snap por rotação de pivô.

## 6. Licença e proveniência (ação obrigatória)

- Original: manifesto §11.1 [EV local].
- CC0 (se recortar peça): snapshot datado da licença + hash antes da cópia (§11.2) [EV local].
- Não usar modelo de armadilha de urso realista fotografado (direção §2 + proveniência duvidosa) — só geometria estilizada própria.

## 7. Acessibilidade e localização

- Leitura por forma (mandíbulas/prato) sob camuflagem parcial; nunca texto/alerta colorido-só.
- Snap visual acompanhado de legenda `[armadilha disparada]` (síntese §5.2) [EV local] — asset sem texto.
- Escala 200%/minimapa: disco Ø2 m vira ponto de cor neutra **[proposta]** [NV teste].
- pt-BR no manifesto; "armadilha improvisada" é termo do GDD §10.3 (sem glossário estrangeiro).

## 8. QA — critérios de aceitação (checáveis)

- [ ] GLBs validados; tris ≤ 400; pivôs conferem; mandíbulas não interpenetram o prato em 0°/fechada.
- [ ] Cliente `--minimizado`: arme 30 ticks → armada; inimigo a ≤1 m → snap + imobilização 60 ticks no alvo; aliado atravessa sem disparar; expira em 1800 ticks [EV local sim].
- [ ] Captura: armada vs. disparada distinguíveis em P&B.
- [ ] Manifesto/hash arquivados.

## 9. Riscos, alternativas e pendências [NV]

- **[NV sim]** Snap de 0,08 s e murchamento por expiração são proposta/correografia; o sim só remove a entidade.
- **[NV]** Camuflagem que esconde demais vira leitura injusta (pay-to-perceive) — calibrar opacidade/contraste da camuflagem em engine com daltonismo e 200% de escala.
- **[NV sim]** Rede como alternativa do GDD ("armadilha de urso ou rede") não está no sim (só entidade única) — não modelar variante-rede sem sistema.
- Alternativa: se o snap ler mal, manter mandíbulas sempre visíveis e camuflagem só contorno (disco vazado).
