# 213 — Tela de créditos e licenças (tela completa)

> Briefing de asset — Insurgência, 2026-12-12. Verificação web ao vivo em fontes
> primárias; **[EV]** = visto na fonte (com URL) · **[NV]** = não verificado.
> Base: síntese `docs/research/2026-12-12-assets-insurgencia.md` (§7.3, §11) +
> GDD `docs/GDD - Insurgência.md` (§14.7).

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 213__tela-creditos-licencas |
| Asset (pt-BR) | Tela de créditos e licenças: equipe, fontes OFL, interinos CC BY, CC0, dependências |
| Categoria | ui |
| Onda de criação | bloco 207–218 (telas completas) |
| Prioridade | P1 |
| Depende de (IDs) | bloco 000 (índice/manifesto) · textos em `LICENSES/` (§11 da síntese) · 255–257 (auditoria/revisão anual de licenças) |
| Bloqueia (IDs) | release público (licença arquivada é gate, não opcional) · 240–254 (distribuição) |
| Impacto no jogador | identidade / acessibilidade (informação legal legível) |
| Esforço estimado | S — conteúdo é gerado do manifesto; o esforço é manter a fonte única, não desenhar |
| Estado no repo hoje | ausente — `COPYRIGHT.txt` desatualizado frente à fonte OFL (síntese §0.2) |

## 1. Objetivo e papel no jogo

Cumprir a obrigação visível das licenças aceitas no pacote FOSS (síntese §0.4):
fontes **OFL-1.1** com texto junto ao binário, interinos **CC BY** com crédito
por ícone, CC0 sem crédito devido mas registrado, dependências ISC/MIT/
Apache-2.0 listadas. Síntese §7.3: "Créditos (OFL/CC-BY/ISC listados)". A tela é
leitura rolável, não cerimônia: quem precisa achar "quem fez este ícone" acha em
segundos. Fonte única de verdade = manifesto (`manifest.json` + `LICENSES/`,
síntese §11.1) — texto digitado à mão nesta tela apodrece; tudo é gerado dela.

**Wireframe textual (contêineres ancorados — nunca pixel absoluto):**

```text
Raiz = contêiner tela-inteira (safe-area manual)
└─ Painel centrado (coluna; corpo rolável com ScrollArea + Scrollbar)
   ├─ Título "Créditos e licenças" (Oswald)
   ├─ Seção Equipe/Projeto (texto vivo)
   ├─ Seção Fontes (por família: nome, copyright, SPDX OFL-1.1, "texto integral em LICENSES/")
   ├─ Seção Ícones e andaimes (por item: nome, autor, fonte_url, licença)
   ├─ Seção Dependências de código (nome, versão pinada, licença)
   └─ Rodapé do painel: "Licenças integrais acompanham o pacote (pasta LICENSES)"
Contêiner RODAPÉ (inferior): prompts do dispositivo ativo (voltar)
```

**Foco inicial e vizinhos.** Foco inicial em **Voltar** (rodapé do painel não
existe separado: a ação de sair mora no rodapé da tela). ↑/↓ rolam o corpo
(mesmo widget de rolagem do 210); Tab não cicla por item de crédito (texto
corrido não é focável — exceção deliberada: leitura sequencial é a ordem
correta, WCAG 1.3.2 espírito). Esc/B volta (`pop`) devolvendo foco ao botão
Créditos do 207.

**Prompts do dispositivo ativo (rodapé).** Só voltar/navegar: "voltar" no
dispositivo ativo + "rola a lista" quando houver rolagem (↑↓).

**Pilha (push/pop).** `[Título] → push(Créditos) → pop`. Também acessível de
nenhuma outra tela neste escopo (Pause não lista créditos — não inflar).

**Estados.** *Vazio*: manifesto sem itens numa seção → seção some (nunca
cabeçalho órfão). *Carregando*: manifesto lido ao abrir; até lá, "lendo
licenças…" (≤1 linha) — não travar em branco. *Erro*: manifesto ilegível →
fallback mínimo embutido (fontes OFL conhecidas + aviso "manifesto não lido")
com Voltar focado — erro de leitura nunca esconde o crédito das fontes.

## 2. Direção (visual/sonora/de conteúdo)

