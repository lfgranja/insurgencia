# 024 — Tokens de cores, temas e daltonismo

> Briefing de asset (Insurgência, 2026-12-12). Base: síntese §7.3 e GDD §12.4/§13.3. **[EV]** com URL; **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 024__tokens-cores-temas-daltonismo |
| Asset (pt-BR) | Tokens de cor (paleta de UI), tema de alto contraste e temas de daltonismo |
| Categoria | ui / fundação |
| Onda de criação | bloco 010–024 |
| Prioridade | P0 |
| Depende de (IDs) | 001 (paleta por ilha do GDD §13.3, ainda **[HIPÓTESE]**), 013 (tokens consomem as cores) |
| Bloqueia (IDs) | 014, 015, 016, 017, 019, 020, 021, 022, 023 (todos leem estes tokens) |
| Impacto no jogador | acessibilidade (daltonismo, baixo contraste) + identidade (paleta material por rota) |
| Esforço estimado | M — tabela fechada de ~40 tokens + prova de contraste; o desenho de formas já existe nos outros IDs |
| Estado no repo hoje | ausente — cores são literais soltos no código do cliente (`Color::srgb(...)` espalhado) **[EV local]** |

## 1. Objetivo e papel no jogo

Tabela única de tokens de cor para toda a UI: superfícies (painéis), texto, bordas/foco, recursos, estados de ilha/efeitos, afiliações (Comuna/Corporação/neutro) e os temas alternativos — **alto contraste** (≥7:1) e **daltonismo** (troca de paleta com formas intactas). É a fonte de verdade que os briefings 013–023 consomem: se um token muda aqui, muda em todo lugar. Sem ela, cada componente inventa cor (o estado atual: literais `srgb` soltos no `main.rs` **[EV local]**) e o filtro de daltonismo prometido no GDD §12.4 ("os estados pendente/pronta/falha continuam distinguíveis pelo número e pelo formato") vira promessa sem mecanismo. Fallback greybox: conjunto único padrão (tema A) com os tokens já parametrizados no 013, mesmo sem os temas B/C prontos.

## 2. Direção (visual/sonora/de conteúdo)

- Paleta material, dessaturada o suficiente para não brigar com o mundo low-poly: superfícies grafite-quentes (não preto azulado sci-fi), texto osso, acentos por **material** (terracota = Comuna/ação, ocre = atenção, verde-água = pronto/confirmação, vermelho-tijolo = falha/expulsão) — derivada da tabela de ilhas do GDD §13.3 **[EV local]**, marcada **[HIPÓTESE]** lá (Floresta verde-água/terracota/cinza-pedra; Cidade cinza-concreto/ocre/faixa vermelha; Industrial ferrugem/grafite/amarelo de segurança; Delta verde-pântano/barro/azul raso; Ilha Central neutra de gesso **[HIPÓTESE]**).
- Temas: **A** padrão; **B** alto contraste (superfícies) ≥7:1 em todo par texto/fundo e ≥4,5:1 nos gráficos essenciais; **C1/C2/C3** daltonismo (protanopia, deuteranopia, tritanopia) — trocam **só** os valores dos tokens de cor; nenhuma forma, ícone, número ou posição muda.
- LOCKS: pares proibidos em todos os temas (vermelho×verde como único sinal, âmbar×verde) — já nascem proibidos no tema A (XAG 102 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-102-contrast : "Red and green together commonly fail… Pair color with shape/text").
- EXCLUDES: cor de equipe como cor de pele/aura de personagem (faixa geométrica, síntese §2.3); gradiente arco-íris de "tema"; cor como canal único em qualquer token semântico.

## 3. Entregáveis (lista fechada)

Tabela de tokens versionada (arquivo de dados + tabela legível neste diretório de briefings como anexo do manifesto), grupos fechados:

1. **Superfícies** (6): `painel`, `painel-elevado`, `fundo-modal`, `trilho`, `slot`, `slotUlt` (ultimate).
2. **Texto** (5): `texto`, `texto-secundario`, `texto-desabilitado`, `numero`, `numero-alerta`.
3. **Gráficos e foco** (7): `borda`, `foco`, `foco-duplo`, `halo-marcador`, `hover`, `desabilitado-grafico`, `selecao`.
4. **Recursos** (3): `ouro`, `materiais`, `suprimentos` (tokens de tint dos ícones do 020 — o ícone continua distinguível por forma).
5. **Estados de ilha/efeitos** (8 + 4): os 8 estados do 020 + `pronta`, `falha`, `gas`, `silencio`.
6. **Afiliação** (3): `comuna`, `corporacao`, `neutro` (faixas/marcadores do 021).
7. **Feedback** (4): `ganho`, `gasto`, `erro-cancelamento`, `confirmacao`.

**40 tokens nominais** (6+5+7+3+12+3+4 = 40). Cada token: valor nos temas A, B, C1, C2, C3 (5 valores) + razão de contraste medida contra `painel` e contra o fundo de mundo mais claro do cliente (1080p) — tabela de 40×5 com as razões ao lado.

### Estados / foco / alvos (herança normativa)

