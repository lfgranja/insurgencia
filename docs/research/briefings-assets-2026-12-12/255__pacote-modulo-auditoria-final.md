# 255 — Auditoria final do pacote de módulo (gate pré-distribuição)

> Base: síntese §§0, 11, 12, 13 + GDD §14.1/§14.2/§14.7. Verificação web ao vivo em 12/12/2026, só primárias (Khronos Validator, REUSE, SPDX, docs.rs Bevy 0.20.1): **[EV]** com URL; **[NV]** quando o fetch não confirmou.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 255__pacote-modulo-auditoria-final |
| Asset (pt-BR) | Auditoria final do pacote de módulo: conferência arquivo a arquivo manifesto×disco×licenças×hashes×orçamento, com relatório assinado que libera (ou bloqueia) distribuição |
| Categoria | distribuição |
| Onda de criação | bloco 255–257 |
| Prioridade | P1 |
| Depende de (IDs) | 003, 004, 005, 006, 007, 257; e do inventário final de todos os IDs embarcados no pacote (faixas 010–239 aplicáveis) |
| Bloqueia (IDs) | 240–254 (distribuição/loja/press kit/release do pacote) |
| Impacto no jogador | indireto: pacote auditado carrega no handshake (§14.2) sem divergência de hash nem crédito faltante |
| Esforço estimado | M — varredura completa + relatório; cresce com o nº de arquivos (estimar ≈1 dia/200 arquivos após o piloto) |
| Estado no repo hoje | ausente: sem pacote, sem manifesto (003) — auditoria sobre conjunto vazio reprova por vacuidade |

## 1. Objetivo e papel no jogo

Ser o **gate fail-closed entre “assets prontos” e “pacote distribuível”**, executando pela última vez — sobre o conjunto real — tudo que o 003 definiu como regra:

- manifesto confere com o disco (nem arquivo órfão, nem linha fantasma);
- `sha256_conteudo` recalculado bate com o declarado (valor do handshake do GDD §14.2);
- cada licença tem texto integral arquivado e identificador SPDX válido;
- orçamento GDD §14.1 respeitado (pacote ≤25 MB; cliente ≤100 MB; textura ≤2048²; personagem ≤10k tris **[EV local]**);
- nenhum arquivo em estado `planejado` embarcado.

Falha aqui não é retrabalho de arte: é **bloqueio de distribuição** até corrigir a causa (arquivo, licença ou registro), nunca afrouxando o gate.

## 2. Direção (visual/sonora/de conteúdo)

Documento de auditoria, tom de ata técnica pt-BR:

- **LOCKS:** relatório lista arquivo por arquivo (nada de “pacote ok” agregado); cada achado cita linha do manifesto, hash medido e fonte da licença.
- **LOCKS:** veredito binário por item (conforme / não-conforme) + veredito global; divergência não vira “ressalva aceita” sem ID de correção.
- **EXCLUDES:** aprovar por amostragem quando o universo é pequeno (contagem exata é o trabalho); aceitar licença de memória/blog; editar manifesto **durante** a auditoria para fazer passar (corrige-se, re-audita-se).

## 3. Entregáveis (lista fechada)

| # | Artefato | Conteúdo |
|---|---|---|
| 1 | Relatório de auditoria datado em `docs/governance/` | Tabela arquivo×manifesto×hash×licença×tamanho, Σ por categoria vs. orçamento |
| 2 | Saída bruta do validador (003) | Log completo anexado, exit code registrado |
| 3 | Relatórios glTF-Validator do conjunto | 1 por GLB, exit 0, JSON arquivado |
| 4 | Lista de não-conformidades | Cada NC com arquivo, causa, ID corretor e dono |
| 5 | Termo de liberação (se houver) | `sha256_conteudo` final + commit + data, assinado pelo auditor |

## 4. Especificações técnicas

| Tema | Regra | Evidência |
|---|---|---|
| Hash do pacote | Recalcular `caminho\0sha256hex` ordenado (excl. manifesto/yaml) e comparar ao declarado — mesmo valor do handshake | síntese §11.1 (proposta local; GDD §14.2 **[EV local]** exige o hash no handshake) |
| glTF | Validator oficial: relatório JSON por asset, exit ≠ 0 havendo erro; modo diretório recursivo disponível | **[EV]** https://github.com/KhronosGroup/glTF-Validator |
| Licenças | 1 arquivo `LICENSES/<SPDX-ID>.txt` por licença em uso; `REUSE.toml` v1 com `[[annotations]]`; DEP5 proibido | **[EV]** https://reuse.software/spec-3.3/ |
| Identificadores | Resolver cada `licenca_spdx` na lista SPDX (ex.: `CC0-1.0`, `OFL-1.1` e variantes RFN) | **[EV]** https://spdx.org/licenses/CC0-1.0.html · https://spdx.org/licenses/OFL-1.1.html |
| Extensões glTF | Allowlist do 004 (sem Draco/meshopt/quantização/BasisU/WebP/GPU-instancing) | **[EV]** https://docs.rs/bevy_gltf/0.20.1/bevy_gltf/ |
| Orçamento | Pacote ≤25 MB, cliente ≤100 MB, textura ≤2048², personagem ≤10k tris | **[EV local]** GDD §14.1; repartição síntese §11.3 |

