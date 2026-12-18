# 010 — Fontes Noto Sans: completar pesos estáticos

> Briefing de asset (Insurgência, 2026-12-12). Base: síntese `docs/research/2026-12-12-assets-insurgencia.md` §7.1 e GDD §12. Verificação ao vivo em fontes primárias: **[EV]** com URL, **[NV]** não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 010__fontes-noto-completar-pesos |
| Asset (pt-BR) | Família Noto Sans completa (corpo de texto da interface) |
| Categoria | ui / fundação |
| Onda de criação | bloco 010–024 |
| Prioridade | P0 |
| Depende de (IDs) | 003 (manifesto/pipeline/QA) |
| Bloqueia (IDs) | 011, 012, 013, 014, 015, 016, 017, 018, 022, 024 |
| Impacto no jogador | legibilidade de gameplay + acessibilidade (toda a HUD — interface de cabeça — depende dela) |
| Esforço estimado | S — vendorizar 3 arquivos estáticos já publicados + auditoria de glifos; sem desenho novo |
| Estado no repo hoje | existe arquivo parcial: só `NotoSans-Regular.ttf` (peso 400) em `assets/fonts/` **[EV local]** |

## 1. Objetivo e papel no jogo

É a fonte de corpo da HUD inteira: diálogos, legendas, rótulos, dicas de habilidade, painéis e o texto de estado atual. Hoje o cliente carrega **uma única** fonte — `fontes.load("fonts/NotoSans-Regular.ttf")` em `crates/cliente/src/main.rs:567` **[EV local]** — e exibe tudo num único `Text` absoluto (`top: px(14)`, `left: px(14)`, 20 px) atualizado por *polling* (leitura repetida a cada quadro) em `atualizar_texto` **[EV local]**. Sem os pesos 600/700/800, qualquer hierarquia tipográfica (título de painel, número de recurso, alerta) só pode ser simulada esticando o peso 400, o que quebra a legibilidade e a identidade. O fallback greybox (caixa cinza sem texto) já é o estado atual disfarçado: texto corrido ilegível em combate. Ligação com sistemas: GDD §12.3 (todos os elementos de interface), §12.4 (contraste/legendas), §10 (nomes de habilidade Q/W/E/R exibidos nos slots do briefing 014).

## 2. Direção (visual/sonora/de conteúdo)

- Silhueta neutra, humanista, sem serifa: a voz "documento de assembleia", não a voz de pôster. Contraste baixo, aberturas generosas, `ç/ã/õ` desenhados com respiro (crítico em "INSURGÊNCIA", "CANALIZAÇÃO", "MONOPÓLIO").
- Papéis por peso (fechados): **400** corpo e legendas; **600** rótulos de painel e nomes de ilha; **700** números de recurso, títulos de seção, ênfase de alerta; **800** somente títulos curtos de HUD (nunca corpo corrido, nunca texto menor que 18 px lógicos).
- LOCKS: métricas verticais idênticas entre pesos (para trocar peso sem deslocar o layout); glifos pt-BR e DE idênticos ao arquivo 400 já vendorizado (auditoria §4); mesmo desenho-base do Noto Sans publicado (não redesenhar).
- EXCLUDES: itálico nos pesos novos (não pedido neste briefing; se entrar, é arquivo separado); pesos 100–300 (texto fantasma ilegível sobre o mundo 3D); emojis como glifo (símbolo vira ícone-imagem, briefings 019–021); texto em maiúsculas como recurso permanente (XAG 101 pede capitalização de frase configurável **[EV]**).

## 3. Entregáveis (lista fechada)

1. `assets/fonts/NotoSans-SemiBold.ttf` — peso 600 estático, sem subset.
2. `assets/fonts/NotoSans-Bold.ttf` — peso 700 estático, sem subset.
3. `assets/fonts/NotoSans-ExtraBold.ttf` — peso 800 estático, sem subset.
4. `assets/fonts/NotoSans-Regular.ttf` — **mantido como está**, com hash reconferido no manifesto.
5. `assets/fonts/OFL.txt` — **mantido/reconferido** (já existe **[EV local]**); um texto OFL por família vendorizada.
6. Linha no manifesto de proveniência por arquivo (§6) + nota em `docs/governance/font-provenance.md` (atualizar a lista, não reescrever o histórico).
7. Relatório de auditoria de glifos (§4) arquivado ao lado do manifesto — sem ele, o arquivo não entra no pacote.
8. Quatro amostras renderizadas em tamanho nativo (18/26/36/72 px lógicos) sobre fundo claro e escuro, para o QA do briefing 013.

Nenhum outro peso, estilo ou formato (`.woff2`, `.otf`, TTC, variável) entra neste ID.

