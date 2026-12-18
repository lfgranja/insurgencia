# 103 — Bomba de madeira (peça 1 do Aqueduto)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 103__bomba-de-madeira |
| Asset (pt-BR) | Bomba de madeira do Aqueduto (peça solta → instalada, 1ª da ordem) |
| Categoria | prop |
| Onda de criação | bloco 100–110 (props P1 completos) |
| Prioridade | P1 |
| Depende de (IDs) | 102__aqueduto-canal-elevado (`socket_bomba`) · bloco 003–007 (pipeline/manifesto/QA) |
| Bloqueia (IDs) | 104__filtro-de-carvao (ordem bomba→filtro→roda, GDD §8.5) |
| Impacto no jogador | legibilidade de gameplay (1º encaixe do desafio da Floresta; braço articulado sinaliza "instalada e funcionando") |
| Esforço estimado | M — corpo de madeira com 1 pivô (braço) e 2 estados + variação solta no chão |
| Estado no repo hoje | ausente — nenhum visual no cliente procedural; só `assets/fonts/` existe em `assets/` **[EV local]** |

## 1. Objetivo e papel no jogo

Peça 1 do desafio **Restaurar o Aqueduto** (Ilha da Floresta, GDD §8.2/§8.5): a bomba
de madeira **solta** nasce espalhada no raio de 120 m e só funciona instalada **primeiro**
na ordem bomba→filtro→roda, sob ataque animal. O braço com pivô é o sinal físico de
que está instalada (movimento de alavanca-balança que eleva a água p/ o canal do 102).
Se ausente: greybox = caixa com alavanca sem pivô nomeado — não lê "bombeando".

## 2. Direção (visual/sonora/de conteúdo)

Silhueta: caixa de tábuas com calha de entrada, braço longo de madeira úmida com
contrapeso de pedra no fim curto, bocal de saída rumo ao canal; base com encaixe
redondo que casa com o berço 1 do 102. Paleta Floresta (madeira escura úmida, ferro
fosco nos pinos). LOCKs: pivô único `eixo_braco` no centro da caixa; mesma silhueta
solta/instalada (só posição no mundo muda); sem água luminosa. EXCLUDES: bomba de
metal industrial moderna padronizada, fantasia/energia, texto/marca real, tema
medieval de serraria (referência é só mecanismo — ver §5).

## 3. Entregáveis (lista fechada)

1. `bomba_madeira_solta.glb` — peça no chão do ponto de spawn, braço em repouso encostado na caixa.
2. `bomba_madeira_instalada.glb` — mesma malha assentada no `socket_bomba` do 102, braço em balanço.
3. `bomba_madeira_braco.glb` — só o braço+contrapeso como nó separado p/ rotação por código em torno de `eixo_braco` (pode vir embutido nomeado nos GLBs 1–2 em vez de arquivo próprio **[NV]** decidir na modelagem).
4. Colisão: proxy da caixa (1,2 × 0,9 × 0,8 m **[NV proposta]**) — código ou GLB, como no 101.

Fora deste briefing: fluxo de água no canal (102, shader/código) e respingo na roda (105).

## 4. Especificações técnicas

- `.glb` glTF 2.0, Y-up, origem no centro da base, sem Draco/meshopt/quantização/extensões de textura **[EV — síntese §0.3]**.
- ≤500 tris (prop simples c/ parte móvel nomeada — síntese §1 classe D p/ partes móveis, §3 alvo <500) **[EV]**.
- Dimensões **[NV proposta de arte]**: caixa 1,2 × 0,8 m, altura 0,9 m, braço 2,2 m; curso do braço ±18° em torno de `eixo_braco` **[NV]** fechar com sensação de jogo.
- Rotação procedural por código (sem clipe) até spike Bevy 0.20.1 **[NV — síntese §13]**.
- Cor chapada/materiais PBR simples; textura PNG ≤512² embutida opcional **[EV §0.3]**.

## 5. Caminho de produção

1. **Original em Blender** (síntese §3.3/§1.2: gerar original — nenhum pacote primário cobre as peças do aqueduto) **[EV — síntese]**.
2. Referência de pivô, não de malha: OGA "Old waterpump" (Rattel) — CC0, `.blend` 589 Kb, "the handle can also be animated as it has the right origin point" **[EV via índice — https://opengameart.org/content/old-waterpump]**; consultar proporção do cabo/eixo, **não embarcar** (estilo/tema divergem da Floresta).
3. kkyqr City lista "bomba de água" (estação) e "caixa-d'água elevada" entre água/saneamento **[EV — https://kkyqr.itch.io/low-poly-city-kit]**, mas são infraestrutura urbana em lote 2×2 — referência de função apenas; arquivo interno **[NV]**.
4. Greybox: caixa+alavanca procedurais com pivô já nomeado no código.

## 6. Licença e proveniência (ação obrigatória)

Original do projeto → manifesto síntese §11 completo antes de `assets/`
(`id, caminho, tipo, estado, licenca_spdx, fonte_url, autor, data_aquisicao, sha256,
bytes, restricoes, tecnico{...}, verificacao{...}`). Referência OGA "Old waterpump":
CC0 na página **[EV — URL §5]**; fetch direto 403 nesta sessão → snapshot
de licença **[NV]**; como não se embarca a malha, pendência é só documental.
QAL/BY-SA/NC/ND = fora do pacote.

## 7. Acessibilidade e localização

Peça identificável por forma (braço longo+contrapeso) a distância; HUD textual
pt-BR "1 — bomba de madeira" acompanha o encaixe (número+forma, nunca só cor);
prompt de instalação legível a 200% de escala de UI. Nenhum texto na malha;
glifos pt-BR do HUD **[NV]** até auditoria de fontes (síntese §7.1).

## 8. QA — critérios de aceitação (checáveis)

- [ ] glTF-Validator limpo; zero extensões proibidas.
- [ ] ≤500 tris medido; pivô `eixo_braco` conferido em engine (braço gira sem transladar a caixa).
- [ ] Encaixe no `socket_bomba` do 102 sem interseção em screenshot nativo `--minimizado`.
- [ ] Silhueta solta×instalada distinguível a 15 m sem HUD.
- [ ] Manifesto + proveniência (original; referência não-embarcada anotada) arquivados.

## 9. Riscos, alternativas e pendências [NV]

- Curso/velocidade do balanço do braço **[NV]** — tuning de gameplay, não canon; decidir com o desafio da Floresta (animal sob ataque).
- Se o braço animado brigar com a câmera/escala, fallback: balanço de ±8° (quase estático) + vapor/pó **[NV]**.
- Zip OGA não auditado **[NV]** — se um dia se quiser a malha da "Old waterpump", reabrir por canal permitido e auditar arquivo a arquivo (síntese §13.4).
