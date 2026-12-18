# 011 — Fonte Oswald (display): títulos, ilhas e números grandes

> Briefing de asset (Insurgência, 2026-12-12). Base: síntese §7.1 e GDD §12. **[EV]** = visto ao vivo na fonte primária (URL); **[NV]** = não verificado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 011__fonte-oswald-display |
| Asset (pt-BR) | Família Oswald (fonte de título/display) |
| Categoria | ui / fundação |
| Onda de criação | bloco 010–024 |
| Prioridade | P0 |
| Depende de (IDs) | 010 (método de auditoria de glifos), 001 (direção de arte travada) |
| Bloqueia (IDs) | 013 (tokens/títulos), 015 (contador de sincronia), 017 (números grandes de recurso) |
| Impacto no jogador | identidade + legibilidade de eventos grandes (nome da ilha, contagem 5 s→0) |
| Esforço estimado | S — vendorizar 3 estáticos OFL + auditoria; sem desenho novo |
| Estado no repo hoje | ausente — nenhum arquivo Oswald em `assets/fonts/` **[EV local]** |

## 1. Objetivo e papel no jogo

Fonte display (de título) para três papéis fechados: (a) nome da ilha e títulos de painel; (b) números grandes — o contador `N/3` e a contagem `5,0→0,0s` da janela de sincronia (GDD §12.3, briefing 015); (c) cabeçalhos de tela (partida, pause), sempre em caixa configurável (XAG 101). Sem ela, o estado atual (um único `Text` em Noto 400 a 20 px, `crates/cliente/src/main.rs:598-613` **[EV local]**) não comunica urgência nem hierarquia: o jogador não distingue "nome da ilha" de "log de debug". Fallback greybox: Noto Sans 700 do briefing 010 em tamanho maior — aceitável no protótipo, proibido como solução final porque apaga a camada display da identidade.

## 2. Direção (visual/sonora/de conteúdo)

- Oswald é condensada e vertical: voz de cartaz de parede e de placa de estação — coerente com a parede de cartazes da Rota Central (síntese §8.2 usa Oswald para o lettering CORP, sem confundir os dois usos).
- Papéis por peso: **500** nomes de ilha e títulos de painel; **600** números grandes e cabeçalho de tela; **700** somente o contador de sincronia e alertas únicos de evento.
- LOCKS: nunca corpo corrido, nunca legenda, nunca texto menor que 26 px lógicos (é display, não fonte de leitura); métricas consistentes entre pesos; caixa-alta só em rótulo de uma-duas palavras (isenção XAG 101 **[EV]**).
- EXCLUDES: itálico (a família não o declara como arquivo separado no METADATA — **[EV]** abaixo); números com vírgula em corpo pequeno (a contagem usa Oswald grande, formato `5,0` com vírgula pt-BR); mascarar ilegibilidade com tracking extremo.

## 3. Entregáveis (lista fechada)

1. `assets/fonts/Oswald-Medium.ttf` — peso 500 estático completo.
2. `assets/fonts/Oswald-SemiBold.ttf` — peso 600 estático completo.
3. `assets/fonts/Oswald-Bold.ttf` — peso 700 estático completo.
4. `assets/fonts/OFL-Oswald.txt` — texto OFL da família, arquivado ao lado dos binários.
5. Linha por arquivo no manifesto + relatório de auditoria de glifos (§4.3).
6. Amostras nativas: `ILHA CENTRAL`, `SINCRONIA 2/3`, `5,0` em 26/36/52/72 px sobre painel escuro e claro.

Nenhum outro peso (200/300/400) entra neste ID: 400 é fino demais para display sobre mundo 3D e 200/300 são os pesos de fallback de sistema declarados no METADATA, não pesos de uso **[EV]**.

## 4. Especificações técnicas

### 4.1 Pesos e formato

- Formato TTF estático por peso (mesmo motivo do briefing 010: variável **[NV]** na 0.20.1). O arquivo publicado é variável `Oswald[wght].ttf`, eixo `wght` 200–700 **[EV]** — https://raw.githubusercontent.com/google/fonts/main/ofl/oswald/METADATA.pb . Instanciar 500/600/700 na largura normal ou baixar estáticos equivalentes da Fontsource (travamento de versão **[EV]** — https://fontsource.org/docs/getting-started/introduction ).
- Carregamento via `FontLoader` do `bevy_text` 0.20.1 **[EV]** — https://docs.rs/bevy_text/0.20.1/bevy_text/ ; layout de UI via `bevy_ui` (Flexbox/Grid, `Val::Rem`) **[EV]** — https://docs.rs/bevy_ui/0.20.1/bevy_ui/ . DECISÃO de tamanho no código (qual `FontSize`) é do briefing 013, não deste arquivo de fonte.
- Licença declarada no METADATA.pb: `license: "OFL"`, copyright "The Oswald Project Authors" **[EV]** — https://raw.githubusercontent.com/google/fonts/main/ofl/oswald/METADATA.pb .

### 4.2 Subsets

- Declarados no METADATA.pb: `latin`, `latin-ext`, `vietnamese`, `cyrillic`, `cyrillic-ext`, `menu` **[EV]** — https://raw.githubusercontent.com/google/fonts/main/ofl/oswald/METADATA.pb .
- Vendorizar **completo, sem subset**, igual ao briefing 010. `latin-ext` é o que carrega os acentos pt-BR/DE fora do bloco latino básico; subsetar agora = risco de perder `Ã/Ç/ß` silenciosamente. Fallback no Bevy 0.20.1: **[NV]**.

