# 010–024 — Auditoria de não-criados: UI e fontes (disco em 2026-12-12)

> Auditoria arquivo a arquivo e subitem a subitem contra os briefings
> `docs/research/briefings-assets-2026-12-12/010`–`024` (§3 + matrizes de
> componentes/ícones), sem confiar em resumos anteriores. Inventário local:
> `assets/core/ui/**`, `assets/fonts/**`, `tools/originals/ui/**` e
> `assets/core/ui/tokens.json`. Nenhum asset ou código foi criado por esta
> auditoria. Web usada só para caminho faltante (2 confirmações primárias,
> ver §3 abaixo). Legenda: **[EV]** = visto ao vivo/confere no disco ou na
> fonte primária citada; **[NV]** = não verificado.

## 1. Resumo de contagens

Classificação por entregável/subitem (118 linhas na tabela do §2):

| Status | Linhas | Significado |
|---|---:|---|
| CRIADO-EMBARCADO | 29 | Arquivo presente na árvore de assets do pacote |
| PARCIAL | 37 | Parte do subitem existe; faltam peças/provas listadas |
| NAO-CRIADO | 31 | Nenhum arquivo/código do subitem encontrado |
| BLOQUEADO | 21 | Depende de spike cliente/sim, teste com jogador ou fonte primária |
| **Total** | **118** | |

Por ID (C = criado-embarcado, P = parcial, N = não-criado, B = bloqueado):

| ID | C | P | N | B | Total |
|---|---:|---:|---:|---:|---:|
| 010 | 2 | 3 | 2 | 1 | 8 |
| 011 | 2 | 1 | 1 | 1 | 5 |
| 012 | 4 | 2 | 1 | 1 | 8 |
| 013 | 2 | 2 | 8 | 1 | 13 |
| 014 | 1 | 3 | 1 | 2 | 7 |
| 015 | 0 | 2 | 1 | 3 | 6 |
| 016 | 1 | 2 | 0 | 2 | 5 |
| 017 | 0 | 2 | 2 | 1 | 5 |
| 018 | 4 | 4 | 0 | 1 | 9 |
| 019 | 2 | 2 | 1 | 1 | 6 |
| 020 | 4 | 1 | 3 | 1 | 9 |
| 021 | 0 | 4 | 7 | 1 | 12 |
| 022 | 1 | 1 | 2 | 2 | 6 |
| 023 | 3 | 4 | 0 | 1 | 8 |
| 024 | 3 | 3 | 1 | 2 | 9 |
| transversal | 0 | 1 | 1 | 0 | 2 |
| **Total** | **29** | **37** | **31** | **21** | **118** |

### Inventário bruto conferido no disco

- Fontes: 12 TTF + 7 OFL em `assets/fonts/` — raiz legada
  (`NotoSans-Regular.ttf` 621572 B + `OFL.txt`) e subpastas por família:
  `noto-sans/` 4 TTF, `oswald/` 3, `noto-sans-mono/` 2,
  `atkinson-hyperlegible-next/` 2, `anton/` 1. Total TTF 4558444 B
  (famílias em subpastas: 3936872 B).
- Ícones embarcados: 63 PNG em `assets/core/ui/icones/` (hab-* 25 a 256²;
  rec/ilha/efeito/sinc/chip 30 a 128²; item-* 5 a 256²; marc-* 8 a 64²).
- Originais de ícone: 63 SVG em `tools/originals/ui/icones/` (mesmos slugs);
  geradores `gen_icones.py`, `gen_paineis.py`, `gen_tokens.py`,
  `gen_prompts.py`, `gen_atlas.py`, `gen_manifest.py` em
  `tools/originals/ui/` (paineis **não** têm master SVG).
- Painéis: 28 PNG em `assets/core/ui/paineis/` (painel/painel-alerta/
  fundo-modal, botões 3×5=15, slot-qwer/slot-ult, barra×3+rachadura,
  legenda×3, painel-recursos) + `README.md` de margens 9-slice.
- Prompts: 41 PNG 64² em `assets/core/ui/prompts/kenney/` (teclado 11,
  xbox 12, playstation 12, generico 6) + `inventario.csv` (41 linhas com
  sha256) + licença CC0.
- Atlas: `ui-atlas-256.png/json` (30 células), `ui-atlas-128.png/json`
  (25), `ui-atlas-64.png/json` (8) e o extra `icones-atlas.png/json`
  (63 células mistas, 2112²) em `assets/core/ui/atlas/`.
- Tokens: `assets/core/ui/tokens.json` — 40 tokens × 5 temas, versão
  `0.1.0-provisoria`, contraste medido só contra `painel`.
- Cliente: `crates/cliente/src/main.rs:567` carrega **só**
  `fonts/NotoSans-Regular.ttf`; grep em `crates/` = 0 ocorrências de
  `tokens.json`, atlas/`TextureAtlas`, `ImageNode`, novos pesos/famílias
  de fonte, slider/checkbox/tooltip/toast, shader/véu/anel paramétrico.
- Git: `assets/core/ui/`, subpastas novas de `assets/fonts/`,
  `tools/originals/ui/` e `assets/manifest.json` estão **untracked**
  (`git status --porcelain` = 8 entradas `??`). Criado-embarcado neste
  relatório = presente no disco/pacote; nada disso está commitado.

## 2. Tabela subitem a subitem