- Este ID não desenha componentes; ele **fixa** os valores que os estados dos outros IDs usam: foco = token `foco`+`foco-duplo` (2.4.11/2.4.13 **[EV]** — https://www.w3.org/TR/WCAG22/ ), desabilitado = `texto-desabilitado`+`desabilitado-grafico` (mínimo 3:1 para inativo, XAG 102 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-102-contrast ).
- Nenhum token pode ser usado como canal único: cada token semântico dos grupos 5–7 é obrigado a parear com forma/número dos IDs 014–021 (verificação cruzada no QA).

## 4. Especificações técnicas

- Formato: tabela de dados (JSON ou equivalente do pipeline 003) + constantes geradas para o cliente; valores em sRGB hex com espaço declarado. O `bevy_ui`/cores do Bevy 0.20.1 consomem `Color::srgb` **[EV local]** (padrão já usado no cliente); conversão exata hex→`Color` é trivial e não depende de API nova.
- Razões normativas **[EV]**: texto normal ≥4,5:1; texto grande ≥3:1; elementos não-textuais/gráficos ≥3:1; modo alto contraste ≥7:1 (WCAG 1.4.3/1.4.6/1.4.11 **[EV]** — https://www.w3.org/TR/WCAG22/ ; XAG 102 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-102-contrast com a tabela de "grande" por plataforma/resolução).
- Daltonismo sem tocar formas: WCAG 1.4.1 (cor nunca canal único **[EV]** — mesma URL WCAG) + XAG 103 (múltiplos canais; cores configuráveis pelo jogador **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-103-additional-cues ).
- Medição: ferramenta de contraste (Colour Contrast Analyser ou equivalente registrada) sobre os pares declarados; simulador de daltonismo (Color Oracle ou equivalente) nas capturas dos IDs 014/015/020/021 em C1–C3.
- Hexagramas Okabe–Ito exatos para os temas C: **[NV]** (síntese §13.8) — se forem adotados como base, os valores exatos entram com fonte primária arquivada; sem fonte, os temas C são derivados por faixas seguras (azul/âmbar independentes de vermelho-verde) e validados por simulação, não por nome de paleta famosa.

## 5. Caminho de produção

1. Derivar o tema A da paleta de ilhas do GDD §13.3 **[HIPÓTESE]** (não canonizar valores que a §13.3 não fixa — a tabela deste ID é a proposta a aprovar na direção 001).
2. Construir B por elevação de contraste sobre A (mesma estrutura, superfícies/textos extremos) e C1–C3 por substituição dos tokens semânticos dos grupos 4–7, mantendo superfícies/texto de A quando o contraste permitir.
3. Medir todas as razões (§4) e anexar a tabela; reprovar token = ajustar valor e remediar, nunca baixar o piso.
4. Publicar a tabela como dado do pipeline 003 e consumir nos IDs 013–023 (tints de ícone, fundos, bordas) — ícones monocromáticos recebem tint por token, o que barateia os temas.
5. Greybox: tema A sozinho já desbloqueia 013–021; B/C entram como troca de tabela, sem redesenho.

## 6. Licença e proveniência (ação obrigatória)

- Tabela de cores: original do projeto (sem licença de terceiro em valores numéricos); se valores Okabe–Ito forem copiados de fonte primária, arquivar a fonte com data **[NV]** até fazê-lo — não citar a paleta de memória.
- Manifesto: 1 linha (tabela de tokens) + registro das ferramentas de medição/simulação (nome+versão) na verificação.

## 7. Acessibilidade e localização

- É o artefato que torna o GDD §12.4 executável: estados de sincronia distinguíveis por número/forma com qualquer tema (015), legendas legíveis em B (022), recursos por forma+token (017/020).
- Configuração pelo jogador: temas A/B/C são selecionáveis e persistidos (telas 207+); cores de elementos-chave configuráveis quando a XAG 103 o pede **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-103-additional-cues (escopo mínimo: afiliações do 021).
- Escala 200% não muda cor alguma (tokens são independentes de `RemSize` **[EV]** — https://docs.rs/bevy_text/0.20.1/bevy_text/ ).
- pt-BR/DE neutros (tokens não contêm texto).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Tabela de 40 tokens × 5 temas publicada com razões de contraste medidas por par (nenhum abaixo dos pisos do §4).
- [ ] Capturas de 014/015/017/020/021 sob C1/C2/C3 simulados: estados/afiliações distinguíveis por forma (teste cego em escala de cinza incluso).
- [ ] Tema B: todo par texto/fundo ≥7:1 medido; nenhum token de estado vira canal único.
- [ ] Nenhum par vermelho×verde como portador único de significado em nenhum tema (auditoria da tabela).
- [ ] Trocar A→B→C em runtime não redesenha nenhum ícone (só tint/tabela) — prova por captura antes/depois pixel-comparável em forma.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** Valores exatos Okabe–Ito e sua fonte primária (síntese §13.8) — não usar de memória; ou arquivar a fonte, ou derivar por faixas validadas (§5).
- **[HIPÓTESE]** Paleta §13.3 inteira: a direção 001 pode trocar tons; os **pisos de contraste e a estrutura de temas** sobrevivem a qualquer troca.
- Risco: tema B "lavar" a identidade (tudo preto/branco) — mitigação: B eleva contraste mantendo os matizes dos grupos 4–7 onde os pisos permitirem.
- Alternativa recusada: filtro único de daltonismo aplicado como pós-processo de tela (muda o mundo, não só a UI, e não garante pares) — temas por token são a especificação.
