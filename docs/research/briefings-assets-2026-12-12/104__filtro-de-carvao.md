# 104 — Filtro de carvão (peça 2 do Aqueduto)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 104__filtro-de-carvao |
| Asset (pt-BR) | Filtro de carvão do Aqueduto (peça solta → instalada, 2ª da ordem) |
| Categoria | prop |
| Onda de criação | bloco 100–110 (props P1 completos) |
| Prioridade | P1 |
| Depende de (IDs) | 102__aqueduto-canal-elevado (`socket_filtro`) · 103__bomba-de-madeira (ordem bomba→filtro→roda) · bloco 003–007 (pipeline/manifesto/QA) |
| Bloqueia (IDs) | 105__roda-dagua (terceiro encaixe fecha o desafio da Floresta) |
| Impacto no jogador | legibilidade de gameplay (2º encaixe; carvão visível = "água filtrando" sem texto) |
| Esforço estimado | S — caçamba+carvão estáticos, sem pivôs; só 2 estados |
| Estado no repo hoje | ausente — nenhum visual no cliente procedural; só `assets/fonts/` existe em `assets/` **[EV local]** |

## 1. Objetivo e papel no jogo

Peça 2 do **Restaurar o Aqueduto** (Floresta, GDD §8.2/§8.5): filtro de carvão
espalhado no raio de 120 m, instalado **depois da bomba e antes da roda**
(ordem bomba→filtro→roda), sob ataque animal; recompensa fecha com +4 Materiais/
+3 Suprimentos/1 ponto de coleta. Visualmente é a caçamba com leito de carvão por
onde a água do canal passa entre a captação (103) e a roda (105). Se ausente:
greybox = caixa escura genérica — o jogador não distingue "faltou o filtro".

## 2. Direção (visual/sonora/de conteúdo)

Silhueta: caçamba de tábuas inclinada com grade na saída, leito de carvão preto
visível por cima (pedras facetadas), tampão/abertura lateral p/ trocar o leito.
Paleta Floresta (madeira úmida, carvão fosco quase preto, pedra). LOCKs: forma de
caixa quadrada (contrasta com berço redondo da bomba e forquilha da roda no 102);
carvão é geometria (pedras), não só textura escura — lê em silhueta. EXCLUDES:
filtro industrial metálico/rotulado, texto/marca, magia (água não sai azul brilhante).

## 3. Entregáveis (lista fechada)

1. `filtro_carvao_solto.glb` — caçamba no chão do ponto de spawn, carvão seco/menos úmido, grade fechada.
2. `filtro_carvao_instalado.glb` — assentado no `socket_filtro` do 102 no canal, carvão úmido (escurecido), grade aberta.
3. `filtro_carvao_leito.glb` — só o leito de carvão (nó nomeado `leito_carvao`) reutilizável nas 2 variantes; pode vir embutido **[NV]** decidir na modelagem.
4. Colisão: proxy da caçamba — código ou GLB (idem 101).

## 4. Especificações técnicas

- `.glb` glTF 2.0, Y-up, origem no centro da base, sem Draco/meshopt/quantização/extensões de textura **[EV — síntese §0.3]**.
- ≤500 tris (prop simples) **[EV — síntese §3]**; carvão facetado deve caber nesse teto (pedras low-poly instanciadas na malha, não partículas).
- Dimensões **[NV proposta]**: 1,4 × 1,0 m, altura 0,8 m; encaixe no berço quadrado do 102.
- Sem pivôs animados; única "animação" é o fluxo de água do canal (102, código) **[EV — síntese §1.1]**.
- Material PBR cor chapada (carvão/madeira) basta; PNG ≤512² embutido opcional **[NV]**.

## 5. Caminho de produção

1. **Original em Blender** — síntese §§1.2/3.3 manda gerar as peças do aqueduto (nenhum pacote cobre) **[EV — síntese]**.
2. Referência funcional distante (não embarcar): kkyqr City lista "estação de filtros" e "estação de tratamento de água" em água/saneamento **[EV — https://kkyqr.itch.io/low-poly-city-kit]**; são prédios de lote 2×2, arquivo interno **[NV]**, função ≠ forma da caçamba de campo.
3. Nenhuma página OGA de filtro de carvão foi verificada ao vivo nesta sessão **[NV]** — não inventar URL; se surgir candidata, auditar licença na página do detentor antes de qualquer uso.
4. Greybox: caixa+pilha de pedras procedurais.

## 6. Licença e proveniência (ação obrigatória)

Original do projeto → manifesto síntese §11 completo antes de `assets/`
(`id … verificacao{glTF-Validator, raster-QA, em-engine, aprovado_por}`).
Sem fonte de terceiro embarcada neste briefing; se kkyqr entrar um dia como
dressing: CC0-1.0 **[EV — https://kkyqr.itch.io/low-poly-city-kit]** + snapshot
datado em `LICENSES/` + linha no manifesto. QAL/BY-SA/NC/ND = fora do pacote.

## 7. Acessibilidade e localização

Identidade por forma (caçamba+carvão) e por posição na ordem 1→2→3 entalhada no
102; HUD pt-BR "2 — filtro de carvão" redundante. Daltonismo não afeta (carvão
preto × madeira, sem codificação por cor). Escala 200% de UI só no prompt/HUD;
texto nenhum na malha; glifos pt-BR **[NV]** até auditoria (síntese §7.1).

## 8. QA — critérios de aceitação (checáveis)

- [ ] glTF-Validator limpo; zero extensões proibidas.
- [ ] ≤500 tris medido (incl. leito de carvão).
- [ ] Encaixe no `socket_filtro` sem interseção (screenshot nativo `--minimizado`).
- [ ] Carvão legível como pilha de pedras a 10 m (sem zoom de textura).
- [ ] Manifesto + proveniência original arquivados.

## 9. Riscos, alternativas e pendências [NV]

- Carvão "úmido×seco" por variação de material pode exigir 2 materiais **[NV]** — fallback: mesma cor, diferença só na grade aberta/fechada.
- Área do leito pode saturar tris se facetado demais — reduzir pedras antes de estourar o teto de 500.
- Ordem errada (tentar instalar antes da bomba) é lógica do sim/HUD, não desta malha; nenhum estado "erro" modelado aqui.
