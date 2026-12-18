# 003 — Manifesto de pacote, pipeline e QA fail-closed de assets

> Base: síntese `docs/research/2026-12-12-assets-insurgencia.md` §§0, 11, 12, 13 + GDD §14.1/§14.2/§14.7. Verificação web ao vivo em 12/12/2026, só fontes primárias (docs.rs Bevy 0.20.1, Khronos, REUSE, SPDX): **[EV]** = visto na fonte com URL; **[NV]** = fetch/API não confirmou — nunca usar como fato.

## Cabeçalho obrigatório (tabela)

| Campo | Valor |
|---|---|
| ID / arquivo | 003__manifesto-pipeline-qa |
| Asset (pt-BR) | Manifesto do pacote de módulo (`manifest.json`), anotações REUSE (`REUSE.toml`), textos de licença (`LICENSES/`) e pipeline/QA fail-closed (*fail-closed* = recusa continuar sem evidência completa) que governa todo asset embarcado |
| Categoria | fundação |
| Onda de criação | bloco 003–007 |
| Prioridade | P0 |
| Depende de (IDs) | — (nenhum briefing). Pré-condição externa: reconciliação da âncora sim síntese §0.1 (branch atual × `origin/dev`) **[NV — localizar branch/commit vigente antes de travar constantes]** |
| Bloqueia (IDs) | 004, 005, 006, 007, 257; e todo ID que escreva arquivo em `assets/` (faixas 008–239 aplicáveis) |
| Impacto no jogador | indireto mas decisivo: sem manifesto não há pacote reproduzível nem crédito correto; erro aqui vira asset sem licença em fork público |
| Esforço estimado | M — esquema + validador + árvore `assets/` + 1 módulo piloto; esforço sobe se o validador virar gate de CI |
| Estado no repo hoje | ausente **[EV local]**: `assets/` tem só `fonts/NotoSans-Regular.ttf` + `fonts/OFL.txt`; sem `manifest.json`, sem `LICENSES/`, sem `REUSE.toml` |

## 1. Objetivo e papel no jogo

Definir **onde cada arquivo entra, com que licença e com que hash**, antes que qualquer asset exista. Ligações diretas:

- **GDD §14.2 (Núcleo + Módulos):** o pacote de módulo é carregado sem recompilar o Núcleo; no *handshake* (troca inicial de conexão) cliente/servidor trocam versão de protocolo, id do módulo e hash SHA-256 do conteúdo. O `sha256_conteudo` deste manifesto é exatamente esse valor — sem manifesto, o handshake do §14.2 não tem o que comparar.
- **GDD §14.7, critérios de aceitação:** nenhum asset entra sem registro (fonte, licença, data, restrições); arquivo de atribuição validado antes de empacotar. Este briefing operacionaliza esses dois critérios.
- **Síntese §11:** estrutura proposta de `assets/`, campos mínimos por asset, ordem QA em 13 passos e orçamento pacote ≤25 MB / cliente ≤100 MB (GDD §14.1: cliente ≤100 MB, pacote ≤25 MB, textura ≤2048², personagem ≤10k tris **[EV local — GDD §14.1]**).

Se ausente: cada briefing seguinte inventa seu formato de crédito; asset entra por cópia manual sem hash; fork público redistribui arquivo cuja licença ninguém consegue provar. Fallback greybox (*greybox* = forma geométrica provisória sem arte final) não salva requisito jurídico — greybox em código não gera arquivo, mas o primeiro GLB/PNG/OGG real já nasce órfão.

## 2. Direção (visual/sonora/de conteúdo)

Não é asset visível; a “direção” é de **nomenclatura e separação**:

- **LOCKS:** separação pacote × autoria — binários de runtime em `assets/`; editáveis (`.blend`, WAV master, SVG-mestre, `.kra`) fora do pacote (síntese §11.1). Manifesto é texto determinístico versionado; licença integral arquivada junto do arquivo que a exige.
- **LOCKS:** identificadores SPDX (*SPDX* = identificadores padronizados de licença/dados de pacote) resolvidos na lista SPDX, nunca digitados de memória; caminhos relativos com `/`.
- **EXCLUDES:** manifesto gerado só em memória (sem arquivo versionado); “licença: livre” sem texto; hash calculado sobre bytes já convertidos sem registrar a origem; qualquer campo livre que esconda restrição (NC/ND/SA, ver §6).

## 3. Entregáveis (lista fechada)

