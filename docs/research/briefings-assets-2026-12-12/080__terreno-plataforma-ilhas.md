# 080 — Terreno / plataforma de ilhas (heightfield procedural)

> Briefing de asset — Insurgência, 2026-12-12. Base: `docs/research/2026-12-12-assets-insurgencia.md`
> (síntese, §1 transversal), GDD §§8 e 13, e `crates/cliente/src/main.rs` (procedural atual).
> **[EV]** = visto ao vivo na fonte, com URL. **[NV]** = não verificado; nunca tratar como fato.
> Triângulos/tamanhos de modelos dentro de zips de terceiros = **[NV auditoria]** pós-download.

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 080__terreno-plataforma-ilhas |
| Asset (pt-BR) | Plataforma de ilha — campo de alturas (*heightfield*, função que gera a superfície por grade de alturas) procedural, com platô de jogo |
| Categoria | ambiente |
| Onda de criação | bloco 080–095 |
| Prioridade | P0 |
| Depende de | 001 (direção de arte), 003 (manifesto/pipeline/QA) |
| Bloqueia | 081, 082, 084, 085, 086, 095; 087–094 (detalhes por rota) |
| Impacto no jogador | legibilidade de gameplay: define onde se anda, onde a ilha começa/termina e onde ficam os desafios |
| Esforço estimado | L — reescrever o gerador procedural atual com parâmetros por ilha e testes de escala; sem modelagem externa |
| Estado no repo hoje | existe procedural — `criar_terreno` (grade 16×10) e `criar_ilha` (topo em leque de 8 lados, talude para a base) em `crates/cliente/src/main.rs`; sem arquivo externo, sem textura/UV |

## 1. Objetivo e papel no jogo

O platô é o chão jogável das 12 ilhas do arquipélago (3 Superior + 3 Central + 5 Delta + 1 Central, GDD §8.1 `[HIPÓTESE]`). Ele sustenta visualmente os comandos da simulação — `mover`, `coletar_materiais`, construir barreiras/pontes, `propaganda`, `atacar_forte` — porque o avatar e os objetos são posicionados sobre esse topo. Cada ilha da Rota Superior tem papel distinto no platô (GDD §8.2): Floresta = centro de coleta e busca em raio de 120 m; Montanha = isolamento e neblina com terreno de leitura difícil; Vale `[HIPÓTESE]` = passagem estreita e vento.

Se ausente, o *fallback* (substituto provisório) é o gerador atual: 4 ilhas greybox (`ILHAS` em `crates/cliente/src/lib.rs`: Topo/Meio/Inferior/Central) que não distinguem Floresta/Montanha/Vale nem as demais rotas. O estado Latente da ilha (GDD §9.1) é lido sobre esta plataforma: névoa + PNJs neutros; a plataforma em si não muda de forma por estado — mudam cor/material de estado (briefing de marcadores) e neblina (083).

## 2. Direção

- **Silhueta (LOCK):** topo facetado legível, borda irregular determinística, sem textura obrigatória no MVP (GDD §13.2: greyboxing e baixa poligonalidade são decisão, não falta de acabamento). Cada ilha reconhecível por silhueta e cor, sem letreiro (GDD §13.2, `[HIPÓTESE]`).
- **Paleta por rota (LOCK, com glossário):** Floresta (Superior) = verde-água, terracota e cinza-pedra (GDD §13.3, `[HIPÓTESE]`); platô Montanha desloca para cinza-pedra dominante; Vale mantém verde-água com terra batida nas bordas. Cor nunca é o único código (ver §7).
- **Forma (LOCK):** facetas com normais próprias por triângulo (o cliente atual já faz isso com malha não-indexada + `compute_normals`, `main.rs`), platô plano o bastante para leitura de canalização/coleta no centro, bordas em talude tratadas no 081.
- **EXCLUDES:** sem magia/aura nas bordas; sem marca real; sem texto em imagem gerada; sem referência a artista vivo; sem “ilha flutuante fantástica” com brilho — o talude é terra/pedra, não cristal.

## 3. Entregáveis (lista fechada)

1. `terreno/plataforma_ilha.rs` (ou módulo equivalente no cliente) — gerador procedural parametrizado, funções puras testáveis, semente determinística por ilha (substituindo o `fator(x, z, sal)` ad-hoc atual por mistura inteira documentada).
2. Variante **platô-floresta**: centro plano amplo, leve depressão para fio de água (consumido pelo 082), borda irregular 8–12 lados.
3. Variante **platô-montanha**: centro menor, elevação em degraus na borda, platô de leitura para o espaço de desafio (as alavancas em si são o 042/102–105 — apenas cross-ref, fora deste briefing).
4. Variante **platô-vale**: faixa alongada/estreita, corredor de passagem legível de ponta a ponta.
5. Variante **platô-delta** (base reutilizável pelos 087–094): platô baixo, próximo do nível da água, com depressões para lâmina de pântano (082).
6. Parâmetros por ilha tabela-driven (nome, semente, raio/escala, altura do platô, número de lados): 3 perfis nomeados (Floresta, Montanha, Vale) + 1 perfil-base Delta; quantidades exatas por ilha final = **[NV]** até o mapa canônico de 12 ilhas existir (hoje são 4 nomes greybox).
7. Teste de determinismo: mesma semente ⇒ mesma malha (hash dos vértices estável em teste).
8. Página de referência visual: captura do cliente minimizado nos 3 perfis Superior, em escala nativa.

Não entregar: talude detalhado (081), água (082), vegetação/rochas (084/085), acessórios (086/095).