### 4.3 Auditoria de glifos pt-BR/DE (obrigatória)

Nos pesos 500/600/700, conferir presença e desenho de:

- pt-BR: `Á À Â Ã É Ê Í Ó Ô Õ Ú Ç` (+ minúsculas), `ª º`, `· – — ‘’ “ ” • × ± ² ³`, setas `↑↓←→` (se o texto final as usar; se não usar, registrar ausência como aceitável — seta em texto de HUD deve preferir ícone-imagem do briefing 021).
- Frase-teste: `ILHA CENTRAL · SINCRONIA 2/3 · 5,0 → 0,0` e `INSURGÊNCIA — CANALIZAÇÃO — MONOPÓLIO` em caixa-alta (uso real do display).
- DE: `Ä Ö Ü ß ẞ` — presença **[NV]** até a auditoria (o METADATA não lista idiomas um a um como o do Noto; declara subsets latin/latin-ext **[EV]**).
- Dígitos: `0123456789` + `/` + `,` (vírgula decimal pt-BR) + `%` — são o coração do uso (contador, recursos).
- Falha de glifo em qualquer peso = arquivo rejeitado inteiro, não remendo por peso.

## 5. Caminho de produção

1. Instanciar/baixar 500/600/700 completos (Fontsource ou instanciação registrada a partir do variável do `google/fonts` **[EV]** — https://raw.githubusercontent.com/google/fonts/main/ofl/oswald/METADATA.pb ).
2. Auditoria §4.3 com relatório arquivado.
3. Copiar para `assets/fonts/`, OFL ao lado, manifesto antes do `git add` (síntese §11.2).
4. Greybox: Noto 700 (010) substituindo Oswald nas amostras até o arquivo entrar; final: Oswald nos papéis fechados do §2 e em nenhum outro.
5. Smoke no cliente minimizado com as três frases-teste em 1080p.

## 6. Licença e proveniência (ação obrigatória)

- Licença OFL-1.1 **[EV]** — https://raw.githubusercontent.com/google/fonts/main/ofl/oswald/METADATA.pb (campo `license: "OFL"`).
- Snapshot datado do texto OFL da família junto aos TTFs; campos do manifesto da síntese §11 (id, caminho, tipo, estado, `licenca_spdx`, fonte_url, autor, data, sha256, bytes, restrições, verificação).
- Crédito: "The Oswald Project Authors" nos créditos do jogo **[EV]** — mesmo METADATA.pb.
- Conferir *Reserved Font Names* no OFL arquivado **[NV]** (mesmo risco do briefing 010; são famílias distintas, conferir as duas).

## 7. Acessibilidade e localização

- Tamanhos mínimos: display nunca abaixo do piso de texto grande do XAG 101 (console 1080p: corpo 26 px, texto grande ≥52 px para 3:1 de contraste **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display e https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-102-contrast ). Em PT-BR a mesma diretriz está publicada **[EV]** — https://docs.xbox.com/pt-BR/build/game-principles/accessibility/xag-deep-dives/xag-101-text-display ; em DE **[EV]** — https://learn.microsoft.com/de-de/xbox/accessibility/xbox-accessibility-guidelines/101 .
- Caixa-alta permanente é proibida fora de rótulo curto (XAG 101: oferecer capitalização de frase **[EV]** — URLs acima). Nomes de ilha em caixa-alta são rótulo de duas palavras = isentos.
- Daltonismo: nenhuma informação só na cor do número — o contador de sincronia (015) junta forma do anel + `N/3` + contagem; a fonte é um dos três canais (XAG 103 **[EV]** — https://docs.xbox.com/build/game-principles/accessibility/xag-deep-dives/xag-103-additional-cues ).
- Escala 200% sem perda (WCAG 1.4.4 **[EV]** — https://www.w3.org/TR/WCAG22/ ): Oswald condensada ajuda a caber, mas o briefing 015/013 decide o comportamento de quebra.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 3 arquivos + OFL arquivados; hashes e URLs no manifesto.
- [ ] Auditoria §4.3 aprovada nos 3 pesos, com as duas frases-teste renderizadas.
- [ ] Amostras em 26/36/52/72 px legíveis sobre painel e sobre mundo 3D claro.
- [ ] Nenhum uso abaixo de 26 px lógicos nem em corpo corrido (revisão de uso no cliente).
- [ ] Soma de bytes dentro do teto de fontes (síntese §11.3) ou desvio justificado.

## 9. Riscos, alternativas e pendências [NV]

- **[NV]** Cobertura DE (`ß/ẞ`) — só a auditoria resolve; se faltar, DE usa Noto (010) nos títulos ou o peso é rejeitado.
- **[NV]** Variável/fallback na 0.20.1 — mitigado com estáticos completos.
- Risco: Oswald condensada em caixa-alta longa estourar o painel a 200% — mitigado no briefing 013/015 (quebra/abreviação), não na fonte.
- Alternativa recusada: usar Oswald também como corpo (economia de arquivos) — ilegível nos pisos do XAG 101 em texto corrido.
