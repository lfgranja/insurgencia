# 256 — Revisão anual de licenças e fontes (recorrente)

> Base: síntese §§0.4, 11–13 + GDD §14.7 (licença conferida na página do detentor no download). Verificação web ao vivo em 12/12/2026, só primárias (SPDX, REUSE, docs.rs Bevy 0.20.1): **[EV]** com URL; **[NV]** quando o fetch não confirmou. Preço nunca é afirmado sem fonte do detentor.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 256__revisao-anual-licencas-fontes |
| Asset (pt-BR) | Revisão anual (cadência de 12 meses a partir da 1ª auditoria) de todas as licenças registradas no manifesto e do estado das fontes de aquisição, com re-snapshot onde a licença mudou |
| Categoria | distribuição |
| Onda de criação | bloco 255–257 |
| Prioridade | P2 |
| Depende de (IDs) | 003, 255 |
| Bloqueia (IDs) | nenhum ID novo; bloqueia releases subsequentes à detecção (gate recorrente) |
| Impacto no jogador | indireto: licença revogada/alterada sem revisão vira redistribuição indevida em fork do próximo ano |
| Esforço estimado | S por ciclo — revalidar N licenças ≈ reexecutar §5; cresce linearmente com N |
| Estado no repo hoje | ausente: sem manifesto (003) não há universo licenciado para revisar |

## 1. Objetivo e papel no jogo

Impedir que o manifesto congele em fotografia velha. Licenças mudam (página do detentor edita termos, kit muda de regime, fonte sai do ar), e o projeto distribui forks: o que foi CC0 em 2026 pode não descrever o download de 2027 — e o arquivo **já versionado** continua coberto pelo snapshot arquivado, não pela página atual. A revisão anual responde, por licença:

1. O texto arquivado em `LICENSES/` ainda é o texto vigente na fonte primária?
2. A fonte de aquisição continua existindo com os mesmos termos (ou mudou de licença/preço/plano)?
3. Algum arquivo novo herdou licença **[NV]** ou incompatível (síntese §0.4) desde o 255?

Ligações: GDD §14.7 (licença confirmada na página individual no download) **[EV local]**; síntese §0.4 (estado em 12/12/2026 sem mudança material em Kenney/Quaternius/Poly Pizza, ambientCG CC0 novo — fotografia datada, não verdade permanente).

## 2. Direção (visual/sonora/de conteúdo)

- **LOCKS:** comparação sempre contra a **página do detentor** da licença (nunca blog, agregador ou cópia de terceiro); divergência de texto = NC com arquivo, mesmo se “parecer igual”.
- **LOCKS:** fotografia anterior preservada (snapshot datado não é sobrescrito; novo snapshot ganha data nova e diff registrado).
- **EXCLUDES:** “continua grátis” sem URL+data; revalidar só fonte famosa e ignorar item por item; tratar [NV] antigo como conforme por inércia.

## 3. Entregáveis (lista fechada)

| # | Artefato | Conteúdo |
|---|---|---|
| 1 | Relatório anual datado em `docs/governance/` | Por licença/fonte: estado anterior × atual, diff, veredito |
| 2 | Snapshots novos (quando houver mudança) | Texto integral novo em `LICENSES/` versionado por data, sem apagar o anterior do histórico git |
| 3 | Lista de fontes mortas/mudadas | URL antiga, estado atual **[EV/NV]**, decisão (manter arquivo existente sob snapshot antigo × remover de downloads futuros) |
| 4 | Ficha de pendências [NV] atualizada | Itens da síntese §13 reavaliados com novo carimbo de data |

## 4. Especificações técnicas

| Tema | Regra | Evidência |
|---|---|---|
| Identificadores | Re-resolver cada id na lista SPDX vigente (`CC0-1.0`, `OFL-1.1`, variantes RFN…) — id aposentado/renomeado vira achado | **[EV]** https://spdx.org/licenses/CC0-1.0.html · https://spdx.org/licenses/OFL-1.1.html |
| Estrutura REUSE | `LICENSES/<SPDX-ID>.txt` por licença em uso; texto deve existir para **toda** licença referenciada e nenhuma extra sem uso | **[EV]** https://reuse.software/spec-3.3/ (seções *License Files* / *Licensing Information*) |
| Licença fora da lista | Exige `LicenseRef-[idstring]` — revalidar se a licença entrou/saiu da lista SPDX | **[EV]** mesma URL (regra `LicenseRef`) |
| Versão do pin | Mudança de Bevy (`=0.20.1` atual **[EV local Cargo.toml:8]**) reabre matrizes dos spikes 004–007 | **[EV local]** + síntese §13.2 |
| Ferramentas de medição | Sem ferramenta nova: mesmo validador do 003 + Validator quando houver GLB novo | **[EV]** https://github.com/KhronosGroup/glTF-Validator |