## 4. Especificações técnicas

- **Arquétipo da síntese:** `E` (shader/plano em código) — a plataforma nasce de código, não de GLB de terceiros; se um dia virar malha exportada, teto `C-Mod` ≤2.500 tris.
- **Formato Bevy 0.20.1:** malha gerada em runtime (`Mesh` + `StandardMaterial`, como hoje) **[EV local]**; GLB, se usado, único, sem Draco/meshopt/quantização/extensões de textura glTF — a tabela de extensões suportadas do `bevy_gltf` marca ❌ para `KHR_draco_mesh_compression`, `EXT_meshopt_compression`, `KHR_mesh_quantization`, `KHR_texture_basisu` **[EV]** https://docs.rs/bevy_gltf/latest/bevy_gltf/ — revalidar contra o pin exato `=0.20.1` no spike 003–007 (**[NV]** divergência latest × pinada).
- **Unidades — ponto crítico [NV]:** o cliente atual desenha em unidades de tela (`LIMITE_X=580`, `ALTURA_ILHA=18`, câmera em 760/540) e converte para metros da simulação a 100 px/m `[HIPÓTESE]` (`crates/cliente/src/lib.rs`). A escala final metros×unidades de mundo e a grade de resolução (hoje só 16×10 no terreno de fundo e 8 lados por ilha) são **[NV]** — decidir no spike de importação (003–007) antes de fixar números; este briefing não canoniza escala.
- **Determinismo (LOCK):** sem aleatoriedade de relógio; `BTreeMap`/ordem estável onde houver coleção; a semente por ilha entra no manifesto.
- **Textura:** nenhuma no MVP (GDD §13.2); se houver apoio de material, PNG autoral ≤2048² embutido em GLB ou KTX2 externo — decisão da síntese §0.3 **[EV síntese]**; decal de desgaste é dos briefings 170–177.
- **Colisão/nav:** a plataforma visual **não** é a verdade do movimento — quem manda é a simulação (estado atual projeta o avatar em `ALTURA_ILHA+3` fixo). Qualquer altura variável por vértice exige espelho de altura no cliente; tratar como **[NV]** até spike.

## 5. Caminho de produção

1. Manter o caminho procedural existente (zero MB de pacote) e parametrizá-lo — nenhum zip de terceiros é fonte deste asset.
2. Reescrever `ponto_terreno`/`borda_ilha`/`criar_ilha` como funções puras com parâmetros (semente, lados, perturbação, altura de topo/base), preservando o estilo flat-shaded atual.
3. Greybox = a malha atual; final = perfis Floresta/Montanha/Vale/Delta validados em captura.
4. Fontes de referência de leitura (não de modelo): regras de terreno/talude do GDD §§8–9 e paleta §13.3, ambas locais.

## 6. Licença e proveniência

- Obra original em código (repo FOSS): nenhuma licença de terceiro; registrar no manifesto (§11 da síntese) com `estado: greybox→final`, `autor`, `data_aquisicao` da entrega, `sha256` do arquivo-fonte quando houver binário.
- `COPYRIGHT.txt` do repo afirma “não há assets de terceiros” e já está desatualizado por causa da fonte OFL (síntese §0.2) — corrigir na implementação, não neste briefing.
- Pendências **[NV]**: escala metros×unidades; se texturas de apoio forem adotadas depois, snapshot datado da licença de cada fonte (CC0/BY/OFL aceitas; BY-SA/NC/ND fora do pacote, síntese §0.4).

## 7. Acessibilidade e localização

- Leitura de borda por forma, não só por cor: o contorno do platô e o talude (081) precisam ser distinguíveis por daltonismo (verde-água × terracota não pode ser o único sinal de “jogável × não-jogável”).
- Sem texto na malha; nomes de ilha vivem na HUD/mapa (briefings 200–218), com a mesma frase em legenda quando o estado mudar (Latente→Convertido).
- Escala 200% é requisito de UI (síntese §7.3), não deste asset; aqui o equivalente é a câmera não poder esconder a borda da ilha em zoom mínimo — **[NV]** validação em engine.

## 8. QA — critérios de aceitação

- [ ] Gerador determinístico: dois runs com a mesma semente produzem hash de vértices idêntico (teste automatizado).
- [ ] Os 3 perfis Superior + base Delta são reconhecíveis por silhueta em captura minimizada em resolução nativa, sem legenda.
- [ ] Centro do platô plano o suficiente para avatar/objetos não flutuarem nem enterrarem (inspeção visual; tolerância numérica **[NV]** até a escala ser fixada).
- [ ] Nenhum triângulo com normal zerada; facetas visíveis como no cliente atual.
- [ ] Manifesto atualizado; nenhum arquivo binário novo sem linha de proveniência.

## 9. Riscos, alternativas e pendências [NV]

- **Escala/espelho de altura [NV]:** se o platô ganhar altura variável real, o cliente precisa espelhar altura por posição ou o avatar desliza sobre o relevo errado — risco principal; *fallback* é manter platô plano com relevo só no talude (081).
- **Âncora da sim [NV]:** a síntese (§0.1) registra divergência entre o checkout local e `origin/dev` para constantes da sim; reconciliar a árvore antes de casar dimensões do platô com raios de desafio do GDD (ex.: 120 m da Floresta, §8.5).
- Alternativa rejeitada: mesh de ilha pronta de pacote CC0 como platô canônico — quebraria a legibilidade por semente/tabela e a divisão de responsabilidades com 081/082.
