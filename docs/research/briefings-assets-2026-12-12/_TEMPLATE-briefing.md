# TEMPLATE — Briefing de asset (Insurgência, 2026-12-12)

> Preencher TODAS as seções. Arquivo = `NNN__slug-pt-br.md` (3 dígitos = ordem de criação).
> Verificação web ao vivo em fontes primárias; marcar **[EV]** (visto na fonte, com URL)
> ou **[NV]** (não verificado — nunca inventar licença, dimensão, preço ou URL).
> Base: `docs/research/2026-12-12-assets-insurgencia.md` (síntese) + GDD citado por §.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | NNN__slug |
| Asset (pt-BR) | |
| Categoria | ambiente / personagem / prop / vfx / áudio / música / ui / 2d / vídeo / distribuição / fundação |
| Onda de criação | bloco NNN (ver §Ordenação) |
| Prioridade | P0 / P1 / P2 |
| Depende de (IDs) | |
| Bloqueia (IDs) | |
| Impacto no jogador | legibilidade de gameplay / identidade / imersão / acessibilidade |
| Esforço estimado | S / M / L / XL (justificar em 1 linha) |
| Estado no repo hoje | existe procedural / existe arquivo / ausente / legado |

## 1. Objetivo e papel no jogo
O que o jogador vê/ouve/faz com isto; sistema/mecânica ligada (comando do sim, § do GDD,
habilidade Q/W/E/R, evento). O que acontece se estiver ausente (fallback greybox).

## 2. Direção (visual/sonora/de conteúdo)
Silhueta, paleta por rota, materiais, luz, forma; ou timbre/ambiente sonoro; ou tom de texto.
LOCKS (o que não pode mudar entre variantes) e EXCLUDES (texto em IA, estereótipo,
magia/efeito fantástico, marca real, referência a artista vivo).

## 3. Entregáveis (lista fechada)
Cada arquivo/variante/estado/tamanho/clipe/stem/tela, um por linha. Sem item vago
("vários props") — enumerar.

## 4. Especificações técnicas
Formato Bevy 0.20.1 (GLB sem Draco/meshopt; PNG→GLB ou KTX2 externo; OGG Vorbis;
TTF; SVG só autoria), dimensões (m/pixels), tris/tamanho, pivôs/sockets/nomes,
loops/durações, loudness, alvos de UI, codec de vídeo — sempre com fonte [EV] ou [NV].

## 5. Caminho de produção
Passos numerados: fonte CC0 verificada (URL+licença [EV]) OU original (Blender/
procedural/Inkscape/Krita/gravação) OU encomenda (cessão escrita FOSS). Ferramentas
com licença quando relevante. O que é greybox provisório vs. final.

## 6. Licença e proveniência (ação obrigatória)
Snapshot datado da licença, campos do manifesto (§11 da síntese), crédito devido,
restrições (QAL/BY-SA/NC/ND = fora do pacote), pendências [NV].

## 7. Acessibilidade e localização
Legenda equivalente, daltonismo (forma+número, nunca só cor), escala 200%, pt-BR
(glifos/texto), termos estrangeiros glossados na 1ª ocorrência no material final.

## 8. QA — critérios de aceitação (checáveis)
Checklist mensurável: validator/revisão em engine ou escala nativa, tamanhos, tris,
licença arquivada, screenshot/captura de referência quando aplicável.

## 9. Riscos, alternativas e pendências [NV]
O que pode falhar, fallback, decisões que dependem de spike/outro ID.

---

## Ordenação dos arquivos (blocos = ordem de criação)

Critério: dependência primeiro (bloqueador antes do bloqueado), depois prioridade
P0>P1>P2, impacto de legibilidade, risco jurídico/técnico (decidir cedo), esforço
(quick wins dentro da mesma onda). Números são ondas de produção paralelizáveis,
não calendário serial.

| Bloco | Conteúdo |
|---|---|
| 000 | ÍNDICE (coordenador) |
| 001–002 | direção de arte travada · logo/marca |
| 003–007 | manifesto/pipeline/QA · spikes Bevy (anim, partículas, captura, textura) |
| 008–009 | favicon · ícone de app/janela |
| 010–024 | fontes, tokens de UI, HUD P0, ícones, prompts |
| 030–035 | rig RI-HUM-01, biblioteca de animações, rig quadrúpede, clipes originais |
| 040–051 | props P0 sem visual no sim (barricada…bandeiras) |
| 055–066 | VFX materiais |
| 070–079 | seis funções + Súdito-trabalhador + guarda + animal-ameaça + turnarounds |
| 080–095 | ambiente (`080–086` transversal/Superior · `087–094` Central/Delta/Ilha · `095` dressing) |
| 100–110 | props P1 completos (oficina, máquinas, aqueduto, caravana…) |
| 120–131 | variantes Corporação, PNJs completos, fauna ambiente, acessibilidade corporal |
| 140–157 | áudio SFX/vozes/beds/legendas/mixagem |
| 160–166 | música: stems, pulso (gate de emenda), encomendas, kit streamer |
| 170–177 | texturas e decals |
| 178–189 | cartazes, murais, key art, concepts, retratos, masters sociais |
| 200–206 | componentes de UI restantes (vitais, mapa, loja…) |
| 207–218 | telas completas |
| 220–239 | vídeo/motion (220–228 sequências in-engine · 229–239 entregáveis externos) |
| 240–254 | distribuição/loja/comunidade/press kit |
| 255–257 | auditoria final de pacote, revisão anual de licenças, correção de créditos |