## 4. Especificações técnicas

### 4.1 Pesos e formato

- Formato: TTF estático por peso (`.ttf`). O `FontLoader` do Bevy 0.20.1 carrega fontes como *assets* (ativos) **[EV]** — https://docs.rs/bevy_text/0.20.1/bevy_text/ — e o cliente já consome `.ttf` assim hoje **[EV local]**. Suporte a fonte variável/TTC na 0.20.1 pinada: **[NV]** (síntese §13.2) — por isso **estáticos**, instanciados na fonte primária, nunca o arquivo variável cru.
- Fonte primária do desenho: `NotoSans[wdth,wght].ttf` é o arquivo variável publicado no Google Fonts, eixo `wght` 100–900 e `wdth` 62,5–100, licença OFL **[EV]** — https://raw.githubusercontent.com/google/fonts/main/ofl/notosans/METADATA.pb . Os pesos 600/700/800 são instanciações desse eixo na largura normal (wdth=100), exatamente como a Fontsource publica pesos separados **[EV]** — https://fontsource.org/fonts/noto-sans (página declara OFL-1.1 e variação de peso 100–900) e https://fontsource.org/docs/getting-started/introduction (auto-hospedagem com travamento de versão).
- Tamanhos de exibição: corpo nunca abaixo de 18 px lógicos em PC/1080p nem 26 px em console/1080p, escalando até 200% (briefing 013/024 e XAG 101 **[EV]**, ver §7).
- Orçamento: os 4 arquivos juntos devem ficar abaixo do teto de fontes da síntese §11.3 (0,5 MB por pacote de módulo; 2 MB no cliente) — conferir byte a byte no manifesto; estouro = investigar subset só depois da auditoria (§4.2), nunca antes.

### 4.2 Subsets

- **Nenhum subset aplicado neste ID.** O arquivo completo (latin + latin-ext + demais scripts que vierem da fonte) é vendorizado como publicado. Motivo: a síntese §7.1 manda adquirir "só `.ttf` completos (não subsetar sem provar fallback)"; a lista de subsets declarados no METADATA.pb inclui `latin` e `latin-ext` **[EV]** — https://raw.githubusercontent.com/google/fonts/main/ofl/notosans/METADATA.pb — mas subsetar latin-ext fora é exatamente como se perde `Á`, `Ç`, `ß` num fallback silencioso. Subset é decisão futura com prova de cobertura, não otimização de entrada.
- Fallback de fonte no Bevy 0.20.1 para glifos ausentes: **[NV]** (síntese §13.2) — não depender dele.

### 4.3 Auditoria de glifos pt-BR (obrigatória, arquivo a arquivo)

Conferir presença **e** desenho correto, nos 4 pesos, de:

- Vogais acentuadas pt-BR: `Á À Â Ã É Ê Í Ó Ô Õ Ú Ç` e minúsculas `á à â ã é ê í ó ô õ ú ç`.
- Ordinal/ativo: `ª º`, sinais diacríticos combinantes quando usados no texto final.
- Sinais de uso em HUD: `· – — ‘’ “ ” « » • × ÷ ± ² ³ § ¶` e setas `↑ ↓ ← →`.
- Frase-teste obrigatória renderizada em cada peso: `INSURGÊNCIA · CANALIZAÇÃO · MONOPÓLIO · SINCRONIA — 0123456789`.
- DE (alemão, público secundário da pesquisa XAG): `Ä Ö Ü ä ö ü ß ẞ` — o METADATA.pb declara `de_Latn` entre os idiomas **[EV]** — https://raw.githubusercontent.com/google/fonts/main/ofl/notosans/METADATA.pb ; a presença do glifo no arquivo vendorizado continua **[NV]** até a auditoria.
- Dígitos tabulares/alinhados: conferir se os pesos têm dígitos de largura constante; se não tiverem, o briefing 012 (Noto Sans Mono) cobre os números — registrar a decisão, não corrigir na fonte.

## 5. Caminho de produção

