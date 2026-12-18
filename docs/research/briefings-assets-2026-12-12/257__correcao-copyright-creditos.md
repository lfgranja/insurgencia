# 257 — Correção de `COPYRIGHT.txt` e baterias de créditos

> Base: síntese §§0.2, 7.3 (tela Créditos), 11–13 + GDD §14.6/§14.7. Verificação local + web ao vivo em 12/12/2026 (SPDX/REUSE primárias): **[EV]** com URL/caminho; **[NV]** quando não confirmado.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 257__correcao-copyright-creditos |
| Asset (pt-BR) | Correção imediata do `COPYRIGHT.txt` raiz (hoje afirma “não há assets de terceiros” apesar da fonte OFL embarcada) + geração das baterias de crédito (repo, tela Créditos in-game, pacote) a partir do manifesto |
| Categoria | fundação |
| Onda de criação | bloco 255–257 |
| Prioridade | P0 |
| Depende de (IDs) | 003 (formato de créditos/manifesto) |
| Bloqueia (IDs) | 255 (auditoria exige crédito correto); qualquer distribuição do cliente com a fonte atual embarcada |
| Impacto no jogador | jurídico/identidade: crédito errado expõe o projeto em fork público e apaga autores que a licença manda nomear |
| Esforço estimado | S — 1 arquivo raiz + 1 gerador/tela derivada do manifesto; sobe para M quando o universo CC BY/OFL crescer (vira rotina do 256) |
| Estado no repo hoje | existe **desatualizado**: `COPYRIGHT.txt:14` diz “não há assets de terceiros versionados”, mas `assets/fonts/NotoSans-Regular.ttf` (OFL-1.1) está versionado **[EV local]** |

## 1. Objetivo e papel no jogo

Corrigir a contradição já existente e impedir a próxima:

- **Hoje [EV local]:** `COPYRIGHT.txt:14` — “Assets de terceiros: não há assets de terceiros versionados neste repositório.” Contra-prova no mesmo repo: `assets/fonts/NotoSans-Regular.ttf` + `OFL.txt`, licença SIL OFL 1.1, SHA-256 e proveniência em `docs/governance/font-provenance.md` (621572 bytes; origem `/usr/share/fonts/google-noto/…`). A linha está errada desde que a fonte entrou.
- **GDD §14.7:** atribuição é critério de aceitação (fonte, licença, data, restrições antes de empacotar) **[EV local]** — crédito não é cortesia, é condição de redistribuição.
- **Síntese §7.3:** tela Créditos lista OFL/CC-BY/ISC — derivada do manifesto, nunca digitada à mão.

Entregável imediato = parágrafo corretivo no `COPYRIGHT.txt` + baterias geradas. Entregável estrutural = regra “crédito nasce do manifesto (003); arquivo à mão apodrece”.

## 2. Direção (visual/sonora/de conteúdo)

- **LOCKS:** crédito por arquivo/licença com autor, fonte (URL primária) e texto de licença acessível; ordem determinística (por licença, depois por autor) igual à do manifesto.
- **LOCKS:** `COPYRIGHT.txt` continua arquivo curto de raiz: declaração do projeto + ponteiro para `assets/LICENSES/` e manifesto; detalhe por arquivo mora no manifesto/auditoria (255).
- **EXCLUDES:** apagar menção a autor para “simplificar”; declarar “domínio público” sem snapshot; crédito em imagem/textura de jogo (texto sempre como texto, acessível).

## 3. Entregáveis (lista fechada)

| # | Artefato | Conteúdo |
|---|---|---|
| 1 | `COPYRIGHT.txt` corrigido (raiz) | Substitui a afirmação falsa da linha 14 por declaração verdadeira + lista mínima das licenças de terceiros hoje embarcadas + ponteiro p/ manifesto |
| 2 | Seção de terceiros em `COPYRIGHT.txt` | `Noto Sans Regular — SIL OFL 1.1 — texto em assets/fonts/OFL.txt` (estado atual completo) |
| 3 | Bateria de créditos do repo | Gerada de `manifest.json` (003): por licença, autor, fonte, data — arquivo de texto versionado |
| 4 | Bateria da tela Créditos (in-game) | Mesma fonte, layout nos IDs de UI (200+); este briefing fixa só o conteúdo/campos |
| 5 | Entrada de changelog/governança | Registro datado da correção com commit anterior citado (o erro fica no histórico git, não escondido) |

## 4. Especificações técnicas

