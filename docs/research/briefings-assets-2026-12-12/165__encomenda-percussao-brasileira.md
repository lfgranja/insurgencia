# 165 — Protocolo de encomenda de percussão brasileira a mestres reais

| Campo | Valor |
|---|---|
| ID / arquivo | 165__encomenda-percussao-brasileira |
| Asset (pt-BR) | Protocolo completo (jurídico-ético-produtivo) para encomendar percussões brasileiras reais (maracatu nação, frevo, congada e afins) como matéria-prima dos stems B/C extras-MVP |
| Categoria | música (fundação/processo) |
| Onda de criação | bloco 160–166 |
| Prioridade | P1 (iniciar cedo: lead time externo) |
| Depende de (IDs) | 160 (onde o material entra); 161 GATE (a camada B que o material alimenta pode não entrar no MVP); Lei nº 9.610/1998 |
| Bloqueia (IDs) | versões finais de 161/162/163/164 **somente onde** usarem material encomendado (greybox não bloqueia) |
| Impacto no jogador | identidade + legitimidade cultural (matéria real, não estereótipo de biblioteca) |
| Esforço estimado | XL — contratação, sessão com mestres/grupos, revisão cultural, cessão e arquivamento |
| Estado no repo hoje | ausente — nenhuma encomenda, nenhum áudio (síntese §0.2 [EV local]) |

> Termos: **cessão** (transferência escrita de direitos patrimoniais, Lei 9.610) ·
> **fonograma** (fixação sonora) · **mestre** (detentor reconhecido de saber-fazer
> de tradição; aqui usado sem hierarquia — quem sabe, decide) · **OFELAŠ**
> (protocolo de representação: "nada sobre nós sem nós" — ver §2).

## 1. Objetivo e papel no jogo

A síntese (§6) fecha a porta ao atalho: "Cultura viva BR (maracatu nação, frevo,
congada): só por **encomenda a mestres reais**, paga, c/ crédito coletivo e
cessão CC0/BY das 4 camadas — nunca 'tambor genérico' nem repertório sagrado sem
consulta aos detentores". Este ID é esse protocolo, pronto para abrir-credo:
quem contratar, o que gravar, como pagar, como ceder, como creditar e como
**não** usar (repertório sagrado). O material encomendado só entra nas células
previstas do ID 160 (B via GATE 161; componentes C de tensão/central; tema do
164) — nunca como "textura folclórica" genérica.

Se ausente/não contratado: os stems usam só foley de ferramentas (161 greybox) e
beds CC0/curados (152–155). Nenhum uso de percussão de tradição por biblioteca
substitui a encomenda.

## 2. Direção (visual/sonora/de conteúdo)

Material **nomeado e situado**: cada take declara tradição, grupo/mestre,
lugar/data e função no jogo. Nada de "percussão brasileira" abstrata.

LOCKS:
- Crédito **coletivo** por nomeação dos mestres/grupos participantes (lista fechada no manifesto), nunca "folclore brasileiro" anônimo.
- Repertório **de trabalho/celebração pública** definido **com** os detentores; repertório sagrado/ritual fica **fora** por padrão (ver §5/§9) — qualquer exceção exige consulta e consentimento específicos **[NV consulta]**.
- Encomenda **paga** (valor, prazo e forma em contrato; cessão onerosa presumida, Lei 9.610 art. 50 [EV — planalto]).
- Direito de revisão dos detentores sobre o uso contextual (onde cada take toca) antes do embarque — protocolo OFELAŠ aplicado por analogia controlada: quatro perguntas (Responsabilidade, Reciprocidade, Consciência, Intenção) + revisão por especialistas/detentores [EV local — GDD §13.6, linhas 1099 ss.].

EXCLUDES: tambor genérico de biblioteca · imitação de tradição com sampled
loops de terceiros sem cessão · uso de toques sagrados/rituais sem consulta ·
"homenagem" genérica sem pagamento/crédito · IA gerando "maracatu" (fora dos canônicos, síntese §9).

## 3. Entregáveis (lista fechada)