Vídeo/masters/distribuição **não** entram neste pacote (síntese §11.3) — auditoria confere a fronteira, não o conteúdo externo.

## 5. Caminho de produção

1. Congelar candidato: commit exato + tag temporária de auditoria; nada muda durante a varredura.
2. Listar disco de `assets/` e diff contra `manifest.json` (003) — órfãos e fantasmas viram NC imediata.
3. Recalcular todos os `sha256` e o `sha256_conteudo`; divergência = NC bloqueante.
4. Rodar validador 003 + glTF-Validator em todos os GLBs; arquivar logs.
5. Conferir licenças: texto presente, SPDX resolve, crédito devido bate com 257, restrições (NC/ND/SA/QAL) ausentes do pacote.
6. Somar bytes por categoria (síntese §11.3) e tris/textura por arquivo; teto estourado = NC.
7. Smoke: carregar pacote no cliente minimizado em resolução nativa; erro de asset ausente = NC.
8. Emitir relatório + termo (se limpo) com `sha256_conteudo` final. Correções voltam ao ID dono; re-auditoria completa (não só do item corrigido).

## 6. Licença e proveniência (ação obrigatória)

A auditoria **não concede** licença nova: verifica prova existente. Passos obrigatórios por arquivo:

- snapshot datado da licença na página do detentor confere com `LICENSES/` (data e texto);
- `fonte_url`/autor/data de aquisição presentes; licença por item (ex.: modelo a modelo) com a página individual arquivada;
- incompatível com pacote FOSS (síntese §0.4: SA/NC/ND, assinaturas não transferíveis, QAL redistribuído, preview) = NC bloqueante com remoção, nunca “uso aceito sem registro”.

Pendências **[NV]** que a auditoria deve listar se ainda abertas (síntese §13): licenças por kit (Kenney/KayKit/kkyqr/Quaternius), por faixa de áudio, por fonte (Bebas/manuscrita), inventário pós-download arquivo a arquivo. Item com **[NV]** de licença não passa como conforme.

## 7. Acessibilidade e localização

- Relatório em pt-BR com glossário de termos na 1ª ocorrência; nomes de arquivo em ASCII como no manifesto.
- Créditos ao jogador (tela do 257) derivam deste relatório: nenhum nome entra/sai sem linha correspondente aqui.
- Alt-text/legendas de material embarcado conferidos como campo do manifesto quando o tipo exigir (cartazes §8.2 síntese) — amostra obrigatória, não opcional.

## 8. QA — critérios de aceitação (checáveis)

- [ ] Diff disco×manifesto = zero órfãos, zero fantasmas.
- [ ] Todos os `sha256` individuais e o `sha256_conteudo` conferem (recalculados na auditoria).
- [ ] glTF-Validator exit 0 em 100% dos GLBs, relatórios arquivados **[EV]**.
- [ ] `LICENSES/` contém exatamente as licenças em uso, nomeadas `<SPDX-ID>.txt` **[EV REUSE]**.
- [ ] Σ pacote ≤25 MB e Σ cliente ≤100 MB (tabela por categoria); textura ≤2048²; personagem ≤10k tris **[EV local]**.
- [ ] Zero arquivo `planejado`/greybox-binário embarcado; zero licença **[NV]** aprovada.
- [ ] Smoke em cliente minimizado, resolução nativa, sem asset ausente.
- [ ] Relatório cita commit exato; qualquer correção posterior invalida o termo e exige re-auditoria.

## 9. Riscos, alternativas e pendências [NV]

| Risco/pendência | Mitigação |
|---|---|
| Auditoria vira carimbo sob pressão de release | Veredito binário + NC bloqueante; termo só com zero NC bloqueante |
| Inventário real diverge do estimado (zips inteiros baixados) | Contagem exata no passo 2; subsetting é trabalho dos IDs donos, não da auditoria |
| Licenças por item em aberto **[NV]** (§13 síntese) | NC explícita por arquivo; pacote encolhe até provar |
| Validador 003 ainda manual **[NV maturidade]** | Log bruto arquivado + conferência dupla nos hashes críticos na 1ª auditoria |
| Constantes de sim divergentes (síntese §0.1) **[NV]** | Auditoria não valida regra de jogo — só arquivo/licença/hash/tamanho |
