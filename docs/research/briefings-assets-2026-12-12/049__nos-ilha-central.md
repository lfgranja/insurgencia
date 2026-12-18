# 049 — Nós da Ilha Central

| Campo | Valor |
|---|---|
| ID / arquivo | 049__nos-ilha-central |
| Asset (pt-BR) | Três Nós de Controle da Ilha Central (Produção, Comunicação, Segurança) + painel de Resistência |
| Categoria | ambiente |
| Onda de criação | bloco 040–051 |
| Prioridade | P0 (visual) — síntese §1.5 P0; §3.6 registra P1 (visual P0) [EV local] |
| Depende de (IDs) | 001, 003, 044 (linguagem segmentada), 042 (pré-requisitos de rota destravam a Central) |
| Bloqueia (IDs) | vitória por Autogestão na Ilha Central (visual), 051 (mastros dos Nós) |
| Impacto no jogador | legibilidade de gameplay/identidade (o objetivo final precisa ler-se como três frentes distintas) |
| Esforço estimado | L — 3 estruturas distintas originais + painel de 10 blocos; nenhum pacote verificado cobre os três [EV síntese §1.5] |
| Estado no repo hoje | existe procedural (cone roxo/dourado por conversão no cliente de `origin/dev`) |

## 1. Objetivo e papel no jogo

Ilha Central (GDD §8.5): converter os 3 Nós de Controle reduz a Resistência
Ideológica de 100 a 0; vitória é Autogestão, não destruição. No sim de
`origin/dev` [EV local]: `TOTAL_NOS=3`, `RESISTENCIA_INICIAL=100`,
`CONTRIBUICAO_NO=30` por nó (−90), `PULSO_FINAL=10`, `TICKS_PROPAGANDA_NO=600`
(20 s × 30 = 600 ✓), `TICKS_INATIVIDADE_NO=600`; entidade
`NoControle{id,posicao,convertido,propaganda_ticks,inativo_ticks}` — **sem PV**:
dano não converte, só torna inativo (GDD §8.5:433) [EV local]. Posições locais do
protótipo: (0,5;0), (1,5;0), (2,5;0) [EV local] — simplificação, não o mapa final.
Paleta da Ilha Central é proposta neutra de gesso (GDD §13.3, nota) [EV local].
Ausente o asset, o objetivo final é um cone colorido — ilegível como "três meios
de hegemonia a converter" (síntese §1.5) [EV local].

## 2. Direção (visual/sonora/de conteúdo)