Preço, plano ou “gratuito hoje” de qualquer fonte: **[NV]** até a página primária de preços/termos do detentor ser buscada e datada — este briefing não estima valores.

## 5. Caminho de produção

1. Extrair do manifesto (003) o conjunto distinto de licenças + fontes com URL e data de aquisição.
2. Para cada licença: abrir a página primária do detentor, comparar com `LICENSES/`; idêntico → carimbo “revalidado em AAAA-MM-DD”; diferente → diff + NC + snapshot novo.
3. Para cada fonte: testar URL/termos vigentes; fonte morta ou regime mudado (ex.: gratuidade revogada) → decisão escrita arquivo a arquivo.
4. Re-resolver identificadores SPDX e RFN de fontes; divergência de identificador = correção de manifesto (não de licença).
5. Revisitar a lista **[NV]** da síntese §13 aplicável (kits, faixas, fontes): cada item ganha novo estado ou permanece [NV] com data nova — proibido herdar [NV] sem re-tentar.
6. Publicar relatório; NC bloqueante entra para o próximo 255 antes de qualquer release.

## 6. Licença e proveniência (ação obrigatória)

Este briefing **é** a ação de licença recorrente:

- snapshots novos datados por licença alterada; snapshot antigo preservado no histórico (prova do que vigorava na aquisição);
- crédito devido recalculado quando autor/fonte muda (alimenta 257);
- restrições herdadas (NC/ND/SA/QAL, assinaturas) reavaliadas contra a política §0.4 da síntese com a página vigente — mudança de política da fonte não retroage sobre arquivo já adquirido sob snapshot anterior, mas bloqueia downloads futuros até decisão escrita.

## 7. Acessibilidade e localização

- Relatório pt-BR com glossário; termos de licença citados no original com tradução de apoio (nunca substituir o texto legal por tradução).
- Mudança de crédito (257) reflete-se na tela de créditos em pt-BR na release seguinte — a revisão anual é a fonte dessa atualização.

## 8. QA — critérios de aceitação (checáveis)

- [ ] 100% das licenças do manifesto com veredito datado (revalidada / alterada+snapshot / NC aberta).
- [ ] 100% das fontes com URL testada e estado registrado ([EV] com URL ou [NV] honesto com data da tentativa).
- [ ] Nenhum `LICENSES/` órfão (licença sem uso) nem referência sem texto **[EV regra REUSE]**.
- [ ] Lista [NV] da síntese §13 revisitada item a item com carimbo novo.
- [ ] NCs geradas têm ID corretor (arquivo/licença) e bloqueiam o próximo 255 até baixa.
- [ ] Relatório referencia `sha256_conteudo`/commit do pacote revisado quando aplicável.

## 9. Riscos, alternativas e pendências [NV]

| Risco/pendência | Mitigação |
|---|---|
| Fonte some do ar sem substituto (ex.: fetch 403 já visto em OpenGameArt — síntese §0.4) | Arquivo existente segue pelo snapshot; downloads novos do item pausam até canal permitido **[NV]** |
| Detentor muda licença para mais restritiva | Distinção explícita adquirido×futuro no relatório; decisão escrita antes de novo download |
| Revisão vira pro-forma anual | Checklist do §8 binário por licença; “sem mudança” exige URL+data por item |
| Escopo explode com N arquivos | Revisão é por **licença/fonte distinta** + amostragem de itens quando a licença é por item (ex.: Poly Pizza modelo a modelo — síntese §0.4) |
| Bump de Bevy invalida spikes 004–007 | Gatilho extra fora do calendário: qualquer bump de pin agenda mini-revisão técnica |