1. `docs/encomenda165/contrato-modelo.md` — contrato de encomenda + cessão (cláusulas do §5/§6), revisado por jurídico antes de assinar.
2. `docs/encomenda165/ficha-detentores.md` — mestres/grupos, tradição, contato, forma de crédito coletivo desejada, restrições declaradas (incl. repertório vedado).
3. `docs/encomenda165/termo-consulta-sagrado.md` — registro de consulta sobre repertório sagrado: o que foi perguntado, a quem, a resposta; **padrão = vedado** até resposta afirmativa específica **[NV consulta]**.
4. Masters de sessão por tradição contratada (WAV 48 kHz, fora do pacote): ex. `sessao_maracatu_takes/` — lista fechada só após contratação (item vago vedado: inventário take a take no manifesto).
5. Derivados de runtime (OGG) **um por célula do ID 160** que consumir o material (ex.: `audio/pulso_delta_I2.ogg` se 161 GATE permitir) — nenhum OGG sem célula correspondente.
6. `LICENSES/` — textos integrais + contrato assinado (hash no manifesto); crédito coletivo publicado na tela de créditos (ID 166).
7. Ata de revisão OFELAŠ (4 perguntas respondidas + parecer dos detentores sobre contexto de uso).

## 4. Especificações técnicas

- Sessão: WAV 48 kHz (masters fora do pacote, `tools/originals/`), runtime OGG Vorbis 128–160 kbps (loops) / 96–128 kbps (one-shots), pico ≤ −1 dBTP [EV — síntese §0.3/§5].
- RILHAMENTO por take: tradição, mestres presentes, instrumentos, andamento medido, função no jogo (célula 160), restrições.
- Edição só sobre takes cedidos; loop só onde o detentor autorizar corte/repetição (ND-like vedado está no contrato, não na licença do download).
- Direitos morais preservados na edição: sem desfigurar interpretação (Lei 9.610, art. 92 [EV — planalto]) — cortes que mudem o sentido do toque exigem nova anuência.

## 5. Caminho de produção (passos numerados)

