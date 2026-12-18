# 018 — Prompts de controle e entrada (keycaps)

> Briefing de asset (Insurgência, 2026-12-12). Base: síntese §7.2/§7.3 e GDD §12.2/§12.5. **[EV]** com URL; **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 018__prompts-controle-input |
| Asset (pt-BR) | Prompts de controle: keycaps de teclado, Xbox e PlayStation genérico + tecla em branco remapeável |
| Categoria | ui (ícones de entrada) |
| Onda de criação | bloco 010–024 |
| Prioridade | P0 |
| Depende de (IDs) | — (fonte CC0 verificada; sem dependência interna) |
| Bloqueia (IDs) | 014 (keycaps dos slots), 016 (chip de soltura), telas 207–218 (dicas) |
| Impacto no jogador | aprendizagem (onboarding aprendendo fazendo — GDD §12.5) + remapeamento |
| Esforço estimado | S — curadoria e exportação de pacote CC0 já pronto; sem desenho |
| Estado no repo hoje | ausente — controles são teclas cruas no código (`KeyCode::KeyB` etc.) sem nenhum prompt visual **[EV local]** |

## 1. Objetivo e papel no jogo

Glifos de botão do **dispositivo ativo** para: mover (botão direito do mouse / analógico), interagir/canalizar (F / botão secundário), Q/W/E/R, sinalizar sincronia (Espaço / botão principal), sair da ilha (manter G 1 s / LB-L1) — tabela do GDD §12.2 **[EV local]**, com a alternativa de console marcada **[SUPOSIÇÃO]** no GDD. A dica contextual de F a ≤2 m da primeira alavanca em ≤1 s (GDD §12.5) é o uso canônico: o jogador aprende interagindo. Sem prompts, toda dica vira texto ("aperte a tecla...") e o remapeamento (GDD §12.4) fica invisível. Fallback greybox: keycap genérica em branco + texto (`[F]`) do token 013.

## 2. Direção (visual/sonora/de conteúdo)

- Keycap de teclado: tecla física em branco com a letra **em texto vivo sobreposta** (nunca letra desenhada na imagem — remapeamento troca a tecla sem redesenhar nada).
- Xbox: glifo de botão sem marca além da letra/símbolo funcional (A/B/X/Y/LB/RB) conforme o pacote; PlayStation: **genérico** (forma/símbolo ○×△□ sem logotipo Sony) — exclusão de marca real (§3).
- LOCKS: um dispositivo por vez (o ativo; troca ao primeiro uso do outro); tamanho de exibição = altura do texto da linha onde o prompt vive (XAG 101: glifos acompanham a escala até 200% **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display ).
- EXCLUDES: logotipos de fabricante em keycaps de gameplay (risco de marca; o pacote-in-fonte já traz famílias por plataforma — usar a genérica quando houver dúvida); prompts de mouse com 3D renderizado "fotográfico"; seta de teclado como emoji/glifo de fonte (é imagem deste pacote ou do 021).

## 3. Entregáveis (lista fechada)

Curadoria do pacote Kenney Input Prompts (ver §5) exportada em `assets/ui/` nos tamanhos do §4:

1. Teclado: moldura de tecla em branco (3 tamanhos de largura: 1 tecla, tecla larga, barra de espaço) — 3 peças (a letra vai em texto).
2. Teclado: conjunto de símbolos funcionais sem letra — setas direcionais (4), mouse esquerdo/direito/clique (3), manter-pressionado (overlay de anel, 1).
3. Xbox: A, B, X, Y, LB, RB, LT, RT (+ D-pad como 4 direções) — 12 peças.
4. PlayStation genérico: ○, ×, △, □, L1, R1, L2, R2 (+ D-pad 4) — 12 peças, **só** se o pacote não embutir logotipo nas peças escolhidas; na dúvida, usar a forma genérica do pacote.
5. Genérico de ação (sem plataforma): interagir [F], canalizar (manter), confirmar, cancelar — 4 peças para telas de remapeamento.
6. Overlay "manter" (anel que fecha) + overlay "soltar" — 2 peças para dicas de canalização (016).
7. Manifesto de curadoria: nome do arquivo-fonte no pacote, plataforma, função mapeada (ação do GDD §12.2), hash do export.