| Tema | Regra | Evidência |
|---|---|---|
| Contradição a corrigir | `COPYRIGHT.txt:14` × fonte OFL presente | **[EV local]** — `COPYRIGHT.txt` + `assets/fonts/` + `docs/governance/font-provenance.md` lidos em 12/12/2026 |
| Estado atual verdadeiro | Único terceiro embarcado = Noto Sans Regular (OFL-1.1), 621572 bytes, SHA-256 conhecido | **[EV local]** `docs/governance/font-provenance.md:3-9` |
| Identificador da fonte | `OFL-1.1` (variante RFN se a família declarar nome reservado) | **[EV]** https://spdx.org/licenses/OFL-1.1.html (campo *Notes*: `OFL-1.1-RFN`/`OFL-1.1-no-RFN`) |
| Exigência OFL reproduzida | Cópia embarcada deve conter o aviso de copyright e o texto da licença; fonte não pode ser vendida sozinha; derivada não usa RFN sem permissão escrita | **[EV]** texto OFL-1.1 na mesma página (§§1–5) — hoje atendido por `assets/fonts/OFL.txt` junto ao `.ttf` **[EV local]** |
| Nomes REUSE | Textos integrais em `LICENSES/<SPDX-ID>.txt` no pacote (003/255); raiz do repo pode manter ponteiros | **[EV]** https://reuse.software/spec-3.3/ |
| Identificador CC0 futuros | `CC0-1.0` para os kits CC0 que entrarem | **[EV]** https://spdx.org/licenses/CC0-1.0.html |
| Texto integral MIT do projeto | Já referenciado na raiz do `COPYRIGHT.txt` (linha 4–5: ADR-002 + `LICENSE`) **[EV local]** — não duplicar |

Nenhum tamanho/preço de fonte nova é afirmado aqui: famílias futuras são dos IDs 010+ com ficha própria (256).

## 5. Caminho de produção

1. Reescrever o parágrafo de ativos de terceiros do `COPYRIGHT.txt` (linhas 14–16) declarando a fonte OFL, com caminho do texto e ponteiro ao manifesto quando 003 existir.
2. Criar a bateria do repo a partir de `font-provenance.md` (única linha hoje): nome, licença SPDX, autor/fonte primária, data, hash.
3. Amarrar ao 003: campo de crédito do manifesto vira fonte única; bateria passa a ser gerada (script do validador ou passo manual registrado).
4. Especificar campos da tela Créditos (200+) consumirem a mesma bateria — sem digitação paralela.
5. Registrar a correção em `docs/PROGRESSO.md`/governança com data 12/12/2026+ e o hash do commit incorreto citado.
6. Greybox = bateria provisória com 1 item; final = bateria completa gerada, conferida pelo 255.

## 6. Licença e proveniência (ação obrigatória)

- Ação corretiva imediata: reconhecer Noto Sans sob OFL-1.1 com texto já presente (`assets/fonts/OFL.txt`) — obrigação de redistribuição **[EV]** SPDX/OFL acima.
- Futuras por licença (síntese §0.4): CC BY exige crédito-preservado no repo **e** na tela/pacote; CC0 dispensa crédito mas o projeto registra proveniência mesmo assim (manifesto); ISC/MIT/Apache-2.0 de ferramentas/Chrome de UI entram nos créditos de dependência.
- **Proibido** “corrigir” apagando o erro do histórico: reescrita de história é regra geral do repo — corrige-se para frente, com registro.

## 7. Acessibilidade e localização

- Baterias em texto puro pt-BR (leitor de tela, busca, diff) — nunca só como imagem.
- Tela Créditos segue §7 da síntese: escala 200%, contraste ≥4,5:1 texto, foco navegável; termos estrangeiros (*copyright* = direitos autorais) glossados na 1ª ocorrência no material ao jogador.
- Nomes/autores preservados na grafia original da ficha (003), sem “tradução” de nome próprio.

## 8. QA — critérios de aceitação (checáveis)

- [ ] `grep` por “não há assets de terceiros” no `COPYRIGHT.txt` = zero ocorrências.
- [ ] Todo arquivo de `assets/fonts/` aparece na bateria de créditos com licença e caminho do texto **[EV local estado atual]**.
- [ ] Bateria do repo = linhas do manifesto (003) conferidas 1:1 (contagem e ids).
- [ ] Hash da fonte na bateria confere com `font-provenance.md` (`478c558e…f3823`) **[EV local]**.
- [ ] Correção registrada com data e commit anterior em `docs/` de governança.
- [ ] Nenhum crédito novo sem snapshot de licença correspondente (003 §6/§8).

## 9. Riscos, alternativas e pendências [NV]

| Risco/pendência | Mitigação |
|---|---|
| Corrigir só a fonte e esquecer os próximos assets | Regra estrutural: crédito nasce do manifesto (003); 255 reprova divergência |
| RFN do Noto/completude de pesos futuros **[NV]** (síntese §13.5) | Identificador correto **[EV]** SPDX; auditoria glifo/RFN é dos IDs 010+ |
| Bateria manual diverge da tela in-game | Fonte única geradora; tela consome a mesma bateria |
| Passado incorreto descubierto em auditoria externa | Registro público da correção (item 5 do §3) — transparência maior que silêncio |