1. **Mapear detentores** com direção de conteúdo: mestres/nações/grupos reais das tradições candidatas; registrar na ficha (entregável 2). Sem contato direto confirmado, custo/prazo = **[NV]**.
2. **Consulta prévia (OFELAŠ):** apresentar o jogo, onde o som toca (células do ID 160), e perguntar: pode? o que é vedado (sagrado)? como quer ser creditado? registrar no termo (entregável 3). Sem resposta afirmativa: repertório sagrado permanece vedado.
3. **Contrato escrito** (entregável 1): objeto (takes listados), cessão patrimonial por escrito para FOSS/forks/exibição no jogo e derivados (loops/cortes dentro do autorizado), licença final **CC0 ou CC BY** aplicada pelo detentor sobre as 4 camadas, preço/forma/prazo, crédito coletivo exato, cláusula de revisão de contexto e de integridade (art. 92), vedação de uso fora do escopo.
4. **Sessão paga** com mestres/grupos; gravação por take com ficha (§4).
5. **Revisão dos detentores** sobre edição/contexto (ata OFELAŠ). Corte que desfigure = refazer ou descartar.
6. **Publicação da licença:** o detentor (não o projeto) aplica CC0/CC BY; arquivar deed/texto + snapshot datado. CC0 dispensa autorização e permite derivados/comercial [EV — https://creativecommons.org/publicdomain/zero/1.0/deed.pt-br]; CC BY exige crédito+link+mudanças [EV — https://creativecommons.org/licenses/by/4.0/deed.pt-br].
7. Edição → OGG por célula (ID 160) → manifesto + kit do ID 166 → QA §8.

## 6. Licença e proveniência (ação obrigatória)

**As 4 camadas, todas livres/cedidas** — padrão Commons para gravação sonora:
(1) partitura/composição, (2) letra (se houver), (3) interpretação dos artistas,
(4) fonograma/produção [EV — https://commons.wikimedia.org/wiki/Commons:Licensing/pt-br , "Objetivo do licenciamento"; idem EN https://commons.wikimedia.org/wiki/Commons:Licensing e FR https://commons.wikimedia.org/wiki/Commons:Licensing/fr , "Étendue de la licence"].

- Base legal BR: composição musical é obra protegida (art. 7º, V); inclusão em fonograma/produção audiovisual e execução dependem de **autorização prévia e expressa** (art. 29, III/V/VIII-b) [EV — https://planalto.gov.br/ccivil_03/leis/l9610.htm ; FAQ MinC item 4, https://www.gov.br/cultura/pt-br/assuntos/direitos-autorais/perguntas-frequentes/perguntas-frequentes]. Cessão só por escrito, com objeto/tempo/lugar/preço, presumida onerosa (arts. 49–50) [EV — planalto]; transmissão total/definitiva só por estipulação escrita (art. 49, II) [EV — planalto]. Coautoria audiovisual e remuneração em contrato (arts. 81–82) como referência de forma [EV — planalto].
- Direitos **morais inalienáveis e irrenunciáveis** (art. 27): cessão patrimonial não apaga paternidade/integridade [EV — planalto; FAQ MinC item 3]. Direitos morais de intérpretes inclusive após cessão (art. 92) [EV — planalto].
- Execução pública/licenciamento coletivo (ECAD) é tema distinto da cessão FOSS do fonograma: não confundir — registrar no contrato se/quando houver execução pública cobrável **[NV jurídico]** (FAQ MinC itens 14–16 tratam de ECAD como arrecadação de execução pública [EV — gov.br/cultura URL acima]).
- Rejeitar no pacote: BY-SA/NC/ND de terceiros (síntese §0.4) e qualquer take cuja cadeia não cubra as 4 camadas. FMA/Freesound servem só p/ foley não-tradicional (ID 160 §6); **não** substituem encomenda para material de tradição.
- Snapshot datado + contrato + hashes no manifesto (§11 síntese) antes de qualquer OGG entrar no git.

## 7. Acessibilidade e localização

- Crédito coletivo em pt-BR, com nomes/tradição dos detentores, na tela de créditos sonoros (ID 164/166) — legível a 200%.
- Termos de tradição glossados na 1ª ocorrência no material do jogo (maracatu nação, frevo, congada: glossário aprovado com os detentores, não inventado pelo projeto).
- Nenhuma informação de gameplay depende de reconhecer a tradição pelo som (redundância visual/legenda do ID 160).

## 8. QA — critérios de aceitação (checáveis)

- [ ] Contrato assinado cobre as 4 camadas, objeto take a take, preço/prazo/lugar, licença final CC0/CC BY e crédito coletivo — checklist jurídico conferido.
- [ ] Termo de consulta existe; repertório sagrado marcado vedado **ou** consentido especificamente (assinatura) — ausência = vedado **[NV consulta]**.
- [ ] Ata OFELAŠ com as 4 perguntas respondidas e revisão de contexto aprovada pelos detentores.
- [ ] Manifesto: cada OGG aponta para take(s) + contrato + hash; zero OGG órfão de célula do ID 160.
- [ ] Créditos públicos reproduzem exatamente a forma de crédito declarada na ficha.
- [ ] Audição de integridade: nenhum corte desfigura toque (revisão por detentor ou especialista indicado).

## 9. Riscos, alternativas e pendências [NV]

- **Repertório sagrado: [NV consulta]** — quais toques/ritmos são sagrados, quem pode autorizar e em que termos: só a consulta aos detentores responde. Padrão operacional até lá: **não usar**.
- **[NV]** Quem são os mestres/grupos contratáveis, valores, disponibilidade e lead time: nenhuma cifra sem proposta escrita.
- **[NV]** Enquadramento ECAD/execução pública para streamings do jogo com material encomendado: parecer jurídico pendente (não confundir com a cessão do fonograma).
- Risco de tokenismo ("um tambor para fingir Brasil"): mitigado por nomeação, pagamento, revisão e veto de contexto; se os detentores recusarem, **não** substituir por biblioteca.
- Alternativa se a encomenda não fechar: manter foley de ferramentas (161) e beds curados; tradição fica fora — resultado legítimo, não lacuna a remendar com loop genérico.
- Dependência do GATE do ID 161 para células B: encomenda pode ser contratada p/ células C (162/163) mesmo sem B.
