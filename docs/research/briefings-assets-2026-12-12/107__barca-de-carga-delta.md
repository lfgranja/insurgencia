# 107 — Barca de carga do Delta (casco chato com toldo)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 107__barca-de-carga-delta |
| Asset (pt-BR) | Barca chata de carga/travessia com toldo (Delta-3) |
| Categoria | prop |
| Onda de criação | bloco 100–110 (props P1 completos) |
| Prioridade | P0 (síntese §1.4) |
| Depende de (IDs) | bloco 087–094 (ambiente Delta: água/margens/trapiche) · bloco 003–007 (pipeline/manifesto/QA) |
| Bloqueia (IDs) | travessia/logística de Delta-3 e testes da Ponte Provisória como atalho alternativo (GDD §8.4) |
| Impacto no jogador | legibilidade de gameplay (veículo de travessia reconhecível; rota de carga do Delta) |
| Esforço estimado | M — casco chato simples + toldo em varais; sem vela/mastro |
| Estado no repo hoje | ausente — nenhum visual no cliente procedural; só `assets/fonts/` existe em `assets/` **[EV local]** |

## 1. Objetivo e papel no jogo

Delta-3 (Ilha da Barca, GDD §8.4) é logística/travessia: o Artesão constrói a Ponte
Provisória (atalho de 8 s por 45 s) e a barca é a outra forma de cruzar o delta com
carga — "barca de carga/travessia c/ toldo (Delta-3)", **P0**, produção "original
sobre casco Kenney (sem tema pirata)" (síntese §1.4). O jogador embarca/conduz ou
intercepta a travessia; toldo protege a carga, casco chato encalha na lama rasa do
Delta. Se ausente: greybox = prancha flutuante — não lê "barca de carga".

## 2. Direção (visual/sonora/de conteúdo)

Silhueta: **casco chato retangular de tábuas** (fundo plano, proa/popa quadradas
levemente levantadas), bordas baixas, toldo de lona sobre 4 varais cobrindo a carga,
remo de governo na popa, carga de sacos/caixotes sob o toldo. Paleta Delta (madeira
escura úmida, lona bege, lama). LOCKs: fundo chato (encalha, não navega em alto-mar);
toldo sempre presente; sem mastro/vela. EXCLUDES (**sem tema pirata** — instrução do
briefing e síntese §1.4): vela/mastro pirata, bandeira preta/caveira, canhões,
pau-de-arara de navio, casco curvo de iate/barco de pesca turístico, texto/marca real.

## 3. Entregáveis (lista fechada)

1. `barca_delta_vazia.glb` — casco chato limpo, toldo armado, remo na popa.
2. `barca_delta_cheia.glb` — idem com carga de sacos+caixotes sob o toldo.
3. `barca_delta_encalhada.glb` — leve inclinação (±3° **[NV proposta]**), proa na lama, toldo amassado de um lado (estado de dano/encalhe).
4. `barca_delta_toldo.glb` — só o toldo+varais como nó/arquivo substituível **[NV]** decidir na modelagem (variante por material de equipe).
5. Colisão/flutuação: proxy do casco — código (flutuação procedural) ou GLB.

## 4. Especificações técnicas

- `.glb` glTF 2.0, Y-up, origem na linha d'água sob o centro; sem Draco/meshopt/quantização/extensões de textura **[EV — síntese §0.3]**.
- ≤1.500 tris alvo (prop grande simples; referência kkyqr ≤1.500/modelo **[EV — https://kkyqr.itch.io/low-poly-city-kit]**) **[NV]** medir no GLB final.
- Dimensões **[NV proposta]**: 4,5 × 1,8 m, borda 0,45 m, toldo a 1,9 m — fechar com largura útil do canal do Delta (bloco 087–094).
- Flutuação/oscilação por código (sem clipe) até spike **[NV — síntese §13]**; inclinação de encalhe é malha separada, não deformação em runtime.
- Textura PNG ≤1024² embutida (tábua úmida/lona) **[EV tetos síntese §11]**.

## 5. Caminho de produção

1. **Original sobre casco Kenney** (síntese §1.4) — modelar em Blender reusando linguagem low-poly dos kits Kenney; **qual arquivo Kenney de casco/barco serve de base [NV]** nesta sessão (página específica/nomes internos não auditados) — auditar em kenney.nl antes de embarcar qualquer GLB, ou modelar 100% original (plano A deste briefing).
2. Referências kkyqr (lista da página): "pequeno barco de pesca a motor", "canoa de madeira de pescador", "trapiche (píer curto)" **[EV — https://kkyqr.itch.io/low-poly-city-kit]** — servem p/ escala de trapiche/canoa do entorno, **não** são a barca (casco/zona/rubro errados); arquivos internos **[NV]**.
3. Greybox: caixa oca procedural flutuando no canal.

## 6. Licença e proveniência (ação obrigatória)

Original (plano A) → manifesto síntese §11 completo antes de `assets/`. Se casco
Kenney entrar: CC0-1.0 verificado na página do kit **[EV via https://kenney.nl/support]**
+ snapshot datado da licença **do kit exato** em `LICENSES/` + linha no manifesto;
nome interno do arquivo no zip = **[NV]** até auditoria. Imagens da página kkyqr
não licenciam malha alguma por si — só a licença da página do kit (CC0) **[EV]**,
com arquivo interno igualmente **[NV]**. QAL/BY-SA/NC/ND = fora.

## 7. Acessibilidade e localização

Barca vazia×cheia×encalhada lida por forma (toldo+carga/inclinação), sem cor;
HUD pt-BR "[barca de carga — Delta-3]" redundante. Nenhum texto/símbolo pirata na
malha; bandeira, se houver, é de facção (outro ID) e nunca preta de pirata.
Escala 200% só UI; glifos **[NV]** até auditoria.

## 8. QA — critérios de aceitação (checáveis)

- [ ] glTF-Validator limpo; zero extensões proibidas.
- [ ] ≤1.500 tris medido; fundo chato conferido (vista inferior/screenshot de encalhe).
- [ ] Flutuação por código: sem atravessar o fundo do canal a 0,3 m de profundidade **[NV]** referência de teste.
- [ ] Checklist anti-pirata: sem vela/mastro/canhão/bandeira preta (revisão visual registrada).
- [ ] Manifesto + proveniência arquivados antes de `assets/`.

## 9. Riscos, alternativas e pendências [NV]

- Kit Kenney de casco exato **[NV]** — se a auditoria não achar casco chato aproveitável, o original puro já cobre (custo é modelagem, não bloqueio).
- Propulsão (rema empurrando / motor / correnteza) é gameplay do Delta **[NV]** — malha pronta p/ qualquer uma (remo decorativo não trava a escolha).
- Largura do canal pode exigir barca menor — escalar a malha inteira (não deformar o casco).