| # | Arquivo/artefato | Conteúdo mínimo |
|---|---|---|
| 1 | `assets/modulo.yaml` | `id`, `versao`, `protocolo` do pacote (campos da síntese §11.1) |
| 2 | `assets/manifest.json` | Uma linha por arquivo embarcado com os campos do §6; ordenação estável de chaves/linhas |
| 3 | `assets/LICENSES/<SPDX-ID>.txt` | Um texto integral por licença efetivamente usada (ver §4: regra REUSE de nomeação) |
| 4 | `assets/REUSE.toml` | `version = 1` + `[[annotations]]` por diretório (`path`, `precedence`, `SPDX-FileCopyrightText`, `SPDX-License-Identifier`) |
| 5 | `assets/core/fontes/`, `assets/core/ui/` (dirs) | Alvos dos primeiros embarques já decididos (§0.2: fonte Noto; §7: UI) |
| 6 | `assets/modulos/<id>/{personagens,mapas,texturas,audio,ui,fontes,regras}/` | Esqueleto vazio versionado do módulo piloto |
| 7 | `assets/greybox/` | diretório **sem binário**: só README apontando que placeholder vive em código procedural |
| 8 | `scripts/ci/check_asset_manifest.py` (planejado) | Validador fail-closed da ordem §8; stdlib Python, como os demais gates `scripts/ci/` **[EV local — padrão do repo]** |
| 9 | `docs/governance/asset-pipeline.md` (planejado) | Ordem QA, tetos e como registrar asset novo (passo a passo executável por não-autor) |

## 4. Especificações técnicas

| Tema | Regra deste briefing | Evidência |
|---|---|---|
| Hash do pacote | `sha256_conteudo` = SHA-256 sobre linhas ordenadas `caminho\0sha256hex` de todos os arquivos, excluindo manifesto/`modulo.yaml` (síntese §11.1) — **proposta de projeto**, não fato de fonte externa | síntese §11.1 (base local) |
| Identificadores SPDX | Usar o *short identifier* da lista SPDX; licença fora da lista só via `LicenseRef-[idstring]` | **[EV]** REUSE 3.3, *License Files*: arquivo deve chamar-se `<SPDX-License-Identifier>.txt` em `LICENSES/` — https://reuse.software/spec-3.3/ |
| REUSE.toml | `version` obrigatório (=1); cada `[[annotations]]` tem `path` obrigatório; precedências `closest` (default) / `aggregate` / `override` | **[EV]** https://reuse.software/spec-3.3/ (seção *REUSE.toml*) |
| DEP5 | **Não usar**: formato `debian/copyright` marcado deprecated na 3.3; REUSE.toml e DEP5 são mutuamente exclusivos | **[EV]** https://reuse.software/spec-3.3/ (seção *DEP5 (deprecated)*) |
| Arquivos sem comentário | Binário (GLB/PNG/OGG/TTF): informação de licença em `REUSE.toml` por diretório **ou** arquivo adjacente `<arquivo>.license` | **[EV]** https://reuse.software/spec-3.3/ (seções *Licensing Information* / *Comment headers*) |
| Exceções/identificadores noto | OFL com *Reserved Font Name* (nome reservado) usa variante própria: `OFL-1.1-RFN` / `OFL-1.1-no-RFN` em vez de `OFL-1.1` genérico, quando a fonte declarar RFN | **[EV]** https://spdx.org/licenses/OFL-1.1.html (campo *Notes*) |
| glTF no QA | Validador oficial Khronos valida contra a spec glTF 2.0, emite relatório JSON e sai com código não-zero se houver ≥1 erro; aceita diretório recursivo | **[EV]** https://github.com/KhronosGroup/glTF-Validator |
| Orçamento | Pacote ≤25 MB e cliente ≤100 MB (GDD §14.1); repartição por categoria da síntese §11.3 é proposta de engenharia | **[EV local]** GDD §14.1; síntese §11.3 |

URLs de seção da spec glTF e do encoder BasisU/KTX2 **não** foram reconfirmadas por fetch neste ciclo → qualquer afirmação sobre eles além da tabela de extensões do Bevy é **[NV]** até o 007 (ver §9).

## 5. Caminho de produção

1. **Travar o esquema** (campos do §6) em `asset-pipeline.md` v1 — sem campo novo sem revisão do esquema.
2. **Criar a árvore** do item 3 seguindo a síntese §11.1 literalmente.
3. **Migrar o único asset real**: linha do manifesto para `assets/fonts/NotoSans-Regular.ttf` a partir de `docs/governance/font-provenance.md` (SHA-256 `478c558e…f3823`, 621572 bytes, OFL-1.1, `OFL.txt` junto) **[EV local]**.
4. **Escrever o validador** por último (ele codifica a ordem do §8); teste negativo obrigatório: asset sem linha no manifesto deve reprovar.
5. **Piloto com 1 GLB e 1 PNG** (arquivos sintéticos de teste, fora do pacote de jogo) exercitando hash→conversão→novo hash e allowlist de extensões.
6. **Greybox provisório** = primitivas procedurais no cliente atual (síntese §0.2), que **não** entram no manifesto por não serem arquivos. **Final** = só o que passou nos 13 passos do §8.