Página de ata impressa: mesma lona/papel do 209/210, texto corrido em Noto Sans,
títulos de seção em Oswald pequeno. LOCK: tipografia e tokens iguais ao restante
do conjunto (nomes de token do bloco 010–024). EXCLUDES: letreiro cinematográfico de nomes subindo (ilegível, não
buscável), logo de patrocinador, texto em imagem (tudo é `Text` vivo p/ busca e
leitor de tela). Tom: factual, nome+licença+fonte por linha.

## 3. Entregáveis (lista fechada)

1. Molde de seção/linha de crédito (componente de texto; nenhum PNG).
2. Gerador manifesto→linhas (código; consome `manifest.json`/`LICENSES/` do §11).
3. Scrollbar do corpo (widget do crate, visual = token existente).
4. Rodapé de prompts ×3 dispositivos.
5. Fallback mínimo embutido (OFL das fontes vendorizadas) — texto, não arquivo.

## 4. Especificações técnicas

- Conteúdo gerado do manifesto §11.1 (`licenca_spdx, fonte_url, autor,
  data_aquisicao, sha256...`) — a tela nunca é a fonte da verdade.
- Rolagem: `ScrollArea` (trackpad/wheel; **não** emite evento, move o alvo) e
  `Scrollbar` headless do crate **[EV]**
  https://docs.rs/bevy_ui_widgets/0.20.1/bevy_ui_widgets/
- Estrutura programaticamente determinável (WCAG 1.3.1) e foco visível (2.4.7)
  **[EV]** https://www.w3.org/WAI/WCAG22/Understanding/focus-visible
- Contraste de texto ≥4,5:1 (GDD §12.4); escala 200% com rolagem vertical única.
- Tradução autorizada pt-BR da WCAG 2.2 **[EV]**
  https://www.w3.org/WAI/standards-guidelines/wcag/translations/ (base p/ termos
  de acessibilidade usados na tela).

## 5. Caminho de produção

1. Manifesto + `LICENSES/` do bloco 000/síntese §11 fechados antes desta tela.
2. Gerar linhas a partir do manifesto (nunca digitar crédito à mão na tela).
3. Corrigir `COPYRIGHT.txt` na implementação (síntese §0.2) para apontar p/ esta tela + `LICENSES/`.
4. Greybox = fallback mínimo; final = manifesto completo. Revisão anual = bloco 256.

## 6. Licença e proveniência (ação obrigatória)

Esta tela **é** a ação de licença: cada item com autor, `fonte_url`, SPDX e
snapshot datado. Aceitos no pacote: CC0-1.0, CC BY 3.0/4.0 (com crédito
preservado), OFL-1.1 (texto junto), ISC/MIT/Apache-2.0 (síntese §0.4).
Rejeitados: CC BY-SA/-NC/-ND, QAL como pacote público, etc. (síntese §0.4).
Pendência: `COPYRIGHT.txt:14` afirma "não há assets de terceiros" — falso hoje
(fonte OFL) e deve ser corrigido na implementação, não aqui.

## 7. Acessibilidade e localização

- Texto vivo (não imagem de texto): buscável, ampliável a 200%, leitor de tela lê na ordem (WCAG 1.4.5 espírito).
- Rolagem só vertical; linha de crédito nunca cortada no meio por token de altura.
- Nomes próprios/licenças mantidos na forma original; termos novos glossados.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Todo item do manifesto aparece na tela (conferência gerada item a item, não amostragem).
- [ ] Fontes OFL listadas com copyright + referência ao texto integral em `LICENSES/`.
- [ ] Interinos CC BY creditados por ícone (não "vários ícones").
- [ ] Manifesto removido propositalmente → fallback mínimo + Voltar funciona.
- [ ] Escala 200%: leitura integral sem scroll horizontal.

## 9. Riscos, alternativas e pendências [NV]

- Manifesto incompleto = tela incompleta por construção: o gate real é o bloco 000/255, não esta tela.
- Lista de dependências de código cresce com o `Cargo.lock`: gerar, nunca curar à mão.
- Nomes finais dos tokens tipográficos citados no §2 vêm do bloco 010–024; se mudarem lá, esta tela só troca o token (comportamento igual).