1. Baixar os estáticos 600/700/800 completos da Fontsource (canal com travamento de versão **[EV]** — https://fontsource.org/docs/getting-started/introduction ) ou instanciar do arquivo variável do `google/fonts` (METADATA.pb acima) com ferramenta de instanciação registrada no manifesto.
2. Conferir hash do arquivo 400 já presente contra `docs/governance/font-provenance.md`; divergiu = parar e escalar (síntese §0.1: não reconciliar árvore por baixo).
3. Rodar a auditoria de glifos §4.3 (script `fc-list`/`otfinfo` ou equivalente + inspeção visual das amostras).
4. Copiar os 3 arquivos para `assets/fonts/`, atualizar o manifesto (§6) **antes** do `git add` (ordem fail-closed da síntese §11.2).
5. Smoke no cliente minimizado (`--minimizado`): trocar o `Text` de teste para cada peso e capturar em 1080p.
6. Greybox vs. final: o próprio 400 atual é o greybox; este ID entrega o final. Nada de placeholder procedural substitui a fonte.

## 6. Licença e proveniência (ação obrigatória)

- Licença: SIL Open Font License 1.1 (OFL-1.1) **[EV]** — campo `license: "OFL"` no METADATA.pb — https://raw.githubusercontent.com/google/fonts/main/ofl/notosans/METADATA.pb ; página Fontsource declara "OFL-1.1 license" **[EV]** — https://fontsource.org/fonts/noto-sans .
- Ação: snapshot datado do `OFL.txt` ao lado dos binários (já existe um **[EV local]** — reconferir que é o texto da família certa e do copyright certo); campos do manifesto (§11 da síntese): `id, caminho, tipo, estado, licenca_spdx=OFL-1.1, fonte_url, autor, data_aquisicao, sha256, bytes, restricoes, tecnico{...}, verificacao{...}`.
- Crédito devido: linha de copyright do Noto Project Authors nos créditos do jogo — https://fontsource.org/fonts/noto-sans (link "OFL-1.1 license" → about#license) **[EV]**.
- Restrições a registrar: OFL proíbe vender a fonte sozinha e exige manter o texto da licença junto; conferir *Reserved Font Names* (nomes reservados) no OFL arquivado — se "Noto Sans" for nome reservado na distribuição, a fonte modificada não pode ser redistribuída com esse nome **[NV]** até ler o OFL arquivado linha a linha.
- Pendência conhecida: `COPYRIGHT.txt:14` afirma "não há assets de terceiros", desatualizado (síntese §0.2) — corrigir na implementação, não neste briefing.

## 7. Acessibilidade e localização

- pt-BR é o idioma primário: toda cadeia do GDD §12 (rótulos, legendas de evento §5.2 da síntese, "Canalização interrompida", "ilha preparada", "defesas enfraquecidas") deve renderizar sem *tofu* (caixa vazia de glifo ausente) nos 4 pesos — critério de aceitação do GDD §12.4 **[EV local]**.
- DE como segundo idioma de teste (XAG 101 em DE **[EV]** — https://learn.microsoft.com/de-de/xbox/accessibility/xbox-accessibility-guidelines/101 ): `ß/ẞ/Ä/Ö/Ü` presentes e corretos (§4.3).
- Escala: a fonte sustenta 200% via `RemSize` sem perda de conteúdo (WCAG 2.2 SC 1.4.4 **[EV]** — https://www.w3.org/TR/WCAG22/ ; XAG 101 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display ).
- Contraste é responsabilidade do par fundo/texto (briefings 013/024), não da fonte; mas peso 400 sobre mundo 3D claro sem painel é proibido pelo desenho do briefing 013 (painel 9-slice atrás do texto).
- Termos estrangeiros no material final glossados na 1ª ocorrência (regra do template); nomes de habilidade do GDD §10 já são pt-BR.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 3 arquivos novos presentes, SHA-256 registrados no manifesto, `OFL.txt` arquivado e conferido.
- [ ] Auditoria §4.3 aprovada nos 4 pesos (lista de codepoints + frase-teste renderizada anexada).
- [ ] Amostras 18/26/36/72 px legíveis sobre fundo claro e escuro; 800 só em título curto.
- [ ] Cliente minimizado carrega os 4 pesos sem erro de `FontLoader` **[EV]** — https://docs.rs/bevy_text/0.20.1/bevy_text/ .
- [ ] Soma de bytes de `assets/fonts/` dentro do teto da síntese §11.3; estouro justificado no manifesto ou subset adiado explicitamente.
- [ ] Nenhum emoji renderizado como glifo de fonte (símbolo = ícone-imagem dos briefings 019–021).

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** Suporte a fonte variável/TTC e fallback de subset no Bevy 0.20.1 pinado (síntese §13.2) — mitigação: só estáticos completos neste ID.
- **[NV]** *Reserved Font Names* do OFL do Noto — ler o texto arquivado antes de qualquer renomeação.
- Risco: instanciação local divergir da publicada (mesmo peso, desenho diferente). Alternativa: baixar estático pronto da Fontsource e registrar a URL exata.
- Risco: árvore de trabalho divergente da âncora (síntese §0.1) — este ID não depende de constantes do `sim`, só do caminho `assets/fonts/`; ainda assim, reconciliar antes do passe de código que consome os pesos.