Três estruturas materialmente distintas sobre base de gesso (anel/base circular com
3 encaixes é ambiente 087–094):
- **Produção:** motor/silo com volante (roda d'água/máquina a vapor simples);
- **Comunicação:** torre treliça + antena + painel;
- **Segurança:** bloco blindado + painel + grade.
Campos de cor por material de equipe só nas bandeiras (051) e no painel; estruturas
em gesso/grafite da paleta neutra. **LOCKS:** escala monumental mas não heróica
(GDD §13.5: sem salvador único; vitória não destrói — prédio da Sede intacto ao
fundo é ambiente); estados por malha (íntegro/inativo/convertido), nunca por aura.
**EXCLUDES:** torre que atira (GDD §9.1: sem torres), texto de propaganda legível
(painéis em branco/borrão — VFX/cartazes são 055–066/178–189), marca real, magia.

## 3. Entregáveis (lista fechada)

Por nó, 3 malhas de estado (separadas, sem morph):

- `no_producao_integro.glb` / `no_producao_inativo.glb` (volante parado, vapor cortado) / `no_producao_convertido.glb` (volante livre + faixa da Comuna trocável)
- `no_comunicacao_integro.glb` / `no_comunicacao_inativo.glb` (antena baixa/parada) / `no_comunicacao_convertido.glb`
- `no_seguranca_integro.glb` / `no_seguranca_inativo.glb` (grade fechada) / `no_seguranca_convertido.glb` (grade aberta + painel trocado)
- `no_resistencia_painel.glb` — painel de 10 blocos da Resistência (100→0, passo 10; bloco = peça repetida)
- `no_resistencia_bloco.glb` — bloco do painel (×10, aceso/apagado por material)
- espelho procedural greybox §13.2 (3 cones atuais substituídos por 3 silhuetas de primitivas)

## 4. Especificações técnicas

- GLB Y-up, metros, origem na base de cada nó; sem Draco/meshopt/quantização/textura-basisu [EV](https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/).
- Tris ≤ 2.000/nó (classe "máquina" da síntese §3) [EV local]; sem textura no MVP; PNG futuro ≤ 2048² [EV local].
- Pivôs: `pivo_volante` (Produção, rotação de cliente **[NV sim]**), `pivo_antena` (Comunicação), `pivo_grade` (Segurança), `socket_bandeira` (×1/nó → 051), `socket_painel`.
- **Limiares de estado — [NV sim] proposta:** sim expõe só `convertido: bool`, `propaganda_ticks` (0–600) e `inativo_ticks` (0–600) [EV local]. Mapeamento: `convertido`→convertido; `inativo_ticks>0`→inativo; senão→íntegro. Progresso de Propaganda contínuo é da VFX (055–066), não desta malha. Resistência: blocos acesos = `ceil(resistencia/10)` **[proposta]** — sim deriva a Resistência de nós convertidos (3×30 + pulso 10) [EV local]; painel lê o derivado, não um campo único **[NV exposição]**.
- Opaco; emissivo só em lâmpadas físicas dos painéis [EV](https://docs.rs/bevy_pbr/0.20.1/bevy_pbr/struct.StandardMaterial.html).

## 5. Caminho de produção

1. **Original procedural (obrigatório na prática):** síntese §1.5 registra que nenhum pacote primário verificado cobre os 3 Nós [EV local]. Modelar em Blender a partir de primitivas (volante=torus+raios; treliça=barras; blindado=caixa chanfrada) ou direto em código p/ greybox. GLB limpo [EV](https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/).
2. Referências CC0 de linguagem, sem copiar identidade: Kenney City Kit (Industrial) CC0 p/ tanques/chaminés [EV](https://kenney.nl/assets/city-kit-industrial); Kenney City Kit (Commercial) CC0 p/ prédios [EV](https://kenney.nl/assets/city-kit-commercial). Páginas via listagem da série City [EV](https://kenney.nl/assets/series:City). Tris/conteúdo interno de kits: **[NV]** até auditoria.
3. Buscas PT/DE por "nó de controle torre antena CC0 / Kontrollknoten Antenne" → primárias EN Kenney/OGA [EV 12/12/2026]; cobertura PT/DE **[NV]**.
4. Greybox: 3 silhuetas de primitivas distintas (roda, treliça, bloco) já no cliente.

## 6. Licença e proveniência (ação obrigatória)

- Original: manifesto §11.1 completo [EV local].
- Referências CC0: snapshot datado + hash antes de qualquer cópia (§11.2) [EV local]; Kenney CC0 sem atribuição [EV](https://kenney.nl/support).
- Proibido: importar modelo de torre militar/realista (diretriz antip-Paragon, GDD §13.1) [EV local].

## 7. Acessibilidade e localização

- Cada nó distinguível por **silhueta** (roda/treliça/bloco) mesmo em P&B; estado por posição de peças (volante parado, grade aberta) + painel numérico de blocos — daltonismo-safe (nunca só roxo→dourado atual).
- Sem texto legível nas estruturas; legenda de HUD p/ "Nó convertido/inativo".
- Escala 200%: silhuetas ≥4 m de altura **[proposta]** legíveis de qualquer ponto da ilha [NV teste].
- pt-BR no manifesto; gesso neutro não codifica facção (GDD §13.3 nota) [EV local].
- Cor de facção só via bandeiras do 051 no `socket_bandeira` — as estruturas não carregam texto novo.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 10 GLBs no glTF-Validator; tris ≤ 2.000/nó; pivôs conferem; `socket_bandeira` presente nos 3.
- [ ] Cliente `--minimizado`: dano sem Propaganda → inativo (600 ticks) e volta, **sem** converter; 600 ticks de Propaganda → convertido; painel perde 3 blocos por nó (30) e o pulso final zera (10) [EV local sim].
- [ ] Captura P&B: 3 silhuetas distintas sem HUD.
- [ ] Manifesto/hash/licença arquivados.

## 9. Riscos, alternativas e pendências [NV]

- **[NV sim]** Resistência como valor único exposto ao cliente e posições finais dos nós no mapa completo — hoje só protótipo local [EV local].
- **[NV]** Base circular com 3 encaixes e Sede ao fundo são ambiente (087–094); nós devem encaixar sem depender da base final.
- Risco de "torre de tiro" na leitura: se parecerem torres com armas, falha o GDD §9.1 — revisão de silhueta no QA.
- Alternativa: entregar primeiro as 3 silhuetas greybox + painel, polir malhas depois (P0 visual = silhueta legível).
