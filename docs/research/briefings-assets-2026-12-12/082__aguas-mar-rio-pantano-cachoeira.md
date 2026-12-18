# 082 — Águas: mar, rio, pântano, cachoeira e espuma

> Briefing de asset — Insurgência, 2026-12-12. Base: síntese §1.1 (transversal) e §1.4 (Delta),
> GDD §§8, 13; cliente atual sem nenhuma água. **[EV]** com URL; **[NV]** não verificado.

## Cabeçalho obrigatório

| Campo | Valor |
|---|---|
| ID / arquivo | 082__aguas-mar-rio-pantano-cachoeira |
| Asset (pt-BR) | Superfícies de água em código/shader: mar plano, rio com rolagem de UV (scroll), lâmina de pântano, cachoeira e espuma de margem |
| Categoria | ambiente |
| Onda de criação | bloco 080–095 |
| Prioridade | P0 (greybox) → P1 (shader final) |
| Depende de | 080 (plataforma), 081 (margens), 003 (spike de textura/shader) |
| Bloqueia | 087–094 (detalhes Delta/Ilha); cachoeira liga no sistema do aqueduto — 042/102–105 apenas por cross-ref |
| Impacto no jogador | imersão + legibilidade: nível da água define margem caminhável, travessia por ponte e leitura de rio/pântano |
| Esforço estimado | M — superfícies em código com 2 passes (plano flat já serve de greybox); o custo está no spike de shader/transparência |
| Estado no repo hoje | ausente — o cliente desenha terreno irregular verde-oliva abaixo das ilhas; não há plano de água, rio, espuma nem cachoeira |

## 1. Objetivo e papel no jogo

O arquipélago só existe visualmente com água ao redor: o mar separa as ilhas, o rio corta a Floresta (a busca das peças do aqueduto no GDD §8.5 ocorre em raio de 120 m — a cachoeira/queda do aqueduto é sistema dos briefings 042/102–105, aqui só a lâmina d’água é deste asset), e a lâmina de pântano do Delta (GDD §8.4) diferencia a Rota Inferior da Superior. A água **não** é jogável nem colidível no MVP: é apresentação do cliente, nunca entra no `sim`/hash **[EV síntese §6/regra de áudio análoga: apresentação fora do núcleo determinístico]**.

Sem este asset, as ilhas flutuam sobre o terreno verde-oliva atual e rio/pântano/delta ficam indistinguíveis — exatamente o *fallback* greybox até o P0 entrar.

## 2. Direção

- **Silhueta/material (LOCK):** água flat, baixa saturação, sem reflexo especular “mágico”; rio lê por faixa mais clara com movimento de rolagem; pântano lê por lâmina escura parada sobre lama (081).
- **Paleta (LOCK):** azul de água rasa do Delta e verde-água da Floresta são `[HIPÓTESE]` do GDD §13.3 — usar como família, dessaturada; mar ao fundo pode ser mais profundo/escuro que rio e pântano para separar camadas.
- **Movimento (LOCK):** mar quase parado (só variação lenta de cor/UV); rio com rolagem contínua na direção do fluxo; cachoeira com queda contínua + espuma na base; pântano parado (parado = pântano; rio andando = rio — o movimento é o código visual).
- **EXCLUDES:** sem brilho cintilante de fantasia, sem névoa colorida sobre a água, sem texto/marca; reflexo realista de HDRI fica fora (083 trata céu/luz; água especular forte é **[NV]** até spike).

## 3. Entregáveis (lista fechada)

1. `aguas/mar_plano` — plano único de mar em código (malha grande sob o arquipélago), material flat; extensão exata = **[NV]** até o tamanho final do mapa (hoje o cliente usa limites de tela, não o mapa de 12 ilhas).
2. `aguas/rio_fita` — faixa de rio com UV rolante (scroll), parametrizável por largura/comprimento, para emissor na depressão do platô-floresta (080).
3. `aguas/pantano_lamina` — lâmina rasa reutilizável do Delta sobre tiles de lama (081); acabamento fino por ilha fica nos 087–094.
4. `aguas/cachoeira_lamina` — plano vertical de queda com rolagem de UV para baixo; **a estrutura do aqueduto (canal, roda, bomba, filtro) não é deste briefing** — é 042/102–105, aqui apenas cross-ref de encaixe.
5. `aguas/espuma_margem` — faixa de espuma junto à linha d’água do talude (081), material com alpha; largura e desenho = **[NV]** até teste visual.
6. `aguas/poça` (poça) — disco raso reutilizável para lama/terra batida; opcional P1.
7. Presets nomeados por contexto: `mar_aberto`, `rio_floresta`, `pantano_delta`, `cachoeira_aqueduto` (este último só fornece a lâmina; quem liga/desliga com o estado do aqueduto é 042/102–105).

## 4. Especificações técnicas