Ferramentas: Blender (DCC — *Digital Content Creation*, modelagem/animação) para normalizar GLB, glTF-Validator (Apache-2.0 **[EV]** — https://github.com/KhronosGroup/glTF-Validator), Python stdlib para o validador. Nomes/opções exatas de exportação do Blender: **[NV]** (URLs tentadas do manual retornaram 404 em 12/12/2026; não citar opção sem revalidar — ver 004).

## 6. Licença e proveniência (ação obrigatória)

Classe deste briefing: **obra original do projeto** (esquema/validador); mesmo assim cada linha de asset futuro segue a política da síntese §0.4:

| Campo por asset (síntese §11.1) | Regra |
|---|---|
| `id, caminho, tipo, estado` | `estado` ∈ {greybox, final, planejado}; greybox não gera linha de arquivo |
| `licenca_spdx` | Identificador SPDX exato; texto integral em `LICENSES/` |
| `fonte_url, autor, data_aquisicao` | URL da página **do detentor** no download; data ISO; nunca blog/memória |
| `sha256, bytes` | Do arquivo **embarcado**; conversão (ex.: PNG→GLB) gera novo hash + campo de edição/origem |
| `restricoes` | Reproduzir NC/ND/SA/QAL explicitamente quando existirem |
| `tecnico{triangulos, textura_max, alpha, loudness}` | Medido, nunca declarado de cabeça |
| `verificacao{glTF-Validator, raster-QA, em-engine, aprovado_por}` | Relatório arquivado; “aprovado” sem relatório = reprovado |

Política de aceite/rejeição (síntese §0.4): aceitar CC0-1.0, CC BY com crédito, OFL-1.1 (fontes, com texto junto), original com cessão escrita FOSS, ISC/MIT/Apache-2.0. **Fora do pacote:** CC BY-SA, qualquer `-NC`/`-ND`, assinaturas pagas não transferíveis a fork, QAL como pacote público de assets, previews de agregador. Exemplo de identificador conferido: `CC0-1.0` = “Creative Commons Zero v1.0 Universal” **[EV]** — https://spdx.org/licenses/CC0-1.0.html. Pendências **[NV]**: texto exato de cada licença futura só entra com snapshot datado da página do detentor no momento da aquisição (procedimento do 256).

## 7. Acessibilidade e localização

- Manifesto e créditos são texto pt-BR com termos estrangeiros glossados na 1ª ocorrência em qualquer material derivado para o jogador (síntese §7: tela Créditos lista OFL/CC-BY/ISC).
- Nomes de arquivo/campos técnicos ficam em ASCII estável (determinismo de hash e de *handshake*); o rótulo humano pt-BR vai em campo separado, nunca no `caminho`.
- `estado=planejado` nunca aparece em build de jogador; validador reprova manifesto de release com item planejado embarcado.

## 8. QA — critérios de aceitação (checáveis)

Ordem fail-closed da síntese §11.2, tornada checklist executável. **Todos** devem passar; qualquer falha = asset não entra:

- [ ] Linha no manifesto existe **antes** da cópia do arquivo para `git` (teste negativo: arquivo órfão reprova o validador).
- [ ] Snapshot datado da licença em `LICENSES/<SPDX-ID>.txt` **[EV — regra de nomeação REUSE 3.3]**.
- [ ] `sha256` confere com o arquivo embarcado; arquivo convertido tem hash novo + registro de edição.
- [ ] Normalização Blender registrada (transforms aplicados, pivô, colisão separada) — nomes de opção **[NV]** até revalidar manual.
- [ ] glTF-Validator exit 0 e relatório JSON arquivado **[EV]** — https://github.com/KhronosGroup/glTF-Validator.
- [ ] Allowlist de extensões: sem Draco/meshopt/quantização/BasisU/WebP/GPU-instancing no glTF (matriz no 004).
- [ ] Tris ≤ teto da categoria (personagem ≤10k **[EV local GDD §14.1]**; demais tetos por classe no 004/170s).
- [ ] Raster QA: alpha real conferido, escala nativa, contact-sheet arquivada.
- [ ] Textura ≤2048² e sem perfil ICC embutido indevido (GDD §14.1 **[EV local]**; API de sampler/repeat **[NV]** — 007).
- [ ] Áudio: pico ≤ −1 dBTP medido (ferramenta/`loudnorm` exatos **[NV]** neste ciclo — 007/140s).
- [ ] Fonte: texto OFL junto ao binário + conferência de RFN (identificador correto **[EV]** SPDX OFL-1.1).
- [ ] Σ bytes por categoria e do pacote ≤ tetos (25 MB pacote / 100 MB cliente, GDD §14.1 **[EV local]**).
- [ ] Smoke no cliente minimizado em resolução nativa sem erro de asset ausente.

## 9. Riscos, alternativas e pendências [NV]

| Risco/pendência | Mitigação |
|---|---|
| Âncora sim divergente (síntese §0.1/§13.1) invalida constantes ligadas a assets | Nenhuma constante numérica de sim é copiada para o manifesto até reconciliar; manifesto guarda só propriedades do arquivo |
| Esquema rígido demais trava produção P0 | Campos `tecnico`/`verificacao` opcionais por tipo, obrigatórios só no estado `final` |
| Validador vira gargalo de CI | Começar como script manual sob demanda; promoção a gate CI é decisão separada (fora deste briefing) |
| API exata de loaders (textura/fonte) muda entre “latest” e pin `=0.20.1` | Spikes 004–007 validam contra o pin; docs “latest” nunca são fonte de decisão |
| Encoder KTX2/BasisU e CLI do Validator embutido: disponibilidade **[NV]** | Piloto do passo 5 decide; fallback = PNG embutido no GLB (síntese §0.3) |