| ID | entregável/subitem faltante | status | evidência local | depende | próximo passo | bloqueador |
|---|---|---|---|---|---|---|
| 010 | TTFs estáticos 600/700/800 (SemiBold/Bold/ExtraBold) | CRIADO-EMBARCADO | `assets/fonts/noto-sans/NotoSans-{SemiBold,Bold,ExtraBold}.ttf` presentes, não-variáveis (auditoria cmap, wght 600/700/800) **[EV]** | 003 | — | — |
| 010 | Caminho plano §3 `assets/fonts/NotoSans-*.ttf` + Regular único mantido | PARCIAL | Arquivos em subpasta `noto-sans/`; raiz mantém cópia legada `NotoSans-Regular.ttf` (621572 B, sha `478c558e…` = `font-provenance.md`) e subpasta tem outro Regular (646160 B, sha `aaee3ffe…`) — duas cópias divergentes do 400 **[EV]** | 003 | Eleger cópia canônica do 400, remover/aposentar a duplicata e registrar | — |
| 010 | `OFL.txt` da família | CRIADO-EMBARCADO | `assets/fonts/noto-sans/OFL.txt` + `assets/fonts/OFL.txt` raiz **[EV]** | — | — | — |
| 010 | Linha por arquivo no manifesto oficial + nota em `font-provenance.md` | PARCIAL | Linhas existem em `tools/originals/manifest-fragments/007-010-012.json` (17 entradas 010/011/012), mas `assets/manifest.json` só tem a entrada antiga do Regular e `docs/governance/font-provenance.md` só lista o Regular da raiz **[EV]** | 003 | Fundir fragmento em `assets/manifest.json` e atualizar `font-provenance.md` | merge de manifesto (transversal) |
| 010 | Relatório de auditoria de glifos com inspeção visual do desenho (§4.3) | PARCIAL | `tools/originals/fontes-007/auditoria-glifos.md`: cmap pt-BR/DE presente nos 4 pesos, **setas ↑↓←→ ausentes** em todos os Noto; o próprio relatório declara inspeção visual das amostras pendente **[NV]** | método 007 | Inspeção visual/fotografia das amostras; registrar ausência de setas como restrição (seta = imagem 021) | — |
| 010 | 4 amostras renderizadas 18/26/36/72 px claro+escuro | NAO-CRIADO | Nenhum PNG de amostra de fonte em `assets/fonts/**`/`tools/originals/**`; auditoria declara pendente **[EV]** | 013 (QA de uso) | Renderizar amostras nativas e arquivar ao lado do manifesto | — |
| 010 | Enquadramento no teto de bytes §11.3 ou desvio justificado | NAO-CRIADO | Noto 4 pesos = 2591744 B > teto de 2 MB do cliente citado no briefing; fragmento 007-010-012 não contém justificativa/teto (grep = 0) **[EV]** | síntese §11.3 | Registrar desvio justificado ou adiar subset com prova (§4.2) | — |
| 010 | Smoke no cliente minimizado com os 4 pesos | BLOQUEADO | `main.rs:567` carrega só `fonts/NotoSans-Regular.ttf`; grep SemiBold/Bold/ExtraBold em `crates/` = 0 **[EV]** | spike cliente | Spike de carregamento dos pesos no cliente | spike cliente |
| 011 | TTFs Oswald 500/600/700 estáticos | CRIADO-EMBARCADO | `assets/fonts/oswald/Oswald-{Medium,SemiBold,Bold}.ttf` (wght conferido na auditoria) **[EV]** | 010, 001 | — | — |
| 011 | `OFL-Oswald.txt` ao lado dos binários | CRIADO-EMBARCADO | `assets/fonts/oswald/OFL.txt` presente (nome diverge do §3.4) **[EV]** | — | (opcional) renomear p/ `OFL-Oswald.txt` | — |
| 011 | Manifesto + auditoria DE nos 3 pesos | PARCIAL | Fragmento 007-010-012 tem as 3 linhas; `assets/manifest.json` não; cmap DE `ÄÖÜßẞ` presente, setas ausentes, desenho não inspecionado **[EV/NV]** | 010 | Fundir manifesto; inspeção visual das frases-teste | merge de manifesto |
| 011 | Amostras `ILHA CENTRAL`, `SINCRONIA 2/3`, `5,0` em 26/36/52/72 px | NAO-CRIADO | Nenhuma amostra Oswald no disco; auditoria declara pendente **[EV]** | 013/015 | Renderizar amostras sobre painel claro/escuro | — |
| 011 | Smoke minimizado + revisão de uso (nunca <26 px, nunca corpo) | BLOQUEADO | Nenhum uso de Oswald em `crates/` (grep = 0); sem consumo não há revisão de uso **[EV]** | spike cliente | Carregar Oswald no cliente e revisar papéis do §2 | spike cliente |
| 012 | Noto Sans Mono 400/700 | CRIADO-EMBARCADO | `assets/fonts/noto-sans-mono/NotoSansMono-{Regular,Bold}.ttf` **[EV]** | 010 | — | — |
| 012 | Atkinson Hyperlegible Next 400/700 | CRIADO-EMBARCADO | `assets/fonts/atkinson-hyperlegible-next/AtkinsonHyperlegibleNext-{Regular,Bold}.ttf` **[EV]** | 010 | — | — |
| 012 | Anton 400 único | CRIADO-EMBARCADO | `assets/fonts/anton/Anton-Regular.ttf` **[EV]** | 010/001 | — | — |
| 012 | 3 textos OFL (um por família) | CRIADO-EMBARCADO | `OFL.txt` dentro de cada subpasta de família (3/3) **[EV]** | — | — | — |
| 012 | Auditoria por família (Mono tabular medido; Atkinson `I l 1 · O 0`; Anton caixa-alta) | PARCIAL | Auditoria cmap: Mono largura constante medida ([600], aprovado §4.3); frases presentes no cmap; inspeção visual do desenho pendente **[NV]**; setas ausentes na Atkinson | 010 | Inspeção visual das 3 amostras-papel | — |
| 012 | Amostras nativas Mono/Atkinson/Anton | NAO-CRIADO | Nenhuma amostra das 3 famílias no disco **[EV]** | 013 | Renderizar `OURO 0/99/100 · 5,0→0,0`, parágrafo pt-BR e `INSURGÊNCIA` | — |
| 012 | Manifesto/hashes no manifesto oficial | PARCIAL | 5 TTFs + 3 OFLs no fragmento 007-010-012; ausentes de `assets/manifest.json` **[EV]** | 003 | Fundir fragmento no manifesto oficial | merge de manifesto |
| 012 | Prova do toggle Atkinson (troca sem mudar tamanhos, com 013) | BLOQUEADO | Toggle é comportamento de cliente; nenhum FontHandle além do Regular em `crates/` **[EV]** | 013/022, spike cliente | Implementar troca Noto↔Atkinson no cliente e provar | spike cliente |
| 013 | Painéis: padrão, alerta (borda dupla), fundo-modal 70% | CRIADO-EMBARCADO | `paineis/painel.png`, `painel-alerta.png`, `fundo-modal.png` 256²; margens 48/48/48/48 no `paineis/README.md`; modal alfa 179 ≈ 70% (`gen_paineis.py:138`) **[EV]** | 001, 024 | — | — |
| 013 | Botões primário/secundário/destrutivo × 5 estados (15) | CRIADO-EMBARCADO | 15 PNGs 256×128 `botao-{primario,secundario,destrutivo}-{normal,hover,foco,pressionado,desabilitado}.png`; foco contorno duplo e cadeado no desabilitado gerados por `gen_paineis.py` **[EV]** | 024 | — | — |
| 013 | Slider horizontal (trilha + polegar × 5 estados) | NAO-CRIADO | 0 arquivos *slider/polegar/trilho* em `paineis/**`; `gen_paineis.py` não gera slider **[EV]** | 013 base | Desenhar trilha+polegar nos 5 estados do polegar | — |
| 013 | Checkbox marcado/desmarcado × foco/normal/desabilitado (6) | NAO-CRIADO | 0 arquivos *checkbox* em `assets/core/ui/**` **[EV]** | 013 base | Desenhar as 6 peças | — |
| 013 | Radio selecionado/não × foco/normal/desabilitado (6) | NAO-CRIADO | 0 arquivos *radio* em `assets/core/ui/**` **[EV]** | 013 base | Desenhar as 6 peças | — |
| 013 | Scrollbar trilha/polegar/setas (3) | NAO-CRIADO | 0 arquivos *scrollbar* em `assets/core/ui/**` **[EV]** | 013 base | Desenhar as 3 peças | — |
| 013 | Tooltip caixa + haste | NAO-CRIADO | 0 arquivos *tooltip* em `assets/core/ui/**` **[EV]** | 013 base | Desenhar caixa+haste (visível também sob foco) | — |
| 013 | Toast (barra lateral de aviso) | NAO-CRIADO | 0 arquivos *toast* em `assets/core/ui/**` **[EV]** | 013 base | Desenhar toast entrada/estável/saída | — |
| 013 | Separador/divisor | NAO-CRIADO | 0 arquivos *divisor/separador* em `paineis/**` **[EV]** | 013 base | Desenhar divisor | — |
| 013 | Campo de texto foco/erro/normal (3) | NAO-CRIADO | 0 arquivos *campo/textfield* em `paineis/**` **[EV]** | 013 base | Desenhar as 3 peças | — |
| 013 | Fonte editável SVG em `assets/ui-src/` por peça | PARCIAL | `assets/ui-src/` **não existe**; paineis são gerados por `gen_paineis.py` (PIL) sem master SVG — só ícones têm SVG (`tools/originals/ui/icones/`) **[EV]** | 013 | Adotar gerador como proveniência registrada ou gerar masters SVG dos paineis | — |
| 013 | PNGs nos 3 tamanhos de export + grade de contato 24/32/44 px | PARCIAL | 1 tamanho por peça (256² painéis, 256×128 botões, 512×128 barras/legendas); nenhuma grade de contato no disco **[EV]** | 013 | Exportar tamanhos restantes e montar grade | — |
| 013 | Fiação `bevy_ui_widgets`, foco navegável, contrastes em uso, 200% `RemSize` | BLOQUEADO | Grep em `crates/cliente/src` por slider/checkbox/tooltip/toast/widgets = 0; HUD segue `Text` único com polling **[EV]** | spike cliente (§5.5: modo 9-slice) | Spike 9-slice + fiação por eventos; web confirma `image_mode: NodeImageMode` e `from_atlas_image` na 0.20.1 (docs.rs, §3) | spike cliente (9-slice **[NV]** local) |
| 014 | Moldura de slot comum Q/W/E/R (9-slice) | CRIADO-EMBARCADO | `paineis/slot-qwer.png` 256², margens 64 **[EV]** | 013 | — | — |
| 014 | Moldura ultimate maior + selo em cunha, 2 variantes (com/sem selo) | PARCIAL | Só `slot-ult.png` (com cunha, `gen_paineis.py:87-89`); variante ult sem selo não existe como arquivo **[EV]** | 013 | Gerar variante sem selo | — |
| 014 | Véu de recarga cônico + meio-véu linear (<1 s) — shader ou 36 máscaras | BLOQUEADO | **Nem asset nem código**: 0 máscaras de véu em `paineis/**`, 0 shader/wgsl/cônico em `crates/**` e nos geradores **[EV]** | 013, spike §5.2 | Spike shader × 36 máscaras pré-renderizadas na pinada =0.20.1; entregar o conjunto escolhido | spike cliente |
| 014 | Fileira de pips de Fôlego (0–4) + barra fina de custo | NAO-CRIADO | 0 arquivos *pip/folego-chip/custo* em `paineis/**`/`icones/**` (rec-folego é glifo de recurso, não pips) **[EV]** | 013/012 | Desenhar pips 0–4 e barra de custo | — |
| 014 | Keycap embutido no slot: 3 famílias × 4 teclas (encaixe) | PARCIAL | Arte 018 embarcada (prompts Kenney), mas encaixe/posição no slot e letra em texto vivo dependem de fiação ausente **[EV]** | 018, spike cliente | Montar fileira com keycap do dispositivo ativo | spike cliente |
| 014 | 24 conteúdos nomeados (ícone + nome + custo/recarga dos dados) | PARCIAL | Ícones hab-* 24+1 embarcados via 019; nome/custo/recarga em texto vivo e dados por slot = 0 em `crates/` **[EV]** | 019, sim/cliente | Popular fileira a partir dos dados de habilidade do GDD §10 | spike cliente/sim |
| 014 | 7 estados demonstrados em captura (teclado+gamepad) | BLOQUEADO | Nenhuma captura de slot no repo; componente não montado no cliente **[EV]** | spike cliente, teste com jogador | Montar componente e capturar os 7 estados | spike cliente + teste com jogador |
| 015 | Anel base 512² (trilho 3 segmentos) + 3 máscaras por segmento | NAO-CRIADO | 0 arquivos de anel/segmento em `paineis/**`/`icones/**`; `sinc-*` são glifos 020 a 128², não o anel paramétrico **[EV]** | 011, 013, 019, 024 | Desenhar SVG mestre 512² com camadas por segmento e exportar | — |
| 015 | Arco de tempo: 61 máscaras de 1,5° ou shader angular | BLOQUEADO | **Nem asset nem código**: nenhuma máscara angular nem shader em `assets/**`/`crates/**`/`tools/**` **[EV]** | spike compartilhado c/ 014 | Decidir no spike único 014/015; gerar máscaras ou shader | spike cliente |
| 015 | `N/3` + contagem `X,Xs` em texto vivo Oswald 700 | BLOQUEADO | Oswald 700 existe (011), mas 0 usos em `crates/`; contador não montado **[EV]** | 011, spike cliente | Ligar texto vivo aos eventos do espelho local | spike cliente (fonte 011 já liberada) |
| 015 | Estado pronta: anel completo + selo triangular 0,8 s | PARCIAL | Glifo `sinc-pronta.png` (020) existe; selo triangular interno do anel e temporização ausentes **[EV]** | 020, spike cliente | Acrescentar selo ao anel quando ele existir | spike cliente |
| 015 | Estado falha: 3 arcos desmontados + ícone de gás 1,2 s | PARCIAL | `efeito-gas.png`/`sinc-falha.png` (020) existem; arcos desmontados do anel ausentes **[EV]** | 020, spike cliente | Acrescentar arcos ao estado falha do anel | spike cliente |
| 015 | Legenda pareada `[sincronia — N participantes]` | BLOQUEADO | Fila de legendas 022 inexistente; 0 legendas em `crates/` **[EV]** | 022, spike cliente | Entregar forma no esqueleto 022 e ligar ao evento | spike cliente |
| 016 | Moldura trilho + 10 segmentos (segmento aceso/apagado/último) | PARCIAL | `barra-canalizacao{,-vazia,-cheia}.png` 512×128 com 10 segmentos **cozidos** (3 estados fixos 3/0/10); sem master SVG e sem segmentos avulsos por tint **[EV]** | 013 | Separar segmento avulso ou registrar cozimento como decisão | — |
| 016 | Rachadura de interrupção em 2 ângulos + estado quebrada | PARCIAL | Só 1 arquivo `barra-rachadura.png` (1 ângulo, `gen_paineis.py:108`) **[EV]** | 013 | Gerar o 2º ângulo | — |
| 016 | Textos vivos (nome Noto 600, `%` Mono, msg interrompida 1,5 s) | BLOQUEADO | Fontes existem (010/012); nenhum texto de canalização em `crates/` além do HUD atual de debug **[EV]** | 010/012, spike cliente | Ligar barra a eventos de início/progresso/interrupção | spike cliente/sim |
| 016 | Chips de causa (dano/soltura/distância) | CRIADO-EMBARCADO | `icones/chip-{dano,soltura,distancia}.png` 128² + SVG masters **[EV]** | 020 | — | — |
| 016 | 4 sequências capturadas + timings 0,8 s/1,5 s provados | BLOQUEADO | Nenhuma captura/registro de timing no repo **[EV]** | spike cliente/sim | Capturar completa + 3 interrupções com causa legível | spike cliente/sim |
| 017 | Painel com título `Reserva do time` + 3 linhas ícone/rótulo/número vivo | PARCIAL | Moldura `painel-recursos.png` 256×384 (3 sulcos) e ícones `rec-{ouro,materiais,suprimentos}.png` existem; título/linhas/números = texto vivo ausente **[EV]** | 012, 013, 020, 024 | Montar as 3 linhas sobre a moldura no cliente | spike cliente |
| 017 | Flutuadores genéricos `+N`/`−N` (Mono vivo + seta-imagem 021) | NAO-CRIADO | 0 arquivos *flutuador/seta* em `assets/**`; grep nos geradores = 0 **[EV]** | 012, 021 | Desenhar seta-imagem (021) e o formato do flutuador | — |
| 017 | Variante compacta (ícone+número, sem título) | NAO-CRIADO | Só `painel-recursos.png` padrão; nenhuma variante compacta **[EV]** | 013 | Gerar variante compacta | — |
| 017 | Estado `custo não coberto` (número riscado + cadeado pequeno) | PARCIAL | Cadeado existe desenhado dentro dos botões desabilitados (`gen_paineis.py:43`); peça avulsa riscado+cadeado p/ linha/tooltip ausente **[EV]** | 013/014 | Extrair overlay de cadeado e estado riscado | — |
| 017 | Estados ganho/gasto provados (teto 6, ≤15% largura, 200%, daltonismo) | BLOQUEADO | Painel não montado no cliente; nenhuma captura/registro **[EV]** | spike cliente | Montar e provar sobreposições 0→9→99→100 | spike cliente |
| 018 | Teclado: molduras em branco (1 tecla, larga, barra de espaço) | CRIADO-EMBARCADO | `prompts/kenney/teclado/kenney-keyboard_{outline,enter,space}.png` 64² **[EV]** | — | — | — |
| 018 | Teclado: símbolos (setas ×4, mouse ×3, manter-pressionado) | PARCIAL | Setas ×4 + mouse/mouse_left/mouse_right presentes; **manter não está em `teclado/`** — substituído pelo genérico `circle_fill` (CSV mapeia como overlay manter do 016) **[EV]** | — | Registrar a substituição ou adicionar manter de teclado | — |
| 018 | Xbox A/B/X/Y/LB/RB/LT/RT + D-pad ×4 (12) | CRIADO-EMBARCADO | 12 PNGs em `prompts/kenney/xbox/` + 12 linhas no `inventario.csv` com sha256 **[EV]** | — | — | — |
| 018 | PlayStation genérico ○×△□ L1/R1/L2/R2 + D-pad ×4 (12) | PARCIAL | 12 PNGs presentes; CSV não registra a inspeção peça-a-peça de logotipo exigida no §8 **[EV]** | — | Registrar veredito de logotipo por peça | — |
| 018 | Genérico de ação: interagir/canalizar/confirmar/cancelar (4) | CRIADO-EMBARCADO | `generic_button_{finger,finger_pressed,trigger_a,trigger_b}.png` com função mapeada no CSV **[EV]** | — | — | — |
| 018 | Overlays manter (anel que fecha) + soltar (2) | CRIADO-EMBARCADO | `generic_button_circle_{fill,outline}.png` mapeados no CSV como overlay manter/soltar (016) **[EV]** | 016 | — | — |
| 018 | Manifesto de curadoria (nome no zip, função, hash) + licença CC0 | PARCIAL | `inventario.csv` completo (41 linhas, fonte/função/sha256/bytes) **[EV]**; mas o fragmento 013-024 rotula `LICENSE-kenney-input-prompts.txt` como MIT — diverge do CC0 do pacote **[EV]** | 003 | Corrigir `licenca_spdx` da LICENSE no fragmento/manifesto | merge de manifesto |
| 018 | Exports dedicados 24/32/48 px de altura | PARCIAL | Só PNG 64² nativo Kenney embarcado (41/41); nenhum export redimensionado **[EV]** | — | Exportar nos tamanhos de uso ou registrar escala runtime | — |
| 018 | Dica de F ≤2 m em ≤1 s; troca de dispositivo; remapeamento sem redesenho | BLOQUEADO | Nenhum prompt consumido em `crates/`; mapeamento de console é **[SUPOSIÇÃO]** do GDD §12.2 **[EV]** | spike cliente/sim, teste com jogador | Ligar dica contextual e troca de dispositivo; validar mapeamento | spike cliente/sim + teste com jogador |
| 019 | Masters SVG 512² dos 24 glifos + 1 variante de postura | CRIADO-EMBARCADO | 25 SVG em `tools/originals/ui/icones/hab-*.svg` (incl. `hab-cmp-w-alt`) **[EV]** | 001/003 | — | — |
| 019 | PNG 256² (slot) × 25 | CRIADO-EMBARCADO | 25 PNGs 256×256 em `assets/core/ui/icones/hab-*.png` **[EV]** | — | — | — |
| 019 | PNG 128² (dica/mapa) × 25 | NAO-CRIADO | 0 PNGs hab-* a 128² individuais; atlas-256 só contém células 256² **[EV]** | — | Exportar 128² de cada master | — |
| 019 | Ledger de proveniência por glifo + créditos CC BY/interino | PARCIAL | Fragmento 013-024 tem linha MIT/original por arquivo; `assets/manifest.json` não tem; crédito em tela (207+) ainda não existe **[EV]** | 003 | Fundir manifesto; publicar lista de créditos nos IDs de tela | merge de manifesto |
| 019 | Grade de contato 16/24/32 px + QA de alfa registrados | PARCIAL | `gen_manifest.py` valida dimensão/alfa/não-vazio programaticamente; nenhuma grade de contato visual no disco **[EV]** | — | Montar grade claro/escuro e arquivar | — |
| 019 | Teste cego a 24 px com placar ≥20/24 | BLOQUEADO | Nenhum placar/registro; `gen_manifest.py:152` e fragmento declaram teste cego **[NV]** explicitamente **[EV]** | teste com jogador | Sessão cega com jogador e registro do placar | teste com jogador |
| 020 | Recursos/status ×8 (Ouro…equipe) PNG 128² + SVG | CRIADO-EMBARCADO | `rec-{ouro,materiais,suprimentos,folego,xp,vida,tempo,equipe}.png` 128² + 8 SVG (`rec-vida` = PV) **[EV]** | 019 | — | — |
| 020 | Itens tier 1–3 ×5 PNG 256² + SVG | CRIADO-EMBARCADO | `item-{bandagem,alavanca,racao,capacete,bigorna}.png` 256² + 5 SVG **[EV]** | 019 | — | — |
| 020 | Estados de ilha ×8 PNG 128² + SVG | CRIADO-EMBARCADO | `ilha-{latente,preparado,ativo,contestado,convertido,reconvertido,bloqueada,central}.png` + 8 SVG **[EV]** | 019/021 | — | — |
| 020 | Efeitos ×6 + chips de causa ×3 | CRIADO-EMBARCADO | `sinc-{pendente,pronta,falha}.png`, `efeito-{gas,silencio,escudo}.png`, `chip-{dano,soltura,distancia}.png` (9 arquivos) + SVG **[EV]** | 016 | — | — |
| 020 | Pips de tier (1–3 triângulos) + cadeado sobreposto nos itens | NAO-CRIADO | Grep *tier/pip/triangulo* = 0 em `gen_icones.py` e `assets/**`; cadeado avulso ausente (só dentro de glifo ilha-bloqueada/botões) **[EV]** | 013 | Desenhar overlays de pip e cadeado | — |
| 020 | Grade de contato 16/24/32 px | NAO-CRIADO | Nenhuma grade de contato de recursos/estados no disco **[EV]** | — | Montar grade e revisar legibilidade | — |
| 020 | Teste cego de estados ≥7/8 a 16 px (sem legenda) | BLOQUEADO | Nenhum registro de teste; só a exigência no briefing **[EV]** | teste com jogador (legenda é 021) | Sessão cega a 16 px e registro | teste com jogador |
| 020 | Sistema de 8 estados derivado de 1 forma-base verificável | PARCIAL | `gen_icones.py` tem 8 funções separadas `gi_*` (um desenho por estado), não 1 base parametrizada (contorno×núcleo) **[EV]** | 019 | Refatorar p/ forma-base única ou registrar derivação | — |
| 020 | Captura lado a lado Fôlego × PV e ganho × gasto distinguíveis | NAO-CRIADO | Glifos existem (`rec-folego` pulso × `rec-vida`), mas nenhuma captura comparativa arquivada **[EV]** | — | Compor captura comparativa dos PNGs | — |
| 021 | Mundo: losango de objetivo × 3 afiliações (borda) | PARCIAL | Losangos únicos `marc-{objetivo,alavanca,placa,oficina}.png` 64²; sem sistema de borda por afiliação (aliado/inimigo/neutro) por família **[EV]** | 019/020/024 | Derivar bordas cheia/tracejada/pontilhada por afiliação | — |
| 021 | Mundo: círculo de recurso × 3 + variante com ícone do recurso 020 dentro | PARCIAL | Só `marc-coleta.png` (círculo+caixote genérico); sem variante por recurso e sem afiliações **[EV]** | 020 | Gerar variantes com `rec-*` dentro do círculo | — |
| 021 | Mundo: chevron duplo de entrada (sincronia/ponte) × 3 afiliações | NAO-CRIADO | Grep *chevron* = 0 em `gen_icones.py`/`assets/**`; `marc-ponte` é círculo+pranchas, não chevron **[EV]** | 020 | Desenhar chevron duplo × 3 afiliações | — |
| 021 | Mundo: estrutura marcada (losango + ponto central, Análise Materialista) | PARCIAL | `marc-objetivo.png` (losango+ponto central, `gm_objetivo`) aproxima a forma; peça nomeada separada do item 4 ausente **[EV]** | 019 | Nomear/derivar a peça própria com ponto central | — |
| 021 | Matriz completa mundo 4 famílias × 3 afiliações = 12 peças | NAO-CRIADO | Só 8 arquivos `marc-*`: aliado/inimigo são triângulos genéricos (`gm_aliado/gm_inimigo`), neutro ausente, bordas por afiliação ausentes **[EV]** | 024 | Completar a matriz 4×3 derivando de 4 desenhos | — |
| 021 | Minimapa: nó de ilha mini 16–24 px (8 estados) + anel duplo Ilha Central | PARCIAL | Glifos `ilha-*` 128² (020) reutilizáveis e `ilha-central` existe; exports mini 16/24/32 px ausentes **[EV]** | 020 | Exportar derivados minimapa 16/24/32 | — |
| 021 | Minimapa: ligações de rota cheia/pontilhada (tile 24 px, 2 larguras) | NAO-CRIADO | 0 arquivos de rota/ligação/tile em `assets/**` **[EV]** | 013 | Desenhar tile pontilhado + linha cheia | — |
| 021 | Minimapa: seta do jogador + setas de equipe ×5 + anel de ult (arco 0–100%) | NAO-CRIADO | Grep *seta/anel de ult* = 0 em `assets/**`/`gen_icones.py` **[EV]** | síntese §7.3 (equipe) | Desenhar setas e geometria do anel de ult | — |
| 021 | Marcador de objetivo do time + contador de presença (glifo de alerta) | NAO-CRIADO | 0 arquivos *alerta/objetivo-time* em `marc-*`/`ilha-*`; ⚠ como imagem ausente **[EV]** | 020 | Desenhar marcador + glifo de alerta | — |
| 021 | Legenda do minimapa (8 estados + 3 afiliações + rota temporária) | NAO-CRIADO | Nenhuma legenda/grade nomeada no disco **[EV]** | 010 (texto) | Montar legenda com nomes em texto vivo | — |
| 021 | Moldura circular do minimapa + variante tela cheia (mapa M) | NAO-CRIADO | 0 arquivos de moldura de minimapa em `paineis/**` **[EV]** | 013 | Desenhar molduras circular e tela cheia | — |
| 021 | Testes: 12 marcadores legíveis 24 px s/ fundos claros; cinza; sem cobrir avatar | BLOQUEADO | Nenhuma captura de teste; marcadores não ancorados no cliente **[EV]** | spike cliente, teste com jogador | Capturas no cliente minimizado + teste em cinza | spike cliente + teste com jogador |
| 022 | Caixa de legenda com quebra ≤40 car/linha, ≤2 linhas | PARCIAL | Fundos `legenda-{opaco,60,transparente}.png` 512×128 existem; quebra manual/caixa ajustável = comportamento de cliente ausente **[EV]** | 010/012, 013 | Especificar quebra nas amostras e implementar no cliente | spike cliente |
| 022 | Slot emissor-direção: 3 formas (prefixo nomeado, seta-imagem 021, descritor) | NAO-CRIADO | Seta-imagem do 021 ausente; prefixos não existem como peças **[EV]** | 021 | Desenhar seta 021; formas de prefixo viram texto do cliente | — (seta) / spike cliente (prefixos) |
| 022 | Fundo configurável: 3 prefigurações (opaco, 60%, transparente c/ contorno) | CRIADO-EMBARCADO | `paineis/legenda-{opaco,60,transparente}.png` (alfa 255/153/36, `gen_paineis.py:119`) **[EV]** | 013 | — | — |
| 022 | Fila: máx. 2 simultâneas, substituição, expiração, consolidação >2 | BLOQUEADO | **Não é asset: é código de cliente — e não existe**: grep *legenda* em `crates/cliente/src` = 0 **[EV]** | spike cliente | Implementar fila como comportamento do componente | spike cliente |
| 022 | Amostras: 6 legendas-modelo pt-BR + DE simulado (≤40×2) | NAO-CRIADO | Nenhuma amostra renderizada das 6 frases no disco **[EV]** | 010/012 | Renderizar amostras nos limites, incl. DE alongado | — |
| 022 | QA: áudio desligado compreensível; 200% sem cobrir 014–017; contrastes ×3 | BLOQUEADO | Sem componente montado não há captura/sequência gravada **[EV]** | spike cliente, teste com jogador | Teste roteirizado com áudio desligado | spike cliente + teste com jogador |
| 023 | `ui-atlas-256.png` (hab 24+1 + itens 5, células 256²) | CRIADO-EMBARCADO | `ui-atlas-256{.png,.json}`: 30 células, 1584×1320, 202166 B, ordem estável **[EV]** | 019/020 | — | — |
| 023 | `ui-atlas-128.png` (020 + tokens 013 + molduras 014/016) | PARCIAL | 25 células — só ícones 020; **zero** células de painéis/botões/slots/barras **[EV]** | 013/014/016 | Empacotar tokens/molduras na medida disponível ou registrar exclusão | — |
| 023 | `ui-atlas-64.png` (marcadores 021 + prompts 018) | PARCIAL | 8 células `marc-*`; **prompts 018 = 0/41** no atlas **[EV]** | 018/021 | Incluir prompts 64² e marcadores restantes | — |
| 023 | Layouts versionados com índice de célula nomeado | CRIADO-EMBARCADO | 3 JSONs com `coordenadas_por_slug`, grade e padding 4 declarados; `gen_atlas.py` versionado **[EV]** | pipeline 003 | — | — |
| 023 | Relatório de empacotamento (desperdício %, bytes vs teto §11.3) | PARCIAL | JSONs registram bytes/dimensões/células; campo de desperdício (%) e soma vs teto ausentes **[EV]** | síntese §11.3 | Anexar relatório com desperdício e enquadramento | — |
| 023 | Arquivos individuais de origem preservados ≥1 ciclo | CRIADO-EMBARCADO | PNGs individuais de ícones/paineis/prompts permanecem em `assets/core/ui/**` **[EV]** | — | — | — |
| 023 | Smoke no cliente renderizando slots/painel do atlas | BLOQUEADO | Grep *TextureAtlas/from_atlas* em `crates/` = 0, embora a API exista na 0.20.1 (docs.rs §3) **[EV]** | spike cliente | Smoke comparando atlas × PNGs individuais | spike cliente |
| 023 | `icones-atlas.png/json` extra (63 células mistas 2112²) | PARCIAL | Arquivo fora do §3: mistura famílias de tamanho na mesma textura, contra o LOCK do briefing 023 §2; não substitui os 3 atlas **[EV]** | 023 | Aposentar ou documentar como legado fora do 023 | decisão de pipeline |
| 024 | Tabela de 40 tokens × 5 temas (arquivo de dados) | CRIADO-EMBARCADO | `tokens.json`: 40 tokens × 5 temas (padrao/alto-contraste/protanopia/deuteranopia/tritanopia), grupos S/T/G/R/E/A/F completos **[EV]** | 001, 013 | — | — |
| 024 | Aprovação/substituição pela direção de arte (001) — fora do provisório | PARCIAL | `tokens.json` segue `0.1.0-provisoria` e declara derivação pendente de 001; `assets/art-direction-brief.md` já existe no disco (nota do tokens está datada) mas nenhum veredito de aprovação localizado regravou a tabela **[EV]** | 001 | Re-derivar/aprovar a paleta contra o brief 001 e bumpar versão | aprovação 001 |
| 024 | Razões de contraste medidas vs `painel` (40×5) | CRIADO-EMBARCADO | `contraste_medido_vs_painel` por tema no JSON (ex.: B texto 21.0) **[EV]** | — | — | — |
| 024 | Contraste vs fundo de mundo mais claro do cliente (1080p) | NAO-CRIADO | JSON só traz `contraste_medido_vs_painel`; nenhuma medida vs mundo **[EV]** | cliente (captura) | Medir pares contra o fundo claro do mapa | — |
| 024 | Hex exatos Okabe–Ito com fonte primária arquivada | PARCIAL | Tokens C1–C3 usam reproduções publicadas declaradas **[NV]** no próprio JSON (`derivacao.okabe_ito`); web confirma que a primária (jfly.uni-koeln.de/color) publica a paleta como imagem Fig.16/17, **sem tabela hex textual** (§3) **[EV]** | fonte primária | Derivar C por faixas validadas (§5) ou arquivar fonte secundária com hex | fonte primária sem hex |
| 024 | Temas C1 (protanopia) × C2 (deuteranopia) diferenciados | PARCIAL | Tabelas C1 e C2 **idênticas** caractere a caractere (igualdade verificada por script sobre o JSON) — diferenciação/simulação não demonstrada **[EV]** | simulação de daltonismo | Diferenciar C1×C2 e validar por simulação registrada | — |
| 024 | Capturas 014/015/017/020/021 sob C1–C3 + teste cego em cinza | BLOQUEADO | Componentes não montados no cliente; nenhuma captura simulada no repo **[EV]** | spike cliente, teste com jogador | Capturar sob C1–C3 + teste cego em escala de cinza | spike cliente + teste com jogador |
| 024 | Tema B alto contraste ≥7:1 (texto) medido | CRIADO-EMBARCADO | Tabela B: texto/texto-secundario/numero = 21.0, desabilitado = 12.55 vs painel **[EV]** | — | — | — |
| 024 | Adoção em runtime (troca A→B→C sem redesenhar ícones) | BLOQUEADO | Grep `tokens.json` em `crates/` = 0; cliente segue com literais `Color::srgb` soltos **[EV]** | spike cliente | Consumir tokens.json no cliente e provar troca por captura | spike cliente |
| 010–024 | Fusão dos fragmentos em `assets/manifest.json` oficial | PARCIAL | Fragmentos completos em `tools/originals/manifest-fragments/007-010-012.json` e `013-024.json`; `assets/manifest.json` tem só 1 entrada pré-existente (fonte-noto-sans-regular) — viola a regra do `ui/README.md` p/ todo o bloco **[EV]** | 003 | Rodar fusão e conferir hashes antes de qualquer commit | merge de manifesto |
| 010–024 | Versionamento (commit) dos artefatos criados | NAO-CRIADO | `git status --porcelain`: `assets/core/ui/`, 5 subpastas de `assets/fonts/`, `tools/originals/ui/`, `assets/manifest.json` = `??` (untracked) **[EV]** | git | Commitar com staging explícito por caminho (nunca `git add -A`) | — |

