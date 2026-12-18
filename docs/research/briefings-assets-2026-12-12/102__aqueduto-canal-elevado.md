# 102 — Aqueduto: canal elevado (estrutura)

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 102__aqueduto-canal-elevado |
| Asset (pt-BR) | Aqueduto — canal elevado com arcos e pilares (estrutura fixa da Ilha da Floresta) |
| Categoria | ambiente |
| Onda de criação | bloco 100–110 (props P1 completos) |
| Prioridade | P0 (ambiente do slice jogável; síntese §1.2) |
| Depende de (IDs) | bloco 080–086 (ambiente transversal: plataformas/rios/cachoeira) · bloco 003–007 (pipeline/manifesto/QA) · 103, 104, 105 (sockets das três peças) |
| Bloqueia (IDs) | 103__bomba-de-madeira · 104__filtro-de-carvao · 105__roda-dagua (locais de instalação) |
| Impacto no jogador | legibilidade de gameplay (rota do desafio da Floresta legível; ordem bomba→filtro→roda ancorada na estrutura) |
| Esforço estimado | L — estrutura modular longa (arcos/pilares repetíveis) + sockets alinhados às 3 peças |
| Estado no repo hoje | ausente — nenhum visual no cliente procedural; só `assets/fonts/` existe em `assets/` **[EV local]** |

## 1. Objetivo e papel no jogo

Na Ilha da Floresta (Rota Superior, GDD §8.2/§8.5) o desafio é **Restaurar o
Aqueduto**: 3 peças espalhadas em raio de 120 m, instaladas **na ordem bomba →
filtro → roda, sob ataque animal** (4 animais selvagens); recompensa +4 Materiais,
+3 Suprimentos e 1 ponto de coleta. O canal elevado é a estrutura fixa que recebe as
peças (103 bomba na captação, 104 filtro no trecho médio, 105 roda no trecho final)
e conduz a água até a caixa/ponto de coleta. Sem ele: greybox = calha de primitivas
sem arcos nem sockets — o jogador não sabe onde cada peça encaixa nem em que ordem.

## 2. Direção (visual/sonora/de conteúdo)

Silhueta: canal de madeira/pedra sobre arcaria baixa — pilares de pedra singelos,
arcos de madeira aparafusada, calha em U com água escura rasa; 3 berços vazios
(bases com encaixe geométrico distinto por peça: berço redondo p/ bomba, caixa
quadrada p/ filtro, forquilha dupla p/ eixo da roda). Paleta Floresta: pedra cinza-quente,
madeira úmida escura; água sem brilho mágico (reflexo de sol apenas). LOCKs: ordem
espacial captação→filtro→roda ao longo do canal; berços com forma diferente entre si
(forma, não só cor); Y-up, origem no solo sob o pilar central. EXCLUDES: aqueduto
romano monumental/pedra lavrada de templo, magia (sem água luminosa), texto/marca real.

## 3. Entregáveis (lista fechada)

1. `aqueduto_canal_vazio.glb` — canal completo sem peças: 3 berços vazios marcados por forma (challenge não iniciado).
2. `aqueduto_canal_bomba.glb` — berço 1 ocupado (estado visual pós-103; sem a bomba modelada aqui — a bomba é o 103).
3. `aqueduto_canal_filtro.glb` — berços 1+2 ocupados (pós-104).
4. `aqueduto_canal_completo.glb` — os 3 berços ocupados, água corrida (plano de água por shader/código **[EV — síntese §1.1 E]**).
5. Módulos reutilizáveis embutidos como nós nomeados (não arquivos separados): `pilar`, `arco`, `calha_reta`, `calha_curva`, `berco_bomba`, `berco_filtro`, `berco_roda` — para remontar comprimento em fork sem remodelar.
6. `aqueduto_colisao.glb` — proxies (pilares + calha), fora do pacote final se o cliente usar colliders de código.

## 4. Especificações técnicas

- Formato: `.glb` glTF 2.0, Y-up, origem no chão, metros; sem Draco/meshopt/quantização/extensões de textura **[EV — síntese §0.3]**.
- Classe da síntese: C-Mod modular ≤2.500 tris/segmento; estrutura total alvo ≤4.000 tris (D) contando módulos repetidos por instância **[EV — síntese §1]**; medir por GLB final.
- Água: plano com scroll UV por código/shader (E), cachoeira simples no fim — síntese §1.1 **[EV]**; não é textura externa.
- Sockets nomeados (origem+orientação p/ 103/104/105): `socket_bomba`, `socket_filtro`, `socket_roda` (eixo horizontal em X).
- Textura: PNG autoria ≤1024² embutida (pedra+madeira úmida) **[EV — síntese §11 tetos]**; tile 3×3 validado antes de embarcar **[NV]** até passe de textura (bloco 170–177).