- **Arquétipo da síntese:** `E` — shader/plano em código; nenhum GLB de água de terceiros. Cachoeira original simples (síntese §1.1).
- **Formato:** planos `Mesh` gerados em código + `StandardMaterial` (transparência/alpha) ou shader próprio; API exata de sampler/repetição de textura e de transparência ordenada na 0.20.1 = **[NV]** (a síntese §13 registra a API de textura como pendente; exemplos oficiais listam `transparency_3d` entre os exemplos 3D da 0.20.1 **[EV]** https://docs.rs/crate/bevy/0.20.1/source/examples/3d/atmospheric_fog.rs , cuja listagem de arquivos inclui `transparency_3d.rs`).
- **Texturas:** PNG autoral com rolagem (mar/rio/cachoeira) ≤2048², tileável; gerar e costurar a emenda (seam) é trabalho deste asset (síntese §8.1 “[gerar+costurar seam]” para água rasa). KTX2 externo é posterior/opcional (síntese §0.3).
- **Animação:** rolagem de UV por tempo do cliente (apresentação), nunca por tick da simulação; velocidade = **[NV]** tuning visual.
- **Orçamento:** água em código ≈ 0 MB de pacote; texturas de rolagem entram no teto de texturas da síntese §11.3 (≤8 MB no pacote de módulo) — conferência por arquivo no manifesto.
- **glTF importado (se algum dia houver):** GLB sem Draco/meshopt/quantização/extensões de textura glTF **[EV]** https://docs.rs/bevy_gltf/latest/bevy_gltf/ (revalidar no pin).

## 5. Caminho de produção

1. P0 greybox: planos flat coloridos (mar = plano único sob as ilhas; rio = faixa; pântano = lâmina; cachoeira = plano vertical) — zero textura, coerente com GDD §13.2.
2. P1: textura PNG autoral tileável (Krita/GIMP) + rolagem de UV em material/shader; espuma com alpha desenhado à mão sobre a linha do 081.
3. Nenhum download de modelo de água é caminho principal: pacotes de natureza (Kenney/KayKit/Scitizia, URLs no 081/084) podem ter peças de cachoeira/rio que servem só de referência de forma — qualquer uso exige a mesma auditoria de licença por item (**[NV auditoria]** nomes/tris dentro dos zips).
4. Spike obrigatório (003–007): transparência + rolagem de UV na Bevy 0.20.1 pinada antes de prometer o preset final.

## 6. Licença e proveniência

- Água em código + textura autoral: obra original do repo; registrar autoria/data no manifesto.
- Se qualquer textura de água vier de fonte externa (ex.: Poly Haven/ambientCG citados pela síntese §8.1 como CC0), exigir snapshot datado da página da textura específica — licença se verifica na página do detentor, nunca no agregador; aqui **[NV]** textura específica (nenhuma foi selecionada nesta pesquisa).
- Poly Pizza, se usado para referência/baixa: licença **por modelo** na página do download **[EV]** https://poly.pizza/m/QN3Ru02ayU (exemplo com badge “Public Domain (CC0)”) e termos em https://poly.pizza/docs/tos **[EV]**; sem badge legível, fora. Sem scraping (termos) **[EV]**.
- Campos do manifesto (§11 da síntese) por arquivo novo; reject: BY-SA/NC/ND no pacote distribuído.

## 7. Acessibilidade e localização

- Mar/rio/pântano devem diferir por **valor e movimento**, não só por matiz (daltonismo): rio andando, pântano parado, mar escuro ao fundo.
- Espuma de margem é redundância visual da linha d’água: se a paleta trocar em modo acessível, a espuma mantém a forma da margem.
- Nenhum texto na água; nomes de rio/pântano vivem em mapa/HUD. Reduzir movimento: rolagem de UV e queda devem poder ser pausadas nas opções (síntese §9 trata “reduzir movimento” para sequências; aqui **[NV]** como opção de apresentação do cliente).

## 8. QA — critérios de aceitação

- [ ] Mar cobre o fundo inteiro sem mostrar a borda do plano em nenhuma câmera aprovada (teste em engine, escala nativa).
- [ ] Rio rolando na direção do fluxo sem salto visível na emenda da textura (loop de UV conferido em captura/animação curta).
- [ ] Cachoeira: lâmina vertical contínua + espuma na base, sem vão entre a queda e o rio que a recebe; o encaixe com o aqueduto é validado com 042/102–105, não aqui.
- [ ] Pântano parado e escuro sobre a lama do 081, distinguível do mar pelo valor.
- [ ] Nenhuma água entra no hash da simulação (conferir que só o cliente consome os presets).

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** API de sampler/repeat e transparência na 0.20.1 pinada — spike pode forçar shader próprio ou material com `alpha_mode` específico; o preset pode atrasar para P1 sem bloquear o greybox P0.
- **[NV]** reflexo especular/ambiente sobre a água (depende de luz do 083/céu) — não prometer em P0.
- **[NV]** extensão do mar e largura do rio dependem do mapa final de 12 ilhas, que não existe no cliente hoje (4 ilhas greybox) — parametrizar, não fixar número.
- Alternativa rejeitada: animar a água por vértices na simulação — quebraria a separação núcleo determinístico × apresentação.