## 3. Confirmações web (só caminhos faltantes) e bloqueadores principais

- **9-slice/atlas na pinada (013/014/015/023): [EV]** docs.rs
  `bevy_ui 0.20.1` — `ImageNode` tem `image_mode: NodeImageMode`,
  `from_atlas_image` e `with_rect`; logo o caminho de API existe na
  versão pinada. O spike **local** (variante sliced × 9 `ImageNode`s ×
  bordas por componentes) continua **[NV]**/não executado — por isso as
  linhas de fiação/smoke seguem BLOQUEADO por spike cliente, não por
  disponibilidade de caminho.
- **Okabe–Ito (024): [EV]** página primária
  https://jfly.uni-koeln.de/color/ (Okabe & Ito) publica a paleta
  barrier-free como imagens (Fig. 16/17) e princípios de codificação
  redundante, **sem tabela de hex textuais** — confirma o **[NV]** já
  declarado em `tokens.json`. Caminho restante: derivar C1–C3 por faixas
  seguras validadas (briefing 024 §5) ou arquivar fonte secundária com hex.
  Busca web foi limitada (HTTP 429); as confirmações acima foram por
  fetch direto às URLs primárias já citadas nos briefings.

### Bloqueadores principais (ordem de destrave)

1. **Spike cliente/sim não executado** — trava 014 (véu cônico), 015
   (anel paramétrico/arco), 013/022/024 (fiação, fila de legendas, troca
   de tema), todos os smokes e capturas de QA. Hoje o cliente carrega só
   `NotoSans-Regular.ttf` e um `Text` único; 0 consumo de tokens/atlas/
   fontes novas em `crates/`.
2. **Testes com jogador não executados** — teste cego 24 px (019), teste
   cego de estados 16 px (020), leitura em cinza/sem avatar (021) e
   capturas C1–C3 (024) não têm nenhum placar/registro; o fragmento de
   manifesto declara teste cego **[NV]**.
3. **Manifesto oficial não fundido + artefatos untracked** — fragmentos
   007-010-012 e 013-024 completos fora de `assets/manifest.json`;
   todo o bloco novo está `??` no git. Sem merge/commit, nada do bloco
   conta como entregue pelo critério do próprio `assets/core/ui/README.md`.
4. **Provas visuais/QA ausentes** — amostras de fonte (010/011/012),
   inspeção visual de desenho (auditoria só de cmap), grades de contato
   (013/019/020) e amostras de legenda pt-BR/DE (022): produção simples,
   não bloqueada, apenas não feita.
5. **Fonte primária Okabe–Ito sem hex (024)** — caminhos C1–C3 seguem
   **[NV]**; agravado pela igualdade literal C1 = C2 no JSON atual.
6. **Aprovação 001 pendente para a paleta (024)** — tabela permanece
   `0.1.0-provisoria` mesmo com `art-direction-brief.md` já no disco.
