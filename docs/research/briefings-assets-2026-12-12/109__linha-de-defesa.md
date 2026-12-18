# 109 — Linha de Defesa (Ultimate do Guerreiro)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 109__linha-de-defesa |
| Asset (pt-BR) | Linha de Defesa: fileira de escudos-piquete fincada (Ultimate do Guerreiro) |
| Categoria | prop |
| Onda de criação | bloco 100–110 (props P1 completos) |
| Prioridade | P1 |
| Depende de (IDs) | bloco 070–079 (função Guerreiro + animação `plant_line`) · escudo-piquete do Guerreiro (bloco 070–079) · bloco 003–007 (pipeline/manifesto/QA) |
| Bloqueia (IDs) | leitura visual da tarefa Defender Barricada (Greve, 10 s) quando a Ultimate protege o Artesão |
| Impacto no jogador | legibilidade de gameplay (barreira física de 8 m reconhecível; "+20% atrás" precisa de leitura espacial) |
| Esforço estimado | M — fileira modular de escudos c/ subida sequencial; reaproveita geometria do escudo-piquete |
| Estado no repo hoje | ausente — nenhum visual no cliente procedural; só `assets/fonts/` existe em `assets/` **[EV local]** |

## 1. Objetivo e papel no jogo

**R — Linha de Defesa** (GDD §10.6, Guerreiro): canalização 1 s, linha de 8 m por
**8 s**, sem dano, +20% de resistência p/ aliados atrás; custo 45 Fôlego + 15 Materiais,
recarga 105 s **[HIPÓTESE]** nos valores. Síntese §3.1: "estacas sobem em sequência,
linha 8 m/8 s — **visual de escudos fileira, não energia**", P1. Distinção canônica:
não confundir com Defender Barricada (tarefa da Greve, 10 s). Se ausente: greybox =
parede invisível/energia — viola o Pilar II (sem magia) e perde a leitura "atrás da
linha estou protegido".

## 2. Direção (visual/sonora/de conteúdo)

Silhueta: 8 escudos-piquete retangulares (não medievais) de tábuas/composto, fincados
em sequência um a um (esquerda→direita) com estaca curta, formando parede contínua de
8 m; faixa de equipe na borda superior (geometria/cor redundante). Paleta: madeira/
chapa por facção (Comuna tábuas × Corporação liso — síntese §2.3). LOCKs: 8 escudos de
1 m; sobem em sequência; somem por queda sincronizada ao fim dos 8 s (TTL da habilidade,
não da malha). EXCLUDES: parede de energia/escudo de bolha, muralha de castelo, escudo
medieval heráldico, texto/marca real.

## 3. Entregáveis (lista fechada)

1. `linha_defesa_fileira.glb` — os 8 escudos fincados, parede completa de 8 m.
2. `linha_defesa_subindo.glb` — primeiros 3 escudos erguidos, resto ainda no solo (frame da sequência de subida).
3. `linha_defesa_caindo.glb` — fileira tombando para a frente (expiração dos 8 s).
4. `linha_defesa_escudo_unico.glb` — 1 escudo-piquete isolado reutilizável (módulo da fileira e do Guerreiro).
5. Colisão: linha de 8 m × 1,1 m — código **[NV]** (por isso a malha é fina; não embarcar proxy).

Animação da subida: sequencial por código (sobe escudo_N a cada ~0,12 s **[NV proposta]** dentro da execução de 1 s) — sem depender de clipe até spike.

## 4. Especificações técnicas

- `.glb` glTF 2.0, Y-up, origem no solo sob o escudo 1; nós `escudo_1`…`escudo_8` com pivô na base p/ subir/tombar por código.
- ≤500 tris por escudo; fileira ≤4.000 tris contando 8× (ou instância repetida — medir o GLB final) **[EV tetos síntese §§1/3]**.
- Dimensões **[HIPÓTESE GDD]**: linha 8 m, altura ≈1,1 m (escudo de piquete) **[NV]** fechar com o prop do Guerreiro (bloco 070–079).
- Sem Draco/meshopt/quantização/extensões de textura **[EV — síntese §0.3]**; textura PNG ≤512² embutida opcional **[NV]**.
- Lado "protegido" indicado por **faixa no solo** fora da malha? — ícone/HUD de outro bloco; esta malha não leva seta (evitar poluição) **[NV decisão]**.

## 5. Caminho de produção

1. **Original**, derivando do escudo-piquete do Guerreiro (bloco 070–079, geometria própria Comuna×Corporação — síntese §2.3) **[EV — síntese]**; montar 8 instâncias nomeadas em Blender.
2. Nenhum pacote verificado traz "linha de escudos de piquete" contemporânea **[NV]** — não forçar encaixe de kit medieval (excluído pela direção).
3. Greybox: 8 caixas procedurais subindo em sequência (já valida a linguagem).

## 6. Licença e proveniência (ação obrigatória)

Original do projeto (incl. reaproveito interno do escudo do Guerreiro, que é do próprio
projeto) → manifesto síntese §11 por arquivo antes de `assets/`. Sem fonte de terceiro
neste briefing; figura de escudo genérica de kit, se surgir, exige CC0 verificado na
página do detentor + snapshot + manifesto (QAL/BY-SA/NC/ND = fora).

## 7. Acessibilidade e localização

"Protegido" lido por posição espacial à linha (forma), nunca só por cor da faixa;
HUD pt-BR "[Linha de Defesa — 8 m]" com contagem regressiva redundante. Escala 200%
só UI. Glifos **[NV]** até auditoria. Sem texto na malha.

## 8. QA — critérios de aceitação (checáveis)

- [ ] glTF-Validator limpo; fileira medida 8,0 m (±10 cm) de ponta a ponta.
- [ ] Subida sequencial conferida em engine (escudo_1→8 sem pular nem afundar >2 cm no solo).
- [ ] Screenshot nativo (`--minimizado`): fileira legível como **escudos**, não como muro/energia.
- [ ] Queda sincronizada à expiração (8 s **[HIPÓTESE]**) — teste com timer do sim, não com relógio da malha.
- [ ] Manifesto + proveniência arquivados.

## 9. Riscos, alternativas e pendências [NV]

- Valores da Ultimate são **[HIPÓTESE]** (45/15, 8 m/8 s, +20%) — malha tolera 6–10 escudos sem remodelar (instâncias).
- Depende da pose `plant_line` do Guerreiro (bloco 070–079) p/ a canalização de 1 s casar com a subida **[NV]**; fallback: subida automática sem pose.
- Se o escudo-piquete do Guerreiro atrasar, este asset vira simples de primitivas e é substituído depois (mesmos pivôs).