## 5. Caminho de produção

1. **Gerar original** — síntese §1.2: "nenhum pacote primário verificado cobre" o aqueduto completo **[EV — síntese]**; não há Kenney/kkyqr de canal elevado com os 3 berços.
2. Referência estrutural (não embarcar): OGA "Wooden Bridge" (JamesWhite) — CC0, inclui `.blend`, textura 256, zip 153,4 Kb **[EV — https://opengameart.org/content/wooden-bridge-0]**; usar só p/ linguagem de arco/pilar de madeira. Atenção: existe outra página "Wooden Bridge 3D model" em CC-BY 3.0 **[EV — https://opengameart.org/content/wooden-bridge-3d-model]** — não confundir as licenças.
3. Referência de mecanismo de roda d'água p/ o berço final: OGA "Medieval Waterpowered Sawmill" (Daniel Andersson) — CC0, `.blend`, rig simples na roda **[EV via índice — https://opengameart.org/content/medieval-waterpowered-sawmill]**; tema medieval/serraria é EXCLUDE aqui (só proporção do vão/eixo).
4. Conteúdo interno dos zips OGA **[NV]** (fetch direto 403 nesta sessão; ver §6) — nenhuma malha OGA entra no pacote sem download auditado.
5. Greybox: calha+3 caixas-berço procedurais; final: GLBs acima em Blender.

## 6. Licença e proveniência (ação obrigatória)

Estrutura original do projeto → manifesto §11 completo (`id, caminho, tipo, estado,
licenca_spdx, fonte_url, autor, data_aquisicao, sha256, bytes, restricoes,
tecnico{triangulos, textura_max, alpha, loudness}, verificacao{...}`) antes de copiar
p/ `assets/`. Referências OGA são **só de consulta** neste briefing: páginas indexadas
explicam CC0 **[EV — URLs do §5]** mas o fetch direto retornou 403 nesta sessão
(consistente com síntese §0.4: "OpenGameArt fetch direto 403 → [NV] até reabrir por
canal permitido") — snapshot de licença OGA = pendência **[NV]** se um dia houver cópia.
QAL/BY-SA/NC/ND = fora do pacote em qualquer hipótese.

## 7. Acessibilidade e localização

Ordem legível sem texto: berços de formas distintas + setas entalhadas 1→2→3 na pedra
(form+número, nunca só cor — convenção síntese §3.4). HUD textual pt-BR acompanha
("instale a bomba → filtro → roda"); glifos conferidos no lote de fontes **[NV]**.
Animais atacam durante a instalação (GDD §8.5): o berço ocupado muda por forma
(peça presente), redundante com o prompt. Sem dependência de áudio p/ entender a ordem.

## 8. QA — critérios de aceitação (checáveis)

- [ ] glTF-Validator limpo nos 4 estados; zero extensões proibidas.
- [ ] ≤2.500 tris/módulo e ≤4.000 no GLB montado (medido, registrado no manifesto).
- [ ] Sockets conferidos em engine: 103/104/105 encaixam sem folga >2 cm nem interseção visível (screenshot nativo).
- [ ] Berços distinguíveis a 20 m em escala nativa **sem** HUD (teste de silhueta).
- [ ] Água/cachoeira por código confirmada (sem textura externa no pacote).
- [ ] Manifesto + proveniência original arquivados; referências OGA marcadas "consulta, não embarcado".

## 9. Riscos, alternativas e pendências [NV]

- Comprimento total do canal e nº de pilares **[NV]** — fechar com o módulo de mapa (GDD §8.1: nomes/valores de mapa são do módulo); módulos repetíveis absorvem a decisão.
- Sinal de "peça fora de ordem" é do sim/HUD, não desta malha (não modelar erro aqui).
- Se o fork precisar de outro traçado, remontar via nós `calha_reta/curva` — cuja existência precisa de teste de instanciamento em Bevy 0.20.1 **[NV]**.
- Azimuth final dos berços depende de 103–105; desenhar os três briefings juntos antes de modelar.