Total fechado: 3 + 8 + 12 + 12 + 4 + 2 = **41 peças** exportadas (subconjunto dos 1.500 assets do pacote-fonte **[EV]** — https://kenney.nl/assets/input-prompts ).

### Estados / foco / alvos

- Estados: normal, ativo-na-dica (destacado por contraste de moldura), e "input errado" só em texto (nunca piscando o prompt).
- Foco: prompts dentro de telas focáveis herdam o foco do botão dono (013); prompt sozinho **nunca** é focável.
- Alvos: prompt é decorativo-informativo — a área clicável/focável é o controle dono (≥44 lógicos, 013); o glifo nunca é o alvo.

## 4. Especificações técnicas

- Fonte primária verificada: **Input Prompts — Kenney**, 1.500 assets a 64×64, CC0, famílias Xbox 360/One/Series, PlayStation 1–5, teclado & mouse, genéricos e overlays **[EV]** — https://kenney.nl/assets/input-prompts . Exportar ao tamanho de exibição (síntese §7.2: "ao tamanho de exibição") a partir do PNG 64×64 do pacote; não upscaling além de 2× do nativo sem re-renderização registrada.
- Runtime: `ImageNode` do `bevy_ui` 0.20.1 **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/widget/struct.ImageNode.html ; sem SVG em runtime (síntese §0.3).
- Altura do glifo = altura do corpo do texto adjacente (XAG 101: texto dentro de glifo e glifo escalam até 200% **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display ). Letra da tecla em texto Noto (010) dimensiona junto.
- Remapeamento: a peça é só a moldura; a letra/símbolo é texto vivo trocado pela configuração (nunca redesenhar PNG por tecla remapeada — inviável).

## 5. Caminho de produção

1. Baixar o pacote da página oficial (CC0 **[EV]** — https://kenney.nl/assets/input-prompts ; termos gerais em https://kenney.nl/support — "all game assets on the asset pages are public domain licensed (CC0)").
2. Curadoria peça a peça contra a tabela do GDD §12.2 (ação → prompt por família); registrar no manifesto (§3 item 7) o deslize nome-fonte → função. Nomes internos do zip: **[NV]** item a item até a auditoria do download (síntese §1.5/§13.4) — nunca inventar nome de arquivo do pacote.
3. Exportar 41 peças RGBA nos tamanhos de uso (24/32/48 px de altura) com alfa real conferido (raster QA).
4. Greybox enquanto a curadoria não fecha: moldura em branco do 013 + `[tecla]` em texto.
5. Família PlayStation: se qualquer peça escolhida embutir logotipo, trocar pela forma genérica ou remover a família (decisão registrada; gameplay nunca depende de logotipo).

## 6. Licença e proveniência (ação obrigatória)

- Licença: CC0-1.0 **[EV]** — https://kenney.nl/assets/input-prompts (selo "CC0 License" na página) e https://kenney.nl/support ("Atribuição não requerida"; refira-se ao Kenney só como apoio, sem usar o logo dele separadamente).
- Snapshot datado da página/licença + manifesto por peça exportada (`licenca_spdx=CC0-1.0`, fonte_url da página do pacote, hash do PNG exportado, nome do arquivo-fonte **[NV]** até a auditoria do zip).
- Nenhum crédito obrigatório; crédito voluntário "prompts de controle: Kenney (CC0)" nos créditos por cortesia.
- Restrição prática (não jurídica): marcas de plataforma — ver §2/§5 item 5.

## 7. Acessibilidade e localização

- Prompt sempre acompanhado do **nome da ação em texto** na dica ("Interagir", "Canalizar — manter") — nunca só o glifo (XAG 103 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-103-additional-cues ; WCAG 1.1.1 conteúdo não textual **[EV]** — https://www.w3.org/TR/WCAG22/ ).
- Escala: glifo acompanha o texto até 200% (XAG 101 **[EV]** — mesmas URLs do §4); a moldura em branco garante que qualquer letra pt-BR/DE remapeada caiba (auditoria de glifos é dos briefings 010/011, não deste pacote).
- Contraste da letra sobre a tecla ≥4,5:1 (WCAG 1.4.3) e da moldura ≥3:1 contra o painel (1.4.11) **[EV]** — https://www.w3.org/TR/WCAG22/ .
- Remapeamento com uma mão (GDD §12.4): o prompt reflete o perfil ativo sem redesenho — é a razão de a letra ser texto vivo.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 41 peças exportadas com manifesto nome-a-nome e hashes; nenhuma peça fora da curadoria.
- [ ] Dica de F a ≤2 m da primeira alavanca aparece em ≤1 s e some após o primeiro acerto (GDD §12.5) — captura de teste.
- [ ] Troca de dispositivo (teclado→gamepad) troca os prompts sem sobreposição das duas famílias.
- [ ] Remapear sincronia para outra tecla troca o prompt exibido sem redesenhar arquivo (prova funcional).
- [ ] Nenhuma peça final com logotipo de fabricante embutido (inspeção visual peça a peça registrada).

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** Nomes exatos dos arquivos dentro do zip do pacote até a auditoria do download — o manifesto nasce na curadoria, não antes.
- **[SUPOSIÇÃO]** do GDD §12.2: mapeamento de console inteiro é proposta — prompts de gamepad são P0 como biblioteca, mas o mapeamento final depende de teste com jogador (registrar como pendência de design, não de arte).
- Risco: estilo dos prompts (64² ilustrado) destoar dos tokens 013 — mitigação: moldura própria do 013 com miolo do pacote quando o contraste de estilo incomodar (decisão visual no spike de tela 207+).
- Alternativa recusada: desenhar keycaps próprias do zero — custo sem ganho; CC0 verificado já resolve.
